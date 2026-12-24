//! The tower mill: stone foot, gallery, honey plaster, a helmet of tiles that turns, and sails with cloth on a lattice.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, SAND, WERKSTEIN, rundum};

/// Level of the gallery and of the eaves.
const GALERIE: f32 = 4.32;
const KAPPE: f32 = 6.62;
const WEIT: f32 = 3.95;

/// The wall leans in all the way up.
fn wand(y: f32) -> f32 {
    3.12 - 0.105 * y.max(0.) + 0.32 * (1. - y / 1.1).clamp(0., 1.).powi(2)
}

pub fn muehle(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    let n = if w.nah { 32 } else { 12 };
    let profil = |h: &[f32]| h.iter().map(|&y| (wand(y), y)).collect::<Vec<_>>();
    turm::mantel(w, (0.09, 0.2), Bruchstein, SAND, o, &profil(if w.nah { &[-0.8, 0.12, 0.55, 1.1, 2.6, 4.1] } else { &[-0.8, 1.1, 4.1] }), n);
    turm::buckel(w, 0.21, o, wand, 0.4, 3.3, 34, 0.45);
    turm::mantel(w, (0.42, 0.42), Putz, HONIG, o, &profil(&[4.05, 5.3, KAPPE]), n);
    // Where the plaster has come off, the wall shows.
    turm::buckel(w, 0.43, o, wand, 4.7, 6.2, 9, 0.3);
    // The door stands in a straight doorcase.
    w.block(0.2, Bruchstein, SAND, V(0., 1.06, 2.8), V(2.12, 3.72, 0.7));
    w.balken(0.22, Erde, WERKSTEIN, V(0., 3.04, 2.6), V(0., 2.93, 3.3), 0.13, 2.3);
    burg::bogen(w, Z * 3.15 + Y * 0.06, 0.74, 1.8, true);
    for i in 0..2 {
        w.block(0.177, Erde, WERKSTEIN * 0.9, V(0., 0.05 * i as f32 - 0.36, 3.62 - 0.3 * i as f32), V(2.3 - 0.2 * i as f32, 0.88 + 0.06 * i as f32, 0.6));
    }
    galerie(w);
    for (a, y) in [(FRAC_PI_2, 1.5), (PI, 1.5), (-FRAC_PI_2, 1.5)] {
        rundum(w, o, a, wand(y) - 0.03, |w| burg::bogen(w, Y * y, 0.26, 0.6, false));
    }
    for a in [0.95, 2.2, -2.2, -0.95] {
        rundum(w, o, a, wand(4.9) + 0.03, |w| turm::fenster(w, Y * 4.85, 0.62, 1.05, BLAUHOLZ));
    }
    rundum(w, o, PI, wand(4.6) - 0.02, |w| burg::bogen(w, Y * GALERIE, 0.36, 1.35, true));
    kappe(w);
    let p = V(0., 7.381, 4.387);
    w.rund(0.691, Balken, EICHE, p - Z * 2.6, p + Z * 0.138, 0.23);
    w.dreh(bau, p, Z, fluegel);
    rutsche(w);
    bau.platz("korn", V(-1.565, 0., 2.981), 0.);
    bau.platz("mehl", V(1.565, 0., 2.981), 0.);
    dorf::lampe(w, bau, V(1.036, 2.277, 3.58));
}

