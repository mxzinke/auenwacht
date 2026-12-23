//! Shared metre grid for navigation, tactical cover, building checks and the
//! render mesh. The two duel maps are symmetric about [16, 2.5].
use crate::{
    map::network,
    march::{self, Croft, Place},
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub type Point = [f32; 2];
pub const X0: i32 = -43;
pub const Z0: i32 = -47;
pub const W: usize = 119;
pub const H: usize = 100;
pub const N: usize = W * H;
pub const WOODS: u8 = 1;
pub const ROCK: u8 = 2;
pub const ORE: u8 = 3;
pub const WATER: u8 = 4;
pub const FIELD: u8 = 5;
pub const CLIFF: u8 = 6;
pub const BRIDGE: u8 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Landscape {
    #[default]
    Aue,
    Forst,
    March,
}

pub fn mirror(p: Point, side: usize) -> Point {
    if side == 0 {
        p
    } else {
        [32.0 - p[0], 5.0 - p[1]]
    }
}

pub fn distance(a: Point, b: Point) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn lerp(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

pub fn closest(p: Point, a: Point, b: Point) -> Point {
    let v = [b[0] - a[0], b[1] - a[1]];
    let l = v[0] * v[0] + v[1] * v[1];
    let t = ((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / l.max(0.001);
    lerp(a, b, t.clamp(0., 1.))
}
pub fn segment_dist(p: Point, a: Point, b: Point) -> f32 {
    distance(p, closest(p, a, b))
}

pub fn castle(side: usize) -> Point {
    mirror([-7.5, -10.9], side)
}
pub fn square(side: usize) -> Point {
    mirror([-2., 1.8], side)
}
pub fn gate(side: usize) -> Point {
    mirror([-6.6, -5.4], side)
}

pub(crate) fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(crate) fn hill(p: Point, c: Point, radius: f32) -> f32 {
    smooth(1. - distance(p, c) / radius)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Vein {
    pub at: Point,
    pub metal: usize,
    #[serde(skip)]
    cells: Vec<usize>,
}

#[derive(Clone, Serialize)]
pub struct Ground {
    pub w: usize,
    pub h: usize,
    pub x0: i32,
    pub z0: i32,
    pub cm: Vec<i16>,
    pub biome: Vec<u8>,
    pub roads: Vec<bool>,
    pub ways: Vec<Vec<Point>>,
    /// Villages and strips of the march. The short maps have none.
    /// Ore bodies of the march, each with its metal in the order of the ores.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub veins: Vec<Vein>,
    #[serde(skip)]
    pub places: Vec<Place>,
    #[serde(skip)]
    pub crofts: Vec<Croft>,
    /// Path costs of the land itself, filled by the first survey in play.
    #[serde(skip)]
    pub(crate) surveys: Surveys,
}

/// The ground never changes once a game runs, so terrain, crofts and
/// places cost the same in every survey of one kind. A copy of a ground
/// is still being drawn and starts without, so nothing stale survives.
#[derive(Default)]
pub(crate) struct Surveys(pub(crate) [OnceLock<Vec<u16>>; 2]);

impl Clone for Surveys {
    fn clone(&self) -> Self {
        Self::default()
    }
}

fn generate(p: Point, land: Landscape) -> (i16, u8) {
    // All layout constraints are evaluated on a single bank and rotated to
    // the other side. The noise, too, has half-turn symmetry.
    let [wx, wz] = p;
    let flip = wx > 16. || (wx == 16. && wz > 2.5);
    let p = mirror(p, flip as usize);
    let [x, z] = p;
    let a = x - 16.;
    let b = z - 2.5;
    let noise = (x * 0.77 + z * 0.34).cos() * 0.16
        + (z * 0.58 - x * 0.21).cos() * 0.13
        + (x * 1.77 + z * 1.81).sin() * 0.05;
    let ridge = (a * 0.21).cos() * (b * 0.15).cos() * 0.43 + (a * 0.24 + b * 0.27).cos() * 0.25;
    let rough = if land == Landscape::Forst { 1.4 } else { 1. };
    let mut height = 1.25
        + ridge
        + noise * 0.65
        + hill(p, [-24., -16.], 14.) * 3.4
        + hill(p, [1., -19.], 10.) * 2.7
        + hill(p, [-15., 21.], 11.) * 1.8
        + hill(p, [8., -13.], 10.) * 2.3 * rough
        + hill(p, [11., 24.], 10.) * 2.7 * rough
        + hill(p, [-30., 10.], 10.) * 2.3
        + hill(p, [5., -31.], 12.) * 4.6
        + hill(p, [-29., -31.], 16.) * 5.2;
    let outskirts = ((b.abs() - 30.).max(a.abs() - 42.) / 17.).max(0.);
    height += outskirts * outskirts * (7.5 + 2.8 * (x * 0.6).cos() + noise * 4.5);
    for (c, h, r) in [
        (castle(0), 3.7, 5.1),
        ([-11.75, 5.1], 1.9, 2.1),
        ([-17.35, 2.65], 1.35, 2.0),
        ([-24.7, -12.5], 3.7, 2.4),
        ([-20.4, -5.], 1.5, 2.1),
    ] {
        let w = smooth((r + 3.1 - distance(p, c)) / 3.1);
        height = height * (1. - w) + h * w;
    }

    // The floodplain has land routes around both ends of a river reach.
    // The woodland map instead has two small ponds away from the centre.
    let stream = (a - (b * 0.19).sin() * 3.05 + b * 0.095).abs() - 3.2 - (b * 0.34).cos() * 0.27;
    let mut shore = distance(p, [-22., 25.]) - 4.2;
    if land == Landscape::Aue {
        shore = shore
            .min(stream.max(b.abs() - 23.))
            .min(distance(p, [13., -18.5]) - 5.2)
            .min(distance(p, [19., 23.5]) - 5.2);
    } else {
        shore = shore.min(distance(p, [-18., -24.]) - 4.6);
    }
    let d = if land == Landscape::Aue && b.abs() < 3. {
        shore
    } else {
        shore + noise * 1.3
    };
    if d < 3.3 {
        let base = (d * 0.47).clamp(-1.3, 1.3);
        height = base + (height - base) * smooth(d / 3.3);
    }
    let mut zone = 0;
    let groves = [
        ([-22., -7.5], 6.1),
        ([-29., -0.8], 6.),
        ([-32., 9.2], 6.3),
        ([-19., -13.], 4.3),
        ([-21., -18.], 5.),
        ([-11., -22.], 5.8),
        ([2., -22.], 5.7),
        ([8., -16.4], 3.6),
        ([10.3, -4.8], 3.9),
        ([7.4, 14.4], 4.0),
        ([-8.5, 21.5], 4.7),
        ([-24.9, 15.2], 4.7),
        ([-24.4, 5.2], 3.5),
        ([-15.9, -6.8], 3.2),
        ([-5.8, -19.], 2.65),
    ];
    let forest = groves
        .into_iter()
        .any(|(c, r)| distance(p, c) < r + noise * 5.)
        || (land == Landscape::Forst
            && ([[12., 10.], [13., -7.], [5., -28.], [-10., 25.], [3., 19.]]
                .into_iter()
                .any(|c| distance(p, c) < 5.9 + noise * 4.)))
        || (outskirts > 0. && (x * 0.35 + z * 0.25).cos() + noise > -0.5);
    if forest {
        zone = WOODS;
    }
    if distance(p, [-16.1, 7.3]) < 3.6
        || distance(p, [-6.3, 13.8]) < 5.2
        || distance(p, [1.6, 14.6]) < 3.8
    {
        zone = FIELD;
    }
    if [
        [-26.7, -14.5],
        [-14., -16.8],
        [-1., -17.5],
        [7.5, 22.4],
        [-28., 10.3],
    ]
    .into_iter()
    .any(|c| distance(p, c) < 2.9 + noise * 2.)
    {
        zone = ROCK;
    }
    if [[5.8, -11.8], [-19.8, -10.7], [-9., -26.8], [-13., 20.5]]
        .into_iter()
        .any(|c| distance(p, c) < 2.1 + noise)
    {
        zone = ORE;
    }
    if height > 6. || outskirts > 0.85 {
        zone = CLIFF;
    }
    if height < 0.08 {
        zone = if b.abs() < 1.1 && a.abs() <= 5. && land == Landscape::Aue {
            BRIDGE
        } else {
            WATER
        };
    }
    ((height * 100.).round() as i16, zone)
}

impl Ground {
    pub fn point(&self, i: usize) -> Point {
        [
            (self.x0 + (i % self.w) as i32) as f32,
            (self.z0 + (i / self.w) as i32) as f32,
        ]
    }
    pub fn index(&self, p: Point) -> Option<usize> {
        if !p.iter().all(|n| n.is_finite() && n.abs() < 1000.) {
            return None;
        }
        // Break half-metre ties in the same local frame on both banks. Plain
        // round() chooses opposite sides of a road at 4.5 and 27.5.
        let other = p[0] > 16. || (p[0] == 16. && p[1] > 2.5);
        let q = mirror(mirror(p, other as usize).map(f32::round), other as usize);
        let x = q[0] as i32 - self.x0;
        let z = q[1] as i32 - self.z0;
        if x < 0 || z < 0 || x >= self.w as i32 || z >= self.h as i32 {
            None
        } else {
            Some(z as usize * self.w + x as usize)
        }
    }
    pub fn large(&self) -> bool {
        self.w > W
    }

    fn new(land: Landscape) -> Self {
        let net = network();
        let mut g = Self {
            w: W,
            h: H,
            x0: X0,
            z0: Z0,
            cm: vec![],
            biome: vec![],
            roads: vec![],
            ways: vec![],
            veins: vec![],
            places: vec![],
            crofts: vec![],
            surveys: Surveys::default(),
        };
        for i in 0..N {
            let p = g.point(i);
            let (y, mut kind) = generate(p, land);
            let q = mirror(p, (p[0] > 16. || (p[0] == 16. && p[1] > 2.5)) as usize);
            let road = net
                .lanes
                .iter()
                .any(|e| segment_dist(q, net.nodes[e.a], net.nodes[e.b]) < 0.85);
            if road && !matches!(kind, BRIDGE | WATER) {
                kind = 0;
            }
            g.cm.push(y);
            g.biome.push(kind);
            g.roads.push(road);
        }
        g
    }

    pub fn zone(&self, p: Point) -> u8 {
        self.index(p).map_or(CLIFF, |i| self.biome[i])
    }
    pub fn level(&self, p: Point) -> i16 {
        self.index(p).map_or(0, |i| self.cm[i])
    }
    /// A slope that falls to the south, where the grapes ripen first.
    pub fn sunny(&self, p: Point) -> bool {
        self.level([p[0], p[1] - 2.5]) - self.level([p[0], p[1] + 2.5]) >= 18
    }
    pub fn near(&self, p: Point, kind: u8, r: i32) -> bool {
        let Some(p) = self.index(p).map(|i| self.point(i)) else {
            return false;
        };
        for x in -r..=r {
            for z in -r..=r {
                if x * x + z * z <= r * r && self.zone([p[0] + x as f32, p[1] + z as f32]) == kind {
                    return true;
                }
            }
        }
        false
    }
}

/// A hut nets the water around the end of its landing stage. This many
/// cells keep one crew busy, a pond or a second hut leaves less for each.
pub const SHOAL: u32 = 70;
const NET: i32 = 7;
/// Distance from the hut to the far end of the stage.
pub const STAGE: f32 = 3.6;

pub fn stage(at: Point, bearing: f32) -> Point {
    let (s, c) = bearing.sin_cos();
    [at[0] + s * STAGE, at[1] + c * STAGE]
}

impl Ground {
    /// Can a landing stage in this direction reach the water?
    pub fn landing(&self, at: Point, bearing: f32) -> bool {
        self.zone(stage(at, bearing)) == WATER
    }
    /// The bearing toward the middle of the nearest open water.
    pub fn shore(&self, at: Point) -> Option<f32> {
        let mut pull = [0f32; 2];
        for i in self.area(at, 6.) {
            if self.biome[i] == WATER {
                let p = self.point(i);
                let d = distance(p, at).max(0.5);
                pull[0] += (p[0] - at[0]) / (d * d);
                pull[1] += (p[1] - at[1]) / (d * d);
            }
        }
        let main = pull[0].atan2(pull[1]);
        // In a bay the mean may point at a spit of land. Turn away from it
        // step by step, equally to both hands.
        (pull != [0.; 2])
            .then(|| {
                (0..=8)
                    .flat_map(|i| [main + i as f32 * 0.2, main - i as f32 * 0.2])
                    .find(|&a| self.landing(at, a))
            })
            .flatten()
            .map(|a| a.sin().atan2(a.cos()))
    }
    fn waters(&self, at: Point) -> impl Iterator<Item = usize> {
        self.area(at, NET as f32)
            .filter(|&i| self.biome[i] == WATER)
    }
    /// Percentage of a full catch at the first stage, sharing every cell
    /// evenly with all other crews that can reach it.
    pub fn catch(&self, own: Point, others: &[Point]) -> u32 {
        let share: f32 = self
            .waters(own)
            .map(|i| {
                let p = self.point(i);
                let crews = others.iter().filter(|&&o| distance(o, p) <= NET as f32);
                1. / (1 + crews.count()) as f32
            })
            .sum();
        ((share * 100.).round() as u32 / SHOAL).clamp(25, 100)
    }
}

impl Ground {
    /// Tell the ore bodies apart. The home vein holds iron and the second
    /// copper. Silver lies farther out, so that it asks for another castle.
    pub(crate) fn prospect(&mut self) {
        let mut seen = vec![false; self.biome.len()];
        for i in 0..self.biome.len() {
            if self.biome[i] != ORE || seen[i] {
                continue;
            }
            let mut cells = vec![i];
            seen[i] = true;
            let mut k = 0;
            while k < cells.len() {
                let [x, z] = self.point(cells[k]);
                k += 1;
                for (dx, dz) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                    if let Some(j) = self.index([x + dx, z + dz])
                        && self.biome[j] == ORE
                        && !seen[j]
                    {
                        seen[j] = true;
                        cells.push(j);
                    }
                }
            }
            let n = cells.len() as f32;
            let sum = cells.iter().fold([0., 0.], |s: Point, &c| {
                let p = self.point(c);
                [s[0] + p[0], s[1] + p[1]]
            });
            self.veins.push(Vein {
                at: [sum[0] / n, sum[1] / n],
                metal: 0,
                cells,
            });
        }
        self.veins
            .sort_by_key(|v| (distance(v.at, castle(0)) * 100.) as u32);
        // A single stone beside a large vein is no second find.
        let mut rank = 0;
        for k in 0..self.veins.len() {
            let near = (0..k).find(|&j| distance(self.veins[j].at, self.veins[k].at) < 6.);
            self.veins[k].metal = match near {
                Some(j) => self.veins[j].metal,
                None => {
                    rank += 1;
                    [0, 1, 2, 0, 2, 1][(rank - 1) % 6]
                }
            };
        }
    }
    /// The metal a mine at this place would reach.
    pub fn vein(&self, at: Point) -> Option<usize> {
        self.veins
            .iter()
            .flat_map(|v| v.cells.iter().map(move |&c| (v.metal, c)))
            .map(|(metal, c)| (metal, distance(self.point(c), at)))
            .filter(|c| c.1 <= 8.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|c| c.0)
    }
}

/// Only the march varies. The short maps ignore the seed.
pub fn ground(land: Landscape, seed: u32) -> &'static Ground {
    static AUE: OnceLock<Ground> = OnceLock::new();
    static FORST: OnceLock<Ground> = OnceLock::new();
    let cell = match land {
        Landscape::Aue => &AUE,
        Landscape::Forst => &FORST,
        Landscape::March => return &march::atlas(seed).ground,
    };
    cell.get_or_init(|| Ground::new(land))
}
