//! The very first camp, before there is a castle: tents of coarse linen, the wagon that brought everybody, and split wood by the fire.
//! The cloth of a tent is a mesh of its own. Where its flaps are hinged and how it lies once it has come down stands in its corners,
//! godot/shader/zelt.gdshader does the rest.
use super::*;
use std::f32::consts::{PI, TAU};

/// The linen of one tent, near or far. Counterclockwise seen from outside, both sides are painted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Zelttuch {
    pub ort: Vec<[f32; 3]>,
    pub normale: Vec<[f32; 3]>,
    /// Metres along the hem, and up from it.
    pub uv: Vec<[f32; 2]>,
    /// How far the wind gets hold of it, and how little light comes through: 0 one layer, 1 a patch. Below 0: how far from its hinge
    /// to its free edge a flap is here.
    pub wind: Vec<[f32; 2]>,
    /// Linear multipliers, alpha is how much sky it sees.
    pub farbe: Vec<[f32; 4]>,
    /// A flap: from its hinge to here, and how far it swings open. All nought: no flap.
    pub klappe: Vec<[f32; 4]>,
    /// The hinge, and how loosely it hangs.
    pub achse: Vec<[f32; 4]>,
    /// Where this corner lies when the poles have been drawn.
    pub liegt: Vec<[f32; 3]>,
    pub index: Vec<u32>,
}
pub struct Zeltbau {
    /// Poles, pegs and ropes, straw and blankets. They go in the reverse order: ropes first, the straw stays longest.
    pub gestell: Bau,
    pub tuch: [Zelttuch; 2],
    /// Hangs from the ridge.
    pub laterne: [f32; 3],
    /// The middle of the doorway on the ground, and where nobody is seen any more.
    pub eingang: [f32; 3],
    pub innen: [f32; 3],
}
/// Ridge tent, awning, bell, and the larger one of the lord.
pub const ZELTE: usize = 4;
/// From here on the build order takes the ropes, and below it the poles.
pub const SEILE: f32 = 0.72;
pub const STANGEN: f32 = 0.4;

