// #![feature(min_specialization)]
// #![feature(future_join)]
use std::io;

pub mod agg_tree;
mod biblo_var_att;
pub mod cities;
pub mod common;
pub mod country_ties;
mod csv_iter;
mod csv_writers;
mod data_consts;
pub mod derived_ledger;
pub mod env_consts;
pub mod expected;
mod filter;
pub mod fixed_heap;
pub mod gen;
pub mod ladder;
pub mod metrics;
mod oa_structs;
pub mod peer_sets;
pub mod peers;
mod semantic_ids;
pub mod steps;
pub mod timeline;
pub mod user_ledger;
mod work_identity;

pub use common::{
    CiteCountMarker, MmapBox, NameExtensionMarker, NameMarker, PeerMarker, QuickestBox,
    QuickestNumbered, QuickestVBox, ReadFixIter, ReadIter, SemanticIdMarker, Stowage,
    WorkCountMarker, N_PEERS,
};

macro_rules! mods_as_comms {
    ($($mod_name:ident),*) => {
        fn subrun(comm: &str, mut stowage: Stowage) -> io::Result<()>{
            $(
            let mstr = stringify!($mod_name);
            if (comm == mstr) {
                stowage.set_namespace(mstr);
                return steps::$mod_name::main(stowage);
            }
            )*
            Ok(())
        }
    };
}

pub fn runner(comm: &str, root_str: &str, in_root_o: Option<String>) -> io::Result<()> {
    run_step(comm, Stowage::new(root_str), in_root_o.as_deref())
}

/// One pipeline command on a prepared `Stowage`; `in_root` is the snapshot data dir `to-csv` reads.
/// `derive-ledger` writes the derived identity records from the raw author and work tables; the filter step
/// resolves the ledger from the raw tables; every step after it reads through it. `check-ledger`
/// prints what the filter step would make of the ledger and writes nothing.
pub fn run_step(comm: &str, stowage: Stowage, in_root: Option<&str>) -> io::Result<()> {
    match comm {
        "to-csv" => match in_root {
            Some(in_root) => csv_writers::write_csvs(in_root, &stowage),
            None => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "to-csv needs the snapshot's data/jsonl dir",
            )),
        },
        "derive-ledger" => derived_ledger::main(stowage),
        "filter" => filter::main(stowage),
        "check-ledger" => filter::check_ledger(stowage),
        _ => subrun(comm, stowage.with_ledger()?),
    }
}
mods_as_comms!(
    a1_entity_mapping,
    a2_init_atts,
    derive_links1,
    derive_links2,
    derive_links3,
    derive_links4,
    derive_links5
);
