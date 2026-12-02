//! Cities as GeoNames has them: the tables `pyscripts/extend_csvs.py` writes beside the entity
//! CSVs from the placement `pyscripts/geonames.py` makes, and what a city's GeoNames feature code
//! says about its place in its country.

use dmove::BigId;
use serde::{Deserialize, Serialize};
use wiretypes::wire;

// The cities table (rows `GeoCity`, under `MAIN_NAME`), and the institutions' table naming
// each one's city (rows `InstitutionCity`). The rows are `#[wire]`, so the writer takes its
// columns from them.
#[wire]
pub const CITIES_TABLE: &str = "cities";
#[wire]
pub const INSTITUTION_CITY_TABLE: &str = "city";

#[wire]
#[derive(Deserialize, Serialize)]
pub struct GeoCity {
    pub id: BigId,
    pub name: String,
    pub population: u32,
    pub feature_code: String,
}

#[wire]
#[derive(Deserialize, Serialize)]
pub struct InstitutionCity {
    pub parent_id: String,
    pub city: BigId,
}

/// A city's standing in its country, from the least.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum CityRole {
    Place,
    LocalSeat,
    RegionalSeat,
    Capital,
}

impl CityRole {
    /// The role a GeoNames feature code gives: a capital or seat of government, the seat of a
    /// first-order division, of a lower one, or none.
    pub fn of(feature_code: &str) -> Self {
        match feature_code {
            "PPLC" | "PPLG" => Self::Capital,
            "PPLA" => Self::RegionalSeat,
            "PPLA2" | "PPLA3" | "PPLA4" | "PPLA5" => Self::LocalSeat,
            _ => Self::Place,
        }
    }
}
