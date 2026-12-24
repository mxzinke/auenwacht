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
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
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
pub const ROT: V = V(1.41, 0.427, 0.178);
pub const STEIN: V = V(1.26, 1.1, 0.95);
pub const BODEN: V = V(0.72, 0.49, 0.31);
#[derive(Clone, Copy)]
pub struct Los(pub u64);
impl Los {
    pub fn zw(&mut self, a: f32, b: f32) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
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
        let i = self
            .netze
            .iter()
            .position(|n| n.stoff == s)
            .unwrap_or_else(|| {
                self.netze.push(Netz {
                    stoff: s,
                    ort: vec![],
                    normale: vec![],
                    uv: vec![],
                    farbe: vec![],
                    folge: vec![],
                    index: vec![],
                });
                self.netze.len() - 1
            });
        let n = &mut self.netze[i];
        let start = n.ort.len() as u32;
        let u = (p[1] - p[0]).eins();
        let normal = u.kreuz(p[2] - p[0]).eins();
        let v = normal.kreuz(u);
        for &q in p {
            let ort = self.ursprung + self.achse * q.0 + Y * q.1 + self.achse.kreuz(Y) * q.2;
            n.ort.push(ort.ort());
            n.normale.push(
                (self.achse * normal.0 + Y * normal.1 + self.achse.kreuz(Y) * normal.2).ort(),
            );
            // Do not rotate plaster or masonry with the tessellation.
            n.uv.push(match s {
                Putz => [q.0, q.1],
                Bruchstein if normal.1.abs() < 0.01 => [q.punkt(Y.kreuz(normal)), q.1],
                Erde if normal.1.abs() > 0.99 => [q.0, -q.2],
                _ => [q.punkt(u), q.punkt(v)],
            });
            let boden = (0.68 + ort.1 * 0.24).clamp(0.52, 1.);
            let schatten = if s == Putz || s == Brett {
                1. - 0.21 * ((q.1 - 2.67) / 0.82).clamp(0., 1.)
            } else {
                1.
            };
            n.farbe.push([c.0, c.1, c.2, boden * schatten]);
            n.folge.push(f);
        }
        for j in 2..p.len() as u32 {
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
        self.kasten(
            f,
            s,
            c,
            m,
            X * (d.0 * 0.5),
            Y * (d.1 * 0.5),
            Z * (d.2 * 0.5),
        );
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
pub const SCHIEFER: V = V(0.16, 0.44, 0.72);
pub const HOLZ: V = V(1.09, 0.55, 0.24);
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
            self.flaeche(f, s, c, &[a + q, b + q, b + p, a + p]);
        }
        let kopf = if s == Balken { HOLZ } else { c };
        self.flaeche(f, s, kopf, &ring.iter().map(|&v| b + v).collect::<Vec<_>>());
        self.flaeche(
            f,
            s,
            kopf,
            &ring.iter().rev().map(|&v| a + v).collect::<Vec<_>>(),
        );
    }
}