/// The round walk the miller sets his sails from.
fn galerie(w: &mut Werk) {
    let o = X * 0.;
    let y = GALERIE;
    for i in 0..16 {
        if !w.nah && i % 2 == 1 {
            continue;
        }
        let d = kreis(TAU * i as f32 / 16.);
        w.brett(0.355, EICHE, d * 2.4 + Y * (y - 0.24), d * (WEIT - 0.03) + Y * (y - 0.24), 0.16);
        w.brett(0.35, EICHE, d * (wand(3.2) - 0.06) + Y * 3.2, d * (WEIT - 0.25) + Y * (y - 0.3), 0.15);
    }
    let n = if w.nah { 48 } else { 12 };
    if w.nah {
        for j in 0..n {
            let (a, b) = (kreis(TAU * j as f32 / n as f32), kreis(TAU * (j as f32 + 0.96) / n as f32));
            let c = HOLZ * w.los.zw(0.78, 1.1);
            let (u, o) = (Y * (y - 0.16), Y * (y + w.los.zw(-0.012, 0.004)));
            let l = WEIT + w.los.zw(-0.05, 0.);
            w.flaeche(0.362, Brett, c, &[a * l + o, b * l + o, b * 2.4 + o, a * 2.4 + o]);
            w.flaeche(0.362, Brett, c * 0.7, &[a * l + u, b * l + u, b * l + o, a * l + o]);
            w.flaeche(0.362, Brett, c * 0.6, &[a * 2.4 + u, b * 2.4 + u, b * l + u, a * l + u]);
        }
    } else {
        w.kranz(0.362, Brett, HOLZ, o, &[(2.4, y - 0.16), (WEIT, y - 0.16), (WEIT, y - 0.01), (2.4, y - 0.01)], n);
    }
    let r = WEIT - 0.12;
    let k = if w.nah { 16 } else { 8 };
    for j in 0..k {
        let (a, b) = (kreis(TAU * j as f32 / k as f32), kreis(TAU * (j + 1) as f32 / k as f32));
        w.pfahl(0.93, a * r + Y * (y - 0.1), 1.05, 0.1);
        w.brett(0.934, BLAUHOLZ * 1.1, a * r + Y * (y + 0.95), b * r + Y * (y + 0.95), 0.1);
        if w.nah {
            w.brett(0.932, EICHE, a * r + Y * (y + 0.2), b * r + Y * (y + 0.2), 0.07);
            for i in 1..5 {
                let p = a + (b - a) * (i as f32 / 5.);
                let c = HOLZ * w.los.zw(0.85, 1.1);
                rundum(w, o, TAU * (j as f32 + i as f32 / 5.) / k as f32, p.lang() * r, |w| w.block(0.936, Brett, c, Y * (y + 0.56), V(0.1, 0.72, 0.035)));
            }
        }
    }
}

