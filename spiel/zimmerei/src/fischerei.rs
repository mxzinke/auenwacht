//! All that belongs to the fisher: the stage with net and bench, the boat, its ropes and winter blocks, the float, the gear at his house.
use super::*;
use std::f32::consts::{PI, TAU};

const HANF: V = V(1.75, 1.3, 0.78);
/// Nets are tanned with bark, or they rot in a year.
const NETZ: V = V(1.3, 0.62, 0.24);
const LEINE: V = V(1.5, 0.86, 0.4);
const KORK: V = V(1.7, 0.98, 0.46);
/// The planks of the stage lie this high above its foot.
pub const DECK: f32 = 0.301;
/// How the top strake of a boat may be painted. One more line, one more boat.
pub const ANSTRICH: [V; 4] = [V(0.1, 0.34, 0.5), V(0.62, 0.13, 0.06), V(0.15, 0.36, 0.17), V(1.35, 1.05, 0.62)];
/// The piles stand here, each pair with the height of its heads. The first pair carries the planks where they meet the bank.
const PFAEHLE: [f32; 4] = [0.24, 1.05, 1.05, 0.7];
/// The foot of the bench for the full baskets. The rules lead everybody round it: FISCHBANK in regeln/werk.rs.
const BANK: V = V(0.88, DECK, 1.78);
/// Steps from the end of the stage into the water, in winter onto the ice. The rules send everybody down here: STIEGE in regeln/werk.rs.
const STIEGE: [f32; 2] = [0.05, 3.5];
const TRITT: [f32; 2] = [0.15, 0.18];
/// How high the foot stands on them, or none beside them.
pub fn stiege([x, z]: [f32; 2]) -> Option<f32> {
    let t = (z - STIEGE[1]) / TRITT[0];
    ((x - STIEGE[0]).abs() < 0.5 && (0. ..6.).contains(&t)).then(|| DECK - TRITT[1] * t)
}
/// Half its width, and where the pairs stand along it.
fn pfahl([b, t]: [f32; 2], i: usize) -> (f32, f32) {
    (b / 2. - 0.192, (t - 0.39) * (i as f32 / 3. - 0.5))
}
/// Where a boat can be tied up on this side of a stage: at the ropes round the heads.
pub fn poller(seite: f32) -> [[f32; 3]; 3] {
    [1, 2, 3].map(|i| {
        let (a, z) = pfahl([3., 7.], i);
        V(seite * (a + 0.15), PFAEHLE[i] - 0.15, z).ort()
    })
}

