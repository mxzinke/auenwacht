use super::*;
use std::ops::{Add, Mul, Neg, Sub};
#[derive(Clone, Copy, Debug)]
pub struct V(pub f32, pub f32, pub f32);
pub const X: V = V(1., 0., 0.);
pub const Y: V = V(0., 1., 0.);
pub const Z: V = V(0., 0., 1.);
impl Add for V {
    type Output = Self;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: V) -> V {
        self + (-b)
    }
}
impl Neg for V {
    type Output = Self;
    fn neg(self) -> V {
        self * (-1.)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl V {
    pub fn kreuz(self, b: V) -> V {
        V(self.1 * b.2 - self.2 * b.1, self.2 * b.0 - self.0 * b.2, self.0 * b.1 - self.1 * b.0)
    }
    pub fn punkt(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn lang(self) -> f32 {
        self.punkt(self).sqrt()
    }
    pub fn eins(self) -> V {
        self * (1. / self.lang())
    }
    pub fn ort(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
}
pub const EICHE: V = V(0.31, 0.142, 0.073);
pub const KALK: V = V(2.55, 1.95, 1.15);
pub const ROT: V = V(0.33, 0.085, 0.040);
// Tarred shingle in the sun: a warm brown.
pub const GRAUHOLZ: V = V(0.5, 0.235, 0.115);
pub const STEIN: V = V(0.86, 0.66, 0.475);
pub const BODEN: V = V(0.72, 0.49, 0.31);
#[derive(Clone, Copy)]
pub struct Los(pub u64);
impl Los {
    pub fn zw(&mut self, a: f32, b: f32) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 40) as f32 / 16777216.)
    }
}
pub struct Werk {
    pub netze: Vec<Netz>,
    pub nah: bool,
    pub los: Los,
    pub ursprung: V,
    pub achse: V,
    /// Middle of the sill, width and height of every leaf in the front.
    pub blaetter: Vec<([f32; 3], f32, f32)>,
    /// Doors and windows that are holes in the masonry long before anything hangs in them.
    pub loecher: Vec<Loch>,
    /// What stands on feet of its own before the wall, mesh by mesh: it does not give way when a roof has to.
    pub steht: Vec<(usize, std::ops::Range<usize>)>,
    pub farben: Farben,
    /// Built by people from another landscape, in their way.
    pub mundart: Option<&'static mundart::Mundart>,
}
/// What the masons, painters and tilers of a lord have at hand.
#[derive(Clone, Copy)]
pub struct Farben {
    /// The tone of the quarry, on everything that is stone.
    pub stein: V,
    pub laden: V,
    pub putz: V,
    pub dach: (Stoff, V),
    /// Boards in a gable.
    pub giebel: V,
}
impl Farben {
    pub const UNSERE: Farben = Farben { stein: V(1., 1., 1.), laden: turm::BLAUHOLZ, putz: turm::HONIG, dach: (Ziegel, ROT), giebel: fachwerk::GIEBEL };
}
/// An arched opening: the frame it was built in, the middle of its sill, half its width and the height of its straight part.
#[derive(Clone, Copy)]
pub struct Loch {
    ursprung: V,
    achse: V,
    p: V,
    r: f32,
    h: f32,
    eigen: bool,
}
impl Werk {
    pub fn neu(nah: bool, los: Los) -> Self {
        Self { netze: vec![], nah, los, ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![], farben: Farben::UNSERE, mundart: None }
    }
    /// From here on everything is built as in this landscape.
    pub fn sprich(&mut self, strich: Option<u8>) {
        self.mundart = strich.map(mundart::Mundart::von);
        self.farben = self.mundart.map_or(self.farben, |m| m.farben());
    }
    /// What lies on a roof that has these tiles with us.
    pub fn deckung(&self, s: Stoff, c: V) -> (Stoff, V) {
        self.mundart.map_or((s, c), |m| m.hart())
    }
    pub fn eigen(&mut self, bauen: impl FnOnce(&mut Werk)) {
        let vorher: Vec<_> = self.netze.iter().map(|n| n.ort.len()).collect();
        let loecher = self.loecher.len();
        bauen(self);
        self.loecher.iter_mut().skip(loecher).for_each(|l| l.eigen = true);
        let neu = self.netze.iter().enumerate().map(|(i, n)| (i, vorher.get(i).copied().unwrap_or(0)..n.ort.len()));
        self.steht.extend(neu.filter(|(_, r)| !r.is_empty()));
    }
    pub fn loch(&mut self, p: V, r: f32, h: f32) {
        self.loecher.push(Loch { ursprung: self.ursprung, achse: self.achse, p, r, h, eigen: false });
    }
    /// Cuts the openings: from the moment the wall behind it stands one looks into the dark there,
    /// past the wooden centring that carries the arch. What is hung in later covers both.
    pub fn oeffnen(&mut self) {
        for l in std::mem::take(&mut self.loecher) {
            let welt = |p: V| l.ursprung + l.achse * p.0 + Y * p.1 + l.achse.kreuz(Y) * p.2;
            let (von, vor) = (welt(l.p + Y * (l.h * 0.6)), l.achse.kreuz(Y));
            let mut wand = f32::MAX;
            for n in self.netze.iter().filter(|n| matches!(n.stoff, Bruchstein | Putz | Erde | Eisen)) {
                for d in n.index.as_chunks::<3>().0 {
                    let f = n.folge[d[0] as usize];
                    if f >= wand || f > 0.62 {
                        continue;
                    }
                    let [a, b, c] = d.map(|i| V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]) - von);
                    let k = (b - a).kreuz(c - a);
                    let steil = k.punkt(vor);
                    if steil < 1e-6 {
                        continue;
                    }
                    let t = k.punkt(a) / steil;
                    let q = vor * t;
                    if (-0.35..0.05).contains(&t) && [(a, b), (b, c), (c, a)].iter().all(|&(a, b)| (b - a).kreuz(q - a).punkt(k) > -1e-6) {
                        wand = f;
                    }
                }
            }
            if wand > 0.7 {
                continue;
            }
            let f = wand + 0.004;
            let (u, x) = (self.ursprung, self.achse);
            (self.ursprung, self.achse) = (l.ursprung, l.achse);
            let dunkel = |w: &mut Werk| w.dunkel(&l, f);
            if l.eigen {
                self.eigen(dunkel)
            } else {
                dunkel(self)
            }
            (self.ursprung, self.achse) = (u, x);
        }
    }
    fn dunkel(&mut self, l: &Loch, f: f32) {
        // A narrow window makes do with less.
        let klein = l.r < 0.42;
        let n = if !self.nah {
            3
        } else if klein {
            5
        } else {
            8
        };
        let d = |i: i32, r: f32| {
            let (s, c) = (std::f32::consts::PI * i as f32 / n as f32).sin_cos();
            l.p + V(c * r, l.h + s * r, 0.)
        };
        let mut rand = vec![l.p - X * l.r, l.p + X * l.r];
        rand.extend((0..=n).map(|i| d(i, l.r)));
        self.flaeche(f, Erde, V(0.028, 0.022, 0.017), &rand);
        // A slit is bridged by a single stone.
        if self.nah && l.r > 0.28 {
            let z = Z * 0.008;
            let holz = HOLZ * 0.62;
            let b = 0.05 + 0.07 * l.r;
            for i in 0..n {
                self.flaeche(f, Brett, holz * if i % 2 == 0 { 1. } else { 0.86 }, &[d(i, l.r) + z, d(i + 1, l.r) + z, d(i + 1, l.r - b) + z, d(i, l.r - b) + z]);
            }
            for &s in if klein { &[][..] } else { &[-1f32, 1.][..] } {
                self.tafel(f, Balken, holz * 0.9, l.p + V(s * (l.r - b * 0.4), l.h * 0.5, 0.008), Y * (l.h * 0.5), -X * (b * 0.4));
            }
            if !klein {
                self.tafel(f, Balken, holz * 1.1, l.p + V(0., l.h - b * 0.4, 0.012), X * l.r, Y * (b * 0.45));
            }
        }
    }
    pub fn flaeche(&mut self, f: f32, s: Stoff, c: V, p: &[V]) {
        self.gebogen(f, s, c, p, &[], 0.);
    }
    /// A face of something round: its own normal for each corner, the picture moved by `weg`.
    pub fn gebogen(&mut self, f: f32, s: Stoff, c: V, p: &[V], weich: &[V], weg: f32) {
        // The game uses identical textures, units and shaders for these pairs.
        let material = |s| match s {
            Eisen => Erde,
            Pflanze => Tuch,
            _ => s,
        };
        let i = self.netze.iter().position(|n| material(n.stoff) == material(s)).unwrap_or_else(|| {
            self.netze.push(Netz { stoff: s, ort: vec![], normale: vec![], uv: vec![], farbe: vec![], folge: vec![], index: vec![] });
            self.netze.len() - 1
        });
        let c = if matches!(s, Bruchstein | Erde) { V(c.0 * self.farben.stein.0, c.1 * self.farben.stein.1, c.2 * self.farben.stein.2) } else { c };
        let n = &mut self.netze[i];
        let start = n.ort.len() as u32;
        let u = (p[1] - p[0]).eins();
        let normal = u.kreuz(p[2] - p[0]).eins();
        let v = normal.kreuz(u);
        let flach = normal;
        for (i, &q) in p.iter().enumerate() {
            let normal = weich.get(i).copied().unwrap_or(normal);
            let ort = self.ursprung + self.achse * q.0 + Y * q.1 + self.achse.kreuz(Y) * q.2;
            n.ort.push(ort.ort());
            n.normale.push((self.achse * normal.0 + Y * normal.1 + self.achse.kreuz(Y) * normal.2).ort());
            // Do not rotate plaster or masonry with the tessellation.
            n.uv.push(match s {
                // Unroll what is round.
                Putz | Bruchstein if !weich.is_empty() && flach.1.abs() < 0.7 => [q.punkt(Y.kreuz(flach).eins()) + weg, q.1],
                Putz => [q.0, q.1],
                // Keep the weave continuous across adjacent cloth triangles.
                Tuch if p.len() == 3 && normal.0.abs() > 0.72 => [q.2, q.1 * 1.14],
                Tuch if p.len() == 3 && normal.1.abs() > 0.72 => [q.0, -q.2],
                Tuch if p.len() == 3 => [q.0, q.1],
                Bruchstein if normal.1.abs() < 0.01 => [q.punkt(Y.kreuz(normal)), q.1],
                Erde | Brett if normal.1.abs() > 0.99 && (s == Erde || p.len() == 3) => [q.0, -q.2],
                _ => [q.punkt(u) + weg, q.punkt(v) + weg * 0.37],
            });
            let boden = (0.68 + ort.1 * 0.24).clamp(0.52, 1.);
            let schatten = if s == Putz || s == Brett { 1. - 0.21 * ((q.1 - 2.67) / 0.82).clamp(0., 1.) } else { 1. };
            n.farbe.push([c.0, c.1, c.2, boden * schatten]);
            n.folge.push(f);
        }
        for j in 2..p.len() as u32 {
            // At the tip of a cone corners fall together.
            if (p[j as usize - 1] - p[0]).kreuz(p[j as usize] - p[0]).lang() < 1e-6 {
                continue;
            }
            n.index.extend([start, start + j - 1, start + j]);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn kasten(&mut self, f: f32, s: Stoff, c: V, m: V, x: V, y: V, z: V) {
        for (a, b, d) in [(x, y, z), (x, -z, y), (y, z, x)] {
            for r in [-1., 1.] {
                let k = m + d * r;
                let b = b * r;
                self.flaeche(f, s, c, &[k - a - b, k + a - b, k + a + b, k - a + b]);
            }
        }
    }
    pub fn block(&mut self, f: f32, s: Stoff, c: V, m: V, d: V) {
        self.kasten(f, s, c, m, X * (d.0 * 0.5), Y * (d.1 * 0.5), Z * (d.2 * 0.5));
    }
    /// The same with only the sides that look this way: what is set into a wall hides the others.
    pub fn seiten(&mut self, f: f32, s: Stoff, c: V, m: V, d: V, nach: &[V]) {
        for &n in nach {
            let y = if n.1.abs() > 0.5 { Z } else { Y };
            let mass = |v: V| v * ((v.0 * d.0).abs() + (v.1 * d.1).abs() + (v.2 * d.2).abs()) * 0.5;
            self.tafel(f, s, c, m + mass(n), mass(y.kreuz(n)), mass(y));
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn balken(&mut self, f: f32, s: Stoff, c: V, a: V, b: V, h: f32, t: f32) {
        let x = (b - a) * 0.5;
        let z = x.kreuz(if x.eins().1.abs() > 0.99 { -X } else { Y }).eins();
        let y = z.kreuz(x).eins();
        self.kasten(f, s, c, (a + b) * 0.5, x, y * (h * 0.5), z * (t * 0.5));
    }
}
pub const WISCH: f32 = 1000.;
/// Mark in the u of polished metal, see `Werk::blank`. From 900 on it would be living rock (bild::formen).
const BLANK: f32 = 680.;
/// Marks sawn ends for the shader, which draws growth rings there.
const HIRN: f32 = 1000.;
/// And bark, with the picture running around the trunk and along it.
pub const BORKE: f32 = 1500.;
/// Young trees in a nursery: from here on one that sheds its leaves, further up what stays through the winter.
const JUNGHOLZ: f32 = 2000.;
const IMMERGRUEN: f32 = 3500.;
const PENDEL: f32 = 3800.;
const LOSE: f32 = 840.;
/// Cloth between two poles, see `Werk::gespannt`. Below 900: it keeps the snow off (`gedeckt`).
const PLANE: f32 = 880.;
/// An awning rolls out from one share of the work to the other (haus.gdshader).
pub const AUFGEROLLT: [f32; 2] = [0.669, 0.784];
/// A sail of the mill, see `Werk::segel`.
const SEGEL: f32 = -600.;
/// Mark in the u of everything that turns with the wind, see `Werk::windfahne`.
pub const FAHNE: f32 = -4000.;
impl Netz {
    /// Whether this corner belongs to trodden earth, see `Werk::zertreten`.
    pub fn getreten(&self, i: usize) -> bool {
        matches!(self.stoff, Erde | Eisen) && self.uv[i][1] >= WISCH * 0.9
    }
}
pub const BLAU: V = V(0.18, 0.44, 0.77);
pub const SCHIEFER: V = V(0.169, 0.239, 0.323);
pub const HOLZ: V = V(0.98, 0.46, 0.185);
pub const KUPFER: V = V(0.95, 0.42, 0.13);
pub const METALL: V = V(0.067, 0.046, 0.039);
/// Sheet lead, weathered.
pub const BLEI: V = V(0.24, 0.226, 0.222);
pub const FENSTER: V = V(0.036, 0.112, 0.198);
impl Werk {
    pub fn brett(&mut self, f: f32, c: V, a: V, b: V, d: f32) {
        self.balken(f, Balken, c, a, b, d, d);
    }
    /// Boards that are wiped every morning: snow does not stay on them (haus.gdshader).
    pub fn gewischt(&mut self, was: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| n.stoff == Brett).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        was(self);
        if let Some(n) = self.netze.iter_mut().find(|n| n.stoff == Brett) {
            n.uv[vorher..].iter_mut().for_each(|u| u[0] += WISCH);
        }
    }
    /// Trodden earth. The mark in its v tells haus.gdshader to let the feet show through the snow.
    pub fn zertreten(&mut self, was: impl FnOnce(&mut Werk)) {
        // Iron and earth share a mesh, see `gebogen`.
        let erde = |n: &Netz| matches!(n.stoff, Erde | Eisen);
        let vorher = self.netze.iter().find(|n| erde(n)).map_or(0, |n| n.uv.len());
        was(self);
        if let Some(n) = self.netze.iter_mut().find(|n| erde(n)) {
            n.uv[vorher..].iter_mut().for_each(|u| u[1] += WISCH);
        }
    }
    /// Polished metal: haus.gdshader leaves out the picture of iron and lets it mirror the sky.
    pub fn blank(&mut self, was: impl FnOnce(&mut Werk)) {
        let erde = |n: &Netz| matches!(n.stoff, Erde | Eisen);
        let vorher = self.netze.iter().find(|n| erde(n)).map_or(0, |n| n.uv.len());
        was(self);
        if let Some(n) = self.netze.iter_mut().find(|n| erde(n)) {
            n.uv[vorher..].iter_mut().for_each(|u| u[0] = BLANK + u[0].clamp(-50., 50.));
        }
    }
    /// Lays down what is built upright inside: its foot at `p`, its top towards +Z.
    pub fn gekippt(&mut self, p: V, bauen: impl FnOnce(&mut Werk)) {
        let vorher: Vec<_> = self.netze.iter().map(|n| n.ort.len()).collect();
        bauen(self);
        let (o, x) = (self.ursprung, self.achse);
        let z = x.kreuz(Y);
        let kipp = |v: V| x * v.punkt(x) - Y * v.punkt(z) + z * v.1;
        for (i, n) in self.netze.iter_mut().enumerate() {
            let ab = vorher.get(i).copied().unwrap_or(0);
            n.ort[ab..].iter_mut().for_each(|q| *q = (o + x * p.0 + Y * p.1 + z * p.2 + kipp(V(q[0], q[1], q[2]) - o)).ort());
            n.normale[ab..].iter_mut().for_each(|q| *q = kipp(V(q[0], q[1], q[2])).ort());
        }
    }
    /// What holds no snow on its sides: earth that is warm from within melts nearly all of it, loose hay carries it only on top
    /// and is no roof with courses (haus.gdshader).
    pub fn geschuettet(&mut self, s: Stoff, was: impl FnOnce(&mut Werk)) {
        let gleich = |n: &Netz| n.stoff == s || s == Erde && n.stoff == Eisen;
        let vorher = self.netze.iter().find(|n| gleich(n)).map_or(0, |n| n.uv.len());
        was(self);
        if let Some(n) = self.netze.iter_mut().find(|n| gleich(n)) {
            n.uv[vorher..].iter_mut().for_each(|u| u[1] -= WISCH);
        }
    }
    /// The open water of a trough: it moves (haus.gdshader).
    pub fn wasser(&mut self, was: impl FnOnce(&mut Werk)) {
        self.geschuettet(Erde, |w| w.geschuettet(Erde, |w| w.geschuettet(Erde, was)));
    }
    /// Iron on a pin at `p` that turns into the wind, +X first, whatever stands below it. Each corner carries how far it is
    /// from the pin instead of its place in the picture, haus.gdshader does the rest.
    pub fn windfahne(&mut self, p: V, bauen: impl FnOnce(&mut Werk)) {
        let erde = |n: &Netz| matches!(n.stoff, Erde | Eisen);
        let vorher = self.netze.iter().find(|n| erde(n)).map_or(0, |n| n.uv.len());
        let u = self.achse;
        let mut stift = X * 0.;
        self.lokal(p, V(u.0, 0., -u.2), |w| {
            stift = w.ursprung;
            bauen(w);
        });
        if let Some(n) = self.netze.iter_mut().find(|n| erde(n)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| *u = [FAHNE + p[0] - stift.0, p[2] - stift.2]);
        }
    }
    pub fn tafel(&mut self, f: f32, s: Stoff, c: V, m: V, x: V, y: V) {
        self.flaeche(f, s, c, &[m - x - y, m + x - y, m + x + y, m - x + y]);
    }
    pub fn rund(&mut self, f: f32, s: Stoff, c: V, a: V, b: V, r: f32) {
        let n = if self.nah { 10 } else { 5 };
        let u = (b - a).eins();
        let x = u.kreuz(if u.1.abs() > 0.9 { Z } else { Y }).eins() * r;
        let y = u.kreuz(x);
        let ring: Vec<_> = (0..n)
            .map(|i| {
                let (sn, cs) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos();
                x * cs + y * sn
            })
            .collect();
        for i in 0..n {
            let p = ring[i];
            let q = ring[(i + 1) % n];
            let (np, nq) = (p.eins(), q.eins());
            self.gebogen(f, s, c, &[a + q, b + q, b + p, a + p], &[nq, nq, np, np], 0.);
        }
        let kopf = if s == Balken { HOLZ } else { c };
        for (m, p) in [(b, ring.iter().map(|&v| b + v).collect::<Vec<_>>()), (a, ring.iter().rev().map(|&v| a + v).collect())] {
            if s == Balken { self.hirnholz(f, kopf, &p, m) } else { self.flaeche(f, s, kopf, &p) }
        }
    }
    /// The end of a trunk with its growth rings around `m`.
    pub fn hirnholz(&mut self, f: f32, c: V, p: &[V], m: V) {
        self.flaeche(f, Balken, c, p);
        let u = (p[0] - m).eins();
        let v = (p[1] - p[0]).kreuz(p[2] - p[0]).eins().kreuz(u);
        let uv: Vec<_> = p.iter().map(|&q| [HIRN + (q - m).punkt(u), (q - m).punkt(v)]).collect();
        self.bild(Balken, &uv);
    }
}
pub const STROH: V = V(1.08, 0.63, 0.22);
pub const LEINEN: V = V(2.42, 2.1, 1.58);
pub const GRUEN: V = V(0.159, 0.392, 0.063);
pub const OXID: V = V(0.842, 0.093, 0.033);
pub fn kreis(a: f32) -> V {
    V(a.sin(), 0., a.cos())
}
impl Werk {
    pub fn dreh(&self, bau: &mut Bau, ort: V, achse: V, bauen: impl FnOnce(&mut Werk)) {
        if self.nah {
            let mut rad = Werk { farben: self.farben, ..Werk::neu(true, self.los) };
            bauen(&mut rad);
            bau.dreht.push(Dreh { netz: rad.netze, ort: ort.ort(), achse: achse.ort() });
        }
    }
    /// Marks what is built inside as one plant of a flower box: the shader lets
    /// it bloom, thin out and vanish with the seasons.
    pub fn pflanze(&mut self, nr: usize, bauen: impl FnOnce(&mut Werk)) {
        self.gemerkt(1000. + 10. * nr as f32, bauen);
    }
    /// Leaves on a wall: the wind plays with them, but they stay the whole year.
    pub fn wehend(&mut self, bauen: impl FnOnce(&mut Werk)) {
        self.gemerkt(3700., bauen);
    }
    /// Tells the shader by its picture coordinate what this is.
    fn gemerkt(&mut self, weg: f32, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().for_each(|u| u[0] += weg);
        }
    }
    /// Hangs on a rope from `p` and swings in the wind (haus.gdshader). Only cloth moves, so rope and hook are made of it too.
    pub fn pendel(&mut self, nr: usize, p: V, bauen: impl FnOnce(&mut Werk)) {
        self.haengend(nr, p, 1., bauen);
    }
    /// The same for what is heavy or has a wall behind it: `leicht` below 1 lets it swing less.
    pub fn haengend(&mut self, nr: usize, p: V, leicht: f32, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let (vorher, oben) = (zahl(self), self.ursprung.1 + p.1);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, o)| *u = [PENDEL + 2. * nr as f32 + u[0].rem_euclid(1.), (oben - o[1]).max(0.) * leicht]);
        }
    }
    /// Cloth and straw that are fast at height `fest` and flap below it: the hem of an awning, the skirt of a coat (haus.gdshader).
    pub fn lose(&mut self, fest: f32, bauen: impl FnOnce(&mut Werk)) {
        self.lose_ab(LOSE, fest, 1., bauen);
    }
    /// The same with a post or a counter behind it: the wind does not press it through, only out to the front, +Z.
    pub fn lose_vorn(&mut self, fest: f32, bauen: impl FnOnce(&mut Werk)) {
        self.lose_ab(LOSE + 10., fest, 1., bauen);
    }
    /// A curtain before posts, long and heavy: `weich` says how much of the flapping is left of it.
    pub fn vorhang(&mut self, fest: f32, weich: f32, bauen: impl FnOnce(&mut Werk)) {
        self.lose_ab(LOSE + 10., fest, weich, bauen);
    }
    /// An awning of the depth `tief` that begins at `hinten` and falls `ab` metres to the front, +Z: the wind lifts it between its
    /// poles, and it is unrolled from the upper to the lower one (haus.gdshader). Its parts carry `AUFGEROLLT[0]`.
    pub fn gespannt(&mut self, hinten: f32, tief: f32, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let (vorher, vorn, o) = (zahl(self), self.achse.kreuz(Y), self.ursprung);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| {
                let z = (V(p[0], p[1], p[2]) - o).punkt(vorn) - hinten;
                *u = [PLANE + 2. * (z / tief).clamp(0., 1.), 2. * tief];
            });
        }
    }
    fn lose_ab(&mut self, ab: f32, fest: f32, weich: f32, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let (vorher, oben) = (zahl(self), self.ursprung.1 + fest);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, o)| *u = [ab + u[0].rem_euclid(1.), (oben - o[1]).max(0.) * weich]);
        }
    }
    /// Marks what is built inside as part of a young tree with its root at the height `fuss`: it sways in the wind,
    /// and leaves with a number come, turn and fall with the seasons.
    pub fn jungholz(&mut self, blatt: Option<usize>, fuss: f32, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        let (marke, fuss) = (blatt.map_or(IMMERGRUEN, |nr| JUNGHOLZ + 10. * (nr % 148) as f32), self.ursprung.1 + fuss);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| *u = [marke + u[0].clamp(-4., 4.), (p[1] - fuss).max(0.)]);
        }
    }
    /// The cloth of a mill's sail, laced to its stock through the origin. Each corner carries how far it lies from there along `quer`:
    /// haus.gdshader rolls it up to the stock or lets it out again (`bluete`).
    pub fn segel(&mut self, quer: V, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| n.stoff == Tuch).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| n.stoff == Tuch) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| *u = [SEGEL + V(p[0], p[1], p[2]).punkt(quer), 0.]);
        }
    }
    /// Cloth fast on all sides and slack between them, a tent or a cover: `spiel` says how far each corner gives in a gust.
    /// It is handed over below zero, so haus.gdshader weaves the cloth by its place.
    pub fn bauscht(&mut self, spiel: impl Fn(V) -> f32, bauen: impl FnOnce(&mut Werk)) {
        self.nach_ort(|_, p| [LOSE, -0.002 - spiel(p)], bauen);
    }
    fn nach_ort(&mut self, marke: impl Fn(f32, V) -> [f32; 2], bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        let (o, x) = (self.ursprung, self.achse);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| {
                let d = V(p[0], p[1], p[2]) - o;
                *u = marke(u[0], V(d.punkt(x), d.1, d.punkt(x.kreuz(Y))));
            });
        }
    }
    /// Straw and ears that tremble: `kraft` says how far each corner goes with the wind, 0.45 as far as an ear does.
    pub fn wiegend(&mut self, kraft: impl Fn(V) -> f32, bauen: impl FnOnce(&mut Werk)) {
        self.nach_ort(|u, p| [IMMERGRUEN + u.clamp(-4., 4.), kraft(p)], bauen);
    }
    /// Piece `nr` of the washing: how far each corner lies across it and below the line. The wind takes it from there (haus.gdshader).
    pub fn haengt<const N: usize>(&mut self, nr: usize, wo: [[f32; 2]; N], bauen: impl FnOnce(&mut Werk)) {
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            let ab = n.uv.len() - N;
            n.uv[ab..].iter_mut().zip(wo).for_each(|(u, [a, tief])| *u = [10. * nr as f32 + a - 4000., tief]);
        }
    }
    /// Builds something with chance of its own: whatever comes after it in the same house stays as if this had taken `zuege`
    /// numbers. So ornament can change and the houses in old villages do not.
    pub fn fuer_sich(&mut self, zuege: usize, bauen: impl FnOnce(&mut Werk)) {
        let mut weiter = self.los;
        (0..zuege).for_each(|_| _ = weiter.zw(0., 1.));
        bauen(self);
        self.los = weiter;
    }
    pub fn lokal(&mut self, ort: V, achse: V, bauen: impl FnOnce(&mut Werk)) {
        let (m, u) = (self.ursprung, self.achse);
        self.ursprung = m + u * ort.0 + Y * ort.1 + u.kreuz(Y) * ort.2;
        self.achse = u * achse.0 + u.kreuz(Y) * achse.2;
        bauen(self);
        (self.ursprung, self.achse) = (m, u);
    }
    pub fn pfahl(&mut self, f: f32, m: V, h: f32, d: f32) {
        self.brett(f, EICHE, m, m + Y * h, d);
    }
    pub fn kranz(&mut self, f: f32, s: Stoff, c: V, m: V, profil: &[(f32, f32)], n: usize) {
        let schritt = std::f32::consts::TAU / n as f32;
        // Outward slope of each course, blended with its neighbour unless the edge is sharp.
        let hang = |i: usize| {
            let ((r, y), (t, h)) = (profil[i], profil[i + 1]);
            V(h - y, r - t, 0.).eins()
        };
        let glatt = |i: usize, j: Option<usize>| match j.filter(|&j| j + 1 < profil.len()).map(hang) {
            Some(k) if k.punkt(hang(i)) > 0.6 => (k + hang(i)).eins(),
            _ => hang(i),
        };
        for j in 0..n {
            let a = kreis(schritt * (j as f32 - 0.5));
            let b = kreis(schritt * (j as f32 + 0.5));
            // Few sides are meant to have corners.
            let spitz = (a + b).eins();
            let (na, nb) = if n < 7 { (spitz, spitz) } else { (a, b) };
            for (i, paar) in profil.windows(2).enumerate() {
                let ((r, y), (t, h)) = (paar[0], paar[1]);
                let o = m + Y * y;
                let p = m + Y * h;
                let farbe = c * (1. + 0.058 * (j as f32 * 5.2).sin());
                let (u, q) = (glatt(i, i.checked_sub(1)), glatt(i, Some(i + 1)));
                let n = |v: V, k: V| v * k.0 + Y * k.1;
                // The grain of staves runs upwards, each stave cut from another board.
                let weg = match s {
                    Brett => j as f32 * 0.37,
                    Putz | Bruchstein => j as f32 * 2. * r.max(t) * (schritt * 0.5).sin() - m.punkt(Y.kreuz(spitz)),
                    _ => 0.,
                };
                if t == 0. {
                    self.gebogen(f, s, farbe, &[o + a * r, o + b * r, p], &[n(na, u), n(nb, u), n(spitz, q)], 0.);
                } else if r == 0. {
                    self.gebogen(f, s, farbe, &[o, p + b * t, p + a * t], &[n(spitz, u), n(nb, q), n(na, q)], 0.);
                } else {
                    let (mut p, mut n) = ([o + b * r, p + b * t, p + a * t, o + a * r], [n(nb, u), n(nb, q), n(na, q), n(na, u)]);
                    // A ring of timber is bent, not turned: its grain runs round.
                    if s == Balken && r.min(t) > 0.5 && (h - y).abs() < 0.5 {
                        p.rotate_right(1);
                        n.rotate_right(1);
                    }
                    self.gebogen(f, s, farbe, &p, &n, weg);
                }
            }
        }
    }
    // The overlap shades the upper edge even on the sunlit slope.
    pub fn platte(&mut self, f: f32, s: Stoff, c: V, p: impl AsRef<[V]>) {
        let p = p.as_ref();
        self.flaeche(f, s, c * 1.12, p);
        let farben = &mut self.netze.iter_mut().find(|n| n.stoff == s).unwrap().farbe;
        let i = farben.len() - p.len();
        for j in [i, i + p.len() - 1] {
            for kanal in &mut farben[j][..3] {
                *kanal *= 0.625;
            }
        }
    }

    /// Gives every corner of the face laid last a tone of its own.
    pub fn toene(&mut self, s: Stoff, c: &[V]) {
        // Iron and earth share a mesh, cloth and leaves too, see `gebogen`.
        let n = self.netze.iter_mut().find(|n| n.stoff == s || s == Erde && n.stoff == Eisen || s == Tuch && n.stoff == Pflanze).unwrap();
        let i = n.farbe.len() - c.len();
        n.farbe[i..].iter_mut().zip(c).for_each(|(f, c)| f[..3].copy_from_slice(&c.ort()));
    }
    /// Replaces the picture coordinates of the face laid last.
    pub fn bild(&mut self, s: Stoff, uv: &[[f32; 2]]) {
        // Cloth and leaves share a mesh, iron and earth too, see `gebogen`.
        let n = self.netze.iter_mut().find(|n| n.stoff == s || s == Tuch && n.stoff == Pflanze || s == Erde && n.stoff == Eisen).unwrap();
        let i = n.uv.len() - uv.len();
        // Straw is shown at half scale, count its bundles as whole ones.
        let k = if s == Stroh { 2. } else { 1. };
        n.uv[i..].iter_mut().zip(uv).for_each(|(a, b)| *a = b.map(|x| x * k));
    }
    /// A beam or board with four edges along a bent line, closed at both ends.
    pub fn zug(&mut self, f: f32, s: Stoff, c: V, ringe: &[[V; 4]], ohne_oben: bool) {
        for paar in ringe.windows(2) {
            let (a, b) = (paar[0], paar[1]);
            let mitte = a.iter().chain(&b).fold(X * 0., |m, &p| m + p) * 0.125;
            for i in 0..4 {
                if ohne_oben && i == 2 {
                    continue;
                }
                let j = (i + 1) % 4;
                self.aussen(f, s, c, [a[i], b[i], b[j], a[j]], mitte);
            }
        }
        let (a, b) = (ringe[0], ringe[ringe.len() - 1]);
        self.aussen(f, s, c, a, b[0] * 0.5 + b[2] * 0.5);
        self.aussen(f, s, c, b, a[0] * 0.5 + a[2] * 0.5);
    }
    /// The face is seen from the side away from `mitte`.
    pub fn aussen(&mut self, f: f32, s: Stoff, c: V, mut p: [V; 4], mitte: V) {
        let normal = (p[1] - p[0]).kreuz(p[2] - p[0]);
        if normal.punkt(p[0] - mitte) < 0. {
            // Keep the first edge, the grain follows it.
            p = [p[1], p[0], p[3], p[2]];
        }
        self.flaeche(f, s, c, &p);
    }
    /// A round shell over a bent line, open below. Light runs over it softly.
    pub fn zug_offen(&mut self, f: f32, s: Stoff, c: V, ringe: &[Vec<V>]) {
        for paar in ringe.windows(2) {
            let (a, b) = (&paar[0], &paar[1]);
            let mitte = |r: &[V]| r.iter().fold(X * 0., |m, &p| m + p) * (1. / r.len() as f32);
            let m = (mitte(a) + mitte(b)) * 0.5;
            let flach: Vec<V> = (0..a.len() - 1)
                .map(|i| {
                    let n = (b[i] - a[i]).kreuz(b[i + 1] - a[i]).eins();
                    if n.punkt(a[i] - m) < 0. { -n } else { n }
                })
                .collect();
            let weich = |i: usize, bei: usize| {
                let n = flach[bei];
                let nachbar = if i == bei { bei.checked_sub(1) } else { Some(bei + 1).filter(|&j| j < flach.len()) };
                nachbar.map(|j| flach[j]).filter(|q| q.punkt(n) > 0.3).map_or(n, |q| (q + n).eins())
            };
            for i in 0..a.len() - 1 {
                let mut p = [a[i], b[i], b[i + 1], a[i + 1]];
                let (u, v) = (weich(i, i), weich(i + 1, i));
                let mut n = [u, u, v, v];
                if (p[1] - p[0]).kreuz(p[2] - p[0]).punkt(flach[i]) < 0. {
                    p = [p[3], p[2], p[1], p[0]];
                    n = [v, v, u, u];
                }
                let t1 = (p[1] - p[0]).kreuz(p[2] - p[0]).eins();
                let t2 = (p[2] - p[0]).kreuz(p[3] - p[0]).eins();
                // Tight little bends stay faceted.
                let rund = n.iter().all(|v| v.punkt(t1) > 0.65 && v.punkt(t2) > 0.65);
                self.gebogen(f, s, c, &p, if rund { &n } else { &[] }, 0.);
            }
        }
    }
}
