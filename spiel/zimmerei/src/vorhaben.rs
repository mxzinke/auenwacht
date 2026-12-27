//! What a village builds once it has thalers to spare: a bell in a tower of its own, a well under a big roof, a market cross.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, SAND, WERKSTEIN, rundum};

/// Blue slates, so that it is not one more red roof.
const SCHIEFER: V = V(0.13, 0.24, 0.42);

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Glockenturm => glockenturm(w, bau),
        Brunnenhaus => brunnenhaus(w, bau),
        _ => marktkreuz(w, bau),
    }
}
/// Posts in a ring with a beam from head to head and an arch of braces in every bay.
fn pfosten(w: &mut Werk, zahl: usize, r: f32, von: f32, oben: f32, dick: f32) {
    let schritt = TAU / zahl as f32;
    for i in 0..zahl {
        let a = schritt * (i as f32 + 0.5);
        rundum(w, X * 0., a, r, |w| {
            w.block(0.41, Balken, EICHE, Y * ((von + oben) * 0.5), V(dick, oben - von, dick));
            if w.nah {
                w.block(0.4, Erde, WERKSTEIN, Y * (von + 0.09), V(dick * 1.6, 0.18, dick * 1.6));
                w.block(0.412, Balken, BLAUHOLZ, Y * (von + (oben - von) * 0.6), V(dick * 1.25, 0.1, dick * 1.25));
            }
        });
        let (d, e) = (kreis(a) * r, kreis(a + schritt) * r);
        w.brett(0.43, BLAUHOLZ, d + Y * (oben - 0.06), e + Y * (oben - 0.06), dick * 1.05);
        if w.nah {
            let hoch = ((oben - von) * 0.4).min(0.85);
            for (von, bis) in [(d, e), (e, d)] {
                let p = |t: f32| von + (bis - von) * (0.5 * t) + Y * (oben - hoch - 0.08 + hoch * 0.9 * (t * PI * 0.5).sin());
                for k in 0..3 {
                    w.brett(0.435, EICHE, p(k as f32 / 3.), p((k + 1) as f32 / 3.), dick * 0.55);
                }
            }
        }
    }
}
fn glockenturm(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    let n = if w.nah { 24 } else { 10 };
    w.kranz(0.05, Erde, WERKSTEIN * 0.78, o, &[(2.24, -0.6), (2.24, 0.1), (2.19, 0.14), (1.3, 0.14)], n);
    let h = 6.3;
    let r = |y: f32| 1.62 * (1. - 0.014 * y.max(0.)) + 0.24 * (1. - y / 0.9).clamp(0., 1.).powi(2);
    let hoehen: &[f32] = if w.nah { &[-0.8, 0.12, 0.45, 0.9, 2.6, 4.4, 6.3] } else { &[-0.8, 0.12, 0.9, 6.3] };
    let innen = if w.nah { 0. } else { 0.012 };
    let profil: Vec<_> = hoehen.iter().map(|&y| (r(y) - innen, y)).collect();
    turm::schaft(w, (0.07, 0.32), Bruchstein, SAND, &profil, n);
    turm::buckel(w, 0.33, o, r, 0.9, h - 0.5, 15);
    // A small door for a small sexton.
    rundum(w, o, 0., r(1.) - 0.06, |w| {
        w.block(0.36, Balken, EICHE * 0.8, Y * 1.02 + Z * 0.05, V(0.92, 1.8, 0.14));
        if w.nah {
            for s in [-1., 1.] {
                for k in 0..4 {
                    let c = turm::steinton(w);
                    turm::quader(w, 0.35, c, V(s * 0.6, 0.35 + k as f32 * 0.46, 0.06), 0.28, 0.42, 0.2);
                }
            }
            let c = turm::steinton(w);
            turm::quader(w, 0.355, c, V(0., 2.08, 0.07), 1.5, 0.3, 0.24);
            for y in [0.55, 1.5] {
                w.block(0.38, Eisen, METALL, V(0., y, 0.13), V(0.84, 0.06, 0.03));
            }
        }
    });
    for (a, y) in [(0f32, 4.2), (2.1, 2.9), (4.2, 3.6)] {
        rundum(w, o, a, r(y) - 0.03, |w| turm::fenster(w, Y * y, 0.42, 0.78, WERKSTEIN));
    }
    let k = r(h) + 0.32;
    turm::konsolen(w, 0.37, Y * h, r(h), k, 14);
    w.kranz(0.39, Erde, WERKSTEIN * 0.9, Y * h, &[(k - 0.02, -0.02), (k + 0.03, 0.02), (k + 0.03, 0.12), (0., 0.12)], n);
    // The bell hangs in the open, so that one sees who makes the noise.
    let (boden, oben) = (h + 0.12, h + 2.5);
    pfosten(w, 6, k - 0.2, boden, oben, 0.2);
    w.block(0.44, Balken, EICHE, Y * (oben - 0.02), V(2. * k - 0.4, 0.22, 0.24));
    turm::bronze(w, 0.94, Y * (boden + 0.62), 0.66);
    turm::kegel(w, Y * (oben + 0.08), k + 0.42, 3.1, Ziegel, DACHROT);
    let p = Y * (oben + 3.1 + 0.92);
    w.brett(0.953, METALL, p - Y * 0.2, p + Y * 0.12, 0.035);
    wetterhahn::wetterhahn(w, p + Y * 0.12, 0.9);
    dorf::lampe(w, bau, V(0.95, 2.2, r(2.2) + 0.12));
}
fn brunnenhaus(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    let n = if w.nah { 8 * 4 } else { 8 };
    w.kranz(0.06, Erde, WERKSTEIN * 0.72, o, &[(2.52, -0.6), (2.52, 0.13), (2.48, 0.16), (2.2, 0.16), (2.2, 0.29), (2.16, 0.32), (0.9, 0.32)], n);
    let m = brunnen::HAUS;
    bau.platz("brunnen", o, 0.);
    w.lokal(Y * m.fuss, X, |w| brunnen::becken(w, m));
    let (r, boden, oben) = (1.98, 0.32, 3.1);
    pfosten(w, 8, r, boden, oben, 0.19);
    if w.nah {
        // Benches in the bays behind and beside, open towards the street. Whoever fetches water stays for the news.
        for i in 1..7 {
            let a = TAU * i as f32 / 8.;
            rundum(w, o, a, r * (PI / 8.).cos(), |w| {
                w.block(0.6, Brett, HOLZ, V(0., boden + 0.44, -0.05), V(1.24, 0.07, 0.34));
                for s in [-1., 1.] {
                    w.block(0.59, Balken, EICHE, V(s * 0.45, boden + 0.2, -0.05), V(0.1, 0.42, 0.26));
                }
                w.block(0.61, Brett, BLAUHOLZ, V(0., boden + 0.92, 0.1), V(1.3, 0.12, 0.06));
            });
        }
        // The column that gives the water, and what it runs from.
        w.kranz(0.5, Erde, WERKSTEIN, Y * 0.4, &[(0.2, 0.), (0.17, 1.35), (0.27, 1.42), (0.27, 1.54), (0., 1.62)], 8);
        for i in 0..4 {
            // What runs out of them is water that moves, see bild::brunnen.
            let d = kreis(TAU * i as f32 / 4.);
            let [a, b, c] = brunnen::ROHR.map(|[r, y]| d * r + Y * y);
            w.rund(0.93, Eisen, KUPFER * 0.5, a, b, 0.034);
            w.rund(0.931, Eisen, KUPFER * 0.5, b, c, 0.031);
            w.rund(0.932, Eisen, KUPFER * 0.7, c - (c - b).eins() * 0.03, c, 0.04);
            w.rund(0.933, Erde, WERKSTEIN * 1.1, a - d * 0.01, a + d * 0.025, 0.085);
        }
        turm::knauf(w, Y * 2.2, 0.55);
        brunnen::voller_eimer(w, 0.97, kreis(0.3) * 1.75 + Y * 0.33, 1.1);
        brunnen::eimer(w, 0.972, kreis(-0.45) * 1.8 + Y * 0.33, 1.);
    }
    turm::kegel(w, Y * (oben + 0.08), 2.78, 3., Schindel, SCHIEFER);
    dorf::lampe(w, bau, V(0.76, 2.42, 1.95));
}
fn marktkreuz(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    // Four steps with eight corners, worn by everybody who had something to announce.
    for (k, (r, y)) in [(1.62f32, 0.2f32), (1.24, 0.42), (0.88, 0.64), (0.54, 0.98)].into_iter().enumerate() {
        let unten = if k == 0 { -0.6 } else { y - 0.24 };
        w.kranz(0.06 + 0.07 * k as f32, Erde, WERKSTEIN * (0.74 + 0.06 * k as f32), o, &[(r, unten), (r, y - 0.03), (r - 0.04, y), (0., y)], 8);
    }
    w.kranz(0.4, Erde, WERKSTEIN, o, &[(0.27, 0.96), (0.27, 1.3), (0.19, 1.42), (0.15, 4.2), (0.24, 4.32), (0.34, 4.5), (0.34, 4.66), (0., 4.72)], 8);
    let kopf = Y * 4.72;
    w.block(0.9, Eisen, GOLD, kopf + Y * 0.62, V(0.12, 1.24, 0.1));
    w.block(0.91, Eisen, GOLD, kopf + Y * 0.8, V(0.82, 0.12, 0.1));
    if w.nah {
        for p in [V(-0.44, 0.8, 0.), V(0.44, 0.8, 0.), V(0., 1.28, 0.)] {
            w.block(0.92, Eisen, GOLD * 1.1, kopf + p, V(0.18, 0.18, 0.13));
        }
        // The glove of the lord: here is market, and here is peace.
        w.block(0.86, Brett, BLAUHOLZ, V(0., 3.25, 0.2), V(0.62, 0.78, 0.07));
        w.block(0.87, Eisen, GOLD, V(0., 3.25, 0.245), V(0.1, 0.5, 0.03));
        w.block(0.87, Eisen, GOLD, V(0., 3.36, 0.245), V(0.34, 0.1, 0.03));
    }
    for (i, c) in [OXID, STROH, BLAU, OXID].into_iter().enumerate() {
        let d = kreis(TAU * (i as f32 + 0.5) / 4.);
        w.rund(0.88, Eisen, METALL, Y * 4.2, Y * 4.34 + d * 0.62, 0.035);
        w.lokal(d * 0.62, d, |w| burg::wimpel(w, Y * 4.3, 0.95, c));
    }
    for s in [-1., 1.] {
        w.lokal(V(s * 1.28, 0.2, 0.7), X, |w| platz::zuber(w, o, true));
    }
    dorf::lampe(w, bau, V(0.2, 2.5, 0.16));
}
