//! Ways over the brook: stepping stones, a footbridge of oak, an arch of stone.
//! They run along +Z around the middle, y = 0 lies halfway between the heights of both banks.
use super::*;
use gewerbe::LEBEND;
use std::f32::consts::{PI, TAU};

/// The stone of the castle, weathered by the damp: in full sun it would glare beside the houses.
const SAND: V = V(1.3, 1., 0.69);
const WERKSTEIN: V = V(1.56, 1.21, 0.82);
fn steinton(w: &mut Werk) -> V {
    turm::steinton(w) * 0.86
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Uebergang {
    Furt,
    Steg,
    Bogen,
}
/// So deep go posts and walls below the banks. The bed of a brook lies up to 1.3 m lower than the deck begins, a slope takes the rest.
const TIEF: f32 = 2.1;
/// A river is deeper than a brook, and only its bridges are that long.
fn tiefe(lang: f32) -> f32 {
    if lang > 12. { TIEF + 3. } else { TIEF }
}
/// Half a parapet, and how high it stands over the road.
const BRUESTUNG: [f32; 2] = [0.13, 0.52];

/// `bahn` tells how high one walks above y = 0: from 0 to 1 along the way, and metres to the side. For a ford it is the top of the stones.
pub fn uebergang(art: Uebergang, lang: f32, breit: f32, saat: u64, bahn: impl Fn(f32, f32) -> f32) -> Bau {
    // A point across, over the deck, and along in metres from the near bank.
    let p = |x: f32, y: f32, s: f32| V(x, bahn((s / lang).clamp(0., 1.), x) + y, s - lang / 2.);
    modell([breit, lang], Los(saat), |w, _| match art {
        Uebergang::Furt => furt(w, lang, &p),
        Uebergang::Steg => steg(w, lang, breit, &p),
        Uebergang::Bogen => bogen(w, lang, breit, &p),
    })
}

/// A row of flat boulders one steps on, narrow enough for a cart to take them between its wheels, and a few lower ones where the water parts.
fn furt(w: &mut Werk, lang: f32, p: &impl Fn(f32, f32, f32) -> V) {
    let n = (lang / 0.62).round().max(2.) as usize;
    let schritt = lang / n as f32;
    for i in 0..n {
        for reihe in 0..3 {
            // Dice first, or a stone left out would change all the others.
            let [a, b, c, d, e, f] = [(); 6].map(|_| w.los.zw(-1., 1.));
            let (x, r, tiefer) = match reihe {
                0 => ([0.07, -0.07][i % 2] + 0.02 * a, 0.325 + 0.025 * b, 0.),
                _ if e < -0.1 => continue,
                r => ([0., 0.86, -0.86][r] + 0.12 * a, 0.19 + 0.05 * b, 0.06 + 0.04 * f),
            };
            let m = p(x, -tiefer - 0.012 * (1. + f), (i as f32 + 0.5) * schritt + 0.04 * c);
            findling(w, m, r, d * PI);
        }
    }
}
/// A boulder the brook has rounded, its top at `m`, worn flat.
fn findling(w: &mut Werk, m: V, r: f32, dreh: f32) {
    let n = if w.nah { 11 } else { 6 };
    let ring = |weit: f32, y: f32| -> Vec<V> {
        (0..n)
            .map(|k| {
                let a = k as f32 * TAU / n as f32;
                let beule = 1. + 0.10 * (a * 2. + dreh).sin() + 0.06 * (a * 3. + dreh * 5.).cos();
                // Longer across the way than along it, so that a foot finds room.
                m + V(a.sin() * 1.08, 0., a.cos() * 0.96) * (r * weit * beule) + Y * (y + 0.012 * (a + dreh * 3.).sin())
            })
            .collect()
    };
    let ringe = if w.nah { vec![ring(1.22, -0.55), ring(1.1, -0.15), ring(1., -0.055), ring(0.86, -0.01)] } else { vec![ring(1.22, -0.5), ring(0.94, -0.01)] };
    let mut lege = |e: &[V], c: f32| {
        w.flaeche(0.4, Erde, V(1., 1., 1.) * c, e);
        w.bild(Erde, &vec![[LEBEND, 0.]; e.len()]);
    };
    for paar in ringe.windows(2) {
        for k in 0..n {
            let l = (k + 1) % n;
            // Two triangles: a bulging side is not flat.
            lege(&[paar[0][k], paar[0][l], paar[1][l]], 0.95);
            lege(&[paar[0][k], paar[1][l], paar[1][k]], 0.95);
        }
    }
    let oben = &ringe[ringe.len() - 1];
    for k in 0..n {
        lege(&[m, oben[k], oben[(k + 1) % n]], 1.3);
    }
}

fn steg(w: &mut Werk, lang: f32, breit: f32, p: &impl Fn(f32, f32, f32) -> V) {
    let (b, tief) = (breit / 2., tiefe(lang));
    let n = if w.nah { 8 } else { 4 };
    let s = |i: usize| lang * i as f32 / n as f32;
    // Posts down into the bed, a rail to hold on to.
    let m = (lang / 1.7).ceil().max(2.) as usize;
    let pfosten = |i: usize| 0.14 + (lang - 0.28) * i as f32 / m as f32;
    let aussen = b + 0.09;
    for r in [-1., 1.] {
        for i in 0..n {
            w.balken(0.24, Balken, EICHE, p(r * (b - 0.35), -0.19, s(i)), p(r * (b - 0.35), -0.19, s(i + 1)), 0.2, 0.17);
        }
        for i in 0..=m {
            let (u, f) = (p(r * aussen, 0., pfosten(i)), 0.1 + 0.1 * i as f32 / m as f32);
            w.pfahl(f, u - Y * tief, tief + 1., 0.14);
            if w.nah {
                w.kranz(0.62, Balken, HOLZ, u + Y, &[(0.095, 0.), (0.095, 0.025), (0.035, 0.08), (0., 0.08)], 6);
            }
        }
        for i in 0..m {
            let (a, e) = (p(r * aussen, 0., pfosten(i)), p(r * aussen, 0., pfosten(i + 1)));
            w.brett(0.72 + 0.1 * i as f32 / m as f32, HOLZ, a + Y * 0.9, e + Y * 0.9, 0.085);
            if w.nah {
                w.brett(0.84 + 0.1 * i as f32 / m as f32, EICHE * 1.2, a + Y * 0.5, e + Y * 0.5, 0.06);
            }
        }
    }
    // What carries the deck: a cross beam from post to post, over the water with struts against the current.
    for i in 0..=m {
        let q = |x: f32, y: f32| p(x, y, pfosten(i));
        w.balken(0.21, Balken, EICHE * 1.1, q(-aussen - 0.16, -0.37), q(aussen + 0.16, -0.37), 0.17, 0.16);
        if w.nah && i > 0 && i < m {
            for r in [-1., 1.] {
                w.balken(0.22, Balken, EICHE, q(r * aussen, -1.02), q(r * (aussen - 0.62), -0.44), 0.1, 0.09);
            }
        }
    }
    // A sill at each end: there the road runs up against it.
    for s in [0.06, lang - 0.06] {
        w.balken(0.2, Balken, EICHE * 1.15, p(-b - 0.04, -0.2, s), p(b + 0.04, -0.2, s), 0.3, 0.2);
    }
    let n = if w.nah { (lang / 0.235).round() as usize } else { 7 };
    let d = lang / n as f32;
    for i in 0..n {
        let (l, r) = (-b + w.los.zw(-0.04, 0.02), b + w.los.zw(-0.02, 0.04));
        let c = HOLZ * w.los.zw(0.72, 1.08);
        // Each board follows the deck at both of its ends, that is how a deck gets from a slope to level.
        let rand = |x: f32| [(0.03, -0.085), (0.97, -0.085), (0.97, 0.), (0.03, 0.)].map(|(k, y)| p(x, y, d * (i as f32 + k)));
        w.zug(0.32 + 0.35 * i as f32 / n as f32, Brett, c, &[rand(l), rand(r)], false);
    }
}

fn bogen(w: &mut Werk, lang: f32, breit: f32, p: &impl Fn(f32, f32, f32) -> V) {
    let innen = breit / 2. - BRUESTUNG[0];
    let b = innen + 2. * BRUESTUNG[0];
    let n = if w.nah { 18 } else { 8 };
    let tief = tiefe(lang);
    // Each opening is half an ellipse; a long bridge has two and a pier between them, one over a river three.
    let boegen: &[f32] = if lang > 12. {
        &[0.24, 0.5, 0.76]
    } else if lang > 6.8 {
        &[0.32, 0.68]
    } else {
        &[0.5]
    };
    let halb = lang * [0.31, 0.145, 0.102][boegen.len() - 1];
    let rand = |i: usize| lang * i as f32 / n as f32;
    let oben = p(0., 0., lang * boegen[0]).1.min(p(0., 0., lang * boegen[boegen.len() - 1]).1) - 0.34;
    // Where nothing opens the wall goes down into the ground.
    let unten = |s: f32| {
        let x = boegen.iter().map(|b| (s - lang * b) / halb).fold(9f32, |a, x| if x.abs() < a.abs() { x } else { a });
        if x.abs() < 1. { oben * (1. - x * x).sqrt() - 0.02 } else { -tief }
    };
    let ort = |x: f32, y: f32, s: f32| V(x, y, s - lang / 2.);
    // Even steps, with the ends of the arches among them.
    let enden: Vec<f32> = boegen.iter().flat_map(|b| [lang * b - halb, lang * b + halb]).collect();
    let mut stellen: Vec<f32> = (0..=n).map(rand).filter(|s| enden.iter().all(|e| (s - e).abs() > 0.13)).collect();
    for b in boegen {
        stellen.extend([-1., 1.].into_iter().flat_map(|r| [0., 0.001, 0.03, 0.12].map(|k| lang * b + r * (halb - k))));
    }
    stellen.sort_by(f32::total_cmp);
    // From both banks towards the crown.
    let f = |s: f32| 0.12 + 0.3 * (1. - ((s - lang / 2.) / (lang / 2.)).abs());
    for q in stellen.windows(2) {
        let (s, e) = (q[0], q[1]);
        let (u, v) = (unten(s), unten(e));
        for r in [-1., 1.] {
            let [aussen, luft] = [r * b, r * innen];
            let oben = |x: f32, y: f32| [p(x, y, e), p(x, y, s)];
            let [i, h] = oben(aussen, BRUESTUNG[1]);
            w.aussen(f(s), Bruchstein, SAND, [ort(aussen, u, s), ort(aussen, v, e), i, h], ort(0., 0.3, s));
            // The inner face of the parapet looks at the road.
            let [i, h] = oben(luft, BRUESTUNG[1]);
            let [k, l] = oben(luft, -0.1);
            w.aussen(0.6, Bruchstein, SAND * 0.94, [l, k, i, h], ort(r * (b + 1.), 0.3, s));
            // As long as there is no road one sees the back of the wall and of the arch.
            w.aussen(f(s), Bruchstein, SAND * 0.8, [ort(luft, u, s), ort(luft, v, e), k, l], ort(r * (b + 1.), 0., s));
        }
        // The rubble the road will lie on.
        let schutt = |s: f32, y: f32| [0.02 - b, b - 0.02].map(|x| ort(x, if y > -0.4 { (y + 0.28).min(p(x, -0.08, s).1) } else { p(x, -0.3, s).1 }, s));
        let ([a, b2], [c, d]) = (schutt(s, u), schutt(e, v));
        w.aussen(f(s), Bruchstein, SAND * 0.7, [a, c, d, b2], ort(0., -9., s));
        if u > -0.4 && v > -0.4 {
            w.aussen(f(s), Bruchstein, SAND * 0.72, [ort(-b, u, s), ort(-b, v, e), ort(b, v, e), ort(b, u, s)], ort(0., u + 2., s));
        }
    }
    // The faces across: at both ends against the road, and under the arches where they stand on their piers.
    let quer = |w: &mut Werk, s: f32, oben: [V; 2], nach: f32, c: V| {
        w.aussen(f(s), Bruchstein, c, [ort(-b, -tief, s), ort(b, -tief, s), oben[1], oben[0]], ort(0., 0., s - nach));
    };
    for (s, nach) in [(0., -1.), (lang, 1.)] {
        quer(w, s, [-b, b].map(|x| p(x, -0.04, s)), nach, SAND * 0.9);
    }
    for m in boegen {
        for nach in [-1., 1.] {
            let s = lang * m - nach * halb;
            // Up behind the vault, or light falls through the joint.
            quer(w, s, [-b, b].map(|x| ort(x, 0.06, s)), nach, SAND * 0.8);
        }
    }
    // Dressed stones around the arch, proud of the wall, long and short in turn, and the keystone.
    let keile = if w.nah { 13 } else { 7 };
    // Equally long along the curve, on a flat arch equal angles would crush the lowest ones.
    let mut bis = vec![0f32];
    for k in 1..=60 {
        let (s, c) = (PI * (k as f32 - 0.5) / 60.).sin_cos();
        bis.push(bis[k - 1] + (halb * s).hypot(oben * c));
    }
    let winkel = |t: f32| {
        let weit = t.clamp(0., 1.) * bis[60];
        let k = bis.partition_point(|b| *b < weit).clamp(1, 60);
        PI * (k as f32 - 1. + (weit - bis[k - 1]) / (bis[k] - bis[k - 1])) / 60.
    };
    for (i, mitte) in boegen.iter().flat_map(|b| (0..keile).map(move |i| (i, lang * (b - 0.5)))) {
        let a = |k: f32| winkel((i as f32 + k) / keile as f32);
        let auf = |a: f32, weit: f32| V(0., (oben + weit) * a.sin() - 0.02, mitte - (halb + weit) * a.cos());
        let schluss = i == keile / 2;
        let c = if schluss { WERKSTEIN * 1.1 } else { steinton(w) };
        let hoch = if schluss { 0.31 } else { [0.27, 0.22][i % 2] };
        let zeit = 0.16 + 0.2 * (1. - (2. * i as f32 / (keile - 1) as f32 - 1.).abs());
        let raus = if schluss { 0.075 } else { 0.05 };
        for r in [-1., 1.] {
            let q = |k: f32| [auf(a(k), -0.012), auf(a(1. - k), -0.012), auf(a(1. - k), hoch), auf(a(k), hoch)];
            let ringe = [q(0.015).map(|q| q + X * (r * (b - 0.05))), q(0.05).map(|q| q + X * (r * (b + raus)))];
            keil(w, zeit, c, &ringe, r);
        }
    }
    // Between each two of them stands a pier.
    for q in boegen.windows(2) {
        let (mitte, breit) = (lang * ((q[0] + q[1]) / 2. - 0.5), lang * (q[1] - q[0]) - 2. * halb);
        for r in [-1., 1.] {
            eisbrecher(w, r, b, breit / 2. + 0.12, mitte, tief);
        }
    }
    // Coping stones that lap over on both sides, and a stout pillar at each end of them.
    let m = if w.nah { (lang / 0.62).round() as usize } else { 4 };
    for r in [-1., 1.] {
        let x = r * (innen + BRUESTUNG[0]);
        for i in 0..m {
            let c = if w.nah { steinton(w) * 1.08 } else { WERKSTEIN };
            let k = 0.012;
            let quer =
                |s: f32| [(-0.18, BRUESTUNG[1] - 0.01), (0.18, BRUESTUNG[1] - 0.01), (0.15, BRUESTUNG[1] + 0.1), (-0.15, BRUESTUNG[1] + 0.1)].map(|(q, y)| p(x, y, s) + X * q);
            let (s, e) = (lang * (i as f32 + k) / m as f32, lang * (i as f32 + 1. - k) / m as f32);
            w.zug(0.78 + 0.1 * i as f32 / m as f32, Erde, c, &[quer(s), quer((s + e) / 2.), quer(e)], false);
        }
        for s in [0., lang] {
            pfeiler(w, p(x, 0., s));
        }
    }
    // The road itself: laid stones over a bed.
    for i in 0..n {
        let (s, e) = (rand(i), rand(i + 1));
        // It may be twisted, so left and right of the middle for themselves.
        for (l, r) in [(-innen, 0.), (0., innen)] {
            w.aussen(0.5, Erde, if w.nah { BODEN * 0.62 } else { V(1.3, 0.96, 0.62) }, [p(l, -0.03, s), p(l, -0.03, e), p(r, -0.03, e), p(r, -0.03, s)], p(0., -2., s));
        }
    }
    if w.nah {
        pflaster(w, lang, innen, p);
    }
}
/// One stone of the arch, `r` says to which side it looks.
fn keil(w: &mut Werk, f: f32, c: V, [hinten, vorn]: &[[V; 4]; 2], r: f32) {
    let m = (hinten[0] + hinten[2]) * 0.5;
    w.aussen(f, Erde, c, *vorn, m - X * r);
    for i in 0..4 {
        let j = (i + 1) % 4;
        w.aussen(f, Erde, c * 0.84, [hinten[i], hinten[j], vorn[j], vorn[i]], m);
    }
}
/// Laid like the road that leads up to it: rows of worn slabs across, none of them quite straight.
fn pflaster(w: &mut Werk, lang: f32, innen: f32, p: &impl Fn(f32, f32, f32) -> V) {
    const TON: [V; 6] = [V(1.62, 1.2, 0.78), V(1.46, 1.02, 0.63), V(1.3, 1.02, 0.74), V(1.58, 1.08, 0.62), V(1.22, 0.82, 0.54), V(1.12, 0.94, 0.76)];
    let reihen = (lang / 0.5).round() as usize;
    let tief = lang / reihen as f32;
    for i in 0..reihen {
        // Where the joints of this row are, the first and the last at the parapets.
        let mut fugen = vec![-innen];
        let mut x = -innen + w.los.zw(0.3, 0.75);
        while x < innen - 0.3 {
            fugen.push(x);
            x += w.los.zw(0.46, 0.8);
        }
        fugen.push(innen);
        for q in fugen.windows(2) {
            let c = TON[w.los.zw(0., 5.99) as usize] * w.los.zw(0.66, 0.84);
            let (m, h, hoch) = ((q[0] + q[1]) / 2., (q[1] - q[0]) / 2., w.los.zw(-0.004, 0.012));
            let ecken =
                [(-0.86, -0.9), (0.86, -0.92), (0.99, 0.05), (0.86, 0.9), (-0.86, 0.92), (-0.99, -0.05)].map(|(s, t)| (s + w.los.zw(-0.05, 0.01), t + w.los.zw(-0.06, 0.05)));
            let ring = |k: f32, y: f32| ecken.map(|(s, t)| p(m + s * h * k, y, ((i as f32 + 0.5 + t * k * 0.5) * tief).clamp(0., lang)));
            let (fuss, kante, oben) = (ring(1., -0.05), ring(0.99, hoch - 0.016), ring(0.93, hoch));
            let f = 0.6 + 0.28 * i as f32 / reihen as f32;
            for paar in [[&fuss, &kante], [&kante, &oben]] {
                for k in 0..6 {
                    let l = (k + 1) % 6;
                    w.aussen(f, Erde, c * 0.74, [paar[0][k], paar[0][l], paar[1][l], paar[1][k]], p(m, -0.4, (i as f32 + 0.5) * tief));
                }
            }
            let [a, b, c1, d, e, g] = oben;
            for t in [[a, b, c1, g], [g, c1, d, e]] {
                w.aussen(f, Erde, c, t, p(m, -2., (i as f32 + 0.5) * tief));
            }
        }
    }
}
/// The pillar at the end of a parapet: three dressed stones and a cap. `u` on the road.
fn pfeiler(w: &mut Werk, u: V) {
    w.block(0.2, Bruchstein, SAND * 0.95, u - Y * (TIEF / 2. + 0.05), V(0.46, TIEF - 0.1, 0.46));
    let lagen = if w.nah { 3 } else { 1 };
    let hoch = 0.78 / lagen as f32;
    for k in 0..lagen {
        let c = if w.nah { steinton(w) } else { WERKSTEIN };
        let breit = if lagen == 1 { 0.47 } else { 0.47 + w.los.zw(-0.015, 0.02) };
        w.block(0.5 + 0.05 * k as f32, Erde, c, u + Y * (-0.12 + hoch * (k as f32 + 0.5)), V(breit, hoch - 0.012, breit));
    }
    let platte = |r: f32, y: f32| [V(-r, y, -r), V(r, y, -r), V(r, y, r), V(-r, y, r)].map(|q| u + q);
    let ringe = [platte(0.27, 0.66), platte(0.285, 0.73), platte(0.23, 0.79), platte(0.02, 0.9)];
    for q in ringe.windows(2) {
        for i in 0..4 {
            let j = (i + 1) % 4;
            w.aussen(0.9, Erde, WERKSTEIN * 1.06, [q[0][i], q[0][j], q[1][j], q[1][i]], u + Y * 0.6);
        }
    }
    w.aussen(0.9, Erde, WERKSTEIN * 0.6, ringe[0], u + Y * 0.8);
}
/// Before a pier a wedge parts the current, with a sloping lid.
fn eisbrecher(w: &mut Werk, r: f32, b: f32, halb: f32, mitte: f32, tief: f32) {
    let (vor, y) = (0.62, 0.12);
    let grund = |y: f32| [V(r * (b - 0.02), y, mitte - halb), V(r * (b + vor), y, mitte), V(r * (b - 0.02), y, mitte + halb)];
    let (tief, hoch) = (grund(-tief), grund(y));
    let m = V(r * b, y, mitte);
    for (i, j) in [(0, 1), (1, 2)] {
        w.aussen(0.14, Bruchstein, SAND * 0.9, [tief[i], tief[j], hoch[j], hoch[i]], m);
        // The lid is one stone, a hand wider than what it covers.
        let rand = grund(y).map(|q| q + V(r * 0.05, 0., 0.05 * (q.2 - mitte).signum() * (q.2 != mitte) as u8 as f32));
        let spitze = V(r * (b - 0.02), y + 0.5, mitte);
        let oben = rand.map(|q| q + Y * 0.09);
        w.aussen(0.2, Erde, WERKSTEIN * 0.9, [rand[i], rand[j], oben[j], oben[i]], m);
        w.aussen(0.2, Erde, WERKSTEIN, [oben[i], oben[j], spitze, spitze], m);
    }
}