struct Form {
    /// Height of the ridge in front and behind, and where it begins and ends.
    first: [f32; 2],
    vorn: f32,
    hinten: f32,
    /// Half the width on the ground in front and behind, and how far the round end reaches.
    breit: [f32; 2],
    ende: f32,
    /// An upright wall: how high, and how far out as a share of the hem.
    wand: Option<[f32; 2]>,
    durchhang: f32,
    /// A bell has a doorway cut into its round instead of an open gable: half its angle.
    spalt: Option<f32>,
    pfloecke: usize,
    farben: [V; 2],
}
fn form(art: usize) -> Form {
    let leinen = V(1.72, 1.46, 1.06);
    match art {
        0 => Form {
            first: [2.16, 1.42],
            vorn: 1.55,
            hinten: -1.02,
            breit: [1.26, 1.04],
            ende: -1.62,
            wand: None,
            durchhang: 0.15,
            spalt: None,
            pfloecke: 9,
            farben: [leinen, leinen * 0.93],
        },
        1 => Form {
            first: [2.02, 1.3],
            vorn: 1.05,
            hinten: -1.15,
            breit: [1.34, 1.12],
            ende: -1.72,
            wand: None,
            durchhang: 0.18,
            spalt: None,
            pfloecke: 8,
            farben: [V(1.22, 0.83, 0.47), V(1.12, 0.74, 0.41)],
        },
        2 => Form {
            first: [2.62, 2.62],
            vorn: 0.,
            hinten: 0.,
            breit: [1.62, 1.62],
            ende: -1.62,
            wand: Some([0.42, 0.93]),
            durchhang: 0.17,
            spalt: Some(0.36),
            pfloecke: 11,
            farben: [leinen * 1.04, V(1.02, 0.86, 0.58)],
        },
        _ => Form {
            first: [2.78, 2.6],
            vorn: 1.95,
            hinten: -1.35,
            breit: [1.6, 1.5],
            ende: -2.1,
            wand: Some([0.86, 0.9]),
            durchhang: 0.1,
            spalt: None,
            pfloecke: 11,
            farben: [leinen * 1.06, V(1.05, 0.33, 0.17)],
        },
    }
}
impl Form {
    /// Along the hem from the right edge of the doorway round the back to the left one: ridge, hem, and metres from the start.
    fn rand(&self, s: f32) -> (V, V, f32) {
        if let Some(w) = self.spalt {
            let a = w + (TAU - 2. * w) * s;
            return (Y * self.first[0], kreis(a) * self.breit[0], a * self.breit[0]);
        }
        let gerade = self.vorn - self.hinten;
        let [b, b2] = self.breit;
        let tief = self.hinten - self.ende;
        let bogen = PI * 0.5 * (b2 + tief);
        let ganz = 2. * gerade + bogen;
        let l = s * ganz;
        let first = |t: f32| V(0., self.first[0] + (self.first[1] - self.first[0]) * t - 0.07 * (t * PI).sin(), self.vorn + (self.hinten - self.vorn) * t);
        let seite = |t: f32, r: f32| (first(t), V(r * (b + (b2 - b) * t), 0., self.vorn - gerade * t));
        let (oben, unten) = if l < gerade {
            seite(l / gerade, 1.)
        } else if l < gerade + bogen {
            let a = PI * (l - gerade) / bogen;
            (first(1.), V(b2 * a.cos(), 0., self.hinten - tief * a.sin()))
        } else {
            seite((ganz - l) / gerade, -1.)
        };
        (oben, unten, l)
    }
    /// 0 at a peg, 1 in the middle between two.
    fn zwischen(&self, s: f32) -> f32 {
        (s * self.pfloecke as f32 * PI).sin().abs()
    }
    /// The skin: `u` from the ridge down to the hem.
    fn haut(&self, u: f32, s: f32) -> V {
        let (oben, unten, l) = self.rand(s);
        let raus = V(unten.0 - oben.0, 0., unten.2 - oben.2);
        let zw = self.zwischen(s);
        let mut p = match self.wand {
            Some([h, weit]) => {
                // Two stretches with a soft bend between them.
                let traufe = oben + raus * weit + Y * (h - oben.1);
                let k = 0.66;
                let auf = |u: f32| if u < k { oben + (traufe - oben) * (u / k) } else { traufe + (unten - traufe) * ((u - k) / (1. - k)) };
                (auf((u - 0.03).max(0.)) + auf(u) * 2. + auf((u + 0.03).min(1.))) * 0.25
            }
            None => oben + (unten - oben) * u,
        };
        let n = raus.eins();
        // It hangs in, most between the pegs, and is drawn out at each of them in a fan of folds.
        let bauch = match self.wand {
            Some(_) if u > 0.66 => 0.03 * ((u - 0.66) / 0.34 * PI).sin() * zw,
            Some(_) => self.durchhang * (u / 0.66 * PI).sin().max(0.) * (0.45 + 0.55 * zw),
            None => self.durchhang * (u * PI).sin().max(0.).powf(1.2) * (0.4 + 0.6 * zw),
        };
        let falte = 0.022 * u * u * ((l * 15.).sin() + 0.6 * (l * 26. + 1.).sin()) * (0.35 + 0.65 * (1. - zw));
        p = p - n * (bauch + 0.055 * zw * u.powi(4) - falte);
        p.1 += 0.055 * zw * u.powi(5) + 0.012 - 0.3 * bauch;
        p
    }
    fn mitte(&self) -> [V; 2] {
        match self.spalt {
            Some(_) => [Y * self.first[0], V(0., 0.05, self.breit[0] + 0.02)],
            None => [V(0., self.first[0], self.vorn), V(0., 0.05, self.vorn + 0.05)],
        }
    }
    /// A flap: `a` from its hinge to its free edge, `r` 1 for the right one.
    fn klappe(&self, u: f32, a: f32, r: f32) -> [V; 2] {
        let k = if r > 0. { 0. } else { 1. };
        let rand = self.haut(u, k);
        let [o, m] = self.mitte();
        let ziel = o + (m - o) * u;
        // Round like the bell it is cut from, and each a little over the other.
        let voll = rand + (ziel - rand) * (a * 1.05);
        let beule = (a * PI).sin() * (0.05 + if self.spalt.is_some() { 0.07 * u } else { 0. });
        [rand, voll + Z * (beule + 0.014 * r + 0.018 * (a * 9. + u * 3.).sin() * u)]
    }
}
impl Zelttuch {
    #[allow(clippy::too_many_arguments)]
    fn ecke(&mut self, p: V, n: V, uv: [f32; 2], wind: [f32; 2], c: V, frei: f32, klappe: Option<(V, f32, V, f32)>) -> u32 {
        self.ort.push(p.ort());
        self.normale.push(n.ort());
        self.uv.push(uv);
        self.wind.push(wind);
        self.farbe.push([c.0, c.1, c.2, frei]);
        let (d, w, a, los) = klappe.unwrap_or((X * 0., 0., Y, 0.));
        self.klappe.push([d.0, d.1, d.2, w]);
        self.achse.push([a.0, a.1, a.2, los]);
        self.liegt.push(liegt(p).ort());
        self.ort.len() as u32 - 1
    }
    /// Rows of corners, `m + 1` in each.
    fn felder(&mut self, ab: u32, n: usize, m: usize) {
        let m1 = m as u32 + 1;
        for i in 0..n as u32 {
            for j in 0..m as u32 {
                let k = ab + i * m1 + j;
                self.index.extend([k, k + m1, k + m1 + 1, k, k + m1 + 1, k + 1]);
            }
        }
    }
}
/// Drawn off its poles it lies in a wide heap of folds, wider than it stood.
fn liegt(p: V) -> V {
    let (x, z) = (p.0 * 1.12, p.2 * 1.06);
    let falten = ((x * 3.3 + z * 2.1).sin() * (z * 3.9 - x * 1.7 + p.1).cos()).abs() + 0.45 * ((x * 7.9 - z * 5.3 + p.1 * 2.).sin()).abs();
    let r = (x * x + z * z).sqrt();
    V(x + 0.05 * (z * 5.).sin(), 0.035 + 0.13 * falten * (1.35 - 0.45 * r).clamp(0.12, 1.), z + 0.05 * (x * 6.).sin())
}
fn tuch(f: &Form, art: usize, nah: bool) -> Zelttuch {
    let mut t = Zelttuch::default();
    let (n, m) = if nah { (14, f.pfloecke * 6) } else { (4, f.pfloecke * 2) };
    let quer = |u: f32, s: f32| {
        let e = 0.012;
        let (a, b) = (f.haut((u + e).min(1.), s) - f.haut((u - e).max(0.02), s), f.haut(u.max(0.05), (s + e).min(1.)) - f.haut(u.max(0.05), (s - e).max(0.)));
        let k = a.kreuz(b).eins();
        let (o, h, _) = f.rand(s);
        if k.punkt(V(h.0 - o.0, 0.3, h.2 - o.2)) < 0. { -k } else { k }
    };
    // How long the cloth is from the hem to here.
    let hoch = |s: f32, u: f32| (0..6).map(|i| (f.haut(u + (1. - u) * (i + 1) as f32 / 6., s) - f.haut(u + (1. - u) * i as f32 / 6., s)).lang()).sum::<f32>();
    for i in 0..=n {
        let u = i as f32 / n as f32;
        for j in 0..=m {
            let s = j as f32 / m as f32;
            let l = f.rand(s).2;
            // A bell and the lord's tent are sewn from two kinds of cloth in turn, the others from what there was.
            let bahn = match art {
                2 => (s * 11.).floor() as usize % 2,
                3 => (s * 22.).floor() as usize % 2,
                _ => 0,
            };
            // Bleached along the ridge.
            let c = f.farben[bahn] * (1.05 - 0.16 * u);
            let wind = (u * PI).sin().max(0.) * f.zwischen(s) * 0.8 + 0.5 * u.powi(6) * f.zwischen(s);
            t.ecke(f.haut(u, s), quer(u, s), [l, hoch(s, u)], [wind, 0.], c, 0.62 + 0.38 * (1. - u * 0.6), None);
        }
    }
    t.felder(0, n, m);
    // The stripes need a sharp edge: every corner between two widths is there twice, once in each colour.
    if art >= 2 {
        streifen(&mut t, f, art);
    }
    let [oben, _] = f.mitte();
    for r in [1f32, -1.] {
        let (n, m) = if nah { (8, 16) } else { (3, 2) };
        let ab = t.ort.len() as u32;
        let k = if r > 0. { 0. } else { 1. };
        let hinge = (f.haut(1., k) - oben).eins();
        // So that it swings out to the front.
        let hinge = if hinge.kreuz(X * -r).2 > 0. { hinge } else { -hinge };
        // One is thrown right back and tied, the other only pushed aside and plays in the wind.
        let fest = (r > 0.) == (art % 2 == 0);
        let (weit, los) = if fest { (4.05, 0.12) } else { (2.45, 1.) };
        for i in 0..=n {
            let u = 0.02 + 0.98 * i as f32 / n as f32;
            for j in 0..=m {
                // From the inside of the picture outwards: right flap leftwards, left one rightwards, both seen from the front.
                let a = if r > 0. { 1. - j as f32 / m as f32 } else { j as f32 / m as f32 };
                let [rand, p] = f.klappe(u, a, r);
                let e = 0.02;
                let q = |u: f32, a: f32| f.klappe(u.clamp(0.02, 1.), a.clamp(0., 1.), r)[1];
                let nn = (q(u + e, a.max(0.1)) - q(u - e, a.max(0.1))).kreuz(q(u.max(0.1), a + e) - q(u.max(0.1), a - e)).eins();
                let nn = if nn.2 < 0. { -nn } else { nn };
                let c = f.farben[0] * (0.98 - 0.12 * u);
                t.ecke(p, nn, [a * u * (f.breit[0].min(1.3)) * r, hoch(k, u)], [0.7 * a * u, -a], c, 0.8, Some((p - rand, weit, hinge, los * a)));
            }
        }
        t.felder(ab, n, m);
    }
    if nah {
        flicken(&mut t, f, art, &quer);
    }
    if art == 1 {
        vordach(&mut t, f, nah);
    }
    if art == 3 {
        volant(&mut t, f, nah);
    }
    t
}
fn streifen(t: &mut Zelttuch, f: &Form, art: usize) {
    for d in t.index.clone().chunks_exact(3).enumerate() {
        let (i, d) = (d.0 * 3, d.1);
        let mitte = d.iter().map(|&k| t.uv[k as usize][0]).sum::<f32>() / 3.;
        let weit = f.rand(0.).2;
        let ganz = f.rand(1.).2 - weit;
        let bahn = ((mitte - weit) / ganz * if art == 2 { 11. } else { 22. }).floor() as usize % 2;
        let c = f.farben[bahn];
        for (j, &k) in d.iter().enumerate() {
            let k = k as usize;
            if (t.farbe[k][1] / t.farbe[k][0] - c.1 / c.0).abs() < 1e-3 {
                continue;
            }
            let hell = 1.05 - 0.16 * (1. - t.uv[k][1] / 2.6).clamp(0., 1.);
            let neu = t.ort.len() as u32;
            t.ort.push(t.ort[k]);
            t.normale.push(t.normale[k]);
            t.uv.push(t.uv[k]);
            t.wind.push(t.wind[k]);
            t.klappe.push(t.klappe[k]);
            t.achse.push(t.achse[k]);
            t.liegt.push(t.liegt[k]);
            let a = t.farbe[k][3];
            t.farbe.push([c.0 * hell, c.1 * hell, c.2 * hell, a]);
            t.index[i + j] = neu;
        }
    }
}
/// Pieces of other cloth over the worn places, none of them straight.
fn flicken(t: &mut Zelttuch, f: &Form, art: usize, quer: &dyn Fn(f32, f32) -> V) {
    let wo: &[(f32, f32, f32, f32)] = match art {
        0 => &[(0.42, 0.13, 0.19, 0.2), (0.7, 0.31, 0.15, -0.3), (0.55, 0.83, 0.2, 0.12), (0.28, 0.72, 0.12, 0.5)],
        1 => &[(0.5, 0.2, 0.21, -0.15), (0.66, 0.68, 0.16, 0.35), (0.34, 0.86, 0.18, 0.1)],
        2 => &[(0.44, 0.17, 0.17, 0.25), (0.58, 0.88, 0.19, -0.2)],
        _ => &[(0.4, 0.8, 0.15, 0.2)],
    };
    let farben = [V(0.92, 0.42, 0.22), V(0.62, 0.72, 0.78), V(1.5, 1.05, 0.5), V(0.78, 0.86, 0.5)];
    let umfang = f.rand(1.).2 - f.rand(0.).2;
    for (nr, &(u, s, b, dreh)) in wo.iter().enumerate() {
        let (si, co) = dreh.sin_cos();
        let e = |x: f32, y: f32| {
            // Edges that are not quite straight.
            let (x, y) = (x * b * (1. + 0.08 * (y * 2.3 + nr as f32).sin()), y * b * 0.86);
            (u + (x * si + y * co) / 2.2, s + (x * co - y * si) / umfang)
        };
        let n = 6;
        let ab = t.ort.len() as u32;
        let c = farben[(nr + art * 3) % 4];
        for i in 0..=n {
            for j in 0..=n {
                let (x, y) = (j as f32 / n as f32 * 2. - 1., i as f32 / n as f32 * 2. - 1.);
                let (uu, ss) = e(x, y);
                let q = quer(uu, ss);
                let zw = f.zwischen(ss);
                // Cut coordinates of its own, far off, so that the shader sews round its edge.
                let wind = (uu * PI).sin().max(0.) * zw * 0.8 + 0.5 * uu.powi(6) * zw;
                t.ecke(f.haut(uu, ss) + q * 0.014, q, [100. + x, 100. + y], [wind, 1.], c, 0.85, None);
            }
        }
        t.felder(ab, n, n);
    }
}
/// The awning before the second one: the cloth runs on over the front pole and is held up by two more.
fn vordach(t: &mut Zelttuch, f: &Form, nah: bool) {
    let (n, m) = if nah { (8, 8) } else { (2, 2) };
    for r in [1f32, -1.] {
        let ab = t.ort.len() as u32;
        let punkt = |u: f32, v: f32| {
            let o = V(0., f.first[0] + 0.03 - 0.05 * v - 0.05 * (v * PI).sin(), f.vorn - 0.1 + 1.38 * v);
            let e = V(r * 1.24, 1.32 - 0.05 * v, f.vorn - 0.02 + 1.34 * v);
            let p = o + (e - o) * u;
            let sack = (u * PI).sin().max(0.) * (0.5 + 0.5 * (v * PI).sin()) * 0.09 + 0.07 * u.powi(3) * (v * PI).sin();
            p - Y * sack + Z * (0.05 * (u * PI).sin() * -v)
        };
        for i in 0..=n {
            for j in 0..=m {
                let (u, v) = (i as f32 / n as f32, j as f32 / m as f32);
                let v = if r > 0. { 1. - v } else { v };
                let e = 0.03;
                let k = (punkt((u + e).min(1.), v) - punkt((u - e).max(0.), v)).kreuz(punkt(u, (v + e).min(1.)) - punkt(u, (v - e).max(0.))).eins();
                let k = if k.1 < 0. { -k } else { k };
                let c = f.farben[1] * (1.08 - 0.1 * u);
                let wind = (u * PI).sin().max(0.) * 0.8 + 0.6 * v * u * u;
                t.ecke(punkt(u, v), k, [v * 1.38, (1. - u) * 1.45], [wind, 0.], c, 0.95, None);
            }
        }
        t.felder(ab, n, m);
    }
}
/// The scalloped border under the eaves of the lord's tent.
fn volant(t: &mut Zelttuch, f: &Form, nah: bool) {
    let (n, m) = if nah { (2, 96) } else { (1, 24) };
    let ab = t.ort.len() as u32;
    let u0 = 0.63;
    for i in 0..=n {
        for j in 0..=m {
            let s = j as f32 / m as f32;
            let (o, h, l) = f.rand(s);
            let raus = V(h.0 - o.0, 0., h.2 - o.2).eins();
            let zacke = 0.1 + 0.09 * (l * PI / 0.31).sin().abs();
            let p = f.haut(u0, s) + raus * (0.03 + 0.015 * i as f32) - Y * (zacke * i as f32 / n as f32 - 0.02);
            let c = if (l / 0.31).floor() as i32 % 2 == 0 { f.farben[1] } else { V(1.5, 0.86, 0.26) };
            t.ecke(p, (raus + Y * 0.2).eins(), [l, 0.6 - 0.1 * i as f32], [0.35 * i as f32, 0.6], c, 0.9, None);
        }
    }
    t.felder(ab, n, m);
}

