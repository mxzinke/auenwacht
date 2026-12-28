//! Small things people leave around a house. Origin at the wall, +z looks away from it.
use super::*;
use blumen::Seite;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Spur {
    /// 0 fir with berries, 1 straw and ears, 2 meadow flowers.
    Kranz(u8),
    Trauerflor,
    /// 0 spring, 1 summer, 2 asters of autumn.
    Kuebel(u8),
    Kuerbisse,
    /// A ladder against an apple tree, whose trunk is the origin, and two baskets, one full.
    Apfelernte,
    Kraeuter,
    /// A braid of onions with many skins.
    Zwiebeln,
    Besen,
    Schneeschippe,
    Spielzeug,
    /// Boards nailed across the shutters.
    Vernagelt,
    Scherben,
    /// The rack beside the wall, filled as far as the stock goes.
    Holz(u8),
    /// The two posts and the empty line.
    Leine,
    Loeschtrog,
    Schleifstein,
    Hackklotz,
    Saegemehl,
    Reisig,
    Dauben,
    Muehlstein,
    Pflug,
    Salzkorb,
    /// The block by the rack of a home, the axe is in somebody's hands or indoors.
    Klotz,
    /// The butt under the eaves: 0 bare wood, 1 painted blue, 2 weathered.
    Regentonne(u8),
    Leiter,
    /// Empty crates, one across the others.
    Kisten,
    Koerbe,
    /// The washtub with its board, scrubbed and set to dry.
    Zuber,
    Schubkarre,
    /// Hollyhocks along the wall: the season (0 to 2), and which colour.
    Stockrosen(u8, u8),
    /// A bucket new from the cooper, large or small.
    Eimer(u8),
    /// Balls of yarn beside the loom.
    Garnkorb,
    /// A finished rug over the pole at the house of the craftsmen, by its pattern (weberei::MUSTER).
    Teppich(u8),
}
use Spur::*;
impl Spur {
    /// One of each kind and season: for the tests, and for `leg` in bild::live.
    pub const ALLE: [Self; 45] = [
        Kranz(0),
        Kranz(1),
        Kranz(2),
        Trauerflor,
        Kuebel(0),
        Kuebel(1),
        Kuebel(2),
        Kuerbisse,
        Apfelernte,
        Kraeuter,
        Zwiebeln,
        Besen,
        Schneeschippe,
        Spielzeug,
        Vernagelt,
        Scherben,
        Holz(0),
        Holz(3),
        Holz(6),
        Leine,
        Loeschtrog,
        Schleifstein,
        Hackklotz,
        Saegemehl,
        Reisig,
        Dauben,
        Muehlstein,
        Pflug,
        Salzkorb,
        Klotz,
        Regentonne(0),
        Regentonne(1),
        Regentonne(2),
        Leiter,
        Kisten,
        Koerbe,
        Zuber,
        Schubkarre,
        Stockrosen(0, 0),
        Stockrosen(1, 1),
        Stockrosen(2, 2),
        Eimer(0),
        Eimer(1),
        Garnkorb,
        Teppich(0),
    ];
}

const TANNE: V = V(0.045, 0.19, 0.062);
const ORANGE: V = V(2.35, 0.62, 0.045);

