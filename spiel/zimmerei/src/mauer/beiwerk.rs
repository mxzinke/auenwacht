//! What stands and grows about a wall: hay, barrels, lanterns, shields, ivy and bushes.
use super::*;

/// A heap of hay: loose tufts hanging over each other, some of it on the ground around.
pub(super) fn heu(w: &mut Werk, p: V, r: f32, h: f32) {
    w.kranz(0.95, Stroh, STROH * 0.55, p, &[(r * 0.8, 0.), (r * 0.84, h * 0.3), (r * 0.6, h * 0.62), (r * 0.26, h * 0.84), (0., h * 0.88)], 12);
    for i in 0..230 {
        let t = ((i as f32 + 0.5) / 230.).powf(0.8);
        let d = kreis(i as f32 * 2.4 + w.los.zw(-0.3, 0.3));
        // Around the heap from the bottom to the top, the way the fork has thrown it.
        let q = (1. - t.powf(1.7)).sqrt();
        let m = p + d * (r * (0.1 + 0.78 * q) * w.los.zw(0.92, 1.1)) + Y * (h * (0.06 + 0.9 * t));
        let quer = Y.kreuz(d);
        let faellt = (d * w.los.zw(0.25, 0.8) - Y * (0.25 + 0.7 * q) + quer * w.los.zw(-0.9, 0.9)).eins();
        let (l, b) = (w.los.zw(0.14, 0.3), w.los.zw(0.022, 0.05));
        let seite = quer * b;
        let c = STROH * w.los.zw(0.7, 1.35);
        let e = m + faellt * l;
        let e = V(e.0, e.1.max(0.015), e.2);
        w.flaeche(0.955, Stroh, c, &[m - seite, e, m + seite]);
        w.flaeche(0.955, Stroh, c * 0.8, &[m + seite, e, m - seite]);
    }
}
/// What people leave under the boards: on the ground, clear of the foot of the wall by `ab`, and not in the brook.
pub(super) fn kram(w: &mut Werk, b: &Wehrbau, x: f32, wahl: u64, ab: f32) {
    let Some(x) = b.neben_pforte(x, 0.75) else { return };
    // Not in the brook and not where the ladder stands.
    if b.gewoelbe().is_some_and(|g| g.bei(x, 1.4)) || b.luecke.is_some_and(|g| (x - g).abs() < 1.3) {
        return;
    }
    // And nobody puts a bench into the lake.
    if b.auslauf.iter().flatten().filter_map(|a| a.wasser).any(|w| b.boden(x) < w + 0.3) {
        return;
    }
    // Bending lifts everything by the line between the ends.
    let t = x / b.laenge + 0.5;
    let y = b.boden(x) - b.grund[0] * (1. - t) - b.grund[1] * t;
    w.lokal(V(0., y, -ab), X, |w| dinge(w, x, wahl));
}
/// A stone as it breaks: five or six uneven sides, a flat top and no edge like another. It lies on `p`.
pub(super) fn brocken(w: &mut Werk, f: f32, c: V, p: V, r: f32) {
    let n = if w.nah { 6 } else { 4 };
    let dreh = w.los.zw(0., 6.);
    let hoch = r * w.los.zw(0.6, 1.05);
    let schief = V(w.los.zw(-0.2, 0.2), 0., w.los.zw(-0.2, 0.2)) * r;
    let ecken: Vec<[V; 3]> = (0..n)
        .map(|i| {
            let d = kreis(dreh + (i as f32 + w.los.zw(-0.22, 0.22)) * TAU / n as f32) * (r * w.los.zw(0.78, 1.08));
            let y = hoch * w.los.zw(0.5, 0.82);
            [p + d * 0.86 - Y * (r * 0.2), p + d + Y * y + schief * 0.5, p + d * 0.62 + schief + Y * (hoch * w.los.zw(0.88, 1.05))]
        })
        .collect();
    let mitte = p + Y * (hoch * 0.4);
    for i in 0..n {
        let (a, b) = (ecken[i], ecken[(i + 1) % n]);
        let ton = c * w.los.zw(0.88, 1.08);
        w.aussen(f, Erde, ton, [a[0], b[0], b[1], a[1]], mitte);
        w.aussen(f, Erde, ton * 1.08, [a[1], b[1], b[2], a[2]], mitte);
        let deckel = [a[2], b[2], p + schief + Y * (hoch * 0.98)];
        let oben = (deckel[1] - deckel[0]).kreuz(deckel[2] - deckel[0]).1 > 0.;
        w.flaeche(f, Erde, c * 1.12, &if oben { deckel } else { [deckel[1], deckel[0], deckel[2]] });
    }
}
pub(super) fn dinge(w: &mut Werk, x: f32, wahl: u64) {
    if !w.nah {
        // Few corners, but the shape is right: this is also what throws the shadow close by.
        let c = HOLZ * 0.8;
        match wahl % 7 {
            0 => {
                for (d, y) in [(-0.33, 0.), (0.33, 0.), (0.02, 0.62)] {
                    w.kranz(0.95, Brett, c, V(x + d, y, -1.02), &[(0.28, 0.), (0.28, 0.6), (0., 0.6)], 5);
                }
            }
            1 => w.block(0.95, Brett, c, V(x, 0.3, -1.06), V(0.9, 0.6, 0.6)),
            2 => w.kranz(0.95, Brett, STROH * 0.55, V(x, 0., -1.04), &[(0.52, 0.), (0.42, 0.45), (0., 0.84)], 6),
            3 => {
                w.block(0.95, Brett, c, V(x, 0.42, -1.12), V(1.5, 0.07, 0.36));
                for r in [-0.55, 0.55] {
                    w.tafel(0.95, Brett, c, V(x + r, 0.2, -1.12), Y * 0.2, Z * 0.15);
                }
            }
            4 => w.block(0.95, Brett, c, V(x, 0.28, -1.08), V(1.05, 0.56, 0.65)),
            5 => {
                w.block(0.95, Balken, EICHE, V(x, 0.95, -0.92), V(1.2, 0.08, 0.1));
                for r in [-0.52, 0.52] {
                    w.block(0.95, Balken, EICHE, V(x + r, 0.45, -0.92), V(0.09, 1.1, 0.09));
                }
            }
            _ => {}
        }
        return;
    }
    match wahl % 7 {
        0 => {
            for (i, d) in [-0.33, 0.33, 0.02].into_iter().enumerate() {
                let p = V(x + d, if i == 2 { 0.62 } else { 0. }, -1.02);
                fass(w, p);
            }
        }
        1 => w.lokal(V(x, 0., -1.06), X, |w| zier::kiste(w, 0.9)),
        2 => {
            // Hay for the horses of the guard, who has none.
            heu(w, V(x, 0., -1.04), 0.52, 0.84);
        }
        3 => dorf::bank(w, V(x, 0., -1.12), 1.5),
        4 => {
            // Firewood.
            for i in 0..14 {
                let (r, k) = (i / 5, i % 5);
                let p = V(x - 0.5, 0.1 + r as f32 * 0.17, -0.82 - k as f32 * 0.13);
                let c = HOLZ * w.los.zw(0.6, 1.);
                let lang = w.los.zw(0.95, 1.1);
                w.rund(0.95, Balken, c, p, p + X * lang, 0.08);
            }
        }
        5 => {
            // Spears in a rack.
            w.block(0.93, Balken, EICHE, V(x, 0.95, -0.92), V(1.2, 0.08, 0.1));
            for r in [-0.52, 0.52] {
                w.block(0.925, Balken, EICHE, V(x + r, 0.45, -0.92), V(0.09, 1.1, 0.09));
            }
            for i in 0..4 {
                let u = V(x - 0.42 + i as f32 * 0.28, 0., -1.12);
                let o = u + V(w.los.zw(-0.04, 0.04), 1.75, 0.3);
                w.brett(0.95, HOLZ, u, o, 0.035);
                w.kranz(0.96, Eisen, METALL * 4., o, &[(0.045, 0.), (0., 0.22)], 4);
            }
        }
        _ => {}
    }
}
pub(super) fn fass(w: &mut Werk, p: V) {
    let n = if w.nah { 11 } else { 5 };
    w.kranz(0.95, Brett, HOLZ * 0.9, p, &[(0.24, 0.), (0.3, 0.3), (0.24, 0.6), (0., 0.6)], n);
    if w.nah {
        for y in [0.12, 0.42] {
            w.kranz(0.955, Eisen, METALL * 2., p, &[(0.288, y), (0.3, y + 0.05)], n);
        }
    }
}
/// A lantern on an arm, looking inwards over the walk.
pub(super) fn laterne(w: &mut Werk, bau: &mut Bau, p: V) {
    w.lokal(p, -X, |w| {
        if w.nah {
            w.brett(0.93, EICHE, V(0., 0.32, -0.22), V(0., 0.42, 0.1), 0.06);
        }
        let mut dort = Bau { lichter: vec![], ..leer() };
        dorf::lampe(w, &mut dort, V(0., 0.12, 0.));
    });
    bau.lichter.push((p + V(0., 0.1, -0.2)).ort());
}
pub(super) fn leer() -> Bau {
    Bau {
        dachdecker: None,
        form: None,
        dreht: vec![],
        nah: vec![],
        fern: vec![],
        mass: [0.; 2],
        hoehe: 0.,
        tuer: [0.; 2],
        blatt: None,
        treppe: None,
        hof: vec![],
        plaetze: vec![],
        lichter: vec![],
        rauch: vec![],
        dampf: vec![],
        stufen: vec![],
        ohne: 0,
        schild: Default::default(),
        steht: Default::default(),
    }
}
pub(super) fn schild(w: &mut Werk, m: V, r: f32, a: V, b: V) {
    let n = if w.nah { 12 } else { 6 };
    for j in 0..n {
        let d = |j: usize| {
            let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
            V(c, s, 0.)
        };
        let (u, v) = (d(j), d(j + 1));
        w.flaeche(0.96, Balken, if (j * 4 / n) % 2 == 0 { a } else { b }, &[m + Z * 0.1, m + u * r, m + v * r]);
        if w.nah {
            w.flaeche(0.96, Eisen, METALL * 2.4, &[m + u * r, m + u * (r + 0.035) - Z * 0.05, m + v * (r + 0.035) - Z * 0.05, m + v * r]);
        }
    }
    if w.nah {
        w.kranz(0.965, Eisen, GOLD * 0.8, m + V(0., -0.05, 0.1), &[(0.07, 0.), (0.07, 0.1), (0., 0.13)], 6);
    }
}

