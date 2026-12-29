use super::*;
use fachwerk::{TRAUFE, Wand};
pub use fahne::{langbanner, wimpel};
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
const STADEL: [f32; 2] = [-0.97, 0.87];
/// The wall walk passes behind them.
const STADELWEIT: f32 = 8.35;
const STADELMASS: [f32; 2] = [2.7, 3.];
/// The wall walk starts with this stage. It lies so far below the top of the wall and is so wide.
const GANG_AB: u8 = 2;
const GANG: (f32, f32) = (0.593, 1.144);

fn radial(a: f32) -> V {
    V(a.sin(), 0., a.cos())
}

/// The round towers in the ring wall at every stage, right and left in turns: where they stand, their size, their height, what
/// they wear and which flag they fly. One more line is one more tower: wall, walk, doors and scaffold find their way to it.
fn wandtuerme(stufe: u8) -> Vec<(V, Turm, Option<V>)> {
    let alle: &[(f32, f32, f32, f32, Kopf, Option<V>)] = match stufe {
        3 => &[(-11.42, 3.12, 1.7, 5.6, Kopf::Schlicht, None), (11.42, 3.12, 1.7, 5.6, Kopf::Schlicht, None)],
        4 => &[
            (-11.42, 3.12, 1.7, 7.2, Kopf::Stube(1.75), Some(BLAU)),
            (11.42, 3.12, 1.7, 7.2, Kopf::Stube(1.75), Some(OXID)),
            (-5.98, -10.2, 1.42, 7.1, Kopf::Schlicht, None),
            (5.98, -10.2, 1.42, 7.1, Kopf::Schlicht, None),
        ],
        _ => &[],
    };
    alle.iter().map(|&(x, z, r, h, kopf, fahne)| (V(x, 0., z), Turm { r, h, kopf, dach: r * 2.05, stoff: Ziegel, farbe: DACHROT }, fahne)).collect()
}
/// The two at the gate.
fn tortuerme(stufe: u8) -> Vec<(V, Turm)> {
    let (h, kopf, dach) = match stufe {
        2 => (4.7, Kopf::Schlicht, 2.7),
        3 => (5.5, Kopf::Stube(1.5), 3.1),
        4 => (6., Kopf::Stube(1.5), 3.1),
        _ => return vec![],
    };
    [-1., 1.].map(|r| (V(r * 2.997, 0., 11.37), Turm { r: 1.26, h, kopf, dach, stoff: Ziegel, farbe: DACHROT })).into()
}
/// The keep, once it is masonry.
fn fried(stufe: u8) -> Turm {
    let (h, kopf, dach) = match stufe {
        ..=1 => (7.9, Kopf::Stube(2.), 4.7),
        2 => (10., Kopf::Stube(2.1), 5.1),
        3 => (12.1, Kopf::Zinnen, 5.4),
        _ => (14.2, Kopf::Stube(2.4), 6.3),
    };
    Turm { r: 2.3, h, kopf, dach, stoff: Ziegel, farbe: DACHROT }
}
/// How far round the ring wall a tower reaches: the middle and half the width, as angles.
fn deckt(m: V, r: f32) -> (f32, f32) {
    let d = m.0.hypot(m.2);
    (m.0.atan2(m.2).rem_euclid(TAU), ((RING * RING + d * d - r * r) / (2. * RING * d)).clamp(-1., 1.).acos())
}
/// The stretches of wall between the towers, from one round face to the next.
fn strecken(stufe: u8) -> Vec<(f32, f32)> {
    let h = MAUER[stufe as usize];
    let mut t: Vec<_> =
        tortuerme(stufe).iter().map(|(m, t)| (*m, t.radius(h))).chain(wandtuerme(stufe).iter().map(|(m, t, _)| (*m, t.radius(h)))).map(|(m, r)| deckt(m, r)).collect();
    if t.is_empty() {
        return vec![(OFFEN, TAU - OFFEN)];
    }
    t.sort_by(|a, b| a.0.total_cmp(&b.0));
    t.windows(2).map(|p| (p[0].0 + p[0].1, p[1].0 - p[1].1)).collect()
}
/// Whether the walk has boards and a roof there: the last stage, from the front towers to those behind.
fn verdeckt(stufe: u8, (von, bis): (f32, f32)) -> bool {
    stufe == 4 && ((von + bis) * 0.5).sin().abs() > 0.8
}

