//! Auenwacht. One authoritative, fixed-step simulation for native play, the
//! WebAssembly client and LAN rooms. Time is supplied by the host, never read
//! from the system clock. All player actions go through Game::command.
mod banners;
mod battle;
mod captain;
mod crafts;
mod fortification;
mod lots;
mod map;
mod march;
mod navigation;
mod realm;
pub use realm::{
    Advance, Air, Blaze, Bolt, Convoy, Deed, Duty, Errand, Errantry, Favour, Feud, Feuds, Gift,
    Goal, Missive, Mood, Move, Pack, Petition, Plot, Plots, Prowl, Realm, Ruse, Sky, Standing,
    Steward, Tactic, Tide, Toll, Tone, Wild, Works,
};
mod ring;
mod rules;
mod terrain;
mod town;
mod watch;
mod wilds;

pub use banners::*;
use battle::{Squad, Strike};
pub use crafts::{Charters, PROOF, REFIT, SIGN};
pub use fortification::Work;
use map::network;
use navigation::{Grid, Travel};
pub use ring::{Stake, Survey};
pub use rules::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
pub use terrain::Landscape;
use terrain::*;
use town::{Phase, Town, Wall, can_place, share_waters, supply_route};

pub const SAVE_VERSION: u32 = 3;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Realm,
    Campaign,
    Free,
    Skirmish,
    Duel,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Notice {
    pub tick: u32,
    pub side: usize,
    pub text: String,
    pub cue: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Game {
    pub version: u32,
    pub mode: Mode,
    pub land: Landscape,
    /// Which march this is. Zero stands for the first, hand drawn one.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub seed: u32,
    pub tick: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<Realm>,
    pub truce: u32,
    /// A quiet march is for building. Its enemies are few and half asleep.
    #[serde(default)]
    pub calm: bool,
    #[serde(default)]
    pub banners: Option<Banners>,
    pub towns: [Town; 2],
    pub squads: Vec<Squad>,
    pub strikes: Vec<Strike>,
    pub log: Vec<Notice>,
    pub wave: u32,
    pub raid: bool,
    pub next_wave: u32,
    pub winner: Option<usize>,
    pub ending: String,
    next_id: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

pub fn catalog(land: Landscape, seed: u32) -> String {
    let march = land == Landscape::March;
    let mut plans = BUILDINGS.map(|k| k.plan_in(march)).to_vec();
    if march {
        plans.extend(CRAFTS.map(|k| k.plan_in(march)));
    }
    let orders: Vec<_> = JOBS
        .map(|j| j.order_in(march))
        .into_iter()
        .filter(|o| march || !o.march)
        .collect();
    let deals = if march {
        &TRADES[..]
    } else {
        &TRADES[..PLAIN_TRADES]
    };
    json!({
        "march":if land==Landscape::March{Some(realm::catalog(seed))}else{None},
        "hz":HZ, "castleHp":CASTLE_HP, "keepGain":KEEP_GAIN, "envoyTicks":ENVOY_TICKS, "limit":LIMIT, "maxArmy":if march{MARCH_ARMY}else{MAX_ARMY}, "net":network(), "ground":ground(land,seed),
        "wallHp":{"timber":Fort::Timber.hp(),"stone":Fort::Stone.hp(),"gate":Fort::Gate.hp(),"iron":Fort::Gate.hp()+fortification::IRON_GAIN},
        "mend":{"timber":Work::Mend.price(Fort::Timber),"stone":Work::Mend.price(Fort::Stone),"gate":Work::Mend.price(Fort::Gate)},
        "work":{"stone":Work::Stone.price(Fort::Timber),"gate":Work::Gate.price(Fort::Stone),"iron":Work::Iron.price(Fort::Gate),"cauldron":Work::Cauldron.price(Fort::Gate)},
        "posts":POSTS,"postRadius":POST_RADIUS,"claimTicks":CLAIM_TICKS,"holdTicks":HOLD_TICKS,
        "plans":plans, "orders":orders,
        "trades":deals, "goods":GOODS, "pact":PACT,
    })
    .to_string()
}

impl Game {
    pub fn duel() -> Self {
        Self::new(Mode::Duel, Landscape::Forst)
    }
    /// The local host and the two copies in a direct browser match always
    /// start from exactly the same rules, truce and initial positions.
    pub fn duel_with(land: Landscape, seconds: u32, banners: bool) -> Self {
        let mut game = Self::new(Mode::Duel, land);
        if banners {
            game = game.with_banners();
        }
        let seconds = seconds.min(1800);
        game.truce = seconds * HZ;
        let contest = if banners { "Bannerwacht" } else { "Burgduell" };
        game.log[0].text = if seconds == 0 {
            format!("{contest} · Die Wache darf sogleich ausrücken.")
        } else {
            format!("{contest} · {seconds} Sekunden Burgfrieden")
        };
        game
    }
    pub fn new(mode: Mode, land: Landscape) -> Self {
        Self::seeded(mode, land, 0)
    }
    /// The solo march is drawn from a seed. All other maps are fixed.
    pub fn seeded(mode: Mode, land: Landscape, seed: u32) -> Self {
        let land = if mode == Mode::Realm {
            Landscape::March
        } else if land == Landscape::March {
            Landscape::Forst
        } else {
            land
        };
        let mut game = Self {
            version: SAVE_VERSION,
            realm: None,
            mode,
            land,
            seed: if land == Landscape::March { seed } else { 0 },
            tick: 0,
            calm: false,
            truce: if mode.two_towns() { 60 * HZ } else { 0 },
            banners: (mode == Mode::Skirmish).then(Banners::default),
            towns: [Town::new(0), Town::new(1)],
            squads: vec![],
            strikes: vec![],
            log: vec![],
            wave: 0,
            raid: false,
            next_wave: if mode == Mode::Campaign { 240 * HZ } else { 0 },
            winner: None,
            ending: String::new(),
            next_id: 1,
        };
        if mode == Mode::Realm {
            game.found();
            return game;
        }
        for side in 0..if mode.two_towns() { 2 } else { 1 } {
            for (p, role) in [
                ([7.9, 2.4], Job::Spear),
                ([-5.1, -2.25], Job::Spear),
                ([5.8, 1.9], Job::Bow),
            ] {
                let s = Squad::spawn(game.next_id, side, role, mirror(p, side));
                game.next_id += 1;
                game.squads.push(s);
            }
            if mode == Mode::Free {
                game.towns[side].stock = basic([85, 65, 20, 20, 60, 30, 50]);
            }
        }
        if !mode.two_towns() {
            game.towns[1].buildings.truncate(1);
            if mode == Mode::Campaign {
                game.garrison();
            }
            game.towns[1].census(game.squads.iter().filter(|u| u.side == 1).count());
        }
        let greeting = match mode {
            Mode::Realm => unreachable!(),
            Mode::Campaign => {
                "Die Wacht ist besetzt. Sichert das Tal mit der Klinge oder einem Handelspakt."
            }
            Mode::Free => "Baut in Frieden. Euer Horn ruft die Feinde ins Tal.",
            Mode::Skirmish => "Haltet zwei der drei Banner für insgesamt zwei Minuten.",
            Mode::Duel => "Beide Burgen sind besetzt. Wer das gegnerische Tor bricht, gewinnt.",
        };
        game.note(2, greeting, "ready");
        game
    }
    pub(crate) fn ground(&self) -> &'static Ground {
        ground(self.land, self.seed)
    }
    /// A place of the roster with its position in this very land.
    pub(crate) fn place(&self, i: usize) -> march::Place {
        self.ground().places[i]
    }
    fn note(&mut self, side: usize, text: impl Into<String>, cue: &str) {
        self.log.push(Notice {
            tick: self.tick,
            side,
            text: text.into(),
            cue: cue.to_string(),
        });
        if self.log.len() > 26 {
            self.log.remove(0);
        }
    }
    /// Only the room can adjudicate a timeout. It is intentionally not an
    /// engine command, since simulation time stops when a peer disconnects.
    pub fn win_by_absence(&mut self, side: usize) -> Result<(), String> {
        if self.mode != Mode::Duel || self.winner.is_some() || side > 1 {
            return Err("Diese Partie kann nicht gewertet werden.".into());
        }
        self.end(side, "absence");
        Ok(())
    }

    fn end(&mut self, side: usize, why: &str) {
        self.winner = Some(side);
        self.ending = why.to_owned();
    }

    pub fn snapshot(&self) -> String {
        serde_json::to_string(self).expect("serializable game state")
    }

    pub fn restore(data: &str) -> Result<Self, String> {
        if data.len() > 2_000_000 {
            return Err("Diese Chronik ist zu lang.".into());
        }
        let mut old: serde_json::Value =
            serde_json::from_str(data).map_err(|_| "Die Schrift ist verblasst.")?;
        let wares = old["towns"][0]["stock"].as_array().map_or(0, Vec::len);
        if wares < WARES {
            widen(&mut old);
        }
        // Older chronicles chose one of three severities for good.
        let trial = old["trial"].as_u64();
        let mut state: Self =
            serde_json::from_value(old).map_err(|_| "Die Schrift ist verblasst.")?;
        if let (Some(trial), Some(r)) = (trial, &mut state.realm) {
            state.calm = trial == 0;
            r.tide = realm::Tide::from_trial(trial);
        }
        if state.version == 1 {
            for t in &mut state.towns {
                let old = if t.keep { 340 } else { 200 };
                t.castle = t.castle.min(old) * t.max_hp() / old;
            }
            if state.mode == Mode::Campaign && state.winner.is_none() {
                if !state.raid && state.next_wave == 0 {
                    state.next_wave = state.tick.saturating_add(240 * HZ);
                }
                if state.next_id < 1_000_000_000 {
                    state.garrison();
                }
            }
            state.version = 2;
        }
        if state.version == 2 {
            // The guide of the older march went straight from ore to anvil.
            // The mine of those years delivered iron, and it still does so
            // as soon as somebody smelts what lies in its cellar.
            if let Some(r) = &mut state.realm {
                r.chapter = r.chapter.min(7);
                let g = ground(state.land, state.seed);
                for b in state.towns[0].buildings.iter_mut().flatten() {
                    if b.kind == Kind::Mine {
                        b.vein = Some(g.vein(b.at).unwrap_or(0));
                        b.rich = false;
                        b.duration = b.duration.max(b.left);
                    }
                }
            }
            state.version = SAVE_VERSION;
        }
        // Old chronicles predate the small home seat. All existing castles
        // in the short games already had the tall, open eastern turret.
        let places = &state.ground().places;
        for (side, town) in state.towns.iter_mut().enumerate() {
            for b in town.buildings.iter_mut().flatten() {
                if b.kind == Kind::Castle {
                    if state.mode != Mode::Realm {
                        b.rank = 2;
                    }
                    if b.name.is_empty() {
                        b.name = places
                            .iter()
                            .find(|p| p.at == b.at)
                            .map_or(town::STRONGHOLDS[side], |p| p.name)
                            .to_owned();
                    }
                }
            }
        }
        let g = state.ground();
        if state.version != SAVE_VERSION
            || state.mode == Mode::Duel
            || state.seed != 0 && state.land != Landscape::March
            || (state.mode == Mode::Realm) != (state.land == Landscape::March)
            || state.realm.is_some() != (state.mode == Mode::Realm)
            || state.towns[0].march != (state.mode == Mode::Realm)
            || state.towns[1].march
            || state.realm.as_ref().is_some_and(|r| !r.valid(&state))
            || state.banners.is_some() != (state.mode == Mode::Skirmish)
            || state.banners.as_ref().is_some_and(|b| !b.valid())
            || state.tick > 1_000_000_000
            || state.next_id > 1_000_000_000
            || state.wave > 10_000
            || state.calm && state.mode != Mode::Realm
            || state.squads.len() > 64
            || state.squads.iter().any(|u| {
                u.side > 1
                    || u.hp > 150
                    || u.lesson
                        .as_ref()
                        .is_some_and(|l| l.left > LESSON || l.site >= 180)
                    || !u.valid_station(&state.towns[u.side])
                    || u.station.is_some_and(|site| {
                        state
                            .squads
                            .iter()
                            .filter(|v| v.side == u.side && v.station == Some(site))
                            .count()
                            != 1
                    })
                    || u.post.is_some_and(|p| g.index(p).is_none())
                    || !u.valid_trail(g)
                    || !u.kind.recruit()
                    || g.index(u.at).is_none()
                    || u.path.iter().any(|p| g.index(*p).is_none())
            })
        {
            return Err("Die Chronik ist nicht mehr lesbar.".into());
        }
        for (side, town) in state.towns.iter().enumerate() {
            if town.seals > 3
                || town.castle > town.max_hp()
                || town.paving.len() > town.road_limit()
                || town
                    .paving
                    .iter()
                    .any(|road| road.iter().any(|p| g.index(*p).is_none()))
                || town.walls.iter().any(|w| {
                    g.index(w.a).is_none()
                        || g.index(w.b).is_none()
                        || w.hp > w.max_hp()
                        || w.kind != Fort::Gate && (w.iron || w.open)
                })
                || !(state.mode == Mode::Realm && side == 1)
                    && town
                        .buildings
                        .first()
                        .and_then(Option::as_ref)
                        .is_none_or(|b| b.kind != Kind::Castle)
                || town.queue.len() > 5
                || town.queue.iter().any(|q| {
                    q.recipient.is_some_and(|id| {
                        !state
                            .squads
                            .iter()
                            .any(|u| u.side == side && u.id == id && u.can_equip(q.job))
                            || town
                                .queue
                                .iter()
                                .filter(|other| other.recipient == Some(id) && other.job == q.job)
                                .count()
                                != 1
                    })
                })
                || town.buildings.len() > if town.march { 180 } else { 64 }
                || town.walls.len() > if town.march { 1200 } else { 240 }
                || town.survey.stakes.len() > 400
                || town.survey.lacks.is_some_and(|g| g >= WARES)
                || town
                    .survey
                    .stakes
                    .iter()
                    .any(|s| g.index(s.a).is_none() || g.index(s.b).is_none())
                || town.stock.iter().any(|&v| v > LIMIT)
                || town.buildings.iter().flatten().any(|b| {
                    g.index(b.at).is_none()
                        || if b.kind == Kind::Castle {
                            !town::valid_name(&b.name)
                        } else {
                            !b.name.is_empty()
                        }
                        || b.guild.as_ref().is_some_and(|w| !town.march || !w.valid(b))
                        || b.rank > 2
                        || b.masons > 60 * HZ
                        || b.refit > crafts::REFIT
                        || b.catch.is_some() != b.kind.roams()
                        || b.catch.is_some_and(|n| !(1..=100).contains(&n))
                        || b.bearing
                            .is_some_and(|r| !r.is_finite() || r.abs() > std::f32::consts::TAU)
                        || b.path.is_empty()
                        || b.path.iter().any(|&p| g.index(p).is_none())
                        || b.vein.is_some_and(|m| m > 2 || b.kind != Kind::Mine)
                        || b.vein.is_none() && town.march && b.kind == Kind::Mine
                        || b.craft.is_some_and(|c| c >= b.kind.recipes().len())
                        || b.doing > 0
                            && b.doing >= b.kind.recipes().len().max(b.kind.stages().len() + 1)
                        || b.kind.great() && !b.built() && b.doing >= b.kind.stages().len()
                        || (b.yields(town.march).is_none()
                            && !matches!(b.phase, Phase::Ready | Phase::Building | Phase::Arriving))
                })
            {
                return Err("In der Chronik fehlen Seiten.".into());
            }
        }
        // Older chronicles know neither titles nor introductions. They open
        // on complete pages and climb the ladder from there.
        if let Some(mut r) = state.realm.take_if(|r| r.unfinished()) {
            r.proclaim(&state);
            r.learn(&mut state, false);
            state.realm = Some(r);
        }
        // Nor do they know the linden. It finds their deeds already in leaf.
        if let Some(mut r) = state.realm.take_if(|r| r.linden.opened.is_empty()) {
            r.linden_step(&mut state, false);
            state.realm = Some(r);
        }
        Ok(state)
    }

    pub fn command(&mut self, side: usize, cmd: Command) -> Result<(), String> {
        if side > 1 || (side == 1 && !self.mode.two_towns()) {
            return Err("Diese Burg untersteht Euch nicht.".into());
        }
        if self.winner.is_some() {
            if cmd == Command::Continue && self.mode != Mode::Duel {
                self.winner = None;
                self.ending.clear();
                if self.mode == Mode::Skirmish {
                    self.towns[1] = Town::new(1);
                    self.towns[1].buildings.truncate(1);
                    self.towns[1].census(0);
                    self.banners = None;
                    self.truce = 0;
                }
                self.mode = Mode::Free;
                self.raid = false;
                self.next_wave = 0;
                self.squads.retain(|s| s.side == 0);
                self.towns[1].walls.clear();
                self.towns[0].envoy = 0;
                for t in &mut self.towns {
                    t.castle = t.max_hp();
                }
                return Ok(());
            }
            return Err("Die Schlacht ist entschieden.".into());
        }
        let g = self.ground();
        let (army, shields, mail) = self.army(side);
        let mut reroute = false;
        let recall = if self.realm.is_some() {
            match &cmd {
                Command::March { ids, .. }
                | Command::Waypoint { ids, .. }
                | Command::Hold { ids }
                | Command::Guard { ids } => ids.clone(),
                Command::Station { id, .. } | Command::Withdraw { id } => vec![*id],
                _ => vec![],
            }
        } else {
            vec![]
        };
        match cmd {
            Command::Name { site, name } => {
                if !town::valid_name(&name) {
                    return Err("Wählt bis zu 22 Buchstaben. Zwischen den Worten darf ein Abstand oder ein Bindestrich stehen.".into());
                }
                let seat = self.towns[side]
                    .buildings
                    .get(site)
                    .and_then(Option::as_ref)
                    .filter(|b| b.kind == Kind::Castle)
                    .ok_or("Hier steht keine eigene Burg.")?;
                if seat.name == name {
                    return Ok(());
                }
                let lower = name.to_lowercase();
                let taken = self.towns.iter().enumerate().any(|(s, t)| {
                    t.buildings.iter().enumerate().any(|(i, b)| {
                        (s != side || i != site)
                            && b.as_ref().is_some_and(|b| {
                                b.kind == Kind::Castle && b.name.to_lowercase() == lower
                            })
                    })
                });
                if taken
                    || (self.mode == Mode::Realm
                        && g.places
                            .iter()
                            .any(|p| p.at != seat.at && p.name.to_lowercase() == lower))
                {
                    return Err("Diesen Namen trägt bereits ein anderer Ort.".into());
                }
                let at = seat.at;
                let text = if self.tick == 0 {
                    format!("Eure Stammburg trägt den Namen {name}.")
                } else {
                    format!("{} heißt fortan {name}.", seat.name)
                };
                self.towns[side].buildings[site].as_mut().unwrap().name = name;
                if let Some(mut r) = self.realm.take() {
                    let place = g.places.iter().position(|p| p.at == at);
                    r.record(self, text, place, "ready");
                    self.realm = Some(r);
                } else {
                    self.note(side, text, "ready");
                }
            }
            Command::Build {
                kind: Kind::Gable,
                at,
                facing,
            } => {
                self.street(side, at, facing.unwrap_or(side as u8 * 4), 1)?;
                reroute = true;
            }
            Command::Street { at, facing, count } => {
                self.street(side, at, facing, count)?;
                reroute = true;
            }
            Command::Build { kind, at, facing } => {
                let at = at.map(|n| (n * 2.).round() / 2.);
                self.check_post(at, kind.radius())?;
                if kind.great()
                    && let Some(r) = &self.realm
                {
                    r.commission(self, kind)?;
                }
                can_place(&self.towns, side, g, at, Some(kind), None)?;
                let path = supply_route(&self.towns, side, g, at)?;
                let bearing = match facing {
                    Some(n @ 0..=7) => f32::from(n) * std::f32::consts::FRAC_PI_4,
                    Some(_) => return Err("Es gibt acht Himmelsrichtungen.".into()),
                    None if kind == Kind::Fisher => g.shore(at).unwrap_or_default(),
                    None if kind == Kind::Mill => 0.194 + side as f32 * std::f32::consts::PI,
                    None => {
                        let near = path.get(path.len().saturating_sub(2)).unwrap_or(&at);
                        (near[0] - at[0]).atan2(near[1] - at[1])
                    }
                };
                self.towns[side].build(kind, at, path, g, bearing)?;
                self.note(
                    side,
                    format!(
                        "{} in Auftrag gegeben.",
                        kind.plan_in(self.realm.is_some()).name
                    ),
                    "build",
                );
                reroute = true;
            }
            Command::Demolish { site } => {
                if self
                    .squads
                    .iter()
                    .any(|u| u.side == side && u.station == Some(site))
                {
                    return Err("Zieht zuerst die Schützen ab.".into());
                }
                self.towns[side].demolish(site)?;
                self.note(side, "Der Bauplatz ist wieder frei.", "build");
                reroute = true;
            }
            Command::Toggle { site } => {
                let march = self.towns[side].march;
                let b = self.towns[side]
                    .buildings
                    .get_mut(site)
                    .and_then(Option::as_mut)
                    .filter(|b| b.built() && (b.yields(march).is_some() || b.guild.is_some()))
                    .ok_or("Hier ruht die Arbeit.")?;
                b.on = !b.on;
            }
            Command::Pave { site } => {
                let route = self.towns[side]
                    .buildings
                    .get(site)
                    .and_then(Option::as_ref)
                    .ok_or("Kein Weg.")?
                    .path
                    .clone();
                self.towns[side].pave(route)?;
                self.note(side, "Der Weg ist gepflastert.", "build");
            }
            Command::Road { a, b } => {
                let d = distance(a, b);
                if !(1.0..=32.).contains(&d) {
                    return Err("Zieht einen Weg von einem bis zu 32 Schritt.".into());
                }
                for n in 0..=d.ceil() as u32 {
                    let p = lerp(a, b, n as f32 / d.ceil());
                    if g.index(p).is_none()
                        || (!g.large() && mirror(p, side)[0] > 16.)
                        || matches!(g.zone(p), WATER | CLIFF)
                    {
                        return Err("Dieser Weg verlässt Euer Bauland.".into());
                    }
                    if g.large()
                        && !self.towns[side].buildings.iter().flatten().any(|s| {
                            s.kind == Kind::Castle
                                && s.built()
                                && distance(s.at, p) <= realm::radius(s.rank)
                        })
                    {
                        return Err("Zieht Eure Wege im Umkreis Eurer Burgen.".into());
                    }
                    if g.large()
                        && let Some(name) = g.croft_at(p, 0.64)
                    {
                        return Err(format!("Führt den Weg um die Äcker von {name} herum."));
                    }
                    if self.towns[side].buildings.iter().flatten().any(|s| {
                        s.kind != Kind::Market && distance(s.at, p) < s.kind.radius() - 0.35
                    }) {
                        return Err("Ein Gebäude versperrt den Weg.".into());
                    }
                }
                self.towns[side].pave(vec![a, b])?;
                reroute = true;
            }
            Command::Wall { a, b, kind } => {
                self.fortify(side, a, b, kind)?;
                reroute = true;
            }
            Command::Ring { points, kind } => self.gird(side, &points, kind)?,
            Command::Petrify => self.petrify(side)?,
            Command::Halt => self.towns[side].survey = Survey::default(),
            Command::Raze { id } => {
                self.raze(side, id)?;
                reroute = true;
            }
            Command::Rework { id, work } => {
                self.rework(side, id, work)?;
                reroute = work == Work::Gate;
            }
            Command::Open { id } => {
                let w = self.towns[side]
                    .walls
                    .iter_mut()
                    .find(|w| w.id == id && w.kind == Fort::Gate)
                    .ok_or("Kein eigenes Tor.")?;
                w.open = !w.open;
                reroute = true;
            }
            Command::Remove { id } => {
                let t = &mut self.towns[side];
                let i = t
                    .walls
                    .iter()
                    .position(|w| w.id == id)
                    .ok_or("Keine eigene Mauer.")?;
                let wall = t.walls.remove(i);
                let refund = wall
                    .kind
                    .price(distance(wall.a, wall.b))
                    .map(|n| n * wall.hp / wall.max_hp() / 2);
                for (total, amount) in t.spent.iter_mut().zip(refund) {
                    *total = total.saturating_sub(amount);
                }
                credit(&mut t.stock, refund);
                reroute = true;
            }
            Command::Equip { id, job } => {
                self.equip(side, id, job)?;
                self.note(
                    side,
                    format!("{} für Trupp {id} vorgemerkt.", job.order().name),
                    "click",
                );
            }
            Command::Teach { id, school } => self.teach(side, id, school)?,
            Command::Craft { site, recipe } => {
                let march = self.towns[side].march;
                let b = self.towns[side]
                    .buildings
                    .get_mut(site)
                    .and_then(Option::as_mut)
                    .filter(|b| march && b.kind != Kind::Mine && b.kind.recipes().len() > 1)
                    .ok_or("Hier gibt es nichts zu wählen.")?;
                if recipe.is_some_and(|r| r >= b.kind.recipes().len()) {
                    return Err("Dieses Handwerk versteht hier niemand.".into());
                }
                b.craft = recipe;
            }
            Command::Order { job } => {
                self.towns[side].order(job, army, shields, mail)?;
                self.note(
                    side,
                    format!("Auftrag angenommen · {}", job.order().name),
                    "click",
                );
            }
            Command::Cancel { slot } => self.towns[side].cancel(slot, army, shields, mail)?,
            Command::Form { ids, formation } => self.hold(side, &ids, Some(formation))?,
            Command::Station { id, site } => self.station(side, id, site)?,
            Command::Withdraw { id } => self.withdraw(side, id)?,
            Command::Hold { ids } => self.hold(side, &ids, None)?,
            Command::Guard { ids } => self.guard(side, &ids)?,
            Command::March { ids, at, target } => self.march(side, &ids, at, target)?,
            Command::Waypoint { ids, at, target } => self.plot(side, &ids, at, target, true)?,
            Command::Trade { deal } => {
                if self.mode == Mode::Realm && !self.towns[side].has(Kind::Market) {
                    return Err("Errichtet einen Marktplatz, um Waren zu tauschen.".into());
                }
                if let Some(r) = &mut self.realm {
                    let lean = r.diet.lean(self.tick);
                    r.borough
                        .bargain(&mut self.towns[side], deal, self.tick, lean)?;
                } else {
                    self.towns[side].trade(deal)?;
                }
                self.note(side, "Waren getauscht.", "trade");
            }
            Command::Envoy => {
                if self.mode != Mode::Campaign {
                    return Err("Diesen Pakt könnt Ihr nur in der Grenzwacht schließen.".into());
                }
                let t = &mut self.towns[side];
                if t.envoy > 0 || self.raid {
                    return Err("Der Handelsweg ist belegt oder umkämpft.".into());
                }
                t.can_send_envoy()?;
                let price = *PACT
                    .get(t.seals as usize)
                    .ok_or("Der Vertrag ist besiegelt.")?;
                t.pay(price)?;
                t.envoy = ENVOY_TICKS;
                self.note(
                    side,
                    "Ein Gesandter macht sich auf den Weg zur Gegenburg.",
                    "trade",
                );
            }
            Command::Deed { deed } => {
                reroute = self.deed(deed)?;
            }
            Command::Horn => {
                if self.mode == Mode::Realm {
                    return Err("Die Räuber der Mark kommen ungerufen.".into());
                }
                if self.mode.two_towns() {
                    return Err(
                        "In diesem Streit wählt der Gegner selbst die Stunde seines Angriffs."
                            .into(),
                    );
                }
                if self.raid {
                    return Err("Die Gegner stehen bereits im Tal.".into());
                }
                if self.towns[0].envoy > 0 {
                    return Err("Wartet auf die Rückkehr des Gesandten.".into());
                }
                self.invade();
            }
            Command::Surrender if self.mode == Mode::Realm => {
                return Err("Hier gibt es keine Kapitulation.".into());
            }
            Command::Surrender => self.end(1 - side, "surrender"),
            Command::Continue => return Err("Die Partie läuft noch.".into()),
        }
        if self.mode == Mode::Campaign && self.next_wave == 0 && !self.raid {
            self.next_wave = self.tick + 240 * HZ;
        }
        if let Some(r) = &mut self.realm {
            if !recall.is_empty() {
                r.steward.release(&recall, self.tick);
            }
            if reroute && let Some(walk) = &mut r.parish.people {
                walk.redraw = true;
            }
            for w in &mut r.wagons {
                if w.guard.is_some_and(|id| recall.contains(&id)) {
                    w.guard = None;
                }
                if reroute {
                    w.redraw = true;
                }
            }
        }
        if reroute {
            share_waters(&mut self.towns, g);
            self.reconnect(side);
            self.reroute();
        }
        self.towns[side].census(army);
        Ok(())
    }

    /// Survey the entire frontage before spending a single plank. Solve
    /// the delivery routes with ALL its foundations in place. Otherwise
    /// the builders of the first house can walk through the last house.
    fn street(&mut self, side: usize, at: Point, facing: u8, count: u8) -> Result<(), String> {
        if facing > 7 || !(1..=8).contains(&count) {
            return Err("Wählt eine Himmelsrichtung und ein bis acht Giebelhäuser.".into());
        }
        let g = self.ground();
        let mut lots = self.towns.clone();
        let angle = f32::from(facing) * std::f32::consts::FRAC_PI_4;
        // Diagonal runs snap to two steps in each direction. Avoid
        // accumulating floating point drift along a long terrace.
        let (dx, dz) = [
            (2.5, 0.),
            (2., -2.),
            (0., -2.5),
            (-2., -2.),
            (-2.5, 0.),
            (-2., 2.),
            (0., 2.5),
            (2., 2.),
        ][facing as usize];
        let [x, z] = at.map(|n| (2. * n).round() * 0.5);
        let mut slots = Vec::with_capacity(count as usize);
        for i in 0..count {
            let p = [x + f32::from(i) * dx, z + f32::from(i) * dz];
            self.check_post(p, Kind::Gable.radius())?;
            can_place(&lots, side, g, p, Some(Kind::Gable), Some(angle)).map_err(|why| {
                if count > 1 {
                    format!("Haus {} · {why}", i + 1)
                } else {
                    why
                }
            })?;
            slots.push(lots[side].build(Kind::Gable, p, vec![p], g, angle)?);
        }
        let grid = Grid::new(g, &lots, side, Travel::Supply);
        for (i, &slot) in slots.iter().enumerate() {
            let door = lots[side].buildings[slot].as_ref().unwrap().door();
            let path = town::to_door(&grid, &lots[side], side, g, door).ok_or_else(|| {
                format!(
                    "Vor Haus {} fehlt eine freie Gasse. Dreht die Zeile.",
                    i + 1
                )
            })?;
            let t = &mut lots[side];
            let b = t.buildings[slot].as_mut().unwrap();
            b.path = path;
            b.travel = town::travel_time(&b.path, &t.paving);
            b.left = b.travel;
            b.duration = b.travel;
        }
        self.towns = lots;
        self.note(
            side,
            if count > 1 {
                format!("{count} Giebelhäuser in Auftrag gegeben.")
            } else {
                "Giebelhaus in Auftrag gegeben.".into()
            },
            "build",
        );
        Ok(())
    }

    fn fortify(&mut self, side: usize, a: Point, b: Point, kind: Fort) -> Result<(), String> {
        let d = distance(a, b);
        let max = if kind == Fort::Gate { 4.5 } else { 24. };
        if !(1.4..=max).contains(&d) {
            return Err(format!(
                "Zieht einen Abschnitt von mindestens anderthalb und höchstens {max} Schritt."
            ));
        }
        let n = if kind == Fort::Gate {
            1
        } else {
            (d / 2.).round().max(1.) as u32
        };
        let g = self.ground();
        let checks = (d * 2.).ceil() as u32;
        for i in 1..checks {
            let at = lerp(a, b, i as f32 / checks as f32);
            self.check_post(at, 0.1)?;
            can_place(&self.towns, side, g, at, None, None)?;
            if self
                .squads
                .iter()
                .any(|u| u.hp > 0 && u.side != side && distance(u.at, at) < 2.5)
            {
                return Err("Zu nah an feindlichen Truppen.".into());
            }
        }
        let t = &mut self.towns[side];
        if t.walls.len() + n as usize > if t.march { 1200 } else { 240 } {
            return Err("Mehr Mauern kann das Dorf nicht unterhalten.".into());
        }
        t.pay(kind.price(d))?;
        for i in 0..n {
            t.walls.push(Wall {
                id: self.next_id,
                kind,
                hp: kind.hp(),
                open: false,
                iron: false,
                cauldron: false,
                quiet_after: 0,
                a: lerp(a, b, i as f32 / n as f32),
                b: lerp(a, b, (i + 1) as f32 / n as f32),
            });
            self.next_id += 1;
        }
        self.note(side, "Befestigung errichtet.", "build");
        Ok(())
    }

    /// Check only routes cut by a new obstruction. Disconnected workers wait
    /// with their goods until a gate or opening reconnects the road.
    fn reconnect(&mut self, side: usize) {
        let mut grid = None;
        let mut updates = vec![];
        let t = &self.towns[side];
        for (i, b) in t.buildings.iter().enumerate() {
            let Some(b) = b else { continue };
            if !b.kind.needs_worker() && b.kind.beds() == 0 {
                continue;
            }
            let blocked = b.path.windows(2).any(|e| {
                let steps = (distance(e[0], e[1]) * 2.).ceil().max(1.) as u32;
                (0..steps).any(|k| {
                    let p = lerp(e[0], e[1], k as f32 / steps as f32);
                    t.walls
                        .iter()
                        .any(|w| w.kind != Fort::Gate && segment_dist(p, w.a, w.b) < 0.55)
                        || t.buildings
                            .iter()
                            .flatten()
                            .any(|o| o.at != b.at && o.kind != Kind::Market && o.blocks(p, 0.4))
                })
            });
            let lost_depot = t.march
                && b.path.first().is_some_and(|p| {
                    *p != gate(0)
                        && !t
                            .buildings
                            .iter()
                            .flatten()
                            .any(|d| d.built() && d.dock() == Some(*p))
                });
            if b.travel == 0 || blocked || lost_depot {
                let grid = grid.get_or_insert_with(|| {
                    Grid::new(self.ground(), &self.towns, side, Travel::Supply)
                });
                let path = if b.kind == Kind::Gable {
                    town::to_door(grid, t, side, self.ground(), b.door())
                } else {
                    town::from_depot(grid, t, side, self.ground(), b.at)
                };
                updates.push((i, path));
            }
        }
        for (i, path) in updates {
            let t = &mut self.towns[side];
            let b = t.buildings[i].as_mut().unwrap();
            if let Some(mut path) = path {
                if b.kind != Kind::Gable && path.last() != Some(&b.at) {
                    path.push(b.at);
                }
                b.path = path;
                b.travel = town::travel_time(&b.path, &t.paving);
            } else {
                b.travel = 0;
            }
        }
    }

    /// A new market or barn spares the carriers around it a long way.
    fn shortcut(&mut self, side: usize) {
        let t = &self.towns[side];
        let grid = Grid::new(self.ground(), &self.towns, side, Travel::Supply);
        let better: Vec<_> = t
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref()?;
                if b.travel == 0 || !b.kind.needs_worker() && b.kind.beds() == 0 {
                    return None;
                }
                let mut path = if b.kind == Kind::Gable {
                    town::to_door(&grid, t, side, self.ground(), b.door())
                } else {
                    town::from_depot(&grid, t, side, self.ground(), b.at)
                }?;
                if b.kind != Kind::Gable && path.last() != Some(&b.at) {
                    path.push(b.at);
                }
                let travel = town::travel_time(&path, &t.paving);
                (travel < b.travel).then_some((i, path, travel))
            })
            .collect();
        for (i, path, travel) in better {
            let b = self.towns[side].buildings[i].as_mut().unwrap();
            b.path = path;
            b.travel = travel;
            // Whoever is on the road keeps the remaining share of his way.
            if matches!(b.phase, town::Phase::Returning | town::Phase::Delivering) {
                b.left = (b.left * travel / b.duration.max(1)).max(1);
                b.duration = travel;
            }
        }
    }

    fn garrison(&mut self) {
        // This is a defending force. It never counts towards the mobile
        // raiders, so the player can still win by holding their own gate.
        for (p, role) in [([-5.8, -5.1], Job::Spear), ([-2.2, -7.8], Job::Bow)] {
            let mut u = Squad::spawn(self.next_id, 1, role, mirror(p, 1));
            u.garrison = true;
            u.shield = role == Job::Spear;
            self.next_id += 1;
            self.squads.push(u);
        }
        let mut add = |a: Point, b: Point, kind: Fort| {
            let n = if kind == Fort::Gate {
                1
            } else {
                (distance(a, b) / 2.).round() as u32
            };
            for i in 0..n {
                self.towns[1].walls.push(Wall {
                    a: mirror(lerp(a, b, i as f32 / n as f32), 1),
                    b: mirror(lerp(a, b, (i + 1) as f32 / n as f32), 1),
                    hp: kind.hp(),
                    kind,
                    id: self.next_id,
                    open: false,
                    iron: false,
                    cauldron: false,
                    quiet_after: 0,
                });
                self.next_id += 1;
            }
        };
        add([-13., -4.], [-8., -3.], Fort::Timber);
        add([-8., -3.], [-5., -3.], Fort::Gate);
        add([-5., -3.], [0., -4.], Fort::Timber);
        add([0., -4.], [1., -11.], Fort::Timber);
    }

    fn invade(&mut self) {
        self.raid = true;
        self.wave += 1;
        self.next_wave = 0;
        let count = match self.wave {
            1 => 2,
            2 => 4,
            _ => 7,
        };
        let mut ids = vec![];
        for i in 0..count {
            let kind = if (i == count - 1 && self.wave >= 2) || (i == 1 && self.wave >= 3) {
                Job::Ram
            } else if i % 3 == 2 {
                Job::Bow
            } else {
                Job::Spear
            };
            let mut u = Squad::spawn(
                self.next_id,
                1,
                kind,
                [26.5 + i as f32 * 1.4, 1. - (i % 3) as f32 * 1.6],
            );
            if self.wave == 2 && i == 3 {
                u.at = [11., -28.];
            }
            if self.wave >= 3 && i < 2 {
                u.at = [12., 29. + i as f32 * 1.7];
            }
            u.shield = self.wave > 1 && i % 2 == 0;
            u.mail = self.wave > 2 && i % 3 == 1;
            ids.push(u.id);
            self.next_id += 1;
            self.squads.push(u);
        }
        for id in ids {
            let _ = self.march(1, &[id], gate(0), Some(Target::Castle));
        }
        self.note(
            2,
            format!("Angriff {} · {} Trupps im Anmarsch!", self.wave, count),
            "warning",
        );
    }

    pub fn step(&mut self, ticks: u32) {
        for _ in 0..ticks {
            if self.winner.is_some() {
                return;
            }
            self.tick += 1;
            for side in 0..if self.mode.two_towns() { 2 } else { 1 } {
                let army = self.army(side).0;
                let mut finished = vec![];
                let realm = self.realm.as_ref();
                if let Some(task) = self.towns[side].tick(self.tick, army, &mut finished, realm) {
                    let job = task.job;
                    self.muster_for(side, job, task.recipient);
                    if job != Job::Repair || !self.realm.as_ref().is_some_and(|r| r.steward.guard) {
                        self.note(side, format!("{} bereit.", job.order().name), "ready");
                    } else if self.towns[side].castle == self.towns[side].max_hp() {
                        self.note(side, "Das Burgtor ist wieder heil.", "ready");
                    }
                }
                if self.towns[side].march
                    && finished
                        .iter()
                        .any(|k| matches!(k, Kind::Market | Kind::Barn))
                {
                    self.shortcut(side);
                }
                for kind in finished {
                    self.note(
                        side,
                        format!(
                            "{} fertiggestellt.",
                            kind.plan_in(self.realm.is_some()).name
                        ),
                        "ready",
                    );
                }
                let n = self.army(side).0;
                self.towns[side].census(n);
            }
            if self.mode == Mode::Skirmish && self.tick.is_multiple_of(3 * HZ) {
                self.captain();
            }
            if self.tick == self.truce {
                self.note(2, "Der Waffenstillstand endet.", "warning");
            }
            if self.mode == Mode::Campaign {
                let t = &mut self.towns[0];
                if t.envoy > 0 && !self.raid {
                    t.envoy -= 1;
                    if t.envoy == 0 {
                        t.seals += 1;
                        self.note(0, "Der Rat hat ein weiteres Siegel gewährt.", "trade");
                    }
                }
                if self.towns[0].seals >= 3 {
                    self.end(0, "pact");
                    return;
                }
                if self.next_wave != 0 && self.tick >= self.next_wave {
                    self.invade();
                }
            }
            for side in 0..2 {
                self.masonry(side);
            }
            let walls = [self.towns[0].walls.len(), self.towns[1].walls.len()];
            self.battle();
            self.change_watch();
            self.drill_step();
            if self.mode == Mode::Realm {
                if self.towns[0].walls.len() != walls[0] {
                    self.reconnect(0);
                }
                if self.tick.is_multiple_of(2 * HZ) {
                    self.make_room();
                }
                self.realm_step();
                continue;
            }
            if self.towns.iter().all(|t| t.castle == 0) {
                self.end(DRAW, "draw");
                return;
            }
            for (side, n) in walls.into_iter().enumerate() {
                if self.towns[side].walls.len() != n {
                    self.reconnect(side);
                }
                if self.towns[side].castle == 0 {
                    self.end(1 - side, "castle");
                    return;
                }
            }
            self.banner_step();
            if self.raid && !self.squads.iter().any(|s| s.side == 1 && !s.garrison) {
                self.raid = false;
                credit(&mut self.towns[0].stock, basic([0, 0, 0, 0, 0, 2, 6]));
                self.note(
                    0,
                    "Angriff abgewehrt · 6 Taler und 2 Eisen erbeutet.",
                    "ready",
                );
                if self.mode == Mode::Campaign {
                    if self.wave >= 3 {
                        self.end(0, "defense");
                    } else {
                        self.next_wave = self.tick + 150 * HZ;
                    }
                }
            }
        }
    }
}

