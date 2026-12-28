//! The sheet of a wide land. Where somebody was it is painted, where nobody was it is drawn with ink on bare parchment.
//! Knows nothing of Godot, so that regeln/examples/landbild.rs paints one without the game.
use regeln::orte::{Engenart, Fundstand, Kenntnis, Landstrich, NIEMAND, SPIELER, ZELLE};
use regeln::{Land, Ort, abstand, land::rauschen};

type P = [f32; 2];
type Farbe = [f32; 3];
const TINTE: Farbe = [78., 50., 32.];
const BLATT: Farbe = [226., 205., 164.];
const WASSER: Farbe = [112., 156., 172.];
/// What people have put up: where, how big, which colour.
pub type Dach = (Ort, f32, Farbe);

/// Wet paint in the colour of the country.
fn ton(s: Landstrich) -> Farbe {
    match s {
        Landstrich::Auwald => [140., 163., 106.],
        Landstrich::Heide => [190., 154., 158.],
        Landstrich::Moor => [140., 130., 98.],
        Landstrich::Nadelwald => [116., 143., 110.],
        Landstrich::Wacholder => [190., 184., 118.],
        Landstrich::Flussaue => [166., 188., 112.],
        Landstrich::Hochalm => [190., 205., 138.],
        Landstrich::Eichenhain => [162., 170., 98.],
        Landstrich::Karst => [206., 198., 174.],
        Landstrich::Rodung => [198., 192., 120.],
    }
}
fn misch(a: Farbe, b: Farbe, t: f32) -> Farbe {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}
fn mal(a: Farbe, f: f32) -> Farbe {
    a.map(|x| x * f)
}
/// The year goes over the paint, not over the parchment. `laub` is how much of it is leaves and grass.
fn im_jahr(c: Farbe, zeit: u32, laub: f32) -> Farbe {
    let hell = (c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15) / 255.;
    match zeit {
        2 => misch(c, [255. * (0.42 + 0.60 * hell), 255. * (0.14 + 0.72 * hell), 255. * (0.04 + 0.42 * hell)], 0.62 * laub),
        3 => misch(c, [255. * (0.44 + 0.56 * hell), 255. * (0.47 + 0.55 * hell), 255. * (0.53 + 0.50 * hell)], 0.72),
        _ => c,
    }
}
fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn wurf(i: i32, j: i32, s: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca77) ^ s.wrapping_mul(0xc2b2_ae3d);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    (h ^ h >> 15) as f32 / u32::MAX as f32
}
/// How many points from each to the nearest one that `ist`, roughly.
fn fern(n: usize, ist: impl Fn(usize) -> bool) -> Vec<f32> {
    let mut d: Vec<f32> = (0..n * n).map(|i| if ist(i) { 0. } else { 1e6 }).collect();
    let schraeg = std::f32::consts::SQRT_2;
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let mut w = d[i];
            if x > 0 {
                w = w.min(d[i - 1] + 1.);
            }
            if y > 0 {
                w = w.min(d[i - n] + 1.);
                if x > 0 {
                    w = w.min(d[i - n - 1] + schraeg);
                }
                if x + 1 < n {
                    w = w.min(d[i - n + 1] + schraeg);
                }
            }
            d[i] = w;
        }
    }
    for y in (0..n).rev() {
        for x in (0..n).rev() {
            let i = y * n + x;
            let mut w = d[i];
            if x + 1 < n {
                w = w.min(d[i + 1] + 1.);
            }
            if y + 1 < n {
                w = w.min(d[i + n] + 1.);
                if x + 1 < n {
                    w = w.min(d[i + n + 1] + schraeg);
                }
                if x > 0 {
                    w = w.min(d[i + n - 1] + schraeg);
                }
            }
            d[i] = w;
        }
    }
    d
}

