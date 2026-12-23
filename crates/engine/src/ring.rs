//! A wall around the whole settlement. The surveyor proposes a ring, the
//! lord may draw his own. Gates stand where roads pass, water and cliffs need
//! no wall, and the masons raise one length after the other.
use crate::{
    Game,
    rules::*,
    terrain::*,
    town::{Town, Wall, can_place},
};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// One length of wall that has been marked out, but not yet built.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stake {
    pub a: Point,
    pub b: Point,
    pub kind: Fort,
    /// A palisade to be replaced by stone instead of new ground.
    #[serde(default)]
    pub over: Option<u32>,
}
/// Everything the masons still have to do, in order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Survey {
    pub stakes: Vec<Stake>,
    pub left: u32,
    /// The ware they are waiting for.
    pub lacks: Option<usize>,
    /// Walls of a smaller town, taken down once the new ring is closed.
    pub old: Vec<u32>,
}

const STEP: f32 = 1.95;
const LONGEST: f32 = 420.;
/// Distance between the last house and the wall.
const LANE: f32 = 1.7;
const POSTS: usize = 400;
/// Gates closer together than this only invite thieves.
const APART: f32 = 9.;

pub(crate) fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let turn = |p: Point, q: Point, r: Point| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    turn(a, b, c) * turn(a, b, d) <= 0. && turn(c, d, a) * turn(c, d, b) <= 0.
}
fn cross(o: Point, a: Point, b: Point) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}
fn hull(mut p: Vec<Point>) -> Vec<Point> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let half = |it: &mut dyn Iterator<Item = Point>| {
        let mut out: Vec<Point> = vec![];
        for q in it {
            while out.len() > 1 && cross(out[out.len() - 2], out[out.len() - 1], q) <= 0. {
                out.pop();
            }
            out.push(q);
        }
        out.pop();
        out
    };
    let mut low = half(&mut p.iter().copied());
    low.extend(half(&mut p.iter().rev().copied()));
    low
}

impl Game {
    fn natural(&self, p: Point) -> bool {
        let g = self.ground();
        g.index(p).is_none() || matches!(g.zone(p), WATER | CLIFF)
    }
    /// The towns as if this side had no walls yet. A new ring joins them.
    fn unwalled(&self, side: usize) -> Vec<Town> {
        let mut lots = self.towns.to_vec();
        lots[side].walls.clear();
        lots[side].survey = Survey::default();
        lots
    }
    fn masonry_fits(&self, lots: &[Town], side: usize, p: Point) -> Result<(), String> {
        if self.natural(p) {
            return Ok(());
        }
        if self.ground().zone(p) == BRIDGE {
            return Err("Über die Brücke führt keine Mauer. Setzt sie ans Ufer.".into());
        }
        self.check_post(p, 0.1)?;
        can_place(lots, side, self.ground(), p, None, None)
    }

