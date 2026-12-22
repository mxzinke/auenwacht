//! Orders act on companies. Hit points stand for three people, with armour and
//! weapons tracked per company. Hits are collected before damage is applied so
//! neither player gains a first-strike advantage from their array position.
use crate::{
    Game,
    navigation::{Grid, Travel},
    rules::*,
    terrain::*,
    town::Town,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Waypoint {
    pub at: Point,
    pub way: Vec<Point>,
    pub target: Option<Target>,
}
const MAX_WAYPOINTS: usize = 6;
/// A company needs six uninterrupted metres of open ground to couch its lances.
const CHARGE: u16 = 600;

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
    /// Later legs carry a preview for the map. Route each one anew
    /// at departure to account for gates, walls and moving targets.
    #[serde(default)]
    pub trail: Vec<Waypoint>,
    pub target: Option<Target>,
    pub cooldown: u32,
    pub wounded: u32,
    pub last: u32,
    /// Guarding companies may leave their post for a nearby enemy. An
    /// explicit hold order pins them to the spot until the next order.
    #[serde(default)]
    pub holding: bool,
    #[serde(default)]
    pub post: Option<Point>,
    #[serde(default)]
    pub garrison: bool,
    /// Reserved site, then the last position on the ground after ascending.
    #[serde(default)]
    pub station: Option<usize>,
    #[serde(default)]
    pub entrance: Option<Point>,
    #[serde(default)]
    pub reforming: u32,
    #[serde(default)]
    pub charge: u16,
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
            trail: vec![],
            target: None,
            cooldown: 0,
            wounded: 0,
            last: 0,
            holding: false,
            post: None,
            garrison: false,
            station: None,
            entrance: None,
            reforming: 0,
            charge: 0,
        }
    }

    pub(crate) fn valid_trail(&self, g: &Ground) -> bool {
        self.charge <= CHARGE
            && (self.charge == 0 || (self.kind == Job::Rider && self.formation == Formation::Wedge))
            && self.trail.len() <= MAX_WAYPOINTS
            && (self.trail.is_empty()
                || (self.hp != 0
                    && !self.holding
                    && self.target.is_none()
                    && self.station.is_none()
                    && self.post.is_none()))
            && self.trail.iter().enumerate().all(|(i, leg)| {
                g.index(leg.at).is_some()
                    && leg.way.len() <= g.cm.len()
                    && leg.way.iter().all(|p| g.index(*p).is_some())
                    && (leg.target.is_none() || i + 1 == self.trail.len())
            })
    }

    pub(crate) fn can_equip(&self, job: Job) -> bool {
        match job {
            Job::Shield => !self.shield,
            Job::Mail => !self.mail,
            _ => false,
        }
    }

    pub fn strength(&self) -> u32 {
        self.hp
            .div_ceil(if self.kind == Job::Ram { 50 } else { 40 })
    }

    fn speed(&self, g: &Ground, towns: &[Town]) -> f32 {
        let v = match self.formation {
            Formation::Shield => 0.112,
            Formation::Line => 0.145,
            Formation::Wedge => 0.19,
        };
        let paved = towns.iter().any(|town| {
            town.paving.iter().any(|road| {
                road.windows(2)
                    .any(|p| segment_dist(self.at, p[0], p[1]) < 0.77)
            })
        });
        let cover = if paved {
            1.4
        } else if g.zone(self.at) == WOODS {
            0.64
        } else if g.index(self.at).is_some_and(|i| g.roads[i]) {
            1.16
        } else {
            1.
        };
        let turning = if self.reforming > 0 { 0.38 } else { 1. };
        let weight = if self.kind == Job::Ram {
            0.58
        } else if self.mail {
            0.88
        } else {
            1.
        };
        let mount = if self.kind != Job::Rider {
            1.
        } else if g.zone(self.at) == WOODS && !paved {
            0.8
        } else {
            1.65
        };
        v * weight * cover * turning * mount
    }

    fn strike(&self, t: Target, to: Point, tick: u32, town: &Town) -> Strike {
        let ram = self.kind == Job::Ram;
        let ranged = self.kind == Job::Bow;
        let base = match t {
            Target::Squad { .. } => {
                if ram {
                    4
                } else if ranged || self.kind == Job::Rider {
                    15
                } else {
                    16
                }
            }
            Target::Castle => {
                if ram {
                    48
                } else if ranged || self.kind == Job::Rider {
                    2
                } else {
                    4
                }
            }
            _ => {
                if ram {
                    46
                } else if ranged || self.kind == Job::Rider {
                    3
                } else {
                    9
                }
            }
        };
        let damage = (base * (self.strength() + 2) / 5).max(1);
        let damage = if self.formation == Formation::Wedge && !ranged {
            damage * 5 / 4
        } else if self.formation == Formation::Shield {
            damage * 3 / 4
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

    /// Read both formations from the same instant, independently of turn
    /// order. A formed spear wall stops a charge and turns its force back.
    fn impact(&self, hit: &mut Strike, victim: &Squad, g: &Ground) -> Option<Strike> {
        if self.kind != Job::Rider || self.charge < CHARGE || g.zone(victim.at) == WOODS {
            return None;
        }
        if victim.kind == Job::Spear
            && victim.formation == Formation::Shield
            && victim.reforming == 0
        {
            hit.damage = (hit.damage / 2).max(1);
            return Some(Strike {
                from: victim.at,
                to: self.at,
                at: hit.at,
                ranged: false,
                side: victim.side,
                hit: Target::Squad { id: self.id },
                damage: 6 + 5 * victim.strength(),
            });
        }
        hit.damage *= 2;
        None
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
        self.hp = self
            .hp
            .saturating_sub(d.max(if hit.ranged { 4 } else { 2 }));
    }

    fn walk(&mut self, ground: &Ground, towns: &[Town]) {
        if let Some(&next) = self.path.first() {
            let step = self.speed(ground, towns);
            let d = distance(self.at, next);
            let start = self.at;
            let old = self.facing;
            if d > 0.01 {
                self.facing = [(next[0] - self.at[0]) / d, (next[1] - self.at[1]) / d];
            }
            if d <= step {
                self.at = next;
                self.path.remove(0);
            } else {
                self.at = lerp(self.at, next, step / d);
            }
            if self.kind == Job::Rider
                && self.formation == Formation::Wedge
                && self.reforming == 0
                && ground.zone(start) != WOODS
                && ground.zone(self.at) != WOODS
            {
                if old[0] * self.facing[0] + old[1] * self.facing[1] < 0.5 {
                    self.charge = 0;
                }
                self.charge = (self.charge + (d.min(step) * 100.).round() as u16).min(CHARGE);
            } else {
                self.charge = 0;
            }
        } else {
            self.charge = 0;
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
        Target::Castle if (town.march || town.castle > 0) && !town.buildings.is_empty() => {
            Some(gate(enemy))
        }
        Target::Wall { id } => town
            .walls
            .iter()
            .find(|w| w.id == id)
            .map(|w| lerp(w.a, w.b, 0.5)),
        Target::Workshop { site } => town
            .buildings
            .get(site)?
            .as_ref()
            .filter(|b| b.built() && b.kind.plan().output.is_some() && b.disruption == 0)
            .map(|b| b.at),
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
        .ok_or("Das Ziel ist abgeschnitten. Öffnet einen Weg.")?;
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

    /// Name the recipient of an unclaimed piece first. Reserving work
    /// already on the anvil never charges for the same piece twice.
    pub(crate) fn equip(&mut self, side: usize, id: u32, job: Job) -> Result<(), String> {
        if !self
            .squads
            .iter()
            .any(|u| u.id == id && u.side == side && u.can_equip(job))
        {
            return Err("Diese Ausrüstung passt hier nicht oder ist bereits vorhanden.".into());
        }
        let (army, shields, mail) = self.army(side);
        let t = &mut self.towns[side];
        if t.queue
            .iter()
            .any(|q| q.job == job && q.recipient == Some(id))
        {
            return Err("Der Schmied kennt diesen Auftrag schon.".into());
        }
        if let Some(q) = t
            .queue
            .iter_mut()
            .find(|q| q.job == job && q.recipient.is_none())
        {
            q.recipient = Some(id);
        } else {
            t.order(job, army, shields, mail)?;
            t.queue.last_mut().unwrap().recipient = Some(id);
        }
        Ok(())
    }
    pub fn muster(&mut self, side: usize, job: Job) {
        self.muster_for(side, job, None);
    }
    pub(crate) fn muster_for(&mut self, side: usize, job: Job, recipient: Option<u32>) {
        let town = &mut self.towns[side];
        match job {
            Job::Spear | Job::Bow | Job::Ram | Job::Rider => {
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
                    .filter(|s| {
                        s.side == side && s.can_equip(job) && recipient.is_none_or(|id| id == s.id)
                    })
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
                town.castle += KEEP_GAIN;
            }
            Job::Repair => town.castle = (town.castle + 90).min(town.max_hp()),
        }
    }

    fn selected(&self, side: usize, ids: &[u32]) -> Result<Vec<usize>, String> {
        if ids.is_empty() || ids.len() > MAX_ARMY {
            return Err("Wählt zuerst eine Schar.".into());
        }
        let mut indices = vec![];
        for id in ids {
            let i = self
                .squads
                .iter()
                .position(|u| u.side == side && u.id == *id && u.hp > 0)
                .ok_or("Dieser Trupp kann nicht ausrücken.")?;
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
                if f != u.formation {
                    u.charge = 0;
                    u.formation = f;
                    u.reforming = 18;
                    u.cooldown = u.cooldown.max(u.reforming);
                }
            } else {
                u.path.clear();
                u.trail.clear();
                u.target = None;
                if u.entrance.is_none() {
                    u.station = None;
                }
                u.charge = 0;
                u.holding = true;
                u.post = None;
            }
        }
        Ok(())
    }

    pub fn guard(&mut self, side: usize, ids: &[u32]) -> Result<(), String> {
        self.hold(side, ids, None)?;
        for i in self.selected(side, ids)? {
            self.squads[i].holding = false;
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
        self.plot(side, ids, at, target, false)
    }

    pub(crate) fn plot(
        &mut self,
        side: usize,
        ids: &[u32],
        at: Point,
        target: Option<Target>,
        extend: bool,
    ) -> Result<(), String> {
        let enemy = 1 - side;
        let target = target.map(|t| crate::watch::defended(t, enemy, &self.squads));
        let to = match target {
            None => at,
            Some(t) => destination(t, enemy, &self.squads, &self.towns[enemy])
                .ok_or("Ziel nicht gefunden.")?,
        };
        if ground(self.land).index(to).is_none() {
            return Err("Außerhalb der Karte.".into());
        }
        if self.mode.two_towns() && self.tick < self.truce && mirror(to, side)[0] > 13. {
            return Err("Der Burgfrieden verbietet den Grenzübertritt.".into());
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
                [to[0], to[1] + if side == 0 { v } else { -v }]
            };
            let nav = if u.kind == Job::Ram {
                siege.get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::Siege))
            } else {
                &grid
            };
            if extend
                && (u.target.is_some() || u.trail.last().is_some_and(|leg| leg.target.is_some()))
            {
                return Err("Der Angriff bildet den Abschluss des Marschs.".into());
            }
            if extend && u.trail.len() >= MAX_WAYPOINTS {
                return Err("Der Hauptmann behält höchstens sechs weitere Ziele im Sinn.".into());
            }
            let append = extend
                && u.station.is_none()
                && u.post.is_none()
                && (!u.path.is_empty() || !u.trail.is_empty());
            let start = if append {
                u.trail
                    .last()
                    .map(|leg| leg.at)
                    .or_else(|| u.path.last().copied())
                    .unwrap_or(u.at)
            } else {
                u.entrance.unwrap_or(u.at)
            };
            let route = path(nav, start, dst).or_else(|_| path(nav, start, to))?;
            orders.push((i, route, append));
        }
        // Commit only after every selected company has a possible route.
        for (i, p, append) in orders {
            let unit = &mut self.squads[i];
            if append {
                unit.trail.push(Waypoint {
                    at: p.last().copied().unwrap_or(to),
                    way: p,
                    target,
                });
                continue;
            }
            unit.descend();
            unit.trail.clear();
            unit.path = p;
            unit.target = target;
            unit.post = None;
            unit.holding = false;
        }
        Ok(())
    }

    pub fn reroute(&mut self) {
        let g = ground(self.land);
        for side in 0..2 {
            let mut grid = None;
            let mut siege = None;
            for u in self
                .squads
                .iter_mut()
                .filter(|u| u.side == side && !u.path.is_empty())
            {
                let end = *u.path.last().unwrap();
                let nav = if u.kind == Job::Ram {
                    siege.get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::Siege))
                } else {
                    grid.get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::March))
                };
                u.path = path(nav, u.at, end).unwrap_or_default();
                if let Some(mut from) = u.path.last().copied() {
                    for leg in &mut u.trail {
                        leg.way = path(nav, from, leg.at).unwrap_or_default();
                        let Some(&next) = leg.way.last() else {
                            break;
                        };
                        from = next;
                    }
                } else {
                    u.trail.clear();
                }
                if u.station.is_some() && (u.path.is_empty() || !u.valid_station(&self.towns[side]))
                {
                    u.station = None;
                    u.path.clear();
                }
            }
        }
    }

    fn next_waypoints(&mut self) {
        for i in 0..self.squads.len() {
            let unit = &mut self.squads[i];
            if unit.trail.is_empty() || !unit.path.is_empty() || unit.hp == 0 {
                continue;
            }
            let (side, id) = (unit.side, unit.id);
            let mut trail = std::mem::take(&mut unit.trail);
            let leg = trail.remove(0);
            if self.march(side, &[id], leg.at, leg.target).is_ok() {
                self.squads[i].trail = trail;
            } else {
                self.note(
                    side,
                    format!("Trupp {id} hält an. Das nächste Ziel ist nicht mehr erreichbar."),
                    "warning",
                );
            }
        }
    }

    pub fn battle(&mut self) {
        self.next_waypoints();
        let g = ground(self.land);
        let tick = self.tick;
        let mut hits = vec![];
        let snapshot = self.squads.clone();
        let mut grids: [Option<Grid>; 2] = [None, None];
        let mut rations = [0u32; 2];
        let mut raids = vec![];
        let peace = self.mode.two_towns() && self.tick < self.truce;
        for u in &mut self.squads {
            let side = u.side;
            let enemy = 1 - side;
            let town = &self.towns[side];
            let foe = &self.towns[enemy];
            if u.hp == 0 {
                if u.wounded > 0 {
                    u.wounded -= 1;
                    if u.wounded == 0 {
                        let ready = town.stock[BREAD] >= rations[side] + 2;
                        if ready {
                            rations[side] += 2;
                        }
                        let max = if u.kind == Job::Ram { 150 } else { 120 };
                        u.hp = if !ready {
                            max / 3
                        } else if town.infirmary {
                            max
                        } else {
                            max * 2 / 3
                        };
                        u.at = gate(side);
                        u.post = None;
                        u.holding = false;
                    }
                }
                continue;
            }
            u.cooldown = u.cooldown.saturating_sub(1);
            u.reforming = u.reforming.saturating_sub(1);
            let bow = u.kind == Job::Bow;
            if let Some(t) = u.target {
                let next = crate::watch::defended(t, enemy, &snapshot);
                if next != t {
                    u.target = Some(next);
                    if let Some(end) = destination(next, enemy, &snapshot, foe) {
                        let grid = grids[side]
                            .get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::March));
                        u.path = path(grid, u.at, end).unwrap_or_default();
                    }
                }
            }
            let mut tgt = u
                .target
                .and_then(|t| destination(t, enemy, &snapshot, foe).map(|p| (t, p)));
            if tgt.is_none() && u.target.is_some() {
                u.target = None;
                u.path.clear();
            }
            let nearest = snapshot
                .iter()
                .filter(|v| v.side == enemy && v.hp > 0 && v.entrance.is_none())
                .min_by_key(|s| (distance(s.at, u.at) * 100.) as u32);
            let range = |at: Point| {
                if bow {
                    let hill = (g.level(u.at) - g.level(at)) as f32 / 100.;
                    let cover = if g.zone(at) == WOODS { 1.4 } else { 0. };
                    8.0 + hill.clamp(-1.5, 2.) - cover + if u.entrance.is_some() { 3. } else { 0. }
                } else {
                    1.85
                }
            };
            // An uncommitted spear company intercepts enemies within a
            // six-metre radius. Its original post bounds the pursuit.
            let guarding = u.target.is_none()
                && !u.holding
                && u.kind == Job::Spear
                && (u.path.is_empty() || u.post.is_some());
            if !peace && guarding {
                let post = u.post.unwrap_or(u.at);
                let visitor = snapshot
                    .iter()
                    .filter(|v| {
                        v.side == enemy
                            && v.hp > 0
                            && v.entrance.is_none()
                            && distance(post, v.at) <= 6.5
                    })
                    .min_by_key(|v| (distance(u.at, v.at) * 100.) as u32);
                if let Some(v) = visitor {
                    u.post = Some(post);
                    tgt = Some((Target::Squad { id: v.id }, v.at));
                } else if u.post.is_some() {
                    if distance(u.at, post) <= 0.8 {
                        u.post = None;
                        u.path.clear();
                    } else if u.path.is_empty() || tick.is_multiple_of(10) {
                        let grid = grids[side]
                            .get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::March));
                        u.path = path(grid, u.at, post).unwrap_or_default();
                    }
                }
            }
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
            if u.target.is_none()
                && !guarding
                && !u.path.is_empty()
                && (side == 0 || self.mode.two_towns())
            {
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
                        + if matches!(
                            t,
                            Target::Wall { .. } | Target::Tower { .. } | Target::Workshop { .. }
                        ) {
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
                        let mut hit = u.strike(t, p, tick, town);
                        if u.charge >= CHARGE
                            && let Target::Squad { id } = t
                            && let Some(v) = snapshot.iter().find(|v| v.id == id)
                            && let Some(counter) = u.impact(&mut hit, v, g)
                        {
                            hits.push(counter);
                        }
                        hits.push(hit);
                        u.last = tick;
                        u.cooldown = if bow {
                            24
                        } else if u.kind == Job::Ram {
                            32
                        } else {
                            16
                        };
                    }
                    u.charge = 0;
                    continue;
                } else if matches!(t, Target::Squad { .. })
                    && (u.path.is_empty() || tick.is_multiple_of(10))
                {
                    let grid = grids[side]
                        .get_or_insert_with(|| Grid::new(g, &self.towns, side, Travel::March));
                    u.path = path(grid, u.at, p).unwrap_or_default();
                }
            }
            u.walk(g, &self.towns);
            if u.target.is_none()
                && u.path.is_empty()
                && tick.is_multiple_of(20)
                && (distance(u.at, gate(side)) < 9.0
                    || town.march
                        && town.buildings.iter().flatten().any(|b| {
                            b.built() && b.kind == Kind::Castle && distance(u.at, b.at) < 10.
                        }))
                && town.stock[BREAD] > 0
            {
                u.hp = (u.hp + if town.infirmary { 7 } else { 3 }).min(if u.kind == Job::Ram {
                    150
                } else {
                    120
                });
            }
        }
        for (t, n) in self.towns.iter_mut().zip(rations) {
            t.stock[BREAD] -= n;
            t.spent[BREAD] += n;
        }
        if !peace && tick.is_multiple_of(25) {
            for side in 0..2 {
                let town = &self.towns[side];
                for b in town
                    .buildings
                    .iter()
                    .flatten()
                    .filter(|b| matches!(b.kind, Kind::Tower | Kind::Castle) && b.built())
                {
                    let keep = b.kind == Kind::Castle;
                    let r = if keep {
                        if town.march {
                            8. + f32::from(b.rank) * 2. + if town.keep { 2. } else { 0. }
                        } else if town.keep {
                            14.
                        } else {
                            10.
                        }
                    } else {
                        9.5
                    };
                    if let Some(e) = snapshot
                        .iter()
                        .filter(|s| {
                            s.side != side
                                && s.hp > 0
                                && s.entrance.is_none()
                                && distance(b.at, s.at) < r
                        })
                        .min_by_key(|s| {
                            (
                                town.march && s.kind != Job::Ram,
                                (distance(b.at, s.at) * 100.) as u32,
                            )
                        })
                    {
                        hits.push(Strike {
                            from: b.at,
                            to: e.at,
                            at: tick,
                            ranged: true,
                            side,
                            hit: Target::Squad { id: e.id },
                            damage: if keep && town.march {
                                10 + u32::from(b.rank) * 4 + if town.keep { 4 } else { 0 }
                            } else if keep && town.keep {
                                22
                            } else if keep {
                                14
                            } else if town.march {
                                18
                            } else {
                                11
                            },
                        });
                    }
                }
            }
        }
        if let Some(r) = &self.realm {
            r.village_watch(self, &mut hits);
        }
        self.strikes.retain(|s| tick.saturating_sub(s.at) < 10);
        for mut h in hits {
            let enemy = 1 - h.side;
            if enemy == 0
                && matches!(
                    h.hit,
                    Target::Castle | Target::Tower { .. } | Target::Wall { .. }
                )
                && self.realm.as_ref().is_some_and(|r| r.guilds.stone(tick))
            {
                h.damage = (h.damage * 3).div_ceil(4);
            }
            let town = &mut self.towns[enemy];
            match h.hit {
                Target::Castle => {
                    town.castle = town.castle.saturating_sub(h.damage);
                    town.under_fire = 10 * HZ;
                }
                Target::Workshop { site } => {
                    if let Some(b) = town.buildings[site].as_mut()
                        && b.disruption == 0
                        && let Some(good) = b.kind.plan().output
                    {
                        b.hp = b.hp.saturating_sub(h.damage);
                        if b.hp == 0 {
                            b.disruption = 45 * HZ;
                            b.hp = 120;
                            let loot = town.stock[good].min(6);
                            town.stock[good] -= loot;
                            raids.push((h.side, good, loot, b.kind));
                        }
                    }
                }
                Target::Squad { id } => {
                    if let Some(u) = self.squads.iter_mut().find(|q| q.id == id && q.hp > 0) {
                        u.suffer(&h, g);
                        if u.hp == 0 {
                            u.charge = 0;
                            u.path.clear();
                            u.trail.clear();
                            u.target = None;
                            if self.mode.two_towns() || enemy == 0 {
                                u.wounded = if town.infirmary { 320 } else { 620 };
                            }
                        }
                    }
                }
                Target::Wall { id } => {
                    if let Some(w) = town.walls.iter_mut().find(|w| w.id == id) {
                        w.hp = w.hp.saturating_sub(h.damage);
                        w.quiet_after = tick + 10 * HZ;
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
        for (side, good, n, kind) in raids {
            let t = &mut self.towns[side];
            t.stock[good] = (t.stock[good] + n).min(LIMIT);
            self.note(
                1 - side,
                format!(
                    "{} überfallen · Betrieb ruht 45 Sekunden.",
                    kind.plan().name
                ),
                "warning",
            );
            self.note(
                side,
                format!(
                    "{} gestört · {} {} erbeutet.",
                    kind.plan().name,
                    n,
                    GOODS[good]
                ),
                "ready",
            );
        }
        if let Some(r) = &mut self.realm {
            for w in self.towns[0].walls.iter().filter(|w| w.hp == 0) {
                r.steward.breached(w.a, w.b, w.kind);
            }
        }
        for town in &mut self.towns {
            town.walls.retain(|w| w.hp > 0);
        }
        self.squads.retain(|s| s.hp > 0 || s.wounded > 0);
    }
}

#[cfg(test)]
mod horse_tests {
    use super::*;
    #[test]
    fn a_charge_needs_open_ground_and_a_formed_wedge() {
        let g = ground(Landscape::March);
        let mut u = Squad::spawn(1, 0, Job::Rider, gate(0));
        let foot = Squad::spawn(2, 0, Job::Spear, u.at);
        assert!(u.speed(g, &[]) > 1.6 * foot.speed(g, &[]));
        u.at = g.point(g.biome.iter().position(|&b| b == WOODS).unwrap());
        let woodsman = Squad::spawn(2, 0, Job::Spear, u.at);
        assert!(u.speed(g, &[]) < woodsman.speed(g, &[]));
        u.formation = Formation::Wedge;
        u.charge = CHARGE;
        u.path.push([u.at[0] + 1., u.at[1]]);
        u.walk(g, &[]);
        assert_eq!(u.charge, 0);
        let x = (-7..6)
            .find(|&x| (x..=x + 8).all(|a| g.zone([a as f32, -4.]) == 0))
            .unwrap_or(-5) as f32;
        u.at = [x, -4.];
        u.path = vec![[x + 9., -4.]];
        u.formation = Formation::Wedge;
        for _ in 0..10 {
            u.walk(g, &[]);
        }
        assert!((200..CHARGE).contains(&u.charge));
        for _ in 0..11 {
            u.walk(g, &[]);
        }
        assert_eq!(u.charge, CHARGE);
        u.path = vec![[x, -4.]];
        u.walk(g, &[]);
        assert!(u.charge < 50);
        u.path.clear();
        u.walk(g, &[]);
        assert_eq!(u.charge, 0);
    }
    #[test]
    fn the_wall_of_spears_turns_the_first_blow_and_the_line_does_not() {
        let mut g = Game::duel_with(Landscape::Forst, 0, false);
        g.tick = 1;
        let mut u = Squad::spawn(1, 0, Job::Rider, [15., 2.]);
        u.charge = CHARGE;
        u.formation = Formation::Wedge;
        let mut foot = Squad::spawn(2, 1, Job::Spear, [16., 2.]);
        foot.holding = true;
        g.squads = vec![u, foot];
        let mut braced = g.clone();
        braced.squads[1].formation = Formation::Shield;
        let mut forming = braced.clone();
        forming.squads[1].reforming = 3;
        for game in [&mut g, &mut braced, &mut forming] {
            game.battle();
            assert_eq!(game.squads[0].charge, 0);
        }
        assert_eq!(g.squads[1].hp, 84);
        assert!(braced.squads[1].hp > 110);
        assert!(braced.squads[0].hp < g.squads[0].hp);
        assert!(forming.squads[1].hp < braced.squads[1].hp);
        assert_eq!(braced.strikes.len(), 3);
    }
}