/// The towers that stand out of the ring wall: middle and size on the ground.
pub fn tuerme(stufe: u8) -> Vec<([f32; 2], f32)> {
    wandtuerme(stufe.min(4)).into_iter().map(|(m, t, _)| ([m.0, m.2], t.r)).collect()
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
    }
    if stufe >= GANG_AB {
        let rand = 12.1 - GANG.1;
        let bis = treppe(MAUER[stufe as usize] - GANG.0, rand).2;
        for i in 0..4 {
            let t = (bis - 0.4) / 4.;
            alle.extend([1., -1.].map(|s| ("Treppe", radial(s * (0.4 + t * (i as f32 + 0.5))) * (rand - 0.515), s * (0.4 + t * (i as f32 + 0.5)), [t * rand, 0.93])));
        }
    }
    alle.extend(wandtuerme(stufe).into_iter().map(|(m, t, _)| ("Turm", m, 0., [t.r * 2.; 2])));
    alle
}
/// Every part has dice of its own, by number: what stays the same keeps standing when the castle grows.
fn wuerfel(w: &mut Werk, saat: u64, nr: u64) {
    w.los = Los(saat.wrapping_mul(31).wrapping_add(nr * 7907));
    w.los.zw(0., 1.);
}
/// The wooden lookout of the first castle by itself, plank for plank the one in `burg`: it goes up before anything else does.
pub fn ausguck(w: &mut Werk, bau: &mut Bau) {
    let saat = w.los.0;
    wuerfel(w, saat, 3);
    bergfried(w, bau, 0);
}
pub fn burg(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let saat = w.los.0;
    let k = w.los.zw(0.98, 1.09);
    let teil = |w: &mut Werk, nr: u64| wuerfel(w, saat, nr);
    teil(w, 1);
    ring(w, bau, stufe);
    teil(w, 2);
    tor(w, bau, stufe);
    teil(w, 3);
    bergfried(w, bau, stufe);
    teil(w, 4);
    if stufe < 2 {
        halle(w, bau, stufe);
    } else {
        palas(w, bau, PALAS, k);
        teil(w, 5);
        kapelle(w, bau, KAPELLE);
        teil(w, 9);
        zwickel(w);
    }
    for (i, (ort, t, fahne)) in wandtuerme(stufe).into_iter().enumerate() {
        teil(w, 10 + i as u64);
        w.lokal(ort, X, |w| t.baue(w));
        if let Some(c) = fahne {
            let p = ort + Y * (t.spitze() + 0.3);
            w.brett(0.93, EICHE, p, p + Y * 1.5, 0.07);
            wimpel(w, p + Y * 1.42, 1.5, c);
        }
    }
    if stufe == 4 {
        // Along the wall, so that the steps of the chapel and the stores stay free.
        for (i, (r, a)) in [-1., 1.].into_iter().zip(STADEL).enumerate() {
            teil(w, 6 + i as u64);
            w.lokal(radial(a) * STADELWEIT, V(-a.cos(), 0., a.sin()), |w| wirtschaftsbau(w, bau, r));
        }
    }
    bau.platz("tor", V(0., 0.043, 12.264), 0.);
    bau.platz("hof", V(0., 0.043, 5.14), 0.);
    teil(w, 8);
    innenhof::hof(w, bau, stufe);
}

/// Scaffolds for the masons, on the sides where neither wall, door nor stair is in the way. They climb with the masonry.
pub fn geruest(w: &mut Werk, stufe: u8) {
    let mut um = |m: V, t: Turm, winkel: &[f32]| {
        let hoch = t.traufe().0 - 1.2;
        for a in winkel {
            turm::rundum(w, m, *a, t.r, |w| kirche::ruestung(w, &|y| (y / hoch).clamp(0.02, 1.), -t.r * 0.62, t.r * 0.62, hoch, 0.42));
        }
    };
    um(FRIED, fried(stufe), &[-0.55, -1.75, -2.95]);
    // Those in the wall only from outside: the walk is behind them.
    for (m, t) in tortuerme(stufe).into_iter().chain(wandtuerme(stufe).into_iter().map(|(m, t, _)| (m, t))) {
        um(m, t, &[m.0.atan2(m.2)]);
    }
}

