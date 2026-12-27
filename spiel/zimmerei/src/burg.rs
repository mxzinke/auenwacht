use super::*;
use fachwerk::{TRAUFE, Wand};
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, Kopf, SAND, Turm, WERKSTEIN, quader, ringwand, steinton};

/// Middle of the ring wall and the angle where it leaves the gate open.
const RING: f32 = 12.52;
const OFFEN: f32 = 0.246;
/// Height of the ring wall at every stage.
const MAUER: [f32; 5] = [1.57, 1.65, 2.202, 2.883, 3.697];
/// Where the keep stands.
const FRIED: V = V(-6.105, 0., -2.85);
/// Where the lord's hall and its chapel stand from the second stage on.
const PALAS: V = V(-0.57, 0., -3.63);
const KAPELLE: V = V(5.576, 0., -2.393);
/// The two storehouses of the city castle, along the wall and looking inwards: angles, and how far from the middle.
const STADEL: [f32; 2] = [-0.95, 0.76];
/// The wall walk passes behind them.
const STADELWEIT: f32 = 8.75;
const STADELMASS: [f32; 2] = [2.7, 3.];
/// Angles between which the wall walk has a roof, at the last stage.
const HURDE: [(f32, f32); 2] = [(1.62, 2.42), (TAU - 2.42, TAU - 1.62)];

fn radial(a: f32) -> V {
    V(a.sin(), 0., a.cos())
}

/// Middle and size of the round towers in the wall.
fn wandturm(i: usize) -> (V, f32) {
    let r = if i % 2 == 0 { -1. } else { 1. };
    if i < 2 { (V(r * 11.42, 0., 3.12), 1.7) } else { (V(r * 5.98, 0., -10.2), 1.42) }
}

/// The towers that stand out of the ring wall: middle and size on the ground.
pub fn tuerme(stufe: u8) -> Vec<([f32; 2], f32)> {
    (0..[0, 0, 0, 2, 4][stufe.min(4) as usize]).map(wandturm).map(|(m, r)| ([m.0, m.2], r)).collect()
}
/// What the buildings take of the yard: name, middle, where they look, width and depth.
#[cfg(test)]
pub fn grundrisse(stufe: u8) -> Vec<(&'static str, V, f32, [f32; 2])> {
    let mut alle = vec![("Fried", FRIED, 0., [4.6, 4.6])];
    if stufe < 2 {
        alle.push(("Halle", V(0.716, 0., -2.737), 0., [6.142, 8.166]));
    } else {
        // With the buttresses and the steps.
        alle.extend([("Palas", PALAS, 0., [6.61, 8.35]), ("Kapelle", KAPELLE, 0., [5., 7.75]), ("Kapelle", V(5.576, 0., 2.2), 0., [2.61, 1.6])]);
    }
    if stufe == 4 {
        alle.extend(STADEL.map(|a| ("Stadel", radial(a) * STADELWEIT, a + PI, STADELMASS)));
        alle.extend((0..4).map(wandturm).map(|(m, r)| ("Turm", m, 0., [r * 2., r * 2.])));
    } else if stufe == 3 {
        alle.extend((0..2).map(wandturm).map(|(m, r)| ("Turm", m, 0., [r * 2., r * 2.])));
    }
    alle
}
pub fn burg(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let saat = w.los.0;
    let k = w.los.zw(0.98, 1.09);
    // Every part rolls its own dice: what stays the same keeps standing when the castle grows.
    let mut nr = 0u64;
    let mut teil = |w: &mut Werk| {
        nr += 1;
        w.los = Los(saat.wrapping_mul(31).wrapping_add(nr * 7907));
        w.los.zw(0., 1.);
    };
    teil(w);
    ring(w, stufe);
    teil(w);
    tor(w, bau, stufe);
    teil(w);
    bergfried(w, bau, stufe);
    teil(w);
    if stufe < 2 {
        halle(w, bau, stufe);
    } else {
        palas(w, bau, PALAS, k);
        teil(w);
        kapelle(w, bau, KAPELLE);
        teil(w);
        zwickel(w);
    }
    for i in 0..if stufe >= 4 {
        4
    } else if stufe == 3 {
        2
    } else {
        0
    } {
        teil(w);
        let (ort, r) = wandturm(i);
        let (h, kopf) = match (stufe, i) {
            (3, _) => (5.6, Kopf::Schlicht),
            (_, 0..2) => (6.9, Kopf::Stube(1.75)),
            _ => (6.6, Kopf::Schlicht),
        };
        let t = Turm { r, h, kopf, dach: r * 2.05, stoff: Ziegel, farbe: DACHROT };
        w.lokal(ort, X, |w| t.baue(w));
        if stufe == 4 && i < 2 {
            let p = ort + Y * (t.spitze() + 0.3);
            w.brett(0.93, EICHE, p, p + Y * 1.5, 0.07);
            wimpel(w, p + Y * 1.42, 1.5, if i == 0 { BLAU } else { OXID });
        }
    }
    if stufe == 4 {
        // Along the wall, so that the steps of the chapel and the stores stay free.
        for (r, a) in [-1., 1.].into_iter().zip(STADEL) {
            teil(w);
            w.lokal(radial(a) * STADELWEIT, V(-a.cos(), 0., a.sin()), |w| wirtschaftsbau(w, bau, r));
        }
    }
    bau.platz("tor", V(0., 0.043, 12.264), 0.);
    bau.platz("hof", V(0., 0.043, 5.14), 0.);
    teil(w);
    innenhof::hof(w, bau, stufe);
}

/// The keep: a wooden lookout first, then masonry that rises with every stage.
fn bergfried(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    if stufe == 0 {
        w.lokal(FRIED, X, |w| wehr::baue(w, bau, Vorposten));
        // The watchtower supplies local anchors.
        bau.plaetze.pop();
        let licht = bau.lichter.last_mut().unwrap();
        licht[0] += FRIED.0;
        licht[2] += FRIED.2;
        return;
    }
    let (h, kopf, dach) = [(7.9, Kopf::Stube(2.), 4.7), (10., Kopf::Stube(2.1), 5.1), (12.1, Kopf::Zinnen, 5.4), (14.2, Kopf::Stube(2.4), 6.3)][stufe as usize - 1];
    let t = Turm { r: 2.3, h, kopf, dach, stoff: Ziegel, farbe: DACHROT };
    w.lokal(FRIED, X, |w| {
        t.baue(w);
        // Stair windows follow the spiral inside.
        let mut y = 2.4;
        let mut a: f32 = 0.35;
        while y < h - 1.6 {
            turm::rundum(w, X * 0., a, t.radius(y + 0.4) - 0.02, |w| bogen(w, Y * y, 0.19, 0.66, false));
            y += 2.1;
            a += 1.15;
        }
        turm::rundum(w, X * 0., 0.75, t.radius(0.9) + 0.02, |w| bogen(w, Y * 0.12, 0.5, 1.72, true));
        if stufe == 4 {
            // A stair turret climbs the last storeys on the outside.
            let d = kreis(2.6) * (t.radius(12.) + 0.42);
            turm::erker(w, d, 0.8, 10.4, 15.6, 2.5, DACHROT);
        }
        let mast = Y * (t.spitze() + 0.35);
        w.brett(0.932, GOLD * 0.7, mast, mast + Y * 1.8, 0.085);
        banner(w, mast + Y * 1.75);
    });
}

