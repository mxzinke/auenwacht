//! The yard of the castle: its floor, its ways, and everything that stands in it.
use super::*;
use platz::Boden;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use turm::{SAND, steinton};

/// The floor inside the wall.
const HOCH: f32 = 0.043;
/// The well, and how far its paving reaches.
const BRUNNEN: V = V(2.9, 0., 5.6);
const TRAUFE: f32 = 1.36;
/// The way to the chapel runs along here.
const ABZWEIG: f32 = 3.62;

/// Where a thing stands: against the wall and looking inwards, or free. Angles count from the gate, a quarter turn is the right-hand wall.
#[derive(Clone, Copy)]
enum Ort {
    An(f32, f32),
    Bei(f32, f32, f32),
}
use Ort::{An, Bei};
impl Ort {
    /// Middle, and where its front looks.
    fn lage(self) -> (V, f32) {
        match self {
            An(a, r) => (kreis(a) * r, a + PI),
            Bei(x, z, blick) => (V(x, 0., z), blick),
        }
    }
}
struct Ding {
    /// The first stage it stands at, and the last.
    stufen: [u8; 2],
    ort: Ort,
    /// Width and depth on the ground: nothing stands inside anything else, see the test.
    #[cfg_attr(not(test), expect(dead_code))]
    mass: [f32; 2],
    baue: fn(&mut Werk, u8),
}
const fn ding(stufen: [u8; 2], ort: Ort, mass: [f32; 2], baue: fn(&mut Werk, u8)) -> Ding {
    Ding { stufen, ort, mass, baue }
}
/// Everything that stands in the yard. The city castle has houses along its wall instead of sheds.
const DINGE: &[Ding] = &[
    ding([0, 4], Bei(BRUNNEN.0, BRUNNEN.2, 0.), [2.1, 2.1], brunnen),
    ding([0, 4], Bei(-7.85, 1.9, 0.), [1.5, 1.5], |w, _| heu::haufen(w, X * 0., 0.933, 1)),
    ding([0, 4], Bei(-9.633, -0.98, -0.19), [1.9, 1.2], |w, _| zier::wagen(w, None, Zier::Handkarren, 0)),
    ding([0, 3], An(0.86, 9.3), [3., 1.7], waffen),
    ding([0, 3], An(-0.92, 10.2), [3.8, 1.3], |w, _| faesser(w)),
    ding([0, 3], An(1.62, 10.7), [2.4, 0.8], |w, _| brennholz(w)),
    ding([0, 3], An(-1.95, 10.6), [1.7, 0.5], |w, _| dorf::bank(w, X * 0., 1.7)),
    // Behind the hall: hay and harness, and beds along the sunny side.
    ding([0, 3], An(2.62, 9.4), [3., 1.9], |w, _| heu(w)),
    ding([0, 3], An(-2.64, 9.6), [2.45, 1.1], beet),
    ding([0, 3], An(-2.36, 9.6), [2.45, 1.1], beet),
    ding([0, 1], Bei(6.9, 3.5, 0.), [2.45, 1.1], beet),
    ding([0, 1], Bei(6.9, 2.1, 0.), [2.45, 1.1], beet),
    ding([2, 4], Bei(-5.736, 1.684, 0.), [2.45, 1.1], beet),
    ding([0, 1], Bei(7.5, -3.3, -1.37), [4.6, 0.3], |w, stufe| waesche::voll(w, stufe as usize)),
    ding([2, 4], Bei(8.95, -3.7, -FRAC_PI_2), [4.6, 0.3], |w, _| waesche::voll(w, 2)),
    ding([1, 4], Bei(9.2, 1.6, -1.3), [1.3, 0.5], |w, _| puppe(w)),
    ding([3, 4], Bei(-3.16, 1.7, 0.), [1., 0.8], |w, _| schleifstein(w)),
    ding([4, 4], Bei(-5.742, 2.75, 0.), [0.8, 0.8], |w, _| land::fass(w, X * 0., 0.396, 0.952)),
];
/// Where goods lie: name, middle and width. Those with a width have a grating; `frei` is for whatever has no place of its own.
const LAGER: &[(&str, [f32; 2], f32)] = &[
    ("stamm", [-3.31, 6.9], 2.96),
    ("stamm", [-3.31, 7.98], 2.96),
    ("bretter", [-3.31, 4.75], 3.12),
    ("bretter", [-3.31, 5.8], 3.12),
    ("stein", [-4.04, 3.43], 1.14),
    ("stein", [-2.63, 3.43], 1.14),
    ("brennholz", [2.5, 7.75], 1.16),
    ("brennholz", [3.86, 7.75], 1.16),
    ("frei", [1.75, 8.9], 0.),
    ("frei", [2.85, 8.9], 0.),
    ("frei", [1.75, 9.95], 0.),
    ("frei", [2.85, 9.95], 0.),
    ("frei", [5., 7.75], 0.),
    ("frei", [-5.4, 7.5], 0.),
    ("frei", [-3., 9.7], 0.),
];
/// From the gate to a door at `x` whose steps end at `z`: straight in, and a soft bend at the end.
pub fn gang(x: f32, z: f32) -> Vec<[f32; 3]> {
    [0.2, 0.4, 0.6, 0.8, 1., 1.6].map(|t: f32| hauptweg(x, z, z + t * (WENDE - z))).into_iter().chain([Z * 12.84]).map(|p| [p.0, HOCH + 0.015, p.2]).collect()
}
/// Before that the way from the gate is straight.
const WENDE: f32 = 7.;
fn hauptweg(x: f32, von: f32, z: f32) -> V {
    let t = ((WENDE - z) / (WENDE - von)).clamp(0., 1.);
    V(x * t * t * (3. - 2. * t), HOCH, z)
}
/// How far the way to the chapel goes. In the city castle a storehouse stands at its end.
fn abzweig(stufe: u8) -> f32 {
    if stufe == 4 { 5.35 } else { 6.75 }
}
/// The door of the hall at a stage, and where its steps end.
fn haupttuer(stufe: u8) -> (f32, f32) {
    [(1.888, 2.18), (1.888, 3.29), (-0.57, 1.38)][stufe.min(2) as usize]
}

