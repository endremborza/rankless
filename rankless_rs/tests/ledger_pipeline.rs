//! Ledger pipeline gate on the synthetic snapshot: `to-csv → derive-ledger → filter →
//! a1_entity_mapping` in-process. `derive-ledger` writes the identity records the shared
//! ORCID implies; the filter step resolves them with the users' events against the raw tables
//! and writes the resolved ledger + `APPLIED_MANIFEST`; from there every CSV read
//! applies the resolved tables, so the screens and a1 see merged ids as keep ids, disowned
//! authorships as absent and stripped ORCIDs as blank. Later steps compile against `gen/` for
//! one dataset shape, so their link-level invariants ride `make mega_test`; here the filter
//! sets, the dm space and the resolved tables are asserted instead.

#[allow(dead_code)]
mod common;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use common::{
    synthetic_oa::{Scenario, INST_A, INST_B, SOURCE},
    TempRoot,
};
use dmove::LoadedIdMap;
use rankless_rs::{
    common::Stowage,
    derived_ledger, run_step,
    user_ledger::{
        ResolvedLedger, ACTIVE_JSONL, APPLIED_MANIFEST, CURATED_JSONL, DERIVED_MANIFEST,
        FORCED_WORKS, OWNER_PINS, SNAPSHOT_MANIFEST,
    },
};
use serde_json::{json, Value};

const RUN_ID: &str = "2026-09-02T00:00:00Z";

#[derive(Clone)]
struct Event {
    key: String,
    orcid: String,
    kind: &'static str,
    payload: Value,
    /// a line of `CURATED_JSONL`, else of `ACTIVE_JSONL`
    curated: bool,
}

struct Fixture {
    root: TempRoot,
    scenario: Scenario,
    names_table: PathBuf,
}

struct Run {
    root: PathBuf,
}

struct Manifest {
    run_id: String,
    applied: BTreeSet<String>,
    skipped: BTreeSet<(String, String)>,
}

impl Event {
    fn new(orcid: &str, kind: &'static str, tag: &str, payload: Value) -> Self {
        Self {
            key: format!("{orcid}|{kind}|{tag}"),
            orcid: orcid.to_string(),
            kind,
            payload,
            curated: false,
        }
    }

    /// The event as the curated ledger carries it.
    fn curated(self) -> Self {
        Self {
            curated: true,
            ..self
        }
    }

    fn disown(orcid: &str, wid: u64, tag: &str) -> Self {
        Self::new(
            orcid,
            "disown_paper",
            tag,
            json!({"kind": "disown_paper", "work": {"oa_id": wid, "doi": null}}),
        )
    }

    fn merge_papers(orcid: &str, keep: u64, drop: u64, tag: &str) -> Self {
        Self::new(
            orcid,
            "merge_papers",
            tag,
            json!({"kind": "merge_papers", "keep": {"oa_id": keep, "doi": null}, "drop": {"oa_id": drop, "doi": null}}),
        )
    }

    fn merge_authors(orcid: &str, keep: u64, drop: u64, tag: &str) -> Self {
        Self::new(
            orcid,
            "merge_authors",
            tag,
            json!({"kind": "merge_authors", "keep": {"oa_id": keep, "orcid": orcid}, "drop": {"oa_id": drop, "orcid": null}}),
        )
    }

    fn strip(orcid: &str, author: u64, tag: &str) -> Self {
        Self::new(
            orcid,
            "strip_orcid",
            tag,
            json!({"kind": "strip_orcid", "author": {"oa_id": author, "orcid": orcid}}),
        )
    }

    fn claim(orcid: &str, doi: &str, tag: &str) -> Self {
        Self::new(
            orcid,
            "claim_paper",
            tag,
            json!({"kind": "claim_paper", "work": {"oa_id": null, "doi": doi}}),
        )
    }

    fn revoke(orcid: &str, target_key: &str, tag: &str) -> Self {
        Self::new(
            orcid,
            "revoke",
            tag,
            json!({"kind": "revoke", "target_key": target_key}),
        )
    }

