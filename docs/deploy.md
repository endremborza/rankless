# Deploy / release flow

One release = five steps, each one command, run in order on the primary data box
(the machine holding `$OA_ROOT` and AWS + worker-fleet ssh access). Stages are thin
make aliases over `uv run -m pyscripts recalc <stage>` (`pyscripts/recalc.py`) for the
data stages; shipping the result (`ship-alpha`, `promote`) and every other
application/box primitive is `uv run -m pyscripts deploy <action>` (`pyscripts/deploy.py`);
pass flags via `ARGS`. Every stage is idempotent — rerunning resumes or verifies.

```
make refresh-data       # data + backend + showcase from the current snapshot/ledger
make commit-artifacts   # commit + push exactly the generated files
make warm-caches        # precompute the response cache across the worker fleet
make ship-alpha         # fresh large alpha box (full setup + DB handoff + smoke)
make promote            # flip alpha to live (DB catch-ups + smoke)
```

`refresh-data` and `warm-caches` take a pipeline lock (`LOCK_PATH` in `pyscripts/recalc.py`):
they share the box's data root and backend, two data pipelines on one box corrupt each other.

## refresh-data

Merges the live box's user DB into the local copy (so the ledger export sees every
accepted claim), then: `make filter extend_csvs` → forced gen-ladder rebuild →
`make types lib_data_generation restart-service homepage_showcase` (`types` writes the env's wire constants for this box's `full` build) → `pyscripts author-names`.

- `make filter` runs `export_user_ledger` (the site DB's events, and the curated ledger's occasion files joined from the external root) and `rankless-rs derive-ledger` (the records the shared ORCIDs imply, merged into the holder's oldest record or stripped of the ORCID, and the paper merges of `rankless_rs/src/work_identity.rs`, each copy-edition record into its twin of the same number when they share an author; `rankless_rs/src/derived_ledger.rs`) into the user-ledger directory (`USER_LEDGER_DIR`). The filter step then resolves the derived records, the curated events and the site's, in that order: the last decision on a record wins. `./target/release/rankless-rs check-ledger $OA_ROOT` prints what the filter step would apply and skip of the ledger in that directory, by kind and reason, without writing or screening anything: the check for a batch of curated lines before a run. A batch that strips a record needs `derive-ledger` rerun on that root first, since the derivation leaves a stripped record out of its ORCID's group; the resolver refuses a derived file that still names one. `derive-ledger` and `extend_csvs` read the external data root ([External data](#external-data)).
- `ARGS="--from-snapshot"` prepends `make to-csv` (a new OpenAlex snapshot landed). The snapshot is fetched beforehand by `make download-snapshot` (`pyscripts/snapshot.py`): it reads OpenAlex's release notes (`RELEASE_NOTES_URL`) and, unless the newest release is complete already, syncs it into `<prefix><release date>` with the prefix from `OA_SNAPSHOT_PREFIX` in the box's `.env`, checks every part against its entity's `manifest.json` and marks the directory complete (`COMPLETE_NAME`); a rerun resumes a torn download. `to-csv` reads the newest release directory under the prefix and refuses one that is not marked complete; `OA_SNAPSHOT`, when set, names one snapshot directory instead (a dev box's nano, a test set, a pinned release). It records the snapshot's name and date beside the entity CSVs (`RECORD_NAME`), and the release manifest takes them from there, so `refresh-data` without `--from-snapshot` refuses a data root whose CSVs carry no record.
- `extend_csvs` places the institutions in the newest GeoNames dump kept under the kept root (`geonames/`), fetching one only when none is kept: `make geonames` beforehand keeps today's, the way `make download-snapshot` brings a new snapshot. It records the dump's date beside the entity CSVs (`pyscripts/geonames.py` `RECORD_NAME`) for the release manifest, so `recalc manifest` refuses entity CSVs `extend_csvs` has not placed.
- `ARGS="--no-db-pull"` skips the DB merge (box without AWS access).
- Stops `rankless-backend` right after the DB pull, before the first data-building goal: the filter step needs the tens of GB a resident backend holds, and `restart-service` at the end brings it back. The pull needs no RAM, so a failed pull leaves the box serving.
- Ends by writing the data-root **stamp** (`$OA_ROOT/stamp`, `<run_id>:<digest>`)
  before restarting the backend — the backend echoes it in `/v1/specs.version`,
  which is what the warm fleet's preflight handshake compares. After any manual
  data surgery: `uv run -m pyscripts fleet stamp` + `make restart-service`.
