//! Round towers: tapering walls, turret rooms and bell-cast roofs laid tile by tile.
//! Everything is built around `m`; the far shape stays just inside the near one, it also casts the shadow.
use super::*;
use std::f32::consts::{PI, TAU};

/// Warm light rubble, its dressed stones, and the odd reddish one.
pub const SAND: V = V(1.5, 1.14, 0.77);
pub const WERKSTEIN: V = V(1.86, 1.43, 0.95);
pub const ROSTSTEIN: V = V(1.16, 0.62, 0.38);
pub const HONIG: V = V(2.72, 1.9, 1.0);
pub const DACHROT: V = V(0.75, 0.145, 0.06);
pub const BLAUHOLZ: V = V(0.2, 0.36, 0.6);
pub const GOLD: V = V(2.3, 1.18, 0.2);

/// Lays the picture of the corners built last by hand.
fn bild(w: &mut Werk, s: Stoff, uv: &[[f32; 2]]) {
    // Iron and earth share a mesh, see `gebogen`.
    let n = w.netze.iter_mut().find(|n| n.stoff == s || matches!((n.stoff, s), (Eisen, Erde) | (Erde, Eisen) | (Tuch, Pflanze) | (Pflanze, Tuch))).unwrap();
    let ab = n.uv.len() - uv.len();
    n.uv[ab..].copy_from_slice(uv);
}

/// A round wall. The courses of stone run on all the way round, `f` grows with the height.
pub fn mantel(w: &mut Werk, f: (f32, f32), s: Stoff, c: V, m: V, profil: &[(f32, f32)], n: usize) {
    ringwand(w, f, s, c, m, profil, 0., TAU, n);
}

/// A round shaft that never shows its hollow inside while it grows.
pub fn schaft(w: &mut Werk, f: (f32, f32), s: Stoff, c: V, profil: &[(f32, f32)], n: usize) {
    mantel(w, f, s, c, X * 0., profil, n);
    if w.nah {
        for (i, &(r, y)) in profil.iter().enumerate().skip(1) {
            let zeit = f.0 + (f.1 - f.0) * (i - 1) as f32 / (profil.len() - 1) as f32;
            w.kranz(zeit, Bruchstein, c * 0.7, Y * (y - 0.02), &[(r - 0.01, 0.), (0., 0.)], n / 2);
        }
    }
}

/// The same as `mantel` for a part of the circle.
#[allow(clippy::too_many_arguments)]
pub fn ringwand(w: &mut Werk, f: (f32, f32), s: Stoff, c: V, m: V, profil: &[(f32, f32)], von: f32, bis: f32, n: usize) {
    let weit = profil.iter().map(|p| p.0).fold(0., f32::max);
    // Whole repeats of the picture, so that no seam shows.
    let bahn = if bis - von > TAU - 0.01 { (TAU * weit * 0.5).round().max(1.) * 2. } else { (bis - von) * weit };
    let mut hoch = profil[0].1;
    for (i, paar) in profil.windows(2).enumerate() {
        let ((r, y), (t, h)) = (paar[0], paar[1]);
        let zeit = f.0 + (f.1 - f.0) * i as f32 / (profil.len() - 1) as f32;
        let k = V(h - y, r - t, 0.).eins();
        let lang = (h - y).hypot(r - t);
        let v = [hoch, hoch, hoch + lang, hoch + lang];
        hoch += lang;
        for j in 0..n {
            let u = [j, j + 1, j + 1, j].map(|j| j as f32 / n as f32);
            let d = u.map(|u| kreis(von + u * (bis - von)));
            let p = [d[0] * r + Y * y, d[1] * r + Y * y, d[2] * t + Y * h, d[3] * t + Y * h].map(|p| m + p);
            let normale = d.map(|d| d * k.0 + Y * k.1);
            let uv: [[f32; 2]; 4] = std::array::from_fn(|i| [u[i] * bahn, v[i]]);
            let ab = if r == 0. { 1..4 } else { 0..if t == 0. { 3 } else { 4 } };
            w.gebogen(zeit, s, c, &p[ab.clone()], &normale[ab.clone()], 0.);
            bild(w, s, &uv[ab]);
        }
    }
}

/// The frame of a round thing at angle `a`, z looks outwards.
pub fn rundum(w: &mut Werk, m: V, a: f32, r: f32, bauen: impl FnOnce(&mut Werk)) {
    let d = kreis(a);
    w.lokal(m + d * r, Y.kreuz(d), bauen);
}

