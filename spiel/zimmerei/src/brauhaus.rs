//! The brew house: an open copper over its fire, the lagering cask on its back, a louvre for the steam, hops all over the front.
use super::*;
use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

/// Fresh copper, for `Werk::blank`. Outside it goes brown.
const BLANK: V = V(1.12, 0.45, 0.19);
const B: f32 = 4.832;
const T: f32 = 5.824;
const H: f32 = 2.894;
/// The copper stands here, the wort in it so high.
const KESSEL: V = V(-1.107, 0., -1.161);
const WUERZE: f32 = 1.17;
/// Middle and width of the chimney over the fire.
const SCHLOT: (V, f32) = (V(-1.107, 5.75, -2.24), 0.5);

pub fn brauhaus(w: &mut Werk, bau: &mut Bau) {
    let (s, c) = w.deckung(Ziegel, V(ROT.0 * 0.8, ROT.1 * 0.7, ROT.2 * 0.8));
    land::unterstand(w, B, T, H, s, c);
    w.block(0.629, Bruchstein, STEIN, V(0., 1.414, -2.61), V(4.406, 2.782, 0.28));
    for r in [-1., 1.] {
        land::schalung(w, X * (r * 2.226), -Z * r, 5.298, 1.942);
    }
    kessel(w, bau);
    lagerfass(w, V(1.107, 0., -1.42), 0.88, 1.75);
    land::fass(w, V(-1.738, 0.012, 1.782), 0.405, 0.892);
    dunsthaube(w, bau);
    hopfen(w);
    // The mash tun, open and full.
    let p = V(-0.25, 0.012, 1.27);
    let n = if w.nah { 18 } else { 8 };
    w.kranz(0.668, Brett, HOLZ, p, &[(0.36, 0.), (0.385, 0.3), (0.4, 0.64), (0.365, 0.64), (0.34, 0.1)], n);
    w.kranz(0.8, Erde, V(0.42, 0.27, 0.12), p, &[(0.36, 0.13), (0., 0.14)], n);
    if w.nah {
        for h in [0.12, 0.5] {
            let r = 0.372 + 0.03 * h;
            w.kranz(0.963, Eisen, METALL, p, &[(r + 0.008, h), (r + 0.01, h + 0.05)], n);
        }
        geraet(w, V(0.08, 1.05, -2.44));
    }
    bau.platz("bottich", p, 0.);
    bau.platz("hopfen", V(1.57, 0., 2.45), 0.);
    bau.platz("korn", V(1.57, 0., 1.55), 0.);
    bau.platz("bier", V(1.57, 0., 0.35), 0.);
    dorf::lampe(w, bau, V(2.218, 2.393, 2.886));
}
/// Walled in up to its belly over the fire, the stokehole towards the yard, the flue behind it.
fn kessel(w: &mut Werk, bau: &mut Bau) {
    let k = KESSEL;
    let n = if w.nah { 26 } else { 9 };
    w.kranz(0.2, Bruchstein, STEIN, k, &[(0.98, -0.3), (0.95, 0.6), (0.91, 0.72), (0.74, 0.73)], n);
    let bauch: &[(f32, f32)] =
        if w.nah { &[(0.76, 0.68), (0.85, 0.8), (0.885, 0.96), (0.87, 1.12), (0.81, 1.24), (0.79, 1.31)] } else { &[(0.8, 0.68), (0.885, 0.96), (0.8, 1.3)] };
    w.blank(|w| {
        w.kranz(0.728, Eisen, BLANK, k, bauch, n);
        // Its rim is rolled outwards, inside it is scoured.
        w.kranz(0.729, Eisen, BLANK * 1.15, k, &[(0.79, 1.31), (0.86, 1.315), (0.885, 1.35), (0.86, 1.385), (0.79, 1.385), (0.76, 1.35), (0.75, 1.1)], n);
        if w.nah {
            // A band with rivets where the two sheets meet.
            w.kranz(0.73, Eisen, BLANK * 0.8, k, &[(0.88, 0.9), (0.898, 0.905), (0.898, 0.985), (0.88, 0.99)], n);
            for j in 0..n {
                let d = kreis(TAU * j as f32 / n as f32);
                w.kasten(0.731, Eisen, BLANK, k + d * 0.9 + Y * 0.945, d.kreuz(Y) * 0.014, Y * 0.014, d * 0.012);
            }
            for r in [-1., 1.] {
                griff(w, k + V(r * 0.87, 1.13, 0.), r);
            }
        }
    });
    w.kranz(0.8, Erde, V(0.52, 0.27, 0.075), k, &[(0.76, WUERZE), (0., WUERZE + 0.005)], n);
    let f = k + Z * 0.98;
    for r in [-1., 1.] {
        w.block(0.21, Bruchstein, STEIN, f + V(0.37 * r, 0.24, 0.), V(0.22, 0.68, 0.36));
    }
    w.block(0.212, Bruchstein, STEIN * 1.08, f + V(0., 0.65, 0.), V(1.02, 0.17, 0.38));
    w.block(0.214, Bruchstein, STEIN * 0.8, f + V(0., 0.05, 0.05), V(0.56, 0.1, 0.42));
    w.block(0.1, Erde, METALL * 0.1, f + V(0., 0.33, -0.1), V(0.54, 0.5, 0.12));
    bau.platz("feuer", f + V(0., 0.12, 0.06), 0.);
    bau.platz("kessel", k + Y * WUERZE, 0.);
    let (p, b) = SCHLOT;
    dorf::kamin(w, bau, p, b);
    dach::Dach::neu(B, T, H, 0.94).weit(0.5, 0.42).kragen(w, p, b, Ziegel);
}
/// A ring to lift the kettle by, in its ear on side `r`.
fn griff(w: &mut Werk, p: V, r: f32) {
    let q = |i: i32| p + V(r * (0.05 + 0.035 * (PI * i as f32 / 6.).sin()), -0.11 * (PI * i as f32 / 6.).sin(), 0.11 * (PI * i as f32 / 6.).cos());
    for i in 0..6 {
        w.balken(0.955, Eisen, BLANK * 0.9, q(i), q(i + 1), 0.026, 0.026);
    }
    w.block(0.953, Eisen, BLANK * 0.7, p + X * (r * 0.02), V(0.07, 0.06, 0.26));
}
/// Beer lies on its back while it ripens. The lid with the tap looks into the yard, `p` lies on the ground under its middle.
fn lagerfass(w: &mut Werk, p: V, r: f32, l: f32) {
    let n = if w.nah { 28 } else { 9 };
    let hoch = r + 0.13;
    for z in [-0.3, 0.3] {
        w.block(0.64, Balken, EICHE, p + V(0., 0.08, z * l), V(r * 1.7, 0.16, 0.2));
        for s in [-1., 1.] {
            // Wedges keep it from rolling.
            w.kasten(0.67, Balken, HOLZ * 0.8, p + V(s * r * 0.6, 0.26, z * l), V(s * 0.17, s * 0.13, 0.) * s, V(-0.05, 0.065, 0.), Z * 0.09);
        }
    }
    w.gekippt(p + V(0., hoch, -l * 0.5), |w| {
        let q = |a: f32, b: f32| (r * a, l * b);
        if !w.nah {
            w.kranz(0.668, Brett, HOLZ, X * 0., &[q(0.84, 0.), q(1., 0.5), q(0.84, 1.), q(0., 1.)], n);
            return;
        }
        w.kranz(0.668, Brett, HOLZ, X * 0., &[q(0.84, 0.), q(0.935, 0.18), q(0.985, 0.36), q(1., 0.5), q(0.985, 0.64), q(0.935, 0.82), q(0.84, 1.), q(0.78, 1.), q(0.78, 0.95)], n);
        w.kranz(0.67, Brett, HOLZ * 1.08, X * 0., &[q(0.79, 0.955), (0., l * 0.955)], n);
        for (t, k) in [(0.03, 0.862), (0.17, 0.936), (0.33, 0.984), (0.63, 0.99), (0.79, 0.95), (0.935, 0.885)] {
            w.kranz(0.963, Eisen, METALL * 1.3, X * 0., &[(r * k, l * t - 0.002), (r * k + 0.012, l * t), (r * k + 0.011, l * t + 0.06), (r * k, l * t + 0.062)], n);
        }
    });
    if !w.nah {
        return;
    }
    // A bar holds the staves of the lid, below it the little door one creeps in by to scrub.
    let v = p + V(0., hoch, l * 0.455);
    w.block(0.69, Balken, EICHE, v + V(0., 0.2, 0.035), V(r * 1.48, 0.13, 0.07));
    w.block(0.69, Brett, HOLZ * 0.8, v + V(0., -0.16, 0.02), V(0.42, 0.44, 0.045));
    w.block(0.7, Balken, EICHE, v + V(0., -0.13, 0.06), V(0.6, 0.085, 0.05));
    w.block(0.95, Eisen, METALL * 1.4, v + V(0., -0.13, 0.095), V(0.09, 0.09, 0.03));
    // The tap, and a tub for what drips from it.
    let h = v + V(0., -0.52, 0.);
    w.blank(|w| {
        w.rund(0.957, Eisen, BLANK, h, h + Z * 0.19, 0.022);
        w.rund(0.958, Eisen, BLANK, h + V(0., -0.05, 0.16), h + V(0., 0.05, 0.16), 0.017);
        w.block(0.959, Eisen, BLANK, h + V(0., 0.06, 0.16), V(0.11, 0.022, 0.022));
    });
    let t = V(h.0, p.1 + 0.012, h.2 + 0.15);
    w.kranz(0.96, Brett, HOLZ * 0.9, t, &[(0.12, 0.), (0.145, 0.17), (0.125, 0.17), (0.115, 0.03)], 12);
    w.kranz(0.961, Eisen, METALL * 1.3, t, &[(0.133, 0.07), (0.142, 0.072), (0.144, 0.1), (0.137, 0.102)], 12);
    w.kranz(0.962, Erde, V(0.5, 0.25, 0.06), t, &[(0.12, 0.06), (0., 0.062)], 12);
}
/// The fork for the mash and the skimmer, on their hooks on the back wall.
fn geraet(w: &mut Werk, p: V) {
    let stiel = |w: &mut Werk, a: V, hoch: f32| w.balken(0.966, Balken, HOLZ * 0.9, a, a + Y * hoch, 0.03, 0.03);
    let a = p - X * 0.13;
    stiel(w, a, 1.25);
    for x in [-0.09, -0.03, 0.03, 0.09] {
        w.block(0.966, Balken, HOLZ * 0.85, a + V(x, -0.12, 0.), V(0.02, 0.26, 0.02));
    }
    w.block(0.966, Balken, EICHE, a, V(0.23, 0.035, 0.035));
    let b = p + V(0.15, 0.12, 0.);
    stiel(w, b, 1.1);
    w.blank(|w| w.gekippt(b - Y * 0.1, |w| w.kranz(0.967, Eisen, BLANK, X * 0., &[(0.12, -0.01), (0.13, 0.02), (0.1, 0.012), (0., -0.005)], 14)));
    for q in [a + Y * 1.2, b + Y * 1.05] {
        w.block(0.965, Eisen, METALL, q + V(0., 0.02, -0.005), V(0.02, 0.05, 0.09));
    }
}
/// The steam leaves through slats on the ridge, under a cap of copper.
fn dunsthaube(w: &mut Werk, bau: &mut Bau) {
    let m = V(0., H + 0.94 * B / 2., 0.75);
    for r in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.922, m + V(r * 0.36, -0.35, z * 0.36), 1.44, 0.11);
        }
    }
    w.block(0.928, Brett, HOLZ * 0.35, m + Y * 0.5, V(0.5, 1.1, 0.5));
    for i in 0..if w.nah { 5 } else { 0 } {
        for d in [X, -X, Z, -Z] {
            // Askew, so that the rain stays out.
            w.kasten(0.93, Brett, HOLZ * 0.72, m + d * 0.36 + Y * (0.4 + 0.135 * i as f32), d.kreuz(Y) * -0.33, Y * 0.055 - d * 0.045, d * 0.012);
        }
    }
    w.block(0.935, Balken, EICHE, m + Y * 1.09, V(0.9, 0.1, 0.9));
    let n = if w.nah { 20 } else { 8 };
    let glocke: &[(f32, f32)] =
        if w.nah { &[(0.64, 0.), (0.62, 0.04), (0.47, 0.14), (0.32, 0.3), (0.19, 0.5), (0.09, 0.68), (0.05, 0.74)] } else { &[(0.64, 0.), (0.32, 0.3), (0.06, 0.74)] };
    w.blank(|w| {
        w.kranz(0.94, Eisen, V(0.62, 0.235, 0.085), m + Y * 1.14, glocke, n);
        w.kranz(0.941, Eisen, KUPFER * 0.3, m + Y * 1.14, &[(0., 0.), (0.64, 0.)], n);
        let k = m + Y * 1.88;
        w.kranz(0.942, Eisen, KUPFER, k, &[(0.05, -0.02), (0.115, 0.05), (0.13, 0.11), (0.08, 0.19), (0.02, 0.23), (0.012, 0.38), (0., 0.4)], if w.nah { 12 } else { 5 });
    });
    bau.dampf.push((m + Y * 0.75).ort());
}
/// Hops wind up the posts and along the beam. Here are only the bines, which stay through the winter: leaves and cones come with the
/// season, see `hopfenwand`.
fn hopfen(w: &mut Werk) {
    for (n, weg) in hopfenwege() {
        for i in 0..if w.nah { n * 2 } else { 0 } {
            let p = |i: usize| weg(i as f32 / (n * 2) as f32).0;
            w.balken(0.97, Balken, V(0.34, 0.25, 0.1), p(i), p(i + 1), 0.024, 0.024);
        }
    }
}
/// How many leaves long each bine is, and for each share of its way where it is and where away from what carries it.
type Weg = Box<dyn Fn(f32) -> (V, V)>;
fn hopfenwege() -> [(usize, Weg); 3] {
    let (x, z) = (B / 2. - 0.139, T / 2. - 0.139);
    let pfosten = move |r: f32| -> Weg {
        Box::new(move |t| {
            let d = kreis(r * t * 21. + 0.6);
            (V(r * x, 0.02 + (H - 0.2) * t, z) + d * 0.135, d)
        })
    };
    let balken = move |t: f32| {
        let a = t * 40.;
        (V((2. * t - 1.) * x, H - 0.17 + 0.04 * a.sin() - 0.09 * (PI * t * 3.).sin().abs(), z + 0.12 + 0.03 * a.cos()), (Z + X * (0.5 * (a * 0.7).sin())).eins())
    };
    [(27, pfosten(-1.)), (27, pfosten(1.)), (48, Box::new(balken))]
}
/// Tufts of hops on the front of the brew house: where, and which way is out.
pub fn hopfenwand() -> &'static [([f32; 3], [f32; 3])] {
    static ORTE: LazyLock<Vec<([f32; 3], [f32; 3])>> = LazyLock::new(|| {
        let mut v = vec![];
        for ((_, weg), n) in hopfenwege().iter().zip([8, 8, 15]) {
            for i in 0..n {
                let (p, d) = weg((i as f32 + 0.5) / n as f32);
                // Round a post they grow towards the light.
                v.push((p.ort(), (Z * 1.2 + V(d.0, 0., d.2)).eins().ort()));
            }
        }
        v
    });
    &ORTE
}