pub fn steg(w: &mut Werk, bau: &mut Bau) {
    let [b, t] = bau.mass;
    let rand = if w.nah { 12 } else { 5 };
    for (i, h) in PFAEHLE.into_iter().enumerate() {
        let (a, z) = pfahl(bau.mass, i);
        let f = 0.038 + 0.029 * i as f32;
        for r in [-1., 1.] {
            let p = V(a * r, 0., z);
            w.kranz(f, Balken, EICHE, p, &[(0.158, -0.8), (0.143, h - 0.045), (0.112, h)], rand);
            let kopf: Vec<_> = (0..rand).map(|j| p + Y * h + kreis(TAU * (j as f32 - 0.5) / rand as f32) * 0.112).collect();
            w.flaeche(f, Balken, HOLZ, &kopf);
            for j in 0..if w.nah && i > 0 { 3 } else { 0 } {
                let y = h - 0.2 + 0.037 * j as f32;
                w.kranz(0.939, Tuch, HANF, p, &[(0.142, y), (0.166, y + 0.008), (0.166, y + 0.024), (0.142, y + 0.034)], rand);
            }
            let p = V(r * (a - 0.154), 0.091, 0.);
            if i == 0 {
                w.brett(0.187, EICHE, p - Z * t * 0.5, p + Z * t * 0.5, 0.198);
            }
        }
        if w.nah && i > 0 {
            w.brett(0.165, EICHE, V(-a, -0.06, z), V(a, -0.06, z), 0.15);
        }
    }
    // No two planks are sawn alike: none ends where its neighbour does.
    let n = if w.nah { 30 } else { 1 };
    for j in 0..n {
        let z = t * ((j as f32 + 0.5) / n as f32 - 0.5);
        let (l, r, hoch) = if w.nah { (w.los.zw(0., 0.07), w.los.zw(0., 0.07), w.los.zw(-0.007, 0.)) } else { (0.03, 0.03, 0.) };
        let c = HOLZ * w.los.zw(0.66, 1.2);
        // Snow lies on a face or it does not: where the bench keeps it off, the plank is drawn in two.
        let (links, rechts) = (l - b / 2. - 0.03, b / 2. + 0.03 - r);
        let unter_der_bank = w.nah && (z - BANK.2).abs() < 0.46;
        for (von, bis) in if unter_der_bank { [(links, BANK.0 - 0.42), (BANK.0 - 0.42, rechts)] } else { [(links, rechts), (0., 0.)] } {
            if von < bis {
                w.block(0.261 + 0.327 * j as f32 / n as f32, Brett, c, V((von + bis) * 0.5, 0.242 + hoch, z), V(bis - von, 0.118, t / n as f32 - 0.014));
            }
        }
    }
    let fuss = V(STIEGE[0], DECK, STIEGE[1]);
    for r in [-0.27, 0.27] {
        w.brett(0.62, EICHE, fuss + V(r, -0.12, -0.02), fuss + V(r, -0.12 - 6. * TRITT[1], 6. * TRITT[0]), 0.075);
    }
    for j in 1..=6 {
        let c = HOLZ * w.los.zw(0.7, 1.1);
        w.block(0.63 + 0.005 * j as f32, Brett, c, fuss + V(0., -TRITT[1] * j as f32 - 0.025, TRITT[0] * (j as f32 - 0.4)), V(0.5, 0.05, 0.19));
    }
    // The net hangs to dry over the edge, between two posts.
    let p = V(-pfahl(bau.mass, 0).0, DECK, 0.);
    let (weit, hoch) = (1.405, 2.02);
    for r in [-1., 1.] {
        w.brett(0.646, EICHE, p + Z * r * weit, p + Z * r * weit + Y * (hoch + 0.14), 0.095);
    }
    let o = p + Y * hoch;
    w.brett(0.682, EICHE, o - Z * 1.58, o + Z * 1.58, 0.081);
    w.lokal(o, Z, |w| netz(w, 0.825, 1.33, 1.08));
    // A bench for the full baskets, at a height that spares the back.
    let bank = BANK;
    for r in [-1., 1.] {
        for s in [-1., 1.] {
            w.brett(0.942, EICHE, bank + V(0.33 * r, 0., 0.33 * s), bank + V(0.33 * r, 0.42, 0.33 * s), 0.075);
        }
        if w.nah {
            w.brett(0.944, EICHE, bank + V(0.33 * r, 0.375, -0.41), bank + V(0.33 * r, 0.375, 0.41), 0.07);
            w.brett(0.944, EICHE, bank + V(-0.33, 0.12, 0.33 * r), bank + V(0.33, 0.12, 0.33 * r), 0.05);
        }
    }
    let latten = if w.nah { 4 } else { 1 };
    for j in 0..latten {
        let tief = 0.88 / latten as f32;
        let c = HOLZ * w.los.zw(0.8, 1.15);
        let schief = w.los.zw(-0.015, 0.015);
        w.block(0.95, Brett, c, bank + V(schief, 0.435, (j as f32 + 0.5) * tief - 0.44), V(0.84, 0.04, tief - 0.016));
    }
    // Fish baskets lie in two rows, the second behind the first.
    bau.platz("korb", bank + V(-0.02, 0.45, -0.22), 0.);
    if w.nah {
        reuse(w, 0.96, V(1.12, DECK, -0.5));
    }
    bau.platz("angeln", V(-0.55, DECK, 3.151), 0.);
    // A forked branch beside each angler holds the rod while the hands are busy.
    for x in [-0.9, 0.4] {
        let g = V(x, DECK + 0.5, 3.52);
        w.rund(0.93, Balken, EICHE, V(x, 0.29, 3.52), g - Y * 0.05, 0.036);
        for r in [-1., 1.] {
            w.rund(1., Balken, EICHE, g - Y * 0.07, g + V(0.058 * r, 0.075, 0.), 0.026);
        }
        bau.platz("rute", g, 0.);
    }
}
/// A net on a pole along x: it sags between its corks, is tied at both sides, and the wind bellies it out in between.
fn netz(w: &mut Werk, f: f32, halb: f32, tief: f32) {
    let (spalten, reihen) = if w.nah { ((halb * 8.).round() as i32, (tief * 7.).round() as i32) } else { (4, 3) };
    let knoten = |i: i32, j: i32| {
        let (s, t) = (i as f32 / spalten as f32 - 1., j as f32 / reihen as f32);
        let bauch = 1. - s * s;
        let schlaff = 0.03 * (s * 5. * PI).cos().abs() - 0.03;
        let p = V(s * (halb - 0.07 * (t * PI).sin()), schlaff * (1. - t) - 0.05 - t * (tief - 0.1 + 0.1 * bauch), 0.05 * (t * PI).sin() * bauch);
        (p, [s * halb + halb + 1., t * tief * (1. - s.powi(4))])
    };
    let faden = |w: &mut Werk, c: V, (a, u): (V, [f32; 2]), (b, v): (V, [f32; 2]), d: f32| {
        let q = (b - a).kreuz(Z).eins() * (d * 0.5);
        w.haengt(3, [u, v, v, u], |w| w.flaeche(f, Tuch, c, &[a + q, b + q, b - q, a - q]));
        w.haengt(3, [u, v, v, u], |w| w.flaeche(f, Tuch, c, &[a - q, b - q, b + q, a + q]));
    };
    let d = if w.nah { 0.016 } else { 0.04 };
    for j in 0..reihen {
        for i in 0..=2 * spalten {
            if (i + j) % 2 != 0 {
                continue;
            }
            for r in [-1, 1] {
                if (0..=2 * spalten).contains(&(i + r)) {
                    faden(w, NETZ, knoten(i, j), knoten(i + r, j + 1), d);
                }
            }
        }
        for i in [0, 2 * spalten] {
            faden(w, LEINE, knoten(i, j), knoten(i, j + 1), 2. * d);
        }
    }
    for i in 0..2 * spalten {
        faden(w, LEINE, knoten(i, reihen), knoten(i + 1, reihen), 2. * d);
    }
    if w.nah {
        let anzahl = (halb * 7.).round() as i32;
        for j in 0..anzahl {
            let x = halb * (2. * (j as f32 + 0.5) / anzahl as f32 - 1.);
            let c = KORK * w.los.zw(0.8, 1.15);
            w.rund(f + 0.03, Tuch, c, V(x - 0.045, -0.055, 0.), V(x + 0.045, -0.055, 0.), 0.034);
        }
    }
}
/// A trap of willow that eels swim into and not out of. It stands on its mouth to dry.
fn reuse(w: &mut Werk, f: f32, m: V) {
    let form = [(0.21, 0.), (0.235, 0.17), (0.2, 0.38), (0.115, 0.55), (0.06, 0.66)];
    let weide = V(1.05, 0.66, 0.3);
    for (r, y) in form {
        w.kranz(f + 0.02, Tuch, weide * 0.8, m, &[(r - 0.004, y), (r + 0.012, y + 0.003), (r + 0.012, y + 0.02), (r - 0.004, y + 0.024)], 12);
    }
    for j in 0..12 {
        let k = kreis(TAU * j as f32 / 12.);
        for q in form.windows(2) {
            let ((r, y), (s, h)) = (q[0], q[1]);
            w.brett(f, weide, m + k * r + Y * (y + 0.01), m + k * s + Y * (h + 0.01), 0.013);
        }
    }
}

