//! The gates: a bridge on posts with two leaves, a gatehouse with leaves and portcullis, and the bolt on both.
//! What swings, slides or rises goes into `dreht` in this order: leaf left, leaf right, bolt, portcullis.
//! How it moves is in `bild/src/wehr.rs`, when in `regeln/src/ring/tore.rs`.
use super::*;

/// Where the leaves of a gate hang. By stage: wood, stone.
#[derive(Clone, Copy, Debug)]
pub struct Tormass {
    /// The hinges, from the middle.
    pub halb: f32,
    /// From the middle, past the posts and the ends of the lintel: up to here it stands level (`PFOSTEN` in the rules).
    pub pfosten: f32,
    /// The plane of the shut leaves.
    pub blatt: f32,
    /// The middle of the bolt above the ground.
    pub riegel: f32,
    /// How thick a leaf is with its ledges, from its middle to the bolt.
    dick: f32,
}
pub const TORMASS: [Tormass; 2] =
    [Tormass { halb: 1.35, pfosten: 1.82, blatt: 0.04, riegel: 1.36, dick: 0.145 }, Tormass { halb: 1.4, pfosten: 2.2, blatt: 0.22, riegel: 1.62, dick: 0.075 }];
/// So far the bolt slides back onto its own leaf before the first one can swing.
pub const RIEGELWEG: f32 = 0.45;
const GITTER_Z: f32 = 0.46;

