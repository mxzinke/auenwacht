//! Corner turrets, and how a roof makes room for one: it ends at the wall of the turret on all sides,
//! and lead closes the joint.
use super::*;
use dach::Dach;
use std::f32::consts::TAU;

/// Where a turret goes through a roof. The corner of the house lies on the same side of the middle as the turret itself.
#[derive(Clone, Copy)]
pub struct Durchlass {
    /// Its middle on the ground, the corner radius of its room and how many sides that has.
    pub m: V,
    pub r: f32,
    pub n: usize,
}
/// A roof in the frame of its house.
#[derive(Clone, Copy)]
pub struct Decke<'a> {
    pub form: &'a Dach,
    /// Across the ridge.
    pub achse: V,
    /// Its middle on the ground.
    pub um: V,
}
impl Decke<'_> {
    /// Top of the tiles above this place, or where they would be beside the roof.
    fn oben(&self, p: V) -> f32 {
        let p = p - self.um;
        self.form.haut(p.punkt(self.achse), p.punkt(self.achse.kreuz(Y)))
    }
    /// The four edges of the roof, for `teile`.
    fn kanten(&self) -> [[f32; 3]; 4] {
        let [quer, laengs] = self.form.reicht();
        let (a, b) = (self.achse, self.achse.kreuz(Y));
        [(a, quer), (-a, quer), (b, laengs), (-b, laengs)].map(|(u, weit)| [u.0, u.2, weit + u.punkt(self.um)])
    }
}
/// How far what remains of the roof reaches into the wall of the turret.
const TIEF: f32 = 0.04;

impl Durchlass {
    /// The plan of its walls, a bay in the middle of each side.
    fn rand(&self, r: f32) -> Vec<V> {
        (0..self.n).map(|i| self.m + kreis(TAU * (i as f32 + 0.5) / self.n as f32) * r).collect()
    }
    /// The corner beyond it, before each of its two outer sides.
    fn davor(&self) -> [Vec<[f32; 3]>; 2] {
        let h = self.r * (TAU / 2. / self.n as f32).sin();
        let (x, z) = (self.m.0.signum(), self.m.2.signum());
        [(0., h), (h, 0.)].map(|(a, b)| vec![[-x, 0., a - self.m.0.abs()], [0., -z, b - self.m.2.abs()]])
    }
    /// The level of its eaves: with `weit` they just clear the slope of the roof behind it.
    pub fn traufe(&self, decke: Decke, weit: f32) -> f32 {
        let rand = (0..16).map(|i| self.m + kreis(TAU * i as f32 / 16.) * weit);
        rand.filter(|p| decke.kanten().iter().all(|[a, b, c]| p.0 * a + p.2 * b <= *c)).map(|p| decke.oben(p)).fold(0., f32::max) + 0.17
    }
}

