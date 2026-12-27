//! Wells: a village one, and the well house in the middle of the market.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, SAND, WERKSTEIN, rundum, steinton};

/// A round shaft of single stones with a rim of slabs. It darkens towards the water far down.
pub fn becken(w: &mut Werk, r: f32, h: f32) {
    let o = X * 0.;
    let n = if w.nah { 24 } else { 8 };
    w.kranz(0.137, Bruchstein, SAND * 0.6, o, &[(r - 0.03, -0.8), (r - 0.03, h), (r - 0.34, h)], n);
    // The ground of the valley closes it at the bottom, so the depth is in the light: every course gets less of it.
    let ringe = [(h + 0.12, 0.42), (h - 0.1, 0.2), (h - 0.28, 0.085), (h - 0.46, 0.03), (0.1, 0.012)];
    for (k, q) in ringe.windows(2).enumerate() {
        let i = r - 0.36 - 0.012 * k as f32;
        w.kranz(0.138, Bruchstein, SAND * q[1].1, o, &[(i, q[0].0), (i - 0.012, q[1].0)], n);
    }
    let i = r - 0.4;
    w.kranz(0.181, Erde, V(0.006, 0.013, 0.018), o, &[(i, 0.1), (0., 0.1)], n);
    if w.nah {
        // A sliver of sky lies on it.
        for (a, s) in [(0.7f32, 0.62), (0.9, 0.36)] {
            let p = |t: f32, q: f32| kreis(a + t) * (i * q) + Y * 0.106;
            for j in -4..4 {
                let (t, u) = (j as f32 * 0.17, (j + 1) as f32 * 0.17);
                let b = |t: f32| 0.075 * (1. - (t / 0.7).powi(2)).max(0.);
                let ecken = [p(t, s - b(t)), p(t, s + b(t)), p(u, s + b(u)), p(u, s - b(u))];
                let ecken: Vec<V> = if j == -4 {
                    vec![ecken[0], ecken[2], ecken[3]]
                } else if j == 3 {
                    ecken[..3].to_vec()
                } else {
                    ecken.to_vec()
                };
                w.flaeche(0.182, Erde, V(0.13, 0.21, 0.27), &ecken);
            }
        }
    }
    if !w.nah {
        w.kranz(0.15, Erde, WERKSTEIN * 0.85, o, &[(r, -0.1), (r, h), (r + 0.07, h), (r + 0.07, h + 0.14), (r - 0.4, h + 0.14), (r - 0.4, h)], n);
        return;
    }
    let zahl = (r * 10.).round();
    for reihe in 0..3 {
        let hoch = h / 3.;
        for i in 0..zahl as i32 {
            let a = TAU * (i as f32 + reihe as f32 * 0.5) / zahl;
            let c = steinton(w);
            let b = TAU * r / zahl * w.los.zw(0.86, 0.95);
            rundum(w, o, a, r - 0.02, |w| turm::quader(w, 0.14 + 0.01 * reihe as f32, c, Y * (hoch * (reihe as f32 + 0.5)), b, hoch - 0.03, 0.05));
        }
    }
    // The rim: trapezoid slabs with a worn edge.
    let zahl = (r * 7.).round() as i32;
    for i in 0..zahl {
        let c = steinton(w) * 1.05;
        let y = h + w.los.zw(0.125, 0.15);
        let (a, b) = (kreis(TAU * (i as f32 + 0.02) / zahl as f32), kreis(TAU * (i as f32 + 0.98) / zahl as f32));
        let (aussen, innen) = (r + 0.1, r - 0.42);
        let oben = |d: V, r: f32| d * r + Y * y;
        let unten = |d: V, r: f32| d * r + Y * (h - 0.01);
        w.flaeche(0.17, Erde, c, &[oben(a, aussen - 0.03), oben(b, aussen - 0.03), oben(b, innen + 0.03), oben(a, innen + 0.03)]);
        let kante = |d: V, r: f32| d * r + Y * (y - 0.035);
        w.flaeche(0.17, Erde, c, &[kante(a, aussen), kante(b, aussen), oben(b, aussen - 0.03), oben(a, aussen - 0.03)]);
        w.flaeche(0.17, Erde, c * 0.9, &[unten(a, aussen), unten(b, aussen), kante(b, aussen), kante(a, aussen)]);
        w.flaeche(0.17, Erde, c * 0.9, &[unten(b, innen), unten(a, innen), oben(a, innen + 0.03), oben(b, innen + 0.03)]);
        w.flaeche(0.17, Erde, c * 0.6, &[unten(a, aussen), oben(a, aussen - 0.03), oben(a, innen + 0.03), unten(a, innen)]);
        w.flaeche(0.17, Erde, c * 0.6, &[unten(b, innen), oben(b, innen + 0.03), oben(b, aussen - 0.03), unten(b, aussen)]);
    }
}

/// A coopered bucket with iron hoops.
pub fn eimer(w: &mut Werk, f: f32, p: V, g: f32) {
    let n = if w.nah { 10 } else { 5 };
    w.kranz(f, Brett, HOLZ, p, &[(0., 0.), (0.13 * g, 0.), (0.16 * g, 0.3 * g), (0.13 * g, 0.3 * g), (0.11 * g, 0.05 * g), (0., 0.05 * g)], n);
    if w.nah {
        for y in [0.06, 0.22] {
            let r = (0.135 + 0.1 * y) * g;
            w.kranz(f + 0.002, Eisen, METALL * 1.6, p, &[(r + 0.004, y * g), (r + 0.012, (y + 0.03) * g)], n);
        }
    }
}