/// The helmet, its gable for the shaft, and the tail pole that turns it into the wind.
fn kappe(w: &mut Werk) {
    let m = Y * KAPPE;
    let (r, h) = (2.92, 4.25);
    let k = wand(KAPPE);
    let n = if w.nah { 32 } else { 12 };
    w.kranz(0.44, Balken, HOLZ * 0.8, m, &[(k - 0.1, -0.34), (k + 0.12, -0.3), (k + 0.12, -0.1), (k + 0.24, -0.06), (k + 0.24, 0.), (0., 0.)], n);
    turm::traufkranz(w, m + Y * 0.02, r);
    let helm = |t: f32| (r * ((1. - t * t) * (1. - 0.52 * t) * 0.93 + 0.07 * (1. - t).powi(8)), h * t);
    if w.nah {
        for i in 0..8 {
            let d = kreis(TAU * (i as f32 + 0.5) / 8.);
            let p = |k: i32| {
                let (a, y) = helm(k as f32 / 5.);
                m + d * (a - 0.22).max(0.03) + Y * (y * 0.985)
            };
            for k in 0..5 {
                w.brett(0.525, HOLZ * 0.75, p(k), p(k + 1), 0.1);
            }
        }
    }
    turm::haut(w, (0.725, 0.885), Ziegel, DACHROT, m, &helm, 0., TAU, 0.42);
    let spitze = m + Y * h;
    turm::knauf(w, spitze, 0.95);
    // A weather cock of sheet copper looks into the wind.
    let p = spitze + Y * 1.15;
    w.brett(0.953, METALL, spitze + Y * 0.5, p + Y * 0.12, 0.05);
    for s in [-1., 1.] {
        w.lokal(p + X * (s * 0.012), Z * s, |w| {
            let f = |x: f32, y: f32| V(x * s, y, 0.);
            let form = [f(-0.5, 0.36), f(-0.24, 0.16), f(0.02, 0.05), f(0.26, 0.2), f(0.31, 0.42), f(0.2, 0.52), f(0.1, 0.32), f(-0.16, 0.3), f(-0.36, 0.56)];
            let mitte = f(0.02, 0.2);
            for i in 0..form.len() {
                let (a, b) = (form[i], form[(i + 1) % form.len()]);
                w.flaeche(0.96, Eisen, GOLD, &if s > 0. { [mitte, a, b] } else { [mitte, b, a] });
            }
        });
    }
    // The shaft leaves the cap under a little gable.
    let (b, t, z) = (1.36, 0.98, 2.36);
    w.block(0.548, Balken, HOLZ * 0.7, V(0., 6.9, z), V(b, 0.52, t));
    w.block(0.549, Brett, HOLZ * 0.95, V(0., 7.45, z), V(b - 0.04, 1.2, t - 0.06));
    w.flaeche(0.5495, Brett, HOLZ * 0.95, &[V(-b * 0.5, 8.04, z + t * 0.5 - 0.03), V(b * 0.5, 8.04, z + t * 0.5 - 0.03), V(0., 8.04 + b * 0.5, z + t * 0.5 - 0.03)]);
    if w.nah {
        w.lokal(V(0., 0., z + t * 0.5 - 0.03), X, |w| {
            for j in -3..=3 {
                w.block(0.606, Balken, HOLZ * 0.6, V(j as f32 * 0.21, 7.45, 0.015), V(0.05, 1.16, 0.035));
            }
            w.rund(0.61, Balken, EICHE, V(0., 7.381, -0.02), V(0., 7.381, 0.09), 0.36);
        });
    }
    w.lokal(Z * z, X, |w| dach::dach(w, b, t, 8.02, 1., Ziegel, ROT));
    // Tail pole and its struts, down to the winch on the gallery.
    let unten = V(0., GALERIE + 0.75, -3.62);
    w.brett(0.56, EICHE, V(0., 7.1, -2.2), unten + (unten - V(0., 7.1, -2.2)).eins() * 0.25, 0.2);
    for r in [-1., 1.] {
        w.brett(0.562, EICHE, V(r * 1.9, 6.83, -1.7), unten + V(r * 0.08, 0.05, 0.02), 0.13);
        w.pfahl(0.55, V(r * 0.3, GALERIE - 0.02, -3.5), 0.72, 0.12);
    }
    w.rund(0.555, Balken, HOLZ, V(-0.42, GALERIE + 0.56, -3.5), V(0.42, GALERIE + 0.56, -3.5), 0.13);
    if w.nah {
        for j in 0..2 {
            let d = kreis(j as f32 * FRAC_PI_2 + 0.5) * 0.34;
            let q = V(0.5, GALERIE + 0.56, -3.5);
            w.brett(0.94, EICHE, q + V(0., d.0, d.2), q - V(0., d.0, d.2), 0.05);
        }
        w.rund(0.942, Balken, HOLZ, V(0.4, GALERIE + 0.56, -3.5), V(0.55, GALERIE + 0.56, -3.5), 0.07);
    }
}

