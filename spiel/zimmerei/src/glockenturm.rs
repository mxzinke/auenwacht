//! The bell tower: a round stone shaft, an open room of posts under a pointed roof, and in it a bell that is rung from the ground.
//! Its rope runs from a wheel beside the bell over a sheave under the eaves and down outside, where one sees who makes the noise.
use super::*;
use std::f32::consts::{FRAC_PI_3, TAU};
use turm::{DACHROT, SAND, WERKSTEIN, rundum};

/// Height of the shaft, of the floor on it and of the eaves.
const SCHAFT: f32 = 6.3;
pub const BODEN: f32 = SCHAFT + 0.12;
/// Where pigeons sit on its ledge, before the feet of the posts.
pub const TAUBENRAND: f32 = 1.72;
const OBEN: f32 = SCHAFT + 2.95;
/// The axle of the bell, its radius at the rim, and how high the rim hangs.
const ACHSE: f32 = OBEN - 0.6;
const GLOCKE: f32 = 0.64;
const RAND: f32 = ACHSE - 0.14 - 2.1 * GLOCKE;
/// The wheel: its radius, and how far beside the bell. The rope hangs that far to the side and `SEIL` metres out.
pub const LAEUTRAD: f32 = 0.5;
const DANEBEN: f32 = 0.5;
const SEIL: f32 = 2.05;
/// The sheave under the eaves.
const ROLLE: f32 = 0.07;
const ROLLENHOCH: f32 = OBEN - 0.42;
/// The rope leaves the tower between two posts, to the left of the door. x runs along the axle, z out to the rope.
/// The place on the ground stands in regeln/src/gelaeut.rs as well.
const SEILSEITE: f32 = -FRAC_PI_3;
/// So high is the thick woollen grip in the middle of a pull, and how long. Hands: `laeuten` in bewegung/arbeit.py.
pub const GRIFF: f32 = 1.34;
/// Everything that moves, in this order in `Bau::dreht`.
pub const GLOCKE_NR: usize = 0;
pub const KLOEPPEL_NR: usize = 1;
pub const SEIL_NR: usize = 2;

const BRONZE: V = V(1.24, 0.72, 0.2);

