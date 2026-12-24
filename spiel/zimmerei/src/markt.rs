use super::*;
use std::f32::consts::PI;

const TUCH: [V; 6] = [V(0.085, 0.531, 0.903), OXID, V(0.236, 0.541, 0.076), V(1.644, 0.722, 0.062), V(0.692, 0.197, 0.647), V(0.129, 0.232, 0.354)];

/// Market-day goods are part of the stall, not permanent ground inventory.
pub fn stand(sorte: u8, saat: u64) -> Bau {
    let i = (sorte % 6) as usize;
    modell([2.4, 1.8], Los(saat), |w, bau| {
        bau.stufen = vec![(0.065, "Stangen"), (0.354, "Tisch"), (0.635, "Tuch"), (0.858, "Auslage")];
        bau.platz("haendler", V(0., 0., -0.372), 0.);
        let farbe = TUCH[i] * w.los.zw(0.875, 1.094);
        let h = w.los.zw(2.608, 2.77);
        for r in [-1., 1.] {
            w.pfahl(0.065, V(1.082 * r, -0.13, -0.813), h + 0.192, 0.101);
            let p = V(0., h - 0.311 * (1. + r), 0.808 * r);
            w.block(0.325, Balken, EICHE, p, V(2.373, 0.102, 0.093));
            for j in [-1., 1.] {
                let p = V(j * 0.916, -0.033, 0.445 + r * 0.283);
                w.pfahl(0.354, p, 0.864, 0.103);
                if w.nah {
                    w.brett(0.397, EICHE, p + Y * 0.464, p + V(-j * 0.424, 0.827, 0.), 0.071);
                }
            }
            if w.nah {
                w.block(0.393, Balken, HOLZ, V(0., 0.731, 0.445 + 0.283 * r), V(2.111, 0.137, 0.119));
                w.block(0.413, Balken, EICHE, V(0., 0.18, 0.445 + 0.283 * r), V(1.949, 0.091, 0.086));
            }
        }
        let n = if w.nah { 4 } else { 1 };
        for j in 0..n {
            w.block(0.43, Brett, HOLZ, V(0., 0.872, 0.451 + 0.796 * ((j as f32 + 0.5) / n as f32 - 0.5)), V(2.123, 0.088, 0.796 / n as f32 - 0.005));
        }
        dorf::markise(w, V(0., h, -0.807), 2.396, 1.616, farbe, 0.337);
        // Fringed counter cloth.
        w.tafel(0.635, Tuch, farbe, V(0., 0.634, 0.851), X * 1.036, Y * 0.282);
        if w.nah {
            for y in [0.392, 0.813] {
                w.tafel(0.649, Tuch, LEINEN, V(0., y, 0.855), X * 1.036, Y * 0.024);
            }
            for j in -5..=5 {
                let p = V(j as f32 * 0.177, 0.351, 0.851);
                w.flaeche(0.66, Tuch, if j % 2 == 0 { farbe } else { LEINEN }, &[p - X * 0.088, p - Y * 0.117, p + X * 0.088]);
            }
        }
        if i < 3 && w.nah {
            for r in [-1., 1.] {
                w.block(0.54, Brett, EICHE, V(0., 0.958, 0.451 + r * 0.367), V(2.127, 0.099, 0.041));
                w.block(0.544, Brett, EICHE, V(r * 1.031, 0.958, 0.451), V(0.046, 0.099, 0.714));
            }
        }
        if w.nah {
            match i {
                0 => fische(w),
                1 => brote(w),
                2 => gemuese(w),
                3 => bier(w),
                4 => stoffe(w),
                _ => werkzeug(w),
            }
        } else {
            for j in -1..=1 {
                let h = if i >= 3 { 0.35 } else { 0.188 };
                let c = [V(0.556, 0.813, 0.883), STROH, GRUEN, HOLZ, TUCH[(j + 3) as usize], METALL][i];
                w.block(0.958, Tuch, c, V(j as f32 * 0.631, 0.916 + h * 0.5, 0.441), V(0.562, h, 0.473));
            }
        }
        if w.nah {
            w.block(1., Brett, HOLZ, V(0.935, 1.041, 0.716), V(0.107, 0.27, 0.062));
            w.block(1., Tuch, LEINEN, V(0.871, 1.149, 0.747), V(0.316, 0.173, 0.048));
            for j in 0..i % 3 + 1 {
                w.tafel(1., Tuch, EICHE, V(0.821 + j as f32 * 0.049, 1.149, 0.774), X * 0.012, Y * 0.049);
            }
        } else {
            w.tafel(1., Tuch, LEINEN, V(0.871, 1.074, 0.76), X * 0.154, Y * 0.158);
        }
    })
}

