//! What a feast shows of its time of the year: midsummer, harvest, and the market before Christmas.
use super::*;
use fest::{TANNE, band, zweig};
use std::f32::consts::{PI, TAU};

const APFEL: V = V(0.95, 0.07, 0.04);
const KUPFER: V = V(1.05, 0.42, 0.16);
const LEBKUCHEN: V = V(0.42, 0.17, 0.06);

/// Straws laid across each other and tied in the middle, facing `vorn`.
fn strohstern(w: &mut Werk, f: f32, p: V, vorn: V, r: f32) {
    let quer = Y.kreuz(vorn).eins();
    let n = if w.nah { 8 } else { 2 };
    for i in 0..n {
        let a = PI * i as f32 / n as f32;
        let d = (quer * a.cos() + Y * a.sin()) * r * [1., 0.55, 0.78, 0.55][if w.nah { i % 4 } else { 0 }];
        // One before the other, or they would flicker where they cross.
        let p = p + vorn * (r * 0.012 * (i % 4) as f32);
        w.balken(f, Tuch, STROH * [1.35, 1.1][i % 2], p - d, p + d, r * if w.nah { 0.05 } else { 0.11 }, r * if w.nah { 0.05 } else { 0.11 });
    }
    if w.nah {
        w.balken(f, Tuch, OXID, p - vorn * (r * 0.05), p + vorn * (r * 0.09), r * 0.17, r * 0.17);
    }
}
/// So that no two of them side by side swing in step.
fn takt(p: V) -> usize {
    ((p.0 * 7. + p.1 * 11. + p.2 * 5.).abs() * 3.) as usize % 20
}
/// The same on a thread that is tied on at `p`: it swings in the wind.
fn haengestern(w: &mut Werk, f: f32, p: V, vorn: V, l: f32, r: f32) {
    w.pendel(takt(p), p, |w| {
        w.balken(f, Tuch, LEINEN, p, p - Y * (l - r * 0.5), 0.005, 0.005);
        strohstern(w, f, p - Y * l, vorn, r);
    });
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
    let n = if w.nah { (l / 0.034) as i32 } else { (l / 0.6).ceil() as i32 };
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
            w.balken(f, Tuch, TANNE, p, punkt(i + 1), 0.13, 0.13);
            continue;
        }
        if i % 3 == 0 {
            w.balken(f, Tuch, TANNE * 0.45, p, punkt((i + 3).min(n)), 0.022, 0.022);
        }
        let q = i as f32 * 2.4;
        let weg = quer * q.cos() + hoch * q.sin();
        let c = TANNE * w.los.zw(0.7, 1.5);
        zweig(w, f, p + weg * 0.01, (lang * [1., -1.][i as usize % 2] + weg * 0.7).eins(), weg, 0.19, c);
        if i % 12 == 5 {
            apfel(w, f, p + weg * 0.09, 0.034);
        }
    }
}
/// The same tied on at both ends of one height: between them it sways.
fn girlande(w: &mut Werk, f: f32, a: V, b: V, tief: f32) {
    w.pendel(takt(a), a, |w| tannenseil(w, f, a, b, tief));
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
    // It tapers off into the leading shoot, and the axe has left it pale below.
    let fuss = if geschmueckt { -0.4 } else { 0. };
    let n = if w.nah { 10 } else { 5 };
    w.kranz(0.02, Balken, HOLZ, Y * fuss, &[(0., -0.02), (0.115, 0.)], n);
    w.kranz(0.02, Balken, rinde, X * 0., &[(0.125, fuss), (0.105, 1.2), (0.08, 2.9), (0.045, 4.7), (0.02, 5.8), (0.006, TANNENHOCH)], n);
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
        // Further out there is only air between the last needles.
        let p = ast(if was % 2 == 1 { 0.66 } else { 0.78 });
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
            0 => haengestern(w, f, p + aussen * 0.02, aussen, 0.19, 0.11),
            2 => apfel(w, f, p - Y * 0.07, 0.055),
            _ => {
                w.kranz(f, Tuch, LEINEN * 1.3, p - Y * 0.015, &[(0.034, 0.), (0.03, 0.012), (0.014, 0.014), (0.013, 0.105), (0., 0.105)], 6);
                // The flame is lit in the evening, see bild. What looks along is its step.
                bau.platz("kerze", p + Y * 0.105, f);
            }
        }
    }
    let oben = Y * (TANNENHOCH + 0.02);
    strohstern(w, 1., oben, Z, 0.36);
    strohstern(w, 1., oben, X, 0.36);
    // All its candles together are one light, on the snow and in the faces. What they do to the boughs, those know themselves
    // (pflanze.gdshader): a lamp among them would only bleach what lies below it.
    bau.lichter.push([0., 1.5, 0.]);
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
    // Upright boards, grain and all, every other one a little proud and over its neighbours: no light comes through.
    let wand = |w: &mut Werk, f: f32, c: V, i: i32, h: [f32; 2], z: f32| {
        let p = V((i as f32 + 0.5) * b - 1.4, 0., z + 0.012 * (i % 2) as f32);
        w.balken(f, Brett, c, p + Y * h[0], p + Y * h[1], b + 0.012 * (i % 2) as f32, 0.035);
    };
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.75, 1.2);
        wand(w, 0.4, c, i, [0.05, 2.35], -0.86);
    }
    // The other side stays open: that is the way in, in `Aufbau::bretterwaende` too.
    w.block(0.42, Brett, HOLZ * 0.9, V(-1.43, 0.52, -0.05), V(0.035, 1.0, 1.5));
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.8, 1.2);
        wand(w, 0.45, c, i, [0., 0.9], 0.86);
    }
    w.block(0.5, Balken, EICHE, V(0., 0.93, 0.68), V(3., 0.07, 0.56));
    for r in [-1., 1.] {
        let (oben, unten) = (V(0., 3.08, 0.), V(0., 2.33, r * 1.2));
        w.balken(0.36, Brett, HOLZ * 0.85, oben, unten, 0.025, 3.24);
        dach::deckung(w, oben + Y * 0.03, unten - oben, X * (r * 1.64), Schindel, GRAUHOLZ);
    }
    // The shingles come with the second load of boards, before the green.
    for n in w.netze.iter_mut().filter(|n| n.stoff == Schindel) {
        n.folge.iter_mut().for_each(|f| *f = 0.5 + (*f - dach::BEGINN).max(0.) * 0.9);
    }
    if w.nah {
        for x in [-1., 1.] {
            w.flaeche(0.36, Brett, HOLZ, &[V(x * 1.5, 2.44, -0.95), V(x * 1.5, 3.03, 0.), V(x * 1.5, 2.44, 0.95)]);
            w.flaeche(0.36, Brett, HOLZ, &[V(x * 1.5, 2.44, 0.95), V(x * 1.5, 3.03, 0.), V(x * 1.5, 2.44, -0.95)]);
        }
    }
    w.brett(0.745, EICHE, V(-1.68, 3.15, 0.), V(1.68, 3.15, 0.), 0.09);
    // Fir along the eaves and round the posts.
    for k in 0..3 {
        let x = |i: i32| -1.62 + 1.08 * i as f32;
        girlande(w, 0.76 + 0.03 * k as f32, V(x(k), 2.31, 1.3), V(x(k + 1), 2.31, 1.3), 0.12);
    }
    for x in [-1., 1.] {
        tannenseil(w, 0.85, V(x * 1.4, 0.98, 0.91), V(x * 1.4, 2.32, 0.91), 0.);
        // Its iron is nailed under the beam.
        dorf::lampe(w, bau, V(x * 0.98, 2.09, 1.0));
    }
    // On a stick, clear of the snow.
    w.brett(0.87, EICHE, V(0., 2.4, 1.0), V(0., 2.86, 1.0), 0.035);
    strohstern(w, 0.88, V(0., 2.86, 1.04), Z, 0.3);
    if w.nah {
        for i in 0..5 {
            let x = (i as f32 - 2.) * 0.31;
            let p = V(x, 2.34, 0.9);
            let l = 0.32 + 0.05 * (i % 2) as f32;
            if i % 2 == 0 {
                w.pendel(takt(p), p, |w| {
                    w.balken(0.89, Tuch, APFEL, p, p - Y * (l - 0.06), 0.012, 0.012);
                    herz(w, p - Y * l, 0.115);
                });
            } else {
                haengestern(w, 0.89, p, Z, l, 0.11);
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
            apfel(w, 1., V(0.95, tisch + if i < 9 { 0.14 } else { 0.21 }, 0.62) + kreis(i as f32 * 0.7 + (i / 9) as f32) * r, 0.055);
        }
    }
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
/// A garland of fir rolled up on the shoulder.
pub fn tannenrolle(w: &mut Werk) {
    let n = if w.nah { 12 } else { 6 };
    let punkt = |i: i32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        V(0.04 * (i % 2) as f32, 0.36 * c, 0.36 * s)
    };
    for i in 0..n {
        tannenseil(w, 1., punkt(i), punkt(i + 1), 0.);
    }
}
/// What is tied to the tree, in the basket it comes in.
pub fn sternkorb(w: &mut Werk) {
    w.kranz(1., Balken, STROH, X * 0., &[(0.15, 0.), (0.23, 0.2), (0.21, 0.2), (0.13, 0.03)], if w.nah { 14 } else { 6 });
    for i in 0..9 {
        let p = kreis(i as f32 * 2.4) * (0.055 * (i as f32).sqrt()) + Y * 0.17;
        match i % 3 {
            0 => apfel(w, 1., p, 0.05),
            1 => strohstern(w, 1., p + Y * 0.06, (Y + kreis(i as f32)).eins(), 0.1),
            _ => w.rund(1., Tuch, LEINEN * 1.3, p, p + Y * 0.12 + X * 0.03, 0.013),
        }
    }
}
/// The same green for a stall of the market: along the edge of its cloth and up the two front poles, a lantern at each of
/// the rear ones. `saat` is that of the stall, which decides how high it is.
pub fn budenschmuck(w: &mut Werk, bau: &mut Bau) {
    let h = markt::masse(w).1;
    let (vorn, traufe) = (0.94, h - 0.59);
    for k in 0..3 {
        let x = |i: i32| -1.2 + 0.8 * i as f32;
        girlande(w, 0.4 + 0.1 * k as f32, V(x(k), traufe, vorn), V(x(k + 1), traufe, vorn), 0.1);
    }
    for x in [-1., 1.] {
        tannenseil(w, 0.8, V(x * 1.08, 0.95, 0.89), V(x * 1.08, traufe, 0.89), 0.);
        dorf::lampe(w, bau, V(x * 1.0, h - 0.5, -0.45));
        haengestern(w, 1., V(x * 0.4, traufe - 0.06, vorn + 0.03), Z, 0.3, 0.13);
    }
}
/// Where the rope runs over the end of the arm, from the foot of the post, and how high the crown goes up on it. It is bound
/// on the ground underneath.
pub const KRONENROLLE: [f32; 3] = [0., 3.68, 1.];
pub const KRONENHUB: f32 = 2.24;
/// The loop on top of the crown, from the ground it is bound on.
pub const KRONENSCHLAUFE: f32 = 1.02;

