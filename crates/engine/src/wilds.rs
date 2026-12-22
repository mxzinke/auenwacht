//! Every march beyond the first one. The dice settle where the houses live,
//! then water, ranges and woods are laid around them, and at last the roads
//! are cut where a scout would have found a pass or a ford.
//!
//! All numbers come from integer dice, products and square roots. There is
//! no sine in here, so the browser and the desktop draw the same land down
//! to the last centimetre.
use crate::{
    march::*,
    navigation::{Grid, Travel},
    rules::Kind,
    terrain::*,
    town::{Town, can_place},
};
use std::{cmp::Reverse, collections::BinaryHeap};

/// What travellers say about a land before they mention its people.
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub name: &'static str,
    pub note: &'static str,
    /// Lakes in addition to the harbours and the one below the castle.
    lakes: usize,
    rivers: usize,
    /// Long ranges between the houses, short ones within their country.
    ranges: usize,
    spurs: usize,
    crest: f32,
    roll: f32,
    woods: f32,
    fields: f32,
    rocks: f32,
}

const fn character(
    name: &'static str,
    note: &'static str,
    [lakes, rivers, ranges, spurs]: [usize; 4],
    [crest, roll, woods, fields, rocks]: [f32; 5],
) -> Character {
    Character {
        name,
        note,
        lakes,
        rivers,
        ranges,
        spurs,
        crest,
        roll,
        woods,
        fields,
        rocks,
    }
}

pub const FIRST: Character = character(
    "Alte Mark",
    "Das Land, von dem die ersten Chroniken erzählen.",
    [0; 4],
    [0.; 5],
);
const CHARACTERS: [Character; 6] = [
    character(
        "Seenland",
        "Zwischen den Hügeln liegt ein See am anderen.",
        [6, 1, 2, 4],
        [0.86, 0.9, 0.02, 0., 0.],
    ),
    character(
        "Hochwald",
        "Dichter Tann bis an die Kämme. Die Wege sind schmal und still.",
        [2, 1, 3, 6],
        [1., 1.2, 0.24, -0.1, 0.],
    ),
    character(
        "Felsenmark",
        "Graue Ketten, tiefe Pässe und viel Stein für kühne Mauern.",
        [2, 1, 4, 9],
        [1.24, 1.1, -0.06, -0.12, 0.2],
    ),
    character(
        "Weites Tal",
        "Offene Wiesen, goldene Felder und Berge nur am Horizont.",
        [1, 1, 1, 3],
        [0.95, 0.6, -0.14, 0.2, -0.05],
    ),
    character(
        "Stromland",
        "Zwei Flüsse winden sich durch die Auen. Achtet auf die Furten.",
        [2, 3, 2, 4],
        [0.95, 0.75, 0., 0.1, -0.03],
    ),
    character(
        "Hügelland",
        "Kuppe reiht sich an Kuppe. Hinter jeder wartet ein anderes Dorf.",
        [2, 1, 2, 8],
        [0.74, 1.9, 0.03, 0.06, 0.03],
    ),
];

fn temper(seed: u32) -> &'static Character {
    &CHARACTERS[Dice::new(seed, 77).below(CHARACTERS.len())]
}

struct Dice(u64);
impl Dice {
    fn new(seed: u32, attempt: u32) -> Self {
        Self((u64::from(seed) << 32 | u64::from(attempt)) ^ 0x6a09_e667_f3bc_c908)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / 16_777_216.
    }
    fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 33) as usize % n
    }
    fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    fn sign(&mut self) -> f32 {
        if self.chance(0.5) { 1. } else { -1. }
    }
    fn shuffle<T>(&mut self, list: &mut [T]) {
        for i in (1..list.len()).rev() {
            list.swap(i, self.below(i + 1));
        }
    }
}

/// A direction. Zero is north, a quarter is east. Close to a true circle,
/// and identical on every machine.
fn heading(turn: f32) -> Point {
    let t = (turn - turn.floor()) * 4.;
    let quarter = t.floor();
    let u = t - quarter;
    let (a, b) = (1. - u * u * (1.5 - 0.5 * u), u * (1.5 - 0.5 * u * u));
    let l = (a * a + b * b).sqrt();
    let (a, b) = (a / l, b / l);
    match quarter as u32 {
        0 => [b, -a],
        1 => [a, b],
        2 => [-b, a],
        _ => [-a, -b],
    }
}
fn from(p: Point, turn: f32, d: f32) -> Point {
    let [x, z] = heading(turn);
    [p[0] + x * d, p[1] + z * d]
}

/// Several times faster than the library call on older processors.
fn floor(x: f32) -> i32 {
    let i = x as i32;
    i - i32::from(x < i as f32)
}

/// All cells within reach of a line, with their distance and how far along
/// it they lie.
fn along(g: &Ground, a: Point, b: Point, r: f32, mut f: impl FnMut(usize, Point, f32, f32)) {
    let cell = |v: f32, zero: i32, size: usize| (floor(v) - zero).clamp(0, size as i32 - 1);
    let v = [b[0] - a[0], b[1] - a[1]];
    let l = (v[0] * v[0] + v[1] * v[1]).max(0.001);
    for z in cell(a[1].min(b[1]) - r, g.z0, g.h)..=cell(a[1].max(b[1]) + r + 1., g.z0, g.h) {
        for x in cell(a[0].min(b[0]) - r, g.x0, g.w)..=cell(a[0].max(b[0]) + r + 1., g.x0, g.w) {
            let p = [(x + g.x0) as f32, (z + g.z0) as f32];
            let t = (((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / l).clamp(0., 1.);
            let d = distance(p, lerp(a, b, t));
            if d <= r {
                f(z as usize * g.w + x as usize, p, d, t);
            }
        }
    }
}

struct Noise(u32);
impl Noise {
    fn corner(&self, x: i32, z: i32, u: f32, v: f32) -> f32 {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const G: [(f32, f32); 8] = [
            (1., 0.),
            (D, D),
            (0., 1.),
            (-D, D),
            (-1., 0.),
            (-D, -D),
            (0., -1.),
            (D, -D),
        ];
        let mut h = self.0 ^ (x as u32).wrapping_mul(0x9e37_79b1);
        h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca77) ^ (z as u32).wrapping_mul(0xc2b2_ae3d);
        h = (h ^ (h >> 13)).wrapping_mul(0x27d4_eb2f);
        let (gx, gz) = G[(h >> 29) as usize];
        gx * u + gz * v
    }
    /// Gradient noise between about minus one and one.
    fn at(&self, p: Point, size: f32) -> f32 {
        let [x, z] = [p[0] / size, p[1] / size];
        let (i, j) = (floor(x), floor(z));
        let (u, v) = (x - i as f32, z - j as f32);
        let fade = |t: f32| t * t * t * (t * (t * 6. - 15.) + 10.);
        let (a, b) = (fade(u), fade(v));
        let top = self.corner(i, j, u, v) * (1. - a) + self.corner(i + 1, j, u - 1., v) * a;
        let low = self.corner(i, j + 1, u, v - 1.) * (1. - a)
            + self.corner(i + 1, j + 1, u - 1., v - 1.) * a;
        (top * (1. - b) + low * b) * 1.5
    }
    fn deep(&self, p: Point, size: f32) -> f32 {
        self.at(p, size) + 0.5 * self.at([p[0] + 31.7, p[1] - 17.3], size * 0.47)
    }
    fn crease(&self, p: Point, size: f32) -> f32 {
        1. - 2. * self.at(p, size).abs().min(1.)
    }
}

const HOME: Point = [-7.5, -10.9];
const WOLVES: usize = 3;
const PORTS: [usize; 3] = [10, 13, 23];
/// How far each place lies from the castle in an ordinary land. It keeps
/// the first errands short and the last ones a journey.
const REACH: [f32; 28] = [
    32., 42., 44., 48., 39., 50., 76., 92., 124., 116., 96., 92., 126., 98., 102., 122., 106., 80.,
    94., 128., 116., 72., 100., 132., 134., 84., 110., 134.,
];

struct Chain {
    line: Vec<Point>,
    high: Vec<f32>,
    width: f32,
}
struct Stream {
    line: Vec<Point>,
    wide: Vec<f32>,
}
#[derive(Default)]
struct Plan {
    places: Vec<Place>,
    lakes: Vec<(Point, f32)>,
    /// The circles before this index belong to the lake below the castle.
    pond: usize,
    streams: Vec<Stream>,
    chains: Vec<Chain>,
    patches: Vec<(Point, f32, u8)>,
}

fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}

