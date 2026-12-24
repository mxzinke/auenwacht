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
pub const EICHE: V = V(0.49, 0.232, 0.119);
pub const KALK: V = V(2.65, 2.1, 1.35);
pub const ROT: V = V(0.279, 0.084, 0.048);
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
}
impl Werk {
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
    #[allow(clippy::too_many_arguments)]
    pub fn balken(&mut self, f: f32, s: Stoff, c: V, a: V, b: V, h: f32, t: f32) {
        let x = (b - a) * 0.5;
        let z = x.kreuz(if x.eins().1.abs() > 0.99 { -X } else { Y }).eins();
        let y = z.kreuz(x).eins();
        self.kasten(f, s, c, (a + b) * 0.5, x, y * (h * 0.5), z * (t * 0.5));
    }
}
pub const BLAU: V = V(0.18, 0.44, 0.77);
pub const SCHIEFER: V = V(0.169, 0.239, 0.323);
pub const HOLZ: V = V(1.09, 0.55, 0.24);
pub const KUPFER: V = V(0.95, 0.42, 0.13);
pub const METALL: V = V(0.067, 0.046, 0.039);
pub const FENSTER: V = V(0.036, 0.112, 0.198);
impl Werk {
    pub fn brett(&mut self, f: f32, c: V, a: V, b: V, d: f32) {
        self.balken(f, Balken, c, a, b, d, d);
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
        self.flaeche(f, s, kopf, &ring.iter().map(|&v| b + v).collect::<Vec<_>>());
        self.flaeche(f, s, kopf, &ring.iter().rev().map(|&v| a + v).collect::<Vec<_>>());
    }
}
pub const STROH: V = V(1.43, 0.788, 0.24);
pub const LEINEN: V = V(2.42, 2.1, 1.58);
pub const GRUEN: V = V(0.159, 0.392, 0.063);
pub const OXID: V = V(0.842, 0.093, 0.033);
pub fn kreis(a: f32) -> V {
    V(a.sin(), 0., a.cos())
}
impl Werk {
    pub fn dreh(&self, bau: &mut Bau, ort: V, achse: V, bauen: impl FnOnce(&mut Werk)) {
        if self.nah {
            let mut rad = Werk { netze: vec![], los: self.los, nah: true, ursprung: X * 0., achse: X };
            bauen(&mut rad);
            bau.dreht.push(Dreh { netz: rad.netze, ort: ort.ort(), achse: achse.ort() });
        }
    }
    /// Marks what is built inside as one plant of a flower box: the shader lets
    /// it bloom, thin out and vanish with the seasons.
    pub fn pflanze(&mut self, nr: usize, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().for_each(|u| u[0] += 1000. + 10. * nr as f32);
        }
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
                    self.gebogen(f, s, farbe, &[o + b * r, p + b * t, p + a * t, o + a * r], &[n(nb, u), n(nb, q), n(na, q), n(na, u)], weg);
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

    /// Replaces the picture coordinates of the face laid last.
    pub fn bild(&mut self, s: Stoff, uv: &[[f32; 2]]) {
        let n = self.netze.iter_mut().find(|n| n.stoff == s).unwrap();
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

    pub fn haube(&mut self, m: V, r: f32, h: f32, s: Stoff, c: V, n: usize) {
        let schritte = if self.nah { (h / 0.29).ceil() as usize } else { 1 };
        for j in 0..n {
            let a = kreis((j as f32 - 0.5) * std::f32::consts::TAU / n as f32);
            let b = kreis((j as f32 + 0.5) * std::f32::consts::TAU / n as f32);
            self.brett(0.536, EICHE, m + a * r, m + Y * h, 0.112);
            let streifen = if self.nah { ((b - a).lang() * r / 0.337).ceil() as usize } else { 1 };
            for i in 0..schritte {
                let t = i as f32 / schritte as f32;
                let u = (i + 1) as f32 / schritte as f32;
                let unten = m + Y * (t * h + 0.072);
                let oben = m + Y * (u * h + 0.072);
                let f = 0.726 + 0.177 * t;
                for k in 0..streifen {
                    let d = a + (b - a) * (k as f32 / streifen as f32);
                    let e = a + (b - a) * ((k + 1) as f32 / streifen as f32);
                    let r1 = r * (1. - t) + 0.054;
                    let r2 = r * (1. - u);
                    let mut farbe = c * self.los.zw(0.76, 1.23);
                    if s == Schindel {
                        farbe = dach::schiefer(farbe, self.los);
                    }
                    let p = unten + d * r1;
                    let q = unten + e * r1;
                    if self.nah {
                        self.flaeche(f, s, farbe * 0.52, &[p - d * 0.054, q - e * 0.054, q, p]);
                    }
                    if i + 1 == schritte {
                        self.flaeche(f, s, farbe, &[p, q, oben]);
                    } else {
                        self.platte(f, s, farbe, [oben + d * r2, p, q, oben + e * r2]);
                    }
                }
            }
        }
    }
}
