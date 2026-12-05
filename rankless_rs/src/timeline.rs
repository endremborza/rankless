//! Entity timelines: what an institution's, a country's, a source's or a field's page plots over
//! the years and which entities it is drawn beside or ranked among. Every value sums the years
//! within `half_window` of it before dividing, and none reaches past `LAST_SCORED_YEAR`, the last
//! finished year.

use dmove::ByteFixArrayInterface;
use dmove_macro::ByteFixArrayInterface;
use serde::Serialize;
use wiretypes::wire;

use crate::{
    env_consts::START_YEAR,
    expected::N_YEARS,
    metrics::{Texts, LAST_SCORED_YEAR, VS_EXPECTED_TEXTS},
};

#[wire]
pub const TIMELINE: TimelineSpec = TimelineSpec {
    first_year: 1970,
    open_year: 1990,
    half_window: 1,
    evidence: 300.0,
    hit_evidence: 20.0,
    peer_years: 20,
    peer_blocks: 4,
    n_peers: 3,
    n_ranked_peers: 10,
    distant_peers: 2,
    tie_pull: 1.5,
    tie_size_ratio: 2.0,
    n_fields: 10,
    n_field_lines: 5,
};
pub const N_RANKED_TIMELINE_PEERS: usize = TIMELINE.n_ranked_peers;
// The years a value sums: its own and `TIMELINE.half_window` on either side.
pub const WINDOW_YEARS: usize = 2 * TIMELINE.half_window + 1;
// The id the site picks the timeline peers' text by.
#[wire]
pub const TIMELINE_PEERS_ID: &str = "timeline_peers";
pub const PEER_DIMS: usize = 2 * TIMELINE.peer_blocks;

pub type YearCounts = [u32; N_YEARS];
pub type YearScores = [f32; N_YEARS];

// The year indices a timeline plots: from `TIMELINE.first_year` (index 0 stands for an unknown
// year) to the last finished one.
const FIRST_INDEX: usize = {
    let first = TIMELINE.first_year.saturating_sub(START_YEAR) as usize;
    if first > 1 {
        first
    } else {
        1
    }
};
const SHOWN: usize = (LAST_SCORED_YEAR - START_YEAR) as usize + 1;
// The first of the last `TIMELINE.peer_years` finished years, which pick timeline peers and a
// country's largest fields.
const RECENT_FROM: usize = SHOWN - TIMELINE.peer_years;

// Every timeline text, in the order the methodology lists them.
pub const TIMELINE_TEXTS: [Texts; 14] = [
    TIMELINE_VS_EXPECTED_TEXTS,
    TIMELINE_HIT_RATE_TEXTS,
    TIMELINE_PAPER_SHARE_TEXTS,
    TIMELINE_CITATION_SHARE_TEXTS,
    TIMELINE_HIT_SHARE_TEXTS,
    TIMELINE_PAPERS_TEXTS,
    TIMELINE_CITATIONS_TEXTS,
    TIMELINE_HITS_TEXTS,
    TIMELINE_COUNTRY_PAPER_SHARE_TEXTS,
    TIMELINE_COUNTRY_CITATION_SHARE_TEXTS,
    TIMELINE_COUNTRY_HIT_SHARE_TEXTS,
    TIMELINE_FIELD_SHARE_TEXTS,
    TIMELINE_FIELD_WORLD_SHARE_TEXTS,
    TIMELINE_PEERS_TEXTS,
];

const TIMELINE_VS_EXPECTED_TEXTS: Texts = Texts {
    id: "timeline_vs_expected",
    label: VS_EXPECTED_TEXTS.label,
    header: None,
    meaning: "Citations received each year over what papers of the same fields and ages drew that year: 1× is typical. A year shows once its papers were expected to draw {timeline_evidence} citations.",
    rationale: Some("Old papers count against what old papers still draw, so the line follows how the whole body of work is cited, not how much of it is new."),
};

const TIMELINE_HIT_RATE_TEXTS: Texts = Texts {
    id: "timeline_hit_rate",
    label: "Hit rate",
    header: None,
    meaning: "The share of each year's papers that became hit papers. A year shows once its papers were expected to yield {timeline_hit_evidence} hit papers at the pooled rate of its kind. {timeline_hits_settling}",
    rationale: Some("Ranked, never plotted: the world's own hit rate falls over the latest years, which bends every line but leaves each year's order."),
};

