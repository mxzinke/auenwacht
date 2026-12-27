//! Thatch: one thick coat in clear courses, combed downwards, with a rolled eave and a scalloped cap pinned over the ridge.
use super::*;
use dach::{Feld, zeitpunkt};
use std::f32::consts::PI;
pub const REET: V = V(0.84, 0.48, 0.18);
/// The coat lies on a thick bed of its own.
const BETT: f32 = 0.15;
/// How wide a strand is that the thatcher combs down at one go.
const STRAEHNE: f32 = 0.27;
/// Height of a course.
pub const LAGE: f32 = 0.62;

/// A skin over a grid of corners, `ecken` along each strand, with soft light and a tone for each corner.
fn fell(w: &mut Werk, f: f32, straenge: &[Vec<(V, V)>]) {
    let (m, n) = (straenge.len(), straenge[0].len());
    let p = |j: usize, k: usize| straenge[j][k].0;
    let flach: Vec<Vec<V>> = (1..m).map(|j| (1..n).map(|k| (p(j - 1, k) - p(j - 1, k - 1)).kreuz(p(j, k) - p(j - 1, k - 1)).eins()).collect()).collect();
    let weich = |j: usize, k: usize| {
        let um = |j: usize, k: usize| flach.get(j).and_then(|r| r.get(k)).copied();
        let v = [(j.wrapping_sub(1), k.wrapping_sub(1)), (j.wrapping_sub(1), k), (j, k.wrapping_sub(1)), (j, k)];
        v.into_iter().filter_map(|(j, k)| um(j, k)).fold(X * 0., |a, b| a + b).eins()
    };
    for j in 1..m {
        for k in 1..n {
            let e = [(j - 1, k - 1), (j - 1, k), (j, k), (j, k - 1)];
            w.gebogen(
                f,
                Stroh,
                X,
                &e.map(|(j, k)| p(j, k)),
                &e.map(|(a, b)| {
                    // Round a tight bend it stays with its own face.
                    let (rund, eigen) = (weich(a, b), flach[j - 1][k - 1]);
                    if rund.punkt(eigen) < 0.75 { (rund + eigen).eins() } else { rund }
                }),
                0.,
            );
            // The straws lie side by side all along the roof, no two strands start the picture anew.
            let bild = e.map(|(a, k)| [p(a, k).1 * 1.2 + (j * 7 % 5) as f32 * 0.31, a as f32 * STRAEHNE]);
            w.bild(Stroh, &bild);
            w.toene(Stroh, &e.map(|(j, k)| straenge[j][k].1));
        }
    }
}

pub fn seite(w: &mut Werk, feld: &Feld, c: V) {
    let p = |l: f32, q: f32, hub: f32| (feld.ort)(l, q, hub + BETT);
    let n = feld.reihen(LAGE);
    let e = feld.laenge / n as f32;
    if w.nah {
        let m = (feld.halb * 2. / STRAEHNE).round().max(4.) as i32;
        for i in 0..n {
            let l = i as f32 * e;
            let hell = w.los.zw(0.94, 1.05);
            let straenge: Vec<Vec<_>> = (0..=m)
                .map(|j| {
                    let q = 2. * j as f32 / m as f32 - 1.;
                    let welle = (j as f32 * 0.55 + i as f32 * 2.1).sin();
                    // Cut with the knife, never in one line.
                    let ende = l + e + 0.085 + 0.03 * welle + w.los.zw(-0.05, 0.05);
                    let dick = w.los.zw(0.085, 0.125) + 0.012 * welle;
                    let z = w.los.zw(0., 1.);
                    let ton = c * (hell * if z < 0.12 { 0.8 } else { w.los.zw(0.9, 1.12) });
                    let ton = V(ton.0, ton.1 * (0.97 + 0.07 * z), ton.2);
                    let mut s = vec![(l, -0.012, 0.6), (l + e * 0.5, dick * 0.45, 0.98)];
                    if i + 1 < n {
                        s.extend([(ende - 0.07, dick, 1.1), (ende, dick * 0.62, 0.74), (ende - 0.02, -0.03, 0.4)]);
                    } else {
                        // The eave is rolled under.
                        s.extend([(ende - 0.09, dick, 1.08), (ende + 0.02, 0.05, 0.95), (ende + 0.05, -0.05, 0.74), (ende - 0.02, -0.16, 0.5), (ende - 0.16, -0.2, 0.34)]);
                    }
                    s.into_iter().map(|(l, hub, hell)| (p(l, q, hub), ton * hell)).collect()
                })
                .collect();
            fell(w, zeitpunkt(i, n), &straenge);
        }
    } else {
        // As high as the rounded backs of the near courses.
        let q = |l: f32, q: f32, hub: f32| p(l, q, hub + 0.02);
        Feld { laenge: feld.laenge, halb: feld.halb, ort: &q }.legen(w, Stroh, c, true);
        let l = feld.laenge;
        let profil = [(0.115, 0.04, 0.85), (0.14, -0.06, 0.66), (0.06, -0.17, 0.45)];
        for u in profil.windows(2) {
            let ((a, b, hell), (d, e, _)) = (u[0], u[1]);
            w.flaeche(zeitpunkt(0, 1), Stroh, c * hell, &[p(l + a, -1., b), p(l + d, -1., e), p(l + d, 1., e), p(l + a, 1., b)]);
        }
    }
    // The cut face of the uppermost course is visible during construction.
    for q in [-1., -0.5, 0., 0.5, 1.].windows(2) {
        w.flaeche(zeitpunkt(0, n), Stroh, c * 0.6, &[p(0., q[0], 0.), p(0., q[1], 0.), p(0., q[1], -BETT), p(0., q[0], -BETT)]);
    }
}

