import zipfile
from pathlib import Path

import pandas as pd

from pyscripts import geonames

# GeoNames rows: id, name, ascii name, alternate names, lat, lon, class, code, country, cc2,
# admin1-4, population, elevation, dem, timezone, modified.
DUMP_ROWS = [
    ["3054643", "Budapest", "Budapest", "Budapescht,Buda", "47.49835", "19.04045", "P", "PPLC", "HU", "", "05", "", "", "", "1741041", "", "96", "Europe/Budapest", "2024-01-01"],
    ["715429", "Szeged", "Szeged", "", "46.253", "20.14824", "P", "PPLA", "HU", "", "21", "", "", "", "160766", "", "84", "Europe/Budapest", "2024-01-01"],
    ["2761369", "Vienna", "Vienna", "Wien", "48.20849", "16.37208", "P", "PPLC", "AT", "", "09", "", "", "", "1691468", "", "193", "Europe/Vienna", "2024-01-01"],
    ["3352136", "Windhoek", "Windhoek", "", "-22.55941", "17.08323", "P", "PPLC", "NA", "", "21", "", "", "", "268132", "", "1725", "Africa/Windhoek", "2024-01-01"],
]  # fmt: skip


def dump(tmp_path: Path) -> Path:
    path = tmp_path / geonames.DUMP_NAME
    with zipfile.ZipFile(path, "w") as z:
        z.writestr(
            path.with_suffix(".txt").name,
            "".join("\t".join(r) + "\n" for r in DUMP_ROWS),
        )
    return path


def test_dump_keeps_namibia_and_types_its_columns(tmp_path: Path) -> None:
    cities = geonames.read_dump(dump(tmp_path))
    assert list(cities["country_code"]) == ["HU", "HU", "AT", "NA"]
    assert cities.loc[cities["name"] == "Vienna", "population"].item() == 1691468
    assert cities["id"].dtype == "uint64"


def test_the_city_string_goes_before_the_cited_id_and_distance(tmp_path: Path) -> None:
    cities = geonames.read_dump(dump(tmp_path))
    geo = pd.DataFrame(
        {
            "parent_id": [
                "held",
                "renamed",
                "miscited",
                "coded",
                "border",
                "abroad",
                "nowhere",
                "shouting",
                "suburb",
            ],
            "city": [
                "Szeged",
                "SZEGED",
                "Szeged",
                "Budapest",
                "Sopron",
                "Wien",
                "Szeged",
                "BUDAPEST",
                "Klein Windhoek",
            ],
            "geonames_city_id": [
                "715429",
                "99",
                "3054643",
                "3054643",
                "98",
                None,
                "1",
                "3054643",
                "3352136",
            ],
            "country_code": ["HU", "HU", "HU", "AT", "HU", None, "HU", "HU", "NA"],
            # "renamed" sits in Budapest; Sopron is nearer Vienna than any Hungarian city here.
            "latitude": [46.25, 47.5, 46.25, 47.5, 47.68, 48.2, None, 47.5, -22.57],
            "longitude": [20.15, 19.04, 20.15, 19.04, 16.58, 16.4, None, 19.04, 17.09],
        }
    )
    placed = geonames.place(geo, cities).set_index("parent_id")
    assert placed["city"].to_dict() == {
        "held": 715429,
        "renamed": 715429,
        "miscited": 715429,
        "coded": 3054643,
        "border": 3054643,
        "abroad": 2761369,
        "shouting": 3054643,
        "suburb": 3352136,
    }
    assert placed["named"].to_dict() == {
        "held": True,
        "renamed": True,
        "miscited": True,
        "coded": True,
        "border": False,
        "abroad": True,
        "shouting": True,
        "suburb": False,
    }
    names = geonames.city_names(placed.reset_index(), cities)
    assert names.to_dict() == {
        3054643: "Budapest",
        715429: "Szeged",
        2761369: "Wien",
        3352136: "Windhoek",
    }
