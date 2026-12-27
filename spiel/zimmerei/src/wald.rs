//! The woodman's shed and the forester's nursery: what stands in them and what grows there.
use super::*;
use std::f32::consts::TAU;

const RINDE: V = V(0.4, 0.21, 0.12);
const NADEL: V = V(0.115, 0.245, 0.06);
/// The pot of a seedling, burnt clay.
const TON: V = V(0.95, 0.36, 0.17);

/// A length of trunk in its bark. From afar it is only round.
pub fn stammholz(w: &mut Werk, f: f32, a: V, b: V, r: f32) {
    if !w.nah {
        return w.rund(f, Balken, RINDE, a, b, r);
    }
    let n = if r > 0.2 { 26 } else { 16 };
    let lagen = (((b - a).lang() / (r * 0.8)) as usize).clamp(2, 6);
    let u = (b - a).eins();
    let x = u.kreuz(if u.1.abs() > 0.9 { Z } else { Y }).eins();
    let y = u.kreuz(x);
    let los: Vec<f32> = (0..n * (lagen + 1)).map(|_| w.los.zw(0., 1.)).collect();
    // Furrow and ridge in turn, none as deep as the next.
    let tief = |i: usize, k: usize| if i.is_multiple_of(2) { 0.02 * los[i + n * k] } else { 0.035 + 0.03 * los[i + n * k] };
    let radial = |i: usize| {
        let (s, c) = ((i as f32 + 0.35 * los[i]) * TAU / n as f32).sin_cos();
        x * c + y * s
    };
    let punkt = |i: usize, k: usize| a + (b - a) * (k as f32 / lagen as f32) + radial(i) * (r * (1. - tief(i, k)));
    let ton = |i: usize, k: usize| RINDE * (1.3 - 9. * tief(i, k));
    for i in 0..n {
        let j = (i + 1) % n;
        for k in 0..lagen {
            w.flaeche(f, Balken, RINDE, &[punkt(j, k), punkt(j, k + 1), punkt(i, k + 1), punkt(i, k)]);
            let um = |i: usize| BORKE + i as f32 * r * TAU / n as f32;
            let laengs = |k: usize| (b - a).lang() * k as f32 / lagen as f32;
            w.bild(Balken, &[[um(i + 1), laengs(k)], [um(i + 1), laengs(k + 1)], [um(i), laengs(k + 1)], [um(i), laengs(k)]]);
            w.toene(Balken, &[ton(j, k), ton(j, k + 1), ton(i, k + 1), ton(i, k)]);
        }
    }
    // The cut: a rim of bark around the pale wood.
    for (k, m, s) in [(lagen, b, 1.), (0, a, -1.)] {
        let innen: Vec<V> = (0..n).map(|i| m + radial(i) * (r * 0.93)).collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let mut p = [innen[i], punkt(i, k), punkt(j, k), innen[j]];
            if s < 0. {
                p.reverse();
            }
            w.flaeche(f, Balken, RINDE * 1.2, &p);
        }
        let mut p = innen;
        if s < 0. {
            p.reverse();
        }
        w.hirnholz(f, HOLZ * 1.1, &p, m);
    }
}

