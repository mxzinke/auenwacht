//! Small public places. Local coordinates of the seats and stocks also occur in erlass.rs.
use super::*;

fn pfahl(w: &mut Werk, bau: &mut Bau, p: V, h: f32, licht: bool) {
    w.block(0.25, Balken, EICHE, p + Y * (h / 2. - 0.16), V(0.19, h + 0.32, 0.19));
    w.block(0.38, Bruchstein, STEIN, p, V(0.39, 0.52, 0.39));
    w.block(0.49, Brett, HOLZ, p + Y * h, V(0.28, 0.09, 0.28));
    if licht {
        let korb = p + Y * (h + 0.24);
        dorf::laternenkorb(w, korb);
        bau.lichter.push(korb.ort());
    }
}

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Pranger => {
            for r in [-1., 1.] {
                pfahl(w, bau, X * r * 1.06, 1.98, r > 0.);
                w.block(0.42, Balken, EICHE, X * r * 1.06, V(0.28, 0.33, 1.8));
                for s in [-1., 1.] {
                    w.balken(0.46, Balken, HOLZ, V(r * 1.06, 0.1, s * 0.8), V(r * 1.06, 0.94, 0.), 0.11, 0.11);
                    w.block(0.65, Eisen, METALL, V(r * 1.06, 1.28 + s * 0.21, 0.), V(0.22, 0.08, 0.23));
                }
            }
            // Two planks cut out for the neck and hands.
            for s in [-1., 1.] {
                w.block(0.59, Brett, HOLZ, V(0., 1.32 + s * 0.235, 0.), V(2., 0.17, 0.13));
                for r in [-1., 1.] {
                    for (x, b) in [(0.306, 0.295), (0.835, 0.44)] {
                        w.block(0.58, Brett, HOLZ, V(x * r, 1.32 + s * 0.078, 0.), V(b, 0.151, 0.13));
                    }
                }
            }
        }
        Garten => {
            for r in [-1., 1.] {
                dorf::bank(w, V(1.25 * r, 0., -1.45), 2.);
                for x in [-0.8, 0.8] {
                    w.block(0.61, Balken, EICHE, V(1.25 * r + x, 0.54, -1.7), V(0.1, 1.12, 0.1));
                }
                w.block(0.74, Brett, haus::TANNE, V(1.25 * r, 0.93, -1.7), V(2., 0.27, 0.1));
                blumen::blumenkasten(w, V(1.25 * r, 1.06, -1.93), 1.96, Some(haus::TANNE));
                pfahl(w, bau, V(2.56 * r, 0., -1.83), 2., true);
                beet(w, r);
            }
            rankbogen(w);
            if !w.nah {
                w.block(0.31, Bruchstein, STEIN * 1.24, V(0., -0.07, 0.44), V(1.42, 0.22, 3.68));
                return;
            }
            for i in 0..7 {
                let z = i as f32 * 0.53 - 1.15;
                for r in [-1., 1.] {
                    let c = STEIN * w.los.zw(1.05, 1.52);
                    let x = 0.36 * r + 0.035 * (i as f32 * 2.).sin();
                    w.block(0.31, Bruchstein, c, V(x, -0.07, z), V(0.68, 0.22, 0.49));
                }
            }
        }
        Festplatz => {
            for i in 0..20 {
                let c = HOLZ * w.los.zw(0.81, 1.13);
                w.block(0.13 + 0.019 * i as f32, Brett, c, V(0., -0.085, (i as f32 - 9.5) * 0.3), V(6., 0.28, 0.292));
            }
            for r in [-1., 1.] {
                for s in [-1., 1.] {
                    pfahl(w, bau, V(r * 3., 0., s * 3.), 3.42, true);
                }
                dorf::bank(w, V(1.85 * r, 0.06, -2.61), 1.82);
                for i in 0..12 {
                    let p = |i: usize| {
                        let x = i as f32 * 0.5 - 3.;
                        V(x, 2.88 + 0.052 * x * x, 3. * r)
                    };
                    let (a, b) = (p(i), p(i + 1));
                    w.balken(0.69, Balken, EICHE, a, b, 0.03, 0.03);
                    let c = [haus::ROST, STROH, haus::TANNE][i % 3];
                    let m = (a + b) * 0.5 - Y * 0.55;
                    w.flaeche(0.86, Tuch, c, &[a, b, m]);
                    w.flaeche(0.86, Tuch, c, &[b, a, m]);
                }
            }
        }
        _ => unreachable!(),
    }
}