/// Beaten earth in rings and slices: fine enough that snow and rain end where a roof does, and that ways show in its tones.
pub fn boden(w: &mut Werk, r: f32, stufe: u8) {
    let art = Boden::hof(stufe);
    let (n, m) = if w.nah { (60, 14) } else { (30, 4) };
    let p = |i: usize, k: usize| kreis(TAU * i as f32 / n as f32) * (r * k as f32 / m as f32) + Y * HOCH;
    w.zertreten(|w| {
        for i in 0..n {
            for k in 0..m {
                let mut q = vec![p(i, k), p(i, k + 1), p(i + 1, k + 1), p(i + 1, k)];
                q.truncate(if k == 0 { 3 } else { 4 });
                w.flaeche(0.02, Erde, BODEN, &q);
                let toene: Vec<_> = q.iter().map(|&p| art.ton(p) * 0.6 + BODEN * 0.5).collect();
                w.toene(Erde, &toene);
            }
        }
    });
}
/// Thousands of soles have made the slabs of the yard greyer and more alike than the stones of the wall.
const PFLASTER: V = V(0.72, 0.66, 0.54);
/// A slab with worn edges on the ground. Its corners run round against the clock, seen from above.
fn steinplatte(w: &mut Werk, f: f32, c: V, q: [V; 4], hoch: f32) {
    let m = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    let oben = q.map(|p| p + (m - p).eins() * 0.045 + Y * hoch);
    w.flaeche(f, Erde, c, &oben);
    for i in 0..4 {
        let k = (i + 1) % 4;
        w.flaeche(f, Erde, c * 0.8, &[q[k], oben[k], oben[i], q[i]]);
    }
}
/// Slabs of every size along a line, as the quarry gave them, with earth in the joints. `halb` is half the width.
pub(super) fn pflaster(w: &mut Werk, f: f32, weg: &dyn Fn(f32) -> V, lang: f32, halb: f32) {
    let quer = |t: f32| (weg(t + 0.02) - weg(t - 0.02)).kreuz(Y).eins() * -1.;
    if !w.nah {
        let n = 6;
        for i in 0..n {
            let [(a, d), (b, e)] = [i, i + 1].map(|i| i as f32 / n as f32).map(|t| (weg(t) + Y * 0.012, quer(t) * halb));
            w.flaeche(f, Erde, SAND * 0.95, &[a - d, b - e, b + e, a + d]);
        }
        return;
    }
    let reihen = (lang / 0.5).round() as usize;
    // Rows of uneven depth.
    let linien: Vec<f32> = (0..=reihen).map(|i| (i as f32 + if i % reihen == 0 { 0. } else { w.los.zw(-0.24, 0.24) }) / reihen as f32).collect();
    for i in 0..reihen {
        let zahl = (halb * 2. / 0.48 + w.los.zw(-0.4, 0.6)).round().max(2.) as usize;
        // Where the joints between them run. Outside every slab ends where it ends.
        let mut fugen: Vec<f32> = (0..=zahl).map(|k| -1. + 2. * (k as f32 + w.los.zw(-0.32, 0.32)) / zahl as f32).collect();
        fugen[0] = -1. - w.los.zw(-0.08, 0.16);
        fugen[zahl] = 1. + w.los.zw(-0.08, 0.16);
        for paar in fugen.windows(2) {
            let mut ecke = |t: usize, u: f32, dt: f32, du: f32| {
                let t = linien[i + t] + (dt * w.los.zw(0.008, 0.04)) / lang;
                weg(t) + quer(t) * (u * halb + du * w.los.zw(0.008, 0.035)) - Y * 0.01
            };
            let q = [ecke(0, paar[0], 1., 1.), ecke(1, paar[0], -1., 1.), ecke(1, paar[1], -1., -1.), ecke(0, paar[1], 1., -1.)];
            let c = steinton(w) * 0.5 + PFLASTER;
            let hoch = w.los.zw(0.02, 0.03);
            steinplatte(w, f, c, q, hoch);
        }
    }
}