const TIMELINE_PAPER_SHARE_TEXTS: Texts = Texts {
    id: "timeline_paper_share",
    label: "Share of the world's papers",
    header: None,
    meaning: "Papers published each year as a share of every indexed paper of that year. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_CITATION_SHARE_TEXTS: Texts = Texts {
    id: "timeline_citation_share",
    label: "Share of the world's citations",
    header: None,
    meaning: "Citations received each year as a share of every indexed citation made that year. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_HIT_SHARE_TEXTS: Texts = Texts {
    id: "timeline_hit_share",
    label: "Share of the world's hit papers",
    header: None,
    meaning: "Hit papers published each year as a share of every hit paper of that year. {timeline_hit_share_gate} {timeline_hits_settling}",
    rationale: Some("Volume and standing in one line, read against every field's own bar."),
};

const TIMELINE_PAPERS_TEXTS: Texts = Texts {
    id: "timeline_papers",
    label: "Papers",
    header: None,
    meaning: "Ranked by papers published each year, each shown as its share of every indexed paper of that year. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_CITATIONS_TEXTS: Texts = Texts {
    id: "timeline_citations",
    label: "Citations",
    header: None,
    meaning: "Ranked by citations received each year, each shown as its share of every indexed citation made that year. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_HITS_TEXTS: Texts = Texts {
    id: "timeline_hits",
    label: "Hit papers",
    header: None,
    meaning: "Ranked by hit papers published each year, each shown as its share of every hit paper of that year. {timeline_hit_share_gate} {timeline_hits_settling}",
    rationale: TIMELINE_HIT_SHARE_TEXTS.rationale,
};

const TIMELINE_COUNTRY_PAPER_SHARE_TEXTS: Texts = Texts {
    id: "timeline_country_paper_share",
    label: "Share of its country's papers",
    header: None,
    meaning: "Papers published each year as a share of its country's. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_COUNTRY_CITATION_SHARE_TEXTS: Texts = Texts {
    id: "timeline_country_citation_share",
    label: "Share of its country's citations",
    header: None,
    meaning: "Citations received each year as a share of its country's. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_COUNTRY_HIT_SHARE_TEXTS: Texts = Texts {
    id: "timeline_country_hit_share",
    label: "Share of its country's hit papers",
    header: None,
    meaning: "Hit papers published each year as a share of its country's. {timeline_hit_share_gate} {timeline_hits_settling}",
    rationale: None,
};

const TIMELINE_FIELD_SHARE_TEXTS: Texts = Texts {
    id: "timeline_field_share",
    label: "Its papers by field",
    header: None,
    meaning: "The share of its papers in each of its {timeline_fields} largest fields of the last {timeline_peer_years} finished years; a paper in several fields counts in each. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_FIELD_WORLD_SHARE_TEXTS: Texts = Texts {
    id: "timeline_field_world_share",
    label: "Its share of the world's papers by field",
    header: None,
    meaning: "Its papers in each of its {timeline_fields} largest fields as a share of the world's papers in that field. {timeline_uncited}",
    rationale: None,
};

const TIMELINE_PEERS_TEXTS: Texts = Texts {
    id: TIMELINE_PEERS_ID,
    label: "Compared with",
    header: None,
    meaning: "Each year counts the {timeline_window} years around it. The comparisons ran closest in papers and hit papers over the last {timeline_peer_years} finished years: an institution's from its own country, a country's from its neighbours and region first (far smaller ones count less, and the largest countries compare among themselves), then {timeline_distant_peers} from elsewhere, a source's and a field's from their peers. Lines show the nearest {timeline_peers}, ranks {timeline_ranked_peers}, a country's at its rank among every country; an institution's citations vs. expected also shows its country. Lines open on {timeline_open_year} and reach back to {timeline_first_year}.",
    rationale: None,
};

// The views a series offers, the first opened first. A hit rate is only ranked; an institution's
// share of its country's is only drawn, since among its peers, all of that country, it ranks as its
// share of the world's.
const LINES_FIRST: &[TimelineView] = &[TimelineView::Lines, TimelineView::Ranks];
const RANKS_FIRST: &[TimelineView] = &[TimelineView::Ranks, TimelineView::Lines];
const LINES_ONLY: &[TimelineView] = &[TimelineView::Lines];
const RANKS_ONLY: &[TimelineView] = &[TimelineView::Ranks];

