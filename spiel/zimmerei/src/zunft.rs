//! Wrought brackets and two-sided, painted boards. Dimensions in metres.
use super::*;
use std::f32::consts::TAU;

const GOLD: V = V(2.98, 1.53, 0.159);
const CREME: V = V(2.95, 2.81, 2.19);
const BLAU: V = V(0.029, 0.175, 0.359);
const ROT: V = V(0.82, 0.043, 0.025);
const GRUEN: V = V(0.026, 0.257, 0.158);
const PFLAUME: V = V(0.2, 0.035, 0.13);

/// Which way it is turned, by the side of the door it hangs on.
pub fn richtung(x: f32) -> f32 {
    if x < 0. { 1. } else { -1. }
}
/// Along the board. haus.gdshader knows the same two numbers.
pub fn quer(richtung: f32) -> V {
    V(0.9563, 0., -0.2924 * richtung)
}

/// Gives the corners of the board and of the rod it hangs from, mesh by mesh.
pub fn anbringen(w: &mut Werk, art: Art) -> Vec<(usize, std::ops::Range<usize>)> {
    // Bolt to the street post, clear of the door, loading area and mill sails.
    let (anker, farbe, breit, hoch) = match art {
        Backstube => (V(-2.12, 2.5, 2.76), ROT, 0.82, 0.586),
        Schmiede => (V(-2.32, 2.937, 2.81), BLAU, 0.714, 0.72),
        // From the beam above the bench, clear of awning, loom and heads.
        Handwerkerhaus => (V(-1.45, 3.42, 5.2), PFLAUME, 0.5, 0.6),
        Gaestehaus => (V(1.25, 5.12, 4.36), BLAU, 0.62, 0.62),
        // On a post of the wall, clear of the porch over the door.
        Taverne => (V(2.43, 3.85, 6.17), GRUEN, 0.74, 0.796),
        Braukeller => (V(-2.275, 2.594, 2.772), V(0.415, 0.094, 0.036), 0.66, 0.683),
        Fischer => {
            // High enough for whoever walks to his place with a hat on.
            w.pfahl(0.912, V(-1.308, 0.294, 1.405), 3.267, 0.126);
            (V(-1.308, 3.462, 1.405), V(0.02, 0.284, 0.429), 0.866, 0.515)
        }
        Saege => (V(-1.84, 2.531, 2.34), GRUEN, 0.871, 0.539),
        Muehle => (V(-1.92, 3.483, 2.052), ROT, 0.717, 0.717),
        Weide => {
            w.pfahl(0.901, V(-2.24, -0.22, 6.96), 3.24, 0.153);
            (V(-2.24, 2.927, 6.96), GRUEN, 0.81, 0.628)
        }
        Salzerei => (V(-1.791, 2.478, 2.071), BLAU, 0.62, 0.694),
        Tor => (V(1.941, 3.585, 1.173), ROT, 0.575, 0.726),
        _ => return vec![],
    };
    let richtung = richtung(anker.0);
    let ende = anker + V(0.217 * richtung, 0., 1.24);
    let ort = ende - Y * (hoch + 0.211);
    w.brett(0.946, METALL, anker - Z * 0.085, ende + Z * 0.17, 0.081);
    if w.nah {
        w.block(0.942, Eisen, METALL, anker - Y * 0.22, V(0.144, 0.642, 0.123));
        w.brett(0.949, METALL, anker - Y * 0.49, anker + (ende - anker) * 0.433, 0.057);
        for i in 0..8 {
            let bogen = |i: i32| {
                let t = i as f32 * 0.61;
                let r = 0.212 - t * 0.034;
                anker + V(0.124 * richtung, -0.194 + r * t.cos(), 0.743 + r * t.sin())
            };
            w.brett(0.953, METALL, bogen(i), bogen(i + 1), 0.042);
        }
        w.rund(0.954, Eisen, GOLD, ende + Z * 0.123 - Y * 0.076, ende + Z * 0.123 + Y * 0.091, 0.068);
    }
    let ab: Vec<_> = w.netze.iter().map(|n| n.ort.len()).collect();
    w.brett(0.962, METALL, ende, ort + Y * (hoch - 0.09), 0.061);
    w.lokal(ort, quer(richtung), |w| {
        let n = if w.nah { 20 } else { 8 };
        let punkt = |j: i32| {
            let t = TAU * j as f32 / n as f32;
            let (y, x) = t.sin_cos();
            let x = if art == Tor { x.signum() * x.abs().sqrt() } else { x };
            let y = if art == Tor && y > 0. { y.powf(0.37) } else { y };
            V(x * breit, y * hoch, 0.)
        };
        let rand: Vec<_> = (0..n).map(punkt).collect();
        if w.nah {
            for j in 0..n {
                let (p, q) = (punkt(j), punkt((j + 1) % n));
                let d = Z * 0.059;
                w.flaeche(0.971, Brett, EICHE, &[p - d, q - d, q + d, p + d]);
            }
        }
        for r in [-1., 1.] {
            w.lokal(X * 0., X * r, |w| {
                let nah = w.nah;
                let mut grund = |faktor, z, c| {
                    let p: Vec<_> = rand.iter().map(|&v| v * faktor + Z * z).collect();
                    w.flaeche(0.971, Brett, c, &p);
                };
                if nah {
                    grund(1., 0.059, METALL);
                    grund(0.95, 0.062, GOLD);
                }
                grund(if nah { 0.902 } else { 1. }, 0.066, farbe);
                if nah {
                    malen(w, art, breit, hoch);
                }
            });
        }
    });
    w.netze.iter().enumerate().map(|(i, n)| (i, ab.get(i).copied().unwrap_or(0)..n.ort.len())).filter(|(_, r)| !r.is_empty()).collect()
}