/// Leaves climbing up a wall, thick at the foot and thin at the top. The frame lies on the wall.
pub(crate) fn bewuchs(w: &mut Werk, x: f32, breit: f32, hoch: f32) {
    // From afar fewer and larger leaves cover as much of the wall, still small enough to be a shrub and not shards.
    let n = if w.nah { (breit * hoch * 68.) as usize } else { (breit * hoch * 10.) as usize + 3 };
    for i in 0..n {
        let t = ((i as f32 + 0.5) / n as f32).powf(1.25);
        let u = w.los.zw(-1., 1.);
        let q = x + breit * 0.5 * u * (1. - 0.62 * t) + 0.24 * (t * 5. + x).sin();
        let m = V(q, 0.05 + hoch * t * (1. - 0.25 * u * u), w.los.zw(0.03, 0.12));
        let r = if w.nah { w.los.zw(0.055, 0.105) } else { w.los.zw(0.15, 0.25) };
        let farbe = V(0.2, 0.43, 0.055) * w.los.zw(0.5, 1.35);
        let (a, k) = (w.los.zw(-0.6, 0.6), w.los.zw(-0.05, 0.05));
        let (s, c) = a.sin_cos();
        let d = |u: f32, v: f32, z: f32| m + V(u * c - v * s, u * s + v * c, z) * r;
        if w.nah {
            // Three lobes, the tip mostly downwards, every leaf held a little differently to the light.
            let kipp = w.los.zw(-0.35, 0.45);
            let l = |u: f32, v: f32, z: f32| d(u, -v, z + v * kipp);
            let mut blatt = [l(0., -0.7, 0.1), l(-0.95, -0.4, k * 4.), l(-0.42, 0.08, 0.12), l(0., 1.1, 0.), l(0.42, 0.08, 0.12), l(0.95, -0.4, k * -4.)];
            if (blatt[2] - blatt[0]).kreuz(blatt[3] - blatt[0]).2 < 0. {
                blatt.reverse();
            }
            w.flaeche(0.97 + 0.02 * t, Pflanze, farbe, &blatt);
            continue;
        }
        w.flaeche(0.97 + 0.02 * t, Pflanze, farbe, &[d(0., -1.1, 0.3), d(0.8, 0., k), d(0., 0.95, -0.2), d(-0.8, 0., -k)]);
    }
}
/// A low bush of single leaves: lumpy, ragged at the rim, and no two alike.
pub(super) fn busch(w: &mut Werk, p: V, r: f32) {
    let n = if w.nah { 120 } else { 20 };
    let (a, b) = (w.los.zw(0., 6.), w.los.zw(0., 6.));
    for i in 0..n {
        let t = i as f32 * 2.399;
        let d = kreis(t);
        let y = (i as f32 + 0.5) / n as f32;
        let q = (1. - y * y).sqrt();
        // Three or four shoots push out further than the rest, and leaves lie at every depth.
        let beule = 1. + 0.2 * (3. * t + a).sin() * q + 0.14 * (5. * y + 2. * t + b).sin();
        let tief = beule * w.los.zw(0.66, 1.08);
        let m = p + d * (r * q * tief) + Y * (r * 0.95 * y * tief + 0.03);
        let farbe = V(0.2, 0.36, 0.06) * w.los.zw(0.6, 1.3) * (0.3 + 0.75 * (tief - 0.5).max(0.) + 0.35 * y);
        let l = if w.nah { r * w.los.zw(0.17, 0.27) } else { r * 0.42 };
        // Every leaf is held its own way, tip outwards and a little down.
        let quer = (Y.kreuz(d) + d * w.los.zw(-0.6, 0.6) + Y * w.los.zw(-0.5, 0.5)).eins();
        let auf = (Y * (q + w.los.zw(-0.5, 0.4)) + d * (0.5 - y * 0.8 + w.los.zw(-0.3, 0.5))).eins();
        let blatt = [m - quer * (l * 0.55), m - auf * (l * 0.8), m + quer * (l * 0.55), m + auf * l];
        w.flaeche(0.96, Pflanze, farbe, &blatt);
    }
}
