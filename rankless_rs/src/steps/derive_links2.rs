use std::{
    array,
    cmp::Ordering,
    fmt::Debug,
    hash::Hash,
    io,
    iter::Enumerate,
    mem::replace,
    ops::{AddAssign, Range},
    sync::Arc,
};

use dmove::{
    par_join, reverse_prefixed_n, ByteFixArrayInterface, DowncastingBuilder, Entity, FixAttBuilder,
    MarkedAttribute, NamespacedEntity, UnsignedNumber, VarAttBuilder, VarAttIterator,
    VariableSizeAttribute, VattArrPair, ET, MAA,
};
use dmove_macro::ByteFixArrayInterface;
use hashbrown::{HashMap, HashSet};
use tqdm::{Iter, Tqdm};

use crate::{
    common::{
        init_empty_slice, BeS, CitSubfieldsArrayMarker, CitingShareMarker, CreditEarnersMarker,
        ExpectedEraMarker, ExpectedTableMarker, ExpectedTotalMarker, FieldTimelineMarker,
        InstRelMarker, MainWorkMarker, NumberedEntity, QuickAttPair, QuickMap,
        RefSubfieldsArrayMarker, SharedCreditImpactEraMarker, SharedCreditImpactTotalMarker,
        TimelineMarker, Top15AuthorMarker, Top3AffCountryMarker, TopJournalMarker,
        TopNCitingSfMarker, TopNCitingTopicMarker, TopNPaperSfMarker, TopNPaperTopicMarker,
        WorkLoader, WorldCitationsMarker, YearCentroidMarker, YearlyCitationsMarker,
        YearlyPapersMarker, NET,
    },
    expected::{ExpectedTable, N_YEARS},
    gen::{
        a1_entity_mapping::{Authors, Countries, Institutions, Sources, Subfields, Topics, Works},
        a2_init_atts::{
            AuthorshipFilteredAuthor, FilteredAuthorshipInstitutions, InstCountries, SourceYearQs,
            WorkAnyAuthorships, WorkSources, WorkTopics, WorkYears,
        },
        derive_links1::{WorkFilteredAuthors, WorkInstitutions, WorkSubfields, WorksCiting},
    },
    make_interface_struct,
    metrics::{credit_share, dampened_size, mean_of, WORK_SCREEN},
    peers::{compute_career_centroid, SPEC_BETA},
    steps::{
        a1_entity_mapping::{Qs, Years},
        derive_links1::{invert_links_sorted, InvertedMultiLink},
    },
    timeline::{TimelineRec, YearCounts, YearScores},
    CiteCountMarker, QuickestBox, ReadIter, Stowage,
};

pub const N_RELS: usize = 8;
pub const N_AFF_COUNTRIES: usize = 3;
pub const N_TOP_AUTHORS: usize = 25;
// A source-year without a SCImago quartile ranks here, past Q4.
pub const UNRANKED_Q: u8 = Qs::N as u8;
pub const ERA_SIZE: usize = 11;
pub const MAX_YEAR: usize = N_YEARS - 1;
pub const MIN_YEAR: usize = MAX_YEAR - ERA_SIZE + 1;
// Exponent on the entity's own paper count when ranking its top journals: sublinear so journal
// quality leads but a real body of work overtakes a single placement in a higher-quality journal.
pub const JOURNAL_COUNT_BETA: f64 = 0.5;
// The roots whose impact records cover every indexed year, not only the era.
pub const TIMELINE_ROOTS: [&str; 4] = [
    Institutions::NAME,
    Countries::NAME,
    Sources::NAME,
    Subfields::NAME,
];

pub type EraRec = [u32; ERA_SIZE];
pub type EraScores = [f32; ERA_SIZE];
pub type TopNRec<E, const N: usize> = [(u32, NET<E>); N];
pub type TopAffCountriesRec<E> = TopNRec<E, N_AFF_COUNTRIES>;
pub type Top5Rec<E> = TopNRec<E, 5>;
pub type Top8Rec<E> = TopNRec<E, 8>;
pub type TopAuthorsRec<E> = TopNRec<E, N_TOP_AUTHORS>;

type YT = ET<Years>;
type IT = ET<Institutions>;
type TopAffCountriesRelExtender<E, SE> =
    TopNRelExtender<N_AFF_COUNTRIES, E, SE, HashMap<ET<E>, u32>>;
type Top5RelExtender<E, SE> = TopNRelExtender<5, E, SE, HashMap<ET<E>, u32>>;
type Top8RelExtender<E, SE> = TopNRelExtender<8, E, SE, HashMap<ET<E>, u32>>;
type TopAuthorsRelExtender<E, SE> = TopNRelExtender<N_TOP_AUTHORS, E, SE, HashMap<ET<E>, f64>>;

#[derive(Debug, ByteFixArrayInterface)]
pub struct InstRelation {
    pub start: YT,
    pub end: YT,
    pub inst: IT,
    pub papers: u32,
    pub citations: u32,
}

// The whole-credit counterparts are the yearly citations and the expected-era record.
#[derive(Debug, Default, ByteFixArrayInterface)]
pub struct SharedCreditImpactEra {
    pub observed: EraScores,
    pub expected: EraScores,
}

// The whole-credit counterparts are the entity's citations and its expected total.
#[derive(Debug, Clone, Copy, Default, ByteFixArrayInterface)]
pub struct SharedCreditImpactTotal {
    pub observed: f32,
    pub expected: f32,
}

#[derive(Debug, Clone, Copy, Default, ByteFixArrayInterface)]
pub struct WorkCreditEarners {
    pub authorships: u16,
    pub institutions: u16,
    pub countries: u16,
}

