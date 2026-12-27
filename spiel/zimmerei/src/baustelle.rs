use super::*;

/// The floors of a scaffold, over the ground. Where one climbs it: regeln::bauen::geruest.
const LAGE: f32 = 2.053;
pub(crate) const LAGEN: [f32; 4] = [2.088, 2.088 + LAGE, 2.088 + 2. * LAGE, 2.088 + 3. * LAGE];
/// Rough poles, tied with straw. Behind it is the wall, in front the ladder and the hoist.
/// `tor`: nothing stands or braces across the middle, where people and carts go through. `turm`: narrow and twice as high.
pub fn geruest(w: &mut Werk, bau: &mut Bau, tor: bool, turm: bool) {
    let (lagen, feld, je) = if turm { (4, 1.35, 1i32) } else { (2, 1.436, 2) };
    let (halb, tief) = (feld * je as f32, 0.497);
    let sprosse = if turm { -0.72 } else { -1.986 };
    let oben = 0.043 + LAGE * lagen as f32 + 1.2;
    // Floor by floor, so that it grows with the wall.
    let folge = |k: usize, f: f32| (k as f32 + f) / lagen as f32;
    for i in -je..=je {
        if !w.nah && i % 2 != 0 && !turm || tor && i == 0 {
            continue;
        }
        // Of a gate the poles stand clear of the wheels.
        let x = i as f32 * if tor && i.abs() == 1 { 1.62 } else { feld };
        for r in [-1., 1.] {
            let (krumm, ton) = (V(w.los.zw(-0.05, 0.05), 0., w.los.zw(-0.03, 0.03)), GRAUHOLZ * w.los.zw(0.85, 1.25));
            let p = V(x, 0., tief * r);
            for k in 0..lagen {
                // One pole on the other, side by side where they are tied.
                let neben = X * (0.1 * (k % 2) as f32 * if i > 0 { -1. } else { 1. });
                let (von, bis) = (k as f32 * LAGE - if k == 0 { 0.32 } else { 0.35 }, if k + 1 == lagen { oben + w.los.zw(-0.2, 0.12) } else { (k + 1) as f32 * LAGE + 0.3 });
                let f = folge(k, 0.05 + 0.04 * (i + je) as f32);
                w.rund(f, Balken, ton, p + neben + krumm * (von / oben) + Y * von, p + neben + krumm * (bis / oben) + Y * bis, 0.062);
                if w.nah {
                    let knoten = p + neben * 0.5 + krumm * 0.6;
                    for j in -1..=1 {
                        let m = knoten + Y * (LAGEN[k] - 0.19 + j as f32 * 0.045);
                        w.rund(folge(k, 0.36), Tuch, STROH * 0.8, m, m + Y * 0.034, if k > 0 { 0.115 } else { 0.082 });
                    }
                }
            }
            if w.nah {
                w.block(0.04, Brett, HOLZ, p + Y * 0.03, V(0.3, 0.07, 0.3));
            }
        }
        if w.nah {
            for k in 0..lagen {
                let y = LAGEN[k] - 0.16;
                w.rund(folge(k, 0.34), Balken, GRAUHOLZ, V(x + 0.09, y, -0.7), V(x + 0.09, y, 0.72), 0.055);
            }
        }
    }
    let bohlen = if turm { 3 } else { 5 };
    for k in 0..lagen {
        let y = LAGEN[k];
        let n = if w.nah { bohlen } else { 1 };
        for i in 0..n {
            let c = HOLZ * w.los.zw(0.62, 1.);
            let z = 0.86 * ((i as f32 + 0.5) / n as f32 - 0.5);
            let (schief, lang) = if w.nah { (w.los.zw(-0.1, 0.1), w.los.zw(-0.16, 0.1)) } else { (0., 0.) };
            w.block(folge(k, 0.42 + 0.03 * i as f32), Brett, c, V(schief, y - 0.03 - 0.004 * (i % 2) as f32, z), V(2. * halb + 0.42 + lang, 0.055, 0.86 / n as f32 - 0.012));
        }
        // A rail, with a gap for whoever steps off the ladder.
        for (von, bis) in [(-halb - 0.12, sprosse - 0.4), (sprosse + 0.4, halb + 0.16)] {
            if bis - von > 0.3 {
                w.rund(folge(k, 0.66), Balken, GRAUHOLZ * 1.15, V(von, y + 0.92, tief + 0.09), V(bis, y + 0.88, tief + 0.09), 0.036);
            }
        }
        for r in [-1., 1.] {
            let innen = if tor { r * 1.62 } else { 0. };
            w.rund(folge(k, 0.6), Balken, GRAUHOLZ * 0.8, V(r * halb, y - LAGE + 0.1, tief + 0.1), V(innen, y - 0.16, tief + 0.1), 0.042);
        }
        if w.nah {
            // What a mason has at hand: a tub of mortar, and bricks.
            let (x, z) = (if turm { 0.95 } else { 1.15 + 0.7 * k as f32 }, 0.16);
            w.kranz(folge(k, 0.74), Brett, HOLZ * 0.8, V(x, y, z), &[(0.15, 0.), (0.19, 0.2), (0.165, 0.2), (0.15, 0.14)], 9);
            w.kranz(folge(k, 0.75), Putz, KALK, V(x, y, z), &[(0.16, 0.14), (0., 0.17)], 9);
            if !turm {
                for j in 0..5 {
                    let (m, c) = (V(x - 0.62 + 0.13 * (j % 3) as f32, y + 0.035 + 0.07 * (j / 3) as f32, z + w.los.zw(-0.03, 0.03)), w.los.zw(0.8, 1.1));
                    w.block(folge(k, 0.76), Bruchstein, V(1.25, 0.55, 0.36) * c, m, V(0.11, 0.065, 0.23));
                }
            }
        }
        bau.platz("geruest", V(0., y, 0.), 0.);
    }
    // The ladder reaches a metre over the last boards, to hold on to.
    let am = |x: f32, y: f32| V(x, y, 1.3 - 0.15 * y);
    let hoch = LAGEN[lagen - 1] + 1.;
    for k in 0..lagen {
        let (von, bis) = (if k == 0 { 0. } else { LAGEN[k - 1] + 0.9 }, if k + 1 == lagen { hoch } else { LAGEN[k] + 1. });
        for r in [-1., 1.] {
            w.brett(folge(k, 0.7), HOLZ, am(sprosse + r * 0.262, von), am(sprosse + r * 0.262, bis), 0.076);
        }
        for i in 1..(hoch / 0.3) as usize {
            let y = i as f32 * 0.3;
            if (von..bis - 0.05).contains(&y) && (w.nah || i % 2 == 0) {
                w.rund(folge(k, 0.72), Balken, EICHE * 1.4, am(sprosse - 0.29, y), am(sprosse + 0.29, y), 0.026);
            }
        }
    }
    // A pole over the edge, a wheel, and on the rope the bucket: it swings in the wind.
    let arm = V(halb - 0.14, oben - 0.28, 0.);
    let rad = arm + V(0., -0.13, 1.02);
    let f = folge(lagen - 1, 0.85);
    w.rund(f, Balken, GRAUHOLZ, arm - Z * 0.62, arm + Z * 1.2, 0.055);
    w.rund(f + 0.005, Balken, HOLZ * 0.8, rad - X * 0.035, rad + X * 0.035, 0.12);
    let seil = rad + Z * 0.12;
    let tief = seil.1 - if turm { LAGEN[1] } else { 1.15 };
    w.haengend(3, seil, if turm { 0.35 } else { 0.5 }, |w| {
        w.balken(f + 0.01, Tuch, STROH, seil, seil - Y * tief, 0.03, 0.03);
        let m = seil - Y * (tief + 0.36);
        if w.nah {
            for r in [-1., 1.] {
                w.balken(f + 0.012, Tuch, STROH * 0.7, m + V(r * 0.15, 0.24, 0.), m + Y * 0.37, 0.018, 0.018);
            }
        }
        w.kranz(f + 0.012, Tuch, HOLZ * 0.6, m, &[(0., 0.), (0.12, 0.), (0.16, 0.26), (0.14, 0.26), (0.12, 0.17), (0., 0.19)], if w.nah { 9 } else { 5 });
    });
}
pub fn kran(w: &mut Werk, bau: &mut Bau) {
    let m = X * 1.361;
    let kopf = V(-2.123, 6.677, 0.);
    w.pfahl(0.166, m - Y * 0.581, 7.472, 0.342);
    for d in [X, Z] {
        w.brett(0.076, EICHE, m + Y * 0.101 - d * 1.068, m + Y * 0.101 + d * 1.068, 0.203);
        for r in [-1., 1.] {
            w.brett(0.224, EICHE, m + d * (r * 0.946) + Y * 0.164, m + Y * 1.638, 0.158);
        }
    }
    w.brett(0.283, HOLZ, kopf - X * 0.208, V(2.336, 6.677, 0.), 0.271);
    w.brett(0.338, EICHE, m + Y * 3.62, V(-1.336, 6.597, 0.), 0.197);
    let rolle = m + Y * 2.037;
    w.rund(0.53, Balken, HOLZ, rolle - Z * 0.546, rolle + Z * 0.812, 0.214);
    w.rund(0.536, Balken, EICHE, kopf - Z * 0.213, kopf + Z * 0.419, 0.257);
    if w.nah {
        gewerbe::rad(w, rolle + Z * 0.767, 0.785);
        for i in 0..9 {
            let p = rolle + Z * (0.179 + 0.048 * i as f32);
            w.rund(0.642, Tuch, STROH, p, p + Z * 0.041, 0.237);
        }
        for r in [-1., 1.] {
            let p = kopf + Z * (r * 0.182);
            w.rund(0.634, Balken, METALL, p, p + Z * 0.057, 0.29);
        }
    }
    w.brett(0.736, STROH, rolle + Z * 0.296, kopf + Z * 0.296 + Y * 0.17, 0.052);
    let p = kopf - X * 0.233 + Z * 0.296;
    w.brett(0.749, STROH, p, p - Y * 5.387, 0.048);
    w.block(0.918, Balken, METALL, p - Y * 5.422, V(0.185, 0.269, 0.133));
    if w.nah {
        let mut a = p - Y * 5.497;
        for d in [V(0., -0.196, 0.), V(0.102, -0.091, 0.), V(0.124, 0.042, 0.), V(0.033, 0.129, 0.)] {
            w.brett(0.961, METALL, a, a + d, 0.049);
            a = a + d;
        }
    }
    bau.platz("haken", p - Y * 5.77, 0.);
}
pub fn bretter(w: &mut Werk) {
    for r in [-1., 1.] {
        w.block(0.152, Balken, EICHE, X * (r * 1.069) + Y * 0.075, V(0.154, 0.151, 1.348));
    }
    if !w.nah {
        for j in 0..3 {
            w.block(0.32 + j as f32 * 0.244, Brett, HOLZ, Y * (0.285 + j as f32 * 0.268), V(3.21, 0.259, 1.255));
        }
        return;
    }
    for j in 0..9 {
        for i in -2..=2 {
            let p = V(w.los.zw(-0.057, 0.062), 0.194 + j as f32 * 0.087, i as f32 * 0.255);
            let c = HOLZ * w.los.zw(0.79, 1.46);
            let l = w.los.zw(3.058, 3.279);
            w.block(0.236 + j as f32 * 0.078, Brett, c, p, V(l, 0.086, 0.246));
            for r in [-1., 1.] {
                w.tafel(0.236 + j as f32 * 0.078, Brett, c * 1.137, p + X * (l * 0.501 * r), Y * 0.041, Z * (r * 0.121));
            }
        }
    }
}
pub fn kalk(w: &mut Werk, bau: &mut Bau) {
    w.block(0.071, Erde, BODEN, -Y * 0.238, V(2.337, 0.504, 1.642));
    for r in [-1., 1.] {
        w.block(0.26, Brett, HOLZ, Z * (r * 0.742) + Y * 0.181, V(2.237, 0.357, 0.095));
        w.block(0.26, Brett, EICHE, X * (r * 1.069) + Y * 0.181, V(0.101, 0.357, 1.394));
        if w.nah {
            for j in [-1., 1.] {
                w.pfahl(0.172, V(r * 0.896, -0.162, j * 0.828), 0.591, 0.09);
            }
        }
    }
    w.tafel(0.511, Putz, KALK, Y * 0.264, X * 1.04, -Z * 0.711);
    if w.nah {
        for _ in 0..13 {
            let p = V(w.los.zw(-0.78, 0.137), 0.248, w.los.zw(-0.39, 0.399));
            let a = w.los.zw(0.126, 0.328);
            w.kranz(0.625, Putz, KALK * 1.112, p, &[(a, 0.), (a * 0.637, a * 0.542), (0., a * 0.678)], 8);
        }
    }
    let p = V(0.546, 0.263, 0.052);
    w.block(0.821, Brett, HOLZ, p, V(0.123, 0.17, 0.568));
    w.brett(0.874, EICHE, p, p + V(0.543, 1.213, 0.445), 0.067);
    bau.platz("kalk", V(-0.427, 0.42, 0.), 0.);
}