/// Two ranges meet in a rounded shoulder. Alone, each ends at zero.
fn join(a: f32, b: f32) -> f32 {
    let k = a.min(b).clamp(0.01, 3.);
    -blend(-a, -b, k)
}

impl Plan {
    /// Distance to open water before the banks are roughened.
    fn shore(&self, p: Point) -> f32 {
        let mut d = 1000.;
        for &(c, r) in &self.lakes {
            d = blend(d, distance(p, c) - r, 7.);
        }
        d.min(self.current(p))
    }
    fn current(&self, p: Point) -> f32 {
        let mut d: f32 = 1000.;
        for s in &self.streams {
            for (i, e) in s.line.windows(2).enumerate() {
                d = d.min(segment_dist(p, e[0], e[1]) - s.wide[i]);
            }
        }
        d
    }
    fn spacing(&self, p: Point) -> f32 {
        self.places
            .iter()
            .map(|q| distance(p, q.at))
            .fold(1000., f32::min)
    }
}

fn inside(p: Point, port: bool) -> bool {
    p[0].abs() <= 133. && p[1] >= -104. && p[1] <= if port { 68. } else { 100. }
}

/// Settle the five houses. Each keeps to its own quarter of the land.
fn settle(dice: &mut Dice, plan: &mut Plan, land: &Character) -> Option<()> {
    let mut at = [[1000., 0.]; 28];
    let mut done: Vec<usize> = vec![];
    // Quarters clockwise from the north-west. Nordhalde has earned its name.
    const QUARTER: [f32; 4] = [0.83, 0.17, 0.36, 0.64];
    let mut houses = [1, 2, 4];
    dice.shuffle(&mut houses);
    let north = dice.below(2);
    let mut quarter = [0usize; 5];
    quarter[3] = north;
    for (h, q) in houses.into_iter().zip((0..4).filter(|&q| q != north)) {
        quarter[h] = q;
    }
    // The six neighbours of the castle and the lake share the compass. The
    // wolves live beside Erlenheim, and the outer houses send the two last.
    let twist = dice.span(-0.03, 0.03);
    let spin = dice.sign();
    let erl = dice.below(7);
    let slot = |k: usize| (k % 7) as f32 / 7. + twist + 0.02;
    let mut ring: Vec<usize> = (0..7).collect();
    let step = |k: usize| {
        if spin > 0. {
            (erl + k) % 7
        } else {
            (erl + 7 - k) % 7
        }
    };
    let near = |ring: &mut Vec<usize>, turn: f32| -> usize {
        let gap = |k: usize| {
            let d = (slot(k) - turn).abs();
            d.min(1. - d)
        };
        let j = (0..ring.len())
            .min_by_key(|&j| (gap(ring[j]) * 10_000.) as u32)
            .unwrap();
        ring.remove(j)
    };
    let mut seat = [0; 28];
    seat[0] = erl;
    seat[WOLVES] = step(1);
    ring.retain(|&k| k != erl && k != step(1));
    seat[4] = near(&mut ring, QUARTER[quarter[3]]);
    seat[5] = near(&mut ring, QUARTER[quarter[2]]);
    dice.shuffle(&mut ring);
    // The lake must not flood the open ground before the gate.
    let wet = ring
        .iter()
        .position(|&k| (slot(k) - 0.5).abs() > 0.1)
        .map(|j| ring.remove(j))?;
    seat[1] = ring[0];
    seat[2] = ring[1];
    let turn = slot(wet) + dice.span(-0.02, 0.02);
    let r = dice.span(5.6, 7.4);
    let mid = from(HOME, turn, dice.span(21.5, 23.) + r - 6.);
    plan.lakes.push((mid, r));
    for s in [-1., 1.] {
        if dice.chance(0.8) {
            let q = from(
                mid,
                turn + 0.25 * s + dice.span(-0.06, 0.06),
                dice.span(5., 9.),
            );
            let r = r * dice.span(0.5, 0.85);
            if distance(q, HOME) > r + 13.5 {
                plan.lakes.push((q, r));
            }
        }
    }
    plan.pond = plan.lakes.len();
    for i in [0, WOLVES, 1, 2, 4, 5] {
        let mut best = None;
        for _ in 0..40 {
            let p = from(
                HOME,
                slot(seat[i]) + dice.span(-0.045, 0.045),
                REACH[i]
                    + if i == 0 {
                        dice.span(-2.5, 1.)
                    } else {
                        dice.span(-3.5, 6.)
                    },
            );
            let gap = done
                .iter()
                .map(|&j| distance(p, at[j]))
                .fold(1000., f32::min);
            let dry = plan.shore(p);
            if gap < 21. || dry < 8.5 || !inside(p, false) {
                continue;
            }
            let score = gap.min(34.) + dry.min(14.) * 0.5;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, p));
            }
        }
        at[i] = best?.1;
        done.push(i);
    }
    // Harbours first, they need the most room. The quay looks south.
    let mut order = vec![
        10, 13, 23, 6, 11, 16, 21, 20, 14, 17, 24, 7, 12, 18, 8, 15, 19, 25, 9, 22,
    ];
    order.extend([26, 27]);
    for i in order {
        let house = PLACES[i].house;
        let port = PORTS.contains(&i);
        let hearth = [0, 6, 11, 16, 21][house];
        let mut best = None;
        for _ in 0..70 {
            let far = REACH[i] * dice.span(0.86, 1.1);
            let p = from(HOME, QUARTER[quarter[house]] + dice.span(-0.13, 0.13), far);
            let p = [p[0].round(), p[1].round()];
            if !inside(p, port) {
                continue;
            }
            let gap = done
                .iter()
                .map(|&j| distance(p, at[j]))
                .fold(1000., f32::min);
            let dry = if port {
                plan.shore([p[0], p[1] + 14.]) - 12.
            } else {
                plan.shore(p)
            };
            if gap < 22. || dry < 9. || distance(p, HOME) < 56. {
                continue;
            }
            let kin = if at[hearth][0] < 999. && i != hearth {
                let d = distance(p, at[hearth]);
                (d - 44.).max(0.) * 0.25
            } else {
                0.
            };
            let south = if port {
                // Nobody may live where the lake is about to be.
                done.iter()
                    .map(|&j| distance([p[0], p[1] + 16.], at[j]))
                    .fold(1000., f32::min)
            } else {
                1000.
            };
            if south < 24. {
                continue;
            }
            let score = gap.min(40.) - kin + dry.min(20.) * 0.3;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, p));
            }
        }
        at[i] = best?.1;
        done.push(i);
        if port {
            let [x, z] = at[i];
            let r = dice.span(8.5, 12.5);
            plan.lakes.push(([x + dice.span(-2.5, 2.5), z + 5. + r], r));
            for s in [-1., 1.] {
                let mut q = [x, z + 5. + r];
                let mut wide = r;
                for _ in 0..1 + dice.below(2) {
                    let next = wide * dice.span(0.62, 0.95);
                    q[0] += s * (wide * 0.5 + next * dice.span(0.6, 0.85));
                    q[1] = (q[1] + dice.span(-1., 6.)).max(z + 7. + next);
                    wide = next;
                    let gap = done
                        .iter()
                        .map(|&j| distance(q, at[j]))
                        .fold(1000., f32::min);
                    if gap > wide + 9. && distance(q, HOME) > wide + 46. && q[1] < 104. {
                        plan.lakes.push((q, wide));
                    }
                }
            }
        }
    }
    for (e, at) in PLACES.iter().zip(at) {
        plan.places.push(e.settle(at.map(f32::round)));
    }
    // A mirrored land turns the old high road the other way round.
    if quarter[4] == 0 || quarter[4] == 3 {
        for p in &mut plan.places {
            p.tale = western(p.tale);
        }
    }
    for _ in 0..land.lakes * 6 {
        if plan.lakes.len() > plan.pond + 26 {
            break;
        }
        let c = [dice.span(-122., 122.), dice.span(-92., 92.)];
        let r = dice.span(4.2, 9.5);
        if distance(c, HOME) < r + 40. || plan.spacing(c) < r + 9. || plan.shore(c) < r + 13. {
            continue;
        }
        plan.lakes.push((c, r));
        let turn = dice.unit();
        let mut q = c;
        for _ in 0..dice.below(4) {
            let next = r * dice.span(0.55, 0.9);
            q = from(q, turn + dice.span(-0.08, 0.08), r * dice.span(0.8, 1.2));
            if plan.spacing(q) > next + 9. && distance(q, HOME) > next + 34. {
                plan.lakes.push((q, next));
            }
        }
    }
    Some(())
}

