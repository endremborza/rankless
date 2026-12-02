import json
from pathlib import Path

import pandas as pd
import polars as pl
from ccl_science_data.common import (
    MAIN_NAME,
    PUBY,
    get_csv_parts,
    get_csv_path,
    get_last_filter,
    oa_root,
    parse_id,
    read_full_df,
)
from ccl_science_data.gen import ComC, EntC

from mcp_server import NOBEL_CATEGORIES
from pyscripts import geonames
from pyscripts.external_data import KEPT, fetched
from wire.rankless_rs.cities import (
    CITIES_TABLE,
    INSTITUTION_CITY_TABLE,
    GeoCity,
    InstitutionCity,
)

# Integer codes for Nobel categories — avoids repeating strings in the CSV.
NOBEL_CATEGORY_CODES = {name: i for i, name in enumerate(NOBEL_CATEGORIES, 1)}

# Public bucket. HTTPS so designers without AWS creds can run the pipeline.
# link_frame = "s3://tmp-borza-public-cyx/{}.csv.gz"
link_frame = "https://tmp-borza-public-cyx.s3.amazonaws.com/{}.csv.gz"

GEO_COLUMNS = [
    "parent_id",
    "city",
    "geonames_city_id",
    "country_code",
    "latitude",
    "longitude",
]


def external_table(source: str, name: str, key: str) -> Path:
    """The bucket's `key` table, kept under $EXTERNAL_REGEN_ROOT/<source>/raw/ once fetched."""
    return fetched(source, f"{name}.csv.gz", link_frame.format(key))


def get_best_q_by_year():
    return pl.read_csv(
        external_table("metascience", "q-by-year", "metascience/q-by-year")
    )


def write_csv(df: pd.DataFrame, main: str, sub: str):
    path = get_csv_path(main, sub)
    path.parent.mkdir(parents=True, exist_ok=True)
    df.to_csv(path, index=False, compression="zstd")


def laureates() -> pd.DataFrame:
    """The matched laureates of the enrichment table; none on a dev box without it."""
    path = KEPT.table("enrichment", "laureates.csv")
    if path is None:
        print("no enrichment/laureates.csv under the default kept root: no laureates")
        return pd.DataFrame({"oa_id": [], "category": [], "year": []}, dtype=int)
    out = (
        pd.read_csv(path, dtype={"oa_id": "Int64"})
        .loc[lambda df: df["oa_id"].notna()]
        .assign(category=lambda df: df["category"].map(NOBEL_CATEGORY_CODES))
        .loc[lambda df: df["category"].notna()]
        .loc[:, ["oa_id", "category", "year"]]
        .astype(int)
    )
    assert len(out) > 400, f"Expected 400+ matched laureates, got {len(out)}"
    return out


def read_geo() -> pd.DataFrame:
    """The geo rows of the institutions the filter keeps."""
    kept = get_last_filter(EntC.INSTITUTIONS)
    geo = pd.concat(
        pd.read_csv(
            p, usecols=GEO_COLUMNS, keep_default_na=False, na_values=[""], dtype=str
        )
        for p in get_csv_parts(EntC.INSTITUTIONS, "geo")
    )
    return (
        geo.loc[parse_id(geo["parent_id"]).isin(kept).to_numpy()]
        .astype({"latitude": float, "longitude": float})
        .reset_index(drop=True)
    )


def write_cities() -> None:
    """The kept institutions' cities and those cities' table, from the newest kept dump."""
    dump = geonames.newest()
    cities = geonames.read_dump(dump)
    placed = geonames.place(read_geo(), cities)
    write_csv(
        placed[list(InstitutionCity.__annotations__)],
        EntC.INSTITUTIONS,
        INSTITUTION_CITY_TABLE,
    )
    named = cities.assign(
        name=geonames.city_names(placed, cities).loc[cities["id"]].to_numpy()
    )
    write_csv(
        named.loc[cities["id"].isin(placed["city"]), list(GeoCity.__annotations__)],
        CITIES_TABLE,
        MAIN_NAME,
    )
    geonames.record(oa_root, dump)
    print(f"{len(placed)} institutions placed in {placed['city'].nunique()} cities")


if __name__ == "__main__":
    source_filter = get_last_filter(EntC.SOURCES)
    adf = pd.read_csv(
        external_table("metascience", "areas", "metascience/areas")
    ).drop_duplicates()
    sodf = (
        read_full_df(EntC.SOURCES, "ids")
        .assign(id=lambda df: df["openalex"].pipe(parse_id))
        .loc[lambda df: df["id"].isin(source_filter), :]
        .set_index("id")
    )
    _isc = "issn"
    _issns = pd.concat(
        [
            sodf[_isc].dropna().apply(json.loads).explode().reset_index(),
            sodf["issn_l"].dropna().rename(_isc).reset_index(),
        ]
    ).drop_duplicates()

    _issns.merge(adf).drop(_isc, axis=1).drop_duplicates().assign(
        id=lambda df: ComC.ID_PREFIX + "S" + df["id"].astype(str)
    ).pipe(write_csv, EntC.SOURCES, EntC.AREA_FIELDS)
    q_matched_df = (
        get_best_q_by_year()
        .select(
            [
                pl.col(_isc),
                pl.col("year").cast(pl.UInt16).alias(PUBY),
                pl.col("best_q").str.slice(1, None).cast(pl.UInt8),
            ]
        )
        .join(pl.from_pandas(_issns).select(["id", pl.col(_isc)]), on=_isc)
        .drop(_isc)
        .unique()
    )
    q_matched_df.to_pandas().pipe(write_csv, EntC.SOURCES, EntC.QS)
    oa_to_slug = pd.read_csv(
        external_table("wiki", "oa-to-wiki-authors", "oa-to-wiki-authors")
    ).drop("rl_i", axis=1)
    oa_to_slug.pipe(write_csv, EntC.AUTHORS, "wiki-slug")
    laureates().pipe(write_csv, EntC.AUTHORS, "nobel")
    write_cities()
