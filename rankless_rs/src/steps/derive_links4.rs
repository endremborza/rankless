use std::{io, marker::PhantomData, sync::Arc};

use dmove::{
    para_multi_gen_run, BigId, CompactEntity, Entity, LoadedIdMap, MarkedAttribute,
    NamespacedEntity, UnsignedNumber, VarAttBuilder, VariableSizeAttribute, ET, MAA,
};

use crate::{
    common::{
        reverse_id, CitRankLadderMarker, CreditEarnersMarker, EmptyAttributeEntity, HIndexMarker,
        HIndexSinceMarker, HitWorkMarker, MainWorkMarker, NumberedEntity, ScoreEraMarker,
        ScoredPaperCountMarker, TimelineHitsMarker, TimelineMarker, TimelinePeerMarker,
        TopMeanPaperScoreMarker, TotalPaperScoreMarker, WorldCitationsMarker, WorldTimelineMarker,
        NET,
    },
    country_ties::tied_peers,
    expected::N_YEARS,
    gen::{
        a1_entity_mapping::{Authors, Countries, Institutions, Sources, Subfields, Topics, Works},
        a2_init_atts::{InstCountries, WorkYears},
        derive_links2::WorkCitingCounts,
        derive_links3::{
            HitPapers, HitPapersCiteCounts, HitPapersDois, HitPapersNames, HitPapersWids, WorkBars,
        },
    },
    ladder,
    metrics::{
        credit_share, is_hit, paper_score, summarize, top_n, Paper, PaperSetSummary, H_SINCE,
    },
    peers::{self, PeerCalculator},
    steps::{
        a1_entity_mapping::{YearInterface, Years},
        derive_links2::{
            CreditEarner, CreditSharing, EraScores, WorkCreditEarners, ERA_SIZE, MIN_YEAR,
            TIMELINE_ROOTS,
        },
    },
    timeline::{
        peer_embedding, recent_papers, TimelineRec, WorldTimeline, YearCounts,
        N_RANKED_TIMELINE_PEERS, PEER_DIMS,
    },
    CiteCountMarker, NameExtensionMarker, NameMarker, PeerMarker, QuickestBox, QuickestNumbered,
    ReadIter, SemanticIdMarker, Stowage, N_PEERS,
};

fn sorted_hit_papers<E>(
    parc: &(
        Stowage,
        LoadedIdMap<ET<HitPapers>>,
        Box<[ET<WorkCitingCounts>]>,
    ),
) where
    E: MarkedAttribute<MainWorkMarker>,
    MAA<E, MainWorkMarker>: Entity<T = Box<[ET<Works>]>> + NamespacedEntity + VariableSizeAttribute,
{
    let hits = parc
        .0
        .get_entity_interface::<MAA<E, MainWorkMarker>, ReadIter>()
        .map(|e| {
            let mut v: Vec<(ET<HitPapers>, usize)> = e
                .iter()
                .filter_map(|wid| match parc.1 .0.get(&(*wid as BigId)) {
                    Some(hw) => Some((*hw, wid.to_usize())),
                    None => None,
                })
                .collect();
            v.sort_by(|l, r| parc.2[r.1].cmp(&parc.2[l.1]));
            v.into_iter()
                .map(|(hid, _)| hid)
                .collect::<Vec<ET<HitPapers>>>()
                .into_boxed_slice()
        });
    parc.0
        .declare_iter::<VarAttBuilder, _, _, E, HitWorkMarker>(hits, &format!("{}-hits", E::NAME));
}

impl MarkedAttribute<NameMarker> for HitPapers {
    type AttributeEntity = HitPapersNames;
}

impl MarkedAttribute<CiteCountMarker> for HitPapers {
    type AttributeEntity = HitPapersCiteCounts;
}

impl MarkedAttribute<MainWorkMarker> for HitPapers {
    type AttributeEntity = HitPapersWids;
}

impl MarkedAttribute<NameExtensionMarker> for HitPapers {
    type AttributeEntity = EmptyAttributeEntity<String>;
}

impl CreditSharing for HitPapers {}

// The per-work columns a paper is scored from.
struct ScoreCols<'a> {
    bars: &'a [ET<WorkBars>],
    citations: &'a [ET<WorkCitingCounts>],
    years: &'a [ET<Years>],
    credit_earners: &'a [WorkCreditEarners],
}