/// Which way it looks is +Z, the middle of its floor is the middle of the place.
pub fn zelt(art: usize) -> Zeltbau {
    let art = art % ZELTE;
    let f = form(art);
    let mass = [2. * f.breit[0] + 0.9, f.vorn.max(if f.spalt.is_some() { f.breit[0] } else { 0. }) - f.ende + 0.9];
    let vorn = if f.spalt.is_some() { f.breit[0] } else { f.vorn };
    // Past the pole that stands before the doorway.
    let neben = if art % 2 == 1 { 0.42 } else { 0. };
    let gestell = modell(mass, Los(art as u64 * 97 + 11), |w, _| gestell(w, &f, art));
    let haken = if f.spalt.is_some() { V(0.3, 1.52, 0.42) } else { V(0., f.first[0] - 0.62, f.vorn * 0.25) };
    Zeltbau { gestell, tuch: [tuch(&f, art, true), tuch(&f, art, false)], laterne: haken.ort(), eingang: [neben, 0., vorn + 0.25], innen: [neben, 0., vorn - 0.95] }
}
fn gestell(w: &mut Werk, f: &Form, art: usize) {
    let stange = |w: &mut Werk, a: V, b: V, r: f32| {
        if w.nah {
            // Cut in the wood last week: a bend in the middle.
            let m = (a + b) * 0.5 + V(0.02, 0., -0.015);
            w.rund(STANGEN, Balken, EICHE * 1.35, a, m, r * 1.06);
            w.rund(STANGEN, Balken, EICHE * 1.35, m, b, r * 0.95);
        } else {
            w.brett(STANGEN, EICHE * 1.35, a, b, r * 1.7);
        }
    };
    let innen = |p: V| p - Y * 0.05;
    let bast = STROH * 0.72;
    let seil = |w: &mut Werk, a: V, b: V| {
        let d = if w.nah { 0.014 } else { 0.02 };
        w.brett(0.9, bast, a, b, d);
    };
    let pflock = |w: &mut Werk, p: V, aussen: V| {
        let fuss = p - Y * 0.14 - aussen * 0.03;
        w.brett(0.8, HOLZ * 0.72, fuss, p + Y * 0.13 + aussen * 0.045, 0.042);
    };
    if f.spalt.is_some() {
        stange(w, Y * -0.1, Y * (f.first[0] + 0.12), 0.05);
        if w.nah {
            w.kranz(STANGEN, Tuch, V(1.2, 0.95, 0.6), Y * (f.first[0] - 0.08), &[(0.14, -0.02), (0.1, 0.08), (0.058, 0.13)], 12);
        }
    } else {
        let [vo, hi] = [V(0., f.first[0], f.vorn), V(0., f.first[1], f.hinten)];
        // Two crossed ones in front, tied where they meet, and one behind.
        let gabel = |w: &mut Werk, o: V, b: f32| {
            for r in [-1., 1.] {
                let fuss = V(r * b * 0.99, -0.08, o.2 + 0.04);
                stange(w, fuss, o + (o - fuss).eins() * 0.16 + V(0., 0., 0.04 + 0.03 * r), 0.036);
            }
            if w.nah {
                w.rund(STANGEN + 0.02, Tuch, bast, o + V(-0.06, -0.02, -0.05), o + V(0.06, 0.02, -0.01), 0.07);
            }
        };
        if art == 3 {
            for o in [vo, hi] {
                stange(w, V(0., -0.1, o.2 - 0.06), o + Y * 0.14, 0.05);
            }
            // What tells everybody who sleeps here.
            fahne::wimpel(w, V(0., f.first[0] + 0.62, f.vorn - 0.06), 0.9, OXID);
            stange(w, V(0., f.first[0], f.vorn - 0.06), V(0., f.first[0] + 0.66, f.vorn - 0.06), 0.02);
        } else {
            gabel(w, vo, f.breit[0] - 0.08);
            stange(w, V(0., -0.08, hi.2), hi + Y * 0.03, 0.036);
        }
        stange(w, innen(vo) + Z * 0.06, innen(hi), 0.03);
        // The ropes fore and aft.
        for (von, zu) in [(vo + Y * 0.02, V(0.34, 0., f.vorn + if art == 1 { 2.35 } else { 1.2 })), (hi, V(-0.15, 0., f.ende - 0.75))] {
            if art != 1 || von.2 < 0. {
                seil(w, von, zu + Y * 0.08);
                pflock(w, zu, (zu - von) * 0.2);
            }
        }
    }
    if art == 1 {
        for r in [-1., 1.] {
            let k = V(r * 1.24, 1.27, f.vorn + 1.32);
            stange(w, V(r * 1.27, -0.08, f.vorn + 1.36), k + Y * 0.1, 0.03);
            let zu = V(r * 1.75, 0., f.vorn + 1.95);
            seil(w, k, zu + Y * 0.08);
            pflock(w, zu, V(r, 0., 1.).eins() * 0.6);
            let hinten = V(r * 1.24, 1.32, f.vorn);
            let zu = V(r * 1.95, 0., f.vorn - 0.1);
            seil(w, hinten, zu + Y * 0.08);
            pflock(w, zu, X * (r * 0.6));
        }
        stange(w, V(0., f.first[0] - 0.03, f.vorn - 0.05), V(0., f.first[0] - 0.05, f.vorn + 1.32), 0.026);
        stange(w, V(0., -0.08, f.vorn + 1.3), V(0., f.first[0] - 0.04, f.vorn + 1.3), 0.032);
    }
    if w.nah {
        for k in 0..=f.pfloecke {
            let s = k as f32 / f.pfloecke as f32;
            let (o, h, _) = f.rand(s);
            let raus = V(h.0 - o.0, 0., h.2 - o.2).eins();
            let p = f.haut(1., s);
            let zu = V(p.0, 0., p.2) + raus * 0.1;
            pflock(w, zu, raus * 0.6);
            w.brett(0.86, bast, p, zu + Y * 0.06, 0.02);
            // From the eaves of those that have walls.
            if f.wand.is_some() && (1..f.pfloecke).contains(&k) {
                let t = f.haut(0.655, s);
                let zu = V(h.0, 0., h.2) + raus * 0.62;
                seil(w, t, zu + Y * 0.08);
                pflock(w, zu, raus * 0.6);
            }
        }
    }
    lager(w, f, art);
}
/// Two beds of straw with a blanket on each.
fn lager(w: &mut Werk, f: &Form, art: usize) {
    let decken =
        [[V(0.62, 0.12, 0.07), V(0.3, 0.42, 0.5)], [V(0.36, 0.46, 0.2), V(0.92, 0.55, 0.2)], [V(0.28, 0.36, 0.56), V(0.7, 0.2, 0.1)], [V(0.6, 0.09, 0.06), V(0.95, 0.62, 0.18)]]
            [art];
    let hinten = if f.spalt.is_some() { -0.86 } else { f.hinten + 0.12 };
    let lang = (if f.spalt.is_some() { 0.75 } else { f.vorn - 0.35 }) - hinten;
    for (k, r) in [-1f32, 1.].into_iter().enumerate() {
        let x = r * (0.5 * f.breit[0]).min(0.68);
        let (n, m) = if w.nah { (8, 12) } else { (2, 2) };
        let hugel = |b: f32, hoch: f32, von: f32, bis: f32, los: f32| {
            move |i: usize, j: usize| {
                let (u, v) = (i as f32 / n as f32 * 2. - 1., j as f32 / m as f32);
                let rand = (1. - u.powi(4)).max(0.) * (1. - (v * 2. - 1.).powi(6)).max(0.);
                let wirr = (u * 5. + v * 13. + los).sin() * 0.35 + (u * 9. - v * 7. + los * 2.).sin() * 0.25;
                V(x + u * b * (1. + 0.09 * (v * 11. + los).sin()), 0.012 + hoch * rand * (0.75 + 0.35 * wirr), hinten + lang * (von + (bis - von) * v))
            }
        };
        let schicht = |w: &mut Werk, f: f32, s: Stoff, c: V, p: &dyn Fn(usize, usize) -> V| {
            let normal = |i: usize, j: usize| {
                let k = (p(i, (j + 1).min(m)) - p(i, j.saturating_sub(1))).kreuz(p((i + 1).min(n), j) - p(i.saturating_sub(1), j)).eins();
                if k.1 < 0. { -k } else { k }
            };
            for i in 0..n {
                for j in 0..m {
                    let wo = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
                    let (q, k) = (wo.map(|(i, j)| p(i, j)), wo.map(|(i, j)| normal(i, j)));
                    w.gebogen(f, s, c, &q[..3], &k[..3], 0.);
                    w.gebogen(f, s, c, &[q[0], q[2], q[3]], &[k[0], k[2], k[3]], 0.);
                }
            }
        };
        let stroh = hugel(0.47, 0.13, 0., 1., k as f32 * 2.);
        schicht(w, 0.05, Stroh, STROH * 0.92, &stroh);
        // One is made, the other thrown back as somebody got up.
        let (von, bis) = if k == 0 { (0.22, 0.97) } else { (0.45, 0.98) };
        let decke = hugel(0.42, if k == 0 { 0.19 } else { 0.24 }, von, bis, 1. + k as f32 * 3.);
        schicht(w, 0.15, Tuch, decken[k], &decke);
        if w.nah {
            // Something rolled up for the head.
            let z = hinten + lang * 0.1;
            w.rund(0.18, Tuch, V(1.3, 1.02, 0.62), V(x - 0.25, 0.19, z), V(x + 0.25, 0.19, z), 0.09);
            // Stray stalks before the doorway.
            for _ in 0..9 {
                let p = V(w.los.zw(-0.55, 0.55), 0.02, hinten + lang + w.los.zw(-0.1, 0.75));
                let d = kreis(w.los.zw(0., TAU)) * 0.13;
                w.brett(0.03, STROH, p - d, p + d, 0.012);
            }
        }
    }
}

