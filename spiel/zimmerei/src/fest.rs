use super::*;
use std::f32::consts::{PI, TAU};

pub fn glocke(w: &mut Werk) {
    let messing = V(1.364, 0.754, 0.182);
    for r in [-1., 1.] {
        let p = X * (r * 0.573);
        w.pfahl(0.145, p - Y * 0.19, 3.012, 0.138);
        if w.nah {
            w.block(0.08, Bruchstein, STEIN, p, V(0.275, 0.481, 0.271));
            w.brett(0.371, HOLZ, p + Y * 2.39, p + V(-r * 0.288, 2.822, 0.), 0.103);
            w.block(0.44, Balken, EICHE, p + Y * 2.79, V(0.162, 0.15, 0.654));
        }
    }
    w.block(0.319, Balken, HOLZ, Y * 2.803, V(1.414, 0.151, 0.211));
    w.rund(0.41, Balken, EICHE, V(-0.664, 2.378, 0.), V(0.745, 2.378, 0.), 0.072);
    let p = Y * 1.623;
    if w.nah {
        w.kranz(
            0.59,
            Tuch,
            messing,
            p,
            &[(0.333, 0.07), (0.426, 0.), (0.426, 0.084), (0.354, 0.137), (0.25, 0.386), (0.218, 0.583), (0.139, 0.653), (0.071, 0.674), (0.071, 0.793)],
            16,
        );
        for y in [0.163, 0.537] {
            let r = if y < 0.24 { 0.348 } else { 0.236 };
            w.kranz(0.626, Tuch, messing * 1.48, p, &[(r - 0.032, y - 0.022), (r, y), (r - 0.032, y + 0.026)], 16);
        }
        w.rund(0.771, Balken, METALL, p - Y * 0.112, p + Y * 0.681, 0.042);
        w.rund(0.775, Balken, METALL, p - Y * 0.188, p + Y * 0.023, 0.105);
        w.brett(0.816, HOLZ, V(0.711, 2.378, 0.), V(0.711, 2.303, 0.424), 0.066);
        w.brett(0.924, STROH, V(0.711, 2.303, 0.424), V(0.711, 0.995, 0.424), 0.034);
    } else {
        w.kranz(0.59, Tuch, messing, p, &[(0.43, 0.), (0.197, 0.613), (0.084, 0.738)], 7);
    }
    turm::kegel(w, Y * 2.92, 0.92, 1.1, Ziegel, turm::DACHROT);
}
pub fn fahne(w: &mut Werk, c: V) {
    w.pfahl(0.16, -Y * 0.24, 3.742, 0.116);
    if w.nah {
        w.kranz(0.087, Bruchstein, STEIN, X * 0., &[(0.214, -0.309), (0.213, 0.192), (0.133, 0.303), (0., 0.303)], 9);
        w.kranz(0.854, Balken, STROH, Y * 3.478, &[(0.073, 0.), (0.123, 0.113), (0., 0.274)], 9);
        for y in [2.782, 3.348] {
            w.rund(0.714, Balken, HOLZ, Y * y, Y * (y + 0.053), 0.11);
        }
    }
    burg::wimpel(w, Y * 3.384, 1.475, c);
}

pub fn maibaum(w: &mut Werk) {
    let spitze = Y * 6.92;
    // Three lengths, scarfed one to the other: more than that nobody carries on a shoulder.
    for (f, von, bis) in [(0.1, -0.427, 2.1), (0.3, 2.1, 4.5), (0.5, 4.5, 6.92)] {
        w.rund(f, Balken, HOLZ, Y * von, Y * bis, 0.124);
    }
    if w.nah {
        let punkt = |j| kreis(j as f32 * 0.391) * 0.132 + Y * (j as f32 * 0.058);
        for i in 0..117 {
            let a = punkt(i);
            let b = punkt(i + 1);
            w.tafel((i as f32 * 0.0044).max(0.1) + 0.03, Tuch, if i % 32 < 16 { LEINEN } else { BLAU }, (a + b) * 0.5, (b - a) * 0.5, Y * 0.074);
        }
    }
    let n = if w.nah { 28 } else { 10 };
    let o = Y * 5.261;
    for i in 0..n {
        let r = kreis(TAU * i as f32 / n as f32);
        let q = kreis(TAU * (i + 1) as f32 / n as f32);
        let p = o + r * 1.408;
        if i % (n / 4) == 0 {
            w.brett(0.53, HOLZ, spitze - Y * 0.36, p, 0.039);
        }
        w.brett(0.617, GRUEN, p, o + q * 1.408, 0.213);
        if w.nah {
            w.kranz(0.715, Tuch, GRUEN * (0.62 + 0.63 * (i as f32 * 3.71).sin().abs()), p, &[(0.166, -0.093), (0.221, 0.041), (0., 0.254)], 6);
            let d = Y.kreuz(r);
            let c = [LEINEN, OXID, STROH, BLAU][i % 4];
            w.kranz(0.775, Tuch, c, p + r * 0.189, &[(0.096, -0.047), (0.105, 0.078), (0., 0.14)], 6);
            if i % 2 == 0 {
                let l = w.los.zw(0.76, 1.865);
                let punkt = |j: i32| {
                    let a = j as f32 / 7.;
                    p - Y * (a * l) + r * (0.152 + 0.155 * a) + d * (0.139 * (a * 6. + i as f32).sin())
                };
                for j in 0..7 {
                    let a = punkt(j);
                    let b = punkt(j + 1);
                    for s in [-1., 1.] {
                        w.tafel(0.787, Tuch, c, (a + b) * 0.5, (a - b) * 0.5, d * (s * 0.051));
                    }
                }
            }
        }
    }
    w.kranz(0.941, Balken, STROH, spitze, &[(0.12, -0.131), (0.219, 0.113), (0., 0.298)], 8);
    burg::wimpel(w, spitze - Y * 0.405, 1.469, OXID);
}

