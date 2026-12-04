"""The MCP tool implementations: plain async functions over the backend.

Kept independent of the MCP server object so they can be called directly:
`mcp_server.verify` re-issues them deterministically for the `verify_claims`
tool and the offline miners, and `server.py` registers them wrapped in the
receipt envelope (`mcp_server.receipts`).
"""

from typing import Final

from mcp_server import (
    NOBEL_CATEGORIES,
    ROOT_TYPES,
    SEARCH_TYPES,
    VIEW_TYPES,
    card_url,
    encode_semantic_id,
    entity_url,
    table_url,
)
from mcp_server.cards import KINDS, profile_cards
from mcp_server.client import get_json
from mcp_server.response_shaping import (
    add_url,
    coauthor_edges,
    flatten_tree,
    truncate_lists,
)
from wire.rankless_rs.env_consts import (
    MIN_AUTHOR_CITE_COUNT,
    MIN_AUTHOR_WORK_COUNT,
    MIN_PAPERS_FOR_INST,
    MIN_PAPERS_FOR_SOURCE,
)
from wire.rankless_rs.metrics import MAX_SHARED_PAPERS
from wire.rankless_server.consts import MAX_PINS, SCREEN_K
from wire.rankless_server.highlights import (
    HIGHLIGHT_RULES,
    Badge,
    Highlight,
    ImpactHighlightsResp,
)
from wire.rankless_server.responses import (
    METHODOLOGY,
    TREE_SPECS,
    ColumnDecl,
    ColumnRegistry,
    MetricValuesResp,
    PaperAuthorMeta,
    PaperOut,
    SliceResp,
    TableRow,
)
from wire.rankless_trees.io import AttributeLabel, TreeResponse

# Each root type's default ordering, from the registry `describe()` reads; the backend
# applies it to a sortless `/slice`, so this only names it.
_default_sorts: dict[str, str] = {}
# Each root type's metrics whose values are numbers, from the same registry.
_numeric: dict[str, set[str]] = {}

MAX_RANK_LIMIT = 100
MAX_PAPERS_LIMIT = 50
ROW_INTERNALS = ("oaId", "dmId", "values")
PAPER_FIELDS: Final = (
    "name",
    "year",
    "citations",
    "score",
    "isHit",
    "doi",
    "authorCount",
)

# The two table tools' descriptions are built from the backend's metric registry (`/v1/columns`)
# by `describe()` before the server registers them, so the metric ids, meanings, value types,
# parameters and kinds exist in one place. The templates hold only what the registry does not:
# the tool's purpose and the expression language.
EXPRESSIONS = """\
A metric is written as a call: `papers`, `field_score(oncology)`, `window_papers(2020, 2024)`,
`cited_from(usa)`; the argument is a semantic_id (or a quoted name) of the parameter's entity
type, or two years. A `where` expression combines clauses `metric op value` with `and`, `or`,
`not` and parentheses (precedence: parentheses, not, and, or). Numbers take `= != < <= > >=`
and `in (1, 2)`; entity-valued metrics (country, city) take `= != in not in` with a
semantic_id or a quoted name, e.g. `country = hun and city != budapest and (papers >= 500 or
total_paper_score >= 20)`. A city's name stands for every city of that name, so
`country = usa and city = "Cambridge"` keeps the American ones. On a set-valued metric (an
author's countries) `=` means any equals and `!=` none does."""

RANK_DOC = """\
Rank the entities of one type by a metric call, narrowed by a `where` expression; the way to
answer "which {{entity_type}} are strongest / biggest in ...". Without `sort` a type is ranked by
its default ({defaults}). `total` is the size of the
narrowed cohort; `screened` is set when a per-entity metric ranks (or narrows) only the cohort's
top {screen_k} by citations, and then `rank` is within those {screen_k}, not within `total`. Rows carry every metric column the ranking
makes available (`columns` lists them) and `rankless_url` opens the same table on the site.

{expressions}

Metrics (global = ranks and narrows the whole cohort; per-entity = the top {screen_k} by citations;
a walk = a page column for annotate_entities only, never a ranking or a clause):
{metrics}
"""

ANNOTATE_DOC = """\
Metric values for up to {max_ids} named entities of one type in one call: every metric call
answered per entity, keyed by the call. Never call it once per entity. `image_url` is the table
card with the entities pinned and the metrics as columns, present when one card holds them: at
most {card_pins} entities and {card_cols} metrics, all numbers.

{expressions}

Metrics and their parameters:
{metrics}
"""