/// The road of the counts leads into the evening in a mirrored land.
fn western(tale: &'static str) -> &'static str {
    match tale {
        "Die Schreiber des Stifts halten die alten Marktbriefe der Oststraße unter Verschluss." => {
            "Die Schreiber des Stifts halten die alten Marktbriefe der Weststraße unter Verschluss."
        }
        "Aus den Gräben der verfallenen Wasserburg rufen die Frösche. Ihre Mauern hüten die Oststraße." => {
            "Aus den Gräben der verfallenen Wasserburg rufen die Frösche. Ihre Mauern hüten die Weststraße."
        }
        "An der östlichen Grenze brennt jede Nacht eine Lampe für die, die noch unterwegs sind." => {
            "An der westlichen Grenze brennt jede Nacht eine Lampe für die, die noch unterwegs sind."
        }
        _ => tale,
    }
}

/// A curve through a few points with ever smaller bends in between.
fn wander(dice: &mut Dice, a: Point, b: Point, sway: f32) -> Vec<Point> {
    let mut line = vec![a, b];
    let mut sway = sway;
    while distance(line[0], line[1]) > 9. {
        let mut next = vec![line[0]];
        for e in line.windows(2) {
            let v = [e[1][0] - e[0][0], e[1][1] - e[0][1]];
            let k = dice.span(-sway, sway);
            let m = lerp(e[0], e[1], dice.span(0.42, 0.58));
            next.push([m[0] - v[1] * k, m[1] + v[0] * k]);
            next.push(e[1]);
        }
        line = next;
        sway *= 0.86;
    }
    for _ in 0..2 {
        let old = line.clone();
        for i in 1..line.len() - 1 {
            for k in 0..2 {
                line[i][k] = old[i - 1][k] * 0.25 + old[i][k] * 0.5 + old[i + 1][k] * 0.25;
            }
        }
    }
    line
}

fn rivers(dice: &mut Dice, plan: &mut Plan, land: &Character) -> bool {
    let edge = |dice: &mut Dice| -> Point {
        match dice.below(4) {
            0 => [-146., dice.span(-80., 80.)],
            1 => [146., dice.span(-80., 80.)],
            2 => [dice.span(-110., 110.), -116.],
            _ => [dice.span(-110., 110.), 117.],
        }
    };
    let mut found = 0;
    for n in 0..land.rivers * 26 {
        if found == land.rivers {
            break;
        }
        // The first river likes to pass the castle, so that its bridge of
        // stones is one of the first sights.
        let start = if n % 3 == 0 && found == 0 {
            plan.lakes[0].0
        } else {
            let j = plan.pond + dice.below(plan.lakes.len() - plan.pond);
            plan.lakes[j].0
        };
        let end = if dice.chance(0.45) {
            let j = plan.pond + dice.below(plan.lakes.len() - plan.pond);
            plan.lakes[j].0
        } else {
            edge(dice)
        };
        let d = distance(start, end);
        if !(48. ..190.).contains(&d) {
            continue;
        }
        let line = wander(dice, start, end, 0.3);
        let ok = line.iter().enumerate().all(|(i, &p)| {
            plan.spacing(p) > 9.5
                && (distance(p, HOME) > 21.5)
                && plan.current(p) > 17.
                && plan.places.iter().all(|q| distance(p, q.door()) > 8.)
                && (i < 3 || distance(p, start) > 11.)
        });
        if !ok {
            continue;
        }
        let from_lake = dice.span(2.3, 2.9);
        let to = dice.span(1.9, 3.3);
        let n = line.len() as f32;
        let wide = (0..line.len())
            .map(|i| from_lake + (to - from_lake) * i as f32 / n)
            .collect();
        plan.streams.push(Stream { line, wide });
        found += 1;
    }
    found > 0
}

fn ranges(dice: &mut Dice, plan: &mut Plan, land: &Character) {
    let mut chain = |dice: &mut Dice, line: Vec<Point>, crest: [f32; 2], breadth: [f32; 2]| {
        let high = dice.span(crest[0], crest[1]);
        let width = dice.span(breadth[0], breadth[1]);
        let n = line.len();
        let rhythm = 2 + dice.below(2);
        let high = (0..n)
            .map(|i| {
                let end = (i.min(n - 1 - i) as f32 / 2.).min(1.);
                let saddle = if i % rhythm == 1 { 0.74 } else { 1. };
                high * saddle * dice.span(0.8, 1.14) * (0.46 + 0.54 * end)
            })
            .collect();
        plan.chains.push(Chain { line, high, width });
    };
    // One ridge shelters the castle, one runs behind it as a backdrop.
    let lake = plan.lakes[0].0;
    let mut sides: Vec<f32> = vec![0.08, -0.21, -0.08, 0.18, 0.29];
    // Whoever arrives looks across the castle to the north-east.
    let first = usize::from(dice.chance(0.75));
    dice.shuffle(&mut sides[first..]);
    let mut count = 0;
    for turn in sides {
        let c = from(HOME, turn + dice.span(-0.03, 0.03), dice.span(18., 22.));
        if distance(c, lake) < 20. || count == 2 {
            continue;
        }
        let along = turn + 0.25 + dice.span(-0.07, 0.07);
        let l = dice.span(8., 13.);
        let line = wander(dice, from(c, along, -l), from(c, along, l), 0.2);
        let high = if count == 0 { 6.4 } else { 4.4 };
        chain(dice, line, [high * 0.86, high * 1.12], [10.5, 13.5]);
        count += 1;
    }
    let mut spokes = [0.0, 0.26, 0.5, 0.75];
    dice.shuffle(&mut spokes[1..]);
    for &turn in spokes.iter().take(land.ranges) {
        let t = turn + dice.span(-0.055, 0.055);
        let a = from(HOME, t, dice.span(42., 54.));
        let b = from(
            HOME,
            t + dice.span(-0.05, 0.05),
            if turn == 0. || turn == 0.5 {
                112.
            } else {
                146.
            },
        );
        let line = wander(dice, a, b, 0.24);
        chain(dice, line, [land.crest * 12., land.crest * 16.], [23., 31.]);
    }
    // Ranges along the rim close the horizon without drawing a frame.
    for (a, b) in [
        ([-128., -92.], [-38., -101.]),
        ([22., -101.], [126., -92.]),
        ([139., -62.], [135., 22.]),
        ([-139., -50.], [-136., 34.]),
        ([-118., 98.], [-30., 104.]),
        ([30., 104.], [118., 97.]),
    ] {
        if !dice.chance(0.72) {
            continue;
        }
        let (s, t) = (dice.span(0., 0.25), dice.span(0.7, 1.));
        let line = wander(dice, lerp(a, b, s), lerp(a, b, t), 0.17);
        chain(dice, line, [land.crest * 11., land.crest * 17.], [21., 30.]);
    }
    for _ in 0..land.spurs {
        let c = [dice.span(-124., 124.), dice.span(-96., 94.)];
        if distance(c, HOME) < 46. {
            continue;
        }
        let turn = dice.unit();
        let l = dice.span(18., 33.);
        let line = wander(dice, from(c, turn, -l), from(c, turn, l), 0.25);
        chain(dice, line, [land.crest * 7.5, land.crest * 12.], [17., 25.]);
    }
}

/// Timber, stone, ore and tilled soil, all within the first boundary stones.
fn homestead(dice: &mut Dice, plan: &mut Plan) -> Option<()> {
    let mut taken: Vec<(Point, f32)> = vec![];
    for (kind, r, near, far, count) in [
        (WOODS, 4.6, 11., 15., 1),
        (ORE, 2.4, 14., 18.5, 1),
        (ROCK, 3., 12., 17.5, 1),
        (FIELD, 4.6, 12.5, 17., 2),
        (WOODS, 4.8, 15., 22., 5),
        (ROCK, 2.7, 15., 21., 1),
        (ORE, 2.2, 16., 21., 1),
    ] {
        for n in 0..count {
            let mut spot = None;
            for _ in 0..60 {
                let c = from(HOME, dice.unit(), dice.span(near, far));
                let r = r * dice.span(0.86, 1.1);
                if segment_dist(c, gate(0), [-6.6, 6.]) > r + 2.6
                    && plan.shore(c) > r + 1.8
                    && plan.spacing(c) > r + 6.
                    && taken.iter().all(|t| distance(t.0, c) > t.1 + r + 0.9)
                {
                    spot = Some((c, r));
                    break;
                }
            }
            let Some((c, r)) = spot else {
                if n > 0 {
                    break;
                }
                return None;
            };
            taken.push((c, r));
            plan.patches.push((c, r, kind));
        }
    }
    Some(())
}

struct Relief {
    g: Ground,
    y: Vec<f32>,
    shore: Vec<f32>,
    rise: Vec<f32>,
}

fn relief(seed: u32, plan: &Plan, land: &Character, mut g: Ground) -> Relief {
    let n = g.w * g.h;
    let noise = Noise(seed.wrapping_mul(0x9e37_79b9) | 1);
    let mut shore = vec![1000_f32; n];
    for &(c, r) in &plan.lakes {
        along(&g, c, c, r + 24., |i, _, d, _| {
            shore[i] = blend(shore[i], d - r, 7.);
        });
    }
    for s in &plan.streams {
        for (k, e) in s.line.windows(2).enumerate() {
            along(&g, e[0], e[1], 14. + s.wide[k], |i, _, d, _| {
                shore[i] = shore[i].min(d - s.wide[k]);
            });
        }
    }
    // Bend the slopes, so that no contour runs parallel to a drawn line.
    let bend: Vec<Point> = (0..n)
        .map(|i| {
            let [x, z] = g.point(i);
            [
                5.2 * noise.at([x, z], 19.) + 1.7 * noise.at([x, z], 7.),
                5.2 * noise.at([x + 91., z], 19.) + 1.7 * noise.at([x, z + 57.], 7.),
            ]
        })
        .collect();
    let mut rise = vec![0_f32; n];
    let mut layer = vec![0_f32; n];
    for c in &plan.chains {
        let mut touched = vec![];
        for (k, e) in c.line.windows(2).enumerate() {
            along(&g, e[0], e[1], c.width + 5., |i, p, _, _| {
                let q = [p[0] + bend[i][0], p[1] + bend[i][1]];
                let v = [e[1][0] - e[0][0], e[1][1] - e[0][1]];
                let l = v[0] * v[0] + v[1] * v[1];
                let t = (((q[0] - e[0][0]) * v[0] + (q[1] - e[0][1]) * v[1]) / l).clamp(0., 1.);
                let d = distance(q, lerp(e[0], e[1], t)) / c.width;
                if d >= 1. {
                    return;
                }
                let high = c.high[k] + (c.high[k + 1] - c.high[k]) * t;
                let f = 1. - d;
                let h = high * (0.34 * smooth(f) + 0.66 * f * f);
                if layer[i] == 0. {
                    touched.push(i);
                }
                layer[i] = layer[i].max(h);
            });
        }
        for i in touched {
            rise[i] = join(rise[i], layer[i]);
            layer[i] = 0.;
        }
    }
    let mut y = vec![0_f32; n];
    for i in 0..n {
        let p = g.point(i);
        let [x, z] = p;
        let home = distance(p, HOME);
        let open = smooth((home - 13.) / 24.);
        let broad = noise.deep(p, 46.);
        let fine = noise.at(p, 5.3);
        let mid = noise.deep(p, 15.);
        let swell = smooth((noise.at([x - 40., z + 11.], 33.) + 0.05) * 1.3);
        let spur = noise.crease(p, 21.);
        let gully = noise.crease([x + 7., z - 90.], 9.);
        // Peaks far from any house. Sites get level ground later on.
        let calm = smooth((plan.spacing(p) - 6.) / 11.);
        let far = smooth((home - 25.) / 15.);
        let peak = rise[i]
            * (0.84 + (0.2 * spur + 0.1 * gully) * smooth(rise[i] / 5.))
            * if home < 40. {
                far.max(0.9)
            } else {
                0.35 + 0.65 * calm
            };
        rise[i] = peak;
        let frame = 10. * noise.at(p, 52.) + 3.4 * noise.at(p, 14.);
        let rim = (x.abs() - 135.).max(z.abs() - 105.) + frame;
        let edge = smooth(rim / 21.).max(smooth((x.abs() - 142.).max(z.abs() - 112.) / 9.));
        let mut h = 1.75
            + 0.55 * broad * (0.4 + 0.6 * open)
            + (0.28 * mid + 0.1 * fine) * (0.55 + 0.45 * open)
            + land.roll * swell * open * (0.45 + 0.55 * calm) * (2.5 + 1.1 * mid)
            + peak
            + edge * (10.5 + 4. * spur + 1.6 * gully);
        let scree = smooth((h - 3.6) / 3.5);
        h += scree * (0.42 * fine + 0.3 * gully);
        let harbour = PORTS
            .iter()
            .map(|&k| distance(p, plan.places[k].at))
            .fold(1000., f32::min);
        let mut s = shore[i];
        if s < 30. {
            s += (1.9 * noise.at(p, 8.7) + 0.8 * noise.at(p, 3.9)) * smooth((harbour - 5.) / 8.);
            let bank = (s * 0.36).clamp(-1.7, 1.5) + 0.12 * fine;
            h = bank + (h - bank) * smooth((s + 0.5) / 10.5);
        }
        shore[i] = s;
        y[i] = h;
        g.biome[i] = u8::from(edge > 0.8);
    }
    Relief { g, y, shore, rise }
}

impl Relief {
    fn tolls(&self, plan: &Plan) -> Vec<u32> {
        let g = &self.g;
        let (w, h) = (g.w / S, g.h / S);
        (0..w * h)
            .map(|i| {
                let j = (i / w) * S * g.w + (i % w) * S;
                if g.biome[j] == 1 {
                    return 900;
                }
                let p = g.point(j);
                let near = plan
                    .places
                    .iter()
                    .any(|q| distance(p, q.at) < q.radius() + 0.6)
                    || distance(p, HOME) < 5.2;
                let wet = if self.shore[j] < -3.6 {
                    700
                } else if self.y[j] < 0.3 {
                    75
                } else {
                    0
                };
                let steep = ((self.y[j] - 4.2).max(0.) * 11.) as u32;
                11 + wet + steep + if near { 400 } else { 0 }
            })
            .collect()
    }

    /// A coarse search for the line a road would take, across a stream at
    /// its narrowest and over a range at its lowest saddle.
    fn scout(&self, toll: &[u32], a: Point, b: Point, worn: &mut [bool]) -> Option<Vec<Point>> {
        let g = &self.g;
        let (w, h) = (g.w / S, g.h / S);
        let cell = |p: Point| -> usize {
            let x = ((p[0] - g.x0 as f32) / S as f32).round().max(0.) as usize;
            let z = ((p[1] - g.z0 as f32) / S as f32).round().max(0.) as usize;
            z.min(h - 1) * w + x.min(w - 1)
        };
        let point = |i: usize| -> Point { g.point((i / w) * S * g.w + (i % w) * S) };
        let cost = |i: usize| if worn[i] { toll[i] * 6 / 11 } else { toll[i] };
        let (s, d) = (cell(a), cell(b));
        let mut best = vec![u32::MAX; w * h];
        let mut parent = vec![usize::MAX; w * h];
        let mut heap = BinaryHeap::from([Reverse((0, s))]);
        best[s] = 0;
        while let Some(Reverse((c, i))) = heap.pop() {
            if i == d {
                break;
            }
            if best[i] != c {
                continue;
            }
            for (dx, dz) in [
                (1, 0),
                (0, 1),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1_i32),
            ] {
                let x = (i % w) as i32 + dx;
                let z = (i / w) as i32 + dz;
                if x < 0 || z < 0 || x >= w as i32 || z >= h as i32 {
                    continue;
                }
                let j = z as usize * w + x as usize;
                let next = c + cost(j) * if dx != 0 && dz != 0 { 14 } else { 10 };
                if next < best[j] {
                    best[j] = next;
                    parent[j] = i;
                    heap.push(Reverse((next, j)));
                }
            }
        }
        if best[d] == u32::MAX {
            return None;
        }
        let mut out = vec![b];
        let mut i = parent[d];
        while i != s && i != usize::MAX {
            worn[i] = true;
            out.push(point(i));
            i = parent[i];
        }
        out.push(a);
        out.reverse();
        for _ in 0..2 {
            let old = out.clone();
            for i in 1..out.len() - 1 {
                for k in 0..2 {
                    out[i][k] = old[i - 1][k] * 0.25 + old[i][k] * 0.5 + old[i + 1][k] * 0.25;
                }
            }
        }
        Some(out)
    }

    /// A crag that stands all alone looks like a mistake. Wear it down to
    /// a wooded knoll.
    fn weather(&mut self) {
        let g = &self.g;
        let mut seen = vec![false; self.y.len()];
        for start in 0..self.y.len() {
            if seen[start] || self.y[start] <= 8.5 {
                continue;
            }
            seen[start] = true;
            let mut crag = vec![start];
            let mut k = 0;
            while k < crag.len() {
                let i = crag[k];
                let (x, z) = (i % g.w, i / g.w);
                k += 1;
                for (j, inside) in [
                    (i.wrapping_sub(1), x > 0),
                    (i + 1, x + 1 < g.w),
                    (i.wrapping_sub(g.w), z > 0),
                    (i + g.w, z + 1 < g.h),
                ] {
                    if inside && !seen[j] && self.y[j] > 8.5 {
                        seen[j] = true;
                        crag.push(j);
                    }
                }
            }
            if crag.len() < 70 {
                for i in crag {
                    self.y[i] = 8. + (self.y[i] - 8.).min(4.) * 0.1;
                }
            }
        }
    }

    /// Lower a pass and heap up a ford, gently enough for a loaded cart.
    fn cut(&mut self, path: &[Point]) {
        let n = path.len();
        let mut level: Vec<f32> = path
            .iter()
            .map(|&p| self.g.index(p).map_or(1.7, |i| self.y[i]).clamp(0.4, 6.1))
            .collect();
        for _ in 0..3 {
            let old = level.clone();
            for i in 1..n - 1 {
                level[i] = old[i - 1] * 0.25 + old[i] * 0.5 + old[i + 1] * 0.25;
            }
        }
        for (k, e) in path.windows(2).enumerate() {
            let (g, y) = (&self.g, &mut self.y);
            along(g, e[0], e[1], 7.5, |i, _, d, t| {
                let mid = level[k] + (level[k + 1] - level[k]) * t;
                let off = (d - 1.5).max(0.);
                // Level ground stays as it is, only real obstacles give way.
                let ease = 0.16 + 0.2 * off.min(2.);
                let hold = y[i].clamp(
                    mid - ease - off * 0.72,
                    mid + ease + off * (0.45 + off * 0.12),
                );
                y[i] += (hold - y[i]) * smooth((7.5 - d) / 3.);
            });
        }
    }
}

