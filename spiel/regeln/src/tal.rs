//! What a valley is like and how it is thrown: lakes, river, rock, passes and neighbours, all from the seed.
use crate::Ware::{self, Eisen, Kohle};
use crate::land::{BURG, rauschen, stufe};
use crate::{Ort, Zufall, abstand};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// Seeds below this are the three valleys made by hand, the same forever: old games and most tests stand on them.
pub const GRUNDTAELER: u64 = 1000;
/// So many characters there are; the seed tells which one it is.
pub const ARTEN: u64 = 5;
/// The least and the most a fresh vein holds, whatever the valley.
pub const ADERMENGE: [u16; 2] = [25, 490];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Talart {
    /// Lake and forest, a little of everything.
    Auental,
    /// Wide fields between ponds. Bread is easy, wood and iron are not.
    Weiherfeld,
    /// Narrow, under the rock. Ore everywhere, and hardly a field that deserves the name.
    Steingrund,
    /// A river from rim to rim, with fords. Fat soil on its banks, half the land on the other side.
    Flusstal,
    /// Tarns, birches and peat. Fuel and fish without end, but where does one put a house?
    Moor,
}
use Talart::*;
impl Talart {
    pub const ALLE: [Talart; ARTEN as usize] = [Auental, Weiherfeld, Steingrund, Flusstal, Moor];
    pub fn von(nr: u8) -> Self {
        Self::ALLE[nr as usize % Self::ALLE.len()]
    }
    /// Three valleys to choose from: the gentle one first, then two others, every pair in turn. Takes a multiple of ARTEN.
    pub fn angebot(saat: u64) -> [u64; 3] {
        if saat < GRUNDTAELER {
            return [0, 1, 2].map(|k| saat / 3 * 3 + k);
        }
        let (a, b) = [(3, 4), (1, 2), (4, 1), (2, 3), (1, 3), (4, 2)][(saat / ARTEN % 6) as usize];
        [0, a, b].map(|k| saat / ARTEN * ARTEN + k)
    }
    /// What the seed is: a number is enough to find a valley again.
    pub fn aus_saat(saat: u64) -> Self {
        Self::ALLE[(saat % if saat < GRUNDTAELER { 3 } else { ARTEN }) as usize]
    }
}

/// What the rules and the picture ask a valley, beyond its shape.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Wesen {
    /// How good the soil is, and whose is far better than the rest.
    pub boden: f32,
    pub kornkammer: usize,
    /// First winter in which raiders can arrive.
    pub raeuber_ab_winter: u32,
    /// How many of the trees are firs: added to the noise that decides.
    pub nadel: f32,
    /// The outcrops one can quarry, the nearest first.
    pub klippen: Vec<Ort>,
    /// Brooks come down from the heights.
    pub baeche: bool,
    /// The river, point by point far beyond the map: place and half its width.
    #[serde(default)]
    pub fluss: Vec<[f32; 3]>,
    /// Where one wades through it: from bank to bank, and half as wide as people walk.
    #[serde(default)]
    pub furten: Vec<[f32; 5]>,
    /// Where the mountains open, as angles.
    #[serde(default)]
    pub paesse: Vec<f32>,
    /// Where the road comes in.
    #[serde(default)]
    pub einfahrt: Option<Ort>,
    /// The first houses stand the other way round.
    #[serde(default)]
    pub spiegel: bool,
    /// Moves the hills beyond the map, so that they are not the same every time.
    #[serde(default)]
    pub ferne: f32,
}
impl Wesen {
    pub(crate) fn grundtal(nr: u8) -> Self {
        let t = &TAELER[nr as usize % 3];
        Self { boden: t.boden, kornkammer: t.kornkammer, raeuber_ab_winter: t.raeuber_ab_winter, nadel: t.nadel, klippen: t.klippen.to_vec(), baeche: nr == 2, ..Self::default() }
    }
    /// Saves from before the valleys were thrown do not know any of this.
    pub(crate) fn leer(&self) -> bool {
        self.boden == 0.
    }
    /// Metres to the nearest bank of the river, negative in it.
    pub fn zum_fluss(&self, p: Ort) -> f32 {
        zum_fluss(&self.fluss, p)
    }
    /// Along the way over the nearest ford and beside it, both in metres, and how long and how wide it is.
    fn furt(&self, p: Ort) -> impl Iterator<Item = (f32, f32, f32, f32)> + '_ {
        self.furten.iter().map(move |&f| an_der_furt(f, p))
    }
    pub(crate) fn auf_der_furt(&self, p: Ort) -> bool {
        self.furt(p).any(|(l, q, lang, breit)| (-4. ..lang + 4.).contains(&l) && q.abs() <= breit)
    }
    /// How far the mountains stand back in this direction, 0 to 1.
    pub fn pass(&self, p: Ort) -> f32 {
        pass(&self.paesse, p)
    }
}
fn an_der_furt([ax, az, bx, bz, breit]: [f32; 5], p: Ort) -> (f32, f32, f32, f32) {
    let l = (bx - ax).hypot(bz - az).max(0.1);
    let v = [(bx - ax) / l, (bz - az) / l];
    let d = [p[0] - ax, p[1] - az];
    (d[0] * v[0] + d[1] * v[1], d[0] * v[1] - d[1] * v[0], l, breit)
}
pub(crate) fn zum_fluss(fluss: &[[f32; 3]], p: Ort) -> f32 {
    let nah = |w: &&[[f32; 3]]| (w[0][0] - p[0]).abs().max((w[0][1] - p[1]).abs()) < 70.;
    fluss
        .windows(2)
        .filter(nah)
        .map(|w| {
            let (d, t) = zur_strecke([w[0][0], w[0][1]], [w[1][0], w[1][1]], p);
            d - (w[0][2] + (w[1][2] - w[0][2]) * t)
        })
        .fold(500., f32::min)
}
/// Distance to a stretch and how far along it, 0 to 1.
fn zur_strecke(a: Ort, b: Ort, p: Ort) -> (f32, f32) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0., 1.);
    (abstand(p, [a[0] + d[0] * t, a[1] + d[1] * t]), t)
}
fn winkel(p: Ort) -> f32 {
    p[0].atan2(p[1])
}
fn richtung(w: f32, r: f32) -> Ort {
    [r * w.sin(), r * w.cos()]
}
/// The smaller way round between two angles.
pub(crate) fn zwischen(a: f32, b: f32) -> f32 {
    ((a - b + PI).rem_euclid(TAU) - PI).abs()
}
fn pass(paesse: &[f32], p: Ort) -> f32 {
    let w = winkel(p);
    paesse.iter().map(|&a| 1. - stufe(0.12, 0.40, zwischen(a, w))).fold(0., f32::max)
}