struct Bogen {
    n: usize,
    p: Vec<Farbe>,
    /// How much of it is painted, 0 bare parchment.
    bunt: Vec<f32>,
    zeit: u32,
}
impl Bogen {
    fn bei(&self, x: f32, y: f32) -> usize {
        let m = self.n as i32 - 1;
        (y as i32).clamp(0, m) as usize * self.n + (x as i32).clamp(0, m) as usize
    }
    /// Every point in the box asks for a colour and how much of it.
    fn tupfe(&mut self, von: P, bis: P, tu: impl Fn(P, usize) -> Option<(Farbe, f32)>) {
        let m = self.n as i32;
        for y in (von[1].floor() as i32).max(0)..(bis[1].ceil() as i32 + 1).min(m) {
            for x in (von[0].floor() as i32).max(0)..(bis[0].ceil() as i32 + 1).min(m) {
                let i = (y * m + x) as usize;
                if let Some((c, a)) = tu([x as f32 + 0.5, y as f32 + 0.5], i) {
                    self.p[i] = misch(self.p[i], c, a.clamp(0., 1.));
                }
            }
        }
    }
    /// A stroke of the pen, so thick at its beginning and at its end.
    fn strich(&mut self, a: P, b: P, [von, bis]: P, c: Farbe, deckt: f32) {
        let r = von.max(bis) + 1.;
        let u = [b[0] - a[0], b[1] - a[1]];
        let l = (u[0] * u[0] + u[1] * u[1]).max(1e-6);
        self.tupfe([a[0].min(b[0]) - r, a[1].min(b[1]) - r], [a[0].max(b[0]) + r, a[1].max(b[1]) + r], |p, _| {
            let v = [p[0] - a[0], p[1] - a[1]];
            let t = ((u[0] * v[0] + u[1] * v[1]) / l).clamp(0., 1.);
            let w = von + (bis - von) * t + 0.5 - (v[0] - u[0] * t).hypot(v[1] - u[1] * t);
            (w > 0.).then_some((c, w.min(1.) * deckt))
        });
    }
    fn zug(&mut self, v: &[P], dick: f32, c: Farbe, deckt: f32) {
        v.windows(2).for_each(|w| self.strich(w[0], w[1], [dick; 2], c, deckt));
    }
    /// A filled shape without holes.
    fn flaeche(&mut self, v: &[P], c: Farbe, deckt: f32) {
        let g = |k: usize| v.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let ((x0, x1), (y0, y1)) = (g(0), g(1));
        self.tupfe([x0 - 1., y0 - 1.], [x1 + 1., y1 + 1.], |p, _| {
            let (mut d, mut drin) = (f32::MAX, false);
            for i in 0..v.len() {
                let (a, b) = (v[i], v[(i + 1) % v.len()]);
                let (u, w) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
                let t = ((u[0] * w[0] + u[1] * w[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-6)).clamp(0., 1.);
                d = d.min((w[0] - u[0] * t).hypot(w[1] - u[1] * t));
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + u[0] * (p[1] - a[1]) / u[1] {
                    drin = !drin;
                }
            }
            let w = if drin { 0.5 + d } else { 0.5 - d };
            (w > 0.).then_some((c, w.min(1.) * deckt))
        });
    }
    /// The parchment under a drawing, or the paint if somebody was there.
    fn farbe(&self, x: f32, y: f32, bunt: Farbe) -> (Farbe, f32) {
        let k = self.bunt[self.bei(x, y)];
        (misch(mal(BLATT, 1.02), bunt, k), k)
    }
    fn laubbaum(&mut self, [x, y]: P, g: f32, bunt: Farbe, s: u32) {
        let (c, k) = self.farbe(x, y, im_jahr(bunt, self.zeit, 1.));
        let feder = 0.5 + 0.12 * k;
        self.strich([x, y + g * 0.7], [x, y + g * 1.55], [0.9, 0.7], TINTE, feder);
        let dreh = 6.3 * wurf(x as i32, y as i32, s);
        self.tupfe([x - g * 1.4, y - g * 1.4], [x + g * 1.4, y + g * 1.4], |p, _| {
            let (dx, dy) = (p[0] - x, (p[1] - y) * 1.1);
            let (d, w) = (dx.hypot(dy), dy.atan2(dx));
            let r = g * (1. + 0.13 * (w * 5. + dreh).sin());
            let rand = 1. - ((d - r).abs() - 0.25).clamp(0., 1.);
            let voll = (r - d + 0.5).clamp(0., 1.);
            let c = mal(c, 1.05 - (0.07 + 0.15 * k) * (dx + dy) / g);
            let a = voll * (0.75 + 0.2 * k);
            Some((misch(c, TINTE, rand * feder * (0.62 + 0.38 * (1. - k))), a.max(rand * feder)))
        });
    }
    fn tanne(&mut self, [x, y]: P, g: f32, bunt: Farbe) {
        let (c, k) = self.farbe(x, y, im_jahr(bunt, self.zeit, 0.));
        let (oben, unten, b) = ([x, y - g * 1.7], y + g * 0.8, g * 0.86);
        self.strich([x, unten], [x, unten + g * 0.6], [0.8, 0.8], TINTE, 0.6);
        self.flaeche(&[oben, [x + b, unten], [x - b, unten]], mal(c, 1.06), 0.75 + 0.2 * k);
        self.flaeche(&[oben, [x + b, unten], [x + b * 0.12, unten - g * 0.15]], mal(c, 0.86 - 0.12 * k), 0.8);
        self.zug(&[oben, [x + b, unten], [x - b, unten], oben], 0.12, TINTE, 0.55);
    }
    /// A mountain as one draws it: light from the left, the right side hatched.
    fn berg(&mut self, [x, y]: P, b: f32, h: f32, s: u32) {
        let (c, k) = self.farbe(x, y, im_jahr([184., 172., 154.], self.zeit, 0.));
        let z = |i: i32| wurf(x as i32 + i, y as i32, s) - 0.5;
        let gipfel = [x + z(1) * b * 0.2, y - h];
        let links = [[x - b, y + z(2) * 2.], [x - b * 0.56, y - h * (0.44 + 0.1 * z(3))], [x - b * 0.3, y - h * (0.62 + 0.14 * z(4))]];
        let rechts = [[x + b * 0.3, y - h * (0.6 + 0.14 * z(5))], [x + b * 0.52, y - h * (0.38 + 0.12 * z(6))], [x + b, y + z(7) * 2.]];
        let fuss = [x + b * 0.06, y + 1.];
        self.flaeche(&[links[0], links[1], links[2], gipfel, rechts[0], rechts[1], rechts[2]], mal(c, 1.08), 0.96);
        let grat = [gipfel[0] + b * 0.1, y - h * 0.55];
        self.flaeche(&[gipfel, rechts[0], rechts[1], rechts[2], fuss, grat], mal(c, 0.93 - 0.17 * k), 0.8);
        // Snow lies on the high ones even when it is warm.
        if h > 24. {
            let weiss = misch(mal(BLATT, 1.08), [250., 250., 250.], k);
            self.flaeche(&[gipfel, [x + b * 0.2, y - h * 0.74], [x + b * 0.04, y - h * 0.68], [x - b * 0.06, y - h * 0.76], [x - b * 0.2, y - h * 0.72]], weiss, 0.9);
        }
        for i in 0..5 {
            let t = 0.16 + 0.17 * i as f32;
            let von = [gipfel[0] + (rechts[2][0] - gipfel[0]) * t, gipfel[1] + (y - gipfel[1]) * t + 1.5];
            self.strich(von, [von[0] - b * 0.12, von[1] + h * 0.24], [0.28, 0.05], TINTE, 0.6 - 0.15 * k);
        }
        self.zug(&[links[0], links[1], links[2], gipfel, rechts[0], rechts[1], rechts[2]], 0.42, TINTE, 0.85);
        self.zug(&[gipfel, grat], 0.15, TINTE, 0.5);
    }
    fn haus(&mut self, [x, y]: P, g: f32, dach: Farbe, bunt: f32) {
        let dach = misch(mal(BLATT, 0.9), dach, bunt);
        let wand = misch(mal(BLATT, 1.06), [246., 234., 206.], bunt);
        self.flaeche(&[[x - g, y], [x + g, y], [x + g, y + g], [x - g, y + g]], wand, 1.);
        self.flaeche(&[[x - g * 1.25, y + 0.3], [x - g * 0.6, y - g], [x + g * 0.8, y - g], [x + g * 1.3, y + 0.3]], dach, 1.);
        self.zug(&[[x - g, y], [x - g, y + g], [x + g, y + g], [x + g, y]], 0.1, TINTE, 0.75);
        self.zug(&[[x - g * 1.25, y + 0.3], [x - g * 0.6, y - g], [x + g * 0.8, y - g], [x + g * 1.3, y + 0.3], [x - g * 1.25, y + 0.3]], 0.15, TINTE, 0.85);
    }
    fn zelt(&mut self, [x, y]: P, g: f32, c: Farbe) {
        self.flaeche(&[[x, y - g], [x + g, y + g * 0.7], [x - g, y + g * 0.7]], c, 1.);
        self.zug(&[[x, y - g], [x + g, y + g * 0.7], [x - g, y + g * 0.7], [x, y - g]], 0.15, TINTE, 0.85);
    }
    /// Two towers and a wall, with a pennant in the colour of its lord.
    fn burg(&mut self, [x, y]: P, g: f32, tuch: Farbe) {
        let stein = [226., 214., 192.];
        let mut kasten = |von: P, bis: P, zinnen: i32| {
            self.flaeche(&[von, [bis[0], von[1]], bis, [von[0], bis[1]]], stein, 1.);
            self.flaeche(&[[bis[0] - (bis[0] - von[0]) * 0.3, von[1]], [bis[0], von[1]], bis, [bis[0] - (bis[0] - von[0]) * 0.3, bis[1]]], mal(stein, 0.76), 1.);
            self.zug(&[von, [von[0], bis[1]], bis, [bis[0], von[1]], von], 0.3, TINTE, 0.95);
            let b = (bis[0] - von[0]) / (2 * zinnen - 1) as f32;
            for i in 0..zinnen {
                let l = von[0] + 2. * b * i as f32;
                self.flaeche(&[[l, von[1] - 2.2], [l + b, von[1] - 2.2], [l + b, von[1] + 0.5], [l, von[1] + 0.5]], mal(TINTE, 1.2), 0.95);
            }
        };
        kasten([x - g, y - g * 0.15], [x + g, y + g * 0.8], 5);
        kasten([x - g * 1.2, y - g * 0.7], [x - g * 0.5, y + g * 0.85], 3);
        kasten([x + g * 0.42, y - g], [x + g * 1.15, y + g * 0.85], 3);
        self.flaeche(&[[x - g * 0.3, y + g * 0.8], [x - g * 0.3, y + g * 0.4], [x, y + g * 0.2], [x + g * 0.25, y + g * 0.4], [x + g * 0.25, y + g * 0.8]], TINTE, 0.95);
        let mast = x + g * 0.8;
        self.strich([mast, y - g], [mast, y - g * 1.9], [0.4, 0.4], TINTE, 1.);
        self.flaeche(&[[mast, y - g * 1.9], [mast + g * 0.95, y - g * 1.68], [mast, y - g * 1.4]], tuch, 1.);
        self.zug(&[[mast, y - g * 1.9], [mast + g * 0.95, y - g * 1.68], [mast, y - g * 1.4]], 0.1, TINTE, 0.8);
    }
    fn windrose(&mut self, [x, y]: P, r: f32) {
        for (rad, dick) in [(0.62, 0.35), (0.7, 0.15)] {
            let v: Vec<P> = (0..=48).map(|i| (i as f32 / 48. * std::f32::consts::TAU).sin_cos()).map(|(s, c)| [x + s * r * rad, y + c * r * rad]).collect();
            self.zug(&v, dick, TINTE, 0.75);
        }
        for k in [1, 3, 5, 7, 0, 2, 4, 6] {
            let w = k as f32 * std::f32::consts::FRAC_PI_4;
            let lang = r * if k % 2 == 1 {
                0.6
            } else if k == 0 {
                1.12
            } else {
                0.96
            };
            let auf = |w: f32, l: f32| [x + w.sin() * l, y - w.cos() * l];
            let (spitze, a, b) = (auf(w, lang), auf(w - 0.39, r * 0.2), auf(w + 0.39, r * 0.2));
            self.flaeche(&[[x, y], a, spitze], mal(BLATT, 1.05), 1.);
            self.flaeche(&[[x, y], b, spitze], if k == 0 { [150., 44., 30.] } else { mal(TINTE, 1.15) }, 0.95);
            self.zug(&[a, spitze, b], 0.12, TINTE, 0.9);
        }
    }
}
enum Ding {
    Berg(f32, f32),
    Laub(f32, Farbe),
    Tanne(f32, Farbe),
    Halme(Farbe),
    Haus(f32, Farbe, f32),
    Zelt(f32, Farbe),
    Burg(f32, Farbe),
}
/// The whole land, `n` points a side as it has metres. `tuch` is the colour of everybody who owns something, by his number.
pub fn male(l: &Land, haeuser: &[Dach], tuch: &[[u8; 3]], zeit: u32) -> Vec<u8> {
    let n = l.n();
    let ecke = l.raster.ecke();
    let auf = |o: Ort| [o[0] - ecke[0], o[1] - ecke[1]];
    let ort = |i: usize| [(i % n) as f32 + 0.5 + ecke[0], (i / n) as f32 + 0.5 + ecke[1]];
    let kennt = |g: usize| l.gebiete.get(g).map_or(Kenntnis::Unbekannt, |x| x.kenntnis);
    let wem = |g: usize| l.besitzer(g);
    let farbe = |b: u8| tuch.get(b as usize).copied().unwrap_or([120, 110, 100]).map(f32::from);

    // What one knows, wavering like the edge of a wash that dried.
    let m = l.zellen();
    let mut wissen: Vec<f32> = l.orte.gebiete.0.iter().map(|&g| [0., 0.42, 1.][kennt(g as usize) as usize]).collect();
    wissen.resize(m * m, 0.);
    for _ in 0..3 {
        for je in [1, m] {
            let v = wissen.clone();
            for (k, w) in wissen.iter_mut().enumerate() {
                let hier = if je == 1 { k % m } else { k / m };
                *w = (v[if hier > 0 { k - je } else { k }] + v[k] + v[if hier + 1 < m { k + je } else { k }]) / 3.;
            }
        }
    }
    let toene: Vec<Farbe> = {
        let mut t: Vec<Farbe> = (0..m * m).map(|z| ton(l.landstrich(l.zellort(z)))).collect();
        for je in [1, m, 1, m] {
            let v = t.clone();
            for (k, w) in t.iter_mut().enumerate() {
                let hier = if je == 1 { k % m } else { k / m };
                let (a, b) = (v[if hier > 0 { k - je } else { k }], v[if hier + 1 < m { k + je } else { k }]);
                *w = std::array::from_fn(|q| (a[q] + v[k][q] + b[q]) / 3.);
            }
        }
        t
    };
    // Between the middles of the cells.
    let zellen = |i: usize| {
        let [u, v] = [i % n, i / n].map(|k| ((k as f32 + 0.5) / ZELLE as f32 - 0.5).clamp(0., m as f32 - 1.001));
        let (a, b) = (u as usize, v as usize);
        ([b * m + a, b * m + a + 1, (b + 1) * m + a, (b + 1) * m + a + 1], [u - a as f32, v - b as f32])
    };
    let zwischen = |w: [f32; 4], [a, b]: P| (w[0] * (1. - a) + w[1] * a) * (1. - b) + (w[2] * (1. - a) + w[3] * a) * b;

    // The ground, on as many threads as it takes, since every point stands for itself.
    struct Grund {
        gebiet: u8,
        nass: bool,
        farbe: Farbe,
        bunt: f32,
    }
    let haende = std::thread::available_parallelism().map_or(2, |h| h.get()).clamp(1, 4);
    let mal_grund = |von: usize, bis: usize| -> Vec<Grund> {
        (von * n..bis * n)
            .map(|i| {
                let o = ort(i);
                let y = l.y(o);
                let nass = (y < 0. || l.im_bach(o)) && !l.furt(o);
                let (z, uv) = zellen(i);
                let w = zwischen(z.map(|k| wissen[k]), uv) + 0.34 * (0.65 * rauschen(o[0] / 17., o[1] / 17., 41) + 0.35 * rauschen(o[0] / 5., o[1] / 5., 42) - 0.5);
                // A thin wash where one only saw it from afar, then the full colour.
                let bunt = 0.42 * stufe(0.16, 0.36, w) + 0.58 * stufe(0.56, 0.86, w);
                let papier = 0.955 + 0.05 * rauschen(o[0] / 2.1, o[1] / 2.6, 43) + 0.05 * rauschen(o[0] / 90., o[1] / 90., 44);
                let licht = (l.y([o[0] - 2., o[1] - 2.]) - l.y([o[0] + 2., o[1] + 2.])) * 0.055;
                let grund = if nass {
                    let mut c = mal(WASSER, 1. - 0.035 * (-y).clamp(0., 5.));
                    if zeit == 3 {
                        c = misch(c, [206., 222., 230.], 0.5);
                    }
                    c
                } else {
                    let c = if l.fels[i] {
                        [176., 164., 146.]
                    } else {
                        let t = |q: usize| zwischen(z.map(|k| toene[k][q]), uv);
                        [t(0), t(1), t(2)]
                    };
                    // Paint dries in clouds.
                    let c = mal(im_jahr(c, zeit, if l.fels[i] { 0. } else { 1. }), 0.93 + 0.15 * rauschen(o[0] / 34., o[1] / 34., 45));
                    if l.belag[i] > 0 || l.pfad[i] > 0.4 && abstand(o, [0.; 2]) < 90. { misch(c, [226., 200., 152.], 0.85) } else { c }
                };
                let blank = mal(if nass { misch(BLATT, WASSER, 0.2) } else { BLATT }, 1. + 0.3 * licht.clamp(-0.4, 0.3));
                let voll = mal(grund, 1. + if nass { 0. } else { licht.clamp(-0.3, 0.22) });
                Grund { gebiet: l.gebiet(o) as u8, nass, farbe: mal(misch(blank, voll, bunt * 0.94), papier), bunt }
            })
            .collect()
    };
    let grund: Vec<Grund> = std::thread::scope(|s| {
        let v: Vec<_> = (0..haende).map(|k| (k * n / haende, (k + 1) * n / haende)).map(|(a, b)| s.spawn(move || mal_grund(a, b))).collect();
        v.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    if grund.len() != n * n {
        return vec![200; n * n * 3];
    }
    let mut b = Bogen { n, p: grund.iter().map(|g| g.farbe).collect(), bunt: grund.iter().map(|g| g.bunt).collect(), zeit };

    // Shores, with two fainter lines out on the water as the old masters drew them.
    let zum_ufer = fern(n, |i| !grund[i].nass);
    for (i, &d) in zum_ufer.iter().enumerate() {
        if d > 0. {
            let linie = |wo: f32, dick: f32| (1. - ((d - wo).abs() - dick).max(0.)).max(0.);
            let a = (0.72 * linie(1., 0.3)).max(0.26 * linie(5., 0.)).max(0.15 * linie(9., 0.));
            b.p[i] = misch(b.p[i], misch(TINTE, [40., 70., 86.], 0.6 * grund[i].bunt), a);
        }
    }

    // Whose it is: a band of his cloth along the inside of his border, and a breath of it over the rest.
    let gilt = |i: usize| {
        let g = grund[i].gebiet as usize;
        if kennt(g) >= Kenntnis::Gesehen { Some((g, wem(g))) } else { None }
    };
    let nebenan = |i: usize, tu: &dyn Fn(usize) -> bool| (i % n + 1 < n && tu(i + 1)) || (i / n + 1 < n && tu(i + n)) || (i % n > 0 && tu(i - 1)) || (i / n > 0 && tu(i - n));
    let zum_herrn = fern(n, |i| {
        let hier = gilt(i).map(|x| x.1);
        hier.is_some_and(|h| h != NIEMAND) && nebenan(i, &|j| gilt(j).map(|x| x.1) != hier)
    });
    for i in 0..n * n {
        let Some((g, herr)) = gilt(i) else { continue };
        let innen = nebenan(i, &|j| grund[j].gebiet as usize != g);
        if herr != NIEMAND {
            let (d, c) = (zum_herrn[i], farbe(herr));
            let nass = if grund[i].nass { 0.5 } else { 1. };
            let kante = 0.9 + 0.2 * rauschen((i % n) as f32 / 6., (i / n) as f32 / 6., 46);
            // White cloth would be lost on the parchment: it lies thicker, and ink holds it in on the other side as well.
            let blass = stufe(150., 210., (c[0] + c[1] + c[2]) / 3.);
            let band = ((0.66 + 0.24 * blass) * (1. - stufe(9., 15., d * kante))).max(0.1) * nass;
            b.p[i] = misch(b.p[i], mal(c, 0.72 + b.p[i][1] / 640.), band);
            b.p[i] = misch(b.p[i], TINTE, 0.6 * blass * nass * (1. - ((d * kante - 11.5).abs() / 1.2).min(1.)));
            if d < 1.5 {
                b.p[i] = misch(b.p[i], mal(c, 0.42), 0.85);
            }
        }
        if innen && (herr == NIEMAND || zum_herrn[i] > 1.5) && (i % n + i / n) % 7 < 4 && !grund[i].nass {
            b.p[i] = misch(b.p[i], TINTE, 0.55);
        }
    }

    // Where a drawing would lie on something that matters.
    let mut belegt = vec![false; n * n];
    let mut halte_frei = |p: P, r: f32| {
        for y in (p[1] - r).max(0.) as usize..((p[1] + r) as usize).min(n) {
            for x in (p[0] - r).max(0.) as usize..((p[0] + r) as usize).min(n) {
                if (x as f32 - p[0]).hypot(y as f32 - p[1]) < r {
                    belegt[y * n + x] = true;
                }
            }
        }
    };
    for s in &l.orte.strassen {
        if s.punkte.len() < 4 {
            continue;
        }
        let v: Vec<P> = s.punkte.iter().map(|p| auf(*p)).collect();
        v.iter().for_each(|p| halte_frei(*p, 7.));
        let dick = if s.heerweg { 1.5 } else { 0.8 };
        let bekannt = |b: &Bogen, p: P| b.bunt[b.bei(p[0], p[1])];
        for w in v.windows(2) {
            let k = bekannt(&b, w[0]);
            if k > 0.3 {
                b.strich(w[0], w[1], [dick + 0.7; 2], mal(TINTE, 1.3), 0.6 * k);
            }
        }
        let mut weg = 0.;
        for w in v.windows(2) {
            let k = bekannt(&b, w[0]);
            if k > 0.3 {
                b.strich(w[0], w[1], [dick; 2], [240., 216., 168.], 0.4 + 0.6 * k);
            } else if weg % 12. < 6.5 {
                b.strich(w[0], w[1], [dick * 0.5; 2], TINTE, 0.6);
            }
            weg += abstand(w[0], w[1]);
        }
    }
    let mut dinge: Vec<(P, Ding)> = vec![];
    for &(o, r, c) in haeuser {
        let p = auf(o);
        halte_frei(p, 9.);
        dinge.push((
            p,
            match r {
                15.0.. => Ding::Burg(8., farbe(SPIELER)),
                7.0.. => Ding::Haus(3.4, c, 1.),
                4.5.. => Ding::Zelt(3.4, c),
                _ => Ding::Zelt(1.6, c),
            },
        ));
    }
    const ZIEGEL: Farbe = [186., 82., 52.];
    for s in l.orte.sitze.iter().filter(|s| s.besitzer != SPIELER) {
        halte_frei(auf(s.burg.ort), 22.);
        halte_frei(auf(s.dorf.ort), 26.);
        if kennt(s.gebiet) >= Kenntnis::Gesehen {
            dinge.push((auf(s.burg.ort), Ding::Burg(11., farbe(wem(s.gebiet)))));
            let k = [0.25, 0.4, 1.][kennt(s.gebiet) as usize];
            // His real houses if somebody has seen them, else what one imagines from afar.
            let echt = haeuser.iter().any(|h| abstand(h.0, s.burg.ort) < 90.);
            for i in 0..if echt { 0 } else { 6 } {
                let (sn, cs) = (i as f32 * 1.05 + s.dorf.dreh).sin_cos();
                let r = if i % 2 == 0 { 11. } else { 17. };
                let p = auf(s.dorf.ort);
                dinge.push(([p[0] + sn * r, p[1] + cs * r * 0.8], Ding::Haus(4.2, ZIEGEL, k)));
            }
        }
    }
    for w in &l.orte.weiler {
        halte_frei(auf(w.platz.ort), 18.);
        if kennt(w.gebiet) >= Kenntnis::Gesehen {
            let k = [0.25, 0.4, 1.][kennt(w.gebiet) as usize];
            w.hoefe.iter().take(4).for_each(|h| dinge.push((auf(h.ort), Ding::Haus(3.8, [176., 142., 88.], k))));
        }
    }
    for e in &l.orte.engen {
        halte_frei(auf(e.ort), if e.art == Engenart::Pass { 26. } else { 16. });
    }
    // Every wood gets as many trees as one can draw, not as many as there are.
    const WALD: usize = 13;
    let je = n.div_ceil(WALD);
    let mut dicht = vec![[0u16; 2]; je * je];
    for x in l.baeume.iter().filter(|x| x.reif()) {
        let p = auf(x.ort);
        if (0. ..n as f32).contains(&p[0]) && (0. ..n as f32).contains(&p[1]) {
            dicht[p[1] as usize / WALD * je + p[0] as usize / WALD][(x.form > 2) as usize] += 1;
        }
    }
    let grenze = |i: usize| zum_herrn[i] < 7. && gilt(i).is_some_and(|g| g.1 != NIEMAND);
    for (k, [laub, nadel]) in dicht.iter().enumerate() {
        let (i, j) = ((k % je) as i32, (k / je) as i32);
        let p = [(i as f32 + 0.25 + 0.5 * wurf(i, j, 1)) * WALD as f32, (j as f32 + 0.25 + 0.5 * wurf(i, j, 2)) * WALD as f32];
        let hier = b.bei(p[0], p[1]);
        if belegt[hier] || grund[hier].nass || l.fels[hier] || grenze(hier) || p.iter().any(|x| *x < 16. || *x > n as f32 - 18.) {
            continue;
        }
        let strich = l.landstrich(ort(hier));
        let g = 4.1 + 1.2 * wurf(i, j, 3);
        if laub + nadel >= 2 && wurf(i, j, 4) < 0.42 + 0.13 * (laub + nadel) as f32 {
            let gruen = 0.86 + 0.26 * wurf(i, j, 5);
            dinge.push((
                p,
                match (nadel > laub, strich) {
                    (true, Landstrich::Wacholder) => Ding::Tanne(g * 0.72, mal([112., 128., 78.], gruen)),
                    (true, _) => Ding::Tanne(g, mal([80., 112., 74.], gruen)),
                    (_, Landstrich::Moor) => Ding::Laub(g * 0.7, mal([146., 142., 96.], gruen)),
                    (_, Landstrich::Auwald) => Ding::Laub(g, mal([110., 146., 82.], gruen)),
                    _ => Ding::Laub(g, mal([126., 150., 72.], gruen)),
                },
            ));
        } else if wurf(i, j, 6) < 0.42 {
            match strich {
                Landstrich::Moor => dinge.push((p, Ding::Halme([92., 84., 50.]))),
                Landstrich::Heide => dinge.push((p, Ding::Halme([150., 84., 112.]))),
                Landstrich::Flussaue if wurf(i, j, 7) < 0.3 => dinge.push((p, Ding::Halme([104., 130., 62.]))),
                _ => {}
            }
        }
    }
    const FELS: usize = 24;
    let je = n / FELS;
    for k in 0..je * je {
        let (i, j) = (k % je, k / je);
        let (mut da, mut hoch) = (0, 0f32);
        for y in (j * FELS..(j + 1) * FELS).step_by(3) {
            for x in (i * FELS..(i + 1) * FELS).step_by(3) {
                da += l.fels[y * n + x] as i32;
                hoch = hoch.max(l.y(ort(y * n + x)));
            }
        }
        let (a, c) = (wurf(i as i32, j as i32, 8), wurf(i as i32, j as i32, 9));
        let p = [(i as f32 + 0.3 + 0.4 * a) * FELS as f32, (j as f32 + 0.62 + 0.3 * c) * FELS as f32];
        let hier = b.bei(p[0], p[1]);
        if da < 26 || belegt[hier] || p[0] < 34. || p[0] > n as f32 - 34. || p[1] > n as f32 - 16. {
            continue;
        }
        let g = (0.62 + hoch / 60.).min(1.2) * (0.86 + 0.3 * a);
        dinge.push((p, Ding::Berg(17. * g, 24. * g)));
    }
    dinge.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    for (k, (p, d)) in dinge.into_iter().enumerate() {
        match d {
            Ding::Berg(w, h) => b.berg(p, w, h, 5),
            Ding::Laub(g, c) => b.laubbaum(p, g, c, k as u32),
            Ding::Tanne(g, c) => b.tanne(p, g, c),
            Ding::Halme(c) => {
                let (c, k) = (misch(TINTE, c, b.bunt[b.bei(p[0], p[1])]), 0.7);
                [-3f32, 0., 3.].iter().for_each(|x| b.strich([p[0] + x * 0.4, p[1] + 2.], [p[0] + x, p[1] - 3. + x.abs() * 0.5], [0.4, 0.2], c, k));
            }
            Ding::Haus(g, c, k) => b.haus(p, g, c, k),
            Ding::Zelt(g, c) => b.zelt(p, g, c),
            Ding::Burg(g, c) => b.burg(p, g, c),
        }
    }
    for e in l.orte.engen.iter().filter(|e| e.gebiete.iter().any(|&g| kennt(g) >= Kenntnis::Gesehen)) {
        let (p, (s, c)) = (auf(e.ort), e.dreh.sin_cos());
        let q = |laengs: f32, quer: f32| [p[0] + s * laengs + c * quer, p[1] + c * laengs - s * quer];
        match e.art {
            Engenart::Bruecke => {
                let l = e.lang / 2. + 2.;
                b.flaeche(&[q(-l, -3.6), q(l, -3.6), q(l, 3.6), q(-l, 3.6)], [214., 178., 124.], 1.);
                for w in [-3.6, 3.6] {
                    b.zug(&[q(-l - 2., w * 1.5), q(-l, w), q(l, w), q(l + 2., w * 1.5)], 0.6, TINTE, 0.95);
                }
                (-3..=3).for_each(|i| b.strich(q(i as f32 * l / 3.6, -3.), q(i as f32 * l / 3.6, 3.), [0.1; 2], TINTE, 0.6));
            }
            // Stones to step on.
            Engenart::Furt => (-2..=2).for_each(|i| {
                let v: Vec<P> = (0..8)
                    .map(|k| (k as f32 * 0.785).sin_cos())
                    .map(|(a, b)| [q(i as f32 * 5., (i % 2) as f32)[0] + a * 2.4, q(i as f32 * 5., (i % 2) as f32)[1] + b * 1.9])
                    .collect();
                b.flaeche(&v, [232., 222., 200.], 1.);
                b.zug(&v, 0.25, TINTE, 0.9);
            }),
            // The way goes through between two brackets.
            Engenart::Pass => {
                for w in [-1f32, 1.] {
                    let v: Vec<P> = (-4..=4).map(|i| q(i as f32 * 2.6, w * (6. + (i as f32 * 0.55).powi(2)))).collect();
                    b.zug(&v, 1.7, mal(BLATT, 1.04), 0.8);
                    b.zug(&v, 0.75, [140., 44., 28.], 0.95);
                }
            }
        }
    }
    for f in l.orte.fundorte.iter().filter(|f| f.stand != Fundstand::Verborgen) {
        let p = auf(f.ort);
        for w in [-1f32, 1.] {
            b.strich([p[0] - 5., p[1] - 5. * w], [p[0] + 5., p[1] + 5. * w], [1.3, 0.9], [160., 40., 26.], 0.9);
        }
    }
    // The rose in the corner of which one knows least, never on a castle.
    let r = n as f32 * 0.052;
    let innen = 2. * r;
    let ecken = [[innen, innen], [n as f32 - innen, innen], [innen, n as f32 - innen], [n as f32 - innen; 2]];
    let sitz = |p: &P| l.orte.sitze.iter().map(|s| abstand(auf(s.burg.ort), *p).min(abstand(auf(s.dorf.ort), *p))).fold(f32::MAX, f32::min);
    if let Some(p) =
        ecken.into_iter().filter(|p| sitz(p) > 2.2 * r).min_by(|a, c| (b.bunt[b.bei(a[0], a[1])] - sitz(a) / 1e4).total_cmp(&(b.bunt[b.bei(c[0], c[1])] - sitz(c) / 1e4)))
    {
        b.tupfe([p[0] - 1.6 * r, p[1] - 1.6 * r], [p[0] + 1.6 * r, p[1] + 1.6 * r], |q, _| Some((BLATT, 0.85 * (1. - stufe(0.9 * r, 1.5 * r, abstand(p, q))))));
        b.windrose(p, r);
    }
    // The sheet itself: a ruled border, and brown where hands have held it.
    for i in 0..n * n {
        let rand = (i % n).min(i / n).min(n - 1 - i % n).min(n - 1 - i / n) as f32;
        if rand < 12. {
            b.p[i] = misch(b.p[i], mal(BLATT, 0.94), if rand < 9. { 1. } else { 0. });
            let a = (1. - ((rand - 9.).abs() - 0.5).clamp(0., 1.)).max(0.7 * (1. - ((rand - 5.).abs() - 0.1).clamp(0., 1.)));
            b.p[i] = misch(b.p[i], TINTE, 0.8 * a);
        }
        let o = [(i % n) as f32, (i / n) as f32];
        let alt = 1. - stufe(0., 46., rand + 26. * (rauschen(o[0] / 40., o[1] / 40., 47) - 0.4));
        b.p[i] = misch(b.p[i], [150., 104., 60.], 0.34 * alt);
    }
    b.p.iter().flat_map(|c| c.map(|x| x.clamp(0., 255.) as u8)).collect()
}