/// The post with an arm the crown of the harvest hangs from, a ribbon round it and its rope made fast below.
pub fn erntekrone(w: &mut Werk) {
    let [_, h, z] = KRONENROLLE;
    let n = if w.nah { 9 } else { 5 };
    // There as soon as somebody kneels at it: the trunk from the ground is gone then.
    w.rund(0.03, Balken, EICHE * 1.25, -Y * 0.3, Y * (h + 0.22), 0.075);
    w.kranz(0.3, Bruchstein, STEIN, X * 0., &[(0.24, -0.3), (0.23, 0.16), (0.14, 0.27), (0., 0.27)], n);
    let (arm, vorn) = (Y * (h - 0.06), Y * (h - 0.06) + Z * (z + 0.1));
    w.balken(0.6, Balken, EICHE * 1.35, arm - Z * 0.24, vorn, 0.11, 0.09);
    w.brett(0.7, EICHE * 1.2, Y * (h - 0.78), arm + Z * 0.62, 0.075);
    if !w.nah {
        return w.brett(1., STROH * 0.7, V(0., h + 0.02, -0.12), V(0., h + 0.02, z), 0.03);
    }
    let punkt = |j: f32| kreis(j * 0.42) * 0.079 + Y * (0.34 + j * 0.052);
    for i in 0..52 {
        let (a, b) = (punkt(i as f32), punkt(i as f32 + 1.));
        w.tafel(0.4 + 0.003 * i as f32, Tuch, if i % 30 < 15 { STROH * 1.25 } else { OXID }, (a + b) * 0.5, (b - a) * 0.5, Y * 0.05);
    }
    w.kranz(0.75, Balken, STROH, Y * (h + 0.22), &[(0.1, 0.), (0.115, 0.05), (0.07, 0.12), (0., 0.19)], 9);
    // The wheels sit in the wood, the rope lies on them, comes down behind and is wound round a cleat.
    for p in [V(0., h - 0.03, z), V(0., h - 0.03, -0.12)] {
        w.rund(0.8, Balken, METALL, p - X * 0.055, p + X * 0.055, 0.05);
    }
    let klampe = V(0., 1.12, -0.115);
    w.brett(0.85, HOLZ * 0.8, klampe - Y * 0.11 - Z * 0.02, klampe + Y * 0.11 - Z * 0.02, 0.035);
    for (a, b) in [(V(0., h + 0.025, z), V(0., h + 0.025, -0.12)), (V(0., h + 0.02, -0.165), klampe - Z * 0.02)] {
        w.rund(1., Tuch, STROH * 0.75, a, b, 0.012);
    }
    for i in 0..4 {
        w.kranz(1., Tuch, STROH * 0.75, klampe - Y * (0.06 - 0.03 * i as f32), &[(0.03, 0.), (0.042, 0.012), (0.03, 0.024)], 7);
    }
}
/// Ripe straw. The cloth it is drawn with is dark of itself.
const REIF: V = V(1.95, 1.17, 0.35);
/// An ear of corn from `p`, grain by grain, with its awns. It trembles in the wind.
fn aehre(w: &mut Werk, f: f32, p: V, d: V, l: f32, c: V) {
    const FORM: [(f32, f32); 6] = [(0., 0.45), (0.14, 1.), (0.36, 0.72), (0.55, 1.), (0.78, 0.7), (1., 0.)];
    let quer = d.kreuz(if d.1.abs() > 0.7 { X } else { Y }).eins();
    let hoch = d.kreuz(quer);
    let aus = |k: f32| {
        let (s, c) = (k * TAU / 3.).sin_cos();
        quer * c + hoch * s
    };
    let r = l * 0.135;
    let punkt = |k: usize, (t, g): (f32, f32)| p + d * (l * t) + aus(k as f32) * (r * g);
    let kraft = 0.42 / l;
    w.wiegend(
        |q| (q - p).lang() * kraft,
        |w| {
            for k in 0..3 {
                let mitte = aus(k as f32 + 0.5);
                let rund = [aus(k as f32), aus(k as f32 + 1.)].map(|a| (a + mitte).eins());
                for (i, q) in FORM.windows(2).enumerate() {
                    let ton = c * if i % 2 == 0 { 0.8 } else { 1.1 };
                    let (a, b) = (punkt(k, q[0]), punkt(k + 1, q[0]));
                    if q[1].1 > 0. {
                        w.gebogen(f, Tuch, ton, &[a, b, punkt(k + 1, q[1]), punkt(k, q[1])], &[rund[0], rund[1], rund[1], rund[0]], 0.);
                    } else {
                        w.gebogen(f, Tuch, ton, &[a, b, p + d * l], &[rund[0], rund[1], mitte], 0.);
                    }
                }
                let (u, a) = (aus(k as f32 + 0.5), p + d * (l * (0.3 + 0.25 * k as f32)));
                let (b, s) = (a + (d + u * 0.3) * (l * 0.9), d.kreuz(u) * 0.003);
                w.flaeche(f, Tuch, c * 1.15, &[a - s, a + s, b]);
                w.flaeche(f, Tuch, c * 1.15, &[a + s, a - s, b]);
            }
        },
    );
}
/// A rope of straw along a bent line.
fn strohseil(w: &mut Werk, f: f32, punkte: &[V], r: f32) {
    let n = if w.nah { 7 } else { 4 };
    // Carried along from ring to ring, so that it does not twist where it turns from upright to level.
    let mut x = V(0.31, 0.47, 0.83).eins();
    let achsen: Vec<_> = (0..punkte.len())
        .map(|i| {
            let u = (punkte[(i + 1).min(punkte.len() - 1)] - punkte[i.saturating_sub(1)]).eins();
            x = (x - u * x.punkt(u)).eins();
            (x, u.kreuz(x))
        })
        .collect();
    let ring = |i: usize| {
        let (x, y) = achsen[i];
        move |k: usize| {
            let (s, c) = (k as f32 * TAU / n as f32).sin_cos();
            x * c + y * s
        }
    };
    for i in 0..punkte.len() - 1 {
        let (a, b, p, q) = (ring(i), ring(i + 1), punkte[i], punkte[i + 1]);
        for k in 0..n {
            let c = REIF * (if w.nah { 0.72 } else { 0.56 } + 0.12 * (k as f32 * 2.3 + i as f32).sin());
            let weich = [a(k + 1), b(k + 1), b(k), a(k)];
            w.gebogen(f, Tuch, c, &[p + a(k + 1) * r, q + b(k + 1) * r, q + b(k) * r, p + a(k) * r], if w.nah { &weich } else { &[] }, 0.);
        }
    }
}
/// A dahlia or an aster, two rows of petals round a yellow heart.
fn bluete(w: &mut Werk, f: f32, p: V, vorn: V, r: f32, c: V) {
    let quer = vorn.kreuz(if vorn.1.abs() > 0.7 { X } else { Y }).eins();
    let hoch = vorn.kreuz(quer);
    for (zahl, weit, tief, ton) in [(9, 1., 0.22, 0.85), (7, 0.62, 0.5, 1.15)] {
        for k in 0..zahl {
            let a = (k as f32 + weit) * TAU / zahl as f32;
            let d = quer * a.cos() + hoch * a.sin();
            let s = vorn.kreuz(d) * (r * 0.3 * weit);
            let mitte = p + d * (r * weit * 0.62) + vorn * (r * tief * 0.75);
            let blatt = [p + vorn * (r * 0.1), mitte - s, p + d * (r * weit) + vorn * (r * tief), mitte + s];
            let c = c * (ton * (1. + 0.1 * (k as f32 * 2.7).sin()));
            w.flaeche(f, Tuch, c, &blatt);
            w.flaeche(f, Tuch, c * 0.7, &[blatt[3], blatt[2], blatt[1], blatt[0]]);
        }
    }
    let rand = |k: i32| p + vorn * (r * 0.38) + (quer * (k as f32 * TAU / 6.).cos() + hoch * (k as f32 * TAU / 6.).sin()) * (r * 0.24);
    for k in 0..6 {
        w.flaeche(f, Tuch, V(1.25, 0.74, 0.1), &[p + vorn * (r * 0.58), rand(k), rand(k + 1)]);
    }
}
const DAHLIE: [V; 3] = [V(1.05, 0.09, 0.05), V(1.4, 0.5, 0.05), V(0.55, 0.16, 0.72)];
/// The crown itself: a hoop and four bows of ears that meet in a sheaf, with apples, the last flowers of the year and
/// ribbons. It stands on the ground here, as it is bound. The ribbons come last: they fall once it goes up.
pub fn erntekranz(w: &mut Werk) {
    let (o, r) = (Y * 0.1, 0.56);
    let n = if w.nah { 28 } else { 8 };
    let reif: Vec<V> = (0..=n).map(|i| o + kreis(TAU * i as f32 / n as f32) * r).collect();
    strohseil(w, 0.1, &reif, if w.nah { 0.034 } else { 0.085 });
    // The bows bulge like those of a real crown.
    let bogen = |k: usize, t: f32| {
        let (s, c) = (t * PI * 0.5).sin_cos();
        o + kreis(TAU * (k as f32 + 0.5) / 4.) * (r * (c.max(0.).powf(0.8) + 0.42 * (t * PI).sin() * (1. - 0.35 * t))) + Y * (0.8 * (0.35 * t + 0.65 * s))
    };
    let m = if w.nah { 9 } else { 5 };
    for k in 0..4 {
        let v: Vec<V> = (0..=m).map(|j| bogen(k, j as f32 / m as f32)).collect();
        strohseil(w, 0.15 + 0.06 * k as f32, &v, if w.nah { 0.028 } else { 0.065 });
    }
    let schlaufe = Y * KRONENSCHLAUFE;
    let oben = bogen(0, 1.);
    if !w.nah {
        w.kranz(0.5, Tuch, REIF * 0.75, oben - Y * 0.06, &[(0.05, 0.), (0.17, 0.2), (0., 0.24)], 5);
        for i in 0..8 {
            let a = kreis(TAU * (i as f32 + 0.25) / 8.);
            w.kranz(0.6, Tuch, DAHLIE[i % 2], o + a * (r + 0.08) - Y * 0.06, &[(0.11, 0.), (0., 0.17)], 3);
            let (oben, quer) = (o + a * r - Y * 0.4, kreis(TAU * (i as f32 + 0.25) / 8. + PI / 2.) * 0.05);
            let c = [OXID, LEINEN, BLAU, REIF * 0.9][i % 4];
            w.tafel(0.787, Tuch, c, oben, quer, Y * 0.36);
            w.tafel(0.787, Tuch, c, oben, -quer, Y * 0.36);
        }
        return;
    }
    let ton = |w: &mut Werk| REIF * w.los.zw(0.8, 1.2);
    for i in 0..90 {
        let a = TAU * i as f32 / 90.;
        let (aus, lang) = (kreis(a), kreis(a + PI / 2.));
        let q = [0.1f32, 1.3, -1.0, 2.4, -2.2][i % 5];
        let weg = aus * q.cos() + Y * q.sin();
        let (c, l) = (ton(w), w.los.zw(0.14, 0.18));
        aehre(w, 0.12, o + aus * r + weg * 0.032, (lang + weg * 0.45).eins(), l, c);
    }
    for i in 0..18 {
        let aus = kreis(TAU * (i as f32 + 0.5) / 18.);
        let (c, l) = (ton(w), w.los.zw(0.13, 0.18));
        aehre(w, 0.13, o + aus * r - Y * 0.03, (aus * 0.55 - Y * 0.4 + kreis(i as f32) * 0.25).eins(), l, c);
    }
    for k in 0..4 {
        for j in 0..34 {
            let t = (j as f32 + 0.2) / 35.;
            let (p, lang) = (bogen(k, t), (bogen(k, t + 0.03) - bogen(k, t)).eins());
            let quer = kreis(TAU * (k as f32 + 0.5) / 4. + PI / 2.);
            let aus = quer.kreuz(lang);
            let aus = if aus.punkt(p - Y * 0.3) < 0. { -aus } else { aus };
            let q = [0f32, 1.2, -1.2, 2.5, -2.5][j % 5];
            let weg = aus * q.cos() + quer * q.sin();
            let (c, l) = (ton(w), w.los.zw(0.12, 0.16));
            aehre(w, 0.17 + 0.06 * k as f32, p + weg * 0.026, (lang + weg * 0.42).eins(), l, c);
        }
    }
    // Where they meet a small sheaf stands up out of a red ribbon, and the loop for the rope.
    for i in 0..15 {
        let q = (i as f32 / 15.).sqrt();
        let weg = kreis(i as f32 * 2.4);
        let (c, l) = (ton(w), w.los.zw(0.14, 0.18));
        aehre(w, 0.45, oben + weg * (0.05 * q) - Y * 0.01, (Y + weg * (0.95 * q)).eins(), l, c);
    }
    w.kranz(0.5, Tuch, OXID, oben - Y * 0.055, &[(0.066, 0.), (0.08, 0.03), (0.066, 0.06)], 10);
    w.rund(0.5, Tuch, STROH * 0.75, oben, schlaufe, 0.012);
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let aus = kreis(a);
        bluete(w, 0.62, o + aus * (r + 0.055) + Y * 0.02, (aus + Y * 0.25).eins(), 0.1, DAHLIE[i % 2]);
        for s in [-1., 1.] {
            let d = kreis(a + s * 0.21);
            let vorn = (d + Y * 0.3 * s).eins();
            bluete(w, 0.65, o + d * (r + 0.05) + Y * (0.03 * s), vorn, 0.062, DAHLIE[2 - i % 2 * 2]);
            for h in [-0.8, 0.6] {
                let d = kreis(a + s * 0.12);
                w.laub(o + d * (r + 0.02) + Y * (0.05 * h), o + d * (r + 0.06) + Y * (0.11 * h), GRUEN * 0.9, 0.062);
            }
        }
        let d = kreis(a + PI / 4.);
        for s in [-1., 1.] {
            apfel(w, 0.7, o + kreis(a + PI / 4. + s * 0.09) * (r + 0.075), 0.045);
        }
        w.laub(o + d * (r + 0.03) + Y * 0.04, o + d * (r + 0.07) + Y * 0.08, GRUEN * 0.9, 0.055);
    }
    for i in 0..8 {
        let a = kreis(TAU * (i as f32 + 0.25) / 8.);
        let lang = w.los.zw(0.62, 0.86);
        band(w, i, o + a * r - Y * 0.05, a, lang, [OXID, LEINEN, BLAU, REIF * 0.9][i % 4]);
    }
}
/// What is laid down for thanks, pumpkins first. Sheaves, baskets and loaves are the goods of the village, see bild/src/aufbau.rs:
/// here they only stand for themselves from afar and in the shadow.
pub fn erntegaben(w: &mut Werk, saat: u64) {
    let s = if saat % 2 == 0 { 1. } else { -1. };
    if !w.nah {
        for (k, p) in [V(-0.3 * s, 0., -0.22), V(0.3 * s, 0., -0.3)].into_iter().enumerate() {
            w.kranz(0.2 + 0.2 * k as f32, Tuch, REIF * 0.72, p, &[(0.24, 0.), (0.15, 0.42), (0.2, 0.62)], 6);
            w.kranz(0.2 + 0.2 * k as f32, Tuch, REIF * 0.5, p + Y * 0.6, &[(0.2, 0.), (0.29, 0.2), (0., 0.26)], 6);
        }
        w.kranz(0.9, Balken, STROH * 0.75, V(0.42 * s, 0., 0.22), &[(0.2, 0.), (0.24, 0.24), (0., 0.26)], 6);
    }
    for (f, p, r, c) in [(0.6, V(-0.38, 0., 0.26), 0.215, V(1.5, 0.5, 0.05)), (0.8, V(-0.1, 0., 0.5), 0.14, V(1.6, 0.85, 0.12)), (1., V(-0.6, 0., 0.02), 0.12, V(0.62, 0.62, 0.16))]
    {
        spuren::kuerbis(w, f, V(p.0 * s, p.1, p.2), r, c);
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
/// Its ashes in the basket they are carried away in, measured from the handle like the basket itself.
pub fn korbasche() -> Bau {
    modell([0.4, 0.4], Los(5), |w, _| {
        let mitte = X * 0.18;
        w.kranz(1., Erde, crate::lager::KALT * 1.5, mitte, &[(0.158, 0.012), (0.1, 0.05), (0.04, 0.068), (0., 0.07)], 12);
        for i in 0..9 {
            let (d, r) = (i as f32 * 2.399, 0.014 * (i as f32 + 1.).sqrt());
            let p = mitte + kreis(d) * (r * 3.) + Y * (0.068 - r * 1.1);
            w.kranz(1., Erde, crate::lager::KOHLE * 1.5, p, &[(0.016, -0.01), (0.013, 0.012), (0., 0.016)], 5);
        }
    })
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