pub fn glockenturm(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    let n = if w.nah { 28 } else { 10 };
    w.kranz(0.05, Erde, WERKSTEIN * 0.78, o, &[(2.24, -0.6), (2.24, 0.1), (2.19, 0.14), (1.3, 0.14)], n);
    let r = |y: f32| 1.62 * (1. - 0.014 * y.max(0.)) + 0.24 * (1. - y / 0.9).clamp(0., 1.).powi(2);
    let hoehen: &[f32] = if w.nah { &[-0.8, 0.12, 0.45, 0.9, 2.6, 4.4, SCHAFT] } else { &[-0.8, 0.12, 0.9, SCHAFT] };
    let innen = if w.nah { 0. } else { 0.012 };
    let profil: Vec<_> = hoehen.iter().map(|&y| (r(y) - innen, y)).collect();
    turm::schaft(w, (0.07, 0.32), Bruchstein, SAND, &profil, n);
    turm::buckel_offen(w, 0.33, o, r, 0.9, SCHAFT - 0.5, 18, 0.56);
    pforte(w, bau);
    for (a, y) in [(0f32, 4.2), (2.1, 2.9), (4.2, 3.6)] {
        // As far out that the wall does not bulge into the opening.
        rundum(w, o, a, r(y) + 0.006, |w| turm::fenster(w, Y * y, 0.42, 0.78, WERKSTEIN));
    }
    let k = r(SCHAFT) + 0.32;
    turm::konsolen(w, 0.37, Y * SCHAFT, r(SCHAFT), k, 14);
    w.kranz(0.39, Erde, WERKSTEIN * 0.9, Y * SCHAFT, &[(k - 0.02, -0.02), (k + 0.03, 0.02), (k + 0.03, 0.12), (0., 0.12)], n);
    vorhaben::pfosten(w, 6, k - 0.2, BODEN, OBEN, 0.2);
    turm::kegel(w, Y * (OBEN + 0.08), k + 0.42, 3.1, Ziegel, DACHROT);
    let p = Y * (OBEN + 3.1 + 0.92);
    w.brett(0.953, METALL, p - Y * 0.2, p + Y * 0.12, 0.035);
    wetterhahn::wetterhahn(w, p + Y * 0.12, 0.9);
    rundum(w, o, SEILSEITE, 0., |w| stuhl(w, k));
    gelaeut(w, bau);
    dorf::lampe(w, bau, V(1.06, 2.2, 1.56));
}
/// Two steps and a low door for a small sexton, in a stone case of its own: the wall is too round for one.
fn pforte(w: &mut Werk, bau: &mut Bau) {
    let (vorn, tritt) = (1.73, 0.44);
    w.block(0.31, Bruchstein, SAND, V(0., 0.9, vorn - 0.31), V(1.5, 3.4, 0.6));
    // Rain runs off the slab on it.
    w.balken(0.33, Erde, WERKSTEIN, V(0., 2.72, vorn - 0.42), V(0., 2.62, vorn + 0.09), 0.13, 1.68);
    fachwerk::steintuer(w, V(0., tritt, vorn), 0.5, 1.35);
    bau.treppe = Some([0., vorn + 0.09, 2., tritt]);
    for i in 0..2 {
        w.block(0.177, Erde, WERKSTEIN * (0.88 + 0.08 * i as f32), V(0., 0.11 * (i + 1) as f32 - 0.2, vorn + 0.45 - 0.3 * i as f32), V(1.5, 0.22 * (i + 1) as f32 + 0.4, 0.34));
    }
}
/// What carries the bell and leads its rope, and the hatch through which somebody comes up to grease it.
fn stuhl(w: &mut Werk, k: f32) {
    w.block(0.44, Balken, EICHE, Y * (OBEN - 0.02), V(2. * k - 0.4, 0.22, 0.24));
    if !w.nah {
        return;
    }
    // Two hangers with the bearings, outside of bell and wheel.
    for (x, dick) in [(-0.62, 0.14), (0.74, 0.14)] {
        w.block(0.445, Balken, EICHE, V(x, ACHSE + 0.16, 0.), V(dick, 0.68, 0.2));
        w.block(0.446, Eisen, METALL, V(x, ACHSE, 0.), V(dick + 0.03, 0.12, 0.23));
    }
    // The fork with the sheave hangs from the ring of the roof.
    let m = V(DANEBEN, ROLLENHOCH, SEIL - ROLLE);
    for s in [-1., 1.] {
        let quer = X * (s * 0.045);
        w.seiten(0.95, Eisen, METALL, m + quer + Y * 0.2, V(0.014, 0.52, 0.05), &[X, -X, Z, -Z, -Y]);
    }
    w.rund(0.951, Balken, EICHE, m - X * 0.03, m + X * 0.03, ROLLE);
    w.rund(0.951, Eisen, METALL, m - X * 0.055, m + X * 0.055, 0.018);
    // From the top of the wheel to the sheave.
    let weit = SEIL - ROLLE;
    let (hoch, lang) = (ROLLENHOCH - ACHSE, weit.hypot(ROLLENHOCH - ACHSE));
    let senkrecht = V(0., weit / lang, -hoch / lang);
    let achse = V(DANEBEN, ACHSE, 0.);
    // The sheave turns the other way round a smaller circle, but both lie on the same side of the rope.
    w.rund(0.956, Tuch, SEILTON, achse + senkrecht * LAEUTRAD, m + senkrecht * ROLLE, DICK);
    w.block(0.4, Brett, HOLZ * 0.8, V(-0.3, BODEN + 0.02, -0.95), V(0.8, 0.05, 0.7));
    for x in [-0.55, -0.05] {
        w.block(0.401, Eisen, METALL, V(x, BODEN + 0.05, -0.95), V(0.06, 0.02, 0.72));
    }
}
const SEILTON: V = V(1.0, 0.72, 0.4);
const DICK: f32 = 0.017;

