//! The five plans. Each keeps the way from the gate to the middle of the yard free, 3 metres wide.
use super::*;
use fachwerk::{TRAUFE, Wand};
use turm::Kopf;

const STROHDACH: (Stoff, V) = (Stroh, reet::REET);
/// Boards of barns and sheds, greyer than those of a house.
const SCHEUNE: (Stoff, V) = (Brett, V(0.74, 0.4, 0.19));

/// What lies about in every yard, where there is room for it: along the wall and looking inwards.
fn kram(w: &mut Werk, b: &mut Bauherr, orte: &[[f32; 2]]) {
    let ab = b.zw(0., 5.99) as usize;
    for (i, &[x, z]) in orte.iter().enumerate() {
        let p = V(x, 0., z);
        let blick = (-x).atan2(-z);
        w.los = Los(b.von.saat.wrapping_mul(33).wrapping_add(i as u64 * 6271));
        w.los.zw(0., 1.);
        // Soldiers practise where others grow herbs.
        let was = match b.von.gemuet {
            Gemuet::Wehrhaft if i == 0 => 6,
            Gemuet::Wehrhaft if i == 1 => 7,
            Gemuet::Ruhig if i == 0 => 5,
            _ => (ab + i) % 6,
        };
        natur(w, |w| {
            stelle(w, p, blick, |w| match was {
                0 => heu::haufen(w, X * 0., 0.933, 1),
                1 => innenhof::faesser(w),
                2 => innenhof::brennholz(w),
                3 => zier::wagen(w, None, Zier::Handkarren, 0),
                4 => innenhof::heu(w),
                5 => innenhof::beet(w, 0),
                6 => innenhof::waffen(w, 0),
                _ => innenhof::puppe(w),
            })
        });
    }
}
fn brunnen(w: &mut Werk, b: &Bauherr, x: f32, z: f32) {
    natur(w, |w| stelle(w, V(x, 0., z), 0., |w| innenhof::brunnen(w, b.stufe)));
}

/// A mound beside the yard. First a watchtower of boards stands on it, then one of stone; the lord lives in the hall below.
pub fn turmhuegel(w: &mut Werk, bau: &mut Bau, mut b: Bauherr) {
    let s = b.hand;
    let rand = Umriss::rund(12., 2., 2., 22);
    boden(w, &rand, Z * 1.5);
    wehr(w, &rand, b.stufe, [0., 0., 2.4, 3.3][b.stufe as usize] * b.hoch());
    tor(w, bau, &b, 11.7);
    let hoch = b.zw(3.1, 3.9);
    let m = V(s * 3.7, 0., -4.7);
    let oben = 3.35;
    huegel(w, m, 6.1, oben, hoch);
    let kuppe = m + Y * hoch;
    // A ring of its own on the mound, open where the steps arrive.
    let zu = V(-s * 0.72, 0., 0.69).eins();
    let a = zu.0.atan2(zu.2);
    w.lokal(kuppe, Y.kreuz(zu), |w| {
        let kranz = Umriss::rund(oben - 0.25, 2., 0.85, 11);
        match b.stufe {
            0 => wehr(w, &kranz, 0, 0.),
            1 | 2 => pfaehle(w, &kranz, 1.5),
            _ => wehr(w, &kranz, 2, 1.5),
        }
    });
    stiege(w, m + kreis(a) * 7.1 + Y * HOF, kuppe + kreis(a) * (oben - 0.45), 1.3);
    let (mass, h) = (b.zw(3., 3.4), b.zw(0.92, 1.1) * b.hoch());
    let turm = match b.stufe {
        0 => Vierkant { b: mass, t: mass, h: 4.4 * h, haube: Haube::Zelt(2.6), holz: true },
        1 => Vierkant { b: mass, t: mass, h: 4.6 * h, haube: Haube::Stube(1.9, 3.2), holz: true },
        2 => Vierkant { b: mass, t: mass, h: 6.4 * h, haube: Haube::Stube(1.9, 3.6), holz: false },
        _ => Vierkant { b: mass + 0.4, t: mass + 0.4, h: 9.2 * h, haube: if b.zw(0., 1.) < 0.4 { Haube::Zinnen } else { Haube::Stube(2., 4.4) }, holz: false },
    };
    w.lokal(kuppe, Y.kreuz(zu), |w| turm.baue(w));
    b.fahne(w, kuppe + Y * turm.spitze());
    // The hall along the wall on the other side.
    let halle = Haus {
        zwei: b.stufe == 3,
        keller: if b.stufe == 2 { 0.7 } else { 0. },
        wand: if b.stufe == 0 { SCHEUNE } else { (Putz, w.farben.putz) },
        dach: if b.stufe < 2 { STROHDACH } else { w.farben.dach },
        k: b.zw(1., 1.18),
        ..Haus::neu(5., b.zw(7., 7.8))
    };
    stelle(w, V(-s * 6.4, -HOF, -1.9), s * 0.55, |w| halle.baue(w, bau));
    // A barn at the foot of the mound once there is something to store.
    if b.stufe >= 1 {
        let scheune = Haus { wand: SCHEUNE, dach: STROHDACH, schlot: false, k: 1.0, ..Haus::neu(4.2, 5.) };
        stelle(w, V(s * 7.6, -HOF, 3.9), -s * 1.35, |w| scheune.baue(w, bau));
    }
    brunnen(w, &b, -s * 3.1, 6.6);
    kram(w, &mut b, &[[-s * 7.4, 5.6], [s * 3.9, 8.8], [-s * 5.2, -8.9]]);
}

