use super::*;
use dorf::{kamin, lampe, tisch};
use fachwerk::GIEBEL as GIEBELTON;
use land::{fass, unterstand};
use platz::fleck;
use std::f32::consts::{PI, TAU};

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Stollen => stollen(w, bau),
        Backstube => backstube(w, bau),
        Schmiede => schmiede(w, bau),
        Braukeller => {
            unterstand(w, 4.832, 5.824, 2.894, Ziegel, V(ROT.0 * 0.8, ROT.1 * 0.7, ROT.2 * 0.8));
            w.block(0.629, Bruchstein, STEIN, V(0., 1.414, -2.61), V(4.406, 2.782, 0.28));
            for r in [-1., 1.] {
                land::schalung(w, X * (r * 2.226), -Z * r, 5.298, 1.942);
                if r > 0. {
                    fass(w, V(1.107, 0.012, -1.161), 0.964, 1.93);
                } else {
                    fass(w, V(-1.738, 0.012, 1.782), 0.405, 0.892);
                }
            }
            // The kettle stands walled in over its fire, the stokehole towards the yard.
            let k = V(-1.107, 0., -1.161);
            let n = if w.nah { 16 } else { 8 };
            w.kranz(0.2, Bruchstein, STEIN, k, &[(0.98, -0.3), (0.96, 0.9), (0.9, 0.98), (0.86, 0.98)], n);
            w.kranz(0.728, Eisen, V(0.826, 0.282, 0.059), k, &[(0.86, 0.96), (0.93, 1.3), (0.93, 1.75), (0.88, 1.94)], 14);
            let f = k + Z * 0.98;
            for r in [-1., 1.] {
                w.block(0.21, Bruchstein, STEIN, f + V(0.37 * r, 0.28, 0.), V(0.22, 0.6, 0.36));
            }
            w.block(0.212, Bruchstein, STEIN * 1.08, f + V(0., 0.65, 0.), V(1.02, 0.17, 0.38));
            w.block(0.214, Bruchstein, STEIN * 0.8, f + V(0., 0.05, 0.05), V(0.56, 0.1, 0.42));
            w.block(0.1, Erde, METALL * 0.1, f + V(0., 0.33, -0.1), V(0.54, 0.5, 0.12));
            bau.platz("feuer", f + V(0., 0.12, 0.06), 0.);
            w.kranz(0.729, Eisen, V(0.826, 0.282, 0.059), V(-1.107, 1.934, -1.161), &[(0.869, 0.), (0.669, 0.387), (0.239, 0.673), (0.239, 4.4)], 14);
            bau.rauch.push([-1.107, 6.4, -1.161]);
            hopfen(w, 4.832, 5.824, 2.894);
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
            }
            bau.platz("bottich", p, 0.);
            bau.platz("korn", V(1.57, 0., 1.55), 0.);
            bau.platz("bier", V(1.57, 0., 0.35), 0.);
            lampe(w, bau, V(2.218, 2.393, 2.886));
        }
        Karrenschuppen => {
            unterstand(w, 5.88, 5.846, 3.188, Schindel, GRAUHOLZ);
            land::schalung(w, -Z * 2.732, -X, 5.623, 3.034);
            for r in [-1., 1.] {
                land::schalung(w, X * (r * 2.708), -Z * r, 5.367, 1.617);
                rad(w, V(r * 2.103, 0.71, 2.941), 0.704);
                w.lokal(X * (r * 1.374), X, |w| {
                    for j in [-1., 1.] {
                        w.brett(0.948, EICHE, V(j * 0.694, 0.488, -2.472), V(j * 0.694, 0.488, 1.882), 0.161);
                    }
                    for z in [-1.987, 1.467] {
                        w.block(0.941, Brett, HOLZ, V(0., 0.208, z), V(1.867, 0.415, 0.253));
                    }
                });
            }
            // On the left rack a new cart: bed and shafts are done, one wheel still lacks its rim.
            let o = V(-1.374, 0.65, -0.62);
            for z in [-1.55, 0.15] {
                w.block(0.949, Balken, EICHE, V(o.0, 0.61, z), V(1.6, 0.08, 0.1));
            }
            // Boards across the right one, so that things can be put down there.
            for i in 0..12 {
                let c = HOLZ * [0.9, 1.06, 0.97, 0.84][i % 4];
                w.block(0.949, Brett, c, V(1.374 + [0., 0.03, -0.02][i % 3], 0.588, -2.2 + 0.295 * i as f32), V(1.62, 0.036, 0.27));
            }
            for r in [-1., 1.] {
                w.balken(0.95, Balken, EICHE, o + V(r * 0.36, 0.05, -1.35), o + V(r * 0.36, 0.05, 1.15), 0.075, 0.085);
                w.block(0.953, Brett, HOLZ * 1.05, o + V(r * 0.45, 0.27, -0.45), V(0.045, 0.26, 1.25));
            }
            for (i, z) in [-0.98, -0.77, -0.56, -0.35, -0.14, 0.07].into_iter().enumerate() {
                w.block(0.951, Brett, HOLZ * [1., 0.88, 1.08][i % 3], o + V(0., 0.115, z), V(0.86, 0.035, 0.2));
            }
            w.block(0.953, Brett, HOLZ, o + V(0., 0.27, -1.09), V(0.9, 0.26, 0.045));
            if w.nah {
                let nabe = o + V(0.02, 0.17, 0.72);
                w.kranz(0.954, Balken, EICHE, nabe, &[(0.1, -0.09), (0.115, 0.), (0.1, 0.1), (0., 0.1)], 10);
                for j in 0..8 {
                    let d = kreis(j as f32 * TAU / 8. + 0.2);
                    w.brett(0.955, HOLZ * 1.1, nabe + d * 0.09, nabe + d * 0.45, 0.042);
                }
                // Shavings where it was planed.
                platz::wehe(w, V(0., 0.013, 0.2), 0.55, 0.85, 0.02, V(2., 1.35, 0.72), &platz::Boden::von(art));
            }
            // The wheelwright's old masterpiece hangs in the gable.
            wagenrad(w, V(0., 4.02, 2.98), 0.62, 0.95);
            bau.platz("karren", V(0., 0., 1.886), 0.);
            lampe(w, bau, V(2.698, 2.536, 2.923));
        }
        _ => unreachable!(),
    }
}
/// Hops climb the posts and hang along the beams, and steam leaves through a louvre on the ridge.
fn hopfen(w: &mut Werk, b: f32, t: f32, h: f32) {
    let first = h + 0.94 * b / 2.;
    let m = V(0., first, 0.75);
    for r in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.922, m + V(r * 0.42, -0.35, z * 0.42), 1.62, 0.13);
        }
    }
    for i in 0..if w.nah { 4 } else { 1 } {
        let hoch = if w.nah { 0.07 } else { 0.5 };
        w.block(0.93, Brett, GIEBELTON, m + Y * (if w.nah { 0.52 + i as f32 * 0.19 } else { 0.8 }), V(0.92, hoch, 0.92));
    }
    w.block(0.935, Balken, EICHE, m + Y * 1.27, V(1.06, 0.12, 1.06));
    w.kranz(0.94, Eisen, KUPFER, m + Y * 1.3, &[(0.78, 0.), (0.5, 0.26), (0.3, 0.66), (0.1, 1.1), (0.11, 1.2), (0., 1.42)], if w.nah { 16 } else { 7 });
    let mut ranke = |a: V, e: V, n: i32| {
        for i in 0..if w.nah { n } else { n / 4 } {
            let t = (i as f32 + w.los.zw(0.2, 0.8)) / if w.nah { n } else { n / 4 } as f32;
            let p = a + (e - a) * t + V(w.los.zw(-0.12, 0.12), w.los.zw(-0.24, 0.06), w.los.zw(0.05, 0.17));
            let gruen = V(0.26, 0.46, 0.06) * w.los.zw(0.6, 1.4);
            let r = if w.nah { 0.13 } else { 0.24 };
            // Hops die back in autumn and climb up again in spring.
            w.pflanze(i as usize, |w| {
                w.laub(p - Y * r * 0.9, p + Y * r * 0.7, gruen, r);
                if w.nah && i % 2 == 0 {
                    w.laub(p + V(0.05, -0.26, 0.05), p + V(0.05, -0.08, 0.05), V(0.95, 1.15, 0.26), 0.055);
                }
            });
        }
    };
    let (x, z) = (b / 2. - 0.14, t / 2. - 0.05);
    ranke(V(-x, h - 0.1, z), V(x, h - 0.1, z), 34);
    ranke(V(-x, 0.2, z), V(-x, h, z), 22);
    ranke(V(x, 0.2, z), V(x, h, z), 22);
}
pub fn rad(w: &mut Werk, p: V, r: f32) {
    wagenrad(w, p, r, 0.963);
}

