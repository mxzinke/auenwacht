//! The walls as they are drawn: what the carpenters' models leave of the ground for a body, and at the height of a shoulder.
//! No part of the game: for the search for faults (pruefer.rs) and for the tests.
use regeln::{Art, Bau, Ort};
use std::collections::HashMap;

/// So many cells a metre.
const FEIN: f32 = 10.;
/// Between these heights there is a body, and something on a shoulder.
pub const LEIB: usize = 0;
#[allow(dead_code)]
pub const SCHULTER: usize = 1;
const HOCH: [(f32, f32); 2] = [(0.45, 1.45), (1.32, 1.72)];

pub struct Grundriss {
    n: [usize; 2],
    /// How many cells away the nearest thing is, 0 in it and wherever one gets only through a wall.
    frei: [Vec<f32>; 2],
}
impl Grundriss {
    pub fn neu(art: Art, saat: u64) -> Option<Self> {
        let z = zimmerei::Art::ALLE.into_iter().find(|z| format!("{z:?}") == format!("{art:?}"))?;
        let bau = if art == Art::Burg { zimmerei::burg_stufe(saat as u8, 0) } else { zimmerei::baue(z, saat % 8 * 7919 + art as u64) };
        // Two metres of ground all round.
        let n = bau.mass.map(|m| ((m + 4.) * FEIN) as usize);
        let mut voll = [0, 1].map(|_| vec![false; n[0] * n[1]]);
        for netz in &bau.nah {
            for d in netz.index.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| netz.ort[d[k] as usize]);
                let (tief, hoch) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
                for (k, (von, bis)) in HOCH.into_iter().enumerate() {
                    if hoch < von || tief > bis {
                        continue;
                    }
                    let lang = |p: [f32; 3], q: [f32; 3]| (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>().sqrt();
                    let m = (lang(a, b).max(lang(a, c)).max(lang(b, c)) * FEIN * 1.5).ceil() as usize;
                    for i in 0..=m {
                        for j in 0..=m - i {
                            let (u, v) = (i as f32 / m as f32, j as f32 / m as f32);
                            let p = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u + (c[i] - a[i]) * v);
                            if (von..=bis).contains(&p[1]) {
                                let f = [0, 1].map(|i| (((p[2 * i] + bau.mass[i] / 2. + 2.) * FEIN).max(0.) as usize).min(n[i] - 1));
                                voll[k][f[1] * n[0] + f[0]] = true;
                            }
                        }
                    }
                }
            }
        }
        let frei = voll.map(|voll| {
            // From outside in, wherever there is no wall. A room behind closed doors counts as wall.
            let mut da = vec![false; voll.len()];
            let mut stapel = vec![0];
            while let Some(f) = stapel.pop() {
                if voll[f] || std::mem::replace(&mut da[f], true) {
                    continue;
                }
                let (x, y) = (f % n[0], f / n[0]);
                stapel.extend([(x > 0).then(|| f - 1), (x + 1 < n[0]).then(|| f + 1), (y > 0).then(|| f - n[0]), (y + 1 < n[1]).then(|| f + n[0])].into_iter().flatten());
            }
            // Distances in two sweeps are good enough for a hand's breadth.
            let mut weit: Vec<f32> = da.iter().map(|&d| if d { 99. } else { 0. }).collect();
            let mut naeher = |f: usize, x: i32, y: i32| {
                for (i, j, l) in [(-1, 0, 1f32), (0, -1, 1.), (-1, -1, 1.414), (1, -1, 1.414), (1, 0, 1.), (0, 1, 1.), (1, 1, 1.414), (-1, 1, 1.414)] {
                    let (x, y) = (x + i, y + j);
                    if x >= 0 && y >= 0 && x < n[0] as i32 && y < n[1] as i32 {
                        weit[f] = weit[f].min(weit[y as usize * n[0] + x as usize] + l);
                    }
                }
            };
            (0..voll.len()).for_each(|f| naeher(f, (f % n[0]) as i32, (f / n[0]) as i32));
            (0..voll.len()).rev().for_each(|f| naeher(f, (f % n[0]) as i32, (f / n[0]) as i32));
            weit
        });
        Some(Self { n, frei })
    }
    /// Metres to the nearest thing from this place in the frame of the house.
    pub fn luft(&self, hoehe: usize, p: Ort) -> f32 {
        let f = [0, 1].map(|i| ((p[i] + self.n[i] as f32 / FEIN / 2.) * FEIN).floor());
        if (0..2).any(|i| f[i] < 0. || f[i] >= self.n[i] as f32) { 9. } else { self.frei[hoehe][f[1] as usize * self.n[0] + f[0] as usize] / FEIN }
    }
}
#[allow(dead_code)]
#[derive(Default)]
pub struct Waende(HashMap<(Art, u64), Option<Grundriss>>);
#[allow(dead_code)]
impl Waende {
    pub fn plan(&mut self, art: Art, saat: u64) -> Option<&Grundriss> {
        self.0.entry((art, saat)).or_insert_with(|| Grundriss::neu(art, saat)).as_ref()
    }
    /// Metres from here to what this house is made of. Nothing where it has no walls or is still being built.
    pub fn luft(&mut self, b: &Bau, hoehe: usize, p: Ort) -> f32 {
        if !b.fertig() || b.art.reihe() || !b.drin(p, 0.8) {
            return 9.;
        }
        let (s, c) = b.dreh.sin_cos();
        let d = [p[0] - b.ort[0], p[1] - b.ort[1]];
        let saat = if b.art == Art::Burg { b.stufe as u64 } else { b.saat % 8 };
        self.plan(b.art, saat).map_or(9., |g| g.luft(hoehe, [d[0] * c - d[1] * s, d[0] * s + d[1] * c]))
    }
}