/// Houses in a ring under one roof. It starts at the back and closes towards the gate, a round keep rises in the middle.
pub fn rundling(w: &mut Werk, bau: &mut Bau, mut b: Bauherr) {
    let s = b.hand;
    let (aussen, innen) = (11.7, b.zw(7.2, 7.7));
    let rand = Umriss::rund(aussen, 2., 2., 24);
    boden(w, &rand, Z * 3.2);
    let hoch = [0., 0., 2.9, 3.7][b.stufe as usize] * b.hoch();
    wehr(w, &rand, b.stufe, hoch);
    tor(w, bau, &b, 11.3);
    // Bays of the ring, one has an eleventh of it. The gate has the first and the last half.
    let n = 11;
    let feld = TAU / n as f32;
    let (von, bis) = [(4, 8), (3, 9), (2, 10), (1, 11)][b.stufe as usize];
    let winkel = |i: i32| PI / n as f32 + feld * (i - 1) as f32;
    let traufe = TRAUFE + if b.stufe == 3 { 0.75 } else { 0. };
    let sohle = traufe - TRAUFE;
    let ziegel = if b.stufe == 0 { STROHDACH } else { w.farben.dach };
    let laden = w.farben.laden;
    let putz = w.farben.putz;
    let hinten = aussen - 0.55;
    for i in von..bis {
        let a = (winkel(i) + winkel(i + 1)) * 0.5;
        let sehne = 2. * innen * (feld * 0.5).tan();
        // Its front looks into the yard.
        w.lokal(kreis(a) * innen, Y.kreuz(kreis(a + PI)), |w| {
            w.block(0.09, Bruchstein, SAND, Y * ((sohle + 0.46 - 0.8) * 0.5) - Z * 0.16, V(sehne + 0.1, 1.26 + sohle, 0.34));
            let tuer = (i - von) % 3 == 1;
            let wand = Wand::neu(sehne, if tuer { 0 } else { 1 }, i % 2 == 0).laden(laden);
            let (stoff, c) = if b.stufe == 0 || (i + 1) % 4 == 0 { SCHEUNE } else { (Putz, putz) };
            w.lokal(Z * -0.14 + Y * sohle, X, |w| wand.stelle(w, false, 1., stoff, c, false));
            if tuer {
                let x = wand.tuer().unwrap_or(0.);
                burg::stufen(w, x, 0., 3 + (sohle / 0.22) as i32, fachwerk::UNTEN + sohle, 1.4);
                if bau.lichter.len() < 6 {
                    licht(w, bau, V(x - 1., sohle + 2.4, 0.42));
                }
            }
        });
        // The back of it is the wall, or boards while there is none.
        if b.stufe < 2 {
            let l = 2. * hinten * (feld * 0.5).tan();
            w.lokal(kreis(a) * hinten, Y.kreuz(kreis(a)), |w| {
                w.block(0.09, Bruchstein, SAND, Y * -0.17, V(l + 0.1, 1.26, 0.3));
                land::schalung(w, Y * 0.44, X, l, traufe - 0.44);
            });
        }
    }
    let (a0, a1) = (winkel(von), winkel(bis));
    let mitte = (innen + hinten) * 0.5;
    let first = traufe + (hinten - innen) * 0.5 * b.zw(1.05, 1.2);
    let (rein, raus) = (innen - 0.6, hinten + if b.stufe < 2 { 0.6 } else { 0.05 });
    let kurve = |r: f32, t: f32| {
        let (o, u) = turm::schwung(t);
        (mitte + (r - mitte) * o, traufe - 0.12 + (first + 0.3 - traufe) * u)
    };
    // Straw is laid like shingles here, only softer in colour.
    let (stoff, ton) = if ziegel.0 == Stroh { (Schindel, V(0.72, 0.42, 0.17)) } else { (ziegel.0, dach::dachton(ziegel.0, ziegel.1)) };
    for r in [raus, rein] {
        turm::haut(w, (0.73, 0.88), stoff, ton, X * 0., &|t| kurve(r, t), a0 - 0.03, a1 + 0.03, if stoff == Ziegel { 0.52 } else { 0.58 });
        let mut p: Vec<_> = [1., 0.6, 0.3, 0.].iter().map(|&t| kurve(r, t)).map(|(r, y)| (r, y - 0.06)).collect();
        if r < mitte {
            p.reverse();
        }
        turm::ringwand(w, (0.527, 0.527), Brett, EICHE, X * 0., &p, a0 - 0.03, a1 + 0.03, if w.nah { 26 } else { 12 });
    }
    let k = if w.nah { 44 } else { 12 };
    for i in 0..k {
        let d = |i: i32| kreis(a0 - 0.03 + (a1 - a0 + 0.06) * i as f32 / k as f32) * mitte + Y * (first + 0.2);
        let c = ton * w.los.zw(0.95, 1.25);
        w.rund(0.9, stoff, c, d(i), d(i + 1), 0.15);
    }
    // Both ends are closed with a gable of boards.
    for (a, s) in [(a0, 1.), (a1, -1.)] {
        let ecke = |r: f32, t: f32| {
            let (r, y) = kurve(r, t);
            kreis(a) * r + Y * (y - 0.04)
        };
        let mut p = vec![kreis(a) * innen, kreis(a) * innen + Y * (traufe - 0.05)];
        p.extend([0.3, 0.6, 1.].map(|t| ecke(rein, t)));
        p.extend([0.6, 0.3].map(|t| ecke(raus, t)));
        p.extend([kreis(a) * hinten + Y * (traufe - 0.05), kreis(a) * hinten]);
        let mut q = p.clone();
        q.reverse();
        let (vorn, dahinter) = if s > 0. { (p, q) } else { (q, p) };
        // As a fan from the foot its middle has to be seen from there.
        for (q, c) in [(vorn, SCHEUNE.1), (dahinter, SCHEUNE.1 * 0.6)] {
            w.flaeche(0.64, Brett, c, &q);
        }
    }
    for i in [von + 1, bis - 2] {
        let a = winkel(i) + feld * 0.3;
        let p = kreis(a) * (mitte - 0.5) + Y * (first + 0.15);
        dorf::kamin(w, bau, p, 0.62);
        w.block(0.92, Eisen, BLEI, p - Y * 0.42, V(0.82, 0.1, 0.82));
    }
    // The keep in the middle.
    let m = V(s * 0.6, 0., -1.9);
    let h = b.zw(0.94, 1.1) * b.hoch();
    let spitze = match b.stufe {
        0 => {
            let t = Vierkant { b: 3., t: 3., h: 5.2 * h, haube: Haube::Stube(1.7, 2.6), holz: true };
            w.lokal(m, X, |w| t.baue(w));
            m + Y * t.spitze()
        }
        1 => rundturm(w, m, 2., 6.4 * h, Kopf::Schlicht, 3.8),
        2 => rundturm(w, m, 2.2, 9.2 * h, Kopf::Stube(1.9), 4.6),
        _ => rundturm(w, m, 2.4, 12.2 * h, if b.zw(0., 1.) < 0.5 { Kopf::Zinnen } else { Kopf::Stube(2.1) }, 5.2),
    };
    if b.stufe > 0 {
        turm::rundum(w, m, 0.3, 2.1, |w| burg::bogen(w, Y * 0.12, 0.5, 1.72, true));
    }
    b.fahne(w, spitze);
    brunnen(w, &b, -s * 3.9, 2.6);
    if b.stufe < 2 {
        kram(w, &mut b, &[[s * 8., 6.2], [-s * 7.6, 6.8]]);
    } else {
        kram(w, &mut b, &[[s * 4.4, 2.3]]);
    }
}

