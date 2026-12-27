//! Palisade, town wall, gates and corner towers. Each piece is built straight and level
//! and then bent into its place in the ring, so that neighbours meet without a gap.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, Kopf, SAND, Turm, WERKSTEIN, quader, rundum, steinton};

mod beiwerk;
mod bruch;
mod holz;
pub(crate) use beiwerk::bewuchs;
use beiwerk::*;
pub use bruch::{hiebe, ramme, torbruch, truemmer};
use holz::*;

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
    /// Ends that lie inside a corner tower.
    pub turm: [bool; 2],
    /// Ends where rock or water takes over from the wall.
    pub auslauf: [Option<Auslauf>; 2],
    /// Where the walks enter a tower, as angles.
    pub arme: [f32; 2],
    /// How steeply each of these walks leaves the tower.
    pub neige: [f32; 2],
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
    /// The same on the outer side, where the bank of a palisade runs down into the meadow.
    pub vorn: [f32; 5],
}
/// What lies beyond the last piece, along its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Auslauf {
    /// The ground from the end outwards, every `SCHRITT` metres, measured from the foot of the end.
    pub grund: [f32; 5],
    /// How high the water stands there. Without it that is rock.
    pub wasser: Option<f32>,
    /// So far there is room for it.
    pub weit: f32,
}
impl Auslauf {
    pub const SCHRITT: f32 = 0.85;
    fn boden(&self, x: f32) -> f32 {
        let k = (x / Self::SCHRITT).clamp(0., 3.999);
        let (i, t) = (k as usize, k.fract());
        self.grund[i] * (1. - t) + self.grund[i + 1] * t
    }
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
            turm: [false; 2],
            auslauf: [None; 2],
            arme: [PI * 0.5, -PI * 0.5],
            neige: [0.; 2],
            aussen: 0.,
            tief: 0.8,
            luecke: None,
            durchlass: None,
            innen: [0.; 2],
            vorn: [0.; 5],
        }
    }
    /// The ground on the village side, measured from the foot of this piece.
    fn boden(&self, x: f32) -> f32 {
        let t = (x / self.laenge + 0.5).clamp(0., 1.);
        self.innen[0] + (self.innen[1] - self.innen[0]) * t
    }
    /// The ground on the outer side, measured from the line between both ends.
    fn boden_vorn(&self, x: f32) -> f32 {
        let t = (x / self.laenge + 0.5).clamp(0., 1.);
        let i = ((t * 4.) as usize).min(3);
        let s = t * 4. - i as f32;
        self.vorn[i] * (1. - s) + self.vorn[i + 1] * s - self.grund[0] * (1. - t) - self.grund[1] * t
    }
    /// From where to where one walks: at a tower the boards end at its wall and do not run past it into the air.
    fn bretter(&self) -> (f32, f32) {
        let h = self.laenge * 0.5;
        // Bending pushes the inner edge along by the mitre.
        let ab = |k: usize| if self.turm[k] { 0.74 } else { 0. };
        let schub = |k: usize| if self.turm[k] { -RAND * self.gehrung[k] } else { 0. };
        (-h + ab(0) + schub(0), h - ab(1) + schub(1))
    }
    /// The arch over the brook, or as much of it as lies in this piece.
    fn gewoelbe(&self) -> Option<Gewoelbe> {
        let [mut m, mut halb, y] = self.durchlass?;
        let l = self.laenge * 0.5;
        // Two pieces that share the water stand on a pier between them, each with an arch of its own.
        // One that has only a splash of it leaves it to the other, and over a narrow brook on the joint one arch spans both.
        const PFEILER: f32 = 0.27;
        for s in [-1f32, 1.] {
            let ganz = halb * 2.;
            let ueber = m * s + halb - l;
            if ueber <= -PFEILER {
                continue;
            }
            let hier = (ganz - ueber - PFEILER).min(l * 2. - PFEILER);
            if hier < 0.55 && ueber - PFEILER < 0.55 {
                continue;
            }
            if hier < 0.55 {
                return None;
            }
            m = s * (l - PFEILER - hier * 0.5);
            halb = hier * 0.5;
        }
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
    /// Pegs, a red rag on every other one: here it is going to stand.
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
                if tore || (k as u64 + self.saat) % 2 == 1 {
                    continue;
                }
                // No cord from peg to peg: until the wall stands people go through here every day.
                let q = if k > 0 { linie[k - 1] } else { linie[1] };
                let (o, d) = (*p + schief + Y * (h - 0.03), (q - *p).eins());
                for s in [1., -1.] {
                    let v = [o, o + d * 0.03 - Y * 0.22, o + d * 0.17 - Y * 0.19, o + d * 0.2 - Y * 0.02];
                    let v = if s > 0. { v } else { [v[3], v[2], v[1], v[0]] };
                    w.flaeche(0., Tuch, V(0.85, 0.12, 0.08), &v);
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

/// The doors from the walk into a tower: half their width, and how high the arch springs.
pub const TURMTUER: (f32, f32) = (0.36, 1.25);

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
            // While the wall grows one looks onto it from above.
            w.flaeche(0.13, Bruchstein, SAND, &[V(a, hoch, va), V(b, hoch, va), V(b, hoch, vi), V(a, hoch, vi)]);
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
        let feld = dach::Feld { laenge: l, halb: (bis - von) * 0.5, ort: &ort };
        feld.legen(w, s, c, false);
        if !w.nah {
            // Where the next roof goes on, a strip below the tiles tells the snow that this is no edge to roll over.
            let n = feld.reihen(dach::sorte(s).reihe);
            for (_, q) in giebel.iter().zip([-r, r]).filter(|g| !g.0) {
                for i in (0..n).step_by(((n + 2) / 3).max(1) as usize) {
                    let (a, b) = (i as f32, (i + ((n + 2) / 3).max(1)).min(n) as f32);
                    let p = |t: f32, q: f32| ort(t * l / n as f32, q, -0.03);
                    let ecken = [p(a, q), p(b, q), p(b, q * 0.97), p(a, q * 0.97)];
                    w.aussen(0.805, s, c * 0.4, ecken, V(mx, traufe - 3., first));
                }
            }
        }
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
            let mut liegt: Vec<[f32; 4]> = vec![];
            for i in 0..(l * 4.2) as i32 {
                let (x, y) = (((i as f32 * 0.7549 + 0.3).fract() - 0.5) * (l - 0.9), 0.82 + (i as f32 * 0.5698).fract() * 1.42);
                if b.pforte && x.abs() < PFORTE + 0.4 || bach.is_some_and(|g| g.bei(s * x, 0.6) && y < g.kampf + g.stich + 0.5) {
                    continue;
                }
                let c = steinton(w);
                let (b, h) = (w.los.zw(0.32, 0.58), w.los.zw(0.2, 0.32));
                // One stone never lies on another.
                if liegt.iter().any(|q| (q[0] - x).abs() < (q[2] + b) * 0.5 + 0.03 && (q[1] - y).abs() < (q[3] + h) * 0.5 + 0.03) {
                    continue;
                }
                liegt.push([x, y, b, h]);
                quader(w, 0.33, c, V(x, y, 0.), b, h, 0.026);
            }
        });
    }
    // A pilaster of dressed stones on every joint, half of it on either piece, so that the courses need not meet.
    for (_, s) in b.turm.into_iter().zip([-1., 1.]).filter(|e| !e.0) {
        for (z, r, hoch) in [(va, 1., 2.42), (vi, -1., 2.88)] {
            w.lokal(V(s * h, 0., z), X * r, |w| {
                let k = if w.nah { 7 } else { 1 };
                for j in 0..k {
                    let (u, o) = (hoch * j as f32 / k as f32, hoch * (j + 1) as f32 / k as f32);
                    let c = if w.nah { steinton(w) } else { WERKSTEIN * 0.93 };
                    let b = if j % 2 == 0 { 0.3 } else { 0.2 };
                    // Inside only as proud as the wall is rough: people walk along there.
                    let vor = if r > 0. { 0.2 - 0.012 * j as f32 } else { 0.12 };
                    w.block(0.34, Erde, c, V(-s * r * b * 0.5, (u + o) * 0.5, vor * 0.5 - 0.05), V(b, o - u - 0.012, vor));
                }
            });
        }
    }
    for (k, s) in [-1f32, 1.].into_iter().enumerate() {
        if let Some(a) = &b.auslauf[k] {
            steinzunge(w, a, s, h, b.tief);
        }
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
    let gang = b.bretter();
    bohlen(w, 0.56, gang, g, 0.3, false, !gedeckt, b.luecke);
    quergelaender(w, 0.59, b, g, 0.3);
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
    // By the seed, not by lot: near and far have to agree, for the far one throws the shadow.
    let x = ((saat * 7 % 11) as f32 * 0.1 - 0.5) * 0.4 * l;
    kram(w, b, x, saat / 3, 0.22);
    bau.platz("wehrgang", V(0., g, -0.95), 0.);
}