    /// One ledger line as `export_user_ledger.py` writes it.
    fn line(&self, event_id: usize) -> Value {
        json!({
            "event_id": event_id,
            "key": self.key,
            "orcid": self.orcid,
            "kind": self.kind,
            "source": if self.curated { "curated" } else { "site" },
            "payload": self.payload,
            "moderation": "auto_ok",
            "created_at": RUN_ID,
        })
    }
}

impl Fixture {
    fn new(tag: &str) -> Self {
        let root = TempRoot::new(tag);
        let scenario = Scenario::new();
        scenario.write_snapshot(&root.0.join("snapshot")).unwrap();
        let names_table = scenario
            .write_names_table(&root.0.join("external"))
            .unwrap();
        let fixture = Self {
            root,
            scenario,
            names_table,
        };
        let data = Scenario::data_dir(&fixture.root.0.join("snapshot"));
        run_step("to-csv", fixture.stowage(), data.to_str()).unwrap();
        fixture
            .scenario
            .write_cities(&fixture.stowage().paths.entity_csvs)
            .unwrap();
        fixture
    }

    fn data_root(&self) -> PathBuf {
        self.root.0.join("root")
    }

    fn ledger_dir(&self) -> PathBuf {
        self.data_root().join("user-ledger")
    }

    fn stowage(&self) -> Stowage {
        Stowage::new(self.data_root().to_str().unwrap()).with_code_dir(self.root.0.join("gen"))
    }

    /// What `make filter` (export → derive-ledger → clean-filters → filter) and the a1 step
    /// do to the ledger, the derivation reading the registered-name table.
    fn run(&self, events: &[Event], pins: &[&str]) -> Run {
        self.run_with(events, pins, Some(&self.names_table))
    }

    fn run_with(&self, events: &[Event], pins: &[&str], names_table: Option<&Path>) -> Run {
        let root = self.data_root();
        fs::create_dir_all(self.root.0.join("gen")).unwrap();
        write_ledger(&self.ledger_dir(), events, pins);
        derived_ledger::derive(&self.stowage(), names_table).unwrap();
        let _ = fs::remove_dir_all(root.join("filter-steps"));
        run_step("filter", self.stowage(), None).unwrap();
        run_step("a1_entity_mapping", self.stowage(), None).unwrap();
        Run { root }
    }

    /// Every event kind once, from signed-in owners (every event author is pinned, as the
    /// login flow guarantees) plus the subjects that cannot resolve. The split ORCID's
    /// holder signs in too and claims the work under their split-off record.
    fn full_ledger(&self) -> (Vec<Event>, Vec<&str>) {
        let s = &self.scenario;
        let owner = s.owner.orcid.unwrap();
        let keep = s.keep.orcid.unwrap();
        let outsider = s.outsider.orcid.unwrap();
        let split = s.split_keep.orcid.unwrap();
        let events = vec![
            Event::disown(owner, s.solo, "solo"),
            Event::disown(owner, s.shared, "shared"),
            Event::merge_papers(keep, s.keep_work, s.drop_work, "twins"),
            Event::merge_authors(keep, s.keep.oa_id, s.drop.oa_id, "self"),
            Event::claim(keep, &doi(s, s.claim_auto), "auto"),
            Event::claim(keep, &doi(s, s.claim_merged), "merged"),
            Event::claim(outsider, &doi(s, s.not_mine), "not-mine"),
            Event::claim(keep, s.ghost_doi, "ghost-doi"),
            Event::disown(owner, s.ghost_work, "ghost-work"),
            Event::disown(s.unknown_orcid, s.solo, "unknown-orcid"),
            Event::claim(split, &doi(s, s.split_only), "split-claim"),
        ];
        (events, vec![owner, keep, s.unknown_orcid, split])
    }

    /// The works `authors` are credited on in keep-id space.
    fn credited_works(&self, authors: &[u64]) -> BTreeSet<u64> {
        let s = &self.scenario;
        s.works
            .iter()
            .filter(|w| w.authors.iter().any(|(a, _)| authors.contains(a)))
            .map(|w| {
                if w.oa_id == s.drop_work {
                    s.keep_work
                } else {
                    w.oa_id
                }
            })
            .collect()
    }
}

