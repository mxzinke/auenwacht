//! Palisade, town wall, gates and corner towers. Each piece is built straight and level
//! and then bent into its place in the ring, so that neighbours meet without a gap.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, Kopf, SAND, Turm, WERKSTEIN, quader, rundum, steinton};

/// Height of the boards one walks on, as in the rules: palisade, wall, covered wall.
const GANG: [f32; 3] = [1.9, 2.983, 2.983];
/// Over the wooden gate one climbs a few steps.
const BRUECKE: f32 = 2.86;
/// Inner edge of the boards. One walks around z = -0.95.
const RAND: f32 = -1.46;
/// Half the opening of a little door.
const PFORTE: f32 = 0.62;

/// What the game knows about one piece of fortification.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wehrbau {
    /// `Mauer`, `Tor` or `Eckturm`.
    pub teil: Art,
    pub stufe: u8,
    pub laenge: f32,
    pub saat: u64,
    /// A little door in the middle of a wall.
    pub pforte: bool,
    /// How far the joints lean: x per metre of z, left and right.
    pub gehrung: [f32; 2],
    /// Height of the ground at both ends.
    pub grund: [f32; 2],
    /// Ends with no neighbour of the same stage beside them.
    pub frei: [bool; 2],
    /// Where the walks enter a tower, as angles.
    pub arme: [f32; 2],
    /// Where a tower looks out.
    pub aussen: f32,
    /// How far the foundations reach down.
    pub tief: f32,
    /// Where a ladder reaches the walk the rail leaves a gap.
    pub luecke: Option<f32>,
    /// A brook runs through below: where along the piece, half its width there, and how high its water stands.
    pub durchlass: Option<[f32; 3]>,
    /// The ground on the village side: under the boards at both ends, or before the door of a tower.
    pub innen: [f32; 2],
}
impl Wehrbau {
    pub fn neu(teil: Art, stufe: u8, saat: u64) -> Self {
        let laenge = if teil == Tor { 4.4 } else { 5. };
        Self {
            teil,
            stufe,
            laenge,
            saat,
            pforte: false,
            gehrung: [0.; 2],
            grund: [0.; 2],
            frei: [false; 2],
            arme: [PI * 0.5, -PI * 0.5],
            aussen: 0.,
            tief: 0.8,
            luecke: None,
            durchlass: None,
            innen: [0.; 2],
        }
    }
    /// The ground on the village side, measured from the foot of this piece.
    fn boden(&self, x: f32) -> f32 {
        let t = (x / self.laenge + 0.5).clamp(0., 1.);
        self.innen[0] + (self.innen[1] - self.innen[0]) * t
    }
    /// The arch over the brook, cut off where the piece ends.
    fn gewoelbe(&self) -> Option<Gewoelbe> {
        let [m, halb, y] = self.durchlass?;
        let l = self.laenge * 0.5;
        let [von, bis] = [(m - halb).max(-l), (m + halb).min(l)];
        // Not through the little door, and nothing for a splash at the edge.
        (bis - von > 0.12 && !(self.pforte && von < PFORTE + 0.3 && bis > -PFORTE - 0.3)).then(|| {
            // It stays below the walk, however high the brook arrives.
            let kampf = (y + 0.16).min(1.4);
            Gewoelbe { m, halb, kampf, stich: halb.min(1.05).min(1.95 - kampf), wasser: y, von, bis }
        })
    }
    /// Everything of it. What moves is in `dreht`: the leaves left and right, then the portcullis.
    pub fn baue(&self) -> Bau {
        let mass = match self.teil {
            Tor => [5., 2.4],
            Eckturm => [3.4, 3.4],
            _ => [self.laenge, 1.2],
        };
        let mut bau = modell(mass, Los(self.saat.wrapping_mul(7919) + 5), |w, bau| match (self.teil, self.stufe) {
            (Tor, 0) => holztor(w, bau, self),
            (Tor, _) => steintor(w, bau, self),
            (Eckturm, 0) => holzturm(w, bau, self),
            (Eckturm, _) => steinturm(w, bau, self),
            (_, 0) => palisade(w, bau, self),
            _ => mauer(w, bau, self),
        });
        if self.teil != Eckturm {
            self.biege(&mut bau);
        }
        bau
    }
    /// Pegs, a cord between them and a red rag now and then: here it is going to stand.
    pub fn absteckung(&self) -> Bau {
        let mut bau = modell([self.laenge, 1.2], Los(self.saat.wrapping_mul(7919) + 11), |w, _| {
            let linie: Vec<V> = if self.teil == Eckturm {
                (0..=9).map(|k| kreis(TAU * k as f32 / 9.) * 1.7).collect()
            } else {
                let n = (self.laenge / 1.3).round().max(1.) as usize;
                (0..=n).map(|k| V((k as f32 / n as f32 - 0.5) * self.laenge, 0., 0.)).collect()
            };
            let tore = self.teil == Tor;
            let hoch = |k: usize| if tore && (k == 0 || k + 1 == linie.len()) { 2.3 } else { 0.62 + 0.08 * (k as f32 * 2.3).sin() };
            for (k, p) in linie.iter().enumerate() {
                let schief = V(w.los.zw(-0.05, 0.05), 0., w.los.zw(-0.05, 0.05));
                let h = hoch(k);
                let hell = w.los.zw(0.9, 1.3);
                w.balken(0., Balken, PFAHL * hell, *p - Y * 0.4, *p + schief + Y * h, 0.075, 0.075);
                w.balken(0., Balken, HOLZ * 1.7, *p + schief + Y * h, *p + schief + Y * (h + 0.05), 0.09, 0.09);
                let Some(q) = linie.get(k + 1) else { continue };
                // A gate keeps its opening free.
                if tore {
                    continue;
                }
                let punkt = |t: f32| *p + (*q - *p) * t + Y * (0.52 - 0.22 * t * (1. - t));
                for i in 0..3 {
                    w.balken(0., Balken, V(1.5, 1.25, 0.8), punkt(i as f32 / 3.), punkt((i + 1) as f32 / 3.), 0.022, 0.022);
                }
                if (k as u64 + self.saat) % 2 == 0 {
                    let o = punkt(0.45);
                    let d = (*q - *p).eins();
                    for s in [1., -1.] {
                        let v = [o - d * 0.09, o - d * 0.05 - Y * 0.24, o + d * 0.07 - Y * 0.17, o + d * 0.09];
                        let v = if s > 0. { v } else { [v[3], v[2], v[1], v[0]] };
                        w.flaeche(0., Tuch, V(0.85, 0.12, 0.08), &v);
                    }
                }
            }
            if tore {
                let y = Y * 2.2;
                w.balken(0., Balken, V(1.5, 1.25, 0.8), linie[0] + y, *linie.last().unwrap() + y, 0.022, 0.022);
            }
        });
        if self.teil != Eckturm {
            self.biege(&mut bau);
        }
        bau
    }
    /// Mitred joints and a foot that follows the ground.
    fn biege(&self, bau: &mut Bau) {
        let l = self.laenge;
        let steil = (self.grund[1] - self.grund[0]) / l;
        // Stone gates stand level, whatever their ground does.
        let hang = !(self.teil == Tor && self.stufe > 0);
        let [g, h] = if self.teil == Tor { [0.; 2] } else { self.gehrung };
        let schub = |p: &mut [f32; 3]| {
            let t = (p[0] / l + 0.5).clamp(0., 1.);
            p[0] += p[2] * (g * (1. - t) + h * t);
            if hang {
                p[1] += self.grund[0] + (self.grund[1] - self.grund[0]) * t;
            }
        };
        for n in bau.nah.iter_mut().chain(&mut bau.fern) {
            for (p, normale) in n.ort.iter_mut().zip(&mut n.normale) {
                let t = (p[0] / l + 0.5).clamp(0., 1.);
                let k = g * (1. - t) + h * t;
                let dehnt = 1. + p[2] * (h - g) / l;
                schub(p);
                // The normal turns with the inverse of what the points do.
                let nx = normale[0] / dehnt.max(0.3);
                let v = V(nx - if hang { steil * normale[1] } else { 0. }, normale[1], normale[2] - k * nx).eins();
                *normale = v.ort();
            }
        }
        for p in bau.lichter.iter_mut().chain(bau.plaetze.iter_mut().map(|p| &mut p.ort)).chain(bau.dreht.iter_mut().map(|d| &mut d.ort)) {
            schub(p);
        }
        bau.hoehe += self.grund[0].max(self.grund[1]).max(0.);
    }
}