    /// A tidy ring around the main settlement. Where fields or cliffs leave no
    /// room for it, the farthest houses stay outside as a suburb.
    fn enclosure(&self, side: usize) -> Result<Vec<Point>, String> {
        let home = castle(side);
        let all = self.towns[side].buildings.iter().flatten();
        let mut far: Vec<f32> = all
            .map(|b| distance(b.at, home))
            // A second castle has walls of its own to worry about.
            .filter(|&d| d < 46.)
            .collect();
        far.sort_by(|a, b| b.total_cmp(a));
        (0..6)
            .filter_map(|k| far.get(k * far.len() / 16))
            .find_map(|&reach| self.circuit(side, reach + 0.1))
            .ok_or("Hier findet der Baumeister keinen geschlossenen Ring. Zieht ihn selbst von Punkt zu Punkt.".into())
    }
    /// The best ring around everything within reach. Where the old wall still
    /// does, the new one follows it.
    fn circuit(&self, side: usize, reach: f32) -> Option<Vec<Point>> {
        let t = &self.towns[side];
        let lots = self.unwalled(side);
        let home = castle(side);
        let mut rim = vec![];
        for b in t.buildings.iter().flatten() {
            if distance(b.at, home) > reach {
                continue;
            }
            let r = b.kind.radius() + LANE + if b.kind == Kind::Farm { 1.6 } else { 0. };
            for k in 0..12 {
                let (s, c) = (k as f32 * TAU / 12.).sin_cos();
                rim.push([b.at[0] + s * r, b.at[1] + c * r]);
            }
        }
        // Even a lonely tower gets a yard to grow into.
        for k in 0..16 {
            let (s, c) = (k as f32 * TAU / 16.).sin_cos();
            rim.push([home[0] + s * 11., home[1] + c * 11.]);
        }
        let rim = hull(rim);
        let size = rim.iter().map(|&p| distance(p, home)).sum::<f32>() / rim.len() as f32;
        let rays = ((size * TAU / 4.2) as usize).clamp(16, 64);
        const TRIES: usize = 15;
        const SWING: usize = 3;
        // How far a ray from the keep runs until it meets the line.
        let meets = |s: f32, c: f32, p: Point, q: Point| -> Option<f32> {
            let (e, f) = ([q[0] - p[0], q[1] - p[1]], [p[0] - home[0], p[1] - home[1]]);
            let det = s * e[1] - c * e[0];
            if det.abs() < 1e-5 {
                return None;
            }
            let along = (f[0] * e[1] - f[1] * e[0]) / det;
            let share = (f[0] * c - f[1] * s) / det;
            (along > 0. && (-0.001..=1.001).contains(&share)).then_some(along)
        };
        // The last choice on every ray is the wall that already stands there.
        const OLD: usize = TRIES;
        const ALL: usize = TRIES + 1;
        let ray = |i: usize| (i as f32 * TAU / rays as f32).sin_cos();
        let mut spots: Vec<[Option<Point>; ALL]> = vec![];
        for i in 0..rays {
            let (s, c) = ray(i);
            let reach = (0..rim.len())
                .filter_map(|j| meets(s, c, rim[j], rim[(j + 1) % rim.len()]))
                .fold(11., f32::max);
            let walls = t.walls.iter().filter_map(|w| meets(s, c, w.a, w.b));
            let wall = walls.filter(|&d| d < 50.).fold(0., f32::max);
            spots.push(std::array::from_fn(|k| {
                let r = if k == OLD {
                    wall
                } else {
                    reach + k as f32 * 0.8 - 0.8
                };
                (k != OLD || wall > reach - 1.2).then_some([home[0] + s * r, home[1] + c * r])
            }));
        }
        // Cost of every short connection, or none where nothing can stand.
        let way = |i: usize, j: usize, k: usize| -> Option<f32> {
            let (a, b) = (spots[i][j]?, spots[(i + 1) % rays][k]?);
            let old = j == OLD && k == OLD;
            let joint = j == OLD || k == OLD;
            if !joint && j.abs_diff(k) > SWING || joint && distance(a, b) > 12. {
                return None;
            }
            let n = (distance(a, b) * 2.).ceil().max(1.) as u32;
            (0..=n)
                .all(|m| {
                    let p = lerp(a, b, m as f32 / n as f32);
                    let stands = |w: &Wall| segment_dist(p, w.a, w.b) < 1.6;
                    old && t.walls.iter().any(stands) || self.masonry_fits(&lots, side, p).is_ok()
                })
                .then(|| match joint {
                    true if old => 0.,
                    true => distance(a, b),
                    false => 0.4 + k as f32 * 0.5 + (j as f32 - k as f32).powi(2),
                })
        };
        let ways: Vec<Vec<Vec<Option<f32>>>> = (0..rays)
            .map(|i| {
                (0..ALL)
                    .map(|j| (0..ALL).map(|k| way(i, j, k)).collect())
                    .collect()
            })
            .collect();
        let mut best: Option<(f32, Vec<usize>)> = None;
        for start in 0..ALL {
            let mut cost = [f32::MAX; ALL];
            cost[start] = 0.;
            let mut from: Vec<[usize; ALL]> = vec![];
            for row in &ways {
                let mut next = [f32::MAX; ALL];
                let mut via = [0; ALL];
                for (j, exits) in row.iter().enumerate() {
                    if cost[j] == f32::MAX {
                        continue;
                    }
                    for (k, w) in exits.iter().enumerate() {
                        if let Some(w) = w
                            && cost[j] + w < next[k]
                        {
                            next[k] = cost[j] + w;
                            via[k] = j;
                        }
                    }
                }
                cost = next;
                from.push(via);
            }
            if cost[start] < best.as_ref().map_or(f32::MAX, |b| b.0) {
                let mut k = start;
                let mut line = vec![0; rays];
                for i in (0..rays).rev() {
                    k = from[i][k];
                    line[i] = k;
                }
                best = Some((cost[start], line));
            }
        }
        let (_, line) = best?;
        let mut out = vec![];
        for (i, &k) in line.iter().enumerate() {
            let next = (i + 1) % rays;
            let (Some(a), Some(b)) = (spots[i][k], spots[next][line[next]]) else {
                continue;
            };
            out.push(a);
            if k != OLD || line[next] != OLD {
                continue;
            }
            // Between two rays the line follows the old wall, post by post.
            let (s, c) = ray(i);
            let turn = |p: Point| {
                let (x, z) = (p[0] - home[0], p[1] - home[1]);
                (x * c - z * s).atan2(x * s + z * c)
            };
            let far = distance(a, home).min(distance(b, home)) - 2.5;
            let mut posts: Vec<_> = t
                .walls
                .iter()
                .flat_map(|w| [w.a, w.b])
                .filter(|&p| (far..52.).contains(&distance(p, home)))
                .map(|p| (turn(p), p))
                .filter(|p| p.0 > 0. && p.0 < TAU / rays as f32)
                .collect();
            posts.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.extend(posts.into_iter().map(|p| p.1));
        }
        Some(out)
    }

