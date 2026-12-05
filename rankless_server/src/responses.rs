use std::sync::{Arc, LazyLock};

use dmove::{Entity, ET};
use hashbrown::HashMap;
use serde::{Deserialize, Serialize};
use wiretypes::wire;

use rankless_rs::{
    gen::a2_init_atts::WorkBiblios,
    metrics::Methodology,
    steps::{a1_entity_mapping::RawYear, derive_links2::EraRec},
    timeline::{RankScope, TimelineGroup, TimelineMeasure, TimelineView},
};
use rankless_trees::{
    interfacing::RootColumns,
    io::{EntityAttsForLinks, RunManagerSub, TreeSpecs},
    metrics::{methodology_texts, Cost, ItemTexts, Kind, MetricTexts, Param, ValueType, ERA},
};

use crate::state::TreeRoots;

/// The methodology as the site and the MCP server state it.
#[wire]
pub(crate) static METHODOLOGY: LazyLock<MethodologyOut> = LazyLock::new(|| MethodologyOut {
    constants: &rankless_rs::metrics::METHODOLOGY,
    yearly_counts: ERA,
    texts: methodology_texts(),
});

/// Every root type's trees and the year breaks they filter by.
#[wire]
pub(crate) static TREE_SPECS: LazyLock<TreeSpecs> = LazyLock::new(TreeRoots::get_specs);

#[wire]
#[derive(Serialize, Clone)]
pub(crate) struct SearchResult {
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    #[serde(rename = "oaId")]
    pub oa_id: u64,
    #[serde(rename = "dmId")]
    pub dm_id: usize,
    #[serde(rename = "distinctText", skip_serializing_if = "Option::is_none")]
    pub distinct_text: Option<String>,
    pub papers: u32,
    pub citations: u32,
    // Total (unfiltered) OpenAlex citation count; carried only for authors, omitted otherwise.
    #[serde(rename = "rawCites", skip_serializing_if = "Option::is_none")]
    pub raw_cites: Option<u32>,
}

// One browse-table row: the search result, its 1-based rank in the active cohort ordering, and
// the metric columns the cohort carries, keyed by the metric call (`top_mean`,
// `field_score(oncology)`); a value the root cannot read is absent.
#[wire]
#[derive(Serialize)]
pub(crate) struct TableRow {
    #[serde(flatten)]
    pub sr: SearchResult,
    // None for a pinned entity outside the ranked cohort.
    pub rank: Option<u32>,
    pub values: HashMap<Arc<str>, f64>,
}

// What a `/slice` page carries beside its rows: the size of the cohort the rows are ranked in,
// the size of the ranked set when the ranking is screened, and the metric columns the rows carry
// in display order, keyed the same way as `TableRow.values`.
#[wire]
#[derive(Serialize)]
pub(crate) struct SliceMeta {
    pub total: usize,
    // null unless the ranking is screened, when it is the size of the ranked set.
    pub screened: Option<usize>,
    pub columns: Vec<Arc<str>>,
}

// One `/slice` page: the rows and the meta they are read against.
#[wire]
#[derive(Serialize)]
pub(crate) struct SliceResp {
    pub rows: Vec<TableRow>,
    pub meta: SliceMeta,
}

// One entry of a root's `/v1/columns` registry: a metric declaration with the kind the root gives
// it, derived from the columns the root loaded, so it sits beside the declaration rather than in it.
#[wire]
#[derive(Serialize)]
pub(crate) struct ColumnDecl {
    pub id: &'static str,
    #[serde(flatten)]
    pub texts: MetricTexts,
    pub value: ValueType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param: Option<Param>,
    pub cost: Cost,
    pub kind: Kind,
}

// One root type's registry: the metrics it has, their texts as it shows them, and the metric its
// table is ordered by by default.
#[wire]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RootRegistry {
    pub default_sort: &'static str,
    pub metrics: Vec<ColumnDecl>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct ColumnRegistry {
    pub roots: HashMap<&'static str, RootRegistry>,
}

// The methodology constants, the years with yearly counts and the texts filled from them.
#[wire]
#[derive(Serialize)]
pub(crate) struct MethodologyOut {
    #[serde(flatten)]
    pub constants: &'static Methodology,
    #[serde(rename = "yearlyCounts")]
    pub yearly_counts: (RawYear, RawYear),
    pub texts: Vec<ItemTexts>,
}

