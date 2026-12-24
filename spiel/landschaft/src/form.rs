use crate::netz::Netz;
use godot::prelude::*;
use regeln::Zufall;
use std::f32::consts::TAU;

pub fn radial(a: f32) -> Vector3 {
    Vector3::new(a.sin(), 0., a.cos())
}

pub fn karte(n: &mut Netz, art: usize, mitte: Vector3, quer: Vector3, hoch: Vector3, normal: Vector3, ton: Color) {
    let (u, v, b) = if art < 2 { (art as f32 * 0.5, 0., 0.5) } else { (((art - 2) % 4) as f32 * 0.25, 0.5 + ((art - 2) / 4) as f32 * 0.25, 0.25) };
    // Clip the large empty corners of fir sprays before rasterization.
    let nadel = [(-0.49, -0.5), (0., -0.21), (0.49, -0.5), (0.36, 0.12), (0.09, 0.5), (-0.12, 0.5), (-0.36, 0.12)];
    let flaeche = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let mut i = 0;
    for &(x, y) in if art == 1 { nadel.as_slice() } else { flaeche.as_slice() } {
        let p = mitte + quer * x + hoch * y;
        let f = (normal + quer.normalized() * x * 0.68 + hoch.normalized() * y * 0.42).normalized();
        i = n.punkt(p, f, ton, Vector2::new(u + b * (0.5 + x * 0.985), v + b * (0.5 - y * 0.985)));
    }
    if art == 1 {
        for j in -4..=0 {
            let ende = if j == 0 { i - 6 } else { i + j + 1 };
            n.dreieck(i - 5, i + j, ende);
            if n.rueckseite {
                n.dreieck(i - 5, ende, i + j);
            }
        }
    } else {
        n.viereck(i - 3, i - 2, i - 1, i);
        if n.rueckseite {
            n.viereck(i - 3, i, i - 1, i - 2);
        }
    }
}

pub fn ast(n: &mut Netz, von: Vector3, bis: Vector3, r: f32, s: f32, e: usize, c: Color) {
    let achse = (bis - von).normalized();
    let x = achse.cross(if achse.x.abs() < 0.8 { Vector3::RIGHT } else { Vector3::UP }).normalized();
    let z = achse.cross(x);
    for j in 0..=e {
        let a = j as f32 / e as f32;
        let (u, v) = (a * TAU).sin_cos();
        let d = x * u + z * v;
        n.punkt(von + d * r, d, c, Vector2::new(-1. - a, von.y * 0.43));
        let i = n.punkt(bis + d * s, d, c, Vector2::new(-1. - a, bis.y * 0.43));
        if j > 0 {
            n.viereck(i - 3, i - 1, i, i - 2);
        }
    }
}

// Domed leaf clusters with projecting sprays. The normals describe a soft volume.
pub fn krone(n: &mut Netz, p: Vector3, r: f32, a: f32, ton: Color, stufe: usize) {
    let y = Vector3::UP;
    let seite = radial(a);
    let oben = (y + seite * 0.39).normalized();
    let x = seite.cross(y);
    let z = x.cross(oben);
    let rand = [8, 6, 5][stufe];
    let farbe = |k: f32| Color::from_rgba(ton.r * k, ton.g * k, ton.b * (k * 0.51 + 0.49), ton.a);
    let mitte = Vector2::splat(0.25);
    let spitze = n.punkt(p + oben * r * 0.70, oben, farbe(1.09), mitte);
    let basis = n.punkt(p - oben * r * 0.59, -y, farbe(0.39), mitte);
    for i in 0..rand {
        let w = TAU * i as f32 / rand as f32;
        let (u, v) = w.sin_cos();
        let d = x * u + z * v;
        let h = 0.11 * (a * 3.1 + w * 3.).sin();
        let uv = Vector2::new(u, v);
        let q = p + (d * (1. + h * 0.54) + oben * h) * r;
        let k = n.punkt(q, (d + oben * 0.05).normalized(), farbe(0.63 + h), mitte + uv * 0.234);
        let l = n.punkt(p + (d * 0.71 + oben * (0.46 + h)) * r, (d * 0.77 + oben).normalized(), farbe(0.97 + h), mitte + uv * 0.145);
        let j = if i == 0 { basis + rand * 2 - 1 } else { k - 2 };
        n.dreieck(spitze, l, j + 1);
        n.viereck(j, j + 1, l, k);
        n.dreieck(basis, j, k);
    }
    for i in 0..[8, 4, 2][stufe] {
        let w = radial(a + i as f32 * 2.4);
        let h = 0.19 + 0.57 * ((i * 3 % 5) as f32 * 0.25);
        let richtung = (w + y * h).normalized();
        let q = p + richtung * r * 0.74;
        karte(n, 0, q, w.cross(y) * r * 1.08, (y * 0.82 - w * (0.36 + h)) * r, richtung, farbe(0.76 + h * 0.36));
    }
}