/// The keep: a wooden lookout first, then masonry that rises with every stage.
fn bergfried(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    if stufe == 0 {
        // The watchtower supplies local anchors.
        let plaetze = bau.plaetze.len();
        w.lokal(FRIED, X, |w| land::turm(w, bau, false));
        bau.plaetze.truncate(plaetze);
        let licht = bau.lichter.last_mut().unwrap();
        licht[0] += FRIED.0;
        licht[2] += FRIED.2;
        return;
    }
    let t = fried(stufe);
    let h = t.h;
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
            // A stair turret climbs the last storeys on the outside and comes out above the eaves.
            let d = kreis(2.6) * (t.radius(12.) + 0.42);
            turm::erker(w, d, 0.8, 12., t.traufe().0 + 1.05, 2.7, DACHROT);
        }
        let mast = Y * (t.spitze() + 0.35);
        w.brett(0.932, GOLD * 0.7, mast, mast + Y * 1.8, 0.085);
        fahne::banner(w, mast + Y * 1.75);
    });
}

/// A stone buttress against the outside of the ring wall: two steps, each under sloping slabs that shed the rain.
pub fn strebe(w: &mut Werk, f: f32, a: f32, r: f32, h: f32) {
    turm::rundum(w, X * 0., a, r, |w| {
        let b = 0.4;
        // From, to, how far out below and above, and how far out the next one starts.
        for (u, o, t0, t, t1) in [(-0.8, h * 0.5, 0.64, 0.54, 0.3), (h * 0.5, h - 0.24, 0.32, 0.3, 0.02)] {
            let dach = (t - t1) * 0.95;
            w.flaeche(f, Bruchstein, SAND * 0.96, &[V(-b, u, t0), V(b, u, t0), V(b, o, t), V(-b, o, t)]);
            for s in [-1f32, 1.] {
                let q = [V(s * b, u, t0), V(s * b, u, -0.1), V(s * b, o + dach, -0.1), V(s * b, o + dach, t1), V(s * b, o, t)];
                let mut q = q.to_vec();
                if s < 0. {
                    q.reverse();
                }
                w.flaeche(f, Bruchstein, SAND * 0.88, &q);
            }
            if !w.nah {
                w.flaeche(f, Erde, WERKSTEIN * 0.95, &[V(-b, o, t), V(b, o, t), V(b, o + dach, t1), V(-b, o + dach, t1)]);
                continue;
            }
            let n = ((o - u.max(0.)) / 0.33).round().max(1.) as i32;
            let hoch = (o - u.max(0.)) / n as f32;
            for i in 0..n {
                for s in [-1., 1.] {
                    let lang = if i % 2 == 0 { 0.32 } else { 0.21 };
                    let c = steinton(w);
                    let y = u.max(0.) + (i as f32 + 0.5) * hoch;
                    let z = t0 + (t - t0) * (y - u) / (o - u);
                    // Round the corner, so that it is one stone from both sides: only the faces one sees.
                    let (x, tief, u, o) = (b + 0.02, z - 0.2, y - hoch * 0.5 + 0.01, y + hoch * 0.5 - 0.01);
                    let p = |x: f32, y, z| V(s * x, y, z);
                    let mut seiten = [
                        [p(x - lang, u, z + 0.025), p(x, u, z + 0.025), p(x, o, z + 0.025), p(x - lang, o, z + 0.025)],
                        [p(x, u, z + 0.025), p(x, u, tief), p(x, o, tief), p(x, o, z + 0.025)],
                        [p(x - lang, o, z + 0.025), p(x, o, z + 0.025), p(x, o, tief), p(x - lang, o, tief)],
                    ];
                    for q in &mut seiten {
                        if s < 0. {
                            q.reverse();
                        }
                        w.flaeche(f + 0.001, Erde, c, q);
                    }
                }
            }
            for s in [-0.5, 0.5] {
                let c = steinton(w);
                let (vorn, hinten) = (V(s * b, o + 0.02, t + 0.07), V(s * b, o + dach + 0.05, t1 - 0.02));
                w.balken(f + 0.002, Erde, c, vorn, hinten, 0.09, b + 0.04);
            }
        }
    });
}