def _check_etype(entity_type: str, allowed: tuple[str, ...] = ROOT_TYPES) -> None:
    if entity_type not in allowed:
        raise ValueError(f"entity_type must be one of {allowed}, got {entity_type!r}")


async def search_entities(query: str, entity_type: str = "all") -> list[dict]:
    """Search entities by name; the ONLY legitimate way to turn a name into ids.

    Always resolve names through this (or lookup_orcid) before using a
    semantic_id — never guess ids. entity_type: one of authors, institutions,
    sources, countries, subfields, or "all". Returns matches with semanticId,
    papers, citations and a rankless_url backlink.
    """
    _check_etype(entity_type, SEARCH_TYPES)
    res = await get_json(f"/names/{entity_type}", {"q": query})
    return [add_url(r, entity_type if entity_type != "all" else "authors") for r in res]


async def get_top_entities() -> list[dict]:
    """Top entities per type (institutions, authors, sources, countries, subfields).

    Good starting seeds when exploring without a specific target.
    """
    res = await get_json("/tops")
    return [
        {**grp, "entities": [add_url(e, grp["name"]) for e in grp["entities"]]}
        for grp in res
    ]


async def get_methodology() -> dict:
    """The definitions every number is built on, as the data was built with them.

    `workScreen` decides which papers are in the data at all, and so what an
    indexed paper and an indexed citation are: work kinds, year window, citation
    floor, `teamLimit` (the most authors a paper has while they count as one
    team), and the per-entity minimums. `paperScore` holds what a
    paper's score measures it against (the bar's top share and blend weights) and
    the multiple that makes it a hit paper; `topN` and `hSince` parametrize the
    Top-N means and the recent h-indices; `yearlyCounts` is the first and last
    year with yearly counts, the bounds of a year window. `steadying` is the
    pad a citations-vs.-expected ratio or a steadied share is counted with, and `timeline`
    parametrizes the institution, country, source and field timelines. `texts` states
    the paper score, the hit paper, citations vs. expected, steadying, the credit
    share and the timeline metrics in words, each by its `id`, filled from those
    values. Explain what a number counts from this, never from memory; its values
    verify like any other data.
    """
    minimums = {
        "minPapersForInstitution": MIN_PAPERS_FOR_INST,
        "minPapersForSource": MIN_PAPERS_FOR_SOURCE,
        "minAuthorPapers": MIN_AUTHOR_WORK_COUNT,
        "minAuthorCitations": MIN_AUTHOR_CITE_COUNT,
    }
    return {**METHODOLOGY, "workScreen": {**METHODOLOGY["workScreen"], **minimums}}


async def get_entity_profile(entity_type: str, semantic_id: str) -> dict:
    """Full profile of one entity: totals, yearly series, top relations, similars.

    entity_type is a root type or hit-papers (a hit paper's semantic_id comes
    from get_papers or get_impact_highlights). `yearlyPapers`/`yearlyCites` cover the
    recent era ({first}..{last}), and `startYear` is the publication year of the
    entity's first indexed paper (an author's career start, a hit paper's own year).
    `relations` holds ranked related entities per relation type (paper-fields,
    citing-fields, paper-journals, paper-authors, ...). `coauthorEdges` lists
    the strongest ties among the entity's top authors (an author's co-authors):
    the papers each pair wrote together anywhere, not only within this entity
    (counts stop at {max_shared}). `image_url` is the share card of the entity's default
    breakdown and `cards` the default card of every other kind this profile
    shows the entity has (yearly citations, map, fields, and for an author with
    co-authors their network and timeline); get_peers, get_papers and
    get_impact_highlights link the peers, hit-paper and impact cards, and make_card
    renders a variant.
    """
    _check_etype(entity_type, VIEW_TYPES)
    res = await get_json(f"/views/{entity_type}/{encode_semantic_id(semantic_id)}")
    shaped = {k: v for k, v in res.items() if k != "authorNetwork"}
    if "authorNetwork" in res:
        shaped["coauthorEdges"] = coauthor_edges(res)
    shaped["rankless_url"] = entity_url(entity_type, semantic_id)
    shaped["image_url"] = card_url("tree", entity_type, semantic_id)
    shaped["cards"] = profile_cards(entity_type, semantic_id, res)
    return truncate_lists(shaped)