/// A low round arch: middle and half width, where it springs, how high it rises, the water below, and what of it lies in this piece.
#[derive(Clone, Copy)]
struct Gewoelbe {
    m: f32,
    halb: f32,
    kampf: f32,
    stich: f32,
    wasser: f32,
    von: f32,
    bis: f32,
}
impl Gewoelbe {
    fn oben(&self, x: f32) -> f32 {
        let t = ((x - self.m) / self.halb).clamp(-1., 1.);
        self.kampf + self.stich * (1. - t * t).sqrt()
    }
    /// Is this within so much of the opening?
    fn bei(&self, x: f32, rand: f32) -> bool {
        x > self.von - rand && x < self.bis + rand
    }
    /// The wall over the opening from the arch up to `hoch`, its underside, a ring of dressed stones and an iron grating.
    fn mauern(&self, w: &mut Werk, va: f32, vi: f32, hoch: f32) {
        let n = if w.nah { 12 } else { 6 };
        let punkt = |i: usize| {
            let a = PI * (1. - i as f32 / n as f32);
            (self.m + self.halb * a.cos()).clamp(self.von, self.bis)
        };
        for i in 0..n {
            let (a, b) = (punkt(i), punkt(i + 1));
            if b - a < 0.01 {
                continue;
            }
            let (ya, yb) = (self.oben(a), self.oben(b));
            w.flaeche(0.13, Bruchstein, SAND, &[V(a, ya, va), V(b, yb, va), V(b, hoch, va), V(a, hoch, va)]);
            w.flaeche(0.13, Bruchstein, SAND, &[V(b, yb, vi), V(a, ya, vi), V(a, hoch, vi), V(b, hoch, vi)]);
            w.flaeche(0.13, Bruchstein, SAND * 0.55, &[V(b, yb, va), V(a, ya, va), V(a, ya, vi), V(b, yb, vi)]);
        }
        let steine = if w.nah { 9 } else { 5 };
        for s in [1., -1.] {
            // The ring stands out as far as the foot of the wall does.
            let (z, tief) = (if s > 0. { va } else { vi }, 0.19);
            let q = |k: usize, r: f32| {
                let a = PI * (1. - k as f32 / steine as f32);
                (self.m + (self.halb + r) * a.cos(), self.kampf + (self.stich + r) * a.sin())
            };
            for k in 0..steine {
                let (i0, i1, a0, a1) = (q(k, -0.02), q(k + 1, -0.02), q(k, 0.3), q(k + 1, 0.3));
                let mitte = (i0.0 + i1.0) * 0.5;
                if mitte < self.von - 0.05 || mitte > self.bis + 0.05 {
                    continue;
                }
                let c = steinton(w) * if k % 2 == 0 { 1.04 } else { 0.9 };
                let p = |(x, y): (f32, f32), t: f32| V(x.clamp(self.von - 0.32, self.bis + 0.32), y, z + s * t);
                let innen = (p(i0, 0.) + p(a1, tief)) * 0.5;
                let v = [p(i0, tief), p(i1, tief), p(a1, tief), p(a0, tief)];
                w.aussen(0.15, Erde, c, v, innen - Z * s);
                for (a, b) in [(i0, i1), (i1, a1), (a1, a0), (a0, i0)] {
                    w.aussen(0.15, Erde, c * 0.8, [p(a, -0.03), p(b, -0.03), p(b, tief), p(a, tief)], innen);
                }
            }
            // Jambs down into the bed.
            for (r, da) in [(-1., self.von <= self.m - self.halb + 0.02), (1., self.bis >= self.m + self.halb - 0.02)] {
                for j in 0..if da { 3 } else { 0 } {
                    let c = steinton(w);
                    let h = 0.36;
                    w.block(0.15, Erde, c, V(self.m + r * (self.halb + 0.13), self.kampf - h * (j as f32 + 0.5), z + s * tief * 0.42), V(0.3, h - 0.015, tief * 1.1));
                }
            }
        }
        // Upright bars down to the bed: water passes, nobody else.
        let zahl = (self.halb * 2. / if w.nah { 0.2 } else { 0.42 }).round().max(3.) as usize;
        let z = va - 0.2;
        for i in 0..zahl {
            let x = self.m - self.halb + self.halb * 2. * (i as f32 + 0.5) / zahl as f32;
            if x < self.von || x > self.bis {
                continue;
            }
            let o = self.oben(x) + 0.03;
            let u = self.wasser - 0.75;
            w.block(0.9, Eisen, METALL * 1.7, V(x, (u + o) * 0.5, z), V(0.05, o - u, 0.05));
        }
        for y in [self.wasser + 0.14, self.kampf + self.stich * 0.55] {
            let r = self.halb * (1. - ((y - self.kampf) / self.stich).max(0.).powi(2)).sqrt();
            let (a, b) = ((self.m - r).max(self.von), (self.m + r).min(self.bis));
            if b - a > 0.1 {
                w.block(0.905, Eisen, METALL * 1.9, V((a + b) * 0.5, y, z), V(b - a, 0.07, 0.075));
            }
        }
    }
}
/// What is left of a stretch when the opening is taken out.
fn ohne(von: f32, bis: f32, g: Option<Gewoelbe>) -> Vec<(f32, f32)> {
    let Some(g) = g.filter(|g| g.von < bis && g.bis > von) else { return vec![(von, bis)] };
    [(von, g.von), (g.bis, bis)].into_iter().filter(|s| s.1 - s.0 > 0.02).collect()
}

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art, saat: u64) {
    let b = Wehrbau { frei: [true; 2], ..Wehrbau::neu(art, if art == Mauer { 1 + (saat % 3 == 0) as u8 } else { 1 }, saat) };
    match art {
        Tor => steintor(w, bau, &b),
        Eckturm => steinturm(w, bau, &b),
        _ => mauer(w, bau, &b),
    }
}

// Wood

const PFAHL: V = V(0.86, 0.43, 0.19);