// The low front keeps the view from the benches open. The path between the beds stays clear.
fn beet(w: &mut Werk, r: f32) {
    let m = V(1.75 * r, 0., 0.89);
    w.block(0.33, Erde, V(0.25, 0.14, 0.064), m, V(1.68, 0.38, 2.43));
    if !w.nah {
        w.block(0.46, Brett, HOLZ, V(2.76 * r, 0.36, 0.43), V(0.12, 0.71, 3.62));
        w.block(0.53, Brett, HOLZ, V(1.83 * r, 0.28, 2.21), V(1.91, 0.56, 0.08));
        for i in 0..3 {
            for j in 0..4 {
                let p = m + V((i as f32 - 1.) * 0.54, 0.17, (j as f32 - 1.5) * 0.58);
                pflanze(w, j * 3 + i, p, 0.46, GRUEN, Some(if i == 1 { V(1.7, 0.5, 0.93) } else { V(2., 0.93, 0.29) }));
            }
        }
        return;
    }
    for d in [-1., 1.] {
        w.block(0.39, Bruchstein, STEIN, m + X * (0.85 * d), V(0.14, 0.48, 2.59));
        w.block(0.39, Bruchstein, STEIN, m + Z * (1.22 * d), V(1.66, 0.48, 0.14));
    }
    for i in 0..4 {
        let p = V(2.76 * r, 0., i as f32 * 1.17 - 1.33);
        w.block(0.46, Balken, EICHE, p + Y * 0.27, V(0.135, 1.02, 0.135));
        w.block(0.49, Brett, HOLZ, p + Y * 0.81, V(0.19, 0.065, 0.19));
    }
    for y in [0.26, 0.58] {
        w.block(0.49, Brett, HOLZ, V(2.76 * r, y, 0.43), V(0.07, 0.115, 3.55));
    }
    for i in 0..8 {
        let p = V((0.93 + i as f32 * 0.25) * r, 0., 2.23);
        w.block(0.54, Brett, HOLZ, p + Y * 0.21, V(0.16, 0.75, 0.06));
    }
    w.block(0.53, Balken, EICHE, V(1.83 * r, 0.34, 2.18), V(1.91, 0.09, 0.08));
    for i in 0..5 {
        for j in 0..7 {
            let a = m + V((i as f32 - 2.) * 0.31 * r + w.los.zw(-0.06, 0.06), 0.17, (j as f32 - 3.) * 0.32 + w.los.zw(-0.05, 0.05));
            let h = w.los.zw(0.24, 0.43) + 0.055 * i as f32;
            let kraut = (j < 2 && i < 3) || (j >= 4 && i >= 3);
            let farbe = if kraut { V(0.22, 0.45, 0.15) } else { GRUEN };
            let bunt = if (j < 3) == (r > 0.) { V(2.12, 0.24, 0.12) } else { V(0.97, 0.42, 1.96) };
            pflanze(w, i + j * 5, a, h, farbe, (!kraut).then_some(if (i + j) % 4 == 0 { V(2.2, 1.87, 1.23) } else { bunt }));
        }
    }
}

fn pflanze(w: &mut Werk, nr: usize, a: V, h: f32, gruen: V, bunt: Option<V>) {
    use blumen::{Seite::Vorn, Teil::*};
    let b = a + V(w.los.zw(-0.08, 0.08), h, w.los.zw(-0.08, 0.08));
    let c = gruen * w.los.zw(0.76, 1.3);
    w.topf(nr, Blatt, a, |w| {
        if w.nah {
            w.blaetter(a, b, c, 0.20, 0.49, Vorn);
            w.blaetter(a, b * 0.56 + a * 0.44, c * 0.72, 0.22, 0.62, Vorn);
        } else {
            w.tafel(0.98, Pflanze, c, (a + b) * 0.5, X * 0.32, (Y - Z) * 0.31);
        }
    });
    if let Some(farbe) = bunt {
        w.topf(nr, Bluete, a, |w| {
            let u = (Y + Z * 0.55 + X * (nr as f32).sin() * 0.43).eins();
            if w.nah {
                w.stern(b, u, farbe, 0.13, Vorn);
                w.auge(b, u, 0.13);
            } else {
                w.tafel(0.98, Pflanze, farbe, b, X * 0.105, (Y - Z) * 0.08);
            }
        });
    }
    if w.nah && nr % 2 == 0 {
        w.topf(nr, Reisig, a, |w| w.blaetter(a, b, haus::TANNE * 0.58, 0.16, 0.32, Vorn));
    }
}

fn rankbogen(w: &mut Werk) {
    let punkt = |i: usize| {
        let t = std::f32::consts::PI * i as f32 / 12.;
        V(2.14 * t.cos(), 1.72 + 0.95 * t.sin(), -2.08)
    };
    for r in [-1., 1.] {
        w.block(0.55, Balken, EICHE, V(2.14 * r, 0.74, -2.08), V(0.14, 2., 0.14));
        for j in 0..if w.nah { 5 } else { 0 } {
            pflanze(w, j, V(2.14 * r, 0.25 + j as f32 * 0.32, -2.), 0.36, GRUEN, (j % 2 == 1).then_some(V(2., 0.27, 0.4)));
        }
    }
    for i in 0..12 {
        let (a, b) = (punkt(i), punkt(i + 1));
        w.balken(0.61, Balken, HOLZ, a, b, 0.14, 0.13);
        if !w.nah {
            pflanze(w, i, a + Z * 0.08, 0.19, GRUEN, Some(V(2., 0.28, 0.51)));
            continue;
        }
        w.block(0.64, Brett, EICHE, a, V(0.09, 0.09, 0.55));
        for (j, p) in [a, (a + b) * 0.5].into_iter().enumerate() {
            pflanze(w, i * 2 + j, p + V(0., -0.09, 0.09), 0.25, GRUEN, (i % 3 != 1).then_some(V(2.07, 0.28, 0.51)));
        }
    }
}