/// A dressed stone set into a wall, `m` on its surface, without the hidden back.
pub fn quader(w: &mut Werk, f: f32, c: V, m: V, b: f32, h: f32, d: f32) {
    let ring = |x: f32, y: f32, z: f32| [m + V(-x, -y, z), m + V(x, -y, z), m + V(x, y, z), m + V(-x, y, z)];
    let fase = (b.min(h) * 0.14).min(0.03);
    let hinten = ring(b * 0.5, h * 0.5, -0.05);
    let vorn = ring(b * 0.5 - fase, h * 0.5 - fase, d);
    w.flaeche(f, Erde, c, &vorn);
    for i in 0..4 {
        let j = (i + 1) % 4;
        w.flaeche(f, Erde, c * 0.9, &[hinten[i], hinten[j], vorn[j], vorn[i]]);
    }
}

/// The same as a frame beside an opening: only its front and flanks.
pub fn rahmenstein(w: &mut Werk, f: f32, c: V, m: V, b: f32, h: f32, d: f32) {
    let p = |x: f32, y: f32, z: f32| m + V(x * b * 0.5, y * h * 0.5, z);
    w.flaeche(f, Erde, c, &[p(-1., -1., d), p(1., -1., d), p(1., 1., d), p(-1., 1., d)]);
    w.flaeche(f, Erde, c * 0.8, &[p(1., -1., d), p(1., -1., -0.05), p(1., 1., -0.05), p(1., 1., d)]);
    w.flaeche(f, Erde, c * 0.8, &[p(-1., -1., -0.05), p(-1., -1., d), p(-1., 1., d), p(-1., 1., -0.05)]);
}

/// Which of the warm tones a single stone has.
pub fn steinton(w: &mut Werk) -> V {
    let c = [WERKSTEIN, SAND, WERKSTEIN * 0.86, V(1.26, 1.04, 0.82), ROSTSTEIN * 1.15, WERKSTEIN][(w.los.zw(0., 5.99)) as usize];
    c * w.los.zw(0.86, 1.08)
}

/// Single stones that stand out of a round wall between two heights.
pub fn buckel(w: &mut Werk, f: f32, m: V, r: impl Fn(f32) -> f32, von: f32, bis: f32, zahl: usize) {
    buckel_offen(w, f, m, r, von, bis, zahl, 0.);
}

/// The same with none of them within the angle `offen` around the front.
#[allow(clippy::too_many_arguments)]
pub fn buckel_offen(w: &mut Werk, f: f32, m: V, r: impl Fn(f32) -> f32, von: f32, bis: f32, zahl: usize, offen: f32) {
    if !w.nah {
        return;
    }
    // Stones that stay in place while a tower grows need the same dice whatever its height: where `r` is 0 there is no wall yet.
    for i in 0..zahl {
        // Two numbers that have nothing to do with each other, or all the stones end up on one line climbing round the tower.
        let a = (i as f32 * 0.5698).fract() * TAU + w.los.zw(-0.3, 0.3);
        let y = von + (bis - von) * ((i as f32 * 0.7549).fract() * 0.92 + 0.04);
        let c = steinton(w);
        let (b, h) = (w.los.zw(0.3, 0.54), w.los.zw(0.2, 0.31));
        if a.rem_euclid(TAU).min(TAU - a.rem_euclid(TAU)) < offen || r(y) <= 0. {
            continue;
        }
        rundum(w, m, a, r(y), |w| quader(w, f, c, Y * y, b, h, 0.026));
    }
}

/// The curve of a roof from the eaves (0) to the tip (1): radius and height as shares.
pub fn schwung(t: f32) -> (f32, f32) {
    let o = 1. - t;
    (0.8 * o + 0.2 * o.powi(5), t)
}