/// Where the wall ends at rock or water: three steps down, each lower than the last, until the rock is higher or the water deep.
fn steinzunge(w: &mut Werk, a: &Auslauf, s: f32, h: f32, tief: f32) {
    const STUFE: f32 = 1.08;
    let (va, vi) = (0.46, -0.6);
    for (i, hoch) in [2.25, 1.5, 0.75].into_iter().enumerate() {
        let (u, o) = (STUFE * i as f32, STUFE * (i + 1) as f32);
        if o > a.weit + 0.1 {
            break;
        }
        let boden = a.boden(u).max(a.boden(o));
        let fuss = a.boden(u).min(a.boden(o)).min(-tief) - 0.5;
        let y = a.wasser.map_or(boden + hoch, |y| y + 0.15 + hoch * 0.85).min(2.85 - 0.3 * i as f32);
        if y < boden + 0.1 {
            break;
        }
        // Turned with `s`, so that the first stone always lies towards the wall.
        let x = |x: f32| s * (h + x);
        w.block(0.33 - 0.02 * i as f32, Bruchstein, SAND * 0.97, V(x((u + o) * 0.5), (y + fuss) * 0.5, (va + vi) * 0.5), V(o - u, y - fuss, va - vi));
        let n = if w.nah { 2 } else { 1 };
        for j in 0..n {
            let b = (o - u + 0.08) / n as f32;
            let c = if w.nah { steinton(w) } else { WERKSTEIN * 0.94 };
            w.block(0.345, Erde, c, V(x(u + b * (j as f32 + 0.5)), y + 0.05, (va + vi) * 0.5), V(b - 0.012, 0.14, va - vi + 0.14));
        }
        if w.nah {
            // Dressed corners at the head of every step.
            for j in 0..((y - boden.max(a.wasser.unwrap_or(-9.))) / 0.34) as usize {
                for z in [va - 0.12, vi + 0.12] {
                    let c = steinton(w);
                    let lang = if j % 2 == 0 { 0.34 } else { 0.22 };
                    w.block(0.342, Erde, c, V(x(o - lang * 0.5 + 0.03), y - 0.19 - 0.34 * j as f32, z), V(lang, 0.32, 0.3));
                }
            }
        }
    }
    if a.wasser.is_none() {
        // What fell from the rock has been thrown into the last gap.
        for i in 0..if w.nah { 9 } else { 3 } {
            let t = i as f32 * 0.618;
            let x = 0.5 + (a.weit.min(3.4) - 0.3) * (i as f32 + 0.5) / if w.nah { 9. } else { 3. };
            let z = if i % 2 == 0 { va } else { vi } + if i % 2 == 0 { 1. } else { -1. } * (0.12 + 0.3 * t.fract());
            let r = if w.nah { w.los.zw(0.2, 0.42) } else { 0.45 };
            let c = STEIN * w.los.zw(0.8, 1.15);
            brocken(w, 0.5, c, V(s * (h + x), a.boden(x) - 0.08, z), r);
        }
    }
}

