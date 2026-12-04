//! Countries tied by borders, region and history: what sets a country's timeline peers beside it
//! ahead of countries of a like output elsewhere.

use crate::timeline::TIMELINE;

// Countries by semantic id (ISO 3166 alpha-3, alpha-2 for one without), in groups that tie each two
// members by the group's `Tie`. A pair's closeness is the sum over the groups it shares; an id
// without a page ties nothing.
pub const COUNTRY_TIES: &[CountryTie] = {
    use self::Tie::*;
    &[
        tie(Powers, &["usa", "chn", "gbr", "deu", "fra", "jpn"]),
        // Europe
        tie(Neighbours, &["pol", "cze", "svk", "hun"]),
        tie(Neighbours, &["cze", "svk"]),
        tie(
            Neighbours,
            &["hun", "svk", "rou", "srb", "hrv", "svn", "aut", "ukr"],
        ),
        tie(Neighbours, &["deu", "aut", "che", "lie", "lux"]),
        tie(Neighbours, &["bel", "nld", "lux"]),
        tie(
            Neighbours,
            &[
                "dnk", "nor", "swe", "fin", "isl", "fro", "grl", "ala", "sjm",
            ],
        ),
        tie(Neighbours, &["est", "lva", "ltu"]),
        tie(Neighbours, &["gbr", "irl", "imn", "jey", "ggy"]),
        tie(Neighbours, &["esp", "prt", "and", "gib"]),
        tie(Neighbours, &["ita", "smr", "vat", "mlt"]),
        tie(Neighbours, &["fra", "mco"]),
        tie(
            Neighbours,
            &["svn", "hrv", "bih", "srb", "mne", "mkd", "xk"],
        ),
        tie(Neighbours, &["alb", "srb", "mne", "mkd", "xk", "bih"]),
        tie(Neighbours, &["rou", "bgr", "srb", "mda"]),
        tie(Neighbours, &["rou", "mda"]),
        tie(Neighbours, &["grc", "cyp"]),
        tie(Neighbours, &["rus", "ukr", "blr"]),
        tie(
            Region,
            &[
                "deu", "aut", "che", "lie", "pol", "cze", "svk", "hun", "svn",
            ],
        ),
        tie(
            Region,
            &[
                "svn", "hrv", "bih", "srb", "mne", "mkd", "xk", "alb", "bgr", "rou", "grc", "cyp",
                "mda", "tur",
            ],
        ),
        tie(
            Region,
            &[
                "rus", "ukr", "blr", "mda", "rou", "bgr", "pol", "cze", "svk", "hun",
            ],
        ),
        tie(
            Region,
            &[
                "fra", "bel", "nld", "lux", "deu", "che", "aut", "gbr", "irl", "mco", "lie",
            ],
        ),
        tie(
            Region,
            &[
                "esp", "prt", "ita", "grc", "mlt", "cyp", "smr", "vat", "and", "gib",
            ],
        ),
        tie(
            Region,
            &[
                "dnk", "nor", "swe", "fin", "isl", "est", "lva", "ltu", "gbr", "irl", "fro", "grl",
                "ala", "sjm",
            ],
        ),
        tie(Region, &["tur", "bgr", "rou", "ukr", "rus", "geo", "mda"]),
        tie(
            Region,
            &["aut", "hun", "cze", "svk", "svn", "hrv", "bih", "srb"],
        ),
        tie(Region, &["pol", "cze", "svk", "hun", "rou", "bgr", "alb"]),
        tie(
            Region,
            &[
                "rus", "ukr", "blr", "mda", "est", "lva", "ltu", "geo", "arm", "aze", "kaz", "uzb",
                "tkm", "kgz", "tjk",
            ],
        ),
        tie(Region, &["fra", "bel", "che", "lux", "mco"]),
        tie(
            Sphere,
            &[
                "aut", "bel", "bgr", "hrv", "cyp", "cze", "dnk", "est", "fin", "fra", "deu", "grc",
                "hun", "irl", "ita", "lva", "ltu", "lux", "mlt", "nld", "pol", "prt", "rou", "svk",
                "svn", "esp", "swe",
            ],
        ),
        // Central Asia, the Caucasus and the Middle East
        tie(Neighbours, &["geo", "arm", "aze"]),
        tie(Neighbours, &["kaz", "uzb", "tkm", "kgz", "tjk"]),
        tie(
            Region,
            &["kaz", "uzb", "tkm", "kgz", "tjk", "geo", "arm", "aze"],
        ),
        tie(Sphere, &["tur", "aze", "kaz", "uzb", "tkm", "kgz"]),
        tie(Neighbours, &["lbn", "syr", "jor", "isr", "pse"]),
        tie(
            Neighbours,
            &["sau", "are", "qat", "kwt", "bhr", "omn", "yem"],
        ),
        tie(Neighbours, &["irn", "irq", "tur", "syr"]),
        tie(Neighbours, &["afg", "irn", "tjk", "pak"]),
        tie(
            Region,
            &[
                "tur", "irn", "irq", "syr", "lbn", "jor", "isr", "pse", "sau", "are", "qat", "kwt",
                "bhr", "omn", "yem", "egy",
            ],
        ),
        tie(
            Sphere,
            &[
                "egy", "sau", "are", "qat", "kwt", "bhr", "omn", "yem", "irq", "syr", "lbn", "jor",
                "pse", "lby", "tun", "dza", "mar", "mrt", "sdn", "som", "dji", "com", "esh",
            ],
        ),
        // Africa
        tie(Neighbours, &["mar", "dza", "tun", "lby", "mrt", "esh"]),
        tie(Neighbours, &["egy", "sdn", "ssd"]),
        tie(Neighbours, &["eth", "eri", "dji", "som"]),
        tie(
            Neighbours,
            &["ken", "uga", "tza", "rwa", "bdi", "ssd", "cod", "som"],
        ),
        tie(Neighbours, &["zaf", "bwa", "na", "lso", "swz"]),
        tie(Neighbours, &["zmb", "zwe", "mwi", "moz"]),
        tie(Neighbours, &["mdg", "mus", "syc", "com", "reu", "myt"]),
        tie(Neighbours, &["nga", "gha", "sle", "lbr", "gmb"]),
        tie(
            Neighbours,
            &["sen", "gmb", "gin", "gnb", "mli", "mrt", "cpv"],
        ),
        tie(
            Neighbours,
            &["sen", "civ", "mli", "bfa", "ner", "tgo", "ben", "gnb"],
        ),
        tie(
            Neighbours,
            &["cmr", "gab", "cog", "caf", "tcd", "gnq", "stp"],
        ),
        tie(Neighbours, &["cod", "cog", "ago", "caf"]),
        tie(
            Region,
            &[
                "nga", "gha", "sen", "civ", "mli", "bfa", "ner", "tgo", "ben", "gin", "gnb", "sle",
                "lbr", "gmb", "cpv", "mrt",
            ],
        ),
        tie(
            Region,
            &[
                "ken", "uga", "tza", "rwa", "bdi", "eth", "eri", "dji", "som", "ssd", "sdn", "mwi",
                "moz", "zmb", "zwe", "mdg", "mus", "syc", "com",
            ],
        ),
        tie(
            Region,
            &[
                "zaf", "bwa", "na", "lso", "swz", "zwe", "zmb", "moz", "mwi", "ago", "mdg", "mus",
            ],
        ),
        tie(
            Region,
            &[
                "cmr", "gab", "cog", "cod", "caf", "tcd", "gnq", "stp", "ago", "bdi", "rwa",
            ],
        ),
        tie(
            Region,
            &["egy", "lby", "tun", "dza", "mar", "sdn", "esh", "mrt"],
        ),
        tie(
            Region,
            &["prt", "bra", "ago", "moz", "cpv", "gnb", "stp", "tls"],
        ),
        tie(
            Region,
            &[
                "ago", "ben", "bwa", "bfa", "bdi", "cpv", "cmr", "caf", "tcd", "com", "cod", "cog",
                "civ", "dji", "gnq", "eri", "swz", "eth", "gab", "gmb", "gha", "gin", "gnb", "ken",
                "lso", "lbr", "mdg", "mwi", "mli", "mrt", "mus", "moz", "na", "ner", "nga", "rwa",
                "stp", "sen", "syc", "sle", "som", "zaf", "ssd", "sdn", "tza", "tgo", "uga", "zmb",
                "zwe", "reu", "myt",
            ],
        ),
        tie(
            Sphere,
            &[
                "dza", "ago", "ben", "bwa", "bfa", "bdi", "cpv", "cmr", "caf", "tcd", "com", "cod",
                "cog", "civ", "dji", "egy", "gnq", "eri", "swz", "eth", "gab", "gmb", "gha", "gin",
                "gnb", "ken", "lso", "lbr", "lby", "mdg", "mwi", "mli", "mrt", "mus", "mar", "moz",
                "na", "ner", "nga", "rwa", "stp", "sen", "syc", "sle", "som", "zaf", "ssd", "sdn",
                "tza", "tgo", "tun", "uga", "zmb", "zwe", "esh", "reu", "myt",
            ],
        ),
        tie(
            Sphere,
            &[
                "fra", "bel", "sen", "civ", "mli", "bfa", "ner", "tgo", "ben", "gin", "cmr", "gab",
                "cog", "cod", "caf", "tcd", "mdg", "com", "dji", "mrt",
            ],
        ),
        // The Americas
        tie(Neighbours, &["usa", "can", "mex"]),
        tie(Neighbours, &["arg", "chl", "ury", "pry"]),
        tie(Neighbours, &["arg", "bra", "ury", "pry", "bol"]),
        tie(Neighbours, &["col", "per", "ecu", "bol", "ven"]),
        tie(Neighbours, &["guy", "sur", "guf"]),
        tie(
            Neighbours,
            &["gtm", "blz", "hnd", "slv", "nic", "cri", "pan"],
        ),
        tie(Neighbours, &["mex", "gtm", "blz", "slv", "hnd"]),
        tie(Neighbours, &["cub", "dom", "hti", "pri", "jam"]),
        tie(
            Region,
            &[
                "atg", "brb", "dma", "grd", "kna", "lca", "vct", "tto", "aia", "msr", "vgb", "vir",
                "glp", "mtq", "sxm", "cuw", "abw", "bes", "bhs", "jam", "tca", "cym",
            ],
        ),
        tie(
            Region,
            &[
                "arg", "chl", "ury", "pry", "bra", "bol", "per", "ecu", "col", "ven", "guy", "sur",
                "guf",
            ],
        ),
        tie(
            Region,
            &[
                "gtm", "blz", "hnd", "slv", "nic", "cri", "pan", "cub", "dom", "hti", "pri", "jam",
                "mex",
            ],
        ),
        tie(Region, &["usa", "gbr", "can", "aus", "nzl", "irl"]),
        tie(
            Region,
            &[
                "mex", "gtm", "blz", "hnd", "slv", "nic", "cri", "pan", "cub", "dom", "hti", "pri",
                "jam", "tto", "bhs", "brb", "col", "ven", "ecu", "per", "bol", "chl", "arg", "ury",
                "pry", "bra", "guy", "sur", "guf",
            ],
        ),
        tie(
            Sphere,
            &[
                "esp", "mex", "gtm", "hnd", "slv", "nic", "cri", "pan", "cub", "dom", "pri", "col",
                "ven", "ecu", "per", "bol", "chl", "arg", "ury", "pry",
            ],
        ),
        // Asia and Oceania
        tie(Neighbours, &["chn", "twn", "hkg", "mac"]),
        tie(Neighbours, &["kor", "prk"]),
        tie(
            Neighbours,
            &["chn", "jpn", "kor", "twn", "hkg", "mac", "mng", "prk"],
        ),
        tie(Neighbours, &["tha", "vnm", "lao", "khm", "mmr"]),
        tie(Neighbours, &["idn", "mys", "sgp", "brn", "phl", "tls"]),
        tie(Neighbours, &["mys", "sgp", "brn", "idn"]),
        tie(
            Region,
            &[
                "tha", "vnm", "lao", "khm", "mmr", "idn", "mys", "sgp", "brn", "phl", "tls",
            ],
        ),
        tie(
            Sphere,
            &[
                "chn", "jpn", "kor", "twn", "hkg", "mac", "mng", "prk", "tha", "vnm", "lao", "khm",
                "mmr", "idn", "mys", "sgp", "brn", "phl", "tls",
            ],
        ),
        tie(
            Neighbours,
            &["ind", "pak", "bgd", "lka", "npl", "btn", "mdv"],
        ),
        tie(
            Region,
            &["afg", "ind", "pak", "bgd", "lka", "npl", "btn", "mdv"],
        ),
        tie(Neighbours, &["aus", "nzl"]),
        tie(Neighbours, &["fji", "png", "vut", "slb", "ncl"]),
        tie(
            Neighbours,
            &["wsm", "ton", "tuv", "niu", "cok", "pyf", "asm"],
        ),
        tie(Neighbours, &["plw", "fsm", "kir", "gum", "mnp"]),
        tie(
            Region,
            &[
                "aus", "nzl", "fji", "png", "wsm", "ton", "vut", "slb", "kir", "tuv", "plw", "fsm",
                "ncl", "pyf", "asm", "gum", "mnp", "niu", "cok",
            ],
        ),
    ]
};