pub fn baum(art: usize, variante: usize, stufe: usize) -> Netz {
    let mut n = Netz::default();
    n.rueckseite = stufe == 1 || stufe == 2;
    let winter = stufe >= 5;
    let stufe = if winter { stufe - 5 } else { stufe };
    let mut z = Zufall(0xb218bc1718be8 + (variante * 1532 + art * 18) as u64);
    let nadel = art >= 3;
    let h = [8.6, 7.9, 9.4, 11.4, 13.2][art] * [1., 0.91, 1.08][variante];
    let b = [3.05, 3.8, 2.18, 2.61, 2.22][art] * [1., 1.16, 0.95][variante];
    let r = [0.35, 0.47, 0.21, 0.29, 0.25][art];
    let holz = if art == 2 { Color::from_rgb(0.75, 0.68, 0.52) } else { Color::from_rgb(0.21, 0.089, 0.036) };
    let y = Vector3::UP;
    let e = [11, 6, 4][stufe.min(2)];
    let fuss = radial(z.zahl() * TAU) * if nadel { 0.04 } else { r * 1.12 };
    let mut wurzel = holz;
    wurzel.a = 0.8;
    ast(&mut n, -y * 0.24, y * 0.43, r * 1.44, r * 1.21, e, wurzel);
    ast(&mut n, y * 0.42, y * h * 0.26 + fuss, r * 1.21, r * 0.82, e, holz);
    ast(&mut n, y * h * 0.25 + fuss, y * h * 0.94, r * 0.8, 0.021, e, holz);
    if stufe == 0 {
        for j in 0..6 {
            ast(&mut n, y * r * 1.75, radial(j as f32 * 1.05) * r * 3.1 - y * 0.1, r * 0.65, 0.042, 5, wurzel);
        }
    }
    let laub = match art {
        0 => Color::from_rgba(0.49, 0.65, 0.23, 0.3),
        1 => Color::from_rgba(0.4, 0.56, 0.20, 0.3),
        2 => Color::from_rgba(0.68, 0.82, 0.38, 0.3),
        3 => Color::from_rgba(0.31, 0.54, 0.29, 0.6),
        _ => Color::from_rgba(0.26, 0.46, 0.32, 0.6),
    };
    if stufe == 4 {
        for j in 0..10 {
            let f = j as f32 * 0.1;
            let mitte = fuss * (1. - f) + y * h * (0.26 + f * 0.48);
            ast(&mut n, mitte, mitte + radial(j as f32 * 2.4) * b * 0.75 + y * 1.6, r * 0.29, 0.01, 3, holz);
        }
        return n;
    }
    if stufe == 3 && nadel {
        // Overlapping jagged skirts interrupt the side of the shadow.
        for j in 0..4 {
            let f = j as f32 * 0.19;
            let spitze = n.punkt(y * h * (0.62 + f * 0.66), y, laub, Vector2::ZERO);
            for i in 0..=10 {
                let d = radial(((i % 10) as f32) * TAU / 10. + f * 4.);
                let p = y * h * (0.15 + f + if i % 2 == 0 { 0. } else { 0.1 }) + d * b * (1. - f) * (if i % 2 == 0 { 1.05 } else { 0.68 });
                let a = n.punkt(p, d, laub, Vector2::ZERO);
                if i > 0 {
                    n.dreieck(spitze, a, a - 1);
                }
            }
        }
        return n;
    }
    if stufe == 3 {
        // A single, serrated shell suffices for both shadow cascades.
        let spitze = n.punkt(y * h * 0.97, y, laub, Vector2::ZERO);
        let basis = n.punkt(y * h * 0.29, -y, laub, Vector2::ZERO);
        let ring = 17;
        for i in 0..ring {
            let d = radial(i as f32 * TAU / ring as f32);
            let k = z.zwischen(0.86, 1.06) * if i % 2 == 0 { 1. } else { 0.85 };
            let unten = y * h * (0.48 + z.zwischen(-0.09, 0.08)) + d * k * b;
            let oben = y * h * (0.76 + z.zwischen(-0.07, 0.10)) + d * b * 0.84 * (1.89 - k);
            let u = n.punkt(unten, d, laub, Vector2::ZERO);
            let o = n.punkt(oben, d, laub, Vector2::ZERO);
            let j = if i == 0 { basis + ring * 2 - 1 } else { u - 2 };
            n.dreieck(spitze, o, j + 1);
            n.viereck(j, j + 1, o, u);
            n.dreieck(basis, j, u);
        }
        return n;
    }
    let anzahl = if nadel { [56, 35, 18][stufe] } else { [16, 11, 7][stufe] };
    for j in 0..anzahl {
        let f = if nadel {
            let astzahl = [7, 5, 3][stufe];
            (j / astzahl) as f32 / ((anzahl / astzahl) as f32 - 0.31) + z.zwischen(-0.02, 0.02)
        } else {
            j as f32 / (anzahl - 1) as f32
        };
        let a = j as f32 * 2.4 + z.zwischen(-0.25, 0.25);
        let d = radial(a);
        let q = d.cross(y);
        let tint = |k: f32| Color::from_rgba(laub.r * k, laub.g * k, laub.b * k, laub.a);
        let k = z.zwischen(0.75, 1.14) * (0.48 + 0.64 * f);
        if nadel {
            let breite = b * (1. - f * 0.85) * z.zwischen(0.95, 1.22);
            let start = y * h * (0.245 + 0.755 * f);
            let ziel = start + d * breite - y * breite * 0.51;
            if stufe == 0 {
                ast(&mut n, start, ziel, 0.043, 0.01, 3, Color::from_rgb(0.08, 0.041, 0.025));
            }
            let laenge = breite * 0.84 + 1.04;
            let mitte = start + d * breite * 0.46 - y * breite * 0.33;
            karte(&mut n, 1, mitte, q * laenge * [0.91, 1.09, 1.32][stufe], (y * 0.8 - d) * laenge, (d + y * 0.64).normalized(), tint(k));
            if stufe == 0 {
                karte(&mut n, 1, mitte, (q * 0.56 + y * 0.58) * laenge, (y * 0.49 - d) * laenge, d + y * 0.45, tint(k * 0.77));
            }
        } else {
            let breite = b * (0.54 + 0.15 * (f * 4.).sin() - 0.36 * f.powi(4)) * z.zwischen(0.78, 1.06);
            let start = fuss * (1. - f) + y * h * (0.26 + f * 0.48);
            let ziel = d * breite + y * h * (0.46 + 0.46 * f + z.zwischen(-0.055, 0.055));
            let knick = start.lerp(ziel, 0.52) + d * 0.33 + q * z.zwischen(-0.36, 0.36);
            if stufe == 0 || winter {
                ast(&mut n, start, knick, r * 0.45 * (1. - f * 0.6), r * 0.19, 4, holz);
                ast(&mut n, knick, ziel, r * 0.22, 0.021, 3, holz);
                for s in [-1., 1.] {
                    let gabel = ziel + q * s * b * 0.32 - y * 0.36;
                    ast(&mut n, knick, gabel, r * 0.15, 0.012, 3, holz);
                    let g = knick.lerp(gabel, 0.76);
                    ast(&mut n, g, gabel + y * 0.52 - d * 0.2, r * 0.09, 0.006, 3, holz);
                    ast(&mut n, g, gabel - d * 0.42 + q * s * 0.61, r * 0.08, 0.007, 3, holz);
                }
            } else {
                ast(&mut n, start, ziel, r * 0.35, 0.01, 3, holz);
            }
            if winter {
                let g = ziel + y * 0.54 + d * 0.26;
                ast(&mut n, ziel, g, r * 0.11, 0.018, 3, holz);
                ast(&mut n, g, g + y * 0.52 + q * 0.39, r * 0.07, 0.008, 3, holz);
                ast(&mut n, g, g + y * 0.43 - q * 0.33, r * 0.07, 0.008, 3, holz);
                continue;
            }
            let radius = b * [0.43, 0.47, 0.52][stufe] * z.zwischen(0.76, 1.16);
            let farbe = tint(k * 1.04);
            if stufe > 0 && j % 3 == 1 {
                // Outlying twigs break up the skyline between the larger boughs.
                karte(&mut n, 0, ziel, q * radius * 2.12, (y - d * 0.56) * radius * 1.67, (d + y).normalized(), farbe);
                karte(&mut n, 0, ziel, d * radius * 1.69, (q + y * 0.33) * radius * 1.81, y, farbe);
            } else {
                krone(&mut n, ziel, radius, a, farbe, stufe);
            }
            for s in [-1., 1.] {
                let p = ziel + (q * s + d * 0.35 + y * z.zwischen(-0.49, 0.47)) * radius * 0.73;
                let reiser = (q * s + d + y * 0.57).normalized();
                let r = radius * z.zwischen(0.73, 1.08);
                karte(&mut n, 0, p, (q - d * s * 0.72) * r, (y * 0.68 - d * 0.63 - q * s * 0.74) * r, reiser, tint(k * 1.11));
            }
        }
    }
    n
}