struct ExtensionContainer<E: NumberedEntity> {
    paper_subfields: SelfExtender<SfDistRec>,
    citing_subfields: SelfExtender<SfDistRec>,
    top_paper_sfs: Top5RelExtender<Subfields, E>,
    top_paper_topics: Top8RelExtender<Topics, E>,
    top_citing_sfs: Top5RelExtender<Subfields, E>,
    top_citing_topics: Top8RelExtender<Topics, E>,
    top_aff_countries: TopAffCountriesRelExtender<Countries, E>,
    top_journals: Top5RelExtender<Sources, E>,
    top_authors: TopAuthorsRelExtender<Authors, E>,
    rels: Vec<[InstRelation; N_RELS]>,
    rel_map_rec: HashMap<ET<Institutions>, InstRelation>,
    impact: ImpactAcc,
}

// One entity's papers and citations by year and the citations its papers were expected to draw, as
// they accumulate over the year indices from `from` on (every year for a timeline root, the era
// otherwise), with the shared-credit sums of a root that shares credit and a country's papers by
// subfield and publication year (every paper whole in each of its subfields); then the records of
// every entity pushed so far, a country's papers by field as the `field_rows` of `field-timeline`.
// The sums run in f64, since an f32 sum of a large entity's papers stops absorbing the small ones;
// the records are f32.
struct ImpactAcc {
    from: usize,
    papers: Vec<u32>,
    citations: Vec<u32>,
    expected: Vec<f64>,
    expected_total: f64,
    shared_credit: Option<SharedCreditAcc>,
    field_papers: Option<Vec<YearCounts>>,
    scratch: Vec<f32>,
    yearly_papers: Vec<EraRec>,
    yearly_citations: Vec<EraRec>,
    expected_eras: Vec<EraScores>,
    expected_totals: Vec<f32>,
    timelines: Vec<TimelineRec>,
    field_timelines: Vec<YearCounts>,
}

struct SharedCreditAcc {
    observed: Vec<f64>,
    expected: Vec<f64>,
    observed_total: f64,
    expected_total: f64,
    eras: Vec<SharedCreditImpactEra>,
    totals: Vec<SharedCreditImpactTotal>,
}

struct SfDistRec([usize; Subfields::N]); //TODO: usize here should be a smaller number, this should
                                         //be a downcasting instance

pub struct CiteDeriver {
    pub stowage: Stowage,
    // Built by the step that writes the impact records, which the extension containers read.
    pub expected: Option<ExpectedTable>,
    pub credit_earners: Box<[WorkCreditEarners]>,
    pub backends: CDBackends,
    pub journal_vals: Arc<[u32]>,
    pub wcountries: Box<[Box<[ET<Countries>]>]>,
    pub w_top_source: Box<[ET<Sources>]>,
    // Per-subfield field size raised to SPEC_BETA; denominator for specialization-ranked top subfields.
    pub sf_spec_denoms: Arc<[f64; Subfields::N]>,
    // The same divisor dampened by the mean field size, for entities whose per-field counts are small
    // enough that a tiny field's divisor would otherwise dominate the ranking.
    pub sf_spec_denoms_dampened: Arc<[f64; Subfields::N]>,
}

struct SelfExtender<T> {
    vec: Vec<T>,
    rec: T,
}

struct TopNRelExtender<const N: usize, E, SE, Prep>
where
    SE: NumberedEntity,
    E: NumberedEntity,
    Prep: TopPrepper<E>,
{
    vec: Vec<TopNRec<E, N>>,
    prep: Prep,
    seid: NET<SE>,
}

#[derive(Clone, Copy)]
pub enum CreditEarner {
    Authorships,
    Institutions,
    Countries,
}

enum TopSorter {
    Default,
    TopJournal(Arc<[u32]>),
    // Rank subfields by specialization: count / field_size^SPEC_BETA. The held slice is the
    // per-subfield field size already raised to SPEC_BETA, indexed by subfield id.
    Specialization(Arc<[f64; Subfields::N]>),
}

make_interface_struct!(CDBackends,
    wciting > Works;
    year => WorkYears,
    icountry => InstCountries,
    ship_fa => AuthorshipFilteredAuthor;
    wsubfields -> WorkSubfields,
    wtopics -> WorkTopics,
    wsources -> WorkSources,
    winsts -> WorkInstitutions,
    w_aships -> WorkAnyAuthorships,
    fship_insts -> FilteredAuthorshipInstitutions;;
);

// A paper's makers share its credit, each credited its `credit_share`; what only files a paper
// (its journal, fields, topics) is credited with it whole.
pub trait CreditSharing: Entity {
    const SHARED_AMONG: Option<CreditEarner> = None;
}

trait IRelAdder: NumberedEntity + CreditSharing {
    fn get_by_work(wu: usize, bends: &CDBackends, _id: NET<Self>) -> Vec<IT> {
        bends.winsts.get(&wu).unwrap().to_vec()
    }
}

trait TopPrepper<E> {
    type K;
    fn add(&mut self, k: Self::K);
    fn to_v(self) -> Vec<(usize, u32)>;
}

impl Default for SfDistRec {
    fn default() -> Self {
        let arr = [0; Subfields::N];
        Self(arr)
    }
}

impl InstRelation {
    fn new(inst: ET<Institutions>) -> Self {
        Self {
            start: ET::<Years>::MAX,
            end: ET::<Years>::MIN,
            inst,
            papers: 0,
            citations: 0,
        }
    }

