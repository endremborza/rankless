//! Expected citations: what a paper of its comparison group usually receives in each citing year.
//! The comparison group is the paper score's bar's: the paper's subfields in its publication year,
//! blended with those subfields at the same age from any year and with its year across all fields,
//! by the `PAPER_SCORE` weights, a subfield-year under `sf_year_min_papers` taking its year's.
//! Built in one pass over the citation links; a paper's series is then its subfield rows averaged.

use dmove::UnsignedNumber;

use crate::{
    env_consts::{FINAL_YEAR, START_YEAR},
    metrics::PAPER_SCORE,
};

// Year indices, `START_YEAR` at 0, the publication and the citing side alike.
pub const N_YEARS: usize = (FINAL_YEAR - START_YEAR) as usize + 1;

const CELL: usize = N_YEARS * N_YEARS;
const N_AGES: usize = 2 * N_YEARS - 1;

// Blended expected citations by (subfield row, publication year, citing year), each citing-year
// series contiguous; the row after the last subfield is a paper without one, which takes its
// year's. `totals` holds each series' sum, the all-time expectation.
pub struct ExpectedTable {
    n_sf: usize,
    cells: Box<[f32]>,
    totals: Box<[f32]>,
}

// What one pass over the citation links yields: the table; each subfield's share of all citations
// by the citing paper's subfields, a paper in several counting for each; and every citation link by
// the citing paper's year.
pub struct CitationPass {
    pub table: ExpectedTable,
    pub citing_shares: Box<[f32]>,
    pub citations: [u32; N_YEARS],
}

// Citation sums and paper counts by group, the raw material of the means.
struct Counts {
    sf_year: Vec<f64>,
    year: Vec<f64>,
    sf_papers: Vec<f64>,
    year_papers: Vec<f64>,
    from_sf: Vec<f64>,
}