/// Steps of the scout's grid.
const S: usize = 3;
const NOWHERE: usize = 28;

/// Join all places to the castle by the shortest set of roads, then add a
/// few cross links so that nobody has to travel every way twice.
fn network(land: &Relief, plan: &Plan) -> Vec<(usize, usize)> {
    let door = |i: usize| plan.places.get(i).map_or_else(|| gate(0), |p| p.door());
    let mut nodes: Vec<usize> = (0..PLACES.len())
        .filter(|&i| PLACES[i].kind != PlaceKind::Camp && i != 9)
        .collect();
    nodes.insert(0, NOWHERE);
    let toll = |a: usize, b: usize| -> f32 {
        let (a, b) = (door(a), door(b));
        let d = distance(a, b);
        let steps = (d / 4.).ceil() as u32;
        let mut sum = d;
        for k in 1..steps {
            if let Some(i) = land.g.index(lerp(a, b, k as f32 / steps as f32)) {
                sum += if land.y[i] < 0.1 {
                    7.
                } else {
                    (land.y[i] - 5.).max(0.) * 1.1
                };
            }
        }
        sum
    };
    let n = nodes.len();
    let mut edges = vec![];
    let mut away = vec![f32::MAX; n];
    away[0] = 0.;
    let mut linked = vec![vec![f32::MAX; n]; n];
    for i in 0..n {
        for j in 0..i {
            let t = toll(nodes[i], nodes[j]);
            linked[i][j] = t;
            linked[j][i] = t;
        }
    }
    let mut far = vec![vec![f32::MAX / 4.; n]; n];
    (0..n).for_each(|i| far[i][i] = 0.);
    let mut inside = vec![0];
    while inside.len() < n {
        let (_, a, b) = inside
            .iter()
            .flat_map(|&a| (0..n).map(move |b| (a, b)))
            .filter(|(_, b)| !inside.contains(b))
            // A slight pull towards the castle gives a star of old roads
            // instead of one endless lane.
            .map(|(a, b)| (((linked[a][b] + 0.22 * away[a]) * 100.) as u32, a, b))
            .min()
            .unwrap();
        away[b] = away[a] + linked[a][b];
        for &c in &inside {
            far[b][c] = far[a][c] + linked[a][b];
            far[c][b] = far[b][c];
        }
        inside.push(b);
        edges.push((nodes[a], nodes[b]));
    }
    let mut extra: Vec<_> = (0..n)
        .flat_map(|a| (0..a).map(move |b| (a, b)))
        .filter(|&(a, b)| linked[a][b] < 72. && far[a][b] > 2.1 * linked[a][b])
        .map(|(a, b)| ((linked[a][b] / far[a][b] * 1000.) as u32, a, b))
        .collect();
    extra.sort();
    let mut used = vec![];
    for (_, a, b) in extra {
        if used.len() < 8 && !used.contains(&a) && !used.contains(&b) {
            used.extend([a, b]);
            edges.push((nodes[a], nodes[b]));
        }
    }
    edges
}

