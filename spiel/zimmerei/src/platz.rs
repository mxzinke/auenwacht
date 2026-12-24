use super::*;
use std::f32::consts::TAU;

pub fn stein(w: &mut Werk, p: V, r: f32, h: f32) {
    let c = STEIN * w.los.zw(0.49, 1.08);
    w.kranz(0.076, Erde, c * 0.78, p, &[(r * 0.81, -h * 0.8), (r, h * 0.13), (r * 0.68, h * 0.85), (0., h)], 5);
}
pub fn gras(w: &mut Werk, p: V, h: f32) {
    let c = V(0.293, 0.425, 0.071) * w.los.zw(0.84, 1.44);
    for j in 0..7 {
        let d = kreis(j as f32 * 2.39 + h * 22.);
        let b = Y.kreuz(d) * (h * 0.144);
        let a = p + d * (h * 0.183);
        let e = a + Y * w.los.zw(h * 0.47, h) + d * w.los.zw(h * 0.19, h * 0.59);
        let f = c * w.los.zw(0.76, 1.35);
        w.flaeche(0.96, Pflanze, f, &[a - b, e, a + b]);
        w.flaeche(0.96, Pflanze, f, &[a + b, e, a - b]);
    }
}

pub fn fleck(w: &mut Werk, p: V, x: V, z: V, c: V) {
    let mut ring = [p; 11];
    for (i, q) in ring.iter_mut().enumerate() {
        let a = kreis(TAU * i as f32 / 11.);
        *q = p + (x * a.0 + z * a.2) * w.los.zw(0.67, 1.05);
    }
    for i in 0..11 {
        w.flaeche(0.088, Erde, c, &[p, ring[i], ring[(i + 1) % 11]]);
    }
}

pub fn sockel(w: &mut Werk, art: Art, b: f32, t: f32) {
    let saat = w.los;
    let hoch = if matches!(art, Saege | Holzfaeller) { 0.04 } else { 0.013 };
    let rund = matches!(art, Muehle | Wachturm);
    let farbe = match art {
        Steinbruch => V(0.943, 0.821, 0.64),
        Schmiede => BODEN * 0.69,
        _ => BODEN * 1.14,
    };
    // A continuous foundation below the dry stone edging.
    let m = if w.nah { 40 } else { 20 };
    let rand: Vec<_> = (0..m)
        .map(|i| {
            let p = kreis(i as f32 * TAU / m as f32);
            let bogen = if rund { 1. } else { (p.0.powi(10) + p.2.powi(10)).powf(-0.1) };
            let d = if w.nah { w.los.zw(0.066, 0.156) } else { 0.301 };
            V((b * 0.5 + d) * bogen * p.0, hoch, (t * 0.5 + d) * bogen * p.2)
        })
        .collect();
    for i in 0..m {
        let (a, b) = (rand[i], rand[(i + 1) % m]);
        let tief = Y * (hoch + 0.8);
        w.flaeche(0.02, Erde, farbe, &[Y * hoch, a, b]);
        w.flaeche(0.02, Bruchstein, STEIN * 0.75, &[a - tief, b - tief, b, a]);
        if !w.nah || (a.2 > 0. && (a.0 + b.0).abs() < 2.26) {
            continue;
        }
        let d = (b - a).kreuz(Y).eins();
        let p = (a + b) * 0.5;
        let h = w.los.zw(0.066, 0.173);
        let c = STEIN * w.los.zw(0.66, 1.076);
        let u = (b - a) * 0.489;
        let oben = p + Y * h;
        let vorne = oben + d * 0.086;
        let unten = p + d * 0.114 - Y * 0.164;
        w.flaeche(0.055, Erde, c, &[unten - u, unten + u, vorne + u * 0.92, vorne - u * 0.92]);
        w.flaeche(0.055, Erde, c * 1.19, &[vorne - u * 0.92, vorne + u * 0.92, oben + u * 0.89 - d * 0.123, oben - u * 0.89 - d * 0.123]);
        w.flaeche(0.055, Erde, c, &[oben - u * 0.89 - d * 0.123, oben + u * 0.89 - d * 0.123, p + u - d * 0.17, p - u - d * 0.17]);
        for r in [-1., 1.] {
            let mut q = [vorne + u * (0.92 * r), unten + u * r, p + u * r - d * 0.17, oben + u * (0.89 * r) - d * 0.123];
            if r < 0. {
                q.reverse();
            }
            w.flaeche(0.055, Erde, c * 0.82, &q[..3]);
            w.flaeche(0.055, Erde, c * 0.82, &[q[0], q[2], q[3]]);
        }
        if i % 3 == 0 {
            stein(w, p + d * 0.073, 0.157, h * 1.227);
        }
        if i % 5 == 2 {
            stein(w, p + d * 0.052 - Y * 0.277, 0.191, 0.186);
        }
        if i % 4 == 1 {
            gras(w, p - d * 0.211, 0.284);
        }
    }
    if w.nah {
        let (grund, c) = match art {
            Muehle | Backstube => (Z * (t * 0.434), KALK),
            Steinbruch => (Z * 1.68, STEIN),
            Schmiede => (Z * 1.49, METALL * 2.52),
            Saege | Holzfaeller => (Z * (t * 0.314), STROH * 1.52),
            _ => (Z * (t * 0.33), BODEN * 0.86),
        };
        for j in 0..4 {
            let p = grund + V(w.los.zw(-b * 0.23, b * 0.23), hoch + 0.004 + j as f32 * 0.001, w.los.zw(-0.52, 0.133));
            fleck(w, p, X * 0.661, Z * 0.324, farbe * 0.56 + c * 0.44);
            for _ in 0..11 {
                let q = p + V(w.los.zw(-0.71, 0.71), 0.008, w.los.zw(-0.325, 0.217));
                let x = kreis(w.los.zw(0., TAU)) * w.los.zw(0.045, 0.143);
                let d = x.kreuz(Y) * if matches!(art, Saege | Holzfaeller) { 0.24 } else { 0.76 };
                w.flaeche(0.934, Erde, c, &[q - x, q + d + Y * 0.019, q + x]);
                w.flaeche(0.934, Erde, c * 0.81, &[q - x, q + x, q - d]);
            }
        }
    }
    w.los = saat;
}