    /// Cut a closed line into lengths of wall, gates and natural gaps.
    fn mark_out(&self, side: usize, points: &[Point], kind: Fort) -> Result<Vec<Stake>, String> {
        let t = &self.towns[side];
        let lots = self.unwalled(side);
        let mut line: Vec<Point> = vec![];
        for &p in points {
            if line.last().is_none_or(|&q| distance(p, q) >= 1.4) {
                line.push(p);
            }
        }
        while line.len() > 1 && distance(line[0], line[line.len() - 1]) < 1.4 {
            line.pop();
        }
        if line.len() < 3 || line.len() > 320 {
            return Err("Ein Ring braucht mindestens drei Ecken.".into());
        }
        let edges: Vec<_> = (0..line.len())
            .map(|i| (line[i], line[(i + 1) % line.len()]))
            .collect();
        if edges.iter().map(|&(a, b)| distance(a, b)).sum::<f32>() > LONGEST {
            return Err("So lang wird keine Stadtmauer. Zieht den Ring enger.".into());
        }
        let g = self.ground();
        let passes = |a: Point, b: Point| {
            let ways = t.buildings.iter().flatten().map(|b| &b.path);
            ways.chain(&t.paving)
                .flat_map(|w| w.windows(2))
                .any(|e| crosses(a, b, e[0], e[1]))
                || (0..=4).any(|k| {
                    let p = lerp(a, b, k as f32 / 4.);
                    g.index(p).is_some_and(|i| g.roads[i])
                })
        };
        let mut out: Vec<(Stake, bool)> = vec![];
        for (from, to) in edges {
            let n = (distance(from, to) / STEP).ceil().max(1.);
            for i in 0..n as u32 {
                let (a, b) = (
                    lerp(from, to, i as f32 / n),
                    lerp(from, to, (i + 1) as f32 / n),
                );
                let probes = (distance(a, b) * 2.).ceil().max(2.) as u32;
                let spots = (0..=probes).map(|k| lerp(a, b, k as f32 / probes as f32));
                if spots.clone().all(|p| self.natural(p)) {
                    continue;
                }
                let old = |p: Point| t.walls.iter().any(|w| segment_dist(p, w.a, w.b) < 0.7);
                if spots.clone().all(old) {
                    continue;
                }
                for p in spots {
                    // The drawing board shows the place behind the at sign.
                    self.masonry_fits(&lots, side, p)
                        .map_err(|e| format!("{e} @{:.1},{:.1}", p[0], p[1]))?;
                }
                out.push((
                    Stake {
                        a,
                        b,
                        kind,
                        over: None,
                    },
                    passes(a, b),
                ));
            }
        }
        if out.is_empty() {
            return Err("Hier steht schon alles.".into());
        }
        // Loose ends close up with the wall that already stands.
        let ends: Vec<_> = out.iter().map(|s| (s.0.a, s.0.b)).collect();
        for (k, (s, _)) in out.iter_mut().enumerate() {
            let join = |p: Point| {
                let near = |w: &Wall| {
                    let d = [w.b[0] - w.a[0], w.b[1] - w.a[1]];
                    let along = (p[0] - w.a[0]) * d[0] + (p[1] - w.a[1]) * d[1];
                    let share = along / (d[0] * d[0] + d[1] * d[1]).max(0.01);
                    lerp(w.a, w.b, share.clamp(0., 1.))
                };
                let spots = t.walls.iter().map(near);
                spots
                    .min_by(|a, b| distance(*a, p).total_cmp(&distance(*b, p)))
                    .filter(|&q| distance(p, q) < 2.4)
                    .unwrap_or(p)
            };
            let n = ends.len();
            if distance(ends[(k + n - 1) % n].1, s.a) > 0.05 {
                s.a = join(s.a);
            }
            if distance(ends[(k + 1) % n].0, s.b) > 0.05 {
                s.b = join(s.b);
            }
        }
        // One gate in the middle of every crossing, none right next to another.
        let n = out.len();
        let mut gates: Vec<usize> = vec![];
        let mut i = 0;
        while i < n {
            let run = out[i..].iter().take_while(|s| s.1).count();
            if run > 0 {
                let k = i + run / 2;
                let at = lerp(out[k].0.a, out[k].0.b, 0.5);
                let served = t
                    .walls
                    .iter()
                    .any(|w| w.kind == Fort::Gate && segment_dist(at, w.a, w.b) < 4.);
                if served {
                    i += run;
                    continue;
                }
                if gates
                    .iter()
                    .all(|&g| distance(lerp(out[g].0.a, out[g].0.b, 0.5), at) > APART)
                {
                    gates.push(k);
                }
            }
            i += run.max(1);
        }
        let standing =
            |w: &Wall| w.kind == Fort::Gate && line.iter().any(|&p| distance(w.a, p) < 3.);
        if gates.is_empty() && !t.walls.iter().any(standing) {
            let front = gate(side);
            let near = |i: &usize| distance(lerp(out[*i].0.a, out[*i].0.b, 0.5), front);
            gates.extend((0..n).min_by(|i, j| near(i).total_cmp(&near(j))));
        }
        // A cart needs more room than one length of wall.
        let mut doors = gates.clone();
        doors.sort_unstable();
        for &k in doors.iter().rev() {
            let mut door = out[k].0;
            let (mut from, mut to) = (k, k);
            let plain = |s: &Stake| s.kind != Fort::Gate;
            while distance(door.a, door.b) < 3.1 {
                let next = out.get(to + 1).map(|s| s.0);
                let last = from.checked_sub(1).map(|i| out[i].0);
                if let Some(s) = next.filter(|s| plain(s) && distance(s.a, door.b) < 0.05) {
                    door.b = s.b;
                    to += 1;
                } else if let Some(s) = last.filter(|s| plain(s) && distance(s.b, door.a) < 0.05) {
                    door.a = s.a;
                    from -= 1;
                } else {
                    break;
                }
            }
            door.kind = Fort::Gate;
            out.splice(from..=to, [(door, true)]);
        }
        // Everybody wants to see the gate first.
        let first = out.iter().position(|s| s.0.kind == Fort::Gate);
        out.rotate_left(first.unwrap_or(0));
        Ok(out.into_iter().map(|s| s.0).collect())
    }

