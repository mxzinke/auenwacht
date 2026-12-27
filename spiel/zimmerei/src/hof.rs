use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn hof(w: &mut Werk, bau: &mut Bau, art: Art) {
    if art == Fischer {
        return steg(w, bau);
    }
    let [b, t] = bau.mass;
    let gross = art == Lager;
    let h = if gross { 3.75 } else { 2.8 };
    let k = w.los.zw(0.86, 0.95);
    let a = b / 2. - 0.16;
    let e = t / 2. - 0.16;
    let farbe = GRAUHOLZ * w.los.zw(0.78, 1.08);
    if gross {
        w.block(0.077, Bruchstein, STEIN, -Y * 0.31, V(b, 0.98, t));
    }
    let boden = if gross { 0.18 } else { 0.04 };
    let n = if gross { 4 } else { 2 };
    for r in [-1., 1.] {
        let oben = V(r * a, h - 0.09, 0.);
        w.brett(0.373, EICHE, oben - Z * (e + 0.11), oben + Z * (e + 0.11), 0.21);
        for j in 0..=n {
            let ort = V(r * a, boden, e * (2. * j as f32 / n as f32 - 1.));
            if w.nah {
                w.block(0.128, Bruchstein, STEIN, ort + Y * 0.09, V(0.32, 0.18, 0.32));
            }
            w.brett(0.25 + 0.014 * j as f32, EICHE, ort + Y * (if w.nah { 0.18 } else { 0. }), ort + Y * (h - boden - 0.18), 0.21);
            if w.nah {
                let p = ort + Y * (h - boden - 0.19);
                for s in [-1., 1.] {
                    if (s < 0. && j > 0) || (s > 0. && j < n) {
                        w.brett(0.391, EICHE, p - Y * 0.72, p + Z * (0.71 * s), 0.129);
                    }
                }
                w.brett(0.401, EICHE, p - Y * 0.77, p - X * (0.76 * r) + Y * 0.12, 0.145);
            }
        }
    }
    for j in 0..=n {
        if !w.nah && j != 0 && j != n {
            continue;
        }
        let p = V(0., h - 0.086, e * (2. * j as f32 / n as f32 - 1.));
        w.brett(0.383, EICHE, p - X * a, p + X * a, 0.18);
        if j == 0 || j == n {
            w.brett(0.46, EICHE, p, p + Y * (k * b / 2. + 0.08), 0.16);
            if w.nah {
                for r in [-1., 1.] {
                    w.brett(0.47, EICHE, p, p + V(0.51 * a * r, (b * 0.5 - 0.51 * a) * k + 0.15, 0.), 0.12);
                }
            }
        }
    }
    if art == Saege {
        // Long timber comes in from above: the front bay has rafters but no tiles.
        let offen = t * 0.4;
        w.lokal(-Z * (offen * 0.5), X, |w| dach::Dach::neu(b, t - offen, h, k).weit(0.5, 0.3).decke(w, Schindel, farbe));
        for (i, z) in [e - 0.05, e - 0.85].into_iter().enumerate() {
            for r in [-1., 1.] {
                w.brett(0.505 + i as f32 * 0.01, EICHE, V(r * (b / 2. + 0.36), h - 0.36 * k + 0.12, z), V(0., h + b * 0.5 * k + 0.12, z), 0.15);
            }
        }
        w.brett(0.495, EICHE, V(0., h + b * 0.5 * k + 0.02, 0.3), V(0., h + b * 0.5 * k + 0.02, t / 2. + 0.35), 0.17);
    } else {
        for u in [X, -X] {
            w.lokal(u.kreuz(Y) * (e - 0.02) + Y * (h - fachwerk::TRAUFE), u, |w| {
                if gross {
                    fachwerk::bretterwand(w, b / 2. - 0.14, k, 0., &[]);
                    luke(w);
                    if u.0 > 0. {
                        kran(w);
                    }
                } else {
                    fachwerk::brettergiebel(w, b / 2. - 0.14, k, 0., false, &[]);
                }
            });
        }
        dach::Dach::neu(b, t, h, k).weit(0.55, 0.46).decke(w, if gross { Ziegel } else { Schindel }, if gross { ROT } else { farbe });
    }
    match art {
        Lager => {
            lager(w, bau);
            dorf::lampe(w, bau, V(-a, 2.42, e + 0.38));
            // Boards over the front bay, where the hatch leads to.
            let breit = e * 2. / n as f32;
            w.block(0.66, Brett, HOLZ * 0.8, V(0., h + 0.03, e - breit * 0.5), V(2. * a - 0.2, 0.05, breit + 0.1));
        }
        Saege => saege(w, bau),
        _ => holzfaeller(w, bau),
    }
}

