//! The tower mill: stone foot, gallery, honey plaster, a helmet of tiles that turns, and sails with cloth on a lattice.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use turm::{DACHROT, SAND, WERKSTEIN, rundum};

/// Level of the gallery and of the eaves. The tower is as high as the sails need to pass over people's heads:
/// hub and reach are the ones the rules count with (`bauen::NABE`, `bauen::RUTE`).
const GALERIE: f32 = 4.72;
const KAPPE: f32 = 7.52;
const NABE: f32 = 8.28;
const RUTE: f32 = 5.86;
const WEIT: f32 = 3.95;
/// Before the middle of the tower the sails turn, clear of the sign and the gallery wherever the cap looks.
pub const VOR: f32 = 4.5;
/// What lies above this height turns with the cap (`kappe` in haus.gdshader), so no wall may reach further up.
pub const KAPPE_AB: f32 = 7.13;

/// The wall leans in all the way up.
fn wand(y: f32) -> f32 {
    3.12 - 0.105 * y.max(0.) + 0.32 * (1. - y / 1.1).clamp(0., 1.).powi(2)
}

pub fn muehle(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    let n = if w.nah { 32 } else { 12 };
    let profil = |h: &[f32]| h.iter().map(|&y| (wand(y), y)).collect::<Vec<_>>();
    turm::schaft(w, (0.105, 0.2), Bruchstein, SAND, &profil(if w.nah { &[-0.8, 0.12, 0.55, 1.1, 2.6, 4.5] } else { &[-0.8, 1.1, 4.5] }), n);
    turm::buckel_offen(w, 0.21, o, wand, 0.4, 3.7, 38, 0.45);
    turm::schaft(w, (0.42, 0.42), Putz, w.farben.putz, &profil(&[4.45, 5.9, KAPPE_AB - 0.01]), n);
    // Where the plaster has come off, the wall shows.
    turm::buckel_offen(w, 0.43, o, wand, 5.1, 6.9, 11, 0.3);
    // The door stands in a straight doorcase, further out than the foot of the wall.
    w.block(0.2, Bruchstein, SAND, V(0., 1.06, 2.96), V(2.12, 3.72, 1.));
    w.balken(0.22, Erde, WERKSTEIN, V(0., 3.07, 2.6), V(0., 2.93, 3.6), 0.13, 2.3);
    burg::bogen(w, Z * 3.46 + Y * 0.06, 0.74, 1.8, true);
    for i in 0..2 {
        w.block(0.177, Erde, WERKSTEIN * 0.9, V(0., 0.05 * i as f32 - 0.36, 3.84 - 0.3 * i as f32), V(2.3 - 0.2 * i as f32, 0.88 + 0.06 * i as f32, 0.6));
    }
    galerie(w);
    for (a, y) in [(FRAC_PI_2, 1.5), (PI, 1.5), (-FRAC_PI_2, 1.5)] {
        rundum(w, o, a, wand(y) - 0.03, |w| burg::bogen(w, Y * y, 0.26, 0.6, false));
    }
    for a in [0.95, 2.2, -2.2, -0.95] {
        rundum(w, o, a, wand(5.6) + 0.03, |w| turm::fenster(w, Y * 5.5, 0.62, 1.05, w.farben.laden));
    }
    rundum(w, o, PI, wand(5.) - 0.02, |w| burg::bogen(w, Y * GALERIE, 0.36, 1.35, true));
    kappe(w);
    let p = V(0., NABE, VOR);
    // First the sails, then what hangs down from the cap: bild/src/haeuser/muehle.rs turns both.
    w.dreh(bau, p, Z, fluegel);
    w.dreh(bau, o, Y, stert);
    rutsche(w);
    bau.platz("korn", V(-1.565, 0., 2.981), 0.);
    bau.platz("mehl", V(1.565, 0., 2.981), 0.);
    bau.platz("rutsche", V(3.15, 0.76, 1.53), 0.);
    bau.platz("sack", V(3.29, 0.02, 1.66), 0.);
    dorf::lampe(w, bau, V(1.036, 2.277, 3.88));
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
        w.brett(0.35, EICHE, d * (wand(3.6) - 0.06) + Y * 3.6, d * (WEIT - 0.25) + Y * (y - 0.3), 0.15);
    }
    let n = if w.nah { 48 } else { 12 };
    if w.nah {
        for j in 0..n {
            let (a, b) = (kreis(TAU * j as f32 / n as f32), kreis(TAU * (j as f32 + 0.96) / n as f32));
            let c = HOLZ * w.los.zw(0.78, 1.1);
            let (u, o) = (Y * (y - 0.16), Y * (y + w.los.zw(-0.012, 0.004)));
            let l = WEIT + w.los.zw(-0.05, 0.);
            // Under the eaves they stay dry, further out snow lies on them.
            for (r, l) in [(2.4, 3.05), (3.05, l)] {
                w.flaeche(0.362, Brett, c, &[a * l + o, b * l + o, b * r + o, a * r + o]);
            }
            w.flaeche(0.362, Brett, c * 0.7, &[a * l + u, b * l + u, b * l + o, a * l + o]);
            w.flaeche(0.362, Brett, c * 0.6, &[a * 2.4 + u, b * 2.4 + u, b * l + u, a * l + u]);
        }
        // Between two planks one looks into the dark, not at the lawn.
        w.kranz(0.361, Brett, HOLZ * 0.35, o, &[(WEIT - 0.07, y - 0.15), (WEIT - 0.07, y - 0.05), (2.4, y - 0.05)], n);
    } else {
        w.kranz(0.362, Brett, HOLZ, o, &[(2.4, y - 0.16), (WEIT, y - 0.16), (WEIT, y - 0.01), (2.4, y - 0.01)], n);
    }
    let r = WEIT - 0.12;
    let k = if w.nah { 16 } else { 8 };
    for j in 0..k {
        let (a, b) = (kreis(TAU * j as f32 / k as f32), kreis(TAU * (j + 1) as f32 / k as f32));
        w.pfahl(0.93, a * r + Y * (y - 0.1), 1.05, 0.1);
        w.brett(0.934, w.farben.laden * 1.1, a * r + Y * (y + 0.95), b * r + Y * (y + 0.95), 0.1);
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
    w.kranz(0.44, Balken, HOLZ * 0.8, m, &[(k - 0.1, -0.38), (k + 0.12, -0.34), (k + 0.12, -0.1), (k + 0.24, -0.06), (k + 0.24, 0.), (0., 0.)], n);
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
    let (s, c) = w.deckung(Ziegel, DACHROT);
    turm::haut(w, (0.725, 0.885), s, c, m, &helm, 0., TAU, 0.42);
    let spitze = m + Y * h;
    turm::knauf(w, spitze, 0.95);
    // A weather cock of sheet copper looks into the wind.
    let p = spitze + Y * 1.15;
    w.brett(0.953, METALL, spitze + Y * 0.5, p + Y * 0.12, 0.05);
    wetterhahn::wetterhahn(w, p + Y * 0.12, 1.15);
    // The shaft leaves the cap under a little gable.
    let (b, t, z) = (1.36, 0.98, 2.36);
    w.block(0.548, Balken, HOLZ * 0.7, V(0., KAPPE + 0.28, z), V(b, 0.52, t));
    w.block(0.549, Brett, HOLZ * 0.95, V(0., KAPPE + 0.83, z), V(b - 0.04, 1.2, t - 0.06));
    w.flaeche(
        0.5495,
        Brett,
        HOLZ * 0.95,
        &[V(-b * 0.5, KAPPE + 1.42, z + t * 0.5 - 0.03), V(b * 0.5, KAPPE + 1.42, z + t * 0.5 - 0.03), V(0., KAPPE + 1.42 + b * 0.5, z + t * 0.5 - 0.03)],
    );
    if w.nah {
        w.lokal(V(0., 0., z + t * 0.5 - 0.03), X, |w| {
            for j in -3..=3 {
                w.block(0.606, Balken, HOLZ * 0.6, V(j as f32 * 0.21, KAPPE + 0.83, 0.015), V(0.05, 1.16, 0.035));
            }
            w.rund(0.61, Balken, EICHE, V(0., NABE, -0.02), V(0., NABE, 0.09), 0.36);
        });
    }
    w.lokal(Z * z, X, |w| {
        let (s, c) = w.deckung(Ziegel, ROT);
        dach::dach(w, b, t, KAPPE + 1.4, 1., s, c);
    });
}