/// A square of stone in its own pond: a house across the back, a tower at the corner, and planks to the bank.
pub fn wasserburg(w: &mut Werk, bau: &mut Bau, mut b: Bauherr) {
    let s = b.hand;
    let a = 8.1;
    let n = if w.nah { 40 } else { 24 };
    graben(w, &Umriss::rund(a - 0.3, 12., 0., n), &Umriss::rund(12.35, 4., 0., n));
    let insel = Umriss::neu(&[[1.6, a], [a, a], [a, 0.], [a, -a], [0., -a], [-a, -a], [-a, 0.], [-a, a], [-1.6, a]]);
    boden(w, &insel, Z * 1.2);
    if b.stufe < 2 {
        // The bank of the island is held by a low wall, whatever stands on it.
        insel.band(w, 0.07, Bruchstein, SAND * 0.9, &[(0.35, -0.8), (0.3, 0.2), (-0.35, 0.2), (-0.35, -0.2)]);
    }
    let hoch = [0., 0., 3., 3.9][b.stufe as usize] * b.hoch();
    wehr(w, &insel, b.stufe, hoch);
    tor(w, bau, &b, a + if b.stufe < 2 { 0. } else { 0.1 });
    bruecke(w, a + if b.stufe < 2 { 0.2 } else { 1.3 });
    let putz = w.farben.putz;
    let dach = w.farben.dach;
    let k = b.zw(1.1, 1.35);
    let haus = match b.stufe {
        0 => Haus { wand: SCHEUNE, dach: STROHDACH, quer: true, ..Haus::neu(9., 5.2) },
        1 => Haus { zwei: true, wand: (Putz, putz), dach, quer: true, k, ..Haus::neu(10., 5.4) },
        _ => Haus { stein: true, dach, quer: true, k, ..Haus::neu(12.4, 5.6) },
    };
    let p = V(0., 0., if b.stufe < 2 { -4.6 } else { -4.85 });
    w.lokal(p, X, |w| haus.baue(w, bau));
    // A wing of timber along one side.
    if b.stufe >= 1 {
        let fluegel = Haus { wand: (Putz, putz), dach, schlot: b.stufe == 3, k: 1.1, zwei: b.stufe == 3, ..Haus::neu(5.6, 3.9) };
        let fluegel = Haus { quer: true, ..fluegel };
        stelle(w, V(-s * 5.5, -HOF, 1.7), s * PI * 0.5, |w| fluegel.baue(w, bau));
    }
    let h = b.zw(0.95, 1.1) * b.hoch();
    let m = V(s * 5.5, 0., 4.9);
    let turm = match b.stufe {
        0 => Vierkant { b: 2.8, t: 2.8, h: 4.6 * h, haube: Haube::Zelt(2.4), holz: true },
        1 => Vierkant { b: 3.2, t: 3.2, h: 7. * h, haube: Haube::Zelt(3.2), holz: false },
        2 => Vierkant { b: 3.6, t: 3.6, h: 9. * h, haube: Haube::Stube(1.9, 3.6), holz: false },
        _ => Vierkant { b: 3.8, t: 3.8, h: 12. * h, haube: if b.zw(0., 1.) < 0.5 { Haube::Zelt(5.2) } else { Haube::Stube(2., 4.2) }, holz: false },
    };
    w.lokal(m, Y.kreuz(X * -s), |w| turm.baue(w));
    b.fahne(w, m + Y * turm.spitze());
    if b.stufe >= 2 {
        // Round towers stand in the water at the corners, first behind, then in front too.
        let vorn = if b.stufe == 3 { 4 } else { 2 };
        for (x, z) in [(-1., -1.), (1., -1.), (-s, 1.), (s, 1.)].into_iter().take(vorn) {
            let gross = z < 0.;
            rundturm(w, V(x * (a + 0.1), 0., z * (a + 0.1)), 1.45, (if gross { 6.4 } else { 5. }) * b.hoch(), if b.stufe == 3 { Kopf::Stube(1.5) } else { Kopf::Schlicht }, 3.1);
        }
    }
    kram(w, &mut b, &[[-s * 5.6, 5.9], [s * 5.9, 0.4]]);
}

