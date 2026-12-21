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

#[derive(Clone, Copy)]
pub enum Travel {
    Supply,
    March,
    Siege,
}

pub struct Grid {
    costs: Vec<u16>,
    side: usize,
}

impl Grid {
    pub fn new(ground: &Ground, towns: &[Town], side: usize, travel: Travel) -> Self {
        let mut costs: Vec<u16> = ground
            .biome
            .iter()
            .enumerate()
            .map(|(i, &zone)| {
                if matches!(zone, WATER | CLIFF) {
                    STOP
                } else if ground.roads[i] {
                    10
                } else {
                    match zone {
                        WOODS => 24,
                        ORE | ROCK => 22,
                        _ => 15,
                    }
                }
            })
            .collect();

        for (owner, t) in towns.iter().enumerate() {
            for b in t.buildings.iter().flatten() {
                if b.kind == Kind::Market {
                    continue;
                }
                let radius = b.kind.radius() - 0.3;
                for i in area(b.at, radius) {
                    costs[i] = STOP;
                }
            }
            for road in &t.paving {
                for edge in road.windows(2) {
                    for i in strip(edge[0], edge[1], 0.77) {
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
                for i in strip(wall.a, wall.b, 0.77) {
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
        Self { costs, side }
    }

    fn rank(&self, i: usize) -> usize {
        if self.side == 1 { N - 1 - i } else { i }
    }

    pub fn route(&self, start: Point, end: Point) -> Option<Vec<Point>> {
        let s = index(start)?;
        let d = index(end)?;
        let d = if self.costs[d] == STOP {
            area(end, 3.8)
                .filter(|&i| self.costs[i] != STOP)
                .min_by_key(|&i| ((distance(point(i), end) * 100.) as u32, self.rank(i)))?
        } else {
            d
        };
        if s == d {
            return Some(vec![start, point(d)]);
        }
        let mut best = vec![u32::MAX; N];
        let mut parent = vec![usize::MAX; N];
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0, 0, self.rank(s))));
        best[s] = 0;
        while let Some(Reverse((_, cost, rank))) = heap.pop() {
            let i = self.rank(rank);
            if best[i] != cost {
                continue;
            }
            if i == d {
                let mut out = vec![point(i)];
                let mut pos = i;
                let mut last_delta = 0;
                while pos != s {
                    let j = parent[pos];
                    let delta = j as isize - pos as isize;
                    if last_delta != 0 && delta != last_delta {
                        out.push(point(pos));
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
                    let x = (i % W) as i32 + dx;
                    let z = (i / W) as i32 + dz;
                    if x < 0 || z < 0 || x >= W as i32 || z >= H as i32 {
                        continue;
                    }
                    let j = z as usize * W + x as usize;
                    if self.costs[j] == STOP {
                        continue;
                    }
                    let diag = dx != 0 && dz != 0;
                    if diag
                        && (self.costs[i / W * W + x as usize] == STOP
                            || self.costs[z as usize * W + i % W] == STOP)
                    {
                        continue;
                    }
                    let step = self.costs[j] as u32 * if diag { 14 } else { 10 };
                    let next = cost + step;
                    if next < best[j] {
                        parent[j] = i;
                        best[j] = next;
                        let heuristic =
                            (d % W).abs_diff(j % W).max((d / W).abs_diff(j / W)) as u32 * 80;
                        heap.push(Reverse((next + heuristic, next, self.rank(j))));
                    }
                }
            }
        }
        None
    }
}

pub fn area(at: Point, r: f32) -> impl Iterator<Item = usize> {
    let n = (r + 1.).ceil().min(60.) as i32;
    let base = at.map(f32::floor);
    (-n..=n).flat_map(move |z| {
        (-n..=n).filter_map(move |x| {
            let i = index([base[0] + x as f32, base[1] + z as f32])?;
            (distance(point(i), at) <= r).then_some(i)
        })
    })
}
pub fn strip(a: Point, b: Point, r: f32) -> impl Iterator<Item = usize> {
    area(lerp(a, b, 0.5), distance(a, b) / 2. + r)
        .filter(move |&i| segment_dist(point(i), a, b) <= r)
}