/// Pointed trunks side by side. Nearly every one has its own moment, so a battered fence has teeth missing.
fn pfaehle(w: &mut Werk, f: (f32, f32), von: f32, bis: f32, hoch: f32, tief: f32) {
    let b = if w.nah { 0.27 } else { 0.62 };
    let n = ((bis - von) / b).round().max(1.) as usize;
    let b = (bis - von) / n as f32;
    for i in 0..n {
        let x = von + b * (i as f32 + 0.5);
        let zeit = f.0 + (f.1 - f.0) * (i as f32 * 0.618 + 0.3).fract();
        let c = PFAHL * w.los.zw(0.66, 1.08);
        let kopf = HOLZ * w.los.zw(1.15, 1.6);
        if !w.nah {
            let y = hoch + 0.02 + 0.09 * (i as f32 * 2.1).sin();
            for s in [1., -1.] {
                let p = |x2: f32, y: f32| V(x + x2 * s * b * 0.5, y, s * 0.12);
                w.flaeche(zeit, Balken, c, &[p(-1., -tief), p(1., -tief), p(1., y), p(-1., y)]);
                w.flaeche(zeit, Balken, kopf, &[p(-0.8, y), p(0.8, y), V(x, y + 0.36, 0.)]);
            }
            continue;
        }
        let r = b * w.los.zw(0.5, 0.57);
        let y = hoch + w.los.zw(-0.13, 0.13);
        let m = V(x + w.los.zw(-0.015, 0.015), 0., w.los.zw(-0.04, 0.04));
        let k = V(w.los.zw(-0.04, 0.04), 0., w.los.zw(-0.03, 0.03));
        let ring: Vec<_> = (0..7).map(|j| kreis(TAU * j as f32 / 7. + i as f32)).collect();
        let spitze = m + k + Y * (y + w.los.zw(0.3, 0.42));
        for j in 0..7 {
            let (u, v) = (ring[j], ring[(j + 1) % 7]);
            let p = |d: V, o: bool| m + d * (r * if o { 0.93 } else { 1. }) + if o { k + Y * y } else { Y * -tief };
            w.gebogen(zeit, Balken, c, &[p(v, false), p(v, true), p(u, true), p(u, false)], &[v, v, u, u], i as f32 * 0.43);
            w.flaeche(zeit, Balken, kopf, &[p(u, true), p(v, true), spitze]);
        }
    }
}
/// Thrown-up earth along the outside, with grass that has taken to it.
/// Towards a brook it runs out, or its cut end would stand in the water.
fn wall(w: &mut Werk, von: f32, bis: f32, z: f32, bach: Option<Gewoelbe>) {
    let (n, m) = if w.nah { (((bis - von) / 0.3).ceil() as usize, 7) } else { (2, 3) };
    // From the foot of the wall down into the meadow: how far out, how high.
    let quer = [(z - 0.1, 0.42), (z + 0.32, 0.36), (z + 0.78, 0.1), (z + 1.06, -0.12f32)];
    let ort = |x: f32, v: f32| {
        let k = (v * 3.).min(2.999);
        let (i, t) = (k as usize, k.fract());
        let (vorn, hoch) = (quer[i].0 + (quer[i + 1].0 - quer[i].0) * t, quer[i].1 + (quer[i + 1].1 - quer[i].1) * t);
        // Quiet at the joints, where the next bank begins.
        let ruhig = ((x - von).min(bis - x) / 0.6).clamp(0., 1.);
        let a = if n > 2 { ruhig * (0.07 * (x * 3.1 + 3. * v).sin() + 0.04 * (x * 7.7 + 5. * v).cos() + 0.05 * v * (x * 5.3).sin()) } else { 0. };
        let nah = bach.map_or(9., |g| (g.von - x).max(x - g.bis));
        let t = (nah / 0.95).clamp(0., 1.);
        let voll = t * t * (3. - 2. * t);
        V(x, (hoch + a * 0.8 + 0.55) * voll - 0.55, z + (vorn + a - z) * (0.3 + 0.7 * voll))
    };
    let normale = |x: f32, v: f32| (ort(x, v + 0.03) + ort(x, v - 0.03) * -1.).kreuz(ort(x + 0.05, v) + ort(x - 0.05, v) * -1.).eins();
    // Bare where the wall stands, further down turf has crept up in tongues.
    let farbe = |x: f32, v: f32| {
        let t = 0.5 + 0.28 * (x * 2.3 + v).sin() + 0.22 * (x * 6.1 - 4. * v).cos();
        let erde = V(0.36, 0.25, 0.14) * (0.86 + 0.26 * t);
        let gras = V(0.125, 0.235, 0.045) + V(0.1, 0.11, 0.025) * t;
        let k = ((v - 0.62 + 0.42 * t) * 2.6).clamp(0., 0.94);
        erde * (1. - k) + gras * k
    };
    for i in 0..n {
        for j in 0..m {
            let x = |i: usize| von + (bis - von) * i as f32 / n as f32;
            let v = |j: usize| j as f32 / m as f32;
            let k = [(x(i), v(j)), (x(i), v(j + 1)), (x(i + 1), v(j + 1)), (x(i + 1), v(j))];
            let q = k.map(|(x, v)| ort(x, v));
            // Round where it is round, but a fold at the brook stays a fold.
            let [u, o] = [(1, 2), (2, 3)].map(|(a, b)| (q[a] - q[0]).kreuz(q[b] - q[0]).eins());
            let weich = k.map(|(x, v)| {
                let n = normale(x, v.clamp(0.04, 0.96));
                if n.punkt(u).min(n.punkt(o)) > 0.65 { n } else { (u + o).eins() }
            });
            w.gebogen(0.06, Erde, STEIN, &q, &weich, 0.);
            w.toene(Erde, &k.map(|(x, v)| farbe(x, v)));
            w.bild(Erde, &q.map(|q| [q.0, -q.2 - q.1 * 0.6]));
        }
    }
    if w.nah {
        for _ in 0..((bis - von) * 11.) as usize {
            let (x, t) = (w.los.zw(von + 0.1, bis - 0.1), w.los.zw(0.3, 1.));
            let h = w.los.zw(0.12, 0.3);
            // Where the turf is, there the tufts stand.
            if bach.is_none_or(|g| !g.bei(x, 0.9)) && farbe(x, t).0 < 0.27 {
                platz::gras(w, ort(x, t) - Y * 0.03, h);
            }
        }
    }
}
/// Boards across, their beams, posts and a rail on the inner side.
fn bohlen(w: &mut Werk, f: f32, von: f32, bis: f32, y: f32, vorn: f32, stuetzen: bool, luecke: Option<f32>) {
    let l = bis - von;
    let n = if w.nah { (l / 0.25).round().max(1.) as usize } else { 1 };
    for i in 0..n {
        let b = l / n as f32;
        let c = HOLZ * w.los.zw(0.66, 1.08);
        let aus = if w.nah { w.los.zw(-0.03, 0.03) } else { 0. };
        w.block(f, Brett, c, V(von + b * (i as f32 + 0.5), y - 0.035, (vorn + RAND + aus) * 0.5), V(b - if w.nah { 0.014 } else { 0. }, 0.07, vorn - RAND - aus));
    }
    let k = (l / 1.6).round().max(1.) as usize;
    for i in 0..k {
        let x = von + l * (i as f32 + 0.5) / k as f32;
        let hinten = RAND + 0.09;
        let im_weg = luecke.is_some_and(|g| (x - g).abs() < 0.5);
        if w.nah {
            w.brett(f - 0.05, EICHE, V(x, y - 0.14, vorn), V(x, y - 0.14, RAND - 0.03), 0.14);
        }
        if stuetzen {
            w.pfahl(f - 0.09, V(x, -0.75, hinten), y + 0.62, 0.15);
            if w.nah {
                w.brett(f - 0.06, EICHE, V(x, y * 0.42, hinten), V(x, y - 0.2, vorn - 0.2), 0.1);
            }
        } else if w.nah && y != BRUECKE {
            w.brett(f - 0.06, EICHE, V(x, y - 0.95, vorn), V(x, y - 0.2, hinten), 0.12);
        }
        if !im_weg && (w.nah || i == 0) {
            w.pfahl(f + 0.02, V(x, y - 0.1, hinten), 1.08, 0.1);
        }
    }
    let stuecke = luecke.map_or([(von, bis), (0., 0.)], |g| [(von, g - 0.4), (g + 0.4, bis)]);
    for (u, o) in stuecke.into_iter().filter(|s| s.1 - s.0 > 0.12) {
        for h in [0.52, 0.93] {
            if w.nah || h > 0.6 {
                w.block(f + 0.03, Balken, HOLZ * 0.78, V((u + o) * 0.5, y + h, RAND + 0.09), V(o - u, 0.08, 0.07));
            }
        }
    }
    for x in luecke.into_iter().flat_map(|g| [g - 0.4, g + 0.4]).filter(|x| (von..bis).contains(x)) {
        if !w.nah {
            break;
        }
        w.pfahl(f + 0.02, V(x, y - 0.1, RAND + 0.09), 1.12, 0.1);
    }
}
/// A heap of hay: loose tufts hanging over each other, some of it on the ground around.
fn heu(w: &mut Werk, p: V, r: f32, h: f32) {
    w.kranz(0.95, Stroh, STROH * 0.55, p, &[(r * 0.8, 0.), (r * 0.84, h * 0.3), (r * 0.6, h * 0.62), (r * 0.26, h * 0.84), (0., h * 0.88)], 12);
    for i in 0..230 {
        let t = ((i as f32 + 0.5) / 230.).powf(0.8);
        let d = kreis(i as f32 * 2.4 + w.los.zw(-0.3, 0.3));
        // Around the heap from the bottom to the top, the way the fork has thrown it.
        let q = (1. - t.powf(1.7)).sqrt();
        let m = p + d * (r * (0.1 + 0.78 * q) * w.los.zw(0.92, 1.1)) + Y * (h * (0.06 + 0.9 * t));
        let quer = Y.kreuz(d);
        let faellt = (d * w.los.zw(0.25, 0.8) - Y * (0.25 + 0.7 * q) + quer * w.los.zw(-0.9, 0.9)).eins();
        let (l, b) = (w.los.zw(0.14, 0.3), w.los.zw(0.022, 0.05));
        let seite = quer * b;
        let c = STROH * w.los.zw(0.7, 1.35);
        let e = m + faellt * l;
        let e = V(e.0, e.1.max(0.015), e.2);
        w.flaeche(0.955, Stroh, c, &[m - seite, e, m + seite]);
        w.flaeche(0.955, Stroh, c * 0.8, &[m + seite, e, m - seite]);
    }
}
/// What people leave under the boards: on the ground, clear of the foot of the wall by `ab`, and not in the brook.
fn kram(w: &mut Werk, b: &Wehrbau, wahl: u64, ab: f32) {
    let x = w.los.zw(-0.2, 0.2) * b.laenge;
    if b.gewoelbe().is_some_and(|g| g.bei(x, 1.4)) {
        return;
    }
    // Bending lifts everything by the line between the ends.
    let t = x / b.laenge + 0.5;
    let y = b.boden(x) - b.grund[0] * (1. - t) - b.grund[1] * t;
    w.lokal(V(0., y, -ab), X, |w| dinge(w, x, wahl));
}
fn dinge(w: &mut Werk, x: f32, wahl: u64) {
    if !w.nah {
        // From afar a block of the same size stands there.
        let (z, g) = match wahl % 7 {
            0 => (-1.02, V(1.2, 0.9, 0.56)),
            1 => (-1.06, V(0.9, 0.6, 0.6)),
            2 => (-1.04, V(1., 0.8, 1.)),
            3 => (-1.12, V(1.5, 0.45, 0.4)),
            4 => (-1.08, V(1.05, 0.6, 0.65)),
            _ => return,
        };
        let ton = if wahl % 7 == 2 { STROH * 0.55 } else { HOLZ * 0.8 };
        for (m, u, v) in [
            (Y * g.1 + Z * z, Z, X),
            (Y * (g.1 / 2.) + Z * (z - g.2 / 2.), -X, Y),
            (Y * (g.1 / 2.) + Z * z + X * (g.0 / 2.), -Z, Y),
            (Y * (g.1 / 2.) + Z * z - X * (g.0 / 2.), Z, Y),
        ] {
            let halb = |a: V| a * ((a.0 * g.0 + a.1 * g.1 + a.2 * g.2).abs() / 2.);
            w.tafel(0.95, Brett, ton, m + X * x, halb(u), halb(v));
        }
        return;
    }
    match wahl % 7 {
        0 => {
            for (i, d) in [-0.33, 0.33, 0.02].into_iter().enumerate() {
                let p = V(x + d, if i == 2 { 0.62 } else { 0. }, -1.02);
                fass(w, p);
            }
        }
        1 => w.lokal(V(x, 0., -1.06), X, |w| zier::kiste(w, 0.9)),
        2 => {
            // Hay for the horses of the guard, who has none.
            heu(w, V(x, 0., -1.04), 0.52, 0.84);
        }
        3 => dorf::bank(w, V(x, 0., -1.12), 1.5),
        4 => {
            // Firewood.
            for i in 0..14 {
                let (r, k) = (i / 5, i % 5);
                let p = V(x - 0.5, 0.1 + r as f32 * 0.17, -0.82 - k as f32 * 0.13);
                let c = HOLZ * w.los.zw(0.6, 1.);
                let lang = w.los.zw(0.95, 1.1);
                w.rund(0.95, Balken, c, p, p + X * lang, 0.08);
            }
        }
        5 => {
            // Spears in a rack.
            w.block(0.93, Balken, EICHE, V(x, 0.95, -0.92), V(1.2, 0.08, 0.1));
            for r in [-0.52, 0.52] {
                w.block(0.925, Balken, EICHE, V(x + r, 0.45, -0.92), V(0.09, 1.1, 0.09));
            }
            for i in 0..4 {
                let u = V(x - 0.42 + i as f32 * 0.28, 0., -1.12);
                let o = u + V(w.los.zw(-0.04, 0.04), 1.75, 0.3);
                w.brett(0.95, HOLZ, u, o, 0.035);
                w.kranz(0.96, Eisen, METALL * 4., o, &[(0.045, 0.), (0., 0.22)], 4);
            }
        }
        _ => {}
    }
}
fn fass(w: &mut Werk, p: V) {
    let n = if w.nah { 11 } else { 5 };
    w.kranz(0.95, Brett, HOLZ * 0.9, p, &[(0.24, 0.), (0.3, 0.3), (0.24, 0.6), (0., 0.6)], n);
    if w.nah {
        for y in [0.12, 0.42] {
            w.kranz(0.955, Eisen, METALL * 2., p, &[(0.288, y), (0.3, y + 0.05)], n);
        }
    }
}
/// A lantern on an arm, looking inwards over the walk.
fn laterne(w: &mut Werk, bau: &mut Bau, p: V) {
    w.lokal(p, -X, |w| {
        if w.nah {
            w.brett(0.93, EICHE, V(0., 0.32, -0.22), V(0., 0.42, 0.1), 0.06);
        }
        let mut dort = Bau { lichter: vec![], ..leer() };
        dorf::lampe(w, &mut dort, V(0., 0.12, 0.));
    });
    bau.lichter.push((p + V(0., 0.1, -0.2)).ort());
}
fn leer() -> Bau {
    Bau {
        dachdecker: None,
        form: None,
        dreht: vec![],
        nah: vec![],
        fern: vec![],
        mass: [0.; 2],
        hoehe: 0.,
        tuer: [0.; 2],
        blatt: None,
        treppe: None,
        plaetze: vec![],
        lichter: vec![],
        rauch: vec![],
        stufen: vec![],
        ohne: 0,
        schild: Default::default(),
        steht: Default::default(),
    }
}
fn schild(w: &mut Werk, m: V, r: f32, a: V, b: V) {
    let n = if w.nah { 12 } else { 6 };
    for j in 0..n {
        let d = |j: usize| {
            let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
            V(c, s, 0.)
        };
        let (u, v) = (d(j), d(j + 1));
        w.flaeche(0.96, Balken, if (j * 4 / n) % 2 == 0 { a } else { b }, &[m + Z * 0.1, m + u * r, m + v * r]);
        if w.nah {
            w.flaeche(0.96, Eisen, METALL * 2.4, &[m + u * r, m + u * (r + 0.035) - Z * 0.05, m + v * (r + 0.035) - Z * 0.05, m + v * r]);
        }
    }
    if w.nah {
        w.kranz(0.965, Eisen, GOLD * 0.8, m + V(0., -0.05, 0.1), &[(0.07, 0.), (0.07, 0.1), (0., 0.13)], 6);
    }
}

