use crate::netz::Netz;
use godot::prelude::*;
use regeln::Zufall;
use std::f32::consts::TAU;

pub fn radial(a: f32) -> Vector3 {
    Vector3::new(a.sin(), 0., a.cos())
}

pub fn karte(n: &mut Netz, art: usize, mitte: Vector3, quer: Vector3, hoch: Vector3, normal: Vector3, ton: Color) {
    let (u, v, b) = if art < 2 { (art as f32 * 0.5, 0., 0.5) } else { (((art - 2) % 4) as f32 * 0.25, 0.5 + ((art - 2) / 4) as f32 * 0.25, 0.25) };
    let mut i = 0;
    let laub = art < 2;
    let richtung = normal.normalized();
    let radius = quer.length().max(hoch.length());
    for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        let versatz = quer * x + hoch * y;
        let (p, f) = if laub {
            // Shorten the corners along the crown radius and light them radially.
            let seite = versatz - richtung * versatz.dot(richtung) * 0.94;
            let f = (richtung * radius * 0.68 + seite).normalized();
            (mitte + seite - richtung * (0.37 * seite.length()), f)
        } else {
            (mitte + versatz, (normal + quer.normalized() * x * 0.68 + hoch.normalized() * y * 0.42).normalized())
        };
        i = n.punkt(p, f, ton, Vector2::new(u + b * (0.5 + x * 0.985), v + b * (0.5 - y * 0.985)));
    }
    if laub {
        let k = n.punkt(mitte + richtung * radius * 0.046, richtung, ton, Vector2::new(u + 0.25, 0.25));
        for j in 0..4 {
            n.dreieck(i - 3 + j, i - 3 + (j + 1) % 4, k);
        }
    } else {
        n.viereck(i - 3, i - 2, i - 1, i);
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

// Stagger the ridges and leave gaps between sprays on each bough.
pub fn krone(n: &mut Netz, p: Vector3, r: f32, a: f32, ton: Color, stufe: usize) {
    let y = Vector3::UP;
    let seite = radial(a);
    let oben = (y + seite * 0.39).normalized();
    let x = seite.cross(y);
    let z = x.cross(oben);
    let rand = [7, 5, 4][stufe];
    let farbe = |k: f32| Color::from_rgba(ton.r * k, ton.g * k, ton.b * (k * 0.51 + 0.49), ton.a);
    let mitte = Vector2::splat(0.25);
    let neigung = (a * 3.17).cos();
    let spitze = n.punkt(p + (oben * 0.38 + x * 0.27 * neigung) * r, oben, farbe(0.89), mitte);
    let basis = n.punkt(p - (oben * 0.34 + seite * 0.22) * r, -y, farbe(0.28), mitte);
    for i in 0..rand {
        let w = TAU * i as f32 / rand as f32;
        let (u, v) = w.sin_cos();
        let d = x * u * 0.87 + z * v * 1.15;
        let h = 0.17 * (a * 3.1 + w * 2.).sin() + 0.08 * (a + w * 3.).cos();
        let kamm = 0.57 + 0.11 * (3. * w + a).sin() + 0.08 * u * neigung;
        let uv = Vector2::new(u, v);
        let q = p + (d * kamm + oben * h) * r;
        let k = n.punkt(q, (d + oben * 0.05).normalized(), farbe(0.46 + h), mitte + uv * 0.234);
        let l = n.punkt(p + (d * kamm * 0.71 + oben * (0.28 + h)) * r, (d * 0.77 + oben).normalized(), farbe(0.73 + h), mitte + uv * 0.145);
        let j = if i == 0 { basis + rand * 2 - 1 } else { k - 2 };
        n.dreieck(spitze, l, j + 1);
        n.viereck(j, j + 1, l, k);
        n.dreieck(basis, j, k);
    }
    for i in 0..[9, 6, 3][stufe] {
        let w = radial(a + i as f32 * 2.4);
        let h = -0.28 + 1.08 * ((i * 3 % 5) as f32 * 0.25);
        let richtung = (w + y * h).normalized();
        let laenge = 0.63 + 0.15 * (i as f32 * 4.7 + a).sin();
        let q = p + (richtung - y * richtung.y * 0.45 + seite * w.dot(seite) * 0.23) * r * laenge;
        let spitze = (y * (1. - h * 0.52) - w * (h * 1.45 - 0.28)).normalized();
        let k = r * [0.94, 1.05, 1.24][stufe] * (1. + 0.21 * (a * 2. + i as f32).cos());
        let blatt = (richtung + y * (0.32 + 0.17 * (a + i as f32).sin())).normalized();
        karte(n, 1, q, w.cross(y) * k * 1.14, spitze * k * 0.81, blatt, farbe(0.94 + h * 0.4));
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

fn winterkrone(n: &mut Netz, art: usize, stufe: usize, fuss: Vector3, mass: Vector3, z: &mut Zufall, holz: Color) {
    let (b, h, r) = (mass.x, mass.y, mass.z);
    let y = Vector3::UP;
    let knorrig = art == 1;
    let hang = art == 2;
    let licht = Color::from_rgba(0.255, 0.183, 0.137, 0.71);
    // Keep the main forks in place as the camera recedes.
    let mut zweig = Zufall(91237);
    let spitz = |n: &mut Netz, von: Vector3, bis: Vector3, dick: f32, ende: f32| {
        if stufe == 0 {
            ast(n, von, bis, dick, ende, 3, holz);
        } else {
            astspitze(n, von, bis, dick + 0.72 * ende, holz);
        }
    };
    for j in 0..[15, 12, 9][stufe] {
        let f = ((j * 7) % 15) as f32 / 14.;
        let a = j as f32 * 2.4 + z.zwischen(-0.21, 0.21);
        let d = radial(a);
        let q = d.cross(y);
        let start = y * h * (0.255 + f * 0.57) + fuss * (1. - f * 0.82);
        let weite = b * z.zwischen(0.63, 0.88) * (1. - f.powi(3) * 0.78);
        let oben = if knorrig { 0.142 } else { 0.215 };
        let ziel = start + d * weite + y * h * z.zwischen(oben * 0.62, oben);
        let knick = start.lerp(ziel, 0.49) + q * z.zwischen(-0.37, 0.37) + y * z.zwischen(-0.42, 0.27);
        let dick = r * (0.325 - 0.19 * f);
        ast(n, start, knick, dick, dick * 0.63, if stufe == 0 { 5 } else { 3 }, holz);
        let arm = knick.lerp(ziel, 0.56) + q * if knorrig { 0.32 } else { 0.12 };
        if stufe == 0 || knorrig {
            ast(n, knick, arm, dick * 0.68, dick * 0.42, 3, holz);
            spitz(n, arm, ziel, dick * 0.45, 0.018);
        } else {
            spitz(n, knick, ziel, dick * 0.68, 0.018);
        }
        let laenge = [1.73, 2.1, 2.57][stufe] * z.zwischen(0.82, 1.11);
        let w = (d * if hang { 0.2 } else { 0.42 } + y + q * z.zwischen(-0.49, 0.49)).normalized();
        reis(n, art, ziel, w * laenge * 0.86, (q - y * 0.24 + a.sin() * d * 0.31) * laenge, (d + y * 0.4).normalized(), licht);
        for s in [-1., 1.].into_iter().take(if stufe == 2 { 1 } else { 2 }) {
            let gabel = knick + q * s * weite * 0.38 + d * 0.31 + y * zweig.zwischen(0.31, 1.14);
            spitz(n, knick, gabel, dick * 0.46, 0.014);
            let richtung = (q * s * 0.52 + y + d * 0.35).normalized();
            reis(n, art, gabel, richtung * laenge * 0.79, (d - q * s * 0.46) * laenge * 0.84, q * s + y * 0.56, licht);
            if stufe == 0 {
                let mitte = knick.lerp(gabel, 0.48);
                let spitze = mitte + d * 0.52 + q * s * 0.37 + y * 0.29;
                ast(n, mitte, spitze, dick * 0.22, 0.008, 3, holz);
                reis(n, art, spitze, (y + d * 0.65) * 1.12, q * 1.35, d + y * 0.32, licht);
            }
        }
    }
}

pub fn baum(art: usize, variante: usize, stufe: usize) -> Netz {
    let mut n = Netz::default();
    let winter = stufe >= 5;
    let stufe = if winter { stufe - 5 } else { stufe };
    let mut z = Zufall(0xb218bc1718be8 + (variante * 1532 + art * 18) as u64);
    let nadel = art >= 3;
    let h = [8.6, 7.9, 9.4, 11.4, 13.2][art] * [1., 0.91, 1.08][variante];
    let b = [3.05, 3.8, 2.18, 2.61, 2.22][art] * [1., 1.16, 0.95][variante];
    let r = [0.35, 0.47, 0.21, 0.29, 0.25][art];
    let holz = if art == 2 { Color::from_rgb(0.75, 0.68, 0.52) } else { Color::from_rgb(0.149, 0.095, 0.060) };
    let y = Vector3::UP;
    let e = [11, 6, 4][stufe.min(2)];
    let fuss = radial(z.zahl() * TAU) * if nadel { 0.04 } else { r * 1.12 };
    let mut wurzel = holz;
    wurzel.a = 0.8;
    if stufe >= 3 {
        ast(&mut n, -y * 0.24, y * h * 0.26 + fuss, r * 1.35, r * 0.82, 4, holz);
        astspitze(&mut n, y * h * 0.25 + fuss, y * h * 0.94, r * 0.88, holz);
    } else {
        ast(&mut n, -y * 0.24, y * 0.43, r * 1.44, r * 1.21, e, wurzel);
        ast(&mut n, y * 0.42, y * h * 0.26 + fuss, r * 1.21, r * 0.82, e, holz);
        ast(&mut n, y * h * 0.25 + fuss, y * h * 0.94, r * 0.8, 0.021, e, holz);
    }
    if stufe == 0 {
        for j in 0..6 {
            ast(&mut n, y * r * 1.75, radial(j as f32 * 1.05) * r * 3.1 - y * 0.1, r * 0.65, 0.042, 5, wurzel);
        }
    }
    if winter {
        winterkrone(&mut n, art, stufe, fuss, Vector3::new(b, h, r), &mut z, holz);
        return n;
    }
    let laub = match art {
        0 => Color::from_rgba(0.49, 0.65, 0.23, 0.3),
        1 => Color::from_rgba(0.4, 0.56, 0.20, 0.3),
        2 => Color::from_rgba(0.68, 0.82, 0.38, 0.3),
        3 => Color::from_rgba(0.147, 0.349, 0.166, 0.6),
        _ => Color::from_rgba(0.095, 0.28, 0.200, 0.6),
    };
    if stufe == 4 {
        for j in 0..10 {
            let f = j as f32 * 0.1;
            let mitte = fuss * (1. - f) + y * h * (0.26 + f * 0.48);
            astspitze(&mut n, mitte, mitte + radial(j as f32 * 2.4) * b * 0.75 + y * 1.6, r * 0.31, holz);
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
        // A single projected canopy. UVs distinguish it from the trunk.
        let mut i = 0;
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p = Vector3::new((2. * u - 1.) * b * 1.24, h * 0.638, (2. * v - 1.) * b * 1.24);
            i = n.punkt(p, y, laub, Vector2::new(u, v));
        }
        n.viereck(i - 3, i - 2, i - 1, i);
        return n;
    }
    let anzahl = if nadel { [63, 40, 24][stufe] } else { [16, 11, 7][stufe] };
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
            let start = y * h * (0.267 + 0.732 * f);
            let laenge = breite * 0.84 + 1.04;
            let lang = d * (breite + 0.36) - y * (breite * (0.53 + 0.12 * (a * 1.71).sin()) + 0.19);
            let quer = q + y * (a * 2.7).sin() * 0.43;
            let faktor = [0.79, 1.14, 1.45][stufe];
            reis(&mut n, 3, start, lang, quer * laenge * faktor, d * 0.62 + y, tint(k));
            if stufe == 0 {
                ast(&mut n, start, start + lang * 0.46 - y * 0.10, 0.035, 0.005, 3, Color::from_rgb(0.13, 0.081, 0.055));
                for s in [-1., 1.] {
                    let aus = start + lang * (0.29 + 0.14 * (a * 3.1 + s).sin());
                    let seite = q * s;
                    reis(
                        &mut n,
                        3,
                        aus,
                        (d * 0.35 + seite * 0.27 - y * 0.42) * laenge,
                        (seite * 0.44 + y * 0.15) * laenge,
                        d + seite * 0.45 + y * 0.34,
                        tint(k * 0.83),
                    );
                }
            }
        } else {
            let breite = b * (0.54 + 0.15 * (f * 4.).sin() - 0.36 * f.powi(4)) * z.zwischen(0.66, 1.15);
            let start = fuss * (1. - f) + y * h * (0.26 + f * 0.48);
            let ziel = d * breite + y * h * (0.46 + 0.46 * f + z.zwischen(-0.055, 0.055));
            let knick = start.lerp(ziel, 0.52) + d * 0.33 + q * z.zwischen(-0.36, 0.36);
            if stufe == 0 {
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
            let radius = b * [0.43, 0.47, 0.52][stufe] * z.zwischen(0.62, 1.23);
            let farbe = tint(k * 1.04);
            if stufe > 0 && j % 3 == 1 {
                // Outlying twigs break up the skyline between the larger boughs.
                karte(&mut n, 0, ziel, q * radius * 2.12, (y - d * 0.56) * radius * 1.67, (d + y).normalized(), farbe);
                karte(&mut n, 0, ziel, d * radius * 1.69, (q + y * 0.33) * radius * 1.81, y, farbe);
            } else {
                krone(&mut n, ziel, radius, a, farbe, stufe);
            }
            for s in [-1., 1.] {
                let ausleger = (s * a).sin() > 0.23 && stufe < 2;
                let laenge = if ausleger { 1.11 } else { 0.72 };
                let p = ziel + (q * s + d * 0.46 + y * z.zwischen(-0.43, 0.37)) * radius * laenge;
                let reiser = (p - ziel).normalized();
                let r = radius * z.zwischen(0.59, 1.01);
                let quer = reiser.cross(y).normalized();
                if ausleger {
                    ast(&mut n, ziel, p, 0.033, 0.009, 3, holz);
                    let spitze = p + (d + y * 0.42) * r * 0.53;
                    if stufe == 0 {
                        ast(&mut n, p, spitze, 0.014, 0.003, 3, holz);
                    }
                    karte(&mut n, 0, spitze, q * r * 0.67, (y - d) * r * 0.39, d + y, farbe);
                }
                karte(&mut n, 1, p, quer * r * 1.19, quer.cross(reiser) * r * 0.82, reiser, tint(k * 1.12));
            }
        }
    }
    n
}
