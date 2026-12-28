use crate::netz::{Netz, Stelle};
use godot::prelude::*;
use regeln::Zufall;
use std::f32::consts::TAU;

pub fn radial(a: f32) -> Vector3 {
    Vector3::new(a.sin(), 0., a.cos())
}

/// Where a plant sits on the sheet of sixteen.
pub mod feld {
    pub const LAUB: usize = 0;
    pub const BIRKE: usize = 2;
    pub const BUSCH: usize = 3;
    pub const FICHTE: usize = 4;
    pub const KIEFER: usize = 6;
    pub const FARN: usize = 7;
    pub const GRAS: usize = 8;
    pub const RISPEN: usize = 9;
    pub const WEISS: usize = 10;
    pub const GELB: usize = 11;
    pub const MOHN: usize = 12;
    pub const AEHREN: usize = 13;
    pub const SCHILF: usize = 14;
    pub const SEEROSE: usize = 15;
}
/// The painted part of every field of `blatt.png`: left, bottom, right, top. A third to a half of a field is air,
/// and the chip would work on every point of it. After a new picture: alpha above 12, with a margin for its small versions.
#[rustfmt::skip]
pub const BEMALT: [[f32; 4]; 16] = [
    [-0.46, -0.44, 0.46, 0.38],
    [-0.42, -0.46, 0.48, 0.39],
    [-0.40, -0.46, 0.48, 0.43],
    [-0.42, -0.37, 0.41, 0.41],
    [-0.41, -0.50, 0.42, 0.47],
    [-0.41, -0.47, 0.41, 0.49],
    [-0.36, -0.28, 0.43, 0.34],
    [-0.50, -0.50, 0.50, 0.30],
    [-0.35, -0.50, 0.40, 0.22],
    [-0.46, -0.50, 0.37, 0.31],
    [-0.45, -0.50, 0.40, 0.23],
    [-0.44, -0.50, 0.43, 0.21],
    [-0.44, -0.50, 0.50, 0.19],
    [-0.50, -0.50, 0.50, 0.44],
    [-0.34, -0.50, 0.41, 0.32],
    [-0.43, -0.42, 0.49, 0.39],
];
// x and y run from -0.5 to 0.5 with y upwards.
fn uv(feld: usize, x: f32, y: f32) -> Vector2 {
    Vector2::new(((feld % 4) as f32 + 0.5 + x * 0.99) * 0.25, ((feld / 4) as f32 + 0.5 - y * 0.99) * 0.25)
}

/// A flat card. The normal decides how it is lit, not where it faces.
pub fn karte(n: &mut Netz, art: usize, mitte: Vector3, quer: Vector3, hoch: Vector3, normal: Vector3, ton: Color) {
    let mut i = 0;
    let [l, u, r, o] = BEMALT[art];
    for (x, y) in [(l, u), (r, u), (r, o), (l, o)] {
        let f = normal + quer.normalized() * x * 0.5;
        i = n.punkt(mitte + quer * x + hoch * y, f.normalized(), ton, uv(art, x, y));
    }
    n.viereck(i - 3, i - 2, i - 1, i);
}

/// A tuft of foliage that turns to the eye. It is lit as a piece of the round crown it sits on.
pub fn busch(n: &mut Netz, art: usize, mitte: Vector3, normal: Vector3, gross: f32, roll: f32, ton: Color) {
    streif(n, art, mitte, normal, gross, roll, ton, 1.);
}
/// Only the middle of one, of this share of its width.
#[allow(clippy::too_many_arguments)]
fn streif(n: &mut Netz, art: usize, mitte: Vector3, normal: Vector3, gross: f32, roll: f32, ton: Color, anteil: f32) {
    let (s, c) = roll.sin_cos();
    let mut i = 0;
    let [l, u, r, o] = BEMALT[art];
    let (l, r) = (l * anteil, r * anteil);
    for (x, y) in [(l, o), (r, o), (r, u), (l, u)] {
        let ecke = Vector2::new(x * c - y * s, x * s + y * c) * gross;
        i = n.ecke(mitte, normal, ton, uv(art, x, y), ecke);
    }
    n.viereck(i - 3, i - 2, i - 1, i);
}

fn dunkler(c: Color, k: f32) -> Color {
    Color::from_rgba(c.r * k, c.g * k, c.b * k, c.a)
}

/// How a crown is hung with leaves.
#[derive(Clone, Copy, PartialEq)]
pub enum Dichte {
    /// Every tuft of its shell opens into two smaller ones as one comes near.
    Geteilt,
    Ganz,
    /// Whole, and ready to become the next as one goes far off.
    Ferner,
    /// The first of the tufts alone, grown over the places of the others, and ready to become the last.
    Wenige,
    /// The very first alone.
    Zuletzt,
}
/// How many tufts are left of a crown from far off, and how much bigger they are. They stay where they are: the shader tells one from the
/// other by its place, and each has its own colour in autumn. GROSS also stands in baum.gdshaderinc.
const BLEIBT: usize = 32;
pub const GROSS: f32 = 1.75;
/// And what is left of these from across the land, without the dark ones in the middle, and how much bigger than that.
const ZULETZT: usize = 9;
pub const RIESIG: f32 = 1.75;
/// How big the two halves of a tuft are against the whole, the same number as in baum.gdshaderinc.
pub const TEIL: f32 = 0.76;
/// A crown of round clouds, each a shell of tufts around a dark heart. With [`Dichte::Geteilt`] every tuft of the shell
/// opens into two smaller ones from close by. They stay within its outline, so it is the same crown with finer leaves.
#[allow(clippy::too_many_arguments)]
pub fn krone(n: &mut Netz, art: usize, ballen: &[(Vector3, Vector3)], anzahl: usize, gross: f32, ton: Color, z: &mut Zufall, dichte: Dichte) {
    let mitte = ballen.iter().fold(Vector3::ZERO, |a, b| a + b.0) / ballen.len() as f32;
    let weit = ballen.iter().map(|(p, r)| (*p - mitte).length() + r.x).fold(0.1, f32::max);
    let hoch = ballen.iter().map(|(p, r)| p.y + r.y).fold(f32::MIN, f32::max);
    let tief = ballen.iter().map(|(p, r)| p.y - r.y).fold(f32::MAX, f32::min);
    let ab = n.kanten();
    for (i, (p, r)) in ballen.iter().enumerate() {
        let o = Vector3::new(z.zwischen(-0.3, 0.3), 0.06, z.zwischen(-0.3, 0.3)) * *r;
        let mut kern = Netz::default();
        busch(&mut kern, art + i % 2 * usize::from(art == feld::LAUB), *p + o, Vector3::UP, r.x * 1.95, z.zwischen(-0.6, 0.6), dunkler(ton, 0.46));
        match dichte {
            Dichte::Wenige => n.weicht(&kern, Stelle::Weiter),
            Dichte::Zuletzt => (),
            _ => n.dazu(kern),
        }
    }
    let innen = n.kanten();
    let mut k = 0;
    let mut wurf = 0;
    while k < anzahl && wurf < anzahl * 6 {
        wurf += 1;
        let (p, r) = ballen[wurf % ballen.len()];
        let y = z.zwischen(-0.72, 1.);
        let d = radial(z.zahl() * TAU) * (1. - y * y).sqrt() + Vector3::UP * y;
        let q = p + d * r * z.zwischen(0.72, 0.98);
        // What lies inside a neighbour is not seen.
        if ballen.iter().any(|(o, s)| (o.distance_to(p) > 0.01) && ((q - *o) / (*s * 0.74)).length() < 1.) {
            continue;
        }
        k += 1;
        let aussen = (q - mitte) / weit;
        let hoehe = (q.y - tief) / (hoch - tief);
        let normal = (d * 0.62 + aussen * 0.55 + Vector3::UP * 0.12).normalized();
        let hell = (0.50 + 0.34 * hoehe + 0.24 * aussen.length().min(1.)) * (0.90 + 0.16 * d.y) * z.zwischen(0.88, 1.12);
        let f = Color::from_rgba(ton.r * hell * z.zwischen(0.94, 1.10), ton.g * hell, ton.b * hell, ton.a);
        let feld = if art == feld::LAUB { wurf / 7 % 2 } else { art };
        let (gross, roll) = (gross * z.zwischen(0.78, 1.22), z.zwischen(-0.55, 0.55) + d.x * 0.3);
        let so_gross = |k: f32| {
            let mut n = Netz::default();
            busch(&mut n, feld, q, normal, gross * k, roll, f);
            n
        };
        match dichte {
            Dichte::Geteilt => (),
            Dichte::Ganz => {
                busch(n, feld, q, normal, gross, roll, f);
                continue;
            }
            Dichte::Wenige => {
                let g = so_gross(GROSS);
                match k {
                    ..=ZULETZT => n.wandel(&g, &g, Stelle::Weiter, false),
                    ..=BLEIBT => n.weicht(&g, Stelle::Weiter),
                    _ => (),
                }
                continue;
            }
            Dichte::Zuletzt => {
                if k <= ZULETZT {
                    n.dazu(so_gross(GROSS * RIESIG));
                }
                continue;
            }
            Dichte::Ferner => {
                let g = so_gross(1.);
                if k <= BLEIBT {
                    n.wandel(&g, &g, Stelle::Weit, false)
                } else {
                    n.weicht(&g, Stelle::Weit)
                }
                continue;
            }
        }
        let quer = normal.cross(if normal.y.abs() < 0.9 { Vector3::UP } else { Vector3::RIGHT }).normalized();
        let (s, c) = (k as f32 * 2.4).sin_cos();
        let weg = (quer * c + normal.cross(quer) * s) * gross * (1. - TEIL) * 0.8;
        for (seite, heller) in [(1., 1.07), (-1., 0.95)] {
            let [mut ganz, mut halb] = [Netz::default(), Netz::default()];
            busch(&mut ganz, feld, q, normal, gross, roll, f);
            busch(&mut halb, feld, q + weg * seite, normal, gross, roll, dunkler(f, heller));
            n.wandel(&ganz, &halb, Stelle::Nah, seite < 0.);
        }
    }
    n.von_oben(ab, innen);
}