// The series each timeline root's page offers, in the order served: the first opens first.
pub const INSTITUTION_TIMELINE: [TimelineSeriesSpec; 8] = {
    use self::{RankScope::Peers, ShareBase::*, TimelineMeasure::*};
    [
        series(TimelineMetric::share(Citations, Country), LINES_ONLY, Peers),
        series(TimelineMetric::share(Papers, Country), LINES_ONLY, Peers),
        series(TimelineMetric::share(Hits, Country), LINES_ONLY, Peers),
        series(TimelineMetric::share(Papers, World), LINES_FIRST, Peers),
        series(TimelineMetric::share(Citations, World), LINES_FIRST, Peers),
        series(TimelineMetric::share(Hits, World), LINES_FIRST, Peers),
        series(TimelineMetric::VS_EXPECTED, LINES_FIRST, Peers),
        series(TimelineMetric::HIT_RATE, RANKS_ONLY, Peers),
    ]
};
pub const COUNTRY_TIMELINE: [TimelineSeriesSpec; 7] = {
    use self::{RankScope::*, TimelineMeasure::*};
    let (world, own) = (ShareBase::World, ShareBase::Country);
    [
        series(TimelineMetric::share(Citations, world), RANKS_FIRST, World),
        series(TimelineMetric::share(Papers, world), RANKS_FIRST, World),
        series(TimelineMetric::share(Hits, world), RANKS_FIRST, World),
        series(TimelineMetric::VS_EXPECTED, LINES_FIRST, World),
        series(TimelineMetric::HIT_RATE, RANKS_ONLY, World),
        series(TimelineMetric::share(Fields, own), LINES_FIRST, Peers),
        series(TimelineMetric::share(Fields, world), LINES_FIRST, Peers),
    ]
};
pub const SOURCE_TIMELINE: [TimelineSeriesSpec; 5] = {
    use self::{RankScope::Peers, ShareBase::World, TimelineMeasure::*};
    [
        series(TimelineMetric::share(Hits, World), LINES_FIRST, Peers),
        series(TimelineMetric::share(Papers, World), LINES_FIRST, Peers),
        series(TimelineMetric::share(Citations, World), LINES_FIRST, Peers),
        series(TimelineMetric::VS_EXPECTED, LINES_FIRST, Peers),
        series(TimelineMetric::HIT_RATE, RANKS_ONLY, Peers),
    ]
};
pub const SUBFIELD_TIMELINE: [TimelineSeriesSpec; 2] = {
    use self::{RankScope::Peers, ShareBase::World, TimelineMeasure::*};
    [
        series(TimelineMetric::share(Papers, World), LINES_FIRST, Peers),
        series(TimelineMetric::share(Citations, World), LINES_FIRST, Peers),
    ]
};

#[wire]
#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSpec {
    // The first year a timeline plots, and the first its line view opens on.
    pub first_year: u16,
    pub open_year: u16,
    // A value sums the years within this many of it.
    pub half_window: usize,
    // The expected citations a window needs before its citations vs. expected is plotted; the first
    // year with them starts the timeline.
    pub evidence: f64,
    // The hit papers a window needs before a hit paper series has a value: expected of its papers at
    // the root's pooled hit rate for the hit rate, counted for a share of hit papers.
    pub hit_evidence: f64,
    // Timeline peers ran nearest over this many last finished years, cut into this many blocks.
    pub peer_years: usize,
    pub peer_blocks: usize,
    // The timeline peers a line view draws, and the ones a rank view orders, which are the ones
    // stored.
    pub n_peers: usize,
    pub n_ranked_peers: usize,
    // A country's ranked timeline peers that share none of its `COUNTRY_TIES`; how much nearer in
    // output (the Euclidean distance between peer embeddings) each unit of closeness sets a
    // country; and how many times smaller than a country a tied one can be and still be pulled in
    // full, a smaller one pulled in proportion to its size.
    pub distant_peers: usize,
    pub tie_pull: f64,
    pub tie_size_ratio: f64,
    // The largest fields a country's papers by field are served for, and the ones a line view
    // draws.
    pub n_fields: usize,
    pub n_field_lines: usize,
}

// Every indexed year of a timeline root: papers by publication year, and by citing year the
// citations received and what papers of the same fields and ages drew.
#[derive(Debug, ByteFixArrayInterface)]
pub struct TimelineRec {
    pub papers: YearCounts,
    pub citations: YearCounts,
    pub expected: YearScores,
}

// The world's papers and hit papers by publication year and its citations by citing year, what the
// world shares divide by.
#[derive(Debug, ByteFixArrayInterface)]
pub struct WorldTimeline {
    pub papers: YearCounts,
    pub citations: YearCounts,
    pub hits: YearCounts,
}

