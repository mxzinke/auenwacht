use super::*;

/// The floors of a scaffold, over the ground. Where one climbs it: regeln::bauen::geruest.
const LAGE: f32 = 2.053;
pub(crate) const LAGEN: [f32; 4] = [2.088, 2.088 + LAGE, 2.088 + 2. * LAGE, 2.088 + 3. * LAGE];
/// Rough poles, tied with straw. Behind it is the wall, in front the ladder and the hoist.
/// `tor`: nothing stands or braces across the middle, where people and carts go through. `turm`: narrow and twice as high.
pub fn geruest(w: &mut Werk, bau: &mut Bau, tor: bool, turm: bool) {
    let (lagen, feld, je) = if turm { (4, 1.35, 1i32) } else { (2, 1.436, 2) };
    let (halb, tief) = (feld * je as f32, 0.497);
    let sprosse = if turm { -0.72 } else { -1.986 };
    let oben = 0.043 + LAGE * lagen as f32 + 1.2;
    // Floor by floor, so that it grows with the wall.
    let folge = |k: usize, f: f32| (k as f32 + f) / lagen as f32;
    for i in -je..=je {
        if !w.nah && i % 2 != 0 && !turm || tor && i == 0 {
            continue;
        }
        // Of a gate the poles stand clear of the wheels.
        let x = i as f32 * if tor && i.abs() == 1 { 1.62 } else { feld };
        for r in [-1., 1.] {
            let (krumm, ton) = (V(w.los.zw(-0.05, 0.05), 0., w.los.zw(-0.03, 0.03)), GRAUHOLZ * w.los.zw(0.85, 1.25));
            let p = V(x, 0., tief * r);
            for k in 0..lagen {
                // One pole on the other, side by side where they are tied.
                let neben = X * (0.1 * (k % 2) as f32 * if i > 0 { -1. } else { 1. });
                let (von, bis) = (k as f32 * LAGE - if k == 0 { 0.32 } else { 0.35 }, if k + 1 == lagen { oben + w.los.zw(-0.2, 0.12) } else { (k + 1) as f32 * LAGE + 0.3 });
                let f = folge(k, 0.05 + 0.04 * (i + je) as f32);
                w.rund(f, Balken, ton, p + neben + krumm * (von / oben) + Y * von, p + neben + krumm * (bis / oben) + Y * bis, 0.062);
                if w.nah {
                    let knoten = p + neben * 0.5 + krumm * 0.6;
                    for j in -1..=1 {
                        let m = knoten + Y * (LAGEN[k] - 0.19 + j as f32 * 0.045);
                        w.rund(folge(k, 0.36), Tuch, STROH * 0.8, m, m + Y * 0.034, if k > 0 { 0.115 } else { 0.082 });
                    }
                }
            }
            if w.nah {
                w.block(0.04, Brett, HOLZ, p + Y * 0.03, V(0.3, 0.07, 0.3));
            }
        }
        if w.nah {
            for k in 0..lagen {
                let y = LAGEN[k] - 0.16;
                w.rund(folge(k, 0.34), Balken, GRAUHOLZ, V(x + 0.09, y, -0.7), V(x + 0.09, y, 0.72), 0.055);
            }
        }
    }
    let bohlen = if turm { 3 } else { 5 };
    for k in 0..lagen {
        let y = LAGEN[k];
        let n = if w.nah { bohlen } else { 1 };
        for i in 0..n {
            let c = HOLZ * w.los.zw(0.62, 1.);
            let z = 0.86 * ((i as f32 + 0.5) / n as f32 - 0.5);
            let (schief, lang) = if w.nah { (w.los.zw(-0.1, 0.1), w.los.zw(-0.16, 0.1)) } else { (0., 0.) };
            w.block(folge(k, 0.42 + 0.03 * i as f32), Brett, c, V(schief, y - 0.03 - 0.004 * (i % 2) as f32, z), V(2. * halb + 0.42 + lang, 0.055, 0.86 / n as f32 - 0.012));
        }
        // A rail, with a gap for whoever steps off the ladder.
        for (von, bis) in [(-halb - 0.12, sprosse - 0.4), (sprosse + 0.4, halb + 0.16)] {
            if bis - von > 0.3 {
                w.rund(folge(k, 0.66), Balken, GRAUHOLZ * 1.15, V(von, y + 0.92, tief + 0.09), V(bis, y + 0.88, tief + 0.09), 0.036);
            }
        }
        for r in [-1., 1.] {
            let innen = if tor { r * 1.62 } else { 0. };
            w.rund(folge(k, 0.6), Balken, GRAUHOLZ * 0.8, V(r * halb, y - LAGE + 0.1, tief + 0.1), V(innen, y - 0.16, tief + 0.1), 0.042);
        }
        if w.nah {
            // What a mason has at hand: a tub of mortar, and bricks.
            let (x, z) = (if turm { 0.95 } else { 1.15 + 0.7 * k as f32 }, 0.16);
            w.kranz(folge(k, 0.74), Brett, HOLZ * 0.8, V(x, y, z), &[(0.15, 0.), (0.19, 0.2), (0.165, 0.2), (0.15, 0.14)], 9);
            w.kranz(folge(k, 0.75), Putz, KALK, V(x, y, z), &[(0.16, 0.14), (0., 0.17)], 9);
            if !turm {
                for j in 0..5 {
                    let (m, c) = (V(x - 0.62 + 0.13 * (j % 3) as f32, y + 0.035 + 0.07 * (j / 3) as f32, z + w.los.zw(-0.03, 0.03)), w.los.zw(0.8, 1.1));
                    w.block(folge(k, 0.76), Bruchstein, V(1.25, 0.55, 0.36) * c, m, V(0.11, 0.065, 0.23));
                }
            }
        }
        bau.platz("geruest", V(0., y, 0.), 0.);
    }
    // The ladder reaches a metre over the last boards, to hold on to.
    let am = |x: f32, y: f32| V(x, y, 1.3 - 0.15 * y);
    let hoch = LAGEN[lagen - 1] + 1.;
    for k in 0..lagen {
        let (von, bis) = (if k == 0 { 0. } else { LAGEN[k - 1] + 0.9 }, if k + 1 == lagen { hoch } else { LAGEN[k] + 1. });
        for r in [-1., 1.] {
            w.brett(folge(k, 0.7), HOLZ, am(sprosse + r * 0.262, von), am(sprosse + r * 0.262, bis), 0.076);
        }
        for i in 1..(hoch / 0.3) as usize {
            let y = i as f32 * 0.3;
            if (von..bis - 0.05).contains(&y) && (w.nah || i % 2 == 0) {
                w.rund(folge(k, 0.72), Balken, EICHE * 1.4, am(sprosse - 0.29, y), am(sprosse + 0.29, y), 0.026);
            }
        }
    }
    // A pole over the edge, a wheel, and on the rope the bucket: it swings in the wind.
    let arm = V(halb - 0.14, oben - 0.28, 0.);
    let rad = arm + V(0., -0.13, 1.02);
    let f = folge(lagen - 1, 0.85);
    w.rund(f, Balken, GRAUHOLZ, arm - Z * 0.62, arm + Z * 1.2, 0.055);
    w.rund(f + 0.005, Balken, HOLZ * 0.8, rad - X * 0.035, rad + X * 0.035, 0.12);
    let seil = rad + Z * 0.12;
    let tief = seil.1 - if turm { LAGEN[1] } else { 1.15 };
    w.haengend(3, seil, if turm { 0.35 } else { 0.5 }, |w| {
        w.balken(f + 0.01, Tuch, STROH, seil, seil - Y * tief, 0.03, 0.03);
        let m = seil - Y * (tief + 0.36);
        if w.nah {
            for r in [-1., 1.] {
                w.balken(f + 0.012, Tuch, STROH * 0.7, m + V(r * 0.15, 0.24, 0.), m + Y * 0.37, 0.018, 0.018);
            }
        }
        w.kranz(f + 0.012, Tuch, HOLZ * 0.6, m, &[(0., 0.), (0.12, 0.), (0.16, 0.26), (0.14, 0.26), (0.12, 0.17), (0., 0.19)], if w.nah { 9 } else { 5 });
    });
}
/// The trench for the footing, and the earth thrown inwards out of it. It lies on level ground, the slope comes later.
pub fn grube(w: &mut Werk, b: f32, [hinten, vorn]: [f32; 2]) {
    // How far inside the line, how high, and how dark.
    const PROFIL: [(f32, f32, f32); 9] = [
        (-0.42, 0.01, 0.9),
        (-0.2, 0.09, 1.),
        (-0.05, 0.1, 0.85),
        (0.02, 0.025, 0.3),
        (0.42, 0.025, 0.24),
        (0.5, 0.12, 0.7),
        (0.92, 0.42, 1.05),
        (1.24, 0.3, 1.),
        (1.72, 0.01, 0.9),
    ];
    let je = if w.nah { 0.42 } else { 1.7 };
    let (halb, tief, mitte) = (b / 2., (vorn - hinten) / 2., (vorn + hinten) / 2.);
    let ecken = [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]];
    let rund = (4. * (halb + tief)).max(1.);
    let mut weg = 0.;
    for s in 0..4 {
        let (a, z) = (ecken[s], ecken[(s + 1) % 4]);
        let lang = 2. * if s % 2 == 0 { halb } else { tief };
        let n = (lang / je).ceil() as usize;
        let ort = |k: usize, (d, h, _): (f32, f32, f32)| {
            let t = k as f32 / n as f32;
            // Nobody throws earth in a straight line. The corners meet.
            let u = (weg + t * lang) % rund;
            let wellig = (u * 2.1).sin() * 0.5 + (u * 4.7 + 1.).sin() * 0.3 + (u * 9.3 + 2.).sin() * 0.2;
            let hoch = if h > 0.05 { h * (1. + 0.42 * wellig) } else { h };
            let d = d + 0.09 * wellig * if d > 0.45 || d < -0.1 { 1. } else { 0.3 };
            let p = |i: usize| (a[i] + (z[i] - a[i]) * t) * if i == 0 { halb - d } else { tief - d };
            V(p(0), hoch, mitte + p(1))
        };
        // Loose earth is round, only the spade leaves an edge. Two sides meet in a corner with the same normal.
        let ecke = |i: usize| V(ecken[(i + 1) % 4][0] - ecken[i % 4][0], 0., ecken[(i + 1) % 4][1] - ecken[i % 4][1]).eins();
        let rundung = |k: usize, i: usize, von: usize, bis: usize| {
            let quer = ort(k, PROFIL[(i + 1).min(bis)]) - ort(k, PROFIL[i.max(von + 1) - 1]);
            let laengs = if k == 0 {
                ecke(s + 3) + ecke(s)
            } else if k == n {
                ecke(s) + ecke(s + 1)
            } else {
                ort(k + 1, PROFIL[i]) - ort(k - 1, PROFIL[i])
            };
            laengs.kreuz(quer).eins()
        };
        for k in 0..n {
            let f = 0.02 + 0.93 * (weg + k as f32 / n as f32 * lang) / rund;
            for (i, q) in PROFIL.windows(2).enumerate() {
                let ton = |k: usize, t: f32| BODEN * (1.1 * t * (1. + 0.1 * (k as f32 * 2.3 + t * 9.).sin()));
                let toene = [ton(k, q[0].2), ton(k + 1, q[0].2), ton(k + 1, q[1].2), ton(k, q[1].2)];
                let orte = [ort(k, q[0]), ort(k + 1, q[0]), ort(k + 1, q[1]), ort(k, q[1])];
                match [(0, 2), (5, 8)].into_iter().find(|&(von, bis)| (von..bis).contains(&i)) {
                    Some((von, bis)) => w.gebogen(f, Erde, V(1., 1., 1.), &orte, &[(k, i), (k + 1, i), (k + 1, i + 1), (k, i + 1)].map(|(k, i)| rundung(k, i, von, bis)), 0.),
                    None => w.flaeche(f, Erde, V(1., 1., 1.), &orte),
                }
                w.toene(Erde, &toene);
            }
        }
        weg += lang;
    }
    if w.nah {
        // Stones among it.
        for _ in 0..14 {
            let (s, t) = (w.los.zw(0., 4.) as usize % 4, w.los.zw(0.08, 0.92));
            let d = w.los.zw(0.75, 1.3);
            let (a, z) = (ecken[s], ecken[(s + 1) % 4]);
            let p = |i: usize| (a[i] + (z[i] - a[i]) * t) * if i == 0 { halb - d } else { tief - d };
            let (r, c) = (w.los.zw(0.05, 0.11), STEIN * w.los.zw(0.8, 1.2));
            let m = V(p(0), 0.34 - (d - 1.).abs() * 0.3, mitte + p(1));
            w.kranz(0.3 + 0.16 * s as f32, Bruchstein, c, m, &[(0., -r), (r, -r * 0.4), (r * 0.9, r * 0.4), (0., r * 0.8)], 6);
        }
    }
}
/// Plaster, stones, broken tiles and splintered beams, the higher the more of the house is down. `boden`: its floor, as long as
/// that is there the heap lies on it.
pub fn schutt(w: &mut Werk, b: f32, t: f32, boden: f32) {
    let auf = |a: f32, r: f32, gross: f32| {
        let k = 0.44 * (1. + 0.09 * (3. * a + 1.).sin() + 0.06 * (5. * a).cos()) * r * gross.sqrt();
        let (x, z) = (a.sin() * k * b, a.cos() * k * t);
        let wellig = (x * 2.3 + z).sin() + (z * 2.9 - x * 1.3 + 2.).sin() + 0.6 * (x * 5.1 + 1.).sin() * (z * 4.3).cos();
        V(x, (boden + (0.12 * b.min(t)).min(0.9) * gross) * (1. - r * r).powf(0.8) * (1. + 0.09 * wellig) - 0.02, z)
    };
    // One mound over the other: each hides the one before.
    const LAGEN: [(f32, f32); 4] = [(0.06, 0.3), (0.3, 0.55), (0.55, 0.78), (0.76, 1.)];
    let gross = |f: f32| LAGEN.iter().rev().find(|l| l.0 <= f).map_or(0.3, |l| l.1);
    let (n, m) = if w.nah { (26, 7) } else { (11, 3) };
    for (f, gross) in LAGEN {
        for i in 0..m {
            for k in 0..n {
                let p = |k: usize, i: usize| auf((k % n) as f32 * std::f32::consts::TAU / n as f32, 1. - i as f32 / m as f32, gross);
                let ton = |k: usize, i: usize| V(0.86, 0.68, 0.52) * (0.8 + 0.28 * ((k % n) as f32 * 3.7 + i as f32 * 2.1).sin());
                let ecken = [(k, i), (k + 1, i), (k + 1, i + 1), (k, i + 1)];
                let ecken = &ecken[..if i + 1 < m { 4 } else { 3 }];
                let orte: Vec<_> = ecken.iter().map(|&(k, i)| p(k, i)).collect();
                let weich: Vec<_> = ecken.iter().map(|&(k, i)| if i >= m { Y } else { (p(k + 1, i) - p(k + n - 1, i)).kreuz(p(k, i + 1) - p(k, i.max(1) - 1)).eins() }).collect();
                w.gebogen(f, Erde, STEIN, &orte, &weich, 0.);
                w.toene(Erde, &ecken.iter().map(|&(k, i)| ton(k, i)).collect::<Vec<_>>());
                w.bild(Erde, &orte.iter().map(|o| [o.0, -o.2]).collect::<Vec<_>>());
            }
        }
    }
    // On the heap, and what fell outside at the foot of the walls.
    let zahl = (b * t * if w.nah { 8. } else { 0.8 }) as usize;
    for i in 0..zahl {
        let t0 = i as f32 / zahl as f32;
        // Each mound comes with its own stones: the next one buries them.
        let f = if i % 3 == 0 { 0.12 + 0.85 * t0 } else { LAGEN[(t0.sqrt() * 4.) as usize].0 + w.los.zw(0.002, 0.03) };
        let (a, r) = (w.los.zw(0., std::f32::consts::TAU), w.los.zw(0., 0.8).sqrt());
        let p = if i % 3 == 0 {
            let (weit, rand) = (w.los.zw(0.12, 0.75), a / std::f32::consts::TAU * 4.);
            let (q, seite) = (2. * rand.fract() - 1., if (rand as usize) < 2 { 1. } else { -1. });
            if rand as usize % 2 == 0 { V(q * b / 2., 0.03, seite * (t / 2. + weit)) } else { V(seite * (b / 2. + weit), 0.03, q * t / 2.) }
        } else {
            auf(a, r, gross(f)) + Y * 0.03
        };
        let (dreh, kipp) = (w.los.zw(0., 6.3), w.los.zw(-0.4, 0.4));
        let x = V(dreh.cos() * kipp.cos(), kipp.sin(), dreh.sin() * kipp.cos());
        let z = x.kreuz(Y).eins();
        let y = z.kreuz(x);
        let g = w.los.zw(0.75, 1.25);
        match i % 7 {
            0 | 1 => w.kasten(f, Bruchstein, STEIN * (1.7 - 0.7 * g), p, x * (0.15 * g), y * 0.085, z * (0.11 * g)),
            2 => w.kasten(f, Putz, KALK * 0.7, p, x * (0.2 * g), y * 0.03, z * 0.14),
            3..=5 => w.kasten(f, Bruchstein, V(1.05, 0.4, 0.25) * g, p, x * 0.1, y * 0.022, z * 0.08),
            _ => w.brett(f, HOLZ * (0.7 * g), p - x * 0.45, p + x * (0.5 * g), 0.06),
        }
    }
    // Beams stick out of it.
    let zahl = (b * t / 5.) as usize;
    for i in 0..zahl {
        let f = 0.2 + 0.75 * i as f32 / zahl as f32;
        let (a, r, quer, steil, lang) = (w.los.zw(0., std::f32::consts::TAU), w.los.zw(0.1, 0.65), w.los.zw(0., 6.3), w.los.zw(0.08, 0.55), w.los.zw(0.8, 1.7));
        let (p, c) = (auf(a, r, gross(f)), EICHE * w.los.zw(0.9, 1.5));
        let d = V(quer.cos() * steil.cos(), steil.sin(), quer.sin() * steil.cos());
        let kopf = p + d * lang;
        w.balken(f, Balken, c, p - d * 0.7, kopf, 0.17, 0.15);
        if w.nah {
            // Broken, not sawn.
            for j in [-1., 0., 1.] {
                w.balken(f, Brett, HOLZ * 1.3, kopf - d * 0.05 + X * (0.04 * j), kopf + d * (0.16 + 0.07 * j) + X * (0.05 * j), 0.035, 0.05);
            }
        }
    }
}
/// What the fire has eaten out of a roof. It lies on the slope: up is away from the roof, +z down to the eaves.
/// The larger hole lies over the smaller one and hides it.
pub fn brandloch(w: &mut Werk) {
    const SCHWARZ: V = V(0.012, 0.01, 0.01);
    const KOHLE: V = V(0.11, 0.085, 0.075);
    let n = 17;
    let rand: Vec<f32> = (0..n).map(|_| w.los.zw(0.8, 1.12)).collect();
    for (j, gross) in [0.45, 0.75, 1.].into_iter().enumerate() {
        let (f, hoch) = (0.1 + 0.3 * j as f32, 0.09 + 0.045 * j as f32);
        let p = |k: usize, r: f32| {
            let v = kreis(k as f32 * std::f32::consts::TAU / n as f32);
            V(v.0 * rand[k % n] * gross * r * 1.12, hoch, v.2 * rand[k % n] * gross * r * 0.95)
        };
        for k in 0..n {
            w.flaeche(f, Erde, SCHWARZ, &[Y * hoch, p(k, 1.), p(k + 1, 1.)]);
            // What is left of the covering round it, charred and bent up.
            let (a, b) = (p(k, 0.98), p(k + 1, 0.98));
            let m = (a + b) * 0.5;
            let aus = V(m.0, 0., m.2).eins();
            let (lang, c) = (w.los.zw(0.05, 0.13), KOHLE * w.los.zw(0.3, 0.9));
            let hebt = if j == 2 { w.los.zw(-0.01, 0.07) } else { 0. };
            w.kasten(f, Brett, c, m + aus * (lang - 0.05), aus.kreuz(Y) * ((b - a).lang() * 0.54), Y * 0.02, aus * lang - Y * hebt);
        }
        // Rafters down the slope, laths across: burnt through, and the more of them the larger it is.
        for i in -1..=1 {
            let x = i as f32 * 0.62 * gross + 0.05;
            let halb = (1. - (x / (1.1 * gross)).powi(2)).max(0.05).sqrt() * 0.95 * gross;
            let bis = if i == 0 && j > 0 { w.los.zw(-0.3, 0.1) } else { halb };
            let c = KOHLE * w.los.zw(0.8, 1.5);
            w.balken(f + 0.02, Balken, c, V(x, hoch - 0.035, -halb), V(x + 0.03, hoch - 0.04, bis), 0.12, 0.12);
        }
        for i in -2..=2 {
            let z = i as f32 * 0.34 * gross;
            let halb = (1. - (z / gross).powi(2)).max(0.05).sqrt() * gross;
            let (von, bis) = if i % 2 == 0 { (-halb, w.los.zw(-0.3, 0.2) * gross) } else { (w.los.zw(-0.2, 0.3) * gross, halb) };
            let c = KOHLE * w.los.zw(0.7, 1.4);
            w.balken(f + 0.03, Balken, c, V(von, hoch + 0.02, z), V(bis, hoch + 0.01, z + 0.03), 0.03, 0.055);
        }
    }
}
/// New boards over it, from the eaves upwards.
pub fn flicken(w: &mut Werk) {
    for i in 0..9 {
        let (z, schief, lang) = (1.02 - 0.245 * i as f32, w.los.zw(-0.035, 0.035), w.los.zw(1.22, 1.45));
        let c = HOLZ * w.los.zw(1.1, 1.6);
        let (m, x) = (V(w.los.zw(-0.12, 0.12), 0.25, z), V(1., 0., schief));
        w.kasten((i as f32 + 0.5) / 9., Brett, c, m, x * lang, V(0., 0.02, -0.004), V(-schief * 0.13, 0.03, 0.13));
        if w.nah {
            for r in [-0.7, 0.7] {
                w.kasten((i as f32 + 0.5) / 9., Eisen, METALL, m + V(r, 0.022, r * schief), X * 0.014, Y * 0.008, Z * 0.014);
            }
        }
    }
}
pub fn kran(w: &mut Werk, bau: &mut Bau) {
    let m = X * 1.361;
    let kopf = V(-2.123, 6.677, 0.);
    w.pfahl(0.166, m - Y * 0.581, 7.472, 0.342);
    for d in [X, Z] {
        w.brett(0.076, EICHE, m + Y * 0.101 - d * 1.068, m + Y * 0.101 + d * 1.068, 0.203);
        for r in [-1., 1.] {
            w.brett(0.224, EICHE, m + d * (r * 0.946) + Y * 0.164, m + Y * 1.638, 0.158);
        }
    }
    w.brett(0.283, HOLZ, kopf - X * 0.208, V(2.336, 6.677, 0.), 0.271);
    w.brett(0.338, EICHE, m + Y * 3.62, V(-1.336, 6.597, 0.), 0.197);
    let rolle = m + Y * 2.037;
    w.rund(0.53, Balken, HOLZ, rolle - Z * 0.546, rolle + Z * 0.812, 0.214);
    w.rund(0.536, Balken, EICHE, kopf - Z * 0.213, kopf + Z * 0.419, 0.257);
    if w.nah {
        gewerbe::rad(w, rolle + Z * 0.767, 0.785);
        for i in 0..9 {
            let p = rolle + Z * (0.179 + 0.048 * i as f32);
            w.rund(0.642, Tuch, STROH, p, p + Z * 0.041, 0.237);
        }
        for r in [-1., 1.] {
            let p = kopf + Z * (r * 0.182);
            w.rund(0.634, Balken, METALL, p, p + Z * 0.057, 0.29);
        }
    }
    w.brett(0.736, STROH, rolle + Z * 0.296, kopf + Z * 0.296 + Y * 0.17, 0.052);
    let p = kopf - X * 0.233 + Z * 0.296;
    w.brett(0.749, STROH, p, p - Y * 5.387, 0.048);
    w.block(0.918, Balken, METALL, p - Y * 5.422, V(0.185, 0.269, 0.133));
    if w.nah {
        let mut a = p - Y * 5.497;
        for d in [V(0., -0.196, 0.), V(0.102, -0.091, 0.), V(0.124, 0.042, 0.), V(0.033, 0.129, 0.)] {
            w.brett(0.961, METALL, a, a + d, 0.049);
            a = a + d;
        }
    }
    bau.platz("haken", p - Y * 5.77, 0.);
}
pub fn bretter(w: &mut Werk) {
    for r in [-1., 1.] {
        w.block(0.152, Balken, EICHE, X * (r * 1.069) + Y * 0.075, V(0.154, 0.151, 1.348));
    }
    if !w.nah {
        for j in 0..3 {
            w.block(0.32 + j as f32 * 0.244, Brett, HOLZ, Y * (0.285 + j as f32 * 0.268), V(3.21, 0.259, 1.255));
        }
        return;
    }
    for j in 0..9 {
        for i in -2..=2 {
            let p = V(w.los.zw(-0.057, 0.062), 0.194 + j as f32 * 0.087, i as f32 * 0.255);
            let c = HOLZ * w.los.zw(0.79, 1.46);
            let l = w.los.zw(3.058, 3.279);
            w.block(0.236 + j as f32 * 0.078, Brett, c, p, V(l, 0.086, 0.246));
            for r in [-1., 1.] {
                w.tafel(0.236 + j as f32 * 0.078, Brett, c * 1.137, p + X * (l * 0.501 * r), Y * 0.041, Z * (r * 0.121));
            }
        }
    }
}
pub fn kalk(w: &mut Werk, bau: &mut Bau) {
    w.block(0.071, Erde, BODEN, -Y * 0.238, V(2.337, 0.504, 1.642));
    for r in [-1., 1.] {
        w.block(0.26, Brett, HOLZ, Z * (r * 0.742) + Y * 0.181, V(2.237, 0.357, 0.095));
        w.block(0.26, Brett, EICHE, X * (r * 1.069) + Y * 0.181, V(0.101, 0.357, 1.394));
        if w.nah {
            for j in [-1., 1.] {
                w.pfahl(0.172, V(r * 0.896, -0.162, j * 0.828), 0.591, 0.09);
            }
        }
    }
    w.tafel(0.511, Putz, KALK, Y * 0.264, X * 1.04, -Z * 0.711);
    if w.nah {
        for _ in 0..13 {
            let p = V(w.los.zw(-0.78, 0.137), 0.248, w.los.zw(-0.39, 0.399));
            let a = w.los.zw(0.126, 0.328);
            w.kranz(0.625, Putz, KALK * 1.112, p, &[(a, 0.), (a * 0.637, a * 0.542), (0., a * 0.678)], 8);
        }
    }
    let p = V(0.546, 0.263, 0.052);
    w.block(0.821, Brett, HOLZ, p, V(0.123, 0.17, 0.568));
    w.brett(0.874, EICHE, p, p + V(0.543, 1.213, 0.445), 0.067);
    bau.platz("kalk", V(-0.427, 0.42, 0.), 0.);
}