    pub(crate) fn gird(&mut self, side: usize, points: &[Point], kind: Fort) -> Result<(), String> {
        if kind == Fort::Gate {
            return Err("Ein Ring aus lauter Toren hält niemanden auf.".into());
        }
        if points.iter().flatten().any(|v| !v.is_finite()) {
            return Err("Dieser Ring führt ins Nichts.".into());
        }
        let own = !points.is_empty();
        let points = if own {
            points.to_vec()
        } else {
            self.enclosure(side)?
        };
        let stakes = self.mark_out(side, &points, kind)?;
        // Whatever ends up inside the wider ring has done its duty.
        let inside = |p: Point| {
            let n = points.len();
            let mut odd = false;
            for i in 0..n {
                let (a, b) = (points[i], points[(i + 1) % n]);
                let level = (p[1] - a[1]) / (b[1] - a[1]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * level {
                    odd = !odd;
                }
            }
            let rim = (0..n).map(|i| segment_dist(p, points[i], points[(i + 1) % n]));
            odd && rim.fold(f32::MAX, f32::min) > 1.
        };
        let walls = self.towns[side].walls.iter().filter(|_| !own);
        let old = walls
            .filter(|w| inside(lerp(w.a, w.b, 0.5)))
            .map(|w| w.id)
            .collect();
        let t = &mut self.towns[side];
        if stakes.len() > POSTS || t.walls.len() + stakes.len() > if t.march { 1200 } else { 240 } {
            return Err("Mehr Mauern kann das Dorf nicht unterhalten.".into());
        }
        t.survey = Survey {
            stakes,
            old,
            ..Survey::default()
        };
        Ok(())
    }
    /// Replace every palisade by stone, one length after the other.
    pub(crate) fn petrify(&mut self, side: usize) -> Result<(), String> {
        let t = &mut self.towns[side];
        let stakes: Vec<_> = t
            .walls
            .iter()
            .filter(|w| w.kind == Fort::Timber)
            .take(POSTS)
            .map(|w| Stake {
                a: w.a,
                b: w.b,
                kind: Fort::Stone,
                over: Some(w.id),
            })
            .collect();
        if stakes.is_empty() {
            return Err("Es steht keine Palisade mehr.".into());
        }
        t.survey.stakes.retain(|s| s.over.is_none());
        t.survey.stakes.extend(stakes);
        t.survey.stakes.truncate(POSTS);
        Ok(())
    }
    /// Take down a whole wall as far as it hangs together.
    pub(crate) fn raze(&mut self, side: usize, id: u32) -> Result<(), String> {
        let t = &mut self.towns[side];
        let first = t
            .walls
            .iter()
            .find(|w| w.id == id)
            .ok_or("Keine eigene Mauer.")?;
        let mut ends = vec![first.a, first.b];
        let mut gone = vec![];
        let mut rest: Vec<&Wall> = t.walls.iter().collect();
        while let Some(p) = ends.pop() {
            rest.retain(|w| {
                let near = distance(w.a, p) < 0.6 || distance(w.b, p) < 0.6;
                if near {
                    gone.push(w.id);
                    ends.extend([w.a, w.b]);
                }
                !near
            });
        }
        self.dismantle(side, |w| gone.contains(&w.id));
        Ok(())
    }
    /// Half of the material can be used again.
    fn dismantle(&mut self, side: usize, gone: impl Fn(&Wall) -> bool) {
        let t = &mut self.towns[side];
        let mut back = EMPTY;
        for w in t.walls.iter().filter(|w| gone(w)) {
            let price = w.kind.price(distance(w.a, w.b));
            for (b, n) in back.iter_mut().zip(price) {
                *b += n * w.hp.min(w.max_hp()) / w.max_hp();
            }
        }
        t.walls.retain(|w| !gone(w));
        credit(&mut t.stock, back.map(|n| n / 2));
    }

    /// The masons drive one post at a time.
    pub(crate) fn masonry(&mut self, side: usize) {
        if self.towns[side].survey.stakes.is_empty() {
            return;
        }
        let s = &mut self.towns[side].survey;
        if s.left > 0 {
            s.left -= 1;
            return;
        }
        let stormy = self.realm.as_ref().is_some_and(|r| r.sky.masons() < 0);
        let stake = s.stakes[0];
        let fight = self
            .squads
            .iter()
            .any(|u| u.side != side && u.hp > 0 && segment_dist(u.at, stake.a, stake.b) < 7.);
        if stormy || fight {
            return;
        }
        let price = match stake.over {
            Some(_) => crate::Work::Stone.price(Fort::Timber),
            None => stake.kind.price(distance(stake.a, stake.b)),
        };
        let t = &mut self.towns[side];
        t.survey.lacks = (0..WARES).find(|&g| t.stock[g] < price[g]);
        if t.survey.lacks.is_some() {
            t.survey.left = HZ;
            return;
        }
        t.survey.stakes.remove(0);
        t.survey.left = if stake.kind == Fort::Stone { 22 } else { 12 };
        if let Some(id) = stake.over {
            if let Some(w) = t
                .walls
                .iter_mut()
                .find(|w| w.id == id && w.kind == Fort::Timber)
            {
                w.kind = Fort::Stone;
                w.hp = w.max_hp();
                let _ = t.pay(price);
            }
        } else {
            // A house may have been built in the way since.
            let free = |p: Point| t.buildings.iter().flatten().all(|b| !b.blocks(p, 0.));
            if (0..=4).all(|k| free(lerp(stake.a, stake.b, k as f32 / 4.))) && t.pay(price).is_ok()
            {
                t.walls.push(Wall {
                    id: self.next_id,
                    kind: stake.kind,
                    hp: stake.kind.hp(),
                    open: false,
                    iron: false,
                    cauldron: false,
                    quiet_after: 0,
                    a: stake.a,
                    b: stake.b,
                });
                self.next_id += 1;
                let before = self.cut_off(side);
                self.reconnect(side);
                if stake.kind != Fort::Gate && self.cut_off(side) > before {
                    self.postern(side);
                }
            }
        }
        if self.towns[side].survey.stakes.is_empty() {
            let closed = self.girded(side);
            let old = std::mem::take(&mut self.towns[side].survey.old);
            if closed && !old.is_empty() {
                self.dismantle(side, |w| old.contains(&w.id));
                self.reconnect(side);
            }
            let text = if closed && old.is_empty() {
                "Der Mauerring ist geschlossen. Der Nachtwächter läuft ihn schon zum dritten Mal ab, aus Freude."
            } else if closed {
                "Der neue Ring steht, der alte ist abgetragen. Der Nachtwächter braucht jetzt längere Beine."
            } else {
                "Die Mauer steht."
            };
            self.note(side, text, "ready");
        }
    }

    fn cut_off(&self, side: usize) -> usize {
        let all = self.towns[side].buildings.iter().flatten();
        all.filter(|b| b.travel == 0 && (b.kind.needs_worker() || b.kind.beds() > 0))
            .count()
    }
    /// The last length of wall has shut somebody out. The masons turn it and
    /// its neighbour into a gate before the shouting starts.
    fn postern(&mut self, side: usize) {
        let t = &mut self.towns[side];
        let Some(last) = t.walls.pop() else { return };
        let (mut a, mut b) = (last.a, last.b);
        let meets = |p: Point, q: Point| distance(p, q) < 0.05;
        let mut spent = last.kind.price(distance(a, b));
        while distance(a, b) < 3.1 {
            let beside = t.walls.iter().position(|w| {
                w.kind != Fort::Gate && [w.a, w.b].iter().any(|&p| meets(p, a) || meets(p, b))
            });
            let ahead = t.survey.stakes.iter().position(|s| {
                s.kind != Fort::Gate
                    && s.over.is_none()
                    && [s.a, s.b].iter().any(|&p| meets(p, a) || meets(p, b))
            });
            let (p, q) = if let Some(k) = beside {
                let w = t.walls.remove(k);
                for (n, m) in spent.iter_mut().zip(w.kind.price(distance(w.a, w.b))) {
                    *n += m;
                }
                (w.a, w.b)
            } else if let Some(k) = ahead {
                let s = t.survey.stakes.remove(k);
                (s.a, s.b)
            } else {
                break;
            };
            match () {
                _ if meets(p, a) => a = q,
                _ if meets(q, a) => a = p,
                _ if meets(p, b) => b = q,
                _ => b = p,
            }
        }
        // They use the material at hand and ask for no more than there is.
        let price = Fort::Gate.price(distance(a, b));
        for (have, (gate, wall)) in t.stock.iter_mut().zip(price.iter().zip(spent)) {
            *have = (*have + wall).saturating_sub(*gate);
        }
        t.walls.push(Wall {
            kind: Fort::Gate,
            hp: Fort::Gate.hp(),
            a,
            b,
            ..last
        });
        self.reconnect(side);
    }

    /// Does a wall go all the way round most of the settlement?
    pub fn girded(&self, side: usize) -> bool {
        let t = &self.towns[side];
        if t.walls.len() < 6 {
            return false;
        }
        let g = self.ground();
        let mut state = vec![0u8; g.biome.len()];
        for w in &t.walls {
            for i in g.strip(w.a, w.b, 0.8) {
                state[i] = 1;
            }
        }
        let Some(start) = g.index(gate(side)) else {
            return false;
        };
        let mut open = vec![start];
        state[start] = 2;
        let mut land = 0;
        while let Some(i) = open.pop() {
            land += 1;
            let (x, z) = (i % g.w, i / g.w);
            if x == 0 || z == 0 || x + 1 == g.w || z + 1 == g.h || land > 14_000 {
                return false;
            }
            for j in [i - 1, i + 1, i - g.w, i + g.w] {
                if state[j] == 0 && !matches!(g.biome[j], WATER | CLIFF) {
                    state[j] = 2;
                    open.push(j);
                }
            }
        }
        let near = |b: &&crate::town::SiteState| distance(b.at, castle(side)) < 46.;
        let all = t.buildings.iter().flatten().filter(near);
        let (mut inside, mut total) = (0, 0);
        for b in all {
            total += 1;
            inside += usize::from(g.index(b.at).is_some_and(|i| state[i] == 2));
        }
        total > 3 && inside * 3 >= total * 2
    }
}