/// One entity's yearly sums, indexed from `START_YEAR`.
pub struct YearSums<'a> {
    pub rec: &'a TimelineRec,
    pub hits: &'a YearCounts,
}

/// What a line's shares and hit rate are read against: the world's records, its country's sums
/// where it has a country, and its root's pooled hit rate.
pub struct TimelineBases<'a> {
    pub world: &'a WorldTimeline,
    pub country: Option<YearSums<'a>>,
    pub pooled_hit_rate: f64,
}

// A measure, and the base a share has; citations vs. expected and the hit rate have none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TimelineMetric {
    pub measure: TimelineMeasure,
    pub base: Option<ShareBase>,
}

// A series a timeline root's page offers: its metric, the views it offers (the first opened first)
// and what its lines are ranked among.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TimelineSeriesSpec {
    pub metric: TimelineMetric,
    pub views: &'static [TimelineView],
    pub rank_scope: RankScope,
}

// A cohort's positive values by plotted year, each year's from the highest: what a line is ranked
// against.
pub struct YearCohort(Vec<Vec<f64>>);

// What a timeline metric reads: citations vs. expected, the hit rate, a share of its base's
// papers, citations or hit papers, or a country's papers in each of its largest fields over its
// base's.
#[wire]
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum TimelineMeasure {
    VsExpected,
    HitRate,
    Papers,
    Citations,
    Hits,
    Fields,
}

// What a share divides by: the world's count, or the line's country's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShareBase {
    World,
    Country,
}

// The picker section a series is listed under: how well the work is cited, how much of it there
// is, or how a country's papers spread over fields.
#[wire]
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum TimelineGroup {
    Efficiency,
    Volume,
    Fields,
}

// How a series is drawn: its lines' values, or their ranks within each year.
#[wire]
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum TimelineView {
    Lines,
    Ranks,
}

// What a series' lines are ranked among: one another, every entity of the root with a page, or
// those of the line's own country.
#[wire]
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum RankScope {
    Peers,
    World,
    Country,
}

impl YearSums<'_> {
    fn counts(&self, measure: TimelineMeasure) -> &YearCounts {
        measure.pick(&self.rec.papers, &self.rec.citations, self.hits)
    }
}

impl WorldTimeline {
    fn counts(&self, measure: TimelineMeasure) -> &YearCounts {
        measure.pick(&self.papers, &self.citations, &self.hits)
    }
}

impl TimelineBases<'_> {
    fn counts(&self, base: ShareBase, measure: TimelineMeasure) -> Option<&YearCounts> {
        match base {
            ShareBase::World => Some(self.world.counts(measure)),
            ShareBase::Country => self.country.as_ref().map(|c| c.counts(measure)),
        }
    }
}

impl TimelineMeasure {
    const fn is_share(self) -> bool {
        matches!(
            self,
            Self::Papers | Self::Citations | Self::Hits | Self::Fields
        )
    }

    // The one of a record's papers, citations and hit papers a share of this measure counts.
    fn pick<T>(self, papers: T, citations: T, hits: T) -> T {
        match self {
            Self::Papers => papers,
            Self::Citations => citations,
            Self::Hits => hits,
            m => unreachable!("{m:?} counts none of a record's"),
        }
    }
}

impl YearCohort {
    /// Every member's values from the plotted year index `from` on.
    pub fn new<M>(from: usize, members: impl IntoIterator<Item = M>) -> Self
    where
        M: IntoIterator<Item = Option<f64>>,
    {
        let mut years = vec![Vec::new(); SHOWN - from];
        for member in members {
            for (year, v) in years.iter_mut().zip(member) {
                year.extend(v.filter(|&v| v > 0.0));
            }
        }
        for year in &mut years {
            year.sort_unstable_by(|a, b| b.total_cmp(a));
        }
        Self(years)
    }

    /// How many members had a positive value each year.
    pub fn sizes(&self) -> Vec<u32> {
        self.0.iter().map(|year| year.len() as u32).collect()
    }

    /// A line's rank each year, 1 the highest, ties sharing the better rank; none where its value
    /// is missing or not positive.
    pub fn ranks(&self, line: &[Option<f64>]) -> Vec<Option<u32>> {
        line.iter()
            .zip(&self.0)
            .map(|(v, year)| {
                v.filter(|&v| v > 0.0)
                    .map(|v| year.partition_point(|&x| x > v) as u32 + 1)
            })
            .collect()
    }
}