pub fn wagenrad(w: &mut Werk, p: V, r: f32, zeit: f32) {
    let n = if w.nah { 16 } else { 8 };
    let punkt = |j| {
        let a = j as f32 * TAU / n as f32;
        X * a.cos() + Y * a.sin()
    };
    for i in 0..n {
        let a = punkt(i);
        let b = punkt(i + 1);
        if !w.nah {
            for f in [-1., 1.] {
                let (a, b) = if f > 0. { (a, b) } else { (b, a) };
                w.flaeche(zeit, Balken, EICHE, &[p + a * r * 0.784, p + a * r, p + b * r, p + b * r * 0.784]);
            }
            continue;
        }
        w.balken(zeit, Balken, HOLZ, p + a * (r * 0.92), p + b * (r * 0.92), 0.143 * r, 0.218 * r);
        w.balken(zeit, Eisen, METALL, p + a * r, p + b * r, 0.037 * r, 0.231 * r);
        if i % 2 == 0 {
            w.brett(zeit, HOLZ, p, p + a * r * 0.913, r * 0.091);
        }
    }
    if w.nah {
        w.rund(zeit, Balken, EICHE, p - Z * r * 0.213, p + Z * r * 0.212, r * 0.158);
    } else {
        for i in 0..3 {
            let d = punkt(i) * r;
            w.tafel(zeit, Balken, HOLZ, p, d, Z.kreuz(d) * 0.064);
        }
    }
}
/// How far one looks into the mountain, and how wide and high the way is there.
const TIEF: f32 = 2.7;
const GANG: [f32; 2] = [1.72, 3.05];
type Reihen = Vec<Vec<(V, f32)>>;
/// Two rows for each bed of a crag, its foot and its upper edge, and its top; how dark a corner is goes with it.
fn lagen(nah: bool, p: V, m: V, fuss: f32) -> (Reihen, V) {
    let (n, k) = if nah { (17, if m.1 > 2. { 4 } else { 3 }) } else { (7, 2) };
    let mut los = Los(p.0.to_bits() as u64 * 31 + p.2.to_bits() as u64 * 7 + p.1.to_bits() as u64);
    let phase = [los.zw(0., TAU), los.zw(0., TAU), los.zw(0., TAU)];
    let mut reihen: Reihen = vec![];
    for j in 0..k {
        // Thick beds and thin ones.
        let u = [j, j + 1].map(|j| (j as f32 + if j > 0 && j < k { 0.32 * (j as f32 * 2.1 + phase[1]).sin() } else { 0. }) / k as f32);
        let dick = u[1] - u[0];
        // Blocks two to four corners wide.
        let (mut rest, mut vor, mut kipp, mut spalt) = (0, 0., 0., false);
        let bloecke: Vec<_> = (0..n)
            .map(|_| {
                let neu = rest == 0;
                if neu {
                    (rest, vor, kipp) = (los.zw(2., 4.99) as i32, los.zw(-0.2, 0.05), if j + 1 < k { los.zw(-0.2, 0.2) * dick } else { 0. });
                    if !nah {
                        (vor, kipp) = (0., 0.);
                    }
                    spalt = nah && los.zw(0., 1.) < 0.45;
                }
                rest -= 1;
                (vor, kipp, neu && spalt)
            })
            .collect();
        for (r, u) in u.into_iter().enumerate() {
            let zug = 1. - u.powi(3) * 0.42;
            let reihe = (0..n)
                .map(|i| {
                    let (vor, kipp, spalt) = bloecke[i];
                    let a = TAU * (i as f32 + 0.35 * (j % 2) as f32 + if nah { los.zw(-0.16, 0.16) } else { 0. }) / n as f32;
                    let ecke = 1. + 0.12 * (3. * a + phase[1]).sin() + 0.06 * (7. * a + phase[2]).sin() + vor + if nah { los.zw(-0.035, 0.035) } else { 0. }
                        - if spalt { 0.17 } else { 0. };
                    // A ledge lies on top of each bed: the next one stands back, nothing hangs over like a shingle.
                    let weit = ecke
                        * zug
                        * if r == 1 {
                            0.99
                        } else if j == 0 {
                            1.04
                        } else {
                            0.9
                        };
                    let y = if j == 0 && r == 0 { fuss } else { m.1 * (u + if r == 1 { kipp + 0.02 * (2. * a + phase[2]).sin() } else { 0. }) };
                    let x = p.0 + m.0 * weit * a.sin() + 0.10 * m.0 * u * phase[0].sin();
                    // The beds of the whole hill dip the same way.
                    let y = y + u * (0.2 * m.0 * weit * a.sin() - 0.1 * m.2 * weit * a.cos());
                    let q = V(x, p.1 + y, p.2 + m.2 * weit * a.cos() - 0.12 * m.2 * u);
                    let dunkel = if spalt {
                        0.42
                    } else if r == 0 && j > 0 {
                        0.62
                    } else {
                        1.
                    };
                    (q, dunkel)
                })
                .collect::<Vec<_>>();
            reihen.push(reihe);
        }
    }
    (reihen, p + V(0.10 * m.0 * phase[0].sin(), m.1 * 1.02, -0.12 * m.2))
}
/// The rock leaves room for the way in, if there is one.
/// Broken, not ground: every bed is a row of blocks, each split off a little further in or out than the next,
/// with a steep face, a narrow ledge on top and here and there a cleft between two.
/// `fuss`: how deep it goes down into the ground.
pub fn berg(w: &mut Werk, p: V, m: V, fuss: f32, hohl: bool) {
    let frei = |mut q: V| {
        if hohl && q.1 < GANG[1] + 0.5 {
            // Behind its end and beside it too: from there a face would run slantwise through a corner.
            if p.0.abs() <= 1. {
                q.2 = q.2.min(-TIEF - 0.1);
            } else if q.0.abs() < GANG[0] + 0.12 {
                q.0 = (GANG[0] + 0.12) * p.0.signum();
            }
        }
        q
    };
    let (mut reihen, mut mitte) = lagen(w.nah, p, m, fuss);
    if !w.nah {
        // Few corners miss the bulges: stretched to the reach of the near one.
        let weite = |r: &Reihen| {
            r.iter()
                .flatten()
                .fold((V(9e9, 9e9, 9e9), V(-9e9, -9e9, -9e9)), |(u, o), (q, _)| (V(u.0.min(q.0), u.1.min(q.1), u.2.min(q.2)), V(o.0.max(q.0), o.1.max(q.1), o.2.max(q.2))))
        };
        let ((u, o), (nu, no)) = (weite(&reihen), weite(&lagen(true, p, m, fuss).0));
        let zieh = |q: f32, u: f32, o: f32, nu: f32, no: f32| nu + (q - u) / (o - u) * (no - nu);
        for (q, _) in reihen.iter_mut().flatten() {
            *q = V(zieh(q.0, u.0, o.0, nu.0, no.0), zieh(q.1, u.1, o.1, nu.1, no.1), zieh(q.2, u.2, o.2, nu.2, no.2));
        }
    }
    for (q, _) in reihen.iter_mut().flatten() {
        *q = frei(*q);
    }
    mitte = frei(mitte);
    let n = reihen[0].len();
    let oben = reihen.last().unwrap();
    let erde = V(0.62, 0.44, 0.27);
    let ton = |(q, dunkel): (V, f32)| {
        // Soil has washed up against the foot, and dust lies in every cleft.
        let t = if p.1 < 0.1 { (1. - q.1 / 0.5).clamp(0., 1.) } else { 0. };
        (V(1., 1., 1.) * (1. - t) + erde * t) * dunkel
    };
    let mut lege = |e: [(V, f32); 3]| {
        let [a, b, c] = e.map(|q| q.0);
        let quer = (b - a).kreuz(c - a);
        // A sliver points nowhere in particular.
        if quer.lang() < 2e-3 {
            return;
        }
        // Flat, so that each edge catches the light like a fresh break.
        w.gebogen(0.063, Erde, V(1., 1., 1.), &[a, b, c], &[quer.eins(); 3], 0.);
        w.toene(Erde, &e.map(ton));
        w.bild(Erde, &[[LEBEND, 0.]; 3]);
    };
    for (j, r) in reihen.windows(2).enumerate() {
        for i in 0..n {
            let l = (i + 1) % n;
            let (a, b, c, d) = (r[0][i], r[0][l], r[1][l], r[1][i]);
            for e in if (i + j) % 2 == 0 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] } {
                lege(e);
            }
        }
    }
    for i in 0..n {
        lege([oben[i], oben[(i + 1) % n], (mitte, 1.)]);
    }
}
/// A piece that broke off: six sides, none like the other, and an uneven break on top.
pub fn bruchstueck(w: &mut Werk, f: f32, p: V, r: f32, c: V, fels: bool) {
    let n = 5 + (w.los.zw(0., 1.99) as usize);
    let (h, dreh) = (r * w.los.zw(0.75, 1.15), w.los.zw(0., TAU));
    let neigt = V(w.los.zw(-0.3, 0.3), 0., w.los.zw(-0.3, 0.3));
    let mut ring = |y: f32, von: f32, bis: f32| -> Vec<V> {
        (0..n)
            .map(|i| {
                let d = kreis(dreh + TAU * (i as f32 + w.los.zw(-0.2, 0.2)) / n as f32) * (r * w.los.zw(von, bis));
                p + d + Y * (y + d.punkt(neigt))
            })
            .collect()
    };
    let (unten, oben) = (ring(-0.25 * r, 0.85, 1.12), ring(h, 0.5, 0.92));
    let stoff = if fels { Erde } else { Bruchstein };
    let mut lege = |q: &[V], hell: f32| {
        w.flaeche(f, stoff, c * hell, q);
        if fels {
            w.bild(Erde, &vec![[LEBEND, 0.]; q.len()]);
        }
    };
    for i in 0..n {
        let j = (i + 1) % n;
        lege(&[unten[i], unten[j], oben[j]], 0.86);
        lege(&[unten[i], oben[j], oben[i]], 1.);
    }
    // From the middle outwards: straight across, a hollow edge would leave a sliver.
    let mitte = oben.iter().fold(V(0., 0., 0.), |a, &q| a + q) * (1. / n as f32) + Y * (0.12 * r);
    for i in 0..n {
        lege(&[oben[i], oben[(i + 1) % n], mitte], 1.12);
    }
}
/// Marks living rock for the shader.
pub const LEBEND: f32 = 1000.;
const ERZ: [V; 3] = [V(0.4, 0.34, 0.31), V(0.52, 0.3, 0.2), V(0.28, 0.27, 0.28)];
fn stollen(w: &mut Werk, bau: &mut Bau) {
    // A crag of many broken blocks leans over the recessed timber portal.
    for (x, y, z, b, h, t) in [
        (-1.95, 0., -2.7, 2.0, 3.5, 1.7),
        (0.2, 0., -2.9, 2.3, 4.7, 1.9),
        (2.0, 0., -2.6, 1.9, 3.9, 1.8),
        (-2.75, 0., -0.9, 0.95, 2.7, 1.5),
        (2.75, 0., -0.8, 0.95, 2.4, 1.5),
        (-2.95, 0., 0.7, 0.75, 1.5, 0.95),
        (2.95, 0., 0.9, 0.7, 1.15, 0.9),
        (-0.8, 3.1, -1.5, 1.25, 1.15, 0.95),
        (1.1, 3.05, -1.4, 1.15, 0.95, 0.9),
        (-2.3, 2.2, -1.6, 0.95, 1.2, 0.95),
        (2.35, 2.0, -1.5, 0.85, 1.25, 0.9),
    ] {
        berg(w, V(x, y, z), V(b, h, t), -0.4, true);
    }
    if w.nah {
        // What broke off lies at the foot.
        for j in 0..34 {
            let p = V(w.los.zw(2.35, 3.4) * if j % 2 == 0 { 1. } else { -1. }, 0., w.los.zw(0.5, 3.5));
            let r = w.los.zw(0.09, 0.36);
            let c = V(1.02, 0.97, 0.9) * w.los.zw(0.75, 1.05);
            bruchstueck(w, 0.073, p, r, c, true);
        }
    }
    // The way in: rough rock that loses the daylight within a few steps.
    let [x, h] = GANG;
    let n = if w.nah { 5 } else { 1 };
    let licht = |k: usize| V(1.35, 1.08, 0.85) * (0.24 + 0.76 * (1. - k as f32 / n as f32).powf(1.5));
    let ring = |k: usize| {
        let (z, v) = (-0.5 - (TIEF - 0.5) * k as f32 / n as f32, 0.07 * (k as f32 * 2.3).sin());
        [V(-x, -0.02, z), V(-x + v, h * 0.55, z), V(-x * 0.86, h, z), V(x * 0.86, h - v * 0.5, z), V(x + v, h * 0.55, z), V(x, -0.02, z)]
    };
    for k in 0..n {
        let (a, b) = (ring(k), ring(k + 1));
        for i in 0..6 {
            let j = (i + 1) % 6;
            w.flaeche(0.163, Erde, licht(k), &[b[i], b[j], a[j], a[i]]);
            w.toene(Erde, &[licht(k + 1), licht(k + 1), licht(k), licht(k)]);
            if i < 5 {
                w.bild(Erde, &[[LEBEND, 0.]; 4]);
            }
        }
    }
    let mut ende = ring(n);
    ende.reverse();
    w.flaeche(0.163, Erde, licht(n), &ende);
    w.bild(Erde, &[[LEBEND, 0.]; 6]);
    if w.nah {
        // Where they left off yesterday: the vein runs up the face, and what fell from it lies below.
        let rand =
            |j: usize, r: f32| V(-1.5 + 0.375 * j as f32, 0.7 + 0.23 * j as f32 + 0.1 * (j as f32 * 2.7).sin() + r * (0.13 + 0.07 * (j as f32 * 1.9 + r).sin()), -TIEF + 0.02);
        for j in 0..8 {
            w.flaeche(0.165, Erde, V(0.62, 0.3, 0.15), &[rand(j, -1.), rand(j + 1, -1.), rand(j + 1, 1.), rand(j, 1.)]);
            w.bild(Erde, &[[LEBEND, 0.]; 4]);
        }
        for j in 0..9 {
            let u = j as f32;
            let r = 0.15 + 0.06 * (u * 2.9).sin();
            bruchstueck(w, 0.165, V((u * 5.3).sin() * 1.2, 0., -TIEF + 0.2 + 0.25 * (u * 1.7).cos().abs()), r, ERZ[j % 3] * 1.6, true);
        }
    }
    if w.nah {
        for (i, z) in [-1.2, -1.95].into_iter().enumerate() {
            let c = 1.05 - 0.4 * i as f32;
            for r in [-1., 1.] {
                w.brett(0.28, EICHE * c, V(r * 1.6, 0., z), V(r * 1.42, 2.86, z), 0.22);
            }
            w.brett(0.35, HOLZ * c, V(-1.6, 2.88, z), V(1.6, 2.88, z), 0.22);
        }
    }
    // A second light, further in.
    lampe(w, bau, V(1.18, 2.12, -0.93));
    for r in [-1., 1.] {
        w.block(0.416, Brett, EICHE, V(1.99 * r, 1.465, -0.023), V(0.112, 2.93, 1.19));
        w.block(0.432, Balken, EICHE, V(1.857 * r, 3.081, -0.204), V(0.178, 0.277, 1.964));
    }
    w.block(0.426, Brett, EICHE, V(0., 3.282, -0.463), V(4.024, 0.142, 2.427));
    for i in 0..3 {
        if !w.nah && i != 2 {
            continue;
        }
        let p = Z * (i as f32 * 0.534 - 0.541);
        for r in [-1., 1.] {
            let q = p + X * (r * 1.963);
            w.brett(0.27, EICHE, q, q + V(-0.334 * r, 3.031, 0.), 0.296);
            w.brett(0.379, HOLZ, q + V(-0.176 * r, 2.053, 0.), q + V(-1.032 * r, 2.968, 0.), 0.213);
        }
        w.block(0.347, Balken, HOLZ, p + Y * 3.097, V(4.298, 0.298, 0.326));
    }
    for j in -4..9 {
        if !w.nah && (j < 0 || j % 2 != 0) {
            continue;
        }
        if w.nah && j >= 0 {
            for r in [-1., 1.] {
                let p = V(r * 0.806, 0.123, j as f32 * 0.486 - 0.404);
                w.rund(0.222, Eisen, METALL, p, p + Y * 0.037, 0.043);
            }
        }
        w.block(0.19, Balken, EICHE * if j < 0 { 0.6 + 0.14 * j as f32 } else { 1. }, V(0., 0.065, j as f32 * 0.486 - 0.404), V(1.863, 0.131, 0.133));
    }
    for r in [-1., 1.] {
        w.block(0.212, Brett, HOLZ, V(0.622 * r, 0.154, 1.686), V(0.271, 0.064, 4.37));
        w.block(0.226, Eisen, METALL, V(0.622 * r, 0.194, 1.686), V(0.102, 0.019, 4.37));
        if w.nah {
            // On into the dark.
            w.block(0.212, Brett, HOLZ * 0.5, V(0.622 * r, 0.154, -1.5), V(0.271, 0.064, 2.));
            w.block(0.226, Eisen, METALL * 0.6, V(0.622 * r, 0.194, -1.5), V(0.102, 0.019, 2.));
        }
        w.pfahl(0.33, V(2.638, 0., r * 0.664), 1.566, 0.138);
        w.lokal(V(r * 0.622, 0.477, 1.946), Z, |w| {
            for j in [-1., 1.] {
                rad(w, X * (0.524 * j), 0.279);
            }
        });
    }
    w.rund(0.438, Balken, HOLZ, V(2.638, 1.329, -0.811), V(2.638, 1.329, 0.863), 0.316);
    w.dreh(bau, V(2.638, 1.329, 0.874), Z, |w| rad(w, X * 0., 0.618));
    for r in [-1., 1.] {
        let a = V(0., 0.477, 1.946 + 0.524 * r);
        w.rund(0.966, Eisen, METALL, a - X * 0.643, a + X * 0.643, 0.082);
        w.block(0.967, Balken, EICHE, a + Y * 0.08, V(1.078, 0.14, 0.189));
    }
    let p = V(0., 0.993, 1.946);
    w.block(0.969, Brett, HOLZ, p, V(1.12, 0.841, 1.64));
    for j in [-1., 1.] {
        w.block(0.974, Eisen, METALL, p + Y * (j * 0.297), V(1.17, 0.098, 1.664));
    }
    // Heaped with ore, not closed with a lid.
    w.block(0.982, Erde, METALL, p + Y * 0.36, V(1.048, 0.017, 1.476));
    let zahl = if w.nah { 46 } else { 6 };
    for j in 0..zahl {
        let u = V(w.los.zw(-1., 1.), 0., w.los.zw(-1., 1.));
        let r = if w.nah { w.los.zw(0.08, 0.15) } else { 0.32 };
        let hoch = 0.15 * (1. - u.0 * u.0) * (1. - u.2 * u.2);
        let o = p + V(u.0 * (0.5 - r * 0.8), 0.35 + hoch, u.2 * (0.72 - r * 0.8));
        let c = ERZ[j % 3] * w.los.zw(0.8, 1.2);
        bruchstueck(w, 0.982, o, r, c * 2.2, true);
    }
    // The heap where the lumps are broken up.
    for j in 0..if w.nah { 34 } else { 7 } {
        let q = ((j as f32 + 0.5) / if w.nah { 34. } else { 7. }).sqrt();
        let d = kreis(j as f32 * 2.4) * q;
        let c = ERZ[j % 3];
        let r = if w.nah { [0.2, 0.15, 0.24][j % 3] } else { 0.3 };
        bruchstueck(w, 0.074, V(2.12 + d.0 * 0.95, 0.42 * (1. - q * q) - 0.03, 3.4 + d.2 * 0.36), r, c * 2.2, true);
    }
    bau.platz("eisen", p + Y * 0.5, 0.);
    bau.platz("kohle", V(-2.32, 0., 2.122), 0.);
    lampe(w, bau, V(-1.54, 2.314, 0.89));
}
fn backstube(w: &mut Werk, bau: &mut Bau) {
    let p = V(0., 0., -0.472);
    // The oven stands in the open, only the baker has a roof.
    let (tief, h) = (2.2, 3.15);
    for x in [-1., 1.] {
        for z in [0.72, 2.68] {
            let fuss = V(x * 2.12, 0., z);
            w.block(0.13, Bruchstein, STEIN, fuss - Y * 0.252, V(0.368, 1.096, 0.368));
            w.pfahl(0.248, fuss + Y * 0.296, h - 0.3, 0.19);
            if w.nah && z > 1. {
                w.brett(0.392, EICHE, fuss + Y * (h - 0.9), fuss + V(-x * 0.72, h - 0.1, 0.), 0.13);
            }
        }
        w.brett(0.366, EICHE, V(x * 2.12, h - 0.08, 0.5), V(x * 2.12, h - 0.08, 2.9), 0.18);
    }
    for z in [0.72, 2.68] {
        w.block(0.364, Balken, EICHE, V(0., h - 0.09, z), V(4.6, 0.2, 0.18));
    }
    w.lokal(Z * 1.7, -Z, |w| {
        for u in [1., -1.] {
            w.lokal(Z * (2.12 * u) + Y * (h - fachwerk::TRAUFE), X * u, |w| fachwerk::brettergiebel(w, tief / 2. - 0.14, 0.86, 0., false, &[]));
        }
        dach::Dach::neu(tief, 4.44, h, 0.86).weit(0.32, 0.36).mit(1).decke(w, Ziegel, V(ROT.0 * 1.12, ROT.1 * 1.6, ROT.2 * 1.1));
    });
    w.kranz(0.146, Bruchstein, STEIN, p, &[(1.944, -0.8), (1.944, 0.922), (0., 0.922)], if w.nah { 24 } else { 8 });
    let m = V(0., 0.932, 1.494);
    w.block(0.311, Bruchstein, STEIN, m - Y * 0.155 - Z * 0.16, V(2.86, 0.293, 1.174));
    w.brett(0.547, EICHE, m + V(-1.05, -0.175, 0.428), m + V(1.05, -0.175, 0.428), 0.176);
    for x in [-1., 1.] {
        w.block(0.3, Bruchstein, STEIN * 0.94, V(x * 1.13, 0.312, 1.6), V(0.34, 0.65, 0.5));
    }
    // It is warm all year round: no snow stays on it (haus.gdshader).
    w.geschuettet(Bruchstein, |w| kuppel(w, p));
    if !w.nah {
        w.block(0.452, Bruchstein, STEIN, m + Y * 0.471 - Z * 0.384, V(2.4, 0.964, 0.964));
        w.tafel(0.705, Eisen, METALL * 0.29, m + Y * 0.368 + Z * 0.112, X * 0.793, Y * 0.39);
        w.block(0.753, Erde, ROT * 1.25, m + Y * 0.86 + Z * 0.113, V(1.982, 0.305, 0.39));
    } else {
        backofen(w, m);
        ofenbogen(w, m);
        // Next to the fire lies what goes into it, split and dry.
        for j in 0..3 {
            for i in 0..11 - 2 * j {
                let l: [f32; 6] = std::array::from_fn(|_| w.los.zw(-1., 1.));
                let q = V((i as f32 - 5. + j as f32) * 0.152 + 0.02 * l[0], 0.075 + j as f32 * 0.138, 1.5);
                let dick = 0.068 + 0.008 * l[1];
                w.rund(0.958, Balken, V(0.34, 0.19, 0.11) * (1. + 0.25 * l[2]), q, q + V(0.02 * l[3], 0.01 * l[4], 0.36 + 0.05 * l[5]), dick);
            }
        }
        for (x, lang, was) in OFENGERAET {
            ofengeraet(w, p, x, lang, was);
        }
    }
    let stapel = V(0.15, 0., -1.1);
    // The stack rides on a base with a sloping top, else the dome would cut it off in jags.
    w.kranz(0.56, Bruchstein, STEIN * 1.05, stapel, &[(0.86, 2.3), (0.86, 2.98), (0.73, 3.1)], 4);
    kamin(w, bau, stapel + Y * 5.05, 1.02);
    w.gewischt(|w| tisch(w, V(-1.1, 0., 3.083), 1.6));
    // The baskets stand low enough for the peel to pass over them.
    let gestell = V(1.53, 0., 2.42);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.943, gestell + V(x * 0.33, 0., z * 0.35), 0.58, 0.08);
        }
        w.brett(0.946, EICHE, gestell + V(x * 0.33, 0.2, -0.35), gestell + V(x * 0.33, 0.2, 0.35), 0.055);
    }
    for i in 0..4 {
        w.block(0.949, Brett, HOLZ * (0.94 + 0.1 * (i as f32 * 2.3).sin()), gestell + V(0., 0.602, (i as f32 - 1.5) * 0.205), V(0.8, 0.044, 0.196));
    }
    if w.nah {
        // Flour where the dough is worked, a bowl of water, a scraper.
        let k = V(-1.15, 0.937, 3.0);
        fleck(w, 0.955, k, X * 0.36, Z * 0.24, V(2.1, 1.95, 1.6) * 0.8);
        w.gewischt(|w| w.kranz(0.955, Brett, HOLZ * 1.2, V(-1.72, 0.935, 3.26), &[(0.07, 0.), (0.12, 0.05), (0.13, 0.085), (0.115, 0.085), (0.1, 0.05), (0., 0.045)], 12));
        w.block(0.957, Eisen, METALL * 3., V(-1.42, 0.945, 3.3), V(0.14, 0.012, 0.09));
        w.rund(0.957, Balken, HOLZ, V(-1.49, 0.955, 3.345), V(-1.35, 0.955, 3.345), 0.016);
    }
    bau.platz("mehl", V(-1.72, 0., 1.32), 0.);
    bau.platz("tisch", V(-1.1, 1.02, 2.87), 0.);
    bau.platz("ofen", m + V(0., 0.05, -0.62), 0.);
    bau.platz("brot", V(1.53, 0.625, 2.15), 0.);
    // Where the peel leans: against the post beside the baskets.
    bau.platz("schieber", V(1.9, 1.12, 3.02), 0.);
    lampe(w, bau, V(2.114, 2.066, 2.487));
}
/// Height and radius of the dome `t` of a right angle up from where it begins to lean in.
fn haube(t: f32) -> (f32, f32) {
    let (s, c) = (t * PI / 2.).sin_cos();
    (1.3 + 1.843 * s, 1.89 * c.max(0.).powf(0.75))
}
/// Where the band of bricks lies on it.
const BAND: f32 = 0.41;
/// Courses of stone round the oven, a band of bricks that holds them together, and a cap laid from the top outwards.
fn kuppel(w: &mut Werk, p: V) {
    let ton = V(1.4, 0.74, 0.4);
    let n = if w.nah { 36 } else { 12 };
    // Height, radius and slope of the skin from ring to ring.
    let mut ringe = vec![(0.91, 1.892, V(1., 0., 0.))];
    for t in if w.nah { &[0., 0.158, 0.29, BAND, 0.53, 0.66, 0.8, 0.92, 1.][..] } else { &[0.1, BAND, 0.7, 1.][..] } {
        let ((y, r), (tief, breit), (hoch, schmal)) = (haube(*t), haube((t - 0.02).max(0.)), haube((t + 0.02).min(1.)));
        ringe.push((y, r, V(hoch - tief, breit - schmal, 0.).eins()));
    }
    let weit = |a: &(f32, f32, V), b: &(f32, f32, V)| (b.0 - a.0).hypot(b.1 - a.1);
    let kappe = ringe.iter().position(|r| r.0 == haube(BAND).0).unwrap();
    for j in 0..n {
        let (a, b) = ([0., 1.]).map(|k| (j as f32 + k - 0.5) * TAU / n as f32).into();
        let (mut hoch, mut rest) = (0., ringe[kappe..].windows(2).map(|r| weit(&r[0], &r[1])).sum::<f32>());
        for (i, r) in ringe.windows(2).enumerate() {
            let schritt = weit(&r[0], &r[1]);
            // The lowest course leaves the mouth open.
            if w.nah && r[1].0 < 1.76 && (a + 0.01).cos().min((b - 0.01).cos()) > 0.86 {
                hoch += schritt;
                continue;
            }
            let ecke = |w: f32, r: &(f32, f32, V)| (p + kreis(w) * r.1 + Y * r.0, kreis(w) * r.2.0 + Y * r.2.1);
            let e = [ecke(b, &r[0]), ecke(b, &r[1]), ecke(a, &r[1]), ecke(a, &r[0])];
            // Six pictures go once round it, in the cap the stones lie round the top.
            let uv = if i < kappe {
                [[b, hoch], [b, hoch + schritt], [a, hoch + schritt], [a, hoch]].map(|[w, y]| [w * 12. / TAU, y])
            } else {
                [(b, rest), (b, rest - schritt), (a, rest - schritt), (a, rest)].map(|(w, r)| [w.sin() * r, -w.cos() * r])
            };
            let ecken = if r[1].1 < 0.01 { vec![0, 1, 3] } else { vec![0, 1, 2, 3] };
            let [ort, normale] = [0, 1].map(|k| ecken.iter().map(|&i| if k == 0 { e[i].0 } else { e[i].1 }).collect::<Vec<_>>());
            w.gebogen(0.364, Bruchstein, ton * (1. + 0.05 * (j as f32 * 5.2).sin()), &ort, &normale, 0.);
            w.bild(Bruchstein, &ecken.iter().map(|&i| uv[i]).collect::<Vec<_>>());
            if i < kappe { hoch += schritt } else { rest -= schritt }
        }
    }
    let (y, r) = haube(BAND);
    if !w.nah {
        w.kranz(0.366, Bruchstein, ZIEGELROT, p, &[(r + 0.05, y - 0.06), (r, y + 0.08)], 12);
        return;
    }
    for j in 0..38 {
        let punkt = |k: f32| p + kreis((j as f32 + k) * TAU / 38.) * (r + 0.005) + Y * (y + 0.008);
        w.balken(0.366, Erde, ziegelton(j), punkt(0.04), punkt(0.96), 0.13, 0.11);
    }
}
const ZIEGELROT: V = V(0.5, 0.17, 0.085);
/// No two come out of the kiln alike.
fn ziegelton(j: i32) -> V {
    let los = |k: f32| 0.5 + 0.5 * (j as f32 * k + 1.7).sin();
    let c = ZIEGELROT * (0.8 + 0.4 * los(7.3));
    V(c.0, c.1 * (0.88 + 0.3 * los(3.1)), c.2 * (0.85 + 0.25 * los(3.1)))
}
/// Black where the smoke comes out: how much of its colour a stone keeps at this height over the mouth.
fn verrusst(hoch: f32) -> f32 {
    1. - 0.72 * ((hoch - 0.3) / 0.5).clamp(0., 1.)
}
/// Wedges of brick over the mouth with mortar between them and a keystone.
fn ofenbogen(w: &mut Werk, m: V) {
    const N: i32 = 15;
    // From angle to angle, from radius to radius, from back to front.
    let keil = |w: &mut Werk, f: f32, c: V, a: [f32; 2], r: [f32; 2], z: [f32; 2]| {
        let e = |i: usize, j: usize, k: usize| {
            let (s, c) = (a[i] * PI / N as f32).sin_cos();
            m + V(r[j] * c, r[j] * s, z[k])
        };
        let [o, i] = [1, 0];
        for p in [
            [e(0, i, 1), e(0, o, 1), e(1, o, 1), e(1, i, 1)],
            [e(0, o, 0), e(0, i, 0), e(1, i, 0), e(1, o, 0)],
            [e(0, o, 0), e(1, o, 0), e(1, o, 1), e(0, o, 1)],
            [e(0, i, 1), e(1, i, 1), e(1, i, 0), e(0, i, 0)],
            [e(0, i, 0), e(0, o, 0), e(0, o, 1), e(0, i, 1)],
            [e(1, i, 1), e(1, o, 1), e(1, o, 0), e(1, i, 0)],
        ] {
            w.flaeche(f, Erde, c, &p);
            let russ = p.map(|q| {
                let ab = q - m;
                c * if ab.0.hypot(ab.1) < 0.95 { verrusst(ab.1 + 0.12) } else { verrusst(ab.1 - 0.35) }
            });
            w.toene(Erde, &russ);
        }
    };
    for i in 0..N {
        let a = i as f32;
        keil(w, 0.752, V(0.62, 0.45, 0.31), [a, a + 1.], [0.812, 1.09], [-0.05, 0.302]);
        let schluss = i == N / 2;
        let los = |k: f32| 0.012 * (a * k).sin();
        let c = if schluss { STEIN * 1.2 } else { ziegelton(i) };
        let (hoch, vorn) = if schluss { (1.2, 0.36) } else { (1.115 + los(4.1), 0.322 + los(2.7)) };
        keil(w, 0.753, c, [a + if i == 0 { 0. } else { 0.045 }, a + if i == N - 1 { 1. } else { 0.955 }], [0.795, hoch], [-0.07, vorn]);
    }
}
/// The room behind the arch: a vault over a floor of stone, black at the back and under the crown.
fn backofen(w: &mut Werk, m: V) {
    let n = 14;
    // How wide the vault is at each depth, before the wall closes it.
    let gewoelbe = [(0.1, 0.8), (-0.3, 0.765), (-0.68, 0.72), (-1.05, 0.61), (-1.3, 0.42), (-1.43, 0.)];
    let punkt = |i: usize, (z, r): (f32, f32)| {
        let a = i as f32 * PI / n as f32;
        V(m.0 + r * a.cos(), m.1 + r * a.sin(), m.2 + z)
    };
    // How much of its colour the depth leaves.
    let tief = |z: f32| 0.16 + 0.62 * ((z + 1.1) / 1.2).clamp(0., 1.);
    for g in gewoelbe.windows(2) {
        let ende = g[1].1 == 0.;
        for i in 0..n {
            let e = if ende { [(i, 0), (i + 1, 0), (i, 1), (i, 1)] } else { [(i, 1), (i, 0), (i + 1, 0), (i + 1, 1)] };
            let e = if ende { &e[..3] } else { &e[..] };
            let ort: Vec<V> = e.iter().map(|&(i, k)| punkt(i, g[k])).collect();
            w.flaeche(0.705, Bruchstein, STEIN, &ort);
            w.bild(Bruchstein, &e.iter().map(|&(i, k)| [i as f32 * 0.17, g[k].0]).collect::<Vec<_>>());
            w.toene(Bruchstein, &ort.iter().map(|q| V(0.95, 0.47, 0.29) * (tief(q.2 - m.2) * verrusst(q.1 - m.1 + 0.1))).collect::<Vec<_>>());
        }
        let boden = [punkt(n, g[0]), punkt(0, g[0]), punkt(0, g[1]), punkt(n, g[1])].map(|q| q + Y * 0.004);
        let boden = if ende { &boden[..3] } else { &boden[..] };
        w.flaeche(0.703, Bruchstein, STEIN, boden);
        w.bild(Bruchstein, &boden.iter().map(|q| [q.0, -q.2]).collect::<Vec<_>>());
        w.toene(Bruchstein, &boden.iter().map(|q| STEIN * tief(q.2 - m.2)).collect::<Vec<_>>());
    }
    fleck(w, 0.71, m + V(0., 0.01, -0.62), X * 0.66, Z * 0.3, V(0.2, 0.185, 0.175));
    // The front wall round the arch.
    let (breit, hoch) = (1.2, 0.953);
    for x in [-1., 1.] {
        w.block(0.452, Bruchstein, STEIN, m + V(x * 1.01, hoch * 0.5, -0.384), V(0.38, hoch, 0.964));
    }
    w.block(0.452, Bruchstein, STEIN, m + V(0., hoch - 0.06, -0.384), V(2. * breit, 0.12, 0.964));
    let rand = |i: usize| {
        let a = i as f32 * PI / n as f32;
        let k = (breit / a.cos().abs().max(1e-3)).min(hoch / a.sin().max(1e-3));
        m + V(k * a.cos(), k * a.sin(), 0.098)
    };
    for i in 0..n {
        w.flaeche(0.452, Bruchstein, STEIN, &[punkt(i, (0.098, 0.8)), rand(i), rand(i + 1), punkt(i + 1, (0.098, 0.8))]);
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Ofengeraet {
    Schieber,
    /// Draws the embers to the back.
    Kruecke,
    /// Wet rags that wipe the floor before the bread goes in.
    Wisch,
}
/// What leans at the oven beside the mouth: how far to the side, how long, what.
const OFENGERAET: [(f32, f32, Ofengeraet); 3] = [(-0.745, 1.62, Ofengeraet::Schieber), (-0.8, 1.72, Ofengeraet::Kruecke), (-0.845, 1.4, Ofengeraet::Wisch)];
fn ofengeraet(w: &mut Werk, p: V, x: f32, lang: f32, was: Ofengeraet) {
    let aussen = V(x, 0., (1. - x * x).sqrt());
    let quer = Y.kreuz(aussen);
    let dick = if was == Ofengeraet::Wisch { 0.1 } else { 0.03 };
    let (fuss, kopf) = (p + aussen * 2.14, p + aussen * (1.862 + dick) + Y * lang);
    let laengs = (kopf - fuss).eins();
    w.rund(0.951, Balken, HOLZ * (0.75 - 0.4 * x), fuss, kopf, 0.021);
    match was {
        Ofengeraet::Schieber => {
            let m = kopf + laengs * 0.15;
            w.rund(0.96, Brett, HOLZ, m - aussen * 0.013, m + aussen * 0.013, 0.18);
        }
        Ofengeraet::Kruecke => w.balken(0.96, Eisen, METALL * 1.4, kopf - quer * 0.16, kopf + quer * 0.16, 0.1, 0.022),
        Ofengeraet::Wisch => {
            // Tied on in the middle, the rags hang over it.
            for k in 0..9 {
                let r = kreis(k as f32 * TAU / 9.);
                let (oben, unten) = (kopf + Y * 0.02 + r * 0.02, kopf + r * 0.085 - Y * (0.24 + 0.05 * (k as f32 * 2.7).sin()));
                w.balken(0.96, Tuch, LEINEN * (0.32 + 0.1 * (k as f32 * 1.9).sin()), oben, unten, 0.055, 0.02);
            }
        }
    }
}
/// The hearth of the smith from the ground to the top of its stack: `p` is the middle of its foot.
fn esse(w: &mut Werk, bau: &mut Bau, p: V) {
    const KOHLE: V = V(0.066, 0.06, 0.058);
    const RUSS: V = V(0.03, 0.025, 0.022);
    w.block(0.128, Bruchstein, STEIN, p + Y * 0.42, V(2.338, 0.836, 1.68));
    // A slab over it, its edge worn by tongs.
    w.block(0.21, Bruchstein, STEIN * 1.22, p + Y * 0.85, V(2.42, 0.075, 1.76));
    if w.nah {
        // Below the fire an arch for the ashes.
        let (m, r, h) = (p + V(-0.42, 0., 0.84), 0.33, 0.26);
        let bogen = |i: usize, r: f32| {
            let (s, c) = (PI * i as f32 / 8.).sin_cos();
            m + V(-r * c, h + r * s, 0.)
        };
        let mut loch = vec![m + X * r + Z * 0.004, m + V(r, h, 0.004)];
        loch.extend((1..8).rev().map(|i| bogen(i, r) + Z * 0.004));
        loch.extend([m + V(-r, h, 0.004), m - X * r + Z * 0.004]);
        w.flaeche(0.3, Erde, RUSS, &loch);
        for i in 0..8 {
            let c = V(0.98, 0.33, 0.17) * w.los.zw(0.75, 1.15);
            let (a, b) = (bogen(i, r + 0.065), bogen(i + 1, r + 0.065));
            w.balken(0.3, Bruchstein, c, a, b, 0.14, 0.06);
        }
        for r in [-0.395, 0.395] {
            w.block(0.3, Bruchstein, STEIN * 1.2, m + V(r, h * 0.5, 0.), V(0.14, h, 0.06));
        }
        for j in 0..9 {
            let u = j as f32;
            let (g, hell) = (w.los.zw(0.03, 0.06), w.los.zw(0.5, 1.2));
            kohle(w, 0.98, m + V(0.24 * (u * 2.4).sin(), 0.008, 0.04 + 0.13 * (u * 1.7).cos().abs()), g, V(0.3, 0.27, 0.25) * hell);
        }
    }
    // The fire wall stands on the ground and carries the hood at the back, two cheeks carry it at the sides.
    w.block(0.428, Bruchstein, STEIN, p + V(0., 1.2, -0.88), V(2.2, 2.4, 0.28));
    for r in [-1., 1.] {
        w.block(0.43, Bruchstein, STEIN * 1.06, p + V(1.02 * r, 1.53, -0.56), V(0.2, 1.3, 0.4));
        w.block(0.44, Bruchstein, STEIN * 1.25, p + V(1.02 * r, 2.15, -0.53), V(0.26, 0.09, 0.48));
    }
    // An oak frame all round, struts under its free end.
    let (unten, oben) = (2.19, 2.37);
    for r in [-1., 1.] {
        let x = p + V(1.09 * r, (unten + oben) * 0.5, 0.);
        w.brett(0.5, EICHE * 1.15, x - Z * 1.0, x + Z * 0.86, oben - unten);
        if w.nah {
            w.brett(0.51, EICHE, p + V(1.02 * r, 1.62, -0.4), p + V(1.05 * r, unten + 0.03, 0.3), 0.1);
        }
    }
    let vorn = p + V(0., (unten + oben) * 0.5, 0.86);
    w.brett(0.505, EICHE * 1.15, vorn - X * 1.27, vorn + X * 1.27, oben - unten + 0.02);
    // The hood is clay on wattle, limed once and smoked ever since. It runs up into the stack in a bend.
    let schlot = p + V(0., 6.7, -0.1);
    let s = 0.68;
    // Height, half its width, and where it begins and ends from front to back.
    let ringe = [(oben - 0.01, 1.13, 0.9, -1.02), (2.62, 0.93, 0.7, -0.95), (2.94, 0.77, 0.6, -0.85), (3.3, s, s - 0.1, -s - 0.1)];
    let ecken = |(y, x, v, h): (f32, f32, f32, f32)| [V(-x, y, v), V(x, y, v), V(x, y, h), V(-x, y, h)].map(|q| p + q);
    for (k, r) in ringe.windows(2).enumerate() {
        let (a, b) = (ecken(r[0]), ecken(r[1]));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let putz = V(2.55, 1.86, 1.12) * [0.4, 0.5, 0.58][k];
            // Which way each bend looks: between the slope below and the one above.
            let nach = |ring: usize| {
                let steil = |k: usize| {
                    let (a, b) = (ecken(ringe[k]), ecken(ringe[k + 1]));
                    (a[j] - a[i]).kreuz(b[j] - a[i]).eins()
                };
                (steil(ring.min(2)) + steil(ring.max(1) - 1)).eins()
            };
            let (u, v) = (nach(k), nach(k + 1));
            w.gebogen(0.553, Putz, putz, &[a[i], a[j], b[j], b[i]], &[u, u, v, v], 0.);
            // From below one looks into soot.
            if w.nah {
                let m = p + Y * a[0].1;
                let innen = |q: V| m + (q - m) * 0.95;
                w.flaeche(0.552, Erde, RUSS, &[innen(a[j]), innen(a[i]), innen(b[i]), innen(b[j])]);
            }
        }
    }
    // A stack as broad as the smith. A course of slabs lies where the hood ends.
    w.block(0.558, Bruchstein, STEIN * 1.05, V(schlot.0, (schlot.1 + 3.28) * 0.5, schlot.2), V(1.36, schlot.1 - 3.28, 1.36));
    w.block(0.559, Bruchstein, STEIN * 1.3, V(schlot.0, 3.32, schlot.2), V(1.5, 0.1, 1.5));
    if w.nah {
        dorf::eckziegel(w, schlot, 1.36);
    }
    dorf::kopf(w, schlot, 1.36);
    bau.rauch.push((schlot + Y * 0.62).ort());
    // The pan, heaped with charcoal. Where it burns there is a hollow: the embers in it come and go with the smith.
    let m = p + V(0.1, 0.915, 0.12);
    w.block(0.955, Eisen, METALL, m - Y * 0.01, V(1.9, 0.06, 1.3));
    for (o, d) in [(Z * 0.66, V(2., 0.17, 0.05)), (Z * -0.66, V(2., 0.17, 0.05)), (X * -0.97, V(0.05, 0.17, 1.3)), (X * 0.97, V(0.05, 0.17, 1.3))] {
        w.block(0.956, Eisen, METALL * 1.5, m + o + Y * 0.015, d);
    }
    let glut = p + V(0.43, 1., 0.42);
    let hoch = |x: f32, z: f32| {
        let (dx, dz) = ((x - glut.0) / 0.62, (z - glut.2) / 0.4);
        let mulde = (1. - dx * dx - dz * dz).max(0.);
        let rand = ((0.95 - (x - m.0).abs()) / 0.3).min((0.65 - (z - m.2).abs()) / 0.22).clamp(0., 1.);
        0.965 + 0.075 * rand.sqrt() * (1. - mulde).max(0.) + 0.012 * (x * 23.).sin() * (z * 19.).cos() * rand
    };
    let (nx, nz) = if w.nah { (12, 8) } else { (3, 2) };
    let q = |i: usize, k: usize| {
        let (x, z) = (m.0 - 0.95 + 1.9 * i as f32 / nx as f32, m.2 + 0.65 - 1.3 * k as f32 / nz as f32);
        V(x, hoch(x, z), z)
    };
    // The tones run into each other, or one sees the squares.
    let ton: Vec<V> = (0..(nx + 1) * (nz + 1)).map(|_| KOHLE * w.los.zw(0.55, 1.35)).collect();
    for i in 0..nx {
        for k in 0..nz {
            let ecken = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
            w.flaeche(0.978, Erde, KOHLE, &ecken.map(|(i, k)| q(i, k)));
            w.toene(Erde, &ecken.map(|(i, k)| ton[i * (nz + 1) + k]));
        }
    }
    for j in 0..if w.nah { 120 } else { 0 } {
        let (x, z) = (m.0 + w.los.zw(-0.87, 0.87), m.2 + w.los.zw(-0.57, 0.57));
        // None where the iron lies.
        if ((x - glut.0) / 0.5).hypot((z - glut.2) / 0.3) < 1. {
            continue;
        }
        let (g, hell) = (w.los.zw(0.035, 0.07), w.los.zw(0.8, 1.9));
        kohle(w, 0.979, V(x, hoch(x, z) - 0.012, z), g, KOHLE * if j % 9 == 0 { 3.2 } else { hell });
    }
    bau.platz("esse", glut, 0.);
}
/// An anvil on its block: the foot, a narrow waist, a flat face with a heel, and the horn. `q` is the middle on the ground, the face lies at 0.75 m.
fn amboss(w: &mut Werk, q: V) {
    const BLANK: V = V(0.2, 0.19, 0.185);
    let (fuss, bahn) = (0.4, 0.7495);
    w.kranz(0.935, Balken, EICHE * 1.5, q, &[(0.33, 0.), (0.31, 0.05), (0.3, fuss)], if w.nah { 14 } else { 6 });
    let n = if w.nah { 14 } else { 6 };
    let scheibe: Vec<V> = (0..n).map(|i| q + kreis(TAU * i as f32 / n as f32) * 0.3 + Y * fuss).collect();
    w.hirnholz(0.935, HOLZ * 0.8, &scheibe, q + Y * fuss);
    if w.nah {
        for y in [0.09, 0.3] {
            w.kranz(0.938, Eisen, METALL * 1.6, q, &[(0.312, y), (0.322, y + 0.004), (0.32, y + 0.04), (0.308, y + 0.044)], 14);
        }
    }
    let c = METALL * 1.9;
    let ring = |y: f32, x: f32, z: f32| [V(-x, y, z), V(x, y, z), V(x, y, -z), V(-x, y, -z)].map(|p| q + p);
    let koerper = [
        (fuss, 0.2, 0.14),
        (fuss + 0.05, 0.2, 0.14),
        (fuss + 0.075, 0.15, 0.105),
        (0.52, 0.1, 0.07),
        (0.57, 0.105, 0.07),
        (0.62, 0.16, 0.085),
        (0.655, 0.24, 0.1),
        (bahn - 0.012, 0.25, 0.102),
        (bahn, 0.245, 0.097),
    ];
    w.zug(0.941, Eisen, c, &koerper.map(|(y, x, z)| ring(y, x, z)), true);
    // The face is bright where the hammer falls, and has a square hole for the shapes one sets into it.
    let d = ring(bahn + 0.001, 0.245, 0.097);
    w.flaeche(0.948, Eisen, BLANK, &d);
    if w.nah {
        w.flaeche(0.95, Erde, V(0.012, 0.01, 0.01), &ring(bahn + 0.002, 0.014, 0.014).map(|p| p - X * 0.19));
    }
    // The heel tapers from below, the horn runs out round and a little upwards.
    let ferse = |x: f32, tief: f32, z: f32| [V(x, bahn - tief, z), V(x, bahn - tief, -z), V(x, bahn - 0.004, -z), V(x, bahn - 0.004, z)].map(|p| q + p);
    w.zug(0.948, Eisen, c, &[ferse(-0.235, 0.1, 0.095), ferse(-0.36, 0.055, 0.085), ferse(-0.4, 0.045, 0.08)], false);
    let n = if w.nah { 10 } else { 5 };
    let horn = [(0.24, 0.05, 0.088, 0.054), (0.33, 0.047, 0.08, 0.05), (0.43, 0.036, 0.06, 0.036), (0.52, 0.022, 0.034, 0.02), (0.565, 0.004, 0.005, 0.003)];
    let punkt = |(x, _, z, y): (f32, f32, f32, f32), mitte: f32, i: usize| {
        let (s, k) = (TAU * i as f32 / n as f32).sin_cos();
        (q + V(x, mitte + y * k, z * s), V(0.25, k, s).eins())
    };
    for r in horn.windows(2) {
        for i in 0..n {
            let hoehe = |h: (f32, f32, f32, f32)| bahn - 0.01 - h.1;
            let [(a, na), (b, nb), (e, ne), (f, nf)] = [(r[0], i), (r[0], i + 1), (r[1], i + 1), (r[1], i)].map(|(h, i)| punkt(h, hoehe(h), i));
            w.gebogen(1., Eisen, c * 1.15, &[a, b, e, f], &[na, nb, ne, nf], 0.);
        }
    }
}
/// A lump with broken sides: charcoal, cinders. Its picture lies on it flat, unlike that of living rock (`bruchstueck`).
fn kohle(w: &mut Werk, f: f32, p: V, r: f32, c: V) {
    let n = 5;
    let (dreh, h) = (w.los.zw(0., TAU), r * w.los.zw(0.5, 1.1));
    let neigt = V(w.los.zw(-0.4, 0.4), 0., w.los.zw(-0.4, 0.4));
    let mut ring = |y: f32, weit: f32| -> [V; 5] {
        std::array::from_fn(|i| {
            let d = kreis(dreh + TAU * i as f32 / n as f32) * (r * weit * w.los.zw(0.7, 1.15));
            p + d + Y * (y + d.punkt(neigt))
        })
    };
    let (unten, oben) = (ring(-0.2 * r, 1.), ring(h, 0.75));
    for i in 0..n {
        let j = (i + 1) % n;
        // Two breaks a side: the four corners do not lie in one plane.
        let c = c * (0.8 + 0.12 * i as f32);
        w.flaeche(f, Erde, c, &[unten[i], unten[j], oben[j]]);
        w.flaeche(f, Erde, c, &[unten[i], oben[j], oben[i]]);
    }
    w.flaeche(f, Erde, c * 1.25, &oben);
}
/// Water in a box of `x` by `z` metres, `m` the middle of its surface.
pub(crate) fn wasserkasten(w: &mut Werk, f: f32, m: V, x: f32, z: f32) {
    let ton = |a: f32, b: f32| {
        // Dark at the rim, in the middle some of the sky.
        let t = (1. - a * a) * (1. - b * b);
        V(0.03, 0.036, 0.034) * (1. - t) + V(0.11, 0.15, 0.16) * t
    };
    let stufen = if w.nah { 4 } else { 2 };
    let u = |i: usize| i as f32 / stufen as f32 * 2. - 1.;
    for i in 0..stufen {
        for k in 0..stufen {
            let ecken = [(i, k + 1), (i + 1, k + 1), (i + 1, k), (i, k)].map(|(i, k)| (u(i), u(k)));
            w.wasser(|w| {
                w.flaeche(f, Eisen, V(0.03, 0.036, 0.034), &ecken.map(|(a, b)| m + V(a * x * 0.5, 0., b * z * 0.5)));
                w.toene(Erde, &ecken.map(|(a, b)| ton(a, b)));
            });
        }
    }
}
fn schmiede(w: &mut Werk, bau: &mut Bau) {
    unterstand(w, 4.92, 5.896, 3.274, Schindel, GRAUHOLZ);
    esse(w, bau, V(-0.45, 0., -1.38));
    let q = V(0.2, 0., 1.2);
    amboss(w, q);
    // The bellows lie on a frame, their upper half and the pole over them are moved by the smith's hand.
    let b = V(1.52, 0.96, -1.25);
    for x in [-0.42, 0.42] {
        for r in [-1., 1.] {
            w.pfahl(0.427, V(b.0 + x, 0., b.2 + r * 0.3), 0.9, 0.1);
        }
        w.block(0.43, Balken, HOLZ, b + V(x, -0.1, 0.), V(0.1, 0.09, 0.78));
    }
    let umriss = [(0., 0.07), (0.12, 0.15), (0.35, 0.27), (0.62, 0.36), (0.88, 0.38), (1.06, 0.29), (1.15, 0.12)];
    let rand: Vec<V> = umriss.iter().map(|&(x, z)| V(x, 0., z)).chain(umriss.iter().rev().map(|&(x, z)| V(x, 0., -z))).map(|p| b + V(p.0 - 0.57, -0.04, p.2)).collect();
    w.platte(0.698, Brett, HOLZ, rand.iter().rev().copied().collect::<Vec<_>>());
    w.platte(0.698, Brett, HOLZ, rand.iter().map(|&p| p + Y * 0.035).collect::<Vec<_>>());
    w.balken(0.96, Eisen, METALL, b + V(-0.55, 0.02, 0.), V(0.34, 1.0, -1.06), 0.07, 0.07);
    bau.platz("balg", b + V(-0.57, 0., 0.), 0.);
    // Its pole on a post of its own.
    let m = V(1.28, 0., -0.64);
    w.pfahl(0.44, m, 1.9, 0.13);
    if w.nah {
        for r in [-1., 1.] {
            w.block(0.442, Balken, EICHE, m + V(0.045 * r, 1.95, 0.057 * r), V(0.05, 0.26, 0.05));
        }
    }
    bau.platz("stange", m + Y * 1.99, 0.);
    // The trough where the iron hisses.
    let t = V(1.17, 0., 0.2);
    for r in [-1., 1.] {
        w.block(0.93, Brett, HOLZ * 0.8, t + V(0.235 * r, 0.3, 0.), V(0.05, 0.56, 0.9));
        w.block(0.931, Brett, HOLZ * 0.8, t + V(0., 0.3, 0.43 * r), V(0.44, 0.56, 0.05));
        w.block(0.94, Eisen, METALL, t + V(0., 0.3, 0.3 * r), V(0.54, 0.6, 0.045));
        w.block(0.93, Balken, EICHE, t + V(0., 0.03, 0.3 * r), V(0.6, 0.08, 0.1));
    }
    wasserkasten(w, 0.99, t + Y * 0.46, 0.42, 0.82);
    bau.platz("trog", t + Y * 0.47, 0.);
    // The hammer waits across the face, its handle over the heel.
    bau.platz("amboss", q + V(0.14, 0.796, 0.02), 0.);
    bau.platz("eisen", V(1.55, 0.013, 1.78), 0.);
    bau.platz("werkzeug", V(-1.34, 0., 1.942), 0.);
}
