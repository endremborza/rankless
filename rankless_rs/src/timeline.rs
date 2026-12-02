//! Entity timelines: what an institution's, a country's or a source's page plots over the years and
//! which entities it is drawn beside. Every value sums the years within `half_window` of it before
//! dividing, and none reaches past `LAST_SCORED_YEAR`, the last finished year.

use dmove::ByteFixArrayInterface;
use dmove_macro::ByteFixArrayInterface;
use serde::Serialize;
use wiretypes::wire;

use crate::{
    env_consts::START_YEAR,
    expected::N_YEARS,
    metrics::{steadied, Texts, LAST_SCORED_YEAR, VS_EXPECTED_TEXTS},
};

#[wire]
pub const TIMELINE: TimelineSpec = TimelineSpec {
    half_window: 1,
    evidence: 300.0,
    peer_years: 20,
    peer_blocks: 4,
    n_peers: 3,
};
pub const N_TIMELINE_PEERS: usize = TIMELINE.n_peers;
// The id the site picks the timeline peers' text by.
#[wire]
pub const TIMELINE_PEERS_ID: &str = "timeline_peers";
pub const PEER_DIMS: usize = 2 * TIMELINE.peer_blocks;

pub type YearCounts = [u32; N_YEARS];
pub type YearScores = [f32; N_YEARS];

// The year indices a timeline plots: index 0 stands for an unknown year, and the last is the last
// finished one.
const FIRST_INDEX: usize = 1;
const SHOWN: usize = (LAST_SCORED_YEAR - START_YEAR) as usize + 1;

pub const TIMELINE_VS_EXPECTED_TEXTS: Texts = Texts {
    id: "timeline_vs_expected",
    label: VS_EXPECTED_TEXTS.label,
    header: Some("vs. expected"),
    meaning: "Citations received each year over what papers of the same fields and ages drew that year: 1× is typical, 2× twice that. Each year counts the {timeline_window} years around it, from the first whose papers were expected to draw {timeline_evidence} citations in them.",
    rationale: Some("A year's citations go to the whole body of work, old papers against what old papers still draw, so the line follows how the entity's work is cited, not how much of it is new. Before enough citations are expected, a few papers would swing it."),
};

pub const TIMELINE_PAPER_SHARE_TEXTS: Texts = Texts {
    id: "timeline_paper_share",
    label: "Share of the world's papers",
    header: Some("papers"),
    meaning: "Papers published each year as a share of every indexed paper of that year, counting the {timeline_window} years around it.",
    rationale: None,
};

pub const TIMELINE_HIT_SHARE_TEXTS: Texts = Texts {
    id: "timeline_hit_share",
    label: "Share of the world's hit papers",
    header: Some("hit papers"),
    meaning: "Hit papers published each year as a share of every hit paper of that year, counting the {timeline_window} years around it.",
    rationale: Some("How much of the best-cited work of each year is the entity's: volume and standing in one line, read against every field's own bar."),
};

pub const TIMELINE_PEERS_TEXTS: Texts = Texts {
    id: TIMELINE_PEERS_ID,
    label: "Compared with",
    header: None,
    meaning: "The {timeline_peers} entities whose papers and hit papers ran closest to this one's over the last {timeline_peer_years} finished years: an institution's from its own country, a source's from its peers (the sources cited by the same fields), a country's from every country. An institution's line of citations vs. expected is also drawn beside its country's.",
    rationale: None,
};

#[wire]
#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSpec {
    // A value sums the years within this many of it.
    pub half_window: usize,
    // The expected citations a window needs before its citations vs. expected is plotted; the first
    // year with them opens the timeline.
    pub evidence: f64,
    // Timeline peers ran nearest over this many last finished years, cut into this many blocks.
    pub peer_years: usize,
    pub peer_blocks: usize,
    pub n_peers: usize,
}

// Every indexed year of a timeline root: papers by publication year, and by citing year the
// citations received and what papers of the same fields and ages drew.
#[derive(Debug, ByteFixArrayInterface)]
pub struct TimelineRec {
    pub papers: YearCounts,
    pub citations: YearCounts,
    pub expected: YearScores,
}

// The world's papers and hit papers by publication year, what the shares divide by.
#[derive(Debug, ByteFixArrayInterface)]
pub struct WorldTimeline {
    pub papers: YearCounts,
    pub hits: YearCounts,
}

/// One entity's yearly sums, indexed from `START_YEAR`.
pub struct YearSums<'a> {
    pub rec: &'a TimelineRec,
    pub hits: &'a YearCounts,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimelineMetric {
    VsExpected,
    PaperShare,
    HitShare,
}

