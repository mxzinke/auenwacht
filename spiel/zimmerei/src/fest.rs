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

pub const TANNE: V = V(0.1, 0.27, 0.075);

/// A twig of fir: needles to both sides of a stem, shorter towards the tip.
pub fn zweig(w: &mut Werk, f: f32, p: V, u: V, oben: V, l: f32, c: V) {
    let quer = u.kreuz(oben).eins();
    let hoch = quer.kreuz(u);
    for j in 0..9 {
        let t = (j as f32 + 0.6) / 9.;
        let s = [1., -1.][j % 2];
        let a = p + u * (l * t * 0.82);
        let r = 0.085 * (1. - 0.5 * t);
        let b = a + (u * 0.75 + quer * (s * if j == 8 { 0.05 } else { 0.8 }) + hoch * 0.18).eins() * r;
        let d = (b - a).kreuz(hoch).eins() * 0.0085;
        let ton = c * (0.75 + 0.6 * t);
        w.flaeche(f, Tuch, ton, &[a - d, a + d, b]);
        w.flaeche(f, Tuch, ton * 0.8, &[a + d, a - d, b]);
    }
}
/// A silk ribbon that hangs from `p`. The shader for houses lets it blow: how far down is in its UV.
pub fn band(w: &mut Werk, nr: usize, p: V, aussen: V, l: f32, c: V) {
    let quer = Y.kreuz(aussen);
    let n = 14;
    let dreh = w.los.zw(-0.6, 0.6);
    let schnitt = |j: usize| {
        let t = j as f32 / n as f32;
        // It turns about itself on the way down and ends in a slant cut.
        let q = dreh + 1.9 * t * [1., -1.][nr % 2] + 0.5 * (t * 7. + nr as f32).sin();
        let breite = quer * q.cos() + aussen * q.sin();
        let m = p - Y * (t * l) + aussen * (0.06 * (t * PI).sin()) + quer * (0.035 * (t * 6. + nr as f32).sin());
        let (a, b) = (m - breite * 0.043, m + breite * 0.043 - Y * if j == n { 0.07 } else { 0. });
        (a, b, breite.kreuz(Y).eins(), t * l)
    };
    let falten = 4000. + 10. * nr as f32;
    for j in 0..n {
        let ((a, b, u, s), (d, e, v, t)) = (schnitt(j), schnitt(j + 1));
        let ton = c * (1.06 - 0.12 * (j % 2) as f32);
        w.gebogen(0.787, Tuch, ton, &[a, b, e, d], &[-u, -u, -v, -v], 0.);
        w.bild(Tuch, &[[falten, s], [falten + 0.09, s], [falten + 0.09, t], [falten, t]]);
        w.gebogen(0.787, Tuch, ton, &[b, a, d, e], &[u, u, v, v], 0.);
        w.bild(Tuch, &[[falten + 0.09, s], [falten, s], [falten, t], [falten + 0.09, t]]);
    }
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
    let o = Y * 5.261;
    let r = 1.408;
    for i in 0..4 {
        w.brett(0.53, HOLZ, spitze - Y * 0.36, o + kreis(TAU * i as f32 / 4.) * r, 0.039);
    }
    let n = if w.nah { 28 } else { 10 };
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| o + kreis(TAU * i as f32 / n as f32) * r);
        if w.nah {
            w.rund(0.617, Tuch, TANNE * 0.5, a, b, 0.092);
        } else {
            w.brett(0.617, TANNE, a, b, 0.24);
        }
    }
    if w.nah {
        for i in 0..104 {
            let t = TAU * i as f32 / 104.;
            let (aussen, lang) = (kreis(t), kreis(t + TAU / 4.));
            for k in 0..5 {
                let q = TAU * (k as f32 + 0.5 * (i % 2) as f32) / 5. + w.los.zw(-0.3, 0.3);
                let weg = aussen * q.cos() + Y * q.sin();
                let c = TANNE * w.los.zw(0.6, 1.5);
                let l = w.los.zw(0.2, 0.3);
                let hin = (lang + weg * w.los.zw(0.45, 0.85)).eins();
                zweig(w, 0.617 + 0.09 * t / TAU, o + aussen * r + weg * 0.068, hin, weg, l, c);
            }
        }
        for i in 0..36 {
            let t = TAU * (i as f32 + w.los.zw(-0.25, 0.25)) / 36.;
            let q = [-0.35, 0.9, -0.9, 0.2, 1.7][i % 5] + w.los.zw(-0.2, 0.2);
            let weg = kreis(t) * q.cos() + Y * q.sin();
            let p = o + kreis(t) * r + weg * 0.14;
            let c = [LEINEN, V(1.05, 0.1, 0.06), V(1.15, 0.72, 0.07), V(0.24, 0.4, 1.05)][(i * 3 + i / 4) % 4];
            let g = w.los.zw(0.062, 0.092);
            // Two rows of petals, the inner ones smaller and steeper.
            w.laub(p, p + weg * 0.035, c, g);
            w.laub(p + weg * 0.01, p + weg * 0.06, c * 1.12, g * 0.62);
        }
        for i in 0..14 {
            let t = TAU * (i as f32 + 0.5) / 14.;
            let l = w.los.zw(1.05, 1.95);
            band(w, i, o + kreis(t) * (r + 0.02) - Y * 0.05, kreis(t), l, [LEINEN, OXID, STROH, BLAU][i % 4]);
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
            w.lose(p.1, |w| w.flaeche(1., Tuch, [LEINEN, BLAU, STROH][(i + 6) as usize % 3], &[p - X * (s * 0.163), p - Y * 0.465, p + X * (s * 0.163)]));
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
            // A handle bent from one piece, one hand wide.
            let griff = [V(0.09, 0.2, 0.), V(0.142, 0.185, 0.), V(0.155, 0.12, 0.), V(0.138, 0.055, 0.), V(0.09, 0.04, 0.)];
            griff.windows(2).for_each(|g| w.brett(0.947, HOLZ * 0.75, p + g[0], p + g[1], 0.024));
            w.kranz(0.968, Tuch, LEINEN, p, &[(0.079, 0.181), (0., 0.213)], 8);
        }
    }
}