/// Four stocks with a lattice, and cloth drawn over the outer part of it. The hub is the origin.
fn fluegel(rad: &mut Werk) {
    rad.rund(0.936, Balken, HOLZ, -Z * 0.156, Z * 0.24, 0.36);
    rad.rund(0.937, Eisen, METALL * 2., Z * 0.23, Z * 0.3, 0.2);
    for i in 0..4 {
        let a = kreis(PI * 0.25 + i as f32 * FRAC_PI_2);
        let u = V(a.0, a.2, 0.);
        // The lattice stands at an angle to the wind.
        let v = (Z.kreuz(u) - Z * 0.17).eins();
        let vorn = u.kreuz(v).eins();
        rad.balken(0.942, Balken, HOLZ * 0.72, u * 0.2, u * 3.4, 0.2, 0.2);
        rad.balken(0.942, Balken, HOLZ * 0.72, u * 3.3, u * 6.42, 0.15, 0.15);
        for (q, d) in [(-0.3, 0.05), (0.62, 0.05), (1.3, 0.07)] {
            rad.brett(0.956, HOLZ, u * 1.5 + v * q, u * 6.3 + v * q, d);
        }
        for j in 0..=12 {
            let q = u * (1.55 + j as f32 * 0.392);
            rad.brett(0.955, HOLZ * 0.92, q - v * 0.36, q + v * 1.36, 0.06);
        }
        // Reefed differently: every sail has its own mind.
        let von = [2.55, 3.35, 2.55, 2.95][i];
        let (laengs, quer) = (9, 3);
        let tuch = |x: i32, y: i32| {
            let (s, t) = (x as f32 / laengs as f32, y as f32 / quer as f32);
            let bauch = 0.03 + 0.05 * (PI * t).sin() + 0.035 * (s * 38.).sin().abs() * (PI * t).sin();
            u * (von + (6.24 - von) * s) + v * (0.12 + (1.2 + 0.05 * (s * 25.).cos()) * t) + vorn * bauch
        };
        for x in 0..laengs {
            for y in 0..quer {
                let c = if y == quer - 1 { V(1.9, 1.1, 0.5) } else { LEINEN };
                let c = if i == 1 && x == 5 && y == 1 { BLAU * 1.5 } else { c };
                let p = [tuch(x, y), tuch(x + 1, y), tuch(x + 1, y + 1), tuch(x, y + 1)];
                for t in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                    rad.flaeche(0.977, Tuch, c, &t);
                    rad.flaeche(0.977, Tuch, c * 0.82, &[t[2], t[1], t[0]]);
                }
            }
        }
        // The part taken in lies rolled up.
        rad.rund(0.98, Tuch, LEINEN * 0.86, u * (von - 0.06) + v * 0.08 + vorn * 0.1, u * (von - 0.06) + v * 1.34 + vorn * 0.1, 0.12);
    }
}

/// Flour comes down a wooden slide into a bin.
fn rutsche(w: &mut Werk) {
    rundum(w, X * 0., 1.12, 0., |w| {
        let (oben, unten) = (V(0., 2.35, 2.72), V(0., 0.98, 3.62));
        let d = (unten - oben).eins();
        let auf = d.kreuz(X).eins() * -1.;
        w.block(0.33, Erde, WERKSTEIN, V(0., 2.4, wand(2.4) - 0.02), V(0.74, 0.72, 0.16));
        w.balken(0.94, Brett, HOLZ, oben, unten, 0.05, 0.44);
        for r in [-1., 1.] {
            let s = X * (r * 0.22) + auf * if auf.1 > 0. { 0.09 } else { -0.09 };
            w.balken(0.942, Brett, HOLZ * 0.85, oben + s, unten + s, 0.2, 0.05);
            w.pfahl(0.93, V(r * 0.2, 0., 3.42), 1.2, 0.09);
        }
        // Bin with boards and an iron band.
        let m = V(0., 0., 3.72);
        w.block(0.92, Brett, HOLZ * 0.9, m + Y * 0.3, V(0.86, 0.62, 0.62));
        w.block(0.925, Brett, KALK * 1.05, m + Y * 0.6, V(0.72, 0.06, 0.48));
        if w.nah {
            for r in [-1., 1.] {
                w.block(0.926, Brett, HOLZ, m + V(0., 0.6, r * 0.3), V(0.92, 0.12, 0.06));
                w.block(0.926, Brett, HOLZ, m + V(r * 0.42, 0.6, 0.), V(0.06, 0.12, 0.56));
                w.block(0.927, Balken, EICHE, m + V(r * 0.34, 0.3, 0.32), V(0.09, 0.62, 0.05));
            }
        }
    });
}