async def get_entity_stats(
    entity_type: str,
    semantic_id: str,
    year_from: int | None = None,
    year_to: int | None = None,
    subfield: str | None = None,
) -> dict:
    """Lifetime + year-windowed paper/citation counts, top citing subfields.

    The per-year window only covers the recent era ({first}..{last}); `windowFrom`/
    `windowTo` in the response show the clamped range actually used. Pass
    `subfield` (a subfields semantic_id) for that subfield's citation slice.
    """
    _check_etype(entity_type)
    res = await get_json(
        f"/stats/{entity_type}/{encode_semantic_id(semantic_id)}",
        {"year_from": year_from, "year_to": year_to, "subfield": subfield},
    )
    res["rankless_url"] = entity_url(entity_type, semantic_id)
    return truncate_lists(res)


async def get_citation_tree(
    entity_type: str,
    semantic_id: str,
    tree_index: int = 0,
    since_year: int | None = None,
    top_n: int = 8,
    depth: int = 2,
) -> dict:
    """Hierarchical citation-impact breakdown of an entity, flattened to top-N.

    entity_type is a root type or hit-papers (who cites one paper, by country or
    field). `tree_index` picks a breakdown config (see `levels` in the response
    for what each level means). `since_year` keeps only the entity's papers
    published in or after that year, not citations made since then; the year
    used is echoed as `sinceYear`.
    `citationLinks` counts citation links into a node, `sourceWorks` counts
    the entity's own works under it. `rankless_url` opens this same breakdown
    on the site and `image_url` is its share card (bands sized by citation
    count, as the rows are ranked); a top-level row's `image_url` is the card
    with that branch opened (node 0 cannot be opened and has none), and its
    `nodeId` is what make_card's `paths` and
    `hl` take.
    """
    _check_etype(entity_type, VIEW_TYPES)
    specs = TREE_SPECS["specs"][entity_type]
    if not 0 <= tree_index < len(specs):
        raise ValueError(f"tree_index must be in 0..{len(specs) - 1}")
    spec = specs[tree_index]
    # A hit paper's tree holds its one paper, which any later year filters out.
    default = TREE_SPECS["yearBreaks"][0] if entity_type == "hit-papers" else None
    year = since_year or default or spec["defaultYear"]
    res: TreeResponse = await get_json(
        f"/trees/{entity_type}/{encode_semantic_id(semantic_id)}",
        {"year": year, "tid": tree_index},
    )
    view = {"tree": tree_index + 1, "since": year}
    card = {**view, "isSpec": 0}
    rows = flatten_tree(res, spec["breakdowns"], top_n, depth)
    for row in rows:
        if row["nodeId"]:
            row["image_url"] = card_url(
                "tree", entity_type, semantic_id, {**card, "paths": row["nodeId"]}
            )
    return {
        "rankless_url": entity_url(entity_type, semantic_id, view),
        "image_url": card_url("tree", entity_type, semantic_id, card),
        "sinceYear": year,
        "levels": [
            {"entityType": b["attributeType"], "sourceSide": b["sourceSide"]}
            for b in spec["breakdowns"][:depth]
        ],
        "breakdown": rows,
    }


async def get_papers(
    entity_type: str,
    semantic_id: str,
    offset: int = 0,
    limit: int = 10,
    sort: str | None = None,
) -> dict:
    """Papers of an entity, at most {MAX_PAPERS_LIMIT} per call (`limit`); page with `offset`.
    sort="citations" ranks by citation count first.

    Each paper has its title, year, citations, `score` (its paper score, see
    get_methodology), `isHit` and `authorCount`. A hit paper links to its rankless page
    (`rankless_url`, `semanticId` for the hit-papers tools); any other paper
    links to OpenAlex (`openalex_url`). For an author with hit papers among
    the rows `image_url` is the card of their hit papers, and a hit row's own
    `image_url` the card with that paper highlighted.
    """
    _check_etype(entity_type)
    res = await get_json(
        f"/works/{entity_type}/{encode_semantic_id(semantic_id)}/{offset}",
        {"n": max(1, min(limit, MAX_PAPERS_LIMIT)), "sort": sort},
    )
    papers = [_paper(p) for p in res.get("resp", {}).get("papers", [])]
    out = {"rankless_url": entity_url(entity_type, semantic_id), "papers": papers}
    hits = [p for p in papers if "semanticId" in p]
    if hits and entity_type in KINDS["papers"]["types"]:
        out["image_url"] = card_url("papers", entity_type, semantic_id)
        for p in hits:
            p["image_url"] = card_url(
                "papers", entity_type, semantic_id, {"hl": p["semanticId"]}
            )
    return out


get_papers.__doc__ = (get_papers.__doc__ or "").format(
    MAX_PAPERS_LIMIT=MAX_PAPERS_LIMIT
)