/// Tiles in rings over a curve of radius and height, eaves first, for a part of the circle.
/// Where the radius grows with the height the slope looks inwards.
#[allow(clippy::too_many_arguments)]
pub fn haut(w: &mut Werk, f: (f32, f32), s: Stoff, c: V, m: V, kurve: &dyn Fn(f32) -> (f32, f32), von: f32, bis: f32, mass: f32) {
    // Equal steps along the curve.
    let fein: Vec<_> = (0..=48).map(|i| kurve(i as f32 / 48.)).collect();
    let mut weg = vec![0f32];
    for p in fein.windows(2) {
        weg.push(weg.last().unwrap() + (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1));
    }
    let lang = weg[48];
    let stelle = |l: f32| {
        let i = weg.partition_point(|&x| x < l).clamp(1, 48);
        let (a, b) = (fein[i - 1], fein[i]);
        let t = (l - weg[i - 1]) / (weg[i] - weg[i - 1]);
        V(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, 0.)
    };
    let innen = fein[48].0 > fein[0].0;
    let ganz = bis - von > TAU - 0.01;
    let ort = |p: V, a: f32| m + kreis(a) * p.0.max(0.) + Y * p.1;
    if !w.nah {
        let reihen = ((lang / 1.3).round() as usize).clamp(3, 6);
        // Full circles have a corner on every axis, as wide as the near shape.
        let n = if ganz { if fein[0].0 > 1.5 { 12 } else { 8 } } else { (((bis - von) * fein[0].0 / 1.35).round() as usize).clamp(2, 14) };
        for i in 0..reihen {
            let (a, b) = (stelle(lang * i as f32 / reihen as f32), stelle(lang * (i + 1) as f32 / reihen as f32));
            let spitz = !innen && b.0 < 0.02;
            // The chord of a hollow curve would throw a shadow on the tiles below it.
            let b = if i + 1 < reihen { V(b.0 - if innen { 0. } else { 0.04 }, b.1 - 0.02, 0.) } else { b };
            let a = if i > 0 { V(a.0 - if innen { 0. } else { 0.04 }, a.1 - 0.02, 0.) } else { a };
            let farbe = c * w.los.zw(0.86, 1.1);
            for j in 0..n {
                let (u, v) = (von + (bis - von) * j as f32 / n as f32, von + (bis - von) * (j + 1) as f32 / n as f32);
                let zeit = f.0 + (f.1 - f.0) * i as f32 / reihen as f32;
                let farbe = farbe * (1. + 0.07 * (j as f32 * 2.6 + i as f32).sin());
                if spitz {
                    w.flaeche(zeit, s, farbe, &[ort(a, u), ort(a, v), ort(b, u)]);
                } else if innen {
                    w.flaeche(zeit, s, farbe, &[ort(a, v), ort(a, u), ort(b, u), ort(b, v)]);
                } else {
                    w.flaeche(zeit, s, farbe, &[ort(a, u), ort(a, v), ort(b, v), ort(b, u)]);
                }
            }
        }
        return;
    }
    let reihen = (lang / mass).round().max(3.) as usize;
    let d = lang / reihen as f32;
    if ganz && !innen && fein[0].0 > 1.3 {
        // Boards below: through the wedges between large tiles one would see the sky on the other side. Coarse, for only slivers of them show, and those as dark as the shade between tiles.
        let ring = |t: f32| stelle(lang * t) - V(stelle(lang * t).0 * 0.03, 0.05, 0.);
        for (von, bis) in [(0., 0.2), (0.2, 0.5), (0.5, 1.)] {
            let (a, b) = (ring(von), ring(bis));
            for j in 0..5 {
                let (u, v) = (TAU * j as f32 / 5., TAU * (j + 1) as f32 / 5.);
                let ecken = [ort(a, u), ort(a, v), ort(b, v), ort(b, u)];
                w.flaeche(f.0 + (f.1 - f.0) * von, Brett, c * 0.3, &ecken[..if b.0 < 0.02 { 3 } else { 4 }]);
            }
        }
    }
    for i in 0..reihen {
        let zeit = f.0 + (f.1 - f.0) * i as f32 / reihen as f32;
        let (unten, oben) = (stelle(d * i as f32), stelle((d * (i as f32 + 1.42)).min(lang)));
        let fall = (unten - oben).eins();
        // Out of the slope, in the plane of radius and height.
        let aus = if innen { V(-(oben - unten).1, (oben - unten).0, 0.) } else { V((oben - unten).1, -(oben - unten).0, 0.) }.eins();
        let ton = c * w.los.zw(0.93, 1.06) * if i == 0 { 0.8 } else { 1. };
        let n = (((bis - von) * unten.0.max(0.2) / (mass * 0.98)).round() as usize).max(if ganz { 6 } else { 1 });
        let halb = (i % 2) as f32 * 0.5;
        for j in 0..n + if ganz { 0 } else { i % 2 } {
            let winkel = |x: f32| von + (bis - von) * if ganz { x } else { x.clamp(0., n as f32) } / n as f32;
            let (mut u, mut v) = (winkel(j as f32 - halb), winkel(j as f32 + 1. - halb));
            if innen {
                std::mem::swap(&mut u, &mut v);
            }
            let tief = unten + fall * (d * w.los.zw(0.1, 0.2)) + aus * w.los.zw(0.045, 0.07);
            let (tl, tr, bl, br) = (ort(oben, u), ort(oben, v), ort(tief, u), ort(tief, v));
            let farbe = ton * w.los.zw(0.78, 1.2) * if w.los.zw(0., 1.) < 0.08 { 0.72 } else { 1. };
            let farbe = if s == Schindel { dach::schiefer(farbe, w.los) } else { farbe };
            let mitte = |a: V, b: V, t: f32| a + (b - a) * t;
            let rand = [mitte(tl, bl, 0.82), mitte(bl, br, 0.2), mitte(bl, br, 0.8), mitte(tr, br, 0.82)];
            let platte = [tl, rand[0], rand[1], rand[2], rand[3], tr];
            // At the very tip the upper corners meet.
            let ecken = if oben.0 < 0.03 { 5 } else { 6 };
            w.flaeche(zeit, s, farbe * 1.1, &platte[..ecken]);
            // The overlap shades the upper edge.
            let farben = &mut w.netze.iter_mut().find(|n| n.stoff == s).unwrap().farbe;
            let k = farben.len();
            for x in [k - ecken, k - 1].into_iter().take(ecken - 4) {
                farben[x][..3].iter_mut().for_each(|x| *x *= 0.6);
            }
            let dick = kreis((u + v) * 0.5) * (aus.0 * 0.062) + Y * (aus.1 * 0.062);
            // Raked like the lips of the other roofs, or nobody above would see that a tile is thick.
            let tief = kreis((u + v) * 0.5) * (fall.0 * 0.026) + Y * (fall.1 * 0.026) - dick;
            let normal = kreis((u + v) * 0.5) * aus.0 + Y * aus.1;
            let [a, b, c, d] = rand;
            // Up the sides it thins out to nothing.
            dach::kante(w, zeit, s, farbe, &[a, b + tief, b], normal);
            dach::kante(w, zeit, s, farbe, &[b, b + tief, c + tief, c], normal);
            dach::kante(w, zeit, s, farbe, &[c, c + tief, d], normal);
        }
    }
}

