//! Thatch: thick bundles in clear courses, a rolled eave and a scalloped cap.
use super::*;
use dach::{Feld, QUER, zeitpunkt};
pub const REET: V = V(0.84, 0.48, 0.18);
/// The bundles lie on a thick bed of their own.
const BETT: f32 = 0.15;

pub fn seite(w: &mut Werk, feld: &Feld, c: V) {
    let p = |l: f32, q: f32, hub: f32| (feld.ort)(l, q, hub + BETT);
    Feld { laenge: feld.laenge, halb: feld.halb, ort: &p }.legen(w, Stroh, c, true);
    let l = feld.laenge;
    let profil = [(0.03, 0.09, 0.95), (0.115, 0.04, 0.85), (0.14, -0.06, 0.66), (0.06, -0.17, 0.45), (-0.08, -0.2, 0.3)];
    let f = zeitpunkt(0, 1);
    let quer: &[f32] = if w.nah { &QUER } else { &[-1., 1.] };
    let profil = if w.nah { &profil[..] } else { &profil[1..4] };
    for q in quer.windows(2) {
        for u in profil.windows(2) {
            let ((a, b, hell), (d, e, _)) = (u[0], u[1]);
            w.flaeche(f, Stroh, c * hell, &[p(l + a, q[0], b), p(l + d, q[0], e), p(l + d, q[1], e), p(l + a, q[1], b)]);
        }
    }
    // The cut face of the uppermost course is visible during construction.
    for q in quer.windows(2) {
        w.flaeche(zeitpunkt(0, feld.reihen(0.62)), Stroh, c * 0.6, &[p(0., q[0], 0.), p(0., q[1], 0.), p(0., q[1], -BETT), p(0., q[0], -BETT)]);
    }
}

pub fn first(w: &mut Werk, oben: &dyn Fn(f32) -> V, tiefe: f32, k: f32, c: V) {
    let hoch = (BETT + 0.08) * (1. + k * k).sqrt();
    let ring = |t: f32, weit: f32, hub: f32| {
        let m = oben(t) + Y * (hoch + hub);
        [
            (weit, -k * weit - 0.1),
            (weit - 0.01, -k * weit + 0.06),
            (0.27, 0.12 - 0.27 * k),
            (0.1, 0.16 - 0.06 * k),
            (-0.1, 0.16 - 0.06 * k),
            (-0.27, 0.12 - 0.27 * k),
            (0.01 - weit, -k * weit + 0.06),
            (-weit, -k * weit - 0.1),
        ]
        .map(|(x, y)| m + V(x, y, 0.))
        .to_vec()
    };
    let n = if w.nah { (tiefe * 3.4).round() as i32 } else { 4 };
    for j in 0..n {
        let t = |i: f32| 2. * i / n as f32 - 1.;
        let (a, b) = (t(j as f32), t(j as f32 + 1.));
        let ton = c * if w.nah { w.los.zw(0.74, 0.92) } else { 0.83 };
        let weit = if w.nah { 0.52 + 0.13 * (j % 2) as f32 } else { 0.6 };
        let hub = if w.nah { 0.02 * (j % 2) as f32 } else { 0. };
        let (r, s) = (ring(a, weit, hub), ring(b, weit, hub));
        w.zug_offen(0.918, Stroh, ton, &[r.clone(), s.clone()]);
        for (rand, z) in [(&r, -1.), (&s, 1.)] {
            let aussen = if z < 0. { j == 0 } else { j == n - 1 };
            if !aussen && !(w.nah && j % 2 == 1) {
                continue;
            }
            let m = oben(if z < 0. { a } else { b }) + Y * (hoch - 0.3);
            for q in rand.windows(2) {
                let mut d = [m, q[0], q[1]];
                if z < 0. {
                    d.reverse();
                }
                w.flaeche(0.918, Stroh, ton * 0.6, &d);
            }
        }
        if w.nah && j % 2 == 0 {
            for r in [-1., 1.] {
                let m = oben((a + b) * 0.5) + Y * hoch;
                let d = V(r, -k, 0.).eins();
                w.brett(0.921, EICHE, m + V(-r * 0.2, 0.36, 0.05 * r), m + V(0., 0.16, 0.05 * r) + d * 0.72, 0.062);
            }
        }
    }
    for z in [-1., 1.] {
        let m = oben(z) + Y * (hoch + 0.1);
        w.balken(0.922, Balken, HOLZ, m - V(0., 0.6, z * 0.05), m + V(0., 0.5, z * 0.1), 0.12, 0.12);
    }
}