- Right after the stamp it assembles the **release manifest**,
  `$OA_ROOT/releases/<run_id>.json` (+ latest copy at `releases/release.json`) — one
  release, one machine-readable record: `run_id`/`stamp`/`git_commit`/`rankless_env`,
  the snapshot name+date, the GeoNames dump date, per-source ledger export counts (`export_user_ledger`
  stamps `source: "site"` on every event), applied-by-kind and skipped-by-reason
  aggregates (from `APPLIED_MANIFEST`; event keys stay there), the derived
  identity records by reason (from `DERIVED_MANIFEST`: merges by how the
  ORCID's owner was chosen, or as a cluster its registered name does not
  contradict, strips by why, paper merges of two-edition journals),
  forced-works aggregates (from
  `FORCED_WORKS` — counts only, the wid list of works served
  beyond the standard screens stays private), and per-step
  filter counts derived from the `filter-steps/` id files themselves (8-byte ids,
  so kept = size/8 — no pipeline instrumentation). A pure function over those
  sidecars: `uv run -m pyscripts recalc manifest` re-assembles it after manual
  surgery — re-assembly keeps the run's own `git_commit`, so a later checkout
  cannot relabel finished data. `releases/` is excluded from the push + digest —
  the manifest describes the data rather than being part of it. `smoke`
  (ship-alpha/promote) checks the served `/v1/specs.version` against it: an
  undocumented release is unshippable.
- **Claims sidecar** (releases that run the paper-claim lane):
  `uv run -m pyscripts claims record` writes `releases/<run_id>.claims.json` —
  every submitted claim, whether it landed and what stopped it. A claim that was
  never accepted is never exported, so `APPLIED_MANIFEST` cannot account for it;
  without this the report would show the claims that landed and stay silent about
  the rest. It is written after the stamp, which is why it lives in `releases/`
  (push- and digest-excluded) rather than in the user-ledger directory. `recalc manifest`
  folds its top-level aggregates into the record as `claims_review`; per-claim
  detail stays on the box. Order: write the sidecar, then re-run
  `recalc manifest` + `release-report`.
- `lib_data_generation` then bakes the **release report**,
  `src/lib/assets/data/release-report.json` (`pyscripts/release_report.py`, a pure
  function over the current + previous release manifests): per-entity filter chains
  with public step labels, ledger aggregates (feed names never appear), the
  restored-papers and claims aggregates, deltas vs the previous release. The site
  renders it at `/release` (linked from the home page + footer); it rides
  `commit-artifacts`, so the served report always matches
  the deployed data. Regenerate standalone with
  `uv run -m pyscripts release-report` (`--md` also prints a copy-paste promo
  digest); it warns-and-keeps when the root has no manifest yet.
- **Cohort baseline** (after ship, while the release is served):
  `uv run -m pyscripts cohort-baseline` snapshots each pinned owner's served
  works/citations (one `/v1/orcid/{orcid}` call each) to
  `releases/<run_id>.cohort.json` — the release-over-release baseline for the
  attribution feature. Per-user data; `releases/` never leaves the box. Point
  `COHORT_BE` at another backend serving the same release if the local one is down.
- The ladder force is deliberate and scoped: the generated `rankless_rs/Makefile`
  only tracks `steps/*.rs`, so make cannot see that the data changed under the
  ladder — and after `filter` it always has. Only the ladder subgraph is forced
  (this replaces the old blanket `make -B post-csvs` habit). `build-data` /
  `complete` remain as internal targets for from-scratch builders (bootstrap,
  branch comparison, mega_test).

- A snapshot refresh can add author records that are a country rather than a person; `uv run -m pyscripts country-authors scan` names the ones the blacklist does not decide yet and exits 1 on any, `… review` shows their papers and takes the verdict (see the `author_blacklist.txt` row in `docs/architecture.md`). A verdict is a code change, so it lands with the next code deploy, not with the data.
- `refresh-data` ends with `uv run -m pyscripts author-names`, which lists the served author names written in capitals or carrying a title (`TITLES`; a capital block such as "MR Grever" is initials, as in `derive-ledger`) in `releases/<run_id>.names.tsv`, the release's owners first, then by citations, and prints the owners' rows. Which of them is wrong is a judgement, so nothing changes a name: a fix is a curated `name_author` line, which the next run applies. Whitespace needs no list: `a2_init_atts` writes every name with one space between words.

## External data