pub fn weide(w: &mut Werk) {
    let trog = V(3.756, 0., 3.583);
    fleck(w, trog + Y * 0.017, X * 2.08, Z * 1.42, BODEN * 1.22);
    fleck(w, V(0., 0.019, 5.88), X * 1.59, Z * 1.01, BODEN * 1.44);
    if !w.nah {
        return;
    }
    for _ in 0..54 {
        let p = V(w.los.zw(-6.46, 6.46), 0., w.los.zw(-6.46, 6.46));
        if (p - trog).lang() < 2.1 || (p.0.abs() < 1.6 && p.2 > 3.7) || (p.0 < -0.5 && p.2 < -1.3) {
            continue;
        }
        let h = w.los.zw(0.146, 0.394);
        gras(w, p, h);
        if h > 0.27 {
            for _ in 0..2 {
                let q = p + kreis(w.los.zw(0., TAU)) * w.los.zw(0.115, 0.33);
                gras(w, q, h * 0.763);
            }
        }
        if h > 0.331 {
            let a = p + Y * (1.37 * h);
            w.brett(0.971, GRUEN, p, a, 0.024);
            w.kranz(0.984, Pflanze, V(0.884, 0.218, 0.583), a, &[(0.026, -0.052), (0.063, 0.018), (0., 0.089)], 5);
        }
    }
}