fn ring(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let r = RING;
    let n = if w.nah { 60 } else { 30 };
    let h = MAUER[stufe as usize];
    let spanne = TAU - 2. * OFFEN;
    innenhof::boden(w, r, stufe);
    if stufe == 0 {
        return palisade(w, h);
    }
    // The far shape also casts the shadow: its longer chords have to stay inside the near one, or the wall is striped by its own shade.
    let (innen, aussen) = if w.nah { (r - 0.412, r + 0.412) } else { (r - 0.33, r + 0.38) };
    let mauer = |w: &mut Werk, f: (f32, f32), s, c, profil: &[(f32, f32)], n| ringwand(w, f, s, c, X * 0., profil, OFFEN, TAU - OFFEN, n);
    // Two layers of masonry that the next stage finds in place, and what comes on top.
    let mut profil = vec![(aussen + 0.1, -0.8), (aussen + 0.08, 0.35), (aussen, 0.6)];
    if h > 1.7 {
        profil.push((aussen, 1.6));
    }
    profil.push((aussen, h));
    mauer(w, (0.08, 0.15), Bruchstein, SAND, &profil, n);
    mauer(w, (0.15, 0.15), Bruchstein, SAND * 0.95, &[(innen, h), (innen, -0.3)], n);
    turm::buckel_offen(w, 0.152, X * 0., |y| if y < 0.6 { aussen + 0.05 } else { aussen }, 0.2, h - 0.3, (h * 34.) as usize, OFFEN + 0.03);
    // The ends beside the gate.
    for s in [-1., 1.] {
        let d = radial(s * OFFEN);
        let p = [d * innen - Y * 0.8, d * (aussen + 0.1) - Y * 0.8, d * aussen + Y * h, d * innen + Y * h];
        w.flaeche(0.15, Bruchstein, SAND * 0.9, &if s > 0. { [p[1], p[0], p[3], p[2]] } else { p });
    }
    let felder = strecken(stufe);
    // Clear of the towers, or so far inside one that nobody sees it (below zero).
    let frei = |a: f32, luft: f32| felder.iter().any(|&(v, b)| a > v + luft / r && a < b - luft / r);
    for &(von, bis) in &felder {
        let k = ((bis - von) * r / 4.5).round() as i32;
        for i in 1..=k {
            strebe(w, 0.156, von + (bis - von) * i as f32 / (k + 1) as f32, aussen - 0.01, h - 0.4);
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
            if !frei(a, -0.45) {
                continue;
            }
            let b = spanne * aussen / k as f32;
            // Every arch is cut from a slab of its own.
            let stein = WERKSTEIN * w.los.zw(0.8, 0.95);
            turm::rundum(w, X * 0., a, aussen, |w| {
                w.seiten(0.158, Erde, c, V(-b * 0.5, h - 0.34, 0.07), V(0.16, 0.2, 0.2), &[Z, X, -X, -Y]);
                for j in 0..3 {
                    let p = |j: i32| {
                        let (s, c) = (PI * j as f32 / 3.).sin_cos();
                        V(c * (b * 0.5 - 0.08), h - 0.28 + s * 0.2, 0.16)
                    };
                    let (u, o) = (p(j), p(j + 1));
                    w.flaeche(0.16, Erde, stein, &[u, V(u.0, h, 0.165), V(o.0, h, 0.165), o]);
                    w.flaeche(0.16, Erde, stein * 0.55, &[u, o, o - Z * 0.17, u - Z * 0.17]);
                }
                w.tafel(0.16, Erde, stein, V(-b * 0.5, h - 0.13, 0.163), X * 0.081, Y * 0.13);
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
    // Merlons from tower to tower, half a gap at either end.
    for &(von, bis) in felder.iter().filter(|f| !verdeckt(stufe, **f)) {
        let k = ((bis - von) * r / 1.17).round().max(1.);
        for i in 0..k as i32 {
            let c = steinton(w);
            turm::rundum(w, X * 0., von + (bis - von) * (i as f32 + 0.5) / k, vor - 0.25, |w| {
                let schmal = if w.nah { 0. } else { 0.03 };
                let (m, d) = (Y * (h + 0.53), V(0.72 - schmal, 0.48, 0.49 - schmal));
                w.seiten(0.179, Bruchstein, SAND, m, d, &[Z, X, -Z, -X, Y][..if w.nah { 4 } else { 5 }]);
                if w.nah {
                    w.block(0.182, Erde, c, Y * (h + 0.81), V(0.82, 0.11, 0.6));
                }
            });
        }
    }
    if stufe < GANG_AB {
        return;
    }
    wehrgang(w, h, innen, n, spanne, &frei);
    // Whoever goes round goes through the towers.
    let y = h - GANG.0;
    let gang = innen - GANG.1 * 0.5;
    let tueren = tortuerme(stufe).into_iter().map(|(m, t)| (m, t, [m.0.signum(); 2]));
    for (m, t, seiten) in tueren.chain(wandtuerme(stufe).into_iter().map(|(m, t, _)| (m, t, [-1., 1.]))) {
        let (a, breit) = deckt(m, t.radius(y + 0.8));
        let am_tor = seiten[0] == seiten[1];
        for s in if am_tor { &seiten[..1] } else { &seiten[..] } {
            let d = radial(a + s * breit) * gang - m;
            turm::rundum(w, m, d.0.atan2(d.2), t.radius(y + 0.8) - 0.01, |w| {
                bogen(w, Y * (y + 0.02), 0.36, 1.32, true);
                // A lantern for the watch where the stairs come up, above the breastwork, so that one sees it from the village too.
                if am_tor {
                    let p = V(-s * 0.6, y + 1.72, 0.26);
                    dorf::lampe(w, bau, p);
                    let quer = Y.kreuz(d.eins());
                    // `lampe` knows its own frame only.
                    *bau.lichter.last_mut().unwrap() = (m + d.eins() * (t.radius(y) + 0.3) + quer * p.0 + Y * p.1).ort();
                }
            });
        }
    }
    for f in felder.iter().filter(|f| verdeckt(stufe, **f)) {
        hurdendach(w, h, innen, vor, f.0 - 0.02, f.1 + 0.02);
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

/// The stairs to a walk so high whose edge lies there: how many steps, how far apart as an angle, and where the last one arrives.
fn treppe(y: f32, rand: f32) -> (f32, f32, f32) {
    let stufen = (y / 0.205).ceil();
    let schritt = 0.225 / (rand - 0.5);
    (stufen, schritt, 0.4 + stufen * schritt)
}
/// The wooden walk along the inside of the wall, and the stairs up to it on both sides of the gate.
fn wehrgang(w: &mut Werk, h: f32, innen: f32, n: usize, spanne: f32, frei: &dyn Fn(f32, f32) -> bool) {
    let y = h - GANG.0;
    let rand = innen - GANG.1;
    let band = |w: &mut Werk, f, s, c, profil: &[(f32, f32)]| ringwand(w, (f, f), s, c, X * 0., profil, OFFEN, TAU - OFFEN, n);
    band(w, 0.37, Balken, HOLZ * 0.8, &[(innen, y), (rand, y), (rand, y - 0.14), (innen, y - 0.14)]);
    // The bays of the railing in which a stair arrives.
    let (stufen, schritt, oben) = treppe(y, rand);
    let feld = ((oben - OFFEN) / spanne * n as f32).ceil() as usize;
    for s in [1., -1.] {
        aufgang(w, y, rand, stufen as i32, |i| s * (oben - (stufen - i) * schritt));
    }
    if !w.nah {
        return;
    }
    for j in 0..n {
        let a = OFFEN + spanne * (j as f32 + 0.5) / n as f32;
        let winkel = |j: usize| OFFEN + spanne * j as f32 / n as f32;
        let c = HOLZ * w.los.zw(0.62, 0.86);
        let bretter: [V; 3] = std::array::from_fn(|_| HOLZ * w.los.zw(0.66, 1.05));
        if !frei(a, -0.6) {
            continue;
        }
        // Boards lie across, one shade each.
        for (i, c) in bretter.into_iter().enumerate() {
            let t = |k: usize| radial(OFFEN + spanne * (j as f32 + (i + k) as f32 / 3.) / n as f32);
            let (u, v) = (t(0), t(1));
            w.flaeche(0.372, Brett, c, &[u * rand + Y * (y + 0.012), u * innen + Y * (y + 0.012), v * innen + Y * (y + 0.012), v * rand + Y * (y + 0.012)]);
        }
        let m = radial(a);
        if j % 2 == 0 {
            w.brett(0.338, EICHE, m * innen + Y * (y - 1.05), m * (rand + 0.07) + Y * (y - 0.04), 0.15);
        }
        let (hier, da) = (radial(winkel(j)), radial(winkel(j + 1)));
        let pfosten = rand + 0.042;
        w.pfahl(0.405, hier * pfosten + Y * (y - 0.05), 0.995, 0.106);
        if j == feld || j == n - 1 - feld {
            continue;
        }
        for q in [0.89, 0.46] {
            w.brett(0.411, c, hier * (pfosten + 0.012) + Y * (y + q), da * (pfosten + 0.012) + Y * (y + q), 0.085);
        }
    }
}

/// A flight of stairs along the edge of the walk, up to `y`. `ort` gives the angle after so many steps.
fn aufgang(w: &mut Werk, y: f32, rand: f32, n: i32, ort: impl Fn(f32) -> f32) {
    let (innen, aussen) = (rand - 0.98, rand - 0.05);
    let hoch = |i: f32| y * i / n as f32;
    let p = |i: f32, r: f32, dy: f32| radial(ort(i)) * r + Y * (hoch(i) + dy);
    for r in [innen + 0.05, aussen - 0.05] {
        let k = if w.nah { 4 } else { 1 };
        for i in 0..k {
            let t = |i: i32| n as f32 * i as f32 / k as f32;
            w.balken(0.375, Balken, EICHE, p(t(i), r, -0.16), p(t(i + 1), r, -0.16), 0.24, 0.08);
        }
    }
    if !w.nah {
        for r in [1., -1.] {
            let q = [p(0., innen, 0.), p(0., aussen, 0.), p(n as f32, aussen, 0.), p(n as f32, innen, 0.)];
            w.flaeche(0.38, Brett, HOLZ * 0.85, &if (r > 0.) == (ort(1.).sin() > 0.) { q } else { [q[3], q[2], q[1], q[0]] });
        }
        return;
    }
    for i in 1..=n {
        let c = HOLZ * w.los.zw(0.72, 1.05);
        turm::rundum(w, X * 0., ort(i as f32 - 0.5), (innen + aussen) * 0.5, |w| w.block(0.38, Brett, c, Y * (hoch(i as f32) - 0.03), V(0.27, 0.06, aussen - innen - 0.02)));
    }
    // Two legs under the upper half, and a handrail towards the yard.
    for t in [0.55, 0.96] {
        let i = n as f32 * t;
        let fuss = radial(ort(i)) * (innen + 0.05);
        w.brett(0.374, EICHE, fuss - Y * 0.2, fuss + Y * (hoch(i) - 0.2), 0.13);
    }
    let k = 4;
    let gelaender = |i: i32, dy: f32| p((n as f32 - 0.4) * i as f32 / k as f32 + 0.3, innen + 0.05, dy);
    for i in 0..=k {
        w.brett(0.406, EICHE, gelaender(i, -0.1), gelaender(i, 0.93), 0.09);
        if i < k {
            w.brett(0.412, HOLZ * 0.8, gelaender(i, 0.9), gelaender(i + 1, 0.9), 0.08);
            w.brett(0.412, HOLZ * 0.72, gelaender(i, 0.48), gelaender(i + 1, 0.48), 0.07);
        }
    }
}

/// Boards and a tiled roof over a stretch of the walk.
fn hurdendach(w: &mut Werk, h: f32, innen: f32, vor: f32, von: f32, bis: f32) {
    let (traufe, first) = (h + 1.62, h + 2.62);
    let n = if w.nah { 7 } else { 5 };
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
        turm::haut(w, (0.73, 0.88), Ziegel, DACHROT, X * 0., &|t| kurve(r, t), von - ueber, bis + ueber, 0.47);
        // The underside, seen from the yard.
        let mut p: Vec<_> = [1., 0.6, 0.3, 0.].iter().map(|&t| kurve(r, t)).map(|(r, y)| (r, y - 0.05)).collect();
        if r < 12. {
            p.reverse();
        }
        ringwand(w, (0.527, 0.527), Brett, EICHE, X * 0., &p, von - ueber, bis + ueber, n);
    }
    let k = if w.nah { 12 } else { 4 };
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
    bogenwand(w, f, r, kampf, b, h, z0, z1, [true; 2]);
}
/// The same with dressed stones round the opening only where `zier` says so, in front and behind.
#[allow(clippy::too_many_arguments)]
pub fn bogenwand(w: &mut Werk, f: f32, r: f32, kampf: f32, b: f32, h: f32, z0: f32, z1: f32, zier: [bool; 2]) {
    let n = if w.nah { 14 } else { 6 };
    let p = |i: i32| {
        let (s, c) = (PI * i as f32 / n as f32).sin_cos();
        V(c * r, kampf + s * r, 0.)
    };
    for ((z, s), zier) in [(z1, 1.), (z0, -1.)].into_iter().zip(zier) {
        w.lokal(Z * z, X * s, |w| {
            let zier = zier && w.nah;
            for i in 0..n {
                let (u, v) = (p(i), p(i + 1));
                w.flaeche(f, Bruchstein, SAND, &[u, V(u.0, h, 0.), V(v.0, h, 0.), v]);
                if zier {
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
                if zier {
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
        w.block(f, Balken, HOLZ * 0.95, V(x, (y + 0.12 + oben) * 0.5, z), V(0.11, oben - y - 0.12, 0.11));
        if w.nah {
            w.kranz(f + 0.002, Eisen, METALL * 1.6, V(x, y + 0.13, z), &[(0., -0.13), (0.07, 0.02), (0.07, 0.1)], 4);
        }
    }
    for t in [0.32, 0.72] {
        let h = y + 0.1 + (kampf + r - y) * t;
        let b = (r * r - (h - kampf).max(0.).powi(2)).max(0.).sqrt();
        // A nail through every crossing.
        for i in if w.nah { 0..n } else { 0..0 } {
            let x = r * 1.86 * ((i as f32 + 0.5) / n as f32 - 0.5);
            if x.abs() < b {
                w.seiten(f + 0.003, Eisen, METALL * 2.4, V(x, h, z), V(0.05, 0.05, 0.155), &[Z, -Z, X, -X]);
            }
        }
        w.block(f + 0.001, Balken, HOLZ * 0.86, V(0., h, z), V(b * 1.96, 0.1, 0.13));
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
        let los = w.los.0;
        for (m, t) in tortuerme(stufe) {
            let r = m.0.signum();
            w.lokal(m, X, |w| {
                t.baue(w);
                bogen(w, V(0., t.h - 2.1, t.radius(t.h - 1.7) - 0.01), 0.17, 0.72, false);
            });
            if stufe >= 3 {
                let p = m + Y * (t.spitze() + 0.3);
                w.pfahl(0.963, p, 1.4, 0.07);
                wimpel(w, p + Y * 1.33, 1.4, if r < 0. { OXID } else { BLAU });
                langbanner(w, m + V(0., 3.62, t.radius(2.) + 0.03), 0.82, 1.9, if r < 0. { BLAU } else { OXID });
            }
        }
        // The room over the gate stays while the towers beside it grow.
        w.los = Los(los ^ 0x5eed);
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
    let Farben { laden, putz, dach: (stoff, farbe), .. } = w.farben;
    let feld = b / 5.;
    for s in [1., -1.] {
        w.lokal(m + Z * (s * t * 0.5), X * s, |w| {
            w.tafel(0.6, Putz, putz, Y * (h * 0.5), X * (b * 0.5), Y * (h * 0.5));
            for (u, o) in [(0., 0.18), (h - 0.16, h)] {
                w.block(if u == 0. { 0.43 } else { 0.445 }, Balken, EICHE, Y * ((u + o) * 0.5) + Z * 0.02, V(b, o - u, 0.2));
            }
            for i in -2..=2 {
                w.block(0.437, Balken, EICHE, V(i as f32 * feld, h * 0.5, 0.02), V(0.16, h - 0.3, 0.17));
            }
            for i in [-1.5f32, -0.5, 0.5, 1.5] {
                let x = i * feld;
                if i.abs() < 1. {
                    turm::fenster(w, V(x, 0.46, 0.01), feld * 0.56, 0.88, laden);
                } else {
                    w.balken(0.459, Balken, EICHE, V(x - i.signum() * feld * 0.4, 0.2, 0.02), V(x + i.signum() * feld * 0.4, h - 0.18, 0.02), 0.13, 0.13);
                }
            }
        });
    }
    w.lokal(m, Z, |w| {
        w.block(0.446, Balken, EICHE, Y * (h - 0.08), V(t, 0.16, 0.2));
        w.pfahl(0.448, Y * h, t * 0.51, 0.15);
        dach::dach(w, t, lang, h, 1.02, stoff, farbe);
    });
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
    let (deckung, farbe) = if stufe == 0 { (Stroh, reet::REET * 0.95) } else { (Ziegel, ROT) };
    let schlot = V(-0.879, TRAUFE + k * b * 0.5 + 0.625, -1.814);
    w.lokal(m + Y * hoch, X, |w| dach::dach(w, b, t, TRAUFE, k, deckung, farbe).kragen(w, schlot, 0.6, deckung));
    dorf::kamin(w, bau, m + Y * hoch + schlot, 0.6);
    let x = m.0 + Wand::neu(b, 0, true).tuer().unwrap();
    let stufen = stufen(w, x, m.2 + t / 2., if stufe == 0 { 3 } else { 7 }, fachwerk::UNTEN + hoch, 1.42);
    eingang(bau, stufen);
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

/// The door of the lord's hall: half its width, how high it goes straight up, and its sill.
const TUER: (f32, f32, f32) = (0.875, 1.6, 0.53);
/// The lord's hall: two floors of stone, timber above, a turret on its corner.
fn palas(w: &mut Werk, bau: &mut Bau, m: V, k: f32) {
    let (b, t) = (6.61, 8.35);
    let basis = 5.015;
    let schlot = V(-1.28, TRAUFE + k * b * 0.5 + 0.5, -1.13);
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
            dach::dach(w, b, t, TRAUFE, k, Ziegel, ROT).kragen(w, schlot, 0.74, Ziegel);
            if w.nah {
                for r in [-1., 1.] {
                    for z in [-1.] {
                        w.lokal(Z * z, X, |w| haus::gaube(w, b, k, r, Ziegel, ROT, 1.03));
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
    dorf::kamin(w, bau, m + Y * basis + schlot, 0.74);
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
/// The stones round an opening, `n` of them in the arch.
pub fn laibung(w: &mut Werk, p: V, r: f32, h: f32, n: i32) {
    let m = p + Y * h;
    let richtung = |i| {
        let a = i as f32 / n as f32 * PI;
        X * a.cos() + Y * a.sin()
    };
    for i in 0..n {
        let a = richtung(i);
        let b = richtung(i + 1);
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
        // The grain of the boards has dice of its own, the house around stays as it is.
        let los = w.los;
        fachwerk::fluegel(w, p - Z * 0.02, r, h);
        w.los = los;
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
        if !tuer {
            w.flaeche(0.946, s, c, &[m + blatt, m + richtung(i) * r + blatt, m + richtung(i + 1) * r + blatt]);
        }
    }
    laibung(w, p, r, h, n);
    if !tuer {
        w.seiten(0.635, Erde, WERKSTEIN, p, V(r * 2. + 0.46, 0.13, 0.25), &[Z, X, -X, Y, -Y]);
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
pub(super) fn stufen(w: &mut Werk, x: f32, z: f32, n: i32, hoch: f32, breit: f32) -> [f32; 4] {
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