fn palisade(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let h = b.laenge * 0.5;
    let bach = b.gewoelbe();
    for (u, o) in ohne(-h, if b.pforte { -PFORTE - 0.25 } else { h }, bach) {
        wall(w, u, o, 0.1, bach);
    }
    let hoch = 2.78;
    if b.pforte {
        for (u, o) in ohne(PFORTE + 0.25, h, bach) {
            wall(w, u, o, 0.1, bach);
        }
        for s in [-1., 1.] {
            let (u, o) = if s < 0. { (-h, -PFORTE - 0.12) } else { (PFORTE + 0.12, h) };
            for (u, o) in ohne(u, o, bach) {
                pfaehle(w, (0.12, 0.6), u, o, hoch, b.tief);
            }
            w.pfahl(0.11, V(s * (PFORTE + 0.05), -b.tief, 0.), 3.1 + b.tief, 0.2);
        }
        w.block(0.2, Balken, EICHE, V(0., 2.14, 0.), V(PFORTE * 2. + 0.5, 0.2, 0.24));
        pfosten_ueber(w, -PFORTE, PFORTE, 2.24, hoch);
        pforte(w, bau, 2.02, 0.);
    } else {
        for (u, o) in ohne(-h, h, bach) {
            pfaehle(w, (0.12, 0.6), u, o, hoch, b.tief);
        }
    }
    if let Some(g) = bach {
        rechen(w, &g, hoch);
    }
    if w.nah {
        // Two rails tie them, wound with rope at every other post.
        for y in [0.95f32, 2.36] {
            for (u, o) in if b.pforte && y < 2. { vec![(-h, -PFORTE), (PFORTE, h)] } else { vec![(-h, h)] } {
                // Over the brook the lower one lies on the beam of the rake.
                let y = bach.map_or(y, |g| y.max(g.wasser + 0.62));
                w.brett(0.61, EICHE, V(u, y, -0.21), V(o, y, -0.21), 0.13);
            }
            for i in 0..3 {
                let x = -h + b.laenge * (i as f32 + 0.5) / 3.;
                for j in 0..3 {
                    w.block(0.63, Balken, STROH * 0.8, V(x + j as f32 * 0.05, y, -0.13), V(0.04, 0.17, 0.33));
                }
            }
        }
    }
    let ab = 0.7;
    bohlen(w, ab, -h, h, GANG[0], -0.17, true, b.luecke);
    match b.saat % 5 {
        1 => {
            for (i, x) in [-0.9, 0.1, 1.05].into_iter().enumerate() {
                let c = [(OXID, LEINEN * 0.8), (BLAU, GOLD * 0.7), (GOLD * 0.7, OXID)][i];
                schild(w, V(x, 2.05 + 0.08 * i as f32, 0.2), 0.27, c.0, c.1);
            }
        }
        3 if !b.pforte && bach.is_none() => {
            // Slanting stakes against whoever comes running.
            let n = if w.nah { 7 } else { 3 };
            for i in 0..n {
                let x = -h + b.laenge * (i as f32 + 0.5) / n as f32;
                let (u, o) = (V(x, 0.05, 0.55), V(x + 0.1, 1.15, 1.42));
                let c = PFAHL * w.los.zw(0.7, 1.);
                w.brett(0.9, c, u, o, if w.nah { 0.12 } else { 0.18 });
                if w.nah {
                    let d = (o - u).eins();
                    let (x2, z2) = (X * 0.06, X.kreuz(d) * 0.06);
                    for (p, q) in [(x2 + z2, z2 - x2), (z2 - x2, -x2 - z2), (-x2 - z2, x2 - z2), (x2 - z2, x2 + z2)] {
                        w.flaeche(0.9, Balken, HOLZ * 1.4, &[o + p, o + d * 0.24, o + q]);
                    }
                }
            }
        }
        _ => {}
    }
    if b.saat % 3 == 0 {
        w.pfahl(0.9, V(0.4, GANG[0], RAND + 0.09), 1.7, 0.1);
        laterne(w, bau, V(0.4, GANG[0] + 1.2, RAND + 0.36));
    }
    kram(w, b, b.saat / 5, 0.);
    bau.platz("wehrgang", V(0., GANG[0], -0.95), 0.);
}
/// Over a brook the trunks hang from a beam and end above the water, thin stakes comb what is left below.
fn rechen(w: &mut Werk, g: &Gewoelbe, hoch: f32) {
    let y = g.wasser + 0.42;
    pfaehle(w, (0.24, 0.6), g.von, g.bis, hoch, -y);
    let (a, b) = (g.von - 0.25, g.bis + 0.25);
    for z in [0.2, -0.2] {
        w.block(0.23, Balken, EICHE, V((a + b) * 0.5, y + 0.04, z), V(b - a, 0.19, 0.15));
    }
    let n = ((g.bis - g.von) / if w.nah { 0.21 } else { 0.5 }).round().max(1.) as usize;
    for i in 0..n {
        let x = g.von + (g.bis - g.von) * (i as f32 + 0.5) / n as f32;
        let c = PFAHL * w.los.zw(0.55, 0.85);
        let schief = w.los.zw(-0.02, 0.02);
        w.balken(0.61, Balken, c, V(x + schief, g.wasser - 0.75, 0.), V(x, y + 0.02, 0.), 0.075, 0.075);
    }
}
/// Short trunks on a lintel.
fn pfosten_ueber(w: &mut Werk, von: f32, bis: f32, y: f32, hoch: f32) {
    pfaehle(w, (0.22, 0.6), von, bis, hoch, -y);
}
/// The leaf of a little door, hinged at the left.
fn pforte(w: &mut Werk, bau: &mut Bau, h: f32, z: f32) {
    let breit = PFORTE * 2. - 0.04;
    w.dreh(bau, V(-PFORTE + 0.02, 0.03, z), Y, |w| {
        for i in 0..5 {
            let c = HOLZ * w.los.zw(0.6, 0.86);
            w.block(0.9, Brett, c, V(breit * (i as f32 + 0.5) / 5., h * 0.5, 0.), V(breit / 5. - 0.01, h - 0.04, 0.07));
        }
        for y in [0.35, h - 0.4] {
            w.block(0.92, Eisen, METALL, V(breit * 0.5, y, 0.), V(breit * 0.96, 0.09, 0.1));
        }
        w.rund(0.93, Eisen, METALL * 2., V(breit * 0.84, h * 0.48, -0.1), V(breit * 0.84, h * 0.48, 0.1), 0.06);
    });
}

/// A gate between tall posts, a guard's bridge over it under a shingle roof.
fn holztor(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let halb = b.laenge * 0.5;
    let innen = 1.35;
    let oben = 5.05;
    for s in [-1., 1.] {
        let (u, o) = if s < 0. { (-halb, -innen - 0.36) } else { (innen + 0.36, halb) };
        pfaehle(w, (0.12, 0.6), u, o, 2.95, b.tief);
        for z in [0.12, RAND + 0.02] {
            w.pfahl(0.1, V(s * (innen + 0.18), -b.tief, z), oben + b.tief, 0.3);
            if w.nah {
                w.brett(0.44, EICHE, V(s * (innen + 0.16), oben - 0.75, z), V(s * (innen - 0.45), oben - 0.12, z), 0.15);
                w.brett(0.3, EICHE, V(s * (innen + 0.1), BRUECKE - 0.7, z), V(s * (innen - 0.4), BRUECKE - 0.24, z), 0.14);
            }
        }
        if w.nah {
            // Foot stones keep the wheels off the posts.
            let c = STEIN * w.los.zw(0.95, 1.2);
            w.kranz(0.3, Bruchstein, c, V(s * (innen + 0.1), 0., 0.62), &[(0.29, -0.5), (0.26, 0.2), (0.19, 0.4), (0.07, 0.48), (0., 0.49)], 7);
        }
        // Steps up to the bridge.
        let n = if w.nah { 4 } else { 1 };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let x = s * (halb - 0.95 * t);
            let y = GANG[0] + (BRUECKE - GANG[0]) * (i as f32 + 1.) / (n as f32 + 0.2);
            w.block(0.68, Brett, HOLZ * 0.9, V(x, y - 0.03, -0.92), V(0.95 / n as f32 + 0.05, 0.06, 0.98));
        }
        if w.nah {
            for z in [-0.42, -1.42] {
                w.brett(0.66, EICHE, V(s * (halb + 0.05), GANG[0] - 0.12, z), V(s * (halb - 0.97), BRUECKE - 0.14, z), 0.12);
            }
        }
        laterne(w, bau, V(s * (innen + 0.02), 2.3, RAND - 0.12));
    }
    for z in [0.12, RAND + 0.02] {
        w.block(0.32, Balken, EICHE, V(0., BRUECKE - 0.19, z), V(2. * innen + 0.9, 0.22, 0.24));
        w.block(0.43, Balken, EICHE, V(0., oben, z), V(2. * innen + 1.1, 0.2, 0.22));
    }
    bohlen(w, 0.64, -halb + 0.94, halb - 0.94, BRUECKE, 0.1, false, None);
    // A breastwork of short points, and a painted board on it.
    pfaehle(w, (0.62, 0.7), -innen, innen, BRUECKE + 0.86, -BRUECKE + 0.2);
    schild(w, V(0., BRUECKE + 0.55, 0.3), 0.42, OXID, LEINEN * 0.8);
    // The ridge runs along the bridge.
    let (vorn, hinten) = (0.12 + 0.5, RAND - 0.48);
    let hoch = 1.18 + 0.2 * (b.saat % 3) as f32;
    satteldach(w, -innen - 0.72, innen + 0.72, oben + 0.02, vorn, hinten, hoch, Schindel, GRAUHOLZ * 1.35, [true; 2]);
    if b.saat % 2 == 0 {
        let p = V(-innen - 0.2, oben + hoch - 0.1, (vorn + hinten) * 0.5);
        w.pfahl(0.94, p, 1.5, 0.07);
        burg::wimpel(w, p + Y * 1.45, 1.05, OXID);
    }
    for s in [1., -1.] {
        w.dreh(bau, V(-s * innen, 0.04, 0.04), Y, |w| {
            let h = 2.56;
            let breit = innen - 0.02;
            for i in 0..5 {
                let c = HOLZ * w.los.zw(0.6, 0.92);
                let k = h - 0.05 * ((i * 3) % 4) as f32;
                w.block(0.9, Brett, c, V(s * breit * (i as f32 + 0.5) / 5., k * 0.5, 0.), V(breit / 5. - 0.012, k, 0.09));
            }
            for y in [0.42, h - 0.55] {
                w.block(0.92, Balken, EICHE, V(s * breit * 0.5, y, -0.08), V(breit * 0.97, 0.17, 0.1));
                w.block(0.93, Eisen, METALL, V(s * breit * 0.42, y, 0.055), V(breit * 0.8, 0.09, 0.03));
            }
            w.brett(0.925, EICHE, V(s * 0.08, 0.45, -0.08), V(s * (breit - 0.1), h - 0.6, -0.08), 0.12);
        });
    }
    bau.platz("tor", Z * 1.341, 0.);
}