pub fn hof(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    // Everything rolls its own dice: what stays the same keeps standing when the castle grows.
    let saat = w.los.0;
    let wuerfle = |w: &mut Werk, nr: usize| {
        w.los = Los(saat.wrapping_mul(33).wrapping_add(nr as u64 * 6271));
        w.los.zw(0., 1.);
    };
    lager(w, bau);
    wuerfle(w, 1);
    let (x, von) = haupttuer(stufe);
    let lang = 11.12 - von;
    let halb = 0.62 + 0.1 * stufe as f32;
    w.zertreten(|w| pflaster(w, 0.118, &|t| hauptweg(x, von, von + 0.05 + t * lang), lang, halb));
    if stufe >= 2 {
        wuerfle(w, 2);
        // The second way leads past the well to the chapel steps.
        let (a, b) = (halb + 0.1, abzweig(stufe));
        w.zertreten(|w| pflaster(w, 0.124, &|t| V(a + (b - a) * t, HOCH, ABZWEIG), b - a, 0.5));
    }
    wuerfle(w, 3);
    schwelle(w);
    for (i, d) in DINGE.iter().enumerate().filter(|(_, d)| (d.stufen[0]..=d.stufen[1]).contains(&stufe)) {
        wuerfle(w, 10 + i);
        let (m, blick) = d.ort.lage();
        w.lokal(m + Y * HOCH, V(blick.cos(), 0., -blick.sin()), |w| (d.baue)(w, stufe));
    }
    bau.platz("brunnen", BRUNNEN + Y * HOCH, 0.);
    if w.nah {
        wuerfle(w, 4);
        // Where nobody treads the grass comes back: along the foot of the wall, and round whatever stands for years.
        for i in 0..22 {
            let a = 0.32 + (TAU - 0.64) * (i as f32 + w.los.zw(-0.4, 0.4)) / 21.;
            let (r, h) = (w.los.zw(11.55, 11.95), w.los.zw(0.14, 0.36));
            platz::gras(w, kreis(a) * r + Y * HOCH, h);
        }
        for (x, z) in [(-7.12, 2.75), (-8.7, 1.5), (4.2, 4.75), (4.1, 6.4), (-5.15, 6.6), (-5.1, 5.2), (3.2, 7.1)] {
            for j in 0..2 {
                let h = w.los.zw(0.12, 0.26);
                platz::gras(w, V(x, HOCH, z) + kreis(j as f32 * 2.29) * 0.17, h);
            }
        }
    }
}
/// A grating of boards on two sleepers keeps the stores out of the mud, and shows where they go.
fn lager(w: &mut Werk, bau: &mut Bau) {
    for &(name, [x, z], breite) in LAGER {
        let p = V(x, HOCH, z);
        bau.platz(name, p + Y * if breite > 0. { 0.11 } else { 0. }, 0.);
        if !w.nah || breite == 0. {
            continue;
        }
        for r in [-1., 1.] {
            w.block(0.298, Balken, EICHE, p + X * (breite * 0.337 * r) + Y * 0.03, V(0.139, 0.06, 0.96));
        }
        for k in 0..4 {
            let c = HOLZ * w.los.zw(0.62, 1.02);
            let kurz = w.los.zw(0.86, 1.);
            w.block(0.302, Brett, c, p + V(0., 0.085, -0.36 + 0.24 * k as f32), V(breite * kurz, 0.05, 0.17));
        }
    }
}
/// The sill of the gate, and a paved ramp for the carts that meets the road wherever it lies.
pub(super) fn schwelle(w: &mut Werk) {
    w.block(0.117, Bruchstein, SAND * 0.95, V(0., -0.38, 12.02), V(2.86, 0.84, 1.7));
    let n = if w.nah { 7 } else { 1 };
    let rampe = |i: usize, x: f32| {
        let t = i as f32 / n as f32;
        V(x * (1.43 + 0.22 * t), 0.04 - 0.76 * t * (0.72 + 0.28 * t), 12.84 + 2.1 * t)
    };
    for i in 0..n {
        let c = SAND * if n == 1 { 0.86 } else { w.los.zw(0.78, 0.98) };
        let (l, r) = ([rampe(i, -1.), rampe(i + 1, -1.)], [rampe(i, 1.), rampe(i + 1, 1.)]);
        w.flaeche(0.118, Bruchstein, c, &[l[1], r[1], r[0], l[0]]);
        for (o, u) in [(l[0], l[1]), (r[1], r[0])] {
            w.flaeche(0.118, Bruchstein, SAND * 0.7, &[V(o.0, -0.79, o.2), V(u.0, -0.79, u.2), u, o]);
        }
    }
}