fn zones(seed: u32, plan: &Plan, land: &Character, r: &mut Relief, paths: &[Vec<Point>]) {
    let noise = Noise(seed.wrapping_mul(0x85eb_ca77) | 1);
    let n = r.g.w * r.g.h;
    let mut lane = vec![false; n];
    for path in paths {
        for e in path.windows(2) {
            along(&r.g, e[0], e[1], 1.35, |i, _, _, _| lane[i] = true);
        }
    }
    for (i, lane) in lane.into_iter().enumerate() {
        let p = r.g.point(i);
        let y = r.y[i];
        let edge = r.g.biome[i] == 1;
        let home = distance(p, HOME);
        let fray = noise.at(p, 4.1);
        let spread = noise.deep(p, 27.);
        let (mut near, mut hearth) = (1000_f32, 1000_f32);
        for q in &plan.places {
            let d = distance(p, q.at);
            near = near.min(d);
            if q.kind == PlaceKind::Hamlet {
                hearth = hearth.min(d);
            }
        }
        let slope = smooth(r.rise[i] / 5.);
        let wood = spread + 0.34 * fray + 0.42 * slope + 0.12 * smooth((y - 2.6) / 2.)
            - 0.55 * smooth((15. - near) / 8.)
            - 0.3 * smooth((4. - r.shore[i]) / 4.);
        let mut zone = if wood > 0.2 - land.woods { WOODS } else { 0 };
        let plough =
            noise.deep([p[0] + 300., p[1]], 21.) + 0.2 * fray + 0.42 * smooth((17. - hearth) / 8.)
                - 0.7 * smooth((y - 2.7) / 1.4);
        if plough > 0.52 - land.fields && r.shore[i] > 3. {
            zone = FIELD;
        }
        let crag = noise.at([p[0], p[1] - 200.], 9.) + 0.34 * fray;
        if y > 4.6 && crag > 0.3 - land.rocks || crag > 0.79 - land.rocks * 0.5 {
            zone = ROCK;
        }
        if noise.at([p[0] - 500., p[1]], 8.) + 0.2 * fray + 0.18 * slope > 0.72 {
            zone = ORE;
        }
        if home < 25. + fray {
            zone = 0;
            for &(c, r, k) in &plan.patches {
                if distance(p, c) < r + fray * 0.95 {
                    zone = k;
                }
            }
        }
        if lane && zone != 0 {
            zone = 0;
        }
        if y > 8.5 || edge {
            zone = CLIFF;
        }
        if y < 0.08 {
            zone = WATER;
        }
        r.g.biome[i] = zone;
    }
}

