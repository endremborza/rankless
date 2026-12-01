use std::io;

use dmove::{reverse_prefixed_n, Entity, MarkedAttribute, UnsignedNumber, VarAttBuilder, ET};
use hashbrown::HashMap;

use crate::{
    common::{
        init_empty_slice, EmptyAttributeEntity, ExpectedEraMarker, ExpectedTableMarker,
        ExpectedTotalMarker, HitWorkMarker, Top15AuthorMarker, Top3AffCountryMarker,
        TopJournalMarker, TopNCitingSfMarker, TopNCitingTopicMarker, TopNPaperSfMarker,
        TopNPaperTopicMarker, YearlyCitationsMarker, YearlyPapersMarker, NET,
    },
    env_consts::FINAL_YEAR,
    expected::ExpectedTable,
    gen::{
        a1_entity_mapping::{Authors, Countries, Sources, Subfields, Topics},
        derive_links2::{SubfieldWorks, WorkTopSource},
        derive_links3::HitPapers,
    },
    steps::{
        a1_entity_mapping::{YearInterface, Years},
        derive_links2::{
            inc_year, CiteDeriver, EraRec, EraScores, Top5Rec, Top8Rec, TopAffCountriesRec,
            TopAuthorsRec, MIN_YEAR,
        },
    },
    QuickestBox, QuickestNumbered, QuickestVBox, Stowage, WorkCountMarker,
};

macro_rules! mark_empty {
    ($marked:ident, $($marker:ident => $marker_type:ty),*) =>
    {
        $(
            impl MarkedAttribute<$marker> for $marked {
                type AttributeEntity = EmptyAttributeEntity<$marker_type>;
            }
        )*
    };
}

mark_empty!(
    HitPapers,
    WorkCountMarker => u8,
    YearlyPapersMarker => EraRec,
    HitWorkMarker => Box<[ET<HitPapers>]>,
    Top3AffCountryMarker => TopAffCountriesRec<Countries>,
    TopNPaperTopicMarker => Top8Rec<Topics>,
    TopNCitingTopicMarker => Top8Rec<Topics>
);

impl CiteDeriver {
    fn hit_paper_atts(&self) {
        let mut cy_counts = init_empty_slice::<HitPapers, Box<[u32]>>();
        let mut cy_eras = init_empty_slice::<HitPapers, EraRec>();
        let mut top5_journals = init_empty_slice::<HitPapers, Top5Rec<Sources>>();
        let mut top_authors = init_empty_slice::<HitPapers, TopAuthorsRec<Authors>>();
        let mut top5_paper_sfs = init_empty_slice::<HitPapers, Top5Rec<Subfields>>();
        let mut top5_citing_sfs = init_empty_slice::<HitPapers, Top5Rec<Subfields>>();
        let mut expected_eras = init_empty_slice::<HitPapers, EraScores>();
        let mut expected_totals = init_empty_slice::<HitPapers, f32>();
        let table = ExpectedTable::from_series(
            Subfields::N,
            &self
                .stowage
                .get_marked_interface::<Years, ExpectedTableMarker, QuickestBox>(),
        );
        self.stowage
            .get_entity_interface::<HitPapers, QuickestNumbered>()
            .0
            .iter()
            .for_each(|(wid, hwid)| {
                let wu = wid.to_usize();
                let hi = hwid.to_usize();
                let wyear = self.backends.year[wu];
                let mut v = vec![0; (1 + FINAL_YEAR - YearInterface::reverse(wyear)).to_usize()];
                let mut era = EraRec::default();
                let citing = self.backends.wciting.get(&wu).expect("cites for work");
                citing.iter().for_each(|cw| {
                    let cyear = self.backends.year[cw.to_usize()];
                    if cyear >= wyear {
                        v[(cyear - wyear).to_usize()] += 1;
                    }
                    inc_year(&mut era, cyear);
                });
                let sfs = self.backends.wsubfields.get(&wu).unwrap();
                expected_totals[hi] =
                    table.paper(sfs, wyear.to_usize(), MIN_YEAR, &mut expected_eras[hi]);
                cy_eras[hi] = era;
                cy_counts[hi] = v.into_boxed_slice();

                let src = self.w_top_source[wu];
                if src.to_usize() != 0 {
                    top5_journals[hi][0] = (citing.len() as u32, src);
                }

                let mut sf_counts: HashMap<usize, u32> = HashMap::new();
                for sf_id in self.backends.wsubfields.get(&wu).unwrap() {
                    *sf_counts.entry(*sf_id as usize).or_insert(0) += 1;
                }
                let mut sf_vec: Vec<(usize, u32)> = sf_counts.into_iter().collect();
                sf_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));
                for (k, (sfid, score)) in sf_vec.iter().take(5).enumerate() {
                    top5_paper_sfs[hi][k] = (*score, NET::<Subfields>::from_usize(*sfid));
                }

                let mut csf_counts: HashMap<usize, u32> = HashMap::new();
                for cw in citing {
                    for sf_id in self.backends.wsubfields.get(&cw.to_usize()).unwrap() {
                        *csf_counts.entry(*sf_id as usize).or_insert(0) += 1;
                    }
                }
                let mut csf_vec: Vec<(usize, u32)> = csf_counts.into_iter().collect();
                csf_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));
                for (k, (sfid, score)) in csf_vec.iter().take(5).enumerate() {
                    top5_citing_sfs[hi][k] = (*score, NET::<Subfields>::from_usize(*sfid));
                }

                // Every author has the same share of the citations, so the first listed lead.
                let coauthships = self.backends.w_aships.get(&wu).unwrap();
                let share = (citing.len() as f64 / coauthships.len().max(1) as f64) as u32;
                let authors = coauthships.iter().filter_map(|any_ship_id| {
                    let (is_filtered, ship_id) = reverse_prefixed_n(any_ship_id.to_usize());
                    is_filtered.then(|| self.backends.ship_fa[ship_id])
                });
                for (slot, aid) in top_authors[hi].iter_mut().zip(authors) {
                    *slot = (share, aid);
                }
            });
        self.stowage
            .ditf::<YearlyCitationsMarker, HitPapers, _>(cy_eras.into_vec(), "era");
        self.stowage
            .ditf::<ExpectedEraMarker, HitPapers, _>(expected_eras.into_vec(), "expected-era");
        self.stowage.ditf::<ExpectedTotalMarker, HitPapers, _>(
            expected_totals.into_vec(),
            "expected-total",
        );
        self.stowage.add_iter_owned::<VarAttBuilder, _, _>(
            cy_counts.to_vec().into_iter(),
            "hit-paper-yearly-citations",
        );
        self.stowage
            .ditf::<TopJournalMarker, HitPapers, _>(top5_journals.into_vec(), "top-journals");
        self.stowage
            .ditf::<Top15AuthorMarker, HitPapers, _>(top_authors.into_vec(), "top-paper-authors");
        self.stowage.ditf::<TopNPaperSfMarker, HitPapers, _>(
            top5_paper_sfs.into_vec(),
            "top-paper-subfields",
        );
        self.stowage.ditf::<TopNCitingSfMarker, HitPapers, _>(
            top5_citing_sfs.into_vec(),
            "top-citing-subfields",
        );
    }
}

pub fn main(stowage: Stowage) -> io::Result<()> {
    let wts = stowage.get_entity_interface::<WorkTopSource, QuickestBox>();
    let sf_works = stowage.get_entity_interface::<SubfieldWorks, QuickestVBox>();
    let cd = CiteDeriver::new(stowage, wts, &sf_works.0);
    cd.hit_paper_atts();
    cd.stowage.write_code()?;
    Ok(())
}
