//! The ring the steward proposes.
use super::{Grund, mitte, zur_strecke};
use crate::bauen::{Art, Art::*, Bau};
use crate::{Ort, Welt, abstand};
use std::f32::consts::{PI, TAU};

const STRAHLEN: usize = 72;
impl Welt {
    /// The houses that belong inside: whatever stands close together around the castle.
    fn kern(&self, nah: f32) -> Vec<&Bau> {
        let draussen = |a: Art| {
            matches!(a, Acker | Weide | Steinbruch | Stollen | Berghuette | Forsthuette | Holzfaeller | Saege | Foerster | Vorposten | Weg | Fischer | Uferhaus | Salzerei)
                || a.wehr()
                || a.burgteil()
        };
        let alle: Vec<&Bau> = self.bauten.iter().filter(|b| !draussen(b.art) && !b.abriss && self.land.gebiete[self.land.gebiet(b.ort)].eigen).collect();
        let mut drin = vec![0usize];
        let mut k = 0;
        while k < drin.len() {
            let b = alle[drin[k]];
            let weit = nah + if b.art == Burg { 12. } else { 0. };
            for (i, x) in alle.iter().enumerate() {
                if !drin.contains(&i) && abstand(x.ort, b.ort) < weit {
                    drin.push(i);
                }
            }
            k += 1;
        }
        drin.into_iter().map(|i| alle[i]).collect()
    }
    /// A sensible ring round the village: the corners, still to be moved.
    pub fn ring_vorschlag(&self) -> Option<Vec<Ort>> {
        if !self.erlaubt(Mauer) {
            return None;
        }
        // Under the rock there is often room for a single quarry: a ring that took it would leave the village without a stone, and so without a mill.
        let mut w = self.clone();
        w.grund = Default::default();
        w.offen = crate::wunsch::REIHE.len() - 1;
        w.bauten.iter_mut().filter(|b| b.art == Berghuette).for_each(|b| b.fortschritt = 1.);
        if !w.bauten.iter().any(|b| b.art == Steinbruch)
            && let Some(&(ort, dreh)) = w.anbauplaetze(Steinbruch).first()
        {
            w.bauten.push(Bau { id: u32::MAX, ort, dreh, fortschritt: 1., ..w.leer(Steinbruch) });
        }
        w.ring_vorschlagen()
    }
    fn ring_vorschlagen(&self) -> Option<Vec<Ort>> {
        let dorn = self.dornen();
        let grund = self.baugrund();
        // A close ring round the middle or a wide one round everything: whatever is worth its length.
        let mut wahl: Vec<(f32, Vec<Ort>, bool, Vec<u32>)> = vec![];
        let mut geschlossen = false;
        // Gates where people walk shift the pieces between them: only with them in place one sees whether it closes.
        let wege = self.wege_hinaus();
        // In a tight spot more houses stay outside, but only if nothing else closes.
        for (rund, wohin) in [(11.5, &[][..]), (20., &wege[..])] {
            if geschlossen {
                break;
            }
            let mut zahl = 0;
            for (nah, kapelle) in [15.5, 18., 21., 25.].into_iter().flat_map(|n| [(n, true), (n, false)]) {
                let mut kern = self.kern(nah);
                if kern.len() < zahl || kapelle && kern.len() == zahl || !kapelle && self.kapelle.is_none() {
                    continue;
                }
                zahl = kern.len();
                // Whoever lives right on the border or among the fields stays outside, if that saves the ring.
                let (mut dorn, mut versucht) = (dorn.clone(), 0);
                for _ in 0..9 {
                    let Some((w, p, neins)) = self.ring_um(&kern, &dorn, grund, kapelle, wohin) else { break };
                    // A ring with a hole is no ring, nor is one round the end of the road: only if there is no other.
                    let zu = neins.is_empty() && {
                        let z = self.zug_mit(&p, true, &wege, false);
                        z.zu && z.stuecke.iter().all(|s| s.nein.is_none())
                    };
                    geschlossen |= zu;
                    wahl.push((w - kern.len() as f32 * 13. + if zu { 0. } else { 1500. }, p, kapelle, kern.iter().map(|b| b.id).collect()));
                    let vorher = kern.len();
                    kern.retain(|b| b.art == Burg || neins.iter().all(|n| abstand(*n, b.ort) > rund));
                    if neins.is_empty() {
                        break;
                    }
                    if kern.len() == vorher {
                        // Nobody to leave outside: the line itself keeps away from where it was refused, a few times.
                        versucht += 1;
                        if versucht > 4 {
                            break;
                        }
                        for n in &neins {
                            for (i, j) in (-5..=5).flat_map(|i| (-5..=5).map(move |j| (i, j))).filter(|(i, j)| i * i + j * j < 26) {
                                if let Some(f) = self.land.feld([n[0] + i as f32, n[1] + j as f32]) {
                                    dorn[f] += 900.;
                                }
                            }
                        }
                    }
                }
            }
        }
        // The chapel belongs to the village, but no ring stays open, leaves a house outside or goes a long way round for its sake.
        let beste = |v: &mut dyn Iterator<Item = &(f32, Vec<Ort>, bool, Vec<u32>)>| v.min_by(|a, b| a.0.total_cmp(&b.0)).cloned();
        let ohne = beste(&mut wahl.iter().filter(|x| !x.2 || self.kapelle.is_none()))?;
        let mit = beste(&mut wahl.iter().filter(|x| x.2 && x.0 < ohne.0 + 60. && ohne.3.iter().all(|b| x.3.contains(b))));
        Some(mit.unwrap_or(ohne).1)
    }
    /// What a wall on each field would cost us.
    fn dornen(&self) -> Vec<f32> {
        let mut dorn = vec![0f32; self.land.felder()];
        for f in 0..self.land.felder() {
            let p = self.land.ort(f);
            if self.baugrund()[f] == Grund::Fremd {
                dorn[f] = 4000.;
            } else if self.land.nass(p) || self.land.fels[f] {
                dorn[f] = 1.5;
            } else {
                dorn[f] = self.land.steil(p) * 6.;
            }
        }
        let nah: Vec<&Bau> = self.bauten.iter().filter(|b| !b.art.wehr() && b.art != Weg).collect();
        for b in &nah {
            let r = b.mass()[0].hypot(b.mass()[1]) / 2. + 9.;
            let n = r.ceil() as i32;
            for i in -n..=n {
                for j in -n..=n {
                    let p = [b.ort[0] + i as f32, b.ort[1] + j as f32];
                    let Some(f) = self.land.feld(p) else { continue };
                    let dach = b.art.traufe().map_or(0., |t| t.into_iter().fold(0., f32::max));
                    if b.drin(p, 2.2 + 0.5 * dach) || b.im_garten(p, 1.6) || b.im_fluegel(p, 1.5) {
                        dorn[f] = dorn[f].max(if matches!(b.art, Acker | Weide) { 1200. } else { 2400. });
                    }
                }
            }
        }
        for t in self.land.baeume.iter().filter(|t| t.gefaellt.is_none()) {
            if let Some(f) = self.land.feld(t.ort) {
                dorn[f] += 1.6;
            }
        }
        dorn
    }
    fn ring_um(&self, kern: &[&Bau], dorn: &[f32], grund: &[Grund], kapelle: bool, wege: &[Vec<Ort>]) -> Option<(f32, Vec<Ort>, Vec<Ort>)> {
        let mut ecken: Vec<Ort> = vec![];
        for b in kern {
            let [x, z] = b.mass().map(|m| m / 2. + if b.art == Burg { 3.5 } else { 5. });
            for i in -1..=1 {
                for j in -1..=1 {
                    ecken.push(b.welt([x * i as f32, z * j as f32]));
                }
            }
            ecken.push(b.welt([0., z + 3.]));
        }
        if let Some((o, _)) = self.kapelle.filter(|_| kapelle) {
            ecken.extend([[5., 0.], [-5., 0.], [0., 5.], [0., -5.]].map(|d| [o[0] + d[0], o[1] + d[1]]));
        }
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for e in &ecken {
            for k in 0..2 {
                lo[k] = lo[k].min(e[k]);
                hi[k] = hi[k].max(e[k]);
            }
        }
        let m = mitte(lo, hi);
        const STUFEN: usize = 56;
        let winkel = |k: usize| k as f32 * TAU / STRAHLEN as f32;
        let mut innen = [14f32; STRAHLEN];
        for e in &ecken {
            let (d, w) = (abstand(*e, m), (e[0] - m[0]).atan2(e[1] - m[1]));
            for (k, r) in innen.iter_mut().enumerate() {
                let q = (w - winkel(k) + PI).rem_euclid(TAU) - PI;
                // A corner pushes its neighbours out as well, or the wall would cut it off.
                if q.abs() < 0.5 {
                    *r = r.max(d * q.cos() - 0.6 * (d * q.sin().abs() - 4.).max(0.));
                }
            }
        }
        // Whoever comes into the valley comes from outside: the wall stays on this side of the road's end.
        let e = self.eingang_roh();
        let e = [e[0] - m[0], e[1] - m[1]];
        let halt: Vec<f32> = (0..STRAHLEN)
            .map(|k| {
                let (s, c) = winkel(k).sin_cos();
                let (laengs, quer) = (e[0] * s + e[1] * c, e[0] * c - e[1] * s);
                if laengs > 0. && quer.abs() < 12. { laengs - 8. } else { f32::MAX }
            })
            .collect();
        innen.iter_mut().zip(&halt).for_each(|(r, h)| *r = r.min(*h));
        let r_bei = |k: usize, j: usize| (innen[k] - 14. + j as f32 * 1.1).max(8.);
        let mut kosten = vec![[0f32; STUFEN]; STRAHLEN];
        for (k, zeile) in kosten.iter_mut().enumerate() {
            for (j, x) in zeile.iter_mut().enumerate() {
                let r = r_bei(k, j);
                let (s, c) = winkel(k).sin_cos();
                let mut sum = 0f32;
                for d in [-0.7, 0., 0.7] {
                    for t in [-1.8f32, 0., 1.8] {
                        let p = [m[0] + s * (r + d) + c * t, m[1] + c * (r + d) - s * t];
                        sum += self.land.feld(p).map_or(4000., |f| dorn[f]) / 9.;
                    }
                }
                *x = sum + if r > halt[k] { 4000. } else { 0. } + if r < innen[k] { (innen[k] - r) * 1.6 } else { (r - innen[k]) * 0.6 };
            }
        }
        // The best closed line: dynamic programming, once for every radius it could start at.
        let sprung = |k: usize, i: usize, j: usize| {
            let (a, b) = (r_bei(k, i), r_bei((k + 1) % STRAHLEN, j));
            let d = (a - b) / (a * TAU / STRAHLEN as f32);
            d * d * 9.
        };
        let mut bester: Option<(f32, Vec<usize>)> = None;
        for start in (0..STUFEN).step_by(3) {
            let mut wert = [f32::MAX; STUFEN];
            wert[start] = kosten[0][start];
            let mut her = vec![[0u8; STUFEN]; STRAHLEN];
            for k in 0..STRAHLEN {
                let mut neu = [f32::MAX; STUFEN];
                for j in 0..STUFEN {
                    for i in j.saturating_sub(9)..(j + 10).min(STUFEN) {
                        if wert[i] < f32::MAX {
                            let w = wert[i] + sprung(k, i, j);
                            if w < neu[j] {
                                (neu[j], her[k][j]) = (w, i as u8);
                            }
                        }
                    }
                    if neu[j] < f32::MAX && k + 1 < STRAHLEN {
                        neu[j] += kosten[k + 1][j];
                    }
                }
                wert = neu;
            }
            if wert[start] < bester.as_ref().map_or(f32::MAX, |b| b.0) {
                let mut j = start;
                let mut v = vec![0; STRAHLEN];
                for k in (0..STRAHLEN).rev() {
                    j = her[k][j] as usize;
                    v[k] = j;
                }
                bester = Some((wert[start], v));
            }
        }
        let v = bester?.1;
        let form: Vec<Ort> = (0..STRAHLEN)
            .map(|k| {
                // Take the jitter of the grid out of it.
                let r = (0..5).map(|d| r_bei((k + STRAHLEN + d - 2) % STRAHLEN, v[(k + STRAHLEN + d - 2) % STRAHLEN]) * [1., 2., 3., 2., 1.][d]).sum::<f32>() / 9.;
                let (s, c) = winkel(k).sin_cos();
                [m[0] + r * s, m[1] + r * c]
            })
            .collect();
        let urteil = |p: &[Ort]| {
            let z = self.zug_roh(grund, p, true, wege, false);
            let n = z.stuecke.iter().filter(|s| s.nein.is_some()).count();
            n as f32 * 60. + z.laenge * 0.45
        };
        let neins = |p: &[Ort]| -> Vec<Ort> { self.zug_roh(grund, p, true, wege, false).stuecke.iter().filter(|s| s.nein.is_some()).map(|s| s.ort).collect() };
        // As few corners as follow the line well enough.
        let mut gut: Option<(f32, Vec<Ort>)> = None;
        for eng in [3.2, 2.2, 1.4] {
            let mut p = vereinfacht(&form, eng);
            // Long straight stretches get a corner to take hold of.
            let mut k = 0;
            while k < p.len() {
                let (a, b) = (p[k], p[(k + 1) % p.len()]);
                if abstand(a, b) > 34. {
                    p.insert(k + 1, mitte(a, b));
                } else {
                    k += 1;
                }
            }
            let w = urteil(&p) + p.len() as f32 * 1.5;
            if gut.as_ref().is_none_or(|g| w < g.0) {
                gut = Some((w, p));
            }
        }
        let (mut wert, mut p) = gut?;
        // Where a piece is still refused, the corners beside it give way.
        for _ in 0..3 {
            let rot = neins(&p);
            if rot.is_empty() {
                break;
            }
            for i in 0..p.len() {
                if rot.iter().all(|r| abstand(*r, p[i]) > 22.) {
                    continue;
                }
                let d = abstand(p[i], m).max(1.);
                let (alt, r) = (p[i], [(p[i][0] - m[0]) / d, (p[i][1] - m[1]) / d]);
                let mut best = (wert, alt);
                for (a, b) in [(3., 0.), (-2., 0.), (6., 0.), (0., 3.), (0., -3.), (3., 3.), (3., -3.)] {
                    p[i] = [alt[0] + r[0] * a + r[1] * b, alt[1] + r[1] * a - r[0] * b];
                    let w = urteil(&p);
                    if w < best.0 {
                        best = (w, p[i]);
                    }
                }
                (wert, p[i]) = best;
            }
        }
        // What still stands in the way gets a corner of its own, outside or inside.
        for r in neins(&p) {
            let k = (0..p.len()).min_by(|&a, &b| zur_strecke(r, p[a], p[(a + 1) % p.len()]).0.total_cmp(&zur_strecke(r, p[b], p[(b + 1) % p.len()]).0)).unwrap();
            let d = abstand(r, m).max(1.);
            let hin = [(r[0] - m[0]) / d, (r[1] - m[1]) / d];
            let mut best = None;
            for a in [5., -5., 8., -8., 11., -11., 15., -15.] {
                let ecke = |b: f32| [r[0] + hin[0] * a + hin[1] * b, r[1] + hin[1] * a - hin[0] * b];
                // One corner is enough for a hut, a long house needs two.
                for neu in [vec![ecke(0.)], vec![ecke(7.), ecke(-7.)], vec![ecke(-7.), ecke(7.)]] {
                    let mut q = p.clone();
                    q.splice(k + 1..k + 1, neu);
                    let w = urteil(&q);
                    if w < best.as_ref().map_or(wert, |b: &(f32, Vec<Ort>)| b.0) {
                        best = Some((w, q));
                    }
                }
            }
            if let Some(b) = best {
                (wert, p) = b;
            }
        }
        let v = neins(&p);
        Some((wert, p, v))
    }
}
/// The closed line with every corner left out that lies within this of the rest.
fn vereinfacht(p: &[Ort], eng: f32) -> Vec<Ort> {
    let n = p.len();
    let fern = (0..n).max_by(|&a, &b| abstand(p[0], p[a]).total_cmp(&abstand(p[0], p[b]))).unwrap_or(0);
    let mut bleibt = vec![false; n];
    (bleibt[0], bleibt[fern]) = (true, true);
    let mut offen = vec![(0, fern), (fern, n)];
    while let Some((a, b)) = offen.pop() {
        let weit = (a + 1..b).map(|k| (zur_strecke(p[k], p[a], p[b % n]).0, k)).max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((d, k)) = weit
            && d > eng
        {
            bleibt[k] = true;
            offen.extend([(a, k), (k, b)]);
        }
    }
    let v: Vec<Ort> = (0..n).filter(|&k| bleibt[k]).map(|k| p[k]).collect();
    // Corners too close to each other melt into one.
    let mut aus: Vec<Ort> = vec![];
    for q in v {
        match aus.last_mut() {
            Some(l) if abstand(*l, q) < 7. => *l = mitte(*l, q),
            _ => aus.push(q),
        }
    }
    aus
}