/// So many directions a bough of a spruce can have in its number: the shader lays it flat by that once the axe has been there.
pub const RICHTUNGEN: f32 = 64.;
/// A bough: root, bend and tip. UV2 lets it draw back to the trunk as one piece.
struct Zweig {
    fuss: Vector3,
    aus: Vector3,
    lang: f32,
    breit: f32,
    steigt: f32,
    kippt: f32,
    ton: Color,
    /// How wide the card is at root, bend and tip. The same all along it can be drawn straight in one piece.
    zuschnitt: [f32; 3],
    /// 1 as it hangs, 0 straight from root to tip.
    biegt: f32,
}
/// `nummer`: 0 to 1, by which the shader tells them apart, and in front of it where it points. `stuecke`: 2 with the bend, 1 for a straight one.
fn zweig(n: &mut Netz, w: &Zweig, nummer: f32, stuecke: usize) {
    let y = Vector3::UP;
    let quer = (w.aus.cross(y) * w.kippt.cos() + y * w.kippt.sin()).normalized();
    let normal = (y * 0.85 + w.aus * 0.55).normalized();
    let wohin = (w.aus.x.atan2(w.aus.z).rem_euclid(TAU) / TAU * RICHTUNGEN) as i32 as f32;
    let los = Vector2::new(11. + wohin + nummer.min(0.999), w.fuss.y);
    let mut i = 0;
    // Hangs under its own weight, the young end looks up again.
    let [a, b, c] = w.zuschnitt;
    let ende = w.steigt * 1.25 - 0.08;
    for (t, h, k, breit) in [(0., 0., 0.40, a), (0.52, ende + (w.steigt - 0.16 - ende) * w.biegt, 0.81, b), (1., ende, 1.18, c)] {
        if stuecke == 1 && t == 0.52 {
            continue;
        }
        let p = w.fuss + (w.aus * t + y * h * t.max(0.01)) * w.lang;
        for x in [-0.5, 0.5] {
            let f = (normal + quer * x * 0.7).normalized();
            let c = Color::from_rgba(w.ton.r * k * (0.9 + 0.22 * t), w.ton.g * k, w.ton.b * k * (1.1 - 0.35 * t), w.ton.a);
            i = n.ecke(p + quer * x * w.breit * breit, f, c, uv(feld::FICHTE, x * breit, t - 0.5), los);
        }
        if t > 0. {
            n.viereck(i - 3, i - 2, i, i - 1);
        }
    }
}