/// Sand for the bed of a road, with the shovel in it.
pub fn sand(w: &mut Werk) {
    let (n, m) = if w.nah { (18, 7) } else { (9, 3) };
    let ort = |k: usize, i: usize| {
        let (a, t) = (k as f32 * std::f32::consts::TAU / n as f32, i as f32 / m as f32);
        let r = (1. - t) * (0.74 + 0.07 * (3. * a).sin() + 0.04 * (5. * a + 1.).cos());
        let v = kreis(a);
        V(v.0 * r * 1.12, 0.52 * (t * (2. - t)).powf(0.86) * (1. + 0.05 * (4. * a + 6. * t).sin()) - 0.03, v.2 * r)
    };
    let weich = |k: usize, i: usize| {
        let t = i as f32 / m as f32;
        (kreis(k as f32 * std::f32::consts::TAU / n as f32) * (1.25 * (1. - t)) + Y).eins()
    };
    for i in 0..m {
        for k in 0..n {
            let l = (k + 1) % n;
            let c = V(1.5, 1.08, 0.62) * (1. - 0.1 * (k as f32 * 2.3 + i as f32).sin().abs());
            if i + 1 == m {
                w.gebogen(0.5, Erde, c, &[ort(k, i), ort(l, i), ort(k, m)], &[weich(k, i), weich(l, i), Y], 0.);
            } else {
                w.gebogen(0.5, Erde, c, &[ort(k, i), ort(l, i), ort(l, i + 1), ort(k, i + 1)], &[weich(k, i), weich(l, i), weich(l, i + 1), weich(k, i + 1)], 0.);
            }
        }
    }
    let fuss = V(0.22, 0.28, 0.12);
    w.rund(0.9, Balken, HOLZ, fuss, fuss + V(0.24, 1.02, 0.18), 0.019);
    if w.nah {
        w.brett(0.92, HOLZ, fuss + V(0.16, 1.02, 0.22), fuss + V(0.32, 1.03, 0.14), 0.036);
    }
}
/// Flagstones as the cart tipped them: two piles and a few beside them.
pub fn steine(w: &mut Werk) {
    let lagen = [(V(-0.27, 0., 0.04), 5), (V(0.3, 0., -0.1), 3), (V(0.2, 0., 0.36), 1)];
    for (p, n) in lagen {
        for i in 0..n {
            let (x, z) = (w.los.zw(0.17, 0.25), w.los.zw(0.14, 0.2));
            let h = 0.045;
            let schief = w.los.zw(-0.4, 0.4);
            let m = p + V(w.los.zw(-0.04, 0.04), h + i as f32 * 0.092, w.los.zw(-0.04, 0.04));
            let c = STEIN * w.los.zw(1., 1.36);
            let achse = V(schief.cos(), 0., schief.sin());
            w.kasten(0.2 + 0.7 * i as f32 / 5., Bruchstein, c, m, achse * x, Y * h, achse.kreuz(Y) * z);
        }
    }
}