/// Boards under the eaves of a round roof, its ring beam and the rafter ends.
pub fn traufkranz(w: &mut Werk, m: V, r: f32) {
    let n = if w.nah { ((r * 9.) as usize).clamp(14, 30) } else { 9 };
    w.kranz(0.515, Brett, EICHE * 0.8, m, &[(0., -0.03), (r - 0.05, -0.03)], n);
    w.kranz(0.522, Balken, HOLZ * 0.72, m, &[(r - 0.07, -0.14), (r - 0.02, -0.12), (r - 0.02, 0.03)], n);
    // Boards close it until the tiles are up, and never look like the end of one giant trunk.
    w.kranz(0.523, Brett, HOLZ * 0.72, m, &[(r - 0.02, 0.03), (0., 0.03)], n);
    if w.nah {
        let k = (r * 6.).round() as usize;
        for i in 0..k {
            rundum(w, m, TAU * i as f32 / k as f32, 0., |w| w.seiten(0.518, Balken, HOLZ * 0.85, V(0., -0.1, r - 0.24), V(0.1, 0.14, 0.44), &[-Y, X, -X, Z]));
        }
    }
}

/// The bent rafters that carry such a roof while it is still open, up to the share `bis` of its height.
fn sparren(w: &mut Werk, m: V, r: f32, h: f32, bis: f32) {
    if !w.nah || r < 1.2 {
        return;
    }
    // Further up they would come out through the tiles.
    let bis = bis.min(1. - 0.17 / r);
    for i in 0..5 {
        let d = kreis(TAU * (i as f32 + 0.5) / 5.);
        let p = |k: i32| {
            let (a, y) = schwung(bis * [0., 0.36, 1.][k as usize]);
            m + d * (r * a - 0.16).max(0.03) + Y * (h * y - 0.02)
        };
        for k in 0..2 {
            w.brett(0.525, HOLZ * 0.75, p(k), p(k + 1), 0.09);
        }
    }
}

/// A roof like a witch's hat over radius `r`: soffit, rafter ends, tiles, knob. `m` is the middle of the eaves.
pub fn kegel(w: &mut Werk, m: V, r: f32, h: f32, s: Stoff, c: V) {
    traufkranz(w, m, r);
    sparren(w, m, r, h, 0.97);
    let mass = if r > 2.4 {
        0.485
    } else if r > 1.3 {
        0.425
    } else {
        0.32
    };
    let glocke = |t: f32| {
        let (a, y) = schwung(t);
        (r * a, h * y)
    };
    haut(w, (0.725, 0.885), s, c, m, &glocke, 0., TAU, mass);
    knauf(w, m + Y * h, (0.5 + r * 0.16).min(1.1));
}

