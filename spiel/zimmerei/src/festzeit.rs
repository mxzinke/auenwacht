//! What a feast shows of its time of the year: midsummer, harvest, and the market before Christmas.
use super::*;
use fest::{TANNE, band, zweig};
use std::f32::consts::{PI, TAU};

const APFEL: V = V(0.95, 0.07, 0.04);
const KUPFER: V = V(1.05, 0.42, 0.16);
const LEBKUCHEN: V = V(0.42, 0.17, 0.06);

/// Eight straws and a knot, facing `vorn`.
fn strohstern(w: &mut Werk, f: f32, p: V, vorn: V, r: f32) {
    let quer = Y.kreuz(vorn).eins();
    for i in 0..if w.nah { 4 } else { 2 } {
        let a = PI * i as f32 / if w.nah { 4. } else { 2. };
        let d = (quer * a.cos() + Y * a.sin()) * if i % 2 == 0 { r } else { r * 0.72 };
        w.brett(f, STROH * 1.35, p - d, p + d, r * 0.11);
    }
}
fn apfel(w: &mut Werk, f: f32, p: V, r: f32) {
    w.kranz(f, Tuch, APFEL, p, &[(0., -r), (r * 0.8, -r * 0.6), (r, 0.), (r * 0.75, r * 0.7), (0., r * 0.8)], if w.nah { 7 } else { 4 });
}
/// How high the tree of the feast is, and how broad its boughs against those in the wood.
pub const TANNENHOCH: f32 = 6.3;
pub const TANNENBREIT: f32 = 0.87;
/// Fir bound along a line that sags a little, with apples in it.
fn tannenseil(w: &mut Werk, f: f32, a: V, b: V, tief: f32) {
    let l = (b - a).lang();
    let n = if w.nah { (l / 0.055) as i32 } else { (l / 0.6).ceil() as i32 };
    let punkt = |i: i32| {
        let t = i as f32 / n as f32;
        a + (b - a) * t - Y * (tief * 4. * t * (1. - t))
    };
    let lang = (b - a).eins();
    let quer = lang.kreuz(if lang.1.abs() > 0.8 { Z } else { Y }).eins();
    let hoch = quer.kreuz(lang);
    for i in 0..n {
        let p = punkt(i);
        if !w.nah {
            w.brett(f, TANNE, p, punkt(i + 1), 0.15);
            continue;
        }
        if i % 3 == 0 {
            w.brett(f, TANNE * 0.5, p, punkt((i + 3).min(n)), 0.05);
        }
        let q = i as f32 * 2.4;
        let weg = quer * q.cos() + hoch * q.sin();
        let c = TANNE * w.los.zw(0.7, 1.5);
        zweig(w, f, p + weg * 0.03, (lang * [1., -1.][i as usize % 2] + weg * 0.7).eins(), weg, 0.2, c);
        if i % 7 == 3 {
            apfel(w, f, p + weg * 0.09, 0.034);
        }
    }
}
/// Every bough of that spruce, by the very dice `landschaft::form::baum` throws for it: where one is on it, and which way it points.
fn tannenaeste() -> Vec<(impl Fn(f32) -> V, V)> {
    let mut saat = 0xb218bc1718be8u64 + 4 * 18;
    let mut zw = |a: f32, b: f32| {
        saat ^= saat << 13;
        saat ^= saat >> 7;
        saat ^= saat << 17;
        a + (b - a) * ((saat >> 40) as f32 / 16777216.)
    };
    zw(0., 1.);
    let mut v = vec![];
    for i in 0..21 {
        let g = i as f32 / 20.6;
        let zahl = if g > 0.86 { 3 } else { 8 };
        for j in 0..zahl {
            let a = (j as f32 + zw(-0.24, 0.24)) * TAU / zahl as f32 + i as f32 * 1.1;
            let lang = 2.15 * (1. - g).powf(0.82) * zw(0.74, 1.18) + 0.32;
            let fuss = 13. * (0.095 + 0.86 * g + zw(-0.012, 0.012));
            let steigt = -0.30 + 0.62 * g + zw(-0.08, 0.08);
            zw(0., 1.);
            zw(0., 1.);
            let aus = kreis(a);
            let (mitte, ende) = ((steigt - 0.16) * 0.52, steigt * 1.25 - 0.08);
            v.push((move |t: f32| aus * (lang * t * TANNENBREIT) + Y * ((fuss + lang * (mitte + (ende - mitte) * (t - 0.52) / 0.48)) * TANNENHOCH / 13.), aus));
        }
    }
    v
}
/// The trunk of the fir from the wood, and with stars, apples and candles once the baskets have come. The boughs are a real
/// spruce, see `landschaft::festtanne`: what hangs here hangs where those end. Its parts are numbered in the order they come.
pub fn tanne(w: &mut Werk, bau: &mut Bau, geschmueckt: bool) {
    let rinde = V(0.15, 0.10, 0.065);
    w.rund(0.02, Balken, rinde, -Y * if geschmueckt { 0.4 } else { 0. }, Y * 2.4, 0.12);
    w.rund(0.03, Balken, rinde, Y * 2.4, Y * (TANNENHOCH * 0.93), 0.06);
    if !geschmueckt {
        // The last part is the top, for the scale of the steps.
        w.brett(1., TANNE, Y * (TANNENHOCH - 0.3), Y * (TANNENHOCH - 0.05), 0.02);
        return;
    }
    for (i, (ast, aussen)) in tannenaeste().into_iter().enumerate() {
        // Far off there are fewer and larger ones.
        if i % 5 == 4 || !w.nah && i % 3 > 0 {
            continue;
        }
        let t = i as f32 / 168.;
        let was = if w.nah { i % 5 } else { i / 3 % 4 };
        let f = if was % 2 == 1 { 0.7 + 0.2 * t } else { 0.42 + 0.2 * t };
        let p = ast(if was % 2 == 1 { 0.74 } else { 0.86 });
        // The lowest boughs sweep the snow.
        if p.1 < 0.7 {
            continue;
        }
        if !w.nah {
            match was {
                0 => w.kranz(f, Tuch, STROH * 1.3, p - Y * 0.1, &[(0., -0.09), (0.09, 0.), (0., 0.09)], 3),
                2 => w.kranz(f, Tuch, V(0.55, 0.05, 0.03), p - Y * 0.08, &[(0., -0.06), (0.065, 0.), (0., 0.06)], 3),
                _ => {}
            }
            continue;
        }
        match was {
            0 => {
                w.brett(f, LEINEN, p + Y * 0.02, p - Y * 0.08, 0.005);
                strohstern(w, f, p - Y * 0.17 + aussen * 0.02, aussen, 0.11);
            }
            2 => apfel(w, f, p - Y * 0.07, 0.055),
            _ => {
                w.kranz(f, Tuch, LEINEN * 1.3, p - Y * 0.015, &[(0.034, 0.), (0.03, 0.012), (0.014, 0.014), (0.013, 0.105), (0., 0.105)], 6);
                // The flame is lit in the evening, see bild. What looks along is its step.
                bau.platz("kerze", p + Y * 0.105, f);
            }
        }
    }
    let oben = Y * (TANNENHOCH + 0.14);
    strohstern(w, 1., oben, Z, 0.36);
    strohstern(w, 1., oben, X, 0.36);
    // All its candles together are one light, on the snow and in the faces.
    bau.lichter.push([0., 2.3, 0.]);
}
/// A booth of boards under a roof of shingles, dressed in fir: hot wine from the kettle, or gingerbread.
pub fn bude(w: &mut Werk, bau: &mut Bau, saat: u64) {
    let wein = saat % 2 == 0;
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.12, V(x * 1.4, -0.15, z * 0.82), 2.6, 0.12);
        }
        w.block(0.2, Balken, EICHE, V(x * 1.4, 2.42, 0.), V(0.12, 0.12, 1.9));
        w.brett(0.22, EICHE, V(x * 1.4, 2.45, 0.), V(x * 1.4, 3.02, 0.), 0.1);
    }
    for z in [-1., 1.] {
        w.block(0.21, Balken, EICHE, V(0., 2.4, z * 0.82), V(2.95, 0.13, 0.12));
    }
    let n = if w.nah { 15 } else { 1 };
    let b = 2.8 / n as f32;
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.75, 1.2);
        w.block(0.4, Brett, c, V((i as f32 + 0.5) * b - 1.4, 1.2, -0.86), V(b - 0.006, 2.3, 0.035));
    }
    for x in [-1., 1.] {
        w.block(0.42, Brett, HOLZ * 0.9, V(x * 1.43, 0.52, -0.05), V(0.035, 1.0, 1.5));
    }
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.8, 1.2);
        w.block(0.45, Brett, c, V((i as f32 + 0.5) * b - 1.4, 0.45, 0.86), V(b - 0.006, 0.9, 0.04));
    }
    w.block(0.5, Balken, EICHE, V(0., 0.93, 0.68), V(3., 0.07, 0.56));
    for r in [-1., 1.] {
        w.balken(0.3 + 0.03 * r, Schindel, GRAUHOLZ, V(0., 3.1, -0.02 * r), V(0., 2.36, r * 1.22), 0.07, 3.3);
    }
    if w.nah {
        for x in [-1., 1.] {
            w.flaeche(0.36, Brett, HOLZ, &[V(x * 1.5, 2.44, -0.95), V(x * 1.5, 3.03, 0.), V(x * 1.5, 2.44, 0.95)]);
            w.flaeche(0.36, Brett, HOLZ, &[V(x * 1.5, 2.44, 0.95), V(x * 1.5, 3.03, 0.), V(x * 1.5, 2.44, -0.95)]);
        }
    }
    // Fir along the eaves and round the posts.
    for k in 0..3 {
        let x = |i: i32| -1.62 + 1.08 * i as f32;
        tannenseil(w, 0.62 + 0.03 * k as f32, V(x(k), 2.33, 1.25), V(x(k + 1), 2.33, 1.25), 0.12);
    }
    for x in [-1., 1.] {
        tannenseil(w, 0.72, V(x * 1.4, 0.98, 0.91), V(x * 1.4, 2.32, 0.91), 0.);
        dorf::lampe(w, bau, V(x * 0.98, 1.98, 1.02));
    }
    strohstern(w, 0.8, V(0., 2.74, 1.05), Z, 0.27);
    if w.nah {
        for i in 0..5 {
            let x = (i as f32 - 2.) * 0.31;
            let p = V(x, 2.02 - 0.05 * (i % 2) as f32, 0.9);
            w.brett(0.84, APFEL, p + Y * 0.33, p + Y * 0.06, 0.012);
            if i % 2 == 0 {
                herz(w, p, 0.115);
            } else {
                strohstern(w, 0.85, p, Z, 0.11);
            }
        }
    }
    let tisch = 0.965;
    if wein {
        let p = V(-0.62, tisch, 0.6);
        let m = if w.nah { 16 } else { 6 };
        w.kranz(0.9, Eisen, METALL, p, &[(0.2, 0.), (0.2, 0.05), (0.14, 0.09), (0., 0.09)], m);
        w.kranz(0.92, Tuch, KUPFER, p, &[(0.12, 0.08), (0.25, 0.17), (0.275, 0.31), (0.235, 0.42), (0.265, 0.45), (0.21, 0.44), (0.2, 0.38), (0., 0.38)], m);
        if w.nah {
            w.kranz(0.93, Tuch, V(0.35, 0.02, 0.03), p, &[(0.21, 0.39), (0., 0.395)], m);
            w.rund(0.94, Balken, HOLZ, p + V(0.06, 0.34, 0.), p + V(0.24, 0.78, 0.08), 0.016);
            for i in 0..9 {
                let o = V(-0.12 + (i % 5) as f32 * 0.135, tisch, 0.52 + (i / 5) as f32 * 0.17);
                let c = V(0.62, 0.27, 0.13) * w.los.zw(0.8, 1.2);
                w.kranz(0.95, Tuch, c, o, &[(0.042, 0.), (0.05, 0.05), (0.04, 0.11), (0.032, 0.11), (0.03, 0.03), (0., 0.03)], 8);
            }
        }
        bau.platz("dampf", p + Y * 0.45, 0.);
    } else if w.nah {
        for i in 0..14 {
            let o = V(-1.15 + (i % 7) as f32 * 0.17, tisch + 0.018, 0.54 + (i / 7) as f32 * 0.2);
            let c = LEBKUCHEN * w.los.zw(0.8, 1.3);
            w.block(0.92, Tuch, c, o, V(0.14, 0.032, 0.15));
            w.block(0.93, Tuch, LEINEN * 1.3, o + Y * 0.018, V(0.05, 0.004, 0.05));
        }
    }
    if w.nah {
        w.kranz(0.96, Balken, STROH * 0.8, V(0.95, tisch, 0.62), &[(0.19, 0.), (0.26, 0.15), (0.24, 0.15), (0.17, 0.02)], 14);
        for i in 0..15 {
            let r = if i < 9 { 0.17 } else { 0.08 };
            apfel(w, 0.97, V(0.95, tisch + if i < 9 { 0.14 } else { 0.21 }, 0.62) + kreis(i as f32 * 0.7 + (i / 9) as f32) * r, 0.055);
        }
    }
    w.brett(1., EICHE, V(-1.62, 3.13, 0.), V(1.62, 3.13, 0.), 0.07);
}
fn herz(w: &mut Werk, p: V, r: f32) {
    let rand = |g: f32, z: f32| -> Vec<V> {
        (0..14).map(|i| TAU * i as f32 / 14.).map(|t| p + V(g * t.sin().powi(3), g * (0.81 * t.cos() - 0.31 * (2. * t).cos() - 0.12 * (3. * t).cos()), z)).collect()
    };
    for (g, z, c) in [(r, 0.012, LEBKUCHEN), (r * 0.72, 0.0135, LEINEN * 1.3), (r * 0.62, 0.015, LEBKUCHEN * 1.25)] {
        let (v, h) = (rand(g, z), rand(g, -z));
        for i in 0..14 {
            let j = (i + 1) % 14;
            w.flaeche(0.86, Tuch, c, &[p + Z * z, v[j], v[i]]);
            w.flaeche(0.86, Tuch, c, &[p - Z * z, h[i], h[j]]);
        }
    }
}
/// The same green for a stall that stands there all year: along the edge of its cloth, and two lanterns at the posts.
pub fn budenschmuck(w: &mut Werk, bau: &mut Bau) {
    for k in 0..3 {
        let x = |i: i32| -1.5 + i as f32;
        tannenseil(w, 0.4 + 0.1 * k as f32, V(x(k), 2.33, 0.97), V(x(k + 1), 2.33, 0.97), 0.1);
    }
    for x in [-1., 1.] {
        tannenseil(w, 0.8, V(x * 1.395, 0.95, -0.81), V(x * 1.395, 2.5, -0.81), 0.);
        dorf::lampe(w, bau, V(x * 1.2, 2.25, -0.66));
        strohstern(w, 1., V(x * 0.75, 2.05, 0.99), Z, 0.13);
    }
}
/// The crown of the harvest on its pole: sheaves bent to a crown, apples, ribbons.
pub fn erntekrone(w: &mut Werk) {
    w.pfahl(0.1, -Y * 0.3, 3.5, 0.11);
    let (o, r) = (Y * 2.32, 0.56);
    let aehre = |w: &mut Werk, f: f32, a: V, b: V| {
        let d = (b - a).eins();
        let quer = d.kreuz(if d.1.abs() > 0.7 { X } else { Y }).eins();
        let hoch = quer.kreuz(d);
        w.brett(f, STROH * 0.8, a, b, 0.09);
        if w.nah {
            for i in 0..16 {
                let q = i as f32 * 2.4;
                let weg = quer * q.cos() + hoch * q.sin();
                let p = a + (b - a) * (i as f32 / 16.) + weg * 0.045;
                let c = STROH * w.los.zw(0.8, 1.45);
                w.brett(f, c, p, p + (d + weg * 0.55) * 0.15, 0.013);
            }
        }
    };
    let n = if w.nah { 16 } else { 7 };
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| o + kreis(TAU * i as f32 / n as f32) * r);
        aehre(w, 0.4, a, b);
    }
    for k in 0..4 {
        let m = if w.nah { 5 } else { 2 };
        let punkt = |j: usize| {
            let t = j as f32 / m as f32;
            o + kreis(TAU * (k as f32 + 0.5) / 4.) * (r * (1. - t * t)) + Y * (0.95 * t.powf(0.8))
        };
        for j in 0..m {
            aehre(w, 0.6, punkt(j), punkt(j + 1));
        }
    }
    if w.nah {
        for i in 0..12 {
            let a = kreis(TAU * i as f32 / 12.);
            apfel(w, 0.75, o + a * (r + 0.07), 0.05);
            if i % 2 == 0 {
                let q = kreis(TAU * (i as f32 + 0.5) / 12.);
                w.laub(o + q * (r + 0.05), o + q * (r + 0.1), [V(1.05, 0.1, 0.06), V(0.24, 0.4, 1.05), V(1.3, 0.6, 0.06)][i / 2 % 3], 0.075);
                band(w, i, o + a * r - Y * 0.05, a, 0.85, [OXID, STROH, LEINEN][i / 2 % 3]);
            }
        }
    }
    strohstern(w, 1., Y * 3.36, Z, 0.16);
}
/// Sheaves, pumpkins and apples at its foot, for whoever is thankful.
pub fn erntegaben(w: &mut Werk) {
    let n = if w.nah { 12 } else { 6 };
    for (k, p) in [V(-0.3, 0., -0.25), V(0.25, 0., -0.32)].into_iter().enumerate() {
        w.kranz(0.2 + 0.2 * k as f32, Tuch, STROH * 0.8, p, &[(0.23, 0.), (0.12, 0.5), (0.13, 0.56), (0.24, 0.95), (0., 1.)], n);
        if w.nah {
            w.kranz(0.25 + 0.2 * k as f32, Tuch, OXID, p, &[(0.125, 0.49), (0.145, 0.525), (0.125, 0.56)], n);
            for i in 0..70 {
                let a = kreis(i as f32 * 2.4);
                let r = 0.24 * (i as f32 / 70.).sqrt();
                let o = p + a * r + Y * 0.9;
                let (c, r, y) = (STROH * w.los.zw(0.8, 1.4), w.los.zw(0.05, 0.16), w.los.zw(0.12, 0.25));
                w.brett(0.3 + 0.2 * k as f32, c, o, o + a * r + Y * y, 0.016);
            }
        }
    }
    spuren::kuerbis(w, V(-0.32, 0., 0.3), 0.21, V(1.5, 0.52, 0.06));
    spuren::kuerbis(w, V(0.02, 0., 0.42), 0.14, V(1.6, 0.85, 0.12));
    let p = V(0.42, 0., 0.22);
    w.kranz(0.9, Balken, STROH * 0.75, p, &[(0.16, 0.), (0.23, 0.22), (0.21, 0.22), (0.15, 0.03)], n);
    if w.nah {
        for i in 0..14 {
            let r = if i < 9 { 0.15 } else { 0.07 };
            apfel(w, 1., p + Y * if i < 9 { 0.2 } else { 0.27 } + kreis(i as f32 * 0.7) * r, 0.052);
        }
    } else {
        apfel(w, 1., p + Y * 0.22, 0.17);
    }
}
/// What blooms at midsummer: daisy, poppy, St John's wort, cornflower.
const JOHANNIBLUMEN: [V; 4] = [LEINEN, V(1.05, 0.1, 0.06), V(1.25, 0.8, 0.07), V(0.24, 0.4, 1.05)];
/// A wreath of green and flowers on a pole, at midsummer, with a garland wound up to it.
pub fn kranzpfahl(w: &mut Werk) {
    let mut los = w.los;
    w.rund(0.15, Balken, EICHE, -Y * 0.3, Y * 2.9, 0.055);
    // It is tied to the pole behind it and looks both ways: people stand all round.
    let (o, r) = (V(0., 2.4, 0.1), 0.44);
    let n = if w.nah { 22 } else { 8 };
    let punkt = |t: f32| o + X * (r * t.cos()) + Y * (r * t.sin());
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| punkt(TAU * i as f32 / n as f32));
        w.brett(0.5, GRUEN * 0.6, a, b, if w.nah { 0.08 } else { 0.17 });
    }
    let ranke = |t: f32, vor: f32| kreis(t * 2.6 * TAU) * (0.055 + vor) + Y * (0.35 + 1.62 * t);
    if w.nah {
        for i in 0..34 {
            let [a, b] = [i, i + 1].map(|i| ranke(i as f32 / 34., 0.012));
            w.brett(0.6, GRUEN * 0.55, a, b, 0.026);
            let aus = (kreis((i as f32 + 0.5) / 34. * 2.6 * TAU) + Y * los.zw(-0.5, 0.7)).eins();
            w.laub(a, a + aus * 0.07, GRUEN * los.zw(0.6, 1.25), 0.046);
            if i % 5 == 2 {
                w.laub(b, b + aus * 0.045, JOHANNIBLUMEN[i / 5 % 4], 0.047);
            }
        }
        for i in 0..110 {
            let t = i as f32 * 2.4;
            let q = i as f32 * 1.7;
            let weg = (X * t.cos() + Y * t.sin()) * q.cos() + Z * q.sin();
            let p = punkt(t) + weg * 0.04;
            let c = GRUEN * los.zw(0.6, 1.2);
            w.laub(p, p + weg * 0.09 + X * (-0.05 * t.sin()) + Y * (0.05 * t.cos()), c, 0.05);
        }
        for i in 0..44 {
            // In front, outside, behind, inside, never in rank and file.
            let t = TAU * (i as f32 + los.zw(-0.3, 0.3)) / 44.;
            let q = [1.35, 0.5, -1.4, 1.9][i % 4] + los.zw(-0.35, 0.35);
            let weg = (X * t.cos() + Y * t.sin()) * q.cos() + Z * q.sin();
            let p = punkt(t) + weg * 0.07;
            w.laub(p, p + weg * 0.035, JOHANNIBLUMEN[(i / 4 + i) % 4] * los.zw(0.9, 1.1), los.zw(0.048, 0.066));
        }
        for i in 0..4 {
            band(w, i, punkt(-PI / 2. + 0.25 * (i as f32 - 1.5)) + Z * 0.03, Z, 0.9, [LEINEN, OXID, STROH, BLAU][i]);
        }
    } else {
        for i in 0..5 {
            let [a, b] = [i, i + 1].map(|i| ranke(i as f32 / 5., 0.));
            w.brett(0.6, GRUEN * 0.6, a, b, 0.09);
        }
        for i in 0..12 {
            let p = punkt(TAU * i as f32 / 12.);
            w.laub(p - Z * 0.11, p + Z * 0.11, JOHANNIBLUMEN[i % 4] * 0.8, 0.05);
        }
    }
    w.kranz(1., Balken, STROH, Y * 2.88, &[(0.07, 0.), (0.1, 0.09), (0., 0.2)], 7);
}
/// A stone as it was picked off the field: three uneven rings and a flat back, no two alike.
fn feldstein(w: &mut Werk, f: f32, c: V, p: V, r: f32, h: f32, los: &mut Los) {
    let n = 7;
    let (lang, dreh) = (los.zw(0.85, 1.3), los.zw(0., TAU));
    let schief = kreis(los.zw(0., TAU)) * los.zw(0.1, 0.35);
    let ecken: Vec<f32> = (0..n).map(|_| los.zw(0.86, 1.12)).collect();
    let ringe: Vec<Vec<V>> = [(0.88, -0.05), (1., 0.3), (0.86, 0.72), (0.5, 1.)]
        .iter()
        .map(|&(q, y)| {
            (0..n)
                .map(|k| {
                    let d = kreis(k as f32 * TAU / n as f32 + dreh);
                    let platt = kreis(dreh) * (d.punkt(kreis(dreh)) * (lang - 1.));
                    let q = (d + platt) * (r * q * ecken[k]);
                    p + q + Y * (h * y * (1. + 0.9 * q.punkt(schief) / r))
                })
                .collect()
        })
        .collect();
    for (a, b) in ringe.iter().zip(&ringe[1..]) {
        for k in 0..n {
            let j = (k + 1) % n;
            w.flaeche(f, Bruchstein, c, &[a[k], a[j], b[j], b[k]]);
        }
    }
    w.flaeche(f, Bruchstein, c * 1.08, &ringe[3]);
}
/// How far the feet of its poles stand apart, and where they lean against each other.
const STOSSFUSS: f32 = 0.8;
const STOSSKREUZ: f32 = 1.95;
/// The great fire of midsummer: poles leant together higher than a man, stuffed with brushwood and straw, in a ring of field
/// stones. What it leaves behind is `grossasche`.
pub fn grossfeuer(w: &mut Werk, bau: &mut Bau) {
    let mut los = w.los;
    bau.lichter.push([0., 1.2, 0.]);
    bau.rauch.push([0., 2.4, 0.]);
    if w.nah {
        for i in 0..19 {
            let r = los.zw(0.11, 0.17);
            let h = r * los.zw(1.0, 1.35);
            let p = kreis((i as f32 + los.zw(-0.22, 0.22)) * TAU / 19.) * los.zw(1.06, 1.16);
            let c = STEIN * los.zw(0.6, 1.2);
            feldstein(w, 0.15, c, p, r, h, &mut los);
        }
    } else {
        w.kranz(0.15, Bruchstein, STEIN, X * 0., &[(1.24, 0.), (1.2, 0.15), (1.04, 0.16), (1., 0.)], 11);
    }
    // Crosswise at the bottom, so that air gets under it.
    for i in 0..5 {
        let d = kreis(i as f32 * 1.26) * los.zw(0.46, 0.6);
        let h = Y * (0.07 + 0.1 * i as f32);
        w.rund(0.17, Balken, EICHE * los.zw(0.7, 1.2), h - d, h + d, 0.065);
    }
    // Straw to catch the torch, brushwood over it.
    let (halme, reiser) = if w.nah { (46, 64) } else { (6, 10) };
    let dick = if w.nah { 1. } else { 3.2 };
    for i in 0..halme {
        let a = kreis(i as f32 * 2.399);
        let p = a * los.zw(0.12, 0.5) + Y * los.zw(0.05, 0.5);
        let q = p + (a * los.zw(0.1, 0.8) + Y * los.zw(-0.1, 0.9)).eins() * los.zw(0.22, 0.42);
        w.brett(0.3, STROH * los.zw(0.55, 0.95), p, q, 0.02 * dick);
    }
    for i in 0..reiser {
        let a = i as f32 * 2.399;
        let t = i as f32 / reiser as f32;
        let p = kreis(a) * los.zw(0.3, 0.62) * (1. - 0.4 * t) + Y * (0.1 + 0.55 * t);
        let q = kreis(a + los.zw(0.6, 1.7)) * los.zw(0.06, 0.3) + Y * (p.1 + los.zw(0.55, 1.05));
        w.brett(0.24 + 0.4 * t, V(0.36, 0.23, 0.15) * los.zw(0.6, 1.2), p, q, 0.024 * dick);
    }
    let m = if w.nah { 17 } else { 8 };
    for i in 0..m {
        // Each passes beside the middle, so they hold each other and none runs through another. In two layers.
        let t = i as f32 / m as f32;
        let a = i as f32 * 5. * TAU / m as f32 + los.zw(-0.06, 0.06);
        let d = if i % 2 == 0 { 0.12 } else { 0.21 };
        let weit = STOSSFUSS * los.zw(0.93, 1.08);
        let quer = (d / weit).asin();
        let hin = (kreis(a + PI + quer), (weit * weit - d * d).sqrt());
        let fuss = kreis(a) * weit;
        let steil = (hin.0 * hin.1 + Y * (STOSSKREUZ + los.zw(-0.05, 0.12))) * (1. / hin.1);
        let kopf = fuss + steil * (hin.1 + los.zw(0.03, 0.2));
        let (c, r) = (EICHE * los.zw(0.65, 1.35), if w.nah { los.zw(0.045, 0.068) } else { 0.075 });
        // Three hold each other: they are set up, and in the end fall, as one.
        w.rund(0.25 + 0.72 * t.max(0.12), Balken, c, fuss - Y * 0.03, kopf, r);
    }
}
/// What is left of it in the morning: a pale heap, and in a star around it the black ends that stuck out of the flames.
pub fn grossasche(w: &mut Werk) {
    let mut los = w.los;
    let n = if w.nah { 20 } else { 9 };
    let null = X * 0.;
    w.kranz(0.05, Erde, crate::lager::KOHLE * 1.6, null, &[(0.98, 0.), (0.86, 0.05), (0.5, 0.09), (0., 0.1)], n);
    for i in 0..if w.nah { 15 } else { 6 } {
        let (a, r) = (i as f32 * 2.399, los.zw(0.04, 0.062));
        let aussen = kreis(a) * los.zw(0.68, 0.94) + Y * los.zw(0.05, 0.1);
        let innen = kreis(a + los.zw(-0.35, 0.35)) * los.zw(0.2, 0.42) + Y * los.zw(0.1, 0.17);
        w.rund(0.12 + 0.03 * i as f32, Erde, crate::lager::KOHLE * los.zw(1., 2.6), innen, aussen, r);
    }
    let hell = crate::lager::KALT;
    w.kranz(0.6, Erde, hell * 0.75, V(0.04, 0., -0.03), &[(0.7, 0.05), (0.52, 0.11), (0.26, 0.155), (0., 0.17)], n);
    w.kranz(0.8, Erde, hell, V(-0.05, 0., 0.04), &[(0.44, 0.1), (0.3, 0.165), (0.12, 0.2), (0., 0.205)], n);
    for i in 0..if w.nah { 26 } else { 0 } {
        let p = kreis(i as f32 * 2.399) * los.zw(0.1, 0.85);
        let r = los.zw(0.02, 0.05);
        let tief = 0.16 * (1. - p.lang());
        w.kranz(0.9, Erde, if i % 3 == 0 { hell * 1.4 } else { crate::lager::KOHLE }, p + Y * tief, &[(r, 0.), (r * 0.8, r * 1.2), (0., r * 1.6)], 5);
    }
}