Tables the pipeline reads that OpenAlex does not provide live outside the repo, the snapshot and `OA_ROOT`, in two roots per box, each a directory per source: the kept root (`EXTERNAL_KEPT_ROOT`) holds what exists nowhere else, the regen root (`EXTERNAL_REGEN_ROOT`) what the box can fetch or derive again. Nothing under them is checked in or published, and a snapshot update or `make nuke` never touches them. Unset, a root is its default (`DEFAULT_EXTERNAL_KEPT_ROOT`, `DEFAULT_EXTERNAL_REGEN_ROOT`: a dev box).

| root | under it | read by | made by | missing, root set | missing, root unset |
| --- | --- | --- | --- | --- | --- |
| regen | `NAMES_TABLE` | `derive-ledger` (in `make filter`) | `make orcid_summaries`, from `orcid/raw/ORCID_<year>_<month>_summaries.tar.gz` (downloaded if absent; `--dump-dir` keeps the tarball elsewhere) | `make filter` fails | ORCID owners by works alone |
| kept | `enrichment/laureates.csv` | `make extend_csvs` | by hand | `extend_csvs` fails | no laureates |
| kept | `geonames/<date>/` (`pyscripts/geonames.py` `DUMP_NAME`) | `make extend_csvs`, the newest date, named in the release manifest | `make geonames` keeps today's dump; GeoNames serves only the current one | fetched | fetched |
| kept | `ledger/CURATED_DIR/*.jsonl` | `export_user_ledger` (in `make filter`), joined in name order into `CURATED_JSONL` beside the site's `ACTIVE_JSONL`, each file's line count in `SNAPSHOT_MANIFEST` `curated_files`; an event key on two lines stops it | by hand, one file per curation occasion (`<date>-<occasion>.jsonl`), lines in the `ACTIVE_JSONL` shape (`pyscripts/ledger_ids.py` `curated_line`): the site's kinds plus `reassign_paper` and `name_author` | `make filter` fails | no curated events |
| kept | `ledger/CURATED_DIR/OWNER_PINS` | `export_user_ledger` (in `make filter`), added after the site DB's logged-in owners to the exported `OWNER_PINS`, so the filter step rescues them like any pinned owner | by hand, one ORCID per line: people the team pins without a login | no curated pins | no curated pins |
| regen | `metascience/raw/{areas,q-by-year}.csv.gz`, `wiki/raw/oa-to-wiki-authors.csv.gz` | `make extend_csvs` | downloaded from the public bucket on first use | downloaded | downloaded |

The pipeline reads nothing else there (`orcid/public_emails.tsv` in the regen root, the audit files in `enrichment/` and a curated batch waiting in `ledger/pending/` are kept, not read; applying a batch is moving its file into `ledger/CURATED_DIR/`). `ledger/` is its own git repository, since the curated events are private and the rankless repo is public; the push carries it like any other directory. The agent runs live in the kept root too, one dir per run in `runs/` (`pyscripts/explore/runs.py`, [mcp-server.md](mcp-server.md)): private, never served, written by `make deep-explore` and the game-card round on whichever box runs them. So the primary data box sets both roots and holds the first three tables: unset, its release has no laureates, no curated events and ORCID owners by works alone.

A root comes from the environment. Set in the box's environment, every entry point sees it; set in `.env`, only make targets do (`-include .env` + `export`), and a bare `uv run -m pyscripts.<script>` falls back to the default.

Each root is built where its data is made and reaches the data box with `make external-push` (`make external-pull` the other way): rsync of each root to its remote, `EXTERNAL_KEPT_REMOTE` and `EXTERNAL_REGEN_REMOTE` (`host:/path`), additive, never deleting on the far side, and never carrying a `raw/` or a git directory (a repository under a root, the curated ledger, keeps its history where it is committed; the far side gets its files). A box keeps its own downloads; a table built from one (the names table) rides the push like any other.

## commit-artifacts

Commits exactly the pipeline outputs — `rankless_rs/src/gen/`, `src/lib/assets/data/`, and the env's wire constants (`ARTIFACT_PATHS` in `pyscripts/recalc.py`; see [type-generation.md](type-generation.md))
— and pushes. Aborts if anything is already staged (the artifact commit must stay
pure), or if the branch is behind origin. Message: `data artifacts: <run_id>` (the
ledger snapshot run_id when present, else the date). Deploy boxes clone from origin,
so this must precede `ship-alpha`; hand-written changes stay yours to commit.

## warm-caches