/// The same roof cut off below the tip for a little open lantern with a bell. Returns its tip.
pub fn laterne(w: &mut Werk, bau: &mut Bau, m: V, r: f32, h: f32, s: Stoff, c: V) -> f32 {
    let bis = 0.8;
    traufkranz(w, m, r);
    sparren(w, m, r, h, bis - 0.02);
    let glocke = |t: f32| {
        let (a, y) = schwung(t * bis);
        (r * a, h * y)
    };
    haut(w, (0.725, 0.885), s, c, m, &glocke, 0., TAU, 0.46);
    let (k, y) = (r * schwung(bis).0, h * bis);
    let p = m + Y * (y - 0.06);
    w.brett(0.49, EICHE, m, p, 0.16);
    let n = if w.nah { 12 } else { 6 };
    w.kranz(0.495, Balken, HOLZ * 0.8, p, &[(0., 0.), (k + 0.1, 0.), (k + 0.16, 0.13), (0., 0.17)], n);
    for i in 0..6 {
        let d = kreis(TAU * (i as f32 + 0.5) / 6.) * k;
        w.brett(0.5, EICHE, p + d + Y * 0.1, p + d + Y * 1.06, 0.1);
    }
    w.brett(0.505, EICHE, p + X * -k + Y * 0.98, p + X * k + Y * 0.98, 0.1);
    // It swings about the beam it hangs from.
    let (joch, r) = (p + Y * 0.98, 0.27);
    if w.nah {
        w.dreh(bau, joch, X, |w| bronze(w, 0.93, Y * -0.62, r));
    } else {
        bronze(w, 0.93, joch - Y * 0.62, r);
    }
    kegel(w, p + Y * 1.08, k + 0.4, h * 0.36, s, c);
    p.1 + 1.08 + h * 0.36
}

/// A bell, `p` in the middle of its rim, hanging about twice its radius high.
pub fn bronze(w: &mut Werk, f: f32, p: V, r: f32) {
    let q = |a: f32, y: f32| (a * r, y * r);
    if w.nah {
        w.kranz(f, Eisen, GOLD * 0.7, p, &[q(0.8, 0.06), q(1., 0.), q(1., 0.2), q(0.8, 0.45), q(0.62, 1.1), q(0.52, 1.6), q(0.3, 1.82), q(0.12, 1.88), q(0.12, 2.3)], 14);
        w.kranz(f, Eisen, METALL, p, &[q(0., 0.4), q(0.82, 0.08)], 8);
        w.rund(f + 0.002, Eisen, METALL, p - Y * r * 0.25, p + Y * r * 0.6, r * 0.16);
    } else {
        w.kranz(f, Eisen, GOLD * 0.7, p, &[q(1., 0.), q(0.55, 1.6), q(0.1, 2.3)], 6);
    }
}

/// Brass collar, ball and pin on the tip of a roof.
pub fn knauf(w: &mut Werk, p: V, g: f32) {
    let n = if w.nah { 9 } else { 4 };
    let q = |r: f32, y: f32| (r * g, y * g);
    if w.nah {
        w.kranz(0.915, Eisen, GOLD * 0.62, p, &[q(0.27, -0.42), q(0.25, -0.12), q(0.3, -0.08), q(0.3, 0.), q(0.12, 0.05), q(0.1, 0.16)], n);
        w.kranz(0.925, Eisen, GOLD, p, &[q(0.08, 0.13), q(0.2, 0.24), q(0.2, 0.36), q(0.06, 0.49), q(0.035, 0.62), q(0., 0.92)], n);
    } else {
        w.kranz(0.92, Eisen, GOLD * 0.8, p, &[q(0.26, -0.38), q(0.2, 0.33), q(0., 0.9)], n);
    }
}