/// Fifteen poles in three rows. The rules pick at every other one of a row (Welt::hopfengang), those between go with the one before.
/// Foot and top of each, and the number of the picking that bares it.
pub fn hopfenstangen() -> &'static [([f32; 3], [f32; 3], usize)] {
    static STANGEN: LazyLock<Vec<([f32; 3], [f32; 3], usize)>> = LazyLock::new(|| {
        let mut los = Los(77);
        let mut v = vec![];
        for i in 0..15 {
            let (reihe, k) = (i / 5, i % 5);
            let zwischen = (k % 2) as f32;
            let m = V(reihe as f32 * 2. - 2. + zwischen * los.zw(-0.14, 0.14), 0., 1.8 - k as f32 * 0.9 + zwischen * los.zw(-0.08, 0.08));
            let oben = m + V(los.zw(-0.13, 0.13), los.zw(3.66, 3.98), los.zw(-0.13, 0.13));
            v.push((m.ort(), oben.ort(), reihe * 3 + k / 2));
        }
        v
    });
    &STANGEN
}
/// Heaped with the spade round pole `i` at `m`: three low humps that run into each other, no two heaps alike, and a few crumbs beside them.
fn erdhaufen(w: &mut Werk, m: V, i: usize) {
    let kuppen: [(V, f32, f32); 3] = std::array::from_fn(|j| {
        let weg = kreis(2.1 * j as f32 + i as f32 * 1.7) * w.los.zw(0.03, 0.17);
        (weg, w.los.zw(0.15, 0.23), w.los.zw(0.07, 0.13))
    });
    let hoch = |p: V| kuppen.iter().map(|&(o, r, h)| h * (-(p - o).punkt(p - o) / (r * r)).exp()).sum::<f32>() - 0.035;
    let boden = |p: V| V(p.0, hoch(p), p.2);
    let normal = |p: V| {
        let e = 0.02;
        V(hoch(p - X * e) - hoch(p + X * e), 2. * e, hoch(p - Z * e) - hoch(p + Z * e)).eins()
    };
    let (n, ringe): (usize, &[f32]) = if w.nah { (14, &[0., 0.12, 0.23, 0.34, 0.50]) } else { (5, &[0., 0.22, 0.48]) };
    let c = V(0.185, 0.130, 0.084) * w.los.zw(0.9, 1.1);
    for j in 0..n {
        let [a, b] = [j, j + 1].map(|j| kreis(TAU * j as f32 / n as f32));
        for r in ringe.windows(2) {
            let mut e = vec![a * r[1], b * r[1], b * r[0]];
            if r[0] > 0. {
                e.push(a * r[0]);
            }
            let (ort, weich): (Vec<V>, Vec<V>) = e.into_iter().map(|p| (m + boden(p), normal(p))).unzip();
            w.gebogen(0.06, Erde, c, &ort, if w.nah { &weich } else { &[] }, 0.);
            // One piece of ground: the picture runs across it without a seam.
            w.bild(Erde, &ort.iter().map(|p| [p.0, -p.2]).collect::<Vec<_>>());
        }
    }
    for j in 0..if w.nah { 3 } else { 0 } {
        let r = w.los.zw(0.03, 0.06);
        let p = m + kreis(2.4 * j as f32 + i as f32) * w.los.zw(0.36, 0.5);
        w.kranz(0.06, Erde, c, p, &[(r, -0.01), (r * 0.6, r * 0.30), (0., r * 0.42)], 7);
    }
}
/// The poles of a hop garden, each in its heap of earth, tied to each other with string. All that grows there comes from landschaft::hopfen.
pub fn garten(w: &mut Werk, bau: &mut Bau) {
    bau.stufen = vec![(0.05, "Beete"), (0.25, "Stangen"), (0.8, "Schnüre")];
    bau.platz("hopfen", V(1., 0., 2.61), 0.);
    let v = |p: [f32; 3]| V(p[0], p[1], p[2]);
    let stangen = hopfenstangen();
    for (i, &(unten, oben, _)) in stangen.iter().enumerate() {
        let (m, oben) = (v(unten), v(oben));
        let weg = |t: f32| m + (oben - m) * t;
        erdhaufen(w, m, i);
        let f = 0.2 + i as f32 * 0.04;
        let c = V(0.36, 0.215, 0.125) * w.los.zw(0.85, 1.3);
        // Young spruce: it tapers, and it is not quite straight.
        let knick = weg(0.55) + V(w.los.zw(-0.03, 0.03), 0., w.los.zw(-0.03, 0.03));
        if w.nah {
            w.rund(f, Balken, c, m - Y * 0.5, knick, 0.047);
            w.rund(f, Balken, c, knick - Y * 0.02, oben, 0.038);
        } else {
            w.rund(f, Balken, c, m - Y * 0.5, oben, 0.045);
        }
        let y = (3.42 - m.1) / (oben.1 - m.1);
        if w.nah {
            for j in 0..2 {
                w.kranz(1., Brett, STROH, weg(y), &[(0.040, j as f32 * 0.026 - 0.012), (0.054, j as f32 * 0.026), (0.040, j as f32 * 0.026 + 0.012)], 8);
            }
        }
        if i % 5 < 4 {
            let (a, b) = (weg(y), v(stangen[i + 1].0));
            let b = b + (v(stangen[i + 1].1) - b) * y;
            let mitte = (a + b) * 0.5 - Y * w.los.zw(0.03, 0.08);
            if w.nah {
                w.brett(0.84, HOLZ, a, mitte, 0.016);
                w.brett(0.84, HOLZ, mitte, b, 0.016);
            } else {
                w.brett(1., HOLZ, a, b, 0.016);
            }
        }
    }
}