/// A lookout in the bend of a palisade: trunks round about, a floor, a pointed hat.
fn holzturm(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let r = 1.5;
    let traufe = 4.35 + 0.25 * (b.saat % 3) as f32;
    let n = if w.nah { 34 } else { 12 };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        // Where the walks come in the trunks stay below the boards.
        let offen = b.arme.iter().any(|&t| (a - t + PI).rem_euclid(TAU) - PI < 0.42 && (a - t + PI).rem_euclid(TAU) - PI > -0.42);
        let hoch = if offen { GANG[0] - 0.12 } else { 2.75 + 0.1 * (i as f32 * 2.3).sin() };
        let f = 0.1 + 0.3 * (i as f32 * 0.618).fract();
        rundum(w, X * 0., a, r, |w| {
            let c = PFAHL * w.los.zw(0.66, 1.05);
            let d = TAU * r / n as f32 * 0.54;
            if w.nah {
                w.kranz(f, Balken, c, X * 0., &[(d, -b.tief), (d * 0.95, hoch)], 6);
                w.kranz(f, Balken, HOLZ * 1.4, X * 0., &[(d * 0.95, hoch), (0., hoch + if offen { 0.02 } else { 0.34 })], 6);
            } else {
                for s in [1., -1.] {
                    w.tafel(f, Balken, c, V(0., (hoch - b.tief) * 0.5, s * 0.1), X * (s * d), Y * ((hoch + b.tief) * 0.5));
                }
                if !offen {
                    w.flaeche(f, Balken, HOLZ * 1.4, &[V(-d, hoch, 0.1), V(d, hoch, 0.1), V(0., hoch + 0.34, 0.)]);
                }
            }
        });
    }
    // Two hoops hold them together.
    if w.nah {
        for y in [0.7, 1.62] {
            w.kranz(0.42, Balken, EICHE, Y * y, &[(r + 0.1, 0.), (r + 0.17, 0.02), (r + 0.17, 0.13), (r + 0.1, 0.15)], 20);
        }
        let bretter = 11;
        for i in 0..bretter {
            let x = (i as f32 + 0.5) / bretter as f32 * 2. - 1.;
            let l = (1. - x * x).max(0.02).sqrt() * (r - 0.06);
            let c = HOLZ * w.los.zw(0.66, 1.05);
            w.block(0.44, Brett, c, V(x * r, GANG[0] - 0.035, 0.), V(2. * r / bretter as f32 - 0.012, 0.07, 2. * l));
        }
    } else {
        w.kranz(0.44, Brett, HOLZ * 0.9, Y * (GANG[0] - 0.07), &[(r - 0.1, 0.), (r - 0.1, 0.07), (0., 0.07)], 8);
    }
    for i in 0..6 {
        let d = kreis(TAU * (i as f32 + 0.5) / 6.) * (r - 0.06);
        if w.nah || i % 2 == 0 {
            w.pfahl(0.45, d + Y * (GANG[0] - 0.1), traufe - GANG[0] + 0.1, 0.13);
        }
        if w.nah {
            let e = kreis(TAU * (i as f32 + 1.5) / 6.) * (r - 0.06);
            w.brett(0.46, EICHE, d + Y * (traufe - 0.08), e + Y * (traufe - 0.08), 0.12);
        }
    }
    turm::kegel(w, Y * traufe, r + 0.55, 2. + 0.3 * (b.saat % 2) as f32, Schindel, GRAUHOLZ * 1.35);
    if w.nah {
        dorf::lampe(w, bau, V(0., traufe - 0.75, 0.));
        w.brett(0.94, METALL, V(0., traufe - 0.5, 0.), V(0., traufe, 0.), 0.03);
    } else {
        bau.lichter.push([0., traufe - 0.75, 0.]);
    }
    bau.platz("wache", V(0., GANG[0], 0.), 0.);
}

// Stone

/// A sweeping roof with its ridge along x, open below, boarded at the ends where nothing follows.
#[allow(clippy::too_many_arguments)]
fn satteldach(w: &mut Werk, von: f32, bis: f32, traufe: f32, vorn: f32, hinten: f32, hoch: f32, s: Stoff, c: V, giebel: [bool; 2]) {
    let (first, mx) = ((vorn + hinten) * 0.5, (von + bis) * 0.5);
    let halb = (vorn - hinten) * 0.5;
    let kurve = |t: f32| -hoch * (0.42 * t + 0.58 * (1. - (1. - t) * (1. - t)));
    let l = halb.hypot(hoch) * 1.02;
    for r in [1., -1.] {
        let ort = |g: f32, q: f32, hub: f32| {
            let t = g / l;
            let n = V(0., halb, hoch * (0.42 + 1.16 * (1. - t.min(1.)))).eins();
            V(mx + q * r * (bis - von) * 0.5, traufe + hoch + kurve(t) + n.1 * hub, first + r * (halb * t + n.2 * hub))
        };
        dach::Feld { laenge: l, halb: (bis - von) * 0.5, ort: &ort }.legen(w, s, c, false);
        // From below one sees the boards.
        for (a, b) in [(0.02, 0.5), (0.5, 0.98)] {
            let p = |t: f32, q: f32| ort(t * l, q, -0.05);
            w.flaeche(0.58, Brett, HOLZ * 0.5, &[p(a, 1.), p(b, 1.), p(b, -1.), p(a, -1.)]);
        }
        if w.nah {
            let n = ((bis - von) / 0.8).round() as usize;
            for i in 0..n {
                let q = 2. * (i as f32 + 0.5) / n as f32 - 1.;
                w.brett(0.5, EICHE, ort(0.02, q, -0.12), ort(l * 0.5, q, -0.12), 0.09);
                w.brett(0.5, EICHE, ort(l * 0.5, q, -0.12), ort(l * 0.99, q, -0.12), 0.09);
            }
        }
    }
    w.block(0.49, Balken, EICHE, V(mx, traufe + hoch - 0.17, first), V(bis - von, 0.14, 0.12));
    let n = if w.nah { ((bis - von) / 0.36).round() as usize } else { 1 };
    for i in 0..n {
        let x = |i: usize| von + (bis - von) * i as f32 / n as f32;
        let c = c * w.los.zw(0.85, 1.3);
        w.rund(0.92, s, c, V(x(i), traufe + hoch + 0.02, first), V(x(i + 1), traufe + hoch + 0.035, first), 0.11);
    }
    for (offen, s) in giebel.into_iter().zip([-1f32, 1.]) {
        if !offen {
            continue;
        }
        let x = if s < 0. { von + 0.12 } else { bis - 0.12 };
        let mut p = vec![V(x, traufe - 0.02, first)];
        let rand = |r: f32, t: f32| V(x, traufe + hoch + kurve(t) - 0.03, first + r * halb * t);
        p.extend([0.97, 0.6, 0.3, 0.].map(|t| rand(1., t)));
        p.extend([0.3, 0.6, 0.97].map(|t| rand(-1., t)));
        // Seen from outside the fan runs with the sun or against it.
        if s < 0. {
            p[1..].reverse();
        }
        w.flaeche(0.65, Brett, HOLZ * 0.8, &p);
        p[1..].reverse();
        w.flaeche(0.65, Brett, HOLZ * 0.55, &p);
    }
}
/// Leaves climbing up a wall, thick at the foot and thin at the top. The frame lies on the wall.
pub(crate) fn bewuchs(w: &mut Werk, x: f32, breit: f32, hoch: f32) {
    let n = if w.nah { (breit * hoch * 68.) as usize } else { 5 };
    for i in 0..n {
        let t = ((i as f32 + 0.5) / n as f32).powf(1.25);
        let u = w.los.zw(-1., 1.);
        let q = x + breit * 0.5 * u * (1. - 0.62 * t) + 0.24 * (t * 5. + x).sin();
        let m = V(q, 0.05 + hoch * t * (1. - 0.25 * u * u), w.los.zw(0.03, 0.12));
        let r = if w.nah { w.los.zw(0.055, 0.105) } else { breit * 0.32 };
        let farbe = V(0.2, 0.43, 0.055) * w.los.zw(0.5, 1.35);
        let (a, k) = (w.los.zw(-0.6, 0.6), w.los.zw(-0.05, 0.05));
        let (s, c) = a.sin_cos();
        let d = |u: f32, v: f32, z: f32| m + V(u * c - v * s, u * s + v * c, z) * r;
        if w.nah {
            // Three lobes, the tip mostly downwards, every leaf held a little differently to the light.
            let kipp = w.los.zw(-0.35, 0.45);
            let l = |u: f32, v: f32, z: f32| d(u, -v, z + v * kipp);
            let mut blatt = [l(0., -0.7, 0.1), l(-0.95, -0.4, k * 4.), l(-0.42, 0.08, 0.12), l(0., 1.1, 0.), l(0.42, 0.08, 0.12), l(0.95, -0.4, k * -4.)];
            if (blatt[2] - blatt[0]).kreuz(blatt[3] - blatt[0]).2 < 0. {
                blatt.reverse();
            }
            w.flaeche(0.97 + 0.02 * t, Pflanze, farbe, &blatt);
            continue;
        }
        w.flaeche(0.97 + 0.02 * t, Pflanze, farbe, &[d(0., -1.1, 0.3), d(0.8, 0., k), d(0., 0.95, -0.2), d(-0.8, 0., -k)]);
    }
}
/// A low bush of single leaves: lumpy, ragged at the rim, and no two alike.
fn busch(w: &mut Werk, p: V, r: f32) {
    let n = if w.nah { 120 } else { 9 };
    let (a, b) = (w.los.zw(0., 6.), w.los.zw(0., 6.));
    for i in 0..n {
        let t = i as f32 * 2.399;
        let d = kreis(t);
        let y = (i as f32 + 0.5) / n as f32;
        let q = (1. - y * y).sqrt();
        // Three or four shoots push out further than the rest, and leaves lie at every depth.
        let beule = 1. + 0.2 * (3. * t + a).sin() * q + 0.14 * (5. * y + 2. * t + b).sin();
        let tief = beule * w.los.zw(0.66, 1.08);
        let m = p + d * (r * q * tief) + Y * (r * 0.95 * y * tief + 0.03);
        let farbe = V(0.2, 0.36, 0.06) * w.los.zw(0.6, 1.3) * (0.3 + 0.75 * (tief - 0.5).max(0.) + 0.35 * y);
        let l = if w.nah { r * w.los.zw(0.17, 0.27) } else { r * 0.62 };
        // Every leaf is held its own way, tip outwards and a little down.
        let quer = (Y.kreuz(d) + d * w.los.zw(-0.6, 0.6) + Y * w.los.zw(-0.5, 0.5)).eins();
        let auf = (Y * (q + w.los.zw(-0.5, 0.4)) + d * (0.5 - y * 0.8 + w.los.zw(-0.3, 0.5))).eins();
        let blatt = [m - quer * (l * 0.55), m - auf * (l * 0.8), m + quer * (l * 0.55), m + auf * l];
        w.flaeche(0.96, Pflanze, farbe, &blatt);
    }
}

