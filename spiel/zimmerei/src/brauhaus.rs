//! The brew house: an open copper over its fire, the lagering cask on its back, a louvre for the steam, hops all over the front.
use super::*;
use std::f32::consts::{PI, TAU};

/// Fresh copper, for `Werk::blank`. Outside it goes brown.
const BLANK: V = V(1.12, 0.45, 0.19);
const B: f32 = 4.832;
const T: f32 = 5.824;
const H: f32 = 2.894;
/// The copper stands here, the wort in it so high.
const KESSEL: V = V(-1.107, 0., -1.161);
const WUERZE: f32 = 1.17;
/// Middle and width of the chimney over the fire.
const SCHLOT: (V, f32) = (V(-1.107, 5.75, -2.24), 0.5);

pub fn brauhaus(w: &mut Werk, bau: &mut Bau) {
    let (s, c) = w.deckung(Ziegel, V(ROT.0 * 0.8, ROT.1 * 0.7, ROT.2 * 0.8));
    land::unterstand(w, B, T, H, s, c);
    w.block(0.629, Bruchstein, STEIN, V(0., 1.414, -2.61), V(4.406, 2.782, 0.28));
    for r in [-1., 1.] {
        land::schalung(w, X * (r * 2.226), -Z * r, 5.298, 1.942);
    }
    kessel(w, bau);
    lagerfass(w, V(1.107, 0., -1.42), 0.88, 1.75);
    land::fass(w, V(-1.738, 0.012, 1.782), 0.405, 0.892);
    dunsthaube(w, bau);
    hopfen(w);
    // The mash tun, open and full.
    let p = V(-0.25, 0.012, 1.27);
    let n = if w.nah { 18 } else { 8 };
    w.kranz(0.668, Brett, HOLZ, p, &[(0.36, 0.), (0.385, 0.3), (0.4, 0.64), (0.365, 0.64), (0.34, 0.1)], n);
    w.kranz(0.8, Erde, V(0.42, 0.27, 0.12), p, &[(0.36, 0.13), (0., 0.14)], n);
    if w.nah {
        for h in [0.12, 0.5] {
            let r = 0.372 + 0.03 * h;
            w.kranz(0.963, Eisen, METALL, p, &[(r + 0.008, h), (r + 0.01, h + 0.05)], n);
        }
        geraet(w, V(0.08, 1.05, -2.44));
    }
    bau.platz("bottich", p, 0.);
    bau.platz("hopfen", V(1.57, 0., 2.45), 0.);
    bau.platz("korn", V(1.57, 0., 1.55), 0.);
    bau.platz("bier", V(1.57, 0., 0.35), 0.);
    dorf::lampe(w, bau, V(2.218, 2.393, 2.886));
}
/// Walled in up to its belly over the fire, the stokehole towards the yard, the flue behind it.
fn kessel(w: &mut Werk, bau: &mut Bau) {
    let k = KESSEL;
    let n = if w.nah { 26 } else { 9 };
    w.kranz(0.2, Bruchstein, STEIN, k, &[(0.98, -0.3), (0.95, 0.6), (0.91, 0.72), (0.74, 0.73)], n);
    let bauch: &[(f32, f32)] =
        if w.nah { &[(0.76, 0.68), (0.85, 0.8), (0.885, 0.96), (0.87, 1.12), (0.81, 1.24), (0.79, 1.31)] } else { &[(0.8, 0.68), (0.885, 0.96), (0.8, 1.3)] };
    w.blank(|w| {
        w.kranz(0.728, Eisen, BLANK, k, bauch, n);
        // Its rim is rolled outwards, inside it is scoured.
        w.kranz(0.729, Eisen, BLANK * 1.15, k, &[(0.79, 1.31), (0.86, 1.315), (0.885, 1.35), (0.86, 1.385), (0.79, 1.385), (0.76, 1.35), (0.75, 1.1)], n);
        if w.nah {
            // A band with rivets where the two sheets meet.
            w.kranz(0.73, Eisen, BLANK * 0.8, k, &[(0.88, 0.9), (0.898, 0.905), (0.898, 0.985), (0.88, 0.99)], n);
            for j in 0..n {
                let d = kreis(TAU * j as f32 / n as f32);
                w.kasten(0.731, Eisen, BLANK, k + d * 0.9 + Y * 0.945, d.kreuz(Y) * 0.014, Y * 0.014, d * 0.012);
            }
            for r in [-1., 1.] {
                griff(w, k + V(r * 0.87, 1.13, 0.), r);
            }
        }
    });
    w.kranz(0.8, Erde, V(0.52, 0.27, 0.075), k, &[(0.76, WUERZE), (0., WUERZE + 0.005)], n);
    let f = k + Z * 0.98;
    for r in [-1., 1.] {
        w.block(0.21, Bruchstein, STEIN, f + V(0.37 * r, 0.24, 0.), V(0.22, 0.68, 0.36));
    }
    w.block(0.212, Bruchstein, STEIN * 1.08, f + V(0., 0.65, 0.), V(1.02, 0.17, 0.38));
    w.block(0.214, Bruchstein, STEIN * 0.8, f + V(0., 0.05, 0.05), V(0.56, 0.1, 0.42));
    w.block(0.1, Erde, METALL * 0.1, f + V(0., 0.33, -0.1), V(0.54, 0.5, 0.12));
    bau.platz("feuer", f + V(0., 0.12, 0.06), 0.);
    bau.platz("kessel", k + Y * WUERZE, 0.);
    let (p, b) = SCHLOT;
    dorf::kamin(w, bau, p, b);
    dach::Dach::neu(B, T, H, 0.94).weit(0.5, 0.42).kragen(w, p, b, Ziegel);
}
/// A ring to lift the kettle by, in its ear on side `r`.
fn griff(w: &mut Werk, p: V, r: f32) {
    let q = |i: i32| p + V(r * (0.05 + 0.035 * (PI * i as f32 / 6.).sin()), -0.11 * (PI * i as f32 / 6.).sin(), 0.11 * (PI * i as f32 / 6.).cos());
    for i in 0..6 {
        w.balken(0.955, Eisen, BLANK * 0.9, q(i), q(i + 1), 0.026, 0.026);
    }
    w.block(0.953, Eisen, BLANK * 0.7, p + X * (r * 0.02), V(0.07, 0.06, 0.26));
}
/// Beer lies on its back while it ripens. The lid with the tap looks into the yard, `p` lies on the ground under its middle.
fn lagerfass(w: &mut Werk, p: V, r: f32, l: f32) {
    let n = if w.nah { 28 } else { 9 };
    let hoch = r + 0.13;
    for z in [-0.3, 0.3] {
        w.block(0.64, Balken, EICHE, p + V(0., 0.08, z * l), V(r * 1.7, 0.16, 0.2));
        for s in [-1., 1.] {
            // Wedges keep it from rolling.
            w.kasten(0.67, Balken, HOLZ * 0.8, p + V(s * r * 0.6, 0.26, z * l), V(s * 0.17, s * 0.13, 0.) * s, V(-0.05, 0.065, 0.), Z * 0.09);
        }
    }
    w.gekippt(p + V(0., hoch, -l * 0.5), |w| {
        let q = |a: f32, b: f32| (r * a, l * b);
        if !w.nah {
            w.kranz(0.668, Brett, HOLZ, X * 0., &[q(0.84, 0.), q(1., 0.5), q(0.84, 1.), q(0., 1.)], n);
            return;
        }
        w.kranz(0.668, Brett, HOLZ, X * 0., &[q(0.84, 0.), q(0.935, 0.18), q(0.985, 0.36), q(1., 0.5), q(0.985, 0.64), q(0.935, 0.82), q(0.84, 1.), q(0.78, 1.), q(0.78, 0.95)], n);
        w.kranz(0.67, Brett, HOLZ * 1.08, X * 0., &[q(0.79, 0.955), (0., l * 0.955)], n);
        for (t, k) in [(0.03, 0.862), (0.17, 0.936), (0.33, 0.984), (0.63, 0.99), (0.79, 0.95), (0.935, 0.885)] {
            w.kranz(0.963, Eisen, METALL * 1.3, X * 0., &[(r * k, l * t - 0.002), (r * k + 0.012, l * t), (r * k + 0.011, l * t + 0.06), (r * k, l * t + 0.062)], n);
        }
    });
    if !w.nah {
        return;
    }
    // A bar holds the staves of the lid, below it the little door one creeps in by to scrub.
    let v = p + V(0., hoch, l * 0.455);
    w.block(0.69, Balken, EICHE, v + V(0., 0.2, 0.035), V(r * 1.48, 0.13, 0.07));
    w.block(0.69, Brett, HOLZ * 0.8, v + V(0., -0.16, 0.02), V(0.42, 0.44, 0.045));
    w.block(0.7, Balken, EICHE, v + V(0., -0.13, 0.06), V(0.6, 0.085, 0.05));
    w.block(0.95, Eisen, METALL * 1.4, v + V(0., -0.13, 0.095), V(0.09, 0.09, 0.03));
    // The tap, and a tub for what drips from it.
    let h = v + V(0., -0.52, 0.);
    w.blank(|w| {
        w.rund(0.957, Eisen, BLANK, h, h + Z * 0.19, 0.022);
        w.rund(0.958, Eisen, BLANK, h + V(0., -0.05, 0.16), h + V(0., 0.05, 0.16), 0.017);
        w.block(0.959, Eisen, BLANK, h + V(0., 0.06, 0.16), V(0.11, 0.022, 0.022));
    });
    let t = V(h.0, p.1 + 0.012, h.2 + 0.15);
    w.kranz(0.96, Brett, HOLZ * 0.9, t, &[(0.12, 0.), (0.145, 0.17), (0.125, 0.17), (0.115, 0.03)], 12);
    w.kranz(0.961, Eisen, METALL * 1.3, t, &[(0.133, 0.07), (0.142, 0.072), (0.144, 0.1), (0.137, 0.102)], 12);
    w.kranz(0.962, Erde, V(0.5, 0.25, 0.06), t, &[(0.12, 0.06), (0., 0.062)], 12);
}
/// The fork for the mash and the skimmer, on their hooks on the back wall.
fn geraet(w: &mut Werk, p: V) {
    let stiel = |w: &mut Werk, a: V, hoch: f32| w.balken(0.966, Balken, HOLZ * 0.9, a, a + Y * hoch, 0.03, 0.03);
    let a = p - X * 0.13;
    stiel(w, a, 1.25);
    for x in [-0.09, -0.03, 0.03, 0.09] {
        w.block(0.966, Balken, HOLZ * 0.85, a + V(x, -0.12, 0.), V(0.02, 0.26, 0.02));
    }
    w.block(0.966, Balken, EICHE, a, V(0.23, 0.035, 0.035));
    let b = p + V(0.15, 0.12, 0.);
    stiel(w, b, 1.1);
    w.blank(|w| w.gekippt(b - Y * 0.1, |w| w.kranz(0.967, Eisen, BLANK, X * 0., &[(0.12, -0.01), (0.13, 0.02), (0.1, 0.012), (0., -0.005)], 14)));
    for q in [a + Y * 1.2, b + Y * 1.05] {
        w.block(0.965, Eisen, METALL, q + V(0., 0.02, -0.005), V(0.02, 0.05, 0.09));
    }
}
/// The steam leaves through slats on the ridge, under a cap of copper.
fn dunsthaube(w: &mut Werk, bau: &mut Bau) {
    let m = V(0., H + 0.94 * B / 2., 0.75);
    for r in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.922, m + V(r * 0.36, -0.35, z * 0.36), 1.44, 0.11);
        }
    }
    w.block(0.928, Brett, HOLZ * 0.35, m + Y * 0.5, V(0.5, 1.1, 0.5));
    for i in 0..if w.nah { 5 } else { 0 } {
        for d in [X, -X, Z, -Z] {
            // Askew, so that the rain stays out.
            w.kasten(0.93, Brett, HOLZ * 0.72, m + d * 0.36 + Y * (0.4 + 0.135 * i as f32), d.kreuz(Y) * -0.33, Y * 0.055 - d * 0.045, d * 0.012);
        }
    }
    w.block(0.935, Balken, EICHE, m + Y * 1.09, V(0.9, 0.1, 0.9));
    let n = if w.nah { 20 } else { 8 };
    let glocke: &[(f32, f32)] =
        if w.nah { &[(0.64, 0.), (0.62, 0.04), (0.47, 0.14), (0.32, 0.3), (0.19, 0.5), (0.09, 0.68), (0.05, 0.74)] } else { &[(0.64, 0.), (0.32, 0.3), (0.06, 0.74)] };
    w.blank(|w| {
        w.kranz(0.94, Eisen, V(0.62, 0.235, 0.085), m + Y * 1.14, glocke, n);
        w.kranz(0.941, Eisen, KUPFER * 0.3, m + Y * 1.14, &[(0., 0.), (0.64, 0.)], n);
        let k = m + Y * 1.88;
        w.kranz(0.942, Eisen, KUPFER, k, &[(0.05, -0.02), (0.115, 0.05), (0.13, 0.11), (0.08, 0.19), (0.02, 0.23), (0.012, 0.38), (0., 0.4)], if w.nah { 12 } else { 5 });
    });
    bau.dampf.push((m + Y * 0.75).ort());
}
/// Number `i` of those plants that come out once `bluete` in haus.gdshader has passed `von`, and before it reaches `bis`.
fn reif(i: usize, von: f32, bis: f32) -> usize {
    let mut nr = (0..100).filter(|n| (von..bis).contains(&(*n as f32 * 0.618 + 0.07).fract()));
    let zahl = nr.clone().count();
    nr.nth(i * 7 % zahl).unwrap_or(0)
}
/// Hops wind up the posts and along the beam. The bines stay through the winter, leaves come in spring, cones in summer.
fn hopfen(w: &mut Werk) {
    let (x, z) = (B / 2. - 0.139, T / 2. - 0.139);
    for r in [-1., 1.] {
        ranke(w, 27, &|t| {
            let d = kreis(r * t * 21. + 0.6);
            (V(r * x, 0.02 + (H - 0.2) * t, z) + d * 0.135, d)
        });
    }
    ranke(w, 48, &|t| {
        let a = t * 40.;
        (V((2. * t - 1.) * x, H - 0.17 + 0.04 * a.sin() - 0.09 * (PI * t * 3.).sin().abs(), z + 0.12 + 0.03 * a.cos()), (Z + X * (0.5 * (a * 0.7).sin())).eins())
    });
}
/// `weg` tells for each share of the way where the bine is and where away from what carries it.
fn ranke(w: &mut Werk, n: usize, weg: &dyn Fn(f32) -> (V, V)) {
    const GRUEN: V = V(0.2, 0.36, 0.05);
    if w.nah {
        for i in 0..n * 2 {
            let p = |i: usize| weg(i as f32 / (n * 2) as f32).0;
            w.balken(0.97, Balken, V(0.34, 0.25, 0.1), p(i), p(i + 1), 0.024, 0.024);
        }
    }
    let n = if w.nah { n } else { n / 3 };
    for i in 0..n {
        let (p, d) = weg((i as f32 + w.los.zw(0.1, 0.9)) / n as f32);
        let ton = GRUEN * w.los.zw(0.65, 1.35);
        let g = if w.nah { w.los.zw(0.14, 0.23) } else { 0.42 };
        let (quer, hebt) = (w.los.zw(-0.7, 0.7), w.los.zw(0.1, 0.5));
        w.pflanze(reif(i, 0., 0.79), |w| blatt(w, p, (d + d.kreuz(Y) * quer).eins(), hebt, g, ton));
        if w.nah && i % 3 == 1 {
            w.pflanze(reif(i, 0.55, 0.79), |w| {
                for (k, tief) in [(-1., 0.07), (0.2, 0.15), (1., 0.1)] {
                    dolde(w, p + d * 0.07 + d.kreuz(Y) * (0.045 * k) - Y * tief, 0.037 + 0.005 * k);
                }
            });
        }
    }
}
/// Five lobes hanging from `m`, facing `d`, seen from both sides.
fn blatt(w: &mut Werk, m: V, d: V, hebt: f32, g: f32, c: V) {
    let quer = Y.kreuz(d);
    let q = |x: f32, y: f32| m + (quer * x + Y * y + d * (hebt * -y - 0.3 * x.abs() + 0.06)) * g;
    let rand = [(0., 0.), (0.2, 0.22), (0.5, 0.16), (0.64, -0.12), (0.31, -0.24), (0.35, -0.55), (0., -1.)];
    let (links, mut rechts) = (rand.map(|(x, y)| q(-x, y)), rand.map(|(x, y)| q(x, y)));
    rechts[1..].reverse();
    for (mut f, c) in [(links, c * 1.14), (rechts, c)] {
        w.flaeche(0.995, Pflanze, c, &f);
        f[1..].reverse();
        w.flaeche(0.995, Pflanze, c * 0.8, &f);
    }
}
/// A cone of hops: scales in two rows round a tip that hangs down.
fn dolde(w: &mut Werk, p: V, r: f32) {
    let q = |a: f32, b: f32| (r * a, r * b);
    w.kranz(0.996, Pflanze, V(0.62, 0.78, 0.2), p, &[q(0., -1.5), q(0.5, -0.95), q(0.72, -0.35)], 6);
    w.kranz(0.996, Pflanze, V(0.75, 0.9, 0.26), p, &[q(0.55, -0.4), q(0.8, 0.25), q(0.35, 0.75), q(0., 0.85)], 6);
}