struct HitPaperPeerCtx {
    pub filter: Vec<bool>,
    cit_counts: Box<[ET<HitPapersCiteCounts>]>,
}

// A timeline root's entities placed by their recent papers and hit papers, searched within a pool
// (an institution's country) when there is one.
struct TimelinePeerCtx<E> {
    basis: Box<[[f32; PEER_DIMS]]>,
    pools: Option<Box<[usize]>>,
    root: PhantomData<fn() -> E>,
}

impl ScoreCols<'_> {
    fn paper(&self, wid: usize, shared_among: Option<CreditEarner>) -> Paper {
        Paper {
            citations: self.citations[wid].to_usize() as u32,
            bar: self.bars[wid],
            year: YearInterface::reverse(self.years[wid]),
            credit_earners: shared_among.map_or(1, |earner| self.credit_earners[wid].count(earner)),
        }
    }
}

impl HitPaperPeerCtx {
    fn new(stowage: &Stowage) -> Self {
        let cit_counts = stowage.get_entity_interface::<HitPapersCiteCounts, QuickestBox>();
        let filter = vec![true; cit_counts.len()];
        Self { filter, cit_counts }
    }

    fn ln_cites(&self, idx: usize) -> f32 {
        (self.cit_counts[idx].to_usize() as f32).max(1.0).ln()
    }
}

impl PeerCalculator for HitPaperPeerCtx {
    type E = HitPapers;
    type EmbBasis = [f32; 1];
    const N_CANDIDATES: usize = 10_000;

    fn get_embedding_basis(&self) -> Box<[Self::EmbBasis]> {
        self.cit_counts
            .iter()
            .map(|c| [c.to_usize() as f32])
            .collect()
    }

    fn pair_distance(&self, a: usize, b: usize) -> f64 {
        (self.ln_cites(a) - self.ln_cites(b)).powi(2) as f64
    }
}

impl<E: NumberedEntity> PeerCalculator for TimelinePeerCtx<E> {
    type E = E;
    type EmbBasis = [f32; PEER_DIMS];
    const N_CANDIDATES: usize = N_RANKED_TIMELINE_PEERS;

    fn get_embedding_basis(&self) -> Box<[Self::EmbBasis]> {
        self.basis.clone()
    }

    fn pair_distance(&self, a: usize, b: usize) -> f64 {
        let (a, b) = (&self.basis[a], &self.basis[b]);
        a.iter().zip(b).map(|(x, y)| f64::from(x - y).powi(2)).sum()
    }

    fn pool_key(&self, ind: usize) -> usize {
        self.pools.as_ref().map_or(0, |p| p[ind])
    }
}

pub fn main(stowage: Stowage) -> io::Result<()> {
    let hit_map = stowage.get_entity_interface::<HitPapers, QuickestNumbered>();
    let wcc = stowage.get_entity_interface::<WorkCitingCounts, QuickestBox>();
    let w_years = stowage.get_entity_interface::<WorkYears, QuickestBox>();
    score_roots(&stowage, &wcc, &w_years);

    let parc = Arc::new((stowage, hit_map, wcc));
    para_multi_gen_run!(sorted_hit_papers, Institutions, Authors, Countries, Sources, Subfields, Topics; parc).last();

    let hit_to_wid = reverse_id::<HitPapers>(&parc.0);
    let wid_to_oa = reverse_id::<Works>(&parc.0);
    let hit_sem_ids = parc
        .0
        .get_entity_interface::<HitPapersDois, ReadIter>()
        .enumerate()
        .map(|(hit, doi)| {
            if doi.is_empty() {
                format!("w{}", wid_to_oa[hit_to_wid[hit].to_usize()])
            } else {
                doi
            }
        });
    parc.0.decsem::<HitPapers, _>(hit_sem_ids);
    let hp_ctx = HitPaperPeerCtx::new(&parc.0);
    let hp_ccounts: Vec<usize> = hp_ctx.cit_counts.iter().map(|c| c.to_usize()).collect();
    peers::compute_peers::<1, N_PEERS, _, _>(&parc.0, &hp_ctx, &hp_ctx.filter, &hp_ccounts);

    // HitPapers has no per-subfield citations, but make_ent_interfaces! requires the marker on every
    // RootInterfaceable entity. Write an all-MAX (no-standing) row per subfield so it loads uniformly.
    parc.0.ditf::<CitRankLadderMarker, HitPapers, _>(
        vec![[u32::MAX; ladder::LADDER_LEN]; Subfields::N],
        "cit-rank-ladder",
    );

    parc.0.write_code()?;
    Ok(())
}