/// A stone buttress against the outside of the ring wall.
pub fn strebe(w: &mut Werk, f: f32, a: f32, r: f32, h: f32) {
    turm::rundum(w, X * 0., a, r, |w| {
        let (b, t) = (0.42, 0.46);
        let p = |x: f32| [V(x, -0.8, -0.1), V(x, -0.8, t + 0.1), V(x, h * 0.52, t), V(x, h, 0.04), V(x, h, -0.1)];
        let (l, r) = (p(-b), p(b));
        for i in 1..3 {
            w.flaeche(f, Bruchstein, SAND * 0.93, &[l[i], r[i], r[i + 1], l[i + 1]]);
        }
        w.flaeche(f, Bruchstein, SAND * 0.86, &l);
        let mut q = r;
        q.reverse();
        w.flaeche(f, Bruchstein, SAND * 0.86, &q);
        if w.nah {
            // Dressed stones up both edges, long and short in turn.
            let n = (h * 0.52 / 0.34) as i32;
            for i in 0..n {
                for s in [-1., 1.] {
                    let lang = if i % 2 == 0 { 0.34 } else { 0.22 };
                    let c = steinton(w);
                    let y = 0.17 + i as f32 * 0.34;
                    quader(w, f, c, V(s * (b - lang * 0.5 + 0.02), y, t + 0.1 * (1. - (y + 0.8) / (h * 0.52 + 0.8)) - 0.01), lang, 0.32, 0.03);
                }
            }
            let (u, o) = (V(0., h * 0.52, t + 0.06), V(0., h + 0.03, 0.05));
            let n = ((o - u).lang() / 0.42).round().max(1.);
            for i in 0..n as i32 {
                let q = |t: f32| u + (o - u) * (t / n);
                let c = steinton(w);
                w.balken(f + 0.002, Erde, c, q(i as f32 + 0.02), q(i as f32 + 0.98) - Z * 0.03, 0.1, b * 2. + 0.12);
            }
        }
    });
}

fn ring(w: &mut Werk, stufe: u8) {
    let r = RING;
    let n = if w.nah { 60 } else { 30 };
    let h = MAUER[stufe as usize];
    let spanne = TAU - 2. * OFFEN;
    innenhof::boden(w, r, stufe);
    if stufe == 0 {
        return palisade(w, h);
    }
    let (innen, aussen) = (r - 0.412, r + 0.412);
    let mauer = |w: &mut Werk, f: (f32, f32), s, c, profil: &[(f32, f32)], n| ringwand(w, f, s, c, X * 0., profil, OFFEN, TAU - OFFEN, n);
    // Two layers of masonry that the next stage finds in place, and what comes on top.
    let mut profil = vec![(aussen + 0.1, -0.8), (aussen + 0.08, 0.35), (aussen, 0.6)];
    if h > 1.7 {
        profil.push((aussen, 1.6));
    }
    profil.push((aussen, h));
    mauer(w, (0.08, 0.15), Bruchstein, SAND, &profil, n);
    mauer(w, (0.15, 0.15), Bruchstein, SAND * 0.95, &[(innen, h), (innen, -0.3)], n);
    turm::buckel_offen(w, 0.152, X * 0., |y| if y < 0.6 { aussen + 0.05 } else { aussen }, 0.2, h - 0.3, (h * 44.) as usize, OFFEN + 0.03);
    // The ends beside the gate.
    for s in [-1., 1.] {
        let d = radial(s * OFFEN);
        let p = [d * innen - Y * 0.8, d * (aussen + 0.1) - Y * 0.8, d * aussen + Y * h, d * innen + Y * h];
        w.flaeche(0.15, Bruchstein, SAND * 0.9, &if s > 0. { [p[1], p[0], p[3], p[2]] } else { p });
    }
    let frei = |a: f32| {
        let p = radial(a) * RING;
        stufe < 3 || (0..if stufe == 3 { 2 } else { 4 }).all(|i| (wandturm(i).0 - p).lang() > wandturm(i).1 + 0.55)
    };
    let hurde = |a: f32| stufe == 4 && HURDE.iter().any(|&(v, b)| a > v - 0.02 && a < b + 0.02);
    for i in 0..15 {
        let a = OFFEN + 0.2 + (spanne - 0.4) * i as f32 / 14.;
        if frei(a) {
            strebe(w, 0.156, a, aussen - 0.01, h - 0.42);
        }
    }
    if stufe == 1 {
        // A low wall under flat slabs.
        if w.nah {
            let k = 74;
            for i in 0..k {
                let a = OFFEN + spanne * (i as f32 + 0.5) / k as f32;
                let c = steinton(w);
                let (b, t, y) = (spanne * r / k as f32 - 0.03, w.los.zw(0.98, 1.08), w.los.zw(0.12, 0.17));
                turm::rundum(w, X * 0., a, r, |w| w.block(0.157, Erde, c, Y * (h + y * 0.5 - 0.01), V(b, y, t)));
            }
        } else {
            mauer(w, (0.157, 0.157), Erde, WERKSTEIN * 0.95, &[(aussen + 0.08, h - 0.02), (aussen + 0.08, h + 0.13), (innen - 0.08, h + 0.13), (innen - 0.08, h - 0.02)], n);
        }
        return;
    }
    // Round arches on little corbels carry the breastwork outwards.
    let vor = aussen + if w.nah { 0.16 } else { 0.12 };
    if w.nah {
        let k = 88;
        for i in 0..k {
            let a = OFFEN + spanne * (i as f32 + 0.5) / k as f32;
            let c = steinton(w);
            let b = spanne * aussen / k as f32;
            turm::rundum(w, X * 0., a, aussen, |w| {
                w.block(0.158, Erde, c, V(-b * 0.5, h - 0.34, 0.07), V(0.16, 0.2, 0.2));
                for j in 0..4 {
                    let p = |j: i32| {
                        let (s, c) = (PI * j as f32 / 4.).sin_cos();
                        V(c * (b * 0.5 - 0.08), h - 0.28 + s * 0.2, 0.16)
                    };
                    let (u, o) = (p(j), p(j + 1));
                    w.flaeche(0.16, Bruchstein, SAND, &[u, V(u.0, h, 0.165), V(o.0, h, 0.165), o]);
                    w.flaeche(0.16, Bruchstein, SAND * 0.5, &[u, o, o - Z * 0.17, u - Z * 0.17]);
                }
                w.tafel(0.16, Bruchstein, SAND, V(-b * 0.5, h - 0.13, 0.163), X * 0.081, Y * 0.13);
            });
        }
    }
    let band = if w.nah { h } else { h - 0.14 };
    mauer(
        w,
        (0.162, 0.166),
        Bruchstein,
        SAND,
        &[(vor, band), (vor, h + 0.3), (aussen - 0.34, h + 0.3), (aussen - 0.34, h + 0.02), (innen - 0.05, h + 0.02), (innen - 0.05, h - 0.13), (innen, h - 0.13)],
        n,
    );
    let k = 62;
    for i in 0..k {
        let a = OFFEN + 0.03 + (spanne - 0.06) * i as f32 / (k - 1) as f32;
        if hurde(a) || (!w.nah && i % 2 == 1) {
            continue;
        }
        let weit = if w.nah { 0.72 } else { 1.4 };
        turm::rundum(w, X * 0., a, vor - 0.25, |w| {
            w.block(0.179, Bruchstein, SAND, Y * (h + 0.53), V(weit, 0.48, 0.49));
            if w.nah {
                let c = steinton(w);
                w.block(0.182, Erde, c, Y * (h + 0.81), V(weit + 0.1, 0.11, 0.6));
            }
        });
    }
    if stufe < 3 {
        return;
    }
    wehrgang(w, h, innen, n, spanne);
    if stufe == 4 {
        for (v, b) in HURDE {
            hurdendach(w, h, innen, vor, v, b);
        }
    }
}