/// Level the building sites once everything around them is in place.
fn terraces(plan: &Plan, r: &mut Relief) {
    for site in &plan.places {
        let base = match site.kind {
            PlaceKind::Ruin => 3.4,
            PlaceKind::Port => 0.84,
            PlaceKind::Quarry => 3.,
            _ => 1.8,
        };
        let i = r.g.index(site.at).unwrap();
        // A shrine on a pass or a ruin on a spur keeps some of its height.
        let level = if site.kind == PlaceKind::Port {
            base
        } else {
            base + ((r.y[i] - base) * 0.6).clamp(-0.4, 2.6)
        };
        for i in r.g.area(site.at, site.radius() + 6.5).collect::<Vec<_>>() {
            let d = distance(r.g.point(i), site.at);
            let w = if site.kind == PlaceKind::Port {
                smooth((site.radius() + 3.5 - d) / 3.35)
            } else {
                smooth((site.radius() + 6.5 - d) / 6.)
            };
            r.y[i] = r.y[i] * (1. - w) + level * w;
        }
    }
    for i in r.g.area(HOME, 10.).collect::<Vec<_>>() {
        let w = smooth((9.5 - distance(r.g.point(i), HOME)) / 4.3);
        r.y[i] = r.y[i] * (1. - w) + 3.11 * w;
    }
}

fn sites(plan: &Plan, r: &mut Relief) {
    for site in &plan.places {
        for i in r.g.area(site.at, 7.).collect::<Vec<_>>() {
            let p = r.g.point(i);
            let d = distance(p, site.at);
            if d <= site.radius() + 0.5 || distance(p, site.door()) < 1.6 {
                r.g.biome[i] = 0;
            } else if site.kind == PlaceKind::Quarry && d < 6. && r.y[i] >= 0.08 {
                r.g.biome[i] = if p[0] > site.at[0] { ROCK } else { ORE };
            }
        }
    }
    for i in r.g.area(HOME, 5.55).collect::<Vec<_>>() {
        r.g.biome[i] = 0;
    }
}