/// The foot of the hatch, half its width and its height.
const LUKE: [f32; 3] = [fachwerk::TRAUFE + 0.17, 0.66, 1.34];
/// How far the wheel of the crane hangs out over the street.
const KRAN: f32 = 1.35;
/// A hatch in the gable of the store. z looks out.
fn luke(w: &mut Werk) {
    let [u, halb, hoch] = LUKE;
    let ton = HOLZ * 0.72;
    for r in [-1., 1.] {
        w.block(0.94, Brett, BLAU * (0.9 + 0.05 * r), V(r * halb * 0.5, u + hoch * 0.5, 0.13), V(halb - 0.012, hoch, 0.05));
        w.block(0.95, Balken, ton, V(r * (halb + 0.06), u + hoch * 0.5, 0.15), V(0.13, hoch + 0.24, 0.12));
        w.block(0.951, Balken, ton, V(0., u + (hoch + 0.12) * (0.5 + 0.5 * r) - 0.06, 0.16), V(2. * halb + 0.4, 0.12, 0.14));
        if w.nah {
            for i in 1..3 {
                w.block(0.942, Brett, EICHE * 0.4, V(r * halb * i as f32 / 3., u + hoch * 0.5, 0.156), V(0.012, hoch, 0.004));
            }
            for y in [0.24, hoch - 0.24] {
                w.block(0.955, Eisen, METALL, V(r * halb * 0.56, u + y, 0.164), V(halb * 0.82, 0.06, 0.022));
            }
            w.block(0.956, Eisen, METALL, V(r * 0.09, u + 0.62, 0.17), V(0.05, 0.16, 0.05));
        }
    }
}
/// The beam over the hatch, held from above, and the wheel at its end: what is heavy goes up on the rope.
fn kran(w: &mut Werk) {
    let [u, halb, hoch] = LUKE;
    let balken = Y * (u + hoch + 0.31);
    let rad = balken + V(0., -0.33, KRAN);
    w.block(0.96, Balken, EICHE, balken + Z * (KRAN * 0.5 - 0.1), V(0.19, 0.22, KRAN + 0.7));
    w.balken(0.962, Eisen, METALL, balken + V(0., 1.05, 0.1), balken + V(0., 0.1, KRAN + 0.05), 0.045, 0.045);
    w.rund(0.965, Balken, HOLZ * 0.8, rad - X * 0.045, rad + X * 0.045, 0.17);
    if w.nah {
        for r in [-1., 1.] {
            w.block(0.966, Eisen, METALL, rad + V(r * 0.065, 0.1, 0.), V(0.02, 0.32, 0.07));
        }
        // The end that is hauled on is made fast beside the hatch.
        w.balken(0.97, Tuch, STROH, rad - Z * 0.17, V(halb + 0.06, u + 0.5, 0.24), 0.036, 0.036);
        for y in [-0.05, 0., 0.05] {
            w.block(0.971, Tuch, STROH, V(halb + 0.06, u + 0.5 + y, 0.235), V(0.17, 0.036, 0.07));
        }
    }
    let seil = rad + Z * 0.17;
    w.pendel(seil, |w| {
        w.balken(0.975, Tuch, STROH, seil, seil - Y * 2.05, 0.04, 0.04);
        let mut a = seil - Y * 2.05;
        w.block(0.98, Tuch, METALL * 1.6, a, V(0.09, 0.2, 0.12));
        a = a - Y * 0.08;
        for d in [V(0., -0.13, 0.), V(0., -0.07, 0.07), V(0., 0.02, 0.09), V(0., 0.09, 0.03)].into_iter().take(if w.nah { 4 } else { 1 }) {
            w.balken(0.985, Tuch, METALL * 1.6, a, a + d * 1.1, 0.038, 0.038);
            a = a + d;
        }
    });
}
fn lager(w: &mut Werk, bau: &mut Bau) {
    for r in [-1., 1.] {
        for (j, name) in ["stamm", "brennholz", "bretter", "fisch", "kohl"].iter().enumerate() {
            let ort = V(r * 2.87, 0.18, j as f32 * 1.63 - 3.26);
            for i in 0..3 {
                let p = ort + Y * (0.15 + i as f32 * 0.81);
                w.block(0.942 + i as f32 * 0.014, Brett, HOLZ, p, V(1.63, 0.109, 1.59));
                bau.platz(name, p + Y * 0.055, r * FRAC_PI_2);
                if w.nah {
                    for s in [-1., 1.] {
                        w.block(0.97, Balken, EICHE, p + X * (0.799 * s) - Y * 0.051, V(0.088, 0.143, 1.63));
                    }
                }
            }
            for s in [-1., 1.] {
                for z in [-1., 1.] {
                    let p = ort + X * (s * 0.699) + Z * (0.722 * z);
                    w.brett(0.931, EICHE, p, p + Y * 1.798, 0.098);
                }
            }
        }
    }
    w.block(1., Bruchstein, STEIN, V(0., 0.049, 4.676), V(3.41, 0.098, 0.38));
}