/// A beam behind the seam. It lies on the right leaf, which opens last, and slides with an iron grip.
fn riegel(w: &mut Werk, bau: &mut Bau, t: &Tormass) {
    let breit = t.halb - 0.02;
    w.dreh(bau, V(t.halb, 0.04, t.blatt), Y, |w| {
        let (y, z) = (t.riegel, -t.dick - 0.055);
        let (a, b) = (-breit - RIEGELWEG + 0.02, -RIEGELWEG - 0.02);
        w.block(0.94, Balken, HOLZ * 0.92, V((a + b) * 0.5, y, z), V(b - a, 0.15, 0.1));
        for x in [a + 0.05, b - 0.05] {
            w.block(0.941, Eisen, METALL * 1.3, V(x, y, z), V(0.05, 0.165, 0.115));
        }
        let x = (a + b) * 0.5 - 0.08;
        w.block(0.942, Eisen, METALL * 1.6, V(x, y, z - 0.06), V(0.13, 0.05, 0.03));
        w.balken(0.943, Eisen, METALL * 1.6, V(x, y, z - 0.06), V(x + 0.02, y - 0.16, z - 0.075), 0.03, 0.03);
    });
}
/// The iron loops the bolt runs in: one on the left leaf near the seam, two on the right one.
fn schlaufen(w: &mut Werk, t: &Tormass, s: f32) {
    let (y, z) = (t.riegel, -t.dick);
    for x in if s > 0. { vec![t.halb - 0.22] } else { vec![0.17 - t.halb, -RIEGELWEG - 0.17] } {
        w.block(0.936, Eisen, METALL * 1.3, V(x, y, z - 0.122), V(0.08, 0.26, 0.022));
        for s in [1., -1.] {
            w.block(0.935, Eisen, METALL * 1.3, V(x, y + s * 0.105, z - 0.05), V(0.08, 0.03, 0.16));
        }
    }
}
/// A gate between tall posts, a guard's bridge over it under a shingle roof.
pub(super) fn holztor(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let halb = b.laenge * 0.5;
    let mass = &TORMASS[0];
    let innen = mass.halb;
    let oben = 5.05;
    for s in [-1., 1.] {
        let (u, o) = if s < 0. { (-halb, -innen - 0.36) } else { (innen + 0.36, halb) };
        pfaehle(w, (0.12, 0.6), u, o, 2.95, b.tief);
        for z in [0.12, RAND + 0.02] {
            w.pfahl(0.1, V(s * (innen + 0.18), -b.tief, z), oben + b.tief, 0.3);
            if w.nah {
                w.brett(0.44, EICHE, V(s * (innen + 0.16), oben - 0.75, z), V(s * (innen - 0.45), oben - 0.12, z), 0.15);
                w.brett(0.3, EICHE, V(s * (innen + 0.1), BRUECKE - 0.7, z), V(s * (innen - 0.4), BRUECKE - 0.24, z), 0.14);
            }
        }
        if w.nah {
            // Foot stones keep the wheels off the posts.
            let c = STEIN * w.los.zw(0.95, 1.2);
            w.kranz(0.3, Bruchstein, c, V(s * (innen + 0.1), 0., 0.62), &[(0.29, -0.5), (0.26, 0.2), (0.19, 0.4), (0.07, 0.48), (0., 0.49)], 7);
        }
        // Steps up to the bridge.
        let n = if b.kahl() {
            0
        } else if w.nah {
            4
        } else {
            1
        };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let x = s * (halb - 0.95 * t);
            let y = GANG[0] + (BRUECKE - GANG[0]) * (i as f32 + 1.) / (n as f32 + 0.2);
            w.block(0.68, Brett, HOLZ * 0.9, V(x, y - 0.03, -0.92), V(0.95 / n as f32 + 0.05, 0.06, 0.98));
        }
        if w.nah && !b.kahl() {
            for z in [-0.42, -1.42] {
                w.brett(0.66, EICHE, V(s * (halb + 0.05), GANG[0] - 0.12, z), V(s * (halb - 0.97), BRUECKE - 0.14, z), 0.12);
            }
        }
        laterne(w, bau, V(s * (innen + 0.02), 2.3, RAND - 0.12));
    }
    for z in [0.12, RAND + 0.02] {
        w.block(0.32, Balken, EICHE, V(0., BRUECKE - 0.19, z), V(2. * innen + 0.9, 0.22, 0.24));
        w.block(0.43, Balken, EICHE, V(0., oben, z), V(2. * innen + 1.1, 0.2, 0.22));
    }
    bohlen(w, 0.64, (-halb + 0.94, halb - 0.94), BRUECKE, 0.1, false, true, None);
    // A breastwork of short points, and a painted board on it.
    pfaehle(w, (0.62, 0.7), -innen, innen, BRUECKE + 0.86, -BRUECKE + 0.2);
    schild(w, V(0., BRUECKE + 0.55, 0.3), 0.42, b.tuch(OXID), LEINEN * 0.8);
    // The ridge runs along the bridge.
    let (vorn, hinten) = (0.12 + 0.5, RAND - 0.48);
    let hoch = 1.18 + 0.2 * (b.saat % 3) as f32;
    satteldach(w, -innen - 0.72, innen + 0.72, oben + 0.02, vorn, hinten, hoch, Schindel, GRAUHOLZ * 1.35, [true; 2]);
    if b.saat % 2 == 0 {
        let p = V(-innen - 0.2, oben + hoch - 0.1, (vorn + hinten) * 0.5);
        w.pfahl(0.94, p, 1.5, 0.07);
        burg::wimpel(w, p + Y * 1.45, 1.05, b.tuch(OXID));
    }
    for s in [1., -1.] {
        w.dreh(bau, V(-s * innen, 0.04, mass.blatt), Y, |w| {
            let h = 2.56;
            let breit = innen - 0.02;
            for i in 0..5 {
                let c = HOLZ * w.los.zw(0.6, 0.92);
                let k = h - 0.05 * ((i * 3) % 4) as f32;
                w.block(0.9, Brett, c, V(s * breit * (i as f32 + 0.5) / 5., k * 0.5, 0.), V(breit / 5. - 0.012, k, 0.09));
            }
            for y in [0.42, h - 0.55] {
                w.block(0.92, Balken, EICHE, V(s * breit * 0.5, y, -0.08), V(breit * 0.97, 0.17, 0.1));
                w.block(0.93, Eisen, METALL, V(s * breit * 0.42, y, 0.055), V(breit * 0.8, 0.09, 0.03));
            }
            w.brett(0.925, EICHE, V(s * 0.08, 0.45, -0.08), V(s * (breit - 0.1), h - 0.6, -0.08), 0.12);
            schlaufen(w, mass, s);
        });
    }
    riegel(w, bau, mass);
    bau.platz("tor", Z * 1.341, 0.);
}