/// A corner of a face while it is being cut.
#[derive(Clone, Copy)]
struct Ecke([f32; 12]);
/// Splits a convex face at the line where `p.x * a + p.z * b = c`: what lies below and what lies above.
fn teile(p: &[Ecke], [a, b, c]: [f32; 3]) -> [Vec<Ecke>; 2] {
    let d = |e: &Ecke| e.0[0] * a + e.0[2] * b - c;
    let mut aus = [vec![], vec![]];
    for (i, e) in p.iter().enumerate() {
        let f = &p[(i + 1) % p.len()];
        let (u, v) = (d(e), d(f));
        aus[(u > 0.) as usize].push(*e);
        if (u > 0.) != (v > 0.) {
            let t = u / (u - v);
            let m = Ecke(std::array::from_fn(|k| e.0[k] + (f.0[k] - e.0[k]) * t));
            aus.iter_mut().for_each(|x| x.push(m));
        }
    }
    aus
}
/// What is left of a convex face without a convex piece, given as the lines that bound it.
fn ohne(p: Vec<Ecke>, stueck: &[[f32; 3]]) -> Vec<Vec<Ecke>> {
    let (mut innen, mut aussen) = (p.clone(), vec![]);
    for &l in stueck {
        let [drin, vor] = teile(&innen, l);
        innen = drin;
        aussen.push(vor);
    }
    if innen.is_empty() { vec![p] } else { aussen }
}
/// Takes away what `bauen` lays where the turret stands, and the corner of the roof beyond it, that would hang in the air.
pub fn mit_durchlass(w: &mut Werk, d: Option<Durchlass>, bauen: impl FnOnce(&mut Werk)) {
    let vorher: Vec<_> = w.netze.iter().map(|n| (n.ort.len(), n.index.len())).collect();
    bauen(w);
    let Some(d) = d else { return };
    let ecken = d.rand(d.r - TIEF);
    let wand = (0..d.n).map(|i| {
        let (p, q) = (ecken[i], ecken[(i + 1) % d.n]);
        let aus = V(q.2 - p.2, 0., p.0 - q.0);
        let aus = if aus.punkt(p - d.m) < 0. { -aus } else { aus };
        [aus.0, aus.2, aus.punkt(p)]
    });
    let [a, b] = d.davor();
    let stuecke = [a, b, wand.collect()];
    for (i, n) in w.netze.iter_mut().enumerate() {
        let (ab, von) = vorher.get(i).copied().unwrap_or_default();
        let (neu, alt) = (n.index.split_off(von), n.clone());
        let mut platz = std::collections::HashMap::new();
        (n.ort.truncate(ab), n.normale.truncate(ab), n.uv.truncate(ab), n.farbe.truncate(ab), n.folge.truncate(ab));
        for e in neu.as_chunks::<3>().0 {
            let ganz = e.map(|i| {
                let i = i as usize;
                let ([x, y, z], [a, b, c], [u, v], f) = (alt.ort[i], alt.normale[i], alt.uv[i], alt.farbe[i]);
                Ecke([x, y, z, a, b, c, u, v, f[0], f[1], f[2], f[3]])
            });
            let mut rest = vec![ganz.to_vec()];
            // Most of the roof lies beyond one of the lines as a whole.
            let trifft = |l: &&Vec<[f32; 3]>| !l.iter().any(|[a, b, c]| ganz.iter().all(|e| e.0[0] * a + e.0[2] * b > *c));
            for linien in stuecke.iter().filter(trifft) {
                rest = rest.into_iter().flat_map(|p| ohne(p, linien)).filter(|p| p.len() > 2).collect();
            }
            if let [p] = &rest[..]
                && p.len() == 3
                && p.iter().zip(&ganz).all(|(a, b)| a.0[..3] == b.0[..3])
            {
                for &i in e {
                    let k = *platz.entry(i).or_insert_with(|| {
                        let j = i as usize;
                        n.ort.push(alt.ort[j]);
                        n.normale.push(alt.normale[j]);
                        n.uv.push(alt.uv[j]);
                        n.farbe.push(alt.farbe[j]);
                        n.folge.push(alt.folge[j]);
                        n.ort.len() as u32 - 1
                    });
                    n.index.push(k);
                }
                continue;
            }
            for p in rest {
                let v = |i: usize| V(p[i].0[0], p[i].0[1], p[i].0[2]);
                let start = n.ort.len() as u32;
                let ganz: Vec<_> = (2..p.len()).filter(|&j| (v(j - 1) - v(0)).kreuz(v(j) - v(0)).lang() > 2e-5).collect();
                if ganz.is_empty() {
                    continue;
                }
                for q in &p {
                    let q = q.0;
                    n.ort.push([q[0], q[1], q[2]]);
                    n.normale.push(V(q[3], q[4], q[5]).eins().ort());
                    n.uv.push([q[6], q[7]]);
                    n.farbe.push([q[8], q[9], q[10], q[11]]);
                    n.folge.push(alt.folge[e[0] as usize]);
                }
                n.index.extend(ganz.into_iter().flat_map(|j| [start, start + j as u32 - 1, start + j as u32]));
            }
        }
    }
}

/// The lead comes after the tiles. By this the snow knows it, see `schnee`.
pub const BLEIZEIT: f32 = 0.913;
/// Closes the joint between a roof and a turret: up the wall and out over the tiles. `rand` is its plan, turning like
/// `kreis`, `m` its middle, `vor` how far posts stick out of the wall, and in `weg` there is no roof, see `ohne`.
pub fn bleikragen(w: &mut Werk, decke: Decke, m: V, rand: &[V], vor: f32, weg: &[Vec<[f32; 3]>]) {
    let teile_je = if w.nah { 2 } else { 1 };
    let aus = |p: V, um: f32| p + (p - m) * (um / (p - m).lang());
    let zug = |p: V| {
        let y = |q: V, hub: f32| q + Y * (decke.oben(q) - q.1 + hub);
        [y(p, 0.17), y(aus(p, vor), 0.15), y(aus(p, vor + 0.02), 0.09), y(aus(p, vor + 0.17), 0.06)]
    };
    for i in 0..rand.len() {
        let (a, b) = (rand[i], rand[(i + 1) % rand.len()]);
        for k in 0..teile_je {
            let t = |k: usize| zug(a + (b - a) * (k as f32 / teile_je as f32));
            let (p, q) = (t(k), t(k + 1));
            let ton = BLEI * w.los.zw(0.9, 1.1);
            for j in if w.nah { 0..3 } else { 1..3 } {
                // It ends with the tiles, at the eaves and at the verge.
                let mut blech = [p[j], p[j + 1], q[j + 1], q[j]].map(|v| Ecke([v.0, v.1, v.2, 0., 0., 0., 0., 0., 0., 0., 0., 0.])).to_vec();
                for l in decke.kanten() {
                    blech = teile(&blech, l)[0].clone();
                }
                let bleche = weg.iter().fold(vec![blech], |b, stueck| b.into_iter().flat_map(|p| ohne(p, stueck)).collect());
                for blech in bleche.iter().filter(|b| b.len() > 2) {
                    let ecken: Vec<_> = blech.iter().map(|e| V(e.0[0], e.0[1], e.0[2])).collect();
                    w.flaeche(BLEIZEIT, Eisen, ton * [1.1, 0.8, 1.][j], &ecken);
                }
            }
        }
    }
}