/// A rock with a tower and a narrow house on it, and below, before the rock, the yard behind a wall like a shield.
pub fn hoehenburg(w: &mut Werk, bau: &mut Bau, mut b: Bauherr) {
    let s = b.hand;
    let fels = 2.75;
    let rand = [
        [1.7, 11.4],
        [6.6, 10.4],
        [10.3, 6.1],
        [11.3, 0.6],
        [10.4, -5.4],
        [6.4, -10.1],
        [0.6, -11.7],
        [-5.6, -10.6],
        [-10., -6.2],
        [-11.4, -0.4],
        [-10.6, 5.7],
        [-6.8, 10.3],
        [-1.7, 11.4],
    ];
    let ganz = Umriss::neu(&rand);
    boden(w, &ganz, Z * 2.6);
    // The rock: blocks round its edge, and what lies between them filled up and trodden flat.
    let kante = [
        ([-8.6, -3.1], [2.6, 2.6, 2.3]),
        ([-8.1, -6.4], [2.4, 2.9, 2.5]),
        ([-4.4, -9.0], [2.9, 2.7, 2.2]),
        ([0.2, -9.7], [2.8, 2.95, 1.9]),
        ([4.8, -8.8], [2.8, 2.65, 2.3]),
        ([8.3, -5.9], [2.3, 2.9, 2.7]),
        ([8.8, -2.3], [2.4, 2.55, 2.2]),
        ([-5.6, -2.0], [2.2, 2.7, 1.5]),
        ([5.6, -1.7], [2.3, 2.65, 1.6]),
        ([2.7, -2.1], [1.5, 2.6, 1.3]),
        ([-2.9, -2.2], [1.5, 2.62, 1.3]),
    ];
    for (i, ([x, z], [rx, h, rz])) in kante.into_iter().enumerate() {
        gewerbe::berg(w, V(s * x, 0., z), V(rx, h + 0.12 * (i as f32 * 1.9).sin(), rz), -2., false);
    }
    let platte: Vec<V> =
        [[2., -2.1], [7.4, -2.], [9.2, -4.4], [6.2, -9.], [0.4, -10.3], [-4.8, -9.4], [-8.6, -6.], [-8.2, -2.6], [-2., -2.1]].iter().map(|p| V(p[0], fels, p[1])).collect();
    natur(w, |w| {
        w.zertreten(|w| {
            let m = V(0., fels, -5.5);
            for i in 0..platte.len() {
                w.flaeche(0.066, Erde, BODEN * 1.05, &[m, platte[i], platte[(i + 1) % platte.len()]]);
            }
        });
        // Down to the yard it is walled where no rock stands.
        w.farben.stein = V(1., 1., 1.);
    });
    w.block(0.067, Bruchstein, SAND * 0.85, V(0., fels * 0.5 - 0.42, -2.3), V(4.4, fels + 0.8, 0.7));
    stiege(w, V(0., HOF, 2.1), V(0., fels, -1.9), 1.7);
    let hoch = [0., 0., 3.1, 5.][b.stufe as usize] * b.hoch();
    // Before the yard the wall stands on the meadow, behind on the rock.
    let vorn = |r: &[[f32; 2]]| Umriss::neu(r);
    let links = vorn(&[[-10.5, -2.8], rand[9], rand[10], rand[11], rand[12]]);
    let rechts = vorn(&[rand[0], rand[1], rand[2], rand[3], [10.5, -2.8]]);
    wehr(w, &rechts, b.stufe, hoch);
    wehr(w, &links, b.stufe, hoch);
    let grat = vorn(&[[10.3, -1.7], [9.5, -5.2], [5.8, -9.4], [0.5, -10.7], [-5., -9.8], [-8.9, -6.], [-10.3, -1.7]]);
    w.lokal(Y * (fels - 0.05), X, |w| match b.stufe {
        0 => wehr(w, &grat, 0, 0.),
        1 => pfaehle(w, &grat, 1.5),
        n => wehr(w, &grat, n, 1.9),
    });
    tor(w, bau, &b, 11.2);
    if b.stufe == 3 {
        // Two turrets on the shield.
        for (x, z) in [(rand[1][0], rand[1][1]), (-rand[1][0] - 0.1, rand[1][1])] {
            rundturm(w, V(x, 0., z), 1.3, hoch + 1.2, Kopf::Stube(1.5), 3.4);
        }
    } else if b.stufe == 2 {
        rundturm(w, V(s * rand[1][0], 0., rand[1][1]), 1.3, hoch + 1.4, Kopf::Schlicht, 3.);
    }
    let h = b.zw(0.94, 1.1) * b.hoch();
    let m = V(s * 4.9, fels, -5.9);
    let turm = match b.stufe {
        0 => Vierkant { b: 3., t: 3., h: 4.6 * h, haube: Haube::Zelt(2.6), holz: true },
        1 => Vierkant { b: 3.4, t: 3.4, h: 6.4 * h, haube: Haube::Zelt(3.4), holz: false },
        2 => Vierkant { b: 3.8, t: 3.8, h: 9.4 * h, haube: Haube::Staffel(1.4), holz: false },
        _ => Vierkant { b: 4., t: 4., h: 13. * h, haube: if b.zw(0., 1.) < 0.5 { Haube::Zinnen } else { Haube::Staffel(1.5) }, holz: false },
    };
    w.lokal(m, Y.kreuz(X * -s), |w| turm.baue(w));
    b.fahne(w, m + Y * turm.spitze());
    let putz = w.farben.putz;
    let dach = w.farben.dach;
    let k = b.zw(1.3, 1.6);
    let haus = match b.stufe {
        0 => Haus { wand: SCHEUNE, dach: (Schindel, GRAUHOLZ), ..Haus::neu(4.6, 6.) },
        1 => Haus { wand: (Putz, putz), dach, k: 1.25, ..Haus::neu(4.8, 6.4) },
        _ => Haus { stein: true, dach, k, ..Haus::neu(5., 6.6) },
    };
    w.lokal(V(-s * 3.6, fels, -5.9), X, |w| haus.baue(w, bau));
    // Below only sheds, close against the wall.
    let stall = Haus { wand: SCHEUNE, dach: (Schindel, GRAUHOLZ), schlot: false, k: 0.95, ..Haus::neu(4.2, 4.6) };
    if b.stufe >= 1 {
        stelle(w, V(-s * 7.3, -HOF, 3.3), s * 1.45, |w| stall.baue(w, bau));
    }
    brunnen(w, &b, s * 4.1, 4.2);
    kram(w, &mut b, &[[s * 7.7, 3.2], [-s * 4.6, 7.6], [s * 5.1, 7.3]]);
}