    fn update(&mut self, ccount: u32, year: ET<Years>) {
        self.papers += 1;
        self.citations += ccount;
        if year > self.end {
            self.end = year.clone()
        }
        if year < self.start {
            self.start = year
        }
    }
}

impl<T> SelfExtender<T>
where
    T: Default,
{
    fn new() -> Self {
        Self {
            vec: Vec::new(),
            rec: T::default(),
        }
    }

    fn push(&mut self) {
        self.vec
            .push(std::mem::replace(&mut self.rec, T::default()));
    }
}

impl<const N: usize, E, SE, Prep> TopNRelExtender<N, E, SE, Prep>
where
    E: NumberedEntity,
    SE: NumberedEntity,
    Prep: TopPrepper<E> + Default,
{
    fn new() -> Self {
        Self {
            vec: Vec::new(),
            prep: Prep::default(),
            seid: NET::<SE>::default(),
        }
    }

    fn add(&mut self, e: Prep::K) {
        self.prep.add(e)
    }

    fn push(&mut self, seid: NET<SE>, sort_o: TopSorter) {
        let cv = replace(&mut self.prep, Prep::default()).to_v();
        self.push_from_it(cv.into_iter(), seid, sort_o)
    }

    fn push_from_arr<'a, T>(&mut self, arr: &[T], seid: NET<SE>, sort_o: TopSorter)
    where
        T: UnsignedNumber + 'a,
        SE: Entity,
    {
        self.push_from_it(
            arr.iter().map(|e| e.to_usize() as u32).enumerate(),
            seid,
            sort_o,
        );
    }

    fn push_from_it<I>(&mut self, it: I, seid: NET<SE>, sort_o: TopSorter)
    where
        I: Iterator<Item = (usize, u32)>,
    {
        self.seid = seid;
        let mut v: Vec<(usize, u32)> = it.filter(|e| self.filter(e)).collect();
        v.sort_by(|l, r| sort_o.cmp(l, r));
        push_cut::<N, _>(
            v.into_iter()
                .map(|t| (t.1.to_usize() as u32, NET::<E>::from_usize(t.0)))
                .collect(),
            &mut self.vec,
        );
    }

    fn filter<T>(&self, e: &(usize, T)) -> bool {
        if e.0 == 0 {
            return false;
        }
        if (SE::NAME == E::NAME) & (e.0 == self.seid.to_usize()) {
            return false;
        }
        true
    }
}

impl<E> ExtensionContainer<E>
where
    E: NumberedEntity + CreditSharing,
{
    fn new() -> Self {
        Self {
            paper_subfields: SelfExtender::new(),
            citing_subfields: SelfExtender::new(),
            top_paper_sfs: Top5RelExtender::new(),
            top_paper_topics: Top8RelExtender::new(),
            top_citing_sfs: Top5RelExtender::new(),
            top_citing_topics: Top8RelExtender::new(),
            top_aff_countries: TopAffCountriesRelExtender::new(),
            top_journals: Top5RelExtender::new(),
            top_authors: TopAuthorsRelExtender::new(),
            rels: Vec::new(),
            rel_map_rec: HashMap::new(),
            impact: ImpactAcc::new::<E>(),
        }
    }

    fn extend_get_ccount(
        &mut self,
        id: NET<E>,
        wid: &ET<Works>,
        cd: &CiteDeriver,
        year: YT,
    ) -> usize
    where
        E: IRelAdder,
    {
        let bends = &cd.backends;
        let wu = wid.to_usize();
        let sfs = bends.wsubfields.get(&wu).unwrap();
        for sf_id in sfs {
            self.paper_subfields.rec.0[*sf_id as usize].inc();
        }
        let share =
            credit_share(E::SHARED_AMONG.map_or(1, |earner| cd.credit_earners[wu].count(earner)));
        let table = cd.expected.as_ref().expect("the expected-citation table");
        for topic_id in bends.wtopics.get(&wu).unwrap() {
            self.top_paper_topics.add(*topic_id);
        }
        for cid in &cd.wcountries[wu] {
            self.top_aff_countries.add(*cid);
        }
        self.top_journals.add(cd.w_top_source[wu]);
        let wcs = bends.wciting.get(&wu).unwrap();
        let wlen = wcs.len();
        self.impact
            .add_paper(table, sfs, year.to_usize(), share, wlen);
        let coauthships = bends.w_aships.get(&wu).unwrap();
        if WORK_SCREEN.is_team(coauthships.len()) {
            let citations_per_row = wlen as f64 / coauthships.len() as f64;
            for any_ship_id in coauthships {
                let (is_filtered, ship_id) = reverse_prefixed_n(any_ship_id.to_usize());
                if is_filtered {
                    self.top_authors
                        .add((bends.ship_fa[ship_id], citations_per_row));
                }
            }
        }
        for c_wid in wcs {
            let cu = c_wid.to_usize();
            for sf_id in bends.wsubfields.get(&cu).unwrap() {
                self.citing_subfields.rec.0[*sf_id as usize].inc();
            }
            for topic_id in bends.wtopics.get(&cu).unwrap() {
                self.top_citing_topics.add(*topic_id);
            }
            self.impact.add_citation(bends.year[cu].to_usize(), share);
        }
        let o = E::get_by_work(wu, &bends, id);
        for iid in o.into_iter() {
            self.rel_map_rec
                .entry(iid)
                .or_insert_with(|| InstRelation::new(iid))
                .update(wlen as u32, year);
        }
        wcs.len()
    }

    fn push(&mut self, parent_id: NET<E>, cd: &CiteDeriver) {
        let map_base = replace(&mut self.rel_map_rec, HashMap::new());
        let mut rel_vec: Vec<InstRelation> = map_base.into_values().collect();
        rel_vec.sort_by(|l, r| (r.papers, (r.end - r.start)).cmp(&(l.papers, l.end - l.start)));
        push_cut::<N_RELS, InstRelation>(rel_vec, &mut self.rels);
        let sf_denoms = if E::NAME == Authors::NAME {
            &cd.sf_spec_denoms_dampened
        } else {
            &cd.sf_spec_denoms
        };
        let paper_sf_sorter = TopSorter::Specialization(sf_denoms.clone());
        self.top_paper_sfs
            .push_from_arr(&self.paper_subfields.rec.0, parent_id, paper_sf_sorter);
        self.top_citing_sfs.push_from_arr(
            &self.citing_subfields.rec.0,
            parent_id,
            TopSorter::Specialization(cd.sf_spec_denoms.clone()),
        );
        self.top_paper_topics.push(parent_id, TopSorter::Default);
        self.top_citing_topics.push(parent_id, TopSorter::Default);
        self.top_authors.push(parent_id, TopSorter::Default);
        self.top_aff_countries.push(parent_id, TopSorter::Default);
        self.top_journals
            .push(parent_id, TopSorter::TopJournal(cd.journal_vals.clone()));
        self.paper_subfields.push();
        self.citing_subfields.push();
        self.impact.push();
    }

    fn add_iters(self, stowage: &Stowage) {
        let cisu_vec: Vec<[u32; Subfields::N]> = self
            .citing_subfields
            .vec
            .into_iter()
            .map(|e| e.0.map(|v| v as u32))
            .collect();
        let pasu_vec: Vec<[u32; Subfields::N]> = self
            .paper_subfields
            .vec
            .into_iter()
            .map(|e| e.0.map(|v| v as u32))
            .collect();

        stowage.ditf::<CitSubfieldsArrayMarker, E, _>(cisu_vec, "cit-subfields");
        stowage.ditf::<RefSubfieldsArrayMarker, E, _>(pasu_vec, "ref-subfields");
        stowage.ditf::<TopNPaperSfMarker, E, _>(self.top_paper_sfs.vec, "top-paper-subfields");
        stowage.ditf::<TopNCitingSfMarker, E, _>(self.top_citing_sfs.vec, "top-citing-subfields");
        stowage.ditf::<TopNPaperTopicMarker, E, _>(self.top_paper_topics.vec, "top-paper-topics");
        stowage
            .ditf::<TopNCitingTopicMarker, E, _>(self.top_citing_topics.vec, "top-citing-topics");
        stowage.ditf::<Top15AuthorMarker, E, _>(self.top_authors.vec, "top-paper-authors");
        stowage.ditf::<TopJournalMarker, E, _>(self.top_journals.vec, "top-journals");
        stowage.ditf::<Top3AffCountryMarker, E, _>(self.top_aff_countries.vec, "top-aff-countries");
        stowage.ditf::<InstRelMarker, E, _>(self.rels, "rel-insts");
        self.impact.write::<E>(stowage);
    }
}