impl ExpectedTable {
    /// `years[w]` is work `w`'s year index, `subfields(w)` its subfields, `citing(w)` the works
    /// citing it; ids are positions in `years`.
    pub fn build<'a, S, W>(
        n_sf: usize,
        years: &[u8],
        subfields: impl Fn(usize) -> &'a [S] + Sync,
        citing: impl Fn(usize) -> &'a [W] + Sync,
    ) -> CitationPass
    where
        S: UnsignedNumber + 'a,
        W: UnsignedNumber + 'a,
    {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunk = years.len().div_ceil(threads).max(1);
        let counts = std::thread::scope(|s| {
            let handles: Vec<_> = (0..years.len())
                .step_by(chunk)
                .map(|start| {
                    let (subfields, citing) = (&subfields, &citing);
                    s.spawn(move || {
                        let mut c = Counts::new(n_sf);
                        for w in start..(start + chunk).min(years.len()) {
                            c.add(years, w, subfields(w), citing(w), subfields);
                        }
                        c
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("expected-citation counts"))
                .reduce(Counts::merge)
                .unwrap_or_else(|| Counts::new(n_sf))
        });
        let links: f64 = counts.year.iter().sum();
        let shares = counts
            .from_sf
            .iter()
            .map(|n| if links > 0.0 { (n / links) as f32 } else { 0.0 })
            .collect();
        let citations = std::array::from_fn(|t| {
            (0..N_YEARS)
                .map(|p| counts.year[p * N_YEARS + t])
                .sum::<f64>() as u32
        });
        CitationPass {
            table: Self::from_counts(n_sf, &counts),
            citing_shares: shares,
            citations,
        }
    }

    /// The table as stored: its citing-year series, subfield row by subfield row, each row's
    /// publication years in order.
    pub fn from_series(n_sf: usize, series: &[impl AsRef<[f32]>]) -> Self {
        assert_eq!(
            series.len(),
            (n_sf + 1) * N_YEARS,
            "a stored expected-citation table"
        );
        let cells: Box<[f32]> = series
            .iter()
            .flat_map(|s| s.as_ref().iter().copied())
            .collect();
        Self::with_totals(n_sf, cells)
    }

    /// The stored shape, which `from_series` reads back.
    pub fn series(&self) -> impl Iterator<Item = &[f32]> {
        self.cells.chunks_exact(N_YEARS)
    }

    pub fn n_sf(&self) -> usize {
        self.n_sf
    }

    /// A paper's expected citations by citing year from index `from` on, into `out` (its length is
    /// the span), plus its all-time expectation.
    pub fn paper<S: UnsignedNumber>(
        &self,
        sfs: &[S],
        p: usize,
        from: usize,
        out: &mut [f32],
    ) -> f32 {
        out.fill(0.0);
        if sfs.is_empty() {
            return self.add_row(self.n_sf, p, from, 1.0, out);
        }
        let w = 1.0 / sfs.len() as f32;
        sfs.iter()
            .map(|sf| self.add_row(sf.to_usize(), p, from, w, out))
            .sum()
    }

    fn add_row(&self, row: usize, p: usize, from: usize, w: f32, out: &mut [f32]) -> f32 {
        for (o, e) in out.iter_mut().zip(&self.row(row, p)[from..]) {
            *o += w * e;
        }
        w * self.totals[row * N_YEARS + p]
    }

    fn row(&self, row: usize, p: usize) -> &[f32] {
        let at = Self::at(row, p);
        &self.cells[at..at + N_YEARS]
    }

    fn at(row: usize, p: usize) -> usize {
        row * CELL + p * N_YEARS
    }

    fn from_counts(n_sf: usize, c: &Counts) -> Self {
        let mean = |sum: f64, n: f64| if n > 0.0 { sum / n } else { 0.0 };
        let age = |p: usize, t: usize| t + N_YEARS - 1 - p;
        // A subfield at age `t - p`, over every publication year it is observed at.
        let mut age_sums = vec![0.0; n_sf * N_AGES];
        let mut age_papers = vec![0.0; n_sf * N_AGES];
        for sf in 0..n_sf {
            for p in 0..N_YEARS {
                let papers = c.sf_papers[sf * N_YEARS + p];
                for t in 0..N_YEARS {
                    let a = sf * N_AGES + age(p, t);
                    age_sums[a] += c.sf_year[sf * CELL + p * N_YEARS + t];
                    age_papers[a] += papers;
                }
            }
        }
        let ps = &PAPER_SCORE;
        let mut cells = vec![0.0f32; (n_sf + 1) * CELL];
        for p in 0..N_YEARS {
            for t in 0..N_YEARS {
                let year = mean(c.year[p * N_YEARS + t], c.year_papers[p]);
                cells[Self::at(n_sf, p) + t] = year as f32;
                for sf in 0..n_sf {
                    let papers = c.sf_papers[sf * N_YEARS + p];
                    let own = if papers >= ps.sf_year_min_papers as f64 {
                        mean(c.sf_year[sf * CELL + p * N_YEARS + t], papers)
                    } else {
                        year
                    };
                    let a = sf * N_AGES + age(p, t);
                    let blend = ps.w_sf_year * own
                        + ps.w_sf * mean(age_sums[a], age_papers[a])
                        + ps.w_year * year;
                    cells[Self::at(sf, p) + t] = blend as f32;
                }
            }
        }
        Self::with_totals(n_sf, cells.into())
    }

    fn with_totals(n_sf: usize, cells: Box<[f32]>) -> Self {
        let totals = cells
            .chunks_exact(N_YEARS)
            .map(|s| s.iter().sum())
            .collect();
        Self {
            n_sf,
            cells,
            totals,
        }
    }
}

impl Counts {
    fn new(n_sf: usize) -> Self {
        Self {
            sf_year: vec![0.0; n_sf * CELL],
            year: vec![0.0; CELL],
            sf_papers: vec![0.0; n_sf * N_YEARS],
            year_papers: vec![0.0; N_YEARS],
            from_sf: vec![0.0; n_sf],
        }
    }

    fn add<'a, S: UnsignedNumber + 'a, W: UnsignedNumber>(
        &mut self,
        years: &[u8],
        w: usize,
        sfs: &[S],
        citing: &[W],
        subfields: &impl Fn(usize) -> &'a [S],
    ) {
        let p = years[w] as usize;
        self.year_papers[p] += 1.0;
        for sf in sfs {
            self.sf_papers[sf.to_usize() * N_YEARS + p] += 1.0;
        }
        for c in citing {
            let t = years[c.to_usize()] as usize;
            self.year[p * N_YEARS + t] += 1.0;
            for sf in sfs {
                self.sf_year[sf.to_usize() * CELL + p * N_YEARS + t] += 1.0;
            }
            for sf in subfields(c.to_usize()) {
                self.from_sf[sf.to_usize()] += 1.0;
            }
        }
    }

    fn merge(mut self, other: Self) -> Self {
        for (a, b) in [
            (&mut self.sf_year, &other.sf_year),
            (&mut self.year, &other.year),
            (&mut self.sf_papers, &other.sf_papers),
            (&mut self.year_papers, &other.year_papers),
            (&mut self.from_sf, &other.from_sf),
        ] {
            a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `full` papers of subfield 0 and three of subfield 1, all from year 10; each subfield-0 paper
    // is cited twice and each subfield-1 paper once, every citing paper from year 12.
    fn table() -> (ExpectedTable, f64) {
        let full = PAPER_SCORE.sf_year_min_papers;
        let (sparse, cited) = (3, full + 3);
        let n_citing = 2 * full + sparse;
        let mut years = vec![10u8; cited];
        years.extend(vec![12u8; n_citing]);
        let sfs: Vec<Vec<u16>> = (0..years.len())
            .map(|w| match w {
                w if w < full => vec![0],
                w if w < cited => vec![1],
                _ => vec![],
            })
            .collect();
        let citing: Vec<Vec<u32>> = (0..years.len())
            .map(|w| match w {
                w if w < full => vec![(cited + 2 * w) as u32, (cited + 2 * w + 1) as u32],
                w if w < cited => vec![(cited + 2 * full + w - full) as u32],
                _ => vec![],
            })
            .collect();
        let pass = ExpectedTable::build(2, &years, |w| &sfs[w][..], |w| &citing[w][..]);
        assert_eq!(&pass.citing_shares[..], &[0.0, 0.0]);
        let mut citations = [0; N_YEARS];
        citations[12] = n_citing as u32;
        assert_eq!(
            pass.citations, citations,
            "every link once, in its citing year"
        );
        (pass.table, n_citing as f64 / cited as f64)
    }

    #[test]
    fn a_paper_expects_its_blended_groups_and_a_sparse_group_its_year() {
        let (t, year) = table();
        let ps = &PAPER_SCORE;
        let mut out = [0.0f32; 1];
        let own = ps.w_sf_year * 2.0 + ps.w_sf * 2.0 + ps.w_year * year;
        let total = t.paper(&[0u16], 10, 12, &mut out);
        assert!((out[0] as f64 - own).abs() < 1e-5);
        assert!((total as f64 - own).abs() < 1e-5);
        let sparse = ps.w_sf_year * year + ps.w_sf * 1.0 + ps.w_year * year;
        t.paper(&[1u16], 10, 12, &mut out);
        assert!((out[0] as f64 - sparse).abs() < 1e-5);
        t.paper(&[0u16, 1], 10, 12, &mut out);
        assert!((out[0] as f64 - (own + sparse) / 2.0).abs() < 1e-5);
        t.paper::<u16>(&[], 10, 12, &mut out);
        assert!((out[0] as f64 - year).abs() < 1e-5);
        t.paper(&[0u16], 10, 11, &mut out);
        assert_eq!(out[0], 0.0);
    }

    #[test]
    fn a_citing_paper_in_two_subfields_counts_for_both() {
        let years = [0u8, 1, 1];
        let sfs: [&[u16]; 3] = [&[0], &[1], &[0, 1]];
        let citing: [&[u32]; 3] = [&[1, 2], &[], &[]];
        let pass = ExpectedTable::build(2, &years, |w| sfs[w], |w| citing[w]);
        assert_eq!(&pass.citing_shares[..], &[0.5, 1.0]);
    }

    #[test]
    fn the_stored_rows_read_back_into_the_same_table() {
        let (t, _) = table();
        let series: Vec<&[f32]> = t.series().collect();
        let back = ExpectedTable::from_series(t.n_sf(), &series);
        assert_eq!(back.cells, t.cells);
        assert_eq!(back.totals, t.totals);
    }
}