pub fn ast(n: &mut Netz, von: Vector3, bis: Vector3, r: f32, s: f32, e: usize, c: Color) {
    rohr(n, &[(von, r), (bis, s)], e, c);
}
/// A bough in one piece: the rings stand across the bend, so nothing gapes where it turns.
pub fn rohr(n: &mut Netz, weg: &[(Vector3, f32)], e: usize, c: Color) {
    rohr_bunt(n, weg, e, |_| c);
}
/// The same with a colour for every ring.
fn rohr_bunt(n: &mut Netz, weg: &[(Vector3, f32)], e: usize, farbe: impl Fn(usize) -> Color) {
    let richtung = |i: usize| (weg[(i + 1).min(weg.len() - 1)].0 - weg[i.saturating_sub(1)].0).normalized();
    // From end to end, so that a bent one and a straight one between the same two points begin with the same corner (`wandel`).
    let achse = (weg[weg.len() - 1].0 - weg[0].0).normalized();
    let mut x = achse.cross(if achse.x.abs() < 0.8 { Vector3::RIGHT } else { Vector3::UP }).normalized();
    let mut lang = 0.;
    for (i, &(p, r)) in weg.iter().enumerate() {
        let achse = richtung(i);
        x = (x - achse * achse.dot(x)).normalized();
        let z = achse.cross(x);
        lang += if i > 0 { (p - weg[i - 1].0).length() } else { p.y };
        for j in 0..=e {
            let a = j as f32 / e as f32;
            let (u, v) = (a * TAU).sin_cos();
            let d = x * u + z * v;
            let k = n.punkt(p + d * r, d, farbe(i), Vector2::new(-1. - a, lang * 0.43));
            if i > 0 && j > 0 {
                let u = k - e as i32 - 1;
                n.viereck(u - 1, u, k, k - 1);
            }
        }
    }
}
fn bogen(p: &[(Vector3, f32)], i: usize, t: f32) -> (Vector3, f32) {
    let g = |k: isize| p[(i as isize + k).clamp(0, p.len() as isize - 1) as usize];
    let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
    let ort = (b.0 * 2. + (c.0 - a.0) * t + (a.0 * 2. - b.0 * 5. + c.0 * 4. - d.0) * t * t + (b.0 * 3. - a.0 - c.0 * 3. + d.0) * t * t * t) * 0.5;
    (ort, b.1 + (c.1 - b.1) * t)
}
/// The trunk of a dead tree along `weg`, its bark in flat furrows, for a pipe it never is. Both ends show the wood: at the first it was sawn
/// or runs into something else, at the last it tore, with splinters `zacken` times as long. A standing one has moss at its foot.
fn rumpf(n: &mut Netz, weg: &[(Vector3, f32)], rinde: Color, zacken: f32, steht: bool) {
    let (e, zuletzt) = (12, weg.len() - 1);
    let hell = Color::from_rgb(0.60, 0.42, 0.23);
    let gruen = Color::from_rgb(0.098, 0.140, 0.028);
    let mut rand = [vec![], vec![]];
    let mut lang = 0.;
    let achse = |i: usize| (weg[(i + 1).min(zuletzt)].0 - weg[i.saturating_sub(1)].0).normalized();
    for (i, &(p, r)) in weg.iter().enumerate() {
        let quer = achse(i).cross(if steht { Vector3::BACK } else { Vector3::UP }).normalized();
        let auf = quer.cross(achse(i));
        lang += if i > 0 { p.distance_to(weg[i - 1].0) } else { 0. };
        for j in 0..=e {
            let a = (j % e) as f32 / e as f32 * TAU;
            let d = auf * a.cos() + quer * a.sin();
            let beule = 1. + 0.055 * (a * 3. + 0.7).sin() + 0.045 * (a * 5. + i as f32 * 0.8).sin();
            let zacke = if i == 0 {
                -0.05 * (a * 2.).sin()
            } else if i == zuletzt {
                zacken * (0.10 * (a * 4. + 1.).sin() + 0.06 * (a * 7.).cos())
            } else {
                0.
            };
            let fleck = 0.5 * (i as f32 * 1.9 + a * 2.).sin();
            let (moos, k) = if steht {
                (smooth(0.75, 0., p.y - 0.3 * fleck) * 0.9, 1. - 0.45 * smooth(0.4, 0., p.y))
            } else {
                (smooth(0.05, 1.05, d.y + fleck), 1. - 0.40 * smooth(0.1, -0.7, d.y))
            };
            let f = rinde.lerp(gruen, moos as f64);
            let ort = p + d * r * beule + achse(i) * zacke;
            // The shader lays the bark along a lying one; a standing one brings its own length, and says so in the alpha.
            let q = n.punkt(ort, d, Color::from_rgba(f.r * k, f.g * k, f.b * k, if steht { 0.4 } else { 1. }), Vector2::new(-1. - j as f32 / e as f32 * 2., lang * 0.48));
            if i > 0 && j > 0 {
                let u = q - e as i32 - 1;
                n.viereck(u - 1, q - 1, q, u);
            }
            if i == 0 || i == zuletzt {
                rand[(i > 0) as usize].push(ort);
            }
        }
    }
    for (k, r) in rand.iter().enumerate() {
        let auf = if k == 0 { -achse(0) } else { achse(zuletzt) };
        let mitte = weg[k * zuletzt].0 - auf * if k == 0 { 0. } else { 0.09 * zacken };
        let m = n.punkt(mitte, auf, Color::from_rgb(hell.r * 0.6, hell.g * 0.55, hell.b * 0.5), Vector2::new(-9., 0.));
        for (j, &p) in r.iter().enumerate() {
            let q = n.punkt(p, auf, hell, Vector2::new(-8., 0.));
            if j > 0 {
                if k == 0 { n.dreieck(m, q - 1, q) } else { n.dreieck(m, q, q - 1) }
            }
        }
    }
}
/// A bough that broke: out of the trunk with a collar, once bent, its end torn.
fn stummel(n: &mut Netz, von: Vector3, knie: Vector3, bis: Vector3, r: f32) {
    rohr(n, &[(von, r * 1.7), (von.lerp(knie, 0.4), r * 1.02), (knie, r * 0.88), (bis, r * 0.60), (bis + (bis - knie) * 0.10, 0.012)], 7, Color::from_rgb(0.215, 0.150, 0.098));
}
/// Shelf fungus: a small tongue out of the bark.
fn schwamm(n: &mut Netz, fuss: Vector3, raus: Vector3, gross: f32) {
    let y = Vector3::UP;
    let quer = y.cross(raus);
    let k = n.punkt(fuss + y * 0.02, y, Color::from_rgb(0.42, 0.24, 0.12), Vector2::new(-8., 0.));
    for j in 0..=6 {
        let (s, c) = (j as f32 / 6. * std::f32::consts::PI).sin_cos();
        let q = n.punkt(fuss + quer * c * gross + raus * s * gross * 0.95, (y + raus * s * 0.5).normalized(), Color::from_rgb(0.62, 0.40, 0.19), Vector2::new(-8., 0.));
        if j > 0 {
            n.dreieck(k, q - 1, q);
        }
    }
}
/// What lies about in the old wood, each along x and about three metres long. Another kind is one more line here, `saat.rs` strews them all alike.
pub const TOTHOLZ: [fn(&mut Netz); 3] = [bruchholz, windwurf, strunk];
/// A windfall: one lying trunk with a splintered end, snapped boughs, moss where the rain stays and shelf fungus.
fn bruchholz(n: &mut Netz) {
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let mut w = Zufall(0x9b17);
    // Thick at the root, sunk a little into the leaves, slightly bent.
    let weg = [
        (-1.62, 0.12, 0.02, 0.215),
        (-1.30, 0.125, 0.0, 0.188),
        (-0.7, 0.13, -0.035, 0.174),
        (-0.05, 0.125, -0.03, 0.163),
        (0.6, 0.11, 0.03, 0.142),
        (1.12, 0.10, 0.09, 0.122),
        (1.34, 0.105, 0.125, 0.112),
    ]
    .map(|(a, h, q, r)| (x * a + y * h + z * q, r));
    rumpf(n, &weg, Color::from_rgb(0.30, 0.21, 0.135), 1., false);
    for (von, knie, bis, r) in [
        (Vector3::new(-0.52, 0.17, 0.02), Vector3::new(-0.42, 0.40, 0.11), Vector3::new(-0.20, 0.60, 0.17), 0.066),
        (Vector3::new(0.28, 0.12, -0.03), Vector3::new(0.44, 0.17, -0.28), Vector3::new(0.72, 0.12, -0.56), 0.055),
        (Vector3::new(0.86, 0.13, 0.08), Vector3::new(0.95, 0.27, 0.13), Vector3::new(1.10, 0.36, 0.13), 0.040),
    ] {
        stummel(n, von, knie, bis, r);
    }
    // On the shady flank.
    for i in 0..5 {
        let a = -1.02 + i as f32 * 0.115 + w.zwischen(-0.02, 0.02);
        let gross = w.zwischen(0.055, 0.10);
        schwamm(n, Vector3::new(a, 0.135 + if i % 2 == 0 { 0.045 } else { -0.03 }, 0.135), z, gross);
    }
}
/// A spruce the storm threw over with its roots: the plate of earth stands on edge, the trunk leans down from it and broke further out.
fn windwurf(n: &mut Netz) {
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let mut w = Zufall(0x3c51);
    let weg = [(-1.36, 0.46, 0., 0.200), (-0.9, 0.38, 0.02, 0.172), (-0.2, 0.29, 0.03, 0.155), (0.5, 0.20, 0.0, 0.140), (1.1, 0.13, -0.05, 0.122), (1.52, 0.10, -0.09, 0.110)]
        .map(|(a, h, q, r)| (x * a + y * h + z * q, r));
    rumpf(n, &weg, Color::from_rgb(0.33, 0.205, 0.140), 1.6, false);
    for i in 0..7 {
        let (a, h) = (-0.75 + i as f32 * 0.29, i as f32 * 2.1 - 1.1);
        let fuss = weg[0].0.lerp(weg[5].0, (a + 1.36) / 2.88);
        let d = (y * h.cos() + z * h.sin() + x * 0.35).normalized();
        if d.y > -0.3 {
            stummel(n, fuss + d * 0.08, fuss + d * 0.27, fuss + d * w.zwischen(0.36, 0.55) + x * 0.05, 0.026);
        }
    }
    // The plate: ragged, earth in front, moss and needles on what was the ground behind it.
    let mitte = Vector3::new(-1.42, 0.40, 0.);
    let e = 16;
    let weit: Vec<f32> = (0..e).map(|_| w.zwischen(0.56, 0.88)).collect();
    // Along x, how wide and how much the colour is that of the forest floor.
    let ringe = [(-0.26, 0.0, 0.), (-0.22, 0.42, 0.), (-0.10, 0.84, 0.), (0.02, 1., 0.35), (0.12, 0.80, 1.), (0.20, 0.50, 1.), (0.36, 0.26, 0.6)];
    for (i, (a, r, wald)) in ringe.into_iter().enumerate() {
        let mut zuerst = (1., 0.);
        for j in 0..=e {
            let (s, c) = (j as f32 / e as f32 * TAU).sin_cos();
            let d = y * c + z * s;
            let normal = (d * (r * 0.9 + 0.1 * r) + x * (a * 6f32).clamp(-1.3, 0.7)).normalized();
            let klumpen = if i > 0 { w.zwischen(-0.055, 0.055) } else { 0. };
            let hell = w.zwischen(0.72, 1.28) * (1. - 0.35 * smooth(0.2, -0.5, d.y * r));
            let f = Color::from_rgb(0.185, 0.115, 0.070).lerp(Color::from_rgb(0.105, 0.120, 0.040), wald);
            // Earth, so the shader takes no bark for it. The two ends of a ring are one corner.
            let (hell, klumpen) = if j == e { zuerst } else { (hell, klumpen) };
            if j == 0 {
                zuerst = (hell, klumpen);
            }
            n.punkt(mitte + x * (a + klumpen) + d * weit[j % e] * r, normal, Color::from_rgba(f.r * hell, f.g * hell, f.b * hell, 0.4), Vector2::new(-30. - s * r, c * r));
        }
        if i > 0 {
            let b = n.punkte() as i32 - (e as i32 + 1);
            for j in 1..=e as i32 {
                n.viereck(b - e as i32 - 1 + j - 1, b + j - 1, b + j, b - e as i32 - 1 + j);
            }
        }
    }
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let d = y * a.cos() + z * a.sin();
        if d.y < -0.45 {
            continue;
        }
        let r = w.zwischen(0.028, 0.058);
        let lang = w.zwischen(0.95, 1.22);
        let krumm = d.cross(x) * w.zwischen(-0.22, 0.22);
        let vorn = mitte - x * 0.15;
        rohr(
            n,
            &[
                (vorn + d * 0.10, r * 1.2),
                (vorn + d * 0.42 - x * 0.05, r),
                (vorn + d * 0.76 + krumm * 0.6 - x * 0.02, r * 0.62),
                (vorn + d * lang + krumm - x * w.zwischen(-0.05, 0.16), 0.008),
            ],
            5,
            Color::from_rgb(0.27, 0.165, 0.105),
        );
    }
}
/// A dead trunk that still stands, broken off at the height of a man, and beside it the piece that came down.
fn strunk(n: &mut Netz) {
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let grau = Color::from_rgb(0.315, 0.262, 0.205);
    let ab = x * -1.05;
    let weg = [(-0.25, 0.44, 0.), (0.0, 0.36, 0.), (0.16, 0.285, 0.), (0.5, 0.25, 0.01), (1.0, 0.235, 0.03), (1.45, 0.225, 0.06), (1.62, 0.215, 0.07)]
        .map(|(h, r, q)| (ab + y * h + z * q, r));
    rumpf(n, &weg, grau, 2.6, true);
    stummel(n, ab + Vector3::new(0.12, 0.95, 0.12), ab + Vector3::new(0.30, 1.06, 0.30), ab + Vector3::new(0.42, 1.24, 0.42), 0.040);
    stummel(n, ab + Vector3::new(-0.14, 1.22, -0.08), ab + Vector3::new(-0.36, 1.29, -0.20), ab + Vector3::new(-0.50, 1.40, -0.24), 0.034);
    for (a, h, gross) in [(0.5f32, 0.62, 0.11), (0.9, 0.78, 0.085), (0.3, 0.92, 0.07), (2.9, 0.55, 0.09)] {
        let d = radial(a);
        schwamm(n, ab + y * h + d * 0.225, d, gross);
    }
    let liegt = [(-0.42, 0.13, 0.36, 0.150), (0.1, 0.115, 0.30, 0.155), (0.7, 0.10, 0.20, 0.135), (1.2, 0.085, 0.16, 0.112), (1.55, 0.08, 0.15, 0.095)]
        .map(|(a, h, q, r)| (x * a + y * h + z * q, r));
    rumpf(n, &liegt, grau, 1.4, false);
    stummel(n, Vector3::new(0.35, 0.17, 0.26), Vector3::new(0.50, 0.33, 0.36), Vector3::new(0.68, 0.46, 0.42), 0.042);
    stummel(n, Vector3::new(0.9, 0.11, 0.16), Vector3::new(1.05, 0.12, -0.02), Vector3::new(1.28, 0.10, -0.22), 0.034);
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// How high the axe cuts. What lies below stays behind when the tree falls.
pub const SCHNITT: f32 = 0.52;
/// The foot of a trunk: it widens into five roots, which creep into the grass. One skin, no pieces.
/// Gives the directions of its upper ring, which has half as many corners, and the height of that ring.
pub fn wurzelfuss(n: &mut Netz, r: f32, nah: usize, holz: Color, tief: f32, saat: usize, stumpf: bool) -> (Vec<f32>, f32) {
    let mut z = Zufall(0x77a1 + saat as u64 * 9176);
    let y = Vector3::UP;
    let oben = if stumpf { SCHNITT } else { SCHNITT + 2.4 * r };
    let teile = if nah == 0 { 4 } else { 2 };
    let dreh = z.zahl() * TAU;
    let wurzeln: Vec<(f32, f32)> = (0..5).map(|i| (dreh + (i as f32 + z.zwischen(-0.17, 0.17)) * TAU / 5., z.zwischen(0.62, 1.12))).collect();
    // Per corner: direction, how much of the root it carries (1 its back, 0 the hollow), and the length of the root.
    let mut ecken: Vec<(f32, f32, f32, f32)> = vec![];
    for i in 0..5 {
        let (a, l) = wurzeln[i];
        let (b, m) = if i < 4 { wurzeln[i + 1] } else { (wurzeln[0].0 + TAU, wurzeln[0].1) };
        ecken.push((a, 1., l, 0.));
        if teile == 4 {
            ecken.push((a, 0.5, l, 0.27));
        }
        ecken.push(((a + b) * 0.5, 0., 1., 0.));
        if teile == 4 {
            ecken.push((b, 0.5, m, -0.27));
        }
    }
    let m = ecken.len();
    let mitte = SCHNITT + (oben - SCHNITT) * 0.42;
    let hoehen: Vec<f32> = match (nah, stumpf) {
        (0, false) => vec![-1., 0., (0.40 * r).min(0.2), SCHNITT, mitte, oben],
        (0, true) => vec![-1., 0., (0.40 * r).min(0.2), SCHNITT],
        (_, false) => vec![-1., (0.40 * r).min(0.2), SCHNITT, oben],
        _ => vec![-1., (0.40 * r).min(0.2), SCHNITT],
    };
    let dick = |h: f32| r * (1.20 - 0.14 * (h / oben).clamp(0., 1.));
    let reihen: Vec<Vec<Vector3>> = hoehen
        .iter()
        .enumerate()
        .map(|(k, &h)| {
            let mut ring: Vec<Vector3> = ecken
                .iter()
                .map(|&(a, teil, l, seit)| {
                    let (weit, hoch, eng) = match k {
                        // The tips go under, also where the ground falls away.
                        0 => (1.10 + [0., 1.55, 3.10][(teil * 2.) as usize] * l, -0.55 * r - 0.08, 0.26),
                        1 if nah == 0 => (1.14 + [0., 0.80, 1.55][(teil * 2.) as usize] * l, r * [-0.10, -0.04, 0.17][(teil * 2.) as usize], 0.50),
                        _ => {
                            let mehr = 1.12 * (-(h / r - 0.25) / 0.72).exp() * [0.10, 0.50, 1.][(teil * 2.) as usize] * (0.45 + 0.55 * l);
                            (dick(h) / r + mehr, h, 1.)
                        }
                    };
                    radial(a + seit * eng) * r * weit + y * hoch
                })
                .collect();
            if !stumpf && k + 1 == hoehen.len() {
                ring = ecken.iter().map(|e| radial(e.0 + e.3) * dick(h) + y * h).collect();
                for i in (1..m).step_by(2) {
                    ring[i] = (ring[i - 1] + ring[(i + 1) % m]) * 0.5;
                }
            }
            ring
        })
        .collect();
    let zuletzt = reihen.len() - 1;
    // Below the cut the skin stays with the stump, so the ring there exists twice.
    let grenze = hoehen.iter().position(|&h| h == SCHNITT).unwrap();
    for (von, bis) in [(0, grenze), (grenze, zuletzt)] {
        for k in von..=bis {
            if von == bis {
                break;
            }
            for j in 0..=m {
                let i = j % m;
                let p = reihen[k][i];
                let um = reihen[k][(i + 1) % m] - reihen[k][(i + m - 1) % m];
                let auf = reihen[(k + 1).min(zuletzt)][i] - reihen[k.saturating_sub(1)][i];
                let normal = if !stumpf && k == zuletzt { Vector3::new(p.x, 0., p.z).normalized() } else { um.cross(auf).normalized() };
                let teil = ecken[i].1;
                // Dark and damp at the ground, darkest in the hollows between the roots.
                let hell = tief + (1. - tief) * (p.y / SCHNITT).clamp(0., 1.);
                let hell = hell * (1. - 0.34 * (1. - teil) * (1. - (p.y / (SCHNITT * 1.6)).clamp(0., 1.)));
                // Moss on one side, thickest where it stays wet.
                let moos = ((ecken[i].0 - dreh).cos() * 0.8 + 0.1).clamp(0., 1.) * (1. - p.y / (oben * 0.9)).clamp(0., 1.) * (0.45 + 0.3 * teil);
                // An old birch has a black and furrowed foot, white it is only further up.
                let borke = if holz.r > 1. { 0.10 + 0.90 * smooth(0.0, 0.85, p.y - 0.14 * teil) } else { hell };
                let ton = |a: f32, b: f32| (a + (b - a) * moos) * if holz.r > 1. { borke } else { hell };
                let c = Color::from_rgba(ton(holz.r, 0.17), ton(holz.g, 0.25), ton(holz.b, 0.055), if von == 0 && !stumpf { 0.8 } else { holz.a });
                let aussen = Vector3::new(p.x, 0., p.z).length();
                let q = n.punkt(p, normal, c, Vector2::new(-1. - j as f32 / m as f32, (p.y - (aussen - r * 1.2).max(0.)) * 0.43));
                if k > von && j > 0 {
                    let u = q - m as i32 - 1;
                    n.viereck(u - 1, q - 1, q, u);
                }
            }
        }
    }
    // The cut itself: the stump shows it from above, the felled trunk from below.
    if nah == 0 {
        let auf = if stumpf { Vector3::UP } else { Vector3::DOWN };
        let mitte = Vector3::UP * SCHNITT;
        let frisch = Color::from_rgb(0.70, 0.46, 0.22);
        // The rings are drawn for a trunk as thick as that of the stump.
        let ringe = 0.29 / r;
        let k = n.punkt(mitte, auf, frisch, Vector2::new(-4., 0.));
        for j in 0..=m {
            let p = reihen[grenze][j % m];
            let q = n.punkt(p, auf, frisch, Vector2::new(-4. + p.x * ringe, p.z * ringe));
            if j > 0 {
                if stumpf { n.dreieck(k, q, q - 1) } else { n.dreieck(k, q - 1, q) }
            }
        }
    }
    (ecken.iter().step_by(2).map(|e| e.0).collect(), oben)
}
/// Half the thickness of each kind of trunk, and which way it leans off its foot.
const DICK: [f32; 6] = [0.34, 0.46, 0.19, 0.24, 0.22, 0.17];
fn neigung(z: &mut Zufall, art: usize) -> Vector3 {
    radial(z.zahl() * TAU) * if art == 4 { 0.03 } else { DICK[art] * 0.75 }
}
fn wuerfel(art: usize, variante: usize) -> Zufall {
    Zufall(0xb218bc1718be8 + (variante * 1532 + art * 18) as u64)
}
/// Middle and half the thickness of a trunk at this height.
pub fn staerke(art: usize, variante: usize, hoch: f32) -> (Vector3, f32) {
    let r = DICK[art];
    let oben = SCHNITT + 2.4 * r;
    let f = neigung(&mut wuerfel(art, variante), art) * ((hoch - oben) / 2.).clamp(0., 1.);
    (f + Vector3::UP * hoch, r * (1.27 - 0.21 * (hoch / oben).min(1.)))
}
/// The line the middle of a trunk follows from its foot on, for `bogen`.
fn linie(r: f32, zug: &[(Vector3, f32)]) -> Vec<(Vector3, f32)> {
    let oben = SCHNITT + 2.4 * r;
    // It leaves the foot upright and only then leans, else it breaks off sideways at breast height.
    let mut p = vec![(Vector3::new(zug[0].0.x, 2. * oben - zug[0].0.y, zug[0].0.z), r * 1.06), (Vector3::UP * oben, r * 1.06)];
    p.extend(zug);
    p
}
/// Where that line passes this height, and half the thickness there: boughs begin inside the trunk and not beside it.
fn auf_linie(p: &[(Vector3, f32)], y: f32) -> (Vector3, f32) {
    let mut unten = (Vector3::ZERO, p[1].1);
    for (o, r) in (8..=(p.len() - 2) * 8).map(|k| bogen(p, k / 8, (k % 8) as f32 / 8.)) {
        if o.y >= y {
            let t = (y - unten.0.y) / (o.y - unten.0.y).max(0.001);
            return (unten.0.lerp(o, t), unten.1 + (r - unten.1) * t);
        }
        unten = (o, r);
    }
    unten
}
/// A whole trunk: its foot, and above it one smooth line through the given points.
fn stamm(n: &mut Netz, r: f32, zug: &[(Vector3, f32)], nah: usize, holz: Color, tief: f32, saat: usize) {
    let (winkel, _) = wurzelfuss(n, r, nah, holz, tief, saat, false);
    let p = linie(r, zug);
    let fein = [4, 2, 1][nah.min(2)];
    let mut weg: Vec<(Vector3, f32)> = (1..p.len() - 1).flat_map(|i| (0..fein).map(move |k| (i, k as f32 / fein as f32))).map(|(i, t)| bogen(&p, i, t)).collect();
    weg.push(p[p.len() - 1]);
    let e = winkel.len();
    for (k, &(o, r)) in weg.iter().enumerate() {
        for j in 0..=e {
            let d = radial(winkel[j % e]);
            let q = n.punkt(o + d * r, d, holz, Vector2::new(-1. - j as f32 / e as f32, o.y * 0.43));
            if k > 0 && j > 0 {
                let u = q - e as i32 - 1;
                n.viereck(u - 1, q - 1, q, u);
            }
        }
    }
}

// Root at the lower centre of the card. The corners follow the spray.
fn reis(n: &mut Netz, art: usize, fuss: Vector3, lang: Vector3, quer: Vector3, normal: Vector3, ton: Color) {
    let uv = Vector2::new(1.25 + 0.5 * (art % 2) as f32, 0.5 + 0.5 * (art / 2) as f32);
    let mut i = 0;
    // Fit each outline to the inked branches to limit MSAA overdraw.
    let rand = match art {
        0 => [(-0.03, 0.), (0.03, 0.), (0.48, 0.36), (0.32, 1.), (-0.31, 1.), (-0.50, 0.40)],
        1 => [(-0.03, 0.), (0.03, 0.), (0.36, 0.53), (0.26, 1.), (-0.17, 1.), (-0.49, 0.50)],
        2 => [(-0.22, 0.), (0.32, 0.), (0.47, 0.61), (-0.02, 0.89), (-0.22, 0.89), (-0.49, 0.61)],
        _ => [(-0.10, 0.), (0.10, 0.), (0.46, 0.36), (0.08, 0.94), (-0.08, 0.94), (-0.46, 0.36)],
    };
    for (x, y) in rand {
        let mut p = fuss + quer * x + lang * y;
        if art == 3 {
            p.y -= quer.length() * x.abs() * 0.32;
        }
        let f = (normal + quer.normalized() * x * 0.8).normalized();
        i = n.punkt(p, f, ton, uv + Vector2::new(x, -y) * 0.499);
    }
    if art == 3 {
        let knick = n.punkt(fuss + lang * 0.34, normal.normalized(), ton, uv - Vector2::new(0., 0.17));
        for j in 0..6 {
            n.dreieck(i - 5 + j, i - 5 + (j + 1) % 6, knick);
        }
    } else {
        n.viereck(i - 5, i - 4, i - 3, i);
        n.viereck(i, i - 3, i - 2, i - 1);
    }
}

// The thin ends and their shadows need only a three-sided taper.
fn astspitze(n: &mut Netz, von: Vector3, bis: Vector3, r: f32, holz: Color) {
    let mitte = n.punkt(bis, Vector3::UP, holz, Vector2::new(-1.5, bis.y * 0.43));
    let achse = (bis - von).normalized();
    let x = achse.cross(if achse.x.abs() < 0.8 { Vector3::RIGHT } else { Vector3::UP }).normalized();
    let z = achse.cross(x);
    for i in 0..3 {
        let (s, c) = (i as f32 * TAU / 3.).sin_cos();
        let d = x * s + z * c;
        n.punkt(von + d * r, d, holz, Vector2::new(-1. - i as f32 * 0.5, von.y * 0.43));
    }
    n.dreieck(mitte, mitte + 1, mitte + 2);
    n.dreieck(mitte, mitte + 2, mitte + 3);
    n.dreieck(mitte, mitte + 3, mitte + 1);
}

/// The bare boughs, 0 from close by and 1 from further off, held as those of `haltung` are: what those lack is drawn in to where it grows from.
/// `weit`: from very far off, where forks are thinner than a point. `land`: from across the land, where two of three boughs with one broad
/// spray each stand for all of them. The others draw back to where they grow from.
#[allow(clippy::too_many_arguments)]
fn winterkrone(n: &mut Netz, art: usize, stufe: usize, haltung: usize, stamm: &[(Vector3, f32)], mass: Vector3, z: &mut Zufall, holz: Color, weit: bool, land: bool) {
    let (b, h, r) = (mass.x, mass.y, mass.z);
    let y = Vector3::UP;
    let knorrig = art == 1;
    let hang = art == 2;
    let licht = Color::from_rgba(0.255, 0.183, 0.137, 0.71);
    // A fruit tree is half as high: the twigs of a beech would reach far out of its crown.
    let klein = (h / 7.).min(1.);
    // Keep the main forks in place as the camera recedes.
    let mut zweig = Zufall(91237);
    // A bough has the bark of the trunk where it leaves it and darkens towards its thin end, on a birch from white to brown.
    let duenn = if hang { Color::from_rgb(0.34, 0.25, 0.21) } else { dunkler(holz, 0.62) };
    let borke = |t: f32| {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Color::from_rgba(m(holz.r, duenn.r), m(holz.g, duenn.g), m(holz.b, duenn.b), holz.a)
    };
    // From close by it bends, from further off it is drawn from point to point.
    let glatt = haltung == 0;
    // What throws the shadow has only the boughs, and thinner ones, so that they do not darken each other.
    let nur_holz = stufe == 2;
    let (r, stufe) = if nur_holz { (r * 0.7, 1) } else { (r, stufe) };
    for j in 0..[15, 12][stufe] {
        let da = if j < [15, 12][haltung] { 1. } else { 0.001 };
        let bleibt = j % 3 != 2;
        // How long and how broad a spray gets across the land.
        let buschig = |n: &mut Netz, fuss: Vector3, lang: Vector3, quer: Vector3, normal: Vector3, waechst: [f32; 2]| {
            let so = |[l, q]: [f32; 2]| {
                let mut n = Netz::default();
                // It grows downwards too: the tree gets no higher.
                reis(&mut n, art, fuss - lang * ((l - 1.).max(0.) * 0.8), lang * l, quer * q, normal, licht);
                n
            };
            match (weit, land, waechst[0] > 0.1) {
                (false, ..) => n.dazu(so([1.; 2])),
                (_, false, _) => n.wandel(&so([1.; 2]), &so(waechst), Stelle::Weiter, false),
                (_, true, true) => n.dazu(so(waechst)),
                _ => (),
            }
        };
        const FORT: [f32; 2] = [0.001; 2];
        let f = ((j * 7) % 15) as f32 / 14.;
        let a = j as f32 * 2.4 + z.zwischen(-0.21, 0.21);
        let d = radial(a);
        let q = d.cross(y);
        let ab = n.punkte();
        let (start, dicke) = auf_linie(stamm, h * (0.255 + f * 0.57));
        let weite = b * z.zwischen(0.63, 0.88) * (1. - f.powi(3) * 0.78);
        let oben = if knorrig { 0.142 } else { 0.215 };
        let ziel = start + d * weite + y * h * z.zwischen(oben * 0.62, oben);
        let knick = start.lerp(ziel, 0.49) + q * z.zwischen(-0.37, 0.37) + y * z.zwischen(-0.42, 0.27);
        let dick = (r * (0.325 - 0.19 * f)).min(dicke * 0.8) * da;
        let arm = knick.lerp(ziel, 0.56) + q * if knorrig { 0.32 } else { 0.12 };
        let [ziel, knick, arm] = [ziel, knick, arm].map(|p| start.lerp(p, da));
        if stufe == 0 {
            // How far along, and how thick: with a collar at the trunk, or evenly as from further off.
            let ringe = [(0., 1.55, 1.), (0.16, 1.06, 0.89), (0.33, 0.80, 0.77), (0.5, 0.64, 0.65), (0.75, 0.42, 0.33), (1., 0., 0.)];
            let zug = [(start, 0.), (knick, 0.), (arm, 0.), (ziel, 0.)];
            let weg = ringe.map(|(t, rund, eckig)| {
                let p = match (glatt, t < 0.5) {
                    (true, true) => bogen(&zug, 0, t * 2.).0,
                    (true, false) => bogen(&zug, 1 + (t >= 0.75) as usize, (t * 4.).fract() + (t >= 1.) as i32 as f32).0,
                    (false, true) => start.lerp(knick, t * 2.),
                    (false, false) => knick.lerp(ziel, t * 2. - 1.),
                };
                (p, dick * if glatt { rund } else { eckig } + if glatt { 0.027 } else { 0.018 } * da * (t * 2. - 1.).max(0.))
            });
            rohr_bunt(n, &weg, 5, |i| borke(ringe[i].0));
        } else if weit {
            let arm = |k: f32| {
                let mut n = Netz::default();
                astspitze(&mut n, start, start.lerp(ziel, k), dick * 0.9 * k, borke(0.4));
                n
            };
            match (bleibt, land) {
                (true, _) => n.dazu(arm(1.)),
                (false, true) => (),
                (false, false) => n.wandel(&arm(1.), &arm(0.001), Stelle::Weiter, false),
            }
        } else {
            rohr_bunt(n, &[(start, dick), (knick, dick * 0.65), (ziel, 0.018 * da)], 3, |i| borke(i as f32 * 0.5));
        }
        let laenge = [1.73, 2.1][haltung] * klein * z.zwischen(0.82, 1.11) * da;
        let w = (d * if hang { 0.2 } else { 0.42 } + y + q * z.zwischen(-0.49, 0.49)).normalized();
        if !nur_holz {
            buschig(n, ziel, w * laenge * 0.86, (q - y * 0.24 + a.sin() * d * 0.31) * laenge, (d + y * 0.4).normalized(), if bleibt { [1.25, 1.6] } else { FORT });
        }
        for s in [-1., 1.] {
            let gabel = knick + (q * s * weite * 0.38 + d * 0.31 + y * klein * zweig.zwischen(0.31, 1.14)) * da;
            // It leaves the bough along the bough and only then turns up to the light.
            let mitte = knick.lerp(gabel, 0.48) + if glatt { (d * 0.22 - y * 0.13) * knick.distance_to(gabel) } else { Vector3::ZERO };
            if stufe == 0 {
                rohr_bunt(n, &[(knick, dick * 0.52), (mitte, dick * 0.28), (gabel, 0.014 * da)], 3, |i| borke(0.6 + i as f32 * 0.2));
            } else if !weit {
                astspitze(n, knick, gabel, dick * 0.46 + 0.01 * da, borke(0.8));
            }
            let richtung = (q * s * 0.52 + y + d * 0.35).normalized();
            if nur_holz {
                continue;
            }
            buschig(n, gabel, richtung * laenge * 0.79, (d - q * s * 0.46) * laenge * 0.84, q * s + y * 0.56, FORT);
            if stufe == 0 {
                let klein = klein * if haltung == 0 { 1. } else { 0.001 };
                let spitze = mitte + (d * 0.52 + q * s * 0.37 + y * 0.29) * klein;
                ast(n, mitte, spitze, dick * 0.22 * klein.min(1.), 0.008 * klein.min(1.), 3, borke(0.9));
                reis(n, art, spitze, (y + d * 0.65) * 1.12 * klein, q * 1.35 * klein, d + y * 0.32, licht);
            }
        }
        n.ein_ast(ab, (j as f32 * 0.618).fract(), start.y);
    }
}

/// The trees: 0 beech, 1 oak, 2 birch, 3 pine, 4 spruce, 5 a fruit tree. Steps 0 to 2 for the distance, 3 throws
/// the shadow, 4 that of the bare tree, 5 to 7 are the bare trees themselves, 8 to 10 are
/// the trees of spring and autumn: the same leaves, but on the boughs and twigs of winter, for they show. 11 is the fir of the feast.
/// 12 to 14 are the trees from very far off: green, bare and in autumn. They are what is left of 2, 7 and 10 at the end of `WEITAB`.
/// 15 to 17 are the same from across the land, what is left of those at the end of `WEITER`.
/// The three for the distance are one tree: at `WANDEL` each has the very shape of the next, so nobody sees them change places.
pub const KAHL: usize = 5;
pub const HERBST: usize = 8;
pub const FEST: usize = 11;
pub const WEIT: usize = 12;
pub const LAND: usize = 15;
/// From here to there the leaves of the near form close into the tufts of the middle one, and the hanging twigs of that one
/// fold up into the boughs of the far one. The same numbers as in baum.gdshaderinc.
pub const WANDEL: [[f32; 2]; 2] = [[13., 22.], [40., 58.]];
/// And from here to there a few of its tufts and boughs grow over the places of all the others.
pub const WEITAB: [f32; 2] = [205., 250.];
pub const WEITER: [f32; 2] = [330., 390.];
pub const OBST: usize = 5;
/// Broadleaved trees shed; three variants of each kind.
pub fn laub(form: usize) -> bool {
    form < 9 || form >= OBST * 3
}
/// How high a grown tree of each kind is, and how far its boughs reach.
pub const HOCH: [f32; 6] = [8.6, 7.9, 9.4, 11.8, 13.0, 4.7];
pub const BREIT: [f32; 6] = [3.0, 3.6, 2.1, 2.5, 2.15, 1.9];
pub fn baum(art: usize, variante: usize, stufe: usize) -> Netz {
    let mut n = Netz::default();
    let weit = stufe >= WEIT;
    let land = stufe >= LAND;
    let winter = (5..8).contains(&stufe) || stufe == WEIT + 1 || stufe == LAND + 1;
    let kahl = stufe == 4;
    let herbst = (HERBST..FEST).contains(&stufe) || stufe == WEIT + 2 || stufe == LAND + 2;
    let nah = [0, 1, 2, 2, 2, 0, 1, 2, 0, 1, 2, 0, 2, 2, 2, 2, 2, 2][stufe];
    let mut z = wuerfel(art, variante);
    let h = HOCH[art] * [1., 0.91, 1.08][variante];
    let b = BREIT[art] * [1., 1.13, 0.94][variante];
    let r = DICK[art];
    let holz = match art {
        2 => Color::from_rgb(1.35, 1.30, 1.18),
        3 => Color::from_rgb(0.41, 0.29, 0.205),
        _ => Color::from_rgb(0.30, 0.24, 0.180),
    };
    let y = Vector3::UP;
    let e = if weit { 3 } else { [9, 6, 4][nah] };
    let fuss = neigung(&mut z, art);
    // A broadleaved trunk loses itself in the crown: it bends, thins and ends among the boughs.
    let quer = Vector3::new(fuss.z, 0., -fuss.x);
    let laubstamm = [(y * h * 0.30 + fuss, r * 0.86), (y * h * 0.50 + quer * 0.55, r * 0.58), (y * h * 0.66 - fuss * 0.7, r * 0.33), (y * h * 0.79 + quer * 0.5, 0.02)];
    let nadelstamm = [(y * h * 0.30 + fuss, r * 0.8), (y * h * 0.62 + fuss * 0.4, r * 0.42), (y * h * 0.93, 0.02)];
    let zug: &[(Vector3, f32)] = if art == 3 || art == 4 { &nadelstamm } else { &laubstamm };
    if weit || matches!(stufe, 3 | 4) {
        let mut weg = vec![(-y * 0.24, r * 1.35)];
        // From across the land its bends are thinner than a point.
        weg.extend(zug.iter().enumerate().filter(|(i, _)| !land || *i == 0 || i + 1 == zug.len()).map(|(_, p)| *p));
        rohr(&mut n, &weg, e, holz);
    } else {
        stamm(&mut n, r, zug, nah, holz, 0.86, variante * 7 + art);
    }
    let mitte = linie(r, zug);
    if winter || herbst || kahl {
        // Its own dice, so that autumn hangs the very leaves of summer on it.
        let krone = |haltung: usize| {
            let (mut n, mut z) = (Netz::default(), Zufall(0x51f0a9 + (variante * 1532 + art * 18) as u64));
            // The twigs among the leaves come out as those fall, see baum.gdshaderinc.
            winterkrone(&mut n, if art == OBST { 1 } else { art }, if kahl { 2 } else { nah.min(1) }, haltung, &mitte, Vector3::new(b, h, r), &mut z, holz, weit, land);
            n
        };
        if nah == 0 { n.wandel(&krone(1), &krone(0), Stelle::Nah, false) } else { n.dazu(krone(1)) }
    }
    if winter || kahl {
        return n;
    }
    if art == 4 {
        // Whorls of drooping boughs. Unequal lengths keep the outline ragged.
        // The carpenter throws the same dice to hang stars on the tips of the fir of the feast: zimmerei::festzeit::tannenaeste.
        let fest = stufe == FEST;
        let ton = if fest { Color::from_rgba(0.225, 0.345, 0.125, 0.6) } else { Color::from_rgba(0.190, 0.330, 0.140, 0.6) };
        let (reihen, um) = match stufe {
            FEST => (21, 8),
            3 => (11, 5),
            _ => (16, 7),
        };
        let mut nummer = 0;
        for i in 0..reihen {
            let f = i as f32 / (reihen as f32 - 0.4);
            let zahl = if f > 0.86 { if fest { 3 } else { 5 } } else { um };
            // Shorter boughs stand closer, or one sees the bare trunk between them.
            let f = if fest { f } else { 1. - (1. - f).powf(1.3) };
            for j in 0..zahl {
                let a = (j as f32 + z.zwischen(-0.24, 0.24)) * TAU / zahl as f32 + i as f32 * 1.1;
                let lang = b * (1. - f).powf(0.82) * z.zwischen(0.74, 1.18) + 0.32;
                let hoch = h * (0.095 + 0.86 * f + z.zwischen(-0.012, 0.012));
                let steigt = -0.30 + 0.62 * f + z.zwischen(-0.08, 0.08);
                let kippt = z.zwischen(-0.25, 0.25);
                let hell = z.zwischen(0.84, 1.14) * (0.72 + 0.34 * f);
                nummer += 1;
                let los = (nummer as f32 * 0.618).fract();
                // Turned from its place, higher, of this width and tilt and so bright. Straight as from afar, in so many pieces.
                let gebogen = |dreht: f32, hoeher: f32, breit: f32, kippt: f32, heller: f32, biegt: f32, stuecke: usize| {
                    let mut n = Netz::default();
                    let zuschnitt = if stufe != 3 && !fest { [1.; 3] } else { [0.62, 1., 0.8] };
                    let w = Zweig { fuss: y * (hoch + hoeher), aus: radial(a + dreht), lang, breit, steigt, kippt, ton: dunkler(ton, hell * heller), zuschnitt, biegt };
                    zweig(&mut n, &w, los, stuecke);
                    n
                };
                let ast = |dreht, hoeher, breit, kippt, heller| gebogen(dreht, hoeher, breit, kippt, heller, 1., 2);
                let [breit, breite] = [if fest { 0.62 } else { 0.74 }, 0.97].map(|k| lang * k + 0.22);
                // The twigs that hang from it close the tree to the side.
                let hin = if j % 2 == 0 { 1.15 } else { -1.15 };
                let haengt = || ast(0., 0., breit * if fest { 0.8 } else { 0.7 }, kippt + hin, 0.74);
                let mitte = ast(0., 0., breit, kippt, 1.);
                match (nah, fest) {
                    (_, true) => {
                        n.dazu(mitte);
                        n.dazu(haengt());
                    }
                    // From close by there are two, side by side.
                    (0, _) => {
                        n.wandel(&mitte, &ast(0.19, h * 0.013, breit * 0.82, kippt, 1.06), Stelle::Nah, false);
                        n.wandel(&mitte, &ast(-0.19, h * -0.013, breit * 0.82, kippt, 0.94), Stelle::Nah, true);
                        n.dazu(haengt());
                    }
                    (1, _) => {
                        let fern = gebogen(0., 0., breite, kippt, 1., 0., 2);
                        n.wandel(&fern, &mitte, Stelle::Fern, false);
                        n.wandel(&fern, &haengt(), Stelle::Fern, true);
                    }
                    (2, _) if stufe != 3 => {
                        let [schmal, breit, riesig] = [1., GROSS, GROSS * RIESIG].map(|k| gebogen(0., 0., breite * k, kippt, 1., 0., 1));
                        match (nummer % 6, weit, land) {
                            (1, _, true) => n.dazu(riesig),
                            (_, _, true) => (),
                            (1, true, _) => n.wandel(&breit, &riesig, Stelle::Weiter, false),
                            (4, true, _) => n.weicht(&breit, Stelle::Weiter),
                            (_, true, _) => (),
                            (1 | 4, ..) => n.wandel(&schmal, &breit, Stelle::Weit, false),
                            _ => n.weicht(&schmal, Stelle::Weit),
                        }
                    }
                    _ => n.dazu(ast(0., 0., breite, kippt, 1.)),
                }
            }
        }
        // The dark inside: old twigs around the trunk. The boughs hang in front of it, and nowhere does one look through the tree.
        // Further off every other one is enough, and far away the wide boughs close it alone.
        if !fest && !weit && stufe != 3 {
            for (i, (hoch, gross)) in [(0.24, 1.5), (0.37, 1.75), (0.5, 1.9), (0.64, 1.9), (0.79, 1.9)].into_iter().enumerate() {
                let weit = b * (1f32 - hoch).powf(0.75) + 0.3;
                let seite = (radial(i as f32 * 2.4) * 0.9 + y * 0.45).normalized();
                let mut kern = Netz::default();
                streif(&mut kern, feld::FICHTE, y * h * hoch, seite, weit * gross, 0., dunkler(ton, 0.55), 0.6);
                match (nah, i % 2) {
                    (0, _) | (1, 0) => n.dazu(kern),
                    (1, _) => n.weicht(&kern, Stelle::Fern),
                    (_, 0) => n.weicht(&kern, Stelle::Weit),
                    _ => (),
                }
            }
        }
        // The leading shoot.
        busch(&mut n, feld::FICHTE, y * h * 0.95, y, h * 0.05, 0., ton);
        return n;
    }
    let (tuch, ton, zahl) = match art {
        // The alpha tells the shader which one it is: its colours in autumn, its blossom, apples in the last (HERBSTFARBEN in baum.gdshaderinc).
        0 => (feld::LAUB, Color::from_rgba(0.112, 0.176, 0.040, 0.28), 8),
        1 => (feld::LAUB, Color::from_rgba(0.096, 0.152, 0.037, 0.32), 9),
        2 => (feld::BIRKE, Color::from_rgba(0.150, 0.215, 0.050, 0.36), 7),
        OBST => (feld::LAUB, Color::from_rgba(0.128, 0.190, 0.050, 0.2), 6),
        _ => (feld::KIEFER, Color::from_rgba(0.128, 0.205, 0.088, 0.6), 7),
    };
    let mut ballen = vec![];
    for j in 0..zahl {
        let f = j as f32 / (zahl - 1) as f32;
        let a = j as f32 * 2.4 + z.zwischen(-0.35, 0.35);
        let d = radial(a);
        let (p, r) = match art {
            // A pine bares its trunk and carries flat clouds on a few arms.
            3 => {
                let weit = b * (0.72 - 0.62 * f * f) * z.zwischen(0.7, 1.1);
                let r = b * (0.56 - 0.14 * f) * z.zwischen(0.88, 1.15);
                (d * weit + y * h * (0.50 + 0.43 * f), Vector3::new(r, r * 0.56, r))
            }
            2 => {
                let weit = b * (0.52 - 0.40 * f) * z.zwischen(0.7, 1.15);
                let r = b * (0.56 - 0.20 * f) * z.zwischen(0.9, 1.1);
                (d * weit + y * h * (0.36 + 0.53 * f), Vector3::new(r, r * 1.35, r))
            }
            _ => {
                let art = art.min(1);
                let weit = b * [0.60, 0.68][art] * (1. - 0.82 * f * f) * z.zwischen(0.82, 1.12);
                let r = b * (0.50 - 0.08 * f) * z.zwischen(0.88, 1.12);
                (d * weit + y * h * ([0.44, 0.47][art] + [0.40, 0.33][art] * f), Vector3::new(r, r * [0.92, 0.80][art], r))
            }
        };
        if nah < 2 && !herbst {
            let start = auf_linie(&mitte, p.y * 0.70).0;
            let knick = start.lerp(p, 0.55) - y * 0.12;
            let ast = |k: f32| {
                let mut n = Netz::default();
                rohr(&mut n, &[(start, r_ast(b, f) * k), (knick, r_ast(b, f) * 0.6 * k), (p, 0.02 * k)], 4, holz);
                n.ein_ast(0, (j as f32 * 0.618).fract(), start.y);
                n
            };
            // From afar they are lost behind the leaves.
            if nah == 0 { n.dazu(ast(1.)) } else { n.wandel(&ast(0.01), &ast(1.), Stelle::Fern, false) }
        }
        ballen.push((p, r));
    }
    // One crown for the wood, whatever the distance. Only what throws the shadow and stands on the hills has a coarser one.
    let (zahl, gross) = match stufe {
        3 => (54, 0.98),
        _ => (130, 0.66),
    };
    let dichte = match (nah, stufe) {
        (0, _) => Dichte::Geteilt,
        _ if land => Dichte::Zuletzt,
        _ if weit => Dichte::Wenige,
        (2, 2 | 10) => Dichte::Ferner,
        _ => Dichte::Ganz,
    };
    krone(&mut n, tuch, &ballen, zahl, b * gross * if art == 3 { 0.9 } else { 1. }, ton, &mut z, dichte);
    n
}
fn r_ast(b: f32, f: f32) -> f32 {
    b * (0.042 - 0.02 * f)
}

/// A boulder: a ball with planes cut off. `fein` splits its faces, so that the edges are rounded.
pub fn brocken(saat: u64, fein: usize, schnitte: usize) -> Netz {
    let t = (1. + 5f32.sqrt()) / 2.;
    let mut orte: Vec<Vector3> =
        [(-1., t, 0.), (1., t, 0.), (-1., -t, 0.), (1., -t, 0.), (0., -1., t), (0., 1., t), (0., -1., -t), (0., 1., -t), (t, 0., -1.), (t, 0., 1.), (-t, 0., -1.), (-t, 0., 1.)]
            .map(|(x, y, z)| Vector3::new(x, y, z).normalized())
            .to_vec();
    let mut ecken: Vec<[usize; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..fein {
        let mut mitten = std::collections::BTreeMap::new();
        let mut neu = vec![];
        for [a, b, c] in ecken {
            let mut m = |i: usize, j: usize| {
                *mitten.entry((i.min(j), i.max(j))).or_insert_with(|| {
                    orte.push(((orte[i] + orte[j]) * 0.5).normalized());
                    orte.len() - 1
                })
            };
            let (d, e, f) = (m(a, b), m(b, c), m(c, a));
            neu.extend([[a, d, f], [b, e, d], [c, f, e], [d, e, f]]);
        }
        ecken = neu;
    }
    let mut z = Zufall(saat);
    let ebenen: Vec<_> = (0..schnitte)
        .map(|i| {
            let y = z.zwischen(-0.35, 1.);
            let d = radial(i as f32 * 2.4 + z.zwischen(-0.5, 0.5)) * (1f32 - y * y).max(0.).sqrt() + Vector3::UP * y;
            (d.normalized(), z.zwischen(0.55, 0.84))
        })
        .collect();
    let dehnung = Vector3::new(z.zwischen(0.95, 1.2), z.zwischen(0.72, 0.95), z.zwischen(0.78, 1.0));
    for p in &mut orte {
        for _ in 0..3 {
            for (e, w) in &ebenen {
                let ueber = p.dot(*e) - w;
                if ueber > 0. {
                    *p -= *e * ueber;
                }
            }
        }
        *p = *p * dehnung + Vector3::UP * 0.16;
    }
    let flach = |[a, b, c]: [usize; 3]| (orte[b] - orte[a]).cross(orte[c] - orte[a]);
    let mut weich = vec![Vector3::ZERO; orte.len()];
    for e in &ecken {
        for i in *e {
            weich[i] += flach(*e);
        }
    }
    let mut n = Netz::default();
    for e in &ecken {
        let f = flach(*e).normalized();
        for i in e.iter().rev() {
            let w = weich[*i].normalized();
            // Within a plane the light runs on, over an edge it breaks.
            let normal = f.lerp(w, 0.34).normalized();
            let ton = (0.78 + orte[*i].y * 0.36).clamp(0.64, 1.);
            n.punkt(orte[*i], normal, Color::from_rgb(ton, ton, ton), Vector2::ZERO);
        }
        let k = n.punkt(Vector3::ZERO, f, Color::WHITE, Vector2::ZERO);
        n.dreieck(k - 3, k - 2, k - 1);
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auf_der_festtanne_stecken_keine_kahlen_zweige() {
        // Every bough in two cards of four triangles and a shoot at the tip, as many as zimmerei::festzeit::tannenaeste counts.
        let aeste = (0..21).map(|i| if i as f32 / 20.6 > 0.86 { 3 } else { 8 }).sum::<usize>();
        assert_eq!(baum(4, 0, FEST).zweige(1., 1., 0., 1.).dreiecke(), aeste * 8 + 2);
    }
    #[test]
    fn baeume_bleiben_schlank() {
        for art in 0..6 {
            for v in 0..3 {
                let d: Vec<_> = (0..8).map(|s| baum(art, v, s).dreiecke()).collect();
                assert!(d[0] < 1900 && d[1] < 1100 && d[2] < 420 && d[3] < 420, "{art} {v} {d:?}");
                assert!(d[0] > d[1] && d[1] > d[2]);
                // Whole woods of the last ones are in sight at once.
                let w: Vec<_> = [WEIT, WEIT + 1, WEIT + 2].map(|s| baum(art, v, s).dreiecke()).to_vec();
                assert!(w[0] < 115 && (!laub(art * 3) || w[1] < 230 && w[2] < 310), "{art} {v} {w:?}");
                let l = [LAND, LAND + 1, LAND + 2].map(|s| baum(art, v, s).dreiecke());
                assert!(l[0] < 52 && l[1] <= w[1] && l[2] < w[2], "{art} {v} {l:?}");
            }
        }
    }
    #[test]
    fn am_ende_bleibt_genau_der_ferne_baum() {
        for art in 0..6 {
            for (vor, nach, wo) in [(2, WEIT, Stelle::Weit), (10, WEIT + 2, Stelle::Weit), (WEIT, LAND, Stelle::Weiter), (WEIT + 2, LAND + 2, Stelle::Weiter)] {
                if [2, WEIT].contains(&vor) || laub(art * 3) {
                    let (vor, nach) = (baum(art, 1, vor).karten(Some(wo)), baum(art, 1, nach).karten(None));
                    assert!(vor == nach, "{art}: {} Karten werden {}", vor.len(), nach.len());
                }
            }
        }
    }
}