/// The gardener goes down one row after another. The flower-box parameter first
/// reveals the bines from the ground up, then one pole's worth of cones at a time.
pub fn garten(w: &mut Werk, bau: &mut Bau) {
    bau.stufen = vec![(0.05, "Beete"), (0.25, "Stangen"), (0.8, "Schnüre")];
    bau.platz("hopfen", V(1., 0., 2.61), 0.);
    for i in 0..9 {
        let x = (i / 3) as f32 * 2. - 2.;
        let z = 1.8 - (i % 3) as f32 * 1.8;
        let m = V(x, 0., z);
        let h = 3.75 + 0.1 * (i / 3) as f32;
        let f = 0.2 + i as f32 * 0.067;
        // Heaped with the spade: clods of all sizes, no round plate.
        for j in 0..if w.nah { 11 } else { 4 } {
            let (r, c) = (w.los.zw(0.2, 0.33), V(0.35, 0.19, 0.08) * w.los.zw(0.85, 1.12));
            let p = m + kreis(2.4 * j as f32 + i as f32) * (0.055 * j as f32).min(0.34);
            let hoch = 0.19 - 0.009 * j as f32;
            w.kranz(0.06, Erde, c, p, &[(r, -0.12), (r * 0.8, hoch * 0.45), (r * 0.42, hoch * 0.9), (0., hoch)], 8);
        }
        w.rund(f, Balken, EICHE, m - Y * 0.5, m + Y * (h + 0.14), 0.075);
        if i % 3 != 0 {
            let oben = m + Y * h;
            let mitte = oben + Z * 0.9 - Y * 0.09;
            for ende in [oben, oben + Z * 1.8] {
                w.rund(if i == 8 { 1. } else { 0.84 }, Balken, HOLZ, ende, mitte, 0.019);
            }
        }
        if w.nah {
            for j in 0..3 {
                let y = h + j as f32 * 0.032;
                w.kranz(0.87, Brett, STROH, m, &[(0.075, y - 0.02), (0.1, y), (0.075, y + 0.02)], 9);
            }
        }
        let n = if w.nah { 36 } else { 9 };
        let punkt = |t: f32| {
            let d = kreis(2.4 * i as f32 + 28. * t);
            (m + Y * (0.16 + (h - 0.16) * t) + d * 0.16, d)
        };
        for j in 0..n {
            let t = (j as f32 + 0.5) / n as f32;
            let (p, d) = punkt(t);
            let u = t * 0.56;
            let c = V(0.22, 0.43, 0.055) * w.los.zw(0.68, 1.32);
            let g = if w.nah { w.los.zw(0.28, 0.43) } else { 0.56 };
            w.pflanze(reif(i + j, u, u + 0.024), |w| {
                if w.nah {
                    let a = punkt(j as f32 / n as f32).0;
                    let b = punkt((j + 1) as f32 / n as f32).0;
                    w.balken(0.97, Pflanze, c * 0.65, a, b, 0.035, 0.035);
                }
                blatt(w, p, d, 0.43, g, c);
                blatt(w, p, (d + d.kreuz(Y)).eins(), 0.65, g * 0.87, c * 0.86);
            });
            if j % 3 == 1 && t > 0.18 {
                let u = 0.6 + (8 - i) as f32 * 0.044;
                w.pflanze(reif(j, u, u + 0.038), |w| {
                    let q = p + d * 0.19 - Y * 0.15;
                    dolde(w, q, if w.nah { 0.076 } else { 0.13 });
                    if w.nah {
                        dolde(w, q + d.kreuz(Y) * 0.105 - Y * 0.085, 0.066);
                    }
                });
            }
        }
    }
}