// Page-local metric values, one column per requested call keyed by its canonical text, each
// aligned with `ids`.
#[wire]
#[derive(Serialize)]
pub(crate) struct MetricValuesResp {
    pub ids: Vec<usize>,
    pub values: HashMap<Arc<str>, Vec<Option<f64>>>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct UnionSearchResult {
    #[serde(flatten)]
    pub sr: SearchResult,
    #[serde(rename = "rootType")]
    pub root_type: &'static str,
}

#[wire]
#[derive(Serialize, Clone)]
pub(crate) struct SerializableExt {
    #[serde(rename = "startYear")]
    pub start_year: RawYear,
    #[serde(rename = "yearlyPapers")]
    pub yearly_papers: EraRec,
    #[serde(rename = "yearlyCites")]
    pub yearly_cites: EraRec,
    pub relations: RelationGroups,
    #[serde(rename = "authorNetwork")]
    pub author_network: Box<[u8]>,
}

// A timeline root's series in the order its page offers them, every value from `start_year` to
// the last finished year.
#[wire]
#[derive(Serialize)]
pub(crate) struct TimelineResp {
    #[serde(rename = "startYear")]
    pub start_year: RawYear,
    // An institution's country, which its country shares divide by; null for another root and for
    // an institution without one.
    pub country: Option<Arc<str>>,
    pub series: Vec<TimelineSeries>,
}

// One series' lines, named by the methodology text of the same id: the entity's first, then its
// country's beside an institution's citations vs. expected, then its timeline peers, nearest
// first; a country's fields are its largest fields, largest first.
#[wire]
#[derive(Serialize)]
pub(crate) struct TimelineSeries {
    pub id: &'static str,
    // The methodology text a rank view names the series by.
    #[serde(rename = "rankId")]
    pub rank_id: &'static str,
    pub value: ValueType,
    pub measure: TimelineMeasure,
    // The picker section the series is listed under.
    pub group: TimelineGroup,
    // The views the series offers, the first opened first.
    pub views: Vec<TimelineView>,
    // What the lines' ranks are among.
    #[serde(rename = "rankScope")]
    pub rank_scope: RankScope,
    // Whether the first line is the entity itself.
    pub own: bool,
    // How many leading lines a line view draws; a rank view orders every line.
    pub shown: usize,
    // For a world or country rank scope, how many entities had a positive value each plotted year:
    // the ranks' denominators.
    pub cohort: Option<Vec<u32>>,
    pub lines: Vec<TimelineLine>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct TimelineLine {
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    #[serde(rename = "rootType")]
    pub root_type: &'static str,
    pub values: Vec<Option<f64>>,
    // For a world or country rank scope, the line's rank each plotted year among the cohort, 1 the
    // highest; null where it has no positive value, and for a line outside the cohort or another
    // scope.
    pub ranks: Option<Vec<Option<u32>>>,
}

// Hero relations grouped by relation type, keyed by the names the frontend consumes directly (no
// numeric rel-type contract, no client-side regrouping). Built per request from the mmapped top-N
// tables.
#[wire]
#[derive(Serialize, Clone, Default)]
pub(crate) struct RelationGroups {
    #[serde(rename = "paper-fields")]
    pub paper_fields: Vec<PostAttRelatedEntity>,
    #[serde(rename = "citing-fields")]
    pub citing_fields: Vec<PostAttRelatedEntity>,
    #[serde(rename = "paper-topics")]
    pub paper_topics: Vec<PostAttRelatedEntity>,
    #[serde(rename = "citing-topics")]
    pub citing_topics: Vec<PostAttRelatedEntity>,
    #[serde(rename = "collab-nation")]
    pub collab_nation: Vec<PostAttRelatedEntity>,
    #[serde(rename = "paper-journals")]
    pub paper_journals: Vec<PostAttRelatedEntity>,
    #[serde(rename = "paper-authors")]
    pub paper_authors: Vec<PostAttRelatedEntity>,
}

#[wire]
#[derive(Serialize, Clone)]
pub(crate) struct PostAttRelatedEntity {
    pub name: String,
    #[serde(rename = "semanticId")]
    pub semantic_id: String,
    pub etype: String,
    pub score: u32,
    // Shared-paper count between the hero author and this co-author. Only set for the author hero's
    // co-author relation (read from the resident per-author co-authorship lists); omitted otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    // Parent subfield label for topic relations, so the hero can nest topics under their field.
    #[serde(rename = "parentName", skip_serializing_if = "Option::is_none")]
    pub parent_name: Option<String>,
    #[serde(rename = "parentSemanticId", skip_serializing_if = "Option::is_none")]
    pub parent_semantic_id: Option<String>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct ViewResult {
    #[serde(flatten)]
    pub sr: SearchResult,
    #[serde(flatten)]
    pub ext: SerializableExt,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<&'static str, String>>,
    pub similars: Vec<SearchResult>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct TopResult {
    pub name: String,
    pub entities: Vec<SearchResult>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct EntityDescription {
    pub name: String,
    pub count: usize,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct CountsResponse {
    pub entities: Vec<EntityDescription>,
    pub total_citations: u64,
    pub total_works: usize,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PeerSubfieldInfo {
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    #[serde(rename = "dmId")]
    pub dm_id: usize,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PeerEntry {
    //TODO - this should just be another view
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    pub papers: u32,
    pub citations: u32,
    #[serde(rename = "subfieldCitations")]
    pub subfield_citations: Vec<u32>,
    #[serde(rename = "yearlyPapers")]
    pub yearly_papers: EraRec,
    #[serde(rename = "yearlyCites")]
    pub yearly_cites: EraRec,
    #[serde(rename = "startYear")]
    pub start_year: RawYear,
    #[serde(rename = "hIndex", skip_serializing_if = "Option::is_none")]
    pub h_index: Option<u32>,
    #[serde(rename = "yearCentroid", skip_serializing_if = "Option::is_none")]
    pub year_centroid: Option<f32>,
    pub country: Option<Arc<str>>,
}

// The hero's papers per subfield (production side), one entry per nonzero subfield. Lets the hero
// header show a paper count on a field tile pulled in by a top topic that falls outside the top
// paper-fields relation, which only carries the top few.
#[wire]
#[derive(Serialize)]
pub(crate) struct RefSubfieldInfo {
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    pub papers: u32,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct EntityPeersResp {
    #[serde(rename = "topSubfields")]
    pub top_subfields: Vec<PeerSubfieldInfo>,
    #[serde(rename = "refSubfields")]
    pub ref_subfields: Vec<RefSubfieldInfo>,
    pub peers: Vec<PeerEntry>,
    pub hero: PeerEntry,
}

// Per-cohort-entity-type rank-breakpoint table the client caches once per root type and uses to tag
// any citation count with its subfield standing (the standing is computed on the frontend).
#[wire]
#[derive(Serialize)]
pub(crate) struct LadderResp {
    #[serde(rename = "pctBands")]
    pub pct_bands: &'static [f64],
    // One row per subfield dm_id; each cell is the citation threshold for that percentile band, or
    // null when the cohort is too small for it.
    pub ladder: Vec<Vec<Option<u32>>>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct StatsSubfield {
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    #[serde(rename = "dmId")]
    pub dm_id: usize,
    pub citations: u32,
}

// Paper and citation counts inside a year window, clamped to the era that has per-year resolution.
#[wire]
#[derive(Serialize)]
pub(crate) struct YearWindow {
    #[serde(rename = "windowFrom")]
    pub from: RawYear,
    #[serde(rename = "windowTo")]
    pub to: RawYear,
    #[serde(rename = "windowPapers")]
    pub papers: u32,
    #[serde(rename = "windowCitations")]
    pub citations: u32,
    #[serde(rename = "yearlyPapers")]
    pub yearly_papers: Vec<u32>,
    #[serde(rename = "yearlyCites")]
    pub yearly_cites: Vec<u32>,
}

// Flat, agent-friendly aggregate for one entity. `papers`/`citations` are lifetime (indexed)
// totals; per-year resolution exists only for the recent era (`eraFrom`..`eraTo`), so the windowed
// figures are clamped to that span. `topSubfields`/`subfield` are the citing-subfield impact
// profile and are only populated for root types that carry one (authors/institutions/countries/
// sources).
#[wire]
#[derive(Serialize)]
pub(crate) struct StatsResp {
    pub name: Arc<str>,
    #[serde(rename = "semanticId")]
    pub semantic_id: Arc<str>,
    #[serde(rename = "dmId")]
    pub dm_id: usize,
    pub papers: u32,
    pub citations: u32,
    #[serde(rename = "eraFrom")]
    pub era_from: RawYear,
    #[serde(rename = "eraTo")]
    pub era_to: RawYear,
    #[serde(flatten)]
    pub window: YearWindow,
    #[serde(rename = "topSubfields")]
    pub top_subfields: Vec<StatsSubfield>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subfield: Option<StatsSubfield>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct ResolveWorkResp {
    #[serde(rename = "oaId")]
    pub oa_id: u64,
    pub wid: usize,
    pub doi: String,
    pub year: u16,
    pub name: String,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct AuthoredResp {
    pub authored: bool,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct ResolveAuthorResp {
    #[serde(rename = "oaId")]
    pub oa_id: u64,
    #[serde(rename = "dmId")]
    pub dm_id: usize,
    #[serde(rename = "semanticId")]
    pub semantic_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orcid: Option<String>,
    pub name: String,
}

#[wire]
#[derive(Serialize, Clone)]
pub(crate) struct PaperAuthorship {
    pub author: String, //prefixed with filtered/discarded
    pub insts: Vec<usize>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PaperOut {
    pub wid: usize,
    #[serde(rename = "oaId")]
    pub oa_id: u64,
    pub year: u16,
    pub name: String,
    pub doi: String,
    pub citations: u32,
    pub source: usize,
    // Every authorship row of the paper, resolved or not.
    #[serde(rename = "authorCount")]
    pub author_count: u32,
    // The served rows in position order: no unresolved row, and past the team limit only the
    // first rows plus those of the requested authors and of laureates.
    pub authorships: Vec<PaperAuthorship>,
    #[serde(rename = "yearlyCites", skip_serializing_if = "Option::is_none")]
    pub yearly_cites: Option<Box<[u32]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biblio: Option<ET<WorkBiblios>>,
    #[serde(rename = "isHit")]
    pub is_hit: bool,
    // The paper's bar and its paper score; absent for a paper without a score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    #[serde(rename = "hitSemId", skip_serializing_if = "Option::is_none")]
    pub hit_sem_id: Option<String>,
    #[serde(rename = "createdTopic", skip_serializing_if = "Option::is_none")]
    pub created_topic: Option<String>,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PaperAuthorMeta {
    pub prize: u8,
    pub year: u16,
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PaperSetResp {
    pub papers: Vec<PaperOut>,
    #[serde(rename = "entityAtts")]
    #[schemars(with = "rankless_trees::io::EntityAttsForLinksWire")]
    pub entity_atts: EntityAttsForLinks,
    #[serde(rename = "discAuthorNames")]
    pub disc_author_names: HashMap<String, String>,
    #[serde(rename = "authorsMeta")]
    pub authors_meta: HashMap<usize, PaperAuthorMeta>, //only filtered authors
}

#[wire]
#[derive(Serialize)]
pub(crate) struct PaginatedPaperSetResp {
    pub resp: PaperSetResp,
    #[serde(rename = "totalPapers")]
    pub total_papers: usize,
    #[serde(rename = "sliceStart")]
    pub slice_start: usize,
}

#[derive(Deserialize)]
pub(crate) struct BasicQ {
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct WorksQ {
    pub n: Option<usize>,
    // `citations` ranks the full work-set by citation count before paginating, so the first page is
    // the entity's globally most-cited works rather than an arbitrary document-order slice.
    pub sort: Option<String>,
}

// The cohort's ordering (a metric call) and its narrowing (a `where` expression), plus the pins.
#[derive(Deserialize)]
pub(crate) struct SliceQ {
    pub sort: Option<String>,
    pub r#where: Option<String>,
    pub pin: Option<String>,
}

// `ids` is comma-separated, `metrics` a comma-separated list of metric calls.
#[derive(Deserialize)]
pub(crate) struct MetricValuesQ {
    pub ids: String,
    pub metrics: String,
}

#[derive(Deserialize)]
pub(crate) struct WhereQ {
    pub q: String,
}

#[derive(Deserialize)]
pub(crate) struct StatsQ {
    pub year_from: Option<u16>,
    pub year_to: Option<u16>,
    pub subfield: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ResolveWorkQ {
    pub wid: Option<usize>,
    pub oa_id: Option<u64>,
    pub doi: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ResolveAuthorQ {
    pub semantic_id: Option<String>,
    pub orcid: Option<String>,
    pub oa_id: Option<u64>,
    pub dm_id: Option<usize>,
}

#[derive(Deserialize)]
pub(crate) struct AuthoredQ {
    pub orcid: String,
    pub wid: usize,
}

impl SearchResult {
    pub fn new(
        dm_id: usize,
        name: Arc<str>,
        semantic_id: Arc<str>,
        distinct_text: Option<String>,
        raw_cites: Option<u32>,
        oa_id: u64,
        cols: &RootColumns,
    ) -> Self {
        Self {
            name,
            semantic_id,
            distinct_text,
            papers: cols.papers[dm_id],
            citations: cols.citations[dm_id],
            raw_cites,
            oa_id,
            dm_id,
        }
    }
}

impl EntityDescription {
    pub fn new<E: Entity>(count: usize) -> Self {
        Self {
            name: <E as Entity>::NAME.to_string(),
            count,
        }
    }
}