fn palisade(w: &mut Werk, h: f32) {
    let n = if w.nah { 240 } else { 46 };
    let spanne = TAU - 2. * OFFEN;
    let b = spanne * RING / n as f32;
    for i in 0..n {
        let a = OFFEN + spanne * (i as f32 + 0.5) / n as f32;
        let f = 0.08 + 0.07 * i as f32 / n as f32;
        let y = h + w.los.zw(-0.11, 0.13) + 0.1 * (a * 7.).sin();
        let holz = HOLZ * w.los.zw(0.56, 0.88);
        let schief = w.los.zw(-0.03, 0.03);
        turm::rundum(w, X * 0., a, RING, |w| {
            if !w.nah {
                for s in [-1., 1.] {
                    w.tafel(f, Balken, holz, Y * ((y - 0.6) * 0.5), Y * ((y + 0.8) * 0.5), X * (-s * b * 0.5));
                }
                return;
            }
            // Split trunks, round outside, with a hewn point.
            let ring: Vec<_> = (0..6).map(|j| kreis(TAU * j as f32 / 6.) * (b * 0.56)).collect();
            let oben = V(schief, y, 0.);
            for j in 0..6 {
                let (u, v) = (ring[j], ring[(j + 1) % 6]);
                w.flaeche(f, Balken, holz, &[v - Y * 0.8, v + oben, u + oben, u - Y * 0.8]);
                w.flaeche(f, Balken, holz * 1.75, &[u + oben, v + oben, oben + Y * 0.3]);
            }
        });
    }
    if w.nah {
        for j in 0..60 {
            let (d, e) = (radial(OFFEN + spanne * j as f32 / 60.), radial(OFFEN + spanne * (j + 1) as f32 / 60.));
            for y in [0.43, 1.17] {
                w.brett(0.167, EICHE, d * 12.31 + Y * y, e * 12.31 + Y * y, 0.15);
            }
        }
    }
}

/// The wooden walk along the inside of the wall.
fn wehrgang(w: &mut Werk, h: f32, innen: f32, n: usize, spanne: f32) {
    let y = h - 0.593;
    let rand = innen - 1.144;
    let band = |w: &mut Werk, f, s, c, profil: &[(f32, f32)]| ringwand(w, (f, f), s, c, X * 0., profil, OFFEN, TAU - OFFEN, n);
    band(w, 0.37, Balken, HOLZ * 0.8, &[(innen, y), (rand, y), (rand, y - 0.14), (innen, y - 0.14)]);
    if !w.nah {
        return;
    }
    for j in 0..n {
        let a = OFFEN + spanne * (j as f32 + 0.5) / n as f32;
        let d = radial(OFFEN + spanne * j as f32 / n as f32);
        let m = radial(a);
        let c = HOLZ * w.los.zw(0.62, 0.86);
        // Boards lie across, one shade each.
        for i in 0..3 {
            let t = |k: i32| radial(OFFEN + spanne * (j as f32 + (i + k) as f32 / 3.) / n as f32);
            let c = HOLZ * w.los.zw(0.66, 1.05);
            let (u, v) = (t(0), t(1));
            w.flaeche(0.372, Brett, c, &[u * rand + Y * (y + 0.012), u * innen + Y * (y + 0.012), v * innen + Y * (y + 0.012), v * rand + Y * (y + 0.012)]);
        }
        w.brett(0.338, EICHE, m * innen + Y * (y - 1.05), m * (rand + 0.07) + Y * (y - 0.04), 0.15);
        w.pfahl(0.405, m * (innen - 1.102) + Y * (y - 0.05), 0.995, 0.106);
        let e = radial(OFFEN + spanne * (j + 2) as f32 / n as f32);
        for q in if j % 2 == 0 { &[0.89, 0.46][..] } else { &[] } {
            w.brett(0.411, c, d * (innen - 1.09) + Y * (y + q), e * (innen - 1.09) + Y * (y + q), 0.09);
        }
    }
}

/// Boards and a tiled roof over a stretch of the walk.
fn hurdendach(w: &mut Werk, h: f32, innen: f32, vor: f32, von: f32, bis: f32) {
    let (traufe, first) = (h + 1.62, h + 2.62);
    let n = if w.nah { 7 } else { 4 };
    let band = |w: &mut Werk, f, s, c, profil: &[(f32, f32)]| ringwand(w, (f, f), s, c, X * 0., profil, von, bis, n);
    band(w, 0.47, Balken, EICHE, &[(vor + 0.1, h + 0.28), (vor + 0.1, h + 0.42), (vor - 0.1, h + 0.42)]);
    band(w, 0.62, Brett, HOLZ * 0.86, &[(vor + 0.03, h + 0.4), (vor + 0.03, traufe)]);
    band(w, 0.62, Brett, HOLZ * 0.6, &[(vor - 0.06, traufe), (vor - 0.06, h + 0.3)]);
    let rand = innen - 1.102;
    // The roof from its eaves at radius `r` up to the ridge.
    let kurve = |r: f32, t: f32| {
        let (o, u) = turm::schwung(t);
        (12.1 + (r - 12.1) * o, traufe - 0.1 + (first + 0.18 - traufe) * u)
    };
    for i in 0..=n {
        let d = radial(von + (bis - von) * i as f32 / n as f32);
        w.brett(0.46, EICHE, d * rand + Y * (h - 0.6), d * rand + Y * traufe, 0.13);
        w.brett(0.465, EICHE, d * (vor + 0.05) + Y * (h + 0.3), d * (vor + 0.05) + Y * traufe, 0.13);
        // Bent like the tiles on them.
        for r in [rand - 0.42, vor + 0.52] {
            let p = |t: f32| {
                let (r, y) = kurve(r, t);
                d * r + Y * (y - 0.13)
            };
            for (u, o) in [(0.05, 0.42), (0.42, 0.96)] {
                w.brett(0.5, EICHE, p(u), p(o), 0.1);
            }
        }
        w.brett(0.49, EICHE, d * rand + Y * (traufe - 0.05), d * vor + Y * (traufe - 0.05), 0.12);
        if i < n && w.nah {
            // A shutter in every bay.
            let a = von + (bis - von) * (i as f32 + 0.5) / n as f32;
            turm::rundum(w, X * 0., a, vor + 0.03, |w| {
                w.tafel(0.63, Brett, METALL, Y * (h + 1.08) + Z * 0.005, X * 0.24, Y * 0.26);
                w.kasten(0.94, Brett, BLAUHOLZ, V(0., h + 1.3, 0.2), X * 0.29, V(0., -0.12, 0.17), V(0., 0.017, 0.012));
            });
        }
    }
    for (r, y) in [(rand, traufe - 0.02), (vor + 0.05, traufe - 0.02), (12.1, first - 0.04)] {
        for i in 0..n {
            let d = |i: usize| radial(von + (bis - von) * i as f32 / n as f32) * r + Y * y;
            w.brett(if r == 12.1 { 0.505 } else { 0.482 }, EICHE, d(i), d(i + 1), 0.13);
        }
    }
    let ueber = 0.03;
    for r in [vor + 0.52, rand - 0.42] {
        turm::haut(w, (0.73, 0.88), Ziegel, DACHROT, X * 0., &|t| kurve(r, t), von - ueber, bis + ueber, 0.4);
        // The underside, seen from the yard.
        let mut p: Vec<_> = [1., 0.6, 0.3, 0.].iter().map(|&t| kurve(r, t)).map(|(r, y)| (r, y - 0.05)).collect();
        if r < 12. {
            p.reverse();
        }
        ringwand(w, (0.527, 0.527), Brett, EICHE, X * 0., &p, von - ueber, bis + ueber, n);
    }
    let k = if w.nah { 15 } else { 4 };
    for i in 0..k {
        let d = |i: usize| radial(von - ueber + (bis - von + 2. * ueber) * i as f32 / k as f32) * 12.1 + Y * (first + 0.1);
        let c = DACHROT * w.los.zw(0.95, 1.3);
        w.rund(0.9, Ziegel, c, d(i), d(i + 1) + Y * 0.02, 0.16);
    }
    for (a, s) in [(von - ueber, 1.), (bis + ueber, -1.)] {
        // The gable follows the bend, a fan from the middle of its foot.
        let ecke = |r: f32, t: f32| {
            let (r, y) = kurve(r, t);
            radial(a) * r + Y * (y - 0.03)
        };
        let mut p = vec![radial(a) * 12.1 + Y * (traufe - 0.1)];
        p.extend([0., 0.3, 0.6, 1.].map(|t| ecke(rand - 0.42, t)));
        p.extend([0.6, 0.3, 0.].map(|t| ecke(vor + 0.52, t)));
        for (seite, c) in [(s, HOLZ), (-s, HOLZ * 0.8)] {
            let mut p = p.clone();
            if seite < 0. {
                p[1..].reverse();
            }
            w.flaeche(0.64, Brett, c, &p);
        }
    }
}