/// Three strips for each village, side by side, off the road and level.
fn strips(dice: &mut Dice, g: &Ground) -> Option<Vec<Croft>> {
    let mut all: Vec<Croft> = vec![];
    for (i, p) in g
        .places
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == PlaceKind::Hamlet)
    {
        let crops: Vec<_> = CROFTS
            .iter()
            .filter(|c| c.place == i)
            .map(|c| c.crop)
            .collect();
        let first = dice.below(12);
        let ways: [usize; 12] = std::array::from_fn(|k| (first + k * 5) % 12);
        let fits = ways.into_iter().find_map(|k| {
            let degrees = k as f32 * 15.;
            let mut spots = vec![];
            for z in -30..=30 {
                for x in -30..=30 {
                    let at = [p.at[0] + x as f32 * 0.5, p.at[1] + z as f32 * 0.5];
                    let d = distance(at, p.at);
                    if !(5.5..15.).contains(&d) || distance(at, HOME) < 25.5 {
                        continue;
                    }
                    spots.push(((d * 100.) as u32, at));
                }
            }
            spots.sort_by(|a, b| a.0.cmp(&b.0).then(a.1[0].total_cmp(&b.1[0])));
            let mut mine: Vec<Croft> = vec![];
            for (_, at) in spots {
                let f = Croft::new(i, at[0], at[1], degrees, crops[mine.len()]);
                let free = f.gap(p.door()) > 4.4
                    && f.gap(p.at) > p.radius() + 0.85
                    && mine.iter().all(|m| distance(m.at, at) > 4.6)
                    && {
                        let (mut lo, mut hi) = (i16::MAX, i16::MIN);
                        g.area(at, 4.6).all(|j| {
                            let q = g.point(j);
                            let gap = f.gap(q);
                            if gap > 0.9 {
                                return true;
                            }
                            lo = lo.min(g.cm[j]);
                            hi = hi.max(g.cm[j]);
                            !g.roads[j]
                                && !matches!(g.biome[j], WATER | CLIFF)
                                && lo > 45
                                && hi < 560
                                && hi - lo < 190
                                && mine.iter().all(|m| m.gap(q) > 0.95)
                        })
                    };
                if free {
                    mine.push(f);
                    if mine.len() == 3 {
                        return Some(mine);
                    }
                }
            }
            None
        })?;
        all.extend(fits);
    }
    Some(all)
}

/// The oaths a land has to keep before anyone may settle in it.
/// Enough open water in front of a hut to keep a crew busy all year. Built
/// on our own compass, since a sine must not decide which land is drawn.
fn full_nets(g: &Ground, at: Point) -> bool {
    g.level(at) <= 140
        && (0..16).any(|k| {
            let end = from(at, k as f32 / 16., STAGE);
            g.zone(end) == WATER && g.catch(end, &[]) == 100
        })
}
fn sound(g: &Ground) -> Result<(), &'static str> {
    // One flood from the castle gate replaces twenty-eight route searches.
    let grid = Grid::new(g, &[], 0, Travel::March);
    let start = g.index(gate(0)).ok_or("gate")?;
    let mut seen = vec![false; g.cm.len()];
    let mut queue = vec![start];
    seen[start] = true;
    while let Some(i) = queue.pop() {
        for j in [i - 1, i + 1, i - g.w, i + g.w] {
            if !seen[j] && !matches!(g.biome[j], WATER | CLIFF) {
                let (x, z) = (j % g.w, j / g.w);
                seen[j] = true;
                if x > 0 && z > 0 && x < g.w - 1 && z < g.h - 1 {
                    queue.push(j);
                }
            }
        }
    }
    for p in &g.places {
        if !g.index(p.door()).is_some_and(|i| seen[i]) {
            return Err("a door is cut off");
        }
        if p.kind == PlaceKind::Port
            && g.area([p.at[0], p.at[1] + 11.], 3.)
                .any(|i| g.biome[i] != WATER)
        {
            return Err("a harbour lies dry");
        }
    }
    let length = |a: Point, b: Point| -> f32 {
        grid.route(a, b).map_or(f32::MAX, |way| {
            way.windows(2).map(|e| distance(e[0], e[1])).sum()
        })
    };
    let village = g.places[0].door();
    if distance(gate(0), village) > 39. || length(gate(0), village) > 56. {
        return Err("Erlenheim is too far");
    }
    if length(g.places[WOLVES].door(), village) > 75. {
        return Err("the wolves take a detour");
    }
    let wolves = distance(g.places[WOLVES].at, gate(0));
    if g.places
        .iter()
        .skip(4)
        .any(|p| p.kind == PlaceKind::Camp && distance(p.at, gate(0)) < wolves + 8.)
    {
        return Err("another camp is closer");
    }
    // Room for a dozen houses, and each craft finds what it lives on.
    let towns = [Town::founding()];
    let mut lots: Vec<Point> = vec![];
    let mut found = [false; 5];
    for i in g.area(HOME, 24.) {
        let at = g.point(i);
        if !seen[i] {
            continue;
        }
        let fits = |k: Kind| can_place(&towns, 0, g, at, Some(k), None).is_ok();
        for (n, (kind, need, r)) in [
            (Kind::Woodcutter, WOODS, 4),
            (Kind::Quarry, ROCK, 6),
            (Kind::Mine, ORE, 6),
            (Kind::Farm, FIELD, 3),
            (Kind::Gable, WATER, 6),
        ]
        .into_iter()
        .enumerate()
        {
            if !found[n] && g.near(at, need, r) && fits(kind) && (need != WATER || full_nets(g, at))
            {
                found[n] = true;
            }
        }
        if lots.iter().all(|&l| distance(l, at) > 5.2) && fits(Kind::Mill) {
            lots.push(at);
        }
    }
    if lots.len() < 17 {
        return Err("too little building land");
    }
    if found.contains(&false) {
        return Err("a craft finds nothing to work on");
    }
    Ok(())
}

fn draw(seed: u32, attempt: u32) -> Result<Ground, &'static str> {
    let land = temper(seed);
    let mut dice = Dice::new(seed, attempt);
    let tint = dice.next() as u32;
    let mut plan = Plan::default();
    settle(&mut dice, &mut plan, land).ok_or("no room for all houses")?;
    if !rivers(&mut dice, &mut plan, land) {
        return Err("no river finds its way");
    }
    ranges(&mut dice, &mut plan, land);
    homestead(&mut dice, &mut plan).ok_or("the homestead is crowded")?;
    let mut r = relief(tint, &plan, land, sheet());
    let roads = network(&r, &plan);
    let door = |i: usize| plan.places.get(i).map_or_else(|| gate(0), |p| p.door());
    let mut worn = vec![false; r.g.w * r.g.h];
    let mut paths = vec![];
    let toll = r.tolls(&plan);
    // Outlaws and the lonely pillar have no road, only a way through.
    let hidden = [WOLVES, 8, 9, 15, 19, 25].map(|i| {
        let near = (0..PLACES.len())
            .filter(|&j| PLACES[j].kind != PlaceKind::Camp && j != 9)
            .min_by_key(|&j| (distance(plan.places[i].at, plan.places[j].at) * 100.) as u32)
            .unwrap();
        (near, i)
    });
    for &(a, b) in roads.iter().chain(&hidden) {
        paths.push(
            r.scout(&toll, door(a), door(b), &mut worn)
                .ok_or("no way over the hills")?,
        );
    }
    for p in &paths {
        r.cut(p);
    }
    terraces(&plan, &mut r);
    r.weather();
    zones(tint, &plan, land, &mut r, &paths);
    sites(&plan, &mut r);
    let mut g = r.g;
    g.cm = r.y.iter().map(|y| (y * 100.).round() as i16).collect();
    g.places = plan.places;
    if !pave(&mut g, &roads, true) {
        return Err("a road is missing");
    }
    let crofts = strips(&mut dice, &g).ok_or("a village without fields")?;
    g.till(crofts);
    sound(&g)?;
    Ok(g)
}