/// The lines of the hull: `a` runs from stern to stem, -1 to 1, `h` from the bottom to the gunwale.
fn spant(a: f32, h: f32) -> V {
    let voll = 1. - a.abs().powf(2.2);
    V(0.045 + (0.42 + h * 0.3) * voll, -0.207 + 0.09 * a.powi(4) + h * (0.593 + 0.2 * a * a), a * (1.93 + 0.32 * h))
}
/// Half the room inside at this height.
fn innen(z: f32, y: f32) -> f32 {
    let (mut a, mut h) = (z / 2.1, 0.4);
    for _ in 0..4 {
        a = z / (1.93 + 0.32 * h);
        h = ((y + 0.207 - 0.09 * a.powi(4)) / (0.593 + 0.2 * a * a)).clamp(0., 1.);
    }
    spant(a, h).0 - 0.03
}
/// A clinker-built boat, pointed at both ends. The water stands at about its zero, it draws a hand and a half.
pub fn boot(w: &mut Werk, farbe: V) {
    let nah = w.nah;
    let (n, gaenge) = if nah { (16, 5) } else { (6, 1) };
    let quer = |i: i32| i as f32 / n as f32 * 2. - 1.;
    // Bends the light over the whole hull instead of breaking it at every rib.
    let normal = |a: f32, h: f32, r: f32| {
        let laengs = spant((a + 0.03).min(1.), h) - spant((a - 0.03).max(-1.), h);
        let hoch = spant(a, (h + 0.1).min(1.)) - spant(a, (h - 0.1).max(0.));
        let n = laengs.kreuz(hoch).eins();
        let n = if n.0 < 0. { -n } else { n };
        V(n.0 * r, n.1, n.2)
    };
    for r in [-1., 1.] {
        for j in 0..gaenge {
            let (u, v) = (j as f32 / gaenge as f32, (j + 1) as f32 / gaenge as f32);
            let oberst = nah && j == gaenge - 1;
            let c = if oberst { farbe } else { HOLZ * w.los.zw(0.42, 0.58) };
            // Every strake overlaps the one below it.
            let punkt = |i: i32, h: f32, aus: f32| {
                let p = spant(quer(i), h);
                V(r * (p.0 + aus), p.1, p.2)
            };
            let klinker = if nah { 0.016 } else { 0. };
            for i in 0..n {
                for (seite, unten, oben, farbe) in [(1., klinker, 0., c), (-1., -0.02, -0.02, HOLZ * (0.5 + 0.05 * j as f32))] {
                    let mut e = [(i, u, unten), (i + 1, u, unten), (i + 1, v, oben), (i, v, oben)];
                    if r * seite > 0. {
                        e = [e[1], e[0], e[3], e[2]];
                    }
                    let p = e.map(|(i, h, aus)| punkt(i, h, aus));
                    let weich = e.map(|(i, h, _)| normal(quer(i), h, r) * seite);
                    w.gebogen(0.3 + 0.08 * j as f32, Brett, farbe, &p, &weich, 0.);
                    w.bild(Brett, &e.map(|(i, h, _)| [spant(quer(i), h).2 + 0.77 * j as f32, h * 0.7 + 0.31 * j as f32]));
                }
                if nah {
                    let p = [punkt(i, u, 0.), punkt(i + 1, u, 0.), punkt(i + 1, u, klinker), punkt(i, u, klinker)];
                    w.aussen(0.3 + 0.08 * j as f32, Brett, c * 0.7, p, p[0] + Y);
                }
            }
        }
        // Gunwale: one bent piece of oak.
        let rand: Vec<[V; 4]> = (0..=n)
            .map(|i| {
                let p = spant(quer(i), 1.);
                let e = |x: f32, y: f32| V(r * (p.0 + x).max(0.), p.1 + y, p.2);
                [e(-0.045, -0.025), e(0.04, -0.025), e(0.04, 0.025), e(-0.045, 0.025)]
            })
            .collect();
        w.zug(0.823, Balken, EICHE * 1.35, &rand, false);
    }
    for i in 0..n {
        let (p, q) = (spant(quer(i), 0.), spant(quer(i + 1), 0.));
        let boden = [p, q, V(-q.0, q.1, q.2), V(-p.0, p.1, p.2)];
        w.flaeche(0.217, Brett, HOLZ * 0.42, &boden);
        w.flaeche(0.217, Brett, HOLZ * 0.5, &[boden[1], boden[0], boden[3], boden[2]].map(|v| v + Y * 0.02));
    }
    // Keel and both stems are one line of oak.
    let balken = |p: V, x: V, d: f32, b: f32| [p - x * d - X * b, p - x * d + X * b, p + x * d + X * b, p + x * d - X * b];
    let kiel: Vec<_> = (0..=n).map(|i| balken(spant(quer(i), 0.) * 1. - X * spant(quer(i), 0.).0 - Y * 0.02, Y, 0.025, 0.03)).collect();
    w.zug(0.19, Balken, EICHE, &kiel, false);
    for r in [-1., 1.] {
        let hoch = if nah { &[-0.05f32, 0.35, 0.75, 1.02, 1.2][..] } else { &[-0.05, 1.2][..] };
        let steven: Vec<_> = hoch
            .iter()
            .map(|&h| {
                let p = spant(1., h);
                balken(V(0., p.1, r * (p.2 - if h > 1.1 { 0.02 } else { 0. })), V(0., -0.35, r), 0.055, 0.045)
            })
            .collect();
        w.zug(0.267, Balken, EICHE, &steven, false);
    }
    if nah {
        for k in -3..=3 {
            let a = k as f32 * 0.235;
            for r in [-1., 1.] {
                let q = [0.02, 0.3, 0.62, 0.97].map(|h| spant(a, h)).map(|p| V(r * (p.0 - 0.04), p.1, p.2));
                for d in q.windows(2) {
                    w.brett(0.746, EICHE * 1.2, d[0], d[1], 0.042);
                }
            }
        }
    }
    // Boards over the bilge from stem to stem, well above the water outside even when it rolls: it would show wherever they end.
    let (y, laenge, m, latten) = (0.03, 1.98, if nah { 16 } else { 4 }, if nah { 4 } else { 1 });
    for i in 0..m {
        let z = |i: i32| laenge * (2. * i as f32 / m as f32 - 1.);
        for k in 0..latten {
            let rand = |i: i32, k: i32| V((innen(z(i), y) + 0.012) * (2. * k as f32 / latten as f32 - 1.), y, z(i));
            w.flaeche(0.41, Brett, HOLZ * (0.6 + 0.11 * (k % 2) as f32), &[rand(i + 1, k), rand(i + 1, k + 1), rand(i, k + 1), rand(i, k)]);
        }
    }
    for j in -1..=1 {
        let z = j as f32 * 0.92;
        w.block(0.87, Brett, HOLZ * 0.95, V(0., 0.2, z), V(2. * innen(z, 0.17), 0.05, 0.24));
    }
    for r in [-1., 1.] {
        // The oars lie across the thwarts.
        let (hinten, vorn) = (V(r * 0.23, 0.252, -1.3), V(r * 0.13, 0.252, 0.98));
        w.rund(0.931, Balken, HOLZ * 1.15, hinten, vorn, 0.026);
        let blatt = vorn + V(-r * 0.012, 0., 0.27);
        w.block(0.942, Brett, HOLZ * 1.15, blatt, V(0.15, 0.024, 0.56));
        if nah {
            let p = spant(0.12, 1.);
            for z in [-0.05, 0.05] {
                w.rund(0.95, Balken, HOLZ, V(r * p.0, p.1, p.2 + z), V(r * p.0, p.1 + 0.13, p.2 + z), 0.015);
            }
        }
    }
    if nah {
        // A coil of rope before the stem, a bucket to bail with abaft.
        for (h, r) in [(0.035, 0.15), (0.065, 0.14), (0.095, 0.15)] {
            w.kranz(0.97, Tuch, HANF, Z * 1.36, &[(r - 0.045, h), (r - 0.02, h + 0.022), (r, h)], 12);
        }
        let eimer = V(0., 0.03, -1.42);
        w.kranz(0.98, Brett, HOLZ * 0.9, eimer, &[(0.085, 0.), (0.115, 0.19), (0.1, 0.19), (0.075, 0.03), (0., 0.03)], 12);
        w.kranz(0.985, Erde, METALL, eimer, &[(0.104, 0.12), (0.112, 0.122), (0.115, 0.145), (0.108, 0.148)], 12);
    }
    w.rund(1., Erde, METALL, V(0., 0.36, 2.02), V(0., 0.44, 2.02), 0.03);
}
/// Where the ropes of a boat are made fast that lies on this side of a stage: at the stem towards the bank and at a cleat amidships.
pub fn ringe(seite: f32) -> [[f32; 3]; 2] {
    let p = spant(0.55, 1.);
    [[0., 0.52, -2.16], [-seite * (p.0 + 0.02), p.1 + 0.03, p.2]]
}
/// The heads of its stems reach this high: so far does it lie above the ground when it is turned over.
pub const KIELOBEN: f32 = 0.72;