/// A round arch through a wall across the way: the opening is 2 `r` wide, springs at `kampf`, the wall reaches out to `b` and up to `h`.
#[allow(clippy::too_many_arguments)]
pub fn torbogen(w: &mut Werk, f: f32, r: f32, kampf: f32, b: f32, h: f32, z0: f32, z1: f32) {
    let n = if w.nah { 14 } else { 6 };
    let p = |i: i32| {
        let (s, c) = (PI * i as f32 / n as f32).sin_cos();
        V(c * r, kampf + s * r, 0.)
    };
    for (z, s) in [(z1, 1.), (z0, -1.)] {
        w.lokal(Z * z, X * s, |w| {
            for i in 0..n {
                let (u, v) = (p(i), p(i + 1));
                w.flaeche(f, Bruchstein, SAND, &[u, V(u.0, h, 0.), V(v.0, h, 0.), v]);
                if w.nah {
                    let c = steinton(w) * if i % 2 == 0 { 1.06 } else { 0.9 };
                    let aus = |q: V, r2: f32, z: f32| V(q.0 * r2 / r, kampf + (q.1 - kampf) * r2 / r, z);
                    let weit = r + 0.34;
                    w.flaeche(f + 0.004, Erde, c, &[aus(u, r - 0.01, 0.07), aus(u, weit, 0.07), aus(v, weit, 0.07), aus(v, r - 0.01, 0.07)]);
                    w.flaeche(f + 0.004, Erde, c * 0.8, &[aus(u, weit, 0.07), aus(u, weit, -0.02), aus(v, weit, -0.02), aus(v, weit, 0.07)]);
                    w.flaeche(f + 0.004, Erde, c * 0.8, &[aus(v, r - 0.01, 0.07), aus(v, r - 0.01, -0.02), aus(u, r - 0.01, -0.02), aus(u, r - 0.01, 0.07)]);
                }
            }
            for s in [-1., 1.] {
                w.tafel(f, Bruchstein, SAND, V(s * (r + b) * 0.5, (h - 0.8) * 0.5, 0.), X * ((b - r) * 0.5), Y * ((h + 0.8) * 0.5));
                if w.nah {
                    for i in 0..(kampf / 0.36) as i32 {
                        let c = steinton(w);
                        let l = if i % 2 == 0 { 0.38 } else { 0.27 };
                        quader(w, f + 0.003, c, V(s * (r + l * 0.5), 0.18 + i as f32 * 0.36, 0.), l, 0.35, 0.05);
                    }
                }
            }
        });
    }
    for i in 0..n {
        let (u, v) = (p(i), p(i + 1));
        w.flaeche(f, Bruchstein, SAND * 0.8, &[u + Z * z1, v + Z * z1, v + Z * z0, u + Z * z0]);
    }
    for s in [-1., 1.] {
        let m = V(s * r, (kampf - 0.8) * 0.5, (z0 + z1) * 0.5);
        w.tafel(f, Bruchstein, SAND * 0.85, m, Z * (s * (z1 - z0) * 0.5), Y * ((kampf + 0.8) * 0.5));
    }
    w.tafel(f, Bruchstein, SAND, V(0., h, (z0 + z1) * 0.5), X * b, Z * (-(z1 - z0) * 0.5));
}

/// The raised grating in a gate, its teeth above `y`.
pub fn fallgitter(w: &mut Werk, f: f32, r: f32, kampf: f32, y: f32, z: f32) {
    let n = if w.nah { 7 } else { 3 };
    for i in 0..n {
        let x = r * 1.86 * ((i as f32 + 0.5) / n as f32 - 0.5);
        let oben = kampf + (r * r - x * x).max(0.).sqrt();
        w.block(f, Balken, HOLZ * 0.7, V(x, (y + 0.12 + oben) * 0.5, z), V(0.11, oben - y - 0.12, 0.11));
        if w.nah {
            w.kranz(f + 0.002, Eisen, METALL * 1.6, V(x, y + 0.13, z), &[(0., -0.13), (0.07, 0.02), (0.07, 0.1)], 4);
        }
    }
    for t in [0.32, 0.72] {
        let h = y + 0.1 + (kampf + r - y) * t;
        let b = (r * r - (h - kampf).max(0.).powi(2)).max(0.).sqrt();
        w.block(f + 0.001, Balken, HOLZ * 0.62, V(0., h, z), V(b * 1.96, 0.1, 0.13));
    }
}