/// A gatehouse with a round turret on either side, a room over the arch and a portcullis.
pub(super) fn steintor(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let mass = &TORMASS[1];
    let (kampf, decke) = (2.4, 4.75);
    let (z0, z1) = (-1.52, 0.72);
    let mz = (z0 + z1) * 0.5;
    // A leaf as high as the arch cannot swing under a vault. So there is an arch in front that it shuts against, one behind,
    // and between them a room with a flat ceiling, wide enough for the open leaves with their bolt.
    let (vorn, hinten, kammer, hoch) = (0.36, -1.3, mass.halb + 0.23, 4.05);
    burg::bogenwand(w, 0.3, mass.halb - 0.07, kampf, 2.3, decke, vorn, z1, [true, false]);
    burg::bogenwand(w, 0.3, 1.4, kampf, 2.3, decke, z0, hinten, [false, true]);
    let (km, kt) = ((vorn + hinten) * 0.5, (vorn - hinten) * 0.5);
    w.tafel(0.3, Brett, HOLZ * 0.55, V(0., hoch, km), X * kammer, Z * kt);
    for s in [-1., 1.] {
        w.tafel(0.3, Bruchstein, SAND * 0.8, V(s * kammer, (hoch - 0.8) * 0.5, km), Z * (s * kt), Y * ((hoch + 0.8) * 0.5));
    }
    if w.nah {
        for i in 0..4 {
            w.block(0.302, Balken, EICHE, V(0., hoch - 0.06, km + kt * (0.5 * i as f32 - 0.75)), V(2. * kammer, 0.14, 0.15));
        }
    }
    if b.tief > 0.8 {
        for s in [-1., 1.] {
            w.block(0.05, Bruchstein, SAND * 0.9, V(s * 1.86, -(b.tief + 0.7) * 0.5, mz), V(0.9, b.tief - 0.7, z1 - z0 - 0.04));
        }
    }
    w.block(0.31, Erde, WERKSTEIN, V(0., decke + 0.05, mz), V(4.6, 0.14, z1 - z0 + 0.3));
    let schlank = b.saat % 3 != 1;
    for s in [-1., 1.] {
        w.tafel(0.3, Bruchstein, SAND, V(s * 2.3, 1.975, mz), Z * (-(z1 - z0) * 0.5 * s), Y * 2.775);
        // Where the walk of the wall comes in.
        w.lokal(V(s * 2.3, GANG[1], -0.95), Z * -s, |w| burg::bogen(w, X * 0., 0.36, 1.22, true));
        w.lokal(V(s * 2.36, 0., 0.33), X, |w| {
            let r = |y: f32| 0.9 * (1. - 0.022 * y.max(0.)) + 0.12 * (1. - y / 0.8).clamp(0., 1.).powi(2);
            let h = if schlank { 6.15 } else { 5.7 };
            let n = if w.nah { 18 } else { 8 };
            let hoehen = if w.nah { vec![-b.tief, 0.12, 0.4, 0.8, 2.6, 4.4, h] } else { vec![-b.tief, 0.8, h] };
            let profil: Vec<_> = hoehen.iter().map(|&y| (r(y), y)).collect();
            turm::schaft(w, (0.1, 0.36), Bruchstein, SAND, &profil, n);
            turm::buckel(w, 0.37, X * 0., r, 0.6, 5.4, 15);
            w.kranz(0.39, Erde, WERKSTEIN, X * 0., &[(r(h) - 0.02, h - 0.34), (r(h) + 0.1, h - 0.26), (r(h) + 0.13, h - 0.06), (r(h) - 0.1, h)], n);
            w.kranz(0.505, Balken, EICHE, X * 0., &[(r(h) + 0.05, h - 0.05), (r(h) + 0.05, h)], n);
            for y in [2., 4.55] {
                rundum(w, X * 0., s * 0.7, r(y) - 0.01, |w| burg::bogen(w, Y * y, 0.13, 0.6, false));
            }
            let (stoff, farbe) = w.deckung(Ziegel, DACHROT);
            turm::kegel(w, Y * h, 1.03, if schlank { 2.7 } else { 2.1 }, stoff, farbe);
            let p = Y * (h + if schlank { 3. } else { 2.4 });
            w.pfahl(0.963, p, 1.2, 0.06);
            burg::wimpel(w, p + Y * 1.15, 1.1, b.tuch(if s < 0. { OXID } else { BLAU }));
        });
    }
    burg::torstube(w, V(0., decke + 0.1, mz), 3.05, 1.9, 2.1);
    dorf::lampe(w, bau, V(-1.72, 2.56, 1.62));
    laterne(w, bau, V(1.72, 2.3, z0 - 0.1));
    // A bench for whoever has the watch, and flowers from somebody with taste.
    let steht = |x: f32, z: f32| V(x, b.boden(x) - b.hang(x, 0.), z);
    if !b.kahl() {
        dorf::bank(w, steht(2.8, z0 - 0.42), 1.3);
        w.lokal(steht(-2.55, z0 - 0.4), X, |w| platz::zuber(w, X * 0., platz::Kuebel::Tulpen));
    }
    if w.nah {
        let hoch = 2.6 + 0.4 * (b.saat % 3) as f32;
        w.lokal(V(-2.62 + 5.24 * (b.saat % 2) as f32, 0., 1.28), X, |w| bewuchs(w, 0., 0.9, hoch));
    }
    let r = mass.halb;
    for s in [1., -1.] {
        w.dreh(bau, V(-s * r, 0.04, mass.blatt), Y, |w| {
            let breit = r - 0.015;
            let m = 6;
            // The outer board is the lower one, the pair covers the arch in front from behind.
            let oben = |x: f32| kampf + (r * r - x * x).max(0.).sqrt() - 0.06;
            for i in 0..m {
                let x = breit * (i as f32 + 0.5) / m as f32;
                let rand = breit - breit * i as f32 / m as f32;
                let (a, e) = (oben(rand), oben(rand - breit / m as f32));
                let c = HOLZ * w.los.zw(0.56, 0.84);
                let d = breit / m as f32 * 0.5 - 0.006;
                let q = |k: f32, y: f32, z: f32| V(s * (x + k * d), y, z);
                for z in [0.05f32, -0.05] {
                    let mut p = [q(-1., 0., z), q(1., 0., z), q(1., e, z), q(-1., a, z)];
                    if (z > 0.) != (s > 0.) {
                        p.reverse();
                    }
                    w.flaeche(0.9, Brett, c, &p);
                }
                w.aussen(0.9, Brett, c * 0.7, [q(-1., a, 0.05), q(1., e, 0.05), q(1., e, -0.05), q(-1., a, -0.05)], q(0., 1., 0.));
            }
            w.block(0.9, Brett, HOLZ * 0.5, V(s * (breit - 0.01), oben(0.) * 0.5, 0.), V(0.02, oben(0.), 0.1));
            for y in [0.4, 1.3, 2.2] {
                w.block(0.93, Eisen, METALL, V(s * breit * 0.48, y, 0.), V(breit * 0.92, 0.1, 0.14));
                for i in 0..4 {
                    w.kranz(0.935, Eisen, METALL * 2., V(s * breit * (0.14 + 0.22 * i as f32), y - 0.03, 0.065), &[(0.03, 0.), (0., 0.05)], 4);
                }
            }
            schlaufen(w, mass, s);
        });
    }
    riegel(w, bau, mass);
    w.dreh(bau, Z * GITTER_Z, Y, |w| burg::fallgitter(w, 0.93, r - 0.05, kampf, 0.05, 0.));
    bau.platz("tor", Z * 1.341, 0.);
}