impl Run {
    fn filter(&self, step: u8, entity: &str) -> BTreeSet<u64> {
        let bytes = fs::read(
            self.root
                .join("filter-steps")
                .join(step.to_string())
                .join(entity),
        )
        .unwrap_or_else(|e| panic!("filter {step}/{entity}: {e}"));
        bytes
            .chunks_exact(8)
            .map(|c| u64::from_be_bytes(c.try_into().unwrap()))
            .collect()
    }

    /// `a1_entity_mapping/<name>`: sorted (oa_id, dm_id) records, both big-endian u64.
    fn id_map(&self, name: &str) -> LoadedIdMap<u64> {
        let bytes = fs::read(self.root.join("a1_entity_mapping").join(name))
            .unwrap_or_else(|e| panic!("id map {name}: {e}"));
        LoadedIdMap(
            bytes
                .chunks_exact(16)
                .map(|c| {
                    (
                        u64::from_be_bytes(c[..8].try_into().unwrap()),
                        u64::from_be_bytes(c[8..].try_into().unwrap()),
                    )
                })
                .collect(),
        )
    }

    fn ledger_json(&self, name: &str) -> Value {
        let path = self.root.join("user-ledger").join(name);
        serde_json::from_slice(&fs::read(&path).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap()
    }

    fn resolved(&self) -> ResolvedLedger {
        ResolvedLedger::load(&self.root.join("user-ledger")).unwrap()
    }

    fn manifest(&self) -> Manifest {
        let v = self.ledger_json(APPLIED_MANIFEST);
        Manifest {
            run_id: v["run_id"].as_str().unwrap().to_string(),
            applied: v["applied_keys"]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| k.as_str().unwrap().to_string())
                .collect(),
            skipped: v["skipped"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    (
                        s["key"].as_str().unwrap().to_string(),
                        s["reason"].as_str().unwrap().to_string(),
                    )
                })
                .collect(),
        }
    }

    /// Every byte the run writes deterministically: the a1 id maps and the ledger sidecars.
    fn stable_bytes(&self) -> BTreeMap<String, Vec<u8>> {
        let mut out = BTreeMap::new();
        for dir in ["a1_entity_mapping", "user-ledger"] {
            for entry in fs::read_dir(self.root.join(dir)).unwrap() {
                let path = entry.unwrap().path();
                let name = format!("{dir}/{}", path.file_name().unwrap().to_str().unwrap());
                out.insert(name, fs::read(&path).unwrap());
            }
        }
        out
    }

    /// Filter files are written in hash order, so they compare as sets.
    fn filter_sets(&self) -> BTreeMap<String, BTreeSet<u64>> {
        let mut out = BTreeMap::new();
        for step_dir in fs::read_dir(self.root.join("filter-steps")).unwrap() {
            let step_dir = step_dir.unwrap().path();
            for entry in fs::read_dir(&step_dir).unwrap() {
                let path = entry.unwrap().path();
                let name = format!(
                    "{}/{}",
                    step_dir.file_name().unwrap().to_str().unwrap(),
                    path.file_name().unwrap().to_str().unwrap()
                );
                let set = fs::read(&path)
                    .unwrap()
                    .chunks_exact(8)
                    .map(|c| u64::from_be_bytes(c.try_into().unwrap()))
                    .collect();
                out.insert(name, set);
            }
        }
        out
    }
}

fn doi(s: &Scenario, wid: u64) -> String {
    s.work(wid).doi.clone().unwrap()
}

fn write_ledger(dir: &Path, events: &[Event], pins: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    let mut active = File::create(dir.join(ACTIVE_JSONL)).unwrap();
    let mut curated = File::create(dir.join(CURATED_JSONL)).unwrap();
    for (i, e) in events.iter().enumerate() {
        let file = if e.curated { &mut curated } else { &mut active };
        serde_json::to_writer(&mut *file, &e.line(i + 1)).unwrap();
        file.write_all(b"\n").unwrap();
    }
    let n_curated = events.iter().filter(|e| e.curated).count();
    let sources = json!({"site": events.len() - n_curated, "curated": n_curated});
    let manifest = json!({"run_id": RUN_ID, "event_ids": (1..=events.len()).collect::<Vec<_>>(), "sources": sources});
    fs::write(dir.join(SNAPSHOT_MANIFEST), manifest.to_string()).unwrap();
    let mut pin_file = String::new();
    for p in pins {
        pin_file.push_str(p);
        pin_file.push('\n');
    }
    fs::write(dir.join(OWNER_PINS), pin_file).unwrap();
}