fn mauer(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let l = b.laenge;
    let h = l * 0.5;
    let gedeckt = b.stufe > 1;
    // Outer and inner face.
    let (va, vi) = (0.58, -0.72);
    let dick = va - vi;
    let mz = (va + vi) * 0.5;
    let teile: &[(f32, f32)] = &if b.pforte { vec![(-h, -PFORTE), (PFORTE, h)] } else { vec![(-h, h)] };
    let bach = b.gewoelbe();
    let unten: Vec<(f32, f32)> = teile.iter().flat_map(|t| ohne(t.0, t.1, bach)).collect();
    for &(u, o) in &unten {
        let (m, d) = ((u + o) * 0.5, o - u);
        w.block(0.05, Bruchstein, SAND * 0.95, V(m, (0.42 - b.tief) * 0.5, mz), V(d, b.tief + 0.42, dick + 0.28));
        for (s, z) in [(1., va), (-1., vi)] {
            // The foot slopes back to the wall.
            let (p, q) = (V(m, 0.42, z + s * 0.14), V(m, 0.66, z));
            let x = X * (s * d * 0.5);
            w.flaeche(0.08, Erde, WERKSTEIN * 0.9, &[p - x, p + x, q + x, q - x]);
        }
    }
    let ganz = [(-h, h)];
    for (j, (u, o)) in [(0.1, 1.), (1., 2.12), (2.12, 2.9)].into_iter().enumerate() {
        let f = 0.12 + 0.1 * j as f32;
        for &(x, y) in if j == 0 || j == 1 && bach.is_some() {
            &unten[..]
        } else if j == 1 {
            teile
        } else {
            &ganz[..]
        } {
            w.block(f, Bruchstein, SAND * if j == 1 { 1.02 } else { 0.98 }, V((x + y) * 0.5, (u + o) * 0.5, mz), V(y - x, o - u, dick));
        }
    }
    if let Some(g) = bach {
        g.mauern(w, va, vi, 2.12);
    }
    if b.pforte {
        for (z, s) in [(va, 1.), (vi, -1.)] {
            w.lokal(Z * z, X * s, |w| {
                for j in if w.nah { 0..5 } else { 0..0 } {
                    for r in [-1., 1.] {
                        let c = steinton(w);
                        quader(w, 0.3, c, V(r * (PFORTE + if j % 2 == 0 { 0.2 } else { 0.14 }), 0.24 + 0.42 * j as f32, 0.), if j % 2 == 0 { 0.4 } else { 0.28 }, 0.4, 0.05);
                    }
                }
                w.block(0.35, Erde, WERKSTEIN, V(0., 2.2, 0.02), V(PFORTE * 2. + 0.6, 0.26, 0.14));
            });
        }
        pforte(w, bau, 2.06, 0.1);
    }
    for (s, z) in [(1., va), (-1., vi)] {
        w.lokal(Z * z, X * s, |w| {
            if !w.nah {
                return;
            }
            for i in 0..(l * 4.2) as i32 {
                let (x, y) = (((i as f32 * 0.7549 + 0.3).fract() - 0.5) * (l - 0.9), 0.82 + (i as f32 * 0.5698).fract() * 1.42);
                if b.pforte && x.abs() < PFORTE + 0.4 || bach.is_some_and(|g| g.bei(s * x, 0.6) && y < g.kampf + g.stich + 0.5) {
                    continue;
                }
                let c = steinton(w);
                let (b, h) = (w.los.zw(0.32, 0.58), w.los.zw(0.2, 0.32));
                quader(w, 0.33, c, V(x, y, 0.), b, h, 0.026);
            }
        });
    }
    // A pilaster of dressed stones on every joint, half of it on either piece.
    for s in [-1., 1.] {
        w.lokal(V(s * h, 0., va), X, |w| {
            let k = if w.nah { 7 } else { 1 };
            for j in 0..k {
                let (u, o) = (2.42 * j as f32 / k as f32, 2.42 * (j + 1) as f32 / k as f32);
                let c = if w.nah { steinton(w) } else { WERKSTEIN * 0.93 };
                let b = if j % 2 == 0 { 0.3 } else { 0.2 };
                w.block(0.34, Erde, c, V(-s * b * 0.5, (u + o) * 0.5, 0.05), V(b, o - u - 0.012, 0.2 - 0.012 * j as f32));
            }
        });
    }
    if b.saat % 4 == 1 && !b.pforte && bach.is_none_or(|g| !g.bei(0., 0.8)) {
        w.lokal(X * 0., X, |w| burg::strebe(w, 0.34, 0., va - 0.01, 2.3));
    }
    // Round arches on corbels carry the breastwork, half ones at both ends.
    let vor = va + 0.18;
    let n = l.round().max(1.) as usize;
    let feld = l / n as f32;
    if w.nah {
        for i in 0..=n * 2 {
            let m = V(-h + i as f32 * feld * 0.5, 0., va);
            let halb = feld * 0.25;
            if i < n * 2 {
                let c = steinton(w);
                w.block(0.35, Erde, c, m + V(halb, 2.44, 0.07), V(0.15, 0.24, 0.22));
                w.tafel(0.36, Bruchstein, SAND, m + V(halb, 2.68, 0.183), X * (halb - 0.169), Y * 0.12);
            }
            for j in if i == 0 {
                0..2
            } else if i == n * 2 {
                2..4
            } else {
                0..4
            } {
                let p = |j: i32| {
                    let (s, c) = (PI * j as f32 / 4.).sin_cos();
                    m + V(if j == 2 { 0. } else { c * 0.17 }, 2.56 + s * 0.17, 0.18)
                };
                let (u, o) = (p(j), p(j + 1));
                w.flaeche(0.36, Bruchstein, SAND, &[u, V(u.0, 2.8, vor), V(o.0, 2.8, vor), o]);
                w.flaeche(0.36, Bruchstein, SAND * 0.5, &[u, o, o - Z * 0.19, u - Z * 0.19]);
            }
        }
    }
    let unten = if w.nah { 2.8 } else { 2.68 };
    let vorn = vor - if w.nah { 0. } else { 0.04 };
    let brust = 3.42;
    w.block(0.4, Bruchstein, SAND, V(0., (unten + brust) * 0.5, (vorn + 0.28) * 0.5), V(l, brust - unten, vorn - 0.28));
    let g = GANG[1];
    bohlen(w, 0.56, -h, h, g, 0.3, false, b.luecke);
    for j in 0..n {
        let x = -h + feld * (j as f32 + 0.5);
        w.block(0.771, Bruchstein, SAND, V(x, brust + 0.3, 0.52), V(feld * 0.56, 0.62, 0.46));
        let c = if w.nah { steinton(w) } else { WERKSTEIN };
        w.block(if gedeckt { 0.78 } else { 1. }, Erde, c, V(x, brust + 0.66, 0.52), V(feld * 0.68, 0.12, 0.6));
        if w.nah {
            let rest = feld * 0.42;
            for (x, b) in [(x + feld * 0.5 - rest * 0.25, rest * 0.5), (x - feld * 0.5 + rest * 0.25, rest * 0.5)] {
                w.block(0.77, Erde, WERKSTEIN * 0.9, V(x, brust + 0.03, 0.52), V(b, 0.07, 0.58));
            }
        }
    }
    if gedeckt {
        hurde(w, b, n, feld);
    }
    // What has gathered at the foot over the years.
    let saat = b.saat;
    if saat % 3 != 1 && !b.pforte && bach.is_none() {
        let (x, breit) = (w.los.zw(-0.22, 0.22) * l, w.los.zw(1.1, 2.3));
        let hoch = w.los.zw(1.3, 2.6);
        w.lokal(Z * (va + 0.02), X, |w| bewuchs(w, x, breit, hoch));
    }
    if saat % 4 == 2 && bach.is_none() {
        let x = w.los.zw(-1.2, 1.2);
        let hoch = w.los.zw(1.2, 2.3);
        w.lokal(Z * (vi - 0.02), -X, |w| bewuchs(w, x, 1.4, hoch));
    }
    if saat % 2 == 0 {
        for i in 0..1 + saat % 3 {
            let (x, r) = (-h * 0.7 + 1.5 * i as f32 + w.los.zw(-0.2, 0.2), w.los.zw(0.34, 0.5));
            if (!b.pforte || x.abs() > 1.2) && bach.is_none_or(|g| !g.bei(x, 0.7)) {
                busch(w, V(x, -0.04, 1.06), r);
            }
        }
    }
    if saat % 5 == 3 && !b.pforte && bach.is_none_or(|g| !g.bei(0., 0.5)) {
        w.lokal(V(0., 2.36, va + 0.02), X, |w| burg::langbanner(w, X * 0., 0.62, 1.5, if saat % 2 == 0 { BLAU } else { OXID }));
    }
    if w.nah {
        for _ in 0..(l * 2.6) as usize {
            let (x, z) = (w.los.zw(0.2 - h, h - 0.2), w.los.zw(va + 0.12, va + 0.17));
            let hoch = w.los.zw(0.12, 0.3);
            if bach.is_some_and(|g| g.bei(x, 0.2)) {
                continue;
            }
            platz::gras(w, V(x, -0.02, z), hoch);
        }
    }
    if saat % 3 == 0 {
        w.pfahl(0.9, V(0.5, g, RAND + 0.09), if gedeckt { 2. } else { 1.7 }, 0.1);
        laterne(w, bau, V(0.5, g + 1.25, RAND + 0.36));
    }
    // The foot of the wall stands out, so everything keeps its distance.
    kram(w, b, saat / 3, 0.22);
    bau.platz("wehrgang", V(0., g, -0.95), 0.);
}

/// Posts on the merlons, shutters or panels between them and one long tiled roof over the walk.
fn hurde(w: &mut Werk, b: &Wehrbau, n: usize, feld: f32) {
    let l = b.laenge;
    let h = l * 0.5;
    let (vorn, hinten, traufe) = (0.55, RAND + 0.09, 5.02);
    let boden = 3.42 + 0.72;
    for j in 0..=n {
        let x = -h + feld * j as f32;
        let x = x.clamp(-h + 0.06, h - 0.06);
        if !w.nah && j % 2 == 1 {
            continue;
        }
        for (z, y) in [(vorn, boden - 0.75), (hinten, GANG[1] + 0.9)] {
            if z == hinten && b.luecke.is_some_and(|g| (x - g).abs() < 0.4) {
                continue;
            }
            w.pfahl(0.44, V(x, y, z), traufe - y, 0.12);
        }
        if w.nah {
            w.brett(0.452, EICHE, V(x, traufe - 0.06, vorn), V(x, traufe - 0.06, hinten), 0.12);
            w.brett(0.453, EICHE, V(x, traufe - 0.5, hinten), V(x + 0.38 * if j == n { -1. } else { 1. }, traufe - 0.08, hinten), 0.09);
        }
    }
    for z in [vorn, hinten] {
        w.block(0.45, Balken, EICHE, V(0., traufe - 0.04, z), V(l, 0.14, 0.13));
    }
    w.block(0.451, Balken, EICHE, V(0., boden, vorn), V(l, 0.1, 0.13));
    for j in 0..n {
        let x = -h + feld * (j as f32 + 0.5);
        let (u, o) = (boden + 0.05, traufe - 0.1);
        let m = V(x, (u + o) * 0.5, vorn);
        match (b.saat / 7 + j as u64) % 3 {
            // Boards, plaster, or an opening with its shutter propped up.
            0 => {
                for s in [1., -1.] {
                    w.tafel(0.6, Brett, HOLZ * 0.82, m + Z * (0.03 * s), X * (s * feld * 0.5), Y * ((o - u) * 0.5));
                }
            }
            1 => {
                for s in [1., -1.] {
                    w.tafel(0.6, Putz, HONIG, m + Z * (0.03 * s), X * (s * feld * 0.5), Y * ((o - u) * 0.5));
                }
                if w.nah {
                    w.balken(0.46, Balken, EICHE, V(x - feld * 0.42, u, vorn + 0.03), V(x + feld * 0.42, o, vorn + 0.03), 0.1, 0.08);
                }
            }
            _ => {
                let b = feld * 0.42;
                w.kasten(0.94, Brett, BLAUHOLZ, V(x, o - 0.12, vorn + 0.24), X * b, V(0., -0.2, 0.2), V(0., 0.017, 0.017));
            }
        }
    }
    let (vorn, hinten) = (vorn + 0.52, hinten - 0.42);
    let ueber = b.frei.map(|f| if f { 0.18 } else { 0. });
    satteldach(w, -h - ueber[0], h + ueber[1], traufe + 0.06, vorn, hinten, 1.12, Ziegel, DACHROT, b.frei);
}

