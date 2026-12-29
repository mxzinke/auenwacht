use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, ROSTSTEIN, SAND, WERKSTEIN};

pub fn stein(w: &mut Werk, p: V, r: f32, h: f32) {
    let c = STEIN * w.los.zw(0.49, 1.08);
    w.kranz(0.076, Erde, c * 0.78, p, &[(r * 0.81, -h * 0.8), (r, h * 0.13), (r * 0.68, h * 0.85), (0., h)], 5);
}
pub fn gras(w: &mut Werk, p: V, h: f32) {
    halme(w, p, h, if h > 0.3 { 7 } else { 10 }, 0.06, false);
}
/// A tuft among hundreds: fewer blades, a little broader, and pointed below, where the others hide them.
pub fn rasen(w: &mut Werk, p: V, h: f32) {
    halme(w, p, h, 6, 0.07, true);
}
fn halme(w: &mut Werk, p: V, h: f32, n: usize, breit: f32, spitz: bool) {
    let c = V(0.4, 0.5, 0.1) * w.los.zw(0.84, 1.3);
    if !w.nah {
        for j in 0..7 {
            let d = kreis(j as f32 * 2.39 + h * 22.);
            let b = Y.kreuz(d) * (h * 0.144);
            let a = p + d * (h * 0.183);
            let e = a + Y * w.los.zw(h * 0.47, h) + d * w.los.zw(h * 0.19, h * 0.59);
            let f = c * w.los.zw(0.76, 1.35);
            w.flaeche(0.96, Pflanze, f, &[a - b, e, a + b]);
            w.flaeche(0.96, Pflanze, f, &[a + b, e, a - b]);
        }
        return;
    }
    // Slender blades that bend over, lit like the turf around them, bright at the tips.
    let danach = {
        // Whatever is built afterwards draws the same lots as from afar.
        let mut los = w.los;
        (0..21).for_each(|_| _ = los.zw(0., 1.));
        los
    };
    for j in 0..n {
        let d = kreis(j as f32 * 2.39 + h * 22.);
        let quer = Y.kreuz(d) * (h * breit);
        let a = p + d * (h * 0.2 * (j as f32 / n as f32));
        let (hoch, weit) = (w.los.zw(h * 0.5, h), w.los.zw(h * 0.15, h * 0.75));
        // Where a pointed blade is broadest it would look like an arrowhead higher up.
        let (auf, vor) = if spitz { (0.42, 0.2) } else { (0.62, 0.38) };
        let m = a + Y * (hoch * auf) + d * (weit * vor);
        let e = a + Y * hoch + d * weit;
        let f = c * w.los.zw(0.8, 1.25);
        for (l, r) in [(quer, quer * -1.), (quer * -1., quer)] {
            // Both sides look half to the sky.
            let n = |a: V, b: V, c: V| [((b - a).kreuz(c - a).eins() + Y * 0.5).eins(); 4];
            let unten = n(a + l, m + l * 0.8, m + r * 0.8);
            if spitz {
                w.gebogen(0.96, Pflanze, f * 0.72, &[a, m + l * 0.8, m + r * 0.8], &unten[1..], 0.);
            } else {
                w.gebogen(0.96, Pflanze, f * 0.72, &[a + l, m + l * 0.8, m + r * 0.8, a + r], &unten, 0.);
            }
            w.gebogen(0.96, Pflanze, V(f.0 * 1.3, f.1 * 1.18, f.2 * 1.1), &[m + l * 0.8, e, m + r * 0.8], &n(m + l * 0.8, e, m + r * 0.8), 0.);
        }
    }
    w.los = danach;
}

