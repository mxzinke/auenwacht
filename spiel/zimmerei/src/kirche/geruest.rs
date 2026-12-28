//! Scaffolds, the tread wheel, the crane and what hangs on it.
use super::*;

// Scaffolds

/// Two rows of poles with boards on every lift, along a wall. The frame stands on the ground at the wall, z looks away from it.
pub(crate) fn ruestung(w: &mut Werk, f: &dyn Fn(f32) -> f32, von: f32, bis: f32, hoch: f32, weg: f32) {
    let n = ((bis - von) / 2.2).round().max(1.) as i32;
    let lift = 1.95;
    let k = (hoch / lift).ceil() as i32;
    let tief = 0.95;
    for i in 0..=n {
        let x = von + (bis - von) * i as f32 / n as f32;
        for z in [weg, weg + tief] {
            // Poles are lashed on as it climbs.
            for j in 0..k {
                let (u, o) = (lift * j as f32 - if j == 0 { 0.4 } else { 0.1 }, lift * (j + 1) as f32 + if j + 1 == k { 0.9 } else { 0.12 });
                let dx = if j % 2 == 0 { 0. } else { 0.1 };
                let c = HOLZ * w.los.zw(0.72, 0.95);
                w.brett(f(u.max(0.) - 1.2).max(0.01), c, V(x + dx, u, z), V(x + dx, o, z), 0.12);
                if w.nah && j > 0 {
                    for h in [-0.03, 0.04] {
                        w.rund(f(u - 1.2).max(0.012), Balken, STROH, V(x + 0.05, u + 0.12 + h, z - 0.03), V(x + 0.05, u + 0.15 + h, z - 0.03), 0.12);
                    }
                }
            }
        }
    }
    for j in 1..=k {
        let y = lift * j as f32 - 0.1;
        let t = f(y - 2.).max(0.015);
        for i in if w.nah { 0..=n } else { 0..=0 } {
            let x = von + (bis - von) * i as f32 / n as f32;
            w.brett(t, EICHE, V(x, y - 0.12, weg - 0.2), V(x, y - 0.12, weg + tief + 0.2), 0.1);
        }
        let m = if w.nah { 4 } else { 1 };
        for i in 0..m {
            let b = (tief - 0.1) / m as f32;
            let (l, r) = (von - w.los.zw(0.1, 0.35), bis + w.los.zw(0.1, 0.35));
            let c = HOLZ * w.los.zw(0.8, 1.15);
            w.block(t + 0.003, Brett, c, V((l + r) * 0.5, y, weg + 0.05 + b * (i as f32 + 0.5)), V(r - l, 0.055, b - 0.015));
        }
        w.brett(t + 0.004, HOLZ * 0.85, V(von - 0.15, y + 0.95, weg + tief), V(bis + 0.15, y + 0.95, weg + tief), 0.085);
        if w.nah {
            // Braces in turns, and a ladder from lift to lift.
            let s = if j % 2 == 0 { 1. } else { -1. };
            let (a, b) = if s > 0. { (von, bis) } else { (bis, von) };
            w.brett(t + 0.004, HOLZ * 0.75, V(a, y - lift + 0.1, weg + tief + 0.08), V(a + (b - a) * 0.5, y, weg + tief + 0.08), 0.08);
            let x = if s > 0. { bis - 0.6 } else { von + 0.6 };
            let (u, o) = (V(x - 0.35, y - lift + 0.05, weg + 0.45), V(x + 0.35, y + 0.75, weg + 0.45));
            for d in [-0.2, 0.2] {
                w.brett(t + 0.005, HOLZ, u + Z * d, o + Z * d, 0.055);
            }
            for i in 1..8 {
                let p = u + (o - u) * (i as f32 / 8.);
                w.brett(t + 0.006, HOLZ * 0.9, p - Z * 0.2, p + Z * 0.2, 0.04);
            }
        }
    }
}
pub(super) fn geruest(w: &mut Werk, k: &Kirche, a: Abschnitt) {
    let m = Z * ((TH + TV) * 0.5);
    match a {
        A::Chor => {
            let f = zeit(0.03, 0.4, 0., CT);
            for s in [1f32, -1.] {
                w.lokal(V(s * CS, 0., (LH + CH) * 0.5), Z * -s, |w| ruestung(w, &f, -1.5, 1.5, 4.6, 0.42));
            }
            let g = zeit(0.03, 0.34, 0., AT);
            for i in [-1., 1.] {
                rundum(w, Z * CH, PI + i * 0.98, CS, |w| ruestung(w, &g, -1., 1., 3.6, 0.72));
            }
        }
        A::Langhaus => {
            let f = zeit(0.03, 0.22, 0., ST);
            for s in [1f32, -1.] {
                w.lokal(V(s * SS, 0., (TH + LH) * 0.5), Z * -s, |w| ruestung(w, &f, -4.4, 4.4, 3.4, 0.75));
            }
        }
        A::Turm => {
            let f = zeit(0.02, 0.405, 0., k.stube().1);
            for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
                if i != 2 {
                    w.lokal(m + u.kreuz(Y) * T, u, |w| {
                        let l = if i == 0 { T + 0.9 } else { T - 0.9 };
                        w.lokal(
                            X * if i == 1 {
                                0.55
                            } else if i == 3 {
                                -0.55
                            } else {
                                0.
                            },
                            X,
                            |w| ruestung(w, &f, -l, l, k.stube().1 - 1., if i == 0 { 1.3 } else { 0.78 }),
                        );
                    });
                }
            }
        }
        A::Dach => {
            // On the aisle roofs only a walk of boards on brackets.
            for s in [1f32, -1.] {
                w.lokal(V(s * MS, SO + 0.15, (TH + LH) * 0.5), Z * -s, |w| {
                    for i in 0..=5 {
                        let x = -4.2 + 1.68 * i as f32;
                        w.brett(0.02, EICHE, V(x, 0.75, 0.), V(x, 0.75, 1.05), 0.1);
                        w.brett(0.02, EICHE, V(x, 0.1, 0.05), V(x, 0.72, 0.85), 0.09);
                    }
                    for i in 0..if w.nah { 3 } else { 1 } {
                        let c = HOLZ * w.los.zw(0.8, 1.1);
                        w.block(0.03, Brett, c, V(0., 0.83, 0.25 + 0.28 * i as f32), V(9., 0.055, if w.nah { 0.27 } else { 0.8 }));
                    }
                });
            }
        }
        _ => {}
    }
}

