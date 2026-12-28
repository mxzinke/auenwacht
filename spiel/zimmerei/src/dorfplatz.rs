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
                for i in 0..3 {
                    w.lokal(V(2.51 * r, 0., -0.77 + i as f32 * 1.15), Z * r, |w| {
                        w.block(0.35, Bruchstein, STEIN, Y * 0.08, V(1.15, 0.45, 0.63));
                        blumen::blumenkasten(w, Y * 0.39, 1.12, Some(haus::ROST));
                    });
                }
                for i in 0..7 {
                    platz::gras(w, V(2.08 * r, 0., i as f32 * 0.46 - 0.68), 0.32);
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