/// A gatehouse with a round turret on either side, a room over the arch and a portcullis.
fn steintor(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let (r, kampf, decke) = (1.4, 2.35, 4.75);
    let (z0, z1) = (-1.52, 0.72);
    let mz = (z0 + z1) * 0.5;
    w.lokal(X * 0., X, |w| burg::torbogen(w, 0.3, r, kampf, 2.3, decke, z0, z1));
    if b.tief > 0.8 {
        for s in [-1., 1.] {
            w.block(0.05, Bruchstein, SAND * 0.9, V(s * 1.86, -(b.tief + 0.7) * 0.5, mz), V(0.9, b.tief - 0.7, z1 - z0 - 0.04));
        }
    }
    w.block(0.31, Erde, WERKSTEIN, V(0., decke + 0.05, mz), V(4.6, 0.14, z1 - z0 + 0.3));
    let schlank = b.saat % 3 != 1;
    for s in [-1., 1.] {
        w.tafel(0.3, Bruchstein, SAND, V(s * 2.3, 1.975, mz), Z * (-(z1 - z0) * 0.5 * s), Y * 2.775);
        // Where the walk of the wall comes in.
        w.lokal(V(s * 2.3, GANG[1], -0.95), Z * -s, |w| burg::bogen(w, X * 0., 0.36, 1.22, true));
        w.lokal(V(s * 2.3, 0., 0.33), X, |w| {
            let r = |y: f32| 0.98 * (1. - 0.022 * y.max(0.)) + 0.14 * (1. - y / 0.8).clamp(0., 1.).powi(2);
            let h = if schlank { 6.15 } else { 5.7 };
            let n = if w.nah { 18 } else { 8 };
            let hoehen = if w.nah { vec![-b.tief, 0.12, 0.4, 0.8, 2.6, 4.4, h] } else { vec![-b.tief, 0.8, h] };
            let profil: Vec<_> = hoehen.iter().map(|&y| (r(y), y)).collect();
            turm::schaft(w, (0.1, 0.36), Bruchstein, SAND, &profil, n);
            turm::buckel(w, 0.37, X * 0., r, 0.6, 5.4, 15);
            w.kranz(0.39, Erde, WERKSTEIN, X * 0., &[(r(h) - 0.02, h - 0.34), (r(h) + 0.1, h - 0.26), (r(h) + 0.13, h - 0.06), (r(h) - 0.1, h)], n);
            w.kranz(0.505, Balken, EICHE, X * 0., &[(r(h) + 0.05, h - 0.05), (r(h) + 0.05, h)], n);
            for y in [2., 4.55] {
                rundum(w, X * 0., s * 0.7, r(y) - 0.01, |w| burg::bogen(w, Y * y, 0.13, 0.6, false));
            }
            turm::kegel(w, Y * h, 1.1, if schlank { 2.7 } else { 2.1 }, Ziegel, DACHROT);
            let p = Y * (h + if schlank { 3. } else { 2.4 });
            w.pfahl(0.963, p, 1.2, 0.06);
            burg::wimpel(w, p + Y * 1.15, 1.1, if s < 0. { OXID } else { BLAU });
        });
    }
    burg::torstube(w, V(0., decke + 0.1, mz), 2.75, 1.9, 2.1);
    dorf::lampe(w, bau, V(-1.72, 2.56, 1.62));
    laterne(w, bau, V(1.72, 2.3, z0 - 0.1));
    // A bench for whoever has the watch, and flowers from somebody with taste.
    dorf::bank(w, V(2.55, 0., z0 - 0.42), 1.3);
    w.lokal(V(-2.35, 0., z0 - 0.4), X, |w| platz::zuber(w, X * 0., true));
    if w.nah {
        let hoch = 2.6 + 0.4 * (b.saat % 3) as f32;
        w.lokal(V(-2.62 + 5.24 * (b.saat % 2) as f32, 0., 1.36), X, |w| bewuchs(w, 0., 0.9, hoch));
    }
    for s in [1., -1.] {
        w.dreh(bau, V(-s * (r - 0.02), 0.04, -0.3), Y, |w| {
            let breit = r - 0.04;
            let m = 6;
            for i in 0..m {
                let x = breit * (i as f32 + 0.5) / m as f32;
                let rand = breit - breit * i as f32 / m as f32;
                // The outer board is the lower one, the pair fills the arch.
                let oben = |x: f32| kampf + ((r - 0.03).powi(2) - x * x).max(0.).sqrt() - 0.06;
                let (a, e) = (oben(rand), oben(rand - breit / m as f32));
                let c = HOLZ * w.los.zw(0.56, 0.84);
                let d = breit / m as f32 * 0.5 - 0.006;
                let q = |k: f32, y: f32, z: f32| V(s * (x + k * d), y, z);
                for z in [0.05f32, -0.05] {
                    let mut p = [q(-1., 0., z), q(1., 0., z), q(1., e, z), q(-1., a, z)];
                    if (z > 0.) != (s > 0.) {
                        p.reverse();
                    }
                    w.flaeche(0.9, Brett, c, &p);
                }
                w.aussen(0.9, Brett, c * 0.7, [q(-1., a, 0.05), q(1., e, 0.05), q(1., e, -0.05), q(-1., a, -0.05)], q(0., 1., 0.));
            }
            w.block(0.9, Brett, HOLZ * 0.5, V(s * (breit - 0.01), kampf * 0.5 + 0.6, 0.), V(0.02, kampf + 1.2, 0.1));
            for y in [0.4, 1.3, 2.2] {
                w.block(0.93, Eisen, METALL, V(s * breit * 0.48, y, 0.), V(breit * 0.92, 0.1, 0.14));
                for i in 0..4 {
                    w.kranz(0.935, Eisen, METALL * 2., V(s * breit * (0.14 + 0.22 * i as f32), y - 0.03, 0.07), &[(0.04, 0.), (0., 0.06)], 4);
                }
            }
        });
    }
    w.dreh(bau, V(0., 0., 0.46), Y, |w| burg::fallgitter(w, 0.93, r - 0.04, kampf, 0.05, 0.));
    bau.platz("tor", Z * 1.341, 0.);
}

/// A round tower in a corner of the wall, no two alike in a village.
fn steinturm(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let kopf = match b.saat % 4 {
        0 => Kopf::Stube(1.55),
        1 => Kopf::Schlicht,
        2 => Kopf::Stube(1.8),
        _ => Kopf::Zinnen,
    };
    let h = match kopf {
        Kopf::Schlicht => 6.5,
        Kopf::Zinnen => 5.75,
        _ => 5.05,
    } + 0.3 * (b.saat / 4 % 3) as f32;
    let t = Turm { r: 1.62, h, kopf, dach: if kopf == Kopf::Zinnen { 2.1 } else { 2.7 + 0.25 * (b.saat / 3 % 3) as f32 }, stoff: Ziegel, farbe: DACHROT };
    if b.tief > 0.8 {
        w.kranz(0.05, Bruchstein, SAND * 0.9, X * 0., &[(1.9, -b.tief), (1.9, -0.7)], if w.nah { 28 } else { 10 });
    }
    t.baue(w);
    for a in b.arme {
        rundum(w, X * 0., a, t.radius(GANG[1] + 0.6) - 0.02, |w| burg::bogen(w, Y * GANG[1], 0.36, 1.25, true));
    }
    // Slits look out between the walls.
    let aussen = b.aussen;
    for (a, y) in [(aussen, 1.7), (aussen + 0.75, 3.5), (aussen - 0.75, 4.3), (aussen, 4.4)] {
        if w.nah || y < 2. {
            rundum(w, X * 0., a, t.radius(y) - 0.01, |w| burg::bogen(w, Y * y, 0.1, 0.62, false));
        }
    }
    let hinten = aussen + PI;
    // The door stands in a straight doorcase on the ground as it is there, a step before it.
    let boden = b.innen[0].clamp(-1.1, 0.5);
    rundum(w, X * 0., hinten, 0., |w| {
        let vorn = t.radius(boden.max(0.)) + 0.05;
        let (hoch, tief) = (boden + 2.28, 0.9);
        w.block(0.3, Bruchstein, SAND, V(0., (hoch - b.tief.max(1.2)) * 0.5, vorn - tief * 0.5), V(1.42, hoch + b.tief.max(1.2), tief));
        w.balken(0.31, Erde, WERKSTEIN, V(0., hoch + 0.1, vorn - 0.42), V(0., hoch + 0.02, vorn + 0.08), 0.12, 1.6);
        burg::bogen(w, V(0., boden + 0.14, vorn), 0.42, 1.35, true);
        w.block(0.29, Erde, WERKSTEIN * 0.9, V(0., boden - 0.33, vorn + 0.2), V(1.3, 0.9, 0.5));
        dorf::lampe(w, bau, V(0.86, 1.95 + boden, vorn + 0.05));
    });
    // `lampe` knows its own frame only.
    if let Some(p) = bau.lichter.last_mut() {
        *p = (kreis(hinten) * (t.radius(0.9) + 0.5) + Y * (1.95 + boden)).ort();
    }
    if b.saat % 5 < 2 {
        rundum(w, X * 0., aussen + 0.3, t.radius(3.) - 0.01, |w| burg::langbanner(w, Y * (h - 0.6), 0.7, 1.9, if b.saat % 5 == 0 { BLAU } else { OXID }));
    }
    if b.saat % 3 == 0 {
        rundum(w, X * 0., aussen - 0.5, t.radius(1.2) - 0.02, |w| bewuchs(w, 0., 1.1, 3.1));
    }
    if w.nah {
        for i in 0..12 {
            let d = kreis(i as f32 * 2.399) * (t.radius(0.) - 0.08);
            let g = w.los.zw(0.12, 0.26);
            platz::gras(w, d - Y * 0.02, g);
        }
    }
    let p = Y * (t.spitze() + 0.75);
    if b.saat % 2 == 0 {
        w.pfahl(0.963, p - Y * 0.4, 1.4, 0.06);
        burg::wimpel(w, p + Y * 0.95, 1.1, if b.saat % 4 == 0 { OXID } else { BLAU });
    }
    bau.platz("wache", V(0., GANG[1], 0.), 0.);
}

