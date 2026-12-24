//! The valley: heights, water, rock, trees, and how worn the grass is.
use crate::{Ort, Zufall, abstand};
use serde::{Deserialize, Serialize};

/// Fields a side, one metre each. The middle of the valley is the origin.
pub const N: usize = 256;
const H: f32 = N as f32 / 2.;

#[derive(Clone, Serialize, Deserialize)]
pub struct Baum {
    pub ort: Ort,
    /// 0 beech, 1 oak, 2 birch, 3 fir, 4 spruce.
    pub form: u8,
    pub dreh: f32,
    /// 0 a sapling, 1 a grown tree.
    pub wuchs: f32,
    /// Seconds since it was felled; stays a stump for a while.
    pub gefaellt: Option<f32>,
    /// The angle it fell towards.
    pub sturz: f32,
}
impl Baum {
    pub fn reif(&self) -> bool {
        self.gefaellt.is_none() && self.wuchs > 0.6
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Gebiet {
    pub name: String,
    pub mitte: Ort,
    pub eigen: bool,
    /// Thalers its lord asks for.
    pub preis: i32,
    /// Robbers camp here and must be driven out first.
    pub lager: Option<Ort>,
    /// What one would gain, guessed from afar.
    pub schatz: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Land {
    /// Heights at the corners of the fields, (N+1)².
    pub hoehe: Vec<f32>,
    pub fels: Vec<bool>,
    /// 0 grass, 1 a bare path.
    pub pfad: Vec<f32>,
    /// Paved with stone.
    pub belag: Vec<bool>,
    pub baeume: Vec<Baum>,
    pub gebiete: Vec<Gebiet>,
    /// Which of the valleys this is.
    #[serde(default)]
    pub tal: u8,
    /// Counts up with every change of the paths, for the picture.
    #[serde(skip)]
    pub stand: u32,
    /// Counts up when spades have moved earth.
    #[serde(skip)]
    pub gestalt: u32,
}
fn wuerfel(x: i32, y: i32, s: u32) -> f32 {
    let n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(2147483647));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.
}
pub fn rauschen(x: f32, y: f32, s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let w = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (w(x - i), w(y - j));
    let p = |a: i32, b: i32| wuerfel(i as i32 + a, j as i32 + b, s);
    (p(0, 0) * (1. - u) + p(1, 0) * u) * (1. - v) + (p(0, 1) * (1. - u) + p(1, 1) * u) * v
}
fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub const BURG: Ort = [-6., -46.];
/// Where water, rock and neighbours lie. The village itself starts at the same spot in each of them.
pub struct Tal {
    pub name: &'static str,
    /// Middle and radius of the lakes.
    seen: &'static [(Ort, f32)],
    /// The outcrops every village can quarry.
    pub klippen: &'static [Ort],
    /// Where the mountains begin and how high they rise.
    berge: ([f32; 2], f32),
    /// How dense the woods are, and how many of them are firs.
    wald: f32,
    nadel: f32,
    /// First winter in which raiders can arrive.
    pub(crate) raeuber_ab_winter: u32,
    /// How good the soil is.
    pub boden: f32,
    /// Whose soil is far better than the rest.
    pub kornkammer: usize,
    /// Name, middle, price and what one hopes to find; the last one is held by robbers.
    gebiete: [(&'static str, Ort, i32, &'static str); 6],
    /// The veins within reach first, then those behind the border.
    pub adern: &'static [(Ort, Ware, u16)],
}
use crate::Ware::{self, Eisen, Kohle};
pub const TAELER: [Tal; 3] = [
    // Lake and forest, a little of everything.
    Tal {
        name: "Auental",
        raeuber_ab_winter: 2,
        seen: &[([62., 34.], 36.)],
        klippen: &[[40., -44.]],
        berge: ([74., 126.], 17.),
        wald: 1.2,
        nadel: 0.,
        boden: 1.,
        kornkammer: 4,
        gebiete: [
            ("Auental", [0., -8.], 0, "Dorf"),
            ("Königsforst", [-92., -20.], 60, "alter Wald"),
            ("Rabenstein", [40., -98.], 90, "Fels und Erz"),
            ("Seewinkel", [104., 38.], 70, "Fisch und Lehm"),
            ("Moorwiese", [-30., 92.], 50, "guter Ackerboden"),
            ("Hohe Wacht", [-60., -100.], 0, "Eisen, sagt man"),
        ],
        adern: &[
            ([-38., -56.], Eisen, 60),
            ([52., -92.], Eisen, 160),
            ([30., -104.], Kohle, 200),
            ([64., -76.], Kohle, 120),
            ([-74., -96.], Eisen, 140),
            ([-98., -40.], Kohle, 90),
        ],
    },
    // Wide fields between two ponds. Bread is easy, wood and iron are not.
    Tal {
        name: "Weiherfeld",
        raeuber_ab_winter: 1,
        seen: &[([-58., 26.], 20.), ([56., 46.], 17.)],
        klippen: &[[-46., -48.]],
        berge: ([88., 130.], 12.),
        wald: 0.62,
        nadel: -0.16,
        boden: 1.2,
        kornkammer: 4,
        gebiete: [
            ("Weiherfeld", [0., -6.], 0, "Dorf"),
            ("Eichgrund", [96., -30.], 50, "alter Wald"),
            ("Kahler Kopf", [-52., -102.], 100, "Fels und Erz"),
            ("Schilfland", [-106., 40.], 55, "Fisch und Lehm"),
            ("Goldäcker", [26., 100.], 65, "guter Ackerboden"),
            ("Galgenhöhe", [52., -102.], 0, "Kohle, sagt man"),
        ],
        adern: &[
            ([44., -54.], Kohle, 50),
            ([-60., -88.], Eisen, 180),
            ([-36., -106.], Kohle, 120),
            ([-84., -70.], Eisen, 110),
            ([60., -92.], Kohle, 240),
            ([98., -56.], Eisen, 70),
        ],
    },
    // A narrow valley under the rock. Ore everywhere, and hardly a field that deserves the name.
    Tal {
        name: "Steingrund",
        raeuber_ab_winter: 1,
        seen: &[([46., 30.], 18.)],
        klippen: &[[38., -40.], [-52., -22.]],
        berge: ([62., 108.], 25.),
        wald: 1.2,
        nadel: 0.3,
        boden: 0.72,
        kornkammer: 3,
        gebiete: [
            ("Steingrund", [0., -8.], 0, "Dorf"),
            ("Tannicht", [-94., 26.], 55, "alter Wald"),
            ("Eisenkar", [-66., -92.], 90, "Fels und Erz"),
            ("Kuckucksau", [18., 96.], 80, "guter Ackerboden"),
            ("Sonnenleite", [104., 24.], 60, "Weide und Wald"),
            ("Teufelskanzel", [58., -100.], 0, "Eisen, sagt man"),
        ],
        adern: &[
            ([-40., -54.], Eisen, 80),
            ([-52., -22.], Kohle, 80),
            ([-70., -84.], Eisen, 260),
            ([-92., -58.], Kohle, 180),
            ([60., -88.], Eisen, 200),
            ([34., -104.], Kohle, 160),
            ([-100., 8.], Kohle, 90),
        ],
    },
];
impl Tal {
    /// Distance from the nearest shore, negative inside the water.
    fn ufer(&self, p: Ort) -> f32 {
        self.seen
            .iter()
            .map(|&(m, r)| {
                let w = (p[1] - m[1]).atan2(p[0] - m[0]);
                let r = r * (1. + 0.14 * (w * 3. + 0.7 + m[0]).sin() + 0.083 * (w * 5. + 2. + m[1]).sin());
                abstand([p[0], m[1] + (p[1] - m[1]) * 1.25], m) - r
            })
            .fold(f32::MAX, f32::min)
    }
    fn klippe(&self, p: Ort) -> f32 {
        self.klippen.iter().map(|k| abstand(p, *k)).fold(f32::MAX, f32::min)
    }
}
impl Land {
    pub fn neu(saat: u64) -> Self {
        let mut z = Zufall(saat.wrapping_mul(0x9e3779b97f4a7c15) | 1);
        // The seed tells which valley it is, so that a number is enough to find it again.
        let nr = (saat % 3) as usize;
        let tal = &TAELER[nr];
        let ([innen, aussen], gipfel) = tal.berge;
        let s = saat as u32;
        let mut hoehe = Vec::with_capacity((N + 1) * (N + 1));
        for j in 0..=N {
            for i in 0..=N {
                let p = [i as f32 - H, j as f32 - H];
                let r = p[0].hypot(p[1]);
                let flach = rauschen(p[0] / 42., p[1] / 42., s) * 3.2 + rauschen(p[0] / 13., p[1] / 13., s + 1) * 0.55;
                let rand = stufe(innen, aussen, r + 14. * (rauschen(p[0] / 30., p[1] / 30., s + 2) - 0.5));
                let berg = rand * (9. + gipfel * rauschen(p[0] / 24., p[1] / 24., s + 3));
                let huegel = 4.6 * (1. - stufe(15., 40., abstand(p, BURG)));
                let u = tal.ufer(p);
                let land = 1.1 + flach * stufe(8., 40., u) + berg * stufe(2., 30., u) + huegel + 3.4 * (1. - stufe(2., 9., tal.klippe(p)));
                hoehe.push(if u < 6. { (-3.2 + (land + 3.2) * stufe(-13., 6., u)).min(land) } else { land });
            }
        }
        let mut land =
            Land { hoehe, fels: vec![false; N * N], pfad: vec![0.; N * N], belag: vec![false; N * N], baeume: vec![], gebiete: vec![], tal: nr as u8, stand: 0, gestalt: 0 };
        for j in 0..N {
            for i in 0..N {
                let p = [i as f32 - H + 0.5, j as f32 - H + 0.5];
                let g = rauschen(p[0] / 9., p[1] / 9., s + 5);
                land.fels[j * N + i] = land.steil(p) > 0.75 || (p[1] < -48. && p[0] * tal.klippen[0][0] > 1000. && g > 0.72) || tal.klippe(p) < 4.5 + 4. * g;
            }
        }
        // Forest where the noise is high, thinner towards the clearing of the village.
        let mut j = -H + 3.;
        while j < H - 3. {
            let mut i = -H + 3.;
            while i < H - 3. {
                let p = [i + z.zwischen(-1.3, 1.3), j + z.zwischen(-1.3, 1.3)];
                let wuerf = z.zahl();
                i += 3.4;
                let frei = p[0].hypot((p[1] + 8.) * 0.95);
                let wald = rauschen(p[0] / 26., p[1] / 26., s + 7) * 0.75 + rauschen(p[0] / 9., p[1] / 9., s + 8) * 0.25;
                let dicht = stufe(34., 62., frei) * stufe(0.28, 0.6, wald) + 0.03 * stufe(12., 26., frei);
                if wuerf > dicht * 0.9 * tal.wald || land.y(p) < 0.75 || land.ist_fels(p) || abstand(p, BURG) < 21. {
                    continue;
                }
                let nadel = rauschen(p[0] / 34., p[1] / 34., s + 9) + land.y(p) * 0.025 + tal.nadel;
                let form = if nadel > 0.62 { 3 + z.unter(2) } else { [0, 0, 1, 2][z.unter(4)] };
                land.baeume.push(Baum { ort: p, form: form as u8, dreh: z.zwischen(0., 6.28), wuchs: z.zwischen(0.55, 1.), gefaellt: None, sturz: 0. });
            }
            j += 3.4;
        }
        land.gebiete = tal
            .gebiete
            .iter()
            .enumerate()
            .map(|(i, &(n, mitte, preis, schatz))| Gebiet {
                name: n.into(),
                mitte,
                eigen: i == 0,
                preis,
                lager: (preis == 0 && i > 0).then_some([mitte[0] * 0.9, mitte[1] * 0.94]),
                schatz: schatz.into(),
            })
            .collect();
        land
    }
    /// People walk here so often that the grass is gone, and nobody has paved it yet.
    pub fn trampelpfad(&self, p: Ort) -> bool {
        Self::feld(p).is_some_and(|f| self.pfad[f] > 0.45 && !self.belag[f])
    }
    /// The trodden trail through this spot, up to `weit` metres to either side.
    pub fn trampelspur(&self, o: Ort, weit: f32) -> Vec<Ort> {
        let tritt = |p: Ort| Self::feld(p).filter(|&f| !self.belag[f]).map_or(0., |f| self.pfad[f]);
        let voraus = |p: Ort, w: f32| [p[0] + 2. * w.sin(), p[1] + 2. * w.cos()];
        // How much a direction is walked on, looking a little further than the next step.
        let wert = |p: Ort, w: f32| tritt(voraus(p, w)) + 0.6 * tritt(voraus(voraus(p, w), w));
        let bester = |p: Ort, w: f32, k: i32| (-k..=k).map(|i| w + i as f32 * 0.2618).max_by(|a, b| wert(p, *a).total_cmp(&wert(p, *b))).unwrap();
        let geh = |mut w: f32| {
            let (mut p, mut spur) = (o, vec![]);
            while spur.len() < (weit / 2.) as usize && tritt(voraus(p, w)) > 0.3 {
                p = voraus(p, w);
                spur.push(p);
                w = bester(p, w, 3);
            }
            spur
        };
        let hin = bester(o, 0., 12);
        let mut spur = geh(bester(o, hin + std::f32::consts::PI, 4));
        spur.reverse();
        spur.push(o);
        spur.extend(geh(hin));
        spur
    }
    pub fn feld(p: Ort) -> Option<usize> {
        let (i, j) = (p[0] + H, p[1] + H);
        (i >= 0. && j >= 0. && i < N as f32 && j < N as f32).then(|| j as u32 as usize * N + i as u32 as usize)
    }
    pub fn ort(feld: usize) -> Ort {
        [(feld % N) as f32 - H + 0.5, (feld / N) as f32 - H + 0.5]
    }
    #[inline]
    pub fn y(&self, p: Ort) -> f32 {
        let (u, v) = ((p[0] + H).clamp(0., N as f32 - 0.001), (p[1] + H).clamp(0., N as f32 - 0.001));
        let (i, j) = (u as u32, v as u32);
        let (a, b) = (u - i as f32, v - j as f32);
        let h = |i: u32, j: u32| self.hoehe[j as usize * (N + 1) + i as usize];
        (h(i, j) * (1. - a) + h(i + 1, j) * a) * (1. - b) + (h(i, j + 1) * (1. - a) + h(i + 1, j + 1) * a) * b
    }
    /// Rise over one metre.
    pub fn steil(&self, p: Ort) -> f32 {
        let d = |a: Ort, b: Ort| self.y(a) - self.y(b);
        (d([p[0] + 1., p[1]], [p[0] - 1., p[1]]) / 2.).hypot(d([p[0], p[1] + 1.], [p[0], p[1] - 1.]) / 2.)
    }
    pub fn nass(&self, p: Ort) -> bool {
        self.y(p) < 0.15
    }
    pub fn ist_fels(&self, p: Ort) -> bool {
        Self::feld(p).is_none_or(|f| self.fels[f])
    }
    /// How far each territory is from here. The borders waver a little.
    fn weiten(&self, p: Ort) -> impl Iterator<Item = f32> + '_ {
        let q = [p[0] + 16. * (rauschen(p[0] / 18., p[1] / 18., 77) - 0.5), p[1] + 16. * (rauschen(p[0] / 18., p[1] / 18., 78) - 0.5)];
        self.gebiete.iter().enumerate().map(move |(i, g)| abstand(q, g.mitte) - if i == 0 { 26. } else { 0. })
    }
    /// Which territory a place belongs to.
    pub fn gebiet(&self, p: Ort) -> usize {
        self.weiten(p).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |g| g.0)
    }
    /// Above zero on our own dry land, zero right on the border.
    pub fn eigenes(&self, p: Ort) -> f32 {
        let naechstes = |eigen: bool| self.weiten(p).zip(&self.gebiete).filter(|(_, g)| g.eigen == eigen).map(|(d, _)| d).fold(500., f32::min);
        (naechstes(false) - naechstes(true)).min((self.y(p) - 0.15) * 6.)
    }
    /// Feet wear the grass down.
    pub fn tritt(&mut self, p: Ort, wie: f32) {
        if let Some(f) = Self::feld(p) {
            let alt = self.pfad[f];
            self.pfad[f] = (alt + wie * (1. - alt)).min(1.);
            if (alt * 12.) as u32 != (self.pfad[f] * 12.) as u32 {
                self.stand += 1;
            }
        }
    }
    pub(crate) fn pflastern(&mut self, b: &crate::Bau) {
        for f in 0..N * N {
            if b.drin(Self::ort(f), 0.) {
                (self.belag[f], self.pfad[f]) = (true, 1.);
            }
        }
        self.stand += 1;
    }
    /// Once a day grass comes back, saplings grow, stumps rot and seed anew.
    pub fn ein_tag(&mut self, z: &mut Zufall, bauten: &[crate::Bau]) {
        for (p, fest) in self.pfad.iter_mut().zip(&self.belag) {
            if !fest {
                *p = (*p * 0.94 - 0.004).max(0.);
            }
        }
        self.stand += 1;
        for b in &mut self.baeume {
            match b.gefaellt {
                // Nothing sprouts through a floor or between the posts of a building site.
                Some(t) if t > crate::TAG * 5. && !bauten.iter().any(|h| h.drin(b.ort, 1.5)) => {
                    (b.gefaellt, b.wuchs, b.dreh) = (None, 0.12, z.zwischen(0., 6.28));
                }
                None => b.wuchs = (b.wuchs + 0.035).min(1.),
                _ => {}
            }
        }
    }
}
/// Runoff traced downhill: how broad a shallow brook is in each field. It is drawn, and it wets
/// feet, but it stops nobody.
pub fn rinnen(land: &Land) -> Vec<u8> {
    let mut aus = vec![0; N * N];
    let hoehe: Vec<_> = (0..N * N).map(|i| land.y(Land::ort(i))).collect();
    let mut ordnung: Vec<_> = (0..N * N).collect();
    ordnung.sort_unstable_by(|&a, &b| hoehe[b].total_cmp(&hoehe[a]));
    let mut wasser = vec![0u32; N * N];
    let mut bett = vec![0f32; N * N];
    for i in ordnung {
        if i < N || i >= N * N - N || i % N == 0 || i % N == N - 1 || hoehe[i] < 1.1 {
            continue;
        }
        if hoehe[i] > 9. {
            wasser[i] += 1;
        }
        if wasser[i] == 0 {
            continue;
        }
        let nachbarn = [i - N - 1, i - N, i - N + 1, i - 1, i + 1, i + N - 1, i + N, i + N + 1];
        let j = nachbarn.into_iter().min_by(|&a, &b| hoehe[a].total_cmp(&hoehe[b])).unwrap();
        // A spring widens step by step, no brook begins at full breadth.
        bett[i] = ((wasser[i] as f32 - 34.) * 2.).clamp(0., bett[i] + 13.).min(172.);
        if hoehe[j] < hoehe[i] {
            wasser[j] += wasser[i];
            bett[j] = bett[j].max(bett[i]);
        }
        aus[i] = bett[i] as u8;
    }
    aus
}