/// Stones that carry what stands out: `n` corbels from radius `r` to `weit`, and the slab on them.
pub fn konsolen(w: &mut Werk, f: f32, m: V, r: f32, weit: f32, n: usize) {
    let tief = ((weit - r) * 1.5).max(0.35);
    if w.nah {
        for i in 0..n {
            rundum(w, m, TAU * i as f32 / n as f32, r - 0.04, |w| {
                let c = steinton(w);
                let b = (TAU * r / n as f32 * 0.42).min(0.3);
                let a = weit - r + 0.02;
                let seite = |x: f32| [V(x, -0.02, 0.), V(x, -tief, 0.), V(x, -tief * 0.72, a * 0.42), V(x, -tief * 0.38, a * 0.62), V(x, -0.02, a)];
                let (l, r) = (seite(-b * 0.5), seite(b * 0.5));
                w.flaeche(f, Erde, c, &l);
                w.flaeche(f, Erde, c, &[r[0], r[4], r[3], r[2], r[1]]);
                for k in 1..4 {
                    w.flaeche(f, Erde, c, &[l[k], r[k], r[k + 1], l[k + 1]]);
                }
            });
        }
    }
    let s = if w.nah { 26 } else { 9 };
    let innen = if w.nah { -0.02 } else { -tief * 0.75 };
    w.kranz(f + 0.004, Erde, WERKSTEIN, m, &[(r - 0.05, innen), (weit + 0.05, -0.02), (weit + 0.07, 0.12), (weit - 0.12, 0.16)], s);
}

/// Merlons round a platform. `r` is their outer radius, `m` the level of the walk.
pub fn zinnen(w: &mut Werk, f: f32, m: V, r: f32, n: usize) {
    let s = if w.nah { 26 } else { 9 };
    mantel(w, (f, f), Bruchstein, SAND, m, &[(r, 0.), (r, 0.62), (r - 0.3, 0.62), (r - 0.3, 0.02)], s);
    for i in 0..n {
        let b = TAU * r / n as f32 * 0.56;
        rundum(w, m, TAU * i as f32 / n as f32, r - 0.15, |w| {
            w.block(f + 0.01, Bruchstein, SAND, Y * 0.88, V(b, 0.56, 0.3));
            if w.nah {
                w.block(f + 0.014, Erde, WERKSTEIN, Y * 1.2, V(b + 0.09, 0.1, 0.4));
            }
        });
    }
}

/// An arched window in wood: glass, bars and a painted frame. `p` is the middle of the sill.
pub fn fenster(w: &mut Werk, p: V, b: f32, h: f32, rahmen: V) {
    let (r, hoch) = (b * 0.5, h - b * 0.5);
    let m = p + Y * hoch;
    w.loch(p + Z * 0.004, r, hoch);
    if !w.nah {
        // The frame in one piece behind the pane: without it the plaster closes in on the way out, and the room turns white.
        let bogen = |r: f32, y: f32, z: f32| [V(-r, y, z), V(r, y, z), V(r, hoch, z), V(r * 0.6, hoch + r * 0.8, z), V(r * -0.6, hoch + r * 0.8, z), V(-r, hoch, z)].map(|q| p + q);
        w.flaeche(0.944, Balken, rahmen, &bogen(r + 0.1, -0.07, 0.012));
        w.flaeche(0.936, Glas, FENSTER, &bogen(r, 0., 0.02));
        return;
    }
    w.tafel(0.936, Glas, FENSTER, p + V(0., hoch * 0.5, 0.02), X * r, Y * (hoch * 0.5));
    let n = 6;
    let d = |i: i32| {
        let (s, c) = (PI * i as f32 / n as f32).sin_cos();
        V(c, s, 0.)
    };
    for i in 0..n {
        let (a, b) = (d(i), d(i + 1));
        // The pane reaches in behind the frame: seen from the side the white wall would shine past it.
        w.flaeche(0.936, Glas, FENSTER, &[m, m + a * (r + 0.06), m + b * (r + 0.06)].map(|p| p + Z * 0.02));
        let z = Z * 0.075;
        let breit = 0.085;
        // Its flanks reach far enough in for a round wall.
        w.flaeche(0.944, Balken, rahmen, &[m + a * (r + breit) + z, m + b * (r + breit) + z, m + b * r + z, m + a * r + z]);
        w.flaeche(0.944, Balken, rahmen * 0.8, &[m + a * (r + breit) - Z * 0.05, m + b * (r + breit) - Z * 0.05, m + b * (r + breit) + z, m + a * (r + breit) + z]);
    }
    for j in [-1., 1.] {
        stiel(w, 0.943, rahmen, p + V(j * (r + 0.042), hoch * 0.5, 0.0125), V(0.085, hoch, 0.125));
    }
    w.block(0.945, Balken, rahmen, p + V(0., -0.03, 0.05), V(b + 0.26, 0.075, 0.17));
    w.tafel(0.948, Balken, rahmen * 0.75, p + V(0., (h - 0.02) * 0.5, 0.032), Y * ((h - 0.02) * 0.5), -X * 0.022);
    w.tafel(0.948, Balken, rahmen * 0.75, p + V(0., hoch, 0.033), X * r, Y * 0.022);
}