/// Where water, rock and neighbours lie. The village itself starts at the same spot in each of them.
pub struct Tal {
    pub name: &'static str,
    /// Middle and radius of the lakes.
    seen: &'static [(Ort, f32)],
    /// The outcrops every village can quarry.
    pub klippen: &'static [Ort],
    /// Where the mountains begin and how high they rise.
    berge: ([f32; 2], f32),
    /// How dense the woods are, and how many of them are firs.
    wald: f32,
    nadel: f32,
    /// First winter in which raiders can arrive.
    pub(crate) raeuber_ab_winter: u32,
    /// How good the soil is.
    pub boden: f32,
    /// Whose soil is far better than the rest.
    pub kornkammer: usize,
    /// Name, middle, price and what one hopes to find; the last one is held by robbers.
    pub(crate) gebiete: [(&'static str, Ort, i32, &'static str); 6],
    /// The veins within reach first, then those behind the border.
    pub adern: &'static [(Ort, Ware, u16)],
}
pub const TAELER: [Tal; 3] = [
    // Lake and forest, a little of everything.
    Tal {
        name: "Auental",
        raeuber_ab_winter: 2,
        seen: &[([62., 34.], 36.)],
        klippen: &[[40., -44.]],
        berge: ([74., 126.], 17.),
        wald: 1.2,
        nadel: 0.,
        boden: 1.,
        kornkammer: 4,
        gebiete: [
            ("Auental", [0., -8.], 0, "Dorf"),
            ("Königsforst", [-92., -20.], 60, "alter Wald"),
            ("Rabenstein", [40., -98.], 90, "Fels und Erz"),
            ("Seewinkel", [104., 38.], 70, "Fisch und Lehm"),
            ("Moorwiese", [-30., 92.], 50, "guter Ackerboden"),
            ("Hohe Wacht", [-60., -100.], 0, "Eisen, sagt man"),
        ],
        adern: &[
            ([-38., -56.], Eisen, 60),
            ([52., -92.], Eisen, 160),
            ([30., -104.], Kohle, 200),
            ([64., -76.], Kohle, 120),
            ([-74., -96.], Eisen, 140),
            ([-98., -40.], Kohle, 90),
        ],
    },
    // Wide fields between two ponds. Bread is easy, wood and iron are not.
    Tal {
        name: "Weiherfeld",
        raeuber_ab_winter: 1,
        seen: &[([-58., 26.], 20.), ([56., 46.], 17.)],
        klippen: &[[-46., -48.]],
        berge: ([88., 130.], 12.),
        wald: 0.62,
        nadel: -0.16,
        boden: 1.2,
        kornkammer: 4,
        gebiete: [
            ("Weiherfeld", [0., -6.], 0, "Dorf"),
            ("Eichgrund", [96., -30.], 50, "alter Wald"),
            ("Kahler Kopf", [-52., -102.], 100, "Fels und Erz"),
            ("Schilfland", [-106., 40.], 55, "Fisch und Lehm"),
            ("Goldäcker", [26., 100.], 65, "guter Ackerboden"),
            ("Galgenhöhe", [52., -102.], 0, "Kohle, sagt man"),
        ],
        adern: &[
            ([44., -54.], Kohle, 50),
            ([-60., -88.], Eisen, 180),
            ([-36., -106.], Kohle, 120),
            ([-84., -70.], Eisen, 110),
            ([60., -92.], Kohle, 240),
            ([98., -56.], Eisen, 70),
        ],
    },
    // A narrow valley under the rock. Ore everywhere, and hardly a field that deserves the name.
    Tal {
        name: "Steingrund",
        raeuber_ab_winter: 1,
        seen: &[([46., 30.], 18.)],
        klippen: &[[38., -40.], [-52., -22.]],
        berge: ([62., 108.], 25.),
        wald: 1.2,
        nadel: 0.3,
        boden: 0.72,
        kornkammer: 3,
        gebiete: [
            ("Steingrund", [0., -8.], 0, "Dorf"),
            ("Tannicht", [-94., 26.], 55, "alter Wald"),
            ("Eisenkar", [-66., -92.], 90, "Fels und Erz"),
            ("Kuckucksau", [18., 96.], 80, "guter Ackerboden"),
            ("Sonnenleite", [104., 24.], 60, "Weide und Wald"),
            ("Teufelskanzel", [58., -100.], 0, "Eisen, sagt man"),
        ],
        adern: &[
            ([-40., -54.], Eisen, 80),
            ([-52., -22.], Kohle, 80),
            ([-70., -84.], Eisen, 260),
            ([-92., -58.], Kohle, 180),
            ([60., -88.], Eisen, 200),
            ([34., -104.], Kohle, 160),
            ([-100., 8.], Kohle, 90),
        ],
    },
];