/// Tail pole and its struts, down from the cap to the winch on the gallery.
fn stert(w: &mut Werk) {
    let unten = V(0., GALERIE + 0.75, -3.62);
    w.brett(0.56, EICHE, V(0., KAPPE + 0.48, -2.2), unten + (unten - V(0., KAPPE + 0.48, -2.2)).eins() * 0.25, 0.2);
    for r in [-1., 1.] {
        w.brett(0.562, EICHE, V(r * 1.9, KAPPE + 0.21, -1.7), unten + V(r * 0.08, 0.05, 0.02), 0.13);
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
    // The shaft turns with them.
    rad.rund(0.691, Balken, EICHE, -Z * 2.713, Z * 0.138, 0.23);
    rad.rund(0.936, Balken, HOLZ, -Z * 0.156, Z * 0.24, 0.36);
    rad.rund(0.937, Eisen, METALL * 2., Z * 0.23, Z * 0.3, 0.2);
    // The outermost corner of the lattice, not the tip of the stock, is what has to clear the ground.
    let lang = RUTE - 0.22;
    for i in 0..4 {
        let a = kreis(PI * 0.25 + i as f32 * FRAC_PI_2);
        let u = V(a.0, a.2, 0.);
        // The lattice trails behind its stock and stands at an angle to the wind, so that he pushes it round the way it turns.
        let v = (u.kreuz(Z) - Z * 0.17).eins();
        let vorn = v.kreuz(u).eins();
        rad.balken(0.942, Balken, HOLZ * 0.72, u * 0.2, u * 3.1, 0.2, 0.2);
        rad.balken(0.942, Balken, HOLZ * 0.72, u * 3., u * (lang + 0.12), 0.15, 0.15);
        for (q, d) in [(-0.3, 0.05), (0.62, 0.05), (1.3, 0.07)] {
            rad.brett(0.956, HOLZ, u * 1.42 + v * q, u * lang + v * q, d);
        }
        for j in 0..=12 {
            let q = u * (1.47 + j as f32 * (lang - 1.52) / 12.);
            rad.brett(0.955, HOLZ * 0.92, q - v * 0.36, q + v * 1.36, 0.06);
        }
        // Reefed differently: every sail has its own mind. It ends on a bar of the lattice.
        let ab = [2, 4, 2, 3][i];
        let sprosse = |k: f32| 1.47 + k * (lang - 1.52) / 12.;
        let von = sprosse(ab as f32);
        let (laengs, quer) = (2 * (12 - ab), 3);
        let breit = |s: f32| 1.2 + 0.05 * (s * 25.).cos();
        // The wind presses it against the bars, between them it hangs through.
        let tuch = |x: i32, y: i32| {
            let (s, t) = (x as f32 / laengs as f32, y as f32 / quer as f32);
            let tief = if x % 2 == 0 { 0.045 } else { 0.031 };
            u * (sprosse(ab as f32 + x as f32 * 0.5) - 0.02 * s) + v * (0.12 + breit(s) * t) + vorn * tief
        };
        rad.segel(v, |rad| {
            for x in 0..laengs {
                for y in 0..quer {
                    let c = if y == quer - 1 { V(1.9, 1.1, 0.5) } else { LEINEN };
                    let c = if i == 1 && (8..10).contains(&x) && y == 1 { BLAU * 1.5 } else { c };
                    let p = [tuch(x, y), tuch(x + 1, y), tuch(x + 1, y + 1), tuch(x, y + 1)];
                    for t in [[p[0], p[2], p[1]], [p[0], p[3], p[2]]] {
                        rad.flaeche(0.977, Tuch, c, &t);
                        rad.flaeche(0.977, Tuch, c * 0.82, &[t[2], t[1], t[0]]);
                    }
                }
            }
            // The part taken in lies rolled up.
            rad.rund(0.98, Tuch, LEINEN * 0.86, u * (von - 0.06) + v * 0.08 + vorn * 0.1, u * (von - 0.06) + v * 1.34 + vorn * 0.1, 0.12);
        });
    }
}

/// Flour comes down a wooden slide into a bin.
fn rutsche(w: &mut Werk) {
    rundum(w, X * 0., 1.12, 0., |w| {
        // It begins on the sill of the hatch, clear of the wall that leans out below.
        let (oben, unten) = (V(0., 2.24, 2.91), V(0., 0.8, 3.5));
        let d = (unten - oben).eins();
        let auf = d.kreuz(X).eins() * -1.;
        // Out of a hatch in the wall, under a little roof of its own.
        let aus = wand(2.4);
        w.block(0.33, Balken, EICHE * 0.16, V(0., 2.4, aus - 0.03), V(0.6, 0.56, 0.1));
        for r in [-1., 1.] {
            w.block(0.331, Balken, EICHE, V(r * 0.33, 2.4, aus), V(0.1, 0.66, 0.16));
        }
        w.block(0.332, Balken, EICHE, V(0., 2.73, aus), V(0.84, 0.11, 0.18));
        w.balken(0.941, Brett, HOLZ * 0.8, V(0., 2.92, aus - 0.02), V(0., 2.72, aus + 0.36), 0.04, 0.96);
        w.balken(0.94, Brett, HOLZ, oben, unten, 0.05, 0.44);
        for r in [-1., 1.] {
            let s = X * (r * 0.22) + auf * if auf.1 > 0. { 0.09 } else { -0.09 };
            w.balken(0.942, Brett, HOLZ * 0.85, oben + s, unten + s, 0.2, 0.05);
            w.pfahl(0.93, V(r * 0.2, 0., 3.28), 1.08, 0.08);
        }
        // What went beside the sack.
        let m = V(0., 0., 3.69);
        if w.nah {
            // Dust, thick under the slide and thinner all round.
            platz::wehe(w, m + V(0., 0.014, -0.02), 0.62, 0.5, 0.022, KALK * 0.95, &platz::Boden::von(Art::Wachturm));
        }
    });
}
