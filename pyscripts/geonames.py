"""GeoNames cities: the dump institutions are placed in.

GeoNames serves only its current dump, which changes daily, so every fetched dump is kept
under its date in the kept root (`<SOURCE>/<date>/<DUMP_NAME>`). `extend_csvs` places the
institutions in the newest kept dump, fetching one when none is kept, and records its date
beside the entity CSVs (`RECORD_NAME`), where the release manifest takes it from.
`make geonames` keeps today's dump.
"""

import csv
import datetime
import zipfile
from pathlib import Path

import numpy as np
import pandas as pd

from pyscripts import snapshot
from pyscripts.external_data import KEPT, download

SOURCE = "geonames"
DUMP_NAME = "cities500.zip"
DUMP_URL = f"https://download.geonames.org/export/dump/{DUMP_NAME}"
RECORD_NAME = "geonames.json"
# The accents a name key drops, once decomposed.
COMBINING_MARKS = "[\u0300-\u036f]"
# The dump's tab-separated columns read, by position.
DUMP_COLUMNS = {
    0: "id",
    1: "name",
    2: "ascii_name",
    3: "alternate_names",
    4: "latitude",
    5: "longitude",
    7: "feature_code",
    8: "country_code",
    14: "population",
}


def fetch() -> Path:
    """Today's dump, kept under its date."""
    today = datetime.date.today().isoformat()
    return download(DUMP_URL, KEPT.source_dir(SOURCE) / today / DUMP_NAME)


def newest() -> Path:
    """The newest kept dump, today's when none is kept."""
    kept = sorted(KEPT.source_dir(SOURCE).glob(f"*/{DUMP_NAME}"))
    return kept[-1] if kept else fetch()


def read_dump(path: Path) -> pd.DataFrame:
    with zipfile.ZipFile(path) as z, z.open(path.with_suffix(".txt").name) as f:
        cities = pd.read_csv(
            f,
            sep="\t",
            header=None,
            usecols=list(DUMP_COLUMNS),
            quoting=csv.QUOTE_NONE,
            keep_default_na=False,
            dtype=str,
        )
    return cities.rename(columns=DUMP_COLUMNS).astype(
        {"id": "uint64", "latitude": float, "longitude": float, "population": "uint32"}
    )


def place(geo: pd.DataFrame, cities: pd.DataFrame) -> pd.DataFrame:
    """Each institution's city: the GeoNames city it cites when that city bears the name its
    city string gives; else, among its country's dump cities (all, when it has none), the nearest
    the string names, by own name before alternate names; else the cited city when the dump
    holds it; else the nearest; without coordinates, only the cited one. A cited id can be a
    deleted one, a commune for its town, or another place altogether. `named` marks a city the
    string names."""
    cities = cities.reset_index(drop=True)
    position = pd.Series(np.arange(len(cities)), index=cities["id"].to_numpy())
    cited = pd.to_numeric(geo["geonames_city_id"], errors="coerce")
    cited_at = position.reindex(cited.to_numpy()).to_numpy()
    keys = _keys(geo["city"].fillna(""))
    by_key = _name_index(cities, set(keys) - {""})
    countries = cities["country_code"].to_numpy()
    in_country = {cc: np.flatnonzero(countries == cc) for cc in np.unique(countries)}
    everywhere = np.arange(len(cities))
    units, points = _unit(cities), _unit(geo)
    at, named = np.full(len(geo), -1), np.zeros(len(geo), dtype=bool)
    for i, (key, cc) in enumerate(zip(keys, geo["country_code"].fillna(""))):
        cite = None if np.isnan(cited_at[i]) else int(cited_at[i])
        own, alternate = by_key.get(key, (_NONE, _NONE))
        if cite is not None and (cite in own or cite in alternate):
            at[i], named[i] = cite, True
            continue
        if np.isnan(points[i]).any():
            at[i] = -1 if cite is None else cite
            continue
        pool = in_country.get(cc, everywhere)
        for found in (np.intersect1d(own, pool), np.intersect1d(alternate, pool)):
            if len(found):
                at[i], named[i] = found[(units[found] @ points[i]).argmax()], True
                break
        else:
            at[i] = (
                cite if cite is not None else pool[(units[pool] @ points[i]).argmax()]
            )
    placed = at >= 0
    return pd.DataFrame(
        {
            "parent_id": geo["parent_id"].to_numpy()[placed],
            "city": cities["id"].to_numpy()[at[placed]],
            "named": named[placed],
            "string": geo["city"].to_numpy()[placed],
        }
    )


def city_names(placed: pd.DataFrame, cities: pd.DataFrame) -> pd.Series:
    """Every dump city's name by id: the name its named placements give most, compared as `_keys`
    compares them (ties to the first alphabetically), in its most given spelling (one not all in
    capitals before one that is), else GeoNames' own."""
    votes = placed.loc[placed["named"], ["city", "string"]]
    votes = votes.assign(
        key=_keys(votes["string"]), shouted=votes["string"].str.isupper()
    )
    votes = votes.assign(
        key_votes=votes.groupby(["city", "key"])["string"].transform("size"),
        spelling_votes=votes.groupby(["city", "string"])["string"].transform("size"),
    )
    most = (
        votes.sort_values(
            ["city", "key_votes", "key", "spelling_votes", "shouted", "string"],
            ascending=[True, False, True, False, True, True],
            kind="stable",
        )
        .drop_duplicates("city")
        .set_index("city")["string"]
    )
    own = cities.set_index("id")["name"]
    return most.reindex(own.index).fillna(own)


_NONE = np.array([], dtype=int)


def _name_index(
    cities: pd.DataFrame, wanted: set[str]
) -> dict[str, tuple[np.ndarray, np.ndarray]]:
    """For each wanted name key, the positions of the cities it names by their own name (or its
    ASCII form), and of those it names by an alternate name alone."""
    own = pd.concat([cities["name"], cities["ascii_name"]])
    alternate = cities["alternate_names"].str.split(",").explode()
    index: dict[str, tuple[np.ndarray, np.ndarray]] = {}
    for slot, names in enumerate((own, alternate)):
        keys = _keys(names)
        hits = keys.loc[keys.isin(wanted).to_numpy()]
        for key, positions in pd.Series(hits.index.to_numpy()).groupby(hits.to_numpy()):
            pair = index.setdefault(key, (_NONE, _NONE))
            found = np.unique(positions.to_numpy())
            index[key] = (found, pair[1]) if slot == 0 else (pair[0], found)
    return {
        k: (own_at, np.setdiff1d(alt_at, own_at))
        for k, (own_at, alt_at) in index.items()
    }


def _keys(names: pd.Series) -> pd.Series:
    """Names compared without case, surrounding space or accents."""
    return (
        names.str.casefold()
        .str.strip()
        .str.normalize("NFKD")
        .str.replace(COMBINING_MARKS, "", regex=True)
    )


def _unit(df: pd.DataFrame) -> np.ndarray:
    lat, lon = (
        np.radians(df["latitude"].to_numpy()),
        np.radians(df["longitude"].to_numpy()),
    )
    return np.stack(
        [np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], axis=1
    )


def record(root: Path, dump: Path) -> None:
    snapshot.write_record(root, RECORD_NAME, {"dump": dump.parent.name})


def recorded(root: Path) -> dict[str, str | None]:
    """The kept dump the entity CSVs under `root` place their institutions in."""
    return snapshot.read_record(root, RECORD_NAME, "extend_csvs")


if __name__ == "__main__":
    print(fetch())