// Keep the six interchangeable pitches and the approaches to the well open.
pub fn markt(w: &mut Werk) {
    let boden = Y * 0.044;
    let kreuz = V(-7.55, 0.044, 5.96);
    let stufen = if w.nah { 8 } else { 5 };
    w.kranz(0.114, Bruchstein, STEIN, kreuz, &[(0.863, 0.), (0.852, 0.195), (0.628, 0.196), (0.613, 0.401), (0., 0.401)], stufen);
    w.kranz(0.146, Bruchstein, STEIN * 0.83, kreuz, &[(0.375, 0.388), (0.321, 0.884), (0.397, 0.918), (0.384, 1.01), (0., 1.01)], stufen);
    w.block(0.302, Balken, EICHE, kreuz + Y * 2.236, V(0.23, 2.528, 0.231));
    w.block(0.424, Balken, EICHE, kreuz + Y * 2.71, V(1.621, 0.218, 0.178));
    let messing = V(1.729, 0.936, 0.269);
    for r in [-1., 1.] {
        w.balken(0.516, Brett, GRAUHOLZ, kreuz + Y * 3.54, kreuz + V(0.93 * r, 2.918, 0.), 0.103, 0.527);
        if w.nah {
            w.brett(0.45, HOLZ, kreuz + Y * 2.17, kreuz + V(0.53 * r, 2.71, 0.), 0.083);
            w.rund(0.737, Eisen, messing, kreuz + Y * 2.71, kreuz + V(0., 2.71, r * 0.136), 0.195);
        }
    }
    if w.nah {
        for y in [1.124, 2.031, 3.064] {
            w.block(0.748, Eisen, messing * 0.65, kreuz + Y * y, V(0.258, 0.061, 0.257));
        }
        let m = kreuz + Y * 2.71 + Z * 0.143;
        for i in 0..8 {
            let d = kreis(i as f32 * TAU / 8.);
            let a = X * d.0 + Y * d.2;
            let b = Z.kreuz(a) * 0.036;
            w.flaeche(0.752, Eisen, OXID, &[m + a * 0.18, m + a * 0.054 + b, m + a * 0.054 - b]);
        }
    }
    let p = V(5.96, 0.044, 7.76);
    w.block(0.126, Bruchstein, STEIN, p + Y * 0.118, V(0.609, 0.236, 0.571));
    w.pfahl(0.317, p + Y * 0.227, 1.969, 0.179);
    let m = p + V(0., 1.978, 0.171);
    w.brett(0.413, HOLZ, m - Z * 0.409, m + Z * 0.117, 0.13);
    w.brett(0.524, METALL, m - X * 1.117, m + X * 1.117, 0.064);
    if w.nah {
        w.rund(0.55, Eisen, messing, m + Z * 0.102, m + Z * 0.152, 0.091);
        w.brett(0.551, METALL, m + Z * 0.133, m + Z * 0.133 - Y * 0.349, 0.029);
        w.block(0.36, Balken, HOLZ, p + Y * 2.222, V(0.262, 0.104, 0.27));
        w.kranz(0.369, Eisen, messing, p, &[(0.104, 2.273), (0.123, 2.347), (0., 2.501)], 8);
    }
    for r in [-1., 1.] {
        let a = m + X * (r * 0.902);
        let b = a - Y * 0.765;
        w.kranz(0.712, Eisen, messing, b, &[(0., -0.147), (0.319, -0.05), (0.352, 0.), (0.316, 0.), (0., -0.114)], if w.nah { 10 } else { 5 });
        for j in 0..3 {
            w.brett(0.651, METALL, a, b + kreis(TAU * j as f32 / 3.) * 0.337, 0.021);
        }
    }
    let lager = V(-5.66, 0.044, -8.14);
    for r in [-1., 1.] {
        let a = lager + X * (r * 0.942);
        for s in [-1., 1.] {
            w.brett(0.379, EICHE, a + Z * (s * 0.341), a + Y * 0.679 + Z * (s * 0.129), 0.124);
        }
        w.block(0.463, Balken, HOLZ, a + Y * 0.67, V(0.116, 0.107, 0.794));
    }
    if !w.nah {
        w.block(0.951, Brett, GRAUHOLZ, lager + Y * 0.882, V(2.94, 0.348, 0.604));
        return;
    }
    for i in 0..5 {
        for j in -1..=1 {
            let z = j as f32 * 0.226;
            let x = w.los.zw(-0.15, 0.15);
            let c = GRAUHOLZ * w.los.zw(0.89, 1.38);
            w.block(0.951, Brett, c, lager + V(x, 0.752 + i as f32 * 0.069, z), V(2.96, 0.066, 0.218));
        }
    }
    w.tafel(0.119, Bruchstein, STEIN * 0.291, boden + V(5.05, 0.009, 0.), X * 3.94, -Z * 0.091);
    for i in 0..21 {
        let p = boden + X * (1.297 + i as f32 * 0.373);
        for r in [-1., 1.] {
            w.block(0.123, Bruchstein, STEIN * 0.735, p + V(0., 0.015, r * 0.121), V(0.36, 0.03, 0.072));
        }
        if i % 5 == 0 {
            for j in -1..=1 {
                w.block(0.741, Eisen, METALL, p + V(j as f32 * 0.106, 0.023, 0.), V(0.029, 0.014, 0.219));
            }
        }
    }
    for i in 0..13 {
        let a = kreis(i as f32 * 2.397);
        let p = a * (8.71 / a.0.abs().max(a.2.abs())) + boden;
        let r = w.los.zw(0.071, 0.187);
        stein(w, p, r, r * 0.58);
        gras(w, p + Z * r, 0.344);
        gras(w, p - X * r, 0.242);
    }
}
