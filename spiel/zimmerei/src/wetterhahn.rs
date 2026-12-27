//! The weathercock, cut from sheet brass and hammered: comb, sickle feathers, and a cross for the winds.
use super::*;
use turm::GOLD;

type P = (f32, f32);
/// He looks towards +X and stands on zero. haus.gdshader turns him into the wind, see `Werk::windfahne`.
const LEIB: [P; 17] = [
    (0.31, 0.64),
    (0.35, 0.52),
    (0.34, 0.37),
    (0.26, 0.23),
    (0.11, 0.14),
    (-0.07, 0.15),
    (-0.2, 0.23),
    (-0.3, 0.36),
    (-0.29, 0.47),
    (-0.12, 0.42),
    (0.02, 0.44),
    (0.12, 0.54),
    (0.165, 0.67),
    (0.19, 0.78),
    (0.26, 0.825),
    (0.335, 0.79),
    (0.35, 0.72),
];
const SCHNABEL: [P; 3] = [(0.335, 0.79), (0.345, 0.715), (0.47, 0.735)];
const KAMM: [P; 8] = [(0.18, 0.77), (0.155, 0.89), (0.215, 0.865), (0.245, 0.95), (0.282, 0.88), (0.33, 0.925), (0.34, 0.79), (0.26, 0.815)];
const LAPPEN: [P; 4] = [(0.345, 0.72), (0.325, 0.65), (0.362, 0.595), (0.395, 0.66)];
const FLUEGEL: [P; 7] = [(0.2, 0.41), (0.14, 0.29), (0., 0.23), (-0.16, 0.25), (-0.27, 0.33), (-0.1, 0.37), (0.07, 0.44)];
/// Tips of the tail feathers, from the highest to the lowest.
const FEDERN: [P; 6] = [(-0.3, 0.99), (-0.5, 0.94), (-0.65, 0.8), (-0.7, 0.61), (-0.62, 0.43), (-0.48, 0.32)];