fn holzfaeller(w: &mut Werk, bau: &mut Bau) {
    let p = V(0.3, 0.04, -0.455);
    w.rund(0.951, Balken, EICHE, p, p + Y * 0.57, 0.406);
    w.rund(1., Balken, HOLZ, p + Y * 0.57, p + Y * 0.601, 0.383);
    bau.platz("klotz", p + Y * 0.601, 0.);
    // Sawn lengths within reach of the left hand.
    if w.nah {
        let m = V(-0.13, 0.04, -0.1);
        for (x, y, z, d) in [(-0.11, 0.095, 0., 0.), (0.1, 0.09, 0.02, 0.2), (0., 0.255, 0., -0.1)] {
            let l = V(d * 0.6, 0., 0.15);
            let c = m + V(x, y, z);
            w.rund(0.9, Balken, HOLZ, c - l, c + l, 0.19);
        }
    }
    let m = V(0., 0.04, -1.23);
    for r in [-1., 1.] {
        w.brett(0.931, EICHE, m + V(-1.65, 0.082, r * 0.264), m + V(1.65, 0.082, r * 0.264), 0.164);
        for s in [-1., 1.] {
            let q = m + V(1.58 * s, 0., 0.264 * r);
            w.brett(0.943, EICHE, q, q + Y * 1.76, 0.133);
        }
    }
    bau.platz("stapel", m + Y * 0.164, 0.);
}
/// Two sawhorses with the trunk across them. Its left end lies free: there the saw goes in.
fn saege(w: &mut Werk, bau: &mut Bau) {
    let m = V(0.22, 0.04, -0.48);
    for x in [-0.2, 0.78] {
        let p = m + X * x;
        w.block(0.944, Balken, EICHE, p + Y * 0.67, V(0.13, 0.15, 0.66));
        for (r, s) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            w.brett(0.931, EICHE, p + V(0.13 * r, 0., 0.33 * s), p + V(0.02 * r, 0.64, 0.19 * s), 0.085);
        }
        // Pegs keep it from rolling.
        for s in [-1., 1.] {
            let q = p + V(0., 0.72, 0.152 * s);
            w.rund(1., Balken, HOLZ, q, q + V(0., 0.16, 0.012 * s), 0.022);
        }
    }
    for s in [-1., 1.] {
        let q = m + V(0., 0.2, 0.29 * s);
        w.balken(0.936, Balken, EICHE, q - X * 0.3, q + X * 0.88, 0.09, 0.05);
    }
    bau.platz("bock", m + Y * 0.866, 0.);
    // A rail along the side; at it the frame saw leans, and the slabs lie before it.
    let a = bau.mass[0] / 2. - 0.16;
    let e = bau.mass[1] / 2. - 0.16;
    w.balken(0.41, Balken, EICHE, V(-a, 1.07, 0.), V(-a, 1.07, e), 0.12, 0.1);
    bau.platz("saegenlehne", V(-a + 0.069, 1.085, 0.79), 0.);
    for r in [-1., 1.] {
        let p = V(0.959 * r, 0.114, -1.95);
        w.brett(0.944, EICHE, p - Z * 0.46, p + Z * 0.46, 0.148);
        // What is sawn lies at the side, clear of the trestle and of the way round it.
        let p = V(1.5, 0.09, 1.3 + 0.62 * r);
        w.brett(0.944, EICHE, p - X * 0.2, p + X * 0.2, 0.1);
    }
    bau.platz("stamm", V(0., 0.188, -1.95), 0.);
    bau.platz("bretter", V(1.5, 0.14, 1.3), FRAC_PI_2);
}