Drives the worker fleet declared in `data/warm.toml` (`pyscripts/fleet/`). The
config is machine-local and gitignored — it names this box's ssh peers, paths and
memory-fit bands, so it lives with the other per-machine state under `data/`:

```toml
[fleet]                # min_citations: warm worklist floor, uniform across workers (DEFAULT_MIN_CITATIONS)

[model]                # resource model for preflight + suggest (fleet-wide); keys and defaults are the Model fields
# mem_base_gb: backend startup baseline (full env)
# gb_per_mcut: peak compute GB per M cut_basis per in-flight tree
# headroom_gb: OS + page cache + safety margin

[[worker]]
name = "local"
band = [0.0, 14.0]     # (lo, hi] in millions of cut_basis (pd.cut right-inclusive)
bins = [6.0]           # interior breaks; one fewer than procs
procs = [16, 8]        # client parallelism per size bin

[[worker]]
name = "bolero"
host = "bolero"        # ssh alias; omit for the local worker
repo_dir = "/home/borza/rankless"
data_root = "/home/borza/rankless-data"
band = [14.0, 160.0]
bins = [48.0]
procs = [4, 1]
speed = 0.6            # relative per-proc throughput; suggest's wall-clock lever

[[worker]]
name = "sscub"
host = "sscub-borza"
repo_dir = "/home/borza/rankless"
data_root = "/home/borza/rankless-data"
band = [160.0, inf]    # the top band is open-ended
procs = [1]            # its last bin holds the largest trees: one at a time
```

Design rules: **the cache directory is the state** (a worker's backend serves
already-cached responses instantly, so a crashed run resumes by rerunning the
stage), and **nothing is trusted before the
preflight gate passes**.

`load_config` statically rejects bands that don't tile `(0, inf)` (gap = coverage
failure hours later, overlap = double compute, a bounded top band = trees never
computed) and a top band whose last bin runs more than one tree at a time. The
stage then runs in phases:

1. **prepare** (parallel per worker): pre-checks — clean checkout (the driver
   too: a dirty driver runs code no commit describes while still reporting a
   matching baked commit, so warm-caches mechanically requires
   commit-artifacts first), `.env` agreement (`OA_ROOT`, `RANKLESS_ENV`), disk
   headroom for the push (growth to the primary's size plus its largest pushed
   file — rsync writes each replacement beside the old one and renames, so one
   file is in flight on top — plus a margin; the additive cache seed is not
   counted), RAM ≥ the `[model]` peak estimate for the band's bounded bins — then
   rsync data (`--delete` mirror of the pushed subdirs; per-box dirs excluded)
   - seed the union cache, the driver checkout's search library into the
     worker's (see Search library), `git pull --ff-only`, a frozen dep sync
     (`--no-install-package` for the science-data editable + psycopg2 — workers
     outside the `/mnt/data` sync network can't resolve/build them and don't
     need them; compute then runs `uv run --no-sync`), the backend unit installed
     from the template (`services --profile worker --no-start`, so every box
     carries `BE_MEMORY_MAX` and `BE_MEMORY_SWAP_MAX` whatever unit it was set up
     with), `BACKEND_FLAGS_VAR` set to `TREES_ONLY_FLAG` in the user manager
     (`systemctl --user set-environment`, so the backend's OOM restarts stay
     trees-only), `make restart-service`
     (binaries are per-box: `target-cpu=native`), wait for `/v1/specs` (fast-fails
     if the unit enters `failed`), then post-checks: stamp equality, full data
     manifest digest equality (torn transfers fail here), the unit's
     `MemoryMax` and `MemorySwapMax` both bounded (without them an overrun
     pages the whole box into a livelock instead of an OOM kill of the
     backend), the running backend's command line carrying `TREES_ONLY_FLAG`,
     and the **version
     handshake** — the worker's `/v1/specs.version`
     (`<git commit>|<RANKLESS_ENV>|<stamp>`) must equal the primary's expectation,
     which proves the _running process_ is the right build on the right data (a
     rebuilt-but-still-old-process backend fails here, not silently). The local
     worker skips pull/push but also installs the unit, rebuilds + restarts — `commit-artifacts`
     moves HEAD after `refresh-data` built the running binary, so without a
     restart its own version handshake would fail on every real release.
2. **gate**: all checks print as one table; any failure aborts before any
   compute. `HEAD == origin` is asserted up front (workers pull from origin).
3. **compute** (parallel): banded `cache warm` per worker, cache
   files rsynced back every `SYNC_BACK_S` seconds plus a final pass; the local worker runs
   in-process.
