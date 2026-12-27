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
    // It is heavy: only a storm moves it, the clapper a little more, and the rope whenever there is wind.
    let achse = Y * 2.378;
    if w.nah {
        w.haengend(0, achse, 0.12, |w| {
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
        });
        w.haengend(0, achse, 0.2, |w| {
            w.rund(0.771, Tuch, METALL, p - Y * 0.112, p + Y * 0.681, 0.042);
            w.rund(0.775, Tuch, METALL, p - Y * 0.188, p + Y * 0.023, 0.105);
        });
        w.brett(0.816, HOLZ, V(0.711, 2.378, 0.), V(0.711, 2.303, 0.424), 0.066);
        let seil = V(0.711, 2.303, 0.424);
        w.pendel(1, seil, |w| {
            for k in 0..6 {
                let y = |k: i32| Y * (0.218 * k as f32);
                w.rund(0.924, Tuch, STROH, seil - y(k), seil - y(k + 1), 0.018);
            }
            w.rund(0.925, Tuch, STROH * 0.8, seil - Y * 1.24, seil - Y * 1.33, 0.034);
        });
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
    let n = if w.nah { 14 } else { 4 };
    let dreh = w.los.zw(-0.6, 0.6);
    // From afar a hair would flicker.
    let (halb, windet) = if w.nah { (0.043, 1.) } else { (0.055, 0.35) };
    let schnitt = |j: usize| {
        let t = j as f32 / n as f32;
        // It turns about itself on the way down and ends in a slant cut.
        let q = dreh + windet * (1.9 * t * [1., -1.][nr % 2] + 0.5 * (t * 7. + nr as f32).sin());
        let breite = quer * q.cos() + aussen * q.sin();
        let m = p - Y * (t * l) + aussen * (0.06 * (t * PI).sin()) + quer * (0.035 * (t * 6. + nr as f32).sin());
        let (a, b) = (m - breite * halb, m + breite * halb - Y * if j == n { 0.07 } else { 0. });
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
/// How high its wreath hangs, how wide that is, and where the green top begins.
pub const MAIKRANZ: f32 = 5.4;
pub const MAIRUND: f32 = 1.4;
pub const MAIGRUEN: f32 = 6.7;
/// Silk for the ribbons, one after the other round the wreath.
pub const SEIDE: [V; 4] = [LEINEN, OXID, STROH, BLAU];
/// A tree grows thinner towards its top.
fn mast(y: f32) -> f32 {
    0.14 - 0.0085 * y
}
/// The peeled trunk with its tape, garland and the signs of the crafts. Wreath, ribbons and green top are pieces of their own.
pub fn maibaum(w: &mut Werk) {
    let n = if w.nah { 12 } else { 6 };
    // Three lengths, scarfed one to the other: more than that nobody carries on a shoulder.
    for (f, von, bis) in [(0.1, -0.45, 2.2), (0.3, 2.2, 4.6), (0.5, 4.6, 7.)] {
        let rohr: Vec<_> = (0..=3).map(|j| von + (bis - von) * j as f32 / 3.).map(|y| (mast(y), y)).chain([(0., bis + 0.02)]).collect();
        w.kranz(f, Balken, HOLZ * 0.95, X * 0., &rohr, n);
        if w.nah && von > 0. {
            for y in [von - 0.16, von + 0.1] {
                let r = mast(y);
                w.kranz(f + 0.03, Tuch, STROH * 0.8, Y * y, &[(r, -0.03), (r + 0.016, -0.018), (r + 0.016, 0.018), (r, 0.03)], n);
            }
        }
    }
    // Once round for each metre and a bit.
    let (je, gang) = if w.nah { (16, 1.15) } else { (6, 1.15) };
    let stueck = (6.5 / gang * je as f32) as usize;
    let am = |i: usize, dy: f32, r: f32| {
        let t = i as f32 / je as f32;
        let y = 0.12 + t * gang + dy;
        kreis(t * TAU) * (mast(y) + r) + Y * y
    };
    for i in 0..stueck {
        let c = if i / (je / 2) % 2 == 0 { LEINEN } else { BLAU };
        let u = [i, i + 1].map(|i| kreis(i as f32 / je as f32 * TAU));
        let f = 0.08 + 0.52 * i as f32 / stueck as f32;
        w.gebogen(f, Tuch, c, &[am(i, 0., 0.007), am(i + 1, 0., 0.007), am(i + 1, 0.17, 0.007), am(i, 0.17, 0.007)], &[u[0], u[1], u[1], u[0]], 0.);
    }
    if w.nah {
        // Fir between the turns of the tape, from above the hands up to the wreath.
        for i in je * 2..(4.9 / gang * je as f32) as usize {
            for k in 0..2 {
                let (p, q) = (am(i, 0.62, 0.02), am(i + 1, 0.62, 0.02));
                let aussen = kreis(i as f32 / je as f32 * TAU);
                let weg = (aussen + Y * [0.7, -0.7][k]).eins();
                let hin = ((q - p).eins() * 0.8 + weg * w.los.zw(0.5, 0.8)).eins();
                let (c, l) = (TANNE * w.los.zw(0.7, 1.5), w.los.zw(0.13, 0.19));
                zweig(w, 0.62, p, hin, weg, l, c);
            }
        }
        for (y, a, was) in [(4.02, 0., [0, 1]), (4.55, PI / 2., [2, 3])] {
            w.lokal(Y * y, V(a.cos(), 0., a.sin()), |w| {
                w.brett(0.66, EICHE * 1.4, X * -0.62, X * 0.62, 0.055);
                for (r, nr) in [-1., 1.].into_iter().zip(was) {
                    zunftzeichen(w, 0.68, V(r * 0.42, 0.03, 0.), nr);
                }
            });
        }
        // Wedged with stones, once it stands.
        for k in 0..9 {
            let u = kreis(k as f32 * TAU / 9. + w.los.zw(-0.15, 0.15));
            let (c, g) = (STEIN * w.los.zw(0.75, 1.15), w.los.zw(0.09, 0.13));
            let p = u * w.los.zw(0.25, 0.3);
            w.lokal(p, u, |w| w.kranz(0.95, Bruchstein, c, X * 0., &[(g * 1.05, -0.1), (g, 0.05), (g * 0.6, 0.11), (0., 0.12)], 6));
        }
        for k in 0..3 {
            let u = kreis(k as f32 * TAU / 3. + 0.4);
            w.brett(0.97, HOLZ, u * 0.13 - Y * 0.1, u * 0.24 + Y * 0.24, 0.06);
        }
    }
    burg::wimpel(w, Y * 6.72, 0.9, OXID);
}
/// Cut from a board and painted: fish, hammer, pretzel and sheaf. It stands on its arm.
fn zunftzeichen(w: &mut Werk, f: f32, p: V, nr: usize) {
    match nr {
        0 => {
            let leib: Vec<V> = (0..10).map(|i| i as f32 / 10. * TAU).map(|a| p + V(0.17 * a.cos(), 0.14 + 0.075 * a.sin(), 0.012)).collect();
            let hinten: Vec<V> = leib.iter().rev().map(|&q| q - Z * 0.024).collect();
            for (z, l) in [(0.012, &leib), (-0.012, &hinten)] {
                w.flaeche(f, Tuch, BLAU * 1.3, l);
                let s = [p + V(-0.15, 0.14, z), p + V(-0.27, 0.23, z), p + V(-0.27, 0.05, z)];
                w.flaeche(f, Tuch, BLAU * 1.3, &if z > 0. { s } else { [s[0], s[2], s[1]] });
            }
            w.rund(f, Balken, HOLZ, p - Y * 0.01, p + Y * 0.08, 0.016);
        }
        1 => {
            w.rund(f, Balken, HOLZ, p - Y * 0.01, p + Y * 0.3, 0.022);
            w.block(f, Eisen, METALL * 2.5, p + Y * 0.3, V(0.24, 0.1, 0.07));
        }
        2 => {
            // Two loops and what is crossed below them.
            let q = |t: f32| p + V(0.17 * (2. * t).sin() * (1. - 0.12 * t.cos()), 0.19 - 0.13 * (3. * t).cos() * t.sin().abs() - 0.05 * t.cos(), 0.018 * (3. * t).sin());
            for i in 0..22 {
                w.rund(f, Tuch, V(0.62, 0.23, 0.06), q(i as f32 / 22. * PI * 2.), q((i + 1) as f32 / 22. * PI * 2.), 0.024);
            }
        }
        _ => {
            for i in 0..9 {
                let x = (i as f32 - 4.) / 4.;
                w.brett(f, STROH, p + V(-0.05 * x, 0., 0.01 * (i % 3) as f32), p + V(0.13 * x, 0.36 - 0.05 * x * x, 0.02 * (i % 3) as f32 - 0.02), 0.022);
            }
            w.kranz(f, Tuch, OXID, p + Y * 0.12, &[(0.045, 0.), (0.045, 0.05)], 8);
        }
    }
}
/// The yellow in the middle of a flower.
fn dotter(w: &mut Werk, p: V, weg: V) {
    let a = weg.kreuz(if weg.1.abs() > 0.8 { Z } else { Y }).eins();
    let b = weg.kreuz(a);
    let rund = std::array::from_fn::<_, 6, _>(|k| k as f32 * TAU / 6.).map(|t| p + a * (0.017 * t.cos()) + b * (0.017 * t.sin()));
    w.flaeche(1., Tuch, V(0.95, 0.52, 0.05), &rund);
}
/// The wreath of the maypole around its own middle: it turns with the dance. Parts up to .74 belong to its making,
/// the ribbons fall once the pole stands.
pub fn maikranz(w: &mut Werk) {
    let r = MAIRUND;
    w.kranz(0.56, Balken, EICHE, Y * -0.05, &[(0.1, 0.), (0.17, 0.), (0.17, 0.1), (0.1, 0.1)], if w.nah { 12 } else { 6 });
    let auf = Y * 0.72;
    if w.nah {
        w.kranz(0.58, Balken, EICHE, auf, &[(0.08, -0.03), (0.115, -0.03), (0.115, 0.03), (0.08, 0.03)], 12);
    }
    for i in 0..4 {
        let u = kreis(TAU * i as f32 / 4.);
        w.brett(0.57, HOLZ, u * 0.12, u * r, 0.034);
        w.brett(0.6, STROH, u * (r - 0.02), auf + u * 0.1, 0.018);
        if w.nah {
            for j in 0..7 {
                let t = (j as f32 + 0.6) / 7.5;
                let (a, b) = (u * (r - 0.02), auf + u * 0.1);
                let hin = (b - a).eins();
                for s in [-1., 1.] {
                    let weg = (hin.kreuz(u.kreuz(Y)) * 0.4 + u.kreuz(Y) * s).eins();
                    let (c, l) = (TANNE * w.los.zw(0.7, 1.5), w.los.zw(0.13, 0.2));
                    zweig(w, 0.64, a + (b - a) * t, (weg * 0.7 - hin * 0.7).eins(), weg, l, c);
                }
            }
        }
    }
    let n = if w.nah { 30 } else { 12 };
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| kreis(TAU * i as f32 / n as f32) * r);
        let f = 0.61 + 0.05 * i as f32 / n as f32;
        let c = TANNE * if w.nah { w.los.zw(0.28, 0.5) } else { w.los.zw(0.5, 0.95) };
        if w.nah {
            let dick = w.los.zw(0.045, 0.06);
            w.rund(f, Tuch, c, a, b + (b - a) * 0.15, dick);
        } else {
            w.balken(f, Tuch, c, a, b, 0.24, 0.24);
        }
    }
    if w.nah {
        for i in 0..124 {
            let t = TAU * i as f32 / 124.;
            let (aussen, lang) = (kreis(t), kreis(t + TAU / 4.));
            for k in 0..6 {
                let q = TAU * (k as f32 + 0.5 * (i % 2) as f32) / 6. + w.los.zw(-0.3, 0.3);
                let weg = aussen * q.cos() + Y * q.sin();
                let c = TANNE * w.los.zw(0.8, 2.1);
                let l = w.los.zw(0.22, 0.36);
                let hin = (lang + weg * w.los.zw(0.4, 1.2)).eins();
                zweig(w, 0.62 + 0.05 * t / TAU, aussen * r + weg * 0.045, hin, weg, l, c);
            }
        }
    }
    // Flowers are tied in with the green, not after the ribbons.
    ab_da(w, 0.7, |w| {
        for i in 0..if w.nah { 48 } else { 16 } {
            let t = TAU * (i as f32 + w.los.zw(-0.25, 0.25)) / if w.nah { 48. } else { 16. };
            let q = [-0.35, 0.9, -0.9, 0.2, 1.7][i % 5] + w.los.zw(-0.2, 0.2);
            let weg = kreis(t) * q.cos() + Y * q.sin();
            let p = kreis(t) * r + weg * 0.15;
            let c = BLUEHT[(i * 3 + i / 4) % 4];
            let g = if w.nah { w.los.zw(0.05, 0.08) } else { 0.1 };
            // Two rows of petals, the inner ones smaller and steeper, and the yellow in the middle.
            w.laub(p, p + weg * 0.03, c * 0.86, g);
            w.laub(p + weg * 0.008, p + weg * 0.05, c, g * 0.68);
            if w.nah {
                dotter(w, p + weg * 0.034, weg);
            }
        }
    });
    ab_da(w, 1., |w| {
        for i in 0..16 {
            let t = TAU * (i as f32 + 0.5) / 16.;
            let l = w.los.zw(1.05, 1.95);
            band(w, i, kreis(t) * (r + 0.02) - Y * 0.05, kreis(t), l, SEIDE[i % 4]);
        }
    });
}
/// Everything laid inside belongs to this one step.
fn ab_da(w: &mut Werk, f: f32, bauen: impl FnOnce(&mut Werk)) {
    let ab: Vec<_> = w.netze.iter().map(|n| n.folge.len()).collect();
    bauen(w);
    for (i, n) in w.netze.iter_mut().enumerate() {
        n.folge[ab.get(i).copied().unwrap_or(0)..].fill(f);
    }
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
    let bahnen = if w.nah { 5 } else { 1 };
    let hoehe = |j: usize| 3.941 - 3.127 * j as f32 / bahnen as f32;
    for r in [-1., 1.] {
        w.vorhang(3.941, 0.17, |w| {
            for i in 0..n {
                let [a, b] = [i, i + 1].map(|i| 2.113 * i as f32 / n as f32);
                let punkt = |t: f32, y: f32| V(r * t, y, -1.255 + 0.084 * (t * 18.).sin());
                let c = if i % 2 == 0 { OXID } else { OXID * 0.644 };
                for (l, h) in [(a, b), (b, a)] {
                    for j in 0..bahnen {
                        let (o, u) = (hoehe(j), hoehe(j + 1));
                        w.flaeche(0.587, Tuch, c, &[punkt(l, u), punkt(h, u), punkt(h, o), punkt(l, o)]);
                    }
                }
            }
        });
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
    let punkt = |i: usize, nah: bool| {
        let a = TAU * i as f32 / n as f32 * if nah { 2. } else { 1. };
        let r = 0.36 + 0.035 * (a * 3.).sin();
        V(0.05 * (a * 0.5).cos(), r * a.cos(), r * a.sin())
    };
    for i in 0..n {
        let (a, b) = (punkt(i, w.nah), punkt(i + 1, w.nah));
        if !w.nah {
            w.rund(1., Tuch, TANNE, a, a + (b - a) * 1.25, 0.09);
            continue;
        }
        w.rund(1., Tuch, TANNE * 0.4, a, a + (b - a) * 1.25, 0.032);
        let (hin, aussen) = ((b - a).eins(), V(0., a.1, a.2).eins());
        for k in 0..5 {
            let q = TAU * (k as f32 + 0.5 * (i % 2) as f32) / 5. + w.los.zw(-0.3, 0.3);
            let weg = aussen * q.cos() + X * q.sin();
            let (c, l) = (TANNE * w.los.zw(0.8, 2.), w.los.zw(0.14, 0.2));
            let u = (hin + weg * w.los.zw(0.3, 0.8)).eins();
            zweig(w, 1., a + weg * 0.025, u, weg, l, c);
        }
        if i % 3 == 0 {
            let c = BLUEHT[i / 3 % 4];
            let weg = (X * [1., -1.][i % 2] + aussen * 0.4).eins();
            w.laub(a + weg * 0.07, a + weg * 0.1, c * 0.86, 0.07);
            w.laub(a + weg * 0.078, a + weg * 0.12, c, 0.05);
        }
    }
}
/// What blooms in May.
const BLUEHT: [V; 4] = [LEINEN, V(1.05, 0.1, 0.06), V(1.15, 0.72, 0.07), V(1.9, 0.62, 0.7)];
/// Leaves so young that the sun shines through.
const BIRKE: V = V(0.46, 0.74, 0.13);

/// For the table at the maypole, its foot is the middle of the top: a jug of flowers in a ring of green.
pub fn maistrauss() -> Bau {
    modell([0.6, 0.6], Los(7), |w, _| {
        let n = if w.nah { 14 } else { 6 };
        w.kranz(0.3, Brett, V(0.36, 0.13, 0.06), X * 0., &[(0.055, 0.), (0.088, 0.05), (0.09, 0.1), (0.052, 0.16), (0.066, 0.19), (0.05, 0.19), (0.04, 0.12)], n);
        if !w.nah {
            w.kranz(0.8, Tuch, BLUEHT[3] * 0.6, Y * 0.2, &[(0.05, 0.), (0.17, 0.12), (0.1, 0.2), (0., 0.22)], n);
            return;
        }
        w.kranz(0.32, Brett, LEINEN, Y * 0.075, &[(0.0895, -0.012), (0.0915, 0.), (0.0915, 0.012)], n);
        for i in 0..26 {
            let t = TAU * i as f32 / 26.;
            let (u, l) = (kreis(t), w.los.zw(0.1, 0.15));
            let c = TANNE * w.los.zw(0.8, 1.9);
            let hin = (kreis(t + TAU / 4.) + u * w.los.zw(-0.5, 0.7) + Y * 0.12).eins();
            zweig(w, 0.5, u * 0.17 + Y * 0.012, hin, Y, l, c);
            if i % 4 == 0 {
                w.laub(u * 0.18 + Y * 0.02, u * 0.185 + Y * 0.05, BLUEHT[i / 4 % 4], 0.05);
            }
        }
        w.jungholz(None, 0.1, |w| {
            for i in 0..22 {
                let u = kreis(i as f32 * 2.4);
                let q = ((i as f32 + 0.5) / 22.).sqrt();
                let p = Y * 0.17 + u * 0.03;
                let kopf = u * (0.19 * q) + Y * (0.4 - 0.13 * q * q + w.los.zw(-0.03, 0.03));
                let hin = (kopf - p).eins();
                w.balken(0.8, Tuch, BIRKE * 0.3, p, kopf, 0.006, 0.006);
                if i % 3 == 2 {
                    w.laub(kopf - hin * 0.05, kopf + hin * 0.05, BIRKE, 0.07);
                } else {
                    let (c, g) = (BLUEHT[i % 4], w.los.zw(0.046, 0.066));
                    w.laub(kopf, kopf + hin * 0.03, c * 0.86, g);
                    w.laub(kopf + hin * 0.006, kopf + hin * 0.045, c, g * 0.7);
                }
            }
        });
    })
}
/// For the stage in May, in its frame: green in swags under the beam with a bunch at each post, and a young birch at each
/// front corner.
pub fn maibuehne() -> Bau {
    modell([4.67, 4.76], Los(9), |w, _| {
        let oben = V(0., 3.99, -1.06);
        w.pendel(0, oben, |w| {
            let n = if w.nah { 104 } else { 24 };
            let punkt = |i: usize| {
                let t = i as f32 / n as f32 * 4.;
                let durch = (t.fract() - 0.5) * 2.;
                oben + X * (4.1 * (t / 4. - 0.5)) - Y * (0.4 * (1. - durch * durch))
            };
            for i in 0..n {
                let (a, b, f) = (punkt(i), punkt(i + 1), 0.05 + 0.5 * i as f32 / n as f32);
                if !w.nah {
                    w.balken(f, Tuch, TANNE, a, b, 0.13, 0.13);
                    continue;
                }
                let hin = (b - a).eins();
                w.balken(f, Tuch, TANNE * 0.4, a, b, 0.03, 0.03);
                for k in 0..4 {
                    let q = PI * (k as f32 + w.los.zw(0.2, 0.8)) / 2.;
                    let weg = Z * q.cos() + Y * q.sin();
                    let (c, l) = (TANNE * w.los.zw(0.8, 2.), w.los.zw(0.15, 0.22));
                    let u = (hin + weg * w.los.zw(0.4, 1.)).eins();
                    zweig(w, f, a + weg * 0.02, u, weg, l, c);
                }
                if i % 6 == 3 {
                    let (p, c) = (a + V(0., -0.02, 0.07), BLUEHT[i / 6 % 4]);
                    w.laub(p, p + Z * 0.03, c * 0.86, 0.07);
                    w.laub(p + Z * 0.01, p + Z * 0.05, c, 0.048);
                }
            }
        });
        for r in [-1., 1.] {
            let p = V(r * 2.1, 3.98, -1.08);
            for i in 0..if w.nah { 15 } else { 0 } {
                let u = kreis(i as f32 * 2.4) * 0.7;
                let weg = V(r * 0.3 + u.0, 0.1 + u.2, 0.5).eins();
                let q = p + weg * 0.06;
                if i % 3 == 0 {
                    zweig(w, 0.6, q, weg, Y + Z * 0.3, 0.26, TANNE * 1.5);
                    w.laub(q, q + weg * 0.12, BIRKE, 0.1);
                } else {
                    let c = BLUEHT[i % 4];
                    w.laub(q + weg * 0.05, q + weg * 0.08, c * 0.86, 0.075);
                    w.laub(q + weg * 0.06, q + weg * 0.1, c, 0.052);
                }
            }
            // Bound to the post, from there on it bends in the wind.
            let (fuss, knoten) = (V(r * 2.12, 0., 1.41), 0.8);
            if w.nah {
                for y in [0.35, knoten] {
                    w.lokal(V(r * 2.11, y, 1.33), X, |w| w.kranz(0.65, Tuch, STROH * 0.8, X * 0., &[(0.15, -0.025), (0.165, 0.), (0.15, 0.025)], 10));
                }
            }
            w.jungholz(None, knoten, |w| {
                let mitte = |y: f32| fuss + Y * y + V(0.05 * (y * 1.7).sin(), 0., 0.04 * (y * 2.3).cos());
                let n = if w.nah { 7 } else { 2 };
                for j in 0..n {
                    let [a, b] = [j, j + 1].map(|j| mitte(2.75 * j as f32 / n as f32));
                    w.balken(0.7, Tuch, LEINEN * if j % 2 == 0 { 0.95 } else { 0.8 }, a, b, 0.05 - 0.005 * j as f32, 0.05 - 0.005 * j as f32);
                }
                for i in 0..if w.nah { 150 } else { 9 } {
                    let t = w.los.zw(0.25, 1.);
                    let u = kreis(i as f32 * 2.4);
                    let a = mitte(0.55 + 2.2 * t);
                    let l = 0.52 * (1.08 - t) + 0.06;
                    let b = a + (u + Y * 0.8).eins() * (l * w.los.zw(0.5, 1.));
                    let c = BIRKE * w.los.zw(0.7, 1.25);
                    if w.nah {
                        if i % 6 == 0 {
                            w.balken(0.75, Tuch, HOLZ * 0.4, a - Y * 0.1, b, 0.01, 0.01);
                        }
                        let g = w.los.zw(0.055, 0.085);
                        w.laub(b, b + (u * 0.6 + Y * 0.3).eins() * 0.1, c, g);
                    } else {
                        w.laub(b - Y * 0.1, b + Y * 0.18, c, 0.24);
                    }
                }
            });
        }
        ab_da(w, 0.95, |w| {
            for i in 0..if w.nah { 6 } else { 2 } {
                let r = if i % 2 == 0 { -1. } else { 1. };
                let p = V(r * (2.05 + 0.05 * (i / 2) as f32), 3.92, -1.02 + 0.03 * (i / 2) as f32);
                let l = w.los.zw(1.1, 1.7);
                band(w, i, p, Z, l, SEIDE[(i / 2 + i) % 4]);
            }
        });
    })
}
/// One length of the maypole, stripped of its bark. It lies in the hand and on the shoulder as the trunk of the store does.
pub fn maststueck() -> Bau {
    modell([0.3, 2.5], Los(5), |w, _| {
        let m = V(-0.015, -0.139, -0.29);
        w.rund(1., Balken, HOLZ * 0.95, m - Z * 1.16, m + Z * 1.16, 0.11);
    })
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