// The crane

/// The great wheel two men walk in, in its frame, with the drum the rope runs onto. It turns about x.
pub fn tretrad() -> Bau {
    modell([2.4, 3.8], Los(9), |w, bau| {
        for x in [-0.85, 0.85] {
            for s in [-1., 1.] {
                w.brett(0.3, EICHE, V(x, -0.4, s * 1.35), V(x, RAD.1 + 0.05, s * 0.1), 0.2);
            }
            w.block(0.2, Balken, EICHE, V(x, 0.1, 0.), V(0.22, 0.2, 3.4));
            w.block(0.5, Balken, EICHE, V(x, RAD.1, 0.), V(0.2, 0.34, 0.5));
            w.block(0.4, Balken, EICHE, V(x, 0.95, 0.), V(0.14, 0.16, 1.7));
        }
        for z in [-1.5, 1.5] {
            w.block(0.22, Balken, EICHE, V(0., 0.1, z), V(2., 0.18, 0.2));
        }
        let rad = |w: &mut Werk, m: V| {
            let n = if w.nah { 20 } else { 10 };
            let d = |i: i32, r: f32| {
                let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                m + V(0., s * r, c * r)
            };
            for i in 0..n {
                let (a, b) = (d(i, RADIUS - 0.09), d(i + 1, RADIUS - 0.09));
                for x in [-0.55, 0.55] {
                    w.balken(1., Balken, HOLZ, a + X * x, b + X * x, 0.17, 0.1);
                    if i % (n / 5) == 0 {
                        w.brett(1., EICHE, m + X * x, a + X * x, 0.1);
                    }
                }
                let c = HOLZ * w.los.zw(0.75, 1.1);
                if w.nah {
                    // Boards to walk on, a lath on every one against slipping.
                    w.kasten(1., Brett, c, (a + b) * 0.5, X * 0.5, (b - a) * 0.48, (b - a).kreuz(X).eins() * -0.02);
                    w.brett(1., EICHE, a - (a - m).eins() * 0.05 - X * 0.48, a - (a - m).eins() * 0.05 + X * 0.48, 0.045);
                } else {
                    w.flaeche(1., Brett, c, &[a - X * 0.5, b - X * 0.5, b + X * 0.5, a + X * 0.5]);
                    w.flaeche(1., Brett, c * 0.7, &[a + X * 0.5, b + X * 0.5, b - X * 0.5, a - X * 0.5]);
                }
            }
            w.rund(1., Balken, EICHE, m - X * 0.98, m + X * 0.98, 0.14);
            for i in 0..if w.nah { 6 } else { 1 } {
                let x = -0.84 + if w.nah { 0.045 * i as f32 } else { 0.1 };
                w.rund(1., Tuch, STROH, m + X * (x + 0.0), m + X * (x + if w.nah { 0.04 } else { 0.25 }), 0.19);
            }
        };
        if w.nah {
            w.dreh(bau, Y * RAD.1, X, |w| rad(w, X * 0.));
        } else {
            rad(w, Y * RAD.1);
        }
        w.block(1., Balken, EICHE, V(0., 0.11, 0.), V(0.2, 0.18, 2.9));
    })
}
/// Where the wheel stands, and where the men in it have their feet.
pub const TRETRAD: [f32; 3] = [RAD.0, 0., RAD.2];
pub const TRITT: f32 = RAD.1 - RADIUS + 0.13;