impl TimelineMetric {
    const VS_EXPECTED: Self = Self {
        measure: TimelineMeasure::VsExpected,
        base: None,
    };
    const HIT_RATE: Self = Self {
        measure: TimelineMeasure::HitRate,
        base: None,
    };

    const fn share(measure: TimelineMeasure, base: ShareBase) -> Self {
        assert!(
            measure.is_share(),
            "a share counts papers, citations, hit papers or a field's papers"
        );
        Self {
            measure,
            base: Some(base),
        }
    }

    pub const fn group(self) -> TimelineGroup {
        match (self.base, self.measure) {
            (None, _) => TimelineGroup::Efficiency,
            (Some(_), TimelineMeasure::Fields) => TimelineGroup::Fields,
            (Some(_), _) => TimelineGroup::Volume,
        }
    }

    pub fn texts(self) -> &'static Texts {
        use self::{ShareBase::*, TimelineMeasure::*};
        match (self.measure, self.base) {
            (VsExpected, None) => &TIMELINE_VS_EXPECTED_TEXTS,
            (HitRate, None) => &TIMELINE_HIT_RATE_TEXTS,
            (Papers, Some(World)) => &TIMELINE_PAPER_SHARE_TEXTS,
            (Citations, Some(World)) => &TIMELINE_CITATION_SHARE_TEXTS,
            (Hits, Some(World)) => &TIMELINE_HIT_SHARE_TEXTS,
            (Papers, Some(Country)) => &TIMELINE_COUNTRY_PAPER_SHARE_TEXTS,
            (Citations, Some(Country)) => &TIMELINE_COUNTRY_CITATION_SHARE_TEXTS,
            (Hits, Some(Country)) => &TIMELINE_COUNTRY_HIT_SHARE_TEXTS,
            (Fields, Some(Country)) => &TIMELINE_FIELD_SHARE_TEXTS,
            (Fields, Some(World)) => &TIMELINE_FIELD_WORLD_SHARE_TEXTS,
            (m, b) => unreachable!("{m:?} over {b:?}"),
        }
    }

    /// The texts a rank view names the series by: a share of the world's divides every line ranked
    /// by the same count, so it ranks them as what it counts does and is named by that.
    pub fn rank_texts(self) -> &'static Texts {
        use self::{ShareBase::World, TimelineMeasure::*};
        match (self.measure, self.base) {
            (Papers, Some(World)) => &TIMELINE_PAPERS_TEXTS,
            (Citations, Some(World)) => &TIMELINE_CITATIONS_TEXTS,
            (Hits, Some(World)) => &TIMELINE_HITS_TEXTS,
            _ => self.texts(),
        }
    }

    /// The value of every plotted year from index `from` on; a share is a fraction of its base's,
    /// none where the line has no such base, and a share of hit papers opens with the first window
    /// holding `TIMELINE.hit_evidence` of the line's.
    pub fn values(self, own: &YearSums, bases: &TimelineBases, from: usize) -> Vec<Option<f64>> {
        let opens = match self.measure {
            TimelineMeasure::Hits => (from..SHOWN)
                .find(|&i| window(own.hits, i) >= TIMELINE.hit_evidence)
                .unwrap_or(SHOWN),
            _ => from,
        };
        let year = |i: usize| match self.measure {
            TimelineMeasure::VsExpected => {
                let expected = window(&own.rec.expected, i);
                (expected >= TIMELINE.evidence).then(|| window(&own.rec.citations, i) / expected)
            }
            TimelineMeasure::HitRate => {
                let papers = window(&own.rec.papers, i);
                (papers * bases.pooled_hit_rate >= TIMELINE.hit_evidence)
                    .then(|| window(own.hits, i) / papers)
            }
            TimelineMeasure::Fields => unreachable!("a field's line reads `field_values`"),
            m => share(
                own.counts(m),
                bases.counts(self.base.expect("a share's base"), m)?,
                i,
            ),
        };
        (from..SHOWN)
            .map(|i| if i < opens { None } else { year(i) })
            .collect()
    }

    /// A country's papers in one field for every plotted year from index `from` on, over its own
    /// papers or over the world's papers in that field, as the base says.
    pub fn field_values(
        self,
        field: &YearCounts,
        country: &YearCounts,
        world: &YearCounts,
        from: usize,
    ) -> Vec<Option<f64>> {
        let whole = match self.base {
            Some(ShareBase::Country) => country,
            Some(ShareBase::World) => world,
            None => unreachable!("a field share has a base"),
        };
        (from..SHOWN).map(|i| share(field, whole, i)).collect()
    }
}