/// Posts on the merlons, shutters or panels between them and one long tiled roof over the walk.
fn hurde(w: &mut Werk, b: &Wehrbau, n: usize, feld: f32) {
    let l = b.laenge;
    let h = l * 0.5;
    let (vorn, hinten, traufe) = (0.55, RAND + 0.09, 5.02);
    let boden = 3.42 + 0.72;
    let gang = b.bretter();
    for j in 0..=n {
        let x = -h + feld * j as f32;
        let x = x.clamp(-h + 0.06, h - 0.06);
        if !w.nah && j % 2 == 1 {
            continue;
        }
        // Behind they stand on the beams of the walk and carry its rail as well.
        for (z, y) in [(vorn, boden - 0.75), (hinten, GANG[1] - 0.1)] {
            if z == hinten && (b.luecke.is_some_and(|g| (x - g).abs() < 0.4) || x < gang.0 || x > gang.1) {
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
        let r = t.radius(GANG[1] + 0.6) - 0.02;
        rundum(w, X * 0., a, r, |w| {
            // The flat doorcase needs something behind it where the wall curves away.
            w.block(0.3, Bruchstein, SAND, V(0., GANG[1] + 0.86, -0.2), V(1.24, 1.92, 0.42));
            burg::bogen(w, Y * GANG[1], TURMTUER.0, TURMTUER.1, true);
        });
        bau.platz("turmtuer", kreis(a) * r + Y * GANG[1], a);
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

#[cfg(test)]
mod tests {
    use super::*;
    fn alle() -> impl Iterator<Item = Wehrbau> {
        [(Mauer, 0), (Mauer, 1), (Mauer, 2), (Tor, 0), (Tor, 1), (Eckturm, 0), (Eckturm, 1)].into_iter().flat_map(|(t, s)| {
            (0..17).map(move |k| Wehrbau {
                pforte: t == Mauer && k == 12,
                durchlass: (t == Mauer && k > 12).then(|| [[0.2, 1.0, -0.6], [-2.4, 1.2, -0.3], [3.6, 1.1, 0.1], [0., 1.5, -1.]][k as usize - 13]),
                laenge: if t == Mauer { 3. + 0.25 * k as f32 } else { 4.4 },
                turm: [t == Mauer && k % 5 == 1, false],
                // One end in the lake, one up a rock.
                auslauf: [
                    None,
                    (t == Mauer && k % 4 == 2).then(|| Auslauf {
                        grund: std::array::from_fn(|i| if k > 8 { 0.5 } else { -0.4 } * i as f32),
                        wasser: (k < 8).then_some(-0.6),
                        weit: 3.,
                    }),
                ],
                vorn: [-0.4, -0.9, -0.2, 0., 0.3],
                neige: [-0.12, 0.2],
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
    #[test]
    fn beile_hinterlassen_spuren() {
        for n in 8..22 {
            let zahl = |s: usize| hiebe(n, s).nah.iter().map(|n| n.index.len()).sum::<usize>();
            let v = [0, 1, 2, 3, 4].map(zahl);
            assert!(v[0] > 0 && v[..4].is_sorted() && v[4] > 0, "{n}: {v:?}");
            assert!(hiebe(n, 3).nah.iter().flat_map(|n| n.ort.iter().chain(&n.normale)).flatten().all(|x| x.is_finite()));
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
