//! Weighted path search shared by porters, patrols and siege parties.
//! A destination is a point in the continuous scene. The solver searches the
//! metre grid, then keeps only turns so a route fits inside a small LAN frame.
use crate::{
    rules::{Fort, Kind},
    terrain::*,
    town::Town,
};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const STOP: u16 = u16::MAX;
const ROAD: u16 = 10;

#[derive(Clone, Copy)]
pub enum Travel {
    Supply,
    March,
    Siege,
}

pub struct Grid<'g> {
    g: &'g Ground,
    costs: Vec<u16>,
    side: usize,
}

/// What the land alone costs to cross. Settled lands add crofts and places.
fn land_costs(ground: &Ground, settled: bool, supply: bool) -> Vec<u16> {
    let mut costs: Vec<u16> = ground
        .biome
        .iter()
        .enumerate()
        .map(|(i, &zone)| {
            if matches!(zone, WATER | CLIFF) {
                STOP
            } else if ground.roads[i] {
                ROAD
            } else {
                match zone {
                    WOODS => 24,
                    ORE | ROCK => 22,
                    _ => 15,
                }
            }
        })
        .collect();

    if ground.large() && settled {
        // Travellers prefer the headlands. A company can still take
        // a shortcut through standing grain to intercept a raid.
        if supply {
            for f in &ground.crofts {
                for i in ground.area(f.at, 4.1) {
                    if f.gap(ground.point(i)) < 0.65 && costs[i] != STOP && !ground.roads[i] {
                        costs[i] = 90;
                    }
                }
            }
        }
        for p in &ground.places {
            for i in ground.area(p.at, p.radius() - 0.3) {
                costs[i] = STOP;
            }
        }
    }
    costs
}

impl<'g> Grid<'g> {
    pub fn new(ground: &'g Ground, towns: &[Town], side: usize, travel: Travel) -> Self {
        let supply = matches!(travel, Travel::Supply);
        // Surveys without towns belong to drawing the land, which may still
        // change. In play the land part is kept and only copied.
        let mut costs = if towns.is_empty() {
            land_costs(ground, false, supply)
        } else {
            ground.surveys.0[supply as usize]
                .get_or_init(|| land_costs(ground, true, supply))
                .clone()
        };
        for (owner, t) in towns.iter().enumerate() {
            for b in t.buildings.iter().flatten() {
                if b.kind == Kind::Market {
                    continue;
                }
                let radius = if b.kind == Kind::Gable {
                    1.86
                } else {
                    b.kind.radius() - 0.3
                };
                for i in ground.area(b.at, radius) {
                    if b.kind != Kind::Gable || b.blocks(ground.point(i), 0.3) {
                        costs[i] = STOP;
                    }
                }
            }
            for road in &t.paving {
                for edge in road.windows(2) {
                    for i in ground.strip(edge[0], edge[1], 0.77) {
                        if costs[i] != STOP {
                            costs[i] = 8;
                        }
                    }
                }
            }
            for wall in &t.walls {
                if wall.kind == Fort::Gate && (owner == side || wall.open) {
                    continue;
                }
                for i in ground.strip(wall.a, wall.b, 0.77) {
                    if costs[i] == STOP {
                        continue;
                    }
                    costs[i] = if owner == side || matches!(travel, Travel::Supply) {
                        STOP
                    } else if matches!(travel, Travel::Siege) {
                        40
                    } else {
                        145
                    };
                }
            }
        }
        Self {
            costs,
            side,
            g: ground,
        }
    }

    fn rank(&self, i: usize) -> usize {
        if self.side == 1 {
            self.costs.len() - 1 - i
        } else {
            i
        }
    }

    /// Note a cart track that was laid after this survey.
    pub fn tread(&mut self, i: usize) {
        self.costs[i] = ROAD;
    }

