use super::*;

/// Blue, red, green, yellow, violet, slate: by what is sold below it.
pub(crate) const TUCH: [V; 6] = [V(0.085, 0.531, 0.903), OXID, V(0.236, 0.541, 0.076), V(1.644, 0.722, 0.062), V(0.692, 0.197, 0.647), V(0.129, 0.232, 0.354)];

/// How bright the cloth of a stall is and how high its rear beam lies, the first that is diced for it.
pub fn masse(w: &mut Werk) -> (f32, f32) {
    (w.los.zw(0.875, 1.094), w.los.zw(2.608, 2.77))
}
/// Market-day goods are part of the stall, not permanent ground inventory.
pub fn stand(sorte: u8, saat: u64) -> Bau {
    let i = (sorte % 6) as usize;
    modell([2.4, 1.8], Los(saat), |w, bau| {
        bau.stufen = vec![(0.065, "Stangen"), (0.354, "Tisch"), (0.635, "Tuch"), (0.858, "Auslage")];
        bau.platz("haendler", V(0., 0., -0.372), 0.);
        let (hell, h) = masse(w);
        let farbe = TUCH[i] * hell;
        for r in [-1., 1.] {
            w.pfahl(0.065, V(1.082 * r, -0.13, -0.813), h + 0.1, 0.101);
            let p = V(0., h - 0.05 - 0.326 * (1. + r), 0.808 * r);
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
        // What did not fit on the table.
        if w.nah {
            w.lokal(V(-0.86, 0., -0.34), kreis(1.45), |w| {
                for y in [0.09, 0.26, 0.43] {
                    for s in [-1., 1.] {
                        let c = HOLZ * w.los.zw(0.8, 1.15);
                        w.block(0.44, Brett, c, V(0., y, s * 0.21), V(0.5, 0.15, 0.035));
                        w.block(0.44, Brett, c * 0.95, V(s * 0.24, y, 0.), V(0.035, 0.15, 0.4));
                    }
                }
                w.block(0.439, Brett, STROH * 0.8, Y * 0.2, V(0.46, 0.38, 0.4));
            });
            let korb = V(0.86, 0., -0.3);
            w.kranz(0.445, Brett, STROH * 0.75, korb, &[(0., 0.), (0.2, 0.), (0.27, 0.2), (0.25, 0.34), (0.22, 0.34), (0.2, 0.26), (0., 0.26)], 12);
            w.kranz(0.447, Brett, STROH * 0.5, korb, &[(0.25, 0.32), (0.28, 0.35), (0.25, 0.38), (0.22, 0.35)], 12);
        }
        dorf::markise(w, V(0., h, -0.807), 2.396, 1.616, farbe, 0.337);
        // The rain runs down the stripes and off the tip of each tongue.
        for j in 0..9 {
            bau.platz("traufe", V((j as f32 + 0.5) / 9. * 2.396 - 1.198, h - 0.86, 0.88), 0.);
        }
        // Fringed counter cloth.
        for j in 0..4 {
            w.tafel(0.605 + 0.01 * j as f32, Tuch, farbe, V(0., 0.8455 - 0.141 * j as f32, 0.851), X * 1.036, Y * 0.0705);
        }
        if w.nah {
            for y in [0.392, 0.813] {
                w.tafel(0.649, Tuch, LEINEN, V(0., y, 0.855), X * 1.036, Y * 0.024);
            }
            for j in -5..=5 {
                let p = V(j as f32 * 0.177, 0.351, 0.851);
                w.lose_vorn(p.1, |w| w.flaeche(0.66, Tuch, if j % 2 == 0 { farbe } else { LEINEN }, &[p - X * 0.088, p - Y * 0.117, p + X * 0.088]));
            }
        }
        if i < 3 && w.nah {
            for r in [-1., 1.] {
                w.block(0.54, Brett, EICHE, V(0., 0.958, 0.451 + r * 0.367), V(2.127, 0.099, 0.041));
                w.block(0.544, Brett, EICHE, V(r * 1.031, 0.958, 0.451), V(0.046, 0.099, 0.714));
            }
        }
        if w.nah {
            // The goods themselves are laid out by the game, only their stands belong here.
            if i == 5 {
                w.block(0.859, Brett, HOLZ, V(0., 1.16, 0.134), V(1.907, 0.488, 0.089));
            }
            if i == 3 {
                for r in [-1., 1.] {
                    w.block(0.865, Balken, EICHE, V(r * 0.6, 0.945, 0.3), V(0.42, 0.058, 0.3));
                }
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
