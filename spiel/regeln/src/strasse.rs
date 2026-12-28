//! Roads: the trails that feet have found, laid out in gravel or stone, and the bridges on them.
mod brueckenbau;
use crate::Raster;
use crate::bauen::Nein;
use crate::bestand::Geteilt;
use crate::hof::{BEET, PLATZ};
use crate::land::Land;
use crate::{Art::*, Bau, Ort, Vorrat, Ware, Ware::*, Welt, abstand};
pub use brueckenbau::Brueckenfehler;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Hash, Serialize, Deserialize)]
pub enum Decke {
    #[default]
    Kies,
    Pflaster,
}
impl Decke {
    /// Metres from edge to edge: on paving two carts pass each other.
    pub fn breite(self) -> f32 {
        [2.5, 3.3][self as usize]
    }
    /// What the ground remembers: 0 is grass or sand.
    pub fn stufe(self) -> u8 {
        self as u8 + 1
    }
    /// Seconds of work of one hand for a metre.
    pub fn muehe(self) -> f32 {
        [2.4, 7.][self as usize]
    }
}
/// A finished road: its middle line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strasse {
    pub punkte: Vec<Ort>,
    pub decke: Decke,
}
/// Where a way crosses a brook: stepping stones, boards, or an arch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bruecke {
    pub von: Ort,
    pub nach: Ort,
    /// None is a ford.
    pub decke: Option<Decke>,
    /// Heights of both ends.
    pub hoch: [f32; 2],
    /// How much the bank rises there for each metre across: the deck begins flush with it and is level by the time it is over the water.
    #[serde(default)]
    pub quer: [f32; 2],
}
/// Stepping stones show so much above the water, and reach so far to either side of the line one walks.
const TROCKEN: f32 = 0.07;
const TRITT: f32 = 0.42;
impl Bruecke {
    pub fn lang(&self) -> f32 {
        abstand(self.von, self.nach)
    }
    /// What runs along both sides of a deck, as place, turn and size, a little thicker than it is. A ford has nothing.
    pub fn gelaender(&self) -> impl Iterator<Item = (Ort, f32, Ort)> + use<> {
        let b = *self;
        let dreh = (b.nach[0] - b.von[0]).atan2(b.nach[1] - b.von[1]);
        b.decke.into_iter().flat_map(move |d| {
            [-1., 1.].map(|r| {
                let q = r * d.breite() / 2.;
                ([(b.von[0] + b.nach[0]) / 2. + q * dreh.cos(), (b.von[1] + b.nach[1]) / 2. - q * dreh.sin()], dreh + std::f32::consts::FRAC_PI_2, [b.lang() + 0.3, 0.4])
            })
        })
    }
    /// Metres along and across.
    fn lage(&self, p: Ort) -> (f32, f32) {
        let l = self.lang().max(0.1);
        let v = [(self.nach[0] - self.von[0]) / l, (self.nach[1] - self.von[1]) / l];
        let d = [p[0] - self.von[0], p[1] - self.von[1]];
        (d[0] * v[0] + d[1] * v[1], d[0] * v[1] - d[1] * v[0])
    }
    /// How high one walks on it, `t` from 0 to 1 along it, `q` metres beside the middle.
    pub fn bahn(&self, t: f32, q: f32) -> f32 {
        let grund = self.hoch[0] + (self.hoch[1] - self.hoch[0]) * t;
        let rand = (t.min(1. - t) * self.lang()).max(0.);
        let eben = |t: f32| (1. - t * self.lang() / (self.lang() * 0.42).min(2.2)).clamp(0., 1.);
        grund
            + q * (self.quer[0] * eben(t) + self.quer[1] * eben(1. - t))
            + match self.decke {
                None => 0.,
                Some(Decke::Kies) => 0.42 * (rand / 1.3).min(1.),
                Some(Decke::Pflaster) => 0.95 * (1. - (2. * t - 1.).powi(2)),
            }
    }
    pub fn hoehe(&self, p: Ort) -> Option<f32> {
        let (s, q) = self.lage(p);
        let breit = self.decke?.breite() / 2. + 0.2;
        ((0. ..=self.lang()).contains(&s) && q.abs() <= breit).then(|| self.bahn(s / self.lang(), q))
    }
}
/// What a stretch would cost and bring.
#[derive(Clone, Debug, Default)]
pub struct Vorschlag {
    /// The whole stretch, and what of it is still to be laid.
    pub zuege: Vec<Vec<Ort>>,
    pub neu: Vec<Vec<Ort>>,
    pub decke: Decke,
    pub laenge: f32,
    pub kosten: Vorrat,
    /// Seconds of work.
    pub muehe: f32,
    pub nein: Option<Nein>,
}
pub fn laenge(z: &[Ort]) -> f32 {
    z.windows(2).map(|p| abstand(p[0], p[1])).sum()
}
/// The spot `s` metres along the line, and the direction there.
pub fn punkt(z: &[Ort], mut s: f32) -> (Ort, f32) {
    let dreh = |a: Ort, b: Ort| (b[0] - a[0]).atan2(b[1] - a[1]);
    for p in z.windows(2) {
        let l = abstand(p[0], p[1]);
        if s <= l && l > 0. {
            let t = (s / l).max(0.);
            return ([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t], dreh(p[0], p[1]));
        }
        s -= l;
    }
    match z {
        [.., a, b] => (*b, dreh(*a, *b)),
        [a] => (*a, 0.),
        _ => ([0.; 2], 0.),
    }
}
/// The line from `a` to `b` metres.
pub fn teil(z: &[Ort], a: f32, b: f32) -> Vec<Ort> {
    let mut aus = vec![punkt(z, a).0];
    let mut s = 0.;
    for p in z.windows(2) {
        s += abstand(p[0], p[1]);
        if s > a + 0.05 && s < b - 0.05 {
            aus.push(p[1]);
        }
    }
    aus.push(punkt(z, b).0);
    aus
}
/// Distance to the line, and how far along it the nearest spot is.
pub fn naechster(z: &[Ort], p: Ort) -> (f32, f32) {
    let mut gut = (f32::MAX, 0.);
    let mut s = 0.;
    for q in z.windows(2) {
        let d = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
        let t = (((p[0] - q[0][0]) * d[0] + (p[1] - q[0][1]) * d[1]) / l2).clamp(0., 1.);
        let w = abstand(p, [q[0][0] + d[0] * t, q[0][1] + d[1] * t]);
        if w < gut.0 {
            gut = (w, s + t * l2.sqrt());
        }
        s += l2.sqrt();
    }
    gut
}
/// Points at even distances, ends included.
pub fn gleichmaessig(z: &[Ort], schritt: f32) -> Vec<Ort> {
    let l = laenge(z);
    let n = (l / schritt).round().max(1.) as usize;
    entlang(z, (0..=n).map(|i| l * i as f32 / n as f32))
}
/// The spots so many metres along the line, each further on than the one before.
fn entlang(z: &[Ort], orte: impl Iterator<Item = f32>) -> Vec<Ort> {
    // Longer ones only run through a whole land: go along with them instead of starting anew for every spot.
    if z.len() < 300 {
        return orte.map(|s| punkt(z, s).0).collect();
    }
    let (mut k, mut ab, mut l) = (0, 0., abstand(z[0], z[1]));
    let weiter = |s: f32| {
        while k + 2 < z.len() && s - ab > l {
            (k, ab) = (k + 1, ab + l);
            l = abstand(z[k], z[k + 1]);
        }
        let t = ((s - ab) / l.max(1e-3)).clamp(0., 1.);
        [0, 1].map(|a| z[k][a] + (z[k + 1][a] - z[k][a]) * t)
    };
    orte.map(weiter).collect()
}
/// Takes the corners out of a line. The ends stay, and it never cuts through what `frei` forbids.
fn rund(z: &[Ort], weich: usize, frei: impl Fn(Ort) -> bool) -> Vec<Ort> {
    let mut p = gleichmaessig(z, 1.);
    let n = p.len();
    for _ in 0..weich {
        let alt = p.clone();
        for i in 1..n.saturating_sub(1) {
            let q = [0, 1].map(|k| alt[i][k] * 0.5 + (alt[i - 1][k] + alt[i + 1][k]) * 0.25);
            if frei(q) {
                p[i] = q;
            }
        }
    }
    // What still sits in a wall steps aside.
    let raus = |p: &mut Vec<Ort>| {
        for i in 1..p.len().saturating_sub(1) {
            if !frei(p[i]) {
                let seit = |k: i32| [(k % 8) as f32 * 0.785, (k / 8 + 1) as f32 * 0.25];
                if let Some(q) = (0..32).map(seit).map(|[w, r]| [p[i][0] + r * w.sin(), p[i][1] + r * w.cos()]).find(|q| frei(*q)) {
                    p[i] = q;
                }
            }
        }
    };
    raus(&mut p);
    // Even steps again, unless one of them would catch a corner.
    let mut q = gleichmaessig(&p, 1.);
    raus(&mut q);
    if q.iter().filter(|x| !frei(**x)).count() > p.iter().filter(|x| !frei(**x)).count() { p } else { q }
}
/// The runs of a line outside of what is there already, each reaching up to it.
fn ohne(z: &[Ort], da: impl Fn(Ort) -> bool) -> Vec<Vec<Ort>> {
    let mut aus: Vec<Vec<Ort>> = vec![];
    let mut lauf: Vec<Ort> = vec![];
    for (i, &p) in z.iter().enumerate() {
        if da(p) {
            if !lauf.is_empty() {
                lauf.push(p);
                aus.push(std::mem::take(&mut lauf));
            }
        } else {
            if lauf.is_empty() && i > 0 {
                lauf.push(z[i - 1]);
            }
            lauf.push(p);
        }
    }
    aus.push(lauf);
    aus.retain(|l| l.len() > 1 && laenge(l) > 1.2);
    aus
}
/// How trodden the ground is around a field.
fn weich(a: &[f32], n: usize, f: usize) -> f32 {
    if ![f % n, f / n].iter().all(|k| (2..n - 2).contains(k)) {
        return 0.;
    }
    let quer = |f: usize| -> f32 { (0..5).map(|j| WEICH[j] * a[f + j - 2]).sum() };
    (0..5).map(|j| WEICH[j] * quer(f + j * n - 2 * n)).sum()
}
const WEICH: [f32; 5] = [0.06, 0.24, 0.4, 0.24, 0.06];
/// Tells the softened value of every field with something near it, in order. Most of a land nobody has ever trodden.
fn weich_um(a: &[f32], n: usize, mut sag: impl FnMut(usize, f32)) {
    const TEIL: usize = 32;
    let b = n / TEIL;
    let voll: Vec<bool> = a.chunks(TEIL).map(|t| t.iter().fold(false, |x, v| x | (*v != 0.))).collect();
    // With the pieces to the left and to the right.
    let breit: Vec<bool> = (0..voll.len()).map(|i| voll[i] || i % b > 0 && voll[i - 1] || i % b + 1 < b && voll[i + 1]).collect();
    let spanne = |i: usize| (i % b * TEIL)..(i % b + 1) * TEIL;
    let innen = |x: usize| (2..n - 2).contains(&x);
    let mut quer = vec![0f32; n * n];
    for i in (0..voll.len()).filter(|&i| breit[i] && innen(i / b)) {
        for f in spanne(i).filter(|&x| innen(x)).map(|x| i / b * n + x) {
            quer[f] = (0..5).map(|j| WEICH[j] * a[f + j - 2]).sum();
        }
    }
    for i in 0..voll.len() {
        let y = i / b;
        if !(y.saturating_sub(2)..=(y + 2).min(n - 1)).any(|y| breit[y * b + i % b]) {
            continue;
        }
        for x in spanne(i) {
            let f = y * n + x;
            sag(f, if innen(x) && innen(y) { (0..5).map(|j| WEICH[j] * quer[f + j * n - 2 * n]).sum() } else { 0. });
        }
    }
}
/// The eight fields around one, turning clockwise from the one above.
fn ring(n: usize) -> [isize; 8] {
    let n = n as isize;
    [-n, 1 - n, 1, n + 1, n, n - 1, -1, -1 - n]
}
/// Wears a band down to its middle line, one field wide.
fn ausduennen(da: Vec<usize>, raster: Raster) -> (Vec<usize>, Vec<bool>) {
    let ring = ring(raster.n());
    let mut da: Vec<usize> = da.into_iter().filter(|&f| raster.xz(f).iter().all(|k| (1..raster.n() - 1).contains(k))).collect();
    let mut m = vec![false; raster.felder()];
    da.iter().for_each(|&f| m[f] = true);
    loop {
        let vorher = da.len();
        for runde in 0..2 {
            let weg: Vec<usize> = da
                .iter()
                .copied()
                .filter(|&f| {
                    let p = ring.map(|r| m[f.wrapping_add_signed(r)]);
                    let n = p.iter().filter(|x| **x).count();
                    let wechsel = (0..8).filter(|&i| !p[i] && p[(i + 1) % 8]).count();
                    let (a, b) = if runde == 0 { (p[0] && p[2] && p[4], p[2] && p[4] && p[6]) } else { (p[0] && p[2] && p[6], p[0] && p[4] && p[6]) };
                    (2..=6).contains(&n) && wechsel == 1 && !a && !b
                })
                .collect();
            weg.iter().for_each(|&f| m[f] = false);
            da.retain(|&f| m[f]);
        }
        if da.len() == vorher {
            return (da, m);
        }
    }
}
/// The trails as lines from crossing to crossing.
#[derive(Clone, Default)]
pub struct Wegenetz {
    pub knoten: Vec<Ort>,
    /// Both ends, and the line between them.
    pub kanten: Vec<(usize, usize, Vec<Ort>)>,
}
pub struct Wegegrund {
    raster: Raster,
    pfad: Geteilt<f32>,
    belag: Geteilt<u8>,
    kosten: Geteilt<u8>,
    tueren: Vec<Ort>,
}
impl Wegegrund {
    pub fn netz(self) -> Wegenetz {
        let roh: Vec<f32> = self.pfad.iter().zip(&self.belag).map(|(p, b)| if *b > 0 { 1. } else { *p }).collect();
        let mut da = vec![];
        weich_um(&roh, self.raster.n(), |f, v| {
            if v.max(roh[f] - 0.06) > 0.24 && self.kosten[f] > 0 {
                da.push(f);
            }
        });
        Wegenetz::aus(da, &self.tueren, self.raster)
    }
}
impl Wegenetz {
    /// `da`: the trodden fields, in order.
    fn aus(da: Vec<usize>, tueren: &[Ort], raster: Raster) -> Self {
        let (felder, m) = ausduennen(da, raster);
        let ring = ring(raster.n());
        let nachbarn = |f: usize, m: &[bool]| ring.map(|r| f.wrapping_add_signed(r)).into_iter().filter(|&g| m[g]).collect::<Vec<_>>();
        // Crossings and ends; neighbouring ones are one.
        let mut nr: std::collections::HashMap<usize, usize> = Default::default();
        let ist = |f: usize| {
            let p = ring.map(|r| m[f.wrapping_add_signed(r)]);
            let wechsel = (0..8).filter(|&i| !p[i] && p[(i + 1) % 8]).count();
            wechsel != 2
        };
        let mut netz = Wegenetz::default();
        for &f in &felder {
            if nr.contains_key(&f) || !ist(f) {
                continue;
            }
            let k = netz.knoten.len();
            let (mut stapel, mut summe, mut n) = (vec![f], [0f32; 2], 0.);
            nr.insert(f, k);
            while let Some(g) = stapel.pop() {
                let o = raster.ort(g);
                summe = [summe[0] + o[0], summe[1] + o[1]];
                n += 1.;
                for h in nachbarn(g, &m) {
                    if !nr.contains_key(&h) && ist(h) {
                        nr.insert(h, k);
                        stapel.push(h);
                    }
                }
            }
            netz.knoten.push([summe[0] / n, summe[1] / n]);
        }
        let mut frei = m.clone();
        for &f in &felder {
            let Some(&ab) = nr.get(&f) else { continue };
            for g in nachbarn(f, &m) {
                if nr.contains_key(&g) || !frei[g] {
                    continue;
                }
                let mut linie = vec![netz.knoten[ab], raster.ort(g)];
                frei[g] = false;
                let (mut hier, mut ende) = (g, None);
                loop {
                    let n = nachbarn(hier, &m);
                    if let Some(&k) = n.iter().filter_map(|h| nr.get(h)).find(|&&k| linie.len() > 3 || k != ab) {
                        ende = Some(k);
                        break;
                    }
                    let Some(&h) = n.iter().find(|&&h| !nr.contains_key(&h) && frei[h]) else { break };
                    frei[h] = false;
                    linie.push(raster.ort(h));
                    hier = h;
                }
                let k = ende.unwrap_or_else(|| {
                    netz.knoten.push(raster.ort(hier));
                    netz.knoten.len() - 1
                });
                linie.push(netz.knoten[k]);
                netz.kanten.push((ab, k, linie));
            }
        }
        // Short links between crossings are the breadth of the band, short spurs its fringe.
        while let Some(i) = netz.kanten.iter().position(|k| k.0 != k.1 && laenge(&k.2) < 4. && netz.grad(k.0) > 1 && netz.grad(k.1) > 1) {
            let (a, b, _) = netz.kanten.remove(i);
            let mitte = [0, 1].map(|q| (netz.knoten[a][q] + netz.knoten[b][q]) / 2.);
            netz.knoten[a] = mitte;
            for k in &mut netz.kanten {
                if k.0 == b {
                    k.0 = a;
                }
                if k.1 == b {
                    k.1 = a;
                }
                if k.0 == a {
                    k.2[0] = mitte;
                }
                if k.1 == a {
                    *k.2.last_mut().unwrap() = mitte;
                }
            }
        }
        let tuer = |o: Ort| tueren.iter().copied().filter(|t| abstand(*t, o) < 4.5).min_by(|a, b| abstand(*a, o).total_cmp(&abstand(*b, o)));
        netz.kanten.retain(|k| k.0 != k.1 || laenge(&k.2) > 12.);
        loop {
            let kurz = netz.kanten.iter().position(|k| {
                let ende = [k.0, k.1].into_iter().find(|&e| netz.grad(e) == 1);
                laenge(&k.2) < 5.5 && ende.is_some_and(|e| tuer(netz.knoten[e]).is_none()) && (netz.grad(k.0) > 1 || netz.grad(k.1) > 1)
            });
            let Some(i) = kurz else { break };
            netz.kanten.remove(i);
        }
        // What is left with two arms is no crossing.
        for k in 0..netz.knoten.len() {
            let an: Vec<usize> = (0..netz.kanten.len()).filter(|&i| netz.kanten[i].0 == k || netz.kanten[i].1 == k).collect();
            let [i, j] = an[..] else { continue };
            if netz.kanten[i].0 == netz.kanten[i].1 || netz.kanten[j].0 == netz.kanten[j].1 {
                continue;
            }
            let b = netz.kanten.remove(j);
            let a = netz.kanten.remove(i);
            netz.kanten.push(verbinde(a, b, k));
        }
        // A trail that ends at a doorstep goes on to it.
        for i in 0..netz.kanten.len() {
            for ende in [true, false] {
                let e = if ende { netz.kanten[i].1 } else { netz.kanten[i].0 };
                if netz.grad(e) != 1 {
                    continue;
                }
                if let Some(t) = tuer(netz.knoten[e]) {
                    netz.knoten[e] = t;
                    let l = &mut netz.kanten[i].2;
                    if ende { l.push(t) } else { l.insert(0, t) }
                }
            }
        }
        netz
    }
    pub fn grad(&self, k: usize) -> usize {
        self.kanten.iter().map(|e| (e.0 == k) as usize + (e.1 == k) as usize).sum()
    }
}
fn verbinde(mut a: (usize, usize, Vec<Ort>), mut b: (usize, usize, Vec<Ort>), k: usize) -> (usize, usize, Vec<Ort>) {
    if a.1 != k {
        a = (a.1, a.0, a.2.into_iter().rev().collect());
    }
    if b.0 != k {
        b = (b.1, b.0, b.2.into_iter().rev().collect());
    }
    a.2.extend(b.2.into_iter().skip(1));
    (a.0, b.1, a.2)
}
impl Land {
    /// How firm the ground is here: 0 grass and sand, 1 gravel, 2 paving.
    pub fn fest(&self, p: Ort) -> u8 {
        self.feld(p).map_or(0, |f| self.belag[f])
    }
    /// A brook runs here, too wide for a step.
    pub fn im_bach(&self, p: Ort) -> bool {
        // Brooks run from field to field over the corners, so look a little around.
        [[0., 0.], [0.4, 0.], [-0.4, 0.], [0., 0.4], [0., -0.4]]
            .iter()
            .any(|d: &Ort| self.feld([p[0] + d[0], p[1] + d[1]]).is_some_and(|f| self.bach.get(f).is_some_and(|b| *b > 100)))
    }
    /// A step onto a bridge or a stone is dry too. Leave room at the edge for a turn.
    pub(crate) fn trockener_tritt(&self, p: Ort, bruecken: &[Bruecke]) -> bool {
        !(self.im_bach(p) || self.am_bach(p, 0.1))
            || self.alte_bruecke(p).is_some()
            || self.furt(p)
            || bruecken.iter().any(|b| b.hoehe(p).is_some() || b.decke.is_none() && naechster(&[b.von, b.nach], p).0 < TRITT + 0.08)
    }
    /// Lays a finished stretch. Better ground swallows the poorer, and what meets end to end becomes one road.
    pub(crate) fn strasse_legen(&mut self, zug: &[Ort], decke: Decke) {
        let rand = decke.breite() * 0.42;
        let alt = std::mem::take(&mut self.strassen);
        let mut stuecke = vec![zug.to_vec()];
        for s in alt {
            if s.decke >= decke {
                stuecke = stuecke.iter().flat_map(|z| ohne(z, |p| naechster(&s.punkte, p).0 < if s.decke > decke { rand } else { 0.5 })).collect();
                self.strassen.push(s);
            } else {
                let rest = ohne(&s.punkte, |p| naechster(zug, p).0 < rand);
                self.strassen.extend(rest.into_iter().map(|punkte| Strasse { punkte, decke: s.decke }));
            }
        }
        for mut z in stuecke {
            for vorn in [true, false] {
                let ende = if vorn { z[0] } else { z[z.len() - 1] };
                let trifft = |s: &Strasse| s.decke == decke && s.punkte.len() > 1 && [s.punkte[0], s.punkte[s.punkte.len() - 1]].iter().any(|e| abstand(*e, ende) < 0.6);
                let an: Vec<usize> = (0..self.strassen.len()).filter(|&i| trifft(&self.strassen[i])).collect();
                let [i] = an[..] else { continue };
                let mut s = self.strassen.remove(i).punkte;
                // Its near end goes last when we go on from it, first when it goes on from us.
                if (abstand(s[0], ende) < 0.6) == vorn {
                    s.reverse();
                }
                if vorn {
                    s.extend(z.into_iter().skip(1));
                    z = s;
                } else {
                    z.extend(s.into_iter().skip(1));
                }
            }
            self.strassen.push(Strasse { punkte: z, decke });
        }
        self.belag_neu();
    }
    /// Takes the stones out of a stretch again; sand is left.
    pub(crate) fn strasse_heben(&mut self, zug: &[Ort], decke: Decke) {
        let alt = std::mem::take(&mut self.strassen);
        for s in alt {
            if s.decke != decke {
                self.strassen.push(s);
                continue;
            }
            let rest = ohne(&s.punkte, |p| naechster(zug, p).0 < 0.6);
            self.strassen.extend(rest.into_iter().map(|punkte| Strasse { punkte, decke }));
        }
        self.belag_neu();
    }
    /// The fields under the roads.
    pub(crate) fn belag_neu(&mut self) {
        let vorher = self.belag.clone();
        let mut belag = vec![0; self.felder()];
        let mut neu = vec![];
        for s in &self.strassen {
            let r = s.decke.breite() / 2.;
            for p in gleichmaessig(&s.punkte, 0.5) {
                for j in -2..=2 {
                    for i in -2..=2 {
                        let q = [p[0] + i as f32, p[1] + j as f32];
                        if let Some(f) = self.feld(q).filter(|&f| abstand(self.ort(f), p) <= r) {
                            belag[f] = s.decke.stufe().max(belag[f]);
                            if self.pfad[f] != 1. {
                                self.pfad[f] = 1.;
                                neu.push(f);
                            }
                        }
                    }
                }
            }
        }
        self.belag = belag.into();
        neu.into_iter().for_each(|f| self.pfad_neu(f));
        for ab in (0..self.felder()).step_by(crate::bestand::FLAECHE) {
            if vorher[ab..ab + crate::bestand::FLAECHE] != self.belag[ab..ab + crate::bestand::FLAECHE] {
                self.pfad_neu(ab);
            }
        }
        self.stand += 1;
        self.belegt += 1;
    }
    /// Roads of old saves are only fields: find the lines in them.
    pub(crate) fn strassen_nachtragen(&mut self) {
        if !self.strassen.is_empty() || !self.belag.iter().any(|b| *b > 0) {
            return;
        }
        let m = (0..self.belag.len()).filter(|&f| self.belag[f] > 0).collect();
        for (_, _, z) in Wegenetz::aus(m, &[], self.raster).kanten {
            self.strassen.push(Strasse { punkte: rund(&z, 12, |_| true), decke: Decke::Pflaster });
        }
        self.belag_neu();
    }
    /// The top of a stepping stone `s` metres along a ford: just out of the water, or level with the bank.
    pub fn trittstein(&self, b: &Bruecke, s: f32) -> f32 {
        let p = [0, 1].map(|k| b.von[k] + (b.nach[k] - b.von[k]) * (s / b.lang().max(0.1)));
        (self.y(p) + 0.03).max(self.bachspiegel(p).map_or(-9., |w| w + TROCKEN))
    }
    /// The runs of a line through brooks, with a step of bank on either side.
    fn querungen(&self, z: &[Ort], decke: Option<Decke>, aus: &mut Vec<Bruecke>) {
        let l = laenge(z);
        let nass: Vec<bool> = entlang(z, (0..=(l * 4.) as usize).map(|i| i as f32 / 4.)).into_iter().map(|p| self.im_bach(p)).collect();
        let mut i = 0;
        while i < nass.len() {
            if !nass[i] {
                i += 1;
                continue;
            }
            // Small gaps are the same brook.
            let mut e = i;
            let weit = if decke.is_some() { 18 } else { 9 };
            while let Some(k) = (e + 1..(e + weit).min(nass.len())).rev().find(|&k| nass[k]) {
                e = k;
            }
            let rand = if decke.is_some() { 1.7 } else { 0.4 };
            let (mut a, mut b) = (i as f32 / 4. - rand, e as f32 / 4. + rand);
            // Where the road ends at the brook the deck goes on until it is over.
            let ort = |s: f32| {
                let (p, dreh) = punkt(z, s.clamp(0., l));
                let mehr = s - s.clamp(0., l);
                [p[0] + mehr * dreh.sin(), p[1] + mehr * dreh.cos()]
            };
            if decke.is_some() {
                for _ in 0..6 {
                    a -= if self.im_bach(ort(a)) { 0.5 } else { 0. };
                    b += if self.im_bach(ort(b)) { 0.5 } else { 0. };
                }
            } else {
                (a, b) = (a.max(0.), b.min(l));
            }
            let (von, nach) = (ort(a), ort(b));
            let mitte = [(von[0] + nach[0]) / 2., (von[1] + nach[1]) / 2.];
            // Nobody gets his feet wet beside a bridge.
            // And no two decks grow into each other, however the roads run together.
            let schon = |x: &Bruecke| {
                let nah = |p: Ort| naechster(&[x.von, x.nach], p).0;
                nah(mitte) < if x.decke > decke { 5. } else { 2. }
                    || x.decke.zip(decke).is_some_and(|(d, e)| {
                        let breit = (d.breite() + e.breite()) / 2. + 0.3;
                        [von, nach, mitte].into_iter().any(|p| nah(p) < breit) || [x.von, x.nach].into_iter().any(|p| naechster(&[von, nach], p).0 < breit)
                    })
            };
            if b - a > 1.4 && !aus.iter().any(schon) {
                let mut b = Bruecke { von, nach, decke, hoch: [self.y(von), self.y(nach)], quer: [0.; 2] };
                if let Some(d) = decke {
                    let l = b.lang();
                    let r = [(nach[1] - von[1]) / l, (von[0] - nach[0]) / l].map(|r| r * d.breite() * 0.5);
                    b.quer = [von, nach].map(|p| ((self.y([p[0] + r[0], p[1] + r[1]]) - self.y([p[0] - r[0], p[1] - r[1]])) / d.breite()).clamp(-0.4, 0.4));
                }
                aus.push(b);
            }
            i = e + 1;
        }
    }
}
impl Bau {
    /// What it takes. A road costs by the metre, and more where it crosses a brook.
    pub fn posten(&self) -> std::borrow::Cow<'static, [(Ware, u16)]> {
        if self.kirche.is_some() {
            return self.kirchenposten();
        }
        if self.art == Weg {
            kosten(laenge(&self.zug), self.decke, self.bruecke).into()
        } else {
            crate::ring::kosten(self.art, self.stufe).map_or(self.art.plan().preis, |k| k.0).into()
        }
    }
    /// Seconds of work of one builder.
    pub fn muehe(&self) -> f32 {
        if self.kirche.is_some() {
            return self.kirchenmuehe();
        }
        if self.art == Weg { muehe(laenge(&self.zug), self.decke, self.bruecke) } else { crate::ring::kosten(self.art, self.stufe).map_or(self.art.plan().muehe, |k| k.1).max(1.) }
    }
    /// How many can work at it without standing in each other's way.
    pub(crate) fn bauplaetze(&self) -> usize {
        // Six at a house, four at a shed.
        if self.art == Weg {
            2
        } else if self.mass().iter().product::<f32>() < 40. {
            4
        } else {
            6
        }
    }
    /// Where the last stone was laid.
    pub fn front(&self) -> (Ort, f32) {
        punkt(&self.zug, laenge(&self.zug) * self.fortschritt)
    }
}
/// Metres one stone covers.
pub const JE_STEIN: [f32; 2] = [9., 4.];
fn kosten(l: f32, decke: Decke, bruecke: bool) -> Vec<(Ware, u16)> {
    let stein = || ((l / JE_STEIN[decke as usize]).round() as u16).max(1);
    match (decke, bruecke) {
        (Decke::Kies, false) => vec![(Stein, stein())],
        (Decke::Kies, true) => vec![(Stein, stein()), (Stamm, 2), (Bretter, 3)],
        (Decke::Pflaster, false) => vec![(Stein, stein())],
        (Decke::Pflaster, true) => vec![(Stein, stein() + 5)],
    }
}
fn muehe(l: f32, decke: Decke, bruecke: bool) -> f32 {
    (l * decke.muehe()).max(6.) + if bruecke { [50., 120.][decke as usize] } else { 0. }
}
/// How fast one gets along: on foot or with wheels, on worn ground, gravel or stone, in the wet.
pub fn schwung(pfad: f32, fest: u8, karre: bool, nass: f32) -> f32 {
    match (fest, karre) {
        (0, false) => (0.9 + 0.22 * pfad) * (1. - 0.24 * nass * pfad),
        (0, true) => (0.78 + 0.24 * pfad) * (1. - 0.4 * nass * pfad.max(0.4)),
        (1, false) => 1.2,
        (1, true) => 1.3,
        (_, false) => 1.32,
        (_, true) => 1.62,
    }
}
/// Longest stretch one site covers.
/// Upper side of the flagstones of the market over the ground.
const PLATTE: f32 = 0.055;
const STUECK: f32 = 14.;
fn versperrt(b: &Bau, p: Ort, rand: f32) -> bool {
    !b.art.reihe() && b.art != Marktplatz && !b.art.burgteil() && b.drin(p, rand + 0.35) || an_der_mauer(b, p, rand + 0.65) || b.im_garten(p, rand + 0.65)
}
/// Within so many metres of a wall or tower. Only the passage of a gate is open, a little door is none for carts.
fn an_der_mauer(b: &Bau, p: Ort, rand: f32) -> bool {
    if !b.art.wehr() || b.abriss || !b.drin(p, rand) {
        return false;
    }
    let (s, c) = b.dreh.sin_cos();
    b.art != Tor || ((p[0] - b.ort[0]) * c - (p[1] - b.ort[1]) * s).abs() > 1.1
}
/// Whatever can stand in the way of a road, with the circle it surely keeps to: turning every house for every point takes far longer.
type Sperren<'a> = Vec<(Ort, f32, &'a Bau)>;
fn belegt(sperren: &Sperren, p: Ort, rand: f32) -> bool {
    sperren.iter().any(|&(o, r, b)| (o[0] - p[0]).powi(2) + (o[1] - p[1]).powi(2) < r && versperrt(b, p, rand))
}
/// What a search for a way looks up again and again; the prices of the fields stay from one search to the next.
struct Gelaende<'a> {
    sperren: Sperren<'a>,
    zu: Vec<bool>,
    wert: Vec<u32>,
}
impl Welt {
    /// Paving comes with the market, gravel does until then.
    pub fn pflaster_erlaubt(&self) -> bool {
        self.erlaubt(Marktplatz)
    }
    pub fn beste_decke(&self) -> Decke {
        if self.pflaster_erlaubt() { Decke::Pflaster } else { Decke::Kies }
    }
    pub fn wegenetz(&self) -> Wegenetz {
        self.wegegrund().netz()
    }
    /// All the net of ways depends on, quickly copied, so that it can be worked out beside the game.
    pub fn wegegrund(&self) -> Wegegrund {
        let (pfad, belag, kosten) = (self.land.pfad.clone(), self.land.belag.clone(), self.karte.kosten.clone());
        Wegegrund { raster: self.land.raster, pfad, belag, kosten, tueren: self.bauten.iter().filter(|b| b.art != Weg).map(|b| b.tuer()).collect() }
    }
    /// The stretch of trail or road under a point, from crossing to crossing.
    pub fn wegstueck(&self, netz: &Wegenetz, o: Ort) -> Option<Vec<Ort>> {
        let (d, i) = netz.kanten.iter().enumerate().map(|(i, k)| (naechster(&k.2, o).0, i)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        if d > 3.2 {
            return None;
        }
        let (mut a, mut b, mut z) = netz.kanten[i].clone();
        let mut dabei = vec![i];
        // A few steps are no road: go on where it goes on straightest.
        while laenge(&z) < 14. {
            let arm = |k: usize, von: Ort| {
                let vor = netz.kanten.iter().enumerate().filter(|(i, e)| !dabei.contains(i) && (e.0 == k || e.1 == k));
                vor.map(|(i, e)| {
                    let q = if e.0 == k { punkt(&e.2, 3.).0 } else { punkt(&e.2, laenge(&e.2) - 3.).0 };
                    let m = netz.knoten[k];
                    let (u, v) = ([m[0] - von[0], m[1] - von[1]], [q[0] - m[0], q[1] - m[1]]);
                    ((u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1])).max(0.01), i, k)
                })
                .max_by(|x, y| x.0.total_cmp(&y.0))
            };
            let l = laenge(&z);
            let weiter = arm(b, punkt(&z, (l - 3.).max(0.)).0).into_iter().chain(arm(a, punkt(&z, 3.).0)).max_by(|x, y| x.0.total_cmp(&y.0));
            let Some((_, i, k)) = weiter.filter(|w| w.0 > 0.7) else { break };
            dabei.push(i);
            (a, b, z) = verbinde((a, b, z), netz.kanten[i].clone(), k);
        }
        let sperren = self.sperren();
        Some(rund(&z, 10, |p| self.passt_bei(&sperren, p, 0.25).is_ok()))
    }
    /// Can a road run here?
    pub fn strasse_frei(&self, p: Ort) -> Result<(), Nein> {
        self.passt(p, 0.25)
    }
    fn passt(&self, p: Ort, rand: f32) -> Result<(), Nein> {
        self.strassengrund(p)?;
        if abstand(p, PLATZ) < 1.4 || self.bauten.iter().any(|b| versperrt(b, p, rand)) || self.geweiht(p, rand + 0.9) { Err(Nein::Belegt) } else { Ok(()) }
    }
    fn passt_bei(&self, sperren: &Sperren, p: Ort, rand: f32) -> Result<(), Nein> {
        self.strassengrund(p)?;
        if abstand(p, PLATZ) < 1.4 || belegt(sperren, p, rand) || self.geweiht(p, rand + 0.9) { Err(Nein::Belegt) } else { Ok(()) }
    }
    fn sperren(&self) -> Sperren<'_> {
        let zaehlt = |b: &&Bau| b.art.wehr() || !b.art.reihe() && b.art != Marktplatz && !b.art.burgteil();
        // Half the diagonal and the widest margin; the garden lies beside the house.
        let kreis = |b: &Bau| {
            let garten = if b.hat_garten() { abstand(b.garten([0., 0.]), b.ort) + BEET[0].hypot(BEET[1]) } else { 0. };
            (b.mass()[0].hypot(b.mass()[1]) / 2.).max(garten) + 1.3
        };
        self.bauten.iter().filter(zaehlt).map(|b| (b.ort, kreis(b).powi(2), b)).collect()
    }
    fn strassengrund(&self, p: Ort) -> Result<(), Nein> {
        if self.land.feld(p).is_none() {
            return Err(Nein::Fremd);
        }
        if self.land.y(p) < 0.2 && !self.land.furt(p) {
            return Err(Nein::Wasser);
        }
        if self.land.ist_fels(p) {
            return Err(Nein::Fels);
        }
        if !self.land.gebiete[self.land.gebiet(p)].eigen {
            return Err(Nein::Fremd);
        }
        Ok(())
    }
    /// What laying these lines would take. What lies there already costs nothing.
    pub fn vorschlag(&self, zuege: &[Vec<Ort>], decke: Decke) -> Vorschlag {
        let mut v = Vorschlag { zuege: zuege.to_vec(), decke, ..Vorschlag::default() };
        let sperren = self.sperren();
        for z in zuege.iter().filter(|z| z.len() > 1) {
            // Through a wall it goes at the gate and nowhere else: half a road on either side helps nobody.
            if self.durch_mauer(z) {
                v.nein = Some(Nein::Mauer);
                continue;
            }
            let z = gleichmaessig(z, 1.);
            let nein = std::cell::Cell::new(None);
            let im_markt = |p: Ort| self.bauten.iter().any(|b| b.art == Marktplatz && b.fertig() && abstand(b.ort, p) < 7.6);
            let da = |p: Ort| {
                // A little nearer than a proposed road would go, or its own curves would tear holes.
                let n = self.passt_bei(&sperren, p, 0.).err();
                nein.set(nein.get().or(n));
                let baut = self.bauten.iter().any(|b| b.art == Weg && b.decke >= decke && naechster(&b.zug, p).0 < 0.8);
                n.is_some() || self.land.fest(p) >= decke.stufe() || im_markt(p) || baut
            };
            for s in ohne(&z, da) {
                // What cannot be built on is left out, not touched.
                let gut: Vec<Ort> = s.into_iter().filter(|p| self.passt_bei(&sperren, *p, 0.).is_ok()).collect();
                if gut.len() < 2 || laenge(&gut) < 1.2 {
                    continue;
                }
                // A second road right beside the first one is only a wider first one.
                let fertig = self.land.strassen.iter().filter(|s| s.decke >= decke).map(|s| &s.punkte);
                let schon: Vec<&Vec<Ort>> = fertig.chain(self.bauten.iter().filter(|b| b.art == Weg && b.decke >= decke && !b.abriss).map(|b| &b.zug)).collect();
                if laenge(&gut) > 3. && gut.iter().all(|p| schon.iter().any(|s| naechster(s, *p).0 < 2.4)) {
                    continue;
                }
                for t in self.stuecke(&gut) {
                    let l = laenge(&t);
                    let b = self.ueber_bach(&t);
                    v.laenge += l;
                    v.muehe += muehe(l, decke, b);
                    kosten(l, decke, b).into_iter().for_each(|(w, n)| v.kosten[w] += n);
                }
                v.neu.push(gut);
            }
            v.nein = v.nein.or(nein.get());
        }
        if !v.neu.is_empty() {
            v.nein = v.nein.map(|n| if n == Nein::Mauer { n } else { Nein::Luecke });
        }
        v
    }
    /// Does this line run through a wall, with ground on both sides?
    fn durch_mauer(&self, z: &[Ort]) -> bool {
        let z = gleichmaessig(z, 0.4);
        let zu: Vec<bool> = z.iter().map(|p| self.bauten.iter().any(|b| an_der_mauer(b, *p, 0.2))).collect();
        let (vorn, hinten) = (zu.iter().position(|x| !x), zu.iter().rposition(|x| !x));
        vorn.zip(hinten).is_some_and(|(a, b)| zu[a..=b].contains(&true))
    }
    /// Roads end before a wall that was drawn across them where no gate found room.
    pub(crate) fn strassen_an_mauern(&mut self) -> bool {
        let wehr: Vec<Bau> = self.bauten.iter().filter(|b| b.art.wehr() && !b.abriss).cloned().collect();
        let trifft = |p: Ort| wehr.iter().any(|b| an_der_mauer(b, p, 1.5));
        let an_mauer = |p: Ort| wehr.iter().any(|b| an_der_mauer(b, p, 0.5));
        // What only runs along it stays as far as it is not under a tower or the foot of the wall.
        let drunter = |p: Ort| wehr.iter().any(|b| an_der_mauer(b, p, 0.15));
        let quer: Vec<(bool, bool)> = self.land.strassen.iter().map(|s| (self.durch_mauer(&s.punkte), gleichmaessig(&s.punkte, 0.4).into_iter().any(drunter))).collect();
        if !quer.iter().any(|q| q.0 || q.1) {
            return false;
        }
        for (s, (quer, unten)) in std::mem::take(&mut self.land.strassen).into_iter().zip(quer) {
            if quer || unten {
                // Unlike `ohne` not even the last point reaches into the stone.
                let z = gleichmaessig(&s.punkte, 0.4);
                let rest = z.split(|p| if quer { trifft(*p) } else { an_mauer(*p) }).filter(|z| z.len() > 1 && laenge(z) > 1.2);
                self.land.strassen.extend(rest.map(|z| Strasse { punkte: gleichmaessig(z, 1.), decke: s.decke }));
            } else {
                self.land.strassen.push(s);
            }
        }
        self.land.belag_neu();
        true
    }
    fn ueber_bach(&self, z: &[Ort]) -> bool {
        gleichmaessig(z, 0.5).iter().any(|p| self.land.im_bach(*p))
    }
    /// Cuts a line into sites. Never in the middle of a brook.
    fn stuecke(&self, z: &[Ort]) -> Vec<Vec<Ort>> {
        let l = laenge(z);
        let n = (l / STUECK).ceil().max(1.) as usize;
        let mut schnitte = vec![0.];
        for i in 1..n {
            let mut s = l * i as f32 / n as f32;
            while s < l && (-8..=8).any(|k| self.land.im_bach(punkt(z, s + k as f32 * 0.25).0)) {
                s += 0.5;
            }
            if s < l - 2. {
                schnitte.push(s);
            }
        }
        schnitte.push(l);
        schnitte.windows(2).map(|w| teil(z, w[0], w[1])).collect()
    }
    /// How much faster feet and wheels get along these lines afterwards: dry, then in the rain, 0.2 is a fifth.
    pub fn gewinn(&self, zuege: &[Vec<Ort>], decke: Decke) -> [[f32; 2]; 2] {
        let mut zeit = [[[0f32; 2]; 2]; 2];
        for p in zuege.iter().flat_map(|z| gleichmaessig(z, 2.)) {
            let Some(f) = self.land.feld(p) else { continue };
            let jetzt = self.land.belag[f];
            for (i, nass) in [0., 1.].into_iter().enumerate() {
                for (j, karre) in [false, true].into_iter().enumerate() {
                    zeit[0][i][j] += 1. / schwung(self.land.pfad[f], jetzt, karre, nass);
                    zeit[1][i][j] += 1. / schwung(1., jetzt.max(decke.stufe()), karre, nass);
                }
            }
        }
        [0, 1].map(|i| [0, 1].map(|j| zeit[0][i][j] / zeit[1][i][j].max(0.01) - 1.))
    }
    /// Metres of these lines that have gravel or stone.
    pub fn befestigt(&self, zuege: &[Vec<Ort>]) -> f32 {
        zuege.iter().flat_map(|z| gleichmaessig(z, 1.)).filter(|p| self.land.fest(*p) > 0).count() as f32
    }
    /// Stakes out the stretch, site by site.
    pub(crate) fn strasse_bauen(&mut self, zuege: &[Vec<Ort>], decke: Decke) -> Result<(), Nein> {
        if !self.erlaubt(Weg) || decke == Decke::Pflaster && !self.pflaster_erlaubt() {
            return Err(Nein::Gesperrt);
        }
        let v = self.vorschlag(zuege, decke);
        if v.neu.is_empty() {
            return Err(v.nein.unwrap_or(Nein::Belegt));
        }
        let mut erste = None;
        for z in &v.neu {
            for t in self.stuecke(z) {
                let id = self.setze_strasse(t, decke, erste);
                erste = erste.or(Some(id));
            }
        }
        self.hauptweg_planen();
        v.nein.map_or(Ok(()), Err)
    }
    pub(crate) fn setze_strasse(&mut self, zug: Vec<Ort>, decke: Decke, an: Option<u32>) -> u32 {
        let (ort, dreh) = punkt(&zug, laenge(&zug) / 2.);
        let bruecke = self.ueber_bach(&zug);
        let id = self.setze(Weg, ort, dreh, an, false);
        let b = self.bau_mut(id).unwrap();
        (b.zug, b.decke, b.bruecke) = (zug, decke, bruecke);
        id
    }
    /// The stones come out again: a site that runs backwards, and most of them can be used again.
    pub(crate) fn strasse_abtragen(&mut self, zug: &[Ort]) -> Result<(), Nein> {
        let mut erste = None;
        for decke in [Decke::Pflaster, Decke::Kies] {
            let hier = |p: Ort| self.land.strassen.iter().any(|s| s.decke == decke && naechster(&s.punkte, p).0 < 0.7);
            let lauf: Vec<Vec<Ort>> = ohne(&gleichmaessig(zug, 1.), |p| !hier(p));
            for z in lauf {
                self.land.strasse_heben(&z, decke);
                for t in self.stuecke(&z) {
                    let id = self.setze_strasse(t, decke, erste);
                    let b = self.bau_mut(id).unwrap();
                    (b.fortschritt, b.abriss, b.verbaut) = (1., true, b.preis());
                    erste = erste.or(Some(id));
                }
            }
        }
        self.gelaende_neu = true;
        self.bruecken_neu();
        self.hauptweg_planen();
        erste.map(|_| ()).ok_or(Nein::Belegt)
    }
    /// Finished sites become part of the ground.
    pub(crate) fn strassen_fertig(&mut self) {
        let wege: Vec<Bau> = self.bauten.iter().filter(|b| b.art == Weg && b.fertig()).cloned().collect();
        if wege.is_empty() {
            return;
        }
        for b in &wege {
            self.land.strasse_legen(&b.zug, b.decke);
        }
        self.bauten_fort(&wege.iter().map(|b| b.id).collect::<Vec<_>>());
        self.strassen_an_mauern();
        self.bruecken_neu();
        self.bitten_pruefen();
        self.gelaende_neu = true;
        self.hof_geaendert();
        if !self.bauten.iter().any(|b| b.art == Weg) {
            self.hauptweg_planen();
        }
    }
    /// The way a road would take: along the trails, around houses and gardens, not over every hump.
    pub fn trasse(&self, von: Ort, ziele: &[Ort]) -> Option<Vec<Ort>> {
        self.trasse_mit(&mut self.gelaende(), von, ziele)
    }
    fn gelaende(&self) -> Gelaende<'_> {
        let mut zu = vec![false; self.land.felder()];
        let n = self.land.n() as isize;
        let sperren = self.sperren();
        for &(o, r, b) in &sperren {
            let f = self.land.feld(b.ort).unwrap_or(0) as isize;
            let weit = r.sqrt().ceil() as isize + 1;
            for d in -weit..=weit {
                for x in -weit..=weit {
                    let g = f + d * n + x;
                    if (0..(self.land.felder()) as isize).contains(&g) && !zu[g as usize] {
                        let p = self.land.ort(g as usize);
                        zu[g as usize] = (o[0] - p[0]).powi(2) + (o[1] - p[1]).powi(2) < r && versperrt(b, p, 0.25);
                    }
                }
            }
        }
        if let Some(f) = self.kapelle.and_then(|k| self.land.feld(k.0)) {
            for g in (-6..=6isize).flat_map(|d| (-6..=6isize).map(move |x| f as isize + d * n + x)).filter(|g| (0..(self.land.felder()) as isize).contains(g)) {
                zu[g as usize] |= self.geweiht(self.land.ort(g as usize), 1.15);
            }
        }
        Gelaende { sperren, zu, wert: vec![0; self.land.felder()] }
    }
    fn trasse_mit(&self, g: &mut Gelaende, von: Ort, ziele: &[Ort]) -> Option<Vec<Ort>> {
        let start = self.karte.nah(von)?;
        let mut ziel = vec![false; self.land.felder()];
        ziele.iter().filter_map(|z| self.karte.nah(*z)).for_each(|f| ziel[f] = true);
        // Kept upside down, so that a fresh field needs no writing.
        let mut gut = vec![0u32; self.land.felder()];
        let mut her = vec![0u32; self.land.felder()];
        let mut haufen = BinaryHeap::from([Reverse((0u32, start))]);
        let Gelaende { sperren, zu, wert } = g;
        let ring = ring(self.land.n());
        gut[start] = !0;
        let preis = |f: usize| {
            let p = self.land.ort(f);
            if zu[f] || !self.karte.frei(p) || abstand(p, PLATZ) < 1.4 || self.strassengrund(p).is_err() {
                return u32::MAX;
            }
            if self.land.belag[f] > 0 {
                return 40;
            }
            // Room to both sides, as far as there is any.
            let nah = |w: isize| ring.iter().filter(|r| zu.get(f.wrapping_add_signed(**r * w)).is_none_or(|z| *z)).count() as f32;
            let eng = nah(1) + 0.4 * nah(2);
            (100. * (0.9 + 1.2 * (1. - weich(&self.land.pfad, self.land.n(), f).min(1.)) + 0.35 * eng + 2.5 * self.karte.steigung(f))
                + if self.land.im_bach(p) { 600. } else { 0. }) as u32
        };
        let ende = loop {
            let Reverse((g, f)) = haufen.pop()?;
            if ziel[f] {
                break f;
            }
            if g > !gut[f] || self.land.raster.xz(f).iter().any(|&k| k < 2 || k > self.land.n() - 3) {
                continue;
            }
            for (i, r) in ring.iter().enumerate() {
                let h = f.wrapping_add_signed(*r);
                if wert[h] == 0 {
                    wert[h] = preis(h);
                }
                // Doors lie right at a wall: the last steps count as open.
                let k = if wert[h] == u32::MAX { if ziel[h] || abstand(self.land.ort(h), von) < 2.5 { 3000 } else { continue } } else { wert[h] };
                // Not across the corner of a house.
                if i % 2 == 1 && [i - 1, (i + 1) % 8].iter().any(|j| zu[f.wrapping_add_signed(ring[*j])]) {
                    let (a, b) = (self.land.ort(f), self.land.ort(h));
                    if self.passt_bei(sperren, [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], 0.).is_err() {
                        continue;
                    }
                }
                let neu = g + if i % 2 == 1 { k * 14 / 10 } else { k };
                if neu < !gut[h] {
                    (gut[h], her[h]) = (!neu, f as u32);
                    haufen.push(Reverse((neu, h)));
                }
            }
        };
        let mut z = vec![];
        let mut f = ende;
        while f != start {
            z.push(self.land.ort(f));
            f = her[f] as usize;
        }
        z.push(von);
        z.reverse();
        // The exact spot, not the middle of its field.
        if let Some(o) =
            ziele.iter().copied().filter(|o| abstand(*o, self.land.ort(ende)) < 3.).min_by(|a, b| abstand(*a, self.land.ort(ende)).total_cmp(&abstand(*b, self.land.ort(ende))))
        {
            z.push(o);
        }
        Some(rund(&z, 14, |p| self.passt_bei(sperren, p, 0.25).is_ok()))
    }
    /// A line drawn by hand: its shakes go out, and its ends meet what lies near them.
    pub fn freihand(&self, z: &[Ort]) -> Vec<Ort> {
        let mut z = z.to_vec();
        let n = z.len();
        if n > 1 {
            z[0] = self.anschluss(z[0]);
            z[n - 1] = self.anschluss(z[n - 1]);
        }
        rund(&z, 8, |_| true)
    }
    /// The road, door or square a line that ends here belongs to.
    pub fn anschluss(&self, p: Ort) -> Ort {
        let strassen = self.land.strassen.iter().map(|s| s.punkte.as_slice()).chain(self.bauten.iter().filter(|b| b.art == Weg).map(|b| b.zug.as_slice()));
        let nah = strassen.map(|z| (naechster(z, p), z)).min_by(|a, b| a.0.0.total_cmp(&b.0.0));
        if let Some(((_, s), z)) = nah.filter(|x| x.0.0 < 2.6) {
            // Rather to the end than just beside it.
            let l = laenge(z);
            let s = if s < 1.5 {
                0.
            } else if s > l - 1.5 {
                l
            } else {
                s
            };
            return punkt(z, s).0;
        }
        let tueren = self.bauten.iter().filter(|b| !matches!(b.art, Weg | Mauer | Acker | Weide | Marktplatz)).map(|b| b.tuer());
        tueren.filter(|t| abstand(*t, p) < 2.6).min_by(|a, b| abstand(*a, p).total_cmp(&abstand(*b, p))).unwrap_or(p)
    }
    /// One branch of the main street from the castle gate over the market to the store and the landing stage; None after the last.
    fn hauptstrasse_ast(&self, ast: u8, baum: &[Vec<Ort>]) -> Option<Option<Vec<Ort>>> {
        let tor = self.bauten[0].tuer();
        let nah = |arten: &[crate::Art], o: Ort| self.bauten.iter().filter(|b| b.fertig() && arten.contains(&b.art)).min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)));
        let markt = nah(&[Marktplatz], tor);
        let ziel = match ast {
            0 => {
                let ziele = match markt {
                    // Up to the edge of the square, on the side one comes from: the square itself is paved already.
                    Some(b) => [[0., 8.2], [8.2, 0.], [-8.2, 0.], [0., -8.2]].map(|w| b.welt(w)).to_vec(),
                    None => vec![[PLATZ[0] + 1.8, PLATZ[1] - 2.6]],
                };
                return Some(self.trasse(tor, &ziele).map(|mut t| {
                    t.reverse();
                    t
                }));
            }
            1 => nah(&[Lager], tor),
            2 => nah(&[Uferhaus], tor),
            _ => return None,
        };
        let Some(ziel) = ziel else { return Some(None) };
        let mut an: Vec<Ort> = if baum.is_empty() { vec![tor] } else { baum.iter().flatten().copied().collect() };
        if let Some(b) = markt {
            an.extend((0..8).map(|k| k as f32 * 0.785).map(|w| b.welt([8.2 * w.sin(), 8.2 * w.cos()])).filter(|p| self.strasse_frei(*p).is_ok()));
        }
        Some(self.trasse(ziel.tuer(), &an))
    }
    /// Plans the main street anew and sees how much of it is firm: a branch with every step, for one is work enough.
    pub(crate) fn hauptweg_planen(&mut self) {
        self.hauptplan = Some((0, vec![]));
    }
    pub(crate) fn hauptweg_weiter(&mut self) {
        let Some((ast, mut baum)) = self.hauptplan.take() else { return };
        if let Some(neu) = self.hauptstrasse_ast(ast, &baum) {
            baum.extend(neu);
            self.hauptplan = Some((ast + 1, baum));
            return;
        }
        let (mut ganz, mut fest) = (0., 0.);
        let sperren = self.sperren();
        for p in baum.iter().flat_map(|z| gleichmaessig(z, 1.)).filter(|p| self.passt_bei(&sperren, *p, 0.25).is_ok()) {
            ganz += 1.;
            fest += (self.land.fest(p) > 0 || (0..4).any(|k| self.land.fest([p[0] + [1., -1., 0., 0.][k], p[1] + [0., 0., 1., -1.][k]]) > 0)) as u8 as f32;
        }
        self.hauptweg = (baum, if ganz > 0. { fest / ganz } else { 0. });
    }
    /// All of it at once.
    pub fn hauptweg_neu(&mut self) {
        self.hauptweg_planen();
        while self.hauptplan.is_some() {
            self.hauptweg_weiter();
        }
    }
    pub fn hauptstrasse(&self) -> &[Vec<Ort>] {
        &self.hauptweg.0
    }
    /// Would it stand in the main street, or so close to it that people squeeze past? Nobody is forbidden to build there, but nobody is told to.
    pub fn auf_dem_hauptweg(&self, art: crate::Art, ort: Ort, dreh: f32) -> bool {
        const GASSE: f32 = 2.5;
        let b = crate::Bau { ort, dreh, ..self.leer(art) };
        let weit = crate::laenge(b.mass()[0], b.mass()[1]) / 2. + GASSE;
        self.hauptstrasse().iter().any(|z| naechster(z, ort).0 < weit && gleichmaessig(z, 0.5).iter().any(|&p| abstand(b.am_rand(p), p) < GASSE))
    }
    /// Of these places those that leave the main street free, or all of them if none does.
    pub fn neben_dem_hauptweg(&self, art: crate::Art, plaetze: Vec<(Ort, f32)>) -> Vec<(Ort, f32)> {
        let frei: Vec<_> = plaetze.iter().copied().filter(|p| !self.auf_dem_hauptweg(art, p.0, p.1)).collect();
        if frei.is_empty() { plaetze } else { frei }
    }
    /// 0 to 1: how much of the main street one walks dry.
    pub fn hauptstrasse_fest(&self) -> f32 {
        self.hauptweg.1
    }
    /// A watch path may be the first footpath across a brook in this part of the village.
    /// The same stepping stones as on the other trails, never across walls or deep water.
    pub(crate) fn wachweg(&mut self, weg: &mut Vec<Ort>) {
        if self.karte.wachweg(weg, &self.land, &self.bruecken) {
            return;
        }
        let alt = self.bruecken.len();
        self.land.querungen(weg, None, &mut self.bruecken);
        let mut i = alt;
        while i < self.bruecken.len() {
            let b = self.bruecken[i];
            if b.lang() > 8. || !self.karte.sieht(b.von, b.nach) || self.land.nass(b.von) || self.land.nass(b.nach) {
                self.bruecken.remove(i);
            } else {
                i += 1;
            }
        }
    }
    /// Fords, footbridges and arches, wherever ways cross brooks.
    pub(crate) fn bruecken_neu(&mut self) {
        let mut aus = vec![];
        if self.land.bach.iter().any(|b| *b > 100) {
            for s in self.land.strassen.iter().rev() {
                self.land.querungen(&s.punkte, Some(s.decke), &mut aus);
            }
            let ab = aus.len();
            for (_, _, z) in &self.wegenetz().kanten {
                self.land.querungen(&rund(z, 6, |_| true), None, &mut aus);
            }
            // The watch changes at the gates and ladders, even before a trail shows in the grass.
            for turm in self.bauten.iter().filter(|b| b.art == Wachturm && b.fertig()) {
                for fuss in self.ring.aufgaenge.iter().map(|a| a.fuss).chain(self.bauten.iter().filter(|b| b.art == Tor && b.haelt()).map(|b| b.ort)) {
                    if let Some(weg) = self.karte.suche(turm.tuer(), fuss) {
                        self.land.querungen(&weg, None, &mut aus);
                    }
                }
            }
            // The trail over a ford shifts a little from day to day, the stones do not.
            for b in &mut aus[ab..] {
                let gleich = |a: &&Bruecke| a.decke.is_none() && (a.lang() - b.lang()).abs() < 1. && abstand(a.von, b.von) < 1.3 && abstand(a.nach, b.nach) < 1.3;
                if let Some(a) = self.bruecken.iter().find(gleich) {
                    *b = *a;
                }
            }
        }
        // Nobody walks through a parapet: where there is another one the ways are looked for anew.
        let gelaender = |b: &[Bruecke]| b.iter().flat_map(|b| b.gelaender()).collect::<Vec<_>>();
        if gelaender(&self.bruecken) != gelaender(&aus) {
            self.hof_geaendert();
        }
        self.bruecken = aus;
    }
    pub fn bruecken(&self) -> &[Bruecke] {
        &self.bruecken
    }
    /// Bridges that masons are at work on, and how far they are.
    pub fn bruecken_im_bau(&self) -> Vec<(Bruecke, f32)> {
        let mut aus = vec![];
        for b in self.bauten.iter().filter(|b| b.art == Weg && b.bruecke && !b.abriss) {
            let mut hier = vec![];
            self.land.querungen(&b.zug, Some(b.decke), &mut hier);
            aus.extend(hier.into_iter().map(|q| (q, b.fortschritt)));
        }
        aus
    }
    /// How high the boards of the stage or the flagstones of the market lie on the ground here.
    pub fn belaghoehe(&self, p: Ort) -> f32 {
        let platte = |b: &Bau| {
            let [x, z] = [p[0] - b.ort[0], p[1] - b.ort[1]];
            let (s, c) = b.dreh.sin_cos();
            let r = ((x * c - z * s).abs().powi(5) + (x * s + z * c).abs().powi(5)).powf(0.2);
            // Towards the edge the stones have wandered off.
            PLATTE * ((8.75 - r) / 0.4).clamp(0., 1.)
        };
        self.bauten.iter().filter(|b| b.art == Marktplatz && b.fertig() && abstand(b.ort, p) < 11.).map(platte).fold(self.bretter(p).max(self.boeschung(p)), f32::max)
    }
    /// The earth thrown up along the outside of a palisade, as `wall` in the carpentry shapes it.
    fn boeschung(&self, p: Ort) -> f32 {
        const QUER: [(f32, f32); 4] = [(0.1, 0.42), (0.42, 0.36), (0.88, 0.1), (1.0, 0.)];
        let hier = |b: &Bau| {
            let w = b.wehr.as_ref()?;
            let [x, z] = [p[0] - b.ort[0], p[1] - b.ort[1]];
            if x.abs().max(z.abs()) > 9. || b.steht_als() != 0 || !b.haelt() {
                return None;
            }
            let (s, c) = b.dreh.sin_cos();
            let (laengs, quer) = ((x * c - z * s).abs(), x * s + z * c);
            if laengs > abstand(w.a, w.b) / 2. || !(0.1..1.).contains(&quer) || w.pforte && laengs < 0.87 {
                return None;
            }
            QUER.windows(2).find(|q| quer <= q[1].0).map(|q| q[0].1 + (q[1].1 - q[0].1) * (quer - q[0].0) / (q[1].0 - q[0].0))
        };
        self.bauten.iter().filter(|b| b.art == Mauer).filter_map(hier).fold(0., f32::max)
    }
    /// The ground for whoever goes on foot: he takes the stepping stones, where hooves and wheels wade beside them.
    pub fn tritt_hoehe(&self, p: Ort) -> f32 {
        let y = self.boden_hoehe(p);
        let stein = |b: &Bruecke| {
            let (s, q) = b.lage(p);
            // Down from the last stone in one step.
            let auf = ((TRITT + 0.2 - q.abs()) / 0.2).min(1.);
            (b.decke.is_none() && auf > 0. && (0. ..=b.lang()).contains(&s)).then(|| y + (self.land.trittstein(b, s) - y) * auf)
        };
        self.bruecken.iter().filter_map(stein).fold(y, f32::max)
    }
    /// The ground under the feet, with the bridges and the boards of the stage.
    pub fn boden_hoehe(&self, p: Ort) -> f32 {
        let mut y = self.land.y(p) + self.belaghoehe(p);
        if y < 0. && self.eis.dick > 0. && self.eisdicke(p) > 0. {
            y = 0.012;
        }
        let alt = self.land.orte.engen.iter().filter(|e| e.drin(p)).filter_map(|e| Some(e.bruecke(&self.land)?.bahn((e.lage(p)[0] / e.lang + 0.5).clamp(0., 1.), 0.)));
        self.bruecken.iter().filter_map(|b| b.hoehe(p)).chain(alt).fold(y, f32::max)
    }
}