fn tor(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let holz = HOLZ * 0.68;
    if stufe < 2 {
        for r in [-1., 1.] {
            for j in [-1., 1.] {
                w.pfahl(0.274, V(r * 1.804, -0.8, 11.38 + j * 0.629), 4.268, 0.27);
                if w.nah {
                    // Struts under the head beam, out of the way of carts.
                    w.brett(0.36, holz, V(r * 1.8, 2.35, 11.38 + j * 0.629), V(r * 2.42, 3.2, 11.38 + j * 0.629), 0.15);
                }
            }
            if stufe == 0 {
                w.block(0.161, Balken, holz, V(r * 2.504, 0.633, 11.967), V(1.395, 2.866, 0.412));
            } else {
                w.block(0.161, Bruchstein, SAND, V(r * 2.66, 0.733, 12.06), V(1.3, 3.066, 1.1));
                if w.nah {
                    w.block(0.165, Erde, WERKSTEIN, V(r * 2.66, 2.32, 12.06), V(1.38, 0.13, 1.2));
                    for i in 0..6 {
                        let (c, l) = (steinton(w), if i % 2 == 0 { 0.44 } else { 0.3 });
                        quader(w, 0.163, c, V(r * (3.31 - l * 0.5 + 0.02), 0.2 + i as f32 * 0.36, 12.61), l, 0.35, 0.04);
                    }
                }
            }
        }
        for r in [-1., 1.] {
            w.block(0.374, Balken, HOLZ * 0.8, V(0., 3.244, 11.38 + r * 0.632), V(4.291, 0.307, 0.238));
        }
        w.lokal(Z * 11.38, X, |w| {
            for j in [-1., 1.] {
                w.pfahl(0.429, Z * (j * 0.632) + Y * 3.381, if stufe == 0 { 1.2 } else { 1.467 }, 0.147);
            }
            let (s, c) = if stufe == 0 { (Schindel, GRAUHOLZ) } else { (Ziegel, ROT) };
            dach::dach(w, 3.873, 1.527, 3.399, if stufe == 0 { 0.6 } else { 0.74 }, s, c);
        });
    } else {
        let h = [4.7, 5.5, 6.][stufe as usize - 2];
        let kopf = if stufe == 2 { Kopf::Schlicht } else { Kopf::Stube(1.5) };
        for r in [-1., 1.] {
            let t = Turm { r: 1.26, h, kopf, dach: if stufe == 2 { 2.7 } else { 3.1 }, stoff: Ziegel, farbe: DACHROT };
            let m = V(r * 2.997, 0., 11.37);
            w.lokal(m, X, |w| {
                t.baue(w);
                bogen(w, V(0., h - 2.1, t.radius(h - 1.7) - 0.01), 0.17, 0.72, false);
            });
            if stufe >= 3 {
                let p = m + Y * (t.spitze() + 0.3);
                w.pfahl(0.963, p, 1.4, 0.07);
                wimpel(w, p + Y * 1.33, 1.4, if r < 0. { OXID } else { BLAU });
                langbanner(w, m + V(0., 3.95, t.radius(3.5) + 0.05), 0.82, 1.9, if r < 0. { BLAU } else { OXID });
            }
        }
        let decke = 5.05;
        torbogen(w, 0.41, 1.5, 2.95, 2.15, decke, 10.66, 12.1);
        fallgitter(w, 0.43, 1.47, 2.95, 2.97, 11.86);
        if w.nah {
            for i in 0..7 {
                let x = (i as f32 - 3.) * 0.6;
                let c = steinton(w);
                w.block(0.415, Erde, c, V(x, decke - 0.12, 12.17), V(0.2, 0.26, 0.24));
            }
        }
        w.block(0.418, Erde, WERKSTEIN, V(0., decke + 0.07, 11.38), V(4.2, 0.16, 1.78));
        if stufe == 2 {
            for j in -2..=2 {
                w.block(0.426, Bruchstein, SAND, V(j as f32 * 0.8, decke + 0.43, 11.98), V(0.46, 0.6, 0.4));
                if w.nah {
                    w.block(0.428, Erde, WERKSTEIN, V(j as f32 * 0.8, decke + 0.77, 11.98), V(0.56, 0.1, 0.5));
                }
            }
        } else {
            torstube(w, V(0., decke + 0.15, 11.38), 4.1, 1.72, 2.9);
        }
    }
    for s in [-1., 1.] {
        let p = V(s * 1.72, 1.561, 10.0 + if stufe < 2 { 0.75 } else { -0.35 });
        w.block(0.948, Brett, HOLZ * 0.8, p, V(0.168, 3.04, 1.5));
        for y in [-1., 1.] {
            w.block(0.961, Eisen, METALL, p + Y * y, V(0.21, 0.129, 1.48));
        }
        dorf::lampe(w, bau, if stufe < 2 { V(s * 1.888, 2.444 + 0.2 * stufe as f32, 12.456) } else { V(s * 1.93, 2.62, 12.51) });
    }
}

/// The half-timbered room over a gate, `b` wide and `t` deep. Its roof spans from tower to tower.
pub fn torstube(w: &mut Werk, m: V, b: f32, t: f32, lang: f32) {
    let h = 1.62;
    let feld = b / 5.;
    for s in [1., -1.] {
        w.lokal(m + Z * (s * t * 0.5), X * s, |w| {
            w.tafel(0.6, Putz, HONIG, Y * (h * 0.5), X * (b * 0.5), Y * (h * 0.5));
            for (u, o) in [(0., 0.18), (h - 0.16, h)] {
                w.block(if u == 0. { 0.43 } else { 0.445 }, Balken, EICHE, Y * ((u + o) * 0.5) + Z * 0.02, V(b, o - u, 0.2));
            }
            for i in -2..=2 {
                w.block(0.437, Balken, EICHE, V(i as f32 * feld, h * 0.5, 0.02), V(0.16, h - 0.3, 0.17));
            }
            for i in [-1.5f32, -0.5, 0.5, 1.5] {
                let x = i * feld;
                if i.abs() < 1. {
                    turm::fenster(w, V(x, 0.46, 0.01), feld * 0.56, 0.88, BLAUHOLZ);
                } else {
                    w.balken(0.459, Balken, EICHE, V(x - i.signum() * feld * 0.4, 0.2, 0.02), V(x + i.signum() * feld * 0.4, h - 0.18, 0.02), 0.13, 0.13);
                }
            }
        });
    }
    w.lokal(m, Z, |w| {
        w.block(0.446, Balken, EICHE, Y * (h - 0.08), V(t, 0.16, 0.2));
        w.pfahl(0.448, Y * h, t * 0.51, 0.15);
        dach::dach(w, t, lang, h, 1.02, Ziegel, ROT);
    });
}

/// A long cloth with a swallowtail, hung from a pole on a wall. `p` is the middle of its upper edge.
pub fn langbanner(w: &mut Werk, p: V, b: f32, h: f32, c: V) {
    let n = if w.nah { 6 } else { 1 };
    let q = |x: f32, i: i32| {
        let t = i as f32 / n as f32;
        p + V(x * (1. - 0.06 * t), -h * t, 0.07 + if w.nah { 0.05 * (t * 5. + x).sin() * t } else { 0. })
    };
    let q: Vec<[V; 5]> = (0..=n).map(|i| [-0.5, -0.4, 0., 0.4, 0.5].map(|x| q(x * b, i))).collect();
    for i in 0..n as usize {
        for j in 0..4 {
            let c = if j == 0 || j == 3 { V(2.2, 1.24, 0.22) } else { c };
            w.flaeche(0.97, Tuch, c, &[q[i + 1][j], q[i + 1][j + 1], q[i][j + 1], q[i][j]]);
        }
    }
    let u = &q[n as usize];
    for (l, m, r) in [(u[0], u[1], u[2]), (u[2], u[3], u[4])] {
        w.flaeche(0.97, Tuch, c, &[l, m - Y * (b * 0.42), r]);
    }
    if w.nah {
        // A charge on the cloth: a gold tower.
        let m = p + V(0., -h * 0.45, 0.13);
        let g = V(2.3, 1.35, 0.25);
        w.tafel(0.975, Tuch, g, m, X * (b * 0.16), Y * (b * 0.24));
        for x in [-0.16, 0., 0.16] {
            w.tafel(0.975, Tuch, g, m + V(x * b, b * 0.31, 0.), X * (b * 0.05), Y * (b * 0.075));
        }
        w.rund(0.96, Balken, HOLZ, p + V(-b * 0.62, 0.02, 0.07), p + V(b * 0.62, 0.02, 0.07), 0.04);
        for x in [-0.45, 0.45] {
            w.block(0.955, Eisen, METALL, p + V(b * x, 0.02, 0.), V(0.05, 0.05, 0.2));
        }
    }
}

pub fn wimpel(w: &mut Werk, p: V, l: f32, c: V) {
    let n = if w.nah { 9 } else { 2 };
    let rand = |i: i32| {
        let t = i as f32 / n as f32;
        let q = p + V(t, -0.072 * (t * PI).sin(), 0.102 * (t * 7.).sin()) * l;
        (q, q - Y * ((1. - 0.68 * t) * 0.502 * l))
    };
    for i in 0..n {
        let (a, b) = rand(i);
        let (d, e) = rand(i + 1);
        for mut teil in [[a, b, d], [b, e, d]] {
            let farbe = if i == 0 && w.nah { LEINEN } else { c };
            w.flaeche(0.996, Tuch, farbe, &teil);
            teil.reverse();
            w.flaeche(0.996, Tuch, farbe, &teil);
        }
    }
}