impl ImpactAcc {
    fn new<E: CreditSharing>() -> Self {
        let from = if TIMELINE_ROOTS.contains(&E::NAME) {
            0
        } else {
            MIN_YEAR
        };
        let span = N_YEARS - from;
        Self {
            from,
            papers: vec![0; span],
            citations: vec![0; span],
            expected: vec![0.0; span],
            expected_total: 0.0,
            shared_credit: E::SHARED_AMONG.is_some().then(|| SharedCreditAcc {
                observed: vec![0.0; span],
                expected: vec![0.0; span],
                observed_total: 0.0,
                expected_total: 0.0,
                eras: Vec::new(),
                totals: Vec::new(),
            }),
            field_papers: (E::NAME == Countries::NAME).then(|| vec![[0; N_YEARS]; Subfields::N]),
            scratch: vec![0.0; span],
            yearly_papers: Vec::new(),
            yearly_citations: Vec::new(),
            expected_eras: Vec::new(),
            expected_totals: Vec::new(),
            timelines: Vec::new(),
            field_timelines: Vec::new(),
        }
    }

    fn add_paper<S: UnsignedNumber>(
        &mut self,
        table: &ExpectedTable,
        sfs: &[S],
        year: usize,
        share: f64,
        citations: usize,
    ) {
        if let Some(n) = year
            .checked_sub(self.from)
            .and_then(|i| self.papers.get_mut(i))
        {
            *n += 1;
        }
        if let Some(f) = &mut self.field_papers {
            for sf in sfs {
                f[sf.to_usize()][year] += 1;
            }
        }
        let all_time = f64::from(table.paper(sfs, year, self.from, &mut self.scratch));
        for (e, &x) in self.expected.iter_mut().zip(&self.scratch) {
            *e += f64::from(x);
        }
        self.expected_total += all_time;
        if let Some(t) = &mut self.shared_credit {
            for (e, &x) in t.expected.iter_mut().zip(&self.scratch) {
                *e += share * f64::from(x);
            }
            t.expected_total += share * all_time;
            t.observed_total += share * citations as f64;
        }
    }

    fn add_citation(&mut self, year: usize, share: f64) {
        if let Some(i) = year.checked_sub(self.from) {
            self.citations[i] += 1;
            if let Some(t) = &mut self.shared_credit {
                t.observed[i] += share;
            }
        }
    }