/// The great wagon of the journey: unhitched, its pole on a forked prop, stones before the wheels. The cover is drawn over the front half
/// and rolled back behind, over the load the hoops stand bare. What lies on it is up to bild/src/lagerplatz.rs.
pub fn reisewagen(w: &mut Werk) {
    zier::wagen(w, None, Zier::Ochsenkarren, 0);
    let m = V(0., 0.718, -0.851);
    let (x, t) = (0.689, 1.079);
    let punkt = |i: usize, n: usize, r: f32, z: f32| {
        let a = PI * i as f32 / n as f32;
        m + V(x * r * a.cos(), 0.717 + 0.93 * r * a.sin(), z)
    };
    let n = if w.nah { 14 } else { 5 };
    for k in 0..=4 {
        let z = t * (0.98 - 0.49 * k as f32);
        if w.nah || k > 2 {
            for i in 0..n {
                w.brett(0.68, HOLZ * 0.62, punkt(i, n, 1.05, z), punkt(i + 1, n, 1.05, z), 0.042);
            }
        }
    }
    zier::plane_aus(w, m + Z * (t * 0.5), x, t * 0.5, (V(1.32, 1.06, 0.74), V(1.02, 0.72, 0.42), [true, true, false, true]));
    // The rest of the cover, rolled up over the hoop in the middle.
    for i in 0..n {
        let dick = |i: usize| 0.075 + 0.02 * (i as f32 * 1.9).sin();
        let (a, b) = (punkt(i, n, 1.17, -0.04), punkt(i + 1, n, 1.17, -0.04));
        w.rund(0.8, Tuch, V(1.18, 0.93, 0.63) * (1. + 0.07 * (i as f32 * 2.7).sin()), a, b, dick(i));
        if w.nah && i % 4 == 2 {
            w.brett(0.86, STROH * 0.6, a + V(0., 0.02, 0.1), a + V(0., 0.02, -0.1), 0.02);
        }
    }
    // What the family owns stands dry under the cover: two chests, side by side at the front.
    for (x, a) in [(-0.335, 0.03f32), (0.335, -0.02)] {
        w.lokal(V(x, 0.74, -0.25), V(a, 0., 1.), |w| zier::kiste(w, 0.));
    }
    // The prop under the pole.
    let kopf = V(0., 0.53, 0.8);
    for r in [-1., 1.] {
        let fuss = V(r * 0.26, -0.06, kopf.2 + 0.12 * r);
        w.brett(0.9, EICHE * 1.2, fuss, kopf + V(-r * 0.09, 0.14, 0.), 0.055);
    }
    if w.nah {
        w.rund(0.95, Tuch, STROH * 0.7, kopf + V(-0.07, 0.03, 0.02), kopf + V(0.07, 0.05, -0.02), 0.07);
        for (sx, z) in [(-1., -0.266 + 0.5), (1., -0.266 + 0.5), (-1., -1.436 - 0.5), (1., -1.436 - 0.5)] {
            let c = STEIN * w.los.zw(0.8, 1.1);
            w.kranz(1., Bruchstein, c, V(sx * 0.85, 0., z), &[(0.15, -0.04), (0.17, 0.06), (0.1, 0.16), (0., 0.18)], 7);
        }
    }
}
/// A piece of a trunk to sit on alone, as high as the log beside it: bark round about, the rings on top, and a crack that the sun made.
pub fn sitzklotz(w: &mut Werk) {
    let n = if w.nah { 20 } else { 7 };
    let borke = EICHE * w.los.zw(0.8, 1.05);
    w.kranz(0.5, Balken, borke, X * 0., &[(0.285, -0.08), (0.262, 0.03), (0.247, 0.16), (0.25, 0.34), (0.243, 0.478), (0.228, 0.508)], n);
    let am = |i: usize, r: f32| {
        let a = TAU * i as f32 / n as f32;
        V(a.sin() * r, 0.508, a.cos() * r)
    };
    // Pale wood inside, browner towards the bark.
    for (r, y, c) in [(0.229, 0., 0.86), (0.2, 0.002, 1.38), (0.11, 0.004, 1.22), (0.045, 0.006, 0.98)] {
        let ring: Vec<V> = (0..n).map(|i| am(i, r) + Y * y).collect();
        w.flaeche(0.6, Balken, HOLZ * c, &ring);
    }
    if w.nah {
        let k = w.los.zw(0., n as f32) as usize;
        let (a, b) = (am(k, 0.222), am(k + 1, 0.222));
        w.flaeche(0.7, Balken, HOLZ * 0.34, &[a + (b - a) * 0.35 + Y * 0.008, a + (b - a) * 0.6 + Y * 0.008, am(k + n / 2, 0.03) + Y * 0.008]);
        // Where a branch was.
        let q = am(k + 7, 0.249);
        w.flaeche(
            0.6,
            Balken,
            HOLZ * 0.8,
            &(0..8)
                .map(|i| {
                    let t = TAU * i as f32 / 8.;
                    let u = Y.kreuz(V(q.0, 0., q.2)).eins();
                    V(q.0, 0.27, q.2) * 1.012 + u * (0.035 * t.cos()) + Y * (0.05 * t.sin())
                })
                .collect::<Vec<_>>(),
        );
    }
}
/// Split logs between two stakes beside the fire: they go from the top down as it eats them.
pub fn feuerholz(w: &mut Werk) {
    for r in [-1., 1.] {
        w.brett(0.02, EICHE, V(r * 0.5, -0.1, 0.), V(r * 0.53, 0.5, 0.), 0.05);
    }
    if !w.nah {
        for j in 0..3 {
            w.block([0.4, 0.75, 1.][j], Brett, HOLZ, Y * (0.08 + 0.14 * j as f32), V(0.94 - 0.05 * j as f32, 0.14, 0.42));
        }
        return;
    }
    let mut k = 0f32;
    for j in 0..4 {
        let zahl = 7 - j % 2 - j / 3;
        for i in 0..zahl {
            k += 1.;
            let f = (0.05 + 0.95 * k / 25.).min(1.);
            let m = V((i as f32 - (zahl - 1) as f32 * 0.5) * 0.138, 0.062 + 0.113 * j as f32, w.los.zw(-0.03, 0.03));
            let (l, r) = (w.los.zw(0.19, 0.225), 0.071);
            let a0 = w.los.zw(0., TAU);
            // Quarters: two split faces and the bark behind them.
            let ring: Vec<V> = [0., 1.6, 2.5, 3.4, 4.3].iter().map(|a| V((a0 + a).cos() * r, (a0 + a).sin() * r, 0.)).collect();
            let hell = HOLZ * w.los.zw(1.1, 1.5);
            for q in 0..5 {
                let (a, b) = (ring[q], ring[(q + 1) % 5]);
                let c = if q == 0 || q == 4 { hell } else { EICHE * 1.2 };
                w.aussen(f, Balken, c, [m + a - Z * l, m + a + Z * l, m + b + Z * l, m + b - Z * l], m);
            }
            for z in [-1f32, 1.] {
                let mut p: Vec<V> = ring.iter().map(|&q| m + q + Z * (l * z)).collect();
                if z < 0. {
                    p.reverse();
                }
                w.flaeche(f, Balken, hell * 1.1, &p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn punkt(p: [f32; 3]) -> V {
        V(p[0], p[1], p[2])
    }
    #[test]
    fn zelte_stehen() {
        for art in 0..ZELTE {
            let z = zelt(art);
            for (t, (hoechstens, je)) in z.tuch.iter().zip([(4200, 50), (600, 25)]) {
                assert!(t.index.len() / 3 < hoechstens, "{art}: {}", t.index.len() / 3);
                let n = t.ort.len();
                assert!([t.normale.len(), t.uv.len(), t.wind.len(), t.farbe.len(), t.klappe.len(), t.achse.len(), t.liegt.len()].iter().all(|l| *l == n));
                assert!(t.ort.iter().chain(&t.normale).chain(&t.liegt).flatten().all(|x| x.is_finite()));
                let mut falsch = 0;
                for d in t.index.chunks_exact(3) {
                    let [a, b, c] = [d[0], d[1], d[2]].map(|i| punkt(t.ort[i as usize]));
                    let k = (b - a).kreuz(c - a);
                    if k.lang() > 1e-5 && d.iter().any(|&i| k.eins().punkt(punkt(t.normale[i as usize])) < 0.2) {
                        falsch += 1;
                    }
                }
                assert!(falsch * je < t.index.len() / 3, "{art}: {falsch} von {}", t.index.len() / 3);
                // It reaches the ground, and nothing goes below it.
                assert!(t.ort.iter().all(|p| p[1] > -0.01) && t.ort.iter().any(|p| p[1] < 0.06));
                assert!(t.liegt.iter().all(|p| p[1] < 0.36));
                // Ropes and awning aside it stays on its place.
                let [b, l] = z.gestell.mass;
                assert!(t.ort.iter().all(|p| p[0].abs() < b * 0.5 && p[2].abs() < l), "{art}");
            }
            // The poles stay inside the cloth: nothing of them sticks out at the sides.
            assert!(z.gestell.hoehe > 1.9 && z.gestell.hoehe < 3.9, "{art}: {}", z.gestell.hoehe);
        }
    }
    #[test]
    fn klappen_gehen_nach_vorn_auf() {
        for art in 0..ZELTE {
            let t = &zelt(art).tuch[0];
            for i in (0..t.ort.len()).filter(|&i| t.klappe[i][3] > 0.) {
                let k = t.klappe[i];
                let (d, a) = (V(k[0], k[1], k[2]), punkt([t.achse[i][0], t.achse[i][1], t.achse[i][2]]));
                if d.lang() > 0.3 {
                    assert!(a.kreuz(d).2 > 0., "{art}");
                }
            }
        }
    }
}
