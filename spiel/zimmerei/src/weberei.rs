//! The upright loom before the house of the craftsmen, the yarn for it and what comes off it.
use super::*;
use std::f32::consts::TAU;

/// Turned so far that the cloth shows from the street, past the shoulder of whoever weaves. As in regeln::stube.
const BLICK: f32 = -50. * std::f32::consts::PI / 180.;
const ORT: V = V(0.55, 0., 6.02);
/// Half the width of the cloth.
const HALB: f32 = 0.5;
const KRAPP: V = V(0.56, 0.085, 0.05);
const WAID: V = V(0.1, 0.22, 0.42);
const WAU: V = V(1.05, 0.6, 0.12);
const WALNUSS: V = V(0.2, 0.1, 0.05);
const MOOS: V = V(0.2, 0.3, 0.09);
const NATUR: V = V(1.9, 1.6, 1.12);

/// Everything around the loom except the cloth on it, which grows with the work and is drawn there (gewerk.rs).
pub fn weberei(w: &mut Werk, z: f32) {
    let n = kreis(BLICK);
    w.lokal(ORT, V(n.2, 0., -n.0), stuhl);
    garne(w, V(-0.28, 2.02, z + 0.03));
    korb(w, V(1., 0., z + 0.34), 0.19);
    // A finished one airs on the pole beside the door.
    let p = V(3.17, 2.3, z + 0.17);
    for r in [-1., 1.] {
        w.brett(0.962, EICHE, p + V(r * 0.6, -0.05, -0.2), p + V(r * 0.6, -0.05, 0.05), 0.05);
    }
    w.rund(0.963, Balken, HOLZ, p - X * 0.72, p + X * 0.72, 0.026);
    w.lokal(p + V(0., 0.03, 0.032), X, |w| tuch(w, 0.98, 0.49, 1.32, 3, true));
    w.lokal(p + V(0., 0.03, -0.032), X, |w| tuch(w, 0.98, 0.485, 0.7, 3, false));
    w.tafel(0.98, Tuch, KRAPP, p + Y * 0.031, X * 0.49, -Z * 0.036);
}
/// The warp hangs from the beam, weighed down with rings of clay. +z looks at the weaver.
fn stuhl(w: &mut Werk) {
    let b = HALB + 0.13;
    for r in [-1., 1.] {
        w.balken(0.945, Balken, EICHE, V(r * b, 0., -0.05), V(r * b, 2.02, -0.05), 0.095, 0.095);
        w.balken(0.946, Balken, EICHE * 0.9, V(r * b, 1.45, -0.09), V(r * b, 0., -0.44), 0.065, 0.065);
        // Forks for the beam above and for the heddle rod.
        w.balken(0.948, Balken, EICHE * 1.1, V(r * b, 1.8, -0.02), V(r * b, 1.89, 0.09), 0.06, 0.05);
        w.balken(0.948, Balken, EICHE * 1.1, V(r * b, 0.9, -0.02), V(r * b, 0.94, 0.1), 0.045, 0.045);
    }
    w.balken(0.947, Balken, EICHE * 0.8, V(-b, 0.16, -0.05), V(b, 0.16, -0.05), 0.06, 0.08);
    w.balken(0.947, Balken, EICHE * 0.8, V(-b, 1.96, -0.05), V(b, 1.96, -0.05), 0.07, 0.06);
    w.rund(0.95, Balken, HOLZ * 0.9, V(-b - 0.12, 1.86, 0.), V(b + 0.12, 1.86, 0.), 0.045);
    w.rund(0.951, Balken, HOLZ, V(-b - 0.05, 0.97, 0.06), V(b + 0.05, 0.97, 0.06), 0.018);
    let faeden = if w.nah { 34 } else { 8 };
    for i in 0..faeden {
        let x = ((i as f32 + 0.5) / faeden as f32 * 2. - 1.) * HALB;
        let z = if i % 2 == 0 { 0.012 } else { -0.035 };
        // Thin enough for one face to each side.
        let (o, u, d) = (V(x, 1.84, 0.), V(x, 0.36, z), if w.nah { 0.0045 } else { 0.016 });
        for r in [-1., 1.] {
            w.flaeche(0.957, Tuch, NATUR, &[u - X * (d * r), u + X * (d * r), o + X * (d * r), o - X * (d * r)]);
        }
        if w.nah && i % 2 == 0 {
            // Drawn forward by its loop on the rod.
            w.tafel(0.957, Tuch, NATUR * 0.8, V(x, 0.985, 0.036), X * 0.003, V(0., 0.012, 0.026));
        }
    }
    let ringe = if w.nah { 12 } else { 5 };
    for i in 0..ringe {
        let x = ((i as f32 + 0.5) / ringe as f32 * 2. - 1.) * HALB;
        let ton = V(0.42, 0.18, 0.1) * w.los.zw(0.75, 1.2);
        let y = 0.25 + w.los.zw(0., 0.03);
        w.kranz(0.958, Erde, ton, V(x, y, -0.01), &[(0.016, 0.), (0.04, 0.025), (0.042, 0.07), (0.018, 0.1), (0., 0.1)], if w.nah { 8 } else { 4 });
    }
}
/// Dyed hanks on a rail under the eaves.
fn garne(w: &mut Werk, p: V) {
    for r in [-1., 1.] {
        w.brett(0.96, EICHE, p + V(r * 0.5, 0., -0.06), p + V(r * 0.5, 0., 0.1), 0.045);
    }
    w.rund(0.961, Balken, HOLZ, p + V(-0.58, 0., 0.09), p + V(0.58, 0., 0.09), 0.018);
    for (i, c) in [KRAPP, WAU, NATUR, WAID, MOOS, KRAPP * 0.6].into_iter().enumerate() {
        let l = w.los.zw(0.46, 0.6);
        let o = p + V(-0.42 + 0.168 * i as f32, 0.025, 0.09);
        if !w.nah {
            w.kranz(0.97, Tuch, c, o, &[(0.012, -l), (0.05, 0.07 - l), (0.045, -0.02), (0., 0.)], 4);
            continue;
        }
        // A loop laid over the rail and twisted once: four strands, each with its own tone.
        for (k, ton) in [0.82, 1.12, 0.94, 1.22].into_iter().enumerate() {
            let punkt = |t: f32| {
                let a = k as f32 * TAU / 4. + 2.6 * t;
                let weit = 0.03 * (1. - (2. * t - 1.).powi(4)) + 0.008;
                o + V(a.sin() * weit, -l * t + 0.015, a.cos() * weit * 0.8 + 0.012)
            };
            for j in 0..4 {
                let (a, b) = (punkt(j as f32 / 4.), punkt((j + 1) as f32 / 4.));
                let ecke = |i: usize| kreis(TAU * i as f32 / 4.) * 0.019;
                for i in 0..4 {
                    let (n, m) = (ecke(i), ecke(i + 1));
                    w.gebogen(0.97, Tuch, c * ton, &[b + n, b + m, a + m, a + n], &[n.eins(), m.eins(), m.eins(), n.eins()], 0.);
                }
            }
        }
        w.kranz(0.971, Tuch, NATUR, o - Y * (l * 0.16), &[(0.05, 0.), (0.054, 0.012), (0.05, 0.026)], 8);
        w.kranz(0.97, Tuch, c * 0.7, o - Y * (l + 0.02), &[(0.02, 0.), (0.03, 0.025), (0.022, 0.05)], 6);
    }
}
/// A basket of wound yarn.
fn korb(w: &mut Werk, k: V, r: f32) {
    w.kranz(0.959, Stroh, STROH * 0.7, k, &[(r * 0.75, 0.), (r, 0.12), (r * 1.06, 0.25), (r * 0.98, 0.27), (r * 0.9, 0.21), (0., 0.19)], if w.nah { 14 } else { 6 });
    for j in 0..if w.nah { 9 } else { 0 } {
        let c = [KRAPP, WAID, NATUR, WAU, MOOS][j % 5];
        let u = kreis(j as f32 * 2.4) * (r * 0.23 * (j as f32).sqrt());
        w.kranz(0.96, Tuch, c, k + u + Y * (0.25 - 0.012 * j as f32), &[(0.02, -0.052), (0.05, -0.028), (0.058, 0.), (0.05, 0.028), (0.02, 0.052), (0., 0.056)], 8);
    }
}
/// Woven bands from the middle of the upper edge downwards, half as wide as `b`, seen from +z and with `hinten` from the back too.
/// No two bands are alike, some carry a row of teeth.
fn bahnen(w: &mut Werk, f: f32, b: f32, lang: f32, saat: usize, seiten: &[f32]) {
    let farben = [KRAPP, NATUR, WAID, WAU, NATUR * 0.86, MOOS, KRAPP * 0.62, WALNUSS, NATUR];
    let n = (lang / 0.062).round() as usize;
    let h = lang / n as f32;
    let rand = |j: usize| b - 0.006 * ((j * 7 + saat) % 3) as f32;
    for j in 0..n {
        let (oben, unten) = (-(j as f32) * h, -(j as f32 + 1.) * h);
        let c = farben[(j * 4 + saat) % farben.len()];
        for &s in seiten {
            let d = if j % 2 == 0 { 0.007 } else { 0.009 } * s;
            let (x, y) = (rand(j), rand(j + 1));
            let mut p = [V(-y, unten, d), V(y, unten, d), V(x, oben, d), V(-x, oben, d)];
            if s < 0. {
                p.reverse();
            }
            w.flaeche(f, Tuch, c, &p);
            if !w.nah || (j + saat) % 3 != 1 {
                continue;
            }
            let zahl = (b * 2. / 0.075).round() as usize;
            let z = farben[(j * 4 + saat + 3) % farben.len()];
            for k in 0..zahl {
                let m = (k as f32 + 0.5) / zahl as f32 * 2. - 1.;
                let (l, r) = (m * b * 0.98 - 0.033, m * b * 0.98 + 0.033);
                let e = d + 0.002 * s;
                let mut p = [V(l, unten + 0.006, e), V(r, unten + 0.006, e), V((l + r) * 0.5, oben - 0.006, e)];
                if s < 0. {
                    p.reverse();
                }
                w.flaeche(f, Tuch, z, &p);
            }
        }
    }
}
/// A rug hanging down, with the knotted ends of the warp.
fn tuch(w: &mut Werk, f: f32, b: f32, lang: f32, saat: usize, vorn: bool) {
    bahnen(w, f, b, lang, saat, if vorn { &[1.] } else { &[-1.] });
    let n = if w.nah { 20 } else { 0 };
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * b * 0.96;
        let s = if vorn { 1. } else { -1. };
        let l = w.los.zw(0.055, 0.075);
        w.flaeche(
            f,
            Tuch,
            NATUR,
            &[V(x - 0.009 * s, -lang - l, 0.004 * s), V(x + 0.009 * s, -lang - l, 0.004 * s), V(x + 0.004 * s, -lang, 0.007 * s), V(x - 0.004 * s, -lang, 0.007 * s)],
        );
    }
}
/// What is woven so far, from the beam down to where the shuttle goes.
pub fn webstueck() -> Bau {
    modell([1., 0.1], Los(3), |w, _| bahnen(w, 1., HALB, 0.6, 0, &[1., -1.]))
}
/// What the beam has wound up.
pub fn webrolle() -> Bau {
    modell([1., 0.2], Los(4), |w, _| rolle(w))
}
fn rolle(w: &mut Werk) {
    let n = 16;
    let r = 0.06;
    let k = |i: usize| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        V(0., s * r, c * r)
    };
    for (j, c) in [KRAPP, NATUR, WAID, WAU].into_iter().enumerate() {
        for i in (0..n).filter(|i| i / 4 == j) {
            let (p, q) = (k(i), k(i + 1));
            let x = X * (HALB - 0.004 * j as f32);
            w.flaeche(1., Tuch, c, &[p + x, q + x, q - x, p - x]);
        }
    }
    for s in [-1., 1.] {
        let mut p: Vec<_> = (0..n).map(|i| k(i) + X * (s * (HALB - 0.006))).collect();
        if s < 0. {
            p.reverse();
        }
        w.flaeche(1., Tuch, NATUR * 0.6, &p);
    }
}