/// Sand for the bed of a road, with the shovel in it.
pub fn sand(w: &mut Werk) {
    let (n, m) = if w.nah { (18, 7) } else { (9, 3) };
    let ort = |k: usize, i: usize| {
        let (a, t) = (k as f32 * std::f32::consts::TAU / n as f32, i as f32 / m as f32);
        let r = (1. - t) * (0.74 + 0.07 * (3. * a).sin() + 0.04 * (5. * a + 1.).cos());
        let v = kreis(a);
        V(v.0 * r * 1.12, 0.52 * (t * (2. - t)).powf(0.86) * (1. + 0.05 * (4. * a + 6. * t).sin()) - 0.03, v.2 * r)
    };
    let weich = |k: usize, i: usize| {
        let t = i as f32 / m as f32;
        (kreis(k as f32 * std::f32::consts::TAU / n as f32) * (1.25 * (1. - t)) + Y).eins()
    };
    for i in 0..m {
        for k in 0..n {
            let l = (k + 1) % n;
            let c = V(1.5, 1.08, 0.62) * (1. - 0.1 * (k as f32 * 2.3 + i as f32).sin().abs());
            if i + 1 == m {
                w.gebogen(0.5, Erde, c, &[ort(k, i), ort(l, i), ort(k, m)], &[weich(k, i), weich(l, i), Y], 0.);
            } else {
                w.gebogen(0.5, Erde, c, &[ort(k, i), ort(l, i), ort(l, i + 1), ort(k, i + 1)], &[weich(k, i), weich(l, i), weich(l, i + 1), weich(k, i + 1)], 0.);
            }
        }
    }
    let fuss = V(0.22, 0.28, 0.12);
    w.rund(0.9, Balken, HOLZ, fuss, fuss + V(0.24, 1.02, 0.18), 0.019);
    if w.nah {
        w.brett(0.92, HOLZ, fuss + V(0.16, 1.02, 0.22), fuss + V(0.32, 1.03, 0.14), 0.036);
    }
}
/// Flagstones as the cart tipped them: two piles and a few beside them.
pub fn steine(w: &mut Werk) {
    let lagen = [(V(-0.27, 0., 0.04), 5), (V(0.3, 0., -0.1), 3), (V(0.2, 0., 0.36), 1)];
    for (p, n) in lagen {
        for i in 0..n {
            let (x, z) = (w.los.zw(0.17, 0.25), w.los.zw(0.14, 0.2));
            let h = 0.045;
            let schief = w.los.zw(-0.4, 0.4);
            let m = p + V(w.los.zw(-0.04, 0.04), h + i as f32 * 0.092, w.los.zw(-0.04, 0.04));
            let c = STEIN * w.los.zw(1., 1.36);
            let achse = V(schief.cos(), 0., schief.sin());
            w.kasten(0.2 + 0.7 * i as f32 / 5., Bruchstein, c, m, achse * x, Y * h, achse.kreuz(Y) * z);
        }
    }
}