fn keys(events: &[Event], tags: &[&str]) -> BTreeSet<String> {
    tags.iter()
        .map(|t| {
            events
                .iter()
                .find(|e| e.key.ends_with(&format!("|{t}")))
                .unwrap_or_else(|| panic!("no event tagged {t}"))
                .key
                .clone()
        })
        .collect()
}

fn skips(events: &[Event], pairs: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    pairs
        .iter()
        .map(|(t, reason)| {
            (
                keys(events, &[t]).into_iter().next().unwrap(),
                reason.to_string(),
            )
        })
        .collect()
}

fn dm_of(map: &LoadedIdMap<u64>, oa: u64) -> Option<u64> {
    map.0.get(&oa).copied()
}

#[test]
fn ledger_applies_through_filter_and_a1() {
    let fx = Fixture::new("ledger-full");
    let s = &fx.scenario;
    let (events, pins) = fx.full_ledger();
    let run = fx.run(&events, &pins);

    // The resolved tables: merges in keep-id space, disowns anchored to the owner's id.
    let resolved = run.resolved();
    assert_eq!(resolved.run_id, RUN_ID);
    assert_eq!(
        resolved.work_aliases,
        [(s.drop_work, s.keep_work)].into_iter().collect()
    );
    assert_eq!(
        resolved.author_aliases,
        [
            (s.drop.oa_id, s.keep.oa_id),
            (s.split_extra.oa_id, s.split_keep.oa_id)
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        resolved.removed_edges,
        [(s.owner.oa_id, s.solo), (s.owner.oa_id, s.shared)]
            .into_iter()
            .collect()
    );
    // The shared ORCID: the registered name picks the main record, the same-name split-off
    // merges into it, the other person and the aggregate record lose the ORCID; every keep
    // carries the counts of the records merged into it.
    assert_eq!(
        resolved.stripped_orcids,
        [s.split_alien.oa_id, s.split_junk.oa_id]
            .into_iter()
            .collect()
    );
    let summed = |a: &common::synthetic_oa::Person, b: &common::synthetic_oa::Person| {
        (
            a.works_count + b.works_count,
            a.cited_by_count + b.cited_by_count,
        )
    };
    assert_eq!(
        resolved.author_counts,
        [
            (s.keep.oa_id, summed(&s.keep, &s.drop)),
            (s.split_keep.oa_id, summed(&s.split_keep, &s.split_extra))
        ]
        .into_iter()
        .collect()
    );
    let derived = run.ledger_json(DERIVED_MANIFEST);
    assert_eq!(derived["registered_names"], true);
    assert_eq!(derived["owner_by"], json!({"registered_name": 1}));
    assert_eq!(derived["merges"], json!({"registered_name": 1}));
    assert_eq!(
        derived["strips"],
        json!({"name_mismatch": 1, "over_work_bound": 1})
    );

    // Step 10 (type screen): the owners' datasets and preprints ride through; the merged
    // twin has no row of its own.
    let typed = run.filter(10, "works");
    for wid in [
        s.dataset,
        s.claim_auto,
        s.claim_merged,
        s.solo,
        s.shared,
        s.uncited,
        s.hyper,
        s.keep_work,
    ] {
        assert!(typed.contains(&wid), "step 10 lacks {wid}");
    }
    assert!(!typed.contains(&s.drop_work));
    assert!(!typed.contains(&s.ghost_work));
    // Step 11 (citation screen): the owner's uncited article rides through.
    assert!(run.filter(11, "works").contains(&s.uncited));
    // Step 14 (authorship): the disowned solo work is authorless and drops; the shared one
    // stays, and so does the hyperauthored one.
    let works14 = run.filter(14, "works");
    assert!(!works14.contains(&s.solo));
    assert!(!works14.contains(&s.drop_work));
    for wid in [
        s.shared,
        s.hyper,
        s.dataset,
        s.uncited,
        s.keep_work,
        s.split_shared,
        s.split_only,
        s.alien_work,
        s.junk_work,
    ] {
        assert!(works14.contains(&wid), "step 14 lacks {wid}");
    }
    let authors14 = run.filter(14, "authors");
    assert!(authors14.contains(&s.keep.oa_id));
    assert!(
        !authors14.contains(&s.drop.oa_id),
        "drop side credited to keep"
    );
    assert!(authors14.contains(&s.split_keep.oa_id));
    assert!(!authors14.contains(&s.split_extra.oa_id));
    // Step 20 (author thresholds): the owner survives only through the pin; the aggregate
    // record is over the work bound; the other person on the ORCID is an author of their own.
    let authors20 = run.filter(20, "authors");
    assert!(authors20.contains(&s.owner.oa_id));
    assert!(authors20.contains(&s.keep.oa_id));
    assert!(!authors20.contains(&s.outsider.oa_id));
    assert!(authors20.contains(&s.split_keep.oa_id));
    assert!(authors20.contains(&s.split_alien.oa_id));
    assert!(!authors20.contains(&s.split_junk.oa_id));
    assert!(run
        .filter(21, "institutions")
        .is_superset(&[INST_A, INST_B].into()));
    assert!(run.filter(12, "sources").contains(&SOURCE));

    // a1 dm space: drop sides get no id anywhere.
    let works = run.id_map("works");
    assert!(dm_of(&works, s.drop_work).is_none());
    assert!(dm_of(&works, s.keep_work).is_some());
    assert!(dm_of(&works, s.solo).is_none());
    let authors = run.id_map("authors");
    let discarded = run.id_map("discarded-authors");
    assert!(dm_of(&authors, s.owner.oa_id).is_some());
    assert!(dm_of(&authors, s.keep.oa_id).is_some());
    assert!(dm_of(&authors, s.drop.oa_id).is_none());
    assert!(dm_of(&discarded, s.drop.oa_id).is_none());
    assert!(dm_of(&discarded, s.outsider.oa_id).is_some());
    assert!(dm_of(&authors, s.split_keep.oa_id).is_some());
    assert!(dm_of(&authors, s.split_alien.oa_id).is_some());
    assert!(dm_of(&authors, s.split_extra.oa_id).is_none());
    assert!(dm_of(&discarded, s.split_extra.oa_id).is_none());
    assert!(dm_of(&discarded, s.split_junk.oa_id).is_some());

    // The manifest: exact applied and skipped sets; the merged claims are credited only
    // because the authorship rows read under the keep author's id — the split holder's claim
    // through the derived merge, the other through the user's.
    let applied = run.manifest();
    assert_eq!(applied.run_id, RUN_ID);
    assert_eq!(
        applied.applied,
        keys(
            &events,
            &[
                "solo",
                "shared",
                "twins",
                "self",
                "auto",
                "merged",
                "split-claim"
            ]
        )
    );
    assert_eq!(
        applied.skipped,
        skips(
            &events,
            &[
                ("not-mine", "claimant_not_attributed"),
                ("ghost-doi", "doi_not_in_snapshot"),
                ("ghost-work", "oa_id_not_in_dataset"),
                ("unknown-orcid", "orcid_not_in_dataset"),
            ],
        )
    );

    // The forced-set sidecar: the pinned owners' œuvres minus the disowns, the split
    // holder's read under the keep record.
    let mut expected_forced = fx.credited_works(&[s.owner.oa_id]);
    expected_forced.remove(&s.solo);
    expected_forced.remove(&s.shared);
    expected_forced.extend(fx.credited_works(&[s.keep.oa_id, s.drop.oa_id]));
    expected_forced.extend(fx.credited_works(&[s.split_keep.oa_id, s.split_extra.oa_id]));
    let forced = run.ledger_json(FORCED_WORKS);
    assert_eq!(forced["cohort"], 3);
    assert_eq!(forced["forced_total"], expected_forced.len());
    assert_eq!(forced["outside_type"], 3);
    assert_eq!(forced["outside_citations"], 1);
    assert_eq!(forced["outside_standard"], 4);
    assert_eq!(forced["claimed"], 2);
    assert_eq!(forced["author_rescues"], 1);
    let mut outside = vec![s.dataset, s.uncited, s.claim_auto, s.claim_merged];
    outside.sort_unstable();
    assert_eq!(forced["outside_wids"], json!(outside));
}

#[test]
fn empty_ledger_is_the_counterfactual() {
    let fx = Fixture::new("ledger-empty");
    let s = &fx.scenario;
    let run = fx.run(&[], &[]);

    // Without user events only the derived records apply.
    let resolved = run.resolved();
    assert_eq!(
        resolved.author_aliases,
        [(s.split_extra.oa_id, s.split_keep.oa_id)]
            .into_iter()
            .collect()
    );
    assert!(resolved.work_aliases.is_empty() && resolved.removed_edges.is_empty());
    let typed = run.filter(10, "works");
    assert!(!typed.contains(&s.dataset));
    assert!(!typed.contains(&s.claim_auto));
    assert!(typed.contains(&s.drop_work));
    assert!(!run.filter(11, "works").contains(&s.uncited));
    let works14 = run.filter(14, "works");
    assert!(works14.contains(&s.solo));
    assert!(works14.contains(&s.hyper), "no ceiling on a work's authors");
    assert!(run.filter(14, "authors").contains(&s.drop.oa_id));
    assert!(!run.filter(20, "authors").contains(&s.owner.oa_id));

    let works = run.id_map("works");
    assert!(dm_of(&works, s.drop_work).is_some());
    assert!(dm_of(&works, s.solo).is_some());
    assert!(dm_of(&run.id_map("authors"), s.drop.oa_id).is_some());
    assert!(dm_of(&run.id_map("discarded-authors"), s.owner.oa_id).is_some());

    let m = run.manifest();
    assert!(m.applied.is_empty() && m.skipped.is_empty());
    let forced = run.ledger_json(FORCED_WORKS);
    for field in [
        "cohort",
        "forced_total",
        "outside_standard",
        "claimed",
        "author_rescues",
    ] {
        assert_eq!(forced[field], 0, "{field}");
    }
    assert_eq!(forced["outside_wids"], json!([]));
}

#[test]
fn a_row_is_taken_only_where_it_is_and_a_claim_counts_only_on_a_served_work() {
    let fx = Fixture::new("ledger-rows");
    let s = &fx.scenario;
    let keep = s.keep.orcid.unwrap();
    let outsider = s.outsider.orcid.unwrap();
    let bulk = s.bulk_authors[2].oa_id;
    let reassign = |tag: &str, work: u64, from: u64, to: Option<u64>| {
        let mut payload = json!({"kind": "reassign_paper", "work": {"oa_id": work, "doi": null}, "author": {"oa_id": from}});
        if let Some(to) = to {
            payload["to"] = json!({"oa_id": to});
        }
        Event::new("", "reassign_paper", tag, payload)
    };
    let events = vec![
        // nobody signs in: the owner's row on `shared` is the outsider's, a bulk author's on
        // `uncited` is nobody's the data knows; `keep` claims its own preprint on the site, and
        // the curated ledger forces the outsider onto a work that lists them nowhere and `keep`
        // onto the preprint of the record not merged into it
        reassign("moved", s.shared, s.owner.oa_id, Some(s.outsider.oa_id)),
        reassign("unnamed", s.uncited, bulk, None),
        reassign("absent", s.solo, bulk, None),
        Event::disown(keep, s.solo, "not-on-it"),
        Event::claim(keep, &doi(s, s.claim_auto), "preprint"),
        Event::claim(outsider, &doi(s, s.not_mine), "forced-row").curated(),
        Event::claim(keep, &doi(s, s.claim_merged), "forced-screen").curated(),
        Event::new(
            "",
            "name_author",
            "named",
            json!({"kind": "name_author", "author": {"oa_id": s.owner.oa_id}, "name": "Olive Owner"}),
        ),
    ];
    let run = fx.run(&events, &[]);

    let resolved = run.resolved();
    assert_eq!(
        resolved.reassigned,
        [
            ((s.owner.oa_id, s.shared), Some(s.outsider.oa_id)),
            ((bulk, s.uncited), None),
            ((bulk, s.solo), None)
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        resolved.author_names,
        [(s.owner.oa_id, "Olive Owner".to_string())]
            .into_iter()
            .collect()
    );
    // The outsider, on no work in the snapshot, is an author through the row moved to them;
    // `keep`'s site claim is credited on a preprint the type screen drops, as nothing is
    // pinned, while the forced claims are granted their rows and ride through the screens.
    assert!(run.filter(14, "works").contains(&s.shared));
    assert!(run.filter(14, "authors").contains(&s.outsider.oa_id));
    assert!(!run.filter(10, "works").contains(&s.claim_auto));
    assert!(run.filter(10, "works").contains(&s.claim_merged));
    let granted: BTreeSet<(u64, u64)> = resolved
        .granted_ships
        .iter()
        .map(|g| (g.author, g.work))
        .collect();
    assert_eq!(
        granted,
        [
            (s.outsider.oa_id, s.not_mine),
            (s.keep.oa_id, s.claim_merged)
        ]
        .into()
    );

    let m = run.manifest();
    assert_eq!(
        m.applied,
        keys(
            &events,
            &["moved", "unnamed", "named", "forced-row", "forced-screen"]
        )
    );
    assert_eq!(
        m.skipped,
        skips(
            &events,
            &[
                ("absent", "author_not_on_work"),
                ("not-on-it", "author_not_on_work"),
                ("preprint", "work_screened"),
            ],
        )
    );
}

#[test]
fn revoked_events_revert_and_reapply_byte_equal() {
    let fx = Fixture::new("ledger-revoke");
    let s = &fx.scenario;
    let (events, pins) = fx.full_ledger();
    let first = fx.run(&events, &pins);
    let bytes = first.stable_bytes();
    let filters = first.filter_sets();

    // A revoke collapses with its target in the export, so the pipeline sees neither.
    let revoked = keys(&events, &["solo", "twins", "self"]);
    let remaining: Vec<Event> = events
        .iter()
        .filter(|e| !revoked.contains(&e.key))
        .cloned()
        .collect();
    let second = fx.run(&remaining, &pins);
    assert!(second.filter(14, "works").contains(&s.solo));
    assert!(dm_of(&second.id_map("works"), s.drop_work).is_some());
    assert!(dm_of(&second.id_map("authors"), s.drop.oa_id).is_some());
    // Without the author merge the claim under the dropped name has no claimant credit.
    let manifest = second.manifest();
    assert!(manifest.applied.is_disjoint(&revoked));
    assert_eq!(
        manifest.applied,
        keys(&events, &["shared", "auto", "split-claim"])
    );
    assert!(manifest
        .skipped
        .is_superset(&skips(&events, &[("merged", "claimant_not_attributed")])));

    let third = fx.run(&events, &pins);
    assert_eq!(third.stable_bytes(), bytes);
    assert_eq!(third.filter_sets(), filters);
}

#[test]
fn unresolvable_subjects_are_skipped_never_applied() {
    let fx = Fixture::new("ledger-bad");
    let s = &fx.scenario;
    let owner = s.owner.orcid.unwrap();
    let keep = s.keep.orcid.unwrap();
    let disown = Event::disown(owner, s.solo, "solo");
    let revoke_key = disown.key.clone();
    let events = vec![
        disown,
        Event::merge_papers(keep, s.ghost_work, s.not_mine, "ghost-keep-work"),
        Event::merge_papers(keep, s.not_mine, s.ghost_work, "ghost-drop-work"),
        Event::merge_authors(keep, s.ghost_author, s.outsider.oa_id, "ghost-keep-author"),
        Event::revoke(owner, &revoke_key, "stray-revoke"),
    ];
    let run = fx.run(&events, &[owner]);

    // A merge needs its keep in the snapshot; an absent drop side is a no-op rewrite.
    let applied = run.manifest();
    assert_eq!(applied.applied, keys(&events, &["solo", "ghost-drop-work"]));
    assert_eq!(
        applied.skipped,
        skips(
            &events,
            &[
                ("ghost-keep-work", "oa_id_not_in_dataset"),
                ("ghost-keep-author", "oa_id_not_in_dataset"),
            ],
        )
    );
    let stray = keys(&events, &["stray-revoke"]);
    assert!(applied.applied.is_disjoint(&stray));
    assert!(!applied.skipped.iter().any(|(k, _)| stray.contains(k)));

    // A skipped merge leaves no trace: an alias into a ghost keep never exists, so the
    // drop side keeps its own dm id instead of vanishing into an absent entity.
    let resolved = run.resolved();
    assert_eq!(
        resolved.work_aliases,
        [(s.ghost_work, s.not_mine)].into_iter().collect()
    );
    // only the derived merge remains
    assert_eq!(
        resolved.author_aliases,
        [(s.split_extra.oa_id, s.split_keep.oa_id)]
            .into_iter()
            .collect()
    );
    assert!(dm_of(&run.id_map("works"), s.not_mine).is_some());
    assert!(dm_of(&run.id_map("discarded-authors"), s.outsider.oa_id).is_some());
}

#[test]
fn without_registered_names_the_most_works_cluster_owns_the_orcid() {
    let fx = Fixture::new("ledger-no-names");
    let s = &fx.scenario;
    let split = s.split_keep.orcid.unwrap();
    let run = fx.run_with(&[], &[split], None);

    // The other person out-publishes the holder's records, so they keep the ORCID and the
    // holder's records lose it; nothing merges into a one-record cluster.
    let resolved = run.resolved();
    assert!(resolved.author_aliases.is_empty());
    assert_eq!(
        resolved.stripped_orcids,
        [s.split_junk.oa_id, s.split_keep.oa_id, s.split_extra.oa_id]
            .into_iter()
            .collect()
    );
    let derived = run.ledger_json(DERIVED_MANIFEST);
    assert_eq!(derived["registered_names"], false);
    assert_eq!(derived["owner_by"], json!({"most_works": 1}));
    assert_eq!(derived["merges"], json!({}));
    assert_eq!(
        derived["strips"],
        json!({"name_mismatch": 2, "over_work_bound": 1})
    );
    // The pin under that ORCID lands on the record that carries it after resolution.
    let forced = run.ledger_json(FORCED_WORKS);
    assert_eq!(forced["cohort"], 1);
    assert_eq!(
        forced["forced_total"],
        fx.credited_works(&[s.split_alien.oa_id]).len()
    );
}

#[test]
fn a_record_its_holder_strips_is_grouped_with_none_of_theirs() {
    let fx = Fixture::new("ledger-user-strip");
    let s = &fx.scenario;
    let split = s.split_keep.orcid.unwrap();
    let strip = Event::strip(split, s.split_keep.oa_id, "not-mine").curated();
    let run = fx.run(&[strip], &[split]);

    // The record that would keep is not the holder's: the ORCID's other records are grouped
    // without it, so the split-off record holds the ORCID and nothing merges into the stripped one.
    let resolved = run.resolved();
    assert!(resolved.author_aliases.is_empty());
    assert_eq!(
        resolved.stripped_orcids,
        [s.split_alien.oa_id, s.split_junk.oa_id, s.split_keep.oa_id]
            .into_iter()
            .collect()
    );
    let forced = run.ledger_json(FORCED_WORKS);
    assert_eq!(forced["cohort"], 1);
    assert_eq!(
        forced["forced_total"],
        fx.credited_works(&[s.split_extra.oa_id]).len()
    );
}

#[test]
fn to_csv_fails_on_a_dir_without_entity_input() {
    let fixture = Fixture::new("to-csv-no-input");
    let snapshot = fixture.root.0.join("snapshot");
    assert!(run_step("to-csv", fixture.stowage(), snapshot.to_str()).is_err());
}