/// Whoever goes over a bridge comes by its ends, not through the railing.
#[test]
fn niemand_geht_durch_das_gelaender() {
    let mut w = Welt::neu(5008);
    let (p, r) = w
        .land
        .laeufe
        .iter()
        .flat_map(|l| l.windows(3))
        .map(|q| ([q[1][0], q[1][1]], (q[2][0] - q[0][0]).atan2(q[2][1] - q[0][1])))
        .find(|(p, _)| w.land.im_bach(*p) && w.land.gebiete[w.land.gebiet(*p)].eigen)
        .expect("kein Bach");
    let ort = |s: f32, q: f32| [p[0] + s * r.cos() + q * r.sin(), p[1] - s * r.sin() + q * r.cos()];
    // A road is only laid once the trees in front of the bridge are gone.
    w.land.baeume.retain(|b| abstand(b.ort, p) > 11.);
    for decke in [Decke::Kies, Decke::Pflaster] {
        w.land.strasse_legen(&gleichmaessig(&[ort(-8., 0.), ort(8., 0.)], 1.), decke);
        w.bruecken_neu();
        w.schritt();
        let b = *w.bruecken().iter().find(|b| b.decke == Some(decke)).expect("keine Brücke");
        for (von, nach) in [(ort(-6., 3.), ort(6., -3.)), (ort(-6., -4.), ort(6., 4.)), (ort(-6., 0.), ort(6., 0.))] {
            let weg = w.karte.suche(von, nach).expect("kein Weg hinüber");
            let ganz: Vec<Ort> = [von].into_iter().chain(weg).collect();
            assert!(ganz.windows(2).all(|s| b.gelaender().all(|g| !crate::weg::kreuzt(s[0], s[1], &g))), "durch das Geländer: {ganz:?}");
            // A wagon trails behind: it keeps off the pillars, too.
            let weg = w.karte.fuer_wagen().laufweg(von, nach).expect("kein Weg für den Wagen");
            let ganz: Vec<Ort> = [von].into_iter().chain(weg).collect();
            let breit = |g: (Ort, f32, Ort)| (g.0, g.1, [b.lang() + 0.5, 0.8]);
            assert!(ganz.windows(2).all(|s| b.gelaender().all(|g| !crate::weg::kreuzt(s[0], s[1], &breit(g)))), "der Wagen streift die Brücke {b:?}: {ganz:?}");
        }
    }
}
/// The quick look with the circles sees the same as turning every house.
#[test]
fn die_schnelle_sperre_sperrt_dasselbe() {
    let mut w = Welt::neu(3);
    for (k, art) in [Wohnhaus, Wohnhaus, Bauernhof, Muehle, Steinbruch, Marktplatz, Lager, Taverne, Mauer, Tor, Wachturm].into_iter().enumerate() {
        let a = k as f32 * 0.785;
        w.stelle_hin(art, [34. * a.sin(), 34. * a.cos()], a * 1.7);
    }
    let sperren = w.sperren();
    for f in 0..512 * 512 {
        let p = [(f % 512) as f32 / 2. - 64., (f / 512) as f32 / 2. - 64.];
        for rand in [0.25, 0.] {
            assert_eq!(w.passt(p, rand).is_ok(), w.passt_bei(&sperren, p, rand).is_ok(), "{p:?} {rand}");
        }
    }
}