/// The year index a timeline starts at: the first whose window expects `TIMELINE.evidence`
/// citations, or the first with a paper for an entity that never gets there.
pub fn start_index(rec: &TimelineRec) -> usize {
    (FIRST_INDEX..SHOWN)
        .find(|&i| window(&rec.expected, i) >= TIMELINE.evidence)
        .or_else(|| (FIRST_INDEX..SHOWN).find(|&i| rec.papers[i] > 0))
        .unwrap_or(FIRST_INDEX)
}

/// An entity's place among timeline peers: the logs of its papers and of its hit papers over the
/// last `TIMELINE.peer_years` finished years, summed in `TIMELINE.peer_blocks` blocks.
pub fn peer_embedding(papers: &YearCounts, hits: &YearCounts) -> [f32; PEER_DIMS] {
    let block = TIMELINE.peer_years / TIMELINE.peer_blocks;
    std::array::from_fn(|d| {
        let series = if d < TIMELINE.peer_blocks {
            papers
        } else {
            hits
        };
        let from = RECENT_FROM + (d % TIMELINE.peer_blocks) * block;
        let sum: u32 = series[from..from + block].iter().sum();
        (sum as f32).ln_1p()
    })
}

/// The papers of the last `TIMELINE.peer_years` finished years, what sets a country's size beside
/// its tied peers' and ranks a country's fields.
pub fn recent_papers(papers: &YearCounts) -> u32 {
    papers[RECENT_FROM..SHOWN].iter().sum()
}

/// The `TIMELINE.n_fields` fields of a country's papers by field with the most papers over the
/// last `TIMELINE.peer_years` finished years, largest first; field 0, which stands for none, and a
/// field without papers in those years are left out.
pub fn largest_fields(fields: &[YearCounts]) -> Vec<usize> {
    let mut sized: Vec<(u32, usize)> = fields
        .iter()
        .enumerate()
        .skip(1)
        .map(|(f, years)| (recent_papers(years), f))
        .filter(|&(papers, _)| papers > 0)
        .collect();
    sized.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    sized
        .into_iter()
        .take(TIMELINE.n_fields)
        .map(|(_, f)| f)
        .collect()
}

// The series a root's page offers: `metric` in `views`, its lines ranked among `rank_scope`.
const fn series(
    metric: TimelineMetric,
    views: &'static [TimelineView],
    rank_scope: RankScope,
) -> TimelineSeriesSpec {
    TimelineSeriesSpec {
        metric,
        views,
        rank_scope,
    }
}

// The window of `part` around index `i` as a share of the window of `whole`; none where `whole`'s
// is empty.
fn share(part: &YearCounts, whole: &YearCounts, i: usize) -> Option<f64> {
    let whole = window(whole, i);
    (whole > 0.0).then(|| window(part, i) / whole)
}

