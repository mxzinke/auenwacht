//! Orders act on companies. Hit points stand for three people, with armour and
//! weapons tracked per company. Hits are collected before damage is applied so
//! neither player gains a first-strike advantage from their array position.
use crate::{
    Game, Mode,
    navigation::{Grid, Travel},
    rules::*,
    terrain::*,
    town::Town,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Squad {
    pub id: u32,
    pub side: usize,
    pub kind: Job,
    pub at: Point,
    pub facing: Point,
    pub hp: u32,
    pub shield: bool,
    pub mail: bool,
    pub formation: Formation,
    pub path: Vec<Point>,
    pub target: Option<Target>,
    pub cooldown: u32,
    pub wounded: u32,
    pub last: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Strike {
    pub from: Point,
    pub to: Point,
    pub at: u32,
    pub ranged: bool,
    pub side: usize,
    pub hit: Target,
    pub damage: u32,
}

impl Squad {
    pub fn spawn(id: u32, side: usize, kind: Job, at: Point) -> Self {
        Self {
            id,
            side,
            kind,
            at,
            facing: if side == 0 { [1., 0.] } else { [-1., 0.] },
            hp: if kind == Job::Ram { 150 } else { 120 },
            shield: false,
            mail: false,
            formation: Formation::Line,
            path: vec![],
            target: None,
            cooldown: 0,
            wounded: 0,
            last: 0,
        }
    }

    pub fn strength(&self) -> u32 {
        self.hp
            .div_ceil(if self.kind == Job::Ram { 50 } else { 40 })
    }

    fn speed(&self, g: &Ground) -> f32 {
        let v = match self.formation {
            Formation::Shield => 0.112,
            Formation::Line => 0.145,
            Formation::Wedge => 0.19,
        };
        let cover = if g.zone(self.at) == WOODS { 0.64 } else { 1. };
        let weight = if self.kind == Job::Ram {
            0.58
        } else if self.mail {
            0.88
        } else {
            1.
        };
        v * weight * cover
    }

    fn strike(&self, t: Target, to: Point, tick: u32, town: &Town) -> Strike {
        let ram = self.kind == Job::Ram;
        let ranged = self.kind == Job::Bow;
        let base = match t {
            Target::Squad { .. } => {
                if ram {
                    4
                } else if ranged {
                    12
                } else {
                    16
                }
            }
            _ => {
                if ram {
                    46
                } else if ranged {
                    3
                } else {
                    9
                }
            }
        };
        let damage = (base * (self.strength() + 2) / 5).max(1);
        let damage = if self.formation == Formation::Wedge && !ranged {
            damage * 5 / 4
        } else {
            damage
        };
        let damage = if town.stock[BREAD] == 0 {
            damage * 2 / 3
        } else {
            damage
        };
        Strike {
            from: self.at,
            to,
            at: tick,
            side: self.side,
            ranged,
            hit: t,
            damage,
        }
    }

    fn suffer(&mut self, hit: &Strike, g: &Ground) {
        let mut d = hit.damage;
        if self.formation == Formation::Wedge {
            d = d * 5 / 4;
        }
        if self.formation == Formation::Shield {
            d = d * 3 / 4;
        }
        if self.shield {
            d = d.saturating_sub(if hit.ranged { 5 } else { 2 });
        }
        if self.mail {
            d = d.saturating_sub(3);
        }
        if hit.ranged && g.zone(self.at) == WOODS {
            d = d * 2 / 3;
        }
        if hit.ranged && g.level(hit.from) > g.level(self.at) + 100 {
            d = d * 5 / 4;
        }
        self.hp = self.hp.saturating_sub(d.max(2));
    }

    fn walk(&mut self, ground: &Ground) {
        if let Some(&next) = self.path.first() {
            let step = self.speed(ground);
            let d = distance(self.at, next);
            if d > 0.01 {
                self.facing = [(next[0] - self.at[0]) / d, (next[1] - self.at[1]) / d];
            }
            if d <= step {
                self.at = next;
                self.path.remove(0);
            } else {
                self.at = lerp(self.at, next, step / d);
            }
        }
    }
}

fn intercepted(from: Point, to: Point, town: &Town) -> Option<(Target, Point)> {
    town.walls
        .iter()
        .filter(|w| !w.open)
        .filter_map(|w| {
            let p = lerp(w.a, w.b, 0.5);
            let c = closest(p, from, to);
            let at = closest(c, w.a, w.b);
            (distance(at, c) < 0.56).then_some((Target::Wall { id: w.id }, at))
        })
        .min_by_key(|(_, p)| (distance(from, *p) * 100.) as u32)
}

fn destination(t: Target, enemy: usize, units: &[Squad], town: &Town) -> Option<Point> {
    match t {
        Target::Squad { id } => units
            .iter()
            .find(|q| q.id == id && q.side == enemy && q.hp > 0)
            .map(|q| q.at),
        Target::Castle if town.castle > 0 => Some(gate(enemy)),
        Target::Wall { id } => town
            .walls
            .iter()
            .find(|w| w.id == id)
            .map(|w| lerp(w.a, w.b, 0.5)),
        Target::Tower { site } => town
            .buildings
            .get(site)?
            .as_ref()
            .filter(|b| b.kind == Kind::Tower)
            .map(|b| b.at),
        _ => None,
    }
}

fn path(grid: &Grid, start: Point, to: Point) -> Result<Vec<Point>, String> {
    let mut route = grid
        .route(start, to)
        .ok_or("Das Ziel ist abgeschnitten. Öffne einen Weg.")?;
    route.remove(0);
    Ok(route)
}

impl Game {
    pub fn army(&self, side: usize) -> (usize, usize, usize) {
        let (mut n, mut shields, mut mail) = (0, 0, 0);
        for u in self.squads.iter().filter(|s| s.side == side) {
            n += 1;
            shields += usize::from(u.shield);
            mail += usize::from(u.mail);
        }
        (n, shields, mail)
    }

    pub fn muster(&mut self, side: usize, job: Job) {
        let town = &mut self.towns[side];
        match job {
            Job::Spear | Job::Bow | Job::Ram => {
                let at = gate(side);
                let mut q = Squad::spawn(self.next_id, side, job, at);
                self.next_id += 1;
                let n = self.squads.iter().filter(|s| s.side == side).count() as f32;
                let end = mirror(
                    [-5.6 + (n % 3. - 1.) * 1.55, -2.8 + (n / 3.).floor() * 1.25],
                    side,
                );
                q.path.push(end);
                self.squads.push(q);
            }
            Job::Shield | Job::Mail => {
                let shield = job == Job::Shield;
                if let Some(unit) = self
                    .squads
                    .iter_mut()
                    .filter(|s| s.side == side && if shield { !s.shield } else { !s.mail })
                    .min_by_key(|s| match s.kind {
                        Job::Spear => 0,
                        Job::Bow => 1,
                        _ => 2,
                    })
                {
                    if shield {
                        unit.shield = true;
                    } else {
                        unit.mail = true;
                    }
                }
            }
            Job::Infirmary => town.infirmary = true,
            Job::Keep => {
                town.keep = true;
                town.castle += 140;
            }
            Job::Repair => town.castle = (town.castle + 90).min(town.max_hp()),
        }
    }

    fn selected(&self, side: usize, ids: &[u32]) -> Result<Vec<usize>, String> {
        if ids.is_empty() || ids.len() > MAX_ARMY {
            return Err("Wähle mindestens einen Trupp aus.".into());
        }
        let mut indices = vec![];
        for id in ids {
            let i = self
                .squads
                .iter()
                .position(|u| u.side == side && u.id == *id && u.hp > 0)
                .ok_or("Dieser Trupp ist nicht verfügbar.")?;
            if !indices.contains(&i) {
                indices.push(i);
            }
        }
        Ok(indices)
    }

    pub fn hold(
        &mut self,
        side: usize,
        ids: &[u32],
        form: Option<Formation>,
    ) -> Result<(), String> {
        for i in self.selected(side, ids)? {
            let u = &mut self.squads[i];
            if let Some(f) = form {
                u.formation = f;
            } else {
                u.path.clear();
                u.target = None;
            }
        }
        Ok(())
    }

    pub fn march(
        &mut self,
        side: usize,
        ids: &[u32],
        at: Point,
        target: Option<Target>,
    ) -> Result<(), String> {
        let enemy = 1 - side;
        let to = match target {
            None => at,
            Some(t) => destination(t, enemy, &self.squads, &self.towns[enemy])
                .ok_or("Ziel nicht gefunden.")?,
        };
        if index(to).is_none() {
            return Err("Außerhalb der Karte.".into());
        }
        if self.mode == Mode::Duel && self.tick < self.truce && mirror(to, side)[0] > 13. {
            return Err("Während der Aufbauzeit ist die Grenze geschützt.".into());
        }
        let g = ground(self.land);
        if matches!(g.zone(to), CLIFF | WATER) {
            return Err("Dieses Gelände ist unpassierbar.".into());
        }
        let mut orders = vec![];
        let indices = self.selected(side, ids)?;
        let grid = Grid::new(g, &self.towns, side, Travel::March);
        let mut siege = None;
        for (n, &i) in indices.iter().enumerate() {
            let u = &self.squads[i];
            let dst = if target.is_some() || n == 0 {
                to
            } else {
                let v = n.div_ceil(2) as f32 * if n % 2 == 1 { 1.8 } else { -1.8 };
                [to[0], to[1] + v]
            };
            let nav = if u.kind == Job::Ram {
                siege.get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::Siege))
            } else {
                &grid
            };
            let route = path(nav, u.at, dst).or_else(|_| path(nav, u.at, to))?;
            orders.push((i, route));
        }
        for (i, p) in orders {
            self.squads[i].path = p;
            self.squads[i].target = target;
        }
        Ok(())
    }

    pub fn reroute(&mut self) {
        let g = ground(self.land);
        for side in 0..2 {
            let mut grid = None;
            for u in self
                .squads
                .iter_mut()
                .filter(|u| u.side == side && !u.path.is_empty())
            {
                let end = *u.path.last().unwrap();
                let nav =
                    grid.get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::March));
                u.path = path(nav, u.at, end).unwrap_or_default();
            }
        }
    }

    pub fn battle(&mut self) {
        let g = ground(self.land);
        let tick = self.tick;
        let mut hits = vec![];
        let snapshot = self.squads.clone();
        let peace = self.mode == Mode::Duel && self.tick < self.truce;
        for u in &mut self.squads {
            let side = u.side;
            let enemy = 1 - side;
            let town = &self.towns[side];
            let foe = &self.towns[enemy];
            if u.hp == 0 {
                if u.wounded > 0 {
                    u.wounded -= 1;
                    if u.wounded == 0 {
                        u.hp = if u.kind == Job::Ram { 150 } else { 120 };
                        u.at = gate(side);
                    }
                }
                continue;
            }
            u.cooldown = u.cooldown.saturating_sub(1);
            let bow = u.kind == Job::Bow;
            let mut tgt = u
                .target
                .and_then(|t| destination(t, enemy, &snapshot, foe).map(|p| (t, p)));
            if tgt.is_none() && u.target.is_some() {
                u.target = None;
                u.path.clear();
            }
            let nearest = snapshot
                .iter()
                .filter(|v| v.side == enemy && v.hp > 0)
                .min_by_key(|s| (distance(s.at, u.at) * 100.) as u32);
            let range = |at: Point| {
                if bow {
                    let hill = (g.level(u.at) - g.level(at)) as f32 / 100.;
                    let cover = if g.zone(at) == WOODS { 1.4 } else { 0. };
                    8.0 + hill.clamp(-1.5, 2.) - cover
                } else {
                    1.85
                }
            };
            if !peace
                && let Some(s) = nearest
                && distance(s.at, u.at) <= range(s.at)
                && !(u.kind == Job::Ram && tgt.is_some())
                && !matches!(u.target,Some(Target::Squad{..}) if tgt.is_some_and(|(_,p)|distance(p,u.at)<=range(p)))
            {
                tgt = Some((Target::Squad { id: s.id }, s.at));
            }
            // Defenders stop a march at contact. A manoeuvre order without an
            // attack target can still be used to pull a company out of combat.
            if u.target.is_none() && !u.path.is_empty() && (side == 0 || self.mode == Mode::Duel) {
                tgt = None;
            }
            if !peace && let Some(&next) = u.path.first() {
                let look = lerp(u.at, next, (2.25 / distance(u.at, next).max(0.01)).min(1.));
                if let Some(w) = intercepted(u.at, look, foe) {
                    tgt = Some(w);
                }
            }
            if !peace && let Some((mut t, mut p)) = tgt {
                if distance(u.at, p)
                    <= range(p)
                        + if matches!(t, Target::Wall { .. } | Target::Tower { .. }) {
                            0.85
                        } else {
                            0.
                        }
                {
                    if let Some((wall, q)) = intercepted(u.at, p, foe) {
                        t = wall;
                        p = q;
                    }
                    let d = distance(u.at, p).max(0.01);
                    u.facing = [(p[0] - u.at[0]) / d, (p[1] - u.at[1]) / d];
                    if u.cooldown == 0 {
                        hits.push(u.strike(t, p, tick, town));
                        u.last = tick;
                        u.cooldown = if bow {
                            24
                        } else if u.kind == Job::Ram {
                            32
                        } else {
                            16
                        };
                    }
                    continue;
                } else if matches!(t, Target::Squad { .. })
                    && (u.path.is_empty() || tick.is_multiple_of(10))
                {
                    let nav = Grid::new(g, &self.towns, side, Travel::March);
                    u.path = path(&nav, u.at, p).unwrap_or_default();
                }
            }
            u.walk(g);
            if u.target.is_none()
                && u.path.is_empty()
                && tick.is_multiple_of(20)
                && distance(u.at, gate(side)) < 9.0
                && town.stock[BREAD] > 0
            {
                u.hp = (u.hp + if town.infirmary { 7 } else { 3 }).min(if u.kind == Job::Ram {
                    150
                } else {
                    120
                });
            }
        }
        if !peace && tick.is_multiple_of(25) {
            for side in 0..if self.mode == Mode::Duel { 2 } else { 1 } {
                let town = &self.towns[side];
                for b in town
                    .buildings
                    .iter()
                    .flatten()
                    .filter(|b| matches!(b.kind, Kind::Tower | Kind::Castle) && b.built())
                {
                    let keep = b.kind == Kind::Castle;
                    let r = if keep {
                        if town.keep { 14. } else { 10. }
                    } else {
                        9.5
                    };
                    if let Some(e) = snapshot
                        .iter()
                        .filter(|s| s.side != side && s.hp > 0 && distance(b.at, s.at) < r)
                        .min_by_key(|s| (distance(b.at, s.at) * 100.) as u32)
                    {
                        hits.push(Strike {
                            from: b.at,
                            to: e.at,
                            at: tick,
                            ranged: true,
                            side,
                            hit: Target::Squad { id: e.id },
                            damage: if keep && town.keep { 20 } else { 11 },
                        });
                    }
                }
            }
        }
        self.strikes.retain(|s| tick.saturating_sub(s.at) < 10);
        for h in hits {
            let enemy = 1 - h.side;
            let town = &mut self.towns[enemy];
            match h.hit {
                Target::Castle => town.castle = town.castle.saturating_sub(h.damage),
                Target::Squad { id } => {
                    if let Some(u) = self.squads.iter_mut().find(|q| q.id == id && q.hp > 0) {
                        u.suffer(&h, g);
                        if u.hp == 0 {
                            u.path.clear();
                            u.target = None;
                            if self.mode == Mode::Duel || enemy == 0 {
                                u.wounded = if town.infirmary { 320 } else { 620 };
                            }
                        }
                    }
                }
                Target::Wall { id } => {
                    if let Some(w) = town.walls.iter_mut().find(|w| w.id == id) {
                        w.hp = w.hp.saturating_sub(h.damage);
                    }
                }
                Target::Tower { site } => {
                    if let Some(b) = town.buildings[site].as_mut() {
                        b.hp = b.hp.saturating_sub(h.damage);
                        if b.hp == 0 {
                            town.buildings[site] = None;
                        }
                    }
                }
            }
            self.strikes.push(h);
        }
        for town in &mut self.towns {
            town.walls.retain(|w| w.hp > 0);
        }
        self.squads.retain(|s| s.hp > 0 || s.wounded > 0);
    }
}