async def get_impact_highlights(semantic_id: str) -> dict:
    """The most notable independent citations of an author's work, picked for
    variety across kinds rather than ranked within one.

    Only team papers count on either side, those with at most {team_limit}
    authorship rows (a larger collaboration defines no co-authors), so an
    author whose work is mostly in large collaborations has few highlights.
    A citation counts only when it is independent: no author of the citing
    paper is the author or one of their co-authors, and none of its
    institutions is one the author's own papers name. A citing paper with more
    than {max_citing_refs} references reads as a review, and neither it nor one in a
    review journal earns a `hit` or `apex` badge. `highlights` holds at most {shown}, in pick
    order: each pick lowers the worth of the kinds and values (journal, person,
    country, the author's paper it cites) it covers, so the list is a diverse
    selection, not a census. `totals` counts over every independent citing
    paper: the `hits` and `apex` papers, the distinct `laureates` and `stars`,
    and the `institutions` that qualify; `independent` is how many of the
    `citingPapers` count.

    A highlight is one citing paper (its `journal`, and its `rankless_url` when
    it is a hit paper) with the author's papers it `cites`, most cited first,
    and its `badges`: `hit` (its citations are `multiple`
    times the bar of its field and year, at least {hit_multiple}), `apex` (its
    journal is one of the {apex_journals} highest by Top-N mean, review journals left
    out; `rank` from 1), `laureate` (a Nobel laureate among its authors, never
    one sharing the author's own prize), `star` (an author among the top
    {star_share} most cited in one of the author's {star_fields} most citing fields;
    `ratio` is their citations from that `field` over what that top share
    takes), `institution` (one of its institutions is among the {elite_institutions}
    highest by Top-N mean and on at least {min_institution_papers} independent citing
    papers: `papers`, `rank` from 1, its `country`). Every badge carries its `rarity`: the share of a reference sample of authors whose best of that
    kind is at least as strong, lower being rarer. `image_url` is the impact
    card, absent with no highlight; a hit paper's own `image_url` is the card
    with that paper.
    """
    res: ImpactHighlightsResp = await get_json(
        f"/impact-highlights/{encode_semantic_id(semantic_id)}"
    )
    return _impact_highlights(res, semantic_id)


get_impact_highlights.__doc__ = (get_impact_highlights.__doc__ or "").format(
    team_limit=METHODOLOGY["workScreen"]["teamLimit"],
    shown=HIGHLIGHT_RULES["shown"],
    max_citing_refs=HIGHLIGHT_RULES["maxCitingRefs"],
    apex_journals=HIGHLIGHT_RULES["apexJournals"],
    elite_institutions=HIGHLIGHT_RULES["eliteInstitutions"],
    min_institution_papers=HIGHLIGHT_RULES["minInstitutionPapers"],
    star_fields=HIGHLIGHT_RULES["starFields"],
    star_share=f"{METHODOLOGY['ladderPctBands'][-1] * 100:g}%",
    hit_multiple=f"{METHODOLOGY['paperScore']['hitMultiple']:g}",
)


async def get_peers(entity_type: str, semantic_id: str) -> dict:
    """Peer entities (comparable size + field profile) and top subfields.

    `image_url` is the peers card against the first peer, absent when there is
    none; a peer's own `image_url` is the card comparing the entity with that peer.
    `country` is a country itself, an institution's own, and for an author or a
    source the most frequent country of the institutions on its papers.
    """
    _check_etype(entity_type)
    res = await get_json(f"/peers/{entity_type}/{encode_semantic_id(semantic_id)}")
    res["rankless_url"] = entity_url(entity_type, semantic_id)
    if res.get("peers"):
        res["image_url"] = card_url("peers", entity_type, semantic_id)
    for peer in res.get("peers", []):
        peer["image_url"] = card_url(
            "peers", entity_type, semantic_id, {"hl": peer["semanticId"]}
        )
    return truncate_lists(res)


async def lookup_orcid(orcid: str) -> dict:
    """Resolve an ORCID iD (e.g. 0000-0001-7896-6217) to a rankless author.

    An ORCID that no indexed author carries is refused."""
    res = await get_json(f"/orcid/{orcid}")
    if res is None:
        raise ValueError(f"no indexed author carries ORCID {orcid}")
    return add_url(res, "authors")


