//! The steward carries out the routine of the house. He only ever uses the
//! same marches, payments and masons as the player, and a company under the
//! player's own orders is none of his business. With all three duties off
//! he does nothing at all.
use super::errands::Delay;
use super::*;

/// After a personal order a company answers to nobody else for a while.
const OWN_ORDERS: u32 = 120 * HZ;
/// A fare chosen by the player stands for a full season.
const OWN_FARE: u32 = YEAR / 4;
const PATIENCE: u32 = 200 * HZ;
/// Between two letters the household looks after itself.
const PAUSE: u32 = 75 * HZ;
const FIT: u32 = 60;
const HOME: f32 = 15.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Duty {
    Guard,
    Court,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Errantry {
    Raid,
    Road,
    Escort,
    /// Out to surprise the supplies of an enemy.
    Train,
    Return,
}

/// A company sent out by the steward, and the place it will return to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sortie {
    pub squad: u32,
    pub post: Point,
    pub cause: Errantry,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Breach {
    pub a: Point,
    pub b: Point,
    pub kind: Fort,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Steward {
    pub guard: bool,
    pub court: bool,
    pub table: bool,
    pub sorties: Vec<Sortie>,
    /// Companies under personal orders and the end of that privilege.
    pub reserved: Vec<(u32, u32)>,
    pub breaches: Vec<Breach>,
    pub mended: u32,
    pub errand: Option<u32>,
    pub since: u32,
    pub fare_until: u32,
    /// He mentions a missing home for the watch once a year.
    pub asked: u32,
    /// Bought (positive) and sold goods since the last quarterly account.
    pub ledger: [i32; WARES],
}

impl Default for Steward {
    fn default() -> Self {
        Self {
            guard: true,
            court: true,
            table: true,
            sorties: vec![],
            reserved: vec![],
            breaches: vec![],
            mended: 0,
            errand: None,
            since: 0,
            fare_until: 0,
            asked: 0,
            ledger: [0; WARES],
        }
    }
}

const COUNT: [&str; 11] = [
    "keinen", "einen", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn",
];
fn troops(n: usize) -> String {
    format!(
        "{} Trupp{}",
        COUNT[n.min(10)],
        if n == 1 { "" } else { "s" }
    )
}

/// Orders of the steward use the ordinary commands, but he sums up the
/// outcome himself instead of repeating every single receipt.
fn quietly<T>(game: &mut Game, f: impl FnOnce(&mut Game) -> T) -> T {
    let log = std::mem::take(&mut game.log);
    let out = f(game);
    game.log = log;
    out
}

/// Where the watch gathers before the gate.
fn rally() -> Point {
    [gate(0)[0] + 0.6, gate(0)[1] + 1.6]
}

fn worth(u: &Squad) -> f32 {
    let arm = match u.kind {
        Job::Bow => 0.95,
        Job::Rider | Job::Halberd => 1.15,
        Job::Sword | Job::Crossbow => 1.25,
        _ => 1.,
    };
    u.hp as f32 / 120.
        * arm
        * (1. + if u.shield { 0.2 } else { 0. } + if u.mail { 0.25 } else { 0. })
}

impl Steward {
    pub(super) fn valid(&self, g: &Ground, tick: u32) -> bool {
        let inside = |p: Point| g.index(p).is_some();
        self.sorties.len() <= MAX_ARMY
            && self.sorties.iter().all(|s| inside(s.post))
            && self.reserved.len() <= 64
            && self.reserved.iter().all(|r| r.1 <= tick + OWN_ORDERS)
            && self.breaches.len() <= 160
            && self.breaches.iter().all(|w| inside(w.a) && inside(w.b))
            && self.mended <= 10_000
            && self.since <= tick
            && self.fare_until <= tick + OWN_FARE
            && self.asked <= tick + YEAR
            && self.ledger.iter().all(|n| n.abs() < 1_000_000)
    }
    pub(super) fn assign(&mut self, duty: Duty, on: bool) {
        match duty {
            Duty::Guard => {
                self.guard = on;
                self.breaches.clear();
                self.mended = 0;
            }
            Duty::Court => self.court = on,
            Duty::Table => {
                self.table = on;
                self.ledger = [0; WARES];
            }
        }
        // Whoever is out on a duty just ended stays where the player sees it.
        let (guard, court) = (self.guard, self.court);
        self.sorties.retain(|s| match s.cause {
            Errantry::Raid | Errantry::Road => guard,
            Errantry::Escort => court,
            Errantry::Train => true,
            Errantry::Return => guard || court,
        });
    }
    /// The player took these companies in hand.
    pub(crate) fn release(&mut self, ids: &[u32], tick: u32) {
        self.sorties.retain(|s| !ids.contains(&s.squad));
        self.reserved.retain(|r| !ids.contains(&r.0) && r.1 > tick);
        for &id in ids.iter().take(MAX_ARMY) {
            self.reserved.push((id, tick + OWN_ORDERS));
        }
    }
    /// Under orders of the player, or out on one of his own errands.
    pub(super) fn taken(&self, id: u32, tick: u32) -> bool {
        self.reserved.iter().any(|r| r.0 == id && r.1 > tick)
            || self.sorties.iter().any(|s| s.squad == id)
    }
    pub(super) fn own_fare(&mut self, tick: u32) {
        self.fare_until = tick + OWN_FARE;
    }
    /// Remember what stood here before the rams came.
    pub(crate) fn breached(&mut self, a: Point, b: Point, kind: Fort) {
        if self.guard && self.breaches.len() < 160 {
            self.breaches.push(Breach { a, b, kind });
        }
    }
    pub(super) fn relief(&self) -> usize {
        self.sorties
            .iter()
            .filter(|s| s.cause == Errantry::Raid)
            .count()
    }
    pub(super) fn escorts(&self) -> bool {
        self.sorties.iter().any(|s| s.cause == Errantry::Escort)
    }
    /// One line about the outcome of a raid, for the chronicle.
    pub(super) fn verdict(
        &self,
        name: &str,
        won: bool,
        home: bool,
        spoils: &str,
    ) -> Option<String> {
        if !self.guard {
            return None;
        }
        let n = self.relief();
        let led = troops(n);
        Some(match (won, home) {
            (true, false) if n > 0 => format!(
                "{name} ist gerettet. Der Vogt führte {led} ins Feld und bringt {spoils} heim."
            ),
            (true, true) if n > 0 => format!(
                "{name} hat standgehalten. Der Vogt stellte {led} ans Tor und nahm den Räubern {spoils} ab."
            ),
            (true, _) => format!("{name} ist gerettet. Der Vogt sammelt {spoils} vom Feld."),
            (false, _) if n > 0 => format!(
                "{name} wurde geplündert. Der Vogt hatte {led} gegen die Räuber geführt. Eine Lieferung hilft dem Ort wieder auf die Beine."
            ),
            _ => format!(
                "{name} wurde geplündert. Dem Vogt fehlten freie Wachen. Eine Lieferung hilft dem Ort wieder auf die Beine."
            ),
        })
    }
}

impl Realm {
    /// Fit companies the steward may command, the nearest first.
    fn on_call(&self, game: &Game, to: Point, escorts: bool) -> Vec<u32> {
        let s = &self.steward;
        // Told to hold the gate, he fetches everyone, wherever they stand.
        let every = to == rally()
            && self
                .feuds
                .current
                .as_ref()
                .is_some_and(|f| f.plan == Some(Tactic::Gate));
        let mut list: Vec<_> = game
            .squads
            .iter()
            .filter(|u| {
                let duty = s.sorties.iter().find(|o| o.squad == u.id).map(|o| o.cause);
                u.side == 0
                    && u.hp >= FIT
                    && !u.kind.engine()
                    && u.station.is_none()
                    && u.entrance.is_none()
                    && (every || !u.holding)
                    && u.target.is_none()
                    && !s.reserved.iter().any(|r| r.0 == u.id)
                    && match duty {
                        None => {
                            // Whoever keeps a distant post may be needed
                            // there. Only an alarm calls him away.
                            (escorts || self.at_home(game, u.at))
                                && (every || u.path.is_empty() && u.trail.is_empty())
                                && !self.wagons.iter().any(|w| w.guard == Some(u.id))
                        }
                        Some(Errantry::Return) => true,
                        Some(Errantry::Escort) => escorts,
                        Some(Errantry::Road | Errantry::Train) => every,
                        Some(Errantry::Raid) => false,
                    }
            })
            .collect();
        list.sort_by_key(|u| ((distance(u.at, to) * 10.) as u32, u.id));
        list.iter().map(|u| u.id).collect()
    }
    fn at_home(&self, game: &Game, at: Point) -> bool {
        let seats = game.towns[0].buildings.iter().flatten();
        seats
            .filter(|b| b.kind == Kind::Castle && b.built())
            .any(|b| distance(b.at, at) < HOME)
    }
    /// The keep always retains a fit company, unless the house has only one
    /// and the danger is somewhere else.
    fn keeps_watch(&self, game: &Game, leaving: &[u32]) -> bool {
        let fit = |u: &&Squad| u.side == 0 && u.hp >= FIT && !u.kind.engine();
        let near = |u: &&Squad| distance(u.at, gate(0)) < HOME && u.path.is_empty();
        let all = game.squads.iter().filter(fit).count();
        let from_home = game
            .squads
            .iter()
            .filter(fit)
            .filter(near)
            .any(|u| leaving.contains(&u.id));
        let stays = game
            .squads
            .iter()
            .filter(fit)
            .filter(near)
            .any(|u| !leaving.contains(&u.id));
        !from_home || stays || all == 1 && game.towns[0].castle > 0
    }
    /// Choose the smallest sufficient column from the companies on call.
    fn column(&self, game: &Game, to: Point, need: f32, had: f32, least: f32) -> Vec<u32> {
        let mut chosen = vec![];
        let mut force = had;
        for id in self.on_call(game, to, true) {
            if force >= need {
                break;
            }
            chosen.push(id);
            if !self.keeps_watch(game, &chosen) {
                chosen.pop();
                continue;
            }
            force += worth(game.squads.iter().find(|u| u.id == id).unwrap());
        }
        if force < least {
            chosen.clear();
        }
        chosen
    }
    fn dispatch(&mut self, game: &mut Game, ids: &[u32], to: Point, cause: Errantry) {
        for (i, &id) in ids.iter().enumerate() {
            let Some(at) = game.squads.iter().find(|u| u.id == id).map(|u| u.at) else {
                continue;
            };
            let spread = i.div_ceil(2) as f32 * if i % 2 == 1 { 1.8 } else { -1.8 };
            let beside = [to[0] + spread, to[1] + 0.4];
            if game.march(0, &[id], beside, None).is_err()
                && game.march(0, &[id], to, None).is_err()
            {
                continue;
            }
            for w in &mut self.wagons {
                if w.guard == Some(id) {
                    w.guard = None;
                }
            }
            if let Some(s) = self.steward.sorties.iter_mut().find(|s| s.squad == id) {
                s.cause = cause;
            } else {
                self.steward.sorties.push(Sortie {
                    squad: id,
                    post: at,
                    cause,
                });
            }
        }
    }
    fn force(&self, game: &Game, cause: Errantry) -> f32 {
        self.steward
            .sorties
            .iter()
            .filter(|s| s.cause == cause)
            .filter_map(|s| game.squads.iter().find(|u| u.id == s.squad))
            .map(worth)
            .sum()
    }

    pub(super) fn steward_step(&mut self, game: &mut Game) {
        let s = &mut self.steward;
        let sent = self.feuds.current.as_ref().and_then(|f| f.plan);
        if !(s.guard || s.court || s.table || sent.is_some()) {
            return;
        }
        s.reserved.retain(|r| r.1 > game.tick);
        s.sorties.retain(|o| {
            game.squads
                .iter()
                .any(|u| u.id == o.squad && u.side == 0 && u.hp > 0)
        });
        self.come_home(game);
        if self.steward.guard || sent.is_some() {
            self.raid_watch(game);
        }
        if sent == Some(Tactic::Train) {
            self.train_watch(game);
        }
        if self.steward.guard {
            self.road_watch(game);
            self.masonry(game);
            if game.tick.is_multiple_of(5 * HZ) {
                self.levy(game);
            }
        }
        if self.steward.court {
            self.errands(game);
        }
        if self.steward.table && game.tick.is_multiple_of(5 * HZ) {
            self.larder(game);
        }
    }

    fn come_home(&mut self, game: &mut Game) {
        let mut left = vec![];
        for mut o in std::mem::take(&mut self.steward.sorties) {
            let u = game.squads.iter().find(|u| u.id == o.squad).unwrap();
            let done = match o.cause {
                Errantry::Raid => self.attack.is_none() && self.siege(game.tick).is_none(),
                Errantry::Road => self.peril(game).is_none() && u.target.is_none(),
                Errantry::Train => self.plots.convoy.is_none() && u.target.is_none(),
                Errantry::Escort => !self.wagons.iter().any(|w| w.guard == Some(o.squad)),
                Errantry::Return => {
                    if u.path.is_empty() && u.target.is_none() && u.post.is_none() {
                        continue;
                    }
                    left.push(o);
                    continue;
                }
            };
            if done {
                if distance(u.at, o.post) < 1.5 && u.path.is_empty()
                    || game.march(0, &[o.squad], o.post, None).is_err()
                {
                    continue;
                }
                o.cause = Errantry::Return;
            }
            left.push(o);
        }
        self.steward.sorties = left;
    }

    /// No feud has been fought to its end yet.
    pub(super) fn green(&self) -> bool {
        self.feuds.foes.iter().all(|f| f.beaten == 0 && !f.smug)
    }
    /// Robbers are his business. A feud he leads only once, to show how it is
    /// done, for lords who want a leisurely game, or because he was told to.
    pub(super) fn leads(&self, calm: bool) -> bool {
        calm || self
            .feuds
            .current
            .as_ref()
            .is_some_and(|f| f.plan.is_some())
            || self.green()
    }
    fn raid_watch(&mut self, game: &mut Game) {
        let host = self.siege(game.tick).filter(|_| self.leads(game.calm));
        let raid = self.attack.clone().filter(|_| self.steward.guard);
        let Some(a) = raid.or(host) else {
            return;
        };
        let home = a.place.is_none();
        let raiders: Vec<_> = game
            .squads
            .iter()
            .filter(|u| u.hp > 0 && a.attackers.contains(&u.id))
            .map(|u| (u.id, u.at, worth(u)))
            .collect();
        let mut threat = if a.attackers.is_empty() {
            let hp = if game.wave == 1 {
                60
            } else {
                (80 + game.wave * 4).min(120)
            };
            f32::from(a.bands.max(1)) * hp as f32 / 120. + if game.wave >= 4 { 0.2 } else { 0. }
        } else {
            raiders.iter().map(|r| r.2).sum()
        };
        if let Some(i) = a.place
            && self.houses[PLACES[i].house].ally
            && self.visits[i].burnt <= game.tick
        {
            threat = (threat - 0.6).max(0.4);
        }
        let had = self.force(game, Errantry::Raid);
        let rally = if home { rally() } else { a.goal };
        // Everyone defends the keep. A village receives as many as it needs.
        let need = if home { f32::MAX } else { threat * 1.4 };
        if had < need {
            let ids = if home {
                self.on_call(game, rally, true)
            } else {
                self.column(game, rally, need, had, threat * 0.6)
            };
            self.dispatch(game, &ids, rally, Errantry::Raid);
        }
        if !game.tick.is_multiple_of(2 * HZ) {
            return;
        }
        let reach = if home { 11. } else { 17. };
        for o in self.steward.sorties.clone() {
            if o.cause != Errantry::Raid {
                continue;
            }
            let u = game.squads.iter().find(|u| u.id == o.squad).unwrap();
            if u.target.is_some() || !u.path.is_empty() {
                continue;
            }
            let foe = raiders
                .iter()
                .filter(|r| distance(r.1, rally) < reach)
                .min_by_key(|r| (distance(r.1, u.at) * 100.) as u32);
            if let Some(&(id, at, _)) = foe {
                let _ = game.march(0, &[o.squad], at, Some(Target::Squad { id }));
            } else if distance(u.at, rally) > 7. && u.post.is_none() {
                let _ = game.march(0, &[o.squad], rally, None);
            }
        }
    }

    /// Two guards, one wagon. He goes only with enough men to win, and never
    /// while robbers want the same companies.
    fn train_watch(&mut self, game: &mut Game) {
        if self.attack.is_some() || self.besieged() || !game.tick.is_multiple_of(HZ) {
            return;
        }
        let Some((at, guards)) = self.plots.convoy.as_ref().map(|c| (c.at, c.guards.clone()))
        else {
            return;
        };
        let foes: Vec<_> = game
            .squads
            .iter()
            .filter(|u| u.hp > 0 && guards.contains(&u.id))
            .map(|u| (u.id, u.at, worth(u)))
            .collect();
        let threat = foes.iter().map(|f| f.2).sum::<f32>().max(0.4);
        if self.force(game, Errantry::Train) == 0. {
            let ids = self.column(game, at, threat * 1.5, 0., threat);
            self.dispatch(game, &ids, at, Errantry::Train);
            return;
        }
        for o in self.steward.sorties.clone() {
            let u = game.squads.iter().find(|u| u.id == o.squad).unwrap();
            if o.cause != Errantry::Train || u.target.is_some() {
                continue;
            }
            let near = foes
                .iter()
                .min_by_key(|f| (distance(f.1, u.at) * 100.) as u32)
                .filter(|f| distance(f.1, u.at) < 9.);
            if let Some(&(id, p, _)) = near {
                let _ = game.march(0, &[o.squad], p, Some(Target::Squad { id }));
            } else if u.path.is_empty() && u.post.is_none() && distance(u.at, at) > 3. {
                let _ = game.march(0, &[o.squad], at, None);
            }
        }
    }

    /// A wagon or a party of pilgrims held up by outlaws.
    fn peril(&self, game: &Game) -> Option<Point> {
        let wagons = self
            .wagons
            .iter()
            .filter(|w| w.wait == Some(Delay::Danger))
            .map(|w| w.at);
        let people = self
            .parish
            .people
            .iter()
            .filter(|w| w.wait == Some(Delay::Danger))
            .map(|w| w.at);
        let wolves = || self.wild.trouble();
        self.plots.trouble(game).or_else(wolves).or_else(|| {
            wagons.chain(people).find(|&p| {
                game.squads
                    .iter()
                    .any(|u| u.side == 1 && u.hp > 0 && distance(u.at, p) < 9.)
            })
        })
    }
    fn road_watch(&mut self, game: &mut Game) {
        // The keep comes first. Outlaws on the road can wait for a siege.
        if self.besieged() {
            return;
        }
        let Some(at) = self.peril(game) else {
            return;
        };
        let foes: Vec<_> = game
            .squads
            .iter()
            .filter(|u| u.side == 1 && u.hp > 0 && distance(u.at, at) < 11.)
            .map(|u| (u.id, u.at, worth(u)))
            .collect();
        // A burning roof wants hands as well.
        let threat = foes.iter().map(|f| f.2).sum::<f32>().max(0.4);
        let beside: f32 = game
            .squads
            .iter()
            .filter(|u| u.side == 0 && u.hp > 0 && distance(u.at, at) < 7.)
            .map(worth)
            .sum();
        let had = self.force(game, Errantry::Road);
        if had == 0. && beside < threat * 1.2 {
            let ids = self.column(game, at, threat * 1.3, beside, threat * 0.8);
            self.dispatch(game, &ids, at, Errantry::Road);
        }
        if !game.tick.is_multiple_of(2 * HZ) {
            return;
        }
        for o in self.steward.sorties.clone() {
            let u = game.squads.iter().find(|u| u.id == o.squad).unwrap();
            if !matches!(o.cause, Errantry::Road | Errantry::Escort)
                || u.target.is_some()
                || distance(u.at, at) > 9.
            {
                continue;
            }
            if let Some(&(id, p, _)) = foes
                .iter()
                .min_by_key(|f| (distance(f.1, u.at) * 100.) as u32)
            {
                let _ = game.march(0, &[o.squad], p, Some(Target::Squad { id }));
            }
        }
    }

    /// One section at a time, never during a raid and never with the last
    /// timber of the house.
    fn masonry(&mut self, game: &mut Game) {
        if self.besieged()
            || game.towns[0].under_fire > 0
            || game.towns[0]
                .walls
                .iter()
                .any(|w| game.tick < w.quiet_after)
        {
            return;
        }
        let spare = |t: &Town, price: Goods| {
            (0..WARES)
                .all(|i| price[i] == 0 || t.stock[i] >= price[i] + basic([6, 5, 0, 0, 0, 0, 0])[i])
        };
        let t = &game.towns[0];
        if t.castle + 60 <= t.max_hp()
            && t.queue.len() < 3
            && !t.queue.iter().any(|q| q.job == Job::Repair)
            && spare(t, Job::Repair.order().price)
        {
            let _ = quietly(game, |g| {
                let (army, shields, mail) = g.army(0);
                g.towns[0].order(Job::Repair, army, shields, mail)
            });
        }
        if let Some(b) = self.steward.breaches.last().cloned() {
            let price = b.kind.price(distance(b.a, b.b));
            if !spare(&game.towns[0], price) {
                return;
            }
            self.steward.breaches.pop();
            // The player may have closed the gap or built on it already.
            if quietly(game, |g| g.fortify(0, b.a, b.b, b.kind)).is_ok() {
                self.steward.mended += 1;
                game.reconnect(0);
                game.reroute();
                for w in &mut self.wagons {
                    w.redraw = true;
                }
                if let Some(w) = &mut self.parish.people {
                    w.redraw = true;
                }
            }
        } else if let Some((id, kind)) = game.towns[0]
            .walls
            .iter()
            .find(|w| w.hp * 10 < w.max_hp() * 9)
            .map(|w| (w.id, w.kind))
        {
            if spare(&game.towns[0], crate::Work::Mend.price(kind))
                && quietly(game, |g| g.rework(0, id, crate::Work::Mend)).is_ok()
            {
                self.steward.mended += 1;
            }
        } else if self.steward.mended > 0 {
            let n = std::mem::take(&mut self.steward.mended);
            game.note(
                0,
                if n == 1 {
                    "Der Vogt hat die Lücke in der Mauer schließen lassen.".into()
                } else {
                    format!("Der Vogt hat {n} Abschnitte der Mauer herrichten lassen.")
                },
                "build",
            );
        }
    }

    /// Keep as many companies as the bands of these years call for, if a
    /// home stands empty and the stores are full. A bed always remains for
    /// the next workshop.
    fn levy(&mut self, game: &mut Game) {
        let t = &game.towns[0];
        if !t.queue.is_empty()
            || game.wave == 0
            || self.attack.is_some()
            || self.besieged()
            || self.besieged()
        {
            return;
        }
        let own = |j: Job| {
            let mut side = game.squads.iter().filter(|u| u.side == 0);
            side.by_ref().filter(|u| u.kind == j).count()
        };
        let (army, shields, mail) = game.army(0);
        let wanted = 2 + ((game.wave as usize + 1) / 4).min(2);
        let job = if army < wanted {
            if t.residents + 4 > t.homes {
                if game.wave > 1 && self.chapter > 3 && game.tick >= self.steward.asked {
                    self.steward.asked = game.tick + YEAR;
                    game.note(
                        0,
                        "Der Vogt will die Wache verstärken. Dafür braucht es ein weiteres Wohnhaus.",
                        "ready",
                    );
                }
                return;
            }
            if t.has(Kind::Smithy) && 2 * own(Job::Bow) < own(Job::Spear) {
                Job::Bow
            } else {
                Job::Spear
            }
        } else if shields < army {
            Job::Shield
        } else if mail < army && t.stock[IRON] >= 25 {
            Job::Mail
        } else {
            return;
        };
        let reserve = self.reserve(game);
        let price = job.order_in(true).price;
        if (0..WARES).all(|i| price[i] == 0 || t.stock[i] >= price[i] + reserve[i]) {
            let _ = game.towns[0].order(job, army, shields, mail);
        }
    }

    /// Stocks the steward never touches for a favour.
    fn reserve(&self, game: &Game) -> Goods {
        let t = &game.towns[0];
        let late = game.tick / (YEAR / 4) % 4 >= 2;
        basic([
            10 + if late { t.residents } else { 0 },
            8,
            3,
            2,
            self.meal(game) * if late { 4 } else { 3 },
            3,
            4 + self.wages(game),
        ])
    }
    pub(super) fn meal(&self, game: &Game) -> u32 {
        let people = game.towns[0].residents + game.army(0).0 as u32;
        people
            .div_ceil(if game.tick < YEAR / 4 {
                9
            } else {
                ration(game)
            })
            .max(1)
    }
    fn errands(&mut self, game: &mut Game) {
        if let Some(id) = self.steward.errand
            && !self.wagons.iter().any(|w| w.quest.id == id)
        {
            self.steward.errand = None;
            self.steward.since = game.tick;
        }
        if self.besieged() {
            return;
        }
        let waiting = self
            .wagons
            .iter()
            .find(|w| {
                matches!(w.quest.task, Errand::Watch | Errand::Escort)
                    && w.guard.is_none()
                    && w.wait == Some(Delay::Guard)
            })
            .map(|w| (w.quest.id, w.at));
        if let Some((id, at)) = waiting
            && self.attack.is_none()
            && let Some(squad) = self.companion(game, at)
            && let Some(post) = game.squads.iter().find(|u| u.id == squad).map(|u| u.at)
            && quietly(game, |g| self.escort(g, id, squad)).is_ok()
        {
            if let Some(o) = self.steward.sorties.iter_mut().find(|o| o.squad == squad) {
                o.cause = Errantry::Escort;
            } else {
                self.steward.sorties.push(Sortie {
                    squad,
                    post,
                    cause: Errantry::Escort,
                });
            }
        }
        if let Some(id) = self.steward.errand
            && game.tick > self.steward.since + PATIENCE
            && let Some(i) = self
                .wagons
                .iter()
                .find(|w| w.quest.id == id && w.wait.is_some())
                .map(|w| w.quest.place)
            && quietly(game, |g| self.recall(g, id)).is_ok()
        {
            self.steward.errand = None;
            self.steward.since = game.tick;
            game.note(
                0,
                format!(
                    "Der Vogt ruft die Leute aus {} zurück. Der Weg dorthin ist nicht sicher.",
                    PLACES[i].name
                ),
                "trade",
            );
        }
        // The first letters are for the player to read.
        if self.chapter < 4 && self.quests == 0
            || !self.wagons.is_empty()
            || self.attack.is_some()
            || game.tick < self.steward.since + PAUSE
            || !game.tick.is_multiple_of(5 * HZ)
        {
            return;
        }
        let reserve = self.reserve(game);
        let stock = game.towns[0].stock;
        let mut offers: Vec<_> = self
            .petitions
            .iter()
            .filter(|q| {
                (0..WARES).all(|i| q.price[i] == 0 || stock[i] >= q.price[i] + reserve[i])
                    && self.visits[q.place].known
                    && (!matches!(q.task, Errand::Watch | Errand::Escort)
                        || self.companion(game, game.place(q.place).door()).is_some())
            })
            .map(|q| (q.reward[COINS] + 2 * q.fame, q.id))
            .collect();
        offers.sort_by_key(|&(gain, id)| (std::cmp::Reverse(gain), id));
        for (_, id) in offers {
            if quietly(game, |g| self.accept(g, id)).is_ok() {
                self.steward.errand = Some(id);
                self.steward.since = game.tick;
                break;
            }
        }
    }
    /// A company free for a long errand. A single one stays when the scouts
    /// expect the next raid soon.
    fn companion(&self, game: &Game, to: Point) -> Option<u32> {
        let fit = game
            .squads
            .iter()
            .filter(|u| u.side == 0 && u.hp >= FIT && !u.kind.engine())
            .count();
        if fit < 2 && game.next_wave > 0 && game.next_wave < game.tick + 100 * HZ {
            return None;
        }
        self.on_call(game, to, false)
            .into_iter()
            .find(|&id| self.keeps_watch(game, &[id]))
    }

    fn trade(&mut self, game: &mut Game, deal: usize, purse: u32) -> bool {
        let before = game.towns[0].stock;
        let lean = self.diet.lean(game.tick);
        if !game.towns[0].has(Kind::Market) || !sells(deal) && before[COINS] < purse {
            return false;
        }
        if self
            .borough
            .bargain(&mut game.towns[0], deal, game.tick, lean)
            .is_err()
        {
            return false;
        }
        for (i, n) in self.steward.ledger.iter_mut().enumerate() {
            *n += game.towns[0].stock[i] as i32 - before[i] as i32;
        }
        true
    }
    fn larder(&mut self, game: &mut Game) {
        let season = game.tick / (YEAR / 4) % 4;
        if game.tick.is_multiple_of(YEAR / 4) {
            self.account(game);
        }
        let late = season >= 2;
        let meal = self.meal(game);
        let stock = game.towns[0].stock;
        let days = stock[BREAD] / meal;
        let (space, vault) = (game.towns[0].space, game.towns[0].vault);
        let rich = if season == 2 { 22 } else { 16 };
        if game.tick >= self.steward.fare_until {
            let next = match self.borough.next {
                0 if days >= 6 => 1,
                1 if days < 2 => 0,
                1 if stock[BREAD] * 10 >= space * 8 || days >= rich => 2,
                2 if days < 9 && stock[BREAD] * 2 < space => 1,
                n => n,
            };
            self.borough.next = next;
        }
        let calm = |r: &Self, deal: usize| r.borough.trades[deal] < 3;
        // Food first, bought early while the autumn prices are low.
        let wanted = if late { 5 } else { 2 };
        if days < wanted && (days < 3 || calm(self, 6)) && self.trade(game, 6, 5) {
            return;
        }
        let firewood = if season == 3 {
            2 * game.towns[0].residents.div_ceil(3)
        } else if season == 2 {
            20
        } else {
            8
        };
        if stock[WOOD] < firewood && (season == 3 || calm(self, 4)) && self.trade(game, 4, 5) {
            return;
        }
        // Sell for a purpose: an empty purse or an overflowing store.
        let poor = stock[COINS] < 12;
        for (deal, good, keep) in [(1, STONE, 45), (0, WOOD, 60), (3, IRON, 22), (2, BREAD, 0)] {
            let keep = if good == BREAD { 24 * meal } else { keep };
            let keep = keep.min(space * 7 / 10);
            let limit = if poor {
                keep
            } else {
                (keep.max(100) + 40).min(space * 9 / 10)
            };
            if stock[good] > limit && stock[COINS] < vault * 4 / 5 && calm(self, deal) {
                self.trade(game, deal, 0);
                return;
            }
        }
        for (deal, good, least) in [(5, STONE, 6), (7, IRON, 3)] {
            let needed = good != IRON || game.towns[0].has(Kind::Smithy);
            if needed && stock[good] < least && calm(self, deal) && self.trade(game, deal, 14) {
                return;
            }
        }
    }
    fn account(&mut self, game: &mut Game) {
        let ledger = std::mem::take(&mut self.steward.ledger);
        let list = |sign: i32| {
            (0..WARES)
                .filter(|&i| i != COINS && ledger[i] * sign > 0)
                .map(|i| format!("{} {}", ledger[i].abs(), GOODS[i]))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let (bought, sold) = (list(1), list(-1));
        let text = match (bought.is_empty(), sold.is_empty()) {
            (true, true) => return,
            (false, true) => format!("Der Vogt rechnet ab. Gekauft hat er {bought}."),
            (true, false) => format!("Der Vogt rechnet ab. Verkauft hat er {sold}."),
            _ => {
                format!("Der Vogt rechnet ab. Gekauft hat er {bought}, verkauft hat er {sold}.")
            }
        };
        game.note(0, text, "trade");
    }
}