4. **verify**: the disk-only coverage gate — every sampled tree cached on the
   primary root (no requests, so a gap can never trigger an out-of-memory
   compute locally).

However the run ends, the driver then unsets `BACKEND_FLAGS_VAR` and restarts
its own backend with every route (the same happens after a standalone
`prepare`); a remote worker's backend stays trees-only until its user manager
restarts, which is all a worker serves.

The open top bin holds the largest trees, each built by the year walk (see [tree-internals](tree-internals.md)): its peak is one run of years plus the tree so far, which the linear `[model]` does not cover, so the gate leaves it out and the top band belongs on the box with the most RAM.

Flags: `--config <toml>`, `--only <worker>`, `--no-push` (skip the data rsync),
`--gate-only` (just re-check coverage). Single-box primitives stay available as
`make cache-warm / cache-validate-all`, banded
via the cache CLI's flags (the same ones the driver ships per worker):
`ARGS="--min 14 --limit 160 --bins 48 --procs 4,1"` (`--limit` defaults to `inf`, `--min-citations` to `DEFAULT_MIN_CITATIONS`).
`data/warm.toml` is the only place bands are configured — the old `BIG_LIMIT`/
`RL_BINS`/`RL_PROCS` env knobs are gone, and preflight fails any worker whose
`.env` still sets one (exactly those three; other `RL_*` vars belong to the
deploy tooling and stay).

### Fleet helpers (`make fleet-<action>`, i.e. `uv run -m pyscripts fleet <action>`)

- `probe` — per-machine facts: RAM, cores, data-root free space,
  checkout HEAD, backend-unit state, cargo/uv presence. Adding a machine =
  ssh-config alias + checkout + `.env` (`OA_ROOT`, `RANKLESS_ENV`) +
  `make setup-services ARGS="--profile worker --no-start"` (backend unit only;
  the driver starts it after the data push) + cargo/uv; `probe --host <alias>`
  (then with `--repo-dir/--data-root`) checks each step's result.
- `suggest` — drafts a complete `warm.toml`: probes every configured worker,
  pulls the real worklist from the local backend, tiles bands so estimated
  wall-clock is balanced by `speed` and every band fits its box's RAM under
  `[model]`, puts the open top band on the highest-ceiling box, derives
  `bins`/`procs`. Bandless `[[worker]]` stanzas (just
  name/host/paths) are enough as input; paste + hand-tune the output.
- `preflight` — the full check table against the current fleet, changing
  nothing. Run it any time; `warm-caches` enforces the same gate itself.
- `prepare` — converge the fleet to ready and gate, without computing: push
  data + stamp, pull, install the backend unit, rebuild + restart every backend
  (the local one too),
  then re-check. Fixes what `preflight` can only report (stale data/stamp,
  down or stale backends) — but never dirty checkouts, env disagreements, or
  disk/RAM shortfalls, which stay hard failures. Only worth running once the
  primary data is final: before `refresh-data` it would push soon-to-be-stale
  data. `warm-caches` runs the same convergence as its first phase, so
  `prepare` is for bringing boxes up without starting compute (flags:
  `--only <name>`, `--no-push`).
- `stamp` — (re)write `$OA_ROOT/stamp`; needed once on first adoption and after
  manual data surgery (`refresh-data` stamps automatically). Restart the
  backend afterwards so `/v1/specs` serves it.

Recalibrate `[model]` after each real run: read each box's
`systemctl --user show rankless-backend -p MemoryPeak` and fit `gb_per_mcut` =
(peak − base) / (procs × band hi) on the bounded bands; per-band wall-clocks (the drive's
`done in N hours` lines) fit each worker's `speed` — `speed` is the deliberate
manual lever, suggest does not fold per-bin parallelism into its cost split.

## ship-alpha