/// A deep shaft in a ring of slabs. First only boards lie over it, then it gets a windlass under a roof.
pub(super) fn brunnen(w: &mut Werk, stufe: u8) {
    let m = brunnen::BURG;
    let (r, rand) = (m.r, m.hoch + 0.14);
    brunnen::becken(w, m);
    if w.nah {
        for j in 0..15 {
            let ecke = |weit: f32, t: f32| kreis(TAU * (j as f32 + t) / 15.) * weit - Y * 0.01;
            let aussen = w.los.zw(TRAUFE - 0.12, TRAUFE);
            let c = steinton(w) * 0.5 + PFLASTER;
            steinplatte(w, 0.138, c, [ecke(r - 0.04, 0.04), ecke(aussen, 0.03), ecke(aussen, 0.97), ecke(r - 0.04, 0.96)], 0.034);
        }
    }
    if stufe == 0 {
        for k in 0..5 {
            let c = HOLZ * w.los.zw(0.66, 1.);
            let (z, x) = (-0.52 + 0.26 * k as f32, w.los.zw(-0.04, 0.04));
            w.block(0.41, Brett, c, V(x, rand + 0.045, z), V(2. * (0.86 - z * z).sqrt(), 0.05, 0.245));
        }
        brunnen::eimer(w, 0.97, V(0.2, rand + 0.07, 0.1), 1.);
        return;
    }
    let oben = 2.3;
    for x in [-m.pfosten, m.pfosten] {
        w.pfahl(0.359, V(x, rand - 0.06, 0.), oben - rand + 0.06, 0.13);
        w.brett(0.4, EICHE, V(x, oben - 0.06, -0.55), V(x, oben - 0.06, 0.55), 0.12);
    }
    w.block(0.402, Balken, EICHE, Y * (oben - 0.06), V(1.8, 0.12, 0.12));
    dach::Dach::neu(1.7, 1.3, oben, 0.8).weit(0.2, 0.16).decke(w, Schindel, GRAUHOLZ);
    for u in [X, -X] {
        w.lokal(u.kreuz(Y) * 0.62 + Y * (oben - fachwerk::TRAUFE), u, |w| fachwerk::brettergiebel(w, 0.8, 0.8, 0., false, &[]));
    }
    brunnen::voller_eimer(w, 0.97, kreis(-0.9) * 1.22 + Y * 0.03, 1.);
}
/// Lances and shields out of the rain.
pub(super) fn waffen(w: &mut Werk, _: u8) {
    land::unterstand(w, 3., 1.7, 2.05, Schindel, GRAUHOLZ);
    w.brett(0.72, EICHE, V(-1.2, 1.25, -0.62), V(1.2, 1.25, -0.62), 0.1);
    for i in 0..6 {
        let x = -1. + 0.38 * i as f32;
        let neigt = w.los.zw(-0.05, 0.05);
        let (u, o) = (V(x, 0.03, -0.3), V(x + neigt, 1.98, -0.66));
        w.brett(0.93, HOLZ, u, o, 0.045);
        w.rund(0.94, Eisen, METALL, o, o + (o - u).eins() * 0.24, 0.035);
    }
    if w.nah {
        for (x, c) in [(-0.7, BLAU), (0.25, OXID)] {
            // Leaning against the lances, iron round the rim.
            let (m, d) = (V(x, 0.42, 0.02), V(0., 0.26, 0.966));
            let hoch = d.kreuz(X);
            let p = |i: usize, r: f32, vor: f32| {
                let a = TAU * i as f32 / 20.;
                m + (X * a.sin() + hoch * -a.cos()) * r + d * vor
            };
            for i in 0..20 {
                w.flaeche(0.95, Brett, if (i / 5) % 2 == 0 { c } else { LEINEN * 0.75 }, &[m + d * 0.05, p(i, 0.36, 0.), p(i + 1, 0.36, 0.)]);
                w.flaeche(0.95, Brett, HOLZ, &[m, p(i + 1, 0.36, -0.02), p(i, 0.36, -0.02)]);
                w.flaeche(0.952, Eisen, METALL * 1.6, &[p(i, 0.35, 0.02), p(i, 0.39, 0.012), p(i + 1, 0.39, 0.012), p(i + 1, 0.35, 0.02)]);
                w.flaeche(0.952, Eisen, METALL * 1.6, &[p(i, 0.39, 0.012), p(i, 0.39, -0.03), p(i + 1, 0.39, -0.03), p(i + 1, 0.39, 0.012)]);
            }
            w.rund(0.955, Eisen, METALL * 1.6, m + d * 0.02, m + d * 0.1, 0.07);
        }
    }
}
pub(super) fn faesser(w: &mut Werk) {
    for (x, z, r, h) in [(-1.35, 0.1, 0.42, 1.), (-0.45, -0.1, 0.42, 1.), (-0.9, 0.85, 0.36, 0.86)] {
        land::fass(w, V(x, 0., z), r, h);
    }
    w.lokal(V(0.75, 0., 0.), V(0.995, 0., 0.1), |w| zier::kiste(w, 0.7));
    w.lokal(V(0.7, 0.67, -0.03), V(0.98, 0., -0.2), |w| zier::kiste(w, 0.8));
    w.lokal(V(1.75, 0., 0.12), V(0.97, 0., -0.24), |w| zier::kiste(w, 0.75));
}
/// Firewood split and stacked, the block it was split on, and chips all round.
pub(super) fn brennholz(w: &mut Werk) {
    let klotz = V(-0.2, 0., 1.35);
    if w.nah {
        for i in 0..30 {
            let (reihe, lage) = (i % 10, i / 10);
            let r = w.los.zw(0.085, 0.12);
            let m = V(-1.08 + 0.24 * reihe as f32 + 0.1 * (lage % 2) as f32, 0.11 + 0.2 * lage as f32, 0.);
            let c = HOLZ * w.los.zw(0.6, 1.05);
            let lang = w.los.zw(0.3, 0.4);
            w.rund(0.86, Balken, c, m - Z * 0.36, m + Z * lang, r);
        }
        for _ in 0..34 {
            let p = klotz + kreis(w.los.zw(0., TAU)) * (0.3 + 0.75 * w.los.zw(0., 1.).powi(2)) + Y * 0.008;
            let u = kreis(w.los.zw(0., TAU)) * w.los.zw(0.03, 0.08);
            let v = u.kreuz(Y) * w.los.zw(0.3, 0.6);
            let c = HOLZ * w.los.zw(1.1, 1.9);
            w.flaeche(0.9, Erde, c, &[p - u - v, p - u * 0.6 + v, p + u + v + Y * 0.012, p + u * 0.7 - v]);
        }
    } else {
        w.block(0.86, Balken, HOLZ * 0.8, Y * 0.33, V(2.4, 0.66, 0.72));
    }
    w.rund(0.87, Balken, EICHE, klotz, klotz + Y * 0.46, 0.27);
    w.brett(0.9, HOLZ, klotz + V(-0.04, 0.5, 0.01), klotz + V(0.54, 0.84, -0.05), 0.045);
    w.block(0.91, Eisen, METALL, klotz + V(-0.02, 0.52, 0.01), V(0.05, 0.2, 0.16));
}
pub(super) fn heu(w: &mut Werk) {
    land::unterstand(w, 3., 1.9, 2.1, Schindel, GRAUHOLZ * 0.92);
    heu::haufen(w, V(-0.6, 0., -0.1), 0.88, 1);
    land::fass(w, V(1.05, 0., -0.45), 0.36, 0.86);
}
/// A straw man on a post for the guard to practise on.
pub(super) fn puppe(w: &mut Werk) {
    w.pfahl(0.721, X * 0., 1.793, 0.118);
    w.brett(0.731, EICHE, V(-0.61, 1.297, 0.), V(0.61, 1.297, 0.), 0.092);
    let n = if w.nah { 10 } else { 5 };
    w.kranz(0.855, Stroh, STROH, X * 0., &[(0.202, 0.768), (0.234, 1.27), (0.136, 1.423), (0., 1.434)], n);
    w.kranz(0.892, Tuch, LEINEN, X * 0., &[(0.096, 1.408), (0.191, 1.609), (0.132, 1.781), (0., 1.827)], n);
    if w.nah {
        for (y, r) in [(0.846, 0.214), (1.154, 0.236), (1.334, 0.196)] {
            w.kranz(0.94, Tuch, OXID, X * 0., &[(r, y), (r - 0.008, y + 0.043)], n);
        }
        // Somebody has given it a face, and it looks at whoever comes to hit it.
        for r in [-1., 1.] {
            w.rund(0.946, Balken, METALL, V(r * 0.063, 1.646, 0.17), V(r * 0.063, 1.646, 0.195), 0.021);
        }
        w.brett(0.946, OXID * 0.6, V(-0.06, 1.545, 0.158), V(0.07, 1.56, 0.155), 0.022);
        // Straw comes out at the cuffs.
        for j in 0..8 {
            let s = if j % 2 == 0 { 1. } else { -1. };
            let p = V(s * 0.56, 1.297, 0.);
            let q = p + V(s * w.los.zw(0.12, 0.24), w.los.zw(-0.11, 0.08), w.los.zw(-0.09, 0.09));
            w.brett(0.945, STROH * 1.2, p, q, 0.016);
        }
    }
}
fn schleifstein(w: &mut Werk) {
    for r in [-1., 1.] {
        w.pfahl(0.522, X * (r * 0.237), 0.677, 0.106);
        w.block(0.551, Balken, EICHE, V(0., 0.091, r * 0.278), V(0.814, 0.176, 0.12));
    }
    let m = Y * 0.618;
    w.rund(0.714, Eisen, METALL, m - X * 0.344, m + X * 0.457, 0.05);
    w.lokal(m, X, |w| {
        // Eighteen sides or it would not turn.
        let n = if w.nah { 18 } else { 6 };
        let p = |i: usize, x: f32| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            V(x, s * 0.4, c * 0.4)
        };
        for i in 0..n {
            w.flaeche(0.732, Erde, SAND * 0.62, &[p(i + 1, -0.07), p(i + 1, 0.07), p(i, 0.07), p(i, -0.07)]);
            w.flaeche(0.732, Erde, SAND * 0.56, &[X * 0.07, p(i, 0.07), p(i + 1, 0.07)]);
            w.flaeche(0.732, Erde, SAND * 0.56, &[X * -0.07, p(i + 1, -0.07), p(i, -0.07)]);
        }
    });
    w.brett(0.913, HOLZ, m + X * 0.436, m + X * 0.436 - Y * 0.246, 0.056);
}