/// Cuts an outline into triangles, whichever way round it runs.
fn dreiecke(form: &[P]) -> Vec<[usize; 3]> {
    let quer = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let flaeche: f32 = (0..form.len()).map(|i| quer((0., 0.), form[i], form[(i + 1) % form.len()])).sum();
    let mut rest: Vec<usize> = (0..form.len()).collect();
    if flaeche < 0. {
        rest.reverse();
    }
    let mut aus = vec![];
    while rest.len() > 2 {
        let n = rest.len();
        let ohr = (0..n).find(|&i| {
            let [a, b, c] = [rest[(i + n - 1) % n], rest[i], rest[(i + 1) % n]];
            let t = [form[a], form[b], form[c]];
            quer(t[0], t[1], t[2]) > 0. && rest.iter().filter(|k| ![a, b, c].contains(k)).all(|&k| (0..3).any(|j| quer(t[j], t[(j + 1) % 3], form[k]) <= 0.))
        });
        let i = ohr.unwrap_or(0);
        aus.push([rest[(i + n - 1) % n], rest[i], rest[(i + 1) % n]]);
        rest.remove(i);
    }
    aus
}
/// A piece of sheet with two faces and, close by, an edge that catches the light.
fn stueck(w: &mut Werk, s: Stoff, c: V, gross: f32, dick: f32, form: &[P]) {
    let q = |i: usize, z: f32| V(form[i].0 * gross, form[i].1 * gross, z * dick * 0.5 * gross);
    for [i, j, k] in dreiecke(form) {
        w.flaeche(0.96, s, c, &[q(i, 1.), q(j, 1.), q(k, 1.)]);
        w.flaeche(0.96, s, c, &[q(k, -1.), q(j, -1.), q(i, -1.)]);
    }
    if w.nah {
        for i in 0..form.len() {
            let j = (i + 1) % form.len();
            w.flaeche(0.96, s, c * 1.12, &[q(i, 1.), q(i, -1.), q(j, -1.), q(j, 1.)]);
            w.flaeche(0.96, s, c * 1.12, &[q(j, 1.), q(j, -1.), q(i, -1.), q(i, 1.)]);
        }
    }
}
/// On top of the rod that ends at `p`.
pub fn wetterhahn(w: &mut Werk, p: V, gross: f32) {
    // The four winds stay where they are.
    if w.nah {
        for d in [X, Z] {
            w.brett(0.953, METALL, p - Y * (0.13 * gross) - d * (0.3 * gross), p - Y * (0.13 * gross) + d * (0.3 * gross), 0.026 * gross);
            for s in [-1., 1.] {
                w.block(0.954, Eisen, GOLD, p - Y * (0.13 * gross) + d * (0.31 * gross * s), V(0.06, 0.06, 0.06) * gross);
            }
        }
    }
    w.windfahne(p, |w| {
        for x in [-0.05, 0.08] {
            w.balken(0.955, Eisen, GOLD * 0.8, V(x * 0.4, 0., 0.) * gross, V(x, 0.18, 0.) * gross, 0.03 * gross, 0.03 * gross);
        }
        for (i, tip) in FEDERN.iter().enumerate().filter(|(i, _)| w.nah || i % 2 == 0).collect::<Vec<_>>() {
            // Each feather rises first and then falls over in a sickle.
            let a = (-0.22, 0.4 - i as f32 * 0.014);
            let hoch = (a.0 + (tip.0 - a.0) * 0.35, tip.1 + 0.12 - i as f32 * 0.012);
            let n = if w.nah { 7 } else { 3 };
            let bei = |t: f32| {
                let u = 1. - t;
                (u * u * a.0 + 2. * u * t * hoch.0 + t * t * tip.0, u * u * a.1 + 2. * u * t * hoch.1 + t * t * tip.1)
            };
            let rand = |s: f32| {
                (0..=n).map(move |k| {
                    let t = k as f32 / n as f32;
                    let (m, v) = (bei(t), bei(t + 0.01));
                    let l = (v.0 - m.0).hypot(v.1 - m.1).max(1e-5);
                    let b = s * (0.02 + 0.035 * (t * std::f32::consts::PI * 0.8 + 0.25).sin()) * (1. - t.powi(6));
                    (m.0 - (v.1 - m.1) / l * b, m.1 + (v.0 - m.0) / l * b)
                })
            };
            let form: Vec<P> = rand(1.).chain(rand(-1.).rev().skip(1)).collect();
            stueck(w, Eisen, GOLD * if i % 2 == 0 { 0.82 } else { 0.98 }, gross, 0.03 + 0.012 * (i % 2) as f32, &form);
        }
        stueck(w, Eisen, GOLD, gross, 0.07, &LEIB);
        stueck(w, Eisen, GOLD * 0.78, gross, 0.055, &SCHNABEL);
        let rot = V(0.62, 0.11, 0.07);
        stueck(w, Eisen, rot, gross, 0.05, &KAMM);
        stueck(w, Eisen, rot, gross, 0.06, &LAPPEN);
        if w.nah {
            stueck(w, Eisen, GOLD * 0.8, gross, 0.12, &FLUEGEL);
            for s in [-1., 1.] {
                w.block(0.957, Eisen, GOLD * 0.12, V(0.285, 0.755, s * 0.036) * gross, V(0.03, 0.03, 0.01) * gross);
            }
        }
    });
}

#[test]
fn der_hahn_ist_dicht() {
    let quer = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for form in [&LEIB[..], &KAMM, &FLUEGEL, &LAPPEN, &SCHNABEL] {
        let ganz: f32 = (0..form.len()).map(|i| quer((0., 0.), form[i], form[(i + 1) % form.len()])).sum::<f32>().abs();
        let summe: f32 = dreiecke(form).iter().map(|t| quer(form[t[0]], form[t[1]], form[t[2]])).sum();
        assert!((ganz - summe).abs() < 1e-4, "{ganz} {summe}");
    }
}
