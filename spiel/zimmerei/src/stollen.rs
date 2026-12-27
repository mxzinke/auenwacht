//! The gallery: its timbered mouth in the rock, the way into the dark, the shaft beside it, and what is moved there
//! (bild::grube): the mine car, the wheel over the shaft, and the ore in every state between the two.
use super::*;
use gewerbe::{LEBEND, berg, bruchstueck};
use std::f32::consts::TAU;

/// How far one looks into the mountain, and how wide and high the way is there.
const TIEF: f32 = 2.7;
pub(crate) const GANG: [f32; 2] = [1.72, 3.05];
/// Behind the last timbers it is dark: half as wide as that way is, and how high.
pub const DUNKEL: [f32; 2] = [1.46, 2.36];
/// Top of the planks over the mouth.
pub(crate) const DACH: f32 = 3.33;
/// The hub of the wheel over the shaft (regeln::werk::SCHACHT), and how thick the rope lies on its drum.
pub const NABE: [f32; 3] = [2.85, 1.12, 1.27];
pub const TROMMEL: f32 = 0.18;
/// Where the rope goes down.
pub const SCHACHT: [f32; 2] = [2.7, 0.6];
/// The dark in the shaft lies this deep, its rim this high.
const SCHWARZ: f32 = 0.24;
const RAND: f32 = 0.4;
/// Half the gauge, and the top of the rails.
const SPUR: f32 = 0.42;
const SCHIENE: f32 = 0.135;
/// Wheels of the mine car: their size, and how far before and behind its middle.
pub const LORENRAD: f32 = 0.19;
pub const LORENACHSE: f32 = 0.33;
pub fn achshoehe() -> f32 {
    SCHIENE + LORENRAD
}
/// What is broken here: the lumps in three tones, and how the vein shows in the rock.
struct Erzart {
    brocken: [V; 3],
    ader: V,
}
fn erzart(kohle: bool) -> Erzart {
    if kohle {
        Erzart { brocken: [V(0.155, 0.155, 0.185), V(0.23, 0.225, 0.245), V(0.1, 0.1, 0.12)], ader: V(0.1, 0.1, 0.115) }
    } else {
        Erzart { brocken: [V(0.88, 0.7, 0.6), V(1.2, 0.56, 0.3), V(0.6, 0.55, 0.56)], ader: V(0.72, 0.29, 0.13) }
    }
}
pub fn stollen(w: &mut Werk, bau: &mut Bau) {
    // A crag of many broken blocks leans over the recessed timber portal.
    for (x, y, z, b, h, t) in [
        (-1.95, 0., -2.7, 2.0, 3.5, 1.7),
        (0.2, 0., -2.9, 2.3, 4.7, 1.9),
        (2.0, 0., -2.6, 1.9, 3.9, 1.8),
        (-2.75, 0., -0.9, 0.95, 2.7, 1.5),
        (2.75, 0., -1.15, 0.9, 2.5, 1.15),
        (-2.95, 0., 0.7, 0.75, 1.5, 0.95),
        (-0.8, 3.1, -1.75, 1.25, 1.15, 1.05),
        (1.1, 3.05, -1.7, 1.15, 0.95, 1.),
        (-2.3, 2.2, -1.6, 0.95, 1.2, 0.95),
        (2.35, 2.0, -1.65, 0.85, 1.25, 0.9),
    ] {
        berg(w, V(x, y, z), V(b, h, t), -0.4, true);
    }
    if w.nah {
        // What broke off lies at the foot, but not where somebody walks or puts something down.
        let mut j = 0;
        while j < 26 {
            let p = V(w.los.zw(-3.4, -2.35) * if j % 4 == 0 { -1. } else { 1. }, 0., w.los.zw(0.5, 3.5));
            let r = w.los.zw(0.07, 0.3);
            let weg = |x: f32, z: f32, weit: f32| (p.0 - x).hypot(p.2 - z) < weit + r;
            if weg(-2.32, 2.122, 0.62) || weg(-2.32, 2.85, 0.35) || p.0 > 0. && (p.2 < 2.7 || p.0 < 3.1) {
                continue;
            }
            j += 1;
            let c = V(1.02, 0.97, 0.9) * w.los.zw(0.75, 1.05);
            bruchstueck(w, 0.073, p, r, c, true);
        }
    }
    gang(w);
    portal(w);
    // A second light, further in.
    dorf::lampe(w, bau, V(1.24, 2.2, -0.93));
    dorf::lampe(w, bau, V(-1.54, 2.314, 0.89));
    gleis(w);
    haspel(w);
    bau.platz("eisen", V(-2.32, 0., 2.122), 0.);
    bau.platz("kohle", V(-2.32, 0., 2.122), 0.);
}
/// The way in: rough rock that loses the daylight within a few steps, and at its end only the dark between two timbers.
fn gang(w: &mut Werk) {
    let [x, h] = GANG;
    let n = if w.nah { 5 } else { 1 };
    let licht = |k: usize| V(1.35, 1.08, 0.85) * (0.1 + 0.9 * (1. - k as f32 / n as f32).powf(1.6));
    let ring = |k: usize| {
        let (z, v) = (-0.5 - (TIEF - 0.5) * k as f32 / n as f32, 0.07 * (k as f32 * 2.3).sin());
        [V(-x, -0.02, z), V(-x + v, h * 0.55, z), V(-x * 0.86, h, z), V(x * 0.86, h - v * 0.5, z), V(x + v, h * 0.55, z), V(x, -0.02, z)]
    };
    for k in 0..n {
        let (a, b) = (ring(k), ring(k + 1));
        for i in 0..5 {
            let j = i + 1;
            w.flaeche(0.163, Erde, licht(k), &[b[i], b[j], a[j], a[i]]);
            w.toene(Erde, &[licht(k + 1), licht(k + 1), licht(k), licht(k)]);
            w.bild(Erde, &[[LEBEND, 0.]; 4]);
        }
        // Trodden earth, darker with every step.
        let y = Y * 0.012;
        w.flaeche(0.163, Erde, licht(k), &[a[0] + y, a[5] + y, b[5] + y, b[0] + y]);
        w.toene(Erde, &[licht(k) * 0.8, licht(k) * 0.8, licht(k + 1) * 0.8, licht(k + 1) * 0.8]);
    }
    // The rock round the opening, and in it nothing at all.
    let [b, hoch] = DUNKEL;
    let z = Z * -TIEF;
    let e = ring(n);
    let c = licht(n) * 1.2;
    let [l, r] = [-1., 1.].map(|r| V(b * r, hoch, 0.) + z);
    let mitte = Y * hoch + z;
    for (p, mal) in [
        (&[e[0], X * -b + z, l, e[1]][..], 1.),
        (&[e[1], l, e[2]], 1.05),
        (&[l, mitte, e[2]], 1.1),
        (&[e[2], mitte, e[3]], 0.95),
        (&[e[3], mitte, r], 0.9),
        (&[e[3], r, e[4]], 1.05),
        (&[e[4], r, X * b + z, e[5]], 1.),
    ] {
        w.flaeche(0.163, Erde, c * mal, p);
        w.bild(Erde, &vec![[LEBEND, 0.]; p.len()]);
    }
    w.flaeche(0.163, Erde, X * 0., &[X * -b + z, X * b + z, V(b, hoch, 0.) + z, V(-b, hoch, 0.) + z]);
    if !w.nah {
        return;
    }
    // Set after set of timber, the last frames the dark.
    for (i, z) in [-1.15, -1.9, -TIEF + 0.09].into_iter().enumerate() {
        let c = [0.8, 0.45, 0.3][i];
        let oben = if i == 2 { hoch + 0.07 } else { 2.86 };
        for r in [-1., 1.] {
            w.brett(0.28, EICHE * c, V(r * 1.62, 0., z), V(r * (1.5 + 0.02 * i as f32), oben, z), if i == 2 { 0.17 } else { 0.21 });
        }
        w.brett(0.35, HOLZ * c, V(-1.64, oben + 0.02, z), V(1.64, oben + 0.02, z), if i == 2 { 0.18 } else { 0.21 });
    }
}
fn portal(w: &mut Werk) {
    for r in [-1., 1.] {
        // Planks behind the posts hold the scree back.
        let n = if w.nah { 5 } else { 1 };
        for i in 0..n {
            let h = 2.93 / n as f32;
            let c = EICHE * [1., 0.84, 1.08, 0.92, 1.02][i];
            w.block(0.416, Brett, c, V(1.99 * r, h * (i as f32 + 0.5), -0.023), V(0.112, h - 0.012, 1.19 + 0.05 * (i as f32 * 2.3).sin()));
        }
        if w.nah {
            w.block(0.432, Balken, EICHE, V(1.857 * r, 3.081, -0.204), V(0.178, 0.277, 1.964));
        }
    }
    // The roof: planks side by side across the lintels, none quite as long as the next.
    let n = if w.nah { 13 } else { 1 };
    for i in 0..n {
        let breit = 4.1 / n as f32;
        let (u, los) = (i as f32 + 0.5, if w.nah { [w.los.zw(0., 1.), w.los.zw(0., 1.), w.los.zw(0., 1.)] } else { [0.4; 3] });
        let (vorn, hinten) = (0.68 + 0.16 * los[0], -1.68);
        let m = V(-2.05 + breit * u, DACH - 0.042 + 0.022 * los[1], (vorn + hinten) * 0.5);
        w.block(0.426 + 0.001 * i as f32, Brett, EICHE * (0.86 + 0.34 * los[2]), m, V(breit - 0.014, 0.07, vorn - hinten));
    }
    for i in 0..3 {
        if !w.nah && i != 2 {
            continue;
        }
        let p = Z * (i as f32 * 0.534 - 0.541);
        for r in [-1., 1.] {
            let q = p + X * (r * 1.963);
            w.brett(0.27, EICHE, q, q + V(-0.334 * r, 3.031, 0.), 0.296);
            if w.nah {
                w.brett(0.379, HOLZ, q + V(-0.176 * r, 2.053, 0.), q + V(-1.032 * r, 2.968, 0.), 0.213);
            }
            if w.nah && i == 2 {
                // A flat stone under the foot, wedges where the lintel sits.
                w.block(0.2, Bruchstein, STEIN, q + Y * 0.04, V(0.46, 0.12, 0.42));
                w.block(0.36, Balken, HOLZ, q + V(-0.33 * r, 2.95, 0.17), V(0.26, 0.07, 0.05));
            }
        }
        w.block(0.347, Balken, HOLZ, p + Y * 3.097, V(4.298, 0.298, 0.326));
    }
    if w.nah {
        // Hammer and pick, crossed on a board over the way in: whose trade this is.
        let m = V(0., 3.02, 0.72);
        w.block(0.93, Brett, HOLZ * 1.7, m, V(0.86, 0.5, 0.05));
        for r in [-1., 1.] {
            w.block(0.925, Eisen, METALL * 1.5, m + V(0.34 * r, 0.2, -0.02), V(0.05, 0.2, 0.06));
            let (d, quer) = (V(0.83 * r, 0.56, 0.), V(0.56 * r, -0.83, 0.));
            let q = m + Z * if r > 0. { 0.03 } else { 0.05 };
            w.brett(0.935, EICHE * 0.8, q - d * 0.3, q + d * 0.27, 0.036);
            let kopf = q + d * 0.22 + Z * 0.006;
            if r > 0. {
                w.brett(0.936, METALL * 1.3, kopf - quer * 0.1, kopf + quer * 0.1, 0.075);
            } else {
                for s in [-1., 1.] {
                    w.brett(0.936, METALL * 1.3, kopf, kopf + quer * (0.15 * s) - d * 0.035, 0.045);
                }
            }
        }
    }
}
/// Rails of wood with iron on them, from the dark out to the end of the yard. They lie low: whoever pushes walks between them.
fn gleis(w: &mut Werk) {
    for j in -5..9 {
        if !w.nah && (j < 0 || j % 3 != 1) {
            continue;
        }
        let (z, dunkel) = (j as f32 * 0.486 - 0.27, if j < 0 { (0.72 + 0.12 * j as f32).max(0.12) } else { 1. });
        let schief = if w.nah { w.los.zw(-0.03, 0.03) } else { 0. };
        w.brett(0.19, EICHE * dunkel, V(-0.66, 0., z - schief), V(0.66, 0.004, z + schief), 0.11);
    }
    let teile: &[(f32, f32, f32)] = if w.nah { &[(-0.45, 3.86, 1.), (-1.6, -0.45, 0.5), (-TIEF, -1.6, 0.2)] } else { &[(-0.5, 3.86, 1.)] };
    for r in [-1., 1.] {
        for &(a, b, c) in teile {
            if w.nah {
                w.block(0.212, Balken, HOLZ * c, V(SPUR * r, 0.082, (a + b) * 0.5), V(0.1, 0.07, b - a));
            }
            w.block(0.226, Eisen, METALL * (1.7 * c), V(SPUR * r, SCHIENE - 0.009, (a + b) * 0.5), V(0.055, 0.02, b - a));
        }
    }
    // Here it stops.
    w.brett(0.23, EICHE, V(-0.62, 0.17, 3.9), V(0.62, 0.17, 3.9), 0.19);
    if w.nah {
        for r in [-1., 1.] {
            w.brett(0.225, EICHE, V(SPUR * r, -0.1, 4.03), V(SPUR * r, 0.36, 3.99), 0.12);
        }
    }
}
/// The shaft beside the mouth: a timbered rim round the dark, and the two trestles that carry the wheel. The wheel itself: `schachtrad`.
fn haspel(w: &mut Werk) {
    let [x, z] = SCHACHT;
    let (b, t) = (0.43, 0.4);
    if !w.nah {
        w.block(0.3, Balken, EICHE * 0.9, V(x, RAND * 0.5, z), V(2. * b + 0.13, RAND, 2. * t + 0.13));
    }
    let h = RAND / 3.;
    for i in 0..if w.nah { 3 } else { 0 } {
        // Beams laid crosswise, the ends of every other layer stick out.
        let (y, e) = (h * (i as f32 + 0.5), if i % 2 == 0 { 0.09 } else { -0.02 });
        let c = EICHE * [1., 0.86, 1.1][i];
        for r in [-1., 1.] {
            w.block(0.3, Balken, c, V(x + r * b, y, z), V(0.13, h - 0.008, 2. * t + 0.13 - 2. * e));
            w.block(0.3, Balken, c * 0.95, V(x, y, z + r * t), V(2. * b + 0.13 + 2. * e, h - 0.008, 0.13));
        }
    }
    // Wiped like a table, or snow would close it.
    let y = Y * if w.nah { SCHWARZ } else { RAND + 0.02 };
    w.gewischt(|w| w.flaeche(0.29, Brett, X * 0., &[V(x - b, 0., z + t) + y, V(x + b, 0., z + t) + y, V(x + b, 0., z - t) + y, V(x - b, 0., z - t) + y]));
    let [m, nabe, vorn] = NABE;
    for z in [z - t - 0.13, vorn - 0.135] {
        for r in [-1., 1.] {
            w.brett(0.33, EICHE, V(m + r * 0.5, 0., z + 0.05 * r), V(m - r * 0.14, nabe + 0.2, z + 0.05 * r), 0.105);
        }
        if w.nah {
            w.block(0.34, Balken, EICHE, V(m, nabe - 0.13, z), V(0.36, 0.09, 0.2));
            w.block(0.34, Balken, EICHE, V(m, 0.3, z), V(0.92, 0.09, 0.09));
        }
    }
}
/// Drum, rope and wheel. The origin is the hub, the axle runs away from whoever turns it, -Z.
fn rad(w: &mut Werk, f: f32) {
    let m = X * 0.;
    w.rund(f, Balken, HOLZ, m - Z * 1.12, m - Z * 0.24, TROMMEL - 0.03);
    if w.nah {
        w.rund(f, Balken, EICHE, m - Z * 1.3, m + Z * 0.09, 0.055);
        for z in [-1.12, -0.29] {
            w.rund(f, Balken, EICHE, m + Z * z, m + Z * (z + 0.045), 0.225);
        }
        for j in 0..9 {
            let a = m + Z * (-0.93 + 0.052 * j as f32);
            w.rund(f, Tuch, STROH * 0.9, a, a + Z * 0.047, TROMMEL - 0.004);
        }
    }
    let n = if w.nah { 16 } else { 8 };
    let d = |i: usize| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        V(c, s, 0.)
    };
    for i in 0..n {
        w.balken(f, Balken, HOLZ * if i % 2 == 0 { 1. } else { 0.92 }, m + d(i) * 0.57, m + d(i + 1) * 0.57, 0.09, 0.065);
    }
    if !w.nah {
        for i in 0..4 {
            w.brett(f, EICHE, m - d(i) * 0.62, m + d(i) * 0.62, 0.055);
        }
        return;
    }
    for i in 0..8 {
        let d = d(i * n / 8);
        w.brett(f, EICHE, m, m + d * 0.66, 0.055);
        if w.nah {
            // The grips lie where the clip reaches for them (bruch::GRIFF, bewegung/arbeit.py).
            w.rund(f, Balken, HOLZ, m + d * bruch::GRIFF + Z * 0.02, m + d * bruch::GRIFF + Z * 0.2, 0.022);
        }
    }
    if w.nah {
        w.rund(f, Balken, HOLZ, m - Z * 0.07, m + Z * 0.075, 0.12);
    }
}
fn teil(mass: [f32; 2], nr: u64, bauen: impl Fn(&mut Werk)) -> Bau {
    modell(mass, Los(nr), |w, _| bauen(w))
}
pub fn schachtrad() -> Bau {
    teil([1.3, 1.6], 21, |w| rad(w, 0.97))
}
/// An open mine car. Its middle stands on the rails at the origin, a bar to push at either end.
/// The wheels are no part of the near picture, see `radsatz`.
pub fn lore() -> Bau {
    teil([1., 1.7], 22, |w| {
        let f = 0.966;
        let achse = achshoehe();
        if !w.nah {
            for r in [-1., 1.] {
                w.lokal(V(0., achse, r * LORENACHSE), X, |w| radpaar(w, f));
            }
        }
        for r in [-1., 1.] {
            w.block(f, Balken, EICHE, V(0.27 * r, achse + 0.1, 0.), V(0.1, 0.1, 1.12));
            w.block(f, Eisen, METALL * 1.5, V(0.27 * r, achse + 0.01, LORENACHSE), V(0.07, 0.11, 0.1));
            w.block(f, Eisen, METALL * 1.5, V(0.27 * r, achse + 0.01, -LORENACHSE), V(0.07, 0.11, 0.1));
        }
        // Boards, wider apart at the top than at the floor.
        let (unten, oben) = (achse + 0.16, 1.);
        let n = if w.nah { 4 } else { 1 };
        let seite = |u: f32| (0.31 + 0.11 * u, 0.5 + 0.07 * u);
        w.block(f, Brett, HOLZ * 0.55, V(0., unten + 0.015, 0.), V(0.62, 0.03, 1.));
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32 - 0.012);
            let c = HOLZ * [0.86, 1.02, 0.92, 1.08][i];
            let [(xa, za), (xb, zb)] = [seite(a), seite(b)];
            let y = |u: f32| Y * (unten + (oben - unten) * u);
            for r in [-1., 1.] {
                let d = 0.035;
                // Along both sides, then the two ends between them. Seen from within they are as thick as boards.
                let laengs = |x: f32, z: f32, u: f32| V(x * r, 0., z) + y(u);
                let quer = |x: f32, z: f32, u: f32| V(x, 0., z * r) + y(u);
                for innen in [0., d] {
                    let s = if innen > 0. { -r } else { r };
                    let mut p = vec![laengs(xa - innen, za, a), laengs(xa - innen, -za, a), laengs(xb - innen, -zb, b), laengs(xb - innen, zb, b)];
                    let mut q = vec![quer(-xa, za - innen, a), quer(xa, za - innen, a), quer(xb, zb - innen, b), quer(-xb, zb - innen, b)];
                    if s < 0. {
                        p.reverse();
                        q.reverse();
                    }
                    let c = if innen > 0. { c * 0.6 } else { c };
                    w.flaeche(f, Brett, c, &p);
                    w.flaeche(f, Brett, c * 0.95, &q);
                }
            }
        }
        // The rim, and iron round the corners.
        let (xo, zo) = seite(1.);
        for r in [-1., 1.] {
            w.block(f, Balken, EICHE * 1.2, V((xo - 0.015) * r, oben, 0.), V(0.07, 0.05, 2. * zo + 0.06));
            w.block(f, Balken, EICHE * 1.2, V(0., oben, (zo - 0.015) * r), V(2. * xo, 0.05, 0.07));
            if w.nah {
                for s in [-1., 0., 1.] {
                    let ((xu, zu), z) = (seite(0.), s * 0.86);
                    w.balken(f, Eisen, METALL * 1.8, V((xu + 0.012) * r, unten - 0.02, z * zu), V((xo + 0.012) * r, oben + 0.02, z * zo), 0.022, 0.06);
                }
            }
            // Arms and bar at the height of the hands.
            for x in [-1., 1.] {
                w.brett(f, EICHE, V(x * 0.36, 0.8, r * (zo - 0.05)), V(x * 0.36, GRIFFHOCH, r * SCHUB), 0.05);
            }
            w.rund(f, Balken, HOLZ, V(-0.43, GRIFFHOCH, r * SCHUB), V(0.43, GRIFFHOCH, r * SCHUB), 0.026);
        }
    })
}
/// From the middle of the car to the bar one pushes, and its height: the hands of the clip `schieben`.
pub const SCHUB: f32 = 0.72;
const GRIFFHOCH: f32 = 0.85;
/// Two wheels on their axle, that turns with them. The origin is its middle.
pub fn radsatz() -> Bau {
    teil([1., 0.4], 23, |w| radpaar(w, 0.966))
}
fn radpaar(w: &mut Werk, f: f32) {
    if w.nah {
        w.rund(f, Eisen, METALL * 1.6, X * -0.5, X * 0.5, 0.028);
    }
    for r in [-1., 1.] {
        let m = X * (SPUR * r);
        // The tyre is only a rim: the grain of the disc shows that it turns.
        w.rund(f, Eisen, METALL * 1.8, m - X * 0.02, m + X * 0.02, LORENRAD);
        if w.nah {
            w.rund(f, Balken, HOLZ * 0.8, m - X * 0.032, m + X * 0.032, LORENRAD - 0.012);
            w.brett(f, METALL * 1.8, m + V(0.038 * r, -0.13, 0.), m + V(0.038 * r, 0.13, 0.), 0.024);
            w.brett(f, METALL * 1.8, m + V(0.038 * r, 0., -0.13), m + V(0.038 * r, 0., 0.13), 0.024);
        }
    }
}
/// Three lines from the end of the rope, the origin, to the rim of a basket, and so far below its floor hangs.
pub const GEHAENGE: f32 = 0.44;
pub fn gehaenge() -> Bau {
    teil([0.6, 0.6], 26, |w| {
        for i in 0..3 {
            w.brett(1., STROH * 0.85, Y * 0., kreis(TAU * i as f32 / 3.) * 0.235 - Y * (GEHAENGE - 0.21), 0.02);
        }
    })
}
/// The lamp before the dark, on a hook in the last timbers. The origin is that of the house.
pub const GRUBENLICHT: [f32; 3] = [-0.8, 1.93, -2.34];
pub fn grubenlicht() -> Bau {
    teil([1., 1.], 27, |w| {
        let [x, y, z] = GRUBENLICHT;
        let p = V(x, y, z);
        w.brett(0.99, METALL * 1.6, p + Y * 0.2, V(x, DUNKEL[1] + 0.02, z - 0.1), 0.02);
        dorf::laternenkorb(w, p);
    })
}
/// What lies in the car. The origin is that of the car.
pub fn ladung(kohle: bool) -> Bau {
    let art = erzart(kohle);
    teil([0.8, 1.1], 24, |w| {
        w.block(0.982, Erde, art.brocken[2] * 0.6, Y * 0.86, V(0.72, 0.03, 0.98));
        for j in 0..if w.nah { 38 } else { 6 } {
            let u = V(w.los.zw(-1., 1.), 0., w.los.zw(-1., 1.));
            let r = if w.nah { w.los.zw(0.06, 0.115) } else { 0.24 };
            let hoch = 0.13 * (1. - u.0 * u.0) * (1. - u.2 * u.2);
            let o = V(u.0 * (0.38 - r), 0.86 + hoch, u.2 * (0.52 - r));
            let c = art.brocken[j % 3] * w.los.zw(0.85, 1.15);
            bruchstueck(w, 0.982, o, r, c, true);
        }
    })
}
/// The heap where the lumps are broken up, the vein in the walls of the gallery and what fell from it. The origin is that of the house.
pub fn erz(kohle: bool) -> Bau {
    let art = erzart(kohle);
    teil([7., 8.], 25, |w| {
        let n = if w.nah { 46 } else { 7 };
        for j in 0..n {
            let q = ((j as f32 + 0.5) / n as f32).sqrt();
            let d = kreis(j as f32 * 2.4) * q;
            let r = if w.nah { [0.17, 0.12, 0.2, 0.09][j % 4] * w.los.zw(0.85, 1.1) } else { 0.3 };
            let c = art.brocken[j % 3] * w.los.zw(0.85, 1.15);
            bruchstueck(w, 0.974, V(2.12 + d.0 * 0.95, 0.42 * (1. - q * q) - 0.03, 3.4 + d.2 * 0.36), r, c, true);
        }
        if !w.nah {
            return;
        }
        // Crumbs all round it, and lost ones along the rails.
        for j in 0..30 {
            let p = if j < 18 {
                {
                    let a = kreis(w.los.zw(0., TAU));
                    V(2.12 + 1.25 * a.0, 0., 3.4 + 0.58 * a.2)
                }
            } else {
                V(w.los.zw(-0.9, 0.9), 0., w.los.zw(0.2, 3.6))
            };
            let r = w.los.zw(0.018, 0.045);
            bruchstueck(w, 0.975, p, r, art.brocken[j % 3], true);
        }
        // The vein climbs along the right wall and over the opening. It lies on the rock like the break it is.
        let [b, hoch] = DUNKEL;
        let band = |j: usize| {
            let u = j as f32 / 9.;
            let wackelt = 0.05 * (j as f32 * 2.7).sin();
            if j < 6 {
                let z = -0.75 - 0.36 * j as f32;
                (V(GANG[0] - 0.05 - 0.05 * u, 0.75 + 0.19 * j as f32 + wackelt, z), -X)
            } else {
                (V(b - 0.42 * (j - 6) as f32, hoch + 0.3 + wackelt, -TIEF + 0.03), Z)
            }
        };
        for (von, bis) in [(0, 5), (6, 9)] {
            for j in von..bis {
                let ((p, vor), (q, _)) = (band(j), band(j + 1));
                let dick = |j: usize| Y * (0.12 + 0.05 * (j as f32 * 1.9).sin());
                let dunkel = if j < 6 { 0.75 - 0.11 * j as f32 } else { 0.4 };
                let mut v = [p - dick(j), q - dick(j + 1), q + dick(j + 1), p + dick(j)];
                if (v[1] - v[0]).kreuz(v[3] - v[0]).punkt(vor) < 0. {
                    v.reverse();
                }
                w.flaeche(0.976, Erde, art.ader * (dunkel * 1.6), &v);
                w.bild(Erde, &[[LEBEND, 0.]; 4]);
                bruchstueck(w, 0.976, (p + q) * 0.5 - vor * 0.05, 0.09, art.brocken[j % 3] * dunkel, true);
            }
        }
        for j in 0..8 {
            let u = j as f32;
            bruchstueck(w, 0.976, V(1.5 + 0.1 * (u * 5.3).sin(), 0., -0.8 - 0.24 * u), 0.07 + 0.035 * (u * 2.9).sin(), art.brocken[j % 3] * (0.75 - 0.07 * u), true);
        }
    })
}