// Every score-based column of every peer root, one `summarize` per entity.
fn score_roots(stowage: &Stowage, citations: &[ET<WorkCitingCounts>], years: &[ET<Years>]) {
    let bars = stowage.get_entity_interface::<WorkBars, QuickestBox>();
    let credit_earners = stowage.get_marked_interface::<Works, CreditEarnersMarker, QuickestBox>();
    let cols = ScoreCols {
        bars: &bars,
        citations,
        years,
        credit_earners: &credit_earners,
    };
    let cols = &cols;
    std::thread::scope(|s| {
        s.spawn(|| score_root::<Authors>(stowage, cols, false));
        s.spawn(|| {
            let hits = score_root::<Institutions>(stowage, cols, true);
            let countries = stowage.get_entity_interface::<InstCountries, QuickestBox>();
            let pools = countries.iter().map(|c| c.to_usize()).collect();
            timeline_root::<Institutions>(stowage, hits, TimelinePeers::Pooled(pools));
        });
        s.spawn(|| {
            let hits = score_root::<Countries>(stowage, cols, true);
            timeline_root::<Countries>(stowage, hits, TimelinePeers::Tied);
        });
        s.spawn(|| {
            let hits = score_root::<Subfields>(stowage, cols, true);
            let peers = stowage.get_marked_interface::<Subfields, PeerMarker, QuickestBox>();
            timeline_root::<Subfields>(stowage, hits, TimelinePeers::Among(peers));
        });
        s.spawn(|| world_timeline(stowage, cols));
        let hits = score_root::<Sources>(stowage, cols, true);
        let peers = stowage.get_marked_interface::<Sources, PeerMarker, QuickestBox>();
        timeline_root::<Sources>(stowage, hits, TimelinePeers::Among(peers));
    });
}

// A root that shares credit gets a total paper score, also by publication year over the era;
// `since` adds the recent h-indices; a root without a Top-N gets no top mean. Returns a timeline
// root's hit papers by publication year, nothing for another root.
fn score_root<E>(stowage: &Stowage, cols: &ScoreCols, since: bool) -> Vec<YearCounts>
where
    E: CreditSharing + MarkedAttribute<MainWorkMarker>,
    MAA<E, MainWorkMarker>: Entity<T = Box<[ET<Works>]>> + NamespacedEntity + VariableSizeAttribute,
{
    let shares_credit = E::SHARED_AMONG.is_some();
    let n = top_n(E::NAME).unwrap_or(0);
    let timeline = TIMELINE_ROOTS.contains(&E::NAME);
    let (mut eras, mut hits): (Vec<EraScores>, Vec<YearCounts>) = (Vec::new(), Vec::new());
    let mut sums: Vec<PaperSetSummary> = Vec::new();
    for ws in stowage.get_entity_interface::<MAA<E, MainWorkMarker>, ReadIter>() {
        let (mut era, mut by_year): ([f64; ERA_SIZE], YearCounts) = ([0.0; ERA_SIZE], [0; N_YEARS]);
        let papers = ws.iter().map(|w| cols.paper(w.to_usize(), E::SHARED_AMONG));
        sums.push(summarize(papers, n, |p, s| {
            let y = YearInterface::parse(p.year).to_usize();
            if let Some(e) = y.checked_sub(MIN_YEAR).and_then(|i| era.get_mut(i)) {
                *e += s * credit_share(p.credit_earners);
            }
            by_year[y] += u32::from(is_hit(s));
        }));
        if shares_credit {
            eras.push(era.map(|e| e as f32));
        }
        if timeline {
            hits.push(by_year);
        }
    }
    if shares_credit {
        stowage.ditf::<ScoreEraMarker, E, _>(eras, "score-era");
    }
    stowage.ditf::<ScoredPaperCountMarker, E, u32>(
        sums.iter().map(|s| s.scored).collect(),
        "scored-paper-count",
    );
    stowage.ditf::<HIndexMarker, E, u32>(sums.iter().map(|s| s.h_index).collect(), "h-index");
    if since {
        stowage.ditf::<HIndexSinceMarker, E, [u32; H_SINCE.len()]>(
            sums.iter().map(|s| s.h_since).collect(),
            "h-index-since",
        );
    }
    if shares_credit {
        stowage.ditf::<TotalPaperScoreMarker, E, f32>(
            sums.iter().map(|s| s.total_score as f32).collect(),
            "total-paper-score",
        );
    }
    if n > 0 {
        stowage.ditf::<TopMeanPaperScoreMarker, E, f32>(
            sums.iter().map(|s| s.top_mean as f32).collect(),
            "top-mean-paper-score",
        );
    }
    hits
}