/// A lake: middle, radius, how much it is squeezed across the direction it lies in, and the waves of its shore.
pub(crate) struct See {
    pub mitte: Ort,
    pub r: f32,
    streck: f32,
    dreh: f32,
    wellen: [f32; 3],
    /// How much each of the waves counts: one lake is an egg, the next one a kidney, the third all bays.
    buchten: [f32; 3],
}
impl See {
    pub fn wuerfeln(z: &mut Zufall, mitte: Ort, r: f32) -> Self {
        Self {
            mitte,
            r,
            streck: z.zwischen(1., 1.7),
            dreh: z.zwischen(0., PI),
            wellen: [0.; 3].map(|_| z.zwischen(0., TAU)),
            buchten: [z.zwischen(0., 0.12), z.zwischen(0.06, 0.18), z.zwischen(0.03, 0.12)],
        }
    }
    fn ufer(&self, p: Ort) -> f32 {
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - self.mitte[0], p[1] - self.mitte[1]];
        let q = [d[0] * c - d[1] * s, d[0] * s + d[1] * c];
        let w = q[1].atan2(q[0]);
        let ([a, b, e], [x, y, v]) = (self.wellen, self.buchten);
        let zipfel = 0.75 * self.r.min(16.) * (rauschen(p[0] / 13. + a * 9., p[1] / 13., 6007) - 0.5) * stufe(0.3, 0.8, q[0].hypot(q[1]) / self.r);
        q[0].hypot(q[1] * self.streck) - self.r * (1. + x * (w + a).sin() + y * (2. * w + b).sin() + v * (3. * w + e).sin()) + zipfel
    }
}
/// A ridge of rock from one end to the other, and how high it stands out.
pub(crate) struct Klippe {
    pub von: Ort,
    pub nach: Ort,
    pub hoch: f32,
}
/// What the neighbours have that we want.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Fund {
    Dorf,
    Wald,
    Erz,
    Fisch,
    Korn,
    Weide,
    Raeuber,
}
use Fund::*;
pub(crate) struct Nachbar {
    pub fund: Fund,
    pub mitte: Ort,
}
/// The plan of one valley, before a spade has touched the ground.
pub(crate) struct Riss {
    pub art: Talart,
    pub wesen: Wesen,
    /// Which noise shapes the ground.
    pub rausch: u32,
    hand: Option<&'static Tal>,
    pub seen: Vec<See>,
    pub klippen: Vec<Klippe>,
    berge: ([f32; 2], f32),
    /// Which way the valley is long, and how much.
    lang: [f32; 2],
    grund: f32,
    wellig: f32,
    burgberg: [f32; 3],
    pub kuppen: Vec<(Ort, f32, f32)>,
    pub wald: f32,
    pub lichtungen: Vec<(Ort, f32)>,
    /// From where on, seen from the village, the wood begins and where it is thick.
    pub waldrand: [f32; 2],
    /// Which four trees grow where no fir does.
    pub laub: [u8; 4],
    pub nachbarn: Vec<Nachbar>,
    pub adern: Vec<(Ort, Ware, u16)>,
    /// The whole land around it, if there is more than the valley.
    pub weit: Option<Box<crate::gross::Weit>>,
}
impl Riss {
    /// One of the three made by hand.
    pub fn grundtal(nr: u8, saat: u64) -> Self {
        let t = &TAELER[nr as usize % 3];
        Self {
            rausch: saat as u32,
            art: Talart::von(nr),
            wesen: Wesen::grundtal(nr),
            hand: Some(t),
            seen: vec![],
            klippen: vec![],
            berge: t.berge,
            lang: [0.; 2],
            grund: 1.1,
            wellig: 1.,
            burgberg: [4.6, 0., 0.],
            kuppen: vec![],
            wald: t.wald,
            lichtungen: vec![],
            waldrand: [34., 62.],
            laub: [0, 0, 1, 2],
            nachbarn: vec![],
            adern: t.adern.to_vec(),
            weit: None,
        }
    }
    pub fn hand(&self) -> Option<&'static Tal> {
        self.hand
    }
    /// Throws a valley. The same seed and the same try give the same one for ever.
    pub fn wuerfeln(saat: u64, versuch: u64) -> Self {
        Self::wuerfeln_weit(saat, versuch, 85)
    }
    /// The same valley with so many stretches of its river to either side.
    pub fn wuerfeln_weit(saat: u64, versuch: u64, flussweit: i32) -> Self {
        let art = Talart::aus_saat(saat);
        let mut z = {
            let mut n = saat.wrapping_mul(0x9e3779b97f4a7c15) ^ (versuch + 1).wrapping_mul(0xd1b54a32d192ed03);
            n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            Zufall((n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb) | 1)
        };
        let z = &mut z;
        // Seeds side by side would have hills side by side.
        let rausch = (z.0 >> 17) as u32;
        let dorf: Ort = [-1., -8.];
        // Water lies anywhere but behind the castle.
        let wasser = z.zwischen(-1.95, 1.95);
        let (mut seen, mut fluss, mut furten, mut weiten) = (vec![], vec![], vec![], vec![]);
        let see = See::wuerfeln;
        // Out in this direction, so far that it leaves the houses and the castle hill alone.
        let hin = |w: f32, r: f32, luft: f32| {
            (0..80)
                .map(|k| 20. + r + k as f32)
                .map(|l| [dorf[0] + l * w.sin(), dorf[1] + l * w.cos()])
                .find(|&o| abstand(o, dorf) > r * 1.2 + luft && abstand(o, BURG) > r * 1.2 + 24.)
                .unwrap_or([80., 40.])
        };
        match art {
            Auental => {
                let r = z.zwischen(25., 35.);
                let o = hin(wasser, r, z.zwischen(22., 29.));
                seen.push(see(z, o, r));
                if z.zahl() < 0.45 {
                    let (w, r) = (wasser + PI * z.zwischen(0.7, 1.3), z.zwischen(8., 12.));
                    weiten.push((richtung(w, z.zwischen(74., 96.)), r));
                }
            }
            Weiherfeld => {
                let n = 2 + z.unter(3);
                for k in 0..n {
                    let w = wasser + k as f32 * z.zwischen(1.3, 2.);
                    let r = z.zwischen(12., 19.) - k as f32;
                    // The second one may lie behind the castle, but well behind it.
                    let o = hin(w, r, z.zwischen(22., 34.) + 8. * k as f32);
                    if seen.iter().all(|s: &See| abstand(s.mitte, o) > s.r + r + 14.) {
                        seen.push(see(z, o, r));
                    }
                }
            }
            Steingrund => {
                let r = z.zwischen(14., 19.);
                let o = hin(wasser, r, z.zwischen(20., 28.));
                seen.push(see(z, o, r));
            }
            Moor => {
                let r = z.zwischen(12., 17.);
                let o = hin(wasser, r, z.zwischen(20., 26.));
                seen.push(see(z, o, r));
                // Puddles by the dozen and a few real tarns, in groups with dry land between them.
                let n = 20 + z.unter(9);
                let mut mitte = [60., 60.];
                for k in 0..320 {
                    if k % 9 == 0 {
                        mitte = richtung(z.zwischen(0., TAU), z.zwischen(44., 112.));
                    }
                    let r = 3.4 + 8.8 * z.zahl().powi(3);
                    let o = [mitte[0] + z.zwischen(-24., 24.), mitte[1] + z.zwischen(-24., 24.)];
                    if seen.len() < n
                        && o.iter().all(|v| v.abs() < 114.)
                        && abstand(o, dorf) > r + 30.
                        && abstand(o, BURG) > r + 24.
                        && seen.iter().all(|s: &See| abstand(s.mitte, o) > s.r * 1.15 + r + 5.5)
                    {
                        seen.push(see(z, o, r));
                    }
                }
            }
            Flusstal => {
                let (a1, a2, l1, l2) = (z.zwischen(8., 15.), z.zwischen(2., 5.), z.zwischen(25., 36.), z.zwischen(10., 14.));
                let (p1, p2, breit) = (z.zwischen(0., TAU), z.zwischen(0., TAU), z.zwischen(4.4, 5.6));
                let (s, c) = wasser.sin_cos();
                let quer = |l: f32| a1 * (l / l1 + p1).sin() + a2 * (l / l2 + p2).sin();
                let ort = |weit: f32, l: f32| [dorf[0] + s * (weit + quer(l)) + c * l, dorf[1] + c * (weit + quer(l)) - s * l];
                let frei = |weit: f32| (-40..=40).map(|k| ort(weit, k as f32 * 3.)).all(|o| abstand(o, dorf) > breit + 32. && abstand(o, BURG) > breit + 30.);
                let weit = (30..110).map(|k| k as f32).find(|&k| frei(k)).unwrap_or(80.);
                // Where it comes nearest it is wide and still: that is where one fishes.
                let nah = (-15..=15).map(|k| k as f32 * 3.).min_by(|a, b| abstand(ort(weit, *a), dorf).total_cmp(&abstand(ort(weit, *b), dorf))).unwrap();
                let kolk = nah + z.zwischen(-6., 6.);
                let seite = if z.zahl() < 0.5 { 1. } else { -1. };
                let f1 = kolk + seite * z.zwischen(26., 36.);
                let f2 = kolk - seite * z.zwischen(38., 62.);
                let (tief, mehr) = (z.zwischen(4., 7.), z.zwischen(1.2, 1.7));
                let halb = |l: f32| {
                    let rund = |m: f32, r: f32| (-((l - m) / r).powi(2)).exp();
                    let b = breit + 1.1 * (l / 9. + p2).sin() + tief * rund(kolk, 11.) + mehr * rund(kolk + 74. * seite, 16.);
                    b + (4.1 - b) * rund(f1, 9.).max(rund(f2, 9.))
                };
                fluss = (-flussweit..=flussweit).map(|k| k as f32 * 4.).map(|l| (ort(weit, l), halb(l))).map(|(o, b)| [o[0], o[1], b]).collect::<Vec<_>>();
                for f in [f1, f2] {
                    let (o, v) = (ort(weit, f), [ort(weit, f - 1.), ort(weit, f + 1.)]);
                    let t = [v[1][0] - v[0][0], v[1][1] - v[0][1]];
                    let l = t[0].hypot(t[1]).max(0.1);
                    let n = [t[1] / l, -t[0] / l];
                    let (b, w) = (halb(f) + 1.4, z.zwischen(2.7, 3.4));
                    furten.push([o[0] - n[0] * b, o[1] - n[1] * b, o[0] + n[0] * b, o[1] + n[1] * b, w]);
                }
            }
        }
        let nass = |seen: &[See], fluss: &[[f32; 3]], p: Ort| seen.iter().map(|s| s.ufer(p)).fold(zum_fluss(fluss, p), f32::min);
        // Rock within reach of the first quarry, clear of water and castle.
        let mut klippen: Vec<Klippe> = vec![];
        let n = match art {
            Steingrund => 2 + z.unter(2),
            Auental => 1 + z.unter(2),
            _ => 1,
        };
        let stein = |z: &mut Zufall, von: f32, bis: f32, seen: &[See], klippen: &mut Vec<Klippe>| {
            for _ in 0..60 {
                let (w, r) = (z.zwischen(0., TAU), z.zwischen(von, bis));
                let m = [dorf[0] + r * w.sin(), dorf[1] + r * w.cos()];
                let (lang, d) = (z.zwischen(2., 8.), z.zwischen(0., PI));
                let e = richtung(d, lang);
                let k = Klippe { von: [m[0] - e[0], m[1] - e[1]], nach: [m[0] + e[0], m[1] + e[1]], hoch: z.zwischen(3., 5.4) };
                if nass(seen, &fluss, m) > lang + 13. && abstand(m, BURG) > lang + 31. && klippen.iter().all(|k: &Klippe| abstand(k.von, m) > 34.) {
                    klippen.push(k);
                    return;
                }
            }
        };
        for _ in 0..n {
            stein(z, 40., 54., &seen, &mut klippen);
        }
        // The road comes in where neither lake nor rock bars the way, and never over the castle hill.
        let mut strasse = None;
        for _ in 0..200 {
            let w = z.zwischen(-2.1, 2.1);
            let o = richtung(w, z.zwischen(80., 86.));
            let frei = |p: Ort| nass(&seen, &[], p) > 7. && klippen.iter().all(|k| zur_strecke(k.von, k.nach, p).0 > 13.);
            let am_fluss = (0..10).all(|k| zum_fluss(&fluss, richtung(w, 76. + 5. * k as f32)) > 9.);
            if am_fluss && (0..12).all(|k| frei(richtung(w, 24. + 9. * k as f32))) {
                strasse = Some((w, o));
                break;
            }
        }
        let (tor, einfahrt) = strasse.unwrap_or((-0.43, [-34., 74.]));
        let mut paesse = vec![tor];
        if z.zahl() < 0.4 {
            paesse.push(tor + PI * z.zwischen(0.6, 1.4));
        }
        // Neighbours all around, each with what the land there is good for.
        let k = 4 + z.unter(4);
        let start = z.zwischen(0., TAU);
        let mut nachbarn = vec![Nachbar { fund: Dorf, mitte: [0., -8.] }];
        for i in 0..k {
            let w = start + (i as f32 + z.zwischen(-0.17, 0.17)) * TAU / k as f32;
            nachbarn.push(Nachbar { fund: Weide, mitte: richtung(w, z.zwischen(94., 112.)) });
        }
        let mut offen: Vec<usize> = (1..=k).collect();
        let nimm = |offen: &mut Vec<usize>, gut: &dyn Fn(Ort) -> f32| -> Option<usize> {
            let j = (0..offen.len()).max_by(|&a, &b| gut(nachbarn[offen[a]].mitte).total_cmp(&gut(nachbarn[offen[b]].mitte)))?;
            Some(offen.remove(j))
        };
        let mut wer: Vec<(usize, Fund)> = vec![];
        if let Some(i) = nimm(&mut offen, &|p| -nass(&seen, &fluss, p)) {
            wer.push((i, Fisch));
        }
        let lager = match art {
            Auental => z.unter(2),
            Weiherfeld | Flusstal => 1,
            Steingrund => 1 + z.unter(2),
            Moor => z.unter(2),
        };
        // Robbers like it steep and far from the road.
        for _ in 0..lager.min(k - 3) {
            if let Some(i) = nimm(&mut offen, &|p| zwischen(winkel(p), tor) + 0.02 * nass(&seen, &fluss, p).min(20.)) {
                wer.push((i, Raeuber));
            }
        }
        // The best soil lies low and near the road, the ore farthest from any water.
        if let Some(i) = nimm(&mut offen, &|p| -zwischen(winkel(p), tor)) {
            wer.push((i, Korn));
        }
        if let Some(i) = nimm(&mut offen, &|p| nass(&seen, &fluss, p)) {
            wer.push((i, Erz));
        }
        for i in offen {
            let w = z.zahl();
            wer.push((
                i,
                match art {
                    Steingrund if w < 0.5 => Erz,
                    Weiherfeld if w < 0.5 => Korn,
                    Flusstal if w < 0.3 => Korn,
                    _ if w < 0.75 => Wald,
                    _ => Weide,
                },
            ));
        }
        wer.sort_by_key(|x| x.0);
        for (i, f) in wer {
            nachbarn[i].fund = f;
        }
        // A pond for whoever is said to have fish, if the big water does not reach there.
        if let Some(m) = nachbarn.iter().find(|n| n.fund == Fisch).map(|n| n.mitte).filter(|&m| nass(&seen, &fluss, m) > 14.) {
            weiten.push(([m[0] * 0.93, m[1] * 0.93], z.zwischen(9., 14.)));
        }
        for (o, r) in weiten {
            if nass(&seen, &fluss, o) > r + 12. && abstand(o, einfahrt) > r + 18. && zwischen(winkel(o), tor) > 0.45 {
                seen.push(see(z, o, r));
            }
        }
        // Veins: at home near the rock, elsewhere where the hills begin.
        let reich = match art {
            Auental => 1.,
            Weiherfeld => 0.85,
            Steingrund => 1.5,
            Flusstal => 0.75,
            Moor => 1.05,
        };
        let mut adern = vec![];
        let daheim = match art {
            Steingrund | Moor => 2,
            _ => 1 + z.unter(2),
        };
        let zuerst = if art == Moor || z.zahl() < 0.4 { Kohle } else { Eisen };
        for i in 0..daheim {
            for _ in 0..60 {
                let o = richtung(z.zwischen(0., TAU), z.zwischen(44., 57.));
                if nass(&seen, &fluss, o) > 15. && abstand(o, BURG) > 27. && abstand(o, einfahrt) > 20. && adern.iter().all(|a: &(Ort, Ware, u16)| abstand(a.0, o) > 24.) {
                    let was = if (i == 0) == (zuerst == Eisen) || art == Moor && i == 1 && z.zahl() < 0.4 { Eisen } else { Kohle };
                    let was = if art == Moor && i == 0 { Kohle } else { was };
                    adern.push((o, was, (z.zwischen(52., 84.) * reich) as u16));
                    break;
                }
            }
        }
        for n in &nachbarn {
            let zahl = match n.fund {
                Erz => 2,
                Raeuber => 1 + z.unter(2),
                Wald | Weide => (z.zahl() < 0.3) as usize,
                _ => 0,
            };
            let zuerst = z.zahl() < 0.5;
            for i in 0..zahl {
                let was = if (i == 0) == zuerst { Eisen } else { Kohle };
                let o = [n.mitte[0] * 0.9 + z.zwischen(-15., 15.), n.mitte[1] * 0.9 + z.zwischen(-15., 15.)];
                let viel = if n.fund == Erz { z.zwischen(120., 230.) } else { z.zwischen(80., 150.) };
                adern.push((o, was, (viel * reich) as u16));
            }
        }
        // Crags where the ore lies, so that one sees from afar what it is good for.
        for m in nachbarn.iter().filter(|n| n.fund == Erz).map(|n| n.mitte).collect::<Vec<_>>() {
            let (o, e) = ([m[0] * 0.86, m[1] * 0.86], richtung(z.zwischen(0., PI), z.zwischen(4., 9.)));
            if nass(&seen, &fluss, o) > 24. {
                klippen.push(Klippe { von: [o[0] - e[0], o[1] - e[1]], nach: [o[0] + e[0], o[1] + e[1]], hoch: z.zwischen(4., 7.) });
            }
        }
        let berge = match art {
            Auental => ([z.zwischen(71., 80.), z.zwischen(122., 130.)], z.zwischen(14., 21.)),
            Weiherfeld => ([z.zwischen(84., 93.), 131.], z.zwischen(8., 14.)),
            Steingrund => ([z.zwischen(67., 73.), z.zwischen(110., 117.)], z.zwischen(20., 28.)),
            Flusstal => ([z.zwischen(74., 84.), z.zwischen(122., 130.)], z.zwischen(13., 21.)),
            Moor => ([z.zwischen(82., 92.), 131.], z.zwischen(8., 14.)),
        };
        let [grund, wellig] = match art {
            Auental => [1.1, 1.],
            Weiherfeld => [1.1, 0.85],
            Steingrund => [1.2, 0.95],
            Flusstal => [1.1, 0.8],
            Moor => [0.95, 0.42],
        };
        let kuppen = (0..z.unter(if art == Moor { 2 } else { 5 }))
            .map(|_| (richtung(z.zwischen(0., TAU), z.zwischen(48., 84.)), z.zwischen(15., 26.), z.zwischen(2.5, 6.)))
            .filter(|k| abstand(k.0, einfahrt) > k.1 + 4.)
            .collect();
        let lichtungen = (0..2 + z.unter(5)).map(|_| (richtung(z.zwischen(0., TAU), z.zwischen(55., 112.)), z.zwischen(7., 15.))).collect();
        let wesen = Wesen {
            boden: match art {
                Auental => z.zwischen(0.95, 1.1),
                Weiherfeld => z.zwischen(1.15, 1.3),
                Steingrund => z.zwischen(0.66, 0.78),
                Flusstal => z.zwischen(1., 1.12),
                Moor => z.zwischen(0.62, 0.72),
            },
            kornkammer: nachbarn.iter().position(|n| n.fund == Korn).unwrap_or(0),
            raeuber_ab_winter: match art {
                Auental | Moor => 2,
                _ => 1,
            },
            nadel: match art {
                Auental => z.zwischen(-0.08, 0.08),
                Weiherfeld => z.zwischen(-0.22, -0.1),
                Steingrund => z.zwischen(0.22, 0.36),
                Flusstal => z.zwischen(-0.12, 0.05),
                Moor => z.zwischen(-0.02, 0.1),
            },
            klippen: klippen.iter().map(|k| [(k.von[0] + k.nach[0]) / 2., (k.von[1] + k.nach[1]) / 2.]).collect(),
            baeche: match art {
                Steingrund => true,
                Auental | Flusstal => z.zahl() < 0.5,
                _ => false,
            },
            fluss,
            furten,
            paesse,
            einfahrt: Some(einfahrt),
            spiegel: z.zahl() < 0.5,
            ferne: z.unter(4000) as f32,
        };
        Self {
            rausch,
            art,
            wesen,
            hand: None,
            seen,
            klippen,
            berge,
            lang: [z.zwischen(0., PI), z.zwischen(0., 0.12)],
            grund,
            wellig,
            burgberg: [z.zwischen(3.8, 6.2), z.zwischen(0., TAU), z.zwischen(0.05, 0.22)],
            kuppen,
            wald: match art {
                Auental => z.zwischen(1.1, 1.3),
                Weiherfeld => z.zwischen(0.55, 0.72),
                Steingrund => z.zwischen(1.1, 1.3),
                Flusstal => z.zwischen(0.8, 1.),
                Moor => z.zwischen(0.5, 0.65),
            },
            lichtungen,
            waldrand: [z.zwischen(29., 38.), z.zwischen(54., 66.)],
            laub: match art {
                Moor => [2, 2, 2, 0],
                Flusstal => [0, 1, 1, 2],
                Weiherfeld => [0, 1, 1, 2],
                _ => [0, 0, 1, 2],
            },
            nachbarn,
            adern,
            weit: None,
        }
    }
    /// Metres to the nearest shore, negative in the water.
    pub fn ufer(&self, p: Ort) -> f32 {
        if let Some(t) = self.hand {
            return t
                .seen
                .iter()
                .map(|&(m, r)| {
                    let w = (p[1] - m[1]).atan2(p[0] - m[0]);
                    let r = r * (1. + 0.14 * (w * 3. + 0.7 + m[0]).sin() + 0.083 * (w * 5. + 2. + m[1]).sin());
                    abstand([p[0], m[1] + (p[1] - m[1]) * 1.25], m) - r
                })
                .fold(f32::MAX, f32::min);
        }
        if let Some(u) = self.weit.as_ref().and_then(|w| w.fern_vom_wasser(p)) {
            return u;
        }
        if let Some(w) = &self.weit {
            // Of so many lakes most are too far off to matter.
            return self.seen.iter().fold(w.zum_fluss(&self.wesen.fluss, p), |u, s| if abstand(s.mitte, p) - 1.5 * s.r - 6. > u { u } else { u.min(s.ufer(p)) });
        }
        self.seen.iter().map(|s| s.ufer(p)).fold(zum_fluss(&self.wesen.fluss, p), f32::min)
    }
    /// Metres to the nearest outcrop, and how high it stands.
    pub fn klippe(&self, p: Ort) -> (f32, f32) {
        if let Some(t) = self.hand {
            return (t.klippen.iter().map(|k| abstand(p, *k)).fold(f32::MAX, f32::min), 3.4);
        }
        self.klippen.iter().map(|k| (zur_strecke(k.von, k.nach, p).0, k.hoch)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::MAX, 0.))
    }
    /// How high the ground lies here.
    pub fn hoehe(&self, p: Ort, s: u32) -> f32 {
        let ([innen, aussen], gipfel) = self.berge;
        let r = p[0].hypot(p[1]);
        let flach = rauschen(p[0] / 42., p[1] / 42., s) * 3.2 + rauschen(p[0] / 13., p[1] / 13., s + 1) * 0.55;
        let unruhig = || 14. * (rauschen(p[0] / 30., p[1] / 30., s + 2) - 0.5);
        let zacken = || 9. + gipfel * rauschen(p[0] / 24., p[1] / 24., s + 3);
        let u = self.ufer(p);
        if self.hand.is_some() {
            let berg = stufe(innen, aussen, r + unruhig()) * zacken();
            let huegel = 4.6 * (1. - stufe(15., 40., abstand(p, BURG)));
            let land = 1.1 + flach * stufe(8., 40., u) + berg * stufe(2., 30., u) + huegel + 3.4 * (1. - stufe(2., 9., self.klippe(p).0));
            return if u < 6. { (-3.2 + (land + 3.2) * stufe(-13., 6., u)).min(land) } else { land };
        }
        let tal = || {
            let w = winkel(p);
            // Longer one way than the other, wide where the corn grows, open where the road comes in.
            let korn = self.nachbarn.iter().filter(|n| n.fund == Korn).map(|n| 1. - stufe(0., 0.7, zwischen(winkel(n.mitte), w))).fold(0., f32::max);
            let r = r * (1. - self.lang[1] * (2. * (w - self.lang[0])).cos()) - 13. * korn
                + 26. * (rauschen(w.sin() * 2.3 + 50., w.cos() * 2.3 + 50., s + 4) - 0.5) * stufe(40., 80., r);
            // Every neighbour lives in a hollow of his own, or nobody would get there.
            let mulde =
                self.nachbarn.iter().skip(1).map(|n| (if matches!(n.fund, Erz | Raeuber) { 0.7 } else { 0.8 }) * (1. - stufe(11., 40., abstand(n.mitte, p)))).fold(0., f32::max);
            stufe(innen, aussen, r + unruhig()) * zacken() * (1. - 0.93 * self.wesen.pass(p)).min(1. - mulde)
        };
        let berg = self.weit.as_ref().map_or_else(tal, |w| w.hoehe(p, s));
        let [hoch, dreh, oval] = self.burgberg;
        let b = [p[0] - BURG[0], p[1] - BURG[1]];
        let huegel = if b[0].hypot(b[1]) > 60. { 0. } else { hoch * (1. - stufe(15., 40., b[0].hypot(b[1]) * (1. + oval * (2. * (winkel(b) - dreh)).cos()))) };
        let kuppen: f32 = self.kuppen.iter().map(|&(o, r, h)| h * (1. - stufe(0.1 * r, r, abstand(o, p)))).sum();
        let (weit, stein) = self.klippe(p);
        let land = self.grund
            + self.wellig * flach * stufe(8., 40., u) * (0.58 + 0.42 * stufe(36., 64., p[0].hypot(p[1] + 8.)))
            + berg * stufe(2., 30., u)
            + huegel * stufe(0., 9., u)
            + kuppen * stufe(4., 20., u)
            + stein * (1. - stufe(1.5, 6. + stein, weit)) * stufe(0., 6., u);
        let h = if u < 6. { (-3.2 + (land + 3.2) * stufe(-13., 6., u)).min(land) } else { land };
        // Where one wades the bed is gravel, two hands under the water: with less the river looks dammed up.
        self.wesen.furten.iter().fold(h, |h, &f| {
            let (l, q, lang, breit) = an_der_furt(f, p);
            if !(-3. ..lang + 3.).contains(&l) {
                return h;
            }
            let kies = -0.23 + 0.05 * (rauschen(p[0] * 0.8, p[1] * 0.8, 4021) - 0.5);
            h + (h.max(kies) - h) * (1. - stufe(breit, breit + 4., q.abs()))
        })
    }
    /// Rock that sticks out besides the outcrops and the steep.
    pub fn schrofen(&self, p: Ort, g: f32) -> bool {
        if let Some(w) = &self.weit {
            return w.fels(p) || g > 0.80 && w.boden_hier(p) == crate::orte::Landstrich::Karst && p[0].hypot(p[1]) > 90.;
        }
        match self.hand {
            Some(t) => p[1] < -48. && p[0] * t.klippen[0][0] > 1000. && g > 0.72,
            None => g > 0.70 && p[0].hypot(p[1]) > 60. && self.wesen.pass(p) < 0.2 && self.nachbarn.iter().any(|n| matches!(n.fund, Erz | Raeuber) && abstand(n.mitte, p) < 38.),
        }
    }
    /// How much thicker or thinner the wood stands here than elsewhere in the valley.
    pub fn waldig(&self, p: Ort) -> f32 {
        if self.hand.is_some() {
            return 1.;
        }
        let (mut summe, mut alle) = (0.35, 0.35);
        for n in &self.nachbarn {
            let nah = (1. - abstand(n.mitte, p) / 62.).max(0.).powi(2) * 3.;
            let viel = match n.fund {
                Wald => 1.7,
                Korn => 0.3,
                Weide => 0.55,
                Fisch => 0.9,
                Dorf => 1.,
                Erz | Raeuber => 1.05,
            };
            summe += nah * viel;
            alle += nah;
        }
        let licht = self.lichtungen.iter().map(|&(o, r)| stufe(r * 0.7, r * 1.2, abstand(o, p) + 3. * (rauschen(p[0] / 5., p[1] / 5., 77) - 0.5))).fold(1., f32::min);
        let r = p[0].hypot(p[1]);
        let strasse = 1. - 0.75 * self.wesen.pass(p) * stufe(55., 80., r) * if self.weit.is_some() { 1. - stufe(95., 130., r) } else { 1. };
        summe / alle * licht * strasse
    }
    /// Alders and birches along the water, 0 to 1.
    pub fn auwald(&self, p: Ort) -> f32 {
        if self.hand.is_some() {
            return 0.;
        }
        let u = self.ufer(p);
        stufe(4., 6.5, u) * (1. - stufe(9., 15., u)) * stufe(0.45, 0.7, rauschen(p[0] / 14., p[1] / 14., 5519))
    }
}
/// Names for the valley and its neighbours, each for what is to be had there.
fn namen(f: Fund, art: Talart) -> &'static [&'static str] {
    match f {
        Dorf => match art {
            Auental => &["Auental", "Lindenau", "Froschau", "Krähenau", "Erlengrund", "Hinterau", "Mittelprächtig", "Sankt Nimmerlein", "Wiesenbronn", "Oberunterau"],
            Weiherfeld => &["Weiherfeld", "Kornblum", "Gänsefeld", "Langweiler", "Entenruh", "Breitwies", "Strohhausen", "Krautheim", "Flachslanden", "Butterfeld"],
            Steingrund => &["Steingrund", "Kaltenfels", "Engenthal", "Magerstein", "Schattwald", "Hartegg", "Knochenau", "Klemmbach", "Wenigbrot", "Finstergrund"],
            Flusstal => &["Furtwangen am Nass", "Zweiufern", "Beiderseits", "Drübenau", "Brückenlos", "Krummfluss", "Treibgut", "Hochwasser", "Flussabwärts", "Kiesfurt"],
            Moor => &["Mückenmoos", "Nebelmoos", "Torfingen", "Feuchtwinkel", "Birkenmoor", "Schwarzwasser", "Stiefelsuch", "Untergluck", "Irrlichten", "Moosach im Loch"],
        },
        Wald => &["Königsforst", "Eichgrund", "Tannicht", "Holzweg", "Bärendienst", "Finsterloh", "Pilzfrieden", "Wurzelsepp", "Eulenspiegel", "Knackholz"],
        Erz => &["Rabenstein", "Kahler Kopf", "Eisenkar", "Harte Nuss", "Steiler Zahn", "Schwerer Brocken", "Hammerschlag", "Dickschädel", "Geißbuckel", "Kopfnuss"],
        Fisch => match art {
            Moor => &["Schilfland", "Nasse Füße", "Unkenloch", "Froschkonzert", "Blubberwinkel", "Egelteich", "Reihergrund"],
            _ => &["Seewinkel", "Schilfland", "Hechtlöffel", "Froschkonzert", "Nasse Füße", "Karpfenruh", "Reihergrund", "Anglerlatein"],
        },
        Korn => &["Goldäcker", "Kuckucksau", "Moorwiese", "Fette Wiese", "Speckgürtel", "Vollbauch", "Butterland", "Krautacker", "Ährenwort", "Hamsterbacke"],
        Weide => &["Sonnenleite", "Schafsruh", "Gänsemarsch", "Blökwiese", "Ziegenlaune", "Kuhle Mulde", "Mittagsschlaf", "Hirtenlangweil"],
        Raeuber => &["Hohe Wacht", "Galgenhöhe", "Teufelskanzel", "Langfinger", "Beutelschneise", "Halsabschneide", "Diebsgrund", "Mein und Dein"],
    }
}
/// One name for each of the neighbours, never the same twice in a valley.
pub(crate) fn taufen(r: &Riss, z: &mut Zufall) -> Vec<&'static str> {
    let mut aus: Vec<&'static str> = vec![];
    for n in &r.nachbarn {
        let v = namen(n.fund, r.art);
        let k = z.unter(v.len());
        let name = (0..v.len()).map(|i| v[(k + i) % v.len()]).find(|n| !aus.contains(n)).unwrap_or(v[k]);
        aus.push(name);
    }
    aus
}