pub fn spur(was: Spur, saat: u64) -> Bau {
    modell([1., 1.], Los(saat * 91 + 5), |w, _| {
        baue(w, was);
        let ende = w.netze.iter().flat_map(|n| &n.folge).copied().fold(0.01, f32::max);
        w.netze.iter_mut().flat_map(|n| &mut n.folge).for_each(|f| *f /= ende);
    })
}
fn eimer(w: &mut Werk, p: V, r: f32, h: f32, inhalt: V) {
    let n = if w.nah { 12 } else { 6 };
    w.kranz(0.7, Brett, HOLZ, p, &[(r * 0.82, 0.), (r, h), (r * 0.87, h), (r * 0.8, h * 0.82), (0., h * 0.82)], n);
    if w.nah {
        for t in [0.14, 0.74] {
            w.kranz(0.8, Eisen, METALL * 2., p, &[(r * (0.84 + 0.18 * t), h * t), (r * (0.85 + 0.18 * t), h * (t + 0.09))], n);
        }
    }
    w.kranz(0.9, Erde, inhalt, p, &[(r * 0.84, h * 0.86), (0., h * 0.88)], n);
}
/// A thin stick between two points, round when seen from near.
fn stab(w: &mut Werk, c: V, a: V, b: V, r: f32) {
    if w.nah { w.rund(0.8, Balken, c, a, b, r) } else { w.brett(0.8, c, a, b, r * 1.8) }
}
pub fn kuerbis(w: &mut Werk, f: f32, p: V, r: f32, ton: V) {
    // Eight lobes with a furrow between them, and light that runs over each of them softly.
    let n = if w.nah { 32 } else { 7 };
    let profil: &[(f32, f32)] = if w.nah {
        &[(0.3, 0.), (0.72, 0.1), (0.95, 0.36), (1., 0.68), (0.9, 0.98), (0.66, 1.2), (0.34, 1.28), (0.1, 1.2)]
    } else {
        &[(0.45, 0.), (0.95, 0.35), (0.86, 1.1), (0., 1.29)]
    };
    let furche = |j: f32| if n == 32 { (j * TAU / 8.).cos().max(0.).powi(3) } else { 0. };
    let punkt = |j: f32, (a, y): (f32, f32)| p + werk::kreis(j * TAU / n as f32) * (r * a * (1. - 0.15 * furche(j))) + Y * (r * y * (1. - 0.055 * a * furche(j)));
    let glatt = |j: f32, i: usize| {
        let (a, b) = (profil[i.saturating_sub(1)], profil[(i + 1).min(profil.len() - 1)]);
        (punkt(j + 0.5, profil[i]) - punkt(j - 0.5, profil[i])).kreuz(punkt(j, b) - punkt(j, a)).eins()
    };
    for j in 0..n {
        let (j, k) = (j as f32, j as f32 + 1.);
        for i in 0..profil.len() - 1 {
            let (q, o) = (profil[i], profil[i + 1]);
            let (mut e, mut v, mut c) =
                (vec![punkt(j, q), punkt(k, q), punkt(k, o), punkt(j, o)], vec![glatt(j, i), glatt(k, i), glatt(k, i + 1), glatt(j, i + 1)], vec![j, k, k, j]);
            if o.0 <= 0. {
                (e.truncate(3), v.truncate(3), c.truncate(3));
            }
            w.gebogen(f, Tuch, ton, &e, if n == 32 { &v } else { &[] }, 0.);
            w.toene(Tuch, &c.iter().map(|&j| ton * (1.06 - 0.36 * furche(j))).collect::<Vec<_>>());
        }
    }
    if w.nah {
        let (gruen, fuss) = (V(0.42, 0.44, 0.12), p + Y * (r * 1.16));
        let knick = fuss + V(r * 0.06, r * 0.3, r * 0.03);
        w.kranz(f, Tuch, gruen, fuss, &[(r * 0.24, 0.), (r * 0.12, r * 0.12), (r * 0.09, r * 0.3)], 7);
        w.rund(f, Tuch, gruen * 1.15, knick - Y * 0.01, knick + V(r * 0.2, r * 0.13, r * 0.06), r * 0.085);
    }
}
fn baue(w: &mut Werk, was: Spur) {
    let mut los = w.los;
    match was {
        Kranz(sorte) => {
            let r = 0.24;
            let n = if w.nah { 30 } else { 9 };
            let c = [TANNE, V(1.5, 0.78, 0.2), GRUEN * 1.1][sorte as usize % 3];
            for j in 0..n {
                let a = j as f32 * TAU / n as f32;
                let quer = [0.35, -0.05, -0.4][j % 3];
                let m = V(a.sin(), a.cos(), 0.) * (r + 0.02 * quer) + Z * 0.03;
                // Bound round the hoop, every tuft over the foot of the one before.
                let d = V(a.cos() + a.sin() * quer, -a.sin() + a.cos() * quer, 0.35 + 0.2 * (j as f32 * 2.1).sin());
                let ton = c * los.zw(0.7, 1.35);
                if w.nah {
                    w.blaetter(m - d * 0.03, m + d * 0.1, ton, 0.075, [0.24, 0.2, 0.42][sorte as usize % 3], Seite::Vorn)
                } else {
                    w.laub(m - d * 0.08, m + d * 0.08, ton, 0.1)
                }
            }
            if w.nah {
                let punkte: &[V] = match sorte % 3 {
                    0 => &[OXID * 1.3],
                    1 => &[OXID * 1.3, V(1.9, 0.75, 0.1), OXID],
                    _ => &[V(2.4, 2.3, 1.9), V(2.3, 1.35, 0.1), V(1.1, 0.25, 1.4), OXID * 1.4],
                };
                for j in 0..9 {
                    let a = j as f32 * TAU / 9. + 0.2;
                    let m = V(a.sin() * r, a.cos() * r, 0.105);
                    let (c, hin) = (punkte[j % punkte.len()], V(a.sin() * 0.4, a.cos() * 0.4, 1.).eins());
                    // Blossoms are larger than berries, and they get no red ribbon: that belongs to winter.
                    if sorte % 3 == 2 {
                        w.stern(m, hin, c, 0.05, Seite::Vorn);
                        w.auge(m, hin, 0.05);
                    } else {
                        for k in 0..3 {
                            let q = m + V((k as f32 * 2.1 + a).sin() * 0.02, (k as f32 * 2.1 + a).cos() * 0.02, 0.);
                            w.laub(q - Y * 0.014, q + Y * 0.014, c * [1., 0.8, 1.15][k], 0.015);
                        }
                    }
                }
                let band = if sorte % 3 == 2 { V(1.9, 1.35, 0.4) } else { OXID };
                // Two loops and a knot, and the ends flutter.
                for s in [-1., 1.] {
                    w.kasten(0.95, Tuch, band, V(0.052 * s, -r - 0.03, 0.105), V(0.05, 0.022 * s, 0.), V(-0.006 * s, 0.03, 0.), Z * 0.014);
                    w.vorhang(-r - 0.04, 0.55, |w| {
                        let p = |t: f32| V((0.012 + 0.05 * t) * s, -r - 0.045 - 0.21 * t, 0.105);
                        for (a, b) in [(0., 0.35), (0.35, 0.7), (0.7, 1.)] {
                            let k = X * 0.02;
                            let (a, b) = (p(a), p(b));
                            w.flaeche(0.95, Tuch, band * 0.9, &[b - k, b + k, a + k, a - k]);
                            w.flaeche(0.95, Tuch, band * 0.6, &[a - k, a + k, b + k, b - k]);
                        }
                    });
                }
                w.block(0.96, Tuch, band * 0.8, V(0., -r - 0.03, 0.115), V(0.03, 0.045, 0.03));
            }
        }
        Regentonne(art) => {
            let c = [HOLZ * 0.9, BLAU * 1.1, GRAUHOLZ][art as usize % 3];
            let p = V(0., 0., 0.4);
            let n = if w.nah { 16 } else { 7 };
            let bauch = |y: f32| 0.262 + 0.062 * (y / 0.86 * PI).sin();
            let mut profil: Vec<(f32, f32)> = [0., 0.2, 0.43, 0.66, 0.86].map(|y| (bauch(y), y)).to_vec();
            profil.extend([(0.232, 0.86), (0.225, 0.76), (0., 0.765)]);
            // Every other stave a little darker, so that it is no pot.
            for j in 0..n {
                let ton = c * los.zw(0.78, 1.16);
                for q in profil[..5].windows(2) {
                    let e = |j: usize, (r, y): (f32, f32)| p + werk::kreis(j as f32 * TAU / n as f32) * r + Y * y;
                    w.flaeche(0.6, Brett, ton, &[e(j, q[0]), e(j + 1, q[0]), e(j + 1, q[1]), e(j, q[1])]);
                }
            }
            w.kranz(0.7, Brett, c * 0.7, p, &profil[4..7], n);
            w.wasser(|w| w.kranz(0.95, Erde, V(0.05, 0.085, 0.10), p, &[(0.226, 0.77), (0., 0.772)], n));
            for y in if w.nah { &[0.1, 0.3, 0.6, 0.77][..] } else { &[0.3, 0.6][..] } {
                w.kranz(0.8, Eisen, METALL * 1.6, p, &[(bauch(*y) + 0.007, *y), (bauch(y + 0.045) + 0.007, y + 0.045)], n);
            }
            if w.nah {
                // The ladle hangs over the rim.
                w.brett(0.9, HOLZ * 1.2, p + V(0.17, 0.70, 0.05), p + V(0.33, 1.02, 0.12), 0.026);
                w.block(0.4, Bruchstein, STEIN * 0.8, p - Y * 0.03, V(0.62, 0.1, 0.6));
            }
        }
        Leiter => {
            let (fuss, kopf) = (0.86, 2.75);
            let p = |x: f32, t: f32| V(x * (1. - 0.12 * t), kopf * t, fuss + (0.07 - fuss) * t);
            for x in [-0.23, 0.23] {
                stab(w, HOLZ * 0.8, p(x, -0.01), p(x, 1.), 0.031);
            }
            for i in 0..9 {
                let t = 0.09 + i as f32 * 0.105;
                stab(w, HOLZ * los.zw(0.85, 1.2), p(-0.27, t), p(0.27, t), 0.018);
            }
        }
        Kisten => {
            let kiste = |w: &mut Werk, m: V, dreh: f32, b: V, c: V| {
                w.lokal(m, werk::kreis(dreh), |w| {
                    w.flaeche(0.5, Brett, c * 0.3, &[V(-b.0, 0.03, b.2), V(b.0, 0.03, b.2), V(b.0, 0.03, -b.2), V(-b.0, 0.03, -b.2)]);
                    let latten = if w.nah { 3 } else { 1 };
                    for j in 0..latten {
                        let h = b.1 / latten as f32;
                        let y = h * (j as f32 + 0.5);
                        let ton = c * (0.88 + 0.13 * ((j * 7 + 3) % 4) as f32 * 0.5);
                        for r in [-1., 1.] {
                            w.block(0.6, Brett, ton, V(0., y, r * b.2), V(b.0 * 2., h * 0.86, 0.022));
                            w.block(0.6, Brett, ton * 0.9, V(r * b.0, y, 0.), V(0.022, h * 0.86, b.2 * 2.));
                        }
                    }
                    if w.nah {
                        for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                            w.block(0.55, Balken, c * 0.6, V(x * (b.0 - 0.025), b.1 * 0.5, z * (b.2 - 0.025)), V(0.05, b.1 * 1.03, 0.05));
                        }
                    }
                });
            };
            kiste(w, V(-0.33, 0., 0.36), PI * 0.5 + 0.06, V(0.29, 0.36, 0.22), HOLZ * 0.95);
            kiste(w, V(0.32, 0., 0.33), PI * 0.5 - 0.11, V(0.27, 0.33, 0.21), GRAUHOLZ * 1.3);
            kiste(w, V(-0.04, 0.365, 0.33), PI * 0.5 + 0.21, V(0.26, 0.3, 0.2), HOLZ * 0.78);
        }
        Koerbe => {
            let n = if w.nah { 14 } else { 6 };
            for (x, z, r, h, c) in [(-0.24, 0.36, 0.27, 0.34, STROH * 0.62), (0.26, 0.31, 0.21, 0.42, STROH * 0.44)] {
                let p = V(x, 0., z);
                w.kranz(0.6, Stroh, c, p, &[(r * 0.72, 0.), (r * 0.94, h * 0.5), (r, h), (r * 0.9, h), (r * 0.82, h * 0.4), (0., 0.05)], n);
                if w.nah {
                    for y in [0.12, 0.38, 0.64, 0.98] {
                        let a = r * (0.72 + 0.28 * y) + 0.012;
                        w.kranz(0.8, Stroh, c * 1.5, p, &[(a, h * y - 0.018), (a + 0.012, h * y), (a, h * y + 0.018)], n);
                    }
                    let henkel = |i: i32| p + V((i as f32 * PI / 8.).cos() * r * 0.96, h + (i as f32 * PI / 8.).sin() * r * 0.8, 0.);
                    for i in 0..8 {
                        w.brett(0.9, c * 1.2, henkel(i), henkel(i + 1), 0.024);
                    }
                }
            }
        }
        Zuber => {
            // Leans on its side against the wall, the board beside it.
            let neig = 1.22f32;
            let m = V(-0.1, 0.44, 0.24);
            let n = if w.nah { 18 } else { 8 };
            let (vor, hoch) = (V(0., neig.cos(), neig.sin()), V(0., neig.sin(), -neig.cos()));
            let e = |j: usize, r: f32, h: f32| {
                let a = j as f32 * TAU / n as f32;
                m + X * (a.sin() * r) + hoch * (a.cos() * r) + vor * h
            };
            for j in 0..n {
                let c = HOLZ * los.zw(0.8, 1.15);
                w.flaeche(0.6, Brett, c, &[e(j, 0.38, -0.12), e(j, 0.43, 0.2), e(j + 1, 0.43, 0.2), e(j + 1, 0.38, -0.12)]);
                w.flaeche(0.6, Brett, c * 0.7, &[e(j + 1, 0.35, -0.08), e(j + 1, 0.4, 0.2), e(j, 0.4, 0.2), e(j, 0.35, -0.08)]);
                w.flaeche(0.6, Brett, c, &[e(j, 0.43, 0.2), e(j, 0.4, 0.2), e(j + 1, 0.4, 0.2), e(j + 1, 0.43, 0.2)]);
                w.flaeche(0.6, Brett, HOLZ * 0.6, &[m - vor * 0.08, e(j + 1, 0.35, -0.08), e(j, 0.35, -0.08)]);
                if w.nah {
                    for h in [-0.05, 0.13] {
                        let r = 0.38 + 0.05 * (h + 0.12) / 0.32 + 0.007;
                        w.flaeche(0.8, Eisen, METALL * 1.7, &[e(j, r, h), e(j, r + 0.005, h + 0.035), e(j + 1, r + 0.005, h + 0.035), e(j + 1, r, h)]);
                    }
                }
            }
            w.kasten(0.8, Brett, HOLZ * 1.25, V(0.5, 0.36, 0.17), X * 0.15, V(0., 0.36, -0.1), V(0., 0.004, 0.013));
            if w.nah {
                for i in 0..9 {
                    let t = i as f32 / 8. - 0.35;
                    w.brett(0.9, HOLZ * 0.8, V(0.37, 0.36 + t * 0.44, 0.187 - t * 0.12), V(0.63, 0.36 + t * 0.44, 0.187 - t * 0.12), 0.018);
                }
            }
        }
        Schubkarre => {
            let c = HOLZ * 0.85;
            for r in [-1., 1.] {
                stab(w, c, V(r * 0.09, 0.26, 0.95), V(r * 0.3, 0.42, -0.02 + 0.24), 0.026);
                w.brett(0.6, c * 0.8, V(r * 0.24, 0.37, 0.42), V(r * 0.27, 0., 0.38), 0.05);
                w.kasten(0.7, Brett, c * 1.15, V(r * 0.27, 0.5, 0.56), V(0.015, 0., 0.), V(r * 0.05, 0.13, 0.), Z * 0.27);
            }
            w.kasten(0.7, Brett, c, V(0., 0.385, 0.56), X * 0.23, Y * 0.012, Z * 0.28);
            w.kasten(0.7, Brett, c * 1.1, V(0., 0.5, 0.84), X * 0.27, V(0., 0.13, 0.04), Z * 0.012);
            let n = if w.nah { 14 } else { 7 };
            w.rund(0.8, Balken, c * 0.8, V(-0.03, 0.24, 1.02), V(0.03, 0.24, 1.02), 0.21);
            for i in 0..n {
                let q = |i: usize| V(0., 0.24 + (i as f32 * TAU / n as f32).cos() * 0.222, 1.02 + (i as f32 * TAU / n as f32).sin() * 0.222);
                w.brett(0.9, METALL * 1.5, q(i), q(i + 1), 0.045);
            }
        }
        Eimer(k) => brunnen::eimer(w, 0.98, V(0., 0., 0.), [1.15, 0.9][k as usize % 2]),
        Garnkorb => weberei::korb(w, V(0., 0., 0.), 0.19),
        Teppich(muster) => weberei::teppich(w, muster as usize),
        Stockrosen(jahr, sorte) => {
            let bunt = [[V(2.1, 0.45, 0.85), V(2.4, 1.2, 1.4)], [V(1.25, 0.07, 0.16), V(2.2, 0.32, 0.4)], [V(2.5, 2.1, 1.4), V(2.4, 1.4, 0.35)]][sorte as usize % 3];
            let gruen = [V(0.28, 0.5, 0.1), GRUEN * 1.05, V(0.62, 0.5, 0.15)][jahr as usize % 3];
            let n = if w.nah { 7 } else { 4 };
            // The tall ones bend from the root.
            w.wiegend(
                |p| 0.5 * p.1.max(0.),
                |w| {
                    for i in 0..n {
                        let x = (i as f32 / (n - 1) as f32 - 0.5) * 1.5 + los.zw(-0.08, 0.08);
                        let h = los.zw(1.05, 1.85) * if jahr == 0 { 0.55 } else { 1. };
                        let fuss = V(x, 0., 0.24 + los.zw(-0.07, 0.1));
                        let kopf = fuss + V(los.zw(-0.09, 0.09), h, los.zw(-0.08, 0.05));
                        let auf = |t: f32| fuss + (kopf - fuss) * t;
                        w.brett(0.6, gruen * 0.7, fuss, kopf, if w.nah { 0.018 } else { 0.03 });
                        for k in 0..if w.nah { 7 } else { 3 } {
                            let t = 0.03 + k as f32 * if w.nah { 0.07 } else { 0.16 };
                            let a = k as f32 * 2.4 + i as f32;
                            let d = V(a.sin(), 0.25, a.cos().abs() * 0.8 + 0.1) * (0.2 * (1.05 - t));
                            w.blaetter(auf(t), auf(t) + d + Y * 0.03, gruen * los.zw(0.7, 1.3), 0.12 * (1.2 - t), 0.6, Seite::Beide);
                        }
                        if jahr > 0 {
                            let m = if w.nah { 9 } else { 4 };
                            for k in 0..m {
                                let t = 0.40 + 0.6 * k as f32 / m as f32;
                                let a = k as f32 * 2.1 + i as f32 * 1.3;
                                // They sit on the stem and look out to all sides that are not the wall.
                                let hin = V(a.sin() * 0.8, 0.2, 0.55 + 0.4 * a.cos().abs()).eins();
                                let q = auf(t) + hin * 0.05;
                                let r = 0.075 * (1.35 - 0.85 * t);
                                let c = bunt[(i + k % 2) % 2] * los.zw(0.8, 1.15);
                                if !w.nah {
                                    w.laub(q - Y * r * 1.7, q + Y * r * 1.7 + Z * 0.03, if jahr == 2 && t < 0.7 { gruen } else { c }, r * 1.7);
                                } else if jahr == 2 && t < 0.7 || k + 1 == m {
                                    // The lowest have faded first and leave a green button, the topmost has not opened.
                                    w.laub(q - Y * 0.02, q + Y * 0.025, gruen * 1.2, 0.022);
                                } else {
                                    w.stern(q, hin, c, r, Seite::Beide);
                                    w.auge(q, hin, r);
                                }
                            }
                        }
                    }
                },
            );
        }
        Klotz => {
            w.rund(0.4, Balken, EICHE, V(0., -0.12, 0.), Y * 0.42, 0.25);
            for _ in 0..if w.nah { 20 } else { 0 } {
                let p = V(los.zw(-0.6, 0.6), 0.01, los.zw(-0.45, 0.6));
                w.kasten(0.9, Balken, HOLZ * los.zw(1., 1.7), p, X * los.zw(0.02, 0.05), Y * 0.008, Z * los.zw(0.012, 0.03));
            }
        }
        Trauerflor => {
            let schwarz = V(0.05, 0.05, 0.06);
            let (n, m) = if w.nah { (6, 7) } else { (3, 1) };
            for s in [-1., 1.] {
                for i in 0..n {
                    let punkt = |t: f32| V(s * t * 0.5, 0.12 * (t * PI).cos() - 0.12 * (1. - t), 0.05);
                    let (a, b) = (punkt(i as f32 / n as f32), punkt((i + 1) as f32 / n as f32));
                    w.kasten(0.8, Tuch, schwarz * (1. + 0.4 * (i % 2) as f32), (a + b) * 0.5, (b - a) * 0.5, Y * 0.052, Z * 0.013);
                }
                // The ends are fast at the nail and stir in the wind.
                w.vorhang(-0.1, 0.5, |w| {
                    for i in 0..m {
                        let p = |i: usize| V(s * 0.51, -0.1 - 0.62 * i as f32 / m as f32, 0.056 + 0.012 * (i as f32 * 2.4).sin());
                        let (a, b, k) = (p(i), p(i + 1), X * (0.044 + 0.002 * i as f32));
                        w.flaeche(0.9, Tuch, schwarz, &[b - k, b + k, a + k, a - k]);
                        w.flaeche(0.9, Tuch, schwarz * 0.7, &[a - k, a + k, b + k, b - k]);
                    }
                });
                w.block(0.92, Tuch, schwarz * 1.5, V(s * 0.505, -0.115, 0.062), V(0.115, 0.11, 0.036));
            }
        }
        Kuebel(zeit) => {
            eimer(w, X * 0., 0.27, 0.36, BODEN);
            let farben: [V; 2] = [[V(2.3, 1.55, 0.12), V(2.3, 2.2, 1.8)], [OXID * 1.6, V(2.1, 0.5, 0.85)], [V(0.95, 0.24, 1.25), V(2.1, 0.68, 0.07)]][zeit as usize % 3];
            let (n, m) = if w.nah { (30, 20) } else { (6, 5) };
            // From the earth out to all sides, over the rim too.
            w.wiegend(
                |p| 1.3 * (p.1 - 0.34).max(0.),
                |w| {
                    for j in 0..n {
                        let (a, t) = (j as f32 * 2.4, (j as f32 + 0.5) / n as f32);
                        let d = V(a.sin() * t.sqrt(), 0., a.cos() * t.sqrt());
                        let (wurzel, spitze) = (d * 0.14 + Y * 0.34, d * los.zw(0.25, 0.34) + Y * (0.62 - 0.22 * t + los.zw(-0.04, 0.05)));
                        w.blaetter(
                            wurzel + (spitze - wurzel) * if w.nah { 0.35 } else { 0. },
                            spitze,
                            GRUEN * los.zw(0.6, 1.3),
                            if w.nah { 0.1 } else { 0.15 },
                            0.45,
                            Seite::Beide,
                        );
                    }
                    for j in 0..m {
                        let (a, t) = (j as f32 * 2.4 + 0.7, ((j as f32 + 0.5) / m as f32).sqrt());
                        let hin = V(a.sin() * t * 0.9, 1. - 0.45 * t, a.cos() * t * 0.9).eins();
                        let p = V(a.sin() * t * 0.29, 0.7 - 0.2 * t * t + los.zw(-0.03, 0.04), a.cos() * t * 0.29);
                        let c = farben[j % 2] * los.zw(0.85, 1.1);
                        if w.nah {
                            w.stern(p, hin, c, 0.052, Seite::Beide);
                            w.auge(p, hin, 0.052);
                        } else {
                            w.laub(p - Y * 0.05, p + Y * 0.05, c, 0.09);
                        }
                    }
                },
            );
        }
        Kuerbisse => {
            kuerbis(w, 0.8, V(-0.18, -0.01, 0.), 0.23, ORANGE);
            kuerbis(w, 0.8, V(0.24, -0.01, 0.09), 0.17, ORANGE * 1.2);
            kuerbis(w, 0.8, V(0.06, -0.01, 0.31), 0.115, V(1.7, 1.25, 0.2));
        }
        Apfelernte => {
            let p = |x: f32, t: f32| V(x * (1. - 0.25 * t), 3.3 * t, 2.65 - 1.35 * t);
            for x in [-0.25, 0.25] {
                stab(w, HOLZ * 0.75, p(x, -0.02), p(x, 1.), 0.032);
            }
            for i in 0..9 {
                let t = 0.08 + i as f32 * 0.105;
                stab(w, HOLZ * los.zw(0.85, 1.2), p(-0.28, t), p(0.28, t), 0.018);
            }
            for (x, z, voll) in [(0.72, 2.55, 1.), (-0.66, 2.7, 0.62)] {
                let (m, n) = (V(x, 0., z), if w.nah { 12 } else { 6 });
                let rutenton = V(0.80, 0.42, 0.17);
                w.kranz(0.7, Brett, rutenton * 0.8, m, &[(0.2, 0.), (0.27, 0.15)], n);
                w.kranz(0.7, Brett, rutenton, m, &[(0.27, 0.15), (0.29, 0.30), (0.255, 0.30), (0.24, 0.08), (0., 0.06)], n);
                for i in 0..if w.nah { 15 } else { 5 } {
                    let (r, hoch) = (0.2 * (i as f32 / 15.).sqrt(), if i < 4 { 0.055 } else { 0. });
                    let o = m + werk::kreis(i as f32 * 2.4) * r + Y * (0.30 * voll + hoch - 0.02);
                    let c = [V(0.95, 0.10, 0.045), V(1.05, 0.22, 0.05), V(0.92, 0.62, 0.10)][[0, 0, 1, 0, 2][i % 5]];
                    if w.nah {
                        let r = 0.047;
                        w.kranz(0.9, Tuch, c, o, &[(0., -r), (r * 0.9, -r * 0.45), (r, r * 0.2), (r * 0.6, r * 0.85), (0., r * 0.75)], 7);
                    } else {
                        w.kranz(0.9, Tuch, c, o, &[(0.08, 0.), (0., 0.06)], 4);
                    }
                }
            }
        }
        Kraeuter => {
            w.brett(0.6, EICHE, V(-0.62, 0., 0.13), V(0.62, 0., 0.13), 0.045);
            for r in [-1., 1.] {
                w.block(0.6, Balken, EICHE, V(0.6 * r, 0., 0.06), V(0.05, 0.05, 0.13));
            }
            for j in 0..5 {
                let x = (j as f32 - 2.) * 0.25;
                let l = los.zw(0.3, 0.46);
                // Sage, lavender and yarrow, heads down.
                let (kraut, kopf) = [(V(0.3, 0.4, 0.19), V(0.36, 0.46, 0.24)), (V(0.26, 0.32, 0.13), V(0.5, 0.3, 0.75)), (V(0.36, 0.36, 0.1), V(1.2, 0.85, 0.16))][j % 3];
                let o = V(x, -0.02, 0.13);
                // By its string, so that it turns a little.
                w.haengend(j, o + Y * 0.02, 0.4, |w| {
                    for _ in 0..if w.nah { 7 } else { 2 } {
                        let d = V(los.zw(-0.055, 0.055), 0., los.zw(-0.05, 0.05));
                        let (a, b) = (o + d * 0.3 - Y * 0.05, o + d * 1.5 - Y * (l * los.zw(0.75, 1.)));
                        let ton = los.zw(0.7, 1.25);
                        if w.nah {
                            w.brett(0.8, kraut * ton, o + Y * 0.035 - d * 0.2, a + (b - a) * 0.5, 0.008);
                            w.blaetter(a, b, kraut * ton, 0.055, 0.3, Seite::Beide);
                            w.laub(b + Y * 0.05, b - Y * 0.035, kopf * ton, 0.024);
                        } else {
                            w.laub(a, b, (kraut + kopf) * 0.5 * ton, 0.05);
                        }
                    }
                    if w.nah {
                        w.block(0.9, Tuch, STROH, o - Y * 0.06, V(0.055, 0.03, 0.055));
                    }
                });
                if w.nah {
                    // The loop over the pole.
                    w.block(0.9, Balken, STROH, o + Y * 0.02, V(0.02, 0.06, 0.06));
                }
            }
        }
        Zwiebeln => {
            w.block(0.3, Balken, EICHE, V(0., 0.02, 0.06), V(0.04, 0.04, 0.13));
            w.haengend(0, Y * 0., 0.35, |w| {
                w.kasten(0.8, Tuch, STROH * 0.8, V(0., -0.39, 0.105), X * 0.016, Y * 0.39, Z * 0.016);
                let n = if w.nah { 9 } else { 4 };
                for i in 0..12 {
                    let t = i as f32 / 11.;
                    let r = 0.075 - 0.028 * t;
                    let a = i as f32 * 2.2 - 0.6;
                    let p = V(a.sin() * 0.062, -0.1 - 0.66 * t, 0.12 + a.cos().abs() * 0.05);
                    let c = [V(1.15, 0.42, 0.09), V(1.35, 0.6, 0.16), V(0.62, 0.12, 0.13)][i % 3] * los.zw(0.85, 1.15);
                    w.kranz(
                        0.5 + 0.03 * i as f32,
                        Tuch,
                        c,
                        p,
                        &[(0., -r * 0.95), (r * 0.62, -r * 0.72), (r, -r * 0.05), (r * 0.72, r * 0.62), (r * 0.2, r * 1.05), (0., r * 1.35)],
                        n,
                    );
                    if w.nah {
                        w.laub(p + Y * r, p + Y * (r + 0.06) + V(0., 0., -0.03), STROH * 0.7, 0.012);
                    }
                }
            });
        }
        Besen => {
            stab(w, HOLZ, V(-0.16, 0.24, 0.27), V(-0.16, 1.62, 0.055), 0.019);
            for i in 0..if w.nah { 12 } else { 3 } {
                let a = i as f32 * 2.4;
                let fuss = V(-0.16 + a.sin() * 0.095, 0., 0.31 + a.cos() * 0.06);
                w.brett(0.85, STROH * los.zw(0.5, 0.9), V(-0.16, 0.36, 0.255), fuss, if w.nah { 0.025 } else { 0.07 });
            }
            eimer(w, V(0.24, 0., 0.25), 0.16, 0.29, V(0.1, 0.17, 0.2));
            if w.nah {
                for i in 0..6 {
                    let p = |i: i32| V(0.24 + (i as f32 * PI / 6.).cos() * 0.155, 0.27 + (i as f32 * PI / 6.).sin() * 0.16, 0.25);
                    w.brett(0.95, METALL * 2., p(i), p(i + 1), 0.014);
                }
            }
        }
        Schneeschippe => {
            stab(w, HOLZ, V(0.05, 0.3, 0.25), V(0.05, 1.5, 0.06), 0.02);
            w.kasten(0.8, Brett, HOLZ * 1.1, V(0.05, 0.2, 0.275), X * 0.2, V(0., 0.21, -0.035), V(0., 0.003, 0.014));
            w.block(0.9, Eisen, METALL * 2., V(0.05, 0.005, 0.312), V(0.41, 0.03, 0.035));
        }
        Spielzeug => {
            // A horse on wheels, a ball and a hoop.
            let m = V(-0.16, 0., 0.42);
            w.block(0.6, Brett, HOLZ, m + Y * 0.075, V(0.34, 0.03, 0.13));
            for x in [-0.12, 0.12] {
                for s in [-1., 1.] {
                    let p = m + V(x, 0.05, s * 0.075);
                    w.rund(0.7, Balken, OXID, p - Z * 0.012, p + Z * 0.012, 0.05);
                    w.brett(0.7, HOLZ * 1.2, m + V(x * 0.85, 0.08, s * 0.03), m + V(x * 0.8, 0.22, s * 0.025), 0.026);
                }
            }
            w.block(0.8, Balken, HOLZ * 1.35, m + V(0., 0.25, 0.), V(0.25, 0.09, 0.075));
            w.brett(0.8, HOLZ * 1.35, m + V(0.1, 0.27, 0.), m + V(0.17, 0.42, 0.), 0.062);
            w.brett(0.8, HOLZ * 1.35, m + V(0.14, 0.42, 0.), m + V(0.25, 0.375, 0.), 0.055);
            w.brett(0.9, OXID, m + V(0.09, 0.32, 0.), m + V(0.145, 0.45, 0.), 0.03);
            w.brett(0.9, OXID, m + V(-0.125, 0.28, 0.), m + V(-0.2, 0.17, 0.), 0.025);
            let r = 0.095;
            let n = if w.nah { 12 } else { 6 };
            let p = V(0.32, 0., 0.5);
            let ball: Vec<(f32, f32)> = (0..=6).map(|i| ((i as f32 * PI / 6.).sin() * r, r - (i as f32 * PI / 6.).cos() * r)).collect();
            for (i, c) in [(0, OXID), (2, LEINEN), (4, BLAU * 1.4)] {
                let ring: Vec<_> = ball[i..=i + 2].iter().map(|&(a, y)| (if a < 1e-3 { 0. } else { a }, y)).collect();
                w.kranz(0.9, Tuch, c, p, &ring, n);
            }
            let k = if w.nah { 18 } else { 8 };
            for j in 0..k {
                let q = |j: i32| {
                    let a = j as f32 * TAU / k as f32;
                    V(0.62 + a.cos() * 0.31, 0.315 + a.sin() * 0.31, 0.19 - a.sin() * 0.1)
                };
                w.brett(0.95, HOLZ * 1.3, q(j), q(j + 1), 0.022);
            }
        }
        Vernagelt => {
            for (y, k, l) in [(0.33, 0.13, 1.32), (-0.06, -0.09, 1.24), (-0.42, 0.05, 1.28)] {
                let c = GRAUHOLZ * los.zw(0.75, 1.15);
                w.kasten(0.8, Brett, c, V(0., y, 0.2), V(l * 0.5, k * 0.5, 0.), V(-k * 0.07, 0.075, 0.), Z * 0.015);
                if w.nah {
                    for s in [-1., 1.] {
                        let p = V(s * l * 0.44, y + s * k * 0.44, 0.21);
                        w.rund(0.9, Eisen, METALL, p, p + Z * 0.015, 0.014);
                    }
                }
            }
        }
        Scherben => {
            let ton = V(1.05, 0.36, 0.16);
            w.lokal(V(-0.1, 0.12, 0.28), X, |w| {
                let n = if w.nah { 11 } else { 5 };
                w.kranz(0.8, Erde, ton, -Y * 0.12, &[(0.09, 0.), (0.15, 0.1), (0.155, 0.17), (0.12, 0.23), (0.095, 0.22), (0., 0.06)], n);
            });
            for j in 0..6 {
                let p = V(los.zw(0.05, 0.45), 0.012, los.zw(0.14, 0.45));
                let r = los.zw(0.03, 0.065);
                w.kranz(0.9, Erde, ton * los.zw(0.8, 1.2), p, &[(r, 0.), (r * 0.7, 0.014 + j as f32 * 0.002), (0., 0.014)], 4);
            }
        }
        Holz(lagen) => {
            for r in [-1., 1.] {
                w.pfahl(0.158, X * (r * 0.992), 1.25, 0.119);
                w.brett(0.17, EICHE, V(-1.04, 0.05, r * 0.24), V(1.04, 0.05, r * 0.24), 0.1);
            }
            scheite::stapel(w, Y * 0.1, 1.83, lagen as usize, 0.4);
            if lagen == 0 {
                // Swept clean, only bark is left.
                for _ in 0..if w.nah { 14 } else { 0 } {
                    let p = V(los.zw(-0.85, 0.85), 0.012, los.zw(-0.35, 0.35));
                    w.block(0.5, Balken, EICHE, p, V(los.zw(0.05, 0.15), 0.012, 0.035));
                }
            }
        }
        Leine => waesche::leer(w),
        Loeschtrog => {
            for r in [-1., 1.] {
                w.block(0.6, Brett, HOLZ * 0.8, V(0., 0.3, 0.26 + 0.17 * r), V(0.98, 0.4, 0.05));
                w.block(0.6, Brett, HOLZ * 0.8, V(0.47 * r, 0.3, 0.26), V(0.05, 0.4, 0.3));
                w.block(0.5, Balken, EICHE, V(0.36 * r, 0.06, 0.26), V(0.12, 0.12, 0.46));
                w.block(0.8, Eisen, METALL * 1.6, V(0.3 * r, 0.3, 0.26), V(0.05, 0.41, 0.41));
            }
            crate::gewerbe::wasserkasten(w, 0.9, V(0., 0.435, 0.26), 0.9, 0.3);
            // Tongs hang over the edge.
            for r in [-1., 1.] {
                w.brett(0.95, METALL * 2.2, V(0.12 + 0.02 * r, 0.2, 0.36), V(0.16 + 0.07 * r, 0.86, 0.13), 0.022);
            }
        }
        Schleifstein => {
            for r in [-1., 1.] {
                for z in [-0.17, 0.17] {
                    w.brett(0.5, EICHE, V(0.19 * r, 0., 0.3 + z * 1.4), V(0.17 * r, 0.7, 0.3 + z * 0.3), 0.07);
                }
                w.block(0.6, Balken, EICHE, V(0.17 * r, 0.69, 0.3), V(0.09, 0.09, 0.34));
            }
            w.rund(0.8, Putz, STEIN * 0.8, V(-0.06, 0.7, 0.3), V(0.06, 0.7, 0.3), 0.3);
            w.rund(0.9, Eisen, METALL * 2., V(-0.3, 0.7, 0.3), V(0.31, 0.7, 0.3), 0.022);
            w.brett(0.92, METALL * 2., V(0.31, 0.7, 0.3), V(0.31, 0.56, 0.36), 0.03);
            w.brett(0.94, HOLZ, V(0.31, 0.56, 0.36), V(0.44, 0.56, 0.36), 0.04);
        }
        Hackklotz => {
            let m = V(0.04, 0., 0.32);
            w.rund(0.4, Balken, EICHE, m, m + Y * 0.42, 0.25);
            w.kasten(0.8, Eisen, METALL * 5., m + V(-0.02, 0.45, 0.), V(0.075, 0.06, 0.), V(-0.05, 0.075, 0.), Z * 0.014);
            stab(w, HOLZ * 1.2, m + V(0.02, 0.49, 0.), m + V(0.56, 0.86, 0.03), 0.02);
            for _ in 0..if w.nah { 22 } else { 0 } {
                let p = V(los.zw(-0.5, 0.6), 0.01, los.zw(0.05, 0.75));
                w.kasten(0.9, Balken, HOLZ * los.zw(1., 1.7), p, X * los.zw(0.02, 0.05), Y * 0.008, Z * los.zw(0.012, 0.03));
            }
        }
        Saegemehl => {
            let c = V(2.05, 1.15, 0.5);
            w.kranz(0.7, Erde, c, V(-0.05, -0.02, 0.26), &[(0.44, 0.), (0.33, 0.12), (0.15, 0.27), (0., 0.31)], if w.nah { 14 } else { 6 });
            w.kranz(0.7, Erde, c * 0.92, V(0.36, -0.02, 0.3), &[(0.27, 0.), (0.16, 0.11), (0., 0.16)], if w.nah { 11 } else { 5 });
            stab(w, HOLZ, V(0.12, 0.2, 0.32), V(0.3, 1.25, 0.05), 0.019);
            w.kasten(0.8, Brett, HOLZ, V(0.09, 0.17, 0.34), V(0.12, -0.02, 0.), V(0.03, 0.14, -0.03), Z * 0.012);
        }
        Reisig => {
            for (x, y, z) in [(-0.02, 0.14, 0.16), (0.02, 0.14, 0.44), (0., 0.36, 0.3)] {
                let m = V(x, y, z);
                for i in 0..if w.nah { 13 } else { 3 } {
                    let a = i as f32 * 2.4;
                    let r = if w.nah { 0.03 + 0.007 * i as f32 } else { 0.06 };
                    let d = V(0., a.sin() * r, a.cos() * r);
                    let (l, r) = (los.zw(0.4, 0.6), los.zw(0.42, 0.74));
                    let c = V(0.2, 0.135, 0.09) * los.zw(0.6, 1.7);
                    if !w.nah {
                        w.brett(0.6, c, m + d - X * l, m + d * 0.9 + X * r, 0.12);
                        continue;
                    }
                    // Boughs as the axe left them: thick where they were cut, crooked, and forked at the thin end that spreads out of its band.
                    let krumm = V(0., los.zw(-0.02, 0.03), los.zw(-0.025, 0.025));
                    let knick = m + d * 0.9 + X * los.zw(0.05, 0.25) + krumm;
                    let spitze = m + d * los.zw(1.1, 1.9) + X * r - krumm;
                    let dick = los.zw(0.02, 0.034);
                    w.brett(0.6, c, m + d - X * l, knick, dick);
                    w.brett(0.6, c, knick, spitze, dick * 0.62);
                    if i % 2 == 0 {
                        w.brett(0.6, c * 1.2, knick + (spitze - knick) * 0.5, spitze + V(-0.08, los.zw(0., 0.07), los.zw(-0.07, 0.07)), 0.011);
                    }
                }
                if w.nah {
                    for r in [-1., 1.] {
                        w.rund(0.8, Tuch, STROH * 0.8, m + X * (0.27 * r - 0.015), m + X * (0.27 * r + 0.015), 0.125);
                    }
                }
            }
        }
        Dauben => {
            // Staves lean at the wall, hoops hang on a peg.
            for j in 0..if w.nah { 7 } else { 3 } {
                let x = -0.48 + j as f32 * if w.nah { 0.115 } else { 0.27 };
                w.kasten(0.7, Brett, HOLZ * los.zw(0.85, 1.3), V(x, 0.52, 0.17), X * if w.nah { 0.048 } else { 0.1 }, V(los.zw(-0.02, 0.02), 0.52, -0.11), Z * 0.013);
            }
            let k = if w.nah { 18 } else { 7 };
            for (i, r) in [0.27, 0.23, 0.3].into_iter().enumerate() {
                for j in 0..k {
                    let q = |j: i32| {
                        let a = j as f32 * TAU / k as f32;
                        V(0.56 + 0.03 * i as f32 + a.sin() * r, 1.35 - r + a.cos() * r, 0.05 + 0.03 * i as f32)
                    };
                    w.brett(0.85, METALL * 2.4, q(j), q(j + 1), 0.024);
                }
            }
            w.rund(0.8, Balken, HOLZ, V(0.58, 1.33, 0.), V(0.58, 1.34, 0.17), 0.022);
        }
        Muehlstein => {
            let n = if w.nah { 20 } else { 8 };
            // Leaning at the wall, the furrows outside.
            let (u, v) = (X, V(0., 0.968, -0.25));
            let aussen = u.kreuz(v);
            let m = V(0., 0.5, 0.27);
            let p = |j: usize, r: f32| {
                let (s, c) = (j as f32 * TAU / n as f32).sin_cos();
                m + u * (c * r) + v * (s * r)
            };
            for j in 0..n {
                let d = aussen * 0.075;
                w.flaeche(0.7, Putz, STEIN * 0.6, &[p(j, 0.5) - d, p(j + 1, 0.5) - d, p(j + 1, 0.5) + d, p(j, 0.5) + d]);
                w.flaeche(0.7, Putz, STEIN * if j % 2 == 0 { 0.82 } else { 0.66 }, &[p(j, 0.1) + d, p(j, 0.5) + d, p(j + 1, 0.5) + d, p(j + 1, 0.1) + d]);
                w.flaeche(0.7, Eisen, METALL * 0.4, &[m + d * 0.7, p(j, 0.1) + d * 0.7, p(j + 1, 0.1) + d * 0.7]);
            }
        }
        Pflug => {
            w.brett(0.5, EICHE, V(-0.85, 0.42, 0.3), V(0.62, 0.3, 0.3), 0.1);
            w.kasten(0.7, Eisen, METALL * 4., V(0.42, 0.13, 0.3), V(0.2, 0.09, 0.03), V(-0.07, 0.13, 0.04), Z * 0.02);
            for r in [-1., 1.] {
                stab(w, HOLZ, V(0.45, 0.29, 0.3 + 0.045 * r), V(1.02, 0.92, 0.3 + 0.2 * r), 0.028);
            }
            w.brett(0.6, HOLZ, V(0.76, 0.61, 0.17), V(0.76, 0.61, 0.43), 0.04);
            // The knife that cuts the sod before the share, the post that carries it, and the board that turns the sod over.
            w.kasten(0.7, Eisen, METALL * 4., V(-0.13, 0.27, 0.3), V(-0.02, 0.27, 0.0), V(0.035, 0.005, 0.0), Z * 0.011);
            w.brett(0.6, EICHE, V(0.36, 0.1, 0.3), V(0.32, 0.36, 0.3), 0.07);
            let brett = |t: f32, h: f32| V(0.25 + 0.52 * t, 0.07 + h * (0.27 + 0.08 * t), 0.335 + t * t * (0.10 + 0.17 * h));
            let n = if w.nah { 5 } else { 2 };
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                w.flaeche(0.6, Brett, HOLZ, &[brett(a, 0.), brett(b, 0.), brett(b, 1.), brett(a, 1.)]);
                w.flaeche(0.6, Brett, HOLZ * 0.8, &[brett(a, 1.), brett(b, 1.), brett(b, 0.), brett(a, 0.)]);
            }
            for r in [-1., 1.] {
                w.rund(0.8, Balken, HOLZ, V(-0.72, 0.21, 0.3 + 0.2 * r - 0.025), V(-0.72, 0.21, 0.3 + 0.2 * r + 0.025), 0.21);
            }
            w.brett(0.7, EICHE, V(-0.72, 0.21, 0.08), V(-0.72, 0.21, 0.52), 0.05);
        }
        Salzkorb => {
            // Tied up with linen: salt that stands at the edge of the roof must not get wet.
            let n = if w.nah { 16 } else { 6 };
            for (x, r) in [(-0.25, 0.23), (0.26, 0.2)] {
                let p = V(x, 0., 0.29);
                w.kranz(0.7, Tuch, STROH * 0.6, p, &[(r * 0.75, 0.), (r, 0.3), (r * 0.93, 0.33)], n);
                w.kranz(0.9, Tuch, V(1.25, 1.15, 0.95), p, &[(r * 1.12, 0.2), (r * 1.05, 0.265), (r * 1.02, 0.31), (r * 0.8, 0.365), (r * 0.35, 0.4), (0., 0.395)], n);
                if w.nah {
                    w.kranz(0.92, Tuch, STROH * 0.7, p, &[(r * 1.05, 0.255), (r * 1.1, 0.262), (r * 1.1, 0.278), (r * 1.04, 0.285)], n);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn klein_und_ganz() {
        for s in Spur::ALLE {
            let b = spur(s, 3);
            let n = |v: &[Netz]| v.iter().map(|n| n.index.len() / 3).sum::<usize>();
            let (nah, fern) = (n(&b.nah), n(&b.fern));
            assert!(nah < 2600 && fern < 420, "{s:?} {nah} {fern}");
            for p in b.nah.iter().flat_map(|n| n.ort.iter().chain(&n.normale)).flatten() {
                assert!(p.is_finite(), "{s:?}");
            }
            for q in b.nah.iter().flat_map(|n| &n.normale) {
                assert!((q.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.01, "{s:?} {q:?}");
            }
        }
    }
}