pub fn configured(mode: &str, land: &str, save: Option<&str>) -> Result<Game, String> {
    configured_with(mode, land, 0, save)
}
/// Bring the lists of wares from older chronicles to their present length.
fn widen(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            for (key, v) in map {
                let size = match key.as_str() {
                    "stock" | "produced" | "spent" | "price" | "reward" | "prize" | "ledger" => {
                        WARES
                    }
                    "trades" => TRADES.len(),
                    _ => 0,
                };
                match v.as_array_mut() {
                    Some(list) if size > 0 => list.resize(size, 0.into()),
                    _ => widen(v),
                }
            }
        }
        serde_json::Value::Array(list) => list.iter_mut().for_each(widen),
        _ => {}
    }
}

/// A new march, a quiet one if so desired. A chronicle knows by itself.
pub fn founded(seed: u32, calm: bool) -> Game {
    let mut game = Game::seeded(Mode::Realm, Landscape::March, seed);
    game.calm = calm;
    game
}

pub fn configured_with(
    mode: &str,
    land: &str,
    seed: u32,
    save: Option<&str>,
) -> Result<Game, String> {
    if let Some(s) = save {
        return Game::restore(s);
    }
    let mode = match mode {
        "realm" => Mode::Realm,
        "campaign" => Mode::Campaign,
        "free" => Mode::Free,
        "duel" => Mode::Duel,
        "skirmish" => Mode::Skirmish,
        _ => return Err("Diesen Wettstreit kennt der Rat nicht.".into()),
    };
    Ok(Game::seeded(mode, landscape(land)?, seed))
}
pub fn landscape(name: &str) -> Result<Landscape, String> {
    match name {
        "aue" => Ok(Landscape::Aue),
        "forst" => Ok(Landscape::Forst),
        "march" => Ok(Landscape::March),
        _ => Err("Dieses Land ist unbekannt.".into()),
    }
}
pub fn apply(game: &mut Game, side: usize, command: &str) -> Result<(), String> {
    let cmd = serde_json::from_str(command).map_err(|_| "Der Befehl ist unleserlich.")?;
    game.command(side, cmd)
}