Guards first: no uncommitted artifact files, `HEAD == origin/<branch>`, the deploy host's user DB holds users (a dev checkout carries only the mega_test fixture — shipping from it would seed production with fixture rows), and `pyscripts/migration_scripts/` is empty (see Code deploys). Then `new_large_alpha` (EC2 instance whose gp3 root volume is provisioned at `VOLUME_IOPS` / `VOLUME_THROUGHPUT_MBS` because an uncached page reads its papers' names and DOIs from disk one by one, so a crawl's page throughput is bounded by the volume; full setup from nothing) which includes the user-DB handoff — live → local → new box, all user tables, unexpired auth sessions included (see [mcp-server.md](mcp-server.md) → Moving the user data between boxes); the new box's tables take this host's schema — plus an observability bootstrap: a detached `ops` tmux session (btop + user-unit journal tail) so later logins just `tmux attach -t ops`. The data root reaches the box through the same push definition the fleet uses (`manifest.push_data`: a `--delete` mirror of everything the digest covers — the user-ledger directory and the `stamp` included — then the tree cache seeded additively), so a box built by either path carries a matching stamp. Ends with smoke checks: frontend root, `/v1/specs`, a slice, one tree response, one MCP `initialize` against `<backend>/mcp` (the unit is up and its host guard admits the domain), the backend port owned by `rankless-server` itself (an `ssh -R` tunnel from another box would answer `/v1/specs` with that box's version — the check reads `ss -lntp`, not the HTTP answer), and the per-FE-worker memory table.

## promote

Refuses on a host whose user DB holds no users or whose tree still holds a catch-up script (same guards as ship-alpha) and on an alpha whose backend port is not owned by its own `rankless-server` (same check as the smoke). Then gated on the release report: the committed report asset's `run_id` must match alpha's served `/v1/specs.version` before anything flips — the report the new live site shows is mechanically the release it serves. Then
`promote_alpha_to_live`: pre-flip DB catch-up (everything users did on live while
alpha baked, merged with claims made on alpha during validation), the ops definition
applied for the live domain (every unit re-rendered, the alpha site conf retired, the
apex redirect added), frontend re-built for the live domain, EIP flip, cert refresh,
then a post-flip final DB merge from the old live box (it keeps running on a fresh
ephemeral IP as a safety net).
Ends with live smoke checks and a reminder: once satisfied, `make kill_dangling`.

Cloudflare keeps the share cards and the static assets on the www host past a flip or a data push, so `make purge_cloudflare` follows one: it purges everything cached for the `MAIN_DOMAIN` zone, with `CLOUDFLARE_API_TOKEN` from `.env` (a token with Zone Read and Cache Purge on that zone).

## The ops definition (`sync_ops_to_{alpha,live}`)