fn klein(bauen: impl Fn(&mut Werk)) -> Bau {
    modell([1., 1.], Los(7), |w, _| bauen(w))
}
/// A slack rope from one place to another.
pub fn tau(a: [f32; 3], b: [f32; 3], schlaff: f32) -> Bau {
    let (a, b) = (V(a[0], a[1], a[2]), V(b[0], b[1], b[2]));
    klein(|w| {
        let n = if w.nah { 9 } else { 3 };
        let p = |i: i32| {
            let t = i as f32 / n as f32;
            a + (b - a) * t - Y * (schlaff * 4. * t * (1. - t))
        };
        let ringe: Vec<Vec<V>> = (0..=n)
            .map(|i| {
                let l = (p((i + 1).min(n)) - p((i - 1).max(0))).eins();
                let x = l.kreuz(Y).eins() * 0.017;
                let y = x.kreuz(l);
                (0..=6).map(|k| (k as f32 * TAU / 6.).sin_cos()).map(|(s, c)| p(i) + x * c + y * s).collect()
            })
            .collect();
        w.zug_offen(1., Tuch, HANF, &ringe);
    })
}
/// Two blocks the boat lies on over the winter, keel up.
pub fn boecke() -> Bau {
    klein(|w| {
        for z in [-0.95, 0.95] {
            w.rund(1., Balken, EICHE, V(-0.85, 0.12, z), V(0.85, 0.12, z), 0.14);
        }
    })
}
/// Cork on a quill. The line ends in it.
pub fn schwimmer() -> Bau {
    klein(|w| {
        let n = if w.nah { 10 } else { 5 };
        w.kranz(1., Tuch, V(2.6, 2.4, 2.), X * 0., &[(0., -0.05), (0.04, -0.018), (0.047, 0.006)], n);
        w.kranz(1., Tuch, V(1.5, 0.16, 0.07), X * 0., &[(0.047, 0.006), (0.036, 0.034), (0.012, 0.052), (0.009, 0.13), (0., 0.133)], n);
    })
}
/// What leans at the wall of a fisher's house: oars and a trap beside the door, a net on the far corner.
pub fn am_haus(w: &mut Werk, [b, t]: [f32; 2], tuer: f32) {
    if !w.nah {
        return;
    }
    let s = tuer.signum();
    w.eigen(|w| {
        for (x, lehnt) in [(0.36, 0.), (0.58, 0.07)] {
            let (unten, oben) = (V(s * (b / 2. - x), 0.02, t / 2. + 0.62), V(s * (b / 2. - x - 0.05 - lehnt), 2.36, t / 2. + 0.09));
            let l = (oben - unten).eins();
            w.rund(0.96, Balken, HOLZ * 1.1, unten, oben - l * 0.5, 0.027);
            w.balken(0.965, Brett, HOLZ * 1.1, oben - l * 0.55, oben, 0.028, 0.15);
        }
        reuse(w, 0.965, V(s * (b / 2. + 0.14), 0.02, t / 2. + 0.36));
        let o = V(-s * (b / 2. - 0.52), 2.36, t / 2. + 0.06);
        w.brett(0.96, EICHE, o - X * 0.5, o + X * 0.5, 0.05);
        w.lokal(o + Z * 0.04, X, |w| netz(w, 0.965, 0.42, 1.25));
    });
}