/// The beaten earth of a workshop: dark where people walk every day, stained where they work.
pub struct Boden {
    farbe: V,
    wege: &'static [&'static [[f32; 2]]],
    /// Middle, reach and how dark: water, tar, dung, fat.
    flecken: &'static [([f32; 2], f32, f32)],
}
impl Boden {
    /// The ways are those of the rules (regeln::werk), from the street to the work and to where the goods lie.
    pub fn von(art: Art) -> Self {
        let farbe = match art {
            Steinbruch => V(0.943, 0.821, 0.64),
            Schmiede => BODEN * 0.69,
            _ => BODEN * 1.14,
        };
        let (wege, flecken): (&[&[[f32; 2]]], &[([f32; 2], f32, f32)]) = match art {
            Salzerei => (
                &[&[[0.3, 2.9], [0.75, 1.5], [0.6, 0.5], [-0.35, 0.5]], &[[0.5, 0.3], [0.6, -0.9]]],
                &[([-0.5, 1.2], 0.75, 0.3), ([-0.2, -0.75], 0.8, 0.24), ([-1.25, 0.5], 0.75, 0.3)],
            ),
            Ochsenstall => (&[&[[0., 3.8], [0., 0.6]], &[[0., 1.], [1.05, -1.3]]], &[([0.1, -0.5], 0.95, 0.36), ([1.35, 1.7], 1., 0.32), ([-0.5, 2.3], 0.5, 0.25)]),
            Karrenschuppen => (
                &[&[[-0.8, 3.4], [-0.8, 0.]], &[[0.8, 3.4], [0.8, 0.]], &[[-1.9, 3.2], [1.9, 3.2]]],
                &[([-0.7, -0.6], 0.6, 0.42), ([0.9, -0.5], 0.5, 0.4), ([1.75, 2.3], 0.5, 0.3)],
            ),
            Saege => (&[&[[0., 3.], [0., 0.2], [-1.3, 0.3], [-1.3, -1.3], [-0.2, -1.35]], &[[0.1, 1.], [1.05, 1.3]]], &[([1.1, -0.2], 0.5, 0.2), ([-0.62, 0.2], 0.6, 0.3)]),
            Holzfaeller => (&[&[[0.2, 2.4], [0.3, 0.5]], &[[0.3, 0.5], [-0.86, -0.4]]], &[([-1.1, 1.], 0.5, 0.2)]),
            Schmiede => (&[&[[-0.3, 3.2], [-0.85, 1.9], [-0.85, 0.45], [0.2, 0.2]], &[[-0.85, 2.3], [1.5, 2.5]]], &[([0.2, 0.7], 0.9, 0.4), ([1.15, 0.2], 0.7, 0.4)]),
            Backstube => (&[&[[0., 4.4], [0., 2.4], [-1.15, 2.36]], &[[0., 2.7], [1.5, 3.3]]], &[([0., 1.9], 0.7, 0.35)]),
            Braukeller => (&[&[[0.5, 3.2], [0.72, 1.8], [0.72, 0.4], [-1.3, 0.28]]], &[([-0.4, 0.9], 0.8, 0.34), ([0.9, 0.1], 0.6, 0.28)]),
            Muehle => (&[&[[0., 4.4], [1.5, 3.7], [2.93, 2.29]], &[[0., 4.4], [-1.56, 3.7]]], &[]),
            Steinbruch => {
                (&[&[[-1., 4.6], [-1.95, 2.2], [-1.95, 0.7], [-0.6, -1.5]], &[[-1.4, -0.9], [0., 0.9], [1.56, 0.89]]], &[([1.9, 2.1], 0.9, 0.2), ([-2.3, 1.5], 1.2, 0.2)])
            }
            Foerster => (&[&[[0.2, 3.], [1.04, 2.24]], &[[0.2, 3.], [-0.9, 2.3]]], &[([1.04, 1.9], 0.6, 0.3)]),
            _ => (&[], &[]),
        };
        Self { farbe, wege, flecken }
    }
    /// The yard of the castle: from the gate to the doors, the stores and the sheds, and wet around the well.
    pub fn hof(stufe: u8) -> Self {
        let flecken = &[([2.9, 5.6], 2.6, 0.5), ([9.2, 1.6], 1.4, 0.3)];
        let wege: &[&[[f32; 2]]] = match stufe {
            0 | 1 => &[
                &[[0., 12.], [0., 6.], [1.9, 2.4]],
                &[[0., 5.5], [-3., 2.6], [-4.9, -0.5]],
                &[[1.5, 3.8], [5.2, 4.], [6.6, 5.2]],
                &[[5.2, 4.], [8.6, 0.6], [9.2, -0.4]],
                &[[-3., 2.6], [-6.5, 5.6]],
            ],
            _ => &[
                &[[0., 12.], [0., 6.], [-0.57, 1.5]],
                &[[0., 3.62], [5.5, 3.62]],
                &[[-0.3, 4.2], [-3.4, 2.5], [-4.9, -0.5]],
                &[[5.5, 3.9], [8.6, 0.9], [9.2, -0.4]],
                &[[-3.4, 2.5], [-6.5, 4.6]],
            ],
        };
        Self { farbe: BODEN * 1.5, wege, flecken }
    }
    /// The yard of another lord: worn from the gate to the middle and from there to all sides.
    pub fn fremd() -> Self {
        Self { farbe: BODEN * 1.5, wege: &[&[[0., 12.], [0., 1.]], &[[-6., 1.5], [0., 3.4], [6., 1.5]]], flecken: &[] }
    }
    /// What the floor looks like at a point.
    pub fn ton(&self, p: V) -> V {
        let strecke = |q: &[[f32; 2]]| {
            let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
            let (x, z) = (p.0 - q[0][0], p.2 - q[0][1]);
            let u = ((x * dx + z * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            (x - dx * u).hypot(z - dz * u)
        };
        let weich = |t: f32| t * t * (3. - 2. * t);
        // No straight rims: the ground is a little uneven everywhere.
        let wirr = (p.0 * 2.3 + 1.7 * (p.2 * 1.9).sin()).sin() * (p.2 * 2.7 + 1.3 * (p.0 * 1.6).cos()).sin();
        let weit = self.wege.iter().flat_map(|w| w.windows(2)).map(strecke).fold(9f32, f32::min) + 0.13 * wirr;
        let weg = 0.6 * weich((1. - (weit - 0.12) / 0.55).clamp(0., 1.));
        let nass = self.flecken.iter().map(|&(m, r, t)| t * weich((1. - (p.0 - m[0]).hypot(p.2 - m[1]) / r - 0.15 * wirr).clamp(0., 1.))).fold(0., f32::max);
        let hell = (1. - weg) * (1. - nass) * (1.1 + 0.17 * wirr);
        // Trodden and wet earth is not only darker but colder too.
        let kalt = 0.4 * (weg + nass);
        V(self.farbe.0 * hell * (1. - 0.12 * kalt), self.farbe.1 * hell, self.farbe.2 * hell * (1. + 0.3 * kalt))
    }
    /// Left and right in turn along the ways, some to and some fro, most of them half trodden out.
    fn tritte(&self, w: &mut Werk, hoch: f32, [breit, tief]: [f32; 2], huf: bool) {
        let mut los = Los(0x7217);
        for (nr, weg) in self.wege.iter().enumerate() {
            let mut links = 1.;
            for q in weg.windows(2) {
                let (a, b) = (V(q[0][0], hoch, q[0][1]), V(q[1][0], hoch, q[1][1]));
                let (lang, u) = ((b - a).lang(), (b - a).eins());
                for j in 0..(lang / 0.31) as usize {
                    links = -links;
                    if los.zw(0., 1.) < 0.2 {
                        continue;
                    }
                    let dreh = los.zw(-0.22, 0.22);
                    let u = (u + Y.kreuz(u) * dreh) * if los.zw(0., 1.) < 0.4 { -1. } else { 1. };
                    let u = u.eins();
                    let v = u.kreuz(Y);
                    let m = a + (b - a).eins() * (0.31 * j as f32 + 0.1) + Y.kreuz(b - a).eins() * (links * 0.1 + los.zw(-0.1, 0.1)) + Y * 0.0035;
                    if m.0.abs() > breit * 0.5 - 0.15 || m.2 > tief * 0.5 - 0.1 {
                        continue;
                    }
                    let c = self.ton(m) * los.zw(0.5, 0.72);
                    if huf && nr == 0 {
                        // Two toes, side by side.
                        for s in [-1., 1.] {
                            let o = m + v * (0.034 * s);
                            w.flaeche(0.934, Erde, c, &[o + u * 0.075 - v * (0.008 * s), o - u * 0.05 + v * 0.022, o - u * 0.02 + v * 0.028, o + u * 0.04 + v * 0.024]);
                            w.flaeche(0.934, Erde, c, &[o + u * 0.075 - v * (0.008 * s), o + u * 0.04 - v * 0.024, o - u * 0.02 - v * 0.028, o - u * 0.05 - v * 0.022]);
                        }
                        continue;
                    }
                    w.flaeche(0.934, Erde, c, &[m + u * 0.14, m + u * 0.09 - v * 0.042, m - v * 0.034, m + v * 0.034, m + u * 0.09 + v * 0.042]);
                    w.flaeche(0.934, Erde, c, &[m - u * 0.03 - v * 0.03, m - u * 0.1 - v * 0.026, m - u * 0.1 + v * 0.026, m - u * 0.03 + v * 0.03]);
                }
            }
        }
    }
}
/// A stain that work has left: full in the middle, and in rings it fades into the floor.
fn spur(w: &mut Werk, p: V, x: V, z: V, c: V, boden: &Boden) {
    let saum: [f32; 14] = std::array::from_fn(|_| w.los.zw(0.72, 1.05));
    let ring = |i: usize, r: f32| {
        let a = kreis(TAU * i as f32 / 14.);
        p + (x * a.0 + z * a.2) * (saum[i % 14] * r)
    };
    for i in 0..14 {
        w.flaeche(0.934, Erde, c, &[p, ring(i, 0.3), ring(i + 1, 0.3)]);
        for k in 1..4 {
            let (u, o) = (0.3 + 0.233 * (k as f32 - 1.), 0.3 + 0.233 * k as f32);
            let q = [ring(i, u), ring(i, o), ring(i + 1, o), ring(i + 1, u)];
            w.flaeche(0.934, Erde, c, &q);
            let s = (k as f32 - 1.) / 3.;
            let ton = |p: V, t: f32| c * (1. - t) + boden.ton(p) * t;
            w.toene(Erde, &[ton(q[0], s), ton(q[1], (k as f32) / 3.), ton(q[2], (k as f32) / 3.), ton(q[3], s)]);
        }
    }
}
/// A patch of trodden ground, or of what lies on a table or in an oven, there from the threshold `f` on.
pub fn fleck(w: &mut Werk, f: f32, p: V, x: V, z: V, c: V) {
    let weit: [f32; 11] = std::array::from_fn(|_| w.los.zw(0.67, 1.05));
    // Between two corners once further out, once further in: nobody treads a polygon.
    let ring: [V; 22] = std::array::from_fn(|i| {
        let a = kreis(TAU * i as f32 / 22.);
        let r = if i % 2 == 0 { weit[i / 2] } else { (weit[i / 2] + weit[(i / 2 + 1) % 11]) * if i % 4 == 1 { 0.55 } else { 0.45 } };
        p + (x * a.0 + z * a.2) * r
    });
    w.zertreten(|w| {
        for i in 0..22 {
            w.flaeche(f, Erde, c, &[p, ring[i], ring[(i + 1) % 22]]);
        }
    });
}

/// The baker works before his house, table and oven on one level.
pub const VORPLATZ: f32 = 1.45;
/// Steps before an open workshop on a slope: how many, how high, how deep, half their width. On level ground they lie in it.
/// Steep and short: where the carts are loaded one stands before them.
const STUFEN: (i32, f32, f32, f32) = (6, 0.24, 0.24, 0.76);
/// How high the step is, measured from the floor, on which somebody stands `vor` the front edge.
pub fn werkstufe(x: f32, vor: f32) -> Option<f32> {
    let (n, hoch, tief, breit) = STUFEN;
    let j = (vor / tief).floor() as i32 + 1;
    (x.abs() < breit && (1..=n).contains(&j)).then(|| -hoch * j as f32)
}
/// The ground is dug level before its floor is laid, see `ebne_hang` in the rules.
const LIEGT: f32 = 0.1;
pub fn sockel(w: &mut Werk, art: Art, b: f32, t: f32) {
    let saat = w.los;
    let hoch = if matches!(art, Saege | Holzfaeller) { 0.04 } else { 0.013 };
    let rund = matches!(art, Muehle | Wachturm);
    let boden = Boden::von(art);
    let farbe = boden.farbe;
    // A continuous foundation below the dry stone edging.
    let m = if w.nah { 40 } else { 20 };
    // Stones of one length all the way round: a long one at the corner of a slope would stick out of the grass like a wedge.
    let umriss = |a: f32| {
        let p = kreis(a);
        let bogen = if rund { 1. } else { (p.0.powi(10) + p.2.powi(10)).powf(-0.1) };
        (p, bogen, V(b * 0.5 * bogen * p.0, 0., t * 0.5 * bogen * p.2))
    };
    let mut weg = vec![0f32];
    for k in 0..480 {
        let schritt = |k: i32| umriss(k as f32 * TAU / 480.).2;
        weg.push(weg[k as usize] + (schritt(k + 1) - schritt(k)).lang());
    }
    let rand: Vec<_> = (0..m)
        .map(|i| {
            let soll = weg[480] * i as f32 / m as f32;
            let k = weg.partition_point(|&x| x <= soll).clamp(1, 480);
            let a = (k as f32 - 1. + (soll - weg[k - 1]) / (weg[k] - weg[k - 1])) * TAU / 480.;
            let (p, bogen, _) = umriss(a);
            let d = if w.nah { w.los.zw(0.066, 0.156) } else { 0.301 };
            let vorn = if art == Backstube && p.2 > 0. { VORPLATZ } else { 0. };
            V((b * 0.5 + d) * bogen * p.0, hoch, (t * 0.5 + d + vorn) * bogen * p.2)
        })
        .collect();
    for i in 0..m {
        let (a, b) = (rand[i], rand[(i + 1) % m]);
        // On a slope the lower side shows a wall of its own.
        let tief = Y * (hoch + 2.);
        if w.nah {
            // In rings, so that snow and rain end where the roof does and not along a slice of the whole floor.
            let mitte = Y * hoch;
            let auf = |p: V, t: f32| mitte + (p - mitte) * t;
            // Close enough for a trodden way to show in their tones.
            let mut lege = |q: &[V]| {
                w.zertreten(|w| w.flaeche(LIEGT, Erde, farbe, q));
                let toene: Vec<_> = q.iter().map(|&p| boden.ton(p)).collect();
                w.toene(Erde, &toene);
            };
            lege(&[mitte, auf(a, 0.12), auf(b, 0.12)]);
            for u in [0.12, 0.23, 0.34, 0.45, 0.56, 0.67, 0.78, 0.89].windows(2) {
                lege(&[auf(a, u[0]), auf(a, u[1]), auf(b, u[1]), auf(b, u[0])]);
            }
            lege(&[auf(a, 0.89), a, b, auf(b, 0.89)]);
        } else {
            w.flaeche(LIEGT, Erde, farbe * 0.88, &[Y * hoch, a, b]);
        }
        w.flaeche(LIEGT, Bruchstein, STEIN * 0.95, &[a - tief, b - tief, b, a]);
        if !w.nah || (a.2 > 0. && (a.0 + b.0).abs() < if art == Karrenschuppen { 3.5 } else { 2.26 }) || art == Steinbruch && bruch::am_fels((a + b) * 0.5) {
            continue;
        }
        let d = (b - a).kreuz(Y).eins();
        let p = (a + b) * 0.5;
        let h = w.los.zw(0.066, 0.173);
        let c = STEIN * w.los.zw(0.66, 1.076);
        let u = (b - a) * 0.489;
        let oben = p + Y * h;
        let vorne = oben + d * 0.086;
        let unten = p + d * 0.114 - Y * 0.164;
        w.flaeche(LIEGT + 0.005, Erde, c, &[unten - u, unten + u, vorne + u * 0.92, vorne - u * 0.92]);
        w.flaeche(LIEGT + 0.005, Erde, c * 1.19, &[vorne - u * 0.92, vorne + u * 0.92, oben + u * 0.89 - d * 0.123, oben - u * 0.89 - d * 0.123]);
        w.flaeche(LIEGT + 0.005, Erde, c, &[oben - u * 0.89 - d * 0.123, oben + u * 0.89 - d * 0.123, p + u - d * 0.17, p - u - d * 0.17]);
        for r in [-1., 1.] {
            let mut q = [vorne + u * (0.92 * r), unten + u * r, p + u * r - d * 0.17, oben + u * (0.89 * r) - d * 0.123];
            if r < 0. {
                q.reverse();
            }
            w.flaeche(LIEGT + 0.005, Erde, c * 0.82, &q[..3]);
            w.flaeche(LIEGT + 0.005, Erde, c * 0.82, &[q[0], q[2], q[3]]);
        }
        if i % 3 == 0 {
            stein(w, p + d * 0.073, 0.157, h * 1.227);
        }
        if i % 5 == 2 {
            stein(w, p + d * 0.052 - Y * 0.277, 0.191, 0.186);
        }
        if i % 4 == 1 {
            gras(w, p - d * 0.211, 0.284);
        }
    }
    if w.nah {
        w.zertreten(|w| boden.tritte(w, hoch, [b, if art == Backstube { t + 2. * VORPLATZ } else { t }], art == Ochsenstall));
    }
    if matches!(art, Saege | Holzfaeller | Foerster | Steinbruch) {
        let (n, h, d, breit) = STUFEN;
        for j in 1..=n {
            // All of them down to the same depth, no hollow under the upper ones.
            let hoch = h * (n - j) as f32 + 0.55;
            w.block(0.05, Bruchstein, STEIN * 1.25, V(0., hoch * 0.5 - h * n as f32 - 0.55, t * 0.5 + d * (j as f32 - 0.5)), V(2. * breit, hoch, d));
        }
    }
    if w.nah && matches!(art, Saege | Holzfaeller) {
        w.zertreten(|w| abfall(w, art, hoch, &boden));
    } else if w.nah {
        let (grund, c) = match art {
            Muehle | Backstube => (Z * (t * 0.434), KALK),
            // Salt that fell beside the bowl.
            Salzerei => (V(-0.35, 0., 1.35), KALK * 0.8),
            Steinbruch => (Z * 1.68, STEIN),
            Schmiede => (Z * 1.49, METALL * 2.52),
            _ => (Z * (t * 0.33), BODEN * 0.86),
        };
        for j in 0..4 {
            let p = grund + V(w.los.zw(-b * 0.23, b * 0.23), hoch + 0.004 + j as f32 * 0.001, w.los.zw(-0.52, 0.133));
            w.zertreten(|w| spur(w, p, X * 0.8, Z * 0.42, boden.ton(p) * 0.56 + c * 0.44, &boden));
            // Flour and soot lie as dust, thinner and thinner towards the edge.
            let staub = if matches!(art, Muehle | Backstube | Schmiede | Salzerei) { 26 } else { 0 };
            for _ in 0..staub {
                let (weit, a) = (w.los.zw(0., 1.), kreis(w.los.zw(0., TAU)));
                let q = p + V(a.0 * 0.95 * weit, 0.005, a.2 * 0.5 * weit);
                let gross = w.los.zw(0.012, 0.045) * (1.2 - 0.7 * weit);
                let ecken: [V; 7] = std::array::from_fn(|k| q + kreis(TAU * k as f32 / 7.) * (gross * w.los.zw(0.7, 1.15)));
                w.flaeche(0.934, Erde, farbe * (0.25 + 0.45 * weit) + c * (0.75 - 0.45 * weit), &ecken);
            }
            // Chips of stone, like those round the block in work.
            for _ in 0..if art == Steinbruch { 7 } else { 0 } {
                let q = p + V(w.los.zw(-0.71, 0.71), 0., w.los.zw(-0.325, 0.217));
                let r = w.los.zw(0.018, 0.05);
                gewerbe::bruchstueck(w, 0.934, q, r, V(1.25, 1.15, 1.), true);
            }
        }
    }
    w.los = saat;
}

/// Sawdust or chips where they fall: a flat drift with a ragged rim that thins out into the floor.
/// Every corner has its own tone, so that neither rim nor facets show.
pub fn wehe(w: &mut Werk, m: V, x: f32, z: f32, h: f32, c: V, boden: &Boden) {
    const N: usize = 26;
    let los: [f32; 4] = std::array::from_fn(|_| w.los.zw(0., TAU));
    let saum = |a: f32| 0.82 + 0.1 * (2. * a + los[0]).sin() + 0.08 * (5. * a + los[1]).sin() + 0.05 * (9. * a + los[2]).sin();
    // Share of the way out, height, how much of the floor shows through, how steep.
    const RING: [(f32, f32, f32, f32); 5] = [(0.22, 0.94, 0., 0.6), (0.45, 0.62, 0.08, 1.5), (0.68, 0.25, 0.35, 1.4), (0.86, 0.07, 0.75, 0.7), (1., 0., 1., 0.2)];
    let punkt = |i: usize, k: usize| {
        let a = TAU * (i % N) as f32 / N as f32;
        let (r, y, ..) = RING[k];
        let y = y * (1. + 0.16 * (3. * a + los[3] + 7. * r).sin());
        m + V(a.sin() * x, 0., a.cos() * z) * (r * saum(a)) + Y * (0.003 + h * y)
    };
    let ton = |i: usize, k: usize| {
        let t = RING[k].2;
        let bunt = 1. + 0.09 * ((i % N) as f32 * 2.4 + k as f32 * 1.7).sin();
        c * ((1. - t) * bunt) + boden.ton(punkt(i, k)) * t
    };
    let hang = |i: usize, k: usize| {
        let a = TAU * (i % N) as f32 / N as f32;
        V(a.sin() * RING[k].3 * h / x, 1., a.cos() * RING[k].3 * h / z).eins()
    };
    // One picture over the whole drift and round slopes, or its slices would show like a star.
    let mut lege = |p: &[V], n: &[V], c: &[V]| {
        w.gebogen(0.934, Erde, c[0], p, n, 0.);
        w.toene(Erde, c);
        w.bild(Erde, &p.iter().map(|q| [q.0, -q.2]).collect::<Vec<_>>());
    };
    for i in 0..N {
        lege(&[m + Y * (h + 0.003), punkt(i, 0), punkt(i + 1, 0)], &[Y, hang(i, 0), hang(i + 1, 0)], &[c, ton(i, 0), ton(i + 1, 0)]);
        for k in 1..RING.len() {
            let ecken = [(i, k - 1), (i, k), (i + 1, k), (i + 1, k - 1)];
            lege(&ecken.map(|(i, k)| punkt(i, k)), &ecken.map(|(i, k)| hang(i, k)), &ecken.map(|(i, k)| ton(i, k)));
        }
    }
}
/// What saw and axe leave on the floor.
fn abfall(w: &mut Werk, art: Art, hoch: f32, grund: &Boden) {
    let mehl = V(2.5, 1.62, 0.82);
    let boden = Y * hoch;
    if art == Saege {
        // Below the cut, as far as it goes.
        wehe(w, boden + V(-0.6, 0., -0.45), 0.72, 0.52, 0.075, mehl, grund);
        // Slabs with the bark on, the first cut of every trunk.
        for (i, (x, z, s)) in [(-1.62, 1.62, 0.03), (-1.38, 1.57, -0.05), (-1.51, 1.6, 0.02)].into_iter().enumerate() {
            let y = hoch + if i == 2 { 0.1 } else { 0.012 };
            let l = V(s, 0., 0.62 - 0.05 * i as f32);
            schwarte(w, V(x, y, z), l, 0.115);
        }
    } else {
        wehe(w, boden + V(0.3, 0., -0.05), 1.0, 0.82, 0.03, mehl * 0.7, grund);
    }
    // Chips lie thick near the work and lose themselves towards the yard.
    let (m, x, z, n) = if art == Saege { (V(-0.25, 0., 0.1), 1.3, 1.1, 40) } else { (V(0.3, 0., 0.05), 1.25, 1.05, 62) };
    for _ in 0..n {
        let (a, weit) = (kreis(w.los.zw(0., TAU)), w.los.zw(0.12, 1.).powf(0.8));
        let q = boden + m + V(a.0 * x * weit, 0.03 + 0.012 * (1. - weit), a.2 * z * weit);
        let gross = if art == Saege { w.los.zw(0.018, 0.045) } else { w.los.zw(0.03, 0.075) };
        let u = kreis(w.los.zw(0., TAU));
        let v = u.kreuz(Y) * (gross * w.los.zw(0.3, 0.55));
        let u = u * gross;
        let kipp = Y * w.los.zw(0.004, 0.02);
        let c = if w.los.zw(0., 1.) < 0.22 { V(0.36, 0.2, 0.11) } else { mehl * w.los.zw(0.55, 0.95) };
        w.flaeche(0.934, Erde, c, &[q - u - v * 0.7 - kipp, q - u * 0.8 + v - kipp * 0.6, q + u + v * 0.6 + kipp, q + u * 0.9 - v + kipp]);
    }
}
/// A slab: flat where the saw went, round and rough on the other side. `l` is half its length.
fn schwarte(w: &mut Werk, m: V, l: V, r: f32) {
    let quer = Y.kreuz(l).eins();
    let bogen: Vec<V> = (0..=5).map(|i| (i as f32 / 5. * PI).sin_cos()).map(|(s, c)| quer * (r * c) + Y * (r * 0.72 * s)).collect();
    for p in bogen.windows(2) {
        w.flaeche(0.936, Balken, EICHE * 0.85, &[m - l + p[1], m + l + p[1], m + l + p[0], m - l + p[0]]);
    }
    let kopf = |s: f32| bogen.iter().map(|&p| m + l * s + p).collect::<Vec<_>>();
    w.flaeche(0.936, Balken, HOLZ * 1.2, &kopf(1.));
    let mut vorn = kopf(-1.);
    vorn.reverse();
    w.flaeche(0.936, Balken, HOLZ * 1.2, &vorn);
}

pub fn weide(w: &mut Werk) {
    let trog = V(3.756, 0., 3.583);
    if !w.nah {
        return;
    }
    for j in 0..54 {
        let p = V(w.los.zw(-6.46, 6.46), 0., w.los.zw(-6.46, 6.46));
        if (p - trog).lang() < 2.1 || (p.0.abs() < 1.6 && p.2 > 3.7) || (p.0 < -0.5 && p.2 < -1.3) {
            continue;
        }
        let h = w.los.zw(0.146, 0.394);
        gras(w, p, h);
        if h > 0.27 {
            for _ in 0..2 {
                let q = p + kreis(w.los.zw(0., TAU)) * w.los.zw(0.115, 0.33);
                gras(w, q, h * 0.763);
            }
        }
        if h > 0.331 {
            let a = p + Y * (1.37 * h);
            // Clover, and none of it under the snow.
            w.pflanze(j, |w| {
                w.laub(p, a, GRUEN, 0.03);
                w.kranz(0.984, Pflanze, V(0.884, 0.218, 0.583), a, &[(0.026, -0.052), (0.063, 0.018), (0., 0.089)], 5);
            });
        }
    }
}

/// How far the paving reaches at an angle: a square with soft corners and a ragged edge.
fn pflasterrand(a: f32) -> f32 {
    let d = kreis(a);
    8.75 * (d.0.abs().powi(5) + d.2.abs().powi(5)).powf(-0.2) + 0.17 * (5. * a + 1.).sin() + 0.12 * (11. * a).sin() + 0.07 * (23. * a + 2.).sin()
}
/// Height under a hoof, including the raised border. Ease down across the width of the hoof.
pub fn markttritt([x, z]: [f32; 2]) -> f32 {
    let r = x.hypot(z);
    if r < 8. {
        return 0.06;
    }
    let bis = pflasterrand(x.atan2(z)) - r;
    0.064 * ((bis + 0.12) / 0.16).clamp(0., 1.)
}
/// The drain leaves the well between two pitches.
const RINNE: f32 = 1.1236;

/// Worn stone is darker than new: people and stalls stand out from it in the noon sun.
const TON: V = V(0.71, 0.74, 0.80);
fn getreten(c: V) -> V {
    V(c.0 * TON.0, c.1 * TON.1, c.2 * TON.2)
}
/// How broad the row of border stones is that holds the paving together.
const BORD: f32 = 0.32;
/// Flagstones laid in rings round the well, warm and uneven, with sand and grass in the joints. The last ring is cut to the border.
fn pflaster(w: &mut Werk) {
    let sand = V(0.55, 0.39, 0.24);
    let unten = 0.028;
    let n = if w.nah { 72 } else { 36 };
    let p = |i: usize, r: f32, y: f32| kreis(TAU * i as f32 / n as f32) * (pflasterrand(TAU * i as f32 / n as f32) + r) + Y * y;
    // From afar joints and stones run into one tone.
    let grund = if w.nah { sand } else { getreten(V(1.22, 0.86, 0.55)) };
    for i in 0..n {
        // In rings: a face is under a roof as a whole or not at all, and no snow lies there (`gedeckt`).
        let ring = |i: usize, r: f32| kreis(TAU * i as f32 / n as f32) * r + Y * unten;
        let kreise = [0., 1.72, 3.3, 5., 6.7, 8.1];
        w.flaeche(0.051, Erde, grund, &[Y * unten, ring(i, kreise[1]), ring(i + 1, kreise[1])]);
        for k in kreise[1..].windows(2) {
            w.flaeche(0.051, Erde, grund, &[ring(i, k[0]), ring(i, k[1]), ring(i + 1, k[1]), ring(i + 1, k[0])]);
        }
        w.flaeche(0.051, Erde, grund, &[ring(i, 8.1), p(i, 0., unten), p(i + 1, 0., unten), ring(i + 1, 8.1)]);
        w.flaeche(0.051, Erde, sand * 0.9, &[p(i, 0.3, -0.25), p(i + 1, 0.3, -0.25), p(i + 1, 0., unten), p(i, 0., unten)]);
    }
    let (r0, breit) = (1.76, 0.58);
    let rot = [0, 6, 11];
    if !w.nah {
        // The joints between the rings, barely darker.
        for ring in 1..=12 {
            let r = r0 + ring as f32 * breit;
            for i in 0..30 {
                let (a, b) = (TAU * i as f32 / 30., TAU * (i + 1) as f32 / 30.);
                if pflasterrand(a).min(pflasterrand(b)) < r + 0.1 {
                    continue;
                }
                let y = Y * (unten + 0.012);
                w.flaeche(0.06, Erde, grund * 0.55, &[kreis(a) * (r - 0.045) + y, kreis(a) * r + y, kreis(b) * r + y, kreis(b) * (r - 0.045) + y]);
            }
        }
        for i in 0..n {
            let y = unten + 0.02;
            w.flaeche(0.06, Erde, getreten(V(1.06, 0.84, 0.6)), &[p(i, -BORD, y), p(i, 0.04, y), p(i + 1, 0.04, y), p(i + 1, -BORD, y)]);
        }
        for r in [r0 + 0.02, r0 + 6. * breit] {
            for i in 0..20 {
                let (a, b) = (kreis(TAU * i as f32 / 20.), kreis(TAU * (i + 1) as f32 / 20.));
                let y = Y * (unten + 0.012);
                w.flaeche(0.06, Erde, getreten(V(1., 0.5, 0.28)), &[a * r + y, a * (r + breit - 0.05) + y, b * (r + breit - 0.05) + y, b * r + y]);
            }
        }
        return;
    }
    let quer = Y.kreuz(kreis(RINNE));
    for ring in 0..18 {
        let r = r0 + ring as f32 * breit;
        let zahl = (TAU * (r + breit * 0.5) / 0.8).round();
        let dreh = w.los.zw(0., 1.);
        for i in 0..zahl as i32 {
            let a = TAU * (i as f32 + dreh) / zahl;
            let m = kreis(a) * (r + breit * 0.5);
            let halb = TAU / zahl * 0.5;
            // How much of this ring there is before the border, at both ends of the stone.
            let innen = |a: f32| pflasterrand(a) - BORD - 0.03;
            let bleibt = [-halb, halb].map(|s| innen(a + s) - r);
            let d = pflasterrand(a) - r - breit;
            if (m.punkt(quer).abs() < 0.72 && m.punkt(kreis(RINNE)) > 0.) || bleibt[0].max(bleibt[1]) < 0.1 {
                continue;
            }
            // Here and there one is gone, or was never cut.
            if bleibt[0].min(bleibt[1]) < 0.05 || w.los.zw(0., 1.) < 0.10 * (1. - d / 1.6) {
                if w.los.zw(0., 1.) < 0.7 {
                    let (h, q) = (w.los.zw(0.09, 0.2), r + 0.5 * bleibt[0].max(bleibt[1]).min(breit));
                    gras(w, kreis(a) * q.min(innen(a)) + Y * 0.02, h);
                }
                continue;
            }
            let c = if rot.contains(&ring) {
                V(1.16, 0.62, 0.39) * w.los.zw(0.85, 1.12)
            } else {
                [V(1.62, 1.2, 0.78), V(1.46, 1.02, 0.63), V(1.3, 1.02, 0.74), V(1.58, 1.08, 0.62), V(1.22, 0.82, 0.54), V(1.12, 0.94, 0.76)][w.los.zw(0., 5.99) as usize]
                    * w.los.zw(0.84, 1.06)
            };
            // Half the town walks here: the snow lies whole only in the joints.
            w.zertreten(|w| stein_platte(w, getreten(c), unten, |s, t| kreis(a + s * halb) * (r + breit.min(innen(a + s * halb) - r) * (0.5 + 0.5 * t))));
            if w.los.zw(0., 1.) < if d < 1.2 { 0.4 } else { 0.05 } {
                let h = w.los.zw(0.07, 0.16);
                let weit = r + breit.min(bleibt[1]) * w.los.zw(0.1, 0.9);
                gras(w, kreis(a + halb) * weit + Y * 0.02, h);
            }
        }
    }
    rinne(w, quer, unten);
    // The border, stone by stone along the ragged edge.
    let mut a = 0f32;
    while a < TAU - 0.02 {
        let b = (a + w.los.zw(0.42, 0.74) / pflasterrand(a)).min(TAU);
        let b = if TAU - b < 0.03 { TAU } else { b };
        let c = getreten(V(1.16, 0.93, 0.68) * w.los.zw(0.8, 1.08));
        w.zertreten(|w| bordstein(w, c, unten, [a + 0.0015, b - 0.0015]));
        a = b;
    }
}
/// One stone of the border, from the angle `a` to `b`: it reaches down into the ground outside.
fn bordstein(w: &mut Werk, c: V, unten: f32, [a, b]: [f32; 2]) {
    let hoch = unten + w.los.zw(0.03, 0.05);
    let kipp = w.los.zw(-0.006, 0.006);
    let aus = 0.05 + w.los.zw(-0.02, 0.03);
    let p = |a: f32, r: f32, y: f32| kreis(a) * (pflasterrand(a) + r) + Y * y;
    let f = 0.055 + 0.03 * w.los.zw(0., 1.);
    let kante = 0.022;
    let (h, g) = (hoch + kipp, hoch - kipp);
    let i = kante / pflasterrand(a);
    // Its top, then the worn rim all round and the sides below it.
    w.flaeche(f, Erde, c, &[p(a + i, -BORD + kante, h), p(a + i, aus - kante, h), p(b - i, aus - kante, g), p(b - i, -BORD + kante, g)]);
    w.flaeche(f, Erde, c * 0.84, &[p(a + i, aus - kante, h), p(a, aus, h - kante), p(b, aus, g - kante), p(b - i, aus - kante, g)]);
    w.flaeche(f, Erde, c * 0.66, &[p(a, aus, h - kante), p(a, aus, -0.2), p(b, aus, -0.2), p(b, aus, g - kante)]);
    w.flaeche(f, Erde, c * 0.72, &[p(b - i, -BORD + kante, g), p(b, -BORD, unten), p(a, -BORD, unten), p(a + i, -BORD + kante, h)]);
    w.flaeche(f, Erde, c * 0.74, &[p(a + i, -BORD + kante, h), p(a, -BORD, unten), p(a, aus, h - kante), p(a + i, aus - kante, h)]);
    w.flaeche(f, Erde, c * 0.74, &[p(b - i, aus - kante, g), p(b, aus, g - kante), p(b, -BORD, unten), p(b - i, -BORD + kante, g)]);
}

/// One worn flagstone. `ort` maps the square from -1 to 1 to the ground.
fn stein_platte(w: &mut Werk, c: V, unten: f32, ort: impl Fn(f32, f32) -> V) {
    let hoch = unten + w.los.zw(0.022, 0.036);
    let ecken = [(-0.88, -0.9), (0.88, -0.9), (1.02, 0.1), (0.88, 0.9), (-0.88, 0.92), (-1.02, -0.1)];
    let ecken = ecken.map(|(s, t)| (s + w.los.zw(-0.04, 0.03), t + w.los.zw(-0.07, 0.05)));
    let kipp = (w.los.zw(-0.004, 0.004), w.los.zw(-0.004, 0.004));
    let oben = ecken.map(|(s, t)| ort(s * 0.93, t * 0.9) + Y * (hoch + s * kipp.0 + t * kipp.1));
    // Seen from above the ring runs the other way round.
    let fuss = ecken.map(|(s, t)| ort(s, t) + Y * (unten - 0.004));
    let mut deckel = oben;
    deckel.reverse();
    let f = 0.055 + 0.03 * w.los.zw(0., 1.);
    let auf = (oben[1] - oben[0]).kreuz(oben[3] - oben[0]).1 > 0.;
    w.flaeche(f, Erde, c, &if auf { oben } else { deckel });
    for i in 0..6 {
        let j = (i + 1) % 6;
        w.flaeche(f, Erde, c * 0.72, &if auf { [fuss[i], fuss[j], oben[j], oben[i]] } else { [fuss[j], fuss[i], oben[i], oben[j]] });
    }
}

/// A shallow channel of hollowed stones between two rows of flat ones.
fn rinne(w: &mut Werk, quer: V, unten: f32) {
    let lang = kreis(RINNE);
    let ende = pflasterrand(RINNE) - 0.35;
    let zahl = ((ende - 1.74) / 0.56) as i32;
    let schritt = (ende - 1.74) / zahl as f32;
    for i in 0..zahl {
        let m = 1.74 + (i as f32 + 0.5) * schritt;
        for s in [-1., 1.] {
            let c = V(1.4, 1.02, 0.66) * w.los.zw(0.82, 1.1);
            w.zertreten(|w| stein_platte(w, getreten(c), unten, |x, y| lang * (m + x * schritt * 0.5) + quer * (s * 0.4 + y * 0.22)));
            // The bed falls towards the middle.
            let p = |x: f32, q: f32, y: f32| lang * (m + x * schritt * 0.49) + quer * (s * q) + Y * (unten + y);
            let c = getreten(V(0.98, 0.76, 0.54)) * w.los.zw(0.86, 1.08);
            let mut q = [p(-1., 0.185, 0.02), p(1., 0.185, 0.02), p(1., 0., 0.003), p(-1., 0., 0.003)];
            if (q[1] - q[0]).kreuz(q[2] - q[0]).1 < 0. {
                q.reverse();
            }
            w.flaeche(0.07, Erde, c, &q);
        }
    }
    let m = lang * (ende + 0.1) + Y * (unten + 0.012);
    w.lokal(m, quer, |w| {
        w.block(0.075, Erde, METALL * 2., X * 0., V(0.5, 0.02, 0.36));
        for j in -2..=2 {
            w.block(0.94, Eisen, METALL * 4., V(j as f32 * 0.1, 0.018, 0.), V(0.045, 0.03, 0.38));
        }
    });
}

/// Keeps the six interchangeable pitches and the approaches to the well open.
pub fn markt(w: &mut Werk, bau: &mut Bau) {
    pflaster(w);
    brunnen::marktbrunnen(w, bau);
    for i in 0..6 {
        let a = i as f32 * 1.047 + 0.6;
        bau.platz("stand", kreis(a) * (5.8 - 0.372) + Y * 0.044, a + PI);
    }
    let boden = 0.03;
    // Behind every pitch stand an ox and a wagon: whatever is fixed keeps to the gaps between them.
    marktkreuz(w, V(-8.45, boden, -4.1));
    linde(w, V(-7.8, boden, 6.05));
    waage(w, V(7.5, 0.044, 5.95));
    // Seats and tubs of flowers along the edge, looking at the well.
    for (x, z, a) in BAENKE {
        w.lokal(V(x, boden, z), Y.kreuz(kreis(a)), ruhebank);
    }
}
const BAENKE: [(f32, f32, f32); 3] = [(8.4, -4.2, -PI * 0.36), (-0.9, -8.75, 0.), (0.7, 8.75, PI)];
/// Where a tub of flowers stands and how high over the floor, 0 for the bare ground. The game puts it there: what grows in it depends on the season.
pub fn zuberplaetze(art: Art) -> Vec<[f32; 3]> {
    match art {
        // One beside every bench.
        Marktplatz => BAENKE.map(|(x, z, a)| (V(x, 0.03, z) + Y.kreuz(kreis(a)) * 1.32).ort()).to_vec(),
        // On the ground before the steps: no tread is broad enough.
        Marktkreuz => [-1.72, 1.72].map(|x| [x, 0., 1.]).to_vec(),
        _ => vec![],
    }
}
/// One step round a stone, with eight corners: hewn blocks, `je` to each side, from `innen` to `r`, their top at `y`.
pub fn stufe(w: &mut Werk, f: f32, p: V, [innen, r]: [f32; 2], y: f32, hoch: f32, je: usize) {
    // The joints are what one sees of the core.
    w.kranz(f, Erde, WERKSTEIN * 0.42, p, &[(r - 0.022, y - hoch), (r - 0.022, y - 0.014), (0., y - 0.014)], 8);
    // The corners of the core, or it comes out through the blocks in the middle of every side.
    let ecke = |i: usize| kreis(TAU * (i as f32 - 0.5) / 8.);
    for i in 0..8 {
        for j in 0..if w.nah { je } else { 1 } {
            let c = turm::steinton(w) * 0.8;
            let fuge = 0.011 / (r * 0.765);
            let anteil = |j: usize| j as f32 / if w.nah { je as f32 } else { 1. };
            let (s, e) = (anteil(j) + fuge, anteil(j + 1) - fuge);
            let y = y + w.los.zw(-0.007, 0.005);
            let l = |t: f32, r: f32, y: f32| p + (ecke(i) + (ecke(i + 1) - ecke(i)) * t) * r + Y * y;
            let kante = 0.028;
            w.flaeche(f, Erde, c, &[l(s, r - kante, y), l(e, r - kante, y), l(e, innen, y), l(s, innen, y)]);
            w.flaeche(f, Erde, c * 1.06, &[l(s, r, y - kante), l(e, r, y - kante), l(e, r - kante, y), l(s, r - kante, y)]);
            w.flaeche(f, Erde, c * 0.9, &[l(s, r, y - hoch), l(e, r, y - hoch), l(e, r, y - kante), l(s, r, y - kante)]);
        }
    }
}

/// A plank on two hewn stones.
fn ruhebank(w: &mut Werk) {
    for r in [-1., 1.] {
        w.block(0.3, Erde, WERKSTEIN * 0.9, V(r * 0.62, 0.19, 0.), V(0.26, 0.44, 0.36));
    }
    for z in if w.nah { &[-0.11, 0.11][..] } else { &[0.] } {
        let c = HOLZ * w.los.zw(0.85, 1.1);
        w.block(0.92, Brett, c, V(0., 0.445, *z), V(1.8, 0.08, if w.nah { 0.2 } else { 0.42 }));
    }
}

/// What grows in a tub.
#[derive(Clone, Copy, PartialEq)]
pub enum Kuebel {
    Tulpen,
    Astern,
    Tanne,
}
/// Half a barrel with something green in it.
pub fn zuber(w: &mut Werk, p: V, was: Kuebel) {
    w.kranz(0.9, Brett, HOLZ * 0.85, p, &[(0.27, -0.02), (0.33, 0.4), (0.28, 0.4), (0.27, 0.34), (0., 0.34)], if w.nah { 14 } else { 5 });
    if !w.nah {
        match was {
            Kuebel::Tanne => w.kranz(0.99, Tuch, fest::TANNE * 1.2, p, &[(0.27, 0.34), (0.36, 0.37), (0., 1.22)], 6),
            _ => w.pflanze(0, |w| {
                // Green below, and on top what all the blossoms make together.
                let bunt = if was == Kuebel::Astern { V(0.55, 0.2, 0.42) } else { V(0.75, 0.42, 0.16) };
                w.kranz(0.99, Pflanze, GRUEN, p, &[(0.34, 0.36), (0.345, 0.5)], 6);
                w.kranz(0.99, Pflanze, bunt, p, &[(0.345, 0.5), (0.26, 0.6), (0., 0.66)], 6);
            }),
        }
        return;
    }
    for y in [0.07, 0.29] {
        let r = 0.272 + y * 0.145;
        w.kranz(0.905, Eisen, METALL * 1.8, p, &[(r + 0.004, y), (r + 0.013, y + 0.045)], 14);
    }
    if was == Kuebel::Astern {
        // A cushion of small heads, each with a yellow eye.
        for j in 0..34 {
            let q = ((j as f32 + 0.5) / 34.).sqrt();
            let d = kreis(j as f32 * 2.4) * (0.34 * q);
            let (a, b) = (p + d * 0.7 + Y * 0.31, p + d + Y * (0.6 - 0.2 * q * q + w.los.zw(-0.03, 0.03)));
            let gruen = V(0.09, 0.2, 0.05) * w.los.zw(0.7, 1.3);
            let bunt = [V(0.62, 0.22, 0.95), V(0.8, 0.1, 0.28), V(1.35, 0.62, 0.08), V(0.95, 0.42, 0.85)][j % 4] * w.los.zw(0.85, 1.15);
            w.pflanze(j, |w| {
                w.laub(a, b, gruen, 0.075);
                w.kranz(0.99, Pflanze, bunt, b, &[(0.012, -0.022), (0.05, 0.006), (0.018, 0.018)], 7);
                w.kranz(0.992, Pflanze, V(1.5, 0.95, 0.1), b, &[(0.018, 0.016), (0., 0.024)], 5);
            });
        }
        return;
    }
    if was == Kuebel::Tanne {
        // A little fir, its boughs shorter and steeper from tier to tier.
        w.kranz(0.95, Balken, V(0.15, 0.1, 0.065), p, &[(0.025, 0.3), (0.008, 0.9)], 5);
        for i in 0..7 {
            let (r, y, n) = (0.36 - 0.045 * i as f32, 0.6 + 0.1 * i as f32, 9 - i / 2);
            for j in 0..n {
                let d = kreis(TAU * (j as f32 + w.los.zw(-0.15, 0.15)) / n as f32 + i as f32 * 1.1);
                let (t, r) = (Y.kreuz(d), r * w.los.zw(0.85, 1.12));
                // The snow lies on the bough and slides off its tip.
                let innen = p + Y * (y + 0.02);
                let mitte = p + d * (r * 0.64) + Y * (y - 0.08);
                let spitze = p + d * r + Y * (y - 0.27 + 0.015 * i as f32);
                let (l, q) = (mitte - t * (r * 0.38), mitte + t * (r * 0.38));
                let c = fest::TANNE * w.los.zw(0.55, 1.1);
                if j % 2 == 0 {
                    // Needles, or it is folded out of paper.
                    fest::zweig(w, 0.99, mitte, (spitze - mitte + d * 0.05).eins(), Y, 0.13 + 0.25 * r, c * 1.3);
                }
                for ([a, b, e], hell) in [([innen, l, q], 0.85), ([l, spitze, q], 1.15)] {
                    w.flaeche(0.99, Tuch, c * hell, &[a, b, e]);
                    w.flaeche(0.99, Tuch, c * 0.5, &[a, e, b]);
                }
            }
        }
        return;
    }
    for j in 0..18 {
        let d = kreis(j as f32 * 2.4) * (0.27 * ((j as f32 + 0.5) / 18.).sqrt());
        let (a, h) = (p + d + Y * 0.32, w.los.zw(0.16, 0.34));
        let b = a + d * 0.35 + Y * h;
        let gruen = V(0.17, 0.36, 0.04) * w.los.zw(0.6, 1.3);
        let bunt = [V(1.5, 0.12, 0.05), V(1.7, 0.95, 0.08), V(1.9, 1.7, 1.35), V(1.2, 0.2, 0.5)][j % 4];
        w.pflanze(j, |w| {
            w.laub(a, b, gruen, 0.1);
            if j % 3 != 0 {
                w.laub(b - Y * 0.03, b + Y * 0.05, bunt, 0.062);
            }
        });
    }
}

/// A little house for a saint nobody remembers the name of, on a column with steps.
fn marktkreuz(w: &mut Werk, p: V) {
    let n = if w.nah { 8 } else { 6 };
    for (i, r) in [1.08f32, 0.83, 0.58].into_iter().enumerate() {
        let y = i as f32 * 0.2;
        stufe(w, 0.114 + 0.01 * i as f32, p, [r - 0.3, r], y + 0.2, 0.3, 2 - i / 2);
    }
    w.kranz(0.2, Erde, SAND * 1.05, p, &[(0.27, 0.58), (0.27, 0.86), (0.17, 0.98), (0.145, 2.35), (0.2, 2.42), (0.3, 2.55), (0.3, 2.64), (0., 2.64)], n);
    if w.nah {
        w.kranz(0.21, Erde, ROSTSTEIN * 1.2, p, &[(0.155, 1.6), (0.21, 1.64), (0.21, 1.72), (0.15, 1.76)], n);
    }
    w.block(0.3, Erde, HONIG * 0.8, p + Y * 2.94, V(0.34, 0.62, 0.34));
    for i in 0..4 {
        turm::rundum(w, p, PI * (0.25 + 0.5 * i as f32), 0.27, |w| w.block(0.32, Balken, BLAUHOLZ, Y * 2.94, V(0.07, 0.62, 0.07)));
        if w.nah {
            turm::rundum(w, p, PI * 0.5 * i as f32, 0.18, |w| {
                // A golden figure in every niche.
                w.flaeche(0.96, Eisen, GOLD, &[V(-0.09, 2.7, 0.), V(0.09, 2.7, 0.), V(0.045, 3., 0.), V(-0.045, 3., 0.)]);
                w.rund(0.962, Eisen, GOLD, V(0., 3.06, -0.03), V(0., 3.06, 0.015), 0.055);
            });
        }
    }
    turm::kegel(w, p + Y * 3.27, 0.52, 0.85, Ziegel, DACHROT);
    let s = p + Y * 4.55;
    w.brett(0.996, GOLD, s, s + Y * 0.42, 0.045);
    w.block(1., Eisen, GOLD, s + Y * 0.27, V(0.26, 0.045, 0.045));
}

/// The seat round the lime tree everyone meets under. The tree itself belongs to the wood, that knows the seasons.
fn linde(w: &mut Werk, p: V) {
    w.kranz(0.06, Erde, V(0.5, 0.34, 0.2), p, &[(0.98, 0.), (0.9, 0.035), (0., 0.06)], if w.nah { 16 } else { 6 });
    // The seat goes round in eight planks.
    let k = 8;
    for i in 0..k {
        turm::rundum(w, p, TAU * i as f32 / k as f32, 0.72, |w| {
            let c = HOLZ * w.los.zw(0.85, 1.1);
            w.block(0.92, Brett, c, Y * 0.45, V(0.6, 0.07, 0.34));
        });
        if w.nah {
            w.pfahl(0.9, p + kreis(TAU * (i as f32 + 0.5) / k as f32) * 0.76, 0.44, 0.1);
        }
    }
    if !w.nah {
        w.kranz(0.9, Balken, EICHE, p, &[(0.6, 0.), (0.6, 0.42)], 6);
    }
}

/// The town scales. They are right, more or less.
fn waage(w: &mut Werk, p: V) {
    let messing = V(0.98, 0.5, 0.11);
    w.block(0.126, Erde, WERKSTEIN * 0.9, p + Y * 0.118, V(0.609, 0.236, 0.571));
    w.pfahl(0.317, p + Y * 0.227, 1.969, 0.179);
    let m = p + V(0., 1.978, 0.171);
    w.brett(0.413, HOLZ, m - Z * 0.409, m + Z * 0.117, 0.13);
    w.brett(0.524, METALL, m - X * 1.117, m + X * 1.117, 0.064);
    if w.nah {
        w.rund(0.55, Eisen, messing, m + Z * 0.102, m + Z * 0.152, 0.091);
        w.brett(0.551, METALL, m + Z * 0.133, m + Z * 0.133 - Y * 0.349, 0.029);
        w.block(0.36, Balken, HOLZ, p + Y * 2.222, V(0.262, 0.104, 0.27));
        w.kranz(0.369, Eisen, messing, p, &[(0.06, 2.27), (0.075, 2.29), (0.05, 2.315), (0.09, 2.35), (0.105, 2.39), (0.085, 2.435), (0.035, 2.47), (0.016, 2.53), (0., 2.55)], 16);
    }
    for r in [-1., 1.] {
        let a = m + X * (r * 0.902);
        let b = a - Y * 0.765;
        if !w.nah {
            w.kranz(0.712, Eisen, messing, b, &[(0., -0.12), (0.3, -0.03), (0.3, 0.), (0., -0.09)], 5);
            w.brett(0.651, METALL, a, b, 0.03);
            continue;
        }
        // A beaten bowl with a rolled rim, on three chains. The wind weighs along.
        w.haengend(2 + (r > 0.) as usize, a, 0.45, |w| {
            w.kranz(0.712, Tuch, messing, b, &[(0., -0.12), (0.13, -0.108), (0.23, -0.07), (0.292, -0.012), (0.31, 0.004), (0.3, 0.016), (0.282, 0.004)], 20);
            w.kranz(0.712, Tuch, messing * 0.8, b, &[(0.282, 0.004), (0.22, -0.056), (0.12, -0.092), (0., -0.102)], 20);
            for j in 0..3 {
                let (von, nach) = (a - Y * 0.03, b + kreis(TAU * j as f32 / 3.) * 0.296);
                for k in 0..13 {
                    let t = |k: i32| von + (nach - von) * (k as f32 / 13.);
                    let glied = kreis(TAU * j as f32 / 3. + if k % 2 == 0 { 0. } else { PI / 2. }) * 0.013;
                    w.balken(0.651, Tuch, METALL * 2.2, t(k) + glied * 0.4, t(k + 1) + glied * 0.4, 0.012, 0.012);
                }
            }
        });
        w.rund(0.64, Eisen, METALL * 1.6, a - Z * 0.02, a + Z * 0.02, 0.03);
    }
}