// One brush stroke per raised layer. Overlaps stay distinct at grazing angles.
struct Pinsel<'a> {
    w: &'a mut Werk,
    x: f32,
    y: f32,
    z: f32,
}
impl Pinsel<'_> {
    fn flaeche(&mut self, c: V, p: &[(f32, f32)]) {
        self.z += 0.0007;
        let v: Vec<_> = p.iter().map(|&(x, y)| V(x * self.x, y * self.y, self.z)).collect();
        self.w.flaeche(0.979, Tuch, c, &v);
    }
    fn tupfer(&mut self, c: V, x: f32, y: f32, b: f32, h: f32) {
        let ecken = std::array::from_fn::<_, 10, _>(|j| {
            let t = j as f32 * TAU / 10.;
            (x + b * t.cos(), y + h * t.sin())
        });
        self.flaeche(c, &ecken);
    }
    fn strich(&mut self, c: V, d: f32, p: &[(f32, f32)]) {
        for paar in p.windows(2) {
            let [(a, b), (x, y)] = [paar[0], paar[1]];
            let k = d * 0.5 / (x - a).hypot(y - b);
            let (u, v) = ((b - y) * k, (x - a) * k);
            self.flaeche(c, &[(a - u, b - v), (x - u, y - v), (x + u, y + v), (a + u, b + v)]);
        }
    }
}

