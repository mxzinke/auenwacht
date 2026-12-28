//! When it rains, and how long the ground stays wet. It follows from the seed of the village and the clock, so nothing of it is saved:
//! the same village has the same weather, another one has its own, and nobody can tell from yesterday what comes tomorrow.
use crate::{TAG, kalender};

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Hours of a year.
#[cfg(test)]
const JAHR: f64 = kalender::JAHR as f64 * 24.;
/// Once in so many hours a front has its chance to come.
const FACH: f64 = 9.;
/// None reaches further than this from its middle.
const LANG: f64 = 4.7;
/// Dry and wet spells last about so long. They are no neighbours of the hours above, so none begins where a front does.
const LAGE: f64 = 66.;
/// Hours from one turn of the cold to the next.
const WELLE: f64 = 27.;
/// The first morning is dry: whoever begins has other things to look at.
const TROCKEN: f64 = 16.;
/// By season: how likely a front is at each chance, how long it lasts at least and at most.
const JE_ZEIT: [(f32, f32, f32); 4] = [(0.40, 0.8, 4.5), (0.27, 0.6, 3.5), (0.33, 1.6, 8.5), (0.34, 1.6, 8.)];

/// The great market still stands under coloured leaves, the first night of winter brings the snow.
pub fn winter(jahr: f32) -> f32 {
    stufe(0.742, 0.8, jahr) * stufe(1., 0.94, jahr)
}
fn stunden(zeit: f64) -> f64 {
    zeit / TAG as f64 * 24.
}
fn gang(stunde: f64) -> f32 {
    kalender::gang(stunde / 24. * TAG as f64)
}
/// One front: the hour of its middle, how long and how hard it comes down, and whether there is lightning in it.
#[derive(Clone, Copy)]
struct Front {
    mitte: f64,
    lang: f32,
    stark: f32,
    blitzt: bool,
}
impl Front {
    fn um(&self, h: f64) -> f32 {
        let d = (h - self.mitte).abs() as f32 - self.lang / 2.;
        self.stark * stufe(0.35, -0.3, d)
    }
}
/// The sky over one village.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Himmel(pub u64);
impl Himmel {
    /// Chance that is always the same for this village, this number and this question.
    fn los(self, k: i64, frage: u64) -> f32 {
        let mut x = self.0.wrapping_mul(0xa076_1d64_78bd_642f) ^ (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (frage + 1).wrapping_mul(0xd1b5_4a32_d192_ed03);
        for m in [0xbf58_476d_1ce4_e5b9, 0x94d0_49bb_1331_11eb] {
            x = (x ^ (x >> 30)).wrapping_mul(m);
        }
        ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    /// The front of this chance, if it comes and is over the village at some time from `von` to `bis`.
    fn front_im(self, k: i64, von: f64, bis: f64) -> Option<Front> {
        let mitte = (k as f64 + self.los(k, 0) as f64) * FACH;
        if mitte < TROCKEN || mitte < von - LANG || mitte > bis + LANG {
            return None;
        }
        let j = (gang(mitte) * 4.) as usize % 4;
        let (chance, kurz, lang) = JE_ZEIT[j];
        let lage = self.los((mitte / LAGE + self.los(0, 1) as f64).floor() as i64, 2);
        let lage = if lage < 0.35 {
            0.35
        } else if lage > 0.7 {
            1.7
        } else {
            1.
        };
        // In summer it gathers through the hot hours.
        let schwuel = j == 1 && (12. ..20.).contains(&mitte.rem_euclid(24.));
        let tageszeit = if j != 1 {
            1.
        } else if schwuel {
            1.6
        } else {
            0.7
        };
        (self.los(k, 3) < chance * lage * tageszeit).then(|| Front {
            mitte,
            lang: kurz + (lang - kurz) * self.los(k, 4).powi(2),
            stark: 0.5 + 0.5 * self.los(k, 5).sqrt(),
            blitzt: self.los(k, 6) < if schwuel { 0.9 } else { 0.4 },
        })
    }
    fn fronten(self, von: f64, bis: f64) -> impl Iterator<Item = Front> {
        let k = |h: f64| (h / FACH).floor() as i64;
        (k(von - LANG)..=k(bis + LANG)).filter_map(move |k| self.front_im(k, von, bis))
    }
    /// How hard it comes down at this hour since the beginning, rain or snow, 0 to 1. It swells and dies away, also across midnight.
    pub fn front(self, h: f64) -> f32 {
        self.fronten(h, h).map(|f| f.um(h)).fold(0., f32::max)
    }
    /// What is still wet from the last hours.
    pub fn feucht(self, h: f64) -> f32 {
        let nach = |f: Front| (0..=16).map(|i| i as f32 * 0.25).map(|vor| f.um(h - vor as f64) * stufe(4., 0., vor)).fold(0., f32::max);
        self.fronten(h - 4., h).map(nach).fold(0., f32::max)
    }
    /// Mud, 0 to 1. Frozen ground is firm.
    pub fn nass(self, zeit: f64) -> f32 {
        let h = stunden(zeit);
        self.feucht(h) * (1. - winter(gang(h)))
    }
    /// It comes down right now, hard enough to pull up a hood. In the cold it is snow, that is another matter.
    pub fn schuettet(self, zeit: f64) -> bool {
        let h = stunden(zeit);
        self.front(h) * (1. - winter(gang(h))) > 0.35
    }
    /// Rain or snow: nothing that has to stay dry lies in the open.
    pub fn faellt(self, zeit: f64) -> bool {
        self.front(stunden(zeit)) > 0.35
    }
    /// Lightning, 0 to 1: some fronts of the warm months bring it, most of all on a hot afternoon, others are only wet.
    pub fn gewitter(self, zeit: f64) -> f32 {
        let h = stunden(zeit);
        let warm = stufe(0.12, 0.2, gang(h)) * stufe(0.64, 0.56, gang(h));
        if warm == 0. { 0. } else { warm * self.fronten(h, h).filter(|f| f.blitzt).map(|f| f.um(h)).fold(0., f32::max) }
    }
    /// How thick the mist lies on the meadows this morning, 0 to 1. Most of all in autumn, after a clear summer night hardly at all.
    pub fn nebel(self, h: f64) -> f32 {
        let herbst = (0.5 - 0.5 * ((gang(h) - 0.12) * std::f32::consts::TAU).cos()).powi(2);
        let los = self.los((h / 24.).floor() as i64, 7);
        stufe(0.85 - 0.7 * herbst, 1.1 - 0.5 * herbst, los).max(0.12)
    }
    /// Where wind and fair-weather clouds of this village begin their round, in hours.
    pub fn versatz(self) -> f64 {
        self.los(0, 8) as f64 * 4000.
    }
    /// Frost adds up hour by hour. The first centimetres come quickly, under thick ice the water hardly notices the cold.
    /// Clear nights count more than snow clouds and noon. Like the mud it follows from clock and seed alone.
    /// In a hard winter it freezes `hart` times as fast.
    pub fn eis(self, zeit: f64, hart: f32) -> Eis {
        let jahr = kalender::JAHR as f64 * 24.;
        let jetzt = zeit / TAG as f64 * 24.;
        let h = kalender::gang_genau(zeit) * jahr;
        // By how much an hour of it counts: the longer the winter is lived through, the less.
        let je = 384. / jahr as f32;
        let ab = 0.742 * jahr;
        let seit = if h >= ab {
            h - ab
        } else if h < 40. / je as f64 * hart as f64 && kalender::jahr((zeit / TAG as f64) as u32) > 0 {
            h + jahr - ab
        } else {
            return Eis::default();
        };
        let (mut frost, mut weg) = (0f32, 0f32);
        for i in 0..seit.ceil() as u32 {
            let teil = (seit - i as f64).min(1.) as f32 * je;
            let t = jetzt - seit + i as f64 + 0.5;
            let j = ((ab + i as f64 + 0.5) / jahr).fract() as f32;
            let kalt = winter(j);
            let mittag = ((t % 24. - 14.) as f32 * std::f32::consts::TAU / 24.).cos();
            frost += hart * teil * kalt * (1. - 0.3 * mittag) * (1. - 0.4 * self.front(t));
            if !(0.2..0.9).contains(&j) {
                weg += teil * (1. - kalt) * 0.62 * (1. + 0.5 * mittag);
            }
        }
        let ganz = (8.5 * frost).sqrt();
        if weg >= ganz { Eis::default() } else { Eis { dick: ganz - weg, tau: weg / ganz } }
    }
    /// How deep the snow of the last day lies, 0 to 1. It settles and is trodden down, so the older counts less.
    pub fn schneetief(self, zeit: f64) -> f32 {
        let h = stunden(zeit);
        let weiss = winter(gang(h));
        if weiss <= 0. {
            return 0.;
        }
        let fiel: f32 = (0..20).map(|i| self.front(h - i as f64) * (1. - i as f32 / 20.)).sum();
        (fiel / 5.).min(1.) * weiss
    }
    /// How much more the ovens want than on a usual winter day: in a cold spell under clear sky half as much again, under snow clouds
    /// a little less. Each village has its own spells.
    pub fn kaelte(self, zeit: f64) -> f32 {
        let h = stunden(zeit);
        let weiss = winter(gang(h));
        if weiss <= 0. {
            return 1.;
        }
        let wolken = (0..9).map(|i| self.front(h + i as f64 - 4.)).sum::<f32>() / 9.;
        let (k, f) = ((h / WELLE).floor() as i64, (h / WELLE).fract() as f32);
        let v = self.los(k, 9) + (self.los(k + 1, 9) - self.los(k, 9)) * stufe(0., 1., f);
        1. + weiss * (0.5 * stufe(0.45, 0.75, v) * (1. - wolken) - 0.1 * wolken)
    }
}
/// Ice on a quiet bay: centimetres, and how much of it the thaw has eaten, 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Eis {
    pub dick: f32,
    pub tau: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    const DOERFER: std::ops::Range<u64> = 0..24;
    /// Every quarter of an hour of so many years: does something come down?
    fn faellt(s: u64, jahre: usize) -> Vec<bool> {
        (0..jahre * JAHR as usize * 4).map(|i| Himmel(s).front(i as f64 / 4.) > 0.35).collect()
    }
    /// Hours of rain or snow, one after the other.
    fn dauern(v: &[bool]) -> Vec<f32> {
        v.chunk_by(|a, b| a == b).filter(|c| c[0]).map(|c| c.len() as f32 / 4.).collect()
    }
    /// A handful of storms in a warm year, none in the snow, and never without rain.
    #[test]
    fn gewitter_gehoeren_in_den_sommer() {
        let (mut ganz, mut leer) = (0, 0);
        for s in DOERFER {
            for j in 0..4 {
                let (mut zahl, mut an) = (0, false);
                for i in 0..JAHR as usize * 4 {
                    let zeit = (kalender::im_jahre(j as u32 + 1, 0) as f64 * 24. + i as f64 / 4.) * TAG as f64 / 24.;
                    let g = Himmel(s).gewitter(zeit);
                    assert!(g == 0. || Himmel(s).schuettet(zeit) || g < 0.36);
                    let teil = i as f32 / (JAHR as f32 * 4.);
                    assert!(g == 0. || (0.1..0.65).contains(&teil));
                    zahl += (g > 0.5 && !an) as u32;
                    an = g > 0.5;
                }
                assert!(zahl <= 13, "Dorf {s}, Jahr {j}: {zahl}");
                (ganz, leer) = (ganz + zahl, leer + (zahl == 0) as u32);
            }
        }
        let n = DOERFER.end as u32 * 4;
        assert!((3 * n..15 * n / 2).contains(&ganz) && leer * 8 <= n, "{ganz} Gewitter in {n} Jahren, {leer} ohne eins");
    }
    /// Another village has other weather, the same one always its own, and the next year is not like this one.
    #[test]
    fn jedes_dorf_hat_sein_wetter() {
        let alle: Vec<_> = DOERFER.map(|s| faellt(s, 2)).collect();
        for (s, v) in alle.iter().enumerate() {
            assert_eq!(*v, faellt(s as u64, 2));
            let nass = |v: &[bool]| v.iter().filter(|x| **x).count() as f32;
            let zugleich = |a: &[bool], b: &[bool]| a.iter().zip(b).filter(|(a, b)| **a && **b).count() as f32;
            let (a, b) = v.split_at(v.len() / 2);
            assert!(zugleich(a, b) < 0.5 * nass(a), "Dorf {s}: jedes Jahr dasselbe");
            for w in &alle[..s] {
                assert!(zugleich(v, w) < 0.45 * nass(v), "Dorf {s} hat das Wetter eines anderen");
            }
            assert!((0.03..0.2).contains(&(nass(v) / v.len() as f32)), "Dorf {s}: {}", nass(v) / v.len() as f32);
        }
    }
    /// Whoever has watched for days knows no better when the next rain comes: no distance between two of them comes back again and again.
    #[test]
    fn niemand_sagt_den_regen_voraus() {
        for s in DOERFER {
            let v = faellt(s, 6);
            let nass = v.iter().filter(|x| **x).count() as f32 / v.len() as f32;
            // From half a day to a week. Nearer than that it is the same wet spell.
            for k in 48..672 {
                let (n, wieder) = v.iter().zip(&v[k..]).filter(|x| *x.0).fold((0, 0), |(n, w), x| (n + 1, w + *x.1 as u32));
                assert!(wieder as f32 / (n as f32) < nass + 0.2, "Dorf {s}: {} h nach dem Regen regnet es zu {wieder} von {n}", k as f32 / 4.);
            }
            let d = dauern(&v);
            let (kurz, lang) = (d.iter().filter(|d| **d < 1.5).count(), d.iter().filter(|d| **d > 4.5).count());
            assert!(kurz * 10 > d.len() && lang * 14 > d.len(), "Dorf {s}: {kurz} Schauer, {lang} lange Regen von {}", d.len());
        }
    }
    /// Short showers in summer, long rain in autumn, and the first morning is dry everywhere.
    #[test]
    fn das_wetter_passt_zur_jahreszeit() {
        let mut nass = [0.; 4];
        for s in DOERFER {
            let v = faellt(s, 6);
            assert!(!v[..48].contains(&true), "Dorf {s} beginnt im Regen");
            v.iter().enumerate().filter(|x| *x.1).for_each(|(i, _)| nass[kalender::jahreszeit(i as u32 / 96) as usize] += 0.25 / (6. * DOERFER.end as f32));
        }
        assert!(nass[1] < nass[0] && nass[1] * 1.4 < nass[2] && nass[1] > 4., "{nass:?}");
    }
    #[test]
    fn nebel_liegt_vor_allem_im_herbst() {
        let dicht = |von: usize| DOERFER.flat_map(|s| (von..von + 4).map(move |t| Himmel(s).nebel(t as f64 * 24. + 6.))).filter(|n| *n > 0.5).count();
        let (sommer, herbst) = (dicht(kalender::im_jahre(1, kalender::JAHRESZEIT) as usize), dicht(kalender::im_jahre(1, kalender::HERBST) as usize));
        assert!(herbst > 2 * sommer && herbst < 90, "{sommer} {herbst} von 96");
    }
}