    fn push(&mut self) {
        let era_at = MIN_YEAR - self.from;
        let counts = |v: &[u32]| -> EraRec { array::from_fn(|i| v[era_at + i]) };
        self.yearly_papers.push(counts(&self.papers));
        self.yearly_citations.push(counts(&self.citations));
        self.expected_eras
            .push(era_scores(&self.expected[era_at..]));
        self.expected_totals
            .push(replace(&mut self.expected_total, 0.0) as f32);
        if let Some(t) = &mut self.shared_credit {
            t.eras.push(SharedCreditImpactEra {
                observed: era_scores(&t.observed[era_at..]),
                expected: era_scores(&t.expected[era_at..]),
            });
            t.totals.push(SharedCreditImpactTotal {
                observed: replace(&mut t.observed_total, 0.0) as f32,
                expected: replace(&mut t.expected_total, 0.0) as f32,
            });
            t.observed.fill(0.0);
            t.expected.fill(0.0);
        }
        if self.from == 0 {
            self.timelines.push(TimelineRec {
                papers: self.papers.as_slice().try_into().unwrap(),
                citations: self.citations.as_slice().try_into().unwrap(),
                expected: array::from_fn(|i| self.expected[i] as f32),
            });
        }
        if let Some(f) = &mut self.field_papers {
            self.field_timelines.extend_from_slice(f);
            f.fill([0; N_YEARS]);
        }
        self.papers.fill(0);
        self.citations.fill(0);
        self.expected.fill(0.0);
    }

    fn write<E: Entity>(self, stowage: &Stowage) {
        stowage.ditf::<YearlyPapersMarker, E, _>(self.yearly_papers, "papers-yearly");
        stowage.ditf::<YearlyCitationsMarker, E, _>(self.yearly_citations, "citations-yearly");
        stowage.ditf::<ExpectedEraMarker, E, _>(self.expected_eras, "expected-era");
        stowage.ditf::<ExpectedTotalMarker, E, _>(self.expected_totals, "expected-total");
        if let Some(t) = self.shared_credit {
            stowage.ditf::<SharedCreditImpactEraMarker, E, _>(t.eras, "shared-credit-impact-era");
            stowage.ditf::<SharedCreditImpactTotalMarker, E, _>(
                t.totals,
                "shared-credit-impact-total",
            );
        }
        if self.from == 0 {
            stowage.ditf::<TimelineMarker, E, _>(self.timelines, "timeline");
        }
        if self.field_papers.is_some() {
            stowage.ditf::<FieldTimelineMarker, E, _>(self.field_timelines, "field-timeline");
        }
    }
}

impl WorkCreditEarners {
    pub fn count(&self, earner: CreditEarner) -> usize {
        usize::from(match earner {
            CreditEarner::Authorships => self.authorships,
            CreditEarner::Institutions => self.institutions,
            CreditEarner::Countries => self.countries,
        })
    }
}

impl CiteDeriver {
    pub(crate) fn new(
        stowage: Stowage,
        w_top_source: Box<[ET<Sources>]>,
        sf_works: &[Box<[ET<Works>]>],
    ) -> Self {
        let astow = Arc::new(stowage);
        let backends = CDBackends::new(astow.clone());
        let wcountries = get_work_countries(&backends);
        let (sf_spec_denoms, sf_spec_denoms_dampened) = compute_sf_spec_denoms(sf_works);

        Self {
            backends,
            stowage: Arc::into_inner(astow).unwrap(),
            expected: None,
            credit_earners: Box::default(),
            journal_vals: init_empty_slice::<Sources, u32>().into(),
            wcountries,
            w_top_source,
            sf_spec_denoms,
            sf_spec_denoms_dampened,
        }
    }

    fn witer<E>(&self) -> Tqdm<Enumerate<VarAttIterator<MAA<E, MainWorkMarker>>>>
    where
        E: MarkedAttribute<MainWorkMarker> + IRelAdder,
        MAA<E, MainWorkMarker>:
            Entity<T = Box<[ET<Works>]>> + NamespacedEntity + VariableSizeAttribute,
    {
        self.stowage
            .get_entity_interface::<MAA<E, MainWorkMarker>, ReadIter>()
            .enumerate()
            .tqdm()
            .desc(Some(E::NAME))
    }

    fn cite_count_read<E>(&self, _: ())
    where
        E: MarkedAttribute<MainWorkMarker> + IRelAdder,
        MAA<E, MainWorkMarker>:
            Entity<T = Box<[ET<Works>]>> + NamespacedEntity + VariableSizeAttribute,
    {
        let mut ext = ExtensionContainer::<E>::new();

        let iter = self.witer::<E>().map(|(i, ws)| {
            let eid = NET::<E>::from_usize(i);
            let sum = ws
                .iter()
                .map(|wid| {
                    let year = self.backends.year[wid.to_usize()];
                    ext.extend_get_ccount(eid, wid, &self, year)
                })
                .sum();
            ext.push(eid, self);
            sum
        });

        add_iter_cc::<E, _>(&self.stowage, iter);
        ext.add_iters(&self.stowage);
    }

    fn cite_count<E>(&self, eworks: Arc<[Box<[ET<Works>]>]>)
    where
        E: NumberedEntity + IRelAdder,
    {
        let mut ext = ExtensionContainer::<E>::new();

        let iter = eworks.iter().enumerate().map(|(i, ws)| {
            let eid = NET::<E>::from_usize(i);
            let sum = ws
                .iter()
                .map(|wid| {
                    let year = self.backends.year[wid.to_usize()];
                    ext.extend_get_ccount(eid, wid, &self, year)
                })
                .sum();
            ext.push(eid, self);
            sum
        });

        add_iter_cc::<E, _>(&self.stowage, iter);
        ext.add_iters(&self.stowage);
    }