fn malen(w: &mut Werk, art: Art, x: f32, y: f32) {
    let mut p = Pinsel { w, x, y, z: 0.069 };
    match art {
        Backstube => {
            for r in [-1., 1.] {
                let bahn = [(-0.41, -0.38), (0.14, 0.21), (0.31, 0.39), (0.52, 0.394), (0.65, 0.196), (0.655, -0.063), (0.51, -0.328), (0.299, -0.481), (0., -0.507)];
                let bahn = bahn.map(|(x, y)| (x * r, y));
                p.strich(GOLD, 0.168, &bahn);
                for (x, y) in bahn.into_iter().skip(1) {
                    p.tupfer(GOLD, x, y, 0.084, 0.084);
                }
                for (x, y) in [(0.61, 0.19), (0.47, 0.38), (0.42, -0.42), (0.12, 0.17)] {
                    p.tupfer(CREME, x * r, y, 0.026, 0.033);
                }
            }
        }
        Schmiede => {
            p.strich(
                GOLD,
                0.164,
                &[(-0.535, 0.396), (-0.61, 0.04), (-0.513, -0.339), (-0.27, -0.557), (0., -0.623), (0.27, -0.557), (0.513, -0.339), (0.61, 0.04), (0.535, 0.396)],
            );
            for r in [-1., 1.] {
                p.strich(GOLD, 0.11, &[(0.39 * r, 0.38), (0.68 * r, 0.38)]);
                for (a, b) in [(0.596, 0.039), (0.509, -0.307), (0.269, -0.548)] {
                    p.tupfer(METALL, a * r, b, 0.04, 0.04);
                }
            }
            p.flaeche(CREME, &[(-0.129, -0.044), (0.21, -0.044), (0.369, 0.033), (0.369, 0.157), (-0.437, 0.157)]);
            p.flaeche(CREME, &[(-0.248, -0.31), (0.3, -0.31), (0.119, 0.05), (-0.06, 0.05)]);
        }
        // The shears of the tailor, a red thread through them.
        Handwerkerhaus => {
            for r in [-1., 1.] {
                p.tupfer(GOLD, -0.3 * r, -0.5, 0.2, 0.2);
                p.tupfer(PFLAUME, -0.3 * r, -0.5, 0.1, 0.1);
                p.strich(GOLD, 0.11, &[(-0.2 * r, -0.36), (0.02 * r, 0.)]);
                p.flaeche(CREME, &[(-0.07, -0.02), (0.07, -0.02), (0.12 * r + 0.07, 0.4), (0.26 * r, 0.74), (0.12 * r - 0.07, 0.4)]);
            }
            p.tupfer(METALL, 0., 0.02, 0.05, 0.05);
            p.strich(ROT, 0.05, &[(-0.62, 0.1), (-0.5, 0.26), (-0.3, 0.2), (-0.1, 0.24), (0.12, 0.3), (0.36, 0.2), (0.56, 0.3), (0.64, 0.14)]);
        }
        // The half moon, and the stars one gets for a good bed.
        Gaestehaus => {
            p.tupfer(GOLD, -0.1, 0., 0.58, 0.58);
            p.tupfer(BLAU, 0.13, 0.1, 0.48, 0.48);
            for (x, y, r) in [(0.3, 0.36, 0.13), (0.46, -0.12, 0.1), (0.1, -0.02, 0.085)] {
                for j in 0..5 {
                    let t = j as f32 * TAU / 5.;
                    let u = t + TAU / 10.;
                    let v = t - TAU / 10.;
                    p.flaeche(
                        CREME,
                        &[(x, y), (x + 0.42 * r * u.sin(), y + 0.42 * r * u.cos()), (x + r * t.sin(), y + r * t.cos()), (x + 0.42 * r * v.sin(), y + 0.42 * r * v.cos())],
                    );
                }
            }
        }
        Taverne | Braukeller => {
            p.strich(CREME, 0.104, &[(0.23, 0.223), (0.51, 0.211), (0.574, 0.036), (0.49, -0.21), (0.19, -0.253)]);
            p.flaeche(GOLD, &[(-0.428, -0.504), (0.269, -0.504), (0.21, 0.31), (-0.37, 0.31)]);
            p.strich(CREME, 0.086, &[(-0.457, -0.495), (0.297, -0.495)]);
            for x in [-0.243, -0.062, 0.114] {
                p.strich(ROT, 0.053, &[(x, 0.16), (x, -0.367)]);
            }
            for (x, y) in [(-0.33, 0.32), (-0.13, 0.433), (0.097, 0.39), (0.208, 0.33)] {
                p.tupfer(CREME, x, y, 0.169, 0.155);
            }
        }
        Fischer => {
            p.flaeche(GOLD, &[(0.299, 0.), (0.628, -0.387), (0.628, 0.41)]);
            p.flaeche(CREME, &[(-0.737, 0.), (-0.414, -0.322), (-0.079, -0.383), (0.455, 0.), (0.092, 0.32), (-0.27, 0.404)]);
            p.tupfer(BLAU, -0.419, 0.067, 0.075, 0.111);
            p.strich(BLAU, 0.057, &[(-0.235, 0.303), (-0.111, 0.009), (-0.214, -0.316)]);
            p.flaeche(GOLD, &[(-0.049, 0.), (0.132, -0.425), (0.19, -0.059)]);
        }
        Saege => {
            p.flaeche(CREME, &[(-0.55, -0.181), (0.668, 0.013), (0.677, 0.237), (-0.547, 0.276)]);
            for i in 0..7 {
                let x = -0.446 + i as f32 * 0.156;
                let y = x * 0.15 - 0.063;
                p.flaeche(CREME, &[(x, y), (x + 0.038, y - 0.198), (x + 0.179, y + 0.039)]);
            }
            p.tupfer(GOLD, -0.503, 0.001, 0.2, 0.401);
            p.tupfer(GRUEN, -0.53, 0., 0.074, 0.211);
        }
        Muehle => {
            p.tupfer(CREME, 0., 0., 0.644, 0.644);
            p.tupfer(ROT, 0., 0., 0.508, 0.508);
            for j in 0..8 {
                let t = j as f32 * TAU / 8.;
                let (x, y) = t.sin_cos();
                p.strich(GOLD, 0.092, &[(0., 0.), (x * 0.752, y * 0.752)]);
            }
            p.tupfer(CREME, 0., 0., 0.186, 0.186);
        }
        Weide => {
            for x in [-0.31, 0.176] {
                p.strich(GOLD, 0.097, &[(x, -0.147), (x - 0.038, -0.559)]);
            }
            for (x, y) in [(-0.369, 0.087), (-0.19, 0.231), (0.054, 0.222), (0.21, 0.021), (-0.03, -0.105), (-0.248, -0.093)] {
                p.tupfer(CREME, x, y, 0.246, 0.267);
            }
            p.tupfer(GOLD, 0.464, 0.126, 0.189, 0.297);
            p.tupfer(CREME, 0.403, 0.345, 0.192, 0.142);
            p.tupfer(METALL, 0.504, 0.171, 0.041, 0.058);
        }
        Salzerei => {
            p.flaeche(GOLD, &[(-0.379, -0.521), (0.379, -0.521), (0.497, 0.), (0.369, 0.411), (-0.369, 0.411), (-0.497, 0.)]);
            for y in [-0.343, 0.28] {
                p.strich(METALL, 0.091, &[(-0.449, y), (0.449, y)]);
            }
            p.flaeche(CREME, &[(-0.434, 0.388), (0.437, 0.388), (0., 0.729)]);
            p.flaeche(CREME, &[(0., -0.231), (0.198, -0.026), (0., 0.181), (-0.198, -0.026)]);
        }
        Tor => {
            p.flaeche(CREME, &[(-0.57, 0.45), (-0.373, -0.341), (0., -0.683), (0.373, -0.341), (0.57, 0.45)]);
            p.strich(BLAU, 0.172, &[(-0.384, -0.194), (0., 0.237), (0.384, -0.194)]);
            p.tupfer(ROT, 0., -0.224, 0.117, 0.098);
        }
        _ => unreachable!(),
    }
}