/// Windlass between two posts at x = ±`r`, with rope and crank.
pub fn haspel(w: &mut Werk, r: f32, y: f32) {
    w.rund(0.401, Balken, HOLZ, V(-r - 0.11, y, 0.), V(r + 0.18, y, 0.), 0.1);
    w.rund(0.45, Tuch, STROH, V(-0.24, y, 0.), V(0.24, y, 0.), 0.125);
    if w.nah {
        for j in -4..=4 {
            let p = V(j as f32 * 0.05, y, 0.);
            w.rund(0.452, Tuch, STROH * 1.1, p - X * 0.02, p + X * 0.02, 0.142);
        }
        // The free end with its hook. Whoever draws water lets the bucket down on it; that one belongs to the figure.
        w.brett(0.98, STROH, V(0.1, y - 0.05, 0.13), V(0.1, y - 0.42, 0.13), 0.03);
        w.brett(0.985, METALL, V(0.1, y - 0.4, 0.13), V(0.1, y - 0.5, 0.13), 0.025);
        w.brett(0.985, METALL, V(0.1, y - 0.5, 0.13), V(0.15, y - 0.46, 0.13), 0.022);
    }
    let k = V(r + 0.15, y, 0.);
    w.brett(1., EICHE, k, k - Y * 0.36, 0.07);
    w.brett(1., EICHE, k - Y * 0.36, k - Y * 0.36 + X * 0.24, 0.06);
}

pub fn dorfbrunnen(w: &mut Werk) {
    becken(w, 1.12, 0.84);
    let oben = 2.62;
    for r in [-1., 1.] {
        w.pfahl(0.275, X * (r * 0.98) + Y * 0.9, oben - 0.9, 0.17);
        w.brett(0.4, EICHE, V(r * 0.98, oben - 0.07, -0.72), V(r * 0.98, oben - 0.07, 0.72), 0.15);
        if w.nah {
            for s in [-1., 1.] {
                w.brett(0.405, EICHE, V(r * 0.98, oben - 0.62, 0.), V(r * 0.98, oben - 0.1, s * 0.5), 0.1);
            }
            w.block(0.41, Balken, EICHE, V(0., oben - 0.04, r * 0.58), V(2.2, 0.13, 0.13));
        }
    }
    w.block(0.402, Balken, EICHE, Y * (oben - 0.03), V(2.1, 0.14, 0.15));
    haspel(w, 0.98, 1.95);
    turm::kegel(w, Y * (oben + 0.1), 1.6, 1.55, Ziegel, DACHROT);
    if w.nah {
        eimer(w, 0.97, V(-0.5, 0., 1.32), 1.15);
        // The one of the well stands on the rim.
        eimer(w, 0.99, kreis(3.6) * 0.92 + Y * 0.98, 1.);
    }
}

/// Six posts on a big basin, a bell-shaped roof, and a goose of gold that has seen it all.
pub fn marktbrunnen(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    // One step all round to put a bucket on.
    w.kranz(0.12, Erde, WERKSTEIN * 0.8, o, &[(1.69, -0.3), (1.69, 0.13), (1.64, 0.16), (1., 0.16)], if w.nah { 26 } else { 8 });
    becken(w, 1.36, 0.88);
    let (r, oben) = (1.16, 2.94);
    for i in 0..6 {
        let a = TAU * (i as f32 + 1.5) / 6.;
        let d = kreis(a) * r;
        rundum(w, o, a, r, |w| {
            w.block(0.275, Balken, EICHE, Y * (0.9 + (oben - 0.9) * 0.5), V(0.16, oben - 0.9, 0.16));
            if w.nah {
                w.block(0.28, Erde, WERKSTEIN, Y * 1.07, V(0.27, 0.14, 0.27));
                w.block(0.282, Balken, BLAUHOLZ, Y * 2.02, V(0.2, 0.09, 0.2));
            }
        });
        let e = kreis(a + PI / 3.) * r;
        w.brett(0.4, BLAUHOLZ, d + Y * (oben - 0.08), e + Y * (oben - 0.08), 0.17);
        if w.nah {
            // Curved braces make an arch in every bay.
            for (von, bis) in [(d, e), (e, d)] {
                let p = |t: f32| von + (bis - von) * (0.5 * t) + Y * (oben - 0.95 + 0.82 * (t * PI * 0.5).sin());
                for k in 0..3 {
                    w.brett(0.41, EICHE, p(k as f32 / 3.), p((k + 1) as f32 / 3.), 0.09);
                }
            }
        }
    }
    haspel(w, r, 2.02);
    turm::kegel(w, Y * (oben + 0.1), 1.92, 2., Ziegel, DACHROT);
    let p = Y * (oben + 2.1 + 0.72);
    w.brett(0.953, METALL, p - Y * 0.15, p + Y * 0.12, 0.035);
    wetterhahn::wetterhahn(w, p + Y * 0.12, X, 0.86);
    if w.nah {
        eimer(w, 0.97, kreis(2.5) * 1.55 + Y * 0.16, 1.1);
        eimer(w, 0.972, kreis(2.75) * 1.53 + Y * 0.16, 1.);
        eimer(w, 0.99, kreis(3.6) * 1.14 + Y * 1.02, 1.);
    }
    dorf::lampe(w, bau, V(1.16, 2.252, 0.52));
}