Everything a serving box carries besides its checkout, its frontend build and its data is one ordered list, `OPS_STEPS` in `pyscripts/deploy.py`: host hardening (linger, no oomd kill of `user@`), the share-card age rule, the checkout's venv, the frontend / backend / MCP / status unit templates, certificates (copied from a running public box when the box has none), the nginx site conf for the box's domain (the other public domain's conf retired, the apex redirect when live) and the `ops` tmux session. Each step is idempotent and gated on a `BoxSpec` (domain, frontend worker count, whether the box runs its own backend — read off a running box, given for a fresh one). Three paths apply the same list: `new_*_alpha` on a fresh box (host bootstrap → checkout → ops → frontend → data), `sync_ops_to_{alpha,live}` on a running box (pull, then ops), and `promote` with the live spec before it rebuilds the frontend. `ARGS=--explain` prints the steps in order and stops; `ARGS="--only site"` applies one (`sync_nginx_to_*` is that step alone, without a pull). A re-rendered unit template does not restart what it describes unless the step says so: MCP and status units restart, the frontend's serving slot is left to the next blue/green flip, the backend to `make restart-service`. There is no retrofit path: a box that predates a template change is converged, not patched.

## Code deploys (`sync_fe_to_{alpha,live}`, `sync_data_to_{alpha,live}`)

A frontend deploy (`Transper.update_fe`) pulls the branch, then runs every script under `pyscripts/migration_scripts/` with the box's own venv before the build — the schema is brought up to what the new code expects before that code serves a request; a box without a user DB yet skips the step. That directory is **empty in steady state**. Production code speaks only the current schema (no runtime patching, no version sniffing), so a change that strands an already-deployed DB or data dir ships a stdlib-only idempotent script there for exactly one deploy cycle: the running boxes apply it at their next code deploy, the author runs it once on the primary host's own DB (`uv run -m pyscripts.migration_scripts.<name>`), and the next commit deletes it — `ship-alpha` and `promote` refuse while any script remains, so no catch-up outlives a release. A fresh box never needs one: its tables are created from the primary host's DB at the handoff. Retrofitting something else onto a running box (a new unit, say) is a one-off command from a Python one-liner, not a primitive or make target. Then blue/green: build into the staging slot, restart + probe its workers, point nginx at it, flush the FE cache, stop the other slot. A data deploy (`update_data`) pulls, rebuilds the backend, pushes the data root with `manifest.push_data` and restarts the backend. Both end by syncing the box's venv and restarting the MCP server and worker, which run from the checkout — a data deploy after the backend restart, since the MCP server describes its tools from the running backend's `/v1/columns` when it starts.

### Hotfix on live while main is ahead

`sync_fe_to_live` pulls the box's branch, so once main carries commits that live's backend does not serve (a new endpoint, a changed response shape, a cache layout) it would build a frontend live cannot run. A frontend-only fix then ships from a branch off the live commit: read the box's HEAD (`git -C ~/rankless-deploy rev-parse HEAD` over ssh; the checkout is on `rankless-main`), `git checkout -b live-hotfix <that commit>`, cherry-pick the fix commit(s) from main, push, check the branch out on the box (`git -C ~/rankless-deploy checkout live-hotfix`, the one write outside the primitives, so it is confirmed like any other write to live; a stale local branch of that name has no upstream, so confirm `git status -sb` shows `...origin/live-hotfix` and set it if not), then `make sync_fe_to_live`: it pulls that branch, runs whatever `pyscripts/migration_scripts/` holds at that commit (empty in steady state), builds into the staging slot and flips; backend and data are untouched. The fix must apply at the live commit and must not need anything the live backend lacks, otherwise it is a promote, not a hotfix. The branch is deleted after the next promote, which rebuilds live from main.

## Search library (muwo)

`rankless_server` links its search engine, muwo, as a prebuilt shared library, `libmuwo.so`, made by `make dist` in muwo's own repository, whose source is not public. `rankless_server/src/muwo.rs` binds its C ABI. Every checkout keeps the library in `MUWO_LIB_DIR`, which `.cargo/config.toml` sets relative to the checkout (an environment variable of that name overrides it); `build.rs` links it from there and records the directory as the binary's runpath, so the backend loads the library of the checkout it was built in. `cargo check` needs no library, every build and test of `rankless-server` does.

`make muwo-install` (`pyscripts/muwo.py`), on a machine with the muwo checkout linked at `libs/muwo`, runs `make dist` there and installs the library into its own checkout, refusing one whose `muwo_abi` is not the binding's `ABI`. `make muwo-push` also sends it into the primary data box's checkout, `DATA_BOX_CHECKOUT` (`host:path`, set in the pushing machine's environment). Every other checkout that builds the backend gets the library from the data box's before each build (`muwo.push_lib`): the warm fleet's prepare sends it into each remote worker's checkout, the box deploy's `build_rs` into the box's. Both replace the file by rename, so a running backend keeps the library it mapped and loads the new one at its next start, without a rebuild; the first engine checks the ABI again and logs `search library: muwo <version>`. An ABI change ships with the rankless commit that bumps `ABI`, so the data box pulls that commit before the push. The small alpha's frontend box never builds the backend (its backend is the data box's, through the tunnel), so the push covers it.

muwo's own checks and its benchmark suite (ubemmer's `muwo`, whose `compare` also reports whether any query's results moved) gate a muwo change before a box gets the new library. A change to what an index holds bumps muwo's `MAGIC`; the search cache is keyed by the haystacks only, so the magic is what retires a stale `search-cache/` index, and every box rebuilds each one at its next backend start (`search engine for <etype> … (built)` in the set-up log), which lengthens that start. `RANKLESS_HAYSTACKS_DIR=<dir> rankless-server --trees-only <root>` (`HAYSTACKS_DIR_VAR`) writes each entity type's haystacks, as the suite's datasets hold them, and exits once set up.

## Front door (nginx)

`Transper.setup_nginx` renders the site conf through `render_nginx_conf` (`sync_nginx_to_{alpha,live}` re-renders and restarts; it is the `site` step of the ops definition). The www host sits behind Cloudflare and the API host is DNS-only, answering from the box's address; the conf trusts `CLOUDFLARE_RANGES` for `CF-Connecting-IP`, so every per-client zone keys on the visitor, not the edge. The frontend host gets `pagelimit` (`PAGE_RATE`, burst `PAGE_BURST` per visitor), an in-flight cap on renders (`pageload` `PAGE_CONN_TOTAL` for the whole box, `pageconn` `PAGE_CONN_PER_CLIENT` per visitor, answered 503), a `PAGE_READ_TIMEOUT` `proxy_read_timeout`, retries only on a dead worker (`proxy_next_upstream error invalid_header`, `PAGE_UPSTREAM_TRIES` tries) and FE upstreams rendered with `max_fails=0` so a slow render never marks the pool dead; a `$junk_ua` map returns 429 to user-agent strings no browser has sent in a decade. Hashed build assets (`/_app/immutable/`) have their own location with no page limit, held in `fe-cache` by their immutable `Cache-Control`, so a box without an edge in front (the alpha) or an edge cache miss never spends a visitor's page budget on a page's chunk set. The API host and `/mcp` share `apilimit` (`API_RATE`, burst `API_BURST` per visitor, in `pyscripts/services.py`). The alpha is private (`PrivateSite`): its frontend host asks for HTTP basic credentials, the `user:password` in `ALPHA_AUTH_VAR` on the deploy host, hashed into `ALPHA_HTPASSWD` on the box at every site render and matched as sent by the site conf's limit maps (so the confs are closed to other users), and a browser that does not sign in shows `ALPHA_NOTE`, which points to the live site. Both its hosts answer `robots.txt` with a disallow of everything; the API host and `/mcp` stay open, since the site's own pages fetch the API cross-origin, and the box's own address needs no login, since the MCP server fetches the cards it makes from the frontend host. The login also lifts limits, on both hosts: a request that carries it has no per-visitor limit, so one machine can load the alpha like thousands of visitors, with the caches and the box-wide in-flight cap live's visitors meet; one that also carries `LOADTEST_HEADER` skips those too, for what the box alone can do ([Load tests](#load-tests)). Provisioning also installs a `tmpfiles.d` rule that ages the share-card cache (`CARD_CACHE_DIR`, written by `card-raster.ts`) out at `CARD_CACHE_MAX_AGE`. Directives are asserted in `pyscripts/tests/test_deploy.py`; the rendered file passes `nginx -t` on 1.24 (mount it with a stub upstream file and a self-signed cert into `nginx:1.24-alpine`).

## Load tests

`uv run -m pyscripts stress <phase>` (`pyscripts/stress.py`, whose docstring covers every phase) loads the alpha signed in; `ramore box --config-file ramore-alpha.toml` first gives a fresh box its request log.

- `corpus --start <UTC> --end <UTC> --corpus <file>` writes a window of live's requests from ramore's archive, without the routes that sign in or write (`UNREPLAYED`).
- `replay --corpus <file> --speedup <n> --procs <n>` sends it at n times its pace, `--shard i/n` splitting it over machines that each hold the corpus, the code and `ALPHA_AUTH_VAR`. `--raw` adds `LOADTEST_HEADER`.
- `log --minutes <n>` sums up the drivers' requests from the box's request log by route: upstream times, failures, what nginx shed. It is the measure of a run; a driver's own timings include its queue.
- `make capacity` ramps page renders past the caches to the frontend's ceiling.

A corpus the box has already served hides the disk, so each tier takes its own window. The alpha becomes live, so a run leaves nothing on it: no corpus, no sampler.

## Backups

`uv run -m pyscripts userdb backup --source live` snapshots the running live box's user DB (SQLite online backup — safe against the live WAL writer, transient temp file on the box, nothing durable stays there) into a dated `rankless-YYYYMMDD.sqlite.zst` and additively mirrors its object-store bundles (`MCP_OBJECTS_REL`) into `<dest>/live/` on the machine running the command. Bundles are immutable, so the single growing mirror serves every snapshot: restoring day N = that day's DB + the mirror. Retention: last `--keep-days` (default `DEFAULT_KEEP_DAYS`) daily snapshots, plus every 1st-of-month one permanently. `--source local` backs up the current checkout's `DATA_DIR` instead (no cloud deps needed).

The daily timer installs via `pyscripts/services.py --backup-source live` (renders `deploy/rankless-backup.{service,timer}`, default dest `DEFAULT_BACKUP_DEST`) — run it on an always-on machine that is _not_ the box being backed up (costello). That dest is the data root's `BACKUPS_DIR`, which the data push and its digest exclude, so neither fleet workers nor deploy boxes receive the backups and a new snapshot does not invalidate the stamp. `uv run -m pyscripts objects fsck` is the matching integrity check for the object store.

## Related

- DB movement mechanics + manual `{merge,sync}_db_*` targets: [mcp-server.md](mcp-server.md)
- Backend/frontend/MCP systemd units + machine profiles: `deploy/` templates,
  `pyscripts/services.py` ([mcp-server.md](mcp-server.md) → Deployment)
- EC2 primitives (`new_large_alpha`, `promote_alpha_to_live`, cert and nginx
  plumbing): `pyscripts/deploy.py`