/// The verge: one long roll of straw along the edge, never in pieces, or it looks like planks. `ring` gives half a round
/// at that way down and share of the thickness; it returns them all.
pub fn borte(w: &mut Werk, laenge: f32, c: V, verkehrt: bool, ring: &dyn Fn(f32, f32) -> Vec<V>) -> Vec<Vec<V>> {
    let n = (laenge / LAGE).round().max(2.) as i32;
    let ringe: Vec<_> = (0..=n).map(|i| ring(laenge * i as f32 / n as f32 + if i == n { 0.04 } else { 0. }, w.los.zw(0.92, 1.08) * if i == n { 0.86 } else { 1. })).collect();
    let mut straenge: Vec<Vec<_>> = (0..ringe[0].len())
        .map(|j| {
            let ton = w.los.zw(0.88, 1.1);
            ringe.iter().enumerate().map(|(i, r)| (r[j], c * (ton * if i as i32 == n { 0.72 } else { w.los.zw(0.92, 1.08) }))).collect()
        })
        .collect();
    if verkehrt {
        straenge.reverse();
    }
    fell(w, 0.914, &straenge);
    ringe
}

/// The cap: straw bent over the ridge, its lower edge cut in scallops, held by two rods and by pegs crossed over it.
pub fn first(w: &mut Werk, oben: &dyn Fn(f32) -> V, tiefe: f32, k: f32, c: V) {
    let hoch = (BETT + 0.08) * (1. + k * k).sqrt();
    let schraeg = (1. + k * k).sqrt();
    // Down each side from the ridge: how far along the slope, how high above it, how light.
    let profil = |weit: f32| [(0., 0.15, 1.), (0.16, 0.115, 1.06), (0.36, 0.1, 1.), (weit - 0.05, 0.085, 0.98), (weit, 0.035, 0.72), (weit - 0.03, -0.05, 0.4)];
    let bogen = (tiefe * 2. / 0.62).round().max(2.);
    let n = if w.nah { bogen as i32 * 4 } else { 4 };
    let mut toene: Vec<f32> = (0..=n).map(|_| w.los.zw(0.8, 0.97)).collect();
    toene.iter_mut().for_each(|t| *t = if w.nah { *t } else { 0.88 });
    for r in [-1., 1.] {
        let mut straenge: Vec<Vec<_>> = (0..=n)
            .map(|j| {
                let t = 2. * j as f32 / n as f32 - 1.;
                let zunge = if w.nah { (j as f32 * PI / 4.).sin().abs() } else { 0.6 };
                let m = oben(t) + Y * (hoch - 0.1 * schraeg);
                let glied = |(l, hub, hell): (f32, f32, f32)| {
                    let (x, y) = (l / schraeg, -k * l / schraeg);
                    // Over the ridge itself it is round.
                    let n = if l == 0. { Y } else { V(r * k, 1., 0.) * (1. / schraeg) };
                    (m + V(r * x, y + if l == 0. { 0.06 * k } else { 0. }, 0.) + n * (hub + 0.08), c * (hell * toene[j as usize]))
                };
                let p = profil((0.6 + 0.16 * zunge) * schraeg);
                if w.nah { p.map(glied).to_vec() } else { [p[0], p[2], p[4], p[5]].map(glied).to_vec() }
            })
            .collect();
        if r > 0. {
            straenge.reverse();
        }
        fell(w, 0.918, &straenge);
        // The cut ends over the gables.
        for (rand, z) in [(&straenge[0], r), (&straenge[n as usize], -r)] {
            let m = oben(z) + Y * (hoch - 0.5);
            for q in rand.windows(2) {
                let mut d = [m, q[0].0, q[1].0];
                if r * z > 0. {
                    d.reverse();
                }
                w.flaeche(0.918, Stroh, c * 0.5, &d);
            }
        }
        // Hazel rods hold it down.
        for l in if w.nah { &[0.3, 0.62][..] } else { &[] } {
            let l = l * schraeg;
            let p = |t: f32| oben(t) + Y * (hoch - 0.1 * schraeg) + V(r * l / schraeg, -k * l / schraeg, 0.) + V(r * k, 1., 0.) * ((0.185) / schraeg);
            for j in 0..4 {
                let t = |j: i32| (j as f32 / 2. - 1.) * 0.985;
                w.balken(0.92, Balken, HOLZ * 0.8, p(t(j)), p(t(j + 1)), 0.035, 0.035);
            }
        }
    }
    let zahl = if w.nah { (tiefe * 1.7).round() as i32 } else { 0 };
    for j in 0..zahl {
        let t = 2. * (j as f32 + 0.5) / zahl as f32 - 1.;
        for r in [-1., 1.] {
            let m = oben(t) + Y * hoch;
            let d = V(r, -k, 0.).eins();
            w.brett(0.921, EICHE, m + V(-r * 0.2, 0.36, 0.05 * r), m + V(0., 0.16, 0.05 * r) + d * 0.72, 0.062);
        }
    }
    for z in [-1., 1.] {
        let m = oben(z) + Y * (hoch + 0.1);
        w.balken(0.922, Balken, HOLZ, m - V(0., 0.6, z * 0.27), m + V(0., 0.5, z * -0.12), 0.12, 0.12);
    }
}