/// Long and short dressed stones up the four corners of a building, centred on the origin.
pub fn ecksteine(w: &mut Werk, f: f32, b: f32, t: f32, von: f32, bis: f32) {
    if !w.nah {
        return;
    }
    let n = ((bis - von) / 0.36).round() as i32;
    let h = (bis - von) / n as f32;
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        for i in 0..n {
            let (l, q) = if i % 2 == 0 { (0.56, 0.32) } else { (0.32, 0.56) };
            let c = steinton(w);
            let m = V(x * (b * 0.5 - l * 0.5 + 0.035), von + h * (i as f32 + 0.5), z * (t * 0.5 - q * 0.5 + 0.035));
            w.block(f, Erde, c, m, V(l, h - 0.025, q));
        }
    }
}

fn halle(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let (b, t) = (6.142, 8.166);
    let m = V(0.716, 0., -2.737);
    let k = if stufe == 0 { 0.77 } else { 1. };
    // The second house stands on a stone cellar.
    let hoch = if stufe == 0 { 0. } else { 0.95 };
    let sockel = hoch + 0.46;
    w.block(0.121, Bruchstein, SAND, m + Y * ((sockel - 0.8) * 0.5), V(b, sockel + 0.8, t));
    w.lokal(m, X, |w| {
        if stufe > 0 {
            ecksteine(w, 0.13, b, t, 0.04, sockel);
            w.block(0.135, Erde, WERKSTEIN, Y * (sockel - 0.03), V(b + 0.1, 0.12, t + 0.1));
        }
    });
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.lokal(m + u.kreuz(Y) * (d * 0.5 - 0.14) + Y * hoch, u, |w| {
            let wand = Wand::neu(l, i, true);
            let (s, c) = if stufe == 0 { (Brett, HOLZ) } else { (Putz, HONIG) };
            wand.stelle(w, i % 2 == 0, k, s, c, stufe > 0);
            if stufe > 0 && i % 2 == 1 && w.nah {
                for x in [-2., 0., 2.] {
                    bogen(w, V(x, 0.5 - hoch, 0.14), 0.2, 0.34, false);
                }
            }
        });
    }
    w.lokal(m + Y * hoch, X, |w| dach::dach(w, b, t, TRAUFE, k, if stufe == 0 { Stroh } else { Ziegel }, if stufe == 0 { reet::REET * 0.95 } else { ROT }));
    let x = m.0 + Wand::neu(b, 0, true).tuer().unwrap();
    let stufen = stufen(w, x, m.2 + t / 2., if stufe == 0 { 3 } else { 7 }, fachwerk::UNTEN + hoch, 1.42);
    eingang(bau, stufen);
    dorf::kamin(w, bau, m + V(-0.879, hoch + TRAUFE + k * b * 0.5 + 0.625, -1.814), 0.6);
    laterne(w, bau, V(x - 0.98, hoch + 2.3, m.2 + t / 2. + 0.4));
}

/// Byre and armoury beside the gate, stone below, timber above.
fn wirtschaftsbau(w: &mut Werk, bau: &mut Bau, r: f32) {
    let ([b, t], h) = (STADELMASS, 3.1);
    {
        w.block(0.114, Bruchstein, SAND, Y * ((h - 0.8) * 0.5), V(b, h + 0.8, t));
        ecksteine(w, 0.12, b, t, 0.04, h);
        w.block(0.43, Balken, EICHE, Y * (h + 0.09), V(b + 0.16, 0.18, t + 0.16));
        w.block(0.6, Putz, HONIG, Y * (h + 0.85), V(b, 1.4, t));
        w.block(0.445, Balken, EICHE, Y * (h + 1.5), V(b + 0.1, 0.18, t + 0.1));
        for x in [-1., 1.] {
            for z in [-1., -0.33, 0.33, 1.] {
                w.block(0.435, Balken, EICHE, V(x * (b * 0.5 - 0.05), h + 0.8, z * (t * 0.5 - 0.05)), V(0.17, 1.3, 0.17));
            }
        }
        for i in [-1., 1.] {
            w.pfahl(0.448, V(0., h + 1.55, i * (t * 0.5 - 0.1)), b * 0.5 * 0.95, 0.15);
            w.lokal(Z * (i * t * 0.5), X * i, |w| {
                bogen(w, Y * 0.047, 0.62, 1.62, true);
                turm::fenster(w, V(0., h + 0.4, 0.01), 0.7, 0.95, BLAUHOLZ);
                w.flaeche(0.605, Brett, HOLZ * 0.9, &[V(-b * 0.5, h + 1.55, 0.), V(b * 0.5, h + 1.55, 0.), Y * (h + 1.55 + b * 0.5 * 0.95)]);
            });
        }
        for j in [-0.7, 0.7] {
            w.lokal(V(-r * b * 0.5, 0., j), Z * r, |w| {
                bogen(w, Y * 1.15, 0.27, 0.8, false);
                turm::fenster(w, V(0., h + 0.42, 0.01), 0.5, 0.85, BLAUHOLZ);
            });
        }
        dach::dach(w, b, t, h + 1.58, 0.95, Ziegel, ROT);
        laterne(w, bau, V(0., 2.86, t * 0.5 + 0.43));
    }
}

/// A lantern on a wall, also where the frame is turned.
fn laterne(w: &mut Werk, bau: &mut Bau, p: V) {
    dorf::lampe(w, bau, p);
    if let Some(l) = bau.lichter.last_mut() {
        *l = (w.ursprung + w.achse * l[0] + Y * l[1] + w.achse.kreuz(Y) * l[2]).ort();
    }
}

// A swallowtail with a fixed hoist. Reserve one repeating UV tile for the arms.
fn banner(w: &mut Werk, mast: V) {
    let (breite, hoehe) = if w.nah { (16, 6) } else { (8, 2) };
    let punkt = |i: usize, j: usize| {
        let u = i as f32 / breite as f32;
        let v = j as f32 / hoehe as f32;
        let saum = u.powi(5) * (1. - (v * 2. - 1.).abs());
        let d = V(u * 2.19 - saum * 0.39, -1.13 * v - 0.13 * (PI * u).sin(), (9. * u + v * 0.71).sin() * 0.095 * u);
        (mast + d, [64. + 2. * u, 2. * v])
    };
    for i in 0..breite {
        for j in 0..hoehe {
            let (a, b) = (punkt(i, j), punkt(i + 1, j + 1));
            for e in [[a, punkt(i, j + 1), b], [a, b, punkt(i + 1, j)]] {
                for dreieck in [e, [e[2], e[1], e[0]]] {
                    w.flaeche(0.993, Tuch, OXID, &dreieck.map(|q| q.0));
                    let netz = w.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)).unwrap();
                    let ende = netz.uv.len();
                    netz.uv[ende - 3..].copy_from_slice(&dreieck.map(|q| q.1));
                }
            }
        }
    }
}