/// Run an uncommitted construction order on a snapshot. All front ends see the
/// same cost, access path and site checks. The host still checks the final order.
pub fn forecast(mut state: Game, side: usize, order: Command) -> Result<String, String> {
    let own = state
        .towns
        .get(side)
        .ok_or("Diese Burg untersteht Euch nicht.")?;
    let slot = match order {
        Command::Build { .. } | Command::Street { .. } => Some(
            own.buildings
                .iter()
                .position(Option::is_none)
                .unwrap_or(own.buildings.len()),
        ),
        Command::Road { .. } | Command::Wall { .. } | Command::Ring { .. } => None,
        _ => return Err("Kein Bauauftrag.".into()),
    };
    let ring = matches!(order, Command::Ring { .. });
    let stock = own.stock;
    let supplied: Vec<_> = own
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            b.as_ref()
                .filter(|b| b.travel > 0 && b.yields(own.march).is_some())
                .map(|_| i)
        })
        .collect();
    state.command(side, order)?;
    let own = &state.towns[side];
    let mut price: Goods = std::array::from_fn(|i| stock[i].saturating_sub(own.stock[i]));
    // A ring is paid for length by length, but the lord wants to know the sum.
    for s in own.survey.stakes.iter().filter(|_| ring) {
        for (sum, n) in price.iter_mut().zip(s.kind.price(distance(s.a, s.b))) {
            *sum += n;
        }
    }
    let blocked: Vec<_> = supplied
        .into_iter()
        .filter(|&i| own.buildings[i].as_ref().is_some_and(|b| b.travel == 0))
        .collect();
    Ok(json!({
        "price": price, "blocked": blocked, "slot": slot,
        "building": slot.and_then(|i| own.buildings[i].as_ref()),
        "stakes": ring.then_some(&own.survey.stakes)
    })
    .to_string())
}