/// A turret that hangs on the corner of the upper floor, on a cup of dressed stone from `y` on. Its upper room begins at
/// `mitte`, right under the eaves of the house. Only for a roof laid in `mit_durchlass`.
pub fn erker(w: &mut Werk, d: Durchlass, decke: Decke, y: f32, mitte: f32, spitz: f32, c: V) {
    const RAND: f32 = 0.22;
    haengend(w, d, y, mitte, d.traufe(decke, d.r + RAND), RAND, spitz, c);
    d.verwahre(w, decke);
}
#[allow(clippy::too_many_arguments)]
fn haengend(w: &mut Werk, d: Durchlass, y: f32, mitte: f32, oben: f32, dachrand: f32, spitz: f32, c: V) {
    let (m, r) = (d.m, d.r - 0.04);
    let n = if w.nah { 16 } else { 8 };
    w.kranz(
        0.35,
        Bruchstein,
        STEIN * 1.35,
        m,
        &[(0., y - 1.25), (r * 0.42, y - 1.05), (r * 0.5, y - 0.8), (r * 0.72, y - 0.72), (r * 0.78, y - 0.42), (r + 0.02, y - 0.3), (r + 0.02, y)],
        n,
    );
    turm::stube(w, m + Y * (y - 0.03), r, mitte - y + 0.03, d.n, 2, EICHE * 1.1, haus::HONIG);
    turm::stube(w, m + Y * mitte, r + 0.04, oben - mitte, d.n, 1, EICHE * 1.1, haus::HONIG);
    if !w.nah {
        // Something for the roof to stand on before the walls are plastered.
        w.pfahl(0.47, m + Y * y, oben - y + 0.3, 0.3);
    }
    turm::kegel(w, m + Y * oben, d.r + dachrand, spitz, Ziegel, c);
}
/// A round stair turret: stone up to the eaves of the house, a timber room, a cone of tiles.
#[allow(clippy::too_many_arguments)]
pub fn treppenturm(w: &mut Werk, d: Durchlass, stein: f32, oben: f32, dachrand: f32, spitz: f32, (s, c): (Stoff, V), putz: V) {
    let (m, r) = (d.m, d.r - 0.13);
    let n = if w.nah { 18 } else { 9 };
    turm::mantel(w, (0.09, 0.3), Bruchstein, STEIN, m, &[(r + 0.1, -0.8), (r + 0.1, 0.4), (r, 0.52), (r, stein * 0.6), (r, stein)], n);
    if w.nah {
        // Slits follow the winding stair.
        for i in 0..2 {
            turm::rundum(w, m + Y * (1.05 + i as f32 * 0.8), 0.95 - i as f32 * 0.85, r - 0.02, |w| {
                // Hewn stones of different length round it, in the tone of the wall.
                for (y, breit, hoch, ton) in [(-0.09, 0.42, 0.12, 1.08), (0.49, 0.36, 0.14, 1.14)] {
                    w.block(0.34, Bruchstein, STEIN * ton, Y * y, V(breit, hoch, 0.13));
                }
                for (x, y, hoch, breit) in [(-0.13, 0.1, 0.26, 0.13), (-0.115, 0.325, 0.19, 0.1), (0.115, 0.07, 0.2, 0.1), (0.13, 0.295, 0.25, 0.13)] {
                    w.block(0.34, Bruchstein, STEIN * (1. + 0.5 * y), V(x, y, 0.), V(breit, hoch, 0.1));
                }
                w.tafel(0.936, Glas, FENSTER, V(0., 0.2, 0.03), X * 0.075, Y * 0.22);
            });
        }
    }
    w.kranz(0.36, Bruchstein, STEIN * 1.35, m, &[(r - 0.05, stein - 0.34), (r + 0.09, stein - 0.18), (r + 0.09, stein), (r - 0.05, stein)], n);
    turm::stube(w, m + Y * stein, d.r, oben - stein, d.n, 1, EICHE * 1.1, putz);
    if !w.nah {
        // Something for the roof to stand on before the walls are plastered.
        w.pfahl(0.47, m, oben + 0.3, 0.3);
    }
    turm::kegel(w, m + Y * oben, d.r + dachrand, spitz, s, c);
}
impl Durchlass {
    /// The lead round it.
    pub fn verwahre(&self, w: &mut Werk, decke: Decke) {
        bleikragen(w, decke, self.m, &self.rand(self.r), 0.07, &self.davor());
    }
}