/// Bell, clapper and the end of the rope. The first two turn about the axle, the last goes up and down.
fn gelaeut(w: &mut Werk, bau: &mut Bau) {
    let achse = kreis(SEILSEITE + TAU / 4.);
    w.dreh(bau, Y * ACHSE, achse, |w| {
        w.lokal(X * 0., achse, |w| {
            w.rund(0.93, Eisen, METALL, X * -0.72, X * 0.84, 0.035);
            w.block(0.93, Balken, EICHE * 0.9, Y * 0.02, V(1., 0.24, 0.22));
            glocke(w, Y * (RAND - ACHSE), GLOCKE);
            rad(w);
        })
    });
    let zapfen = RAND + 1.5 * GLOCKE;
    w.dreh(bau, Y * zapfen, achse, |w| {
        let lang = zapfen - RAND - 0.2 * GLOCKE;
        w.rund(0.942, Eisen, METALL, Y * 0.02, Y * -lang, 0.026);
        w.kranz(0.942, Eisen, METALL, Y * -lang, &[(0., -0.13), (0.07, -0.1), (0.105, -0.01), (0.09, 0.07), (0.03, 0.17)], 10);
    });
    // Built where it hangs, so that the wind takes both pieces of the rope alike. It begins above the end of the upper one.
    let lot = kreis(SEILSEITE) * SEIL + achse * DANEBEN;
    let oben = Y * ROLLENHOCH;
    let haengend = |w: &mut Werk, von: f32, bis: f32| {
        let n = ((von - bis) / 0.7).ceil();
        for i in 0..n as i32 {
            let y = |k: i32| Y * (von + (bis - von) * k as f32 / n);
            w.rund(0.957, Tuch, SEILTON, lot + y(i), lot + y(i + 1), DICK);
        }
    };
    if w.nah {
        w.haengend(0, oben, 0.05, |w| haengend(w, ROLLENHOCH, 3.));
    }
    w.dreh(bau, X * 0., Y, |w| {
        w.haengend(0, oben, 0.05, |w| {
            haengend(w, 3.5, 0.62);
            // A knot at the end, and the grip: wool in the colours of the town.
            w.rund(0.958, Tuch, SEILTON * 0.8, lot + Y * 0.6, lot + Y * 0.68, 0.034);
            for i in 0..6 {
                let y = GRIFF - 0.36 + 0.12 * i as f32;
                w.rund(0.958, Tuch, [OXID, STROH][i % 2] * 0.9, lot + Y * y, lot + Y * (y + 0.121), 0.029);
            }
        });
    });
}
/// Hollow, with a rim, two bands and a crown, `p` in the middle of the rim.
fn glocke(w: &mut Werk, p: V, r: f32) {
    let q = |x: &[(f32, f32)]| x.iter().map(|&(a, y)| (a * r, y * r)).collect::<Vec<_>>();
    let aussen = [(0.96, 0.), (1., 0.05), (0.97, 0.14), (0.82, 0.36), (0.71, 0.66), (0.63, 1.06), (0.59, 1.42), (0.53, 1.62), (0.38, 1.75), (0.14, 1.8), (0.1, 1.8)];
    let hohl = [(0., 1.62), (0.4, 1.56), (0.5, 1.36), (0.56, 0.98), (0.66, 0.5), (0.84, 0.08), (0.96, 0.)];
    w.kranz(0.94, Eisen, BRONZE, p, &q(&aussen), 28);
    w.kranz(0.94, Eisen, BRONZE * 0.4, p, &q(&hohl), 20);
    for (a, y, hoch) in [(0.875, 0.3, 0.05), (0.6, 1.36, 0.035), (0.61, 1.22, 0.035)] {
        w.kranz(0.941, Eisen, BRONZE * 1.25, p, &q(&[(a - 0.04, y - hoch), (a + 0.02, y), (a - 0.05, y + hoch)]), 28);
    }
    // The crown that is strapped to the yoke.
    for x in [-0.14, 0.14] {
        w.block(0.939, Eisen, BRONZE * 0.8, p + V(x * r * 1.4, r * 1.94, 0.), V(0.06, r * 0.36, 0.12));
        w.block(0.945, Eisen, METALL, p + V(x * r * 1.4, r * 2.1 + 0.15, 0.), V(0.05, 0.27, 0.25));
    }
}
/// The rope lies in its rim. Four spokes, and the axle runs through.
fn rad(w: &mut Werk) {
    let n = 16;
    let p = |i: i32, r: f32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        V(DANEBEN, r * s, r * c)
    };
    for i in 0..n {
        w.balken(0.934, Balken, HOLZ * 0.9, p(i, LAEUTRAD - 0.045), p(i + 1, LAEUTRAD - 0.045), 0.06, 0.075);
        w.rund(0.956, Tuch, SEILTON, p(i, LAEUTRAD), p(i + 1, LAEUTRAD), DICK);
    }
    for i in 0..2 {
        w.brett(0.933, EICHE, p(4 * i + 2, LAEUTRAD - 0.06), p(4 * i + 10, LAEUTRAD - 0.06), 0.06);
    }
}