impl TimelineMetric {
    pub const ALL: [Self; 3] = [Self::VsExpected, Self::PaperShare, Self::HitShare];

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::VsExpected => &TIMELINE_VS_EXPECTED_TEXTS,
            Self::PaperShare => &TIMELINE_PAPER_SHARE_TEXTS,
            Self::HitShare => &TIMELINE_HIT_SHARE_TEXTS,
        }
    }

    /// The value of every plotted year from index `from` on; a share is a fraction of the world's.
    pub fn values(self, own: &YearSums, world: &WorldTimeline, from: usize) -> Vec<Option<f64>> {
        (from..SHOWN)
            .map(|i| match self {
                Self::VsExpected => {
                    let expected = window(&own.rec.expected, i);
                    (expected >= TIMELINE.evidence)
                        .then(|| window(&own.rec.citations, i) / expected)
                }
                Self::PaperShare => {
                    steadied(window(&own.rec.papers, i), window(&world.papers, i), 0.0)
                }
                Self::HitShare => steadied(window(own.hits, i), window(&world.hits, i), 0.0),
            })
            .collect()
    }
}

/// The first year a timeline plots: the first whose window expects `TIMELINE.evidence` citations,
/// or the first with a paper for an entity that never gets there.
pub fn first_year(rec: &TimelineRec) -> usize {
    (FIRST_INDEX..SHOWN)
        .find(|&i| window(&rec.expected, i) >= TIMELINE.evidence)
        .or_else(|| (FIRST_INDEX..SHOWN).find(|&i| rec.papers[i] > 0))
        .unwrap_or(FIRST_INDEX)
}

/// An entity's place among timeline peers: the logs of its papers and of its hit papers over the
/// last `TIMELINE.peer_years` finished years, summed in `TIMELINE.peer_blocks` blocks.
pub fn peer_embedding(papers: &YearCounts, hits: &YearCounts) -> [f32; PEER_DIMS] {
    let block = TIMELINE.peer_years / TIMELINE.peer_blocks;
    let start = SHOWN - TIMELINE.peer_years;
    std::array::from_fn(|d| {
        let series = if d < TIMELINE.peer_blocks {
            papers
        } else {
            hits
        };
        let from = start + (d % TIMELINE.peer_blocks) * block;
        let sum: u32 = series[from..from + block].iter().sum();
        (sum as f32).ln_1p()
    })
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

    fn rec(papers: u32, citations: u32, expected: f32) -> TimelineRec {
        TimelineRec {
            papers: [papers; N_YEARS],
            citations: [citations; N_YEARS],
            expected: [expected; N_YEARS],
        }
    }

    #[test]
    fn vs_expected_waits_for_enough_expected_citations() {
        let width = (2 * TIMELINE.half_window + 1) as f32;
        let thin = rec(1, 2, TIMELINE.evidence as f32 / width / 2.0);
        assert_eq!(first_year(&thin), FIRST_INDEX);
        let hits = [0; N_YEARS];
        let world = WorldTimeline {
            papers: [10; N_YEARS],
            hits: [1; N_YEARS],
        };
        let own = YearSums {
            rec: &thin,
            hits: &hits,
        };
        let ratios = TimelineMetric::VsExpected.values(&own, &world, FIRST_INDEX);
        assert!(ratios.iter().all(Option::is_none));
        let shares = TimelineMetric::PaperShare.values(&own, &world, FIRST_INDEX);
        assert_eq!(shares.len(), SHOWN - FIRST_INDEX);
        assert!(shares.iter().all(|s| (s.unwrap() - 0.1).abs() < 1e-12));

        let per_year = TIMELINE.evidence as f32 / width;
        let enough = rec(1, 2 * per_year as u32, per_year);
        let own = YearSums {
            rec: &enough,
            hits: &hits,
        };
        let from = first_year(&enough);
        assert_eq!(from, FIRST_INDEX + TIMELINE.half_window);
        let ratios = TimelineMetric::VsExpected.values(&own, &world, from);
        let (last, full) = ratios.split_last().unwrap();
        assert!(full.iter().all(|v| (v.unwrap() - 2.0).abs() < 1e-6));
        assert_eq!(*last, None, "the unfinished year is no part of a window");
    }

    #[test]
    fn peers_embed_by_recent_volume_alone() {
        let mut a = [0u32; N_YEARS];
        a[..SHOWN - TIMELINE.peer_years].fill(1000);
        let quiet = peer_embedding(&a, &a);
        assert!(quiet.iter().all(|&v| v == 0.0));
        a[SHOWN - 1] = 99;
        let late = peer_embedding(&a, &[0; N_YEARS]);
        assert_eq!(late[TIMELINE.peer_blocks - 1], 100f32.ln());
        assert_eq!(late[PEER_DIMS - 1], 0.0);
    }
}