/// What lies about where a wall was broken: stones or splintered trunks.
pub fn truemmer(stein: bool, saat: u64) -> Bau {
    modell([4.4, 3.6], Los(saat + 77), |w, _| {
        let n = if w.nah { 26 } else { 4 };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let d = kreis(i as f32 * 2.399) * t.sqrt();
            let p = V(d.0 * 1.9, 0., d.2 * 1.5);
            if stein {
                let c = steinton(w);
                let r = if w.nah { w.los.zw(0.13, 0.34) } else { 0.62 };
                let a = w.los.zw(0., PI);
                let hoch = (1. - t) * if w.nah { 0.45 } else { 0.2 };
                let kipp = r * w.los.zw(-0.3, 0.3);
                w.lokal(p + Y * hoch, kreis(a), |w| {
                    w.kasten(0.5 + 0.5 * (i + 1) as f32 / n as f32, Erde, c, Y * (r * 0.4), V(r, kipp, 0.), V(0., r * 0.6, r * 0.1), Z * (r * 0.8))
                });
            } else if w.nah || i < 4 {
                let a = w.los.zw(-1., 1.);
                let q = V(a.cos(), w.los.zw(0., 0.35), a.sin()) * if w.nah { w.los.zw(0.35, 1.2) } else { 1.2 };
                let c = PFAHL * w.los.zw(0.6, 1.1);
                let dick = if w.nah { w.los.zw(0.06, 0.2) } else { 0.3 };
                w.brett(0.5 + 0.5 * (i + 1) as f32 / n as f32, c, p + Y * 0.1, p + q + Y * 0.12, dick);
            }
        }
    })
}
/// What is left of a rammed gate: split boards, bent iron, a corner of the grating. No stone, for the arch still stands.
pub fn torbruch(viel: bool, saat: u64) -> Bau {
    modell([3.2, 3.2], Los(saat + 31), |w, _| {
        let n = match (viel, w.nah) {
            (true, true) => 17,
            (false, true) => 6,
            (v, _) => 2 + 3 * v as i32,
        };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let d = kreis(i as f32 * 2.399 + 0.4) * t.sqrt();
            // The big pieces lie at the bottom, splinters on top of them.
            let lang = if i % 3 == 0 { w.los.zw(1.1, 1.7) } else { w.los.zw(0.35, 0.95) };
            let a = w.los.zw(-0.9, 0.9) + if i % 4 == 0 { PI * 0.5 } else { 0. };
            let kipp = if i % 3 == 0 { w.los.zw(-0.03, 0.03) } else { w.los.zw(-0.05, 0.2) };
            let x = V(a.sin(), kipp, a.cos()).eins() * (lang * 0.5);
            let quer = x.kreuz(Y).eins();
            let oben = quer.kreuz(x).eins();
            let c = HOLZ * w.los.zw(0.5, 0.86);
            let halb = w.los.zw(0.085, 0.115);
            let m = V(d.0 * 1.05, 0.035 + 0.045 * (i % 3) as f32 + x.1.abs(), d.2 * 1.25);
            w.kasten(0.5, Brett, c, m, quer * halb, oben * 0.026, x);
            if w.nah {
                // Fresh wood shows where it broke.
                for (k, s) in [-0.66f32, 0.02, 0.6].into_iter().enumerate() {
                    let l = w.los.zw(0.1, 0.32);
                    let e = m + x + quer * (halb * s);
                    w.kasten(
                        0.6,
                        Brett,
                        c * 1.45,
                        e + x.eins() * (l * 0.45),
                        quer * (halb * 0.24),
                        oben * (0.02 - 0.004 * k as f32),
                        x.eins() * (l * 0.5) + quer * (halb * 0.12 * s),
                    );
                }
                if i % 5 == 0 {
                    w.kasten(0.7, Eisen, METALL * 1.4, m + oben * 0.034 - x * 0.45, quer * (halb * 1.12), oben * 0.012, x.eins() * 0.05);
                }
            }
        }
        if !viel {
            return;
        }
        // A corner of the grating leans where it fell, bands of iron lie bent beside it.
        let (hoch, quer) = (V(0.18, 0.34, 0.92).eins(), V(0.96, 0.02, -0.2).eins());
        let fuss = V(-0.95, 0.06, -0.2);
        for i in 0..4 {
            let p = fuss + quer * (0.36 * i as f32);
            let l = [1.35, 1.05, 1.5, 0.7][i];
            w.brett(0.7, HOLZ * 0.66, p, p + hoch * l, 0.1);
        }
        for t in [0.3, 0.85] {
            w.brett(0.72, HOLZ * 0.58, fuss + hoch * t - quer * 0.12, fuss + hoch * t + quer * if t < 0.5 { 1.25 } else { 0.8 }, 0.085);
        }
        if w.nah {
            for (o, r) in [(V(0.7, 0.05, 0.75), 0.5f32), (V(0.35, 0.09, -0.95), 2.2)] {
                let mut p = o;
                for i in 0..5 {
                    let u = V((r + i as f32 * 0.16).sin(), 0.05 + 0.05 * i as f32, (r + i as f32 * 0.16).cos());
                    let q = p + u * 0.2;
                    w.balken(0.75, Eisen, METALL * 1.5, p, q, 0.014, 0.09);
                    p = q;
                }
            }
        }
    })
}
/// The ram of four robbers: a trunk along z with an iron nose at +z and ropes to hold it by.
pub fn ramme() -> Bau {
    modell([0.9, 4.6], Los(3), |w, _| {
        w.rund(0.5, Balken, HOLZ * 0.62, Z * -2.2, Z * 2., 0.19);
        let kopf = METALL * 3.;
        for (r, u, o) in [(0.22, 1.72, 2.05), (0.15, 2.05, 2.25)] {
            w.rund(1., Eisen, kopf, Z * u, Z * o, r);
        }
        if w.nah {
            for z in [-0.63, -0.37, 0.77, 1.03] {
                w.rund(0.7, Tuch, STROH, Z * (z - 0.05), Z * (z + 0.05), 0.205);
                for s in [-1., 1.] {
                    w.brett(0.8, STROH * 0.7, V(s * 0.17, 0.05, z), V(s * 0.33, 0.2, z), 0.04);
                }
            }
            for i in 0..5 {
                let a = i as f32 * 1.9;
                let p = V(a.sin() * 0.17, a.cos() * 0.17, -1.4 + 0.7 * i as f32);
                w.brett(0.6, HOLZ * 0.5, p, p + V(a.sin(), a.cos(), 0.3) * 0.13, 0.07);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn alle() -> impl Iterator<Item = Wehrbau> {
        [(Mauer, 0), (Mauer, 1), (Mauer, 2), (Tor, 0), (Tor, 1), (Eckturm, 0), (Eckturm, 1)].into_iter().flat_map(|(t, s)| {
            (0..17).map(move |k| Wehrbau {
                pforte: t == Mauer && k == 12,
                durchlass: (t == Mauer && k > 12).then(|| [[0.2, 1.0, -0.6], [-2.4, 1.2, -0.3], [3.6, 1.1, 0.1], [0., 1.5, -1.]][k as usize - 13]),
                laenge: if t == Mauer { 3. + 0.25 * k as f32 } else { 4.4 },
                ..Wehrbau::neu(t, s, k)
            })
        })
    }
    #[test]
    fn jede_gestalt_ist_heil() {
        for b in alle() {
            let m = b.baue();
            for (lod, nah) in [(&m.nah, true), (&m.fern, false)] {
                assert!(lod.iter().flat_map(|n| &n.folge).any(|&f| f > 0.69), "{b:?}");
                for n in lod {
                    assert!(n.ort.iter().chain(&n.normale).flatten().all(|x| x.is_finite()), "{b:?} {:?}", n.stoff);
                    for e in n.index.as_chunks::<3>().0 {
                        let [p, q, r] = e.map(|i| V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]));
                        let k = (q - p).kreuz(r - p).eins();
                        for &i in e {
                            let v = n.normale[i as usize];
                            assert!(k.punkt(V(v[0], v[1], v[2])) > 0.55, "{b:?} {:?} {nah} {p:?} {q:?} {r:?}", n.stoff);
                        }
                        let f = n.folge[e[0] as usize];
                        assert!(f > 0. && f <= 1. && (f >= 0.72 || !matches!(n.stoff, Ziegel | Schindel)));
                    }
                }
            }
            let zahl = |n: &[Netz]| n.iter().map(|n| n.index.len() / 3).sum::<usize>();
            let (nah, fern) = (zahl(&m.nah), zahl(&m.fern));
            assert!(fern * 4 <= nah && nah < 9600, "{b:?} nah {nah} fern {fern}");
        }
    }
    /// Two neighbours with a bend and a slope between them end in the same line.
    #[test]
    fn nachbarn_schliessen_ohne_luecke() {
        for stufe in 0..3 {
            for (knick, a, b) in [(0.35f32, 0.4, 1.1), (-0.3, 0., -0.7), (1.2, 0.2, 0.2)] {
                let g = (knick * 0.5).tan();
                let links = Wehrbau { gehrung: [0., g], grund: [a, b], laenge: 4.7, ..Wehrbau::neu(Mauer, stufe, 3) }.baue();
                let rechts = Wehrbau { gehrung: [-g, 0.], grund: [b, 0.3], laenge: 5.3, ..Wehrbau::neu(Mauer, stufe, 4) }.baue();
                // The edge of the boards lies on the joint of both.
                let kante = |m: &Bau, l: f32, s: f32, dreh: f32, g: f32| -> Vec<V> {
                    let mut v: Vec<V> = m
                        .fern
                        .iter()
                        .filter(|n| n.stoff == Brett)
                        .flat_map(|n| &n.ort)
                        .filter(|p| (p[0] - s * l * 0.5 - p[2] * g).abs() < 0.01)
                        .map(|p| {
                            let (x, z) = (p[0] - s * l * 0.5, p[2]);
                            V(x * dreh.cos() + z * dreh.sin(), p[1], -x * dreh.sin() + z * dreh.cos())
                        })
                        .collect();
                    v.sort_by(|a, b| (a.1, a.2).partial_cmp(&(b.1, b.2)).unwrap());
                    v
                };
                let (u, v) = (kante(&links, 4.7, 1., 0., g), kante(&rechts, 5.3, -1., knick, -g));
                assert!(!u.is_empty() && !v.is_empty(), "Stufe {stufe} {knick}");
                for p in &u {
                    assert!(v.iter().any(|q| (*p - *q).lang() < 0.03), "Stufe {stufe} Knick {knick}: {p:?} {:?}", v.first());
                }
            }
        }
    }
    #[test]
    fn durch_das_tor_passt_ein_wagen() {
        for stufe in 0..2 {
            for saat in 0..6 {
                let m = Wehrbau::neu(Tor, stufe, saat).baue();
                for n in m.nah.iter().chain(&m.fern) {
                    for e in n.index.as_chunks::<3>().0 {
                        let p = e.map(|i| n.ort[i as usize]);
                        assert!(p.iter().all(|v| v[0] > 1.13) || p.iter().all(|v| v[0] < -1.13) || p.iter().all(|v| v[1] > 2.05), "{stufe} {saat} {p:?}");
                    }
                }
                assert_eq!(m.dreht.len(), 2 + stufe as usize);
                // Shut leaves meet in the middle.
                for (d, s) in m.dreht.iter().zip([1f32, -1.]) {
                    let weit = d.netz.iter().flat_map(|n| &n.ort).map(|p| (d.ort[0] + p[0]) * s).fold(f32::MIN, f32::max);
                    assert!((-0.05..0.02).contains(&weit), "{stufe} {weit}");
                }
            }
        }
    }
}