// What sharing a group of `COUNTRY_TIES` makes two countries: neighbours by border and shared past,
// a region, a wider sphere of language or history, or two of the largest research systems, which
// compare with one another wherever they are.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tie {
    Neighbours,
    Region,
    Sphere,
    Powers,
}

pub struct CountryTie {
    pub tie: Tie,
    pub members: &'static [&'static str],
}

// How close two countries are: the weight of the ties they share that a gap in size weakens, and of
// those it does not.
#[derive(Clone, Copy, Default)]
struct Closeness {
    fading: u8,
    lasting: u8,
}

impl Tie {
    const fn weight(self) -> u8 {
        match self {
            Self::Neighbours | Self::Powers => 3,
            Self::Region => 2,
            Self::Sphere => 1,
        }
    }
}

impl Closeness {
    const fn is_none(self) -> bool {
        self.fading == 0 && self.lasting == 0
    }

    // The pull towards a country `size_ratio` times as large as the one whose peers are picked.
    fn pull(self, size_ratio: f64) -> f64 {
        let fade = (TIMELINE.tie_size_ratio * size_ratio).min(1.0);
        TIMELINE.tie_pull * (f64::from(self.fading) * fade + f64::from(self.lasting))
    }
}

// Every pair's closeness by `COUNTRY_TIES`, `sems` giving each country's semantic id.
// O(countries² + Σ group size × countries + Σ group size²).
fn closeness(sems: &[impl AsRef<str>]) -> Vec<Vec<Closeness>> {
    let n = sems.len();
    let at = |sem: &str| sems.iter().position(|s| s.as_ref() == sem);
    let mut out = vec![vec![Closeness::default(); n]; n];
    for group in COUNTRY_TIES {
        let members: Vec<usize> = group.members.iter().filter_map(|&m| at(m)).collect();
        for &a in &members {
            for &b in members.iter().filter(|&&b| b != a) {
                let pair = &mut out[a][b];
                match group.tie {
                    Tie::Powers => pair.lasting += group.tie.weight(),
                    _ => pair.fading += group.tie.weight(),
                }
            }
        }
    }
    out
}