/// The door of the lord's hall: half its width, how high it goes straight up, and its sill.
const TUER: (f32, f32, f32) = (0.875, 1.6, 0.53);
/// The lord's hall: two floors of stone, timber above, a turret on its corner.
fn palas(w: &mut Werk, bau: &mut Bau, m: V, k: f32) {
    let (b, t) = (6.61, 8.35);
    let basis = 5.015;
    w.lokal(m, X, |w| {
        w.block(0.126, Bruchstein, SAND, Y * 0.974, V(b - 0.34, 3.548, t - 0.34));
        w.block(0.165, Bruchstein, SAND, Y * 4.116, V(b - 0.34, 2.736, t - 0.34));
        w.block(0.186, Erde, WERKSTEIN, Y * 5.38, V(b, 0.21, t));
        w.block(0.17, Erde, WERKSTEIN * 0.94, Y * 3.02, V(b - 0.2, 0.16, t - 0.2));
        w.block(0.175, Erde, WERKSTEIN * 0.9, Y * 0.282, V(b - 0.12, 0.51, t - 0.12));
        ecksteine(w, 0.172, b - 0.34, t - 0.34, 0.54, 5.26);
        for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
            let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
            w.lokal(u.kreuz(Y) * (d / 2. - 0.17), u, |w| {
                // The keep stands before the front half of the left wall.
                for x in [-1.87, 0., 1.87].into_iter().filter(|&x| i != 3 || x < 0.) {
                    if i == 0 && x == 0. {
                        bogen(w, X * x + Y * TUER.2, TUER.0, TUER.1, true);
                    } else {
                        bogen(w, X * x + Y * 1.162, 0.408, 0.98, false);
                    }
                    if (i, x) == (0, 0.) {
                        balkon(w, 3.42);
                    } else if w.nah && !(i == 0 && x > 0.) {
                        bogen(w, X * x + Y * 3.44, 0.408, 0.95, false);
                    }
                }
                if i % 2 == 1 && w.nah {
                    // Corbels under the timber floor.
                    for j in -5..=5 {
                        w.block(0.18, Erde, WERKSTEIN * 0.85, V(j as f32 * 0.74, 5.16, 0.1), V(0.22, 0.24, 0.3));
                    }
                }
            });
            w.lokal(u.kreuz(Y) * (d / 2. - 0.14) + Y * basis, u, |w| Wand::neu(l, i + 4, false).stelle(w, i % 2 == 0, k, Putz, HONIG, true));
        }
        w.lokal(Y * basis, X, |w| {
            dach::dach(w, b, t, TRAUFE, k, Ziegel, ROT);
            if w.nah {
                for r in [-1., 1.] {
                    for z in [-1.] {
                        w.lokal(Z * z, X, |w| haus::gaube(w, b, k, r, Ziegel, ROT));
                    }
                }
            } else {
                for r in [-1., 1.] {
                    for z in [-1.] {
                        // Gables of the dormers, coarse.
                        let y = TRAUFE + b * 0.19 * k + 0.21;
                        w.lokal(V(r * b * 0.31, y, z + 1.03), -Z * r, |w| dachhaus(w, k));
                    }
                }
            }
        });
        turm::erker(w, V(2.62, 0., 3.9), 0.86, 4.6, 10.6, 3.5, DACHROT);
    });
    let wand = m.2 + t / 2. - 0.17;
    w.blaetter.push(((m + V(0., TUER.2, wand - m.2 + 0.006)).ort(), 2. * TUER.0 + 0.18, TUER.1 + TUER.0 + 0.1));
    let stufen = stufen(w, m.0, m.2 + t / 2., 3, TUER.2, 2.61);
    eingang(bau, stufen);
    laterne(w, bau, V(m.0 + 1.3, 2.86, wand + 0.44));
    let schlot = m + V(-1.28, basis + TRAUFE + k * b * 0.5 + 0.5, -1.13);
    dorf::kamin(w, bau, schlot, 0.74);
}

/// The far shape of a dormer.
fn dachhaus(w: &mut Werk, k: f32) {
    let (a, h) = (0.735, 1.228);
    w.tafel(0.671, Putz, HONIG, Y * h * 0.5, X * a, Y * h * 0.5);
    w.tafel(0.94, Glas, FENSTER, Y * 0.662 + Z * 0.032, X * 0.457, Y * 0.423);
    let first = Y * (h + 0.106 + 0.79 * 0.55 + 0.2);
    let tief = -Z * ((h + 0.7) / k);
    for r in [-1., 1.] {
        let u = V(r * 1.04, h - 0.16, 0.2);
        let q = [u, first + Z * 0.2, first + tief, u + tief];
        w.flaeche(0.85, Ziegel, dach::dachton(Ziegel, ROT), &if r > 0. { [q[3], q[2], q[1], q[0]] } else { q });
        let p = [V(r * a, 0., 0.), V(r * a, h, 0.), V(r * a, h, -h / k)];
        w.flaeche(0.67, Brett, HOLZ, &if r > 0. { [p[2], p[1], p[0]] } else { p });
    }
    w.flaeche(0.671, Putz, HONIG, &[Y * h - X * a, Y * h + X * a, first - Y * 0.15]);
}

/// A carved balcony with its door, `y` above the ground.
fn balkon(w: &mut Werk, y: f32) {
    bogen(w, Y * y, 0.46, 1.05, false);
    let (b, t) = (2.1, 0.86);
    w.block(0.42, Brett, HOLZ * 0.8, V(0., y - 0.06, t * 0.5), V(b, 0.12, t));
    for x in [-0.86, 0.86] {
        w.balken(0.4, Balken, EICHE, V(x, y - 0.95, 0.02), V(x, y - 0.12, t - 0.12), 0.17, 0.15);
    }
    w.block(0.93, Balken, HOLZ * 0.9, V(0., y + 0.84, t - 0.05), V(b + 0.06, 0.1, 0.13));
    for r in [-1., 1.] {
        w.block(0.93, Balken, HOLZ * 0.9, V(r * (b * 0.5 - 0.04), y + 0.84, t * 0.5), V(0.1, 0.1, t));
        w.block(0.925, Balken, HOLZ * 0.9, V(r * (b * 0.5 - 0.04), y + 0.4, t - 0.05), V(0.12, 0.86, 0.12));
    }
    if w.nah {
        for i in 0..9 {
            let x = (i as f32 - 4.) * 0.225;
            let c = HOLZ * w.los.zw(0.85, 1.15);
            w.block(0.927, Brett, c, V(x, y + 0.4, t - 0.05), V(0.15, 0.8, 0.045));
        }
        for r in [-1., 1.] {
            for i in 0..3 {
                w.block(0.927, Brett, HOLZ, V(r * (b * 0.5 - 0.04), y + 0.4, 0.14 + i as f32 * 0.25), V(0.045, 0.8, 0.17));
            }
        }
    } else {
        w.tafel(0.927, Brett, HOLZ, V(0., y + 0.4, t - 0.05), Y * 0.4, X * (-b * 0.5));
    }
}

/// An arched door or window in a stone frame. `h` is the height of the straight part.
pub fn bogen(w: &mut Werk, p: V, r: f32, h: f32, tuer: bool) {
    let p = p + Z * 0.016;
    let m = p + Y * h;
    let (s, c) = (Glas, FENSTER);
    w.loch(p + Z * 0.006, r, h);
    // The leaf hangs a little before the dark of the opening.
    let blatt = Z * 0.024;
    if tuer {
        fachwerk::fluegel(w, p - Z * 0.02, r, h);
    } else {
        w.tafel(0.946, s, c, p + Y * (h / 2.) + blatt, Y * (h / 2.), -X * r);
    }
    if !w.nah {
        return;
    }
    let n = if r < 0.3 {
        5
    } else if r < 0.6 {
        7
    } else {
        9
    };
    let richtung = |i| {
        let a = i as f32 / n as f32 * PI;
        X * a.cos() + Y * a.sin()
    };
    for i in 0..n {
        let a = richtung(i);
        let b = richtung(i + 1);
        if !tuer {
            w.flaeche(0.946, s, c, &[m + blatt, m + a * r + blatt, m + b * r + blatt]);
        }
        let farbe = steinton(w);
        let d = m + Z * 0.075;
        let breite = if i == n / 2 { 0.25 } else { 0.17 };
        w.flaeche(0.624, Erde, farbe, &[d + a * r, d + a * (r + breite), d + b * (r + breite), d + b * r]);
        w.flaeche(0.624, Erde, farbe * 0.75, &[d + a * (r + breite), m + a * (r + breite) - Z * 0.03, m + b * (r + breite) - Z * 0.03, d + b * (r + breite)]);
        w.flaeche(0.624, Erde, farbe * 0.75, &[d + b * r, m + b * r - Z * 0.03, m + a * r - Z * 0.03, d + a * r]);
    }
    let k = (h / 0.4).round().max(1.);
    for j in [-1., 1.] {
        for i in 0..k as i32 {
            let l = if i % 2 == 0 { 0.17 } else { 0.24 };
            let c = steinton(w);
            turm::rahmenstein(w, 0.621, c, p + V(j * (r + l * 0.5), h * (i as f32 + 0.5) / k, 0.), l, h / k - 0.015, 0.075);
        }
    }
    if !tuer {
        w.block(0.635, Erde, WERKSTEIN, p, V(r * 2. + 0.46, 0.13, 0.25));
        w.brett(0.954, HOLZ, p + Z * 0.019, m + Y * r + Z * 0.019, 0.05);
        if r > 0.25 {
            w.block(0.956, Balken, HOLZ, m + Z * 0.02, V(2. * r, 0.06, 0.051));
        }
    }
}