/// An upright let into a wall: only its front and flanks.
fn stiel(w: &mut Werk, f: f32, c: V, m: V, d: V) {
    let p = |x: f32, y: f32, z: f32| m + V(x * d.0 * 0.5, y * d.1 * 0.5, z * d.2 * 0.5);
    // The grain runs up it, and round an arch.
    w.flaeche(f, Balken, c, &[p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.), p(-1., -1., 1.)]);
    for s in [-1., 1.] {
        w.flaeche(f, Balken, c, &[p(s, -1., -s), p(s, 1., -s), p(s, 1., s), p(s, -1., s)]);
    }
}

/// The room under the roof: `n` bays of timber and plaster, a window in every one or every other.
#[allow(clippy::too_many_arguments)]
pub fn stube(w: &mut Werk, m: V, r: f32, h: f32, n: usize, jedes: usize, rahmen: V, putz: V) {
    let b = 2. * r * (PI / n as f32).sin();
    let a = r * (PI / n as f32).cos();
    w.kranz(0.462, Balken, rahmen, m, &[(r - 0.1, -0.02), (r + 0.09, 0.), (r + 0.09, 0.2), (r - 0.1, 0.24)], n);
    if !w.nah {
        w.kranz(0.47, Putz, putz, m, &[(r - 0.02, 0.18), (r - 0.02, h)], n);
    }
    for i in 0..n {
        let mitte = TAU * i as f32 / n as f32;
        rundum(w, m, mitte, a, |w| {
            let licht = i % jedes == 0;
            let (u, o) = (0.2, h - 0.14);
            if licht {
                let breit = (b * 0.6).min(0.9);
                // Tall rooms get no taller windows.
                let von = (u + (o - u) * 0.27).max(o - 1.35);
                fenster(w, V(0., von, 0.), breit, (o - von) * 0.93, rahmen);
            }
            if !w.nah {
                return;
            }
            let c = putz * w.los.zw(0.94, 1.04);
            w.tafel(0.6, Putz, c, Y * ((u + o) * 0.5), X * (b * 0.5), Y * ((o - u) * 0.5));
            if licht {
                w.block(0.47, Balken, rahmen, Y * (u + (o - u) * 0.17), V(b * 0.94, 0.09, 0.08));
            } else {
                w.balken(0.468, Balken, rahmen, V(-b * 0.4, u, 0.01), V(b * 0.4, o, 0.01), 0.11, 0.1);
            }
        });
        let c = rahmen * w.los.zw(0.9, 1.1);
        if w.nah {
            rundum(w, m, mitte + PI / n as f32, r - 0.03, |w| stiel(w, 0.465, c, Y * (h * 0.5 + 0.05), V(0.16, h - 0.1, 0.17)));
        } else {
            // Only their faces. Without them a dark timber room would turn into a white one on the way out.
            rundum(w, m, mitte + PI / n as f32, r + 0.02, |w| w.tafel(0.465, Balken, c, Y * (h * 0.5 + 0.05), X * 0.1, Y * (h * 0.5 - 0.05)));
        }
    }
    let kopf = [(r - 0.1, h - 0.16), (r + 0.07, h - 0.16), (r + 0.07, h), (r - 0.1, h)];
    w.kranz(0.475, Balken, rahmen, m, if w.nah { &kopf } else { &kopf[1..3] }, n);
}

/// A turret that hangs on a corner: a stone cup from `y - 1.2`, a room up to `oben`, its own little roof.
pub fn erker(w: &mut Werk, m: V, r: f32, y: f32, oben: f32, dach: f32, c: V) {
    let n = if w.nah { 16 } else { 8 };
    w.kranz(
        0.37,
        Erde,
        WERKSTEIN,
        m,
        &[(0., y - 1.25), (r * 0.42, y - 1.05), (r * 0.5, y - 0.8), (r * 0.72, y - 0.72), (r * 0.78, y - 0.42), (r + 0.02, y - 0.3), (r + 0.02, y)],
        n,
    );
    let stock = ((oben - y) / 2.1).round().max(1.);
    for i in 0..stock as i32 {
        let h = (oben - y) / stock;
        stube(w, m + Y * (y - 0.03 + h * i as f32), r, h + 0.03, ((r * 6.2).round() as usize).max(6), 1, BLAUHOLZ, HONIG);
    }
    kegel(w, m + Y * oben, r + 0.42, dach, Ziegel, c);
}