/// The jib on top of the wall: a mast with a beam that leans out, `lang` metres to the side and `hoch` up.
pub fn ausleger(lang: f32, hoch: f32) -> Bau {
    modell([2. * lang, 1.6], Los(4), |w, _| {
        let spitze = V(0., hoch, lang);
        w.brett(0.5, EICHE, V(0., -0.5, 0.), V(0., hoch * 0.8, 0.), 0.24);
        w.brett(0.6, HOLZ, V(0., 0.15, 0.05), spitze, 0.2);
        w.brett(0.6, EICHE, V(0., hoch * 0.75, 0.), V(0., hoch * 0.86, lang * 0.8), 0.13);
        w.brett(0.7, EICHE, V(0., hoch * 0.75, 0.), V(0., 0.05, -1.25), 0.13);
        for s in [-1., 1.] {
            w.brett(0.55, EICHE, V(s * 0.85, -0.02, 0.), V(0., hoch * 0.45, 0.), 0.13);
        }
        w.block(0.5, Balken, EICHE, V(0., 0., 0.), V(2., 0.18, 0.2));
        w.block(0.5, Balken, EICHE, V(0., 0., -0.5), V(0.2, 0.18, 1.9));
        w.rund(1., Balken, METALL * 2., spitze - X * 0.09, spitze + X * 0.09, 0.2);
        if w.nah {
            for s in [-1., 1.] {
                w.block(0.9, Balken, EICHE, spitze + X * (s * 0.13), V(0.05, 0.42, 0.42));
            }
        }
    })
}
/// One metre of the rope, upwards.
pub fn kranseil() -> Bau {
    modell([0.1, 0.1], Los(1), |w, _| w.brett(1., STROH * 0.9, X * 0., Y, 0.045))
}
/// What hangs on the hook: a basket of stones, a dressed block, a beam, a bell. The origin is where the rope ends.
pub fn kranlast(sorte: u8) -> Bau {
    modell([1.6, 1.6], Los(sorte as u64 + 3), |w, _| {
        let seil = |w: &mut Werk, p: V| w.brett(1., STROH * 0.9, X * 0., p, 0.035);
        match sorte {
            0 => {
                w.kranz(1., Brett, HOLZ * 0.9, Y * -1.35, &[(0.3, 0.), (0.4, 0.42), (0.36, 0.42), (0.3, 0.3), (0., 0.3)], 10);
                for i in 0..if w.nah { 7 } else { 0 } {
                    let d = kreis(i as f32 * 2.4) * (0.06 + 0.03 * i as f32);
                    let c = steinton(w);
                    w.lokal(d + Y * (-0.95 + 0.02 * (i % 3) as f32), kreis(i as f32), |w| w.block(1., Bruchstein, c, X * 0., V(0.24, 0.17, 0.2)));
                }
                for i in 0..3 {
                    seil(w, kreis(TAU * i as f32 / 3.) * 0.37 - Y * 0.94);
                }
            }
            1 => {
                w.block(1., Erde, WERKSTEIN, Y * -1.1, V(0.85, 0.46, 0.5));
                for s in [-1., 1.] {
                    seil(w, V(s * 0.38, -0.86, 0.));
                    w.block(1., Eisen, METALL * 2., V(s * 0.4, -0.9, 0.), V(0.07, 0.16, 0.12));
                }
            }
            2 => {
                w.balken(1., Balken, EICHE * 1.2, V(-1.7, -1.15, 0.), V(1.7, -0.95, 0.), 0.24, 0.24);
                for s in [-1., 1.] {
                    seil(w, V(s * 0.6, -0.93 + s * 0.035, 0.));
                }
            }
            _ => {
                turm::bronze(w, 1., Y * -1.75, 0.66);
                seil(w, Y * -0.25);
            }
        }
        if w.nah {
            w.rund(1., Eisen, METALL * 2., Y * -0.05 - X * 0.03, Y * -0.05 + X * 0.03, 0.09);
        }
    })
}
/// What a mason on the scaffold dresses: a block on a low stand, its top where chisel and mallet meet.
pub fn werkstein() -> Bau {
    modell([0.6, 0.5], Los(31), |w, _| {
        w.block(1., Brett, HOLZ * 0.85, Y * 0.375, V(0.56, 0.05, 0.42));
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                w.brett(1., EICHE, V(x * 0.24, 0., z * 0.17), V(x * 0.19, 0.36, z * 0.12), 0.055);
            }
        }
        w.block(1., Erde, WERKSTEIN, V(0.02, 0.54, 0.), V(0.48, 0.28, 0.32));
        w.block(1., Bruchstein, SAND, V(-0.03, 0.725, 0.), V(0.36, 0.11, 0.28));
        for i in 0..7 {
            let d = kreis(i as f32 * 2.4) * (0.16 + 0.03 * i as f32);
            w.lokal(d + Y * 0.012, kreis(i as f32), |w| w.block(1., Erde, WERKSTEIN, X * 0., V(0.05, 0.025, 0.035)));
        }
    })
}
/// Coloured panes on their long way, standing in a crate full of straw. It rests on the ground like all goods.
pub fn glaskiste() -> Bau {
    modell([0.5, 0.4], Los(21), |w, _| {
        for s in [-1., 1.] {
            for i in 0..2 {
                let c = HOLZ * w.los.zw(0.85, 1.1);
                w.block(1., Brett, c, V(0., 0.065 + 0.11 * i as f32, s * 0.15), V(0.46, 0.09, 0.025));
                w.block(1., Brett, c, V(s * 0.215, 0.065 + 0.11 * i as f32, 0.), V(0.025, 0.09, 0.28));
            }
            for t in [-1., 1.] {
                w.block(1., Balken, EICHE, V(s * 0.215, 0.13, t * 0.15), V(0.05, 0.26, 0.05));
            }
        }
        w.block(1., Brett, HOLZ * 0.8, Y * 0.015, V(0.44, 0.03, 0.3));
        w.block(1., Stroh, STROH, Y * 0.13, V(0.4, 0.13, 0.26));
        let glas = [V(0.1, 0.34, 0.62), V(0.62, 0.1, 0.07), V(0.78, 0.5, 0.06), V(0.1, 0.42, 0.24)];
        for i in 0..3 {
            w.lokal(V(0.02 * i as f32 - 0.02, 0.2, 0.08 * (i as f32 - 1.)), kreis(FRAC_PI_2 + 0.04 * i as f32 - 0.04), |w| {
                w.block(1., Eisen, METALL, Y * 0.1, V(0.34, 0.3, 0.014));
                for k in 0..12 {
                    let (x, y) = ((k % 3) as f32 - 1., (k / 3) as f32 - 1.5);
                    // Pale panes, and a coloured one here and there.
                    let c = if (k * 5 + i * 3) % 4 == 0 { glas[(k + i) % 4] * 1.3 } else { V(0.52, 0.66, 0.6) * w.los.zw(0.8, 1.1) };
                    w.block(1., Putz, c, V(x * 0.107, 0.1 + y * 0.071, 0.), V(0.094, 0.058, 0.024));
                }
            });
        }
        for i in 0..if w.nah { 9 } else { 0 } {
            let a = V(w.los.zw(-0.18, 0.18), 0.2, w.los.zw(-0.12, 0.12));
            w.brett(1., STROH * 1.1, a, a + kreis(i as f32 * 2.1) * 0.1 + Y * 0.02, 0.012);
        }
    })
}