def _paper(p: PaperOut) -> dict:
    out = {k: v for k in PAPER_FIELDS if (v := p.get(k)) not in (None, "")}
    if sem := p.get("hitSemId"):
        out["semanticId"] = sem
        out["rankless_url"] = entity_url("hit-papers", sem)
    else:
        out["openalex_url"] = f"https://openalex.org/W{p['oaId']}"
    return out


def _impact_highlights(res: ImpactHighlightsResp, semantic_id: str) -> dict:
    """`/impact-highlights` with every id named from its paper set."""
    resp = res["papers"]
    papers = {p["wid"]: p for p in resp["papers"]}
    atts = resp["entityAtts"]
    meta = resp["authorsMeta"]

    def label(etype: str, dm: int) -> AttributeLabel:
        return atts[etype][str(dm)]

    def badge(b: Badge) -> dict:
        match b:
            case {"kind": "hit"}:
                return dict(b)
            case {"kind": "apex"}:
                return {
                    "kind": "apex",
                    "journal": label("sources", b["source"])["name"],
                    "rank": b["rank"],
                    "rarity": b["rarity"],
                }
            case {"kind": "laureate"}:
                person = _laureate(
                    label("authors", b["author"]), meta[str(b["author"])]
                )
                return {"kind": "laureate", **person, "rarity": b["rarity"]}
            case {"kind": "star"}:
                person = label("authors", b["author"])
                return {
                    "kind": "star",
                    "name": person["name"],
                    "rankless_url": entity_url("authors", person["semantic_id"]),
                    "field": label("subfields", b["field"])["name"],
                    "ratio": b["ratio"],
                    "rarity": b["rarity"],
                }
            case {"kind": "institution"}:
                inst = label("institutions", b["institution"])
                return {
                    "kind": "institution",
                    "name": inst["name"],
                    "rankless_url": entity_url("institutions", inst["semantic_id"]),
                    "country": label("countries", b["country"])["name"],
                    "papers": b["papers"],
                    "rank": b["rank"],
                    "rarity": b["rarity"],
                }

    def highlight(h: Highlight) -> dict:
        p = papers[h["wid"]]
        sem = p.get("hitSemId")
        return {
            **_paper(p),
            "journal": atts.get("sources", {}).get(str(p["source"]), {}).get("name"),
            **(
                {"image_url": card_url("impact", "authors", semantic_id, {"hits": sem})}
                if sem
                else {}
            ),
            "cites": [_paper(papers[w]) for w in h["cites"]],
            "badges": [badge(b) for b in h["badges"]],
        }

    highlights = [highlight(h) for h in res["highlights"]]
    return {
        "rankless_url": entity_url("authors", semantic_id),
        **(
            {"image_url": card_url("impact", "authors", semantic_id)}
            if highlights
            else {}
        ),
        "totals": res["totals"],
        "highlights": highlights,
    }


def _laureate(att: AttributeLabel, meta: PaperAuthorMeta) -> dict:
    return {
        "name": att["name"],
        "prize": NOBEL_CATEGORIES[meta["prize"] - 1],
        "year": meta["year"],
        "rankless_url": entity_url("authors", att["semantic_id"]),
    }


def _row(row: TableRow, entity_type: str) -> dict:
    flat = {k: v for k, v in row.items() if k not in ROW_INTERNALS}
    return add_url({**flat, **row.get("values", {})}, entity_type)


async def rank_entities(
    entity_type: str,
    sort: str | None = None,
    where: str | None = None,
    offset: int = 0,
    limit: int = 20,
) -> dict:
    _check_etype(entity_type)
    limit = max(1, min(limit, MAX_RANK_LIMIT))
    params = {"sort": sort, "where": where}
    page: SliceResp = await get_json(
        f"/slice/{entity_type}/{offset}/{offset + limit}", params
    )
    meta = page["meta"]
    view = {**params, "from": offset if offset else None}
    return {
        "total": meta["total"],
        "screened": meta["screened"],
        "sort": sort or _default_sorts.get(entity_type),
        "where": where,
        "columns": meta["columns"],
        "rankless_url": table_url(entity_type, view),
        "image_url": card_url("table", entity_type, "", view),
        "rows": [_row(r, entity_type) for r in page["rows"]],
    }