    fn author_paths(&self, aworks: Arc<[Box<[ET<Works>]>]>) {
        let mut ext = ExtensionContainer::<Authors>::new();
        let mut source_paths = HashMap::<[ET<Sources>; 2], u32>::new();
        let mut sf_paths = HashMap::<[ET<Subfields>; 2], u32>::new();
        let mut year_centroids: Vec<f32> = Vec::new();

        let iter = aworks.iter().enumerate().map(|(i, ws)| {
            let eid = ET::<Authors>::from_usize(i);
            let mut path_base = HashSet::<ET<Sources>>::new();
            let mut sf_path_base = HashSet::<ET<Subfields>>::new();
            let mut yearly_papers = [0usize; MAX_YEAR + 1];
            let citations = ws
                .iter()
                .map(|wid| {
                    let wu = wid.to_usize();
                    let year = self.backends.year[wu];
                    self.backends
                        .wsources
                        .get(&wu)
                        .unwrap()
                        .iter()
                        .for_each(|e| {
                            path_base.insert(*e);
                        });
                    self.backends
                        .wsubfields
                        .get(&wu)
                        .unwrap()
                        .iter()
                        .for_each(|e| {
                            sf_path_base.insert(*e);
                        });
                    let yi = year.to_usize();
                    if yi <= MAX_YEAR {
                        yearly_papers[yi] += 1;
                    }
                    ext.extend_get_ccount(eid, wid, &self, year)
                })
                .sum();
            ext.push(eid, self);
            add_paths(path_base, &mut source_paths);
            add_paths(sf_path_base, &mut sf_paths);
            year_centroids.push(compute_career_centroid(&yearly_papers).unwrap_or(0.0));
            citations
        });

        add_iter_cc::<Authors, _>(&self.stowage, iter);
        ext.add_iters(&self.stowage);
        self.stowage.add_iter_owned::<FixAttBuilder, _, _>(
            source_paths.into_iter(),
            "source-pairs-by-path",
        );
        self.stowage
            .add_iter_owned::<FixAttBuilder, _, _>(sf_paths.into_iter(), "subfield-pairs-by-path");
        self.stowage
            .ditf::<YearCentroidMarker, Authors, f32>(year_centroids, "year-centroid");
    }

    fn q_ccs(&mut self) {
        let mut q_maps = init_empty_slice::<Qs, HashMap<ET<Works>, usize>>();
        let qy_map = self
            .stowage
            .get_entity_interface::<SourceYearQs, QuickMap>();
        let mut source_stats = init_empty_slice::<Sources, (u32, u8)>();

        let mut source_ext = ExtensionContainer::<Sources>::new();
        let iter = self.witer::<Sources>().map(|(i, ws)| {
            let sid = ET::<Sources>::from_usize(i);
            let mut best_q = UNRANKED_Q;
            let mut counts: Vec<usize> = ws
                .iter()
                .map(|e| {
                    let wind = *e as usize;
                    let year = self.backends.year[wind];
                    let q = *qy_map.get(&(sid, year)).unwrap_or(&0);
                    if (q != 0) & (q < best_q) {
                        best_q = q;
                    }
                    let ccount = source_ext.extend_get_ccount(sid, e, &self, year);
                    q_maps[q as usize].insert(*e, ccount);
                    ccount
                })
                .collect();
            source_ext.push(sid, self);
            counts.sort_unstable();
            let median = *counts.get(counts.len() / 2).unwrap_or(&0) as u32;
            source_stats[i] = (median, best_q);
            counts.into_iter().sum()
        });

        add_iter_cc::<Sources, _>(&self.stowage, iter);
        // Journal quality comes only from the SCImago quartile (matched by ISSN in extend_csvs), not
        // citation/h-index stats: the quartile is immune to the work-count contamination that
        // OpenAlex source-id churn can inject (e.g. SHILAP's id carrying millions of DOAJ works).
        // Sources with no SCImago rank — repositories, aggregators, non-indexed venues — score 0.
        self.journal_vals = source_stats
            .iter()
            .map(|hm| journal_quality(hm.1))
            .collect();

        source_ext.add_iters(&self.stowage);

        self.stowage.add_iter_owned::<FixAttBuilder, _, _>(
            source_stats.into_vec().into_iter(),
            "source-stats",
        );

        self.stowage
            .declare_iter::<DowncastingBuilder, _, _, Qs, CiteCountMarker>(
                q_maps.iter().map(|e| e.values().sum()),
                &format!("qs-cite-count"),
            )
    }
}

// Field size per subfield = works assigned to it (one sequential pass over WorkSubfields, equal to
// the subfield→works inversion length used by peer matching). Returned already raised to SPEC_BETA
// so callers divide raw counts by it directly, plus the mean-dampened variant of the same divisor.
fn compute_sf_spec_denoms(
    sf_works: &[Box<[ET<Works>]>],
) -> (Arc<[f64; Subfields::N]>, Arc<[f64; Subfields::N]>) {
    let size = |s: usize| (sf_works[s].len() as f64).max(1.0);
    let mean_size = mean_of((0..Subfields::N).map(|s| sf_works[s].len() as u32));
    (
        Arc::new(core::array::from_fn(|s| size(s).powf(SPEC_BETA))),
        Arc::new(core::array::from_fn(|s| {
            dampened_size(size(s), mean_size, SPEC_BETA)
        })),
    )
}

