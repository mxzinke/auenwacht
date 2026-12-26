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
pub const TANNENBREIT: f32 = 0.72;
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
                _ => w.kranz(f, Glas, STROH * 1.3, p, &[(0., -0.03), (0.05, 0.04), (0., 0.15)], 3),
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
                w.kranz(f, Glas, STROH * 1.3, p + Y * 0.1, &[(0., -0.008), (0.018, 0.012), (0.015, 0.034), (0., 0.082)], 6);
            }
        }
    }
    let oben = Y * (TANNENHOCH + 0.14);
    strohstern(w, 1., oben, Z, 0.36);
    strohstern(w, 1., oben, X, 0.36);
    for (a, y) in [(0.6, 1.9), (0.6 + PI, 2.9)] {
        bau.lichter.push((kreis(a) * 1.75 + Y * y).ort());
    }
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
/// A wreath of green and flowers on a pole, at midsummer.
pub fn kranzpfahl(w: &mut Werk) {
    w.pfahl(0.15, -Y * 0.3, 3.2, 0.1);
    let (o, r) = (V(0., 2.42, 0.09), 0.44);
    let n = if w.nah { 22 } else { 8 };
    let punkt = |t: f32| o + X * (r * t.cos()) + Y * (r * t.sin());
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| punkt(TAU * i as f32 / n as f32));
        w.brett(0.5, GRUEN * 0.6, a, b, if w.nah { 0.07 } else { 0.17 });
    }
    if w.nah {
        for i in 0..90 {
            let t = i as f32 * 2.4;
            let q = i as f32 * 1.7;
            let weg = (X * t.cos() + Y * t.sin()) * q.cos() + Z * q.sin();
            let p = punkt(t) + weg * 0.04;
            let c = GRUEN * w.los.zw(0.6, 1.2);
            w.laub(p, p + weg * 0.09 + X * (-0.05 * t.sin()) + Y * (0.05 * t.cos()), c, 0.05);
        }
        for i in 0..16 {
            let t = TAU * i as f32 / 16.;
            let p = punkt(t) + Z * 0.075;
            let c = [LEINEN, V(1.05, 0.1, 0.06), V(1.25, 0.8, 0.07), V(0.24, 0.4, 1.05)][i % 4];
            w.laub(p, p + Z * 0.035, c, 0.075);
            w.laub(p + Z * 0.012, p + Z * 0.05, c * 1.12, 0.05);
        }
        for i in 0..4 {
            band(w, i, punkt(-PI / 2. + 0.25 * (i as f32 - 1.5)) + Z * 0.03, Z, 0.9, [LEINEN, OXID, STROH, BLAU][i]);
        }
    }
    w.kranz(1., Balken, STROH, Y * 2.88, &[(0.07, 0.), (0.1, 0.09), (0., 0.2)], 7);
}
/// The great fire of midsummer: logs set up taller than a man inside a ring of stones.
pub fn grossfeuer(w: &mut Werk, bau: &mut Bau) {
    bau.lichter.push([0., 1.2, 0.]);
    bau.rauch.push([0., 2.4, 0.]);
    let n = if w.nah { 20 } else { 9 };
    w.kranz(0.05, Erde, METALL, X * 0., &[(1.0, -0.05), (0.9, 0.05), (0., 0.08)], n);
    if w.nah {
        for i in 0..22 {
            let p = kreis(i as f32 * TAU / 22.) * 1.0;
            let h = w.los.zw(0.15, 0.25);
            let c = STEIN * w.los.zw(0.6, 1.2);
            w.kranz(0.15, Bruchstein, c, p, &[(0.13, -0.04), (0.15, h * 0.5), (0.1, h), (0., h + 0.02)], 6);
        }
    }
    let m = if w.nah { 15 } else { 5 };
    for i in 0..m {
        let a = i as f32 * TAU / m as f32;
        let t = i as f32 / m as f32;
        let (fuss, kopf) = (kreis(a) * 0.74, kreis(a + 2.7) * 0.13 + Y * w.los.zw(1.9, 2.3));
        let (c, r) = (EICHE * w.los.zw(0.7, 1.4), if w.nah { w.los.zw(0.055, 0.085) } else { 0.12 });
        w.rund(0.25 + 0.7 * t, Balken, c, fuss, kopf, r);
    }
    for i in 0..3 {
        let d = kreis(i as f32 * PI / 3.) * 0.5;
        w.rund(1., Balken, EICHE, Y * (0.2 + 0.08 * i as f32) - d, Y * (0.2 + 0.08 * i as f32) + d, 0.07);
    }
    // Lit once the last pole leans on it: embers below, tongues between the poles.
    let glut = V(2.98, 0.492, 0.026);
    w.kranz(1., Erde, glut, X * 0., &[(0.6, 0.07), (0.42, 0.34), (0., 0.6)], n);
    for i in 0..if w.nah { 16 } else { 5 } {
        let (r, hoch) = (w.los.zw(0.2, 0.62), w.los.zw(1.7, 2.1));
        let c = if i % 2 == 0 { glut } else { V(2.98, 1.46, 0.111) };
        w.kranz(1., Erde, c, kreis(i as f32 * 2.4) * r, &[(0.11, 0.1), (0.09, 0.45), (0., hoch - 1.6 * r)], 5);
    }
}