/// All the places for a house of this kind, for the marks on the ground.
pub fn survey(state: &Game, side: usize, kind: Kind, facing: Option<u8>) -> String {
    json!(lots::survey(state, side, kind, facing)).to_string()
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn preview(snapshot: &str, side: usize, command: &str) -> Result<String, String> {
        let game = serde_json::from_str(snapshot).map_err(|_| "Ungültige Karte.")?;
        let order = serde_json::from_str(command).map_err(|_| "Kein Bauauftrag.")?;
        forecast(game, side, order)
    }

    #[wasm_bindgen]
    pub fn places(
        snapshot: &str,
        side: usize,
        kind: &str,
        facing: Option<u8>,
    ) -> Result<String, String> {
        let game = serde_json::from_str(snapshot).map_err(|_| "Ungültige Karte.")?;
        let kind = serde_json::from_str(kind).map_err(|_| "Kein Bauauftrag.")?;
        Ok(survey(&game, side, kind, facing))
    }

    #[wasm_bindgen]
    pub struct Engine(Game);
    #[wasm_bindgen]
    impl Engine {
        #[wasm_bindgen(constructor)]
        pub fn new(
            mode: &str,
            land: &str,
            save: Option<String>,
            seed: Option<u32>,
            calm: Option<bool>,
        ) -> Result<Self, String> {
            let seed = seed.unwrap_or_default();
            if mode == "realm" && save.is_none() {
                return Ok(Self(founded(seed, calm.unwrap_or_default())));
            }
            Ok(Self(configured_with(mode, land, seed, save.as_deref())?))
        }
        pub fn duel(land: &str, seconds: u32, banners: bool) -> Result<Self, String> {
            Ok(Self(Game::duel_with(landscape(land)?, seconds, banners)))
        }
        pub fn command(&mut self, side: usize, input: &str) -> Result<(), String> {
            apply(&mut self.0, side, input)
        }
        pub fn advance(&mut self, ticks: u32) {
            self.0.step(ticks.min(500))
        }
        pub fn snapshot(&self) -> String {
            self.0.snapshot()
        }
        pub fn catalog(&self) -> String {
            catalog(self.0.land, self.0.seed)
        }
    }
}