/// What sits on the shaft of a tower.
#[derive(Clone, Copy, PartialEq)]
pub enum Kopf {
    /// Tiles right on the wall.
    Schlicht,
    /// Merlons on corbels, the roof set back inside them.
    Zinnen,
    /// A half-timbered room, wider than the shaft, this high.
    Stube(f32),
}
pub struct Turm {
    pub r: f32,
    /// Height of the masonry.
    pub h: f32,
    pub kopf: Kopf,
    pub dach: f32,
    pub stoff: Stoff,
    pub farbe: V,
}
impl Turm {
    /// The wall leans in a little. Only the height above ground counts, so a tower that grows keeps its foot.
    pub fn radius(&self, y: f32) -> f32 {
        self.r * (1. - 0.011 * y.max(0.)) + 0.3 * (1. - y / 0.9).clamp(0., 1.).powi(2)
    }
    /// Height and radius of the eaves.
    pub fn traufe(&self) -> (f32, f32) {
        let r = self.radius(self.h);
        match self.kopf {
            Kopf::Schlicht => (self.h, r + 0.34),
            Kopf::Zinnen => (self.h + 0.95, r + 0.05),
            Kopf::Stube(h) => (self.h + h + 0.1, r + 0.72 + 0.06 * self.r),
        }
    }
    pub fn spitze(&self) -> f32 {
        self.traufe().0 + self.dach
    }
    pub fn baue(&self, w: &mut Werk) {
        let o = X * 0.;
        let h = self.h;
        let n = if !w.nah {
            10
        } else if self.r > 1.7 {
            28
        } else {
            18
        };
        // Courses at fixed heights, the last one as high as it comes.
        let mut hoehen = vec![-0.8, 0.12, 0.45, 0.9];
        let mut y = 3.;
        while y < h - 0.7 {
            hoehen.push(y);
            y += 2.1;
        }
        hoehen.push(h);
        if !w.nah {
            hoehen = vec![-0.8, 0.12, 0.9, h];
        }
        let innen = if w.nah { 0. } else { 0.012 };
        let profil: Vec<_> = hoehen.iter().map(|&y| (self.radius(y) - innen, y)).collect();
        schaft(w, (0.09, 0.36), Bruchstein, SAND, &profil, n);
        buckel(w, 0.37, o, |y| if y < h - 0.5 { self.radius(y) } else { 0. }, 0.9, 16., (16. * self.r * 1.25) as usize);
        let r = self.radius(h);
        let (traufe, weit) = self.traufe();
        match self.kopf {
            Kopf::Schlicht => {
                w.kranz(0.39, Erde, WERKSTEIN, o, &[(r - 0.02, h - 0.34), (r + 0.1, h - 0.26), (r + 0.13, h - 0.06), (r - 0.1, h)], n);
                w.kranz(0.505, Balken, EICHE, o, &[(r + 0.05, h - 0.05), (r + 0.05, h)], n);
                kegel(w, Y * traufe, weit, self.dach, self.stoff, self.farbe);
            }
            Kopf::Zinnen => {
                let k = r + 0.36;
                konsolen(w, 0.39, Y * h, r, k, (TAU * r / 0.52) as usize);
                w.kranz(0.4, Erde, WERKSTEIN * 0.8, Y * h, &[(k - 0.1, 0.07), (0., 0.07)], n);
                zinnen(w, 0.41, Y * (h + 0.08), k + 0.04, (TAU * k / 0.98).round() as usize);
                // The roof sits on a low drum behind the walk.
                let d = r - 0.32;
                mantel(w, (0.43, 0.43), Bruchstein, SAND, Y * h, &[(d, 0.05), (d, 0.95)], n);
                kegel(w, Y * traufe, weit, self.dach, self.stoff, self.farbe);
            }
            Kopf::Stube(hoch) => {
                let k = r + 0.3;
                konsolen(w, 0.39, Y * h, r, k, (TAU * r / 0.62) as usize);
                let felder = ((TAU * k / 1.15).round() as usize).clamp(6, 14);
                let Farben { laden, putz, .. } = w.farben;
                stube(w, Y * (h + 0.1), k, hoch, felder, if self.r > 1.7 { 2 } else { 1 }, laden, putz);
                kegel(w, Y * traufe, weit, self.dach, self.stoff, self.farbe);
            }
        }
    }
}