/// The manor: wide and low, more farm than castle, with a ditch and a hedge before it could pay for a wall.
pub fn gutshof(w: &mut Werk, bau: &mut Bau, mut b: Bauherr) {
    let s = b.hand;
    let rand = Umriss::rund(10.9, 5., 1.9, 24);
    let n = if w.nah { 40 } else { 24 };
    graben(w, &Umriss::rund(11.05, 5., 0., n), &Umriss::rund(12.35, 4., 0., n));
    boden(w, &rand, Z * -0.6);
    if b.stufe < 2 {
        rand.band(w, 0.07, Bruchstein, SAND * 0.9, &[(0.42, -0.8), (0.36, 0.16), (-0.3, 0.16), (-0.3, -0.2)]);
    }
    wehr(w, &rand, b.stufe, [0., 0., 2., 2.8][b.stufe as usize] * b.hoch());
    tor(w, bau, &b, 10.8);
    natur(w, |w| w.block(0.12, Bruchstein, SAND * 0.95, V(0., -0.38, 12.1), V(3.4, 0.84, 2.)));
    let putz = w.farben.putz;
    let dach = w.farben.dach;
    let haus = match b.stufe {
        0 => Haus { wand: (Putz, putz), dach: STROHDACH, quer: true, k: 1.1, ..Haus::neu(9.4, 5.6) },
        1 => Haus { wand: (Putz, putz), dach, quer: true, keller: 0.6, k: 1.15, ..Haus::neu(10.4, 5.8) },
        _ => Haus { zwei: true, wand: (Putz, putz), dach, quer: true, keller: 0.5, k: b.zw(1.1, 1.3), ..Haus::neu(11., 6.) },
    };
    w.lokal(V(s * 1.2, 0., -6.6), X, |w| haus.baue(w, bau));
    let first = V(s * 1.2, haus.first(), -6.6);
    if b.stufe == 3 {
        // A stair tower before the front, and the flag on it.
        let p = V(-s * 2.9, 0., -3.1);
        let spitze = rundturm(w, p, 1.35, 7.4 * b.hoch(), Kopf::Stube(1.7), 3.8);
        turm::rundum(w, p, 0., 1.32, |w| burg::bogen(w, Y * 0.12, 0.42, 1.6, true));
        b.fahne(w, spitze);
    } else {
        let p = first + X * (s * haus.b * 0.42);
        w.pfahl(0.93, p - Y * 0.5, 0.9, 0.14);
        b.fahne(w, p + Y * 0.4);
    }
    // Barn and stable face each other across the yard.
    let lang = b.zw(7.4, 8.4);
    let scheune = Haus { wand: SCHEUNE, dach: STROHDACH, schlot: false, k: 1.12, ..Haus::neu(5., lang) };
    stelle(w, V(s * 7.3, -HOF, 1.9), 0., |w| scheune.baue(w, bau));
    if b.stufe >= 1 {
        let stall = Haus { wand: if b.stufe == 1 { SCHEUNE } else { (Putz, putz) }, dach: if b.stufe < 3 { STROHDACH } else { dach }, schlot: false, k: 1., ..Haus::neu(4.2, 6.) };
        stelle(w, V(-s * 7.7, -HOF, 1.), 0., |w| stall.baue(w, bau));
    }
    if b.stufe >= 2 {
        // Whoever keeps pigeons is a lord.
        rundturm(w, V(-s * 4.4, 0., 7.4), 1.05, 3.6, Kopf::Schlicht, 2.3);
    }
    if b.stufe == 3 {
        for x in [-1., 1.] {
            rundturm(w, V(x * 9.5, 0., 9.5), 1.35, 4.6 * b.hoch(), Kopf::Schlicht, 2.9);
        }
    }
    brunnen(w, &b, s * 3.2, 5.2);
    kram(w, &mut b, &[[-s * 7.7, 6.6], [s * 4.5, 8.4], [-s * 8.2, -6.8]]);
}