pub fn kette(w: &mut Werk) {
    for s in [-1., 1.] {
        let p = X * (s * 3.758);
        let f = if s < 0. { 0.2 } else { 0.55 };
        w.pfahl(f, p - Y * 0.327, 4.59, 0.161);
        if w.nah {
            w.kranz(f - 0.1, Bruchstein, STEIN, p, &[(0.243, -0.305), (0.232, 0.271), (0.119, 0.36), (0., 0.36)], 8);
            for y in [3.915, 4.163] {
                w.rund(f + 0.1, Balken, METALL, p + Y * y, p + Y * (y + 0.048), 0.129);
            }
        }
    }
}
/// The rope with its lanterns, from post to post. Its left end is the origin's height.
pub fn kettenseil(w: &mut Werk, bau: &mut Bau) {
    let punkt = |i: i32| {
        let t = i as f32 / 8.;
        V(t * 3.758, 3.307 + t * t * 0.752, 0.)
    };
    for i in -8..8 {
        if w.nah || i % 2 == 0 {
            w.brett(0.384, EICHE, punkt(i), punkt(i + if w.nah { 1 } else { 2 }), 0.039);
        }
    }
    for i in -3..=3 {
        let p = punkt(i * 2);
        let c = if i % 2 == 0 { OXID } else { BLAU };
        if w.nah {
            w.brett(0.416, EICHE, p, p - Y * 0.126, 0.029);
            w.kranz(0.54, Tuch, c, p, &[(0.186, -0.239), (0.178, -0.194), (0.036, -0.079)], 8);
            w.kranz(0.678, Glas, STROH, p, &[(0.079, -0.531), (0.148, -0.232)], 8);
            for j in 0..4 {
                let r = kreis(PI * 0.5 * j as f32);
                w.brett(0.713, METALL, p - Y * 0.214 + r * 0.154, p - Y * 0.526 + r * 0.087, 0.023);
            }
            w.kranz(0.854, Tuch, c, p, &[(0., -0.603), (0.103, -0.544), (0.104, -0.517)], 8);
        } else {
            w.kranz(0.72, Glas, STROH, p, &[(0.09, -0.546), (0.15, -0.199), (0., 0.)], 4);
        }
        if i % 2 == 0 {
            bau.lichter.push((p - Y * 0.413).ort());
        }
    }
}
pub fn buehne(w: &mut Werk, bau: &mut Bau) {
    for r in [-1., 1.] {
        for j in [-1., 1.] {
            w.pfahl(0.112, V(r * 2.103, -0.183, j * 1.276), if j < 0. { 4.278 } else { 0.882 }, 0.168);
        }
        w.block(0.218, Balken, EICHE, V(0., 0.57, r * 1.271), V(4.58, 0.224, 0.173));
        if w.nah {
            w.block(0.22, Balken, EICHE, V(r * 2.102, 0.562, 0.), V(0.171, 0.23, 2.657));
            w.brett(0.337, EICHE, V(r * 2.103, 2.973, -1.276), V(r * 1.481, 3.933, -1.276), 0.139);
            for j in 0..6 {
                w.block(0.366, Brett, HOLZ, V(r * 2.103, 0.347, (j as f32 - 2.5) * 0.374), V(0.088, 0.558, 0.358));
            }
        }
    }
    if w.nah {
        for j in -5..=5 {
            let p = V(j as f32 * 0.398, 0.347, 1.361);
            w.tafel(0.557, Tuch, if j % 2 == 0 { BLAU } else { OXID }, p, X * 0.199, Y * 0.328);
            w.flaeche(0.582, Tuch, STROH, &[p - X * 0.123 + Z * 0.009, p - Y * 0.226 + Z * 0.009, p + X * 0.123 + Z * 0.009, p + Y * 0.226 + Z * 0.009]);
        }
    }
    let n = if w.nah { 16 } else { 1 };
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.762, 1.241);
        w.block(0.379, Brett, c, V(4.607 * ((i as f32 + 0.5) / n as f32 - 0.5), 0.727, 0.), V(4.607 / n as f32 - 0.005, 0.126, 2.873));
    }
    for i in 0..4 {
        let h = (i + 1) as f32 * 0.194;
        w.block(0.42, Balken, HOLZ, V(0., h * 0.5, 2.256 - 0.237 * i as f32), V(1.545, h, 0.241));
    }
    w.block(0.283, Balken, EICHE, V(0., 3.945, -1.275), V(4.661, 0.188, 0.162));
    for r in [-1., 1.] {
        for i in 0..n {
            let a = 2.113 * i as f32 / n as f32;
            let b = 2.113 * (i + 1) as f32 / n as f32;
            let punkt = |t: f32, y: f32| V(r * t, y, -1.255 + 0.084 * (t * 18.).sin());
            let c = if i % 2 == 0 { OXID } else { OXID * 0.644 };
            for d in [-1., 1.] {
                let (l, h) = if d < 0. { (a, b) } else { (b, a) };
                w.flaeche(0.587, Tuch, c, &[punkt(l, 0.814), punkt(h, 0.814), punkt(h, 3.941), punkt(l, 3.941)]);
            }
        }
        if w.nah {
            dorf::lampe(w, bau, V(r * 2.098, 3.341, -0.973));
        }
    }
    for i in -6..=6 {
        let p = V(i as f32 * 0.335, 3.938, -1.156);
        for s in [-1., 1.] {
            w.flaeche(1., Tuch, [LEINEN, BLAU, STROH][(i + 6) as usize % 3], &[p - X * (s * 0.163), p - Y * 0.465, p + X * (s * 0.163)]);
        }
    }
    bau.platz("gaukler", Y * 0.792, 0.);
}
/// A garland rolled up, as one carries it on the shoulder.
pub fn girlande(w: &mut Werk) {
    let n = if w.nah { 34 } else { 9 };
    for i in 0..n {
        let punkt = |i: i32| {
            let a = TAU * i as f32 / n as f32 * if w.nah { 2. } else { 1. };
            let r = 0.36 + 0.035 * (a * 3.).sin();
            V(0.05 * (a * 0.5).cos(), r * a.cos(), r * a.sin())
        };
        let (a, b) = (punkt(i), punkt(i + 1));
        w.rund(1., Tuch, GRUEN * (0.65 + 0.6 * (i as f32 * 3.71).sin().abs()), a, a + (b - a) * 1.25, if w.nah { 0.06 } else { 0.09 });
        if w.nah && i % 3 == 0 {
            let c = [LEINEN, OXID, STROH, BLAU][i as usize / 3 % 4];
            w.kranz(1., Tuch, c, a + V(0.05, 0., 0.), &[(0.05, -0.03), (0.055, 0.03), (0., 0.06)], 6);
        }
    }
}
/// The chain of lights in its basket.
pub fn kettenkorb(w: &mut Werk) {
    w.kranz(1., Balken, STROH, X * 0., &[(0.15, 0.), (0.23, 0.2), (0.21, 0.2), (0.13, 0.03)], if w.nah { 14 } else { 6 });
    for i in 0..5 {
        let p = kreis(i as f32 * 1.257) * 0.115 + Y * 0.12;
        let c = if i % 2 == 0 { OXID } else { BLAU };
        w.kranz(1., Glas, STROH, p, &[(0.05, 0.), (0.075, 0.13)], if w.nah { 8 } else { 4 });
        w.kranz(1., Tuch, c, p, &[(0.095, 0.12), (0.03, 0.2), (0., 0.2)], if w.nah { 8 } else { 4 });
    }
}
pub fn fasstisch(w: &mut Werk) {
    land::fass(w, X * 0., 0.438, 1.011);
    w.kranz(0.836, Brett, HOLZ, Y * 1.004, &[(0., 0.), (0.763, 0.), (0.763, 0.083), (0., 0.083)], if w.nah { 20 } else { 7 });
    if w.nah {
        for j in 0..3 {
            let p = kreis(j as f32 * 2.094) * 0.412 + Y * 1.087;
            w.kranz(0.933, Brett, STROH, p, &[(0.099, 0.), (0.098, 0.224), (0.079, 0.224), (0.079, 0.176), (0., 0.176)], 8);
            w.brett(0.947, EICHE, p + V(0.128, 0.063, 0.), p + V(0.128, 0.177, 0.), 0.066);
            w.kranz(0.968, Tuch, LEINEN, p, &[(0.079, 0.181), (0., 0.213)], 8);
        }
    }
}