async def annotate_entities(
    entity_type: str,
    semantic_ids: list[str],
    metrics: list[str],
) -> dict:
    _check_etype(entity_type)
    if not semantic_ids or not metrics:
        raise ValueError("semantic_ids and metrics must both be non-empty")
    pins = ",".join(semantic_ids[:MAX_PINS])
    pinned: list[TableRow] = (
        await get_json(f"/slice/{entity_type}/0/0", {"pin": pins})
    )["rows"]
    values: MetricValuesResp = await get_json(
        f"/metrics/{entity_type}",
        {
            "ids": ",".join(str(r["dmId"]) for r in pinned),
            "metrics": ",".join(metrics),
        },
    )
    at = {dm: i for i, dm in enumerate(values["ids"])}
    keys = list(values["values"])
    entities = []
    for r in pinned:
        i = at.get(r["dmId"])
        cols = {k: values["values"][k][i] if i is not None else None for k in keys}
        entities.append(
            add_url(
                {"name": r["name"], "semanticId": r["semanticId"], **cols}, entity_type
            )
        )
    out = {"metrics": keys, "entities": entities}
    if _fits_table_card(entity_type, semantic_ids, metrics):
        out["image_url"] = card_url(
            "table", entity_type, "", {"pin": pins, "cols": ",".join(metrics)}
        )
    return out


def _fits_table_card(entity_type: str, pins: list[str], metrics: list[str]) -> bool:
    """Whether one table card holds these pinned entities with these metric columns."""
    limits = KINDS["table"]["params"]
    numeric = _numeric.get(entity_type, set())
    return (
        len(pins) <= limits["pin"]["max"]
        and len(metrics) <= limits["cols"]["max"]
        and all(m.split("(", 1)[0].strip() in numeric for m in metrics)
    )


def _signature(m: ColumnDecl) -> str:
    param = m.get("param")
    return (
        f"{m['id']}({'from, to' if param == 'window' else param})" if param else m["id"]
    )


# The docstrings naming the recent era: templates `describe()` fills with the served years.
ERA_DOCS: Final = {
    fn: fn.__doc__ or "" for fn in (get_entity_profile, get_entity_stats)
}


def describe(registry: ColumnRegistry) -> None:
    """Fill the docstrings that state backend values: the era's years from the methodology's
    `yearlyCounts`, and the table tools' from the backend's metric registry. A metric's texts
    are per root type, so each wording is listed once, with the types it holds for grouped by
    the metric's kind on each."""
    first, last = METHODOLOGY["yearlyCounts"]
    for fn, doc in ERA_DOCS.items():
        fn.__doc__ = doc.format(first=first, last=last, max_shared=MAX_SHARED_PAPERS)
    kinds: dict[str, dict[str, list[str]]] = {}
    for root in (r for r in ROOT_TYPES if r in registry["roots"]):
        reg = registry["roots"][root]
        _default_sorts[root] = reg["defaultSort"]
        _numeric[root] = {
            m["id"]
            for m in reg["metrics"]
            if m["value"]["type"] not in ("entity", "entities")
        }
        for m in reg["metrics"]:
            vtype = m["value"]["type"]
            entity = m["value"].get("entity")
            typed = f"[{vtype} of {entity}]" if entity else f"[{vtype}]"
            line = f"- {_signature(m)} {typed}: {m['meaning']}"
            if m["cost"] == "walk":
                kind = "a walk"
            else:
                kind = "per-entity" if m["kind"] == "intricate" else "global"
            kinds.setdefault(line, {}).setdefault(kind, []).append(root)
    rank_lines = [
        line
        + " "
        + "; ".join(f"{k} for {', '.join(rs)}" for k, rs in by_kind.items())
        + "."
        for line, by_kind in kinds.items()
    ]
    annotate_lines = [
        f"{line} For {', '.join(rs)}."
        for line, by_kind in kinds.items()
        if (rs := by_kind.get("a walk", []) + by_kind.get("per-entity", []))
    ]
    rank_entities.__doc__ = RANK_DOC.format(
        screen_k=SCREEN_K,
        expressions=EXPRESSIONS,
        defaults=", ".join(f"{r} by {s}" for r, s in _default_sorts.items()),
        metrics="\n".join(rank_lines),
    )
    annotate_entities.__doc__ = ANNOTATE_DOC.format(
        max_ids=MAX_PINS,
        card_pins=KINDS["table"]["params"]["pin"]["max"],
        card_cols=KINDS["table"]["params"]["cols"]["max"],
        expressions=EXPRESSIONS,
        metrics="\n".join(annotate_lines),
    )


TOOLS = (
    search_entities,
    get_top_entities,
    get_methodology,
    get_entity_profile,
    get_entity_stats,
    get_citation_tree,
    get_papers,
    get_impact_highlights,
    get_peers,
    lookup_orcid,
    rank_entities,
    annotate_entities,
)

TOOL_FNS = {fn.__name__: fn for fn in TOOLS}