// A root that picks its timeline peers from its stored peers has as many to pick from.
const _: () = assert!(N_RANKED_TIMELINE_PEERS <= N_PEERS);

// Where a timeline root's peers come from: searched among the entities with a page within each
// one's pool, picked by `COUNTRY_TIES` and output among every country with a
// page, or picked from each entity's stored peers, which match a source's fields where no single
// subfield does and a field's citing fields.
enum TimelinePeers<E: NumberedEntity> {
    Pooled(Box<[usize]>),
    Tied,
    Among(Box<[[NET<E>; N_PEERS]]>),
}

// A timeline root's hit papers by year and its timeline peers.
fn timeline_root<E>(stowage: &Stowage, hits: Vec<YearCounts>, source: TimelinePeers<E>)
where
    E: NumberedEntity + MarkedAttribute<TimelineMarker> + MarkedAttribute<SemanticIdMarker>,
    MAA<E, TimelineMarker>: Entity<T = TimelineRec> + NamespacedEntity + CompactEntity,
    MAA<E, SemanticIdMarker>: Entity<T = String> + NamespacedEntity + VariableSizeAttribute,
{
    let recs = stowage.get_marked_interface::<E, TimelineMarker, QuickestBox>();
    let mut ctx = TimelinePeerCtx::<E> {
        basis: recs
            .iter()
            .zip(&hits)
            .map(|(r, h)| peer_embedding(&r.papers, h))
            .collect(),
        pools: None,
        root: PhantomData,
    };
    let sems = || stowage.get_entity_interface::<MAA<E, SemanticIdMarker>, ReadIter>();
    let peers = match source {
        TimelinePeers::Pooled(pools) => {
            // Pool 0 is an institution without a country, which has none to search within.
            let filter: Vec<bool> = sems()
                .enumerate()
                .map(|(i, sem)| !sem.is_empty() && pools[i] != 0)
                .collect();
            ctx.pools = Some(pools);
            let papers: Vec<u32> = recs.iter().map(|r| r.papers.iter().sum()).collect();
            peers::nearest_peers::<PEER_DIMS, N_RANKED_TIMELINE_PEERS, _, _>(&ctx, &filter, &papers)
        }
        TimelinePeers::Tied => {
            let sems: Vec<String> = sems().collect();
            let has_page: Vec<bool> = sems.iter().map(|s| !s.is_empty()).collect();
            let sizes: Vec<f64> = recs
                .iter()
                .map(|r| f64::from(recent_papers(&r.papers)))
                .collect();
            tied_peers::<N_RANKED_TIMELINE_PEERS>(&sems, &has_page, &sizes, |a, b| {
                ctx.pair_distance(a, b).sqrt()
            })
            .into_iter()
            .map(|row| row.map(NET::<E>::from_usize))
            .collect()
        }
        TimelinePeers::Among(candidates) => peers::nearest_among(&ctx, &candidates),
    };
    stowage.ditf::<TimelinePeerMarker, E, _>(peers, "timeline-peers");
    stowage.ditf::<TimelineHitsMarker, E, _>(hits, "timeline-hits");
}

// The world's papers and hit papers by publication year beside its citations by citing year from
// `derive_links2`, one record on `Years`.
fn world_timeline(stowage: &Stowage, cols: &ScoreCols) {
    let mut world = WorldTimeline {
        papers: [0; N_YEARS],
        citations: stowage.get_marked_interface::<Years, WorldCitationsMarker, QuickestBox>()[0],
        hits: [0; N_YEARS],
    };
    for w in 0..cols.years.len() {
        let p = cols.paper(w, None);
        let y = cols.years[w].to_usize();
        world.papers[y] += 1;
        world.hits[y] += u32::from(paper_score(p.citations, p.bar).is_some_and(is_hit));
    }
    stowage.ditf::<WorldTimelineMarker, Years, _>(vec![world], "world-timeline");
}