fn fische(w: &mut Werk) {
    for j in -4..=4 {
        let c = V(0.682, 1.137, 1.324) * w.los.zw(0.732, 1.176);
        let p = V(j as f32 * 0.201 - 0.042, 1.016, 0.493);
        let u = kreis(w.los.zw(-0.174, 0.174));
        let v = Y.kreuz(u);
        let schwanz = p - u * 0.176;
        let profil = [(-0.177, 0.022), (-0.082, 0.075), (0.081, 0.101), (0.202, 0.083), (0.278, 0.021)];
        let punkt = |j: usize, t: f32| {
            let (z, d) = profil[j];
            p + u * z + v * (d * t.cos() * 0.757) + Y * (d * t.sin())
        };
        for j in 0..4 {
            for i in 0..8 {
                let t = PI * i as f32 / 4.;
                let e = t + PI * 0.25;
                let farbe = c * if i == 1 || i == 2 {
                    0.463
                } else if i < 4 {
                    0.717
                } else {
                    1.15
                };
                w.flaeche(0.86, Tuch, farbe, &[punkt(j, t), punkt(j, e), punkt(j + 1, e), punkt(j + 1, t)]);
            }
        }
        for r in [-1., 1.] {
            let a = schwanz - u * 0.159 + v * (0.092 * r);
            w.flaeche(0.87, Tuch, c * 0.61, &[schwanz + v * (r * 0.019), a, schwanz - u * 0.094]);
            w.flaeche(0.87, Tuch, c * 0.76, &[schwanz - u * 0.094, a, schwanz + v * (r * 0.019)]);
            w.block(0.91, Tuch, METALL, p + u * 0.232 + v * (r * 0.028) + Y * 0.044, V(0.025, 0.024, 0.021));
        }
    }
}

fn brote(w: &mut Werk) {
    for j in 0..9 {
        let p = V((j % 5) as f32 * 0.381 - 0.787, 0.914, 0.285 + (j / 5) as f32 * 0.337);
        let c = V(1.578, 0.653, 0.186) * w.los.zw(0.721, 1.168);
        w.kranz(0.86, Tuch, c, p, &[(0.125, 0.), (0.169, 0.069), (0.139, 0.136), (0.096, 0.174), (0., 0.194)], 10);
        for k in -1..=1 {
            w.brett(0.91, LEINEN, p + V(-0.091, 0.181, k as f32 * 0.047 - 0.022), p + V(0.091, 0.181, k as f32 * 0.047 + 0.022), 0.018);
        }
    }
}

fn gemuese(w: &mut Werk) {
    for j in 0..17 {
        let p = V((j % 9) as f32 * 0.221 - 0.889, 0.915, 0.278 + (j / 9) as f32 * 0.301);
        let c = [V(0.348, 0.712, 0.112), OXID, V(0.609, 0.844, 0.12)][(j % 9) / 3] * w.los.zw(0.771, 1.243);
        w.kranz(0.871, Tuch, c, p, &[(0.052, 0.), (0.119, 0.108), (0.083, 0.19), (0., 0.218)], 7);
        for k in 0..3 {
            let r = kreis(j as f32 + k as f32 * 2.094);
            let a = p + r * 0.066 + Y * 0.154;
            w.flaeche(0.908, Tuch, GRUEN, &[a - X * 0.047, a + X * 0.047, a + Y * 0.112 + r * 0.069]);
        }
    }
}
fn bier(w: &mut Werk) {
    for r in [-1., 1.] {
        let p = V(r * 0.581, 0.913, 0.32);
        w.kranz(0.865, Brett, HOLZ, p, &[(0.18, 0.), (0.218, 0.253), (0.186, 0.54), (0., 0.54)], 12);
        for (h, a) in [(0.064, 0.199), (0.256, 0.225), (0.43, 0.204)] {
            w.kranz(0.913, Balken, METALL, p, &[(a, h), (a, h + 0.046)], 12);
        }
        w.brett(0.927, EICHE, p + Y * 0.181, p + V(0., 0.181, 0.341), 0.054);
    }
    for j in -2..=2 {
        let p = V(j as f32 * 0.195, 0.915, 0.719);
        w.kranz(0.935, Brett, STROH, p, &[(0.076, 0.), (0.069, 0.194), (0., 0.194)], 8);
        w.kranz(0.945, Tuch, LEINEN, p, &[(0.068, 0.193), (0.073, 0.211), (0., 0.231)], 8);
    }
}
fn stoffe(w: &mut Werk) {
    for i in 0..3 {
        for j in 0..(i + 2) {
            let p = V(i as f32 * 0.613 - 0.65, 0.967 + j as f32 * 0.106, 0.371);
            let c = TUCH[(i * 3 + j) % 6];
            w.block(0.862 + j as f32 * 0.023, Tuch, c, p, V(0.561, 0.109, 0.548));
            w.rund(0.862 + j as f32 * 0.023, Tuch, c * 1.128, p + Z * 0.271 - X * 0.281, p + Z * 0.271 + X * 0.281, 0.056);
            for r in [-1., 1.] {
                w.block(0.971, Tuch, LEINEN, p + X * (r * 0.164) + Z * 0.321, V(0.038, 0.092, 0.023));
            }
        }
    }
}
fn werkzeug(w: &mut Werk) {
    w.block(0.859, Brett, HOLZ, V(0., 1.16, 0.134), V(1.907, 0.488, 0.089));
    for i in -3..=3 {
        let p = V(i as f32 * 0.269, 0.916, 0.533);
        let q = p + V(0.065, 0.533, -0.341);
        w.brett(0.879, HOLZ, p, q, 0.048);
        let c = V(0.273, 0.316, 0.366);
        w.block(0.916, Balken, c, q, V(0.207, 0.101, 0.124));
        if i % 2 == 0 {
            w.balken(0.916, Balken, c, q + X * 0.082, q + V(0.147, 0.031, 0.), 0.162, 0.071);
        }
    }
    for j in -3..=3 {
        let p = V(j as f32 * 0.232, 0.944, 0.731);
        for i in 0..6 {
            let a = |i| kreis(PI * (i as f32 / 4.5 - 0.667)) * 0.086 + p;
            w.brett(0.947, METALL, a(i), a(i + 1), 0.042);
        }
    }
}