/// A wheel window with stone spokes, `p` in its middle.
fn rose(w: &mut Werk, p: V, r: f32) {
    let q = r * std::f32::consts::FRAC_1_SQRT_2;
    let p = p + Z * 0.016;
    w.tafel(0.94, Glas, FENSTER, p, X * q, Y * q);
    let n = if w.nah { 16 } else { 8 };
    let d = |i: usize, r: f32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        V(c, s, 0.) * r
    };
    if w.nah {
        for i in 0..4 {
            // The four segments beside the square.
            let a = |j: i32| {
                let (s, c) = (PI * (0.25 + 0.5 * i as f32 + 0.125 * j as f32)).sin_cos();
                p + V(c, s, 0.) * r
            };
            for j in 1..4 {
                w.flaeche(0.94, Glas, FENSTER, &[a(0), a(j), a(j + 1)]);
            }
        }
    }
    let z = Z * 0.09;
    let v = r + 0.22;
    for i in 0..n {
        let c = steinton(w);
        w.flaeche(0.62, Erde, c, &[p + d(i, r) + z, p + d(i, v) + z, p + d(i + 1, v) + z, p + d(i + 1, r) + z]);
        w.flaeche(0.62, Erde, c * 0.8, &[p + d(i, v) + z, p + d(i, v) - Z * 0.03, p + d(i + 1, v) - Z * 0.03, p + d(i + 1, v) + z]);
    }
    if w.nah {
        for i in 0..8 {
            w.brett(0.944, WERKSTEIN * 0.7, p + d(i * 2, 0.12) + Z * 0.02, p + d(i * 2, r) + Z * 0.02, 0.055);
        }
        w.rund(0.945, Erde, WERKSTEIN, p - Z * 0.01, p + Z * 0.075, r * 0.26);
    }
}

fn kapelle(w: &mut Werk, bau: &mut Bau, m: V) {
    let (b, t, h, k) = (4.263, 7.751, 5.08, 1.24);
    w.lokal(m, X, |w| {
        w.block(0.119, Erde, WERKSTEIN * 0.9, Y * 0.082, V(b + 0.202, 1.764, t + 0.204));
        stufen(w, 0., t / 2. + 0.102, 5, 0.954, 2.61);
        laterne(w, bau, V(1.36, 2.86, t / 2. + 0.44));
        w.block(0.225, Bruchstein, SAND * 1.12, Y * ((h + 0.95) * 0.5), V(b, h - 0.95, t));
        ecksteine(w, 0.23, b, t, 0.98, h);
        for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
            let d = if i % 2 == 0 { t } else { b };
            w.lokal(u.kreuz(Y) * (d * 0.5), u, |w| {
                if i % 2 == 0 {
                    w.flaeche(0.395, Bruchstein, SAND * 1.12, &[V(-b / 2., h, 0.), V(b / 2., h, 0.), V(0., h + b * k / 2., 0.)]);
                    if i == 0 {
                        bogen(w, Y * 0.954, 0.72, 1.5, true);
                    } else {
                        bogen(w, Y * 1.6, 0.5, 1.5, false);
                    }
                    rose(w, Y * 4.62, 0.82);
                } else {
                    for x in [-2.4, 0., 2.4] {
                        bogen(w, V(x, 1.38, 0.), 0.372, 2., false);
                    }
                    for x in [-3.6, -1.2, 1.2, 3.6] {
                        w.block(0.309, Bruchstein, SAND, V(x, 1.7, 0.), V(0.432, 3.4, 0.678));
                        let c = WERKSTEIN;
                        w.balken(0.312, Erde, c, V(x, 3.32, 0.4), V(x, 4.05, 0.), 0.12, 0.5);
                    }
                }
            });
        }
        dach::dach(w, b, t, h, k, Ziegel, ROT);
        // The bell hangs in a round turret on the ridge.
        let p = V(0., h + b * k * 0.5 - 0.55, 2.3);
        w.kranz(0.41, Balken, EICHE, p, &[(0.72, h - 0.1 - p.1), (0.72, 0.95), (0., 0.95)], if w.nah { 12 } else { 7 });
        turm::stube(w, p + Y * 0.95, 0.74, 1.05, 6, 1, BLAUHOLZ, HONIG);
        turm::kegel(w, p + Y * 2., 1.08, 2.3, Ziegel, DACHROT);
        let s = p + Y * 5.1;
        w.brett(0.996, GOLD, s - Y * 0.35, s + Y * 0.55, 0.09);
        w.block(1., Eisen, GOLD, s + Y * 0.25, V(0.56, 0.09, 0.09));
    });
}

/// Where the hall and the chapel nearly touch, the masons have walled up the gap: only a slit is left.
fn zwickel(w: &mut Werk) {
    for (z, u) in [(0.12, 1.), (-5.98, -1.)] {
        w.lokal(V(3.06, 0., z), X * u, |w| {
            let (b, h, t) = (1.04, 4.3, 0.5);
            w.block(0.224, Bruchstein, SAND * 0.97, Y * ((h - 0.8) * 0.5), V(b, h + 0.8, t));
            // Sloping slabs throw the water off to the front.
            w.balken(0.228, Erde, WERKSTEIN * 0.95, V(0., h - 0.02, t * 0.5 + 0.07), V(0., h + 0.34, -t * 0.5), 0.11, b);
            bogen(w, V(0., 1.9, t * 0.5), 0.1, 0.62, false);
        });
    }
}

/// Dressed steps before a wall at `z`, `hoch` altogether. As deep as those of the houses, so that the feet find them (`Bau::stufe`).
fn stufen(w: &mut Werk, x: f32, z: f32, n: i32, hoch: f32, breit: f32) -> [f32; 4] {
    for j in 1..=n {
        let h = hoch * j as f32 / n as f32;
        w.block(0.193, Erde, WERKSTEIN * if j % 2 == 0 { 0.9 } else { 1. }, V(x, h * 0.5 - 0.05, z + 0.277 * (n - j) as f32 + 0.138), V(breit, h + 0.1, 0.282));
    }
    [x, z, n as f32, hoch]
}

/// The door people go through, its steps, and the way from there across the yard and out of the gate.
fn eingang(bau: &mut Bau, stufen: [f32; 4]) {
    let [x, z, n, _] = stufen;
    let fuss = z + n * 0.277;
    (bau.tuer, bau.treppe) = ([x, fuss + 0.14], Some(stufen));
    bau.hof = innenhof::gang(x, fuss);
}