fn steg(w: &mut Werk, bau: &mut Bau) {
    let [b, t] = bau.mass;
    let a = b / 2. - 0.192;
    for r in [-1., 1.] {
        for i in 0..4 {
            let p = V(a * r, 0., (t - 0.39) * (i as f32 / 3. - 0.5));
            // The first pair carries the planks where they meet the bank and stays under them.
            let h = [0.24, 1.05, 1.05, 0.7][i as usize];
            w.rund(0.038 + 0.029 * i as f32, Balken, EICHE, p - Y * 0.8, p + Y * h, 0.145);
            if w.nah && i > 0 {
                for j in 0..3 {
                    let q = p + Y * (h - 0.2 + 0.037 * j as f32);
                    w.rund(0.939, Tuch, HOLZ, q, q + Y * 0.028, 0.155);
                }
            }
        }
        let p = V(r * (a - 0.154), 0.091, 0.);
        w.brett(0.187, EICHE, p - Z * t * 0.5, p + Z * t * 0.5, 0.198);
    }
    let n = if w.nah { 32 } else { 1 };
    for j in 0..n {
        let p = V(0., 0.242, t * ((j as f32 + 0.5) / n as f32 - 0.5));
        let c = HOLZ * w.los.zw(0.72, 1.21);
        w.block(0.261 + 0.327 * j as f32 / n as f32, Brett, c, p, V(b, 0.118, t / n as f32 - 0.009));
    }
    let p = V(-a, 0.301, 0.);
    for r in [-1., 1.] {
        w.brett(0.646, EICHE, p + Z * r * 1.405, p + Z * r * 1.405 + Y * 2.06, 0.095);
    }
    let o = p + Y * 1.92;
    w.brett(0.682, EICHE, o - Z * 1.58, o + Z * 1.58, 0.081);
    for r in [-1., 1.] {
        for j in (-5..=11).step_by(if w.nah { 1 } else { 2 }) {
            let y = (j as f32 * 0.25 - 1.35).max(-1.35);
            let h = (j as f32 * 0.25).min(1.35);
            if h <= y {
                continue;
            }
            let knoten = |z: f32| o + Z * z + Y * ((z - j as f32 * 0.25) * 0.925) - X * (r * 0.008);
            let mut a = knoten(y);
            let mut b = knoten(h);
            a.2 *= r;
            b.2 *= r;
            w.brett(0.825, HOLZ, a, b, if w.nah { 0.014 } else { 0.027 });
        }
    }
    if w.nah {
        for j in -5..=5 {
            let q = o + Z * (j as f32 * 0.25);
            w.rund(0.863, Tuch, KALK, q - Y * 0.11, q + Y * 0.04, 0.052);
        }
    }
    let korb = V(0.78, 0.301, 2.32);
    w.rund(0.944, Brett, HOLZ, korb, korb + Y * 0.482, 0.302);
    if w.nah {
        for j in 0..21 {
            let (x, z) = (TAU * j as f32 / 21.).sin_cos();
            let p = korb + V(x, 0., z) * 0.305;
            w.brett(0.949, EICHE, p, p + Y * 0.475, 0.025);
        }
        for j in 0..5 {
            let p = korb + Y * (0.046 + 0.102 * j as f32);
            w.rund(0.965, Brett, HOLZ * 1.16, p, p + Y * 0.029, 0.328);
        }
    }
    w.rund(1., Erde, BODEN * 0.22, korb + Y * 0.482, korb + Y * 0.49, 0.269);
    bau.platz("korb", korb + Y * 0.49, 0.);
    bau.platz("angeln", V(-0.55, 0.301, 3.151), 0.);
    // A forked branch beside each angler holds the rod while the hands are busy.
    for x in [-0.9, 0.4] {
        let g = V(x, 0.301 + 0.5, 3.52);
        w.rund(0.93, Balken, EICHE, V(x, 0.29, 3.52), g - Y * 0.05, 0.042);
        for r in [-1., 1.] {
            w.rund(0.95, Balken, EICHE, g - Y * 0.07, g + V(0.058 * r, 0.075, 0.), 0.028);
        }
        bau.platz("rute", g, 0.);
    }
}