// The values within `TIMELINE.half_window` of index `i` among the plotted years, summed.
fn window<T: Copy + Into<f64>>(xs: &[T; N_YEARS], i: usize) -> f64 {
    let lo = i.saturating_sub(TIMELINE.half_window).max(FIRST_INDEX);
    let hi = (i + TIMELINE.half_window + 1).min(SHOWN);
    xs[lo..hi].iter().map(|&x| x.into()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORLD: WorldTimeline = WorldTimeline {
        papers: [10; N_YEARS],
        citations: [40; N_YEARS],
        hits: [1; N_YEARS],
    };

    fn rec(papers: u32, citations: u32, expected: f32) -> TimelineRec {
        TimelineRec {
            papers: [papers; N_YEARS],
            citations: [citations; N_YEARS],
            expected: [expected; N_YEARS],
        }
    }

    fn bases<'a>(world: &'a WorldTimeline, country: Option<YearSums<'a>>) -> TimelineBases<'a> {
        TimelineBases {
            world,
            country,
            pooled_hit_rate: 0.5,
        }
    }

    #[test]
    fn vs_expected_waits_for_enough_expected_citations() {
        let width = WINDOW_YEARS as f32;
        let thin = rec(1, 2, TIMELINE.evidence as f32 / width / 2.0);
        assert_eq!(start_index(&thin), FIRST_INDEX);
        let hits = [0; N_YEARS];
        let own = YearSums {
            rec: &thin,
            hits: &hits,
        };
        let world = bases(&WORLD, None);
        let ratios = TimelineMetric::VS_EXPECTED.values(&own, &world, FIRST_INDEX);
        assert!(ratios.iter().all(Option::is_none));
        let paper_share = TimelineMetric::share(TimelineMeasure::Papers, ShareBase::World);
        let shares = paper_share.values(&own, &world, FIRST_INDEX);
        assert_eq!(shares.len(), SHOWN - FIRST_INDEX);
        assert!(shares.iter().all(|s| (s.unwrap() - 0.1).abs() < 1e-12));

        let per_year = TIMELINE.evidence as f32 / width;
        let enough = rec(1, 2 * per_year as u32, per_year);
        let own = YearSums {
            rec: &enough,
            hits: &hits,
        };
        let from = start_index(&enough);
        assert_eq!(from, FIRST_INDEX + TIMELINE.half_window);
        let ratios = TimelineMetric::VS_EXPECTED.values(&own, &world, from);
        let (last, full) = ratios.split_last().unwrap();
        assert!(full.iter().all(|v| (v.unwrap() - 2.0).abs() < 1e-6));
        assert_eq!(*last, None, "the unfinished year is no part of a window");
    }

    #[test]
    fn a_share_divides_by_its_base() {
        use self::{ShareBase::*, TimelineMeasure::*};
        let (country_rec, country_hits) = (rec(5, 8, 0.0), [40; N_YEARS]);
        let country = YearSums {
            rec: &country_rec,
            hits: &country_hits,
        };
        let (own_rec, own_hits) = (rec(2, 4, 0.0), [20; N_YEARS]);
        let own = YearSums {
            rec: &own_rec,
            hits: &own_hits,
        };
        let (with, without) = (bases(&WORLD, Some(country)), bases(&WORLD, None));
        let first = |m: TimelineMetric, b: &TimelineBases| m.values(&own, b, FIRST_INDEX)[0];
        let share = TimelineMetric::share;
        assert_eq!(first(share(Citations, World), &with), Some(0.1));
        assert_eq!(first(share(Citations, Country), &with), Some(0.5));
        assert_eq!(first(share(Hits, Country), &with), Some(0.5));
        assert_eq!(first(share(Papers, Country), &with), Some(0.4));
        assert_eq!(first(share(Papers, Country), &without), None);
    }

    #[test]
    fn a_hit_share_opens_once_its_window_holds_enough_hit_papers() {
        let b = bases(&WORLD, None);
        let width = WINDOW_YEARS as f64;
        let enough = (TIMELINE.hit_evidence / width).ceil() as u32;
        let r = rec(100, 0, 0.0);
        let shares = |hits: &YearCounts| {
            let own = YearSums { rec: &r, hits };
            TimelineMetric::share(TimelineMeasure::Hits, ShareBase::World).values(
                &own,
                &b,
                FIRST_INDEX,
            )
        };
        assert!(shares(&[enough - 1; N_YEARS]).iter().all(Option::is_none));
        let opens = SHOWN / 2;
        let mut hits = [0; N_YEARS];
        hits[opens - TIMELINE.half_window..].fill(enough);
        hits[SHOWN - 1] = 0;
        let late = shares(&hits);
        let at = |i: usize| late[i - FIRST_INDEX];
        assert_eq!(at(opens - 1), None);
        assert_eq!(at(opens), Some(f64::from(enough)));
        assert!(
            at(SHOWN - 1).is_some(),
            "a thin year after it opens still shows"
        );
    }

    #[test]
    fn a_hit_rate_shows_once_its_papers_were_expected_to_yield_enough_hits() {
        let b = bases(&WORLD, None);
        let width = WINDOW_YEARS as f64;
        let enough = (TIMELINE.hit_evidence / b.pooled_hit_rate / width).ceil() as u32;
        let hits = [1; N_YEARS];
        let rates = |papers: u32| {
            let r = rec(papers, 0, 0.0);
            let own = YearSums {
                rec: &r,
                hits: &hits,
            };
            TimelineMetric::HIT_RATE.values(&own, &b, FIRST_INDEX)
        };
        assert!(rates(enough - 1).iter().all(Option::is_none));
        let full_windows = TIMELINE.half_window..SHOWN - FIRST_INDEX - TIMELINE.half_window;
        let rich = rates(enough);
        for v in &rich[full_windows] {
            assert!(
                (v.unwrap() - 1.0 / f64::from(enough)).abs() < 1e-12,
                "unsteadied"
            );
        }
    }

    #[test]
    fn a_line_ranks_among_its_cohort_s_positive_values() {
        let cohort = YearCohort::new(
            SHOWN - 2,
            [
                vec![Some(3.0), None],
                vec![Some(1.0), Some(2.0)],
                vec![Some(3.0), Some(1.0)],
                vec![Some(0.0), None],
            ],
        );
        assert_eq!(cohort.sizes(), [3, 2]);
        assert_eq!(cohort.ranks(&[Some(3.0), Some(1.0)]), [Some(1), Some(2)]);
        assert_eq!(cohort.ranks(&[Some(1.0), None]), [Some(3), None]);
        assert_eq!(cohort.ranks(&[Some(0.0), Some(5.0)]), [None, Some(1)]);
        assert_eq!(cohort.ranks(&[Some(2.0), Some(1.5)]), [Some(3), Some(2)]);
    }

    #[test]
    fn a_country_s_largest_fields_divide_by_its_papers_or_the_world_s_in_each() {
        let mut fields = vec![[0u32; N_YEARS]; TIMELINE.n_fields + 3];
        fields[0] = [1000; N_YEARS];
        fields[1][..RECENT_FROM].fill(1000);
        for (f, years) in fields.iter_mut().enumerate().skip(2) {
            years.fill(f as u32);
        }
        let largest = largest_fields(&fields);
        let expected: Vec<usize> = (3..fields.len()).rev().collect();
        assert_eq!(largest, expected, "no field 0, none without recent papers");

        let (country, world) = ([16; N_YEARS], [40; N_YEARS]);
        let share = |base| {
            TimelineMetric::share(TimelineMeasure::Fields, base).field_values(
                &fields[4],
                &country,
                &world,
                FIRST_INDEX,
            )
        };
        assert!(share(ShareBase::Country).iter().all(|&v| v == Some(0.25)));
        assert!(share(ShareBase::World).iter().all(|&v| v == Some(0.1)));
    }

    // Each root's series, and whether its timeline peers share one country.
    const ROOTS: [(&[TimelineSeriesSpec], bool); 4] = [
        (&INSTITUTION_TIMELINE, true),
        (&COUNTRY_TIMELINE, false),
        (&SOURCE_TIMELINE, false),
        (&SUBFIELD_TIMELINE, false),
    ];

    #[test]
    fn every_offered_series_has_its_texts() {
        for s in ROOTS.iter().flat_map(|(series, _)| series.iter()) {
            for id in [s.metric.texts().id, s.metric.rank_texts().id] {
                assert!(TIMELINE_TEXTS.iter().any(|t| t.id == id), "{id}");
            }
        }
    }

    // What a series' ranks order its lines by: a share whose base is one count for every line ranked
    // (the world's, or the one country an institution's peers share) orders them as its count does.
    fn ranked_by(s: &TimelineSeriesSpec, one_country: bool) -> TimelineMetric {
        use self::{ShareBase::*, TimelineMeasure::*};
        let common = match (s.metric.measure, s.metric.base) {
            (Fields, Some(base)) => base == Country,
            (_, Some(base)) => base == World || one_country,
            (_, None) => false,
        };
        TimelineMetric {
            base: s.metric.base.filter(|_| !common),
            ..s.metric
        }
    }

    #[test]
    fn no_two_series_of_a_root_rank_alike() {
        for (series, one_country) in ROOTS {
            let ranked: Vec<TimelineMetric> = series
                .iter()
                .filter(|s| s.views.contains(&TimelineView::Ranks))
                .map(|s| ranked_by(s, one_country))
                .collect();
            for (i, a) in ranked.iter().enumerate() {
                assert!(!ranked[i + 1..].contains(a), "{a:?} is ranked twice");
            }
        }
    }

    #[test]
    fn peers_embed_by_recent_volume_alone() {
        let mut a = [0u32; N_YEARS];
        a[..RECENT_FROM].fill(1000);
        let quiet = peer_embedding(&a, &a);
        assert!(quiet.iter().all(|&v| v == 0.0));
        a[SHOWN - 1] = 99;
        let late = peer_embedding(&a, &[0; N_YEARS]);
        assert_eq!(late[TIMELINE.peer_blocks - 1], 100f32.ln());
        assert_eq!(late[PEER_DIMS - 1], 0.0);
    }
}