/// Each country's `N` timeline peers among those with a page, 0 padding a row and filling a
/// country without one. First the `N − TIMELINE.distant_peers` nearest by `distance` (the
/// Euclidean distance between two countries' peer embeddings) less `TIMELINE.tie_pull` for each
/// unit of closeness, a tie but `Tie::Powers` pulling a country more than `TIMELINE.tie_size_ratio`
/// times smaller (by `sizes`) in proportion to its size; then the `TIMELINE.distant_peers` nearest
/// by `distance` among those it shares no group with, any slot left filled by the next nearest so
/// pulled. O(countries² log countries).
pub fn tied_peers<const N: usize>(
    sems: &[impl AsRef<str>],
    has_page: &[bool],
    sizes: &[f64],
    distance: impl Fn(usize, usize) -> f64,
) -> Vec<[usize; N]> {
    let close = closeness(sems);
    let n_close = N - TIMELINE.distant_peers;
    (0..sems.len())
        .map(|i| {
            let mut row = [0; N];
            if !has_page[i] {
                return row;
            }
            let by = |key: &dyn Fn(usize) -> f64| {
                let mut cands: Vec<(f64, usize)> = (0..sems.len())
                    .filter(|&j| j != i && has_page[j])
                    .map(|j| (key(j), j))
                    .collect();
                cands.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                cands.into_iter().map(|(_, j)| j)
            };
            let pulled: Vec<usize> =
                by(&|j| distance(i, j) - close[i][j].pull(sizes[j] / sizes[i])).collect();
            let mut picked: Vec<usize> = pulled.iter().copied().take(n_close).collect();
            let distant: Vec<usize> = by(&|j| distance(i, j))
                .filter(|&j| close[i][j].is_none() && !picked.contains(&j))
                .take(TIMELINE.distant_peers)
                .collect();
            picked.extend(distant);
            let rest: Vec<usize> = pulled.into_iter().filter(|j| !picked.contains(j)).collect();
            picked.extend(rest.into_iter().take(N.saturating_sub(picked.len())));
            for (slot, p) in row.iter_mut().zip(picked) {
                *slot = p;
            }
            row
        })
        .collect()
}

