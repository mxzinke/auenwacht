//! The shape of a whole land in corners four metres apart: where the rain runs to, and where that makes a brook.
use crate::land::{BURG, rauschen, stufe};
use crate::orte::ZELLE;
use crate::{Ort, Raster, abstand};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Corners a side.
pub(crate) const E: usize = 1024 / ZELLE + 1;
/// Below this the ground is shore or water.
const UFER: f32 = 1.1;

/// Where the rain of every corner runs to.
pub(crate) struct Abfluss {
    /// The next one, or the same where it ends.
    pub wohin: Vec<u32>,
    /// How much comes through, in corners full of rain.
    pub menge: Vec<f32>,
}
pub(crate) fn nachbarn(i: usize) -> impl Iterator<Item = usize> {
    let (x, z) = ((i % E) as i32, (i / E) as i32);
    [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
        .into_iter()
        .map(move |(a, b)| (x + a, z + b))
        .filter(|(a, b)| (0..E as i32).contains(a) && (0..E as i32).contains(b))
        .map(|(a, b)| b as usize * E + a as usize)
}
pub(crate) fn ort(raster: Raster, i: usize) -> Ort {
    let e = raster.ecke();
    [(i % E * ZELLE) as f32 + e[0], (i / E * ZELLE) as f32 + e[1]]
}
impl Abfluss {
    /// Flooded from everything that is an `ende` upwards, so that no brook gets stuck in a hollow.
    pub fn neu(hoehe: &[f32], ende: impl Fn(usize) -> bool, regen: impl Fn(usize) -> f32) -> Self {
        let mm = |h: f32| (h * 1000.) as i32;
        let (mut wohin, mut ordnung) = (vec![u32::MAX; E * E], Vec::with_capacity(E * E));
        let mut rand = BinaryHeap::with_capacity(E * 8);
        for i in (0..E * E).filter(|&i| ende(i)) {
            wohin[i] = i as u32;
            rand.push(Reverse((mm(hoehe[i]), i as u32)));
        }
        while let Some(Reverse((h, i))) = rand.pop() {
            ordnung.push(i);
            for j in nachbarn(i as usize) {
                if wohin[j] == u32::MAX {
                    wohin[j] = i;
                    rand.push(Reverse((h.max(mm(hoehe[j])), j as u32)));
                }
            }
        }
        ordnung.reverse();
        let mut menge: Vec<f32> = (0..E * E).map(regen).collect();
        for &i in &ordnung {
            let j = wohin[i as usize];
            if i != j {
                menge[j as usize] += menge[i as usize];
            }
        }
        Self { wohin, menge }
    }
}
/// The brooks of a whole land, from the spring into the water or into an earlier one, a point for every metre.
pub(crate) fn baeche(raster: Raster, boden: &[f32], klippen: &[Ort], viele: usize) -> Vec<Vec<Ort>> {
    let ecke = |i: usize| ort(raster, i);
    let hoehe: Vec<f32> = (0..E * E)
        .map(|i| {
            let p = ecke(i);
            // Not over the hill where the castle and its village stand, and round the outcrops.
            boden[i]
                + 1.3 * rauschen(p[0] / 23., p[1] / 23., 7701)
                + 6. * (1. - stufe(20., 58., abstand(p, [BURG[0], BURG[1] + 22.])))
                + 6. * klippen.iter().map(|k| 1. - stufe(9., 21., abstand(*k, p))).fold(0., f32::max)
        })
        .collect();
    let am_rand = |i: usize| [i % E, i / E].iter().any(|k| !(2..E - 2).contains(k));
    let nass = |i: usize| boden[i] < UFER;
    let a = Abfluss::neu(&hoehe, |i| am_rand(i) || nass(i), |i| 0.25 + stufe(4., 18., boden[i]));
    let wohin = |i: usize| a.wohin[i] as usize;
    // Which corners lie beside a brook already, and which it runs through.
    let (mut nah, mut lauf_hier) = (vec![false; E * E], vec![false; E * E]);
    let mut alle = vec![];
    while alle.len() < viele {
        // The strongest that comes down to the water, or into an earlier one.
        let muendet = |i: usize| !nah[i] && !nass(i) && !am_rand(i) && (nass(wohin(i)) || lauf_hier[wohin(i)]);
        let Some(ende) = (0..E * E).filter(|&i| muendet(i) && a.menge[i] > 90.).max_by(|&x, &y| a.menge[x].total_cmp(&a.menge[y]).then(x.cmp(&y))) else { break };
        let mut weg = vec![ende];
        let mut i = ende;
        while let Some(h) = nachbarn(i).filter(|&h| wohin(h) == i && h != i && a.menge[h] > 14.).max_by(|&x, &y| a.menge[x].total_cmp(&a.menge[y]).then(x.cmp(&y))) {
            weg.push(h);
            i = h;
        }
        weg.reverse();
        let mut i = ende;
        // A stretch along with the earlier one, so that they come together at a sharp angle, or a little way out.
        for _ in 0..7 {
            i = if nass(i) { nachbarn(i).min_by(|&x, &y| boden[x].total_cmp(&boden[y])).filter(|&h| boden[h] < boden[i] && boden[i] > -0.6).unwrap_or(i) } else { wohin(i) };
            if weg.last() == Some(&i) {
                break;
            }
            weg.push(i);
        }
        for &i in &weg {
            lauf_hier[i] = true;
            let (x, z) = ((i % E) as i32, (i / E) as i32);
            for (b, c) in (-6..=6).flat_map(|b| (-6..=6).map(move |c| (b, c))) {
                if b * b + c * c <= 40 && (0..E as i32).contains(&(x + b)) && (0..E as i32).contains(&(z + c)) {
                    nah[((z + c) * E as i32 + x + b) as usize] = true;
                }
            }
        }
        if weg.len() > 11 {
            alle.push(geschlaengelt(&weg.iter().map(|&i| ecke(i)).collect::<Vec<_>>()));
        }
    }
    alle
}
/// Bends instead of corners, and a point for every metre.
fn geschlaengelt(weg: &[Ort]) -> Vec<Ort> {
    let n = weg.len();
    let weich: Vec<Ort> = (0..n)
        .map(|k| {
            let r = 3.min(k).min(n - 1 - k);
            let q = weg[k - r..=k + r].iter().fold([0., 0.], |a, p| [a[0] + p[0], a[1] + p[1]]);
            q.map(|x| x / (2 * r + 1) as f32)
        })
        .collect();
    // The same place is moved the same way, so two brooks that meet do so in the same bed.
    let schieben = |p: Ort| [0, 1].map(|k| p[k] + 7. * (rauschen(p[0] / 13., p[1] / 13., 7710 + k as u32) - 0.5));
    let mut aus = vec![];
    for k in 0..n - 1 {
        let [a, b, c, d] = [k.saturating_sub(1), k, k + 1, (k + 2).min(n - 1)].map(|k| weich[k]);
        let teile = (abstand(b, c).ceil() as usize).max(1);
        for t in (0..teile).map(|t| t as f32 / teile as f32) {
            let kurve = |k: usize| 0.5 * (2. * b[k] + (c[k] - a[k]) * t + (2. * a[k] - 5. * b[k] + 4. * c[k] - d[k]) * t * t + (3. * b[k] - a[k] - 3. * c[k] + d[k]) * t * t * t);
            aus.push(schieben([kurve(0), kurve(1)]));
        }
    }
    aus.push(schieben(weich[n - 1]));
    aus
}
