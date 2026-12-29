//! A whole land from its seed: ranges, waters and soil first, then whoever lives there. One follows from the other.
//! The home of the player is a thrown valley without its mountains, `tal.rs` says how it is made.
use crate::land::{rauschen, stufe};
use crate::orte::*;
use crate::raster::verteilt_ab;
use crate::tal::{Klippe, Riss, See, Talart, zwischen};
use crate::{Land, Ort, Raster, Ware, Welt, Zufall, abstand};
use std::f32::consts::{PI, TAU};

/// Cells a side of a whole land.
const M: usize = 1024 / ZELLE;
/// The picture lays the ground in squares of so many metres, counted from the village.
const KACHEL: f32 = 32.;
/// So far around the village the home valley alone decides.
const HEIM: f32 = 95.;
/// Half as wide as the bare rock on a crest that nobody climbs.
const GRAT: f32 = 6.;

/// Where one gets from one lord to the next, before the ground is there.
struct Durchlass {
    art: Engenart,
    ort: Ort,
    dreh: f32,
    breite: f32,
    lang: f32,
}
/// Everything that is known of a land before its ground is shaped.
pub(crate) struct Weit {
    pub raster: Raster,
    /// The middle of each lordship, ours first, and what lies there in plenty and what does not.
    kerne: Vec<Ort>,
    reich: Vec<Ware>,
    arm: Vec<Ware>,
    boden: Vec<Landstrich>,
    durchlass: Vec<Durchlass>,
    /// Which lordship each cell lies in.
    kammer: Vec<u8>,
    /// At the corners of the cells: what the ranges add, how far the nearest crest is, how rough the country is.
    berg: Vec<f32>,
    grat: Vec<f32>,
    rau: Vec<f32>,
    /// Metres to the water from the middle of each square of 16, so that most of the land need not ask every river.
    pub wasser: Vec<f32>,
    /// For each of these squares the first and the last point of the river that may be near.
    fluss: Vec<(u16, u16)>,
}
impl Weit {
    /// Metres to the bank of the river.
    pub fn zum_fluss(&self, fluss: &[[f32; 3]], p: Ort) -> f32 {
        let [i, j] = self.raster.ab_ecke(p).map(|k| (k / 16.).clamp(0., 63.) as usize);
        let (a, b) = self.fluss.get(j * 64 + i).map_or((0, fluss.len()), |f| (f.0 as usize, f.1 as usize));
        crate::tal::zum_fluss(&fluss[a..b], p)
    }
    /// How far the water is at least a good way off, if it is.
    pub fn fern_vom_wasser(&self, p: Ort) -> Option<f32> {
        let [i, j] = self.raster.ab_ecke(p).map(|k| (k / 16.).floor());
        let innen = (0. ..64.).contains(&i) && (0. ..64.).contains(&j);
        self.wasser.get(j as usize * 64 + i as usize).copied().filter(|u| innen && *u > 75.)
    }
    fn zwischenwert(&self, v: &[f32], p: Ort) -> f32 {
        let [u, w] = self.raster.ab_ecke(p).map(|k| (k / ZELLE as f32).clamp(0., M as f32 - 0.001));
        let (i, j) = (u as usize, w as usize);
        let (a, b) = (u - i as f32, w - j as f32);
        let h = |i: usize, j: usize| v[j * (M + 1) + i];
        (h(i, j) * (1. - a) + h(i + 1, j) * a) * (1. - b) + (h(i, j + 1) * (1. - a) + h(i + 1, j + 1) * a) * b
    }
    /// What ranges and hills add to the ground of the valley.
    pub fn hoehe(&self, p: Ort, s: u32) -> f32 {
        let berg = self.zwischenwert(&self.berg, p);
        let zacken = berg * 0.3 * (rauschen(p[0] / 19., p[1] / 19., s + 3) - 0.5) + berg.min(12.) * 0.16 * (rauschen(p[0] / 6., p[1] / 6., s + 12) - 0.5);
        let rau = self.zwischenwert(&self.rau, p);
        berg + zacken + if rau > 0.1 { rau * (rauschen(p[0] / 74., p[1] / 74., s + 21).powi(2) * 0.8 + 0.2 * rauschen(p[0] / 27., p[1] / 27., s + 22)) } else { 0. }
    }
    /// The crest is bare rock, but for the passes.
    pub fn fels(&self, p: Ort) -> bool {
        self.zwischenwert(&self.grat, p) < GRAT && !self.durchlass.iter().any(|d| d.art == Engenart::Pass && im_streifen(d, p, d.breite / 2.))
    }
    pub fn boden_hier(&self, p: Ort) -> Landstrich {
        self.boden[self.kammer[self.zelle(p)] as usize]
    }
    fn zelle(&self, p: Ort) -> usize {
        let [i, j] = self.raster.ab_ecke(p).map(|k| (k.max(0.) as usize / ZELLE).min(M - 1));
        j * M + i
    }
    fn mitte(&self, z: usize) -> Ort {
        let e = self.raster.ecke();
        [(z % M * ZELLE + ZELLE / 2) as f32 + e[0], (z / M * ZELLE + ZELLE / 2) as f32 + e[1]]
    }
}
fn im_streifen(d: &Durchlass, p: Ort, halb: f32) -> bool {
    let (s, c) = d.dreh.sin_cos();
    let q = [p[0] - d.ort[0], p[1] - d.ort[1]];
    (q[0] * s + q[1] * c).abs() < d.lang / 2. && (q[0] * c - q[1] * s).abs() < halb
}
fn nachbarzellen(z: usize) -> impl Iterator<Item = usize> {
    let (i, j) = (z % M, z / M);
    [(i > 0).then(|| z - 1), (i + 1 < M).then_some(z + 1), (j > 0).then(|| z.wrapping_sub(M)), (j + 1 < M).then_some(z + M)].into_iter().flatten()
}
/// Metres to a line of points, signed by the side, and the nearest of its points.
fn zur_linie(linie: &[[f32; 3]], p: Ort) -> (f32, usize) {
    let mut gut = (f32::MAX, 0);
    for (k, q) in linie.iter().enumerate() {
        let d = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
        if d < gut.0 {
            gut = (d, k);
        }
    }
    let k = gut.1.clamp(1, linie.len() - 2);
    let (a, b) = (linie[k - 1], linie[k + 1]);
    let seite = (b[0] - a[0]) * (p[1] - linie[k][1]) - (b[1] - a[1]) * (p[0] - linie[k][0]);
    (gut.0.sqrt() * seite.signum(), gut.1)
}
/// The angle a river has here, as `[sin, cos]` of its course.
fn lauf(fluss: &[[f32; 3]], k: usize) -> f32 {
    let (a, b) = (fluss[k.saturating_sub(2)], fluss[(k + 2).min(fluss.len() - 1)]);
    (b[0] - a[0]).atan2(b[1] - a[1])
}
/// What each kind of home has too much of, and what it may lack.
fn haushalt(art: Talart) -> (Ware, &'static [Ware]) {
    match art {
        Talart::Auental => (Ware::Stamm, &[Ware::Eisen, Ware::Salz]),
        Talart::Weiherfeld => (Ware::Korn, &[Ware::Stamm, Ware::Eisen]),
        Talart::Steingrund => (Ware::Eisen, &[Ware::Korn, Ware::Fisch]),
        Talart::Flusstal => (Ware::Korn, &[Ware::Eisen, Ware::Salz, Ware::Stein]),
        Talart::Moor => (Ware::Fisch, &[Ware::Korn, Ware::Stein]),
    }
}
/// The staples of a land.
pub const GRUNDWAREN: [Ware; 7] = [Ware::Korn, Ware::Stamm, Ware::Eisen, Ware::Fisch, Ware::Salz, Ware::Wolle, Ware::Stein];
/// On which soil each of them is plenty.
fn boeden(w: Ware) -> &'static [Landstrich] {
    match w {
        Ware::Korn => &[Landstrich::Rodung, Landstrich::Flussaue],
        Ware::Stamm => &[Landstrich::Eichenhain, Landstrich::Nadelwald],
        Ware::Eisen => &[Landstrich::Wacholder, Landstrich::Nadelwald],
        Ware::Fisch => &[Landstrich::Moor, Landstrich::Auwald],
        Ware::Salz => &[Landstrich::Heide, Landstrich::Wacholder],
        Ware::Wolle => &[Landstrich::Hochalm, Landstrich::Heide],
        _ => &[Landstrich::Karst, Landstrich::Hochalm],
    }
}
impl Riss {
    /// The plan of one throw, and the dice for whoever settles there.
    fn gross(saat: u64, versuch: u64, wurf: u64) -> (Self, Zufall) {
        let mut z = Zufall((saat.wrapping_mul(0x9e3779b97f4a7c15) ^ (versuch * 8 + wurf + 1).wrapping_mul(0xd1b54a32d192ed03)) | 1);
        (0..9).for_each(|_| _ = z.zahl());
        let mut riss = Self::wuerfeln_weit(saat, versuch, 250);
        riss.ausweiten(&mut z);
        (riss, z)
    }
    /// The home that was thrown as a valley, and a whole land around it.
    pub(crate) fn ausweiten(&mut self, z: &mut Zufall) {
        // The river comes first: everybody lives on one of its banks.
        if self.wesen.fluss.is_empty() {
            let w = z.zwischen(0., TAU);
            let (a1, a2, l1, l2) = (z.zwischen(30., 72.), z.zwischen(6., 13.), z.zwischen(62., 118.), z.zwischen(19., 29.));
            let (p1, p2, weg, halb) = (z.zwischen(0., TAU), z.zwischen(0., TAU), a1 + a2 + z.zwischen(125., 190.), z.zwischen(5.8, 8.));
            let (s, c) = w.sin_cos();
            self.wesen.fluss = (-250..=250)
                .map(|k| k as f32 * 4.)
                .map(|l| {
                    let q = weg + a1 * (l / l1 + p1).sin() + a2 * (l / l2 + p2).sin();
                    [s * q + c * l, c * q - s * l, halb + 1.6 * (l / 33. + p2).sin()]
                })
                .collect();
        }
        let zum_heim = zur_linie(&self.wesen.fluss, [0., -8.]);
        let hin = self.wesen.fluss[zum_heim.1];
        // The village lies off the middle, away from the river, so that both banks have room.
        let w = hin[0].atan2(hin[1]) + z.zwischen(-0.6, 0.6);
        let weg = (zum_heim.0.abs() * 0.7).clamp(40., 170.) + z.zwischen(-20., 30.);
        let mitte = [weg * w.sin(), weg * w.cos()];
        let raster = Raster::GROSS.ab(mitte.map(|k| (k / KACHEL).round() as i32 * KACHEL as i32 - 512));
        let fluss = self.wesen.fluss.clone();
        // Lords as far from each other as they can be.
        let lords = 2 + z.unter(3);
        let mut kerne = vec![[0., -8.]];
        while kerne.len() <= lords {
            let drueben = kerne.iter().skip(1).filter(|k| zur_linie(&fluss, **k).0 * zum_heim.0 < 0.).count();
            // The first one lives across the river, the second one on our bank, the others where there is room.
            let muss = [Some(true), Some(false)].get(kerne.len() - 1).copied().flatten();
            let mut gut = (f32::MIN, [0.; 2]);
            for _ in 0..260 {
                let e = raster.ecke();
                let p = [0, 1].map(|k| e[k] + z.zwischen(120., 904.));
                let ufer = zur_linie(&fluss, p).0;
                let weit = kerne.iter().map(|k| abstand(*k, p)).fold(f32::MAX, f32::min);
                let falsch = muss.is_some_and(|m| m != (ufer * zum_heim.0 < 0.)) || drueben >= 2 && ufer * zum_heim.0 < 0.;
                let wert = weit.min(430.) + 1.2 * ufer.abs().min(120.) + 0.3 * raster.zum_rand(p).min(160.) - if falsch { 900. } else { 0. };
                if wert > gut.0 {
                    gut = (wert, p);
                }
            }
            kerne.push(gut.1);
        }
        let (reich, arm, boden) = self.wer_was(z, kerne.len());
        let mut weit = Weit {
            raster,
            kerne,
            reich,
            arm,
            boden,
            durchlass: vec![],
            kammer: vec![0; M * M],
            berg: vec![0.; (M + 1) * (M + 1)],
            grat: vec![999.; (M + 1) * (M + 1)],
            rau: vec![0.; (M + 1) * (M + 1)],
            wasser: vec![],
            fluss: vec![],
        };
        let s = self.rausch;
        // Every cell goes to the nearest lord on its bank. The lines between them wander.
        let seite = verteilt_ab(M * M, 1, |c| zur_linie(&fluss, weit.mitte(c)).0 > 0.);
        let bank: Vec<bool> = weit.kerne.iter().map(|k| zur_linie(&fluss, *k).0 > 0.).collect();
        for c in 0..M * M {
            let p = weit.mitte(c);
            let q = [0, 1].map(|k| p[k] + 110. * (rauschen(p[0] / 120., p[1] / 120., s + 31 + k as u32) - 0.5) + 34. * (rauschen(p[0] / 41., p[1] / 41., s + 33 + k as u32) - 0.5));
            let wem = (0..weit.kerne.len()).filter(|&k| bank[k] == seite[c]).min_by(|&a, &b| abstand(q, weit.kerne[a]).total_cmp(&abstand(q, weit.kerne[b])));
            weit.kammer[c] = wem.unwrap_or(0) as u8;
        }
        // A range stands on every border that is no river.
        let mut grenze: Vec<(Ort, [u8; 2])> = vec![];
        for c in 0..M * M {
            let a = weit.kammer[c];
            for d in [(c % M + 1 < M).then_some(c + 1), (c / M + 1 < M).then_some(c + M)].into_iter().flatten() {
                let b = weit.kammer[d];
                if a != b && seite[c] == seite[d] {
                    let (p, q) = (weit.mitte(c), weit.mitte(d));
                    grenze.push(([(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.], [a.min(b), a.max(b)]));
                }
            }
        }
        let mut paare: Vec<[u8; 2]> = grenze.iter().map(|g| g.1).collect();
        paare.sort_unstable();
        paare.dedup();
        for paar in paare {
            let hier: Vec<Ort> = grenze.iter().filter(|g| g.1 == paar).map(|g| g.0).collect();
            // One pass, two where the range is long. Not at the river and not at the end of the world.
            for _ in 0..1 + (hier.len() > 110) as usize {
                let wert = |p: &Ort| {
                    let sonst = weit.durchlass.iter().map(|d| abstand(d.ort, *p)).fold(400., f32::min);
                    zur_linie(&fluss, *p).0.abs().min(90.) + raster.zum_rand(*p).min(110.) + 0.6 * sonst.min(150.) + 30. * rauschen(p[0] / 60., p[1] / 60., s + 37)
                };
                let Some(&o) = hier.iter().max_by(|a, b| wert(a).total_cmp(&wert(b))) else { continue };
                // Across the crest as it runs here.
                let nah: Vec<Ort> = hier.iter().copied().filter(|p| abstand(*p, o) < 26.).collect();
                let m = [0, 1].map(|k| nah.iter().map(|p| p[k]).sum::<f32>() / nah.len() as f32);
                let (xx, zz, xz) = nah.iter().map(|p| [p[0] - m[0], p[1] - m[1]]).fold((0., 0., 0.), |a, d| (a.0 + d[0] * d[0], a.1 + d[1] * d[1], a.2 + d[0] * d[1]));
                let grat = 0.5 * (2. * xz as f32).atan2(xx - zz);
                // `grat` turns from x towards z, a building from z towards x.
                weit.durchlass.push(Durchlass { art: Engenart::Pass, ort: m, dreh: -grat, breite: z.zwischen(9., 17.), lang: 74. });
            }
        }
        // Mountains at some of the rims, and hills by what the country is.
        let saum = [0; 4].map(|_| if z.zahl() < 0.55 { z.zwischen(16., 34.) } else { 0. });
        let hoch: Vec<f32> = (0..30).map(|_| z.zwischen(26., 40.)).collect();
        let hier = verteilt_ab((M + 1) * (M + 1), 1, |k| {
            let (mut berg, mut grat) = (0f32, 999f32);
            let e = raster.ecke();
            let p = [(k % (M + 1) * ZELLE) as f32 + e[0], (k / (M + 1) * ZELLE) as f32 + e[1]];
            let heim = stufe(HEIM - 22., HEIM + 40., abstand(p, [0., -8.]));
            let mut nah = (f32::MAX, 0);
            for (i, g) in grenze.iter().enumerate() {
                let d = (g.0[0] - p[0]).powi(2) + (g.0[1] - p[1]).powi(2);
                if d < nah.0 {
                    nah = (d, i);
                }
            }
            if !grenze.is_empty() {
                let (d, paar) = (nah.0.sqrt(), grenze[nah.1].1);
                let gipfel = hoch[(paar[0] * 5 + paar[1]) as usize % hoch.len()] * (0.7 + 0.6 * rauschen(p[0] / 58., p[1] / 58., s + 35));
                // A pass is a notch: low in the middle, and its flanks are steep.
                let kerbe = weit.durchlass.iter().filter(|d| d.art == Engenart::Pass).map(|d| {
                    let (si, co) = d.dreh.sin_cos();
                    let q = [p[0] - d.ort[0], p[1] - d.ort[1]];
                    (1. - stufe(d.breite * 0.7, d.breite * 0.7 + 30., (q[0] * co - q[1] * si).abs())) * (1. - stufe(d.lang * 0.6, d.lang * 1.3, (q[0] * si + q[1] * co).abs()))
                });
                let kerbe = kerbe.fold(0., f32::max);
                let fuss = 62. + 40. * rauschen(p[0] / 80., p[1] / 80., s + 36);
                berg = heim * gipfel * (1. - stufe(0., fuss, d)) * (1. - 0.86 * kerbe);
                grat = d;
            }
            let [u, v] = raster.ab_ecke(p);
            for (weg, h) in [u, v, 1024. - u, 1024. - v].into_iter().zip(saum) {
                let da = (1. - stufe(0., 74., weg + 40. * (rauschen(p[0] / 50., p[1] / 50., s + 38) - 0.5))) * h * (0.6 + 0.8 * rauschen(p[0] / 47., p[1] / 47., s + 39));
                berg = berg.max(da * heim);
            }
            let wer = weit.kammer[weit.zelle(p)] as usize;
            // Around a village it is level enough to build.
            let dorf = weit.kerne.iter().map(|q| abstand(*q, p)).fold(f32::MAX, f32::min);
            let rau = heim
                * stufe(30., 105., dorf)
                * match weit.boden[wer] {
                    Landstrich::Moor | Landstrich::Auwald => 3.,
                    Landstrich::Rodung | Landstrich::Flussaue => 7.,
                    Landstrich::Heide => 9.,
                    Landstrich::Eichenhain => 13.,
                    _ => 19.,
                };
            (berg, grat, rau)
        });
        for (k, (berg, grat, rau)) in hier.into_iter().enumerate() {
            (weit.berg[k], weit.grat[k], weit.rau[k]) = (berg, grat, rau);
        }
        self.uebergaenge(z, &mut weit, &seite);
        self.gewaesser_und_hoehen(z, &mut weit);
        // Wherever there are heights there are brooks.
        self.wesen.baeche = true;
        // Beyond the home nothing of the thrown valley is left.
        self.nachbarn.truncate(1);
        self.adern.retain(|a| abstand(a.0, [0., 0.]) < 62.);
        self.wesen.paesse.truncate(1);
        let e = raster.ecke();
        let mitte = |k: usize| [(k % 64 * 16 + 8) as f32 + e[0], (k / 64 * 16 + 8) as f32 + e[1]];
        let f = &self.wesen.fluss;
        // One more than half such a square, and past the rim somebody asks for a place beyond it.
        let nah = |k: usize, i: usize| (0..2).all(|a| (f[i][a] - mitte(k)[a]).abs() < 70. + 24.);
        weit.fluss = (0..64 * 64)
            .map(|k| (0..f.len()).filter(|&i| nah(k, i)).fold((0, 0), |s, i| if s.1 == 0 { (i as u16, (i + 2).min(f.len()) as u16) } else { (s.0, (i + 2).min(f.len()) as u16) }))
            .collect();
        self.weit = Some(Box::new(weit));
        let wasser = verteilt_ab(64 * 64, 1, |k| self.ufer(mitte(k)));
        self.weit.as_mut().unwrap().wasser = wasser;
    }
    /// What everybody has too much of, what he lacks and which soil he sits on. The lack of one is the plenty of another.
    fn wer_was(&self, z: &mut Zufall, n: usize) -> (Vec<Ware>, Vec<Ware>, Vec<Landstrich>) {
        let (viel, fehlt) = haushalt(self.art);
        let fehlt = fehlt[z.unter(fehlt.len())];
        let mut rest: Vec<Ware> = GRUNDWAREN.into_iter().filter(|w| *w != viel && *w != fehlt).collect();
        let mut reich = vec![viel, fehlt];
        while reich.len() < n {
            reich.push(rest.remove(z.unter(rest.len())));
        }
        // Whoever has what we lack is not always the same one.
        let k = 1 + z.unter(n - 1);
        reich.swap(1, k);
        // Everybody lacks what the next one in a ring has, so nobody lacks what he has himself.
        let mut arm = vec![fehlt; n];
        let mut frei: Vec<usize> = (0..n).filter(|&i| i != k).collect();
        for i in 1..n {
            let j = (0..frei.len()).filter(|&j| frei[j] != i).max_by_key(|&j| (frei[j] + n - i) % n);
            arm[i] = match j {
                Some(j) => reich[frei.remove(j)],
                None => viel,
            };
        }
        let mut boden: Vec<Landstrich> = vec![];
        for (i, w) in reich.iter().enumerate() {
            let daheim = match self.art {
                Talart::Moor => Some(Landstrich::Moor),
                Talart::Flusstal => Some(Landstrich::Flussaue),
                Talart::Weiherfeld => Some(Landstrich::Rodung),
                Talart::Steingrund => Some(Landstrich::Nadelwald),
                Talart::Auental => Some(Landstrich::Eichenhain),
            };
            let gut = boeden(*w).iter().chain(&Landstrich::ALLE).find(|b| !boden.contains(b));
            boden.push(daheim.filter(|_| i == 0).or(gut.copied()).unwrap_or(Landstrich::Heide));
        }
        (reich, arm, boden)
    }
    /// Fords and bridges: one for each two lords that look at each other across the river.
    fn uebergaenge(&mut self, z: &mut Zufall, weit: &mut Weit, seite: &[bool]) {
        let fluss = self.wesen.fluss.clone();
        // The fords the home was thrown with are there already.
        for &[ax, az, bx, bz, w] in &self.wesen.furten {
            weit.durchlass.push(Durchlass {
                art: Engenart::Furt,
                ort: [(ax + bx) / 2., (az + bz) / 2.],
                dreh: (bx - ax).atan2(bz - az),
                breite: 2. * w,
                lang: (bx - ax).hypot(bz - az),
            });
        }
        let ufer = |k: usize| {
            let (q, w) = (fluss[k], lauf(&fluss, k));
            let quer = [w.cos(), -w.sin()];
            [-1., 1.].map(|v| [q[0] + v * (q[2] + 9.) * quer[0], q[1] + v * (q[2] + 9.) * quer[1]])
        };
        let mut gegenueber: Vec<([u8; 2], usize)> = (3..fluss.len() - 3)
            .filter(|&k| weit.raster.zum_rand([fluss[k][0], fluss[k][1]]) > 60.)
            .filter_map(|k| {
                let [a, b] = ufer(k).map(|p| weit.zelle(p));
                (seite[a] != seite[b]).then(|| ([weit.kammer[a], weit.kammer[b]], k))
            })
            .collect();
        gegenueber.sort_unstable();
        for paar in gegenueber.chunk_by(|a, b| a.0 == b.0).filter(|p| p.len() > 9) {
            let von_haus = weit.durchlass.iter().any(|d| d.art == Engenart::Furt && paar.iter().any(|k| abstand(d.ort, [fluss[k.1][0], fluss[k.1][1]]) < 6.));
            if von_haus {
                continue;
            }
            // Where the range is far and the water runs straight.
            let wert = |k: usize| {
                let p = [fluss[k][0], fluss[k][1]];
                let krumm = zwischen(lauf(&fluss, k - 3), lauf(&fluss, (k + 3).min(fluss.len() - 1)));
                let sonst = weit.durchlass.iter().map(|d| abstand(d.ort, p)).fold(200., f32::min);
                weit.zwischenwert(&weit.grat, p).min(110.) + weit.raster.zum_rand(p).min(120.) - 60. * krumm + 0.3 * sonst - 3. * fluss[k][2]
            };
            let k = paar.iter().map(|k| k.1).max_by(|a, b| wert(*a).total_cmp(&wert(*b))).unwrap();
            let bruecke = z.zahl() < 0.5;
            if !bruecke {
                // Wide and shallow is a ford, but not so wide that nobody dares.
                for d in 0..5 {
                    for i in [k.saturating_sub(d), (k + d).min(fluss.len() - 1)] {
                        let h = &mut self.wesen.fluss[i][2];
                        *h = h.min(4.4 + (d as f32 / 4.).powi(2) * 3.);
                    }
                }
            }
            let (q, w) = (self.wesen.fluss[k], lauf(&fluss, k) + PI / 2.);
            let halb = q[2] + if bruecke { 3.2 } else { 1.4 };
            let breite = if bruecke { 4. } else { z.zwischen(6., 9.) };
            if !bruecke {
                let e = [w.sin() * halb, w.cos() * halb];
                self.wesen.furten.push([q[0] - e[0], q[1] - e[1], q[0] + e[0], q[1] + e[1], breite / 2.]);
            }
            weit.durchlass.push(Durchlass { art: if bruecke { Engenart::Bruecke } else { Engenart::Furt }, ort: [q[0], q[1]], dreh: w, breite, lang: 2. * halb });
        }
    }
    /// Lakes where fish is plenty and some elsewhere, a castle hill for every lord, outcrops for the quarries.
    fn gewaesser_und_hoehen(&mut self, z: &mut Zufall, weit: &mut Weit) {
        let kerne = weit.kerne.clone();
        for (i, &m) in kerne.iter().enumerate() {
            let ware = weit.reich[i];
            let zahl = match weit.boden[i] {
                Landstrich::Moor => 9,
                _ if ware == Ware::Fisch => 3,
                _ => 1 + z.unter(2),
            };
            for _ in 0..zahl {
                let r = if weit.boden[i] == Landstrich::Moor { 6. + 16. * z.zahl().powi(2) } else { z.zwischen(18., if ware == Ware::Fisch { 46. } else { 30. }) };
                for _ in 0..50 {
                    let (w, l) = (z.zwischen(0., TAU), z.zwischen(r * 1.4 + 58., 260.));
                    let o = [m[0] + l * w.sin(), m[1] + l * w.cos()];
                    let frei = weit.raster.zum_rand(o) > r + 20.
                        && weit.kammer[weit.zelle(o)] as usize == i
                        && weit.zwischenwert(&weit.grat, o) > r * 1.3 + 48.
                        && zur_linie(&self.wesen.fluss, o).0.abs() > r * 1.3 + 30.
                        && kerne.iter().enumerate().all(|(k, q)| abstand(*q, o) > r * 1.3 + if k == 0 { HEIM + 12. } else { 42. })
                        && self.seen.iter().all(|s| abstand(s.mitte, o) > s.r + r + 24.);
                    if frei {
                        self.seen.push(See::wuerfeln(z, o, r));
                        break;
                    }
                }
            }
            if i > 0 {
                // The castle hill: not towards the water, and near enough to look down on the roofs.
                let gut = |w: &f32| {
                    let o = [m[0] + 52. * w.sin(), m[1] + 52. * w.cos()];
                    zur_linie(&self.wesen.fluss, o).0.abs().min(80.) + self.seen.iter().map(|s| abstand(s.mitte, o) - s.r).fold(60., f32::min) + weit.raster.zum_rand(o).min(60.)
                };
                let w = (0..12).map(|k| k as f32 * TAU / 12. + z.zahl()).max_by(|a, b| gut(a).total_cmp(&gut(b))).unwrap();
                self.kuppen.push(([m[0] + 52. * w.sin(), m[1] + 52. * w.cos()], z.zwischen(36., 44.), z.zwischen(6., 9.5)));
            }
            for _ in 0..if ware == Ware::Stein { 5 } else { 2 } {
                let (w, l, d) = (z.zwischen(0., TAU), z.zwischen(90., 230.), z.zwischen(0., PI));
                let o = [m[0] + l * w.sin(), m[1] + l * w.cos()];
                let e = z.zwischen(4., 10.);
                let frei = weit.kammer[weit.zelle(o)] as usize == i
                    && self.ufer(o) > 28.
                    && kerne.iter().all(|q| abstand(*q, o) > HEIM - 10.)
                    && weit.durchlass.iter().all(|d| abstand(d.ort, o) > 60.);
                if frei && weit.raster.zum_rand(o) > 20. {
                    self.klippen.push(Klippe { von: [o[0] - e * d.sin(), o[1] - e * d.cos()], nach: [o[0] + e * d.sin(), o[1] + e * d.cos()], hoch: z.zwischen(3.5, 7.) });
                }
            }
        }
    }
}
/// How thick the wood stands on each countryside, how many firs are in it, and which four trees else.
pub(crate) fn wald(s: Landstrich) -> (f32, f32, [u8; 4]) {
    match s {
        Landstrich::Auwald => (1.25, -0.4, [2, 2, 0, 1]),
        Landstrich::Heide => (0.10, -0.1, [2, 2, 1, 2]),
        Landstrich::Moor => (0.30, -0.2, [2, 2, 2, 0]),
        Landstrich::Nadelwald => (1.5, 0.5, [0, 0, 2, 0]),
        Landstrich::Wacholder => (0.28, 0.1, [2, 1, 1, 2]),
        Landstrich::Flussaue => (0.12, -0.5, [2, 1, 1, 0]),
        Landstrich::Hochalm => (0.05, 0.6, [2, 0, 2, 0]),
        Landstrich::Eichenhain => (1.3, -0.5, [1, 1, 0, 1]),
        Landstrich::Karst => (0.16, 0.2, [2, 0, 2, 0]),
        Landstrich::Rodung => (0.25, -0.2, [0, 1, 1, 0]),
    }
}
impl Land {
    /// The countryside of each cell, after height, water and soil.
    pub(crate) fn striche_setzen(&mut self, riss: &Riss) {
        let Some(weit) = &riss.weit else { return };
        let s = riss.rausch;
        let strich = |p: Ort| {
            let (u, berg, boden) = (riss.ufer(p), weit.zwischenwert(&weit.berg, p), weit.boden_hier(p));
            let flecken = rauschen(p[0] / 66., p[1] / 66., s + 51) * 0.7 + rauschen(p[0] / 23., p[1] / 23., s + 52) * 0.3;
            let fluss = zur_linie(&riss.wesen.fluss, p).0.abs();
            let dorf = weit.kerne.iter().map(|k| abstand(*k, p)).fold(f32::MAX, f32::min);
            match boden {
                _ if fluss < 22. + 58. * flecken && berg < 5. => {
                    if rauschen(p[0] / 90., p[1] / 90., s + 53) > 0.52 {
                        Landstrich::Auwald
                    } else {
                        Landstrich::Flussaue
                    }
                }
                _ if u < 9. + 16. * flecken && berg < 5. && boden != Landstrich::Moor => Landstrich::Auwald,
                _ if berg > 19. + 9. * flecken => {
                    if flecken > 0.5 {
                        Landstrich::Hochalm
                    } else {
                        Landstrich::Karst
                    }
                }
                Landstrich::Karst | Landstrich::Hochalm if berg > 6. => boden,
                _ if berg > 5. + 5. * flecken => Landstrich::Nadelwald,
                _ if dorf < 46. + 40. * flecken && boden != Landstrich::Moor => Landstrich::Rodung,
                Landstrich::Rodung | Landstrich::Flussaue if flecken > 0.62 => Landstrich::Eichenhain,
                Landstrich::Moor if flecken > 0.62 => Landstrich::Heide,
                Landstrich::Heide if flecken > 0.64 => Landstrich::Wacholder,
                _ if flecken < 0.33 && !matches!(boden, Landstrich::Moor | Landstrich::Heide) => Landstrich::Rodung,
                _ => boden,
            }
        };
        self.orte.striche = Zellen(verteilt_ab(M * M, 1, |c| strich(weit.mitte(c)) as u8));
    }
    /// Territories grow from their middles until they meet: slowly over brooks and slopes, never over a range or the river.
    pub(crate) fn gebiete_setzen(&mut self, riss: &Riss, z: &mut Zufall) {
        use std::cmp::Reverse;
        let Some(weit) = &riss.weit else { return };
        let zahl = 16 + z.unter(5);
        let mut flaeche = vec![0usize; weit.kerne.len()];
        weit.kammer.iter().for_each(|k| flaeche[*k as usize] += 1);
        let mut anteil: Vec<usize> = flaeche.iter().map(|&f| ((zahl * f) as f32 / (M * M) as f32).round().max(3.) as usize).collect();
        while anteil.iter().sum::<usize>() != zahl {
            let zuviel = anteil.iter().sum::<usize>() > zahl;
            // Whose land is the most crowded gives one up, whose is the emptiest gets one more.
            let eng = |i: &usize| flaeche[*i] as f32 / anteil[*i] as f32;
            let wer = (0..anteil.len()).filter(|&i| !zuviel || anteil[i] > 2);
            let i = if zuviel { wer.min_by(|a, b| eng(a).total_cmp(&eng(b))) } else { wer.max_by(|a, b| eng(a).total_cmp(&eng(b))) }.unwrap();
            anteil[i] = if zuviel { anteil[i] - 1 } else { anteil[i] + 1 };
        }
        let gut: Vec<bool> = (0..M * M)
            .map(|c| {
                let p = weit.mitte(c);
                self.y(p) > 0.7 && !self.ist_fels(p) && self.steil(p) < 0.4
            })
            .collect();
        // The first of each lordship is its seat; ours comes first of all.
        let mut mitten: Vec<(usize, Ort)> = weit.kerne.iter().copied().enumerate().collect();
        for k in 0..weit.kerne.len() {
            let hier: Vec<usize> = (0..M * M).filter(|&c| weit.kammer[c] as usize == k && gut[c]).collect();
            for _ in 1..anteil[k] {
                let wert = |p: Ort| {
                    let sonst = mitten.iter().map(|(i, m)| abstand(*m, p) - if *i == 0 && *m == weit.kerne[0] { 40. } else { 0. }).fold(f32::MAX, f32::min);
                    sonst + 0.8 * self.raster.zum_rand(p).min(60.) + 0.8 * weit.zwischenwert(&weit.grat, p).min(50.)
                };
                if hier.is_empty() {
                    break;
                }
                let p = (0..50).map(|_| weit.mitte(hier[z.unter(hier.len())])).max_by(|a, b| wert(*a).total_cmp(&wert(*b))).unwrap();
                mitten.push((k, p));
            }
        }
        let mut wem = vec![u8::MAX; M * M];
        let mut offen = std::collections::BinaryHeap::new();
        for (g, (_, m)) in mitten.iter().enumerate() {
            offen.push(Reverse((0u32, weit.zelle(*m), g as u8)));
        }
        for c in 0..M * M {
            let p = weit.mitte(c);
            if weit.kammer[c] == 0 && abstand(p, weit.kerne[0]) < HEIM - 12. + 24. * rauschen(p[0] / 30., p[1] / 30., 81) {
                offen.push(Reverse((0, c, 0)));
            }
        }
        while let Some(Reverse((weg, c, g))) = offen.pop() {
            if wem[c] != u8::MAX {
                continue;
            }
            wem[c] = g;
            for d in nachbarzellen(c).filter(|&d| wem[d] == u8::MAX && weit.kammer[d] as usize == mitten[g as usize].0) {
                let p = weit.mitte(d);
                let bach = [[0., 0.], [1.5, 1.5], [-1.5, 1.5], [1.5, -1.5], [-1.5, -1.5]].iter().any(|q| self.im_bach([p[0] + q[0], p[1] + q[1]]));
                let anders = self.orte.striche.0[c] != self.orte.striche.0[d];
                let schwer = 6. + 16. * self.steil(p).min(1.5) + 40. * bach as u8 as f32 + 8. * anders as u8 as f32 + 5. * rauschen(p[0] / 24., p[1] / 24., 83);
                offen.push(Reverse((weg + (schwer * 4.) as u32, d, g)));
            }
        }
        // What a bend of the river cut off goes to whoever is next to it.
        while let Some(leer) = Some((0..M * M).filter(|&c| wem[c] == u8::MAX).collect::<Vec<_>>()).filter(|l| !l.is_empty()) {
            for c in leer {
                if let Some(d) = nachbarzellen(c).find(|&d| wem[d] != u8::MAX) {
                    wem[c] = wem[d];
                }
            }
        }
        for (g, &(_, m)) in mitten.iter().enumerate() {
            let hier: Vec<usize> = (0..M * M).filter(|&c| wem[c] as usize == g).collect();
            let schwer = [0, 1].map(|a| hier.iter().map(|&c| weit.mitte(c)[a]).sum::<f32>() / hier.len().max(1) as f32);
            let mitte = hier.iter().filter(|&&c| gut[c]).map(|&c| weit.mitte(c)).min_by(|a, b| abstand(*a, schwer).total_cmp(&abstand(*b, schwer))).unwrap_or(m);
            self.gebiete.push(crate::land::Gebiet {
                name: String::new(),
                mitte: if g < weit.kerne.len() { m } else { mitte },
                eigen: g == 0,
                preis: 0,
                lager: None,
                schatz: String::new(),
                kauf: None,
                marken: vec![],
                herr: if (1..weit.kerne.len()).contains(&g) { g as Besitzer + 1 } else { NIEMAND },
                kenntnis: if g == 0 { Kenntnis::Erkundet } else { Kenntnis::Unbekannt },
                reiz: None,
            });
        }
        self.orte.gebiete = Zellen(wem);
        for g in self.angrenzend(0) {
            self.gebiete[g].kenntnis = Kenntnis::Gesehen;
        }
        // The bridges stand before anybody asks where one can walk.
        for d in &weit.durchlass {
            let (s, c) = d.dreh.sin_cos();
            let fern = d.lang / 2. + 6.;
            let gebiete = [-fern, fern].map(|k| self.gebiet([d.ort[0] + s * k, d.ort[1] + c * k]));
            let hoehe = if d.art == Engenart::Bruecke { 1.5 } else { self.y(d.ort) };
            self.orte.engen.push(Enge { art: d.art, name: String::new(), ort: d.ort, dreh: d.dreh, breite: d.breite, lang: d.lang, hoehe, gebiete });
        }
    }
}
/// Picks one that nobody has yet.
fn name(z: &mut Zufall, da: &mut Vec<&'static str>, liste: &'static [&'static str]) -> String {
    let k = z.unter(liste.len());
    let rund = |l: &'static [&'static str]| (0..l.len()).map(move |i| l[(k + i) % l.len()]);
    // Wide clearings use up their five names, and nobody wants three Altes Feld on one map.
    let n = rund(liste).chain(rund(&UEBERALL)).find(|n| !da.contains(n)).unwrap_or(liste[k]);
    da.push(n);
    n.into()
}
/// What a stretch of land may be called wherever it lies.
const UEBERALL: [&str; 24] = [
    "Am Grenzstein",
    "Bettelmannsruh",
    "Drei Steine",
    "Fuchsloch",
    "Galgenblick",
    "Hasensprung",
    "Herrgottsruh",
    "Hexentanz",
    "Hinterm Hügel",
    "Hungerwinkel",
    "Kälberschwanz",
    "Krähwinkel",
    "Krumme Meile",
    "Langes Elend",
    "Mönchsgrund",
    "Niemandsacker",
    "Pfaffenhut",
    "Schelmenwinkel",
    "Schneckental",
    "Streitacker",
    "Teufelsacker",
    "Wendehals",
    "Windwinkel",
    "Zankapfel",
];
const ORTE: [&str; 40] = [
    "Adlersberg",
    "Birkenau",
    "Buchenrode",
    "Dornstetten",
    "Ebersbach",
    "Eichstätt",
    "Falkenried",
    "Finkenwerd",
    "Geiersthal",
    "Gerolding",
    "Haselbach",
    "Hirschfurt",
    "Hohenlohr",
    "Immenrode",
    "Jagsthal",
    "Kaltenbrunn",
    "Königsau",
    "Krähwinkel",
    "Lichtenau",
    "Lindenfels",
    "Marbach",
    "Mühlhausen",
    "Neuenrode",
    "Oberlohr",
    "Ochsenfurt",
    "Pfaffenried",
    "Querbach",
    "Rabenau",
    "Rehwinkel",
    "Reichenau",
    "Rothenfels",
    "Schönbrunn",
    "Schwanau",
    "Steinheim",
    "Tiefenthal",
    "Ulmenried",
    "Vogelsang",
    "Waldeck",
    "Weidenbach",
    "Wolfsrode",
];
const HOEFE: [&str; 20] = [
    "Achthöfen",
    "Am Anger",
    "Beim Müller",
    "Dreihäusern",
    "Einöd",
    "Fünfeichen",
    "Hinterwald",
    "Hundsruck",
    "Im Loch",
    "Katzenbuckel",
    "Kleinkleckern",
    "Neunkirchlein",
    "Oedhof",
    "Sauwinkel",
    "Siebenschläf",
    "Übern Bach",
    "Unterm Berg",
    "Vierlinden",
    "Zum Ochsen",
    "Zwerchfeld",
];
fn fluren(s: Landstrich) -> &'static [&'static str] {
    match s {
        Landstrich::Auwald => &["Erlenbruch", "Weidicht", "Otterwald", "Nasses Holz", "Biberau"],
        Landstrich::Heide => &["Lange Heide", "Schnuckenland", "Birkhahnheide", "Dürre Heide", "Immenheide"],
        Landstrich::Moor => &["Schwarzes Moor", "Irrlichtmoos", "Torfstich", "Unkenmoos", "Nebelried"],
        Landstrich::Nadelwald => &["Finstertann", "Tannicht", "Harzwald", "Eulenforst", "Kaltes Holz"],
        Landstrich::Wacholder => &["Kranewitt", "Wacholderberg", "Schafbuckel", "Dornleite", "Kahle Leite"],
        Landstrich::Flussaue => &["Gänseau", "Kiesau", "Storchenwiesen", "Breite Au", "Reiherau"],
        Landstrich::Hochalm => &["Hohe Alm", "Gamsboden", "Sonnenalm", "Murmelwies", "Wetterboden"],
        Landstrich::Eichenhain => &["Eichgrund", "Königsforst", "Saufang", "Alter Hain", "Eichelwald"],
        Landstrich::Karst => &["Totes Gebirge", "Rabenstein", "Löcherberg", "Weißer Stein", "Geißbuckel"],
        Landstrich::Rodung => &["Altes Feld", "Goldäcker", "Krautacker", "Heckenland", "Stockrode"],
    }
}
impl Welt {
    /// A whole land, 1024 metres a side, with lords, hamlets, narrows and finds. The same seed gives the same land for ever.
    pub fn gross(saat: u64) -> Self {
        Self::gross_gewuerfelt(saat).0
    }
    /// The same, and what was wrong with those that were thrown before it.
    pub fn gross_gewuerfelt(saat: u64) -> (Self, Vec<&'static str>) {
        let (w, warum, _) = Self::gross_geworfen(saat);
        (w, warum)
    }
    /// The same land with nothing in our home but a cart and a fire, see `gegruendet`.
    pub fn gross_gegruendet(saat: u64, wie: &crate::gruendung::Aufbruch) -> Self {
        // The search is the long part of it, and whoever chose this land from the cards has had it searched already.
        static GEWORFEN: std::sync::Mutex<Vec<(u64, [u64; 2])>> = std::sync::Mutex::new(vec![]);
        let liste = || GEWORFEN.lock().unwrap_or_else(|e| e.into_inner());
        let da = liste().iter().find(|g| g.0 == saat).map(|g| g.1);
        let [versuch, wurf] = da.unwrap_or_else(|| {
            let g = Self::gross_geworfen(saat).2;
            let mut l = liste();
            if l.len() > 30 {
                l.remove(0);
            }
            l.push((saat, g));
            g
        });
        let (riss, mut z) = Riss::gross(saat, versuch, wurf);
        let mut w = Self::leeres_tal(&riss, saat, true);
        w.nach_dem_laden();
        // It was good with houses in it, so it is without.
        w.besiedeln(&riss, &mut z);
        w.gruenden(wie)
    }
    fn gross_geworfen(saat: u64) -> (Self, Vec<&'static str>, [u64; 2]) {
        let mut warum = vec![];
        for k in 0..400 {
            // First the home by itself: that costs little.
            if let Some(m) = Self::mit(&Riss::wuerfeln(saat, k), saat).unbewohnbar() {
                warum.push(m);
                continue;
            }
            for wurf in 0..6 {
                match Self::gross_wurf(saat, k, wurf) {
                    Ok(w) => return (w, warum, [k, wurf]),
                    Err(m) => warum.push(m),
                }
            }
        }
        unreachable!("no land for seed {saat}: {warum:?}")
    }
    /// One throw of a whole land around the home of one try, or why nobody can play there.
    pub fn gross_wurf(saat: u64, versuch: u64, wurf: u64) -> Result<Self, &'static str> {
        let (riss, mut z) = Riss::gross(saat, versuch, wurf);
        let mut w = Self::mit(&riss, saat);
        match w.besiedeln(&riss, &mut z).or_else(|| w.unbewohnbar()) {
            None => Ok(w),
            Some(m) => Err(m),
        }
    }
    fn unruhe(&self, p: Ort, r: f32) -> f32 {
        let hoehen = (0..12).map(|k| (k as f32 * TAU / 12., if k % 2 == 0 { r } else { r * 0.55 })).map(|(w, r)| [p[0] + r * w.sin(), p[1] + r * w.cos()]);
        let (mut tief, mut hoch) = (self.land.y(p), self.land.y(p));
        for q in hoehen {
            if self.land.ist_fels(q) || self.land.y(q) < 0.6 || self.land.im_bach(q) {
                return 99.;
            }
            (tief, hoch) = (tief.min(self.land.y(q)), hoch.max(self.land.y(q)));
        }
        hoch - tief
    }
    /// The best place for something so wide, near by.
    fn bauplatz(&self, um: Ort, r: f32, weit: f32) -> Option<Ort> {
        let n = (weit / 2.5).powi(2) as usize;
        let orte = (0..n).map(|k| ((k as f32).sqrt() * 2.5, k as f32 * 2.399)).map(|(l, w)| [um[0] + l * w.sin(), um[1] + l * w.cos()]);
        let g = self.land.gebiet(um);
        orte.filter(|&p| self.land.raster.zum_rand(p) > r + 4. && self.land.gebiet(p) == g && self.karte.frei(p))
            .map(|p| (self.unruhe(p, r) * 8. + abstand(p, um), p))
            .filter(|x| x.0 < 8. * 4.5 + weit)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Seats, hamlets, roads, finds and names. Says what is wrong if this is no land to play in.
    fn besiedeln(&mut self, riss: &Riss, z: &mut Zufall) -> Option<&'static str> {
        let weit = riss.weit.as_ref()?;
        let lords = weit.kerne.len() - 1;
        let mut da: Vec<&'static str> = vec![];
        for e in &mut self.land.orte.engen {
            e.name = match e.art {
                Engenart::Pass => name(z, &mut da, &["Windscharte", "Hoher Sattel", "Eselssteig", "Wolfsklamm", "Kreuzjoch", "Schneeloch", "Teufelstritt", "Saumpfad"]),
                Engenart::Furt => name(z, &mut da, &["Ochsenfurt", "Kiesfurt", "Nasse Furt", "Pferdefurt", "Lange Furt", "Reiterfurt"]),
                Engenart::Bruecke => name(z, &mut da, &["Steinerne Brücke", "Zollbrücke", "Nepomukbrücke", "Knüppelbrücke", "Alte Brücke"]),
            };
        }
        let offen = |w: &Self, p: Ort, r: f32| w.karte.nah_ort(p).is_some_and(|o| abstand(o, p) < r);
        // One with the same territory on both sides is none.
        self.land.orte.engen.retain(|e| e.gebiete[0] != e.gebiete[1]);
        for e in &self.land.orte.engen {
            if !offen(self, e.ort, 3.) || e.enden().iter().any(|p| !offen(self, *p, 9.)) {
                return Some(match e.art {
                    Engenart::Pass => "Pass zu",
                    Engenart::Furt => "Furt zu",
                    Engenart::Bruecke => "Brücke zu",
                });
            }
        }
        // The middle of a territory is a place one can get to.
        for g in lords + 1..self.land.gebiete.len() {
            let m = self.land.gebiete[g].mitte;
            let frei = |p: &Ort| self.karte.frei(*p) && self.land.zellgebiet(*p) == g;
            let hier = (0..M * M).filter(|&c| self.land.orte.gebiete.0[c] as usize == g).map(|c| weit.mitte(c)).filter(frei);
            let Some(o) = hier.min_by(|a, b| abstand(*a, m).total_cmp(&abstand(*b, m))) else { return Some("Gebiet abgeschnitten") };
            self.land.gebiete[g].mitte = o;
        }
        let heim = weit.boden[0];
        self.land.orte.sitze.push(Sitz {
            besitzer: SPIELER,
            name: crate::tal::taufen(riss, z)[0].into(),
            gebiet: 0,
            burg: Bauplatz { ort: crate::land::BURG, dreh: 0.12, weit: 13. },
            dorf: Bauplatz { ort: crate::hof::PLATZ, dreh: 0., weit: 50. },
            boden: heim,
            mangel: weit.arm[0],
            ueberfluss: weit.reich[0],
        });
        for i in 1..=lords {
            let kuppe = riss.kuppen[riss.kuppen.len() - lords + i - 1].0;
            let (Some(burg), Some(dorf)) = (self.bauplatz(kuppe, 12., 22.), self.bauplatz(weit.kerne[i], 22., 44.)) else { return Some("Sitz ohne Platz") };
            let blick = (dorf[0] - burg[0]).atan2(dorf[1] - burg[1]);
            self.land.orte.sitze.push(Sitz {
                besitzer: i as Besitzer + 1,
                name: name(z, &mut da, &ORTE),
                gebiet: i,
                burg: Bauplatz { ort: burg, dreh: blick, weit: 12. },
                dorf: Bauplatz { ort: dorf, dreh: blick, weit: 24. },
                boden: weit.boden[i],
                mangel: weit.arm[i],
                ueberfluss: weit.reich[i],
            });
            self.land.gebiete[i].mitte = dorf;
        }
        self.gebiete_bewerten(weit, z);
        // Hamlets where nobody rules yet.
        let mut frei: Vec<usize> = (0..self.land.gebiete.len()).filter(|&g| self.land.besitzer(g) == NIEMAND && self.land.gebiete[g].lager.is_none()).collect();
        let genug = 4 + z.unter(5);
        while self.land.orte.weiler.len() < genug && !frei.is_empty() {
            let g = frei.remove(z.unter(frei.len()));
            let Some(o) = self.bauplatz(self.land.gebiete[g].mitte, 15., 60.) else { continue };
            let start = z.zwischen(0., TAU);
            let (viele, wackel) = (3 + z.unter(3), [0.; 6].map(|_| z.zwischen(-0.2, 0.2)));
            let hoefe: Vec<Bauplatz> = (0..6)
                .map(|k| start + k as f32 * TAU / 6. + wackel[k])
                .map(|w| Bauplatz { ort: [o[0] + 15. * w.sin(), o[1] + 15. * w.cos()], dreh: w + PI, weit: 6. })
                .filter(|h| self.unruhe(h.ort, 5.) < 2.4)
                .take(viele)
                .collect();
            if hoefe.len() > 2 {
                self.land.orte.weiler.push(Weiler { name: name(z, &mut da, &HOEFE), gebiet: g, platz: Bauplatz { ort: o, dreh: start, weit: 9. }, hoefe });
            }
        }
        if self.land.orte.weiler.len() < 3 {
            return Some("zu wenig Weiler");
        }
        if let Some(m) = self.strassen_ziehen(weit) {
            return Some(m);
        }
        self.fundorte_verteilen(riss, z);
        for g in 0..self.land.gebiete.len() {
            let (m, x) = (self.land.gebiete[g].mitte, self.land.orte.sitze.iter().find(|s| s.gebiet == g).map(|s| s.name.clone()));
            self.land.gebiete[g].name = x.unwrap_or_else(|| name(z, &mut da, fluren(self.land.landstrich(m))));
        }
        let mut fluren = vec![Flur {
            art: Flurart::Fluss,
            name: name(z, &mut da, &["Lohr", "Nasse", "Iller", "Schwarzach", "Ammer", "Wörnitz", "Pegnitz", "Kocher"]),
            ort: self.land.orte.engen.iter().find(|e| e.art != Engenart::Pass).map_or([0.; 2], |e| e.ort),
            dreh: 0.,
            weit: 200.,
        }];
        for s in riss.seen.iter().filter(|s| s.r > 16.) {
            let n = name(z, &mut da, &["Rohrsee", "Hechtsee", "Spiegelsee", "Mondsee", "Schilfsee", "Forellenteich", "Nixenweiher", "Entensee", "Tiefer See", "Klostersee"]);
            fluren.push(Flur { art: Flurart::See, name: n, ort: s.mitte, dreh: 0., weit: 2. * s.r });
        }
        for e in self.land.orte.engen.iter().filter(|e| e.art == Engenart::Pass) {
            let n = name(z, &mut da, &["Wolfsrücken", "Sieben Zinnen", "Rauer Kamm", "Hoher Grat", "Eisenberge", "Wetterwand", "Drachenrücken", "Graue Hörner"]);
            fluren.push(Flur { art: Flurart::Berg, name: n, ort: e.ort, dreh: e.dreh + PI / 2., weit: 180. });
        }
        self.land.orte.fluren = fluren;
        // Only the home was given veins so far.
        let mut adern = vec![];
        for g in (1..self.land.gebiete.len()).filter(|&g| self.land.gebiete[g].reiz == Some(Reiz::Erz)) {
            let m = self.land.gebiete[g].mitte;
            for k in 0..2 + z.unter(2) {
                let o = [m[0] + z.zwischen(-26., 26.), m[1] + z.zwischen(-26., 26.)];
                adern.push((o, if k % 2 == 0 { Ware::Eisen } else { Ware::Kohle }, z.zwischen(120., 260.) as u16));
            }
        }
        self.adern_verteilen(&adern);
        self.hof_geaendert();
        self.karte_pruefen();
        // Our own castle has walls around its middle, and people live there anyway.
        let o = &self.land.orte;
        let zu = |mut orte: Box<dyn Iterator<Item = Ort> + '_>| orte.any(|p| !offen(self, p, 9.));
        (zu(Box::new(o.sitze[1..].iter().flat_map(|s| [s.burg.ort, s.dorf.ort]))).then_some("Sitz abgeschnitten"))
            .or(zu(Box::new(o.weiler.iter().map(|w| w.platz.ort))).then_some("Weiler abgeschnitten"))
            .or(zu(Box::new(o.fundorte.iter().map(|f| f.ort))).then_some("Fundort abgeschnitten"))
            .or(zu(Box::new(self.land.gebiete.iter().map(|g| g.mitte))).then_some("Mitte abgeschnitten"))
    }
    /// What each territory is good for, what it costs and where robbers sit.
    fn gebiete_bewerten(&mut self, weit: &Weit, z: &mut Zufall) {
        let n = self.land.gebiete.len();
        let mut v = vec![[0f32; 7]; n];
        for c in 0..M * M {
            let p = weit.mitte(c);
            let g = self.land.orte.gebiete.0[c] as usize;
            let (s, y) = (Landstrich::ALLE[self.land.orte.striche.0[c] as usize], self.land.y(p));
            let mut plus = |r: Reiz, x: f32| v[g][r as usize] += x;
            plus(Reiz::Aussicht, (y > 24.) as u8 as f32 * 1.1);
            plus(Reiz::Erz, (weit.zwischenwert(&weit.berg, p) > 8.) as u8 as f32 * 1.2);
            plus(Reiz::Fischwasser, (y < -0.4) as u8 as f32 * 3.);
            plus(Reiz::Acker, (matches!(s, Landstrich::Rodung | Landstrich::Flussaue) && y > 0.7 && self.land.steil(p) < 0.2) as u8 as f32 * 1.3);
            plus(Reiz::Altwald, matches!(s, Landstrich::Eichenhain | Landstrich::Nadelwald | Landstrich::Auwald) as u8 as f32 * 1.1);
            plus(Reiz::Salz, matches!(s, Landstrich::Heide | Landstrich::Wacholder | Landstrich::Karst) as u8 as f32 * 0.9);
        }
        for e in self.land.orte.engen.clone() {
            for g in e.gebiete {
                v[g][Reiz::Furt as usize] += 700.;
            }
        }
        const ALLE: [Reiz; 7] = [Reiz::Erz, Reiz::Salz, Reiz::Acker, Reiz::Furt, Reiz::Aussicht, Reiz::Altwald, Reiz::Fischwasser];
        // Of each kind there are only a few, so the next one of a kind counts less.
        let mut schon = [1f32; 7];
        for g in 0..n {
            let r = (0..7).max_by(|&a, &b| (v[g][a] / schon[a]).total_cmp(&(v[g][b] / schon[b]))).unwrap();
            schon[r] *= 1.7;
            let x = &mut self.land.gebiete[g];
            x.reiz = Some(ALLE[r]);
            x.schatz = if g == 0 { "Dorf".into() } else { ALLE[r].name().into() };
            if g > 0 && x.herr == NIEMAND {
                x.preis = 80 + (z.unter(9) * 10) as i32;
            }
        }
        let beste = (0..n).max_by(|&a, &b| v[a][Reiz::Acker as usize].total_cmp(&v[b][Reiz::Acker as usize])).unwrap();
        self.land.wesen.kornkammer = beste;
        // Robbers sit where no lord is near and no road leads through.
        for _ in 0..1 + z.unter(2) {
            let wert = |g: &usize| {
                let m = self.land.gebiete[*g].mitte;
                self.land.naechster_sitz(m).map_or(0., |s| abstand(s.dorf.ort, m)) - v[*g][Reiz::Furt as usize] * 0.2
            };
            let frei = |g: &usize| self.land.besitzer(*g) == NIEMAND && self.land.gebiete[*g].lager.is_none();
            let mut wahl: Vec<usize> = (1..n).filter(frei).collect();
            wahl.sort_by(|a, b| wert(b).total_cmp(&wert(a)));
            let platz = |g: usize| Some((g, self.land.lagerplatz(self.land.gebiete[g].mitte))).filter(|x| self.lager_gut(x.1));
            if let Some((g, o)) = wahl.into_iter().find_map(platz) {
                self.land.baeume.retain(|b| abstand(b.ort, o) > crate::land::LAGERPLATZ);
                (self.land.gebiete[g].lager, self.land.gebiete[g].preis) = (Some(o), 0);
            }
        }
    }
    /// From lord to lord through the narrows, then over every bridge that is left out, then through the hamlets. No road ends in the grass:
    /// it leads to a seat or into another road.
    fn strassen_ziehen(&mut self, weit: &Weit) -> Option<&'static str> {
        let sitze: Vec<Ort> = self.land.orte.sitze.iter().map(|s| s.dorf.ort).collect();
        let mut wege: Vec<(Ort, Ort)> = vec![];
        let mut dran = vec![0];
        while let Some((_, a, b)) = dran
            .iter()
            .flat_map(|&a| (0..sitze.len()).filter(|b| !dran.contains(b)).map(move |b| (a, b)))
            .map(|(a, b)| (abstand(sitze[a], sitze[b]), a, b))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            dran.push(b);
            wege.push((sitze[a], sitze[b]));
        }
        // The searches ask nothing of each other.
        for weg in self.wege_suchen(&wege) {
            let Some(weg) = weg else { return Some("Straße zu") };
            self.strasse_dazu(&weg, true);
        }
        // The roads of the lordship around a place: over the river there is no turning round.
        let ringsum = |w: &Self, p: Ort| -> Vec<Ort> {
            let k = weit.kammer[weit.zelle(p)];
            let daheim = |q: &Ort| weit.kammer[weit.zelle(*q)] == k;
            w.land.orte.strassen.iter().flat_map(|s| s.punkte.iter().copied()).filter(daheim).chain([sitze[k as usize]]).collect()
        };
        let naechster = |orte: &[Ort], p: Ort| orte.iter().copied().min_by(|a, b| abstand(*a, p).total_cmp(&abstand(*b, p))).unwrap();
        let bruecken: Vec<[Ort; 2]> = self.land.orte.engen.iter().filter(|e| e.art == Engenart::Bruecke && !self.an_der_strasse(e.ort, 4.)).map(|e| e.enden()).collect();
        let arme: Vec<(Ort, Ort)> = bruecken.iter().flatten().map(|&p| (naechster(&ringsum(self, p), p), p)).collect();
        let arme = self.wege_suchen(&arme);
        for (enden, arme) in bruecken.iter().zip(arme.chunks(2)) {
            let [Some(a), Some(b)] = arme else { return Some("Straße zu") };
            let hinueber = (1..4).map(|k| [0, 1].map(|i| enden[0][i] + (enden[1][i] - enden[0][i]) * k as f32 / 4.));
            let weg: Vec<Ort> = self.ab_der_strasse(a).iter().copied().chain(hinueber).chain(self.ab_der_strasse(b).iter().rev().copied()).collect();
            self.strasse_dazu(&weg, false);
        }
        // Nobody has built in the hamlets yet, so a road goes through and comes out again elsewhere.
        for p in self.land.orte.weiler.iter().map(|w| w.platz.ort).collect::<Vec<_>>() {
            let mut orte = ringsum(self, p);
            let von = naechster(&orte, p);
            let mut ziele = vec![(von, p)];
            let quer = |q: &Ort| {
                let (u, v) = ([von[0] - p[0], von[1] - p[1]], [q[0] - p[0], q[1] - p[1]]);
                abstand(*q, p) + 70. * (u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1])).max(1.)
            };
            orte.sort_by(|a, b| quer(a).total_cmp(&quer(b)));
            for q in orte {
                if ziele.len() < 7 && ziele.iter().all(|z| abstand(z.0, q) > 50.) {
                    ziele.push((q, p));
                }
            }
            let mut wege = self.wege_suchen(&ziele).into_iter().flatten();
            let Some(hin) = wege.next() else { continue };
            let hin = self.ab_der_strasse(&hin).to_vec();
            // Not back the way it came.
            let anders = |w: &[Ort]| w.iter().filter(|q| abstand(**q, p) > 20.).all(|q| hin.iter().all(|h| abstand(*h, *q) > 9.));
            if let Some(her) = wege.map(|w| self.ab_der_strasse(&w).to_vec()).find(|w| anders(w)) {
                let weg: Vec<Ort> = hin.iter().chain(her.iter().rev()).copied().collect();
                self.strasse_dazu(&weg, false);
            }
        }
        self.land.strassen_eintreten();
        None
    }
    fn wege_suchen(&self, wege: &[(Ort, Ort)]) -> Vec<Option<Vec<Ort>>> {
        let genau = |(a, b): (Ort, Ort)| {
            // A point for every three metres, so that it can be told where two meet.
            let weg = self.ueber_die_decks(self.karte.suche(a, b)?);
            let mut punkte: Vec<Ort> = vec![];
            for w in weg.windows(2) {
                let n = (abstand(w[0], w[1]) / 3.).ceil().max(1.);
                punkte.extend((0..n as usize).map(|k| [0, 1].map(|a| w[0][a] + (w[1][a] - w[0][a]) * k as f32 / n)));
            }
            punkte.extend(weg.last());
            Some(punkte)
        };
        verteilt_ab(wege.len(), 2, |k| genau(wege[k]))
    }
    /// The shortest way cuts across the corner of a bridge. A road takes the deck from end to end and leaves it straight.
    fn ueber_die_decks(&self, mut weg: Vec<Ort>) -> Vec<Ort> {
        for e in self.land.orte.engen.iter().filter(|e| e.art == Engenart::Bruecke) {
            let dicht = crate::strasse::gleichmaessig(&weg, 1.);
            if dicht.iter().all(|p| abstand(*p, e.ort) > 4.) {
                continue;
            }
            let nah = |p: &Ort| abstand(*p, e.ort) < e.lang * 0.5 + 12.;
            let (Some(i), Some(j)) = (dicht.iter().position(nah), dicht.iter().rposition(nah)) else { continue };
            let (a, b) = (dicht[i], dicht[j]);
            let mut enden = e.enden();
            if abstand(enden[0], a) > abstand(enden[1], a) {
                enden.reverse();
            }
            let davor = enden.map(|p| [0, 1].map(|a| p[a] + (p[a] - e.ort[a]) * 8. / e.lang));
            let davor = [0, 1].map(|k| if self.karte.frei(davor[k]) { davor[k] } else { enden[k] });
            if let (Some(hin), Some(fort)) = (self.karte.suche(a, davor[0]), self.karte.suche(davor[1], b)) {
                // The corners outside stay the ones the search has found.
                let schritt = crate::strasse::laenge(&weg) / (dicht.len() - 1) as f32;
                let mut l = 0.;
                let bis: Vec<f32> = (0..weg.len())
                    .map(|k| {
                        if k > 0 {
                            l += abstand(weg[k - 1], weg[k]);
                        }
                        l
                    })
                    .collect();
                let vorher = weg.iter().zip(&bis).filter(|p| *p.1 < i as f32 * schritt).map(|p| p.0);
                let nachher = weg.iter().zip(&bis).filter(|p| *p.1 > j as f32 * schritt).map(|p| p.0);
                weg = vorher.chain(&hin).chain(&enden).chain(&fort).chain(nachher).copied().collect();
            }
        }
        weg
    }
    fn an_der_strasse(&self, p: Ort, r: f32) -> bool {
        self.land.orte.strassen.iter().flat_map(|s| &s.punkte).any(|q| abstand(*q, p) < r)
    }
    /// What is left of a way after it has last touched a road.
    fn ab_der_strasse<'a>(&self, weg: &'a [Ort]) -> &'a [Ort] {
        &weg[weg.iter().rposition(|p| self.an_der_strasse(*p, 5.)).unwrap_or(0)..]
    }
    fn strasse_dazu(&mut self, weg: &[Ort], heerweg: bool) {
        let mut punkte = weg.to_vec();
        punkte.dedup_by(|a, b| abstand(*a, *b) < 0.5);
        // It starts and ends on the road it leaves, not beside it.
        for ende in [false, true] {
            let p = if ende { punkte[punkte.len() - 1] } else { punkte[0] };
            let naechster = self.land.orte.strassen.iter().flat_map(|s| s.punkte.iter().copied()).min_by(|a, b| abstand(*a, p).total_cmp(&abstand(*b, p)));
            if let Some(q) = naechster.filter(|q| (0.01..5.5).contains(&abstand(*q, p))) {
                punkte.insert(if ende { punkte.len() } else { 0 }, q);
            }
        }
        // A few steps are none.
        if crate::strasse::laenge(&punkte) < 14. {
            return;
        }
        // Wheels take no corners.
        for _ in 0..3 {
            for k in 1..punkte.len() - 1 {
                let [a, b, c] = [punkte[k - 1], punkte[k], punkte[k + 1]];
                let m = [0, 1].map(|i| 0.5 * b[i] + 0.25 * (a[i] + c[i]));
                if self.karte.frei(m) && !self.land.nass(m) && !self.land.nass(b) && self.karte.sieht(a, m) && self.karte.sieht(m, c) {
                    punkte[k] = m;
                }
            }
        }
        let breite = if heerweg { 3. } else { 2. };
        // Nobody leaves a trunk standing in the road.
        let zellen: std::collections::HashSet<usize> = punkte.iter().map(|p| self.land.zelle(*p)).flat_map(|c| [c].into_iter().chain(nachbarzellen(c))).collect();
        let mut baeume = std::mem::take(&mut self.land.baeume);
        baeume.retain(|b| !zellen.contains(&self.land.zelle(b.ort)) || punkte.iter().all(|p| abstand(*p, b.ort) > crate::land::KRONE.max(breite * 0.5 + 1.)));
        self.land.baeume = baeume;
        self.land.orte.strassen.push(Landstrasse { punkte, breite, heerweg });
    }
    fn fundorte_verteilen(&mut self, riss: &Riss, z: &mut Zufall) {
        let weit = riss.weit.as_ref().unwrap();
        let mut wahl: Vec<Ort> = vec![];
        let e = self.land.raster.ecke();
        for _ in 0..1600 {
            let p = [0, 1].map(|k| e[k] + z.zwischen(16., 1008.));
            if self.karte.frei(p) && self.unruhe(p, 4.) < 2.2 && abstand(p, [0., 0.]) > 120. {
                wahl.push(p);
            }
        }
        use Fundart::*;
        for art in [Ruine, Einsiedler, Stollen, Huegelgrab, Kapelle, AlteBruecke, Baerenhoehle, Ruine, Huegelgrab, Stollen, Kapelle, Baerenhoehle] {
            let wert = |p: &Ort| {
                let strasse = self.land.orte.strassen.iter().flat_map(|s| s.punkte.iter().step_by(3)).map(|q| abstand(*q, *p)).fold(200., f32::min);
                let (berg, s) = (weit.zwischenwert(&weit.berg, *p), self.land.landstrich(*p));
                let menschen =
                    self.land.orte.sitze.iter().map(|s| s.dorf.ort).chain(self.land.orte.weiler.iter().map(|w| w.platz.ort)).map(|q| abstand(q, *p)).fold(200., f32::min);
                let sonst = self.land.orte.fundorte.iter().map(|f| abstand(f.ort, *p)).fold(200., f32::min);
                let fluss = zur_linie(&riss.wesen.fluss, *p).0.abs();
                let gut = match art {
                    Ruine => self.land.y(*p).min(20.) * 3.,
                    Einsiedler => 0.5 * strasse.min(120.) + if matches!(s, Landstrich::Nadelwald | Landstrich::Eichenhain | Landstrich::Auwald) { 40. } else { 0. },
                    Stollen | Baerenhoehle => 60. - (berg - 9.).abs().min(9.) * 5. + 0.2 * strasse.min(80.),
                    Huegelgrab => 0.2 * strasse.min(60.) + if matches!(s, Landstrich::Heide | Landstrich::Rodung | Landstrich::Wacholder | Landstrich::Hochalm) { 50. } else { 0. },
                    Kapelle => 60. - (strasse - 7.).abs().min(60.),
                    AlteBruecke => 70. - (fluss - 14.).abs().min(70.),
                };
                gut + 0.35 * menschen.min(110.) + 0.9 * sonst.min(110.)
            };
            let Some(&ort) = wahl.iter().max_by(|a, b| wert(a).total_cmp(&wert(b))) else { return };
            let y = |x: f32, w: f32| self.land.y([ort[0] + x, ort[1] + w]);
            let dreh = (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
            self.land.orte.fundorte.push(Fundort { art, ort, dreh, gebiet: self.land.gebiet(ort), stand: Fundstand::Verborgen });
        }
    }
}
#[cfg(test)]
mod proben {
    use super::*;
    /// Every bridge has a road on both sides, every road ends at a seat or on another road, and the camp hangs together with them.
    #[test]
    fn keine_strasse_hoert_im_gras_auf() {
        for saat in [5001, 5003, 5004] {
            let w = Welt::gross_gegruendet(saat, &crate::gruendung::Aufbruch::vorschlag(saat));
            let o = &w.land.orte;
            let nah = |p: Ort, ausser: usize| o.strassen.iter().enumerate().filter(|s| s.0 != ausser).flat_map(|s| &s.1.punkte).map(|q| abstand(*q, p)).fold(999., f32::min);
            for e in o.engen.iter().filter(|e| e.art == Engenart::Bruecke) {
                let weit = e.lang / 2. + 4.;
                for v in [-weit, weit] {
                    let p = [e.ort[0] + v * e.dreh.sin(), e.ort[1] + v * e.dreh.cos()];
                    assert!(nah(p, usize::MAX) < 7., "{saat}: {} ohne Straße bei {p:.0?}", e.name);
                }
            }
            for (i, s) in o.strassen.iter().enumerate() {
                assert!(s.punkte.windows(2).all(|p| abstand(p[0], p[1]) < 7.), "{saat}: Straße {i} hat eine Lücke");
                for p in [s.punkte[0], *s.punkte.last().unwrap()] {
                    let sitz = o.sitze.iter().map(|s| abstand(s.dorf.ort, p)).fold(999., f32::min);
                    assert!(nah(p, i) < 0.1 || sitz < 3., "{saat}: Straße {i} endet bei {p:.0?}");
                }
            }
            // From the fire one walks on bare ground to the square, where the roads meet.
            let l = &w.land;
            let feuer = w.gruendung.as_ref().unwrap().feuer;
            let mut da: Vec<usize> = (0..l.felder()).filter(|&f| abstand(l.ort(f), feuer) < 3.).collect();
            let mut gesehen: std::collections::HashSet<usize> = da.iter().copied().collect();
            while let Some(f) = da.pop() {
                da.extend(l.raster.nachbarn(f).into_iter().filter(|&g| l.pfad[g] > 0.45 && gesehen.insert(g)));
            }
            assert!(gesehen.iter().any(|&f| abstand(l.ort(f), crate::hof::PLATZ) < 2.), "{saat}: vom Feuer führt kein Weg zur Straße");
        }
    }
    /// Without the narrows nobody comes from one lord to the next.
    #[test]
    fn nur_durch_die_engen() {
        let w = Welt::gross(5001);
        let (l, k) = (&w.land, &w.karte);
        let mut zu: Vec<bool> =
            (0..l.felder()).map(|f| k.kosten[f] == 0 || l.orte.engen.iter().any(|e| e.lage(l.ort(f)).iter().zip([3., e.breite / 2. + 8.]).all(|(d, w)| d.abs() < w))).collect();
        let mut stapel = vec![l.feld(w.bauten[0].tuer()).unwrap()];
        while let Some(f) = stapel.pop() {
            if std::mem::replace(&mut zu[f], true) {
                continue;
            }
            let ([i, j], n) = (l.raster.xz(f), l.n());
            stapel.extend([(i > 0).then(|| f - 1), (i + 1 < n).then_some(f + 1), (j > 0).then(|| f - n), (j + 1 < n).then_some(f + n)].into_iter().flatten().filter(|&f| !zu[f]));
        }
        for s in &l.orte.sitze[1..] {
            let da = k.nah(s.dorf.ort).unwrap();
            assert!(k.kosten[da] > 0 && !zu[da], "{} ist auch so zu erreichen", s.name);
        }
    }
}
