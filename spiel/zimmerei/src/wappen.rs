//! What the three lords carry in front of them: a boar, a slipper and a mug. They have chosen it themselves.
use super::*;
use std::f32::consts::PI;

const GOLD: V = V(1.5, 0.78, 0.13);
/// The cloth of each lord. Blue is ours.
const FELD: [V; 3] = [OXID, V(0.42, 0.1, 0.52), V(0.12, 0.42, 0.13)];

type Eck = [f32; 2];
fn rund(m: Eck, r: Eck, von: f32, bis: f32, n: usize) -> Vec<Eck> {
    (0..n).map(|i| von + (bis - von) * i as f32 / (n - 1) as f32).map(|a| [m[0] + r[0] * a.cos(), m[1] + r[1] * a.sin()]).collect()
}
/// Convex pieces in a square from -0.5 to 0.5, the later ones lie on top.
fn figur(herr: usize) -> Vec<(V, Vec<Eck>)> {
    let ganz = |m: Eck, r: Eck, n: usize| rund(m, r, 0., 2. * PI * (n - 1) as f32 / n as f32, n);
    let dunkel = V(0.2, 0.07, 0.03);
    match herr {
        // Walks to the left and has seen something it does not like.
        0 => {
            let mut v = vec![
                (GOLD, ganz([0.08, 0.02], [0.33, 0.2], 14)),
                (GOLD, ganz([-0.2, 0.0], [0.19, 0.18], 12)),
                (GOLD, vec![[-0.5, -0.12], [-0.28, -0.16], [-0.24, 0.12], [-0.5, 0.]]),
                (GOLD, vec![[-0.22, 0.12], [-0.1, 0.12], [-0.13, 0.31]]),
                (GOLD, vec![[0.4, 0.06], [0.5, 0.2], [0.47, 0.22], [0.36, 0.12]]),
            ];
            v.extend([-0.2, -0.07, 0.16, 0.3].map(|x| (GOLD, vec![[x - 0.035, -0.4], [x + 0.045, -0.4], [x + 0.055, -0.08], [x - 0.055, -0.08]])));
            v.extend((0..7).map(|k| -0.08 + 0.065 * k as f32).map(|x| (dunkel, vec![[x, 0.17], [x + 0.055, 0.17], [x + 0.045, 0.29 - 0.35 * (x - 0.1).abs()]])));
            v.push((V(2.6, 2.5, 2.2), vec![[-0.4, -0.13], [-0.34, -0.12], [-0.42, 0.07]]));
            v.push((dunkel, ganz([-0.24, 0.06], [0.026, 0.026], 8)));
            v
        }
        // Whoever has been in her house knows why.
        1 => vec![
            (GOLD * 0.75, vec![[-0.44, -0.2], [0.34, -0.2], [0.4, -0.12], [-0.46, -0.12]]),
            (GOLD * 0.75, vec![[0.2, -0.3], [0.36, -0.3], [0.38, -0.16], [0.2, -0.16]]),
            (V(2.5, 2.3, 2.), vec![[-0.46, -0.12], [0.04, -0.12], [0.06, 0.14], [-0.1, 0.13], [-0.3, 0.05]]),
            (V(2.5, 2.3, 2.), vec![[-0.46, -0.12], [-0.3, 0.05], [-0.44, 0.04], [-0.5, -0.02]]),
            (V(2.5, 2.3, 2.), vec![[-0.5, -0.02], [-0.44, 0.04], [-0.42, 0.18], [-0.47, 0.13]]),
            (V(2.5, 2.3, 2.), vec![[0.02, -0.12], [0.4, -0.12], [0.41, 0.0], [0.04, 0.02]]),
            (dunkel, vec![[0.05, 0.02], [0.41, 0.], [0.4, 0.06], [0.06, 0.13]]),
            (OXID * 1.3, ganz([-0.08, 0.13], [0.1, 0.09], 10)),
            (GOLD, ganz([-0.08, 0.13], [0.04, 0.036], 8)),
        ],
        // The abbey says it is a chalice.
        _ => {
            let schaum = V(2.6, 2.5, 2.2);
            let mut v: Vec<(V, Vec<Eck>)> = (0..6)
                .map(|k| [-1.5f32, -0.9, -0.3, 0.3, 0.9, 1.5].map(|a| [0.2 + 0.2 * a.cos(), -0.06 + 0.17 * a.sin()])[k])
                .collect::<Vec<_>>()
                .windows(2)
                .map(|p| {
                    let innen = |q: Eck| [0.2 + (q[0] - 0.2) * 0.62, -0.06 + (q[1] + 0.06) * 0.62];
                    (GOLD * 0.8, vec![innen(p[0]), p[0], p[1], innen(p[1])])
                })
                .collect();
            v.push((GOLD, vec![[-0.3, -0.4], [0.22, -0.4], [0.24, 0.16], [-0.32, 0.16]]));
            v.extend([-0.16, 0.0, 0.12].map(|x| (GOLD * 0.62, vec![[x - 0.012, -0.36], [x + 0.012, -0.36], [x + 0.012, 0.12], [x - 0.012, 0.12]])));
            v.push((GOLD * 0.7, vec![[-0.31, -0.32], [0.23, -0.32], [0.23, -0.26], [-0.31, -0.26]]));
            v.extend([[-0.24, 0.2], [-0.08, 0.25], [0.09, 0.24], [0.2, 0.19]].map(|m| (schaum, ganz(m, [0.12, 0.1], 10))));
            v.push((schaum, vec![[-0.28, -0.02], [-0.2, -0.02], [-0.18, 0.18], [-0.3, 0.18]]));
            v
        }
    }
}
/// The part of a convex piece in which coordinate `k` lies between `von` and `bis`.
fn streifen(p: &[Eck], k: usize, [von, bis]: [f32; 2]) -> Vec<Eck> {
    let mut p = p.to_vec();
    for (grenze, s) in [(von, 1.), (bis, -1.)] {
        let innen = |q: Eck| (q[k] - grenze) * s;
        let mut neu = vec![];
        for (i, &a) in p.iter().enumerate() {
            let b = p[(i + 1) % p.len()];
            let (x, y) = (innen(a), innen(b));
            if x >= 0. {
                neu.push(a);
            }
            if x * y < 0. {
                let t = x / (x - y);
                neu.push([0, 1].map(|j| a[j] + (b[j] - a[j]) * t));
            }
        }
        p = neu;
    }
    p
}
/// A cloth on a crossbar, to be seen from both sides. The wrong way up, if it is no longer his.
fn tuch(w: &mut Werk, herr: usize, oben: f32, b: f32, h: f32, verkehrt: bool) {
    let zeilen = if w.nah { 9 } else { 2 };
    let spalten: &[f32] = if w.nah { &[-0.5, -0.41, -0.27, -0.14, 0., 0.14, 0.27, 0.41, 0.5] } else { &[-0.5, 0.5] };
    // `s` is the side it is seen from, `d` how far the paint stands out there.
    let hin = |x: f32, t: f32, s: f32, d: f32| {
        let (x, t) = if verkehrt { (-x, 1. - t) } else { (x, t) };
        // The tails of one that hangs on its head fall over the bar.
        let (t, davor) = if t < 0. { (-t, 0.04) } else { (t, 0.) };
        // The part farther down swings more, whatever is painted on it.
        V(x * b, oben - h * t, 0.066 + davor + s * d + 0.03 * (1. + (t * 5. + x * 7.).sin()) * t)
    };
    let c = FELD[herr];
    let mut teile: Vec<(f32, V, f32, Vec<Eck>)> = vec![
        (0.8, GOLD, 0., vec![[-0.5, 1.], [-0.41, 1.], [-0.41, 0.], [-0.5, 0.]]),
        (0.8, c, 0., vec![[-0.41, 1.], [0.41, 1.], [0.41, 0.], [-0.41, 0.]]),
        (0.8, GOLD, 0., vec![[0.41, 1.], [0.5, 1.], [0.5, 0.], [0.41, 0.]]),
    ];
    for x in [-0.25, 0.25] {
        teile.push((0.8, c, 0., vec![[x - 0.25, 1.], [x - 0.05, 1.16], [x + 0.05, 1.16], [x + 0.25, 1.]]));
        teile.push((0.8, GOLD, 0., vec![[x - 0.05, 1.16], [x, 1.2], [x + 0.05, 1.16]]));
    }
    teile.extend(figur(herr).into_iter().enumerate().map(|(k, (c, p))| (0.9, c, 0.01 + 0.0012 * k as f32, p.iter().map(|q| [q[0] * 0.78, 0.46 - q[1] * 0.78 * b / h]).collect())));
    // It hangs before the mast and beats, but never through it. What is painted on it is cut along the folds of the cloth, or
    // the cloth would come through it.
    w.vorhang(oben - 0.02, 0.38, |w| {
        for (f, c, d, p) in &teile {
            for z in 0..zeilen * 5 / 4 + 1 {
                let p = streifen(p, 1, [z, z + 1].map(|z| z as f32 / zeilen as f32));
                for x in spalten.windows(2) {
                    let mut p = streifen(&p, 0, [x[0], x[1]]);
                    // A corner may lie on a cut and count twice.
                    p.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4);
                    if p.len() < 3 {
                        continue;
                    }
                    for (s, hell) in [(1., 1.), (-1., 0.72)] {
                        w.flaeche(*f, Tuch, *c * hell, &p.iter().map(|q| hin(q[0], q[1], s, *d)).collect::<Vec<_>>());
                        // One weave from edge to edge.
                        w.bild(Tuch, &p.iter().map(|q| [q[0] * 0.98 + 0.5, 0.]).collect::<Vec<_>>());
                        // From behind the beast walks the other way, as with real cloth.
                        p.reverse();
                    }
                }
            }
        }
    });
}
pub fn banner(w: &mut Werk, herr: usize, verkehrt: bool) {
    w.rund(0.2, Balken, EICHE, -Y * 0.25, Y * 3.55, 0.05);
    w.rund(0.5, Balken, HOLZ, V(-0.62, 3.2, 0.), V(0.62, 3.2, 0.), 0.035);
    if w.nah {
        w.kranz(0.55, Balken, STROH, Y * 3.55, &[(0.05, 0.), (0.085, 0.07), (0., 0.2)], 8);
        for x in [-0.3, 0.3] {
            w.rund(0.6, Tuch, STROH, V(x, 3.23, 0.), V(x * 0.15, 3.48, 0.), 0.012);
        }
        for x in [-0.45, 0., 0.45] {
            w.block(0.7, Tuch, STROH, V(x, 3.2, 0.), V(0.05, 0.09, 0.09));
        }
    }
    tuch(w, herr, 3.16, 1.06, 1.5, verkehrt);
}
/// A post with his shield on it and under it the letter, with a seal as large as his opinion of himself.
pub fn brief(w: &mut Werk, herr: usize) {
    w.pfahl(0.2, -Y * 0.25, 2.5, 0.13);
    let c = FELD[herr];
    // Shield.
    let rand = |r: f32, z: f32| [[-0.5, 0.5], [-0.5, -0.05], [-0.33, -0.38], [0., -0.6], [0.33, -0.38], [0.5, -0.05], [0.5, 0.5]].map(|q| V(q[0] * r, 1.98 + q[1] * r, z));
    for (r, z, c) in [(0.66, 0.085, GOLD * 0.6), (0.58, 0.1, c)] {
        w.flaeche(0.6, Tuch, c, &rand(r, z));
    }
    let mut hinten = rand(0.66, 0.07);
    hinten.reverse();
    w.flaeche(0.6, Balken, HOLZ, &hinten);
    for (k, (c, p)) in figur(herr).into_iter().enumerate() {
        let q: Vec<V> = p.iter().map(|q| V(q[0] * 0.46, 2.0 + q[1] * 0.46, 0.108 + 0.001 * k as f32)).collect();
        w.flaeche(0.7, Tuch, c, &q);
    }
    // Parchment, curling where no nail holds it.
    let blatt = V(1.9, 1.45, 0.85);
    let n = if w.nah { 5 } else { 1 };
    let p = |x: f32, i: usize| {
        let t = i as f32 / n as f32;
        V(x * 0.17, 1.52 - 0.5 * t, 0.075 + 0.05 * t * t * (1. + 0.6 * x))
    };
    // Nailed at the top, the rest rattles.
    w.vorhang(1.49, 0.6, |w| {
        for i in 0..n {
            let q = [p(-1., i + 1), p(1., i + 1), p(1., i), p(-1., i)];
            w.flaeche(0.9, Tuch, blatt, &q);
            w.flaeche(0.9, Tuch, blatt * 0.7, &[q[3], q[2], q[1], q[0]]);
        }
        if w.nah {
            for k in 0..7 {
                let y = 1.46 - 0.045 * k as f32;
                let l = [0.12, 0.13, 0.11, 0.13, 0.12, 0.13, 0.05][k];
                w.tafel(0.92, Tuch, V(0.08, 0.04, 0.03), V(l - 0.13, y, 0.083 + 0.2 * (1.52 - y).powi(2) * 1.), X * l, Y * 0.006);
            }
        }
        w.rund(0.95, Tuch, V(1.1, 0.05, 0.03), V(0.06, 1.08, 0.12), V(0.065, 1.08, 0.145), 0.06);
        w.tafel(0.95, Tuch, V(1.1, 0.05, 0.03), V(0.06, 0.96, 0.13), X * 0.02, Y * 0.08);
    });
    if w.nah {
        for x in [-0.14, 0.14] {
            w.block(0.92, Eisen, METALL, V(x, 1.49, 0.08), V(0.025, 0.025, 0.03));
        }
    }
}