/// A shallow wicker basket, carried and stacked with its base at zero.
pub fn hopfenkorb() -> Vec<Netz> {
    let mut w = Werk::neu(true, Los(21));
    let m = Y * 0.;
    let c = V(0.6, 0.33, 0.11);
    w.kranz(1., Brett, c, m, &[(0., 0.), (0.16, 0.), (0.215, 0.22), (0., 0.215)], 12);
    for j in 0..6 {
        let y = j as f32 * 0.04 + 0.015;
        let r = 0.169 + y * 0.25;
        w.kranz(1., Brett, c * 1.25, m, &[(r - 0.01, y - 0.018), (r, y), (r - 0.01, y + 0.018)], 12);
    }
    for j in 0..14 {
        let d = kreis(2.4 * j as f32);
        dolde(&mut w, d * (0.048 * (j as f32).sqrt()) + Y * (0.31 - 0.005 * j as f32), 0.065);
    }
    w.netze
}

/// The froth on the wort: bubbles in two halves that turn against each other and heave in turn (bild::gewerk). They crowd at the
/// rim, in the middle the wort boils through. The origin lies in the middle of the surface.
pub fn schaum() -> [Vec<Netz>; 2] {
    [0, 1].map(|halb| {
        let mut w = Werk::neu(true, Los(5 + halb));
        for i in 0..150 {
            let weit = ((i as f32 + 0.5) / 150.).powf(0.36);
            let p = kreis(i as f32 * 2.4 + halb as f32 + w.los.zw(-0.3, 0.3)) * (0.725 * weit);
            let g = w.los.zw(0.022, 0.056) * (0.4 + 0.6 * weit.powi(3));
            let c = V(3., 2.2, 1.25) * w.los.zw(0.8, 1.15);
            w.kranz(1., Putz, c, p - Y * (g * 0.25), &[(g, 0.), (g * 0.78, g * 0.62), (0., g)], 7);
        }
        w.netze
    })
}