const fn tie(tie: Tie, members: &'static [&'static str]) -> CountryTie {
    CountryTie { tie, members }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::N_RANKED_TIMELINE_PEERS;

    // Peers of `sems[1]` by an output on one log axis, its size, every id with a page but the first.
    fn peers_of(sems: &[&str], output: &[f64]) -> Vec<String> {
        let has_page: Vec<bool> = sems.iter().map(|s| !s.is_empty()).collect();
        let sizes: Vec<f64> = output.iter().map(|o| o.exp()).collect();
        let rows = tied_peers::<N_RANKED_TIMELINE_PEERS>(sems, &has_page, &sizes, |a, b| {
            (output[a] - output[b]).abs()
        });
        assert_eq!(rows[0], [0; N_RANKED_TIMELINE_PEERS]);
        rows[1].iter().map(|&p| sems[p].to_string()).collect()
    }

    #[test]
    fn neighbours_come_first_and_the_like_countries_elsewhere_take_the_distant_slots() {
        let sems = [
            "", "hun", "svk", "aut", "chl", "arg", "cze", "rou", "srb", "hrv", "svn", "pol", "ukr",
            "bgr", "tha",
        ];
        let output = [
            0.0, 11.0, 10.3, 11.2, 11.05, 11.1, 11.4, 11.0, 10.2, 10.1, 10.0, 12.0, 10.8, 10.0,
            11.02,
        ];
        let peers = peers_of(&sems, &output);
        let n_close = peers.len() - TIMELINE.distant_peers;
        let elsewhere = ["chl", "arg", "tha"];
        assert!(peers[..n_close]
            .iter()
            .all(|p| !elsewhere.contains(&p.as_str())));
        assert_eq!(peers[n_close..], ["tha", "chl"][..TIMELINE.distant_peers]);
        assert_eq!(peers[0], "svk");
    }

    #[test]
    fn a_large_country_s_far_smaller_neighbours_give_way_to_the_other_largest() {
        let sems = [
            "", "usa", "can", "mex", "gbr", "chn", "deu", "fra", "jpn", "ita", "aus", "esp", "kor",
            "nld",
        ];
        let output = [
            0.0, 16.2, 14.44, 13.0, 15.04, 16.0, 14.89, 14.56, 14.66, 14.48, 14.33, 14.32, 14.18,
            13.85,
        ];
        let peers = peers_of(&sems, &output);
        let mut largest = peers[..5].to_vec();
        largest.sort();
        assert_eq!(largest, ["chn", "deu", "fra", "gbr", "jpn"]);
        assert!(peers[5..].contains(&"can".to_string()));
        assert!(!peers.contains(&"mex".to_string()));
    }
}