    pub fn open(&self, p: Point) -> bool {
        self.g.index(p).is_some_and(|i| self.costs[i] != STOP)
    }
    /// The way to a house. When the nearest spot beside it is a walled-in
    /// corner, the carriers come from another side.
    pub fn visit(&self, start: Point, end: Point) -> Option<Vec<Point>> {
        if let Some(way) = self.route(start, end) {
            return Some(way);
        }
        let seen = self.reachable(start)?;
        let mut sides: Vec<_> = self
            .g
            .area(end, 4.8)
            .filter(|&i| self.costs[i] != STOP)
            .collect();
        sides.sort_by_key(|&i| ((distance(self.g.point(i), end) * 100.) as u32, self.rank(i)));
        let nearest = distance(self.g.point(*sides.first()?), end);
        // Nothing but the house itself may lie between the cart and its door.
        let faces = |p: Point| {
            let n = (distance(p, end) * 3.).ceil() as u32;
            let mut walls = (1..=n).map(|k| self.open(lerp(p, end, k as f32 / n as f32)));
            walls.find(|open| !open);
            walls.all(|open| !open)
        };
        sides
            .into_iter()
            .filter(|&i| seen[i])
            .map(|i| self.g.point(i))
            .find(|&p| distance(p, end) < nearest + 1.2 && faces(p))
            .and_then(|p| self.route(start, p))
    }
    /// A company sent to a building may have to stand on another side of it
    /// when the nearest spot is a corner between two houses.
    pub fn march(&self, start: Point, end: Point) -> Option<Vec<Point>> {
        if let Some(way) = self.route(start, end) {
            return Some(way);
        }
        if self.open(end) {
            return None;
        }
        let seen = self.reachable(start)?;
        let spot = self
            .g
            .area(end, 4.6)
            .filter(|&i| seen[i])
            .min_by_key(|&i| ((distance(self.g.point(i), end) * 100.) as u32, self.rank(i)))?;
        self.route(start, self.g.point(spot))
    }
    fn reachable(&self, start: Point) -> Option<Vec<bool>> {
        let s = self.g.index(start)?;
        let mut seen = vec![false; self.costs.len()];
        let mut open = vec![s];
        seen[s] = true;
        while let Some(i) = open.pop() {
            let (x, z) = (i % self.g.w, i / self.g.w);
            let beside = [
                (x > 0).then(|| i - 1),
                (x + 1 < self.g.w).then_some(i + 1),
                (z > 0).then(|| i - self.g.w),
                (z + 1 < self.g.h).then_some(i + self.g.w),
            ];
            for j in beside.into_iter().flatten() {
                if !seen[j] && self.costs[j] != STOP {
                    seen[j] = true;
                    open.push(j);
                }
            }
        }
        Some(seen)
    }
    /// The effort to every cell from the nearest of these doors, `u32::MAX`
    /// where no cart gets through.
    pub fn flood(&self, starts: &[Point]) -> Vec<u32> {
        let (w, h) = (self.g.w, self.g.h);
        let mut best = vec![u32::MAX; self.costs.len()];
        let mut heap = BinaryHeap::new();
        for i in starts.iter().filter_map(|&p| self.g.index(p)) {
            best[i] = 0;
            heap.push(Reverse((0, i)));
        }
        while let Some(Reverse((cost, i))) = heap.pop() {
            if best[i] != cost {
                continue;
            }
            let (x, z) = (i % w, i / w);
            let beside = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then_some(i + 1),
                (z > 0).then(|| i - w),
                (z + 1 < h).then_some(i + w),
            ];
            for j in beside.into_iter().flatten() {
                let next = cost + self.costs[j] as u32;
                if self.costs[j] != STOP && next < best[j] {
                    best[j] = next;
                    heap.push(Reverse((next, j)));
                }
            }
        }
        best
    }
    pub fn route(&self, start: Point, end: Point) -> Option<Vec<Point>> {
        let s = self.g.index(start)?;
        let d = self.g.index(end)?;
        let d = if self.costs[d] == STOP {
            self.g
                .area(end, 3.8)
                .filter(|&i| self.costs[i] != STOP)
                .min_by_key(|&i| ((distance(self.g.point(i), end) * 100.) as u32, self.rank(i)))?
        } else {
            d
        };
        if s == d {
            return Some(vec![start, self.g.point(d)]);
        }
        let mut best = vec![u32::MAX; self.costs.len()];
        let mut parent = vec![usize::MAX; self.costs.len()];
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0, 0, self.rank(s))));
        best[s] = 0;
        while let Some(Reverse((_, cost, rank))) = heap.pop() {
            let i = self.rank(rank);
            if best[i] != cost {
                continue;
            }
            if i == d {
                let mut out = vec![self.g.point(i)];
                let mut pos = i;
                let mut last_delta = 0;
                while pos != s {
                    let j = parent[pos];
                    let delta = j as isize - pos as isize;
                    if last_delta != 0 && delta != last_delta {
                        out.push(self.g.point(pos));
                    }
                    last_delta = delta;
                    pos = j;
                }
                out.push(start);
                out.reverse();
                return Some(out);
            }
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let x = (i % self.g.w) as i32 + dx;
                    let z = (i / self.g.w) as i32 + dz;
                    if x < 0 || z < 0 || x >= self.g.w as i32 || z >= self.g.h as i32 {
                        continue;
                    }
                    let j = z as usize * self.g.w + x as usize;
                    if self.costs[j] == STOP {
                        continue;
                    }
                    let diag = dx != 0 && dz != 0;
                    if diag
                        && (self.costs[i / self.g.w * self.g.w + x as usize] == STOP
                            || self.costs[z as usize * self.g.w + i % self.g.w] == STOP)
                    {
                        continue;
                    }
                    let step = self.costs[j] as u32 * if diag { 14 } else { 10 };
                    let next = cost + step;
                    if next < best[j] {
                        parent[j] = i;
                        best[j] = next;
                        let heuristic = (d % self.g.w)
                            .abs_diff(j % self.g.w)
                            .max((d / self.g.w).abs_diff(j / self.g.w))
                            as u32
                            * 80;
                        heap.push(Reverse((next + heuristic, next, self.rank(j))));
                    }
                }
            }
        }
        None
    }
}

impl Ground {
    pub fn area(&self, at: Point, r: f32) -> impl Iterator<Item = usize> {
        let n = (r + 1.).ceil().min(60.) as i32;
        let base = at.map(f32::floor);
        (-n..=n).flat_map(move |z| {
            (-n..=n).filter_map(move |x| {
                let i = self.index([base[0] + x as f32, base[1] + z as f32])?;
                (distance(self.point(i), at) <= r).then_some(i)
            })
        })
    }
    pub fn strip(&self, a: Point, b: Point, r: f32) -> impl Iterator<Item = usize> {
        self.area(lerp(a, b, 0.5), distance(a, b) / 2. + r)
            .filter(move |&i| segment_dist(self.point(i), a, b) <= r)
    }
}
