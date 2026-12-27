//! The washing line behind a home, and what hangs on it. haus.gdshader lets it blow (`Werk::haengt`).
use super::*;
use std::f32::consts::PI;

/// How far the line sags between its posts.
fn leine(x: f32) -> V {
    V(x, 2.069 + 0.051 * x * x, 0.)
}
/// Half the way between the posts.
const WEIT: f32 = 2.248;

/// One piece of cloth in a garment: from where to where it goes across at its upper and at its lower edge, and how far these
/// two lie below the line.
type Bahn = ([f32; 2], [f32; 2], [f32; 2]);
/// A garment as it hangs: its width on the line, and its pieces from the middle outwards. A new one is one line here.
struct Stueck(f32, &'static [Bahn]);
const LAKEN: Stueck = Stueck(0.92, &[([-0.45, 0.45], [-0.44, 0.44], [0., 1.18])]);
const TUCH: Stueck = Stueck(0.46, &[([-0.22, 0.22], [-0.21, 0.21], [0., 0.44])]);
const HANDTUCH: Stueck = Stueck(0.34, &[([-0.16, 0.16], [-0.155, 0.155], [0., 0.68])]);
/// By the shoulders, so the sleeves hang down beside it.
const HEMD: Stueck = Stueck(0.74, &[([-0.2, 0.2], [-0.25, 0.25], [0., 0.86]), ([-0.33, -0.19], [-0.37, -0.25], [0.02, 0.6]), ([0.19, 0.33], [0.25, 0.37], [0.02, 0.6])]);
/// By the waistband.
const HOSE: Stueck = Stueck(0.5, &[([-0.2, 0.2], [-0.23, 0.23], [0., 0.26]), ([-0.23, -0.01], [-0.22, -0.07], [0.22, 0.92]), ([0.01, 0.23], [0.07, 0.22], [0.22, 0.92])]);
const ROCK: Stueck = Stueck(0.78, &[([-0.17, 0.17], [-0.39, 0.39], [0., 0.98])]);
const SCHUERZE: Stueck = Stueck(0.56, &[([-0.27, 0.27], [-0.25, 0.25], [0., 0.62])]);
/// Each by its top, the foot to one side.
const STRUMPF: Stueck = Stueck(0.24, &[([-0.06, 0.06], [-0.05, 0.05], [0., 0.42]), ([-0.05, 0.05], [-0.04, 0.15], [0.4, 0.51])]);

const ROT: V = V(0.95, 0.2, 0.1);
const OCKER: V = V(1.3, 0.82, 0.28);
const NATUR: V = V(1.75, 1.42, 1.);
const MOOS: V = V(0.42, 0.52, 0.2);
/// What a household has to wash. A home takes one of them by its seed.
const LEINEN_VOLL: [&[(&Stueck, V)]; 3] = [
    &[(&HEMD, LEINEN), (&STRUMPF, ROT), (&STRUMPF, ROT), (&LAKEN, LEINEN), (&HOSE, NATUR), (&TUCH, BLAU), (&HEMD, OCKER)],
    &[(&ROCK, BLAU), (&HEMD, LEINEN), (&TUCH, LEINEN), (&HANDTUCH, NATUR), (&TUCH, ROT), (&HOSE, MOOS), (&SCHUERZE, LEINEN), (&STRUMPF, OCKER), (&STRUMPF, OCKER)],
    &[(&LAKEN, LEINEN), (&ROCK, ROT), (&SCHUERZE, NATUR), (&HEMD, LEINEN), (&STRUMPF, BLAU), (&STRUMPF, BLAU), (&HEMD, MOOS)],
];

/// The posts with their pegs, and the line itself.
pub fn pfosten(w: &mut Werk) {
    for r in [-1., 1.] {
        let p = X * (WEIT * r);
        w.pfahl(0.246, p, 2.406, 0.1);
        if w.nah {
            // Tied twice around a peg.
            w.brett(0.3, HOLZ, leine(WEIT * r) - Z * 0.13, leine(WEIT * r) + Z * 0.13, 0.035);
            for y in [0., 0.03] {
                w.block(0.34, Balken, STROH, p + Y * (2.326 + y), V(0.118, 0.022, 0.118));
            }
            // Against the pull of the line.
            w.balken(0.26, Balken, EICHE, p - X * (0.42 * r), p + Y * 0.62 - X * (0.02 * r), 0.06, 0.06);
        }
    }
    let n = if w.nah { 24 } else { 4 };
    for j in 0..n {
        let x = 2. * WEIT * j as f32 / n as f32 - WEIT;
        w.brett(0.35, HOLZ * 1.2, leine(x), leine(x + 2. * WEIT / n as f32), 0.018);
    }
}
fn klammer(w: &mut Werk, x: f32) {
    w.block(0.944, Balken, HOLZ * 1.15, leine(x) - Y * 0.01, V(0.026, 0.115, 0.04));
}
/// The line with nothing on it but the pegs.
pub fn leer(w: &mut Werk) {
    pfosten(w);
    if w.nah {
        for j in 0..7 {
            klammer(w, -1.6 + j as f32 * 0.17 + (j % 3) as f32 * 0.05);
        }
    }
}
pub fn voll(w: &mut Werk, haushalt: usize) {
    w.fuer_sich(5, |w| behaengt(w, haushalt));
}
fn behaengt(w: &mut Werk, haushalt: usize) {
    pfosten(w);
    let alles = LEINEN_VOLL[haushalt % LEINEN_VOLL.len()];
    let luecke = (2. * WEIT - 0.3 - alles.iter().map(|(s, _)| s.0).sum::<f32>()) / (alles.len() - 1) as f32;
    let mut x = 0.15 - WEIT;
    for (nr, (Stueck(breit, bahnen), farbe)) in alles.iter().enumerate() {
        let mitte = x + breit * 0.5;
        x += breit + luecke;
        let c = *farbe * w.los.zw(0.9, 1.06);
        for bahn in *bahnen {
            stoff(w, nr, mitte, bahn, c, 0.5 + 0.06 * nr as f32);
        }
        if w.nah {
            let ([links, rechts], ..) = bahnen[0];
            for r in [links + 0.035, rechts - 0.035] {
                klammer(w, mitte + r);
            }
        }
    }
}
/// A piece in folds that run down from the pegs and open towards the hem.
fn stoff(w: &mut Werk, nr: usize, mitte: f32, &(oben, unten, tief): &Bahn, c: V, f: f32) {
    let breit = (unten[1] - unten[0]).max(oben[1] - oben[0]);
    let (n, m) = if w.nah { ((breit * 17.).ceil().max(3.) as usize, if tief[1] - tief[0] > 0.3 { 3 } else { 1 }) } else { (1, 1) };
    let punkt = |i: usize, j: usize| {
        let (a, t) = (i as f32 / n as f32, j as f32 / m as f32);
        let x = (oben[0] + (oben[1] - oben[0]) * a) * (1. - t) + (unten[0] + (unten[1] - unten[0]) * a) * t;
        let h = tief[0] + (tief[1] - tief[0]) * t;
        // Slack between the pegs, and a wavy hem.
        let falte = if n > 1 { (0.008 + 0.03 * h) * ((x * 31. + nr as f32).sin() + 0.5 * (x * 53. + nr as f32 * 2.).sin()) } else { 0. };
        let haengt = if n > 1 && tief[0] < 0.1 { 0.045 * (a * PI).sin() * (1. - t) + 0.012 * t * (x * 23.).sin() } else { 0. };
        (leine(mitte + x) - Y * (h + haengt) + Z * falte, [0.5 + x, h + haengt])
    };
    for i in 0..n {
        for j in 0..m {
            let (a, b, d, e) = (punkt(i, j), punkt(i, j + 1), punkt(i + 1, j), punkt(i + 1, j + 1));
            // The lit side of a fold, and the hem, which is double and so a little darker.
            let ton = c * if j + 1 == m && w.nah && m > 1 { 0.95 } else { 1. };
            for q in [[a, b, e], [a, e, d], [a, e, b], [a, d, e]] {
                w.haengt(nr, q.map(|q| q.1), |w| w.flaeche(f, Tuch, ton, &q.map(|q| q.0)));
            }
        }
    }
}