impl TopSorter {
    fn cmp<T>(&self, l: &(usize, T), r: &(usize, T)) -> Ordering
    where
        T: UnsignedNumber,
    {
        match self {
            Self::Default => r.1.cmp(&l.1),
            Self::TopJournal(b) => {
                let weight = |id: usize, count: usize| {
                    b[id] as f64 * (count as f64).powf(JOURNAL_COUNT_BETA)
                };
                weight(r.0, r.1.to_usize()).total_cmp(&weight(l.0, l.1.to_usize()))
            }
            Self::Specialization(denom) => {
                let sl = l.1.to_usize() as f64 / denom[l.0];
                let sr = r.1.to_usize() as f64 / denom[r.0];
                sr.total_cmp(&sl)
            }
        }
    }
}

impl<E> TopPrepper<E> for HashMap<E::T, u32>
where
    E: Entity,
    ET<E>: UnsignedNumber,
{
    type K = ET<E>;
    fn add(&mut self, k: Self::K) {
        self.entry(k).or_insert(0).inc();
    }

    fn to_v(self) -> Vec<(usize, u32)> {
        self.iter().map(|e| (e.0.to_usize(), *e.1)).collect()
    }
}

impl<E> TopPrepper<E> for HashMap<E::T, f64>
where
    E: Entity,
    ET<E>: UnsignedNumber,
{
    type K = (ET<E>, f64);
    fn add(&mut self, k: Self::K) {
        self.entry(k.0).or_insert(0.0).add_assign(k.1);
    }

    fn to_v(self) -> Vec<(usize, u32)> {
        self.into_iter()
            .map(|e| (e.0.to_usize(), e.1.round() as u32))
            .collect()
    }
}

impl Default for InstRelation {
    fn default() -> Self {
        Self::new(0)
    }
}

impl CreditSharing for Authors {
    const SHARED_AMONG: Option<CreditEarner> = Some(CreditEarner::Authorships);
}

impl CreditSharing for Institutions {
    const SHARED_AMONG: Option<CreditEarner> = Some(CreditEarner::Institutions);
}

impl CreditSharing for Countries {
    const SHARED_AMONG: Option<CreditEarner> = Some(CreditEarner::Countries);
}

impl CreditSharing for Sources {}

impl CreditSharing for Subfields {}

impl CreditSharing for Topics {}

impl IRelAdder for Sources {}

impl IRelAdder for Subfields {}

impl IRelAdder for Topics {}

impl IRelAdder for Institutions {}

impl IRelAdder for Countries {
    fn get_by_work(wu: usize, bends: &CDBackends, id: ET<Self>) -> Vec<IT> {
        let mut o = Vec::new();
        for iid in bends.winsts.get(&wu).unwrap() {
            if *bends.icountry.get(iid.to_usize()).unwrap() == id {
                o.push(*iid);
            }
        }
        o
    }
}

impl IRelAdder for Authors {
    fn get_by_work(wu: usize, bends: &CDBackends, aid: ET<Self>) -> Vec<IT> {
        let mut o = Vec::new();
        for ship_any in bends.w_aships.get(&wu).unwrap() {
            let (is_filtered, ship_id) = reverse_prefixed_n(ship_any.to_usize());
            if is_filtered {
                if bends.ship_fa[ship_id] == aid {
                    for iid in bends.fship_insts.get(&ship_id).unwrap() {
                        o.push(*iid)
                    }
                }
            }
        }
        o
    }
}

/// The rows of `field-timeline` holding a country's papers in each subfield by publication year, in
/// subfield order.
pub fn field_rows(country: usize) -> Range<usize> {
    country * Subfields::N..(country + 1) * Subfields::N
}

