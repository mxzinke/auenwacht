//! Finding the way: over grass, better over paths, never through walls or water.
use crate::land::{Land, N};
use crate::{Ort, abstand};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// What a step onto each field costs in tenths, 0 where nobody can walk.
#[derive(Clone, Default)]
pub struct Karte {
    pub kosten: Vec<u8>,
    /// Slope and water never change, so they are looked up once: 255 is closed.
    grund: Vec<u8>,
}
#[derive(Default)]
struct Tafel {
    gut: Vec<u32>,
    her: Vec<u32>,
    lauf: Vec<u32>,
    haufen: BinaryHeap<Reverse<(u32, usize)>>,
    nr: u32,
}
thread_local!(static TAFEL: std::cell::RefCell<Tafel> = std::cell::RefCell::default());
impl Karte {
    pub fn neu(land: &Land, wand: &[bool], alt: Karte) -> Self {
        let mut grund = alt.grund;
        if grund.is_empty() {
            grund = (0..N * N)
                .map(|f| {
                    let p = Land::ort(f);
                    let steil = land.steil(p);
                    if land.nass(p) || steil > 0.95 { 255 } else { (steil * 260.) as u8 }
                })
                .collect();
        }
        let mut kosten = vec![0u8; N * N];
        for f in 0..N * N {
            if wand[f] || land.fels[f] || grund[f] == 255 {
                continue;
            }
            kosten[f] = (14. + grund[f] as f32 * 0.1 - 4. * land.pfad[f] - if land.belag[f] { 3. } else { 0. }).max(6.) as u8;
        }
        for b in &land.baeume {
            if let (Some(f), true) = (Land::feld(b.ort), b.gefaellt.is_none() && b.wuchs > 0.3) {
                if kosten[f] > 0 {
                    kosten[f] = kosten[f].saturating_add(45);
                }
            }
        }
        // Pockets nobody can leave or reach do not count as ground.
        let mut teil = vec![0u32; N * N];
        let (mut nr, mut groesste, mut stapel) = (0, (0, 0), vec![]);
        for f in 0..N * N {
            if kosten[f] == 0 || teil[f] != 0 {
                continue;
            }
            nr += 1;
            let mut n = 0;
            teil[f] = nr;
            stapel.push(f);
            while let Some(f) = stapel.pop() {
                n += 1;
                let (i, j) = (f % N, f / N);
                for h in [(i > 0).then(|| f - 1), (i + 1 < N).then(|| f + 1), (j > 0).then(|| f - N), (j + 1 < N).then(|| f + N)].into_iter().flatten() {
                    if kosten[h] > 0 && teil[h] == 0 {
                        teil[h] = nr;
                        stapel.push(h);
                    }
                }
            }
            if n > groesste.0 {
                groesste = (n, nr);
            }
        }
        for f in 0..N * N {
            if teil[f] != groesste.1 {
                kosten[f] = 0;
            }
        }
        Self { kosten, grund }
    }
    pub fn frei(&self, p: Ort) -> bool {
        Land::feld(p).is_some_and(|f| self.kosten[f] > 0)
    }
    /// The nearest field one can stand on.
    pub fn nah(&self, p: Ort) -> Option<usize> {
        let q = [p[0].clamp(-126., 126.), p[1].clamp(-126., 126.)];
        for r in 0..14i32 {
            let mut gut: Option<(f32, usize)> = None;
            for j in -r..=r {
                for i in -r..=r {
                    if i.abs().max(j.abs()) != r {
                        continue;
                    }
                    if let Some(f) = Land::feld([q[0] + i as f32, q[1] + j as f32]).filter(|&f| self.kosten[f] > 0) {
                        let d = abstand(Land::ort(f), q);
                        if gut.is_none_or(|g| d < g.0) {
                            gut = Some((d, f));
                        }
                    }
                }
            }
            if let Some(g) = gut {
                return Some(g.1);
            }
        }
        None
    }
    /// The dearness of the straight line, or none if something is in the way.
    fn linie(&self, a: Ort, b: Ort) -> Option<f32> {
        let l = abstand(a, b);
        let n = (l / 0.4).ceil().max(1.) as usize;
        let mut summe = 0.;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let k = self.kosten[Land::feld([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])?];
            if k == 0 {
                return None;
            }
            summe += k as f32;
        }
        Some(summe / (n + 1) as f32 * l)
    }
    pub fn suche(&self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let (start, ziel) = (self.nah(von)?, self.nah(nach)?);
        let ende = if self.frei(nach) { nach } else { Land::ort(ziel) };
        let schaetze = |f: usize| {
            let (dx, dy) = ((f % N).abs_diff(ziel % N) as u32, (f / N).abs_diff(ziel / N) as u32);
            (dx.max(dy) * 10 + dx.min(dy) * 4) * 7 / 10
        };
        // The slate is wiped by counting up, not by writing 65,000 fields.
        TAFEL.with_borrow_mut(|t| self.finde(t, von, start, ziel, ende, schaetze))
    }
    fn finde(&self, t: &mut Tafel, von: Ort, start: usize, ziel: usize, ende: Ort, schaetze: impl Fn(usize) -> u32) -> Option<Vec<Ort>> {
        if t.lauf.is_empty() {
            (t.gut, t.her, t.lauf) = (vec![0; N * N], vec![0; N * N], vec![0; N * N]);
        }
        t.nr = t.nr.wrapping_add(1);
        if t.nr == 0 {
            t.lauf.fill(0);
            t.nr = 1;
        }
        let Tafel { gut, her, lauf, haufen, nr } = t;
        let nr = *nr;
        haufen.clear();
        lauf[start] = nr;
        gut[start] = 0;
        haufen.push(Reverse((schaetze(start), start)));
        while let Some(Reverse((wert, f))) = haufen.pop() {
            if f == ziel {
                break;
            }
            let g = gut[f];
            if wert > g + schaetze(f) {
                continue;
            }
            let (i, j) = ((f % N) as i32, (f / N) as i32);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (a, b) = (i + di, j + dj);
                if a < 0 || b < 0 || a >= N as i32 || b >= N as i32 {
                    continue;
                }
                let h = b as usize * N + a as usize;
                let k = self.kosten[h] as u32;
                // No squeezing between two corners.
                if k == 0 || (di != 0 && dj != 0 && (self.kosten[j as usize * N + a as usize] == 0 || self.kosten[b as usize * N + i as usize] == 0)) {
                    continue;
                }
                let neu = g + if di != 0 && dj != 0 { k * 14 / 10 } else { k };
                if lauf[h] != nr || neu < gut[h] {
                    lauf[h] = nr;
                    (gut[h], her[h]) = (neu, f as u32);
                    haufen.push(Reverse((neu + schaetze(h), h)));
                }
            }
        }
        if lauf[ziel] != nr {
            return None;
        }
        let mut felder = vec![ziel];
        while *felder.last().unwrap() != start {
            felder.push(her[*felder.last().unwrap()] as usize);
        }
        felder.reverse();
        // Straight lines wherever they are not dearer than the way over the fields.
        let mut punkte = vec![von];
        let mut k = 0;
        while k + 1 < felder.len() {
            let a = if k == 0 { von } else { Land::ort(felder[k]) };
            let mut m = (k + 24).min(felder.len() - 1);
            while m > k + 1 {
                let feld = (gut[felder[m]] - gut[felder[k]]) as f32;
                if self.linie(a, Land::ort(felder[m])).is_some_and(|l| l <= feld * 1.03 + 2.) {
                    break;
                }
                m -= 1;
            }
            k = m;
            punkte.push(Land::ort(felder[k]));
        }
        if punkte.len() > 1 {
            punkte.pop();
        }
        punkte.push(ende);
        Some(punkte)
    }
}