/// Try derived seeds until a land keeps all oaths. The first few attempts
/// nearly always suffice.
pub fn explore(seed: u32) -> Option<Atlas> {
    (0..60).find_map(|attempt| {
        Some(Atlas {
            ground: draw(seed, attempt).ok()?,
            character: temper(seed),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, Game, Landscape, Mode, rules::*};

    /// Every core takes its share of the lands.
    fn visit(seeds: std::ops::RangeInclusive<u32>, check: impl Fn(u32) + Sync) {
        let next = std::sync::atomic::AtomicU32::new(*seeds.start());
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
        std::thread::scope(|s| {
            for _ in 0..hands {
                s.spawn(|| {
                    loop {
                        let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if seed > *seeds.end() {
                            break;
                        }
                        check(seed);
                    }
                });
            }
        });
    }

    #[test]
    fn sixty_lands_keep_every_oath() {
        visit(1..=60, |seed| {
            let g = explore(seed).unwrap_or_else(|| panic!("{seed}")).ground;
            let grid = Grid::new(&g, &[], 0, Travel::March);
            for (p, e) in g.places.iter().zip(&PLACES) {
                assert_eq!((p.name, p.house), (e.name, e.house));
                assert!(grid.route(gate(0), p.door()).is_some(), "{seed} {}", p.name);
                assert!(
                    !matches!(g.zone(p.door()), CLIFF | WATER),
                    "{seed} {}",
                    p.name
                );
                for q in &g.places {
                    let d = distance(p.at, q.at);
                    assert!(d == 0. || d > 19., "{seed} {} {}", p.name, q.name);
                }
            }
            for i in PORTS {
                let [x, z] = g.places[i].at;
                assert!(
                    (7..14).all(|d| g.zone([x, z + d as f32]) == WATER),
                    "{seed}"
                );
            }
            assert_eq!(g.crofts.len(), 15);
            for f in &g.crofts {
                let p = g.places[f.place];
                assert!(f.gap(p.door()) > 4.3 && f.gap(p.at) > p.radius() + 0.75);
                assert_eq!(g.croft_at(f.at, 0.), Some(p.name));
                for j in g.area(f.at, 4.).filter(|&j| f.gap(g.point(j)) <= 0.2) {
                    assert!(
                        !g.roads[j] && g.cm[j] > 35 && g.biome[j] == FIELD,
                        "{seed} {f:?}"
                    );
                }
            }
            let camp = |i: usize| distance(g.places[i].at, gate(0));
            assert!([8, 15, 19, 25].iter().all(|&i| camp(i) > camp(WOLVES)));
            let wet = g.biome.iter().filter(|&&b| b == WATER).count();
            let high = g.biome.iter().filter(|&&b| b == CLIFF).count();
            let share = |n: usize| n * 100 / g.cm.len();
            assert!(
                (3..20).contains(&share(wet)),
                "{seed} {}% water",
                share(wet)
            );
            assert!(
                (8..52).contains(&share(high)),
                "{seed} {}% rock",
                share(high)
            );
        });
    }

    /// cargo test --release survey -- --ignored --nocapture
    #[test]
    #[ignore = "prints the attempts and the time each land takes"]
    fn survey() {
        for seed in 1..=60 {
            let start = std::time::Instant::now();
            let fate: Vec<_> = (0..60).map_while(|n| draw(seed, n).err()).collect();
            println!(
                "{seed} {} {:?} {fate:?}",
                temper(seed).name,
                start.elapsed()
            );
        }
    }

    /// The first castle can feed itself from the lake, with the hut turned
    /// the way the builders would turn it themselves.
    #[test]
    fn every_land_has_a_full_shore_below_the_castle() {
        visit(0..=60, |seed| {
            let start = Game::seeded(Mode::Realm, Landscape::March, seed);
            let g = start.ground();
            let best = g
                .area(HOME, 24.)
                .map(|i| g.point(i))
                .filter(|&at| can_place(&start.towns, 0, g, at, Some(Kind::Fisher), None).is_ok())
                .filter_map(|at| {
                    let mut game = start.clone();
                    let kind = Kind::Fisher;
                    game.command(
                        0,
                        Command::Build {
                            kind,
                            at,
                            facing: None,
                        },
                    )
                    .ok()?;
                    game.towns[0].buildings.iter().flatten().last()?.catch
                })
                .max();
            assert_eq!(best, Some(100), "{seed}");
        });
    }
    #[test]
    fn a_seed_always_draws_the_same_land_and_another_seed_a_different_one() {
        let [a, b, c] = [9, 9, 10].map(|seed| explore(seed).unwrap().ground);
        assert!(a.cm == b.cm && a.biome == b.biome && a.roads == b.roads && a.ways == b.ways);
        assert!(a.cm != c.cm && a.places[6].at != c.places[6].at);
        let first = &atlas(0).ground;
        assert!(a.cm.len() == first.cm.len() && a.cm != first.cm);
    }

    /// Order a house on the nearest ground that suits it. Whoever lacks
    /// the goods waits for them, exactly as a player would.
    fn order(g: &mut Game, kind: Kind, need: Option<(u8, i32)>, sent: &mut bool) {
        let land = g.ground();
        let mut spots: Vec<_> = land
            .area(HOME, 24.)
            .map(|i| land.point(i))
            .filter(|&p| need.is_none_or(|(zone, r)| land.near(p, zone, r)))
            .filter(|&p| kind != Kind::Mine || land.vein(p) == Some(0))
            .filter(|&p| can_place(&g.towns, 0, land, p, Some(kind), None).is_ok())
            .collect();
        spots.sort_by(|a, b| distance(*a, gate(0)).total_cmp(&distance(*b, gate(0))));
        for _ in 0..150 {
            for &at in spots.iter().take(4) {
                let order = Command::Build {
                    kind,
                    at,
                    facing: None,
                };
                if g.command(0, order).is_ok() {
                    return wait(g, 1, sent);
                }
            }
            wait(g, 1, sent);
        }
        panic!(
            "{kind:?} in {} · {} spots · {:?}",
            g.seed,
            spots.len(),
            g.towns[0].stock
        );
    }
    fn wait(g: &mut Game, seconds: u32, sent: &mut bool) {
        for _ in 0..seconds {
            g.step(HZ);
            if g.raid && !*sent {
                *sent = true;
                let at = g.place(0).door();
                g.command(
                    0,
                    Command::March {
                        ids: vec![1],
                        at,
                        target: None,
                    },
                )
                .unwrap();
            }
        }
    }
    #[test]
    fn every_land_carries_the_way_to_the_smith_and_saves_erlenheim() {
        visit(101..=108, |seed| {
            let mut g = Game::seeded(Mode::Realm, Landscape::March, seed);
            let mut sent = false;
            for (kind, need) in [
                (Kind::Woodcutter, Some((WOODS, 5))),
                (Kind::Quarry, Some((ROCK, 7))),
                (Kind::House, None),
                (Kind::Farm, Some((FIELD, 4))),
                (Kind::Mill, None),
                (Kind::Bakery, None),
                (Kind::House, None),
                (Kind::Market, None),
                (Kind::Mason, None),
                (Kind::Mine, Some((ORE, 7))),
                (Kind::House, None),
                (Kind::Kiln, None),
                (Kind::Smelter, None),
                (Kind::Smithy, None),
            ] {
                order(&mut g, kind, need, &mut sent);
            }
            wait(&mut g, 90, &mut sent);
            let r = g.realm.as_ref().unwrap();
            assert!(r.chapter == 12 && r.rescued > 0, "{seed} {:?}", g.log);
            for good in [WOOD, STONE, GRAIN, FLOUR, BREAD, IRON, ASHLAR] {
                assert!(g.towns[0].produced[good] > 0, "{seed} {good}");
            }
            let copy = Game::restore(&g.snapshot()).unwrap();
            assert_eq!((copy.seed, &copy), (seed, &g));
        });
    }
}