pub fn main(stowage: Stowage) -> io::Result<()> {
    let sqy = stowage.get_entity_interface::<SourceYearQs, QuickMap>();
    let w_sources = stowage.get_entity_interface::<WorkSources, ReadIter>();
    let w_years = stowage.get_entity_interface::<WorkYears, QuickestBox>();

    let a_inverter = InvertedMultiLink::<WorkFilteredAuthors>::from_stowage(&stowage);
    let sf_inverter = InvertedMultiLink::<WorkSubfields>::from_stowage(&stowage);
    let i_inverter = InvertedMultiLink::<WorkInstitutions>::from_stowage(&stowage);

    let w_top_source: Box<[ET<Sources>]> = w_sources
        .enumerate()
        .map(|(i, sources)| {
            let wy = w_years[i];
            let mut best_q = UNRANKED_Q + 1;
            let mut best_s = 0;
            let mut update = |mut q, sid| {
                if q == 0 {
                    q = UNRANKED_Q
                }
                if q < best_q {
                    best_s = sid;
                    best_q = q;
                }
            };
            for sid in sources {
                let q = *sqy.get(&(sid, wy)).unwrap_or(&UNRANKED_Q);
                update(q, sid);
            }
            best_s
        })
        .collect();

    let mut cd = CiteDeriver::new(stowage, w_top_source, &sf_inverter.data);
    let pass = ExpectedTable::build(
        Subfields::N,
        &cd.backends.year,
        |w| cd.backends.wsubfields.get(&w).unwrap(),
        |w| cd.backends.wciting.get(&w).unwrap(),
    );
    let series: Vec<YearScores> = pass.table.series().map(|s| s.try_into().unwrap()).collect();
    cd.stowage
        .ditf::<ExpectedTableMarker, Years, _>(series, "expected-citations");
    cd.stowage
        .ditf::<CitingShareMarker, Subfields, _>(pass.citing_shares.into_vec(), "citing-share");
    cd.stowage
        .ditf::<WorldCitationsMarker, Years, _>(vec![pass.citations], "world-citations");
    cd.expected = Some(pass.table);
    cd.credit_earners = work_credit_earners(&cd.backends, &cd.wcountries);
    cd.stowage
        .declare_iter::<FixAttBuilder, _, _, Works, CreditEarnersMarker>(
            cd.credit_earners.iter().copied(),
            "works-credit-earners",
        );
    let country_works =
        invert_links_sorted::<Works, Countries, _>(cd.wcountries.iter().map(|e| e.clone()), true);
    let cwo_name = "country-works";
    cd.stowage
        .add_barr::<VarAttBuilder, _>(country_works.clone(), cwo_name);

    cd.stowage.declare::<Countries, MainWorkMarker>(cwo_name);

    cd.q_ccs();
    let cd_arc = Arc::new(cd);
    let (a, i, sf) = (
        a_inverter.data.clone(),
        i_inverter.data.clone(),
        sf_inverter.data.clone(),
    );
    par_join!(
        {
            let cd = cd_arc.clone();
            move || cd.author_paths(a)
        },
        {
            let cd = cd_arc.clone();
            move || cd.cite_count::<Institutions>(i)
        },
        {
            let cd = cd_arc.clone();
            move || cd.cite_count::<Countries>(country_works.into())
        },
        {
            let cd = cd_arc.clone();
            move || cd.cite_count::<Subfields>(sf)
        },
        {
            let cd = cd_arc.clone();
            move || cd.cite_count_read::<Topics>(())
        },
    );
    cd_arc.stowage.write_code()?;
    let cd = Arc::into_inner(cd_arc).unwrap();
    let stowage = cd.stowage;
    let interface = stowage.get_entity_interface::<WorksCiting, ReadIter>();
    let wc_name = "work-citing-counts";
    stowage.add_iter_owned::<DowncastingBuilder, _, _>(interface.map(|e| e.len()), &wc_name);
    stowage.declare::<Works, CiteCountMarker>(wc_name);

    a_inverter.stow_as_work_link(&stowage, "author-works");
    i_inverter.stow_as_work_link(&stowage, "institution-works");
    sf_inverter.stow_as_work_link(&stowage, "subfield-works");

    stowage.add_barr::<VarAttBuilder, _>(cd.wcountries, "work-countries");
    stowage.add_barr::<FixAttBuilder, _>(cd.w_top_source, "work-top-source");

    stowage.write_code()?;
    Ok(())
}

// SCImago quartile → journal quality weight. Lower quartile is better; no SCImago rank
// (`UNRANKED_Q`) scores 0 so repositories/aggregators/unranked venues never surface as top
// journals. The spread keeps quality leading, while a substantial per-entity paper count
// (count^JOURNAL_COUNT_BETA in the TopJournal sorter) can still lift a journal a tier when the body
// of work warrants it.
fn journal_quality(best_q: u8) -> u32 {
    match best_q {
        1 => 27,
        2 => 9,
        3 => 3,
        4 => 1,
        _ => 0,
    }
}

fn add_iter_cc<E, I>(stowage: &Stowage, it: I)
where
    E: Entity,
    I: Iterator<Item = usize>,
{
    stowage.declare_iter::<DowncastingBuilder, _, _, E, CiteCountMarker>(
        it,
        &format!("{}-cite-count", E::NAME),
    );
}

// In a work's countries a 0 holds the place of an institution without one, which earns no credit.
fn work_credit_earners(
    cb: &CDBackends,
    wcountries: &[Box<[ET<Countries>]>],
) -> Box<[WorkCreditEarners]> {
    let size = |n: usize| u16::try_from(n).expect("a work's credit earners fit u16");
    wcountries
        .iter()
        .enumerate()
        .map(|(wid, countries)| WorkCreditEarners {
            authorships: size(cb.w_aships.get(&wid).unwrap().len()),
            institutions: size(cb.winsts.get(&wid).unwrap().len()),
            countries: size(countries.iter().filter(|c| c.to_usize() != 0).count()),
        })
        .collect()
}

// The era's values of a yearly series that starts at the era's first year, as stored.
fn era_scores(v: &[f64]) -> EraScores {
    array::from_fn(|i| v[i] as f32)
}

pub fn inc_year(era_rec: &mut EraRec, year: YT) {
    let yi = year.to_usize();
    if (yi >= MIN_YEAR) & (yi <= MAX_YEAR) {
        era_rec[yi - MIN_YEAR] += 1
    }
}

fn push_cut<const C: usize, T>(mut v: Vec<T>, outer: &mut Vec<[T; C]>)
where
    T: Default + Debug,
{
    for _ in v.len()..(C + 1) {
        v.push(T::default());
    }
    v.truncate(C);
    outer.push(v.try_into().unwrap());
}

fn add_paths<T>(path_base: HashSet<T>, paths_map: &mut HashMap<[T; 2], u32>)
where
    T: Eq + Hash + Ord + Copy,
{
    for s1 in path_base.iter() {
        for s2 in path_base.iter() {
            if s1 < s2 {
                let k = [*s1, *s2];
                paths_map.entry(k).or_insert(0).add_assign(1);
            }
        }
    }
}

fn get_work_countries(cb: &CDBackends) -> Box<[Box<[ET<Countries>]>]> {
    (0..Works::N + 1)
        .map(|wid| {
            let mut countries = Vec::new();
            let mid_targets = cb.winsts.get(&wid).unwrap();
            for iid in mid_targets {
                let fw_target = cb.icountry[iid.to_usize()];
                if !countries.contains(&fw_target) {
                    countries.push(fw_target);
                }
            }
            countries.into_boxed_slice()
        })
        .collect()
}