pub fn holzfaeller(w: &mut Werk, bau: &mut Bau) {
    let p = V(0.3, 0.04, -0.455);
    let oben = p + Y * 0.601;
    stammholz(w, 0.951, p, oben, 0.406);
    bau.platz("klotz", oben, 0.);
    if w.nah {
        for _ in 0..11 {
            let (d, l) = (kreis(w.los.zw(0., TAU)), w.los.zw(0.03, 0.075));
            let m = oben + kreis(w.los.zw(0., TAU)) * w.los.zw(0.02, 0.24) + Y * 0.004;
            let q = Y.kreuz(d) * 0.005;
            w.flaeche(0.97, Balken, EICHE * 0.55, &[m - d * l, m + q, m + d * l, m - q]);
        }
        // Sawn lengths within reach of the left hand.
        for (x, y, z, d) in [(-0.41, 0.1, -0.05, 0.1), (-0.2, 0.1, -0.02, -0.06), (0.0, 0.098, 0.06, 0.12), (-0.31, 0.272, -0.02, -0.12), (-0.1, 0.27, 0.03, 0.05)] {
            let (c, l) = (V(x - 0.02, 0.04 + y, z + 0.03), V(d * 0.14, 0., 0.14));
            stammholz(w, 0.9, c - l, c + l, 0.1);
        }
        saegebock(w, V(-1.3, 0.04, 0.45));
    }
    // The rack holds what is split, as high as six loads need.
    let m = V(0., 0.04, -1.23);
    for r in [-1., 1.] {
        w.brett(1., EICHE, m + V(-0.86, 0.1, r * 0.16), m + V(0.86, 0.1, r * 0.16), 0.11);
        for s in [-1., 1.] {
            let q = m + V(0.74 * s, 0., 0.16 * r);
            w.brett(0.943, EICHE, q, q + V(0.03 * s, 1.16, 0.), 0.085);
        }
        w.brett(0.945, EICHE, m + V(r * 0.764, 1.02, -0.25), m + V(r * 0.764, 1.02, 0.25), 0.06);
        if w.nah {
            w.brett(0.946, EICHE, m + V(r * 0.78, 0.6, -0.16), m + V(r * 1.02, 0.02, -0.16), 0.06);
        }
    }
    bau.platz("stapel", m + Y * 0.164, 0.);
}
/// The trestle for sawing to length, a trunk in it cut halfway through.
fn saegebock(w: &mut Werk, m: V) {
    for r in [-1., 1.] {
        for s in [-1., 1.] {
            w.brett(0.93, EICHE, m + V(0.27 * s, 0., 0.26 * r + 0.018 * s), m + V(-0.2 * s, 0.76, 0.26 * r + 0.018 * s), 0.06);
        }
        w.brett(0.935, EICHE, m + V(-0.2 * r, 0.12, -0.3), m + V(-0.2 * r, 0.12, 0.3), 0.045);
    }
    let y = Y * 0.575;
    stammholz(w, 0.94, m + y - Z * 0.52, m + y + Z * 0.4, 0.105);
    // The cut stands open, and what fell out of it lies below.
    w.block(0.95, Balken, EICHE * 0.4, m + y + V(0., 0.055, 0.33), V(0.17, 0.105, 0.012));
    let boden = platz::Boden::von(Holzfaeller);
    platz::wehe(w, m + V(0.03, 0.003, 0.33), 0.3, 0.22, 0.035, HOLZ * 1.1, &boden);
}