/// The castle grows its own herbs.
pub(super) fn beet(w: &mut Werk, _: u8) {
    if w.nah {
        // Raked up in two ridges, dark and damp between them.
        let (hoch, lang) = (|k: i32| [0.12, 0.15, 0.168, 0.118, 0.168, 0.15, 0.12][k as usize], |i: i32| 1.2 * (i as f32 / 5. - 1.));
        let p = |i: i32, k: i32| V(lang(i), hoch(k) + 0.009 * ((i * 7 + k * 5) as f32).sin(), 0.5 * (k as f32 / 3. - 1.));
        let ton = |k: i32| BODEN * if k % 3 == 0 { 0.3 } else { 0.52 };
        // As trodden earth it lets the snow drift in softly where a roof hangs over it.
        w.zertreten(|w| {
            for i in 0..10 {
                for k in 0..6 {
                    w.flaeche(0.094, Erde, BODEN, &[p(i, k + 1), p(i + 1, k + 1), p(i + 1, k), p(i, k)]);
                    w.toene(Erde, &[ton(k + 1), ton(k + 1), ton(k), ton(k)]);
                }
            }
        });
    } else {
        w.block(0.094, Erde, BODEN * 0.46, Y * 0.079, V(2.42, 0.158, 1.008));
    }
    for r in [-1., 1.] {
        w.block(0.213, Brett, HOLZ, V(1.202 * r, 0.105, 0.), V(0.084, 0.211, 1.057));
        w.block(0.213, Brett, HOLZ, V(0., 0.105, 0.511 * r), V(2.425, 0.211, 0.072));
    }
    // One kind to a pair of rows.
    let anfang = w.los.zw(0., 2.99) as usize;
    for j in 0..5 {
        for r in [-1., 1.] {
            let m = V((j as f32 - 2.) * 0.45 + w.los.zw(-0.03, 0.03), 0.155, r * 0.2);
            if w.nah {
                KRAEUTER[(anfang + j / 2) % KRAEUTER.len()](w, m, j);
            } else {
                w.kranz(0.959, Pflanze, GRUEN, m, &[(0.192, 0.), (0., 0.362)], 5);
            }
        }
    }
}
/// What grows in the beds. Sage and lavender keep their leaves all year and sway from the root (`Werk::jungholz`), what blooms
/// or dies in winter has a number of `Werk::pflanze`. One more kind is one more line here.
const KRAEUTER: [fn(&mut Werk, V, usize); 3] = [salbei, lavendel, ringelblume];
/// A leaf from both sides, folded a little along its middle.
fn blatt(w: &mut Werk, c: V, a: V, e: V, breit: f32) {
    let quer = (e - a).kreuz(Y).eins() * breit;
    let m = a + (e - a) * 0.55 + Y * (breit * 0.35);
    for (l, r) in [(quer, -quer), (-quer, quer)] {
        w.flaeche(0.96, Pflanze, c, &[a, m + l, e]);
        w.flaeche(0.96, Pflanze, c * 0.88, &[a, e, m + r]);
    }
}
/// A bush of shoots, each with its grey leaves in pairs, crosswise and smaller towards the tip.
fn salbei(w: &mut Werk, m: V, _: usize) {
    w.jungholz(None, m.1, |w| {
        for k in 0..7 {
            let d = kreis(k as f32 * 2.4) * if k == 0 { 0.02 } else { w.los.zw(0.09, 0.13) };
            let (a, e) = (m + d * 0.2, m + d + Y * w.los.zw(0.17, 0.27));
            blatt(w, V(0.36, 0.33, 0.2), a, e, 0.006);
            for i in 0..5 {
                let t = 0.3 + 0.175 * i as f32;
                let q = kreis(k as f32 * 1.3 + i as f32 * 1.57);
                let c = V(0.40, 0.52, 0.36) * (w.los.zw(0.72, 1.) + 0.3 * t);
                for r in [-1., 1.] {
                    let b = a + (e - a) * t;
                    let e = b + q * (r * (0.115 - 0.055 * t)) + Y * w.los.zw(0.015, 0.05);
                    blatt(w, c, b, e, 0.026 - 0.008 * t);
                }
            }
        }
    });
}
fn lavendel(w: &mut Werk, m: V, nr: usize) {
    w.jungholz(None, m.1, |w| {
        for k in 0..22 {
            let d = kreis(k as f32 * 2.4);
            let e = m + d * w.los.zw(0.05, 0.19) + Y * w.los.zw(0.12, 0.24);
            let c = V(0.36, 0.45, 0.32) * w.los.zw(0.75, 1.2);
            blatt(w, c, m + d * 0.03, e, 0.012);
        }
    });
    w.pflanze(nr, |w| {
        for k in 0..13 {
            let d = kreis(k as f32 * 2.4 + 0.7);
            let a = m + d * 0.03 + Y * 0.1;
            let e = m + d * w.los.zw(0.07, 0.2) + Y * w.los.zw(0.3, 0.42);
            blatt(w, V(0.3, 0.42, 0.22), a, e, 0.006);
            let o = e + (e - a).eins() * 0.09;
            let c = V(0.44, 0.27, 0.86) * w.los.zw(0.8, 1.2);
            for q in [X, Z] {
                let (l, r, h) = (q * 0.016, q * -0.016, (o - e) * 0.4);
                w.flaeche(0.985, Pflanze, c, &[e, e + h + l, o, e + h + r]);
                w.flaeche(0.985, Pflanze, c, &[e, e + h + r, o, e + h + l]);
            }
        }
    });
}
/// Sown every spring, so all of it goes in winter.
fn ringelblume(w: &mut Werk, m: V, nr: usize) {
    w.pflanze(nr, |w| {
        for k in 0..18 {
            let d = kreis(k as f32 * 2.4);
            let e = m + d * w.los.zw(0.1, 0.19) + Y * w.los.zw(0.05, 0.19);
            let c = V(0.24, 0.47, 0.11) * w.los.zw(0.7, 1.15);
            blatt(w, c, m + d * 0.02 + Y * 0.01, e, 0.03);
        }
        for k in 0..6 {
            let d = kreis(k as f32 * 2.4 + m.0 * 3.);
            let o = m + d * w.los.zw(0.04, 0.13) + Y * w.los.zw(0.2, 0.28);
            blatt(w, V(0.24, 0.47, 0.11), m, o, 0.007);
            let c = if (k + nr) % 3 == 0 { V(1.6, 1.02, 0.1) } else { V(1.6, 0.55, 0.05) };
            // A dish of petals with a dark eye.
            let p = |i: usize| {
                let r = if i % 2 == 0 { 0.05 } else { 0.034 };
                o + kreis(TAU * i as f32 / 14.) * r + Y * 0.012
            };
            for i in 0..14 {
                w.flaeche(0.985, Pflanze, c, &[o, p(i), p(i + 1)]);
                w.flaeche(0.985, Pflanze, c * 0.6, &[o, p(i + 1), p(i)]);
            }
            w.kranz(0.986, Pflanze, V(0.42, 0.18, 0.04), o, &[(0.016, 0.), (0.012, 0.014), (0., 0.017)], 6);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Four corners on the ground.
    fn kasten(m: V, blick: f32, [b, t]: [f32; 2]) -> [V; 4] {
        let (x, z) = (V(blick.cos(), 0., -blick.sin()) * (b * 0.5), kreis(blick) * (t * 0.5));
        [m - x - z, m + x - z, m + x + z, m - x + z]
    }
    fn getrennt(a: &[V; 4], b: &[V; 4]) -> bool {
        [a, b].iter().flat_map(|k| [k[1] - k[0], k[3] - k[0]]).any(|n| {
            let spanne = |k: &[V; 4]| k.iter().map(|p| p.punkt(n)).fold((f32::MAX, f32::MIN), |(u, o), x| (u.min(x), o.max(x)));
            let ((u, o), (v, p)) = (spanne(a), spanne(b));
            o <= v || p <= u
        })
    }
    /// Whatever is added to the tables: at no stage does it stand in something else, on a way, or in the wall.
    #[test]
    fn hof_ist_aufgeraeumt() {
        for stufe in 0..5 {
            let mut alle: Vec<(String, [V; 4])> = vec![];
            for (i, d) in DINGE.iter().enumerate().filter(|(_, d)| (d.stufen[0]..=d.stufen[1]).contains(&stufe)) {
                let (m, blick) = d.ort.lage();
                alle.push((format!("Ding {i}"), kasten(m, blick, d.mass)));
            }
            alle.extend(LAGER.iter().map(|&(n, [x, z], b)| (format!("{n} {x} {z}"), kasten(V(x, 0., z), 0., [if b > 0. { b } else { 1.05 }, if b > 0. { 0.96 } else { 0.9 }]))));
            alle.extend(burg::grundrisse(stufe).into_iter().map(|(n, m, blick, mass)| (n.into(), kasten(m, blick, mass))));
            let (x, z) = haupttuer(stufe);
            alle.push(("Weg vom Tor".into(), kasten(V(0., 0., 9.2), 0., [2. * (0.62 + 0.1 * stufe as f32), 4.4])));
            alle.push(("Stufen".into(), kasten(V(x, 0., z - 0.2), 0., [1.4, 1.2])));
            if stufe >= 2 {
                alle.push(("Weg zur Kapelle".into(), kasten(V((0.9 + abzweig(stufe)) * 0.5, 0., ABZWEIG), 0., [abzweig(stufe) - 0.9, 1.])));
            }
            for (i, (a, k)) in alle.iter().enumerate() {
                for (b, l) in &alle[..i] {
                    let bau = |n: &str| ["Palas", "Kapelle", "Halle", "Fried", "Stufen", "Treppe", "Weg vom Tor", "Weg zur Kapelle"].contains(&n);
                    assert!(getrennt(k, l) || bau(a) && bau(b), "{a} steht in {b}, Stufe {stufe}");
                }
                assert!(a == "Turm" || k.iter().all(|p| p.lang() < 12.1), "{a} steht in der Mauer, Stufe {stufe}");
            }
        }
    }
}