/// A leaf of hops, three lobes with a few teeth, a little cupped. `d`: where its tip points, `n`: up from it.
fn hopfenblatt(w: &mut Werk, m: V, d: V, n: V, g: f32, c: V) {
    let quer = n.kreuz(d).eins();
    let q = |x: f32, y: f32| m + (quer * x + d * y - n * (0.55 * (x * x + (y - 0.35) * (y - 0.35)))) * g;
    let rand = [(0., -0.02), (0.20, -0.16), (0.40, -0.04), (0.62, 0.10), (0.52, 0.24), (0.60, 0.44), (0.40, 0.40), (0.24, 0.42), (0.28, 0.64), (0.16, 0.74), (0., 1.)];
    for r in [-1., 1.] {
        for p in rand.windows(2).skip(1) {
            let mut e = [q(0., 0.), q(p[0].0 * r, p[0].1), q(p[1].0 * r, p[1].1)];
            if r > 0. {
                e.swap(1, 2);
            }
            w.flaeche(1., Putz, c * if r > 0. { 1. } else { 0.82 }, &e);
        }
    }
}
/// A cone of hops along `d`, from its stalk to its tip, slim like that of a spruce: pointed scales in rows, each over the gap of the two above.
fn dolde(w: &mut Werk, p: V, d: V, l: f32, c: V) {
    let x = d.kreuz(if d.1.abs() > 0.8 { X } else { Y }).eins();
    let y = d.kreuz(x);
    // From the tip to the stalk: where a row begins, how far out it is there, at its broadest and at its points, and where these end.
    for (reihe, (t, r, m, q, s)) in
        [(0.56, 0.14, 0.17, 0.02, 1.02), (0.36, 0.18, 0.25, 0.17, 0.80), (0.17, 0.17, 0.28, 0.25, 0.61), (0., 0.03, 0.23, 0.28, 0.42)].into_iter().enumerate()
    {
        for i in 0..4 {
            let a = (i as f32 + 0.5 * reihe as f32) * TAU / 4.;
            let n = x * a.cos() + y * a.sin();
            let ab = |t: f32, r: f32, quer: f32| p + (d * t + n * r + d.kreuz(n) * quer) * l;
            let mitte = t * 0.5 + s * 0.5;
            let e = [ab(t, r, 0.), ab(mitte, m * 0.86, m * 0.86), ab(s, q, 0.), ab(mitte, m * 0.86, -m * 0.86)];
            let e = if (e[1] - e[0]).kreuz(e[2] - e[0]).punkt(n) < 0. { [e[3], e[2], e[1], e[0]] } else { e };
            let hell = 0.90 + 0.06 * reihe as f32 + 0.08 * (i % 2) as f32;
            let weich = e.map(|k| (n + (k - p) * (0.35 / l) - d * 0.2).eins());
            w.gebogen(1., Putz, c * hell, &e, &weich, 0.);
            // Dark where it slips under the next one, pale at its point.
            w.toene(Putz, &e.map(|k| c * hell * (0.34 + 0.74 * (((k - p).punkt(d) / l - t) / (s - t)).clamp(0., 1.))));
        }
    }
}
/// A heap of cones as it fills a basket `r` wide up to its rim at `y`, here and there a leaf.
pub fn hopfenhaufen(r: f32, y: f32) -> Vec<Netz> {
    let mut w = Werk::neu(true, Los(21));
    let gruen = V(0.42, 0.50, 0.155);
    // Under the topmost ones it is green and dark.
    w.kranz(1., Putz, gruen * 0.13, Y * y, &[(r * 0.98, -0.04), (r * 0.80, 0.018), (r * 0.45, 0.056), (0., 0.07)], 9);
    let hoch = |a: f32| y + 0.085 * (1. - (a / r).powi(2));
    for j in 0..76 {
        let a = r * 0.97 * ((j as f32 + 0.4) / 76.).sqrt();
        let p = kreis(2.4 * j as f32) * a + Y * (hoch(a) + w.los.zw(0.002, 0.016));
        // They lie as they fell, but none stands on its head.
        let d = (kreis(w.los.zw(0., TAU)) + Y * w.los.zw(-0.25, 0.25)).eins();
        let l = w.los.zw(0.046, 0.058);
        let c = V(gruen.0 * w.los.zw(0.88, 1.12), gruen.1, gruen.2) * w.los.zw(0.8, 1.15);
        dolde(&mut w, p - d * (l * 0.5), d, l, c);
    }
    for (a, weit) in [(0.7, 0.45), (3.1, 0.62), (4.9, 0.35)] {
        let d = kreis(a);
        hopfenblatt(&mut w, d * (weit * r) + Y * (hoch(weit * r) + 0.032), (d - Y * 0.25).eins(), (Y + d * 0.5).eins(), 0.095, V(0.105, 0.20, 0.05));
    }
    w.netze
}

/// The froth on the wort: bubbles in two halves that turn against each other and heave in turn (bild::gewerk). They crowd at the
/// rim, in the middle the wort boils through. The origin lies in the middle of the surface.
pub fn schaum() -> [Vec<Netz>; 2] {
    [0, 1].map(|halb| {
        let mut w = Werk::neu(true, Los(5 + halb));
        for i in 0..150 {
            let weit = ((i as f32 + 0.5) / 150.).powf(0.36);
            let p = kreis(i as f32 * 2.4 + halb as f32 + w.los.zw(-0.3, 0.3)) * (0.725 * weit);
            let g = w.los.zw(0.022, 0.056) * (0.4 + 0.6 * weit.powi(3));
            let c = V(3., 2.2, 1.25) * w.los.zw(0.8, 1.15);
            w.kranz(1., Putz, c, p - Y * (g * 0.25), &[(g, 0.), (g * 0.78, g * 0.62), (0., g)], 7);
        }
        w.netze
    })
}