/// What grows in the beds. `Laub` stands bare in winter, `Tanne` stays green.
#[derive(Clone, Copy, PartialEq)]
enum Baumart {
    Laub,
    Tanne,
}
pub fn foerster(w: &mut Werk) {
    w.lokal(-Z * 1.14, X, |w| land::unterstand(w, 3.54, 1.36, 2.218, Schindel, GRAUHOLZ));
    for (r, art) in [(-1., Baumart::Tanne), (1., Baumart::Laub)] {
        w.lokal(V(1.038 * r, 0., 0.681), X, |w| beet(w, art));
    }
    if w.nah {
        pflanztisch(w, V(-0.1, 0.013, -1.5));
    } else {
        w.block(1., Brett, HOLZ, V(-0.1, 0.74, -1.5), V(1.9, 0.05, 0.48));
    }
}
/// So high the roots of a young tree sit in their cloth.
pub const BALLEN: f32 = 0.25;
/// The roots with their earth, tied up in old linen for the way into the wood. The tree stands on it at `BALLEN`.
pub fn ballen() -> Vec<Netz> {
    let mut w = gasthof::lose();
    let tuch = V(0.62, 0.4, 0.2);
    w.kranz(1., Tuch, tuch, Y * 0., &[(0.07, 0.), (0.145, 0.025), (0.175, 0.1), (0.15, 0.18), (0.062, BALLEN - 0.02), (0.085, BALLEN + 0.02), (0.12, BALLEN + 0.045)], 13);
    w.kranz(1., Tuch, tuch * 0.6, Y * 0., &[(0.12, BALLEN + 0.045), (0.05, BALLEN)], 13);
    w.kranz(1., Stroh, STROH * 0.6, Y * (BALLEN - 0.02), &[(0.064, -0.014), (0.076, 0.), (0.064, 0.014)], 13);
    w.netze
}
/// A frame of boards with the young trees in it, the oldest at the back.
fn beet(w: &mut Werk, art: Baumart) {
    let [b, t] = [0.67, 1.045];
    const REIHEN: usize = 5;
    let tief = |x: f32| if furche(x) { 0.262 } else { 0.318 };
    if w.nah {
        for r in [-1., 1.] {
            for (i, y) in [0.1, 0.265].into_iter().enumerate() {
                let c = HOLZ * w.los.zw(0.72, 1.);
                let v = w.los.zw(-0.02, 0.03);
                w.balken(0.26 + 0.001 * i as f32, Balken, c, V(-b - 0.04 + v, y, r * t), V(b + 0.04 + v, y, r * t), 0.158, 0.05);
                w.balken(0.262 + 0.001 * i as f32, Balken, c * 0.92, V(r * b, y, -t), V(r * b, y, t), 0.158, 0.05);
            }
            for s in [-1., 1.] {
                w.block(0.25, Balken, EICHE * 1.5, V(r * (b - 0.045), 0.18, s * (t - 0.045)), V(0.07, 0.4, 0.07));
            }
        }
        // Hoed in ridges, damp in the furrows.
        const N: i32 = 6;
        let x = |i: i32| b * i as f32 / N as f32;
        let ton = |i: i32| BODEN * if furche(x(i)) { 0.34 } else { 0.6 };
        for i in -N..N {
            for k in 0..6 {
                let z = |k: i32| t * (k as f32 / 3. - 1.);
                let h = |i: i32, k: i32| tief(x(i)) + 0.013 * ((i * 7 + k * 5) as f32).sin();
                let p = |i: i32, k: i32| V(x(i), h(i, k), z(k));
                w.flaeche(0.19, Erde, BODEN, &[p(i, k + 1), p(i + 1, k + 1), p(i + 1, k), p(i, k)]);
                w.toene(Erde, &[ton(i), ton(i + 1), ton(i + 1), ton(i)]);
            }
        }
    } else {
        w.block(0.19, Erde, BODEN * 0.5, Y * 0.15, V(2. * b, 0.3, 2. * t));
        w.block(0.26, Brett, HOLZ * 0.85, Y * 0.17, V(2. * b + 0.05, 0.34, 2. * t + 0.05));
        w.block(0.261, Erde, BODEN * 0.5, Y * 0.3, V(2. * b - 0.05, 0.09, 2. * t - 0.05));
    }
    for j in 0..REIHEN {
        for (i, x) in [-0.43f32, 0., 0.43].into_iter().enumerate() {
            let nr = i + 3 * j;
            // Every row a year older than the one before it. Some have gone out already.
            let h = [0.86, 0.68, 0.5, 0.33, 0.19][j] * w.los.zw(0.85, 1.12);
            let q = V(x + w.los.zw(-0.03, 0.03), 0.3, t * 0.84 * (j as f32 / 2. - 1.) + w.los.zw(-0.04, 0.04));
            let fehlt = nr == if art == Baumart::Laub { 5 } else { 10 };
            if !fehlt {
                setzling(w, q, h, art, nr);
            }
        }
    }
}
/// Do the hoe's furrows run here, between the rows of plants?
fn furche(x: f32) -> bool {
    (x.abs() - 0.22).abs() < 0.06 || x.abs() > 0.6
}
fn setzling(w: &mut Werk, fuss: V, h: f32, art: Baumart, nr: usize) {
    let dreh = w.los.zw(0., TAU);
    let gruen = if art == Baumart::Laub { GRUEN * w.los.zw(1., 1.5) } else { NADEL * w.los.zw(0.85, 1.25) };
    // Leaf, seen from both sides: its tip takes the light.
    let blatt = |w: &mut Werk, nr: Option<usize>, c: V, b: V, v: V, l: f32, hoch: f32, breit: f32| {
        let s = Y.kreuz(v) * (l * breit);
        // A leaf hangs over, a twig is straight.
        let bug = if breit < 0.1 { 0. } else { 0.6 };
        let auf = |t: f32| b + v * (l * t) + Y * (l * hoch * t * (1. + bug - bug * t));
        let normal = |t: f32| (v + Y * (hoch * (1. + bug - 2. * bug * t))).kreuz(Y.kreuz(v)).eins();
        const RAND: [(f32, f32); 6] = [(0., 0.), (0.3, -0.8), (0.68, -0.85), (1., 0.), (0.68, 0.85), (0.3, 0.8)];
        let mut p = RAND.map(|(t, q)| auf(t) + s * q);
        let mut n = RAND.map(|(t, _)| normal(t));
        w.jungholz(nr, fuss.1, |w| {
            w.gebogen(0.969, Pflanze, c, &p, &n, 0.);
            w.toene(Tuch, &RAND.map(|(t, _)| c * (0.65 + 0.7 * t)));
            p.reverse();
            n.reverse();
            w.gebogen(0.969, Pflanze, c * 0.7, &p, &n.map(|n| -n), 0.);
        });
    };
    // A twig of a fir: needles to both sides of it, the light green ones at the tip.
    let zweig = |w: &mut Werk, c: V, b: V, v: V, l: f32, hoch: f32| {
        const PAARE: usize = 4;
        let s = Y.kreuz(v);
        let auf = |t: f32| b + v * (l * t) + Y * (l * hoch * t * (1.5 - 0.5 * t));
        w.jungholz(None, fuss.1, |w| {
            for k in 0..PAARE {
                let t = k as f32 / PAARE as f32;
                let breit = l * 0.3 * (1. - 0.6 * t);
                for r in [-1., 1.] {
                    let aussen = auf(t + 0.36) + s * (r * breit) - Y * (0.12 * breit);
                    let (dunkel, hell) = (c * (0.55 + 0.5 * t), c * (0.95 + 0.75 * t));
                    let mut p = [(auf(t), dunkel), (aussen, hell), (auf(t + 0.3), dunkel)];
                    if r > 0. {
                        p.swap(1, 2);
                    }
                    w.flaeche(0.969, Pflanze, c, &p.map(|q| q.0));
                    w.toene(Tuch, &p.map(|q| q.1));
                    // From below one only looks under the raised ones.
                    if hoch > 0. {
                        p.swap(1, 2);
                        w.flaeche(0.969, Pflanze, c * 0.6, &p.map(|q| q.0));
                    }
                }
            }
        });
    };
    match art {
        Baumart::Laub => {
            if !w.nah {
                return w.jungholz(Some(nr * 3), fuss.1, |w| w.kranz(0.969, Pflanze, gruen, fuss, &[(0.05, h * 0.2), (0.12 + 0.12 * h, h * 0.55), (0., h)], 5));
            }
            w.jungholz(None, fuss.1, |w| w.kranz(0.935, Pflanze, V(0.27, 0.17, 0.09), fuss, &[(0.007 + 0.009 * h, 0.), (0.003, h * 0.94)], 5));
            let n = 6 + (26. * h) as usize;
            for k in 0..n {
                let u = k as f32 / n as f32;
                let v = kreis(dreh + k as f32 * 2.4);
                let l = (0.075 + 0.11 * h.sqrt()) * w.los.zw(0.8, 1.15);
                // Taller ones carry their leaves on twigs.
                let zweig = 0.17 * h * (1. - u) * w.los.zw(0.4, 1.);
                let b = fuss + Y * (h * (0.3 + 0.68 * u)) + v * zweig;
                if zweig > 0.03 {
                    // It stays when the leaf is gone.
                    let von = b - v * zweig - Y * (zweig * 0.5);
                    blatt(w, None, V(0.27, 0.17, 0.09), von, v, zweig * 1.1, 0.5, 0.05);
                }
                let (c, hoch) = (gruen * w.los.zw(0.82, 1.2), w.los.zw(-0.05, 0.45));
                blatt(w, Some(nr * 11 + k * 7), c, b, v, l, hoch, 0.29);
            }
        }
        Baumart::Tanne => {
            let etagen = if w.nah { 3 + (5. * h) as usize } else { 2 };
            if w.nah {
                w.jungholz(None, fuss.1, |w| w.kranz(0.935, Pflanze, V(0.2, 0.12, 0.07), fuss, &[(0.008 + 0.012 * h, 0.), (0.004, h * 0.9)], 5));
            }
            for e in 0..etagen {
                let u = e as f32 / etagen as f32;
                let (y, r) = (h * (0.1 + 0.8 * u), (0.05 + 0.3 * h) * (1. - 0.8 * u));
                let hoch = h * 0.9 / etagen as f32;
                if !w.nah {
                    w.jungholz(None, fuss.1, |w| w.kranz(0.969, Pflanze, gruen * (0.9 + 0.3 * u), fuss + Y * y, &[(r, 0.), (0., hoch * 1.6)], 5));
                    continue;
                }
                let zweige = 12 - 5 * e / etagen;
                for k in 0..zweige {
                    let v = kreis(dreh + e as f32 * 0.9 + TAU * (k as f32 + w.los.zw(-0.12, 0.12)) / zweige as f32);
                    // The youngest twigs point upwards, the old ones hang.
                    let (c, l) = (gruen * w.los.zw(0.85, 1.15), r * w.los.zw(0.85, 1.1));
                    zweig(w, c, fuss + Y * (y + hoch * 0.35), v, l, -0.25 + 0.8 * u);
                }
            }
            if w.nah {
                for k in 0..3 {
                    zweig(w, gruen * 1.3, fuss + Y * (h * 0.84), kreis(dreh + k as f32 * TAU / 3.), h * 0.07 + 0.02, 2.2);
                }
            }
        }
    }
}
/// Where the seedlings are potted before they go out into the forest.
fn pflanztisch(w: &mut Werk, m: V) {
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.35, m + V(x * 0.84, 0., z * 0.17), 0.72, 0.075);
        }
        w.brett(0.36, EICHE, m + V(x * 0.84, 0.22, -0.17), m + V(x * 0.84, 0.22, 0.17), 0.055);
    }
    for (i, z) in [-0.16, 0., 0.16].into_iter().enumerate() {
        w.balken(0.93, Balken, HOLZ * [0.8, 0.95, 0.86][i], m + V(-0.95, 0.735, z), m + V(0.95 - 0.03 * i as f32, 0.735, z), 0.04, 0.152);
    }
    w.balken(0.92, Balken, HOLZ * 0.7, m + V(-0.84, 0.25, 0.), m + V(0.84, 0.25, 0.), 0.03, 0.3);
    let topf = |w: &mut Werk, p: V, k: f32| {
        let ton = TON * w.los.zw(0.8, 1.1);
        w.kranz(1., Erde, ton, p, &[(0.055 * k, 0.), (0.08 * k, 0.11 * k), (0.092 * k, 0.11 * k), (0.092 * k, 0.14 * k), (0.078 * k, 0.14 * k), (0.074 * k, 0.12 * k)], 12);
        w.kranz(1., Erde, BODEN * 0.4, p, &[(0.076 * k, 0.12 * k), (0., 0.128 * k)], 12);
    };
    let platte = m + Y * 0.757;
    for (i, (x, z)) in [(-0.78, -0.1), (-0.55, -0.12), (-0.67, 0.08), (-0.36, -0.06), (0.2, -0.12)].into_iter().enumerate() {
        let p = platte + V(x, 0., z);
        topf(w, p, 1.);
        let art = if i % 2 == 0 { Baumart::Tanne } else { Baumart::Laub };
        // Their lowest leaves clear the rim.
        setzling(w, p + Y * 0.15, 0.22 + 0.03 * i as f32, art, i);
    }
    // Empty ones, one put into the other, and the heap of earth they are filled from.
    for i in 0..3 {
        topf(w, platte + V(0.79, 0.045 * i as f32, -0.1), 1.05);
    }
    w.kranz(0.98, Erde, BODEN * 0.2, platte + V(0.46, 0.001, 0.02), &[(0.17, 0.), (0.13, 0.035), (0.07, 0.075), (0., 0.09)], 11);
}
