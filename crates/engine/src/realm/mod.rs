//! The solo march is persistent. No local setback or completed chapter
//! terminates a game. Only the player's escorts and holdings reveal the map.
mod borough;
mod court;
mod diet;
mod errands;
mod favour;
mod feud;
mod guilds;
mod linden;
mod parish;
mod plots;
mod raids;
mod sky;
mod standing;
mod steward;
mod tide;
mod unlocks;
mod wild;
mod works;

use crate::{
    Game,
    battle::Squad,
    march::{self, PLACES, Place, PlaceKind::*},
    navigation::{Grid, Travel},
    rules::*,
    terrain::*,
    town::{self, SiteState, Town},
};
pub use borough::Borough;
pub use court::{Festival, Gift, House};
pub use diet::Diet;
pub use errands::{Errand, Petition, Wagon};
pub use favour::{Favour, Mood};
pub use feud::{Advance, Feud, Feuds, Missive, Tactic, Toll, Tone};
pub use guilds::{Guilds, Workshop};
pub use linden::Linden;
pub use parish::Parish;
pub use plots::{Blaze, Convoy, Move, Plot, Plots, Ruse};
pub use raids::Incursion;
use serde::{Deserialize, Serialize};
use serde_json::json;
pub use sky::{Air, Bolt, Sky};
pub use standing::{Goal, Standing};
pub use steward::{Duty, Errantry, Steward};
pub use tide::Tide;
pub(crate) use tide::Turn;
pub(crate) use wild::{BAG, SCARCE};
pub use wild::{Pack, Prowl, Wild};
pub use works::Works;

pub(crate) const HARVEST: [u32; 4] = [3, 4, 5, 1];
pub(crate) const YEAR: u32 = 16 * 60 * HZ;
const TITHE: u32 = 120 * HZ;
/// People fed by one portion, usually and in a quiet march.
const RATIONS: [u32; 2] = [4, 5];
pub(crate) fn ration(game: &Game) -> u32 {
    RATIONS[usize::from(game.calm)]
}
const REACH: [f32; 3] = [26., 34., 42.];
const RAISE: [Goods; 2] = [
    with(basic([12, 4, 0, 0, 0, 0, 3]), ASHLAR, 7),
    with(with(basic([10, 10, 0, 0, 0, 5, 8]), ASHLAR, 24), PLANKS, 14),
];
const PRESTIGE: [u32; 2] = [6, 24];
const GUIDE: [Kind; 14] = [
    Kind::Woodcutter,
    Kind::Quarry,
    Kind::House,
    Kind::Farm,
    Kind::Mill,
    Kind::Bakery,
    Kind::Market,
    Kind::Mason,
    Kind::Mine,
    Kind::Kiln,
    Kind::Smelter,
    Kind::Smithy,
    Kind::Drill,
    Kind::Church,
];
const WELCOME: [Goods; 14] = [
    basic([0, 2, 0, 0, 0, 0, 1]),
    basic([4, 0, 0, 0, 0, 0, 0]),
    basic([0, 0, 0, 0, 4, 0, 1]),
    basic([0, 3, 0, 0, 0, 0, 1]),
    basic([2, 0, 0, 0, 4, 0, 0]),
    basic([0, 0, 0, 0, 0, 0, 5]),
    basic([0, 4, 0, 0, 0, 0, 3]),
    with(EMPTY, ASHLAR, 4),
    basic([4, 2, 0, 0, 2, 0, 2]),
    with(EMPTY, COAL, 4),
    basic([0, 0, 0, 0, 0, 3, 3]),
    basic([0, 0, 0, 0, 0, 4, 4]),
    with(basic([0, 0, 0, 0, 4, 0, 2]), HALBERDS, 1),
    basic([0, 0, 0, 0, 8, 0, 8]),
];

/// Spring, summer, autumn, winter.
pub(crate) fn season(tick: u32) -> usize {
    (tick / (YEAR / 4) % 4) as usize
}
/// Ice slows the fishers in the last season of the year.
pub(crate) fn frozen(tick: u32) -> bool {
    tick / (YEAR / 4) % 4 == 3
}

pub fn radius(rank: u8) -> f32 {
    REACH[usize::from(rank.min(2))]
}
fn place_name(game: &Game, i: usize) -> &str {
    let p = game.place(i);
    if p.kind == Ruin
        && let Some(b) = game.towns[0]
            .buildings
            .iter()
            .flatten()
            .find(|b| b.kind == Kind::Castle && b.at == p.at)
    {
        return &b.name;
    }
    p.name
}

fn price(i: usize) -> Goods {
    match PLACES[i].kind {
        Ruin => basic([16, 13, 0, 0, 4, 0, 5]),
        Hamlet => basic([5, 0, 0, 0, 3, 0, 0]),
        Camp => basic([4, 2, 0, 0, 0, 0, 0]),
        Abbey => basic([0, 4, 0, 0, 3, 0, 0]),
        Shrine => basic([0, 2, 0, 0, 0, 0, 1]),
        Port => basic([8, 3, 0, 0, 0, 0, 2]),
        Quarry => basic([7, 0, 0, 0, 2, 0, 2]),
    }
}
fn yield_of(i: usize) -> Goods {
    match PLACES[i].kind {
        Ruin => EMPTY,
        Hamlet => basic([0, 0, 3, 0, 2, 0, 0]),
        Camp => basic([0, 0, 0, 0, 0, 1, 1]),
        Abbey => basic([0, 0, 0, 1, 3, 0, 0]),
        Shrine => basic([0, 0, 0, 0, 0, 0, 1]),
        Port => basic([3, 0, 0, 0, 0, 0, 4]),
        Quarry => basic([0, 4, 0, 0, 0, 2, 0]),
    }
}

pub(crate) fn catalog(seed: u32) -> serde_json::Value {
    let land = march::atlas(seed);
    let places: Vec<_> = land
        .ground
        .places
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut v = json!(p);
            v["price"] = json!(price(i));
            v["yield"] = json!(yield_of(i));
            v["door"] = json!(p.door());
            v
        })
        .collect();
    json!({"places":places,"crofts":land.ground.crofts,"character":land.character.name,"outlook":land.character.note,"reach":REACH,"upgrade":RAISE,"prestige":PRESTIGE,"year":YEAR,
        "tithe":TITHE,"seasons":{"hops":Kind::Hops.seasons(),"vineyard":Kind::Vineyard.seasons()},"harvest":HARVEST,"crops":diet::CROPS,"work":works::RAISING,"guide":GUIDE,"welcome":WELCOME,"nobles":court::catalog(),"guilds":guilds::catalog(),"linden":linden::catalog(),"store":{"cellar":CELLAR,"loft":LOFT,"barns":BARNS,"vault":VAULT,"hunger":HUNGER},"borough":borough::catalog(),"diet":diet::catalog(),"parish":parish::catalog(),"titles":standing::catalog(),"unlocks":unlocks::catalog(),"works":works::catalog(),"feuds":feud::catalog(),"plots":plots::catalog(),"sky":sky::catalog(),"wild":wild::catalog(),"rations":RATIONS})
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "lowercase", deny_unknown_fields)]
pub enum Deed {
    Claim {
        place: usize,
    },
    Raise {
        site: usize,
    },
    Accept {
        id: u32,
    },
    Escort {
        id: u32,
        squad: u32,
    },
    Recall {
        id: u32,
    },
    Decline {
        id: u32,
    },
    Reconcile {
        house: usize,
    },
    Hear {
        house: usize,
    },
    Alliance {
        house: usize,
    },
    Marry {
        house: usize,
        gift: Gift,
    },
    Tourney,
    Charter {
        option: usize,
    },
    Pilgrimage {
        place: usize,
    },
    Return,
    Found {
        option: usize,
    },
    Seal {
        house: usize,
        option: usize,
    },
    Pledge {
        option: usize,
    },
    Fare {
        option: usize,
    },
    Settle {
        site: usize,
        option: usize,
    },
    Leave {
        site: usize,
    },
    Grant {
        option: usize,
    },
    Steward {
        duty: Duty,
        on: bool,
    },
    Appoint {
        master: usize,
    },
    Dismiss,
    /// Pay the lord who has declared a feud, or let him come.
    Answer {
        pay: bool,
        #[serde(default)]
        plan: Option<Tactic>,
    },
    /// Send the enemy's camp something to drink.
    Toast {
        wine: bool,
    },
    /// Seal one of two privileges for a guild.
    Bestow {
        guild: usize,
        option: usize,
    },
    /// Let a guild with a letter refit its own houses.
    Entrust {
        guild: usize,
        on: bool,
    },
    /// Hang out the master's sign.
    Refine {
        site: usize,
    },
    /// Turn the march into a quiet one for building, or back.
    Ease {
        on: bool,
    },
    /// A word to the man with the barrels or to the kidnappers.
    Parley {
        choice: usize,
    },
}

#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Visit {
    pub known: bool,
    pub visited: bool,
    pub claimed: bool,
    pub burnt: u32,
    pub done: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub tick: u32,
    pub text: String,
    pub place: Option<usize>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Realm {
    #[serde(default)]
    pub parish: Parish,
    #[serde(default)]
    pub diet: Diet,
    #[serde(default)]
    pub borough: Borough,
    #[serde(default)]
    pub guilds: Guilds,
    #[serde(default)]
    pub steward: Steward,
    #[serde(default)]
    pub favour: Favour,
    #[serde(default)]
    pub standing: Standing,
    #[serde(default)]
    pub works: Works,
    #[serde(default)]
    pub feuds: Feuds,
    #[serde(default)]
    pub plots: Plots,
    #[serde(default)]
    pub linden: Linden,
    #[serde(default)]
    pub sky: Sky,
    #[serde(default)]
    pub wild: Wild,
    #[serde(default)]
    pub tide: Tide,
    /// Buildings the player has been introduced to, for the build menu.
    #[serde(default)]
    pub known: Vec<Kind>,
    /// Tick of the last introductions.
    #[serde(default)]
    pub learned: u32,
    pub renown: u32,
    pub chapter: usize,
    pub quests: u32,
    pub rescued: u32,
    pub visits: [Visit; PLACES.len()],
    pub houses: [House; 5],
    pub annals: Vec<Entry>,
    pub petitions: Vec<Petition>,
    pub wagons: Vec<Wagon>,
    pub attack: Option<Incursion>,
    pub feast: Option<Festival>,
    pub next_feast: u32,
    pub decree: Option<usize>,
    pub chartered: u32,
    pub tracks: Vec<u32>,
    pub changes: u32,
    pub serial: u32,
    pub offers_after: u32,
}
fn roll(n: usize) -> Vec<u32> {
    vec![0; n.div_ceil(32)]
}
fn chart(g: &Ground) -> (usize, usize) {
    (g.w.div_ceil(4), g.h.div_ceil(4))
}
impl Game {
    pub(crate) fn found(&mut self) {
        self.towns[0] = Town::founding();
        self.towns[1].buildings.clear();
        self.towns[1].stock = EMPTY;
        self.towns[1].stock[BREAD] = 20;
        let mut u = Squad::spawn(self.next_id, 0, Job::Spear, [-5.65, -4.5]);
        u.shield = true;
        self.next_id += 1;
        self.squads.push(u);
        let g = self.ground();
        let (w, h) = chart(g);
        self.next_wave = 55 * HZ;
        let mut realm = Realm {
            parish: Parish::default(),
            diet: Diet::default(),
            borough: Borough::default(),
            guilds: Guilds::default(),
            steward: Steward::default(),
            favour: Favour::default(),
            standing: Standing::default(),
            works: Works::default(),
            feuds: Feuds::default(),
            plots: Plots::default(),
            linden: Linden::planted(),
            sky: Sky::default(),
            wild: Wild::default(),
            tide: Tide::default(),
            known: vec![],
            learned: 0,
            renown: 0,
            chapter: 0,
            quests: 0,
            rescued: 0,
            visits: Default::default(),
            houses: Default::default(),
            annals: vec![],
            petitions: vec![],
            wagons: vec![],
            attack: None,
            feast: None,
            next_feast: 0,
            decree: None,
            chartered: 0,
            tracks: roll(w * h),
            changes: 0,
            serial: 0,
            offers_after: 0,
        };
        realm.reveal(castle(0), 29., g);
        realm.record(self,"Euer Lehen umfasst einen Wohnturm, drei Familien und die Wache. Legt den Grundstein für ein Forsthaus.",None,"ready");
        realm.proclaim(self);
        realm.learn(self, false);
        self.realm = Some(realm);
    }
    pub(crate) fn deed(&mut self, deed: Deed) -> Result<bool, String> {
        let mut r = self
            .realm
            .take()
            .ok_or("Dieses Recht gilt allein in der Hirschmark.")?;
        let result = match deed {
            Deed::Claim { place } => r.claim(self, place),
            Deed::Raise { site } => r.raise(self, site).map(|_| false),
            Deed::Escort { id, squad } => r.escort(self, id, squad).map(|_| {
                r.steward.release(&[squad], self.tick);
                false
            }),
            Deed::Hear { house } => r.hear(self, house).map(|_| false),
            Deed::Accept { id } => r.accept(self, id).map(|_| false),
            Deed::Recall { id } => r.recall(self, id).map(|_| false),
            Deed::Decline { id } => r.decline(self, id).map(|_| false),
            Deed::Seal { house, option } => r.propose(self, house, option).map(|_| false),
            Deed::Settle { site, option } => r.settle(self, site, option).map(|_| false),
            Deed::Leave { site } => r.leave(self, site).map(|_| false),
            Deed::Grant { option } => r.guilds.grant(self, option).map(|_| false),
            Deed::Fare { option } => {
                r.steward.own_fare(self.tick);
                r.borough.fare(option).map(|_| false)
            }
            Deed::Steward { duty, on } => {
                r.steward.assign(duty, on);
                Ok(false)
            }
            Deed::Pledge { option } => r.pledge(self, option).map(|_| false),
            Deed::Found { option } => r.fund(self, option).map(|_| false),
            Deed::Pilgrimage { place } => r.pilgrim(self, place).map(|_| false),
            Deed::Appoint { master } => r.appoint(self, master).map(|_| false),
            Deed::Dismiss => r.dismiss(self).map(|_| false),
            Deed::Answer { pay, plan } => r.answer(self, pay, plan).map(|_| false),
            Deed::Toast { wine } => r.toast(self, wine).map(|_| false),
            Deed::Parley { choice } => r.parley(self, choice).map(|_| false),
            Deed::Bestow { guild, option } => r.bestow(self, guild, option).map(|_| false),
            Deed::Entrust { guild, on } => r.entrust(self, guild, on).map(|_| false),
            Deed::Refine { site } => self.towns[0].refine(site).map(|_| false),
            Deed::Ease { on } => {
                r.ease(self, on);
                Ok(false)
            }
            Deed::Return => r.call_back(self).map(|_| false),
            _ => r.court(self, deed).map(|_| false),
        };
        if result.is_ok() {
            r.check_pledge(self);
        }
        self.realm = Some(r);
        result
    }
    pub(crate) fn realm_step(&mut self) {
        let Some(mut r) = self.realm.take() else {
            return;
        };
        r.buildings(self);
        if self.tick.is_multiple_of(15 * HZ) {
            // With a full keep, even the forester or quarry needs a bed.
            // Collect only enough loose timber and fieldstones to restart.
            let full = self.towns[0].residents >= self.towns[0].homes;
            let source = if full { Kind::House } else { Kind::Woodcutter };
            for (material, workshop) in [(WOOD, Kind::Woodcutter), (STONE, Kind::Quarry)] {
                let town = &mut self.towns[0];
                let goal = source.plan().price[material];
                if town.stock[material] < goal
                    && !town.buildings.iter().flatten().any(|b| b.kind == workshop)
                {
                    town.stock[material] += 1;
                    town.produced[material] += 1;
                    if town.stock[material] == goal {
                        self.note(0, match (material, full) {
                            (STONE, _) => "Die Familien haben genug Feldsteine für ein Wohnhaus gesammelt.",
                            (_, true) => "Die Familien haben genug Holz für ein Wohnhaus gesammelt.",
                            _ => "Die Familien haben genug Holz für ein Forsthaus gesammelt.",
                        }, "ready");
                    }
                }
            }
        }
        if self.tick.is_multiple_of(HZ) {
            r.tide.turn(self.tick, self.calm);
            r.sky_step(self);
            r.wild_step(self);
            r.omens(self);
            r.provisions(self);
            r.explore(self);
            r.patrol(self);
            r.court_step(self);
            r.learn(self, true);
            r.favour_step(self);
            r.standing_step(self);
            r.masters(self);
            r.linden_step(self, true);
        }
        r.guilds.work(self);
        r.works_step(self);
        r.raid_step(self);
        r.feud_step(self);
        r.plot_step(self);
        r.parish_step(self);
        r.petition_step(self);
        if self.tick.is_multiple_of(HZ) {
            r.steward_step(self);
        }
        r.healers(self);
        r.check_pledge(self);
        self.realm = Some(r);
    }
}

/// The same event need not be told in the same words every time.
fn vary(tick: u32, lines: &[&'static str]) -> &'static str {
    lines[(tick / HZ) as usize % lines.len()]
}
impl Realm {
    pub(crate) fn valid(&self, state: &Game) -> bool {
        let g = state.ground();
        let (w, h) = chart(g);
        self.chapter <= GUIDE.len()
            && self.tracks.len() == (w * h).div_ceil(32)
            && self.annals.len() <= 80
            && self.annals.iter().all(|e| {
                e.tick <= state.tick
                    && e.text.len() <= 500
                    && e.place.is_none_or(|i| i < PLACES.len())
            })
            && self.renown <= 100_000_000
            && self.serial < 500_000_000
            && self.changes < 500_000_000
            && self.quests <= self.serial
            && self.rescued <= state.wave
            && self.parish.valid(g, state.tick)
            && self
                .parish
                .people
                .as_ref()
                .is_none_or(|w| self.visits[w.place].known)
            && self.valid_missions(g)
            && self.borough.valid()
            && self.guilds.valid(state.tick)
            && self.steward.valid(g, state.tick)
            && self.favour.valid(state.tick)
            && self.standing.valid(state.tick)
            && self.works.valid()
            && self.feuds.valid(state)
            && self.plots.valid(state)
            && self.linden.valid(state.tick)
            && self.valid_known()
            && self.sky.valid(state)
            && self.wild.valid(state)
            && self.tide.valid(state.tick)
            && self.valid_diet(state)
            && self.valid_court()
            && self.valid_raid(state)
            && state.towns[1].buildings.is_empty()
            && state.winner.is_none()
            && self.visits.iter().enumerate().all(|(i, v)| {
                (!v.claimed || v.visited)
                    && (!v.visited || v.known)
                    && v.done <= self.quests
                    && (PLACES[i].kind != Ruin
                        || v.claimed
                            == state.towns[0]
                                .buildings
                                .iter()
                                .flatten()
                                .any(|b| b.kind == Kind::Castle && b.at == g.places[i].at))
            })
    }

    pub(crate) fn record(
        &mut self,
        game: &mut Game,
        text: impl Into<String>,
        place: Option<usize>,
        cue: &str,
    ) {
        let text = text.into();
        self.jot(game.tick, text.clone(), place);
        game.note(0, text, cue);
    }
    /// A line for the annals that nobody calls out.
    fn jot(&mut self, tick: u32, text: String, place: Option<usize>) {
        self.annals.push(Entry { tick, text, place });
        if self.annals.len() > 80 {
            self.annals.remove(0);
        }
    }
    fn reveal(&mut self, at: Point, r: f32, g: &Ground) {
        let (w, h) = chart(g);
        let x = (at[0] - g.x0 as f32) / 4.;
        let z = (at[1] - g.z0 as f32) / 4.;
        let a = r * 0.25;
        let mut changed = false;
        for j in (z - a).floor().max(0.) as usize..=((z + a).ceil() as usize).min(h - 1) {
            for i in (x - a).floor().max(0.) as usize..=((x + a).ceil() as usize).min(w - 1) {
                if (x - i as f32).powi(2) + (z - j as f32).powi(2) > a * a {
                    continue;
                }
                let bit = j * w + i;
                let b = 1 << (bit % 32);
                if self.tracks[bit / 32] & b == 0 {
                    self.tracks[bit / 32] |= b;
                    changed = true;
                }
            }
        }
        if changed {
            self.changes += 1;
        }
    }
    fn know(&mut self, game: &mut Game, i: usize) {
        let place = game.place(i);
        if !self.visits[i].known {
            self.visits[i].known = true;
            self.reveal(place.at, 10., game.ground());
            self.record(
                game,
                format!("{} ist auf Eurer Karte verzeichnet.", place.name),
                Some(i),
                "ready",
            );
            if place.kind == Camp {
                self.summon_guards(game, i);
            }
        }
    }
    fn here(game: &Game, i: usize) -> bool {
        game.squads.iter().any(|u| {
            u.side == 0
                && u.hp > 0
                && !u.kind.engine()
                && u.entrance.is_none()
                && distance(u.at, game.place(i).at) < 8.5
        })
    }
    fn unsafe_place(&self, game: &Game, i: usize) -> bool {
        self.attack.as_ref().is_some_and(|a| a.place == Some(i))
            || game
                .squads
                .iter()
                .any(|u| u.side == 1 && u.hp > 0 && distance(u.at, game.place(i).at) < 10.)
    }
    fn explore(&mut self, game: &mut Game) {
        let g = game.ground();
        for u in game.squads.iter().filter(|u| u.side == 0 && u.hp > 0) {
            self.reveal(u.at, self.diet.sight(), g);
        }
        for b in game.towns[0]
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.built() && b.kind == Kind::Castle)
        {
            self.reveal(b.at, radius(b.rank) + 3., g);
        }
        for (i, p) in g.places.iter().enumerate() {
            if !self.visits[i].known
                && game
                    .squads
                    .iter()
                    .any(|u| u.side == 0 && u.hp > 0 && distance(u.at, p.at) <= self.diet.sight())
            {
                self.know(game, i);
            }
            if self.visits[i].known && !self.visits[i].visited && Self::here(game, i) {
                self.visits[i].visited = true;
                self.renown += 1;
                self.record(
                    game,
                    format!("Eure Wache hat {} erreicht. Euer Ansehen wächst.", p.name),
                    Some(i),
                    "ready",
                );
            }
        }
    }
    fn claim(&mut self, game: &mut Game, i: usize) -> Result<bool, String> {
        let places = &game.ground().places;
        let p = *places.get(i).ok_or("Unbekannter Ort.")?;
        if self.visits[i].claimed {
            return Err("Dieser Ort steht bereits unter Eurem Schutz.".into());
        }
        if !self.visits[i].visited || !Self::here(game, i) {
            return Err("Führt einen Trupp bis dicht an den Ort.".into());
        }
        if self.unsafe_place(game, i) {
            return Err("Schlagt erst die Räuber in die Flucht.".into());
        }
        let mut seat = None;
        if p.kind == Ruin {
            let g = game.ground();
            let grid = Grid::new(g, &game.towns, 0, Travel::Supply);
            let mut path = town::from_depot(&grid, &game.towns[0], 0, g, p.door())
                .ok_or("Der Weg zur Ruine ist versperrt.")?;
            path.push(p.at);
            seat = Some(SiteState::seat(p.at, path, true, p.name));
            if game.towns[0].buildings.len() >= 180
                && !game.towns[0].buildings.iter().any(Option::is_none)
            {
                return Err("Die Baumeister sind ausgelastet.".into());
            }
        }
        let t = &mut game.towns[0];
        t.pay(price(i))?;
        self.visits[i].claimed = true;
        self.visits[i].burnt = 0;
        self.houses[p.house].trust += 1;
        self.renown += if p.kind == Ruin { 5 } else { 2 };
        let deed = match p.kind {
            Ruin => {
                if let Some(slot) = t.buildings.iter_mut().find(|x| x.is_none()) {
                    *slot = seat
                } else {
                    t.buildings.push(seat);
                }
                "Die Baumeister brechen zur Ruine auf."
            }
            Hamlet => "Die Gemeinde füllt von nun an Eure Speicher.",
            Abbey => "Die Abtei versorgt Eure Pilger mit Speise und Mehl.",
            Shrine => "Die Pilger zeigen Euch einen verborgenen Ort.",
            Camp => "Eure Grenzwache hat den Räuberplatz übernommen.",
            Port => "Die Schiffer bringen nun Bauholz und Taler.",
            Quarry => "Der erste Stollen ist offen. Eisen und Stein folgen.",
        };
        self.record(game, format!("{} · {deed}", p.name), Some(i), "build");
        if p.kind == Camp {
            self.secured(game, i);
        }
        if p.kind == Shrine {
            if let Some((j, _)) = places
                .iter()
                .enumerate()
                .filter(|(j, o)| !self.visits[*j].known && o.kind != Camp)
                .min_by_key(|(_, q)| (distance(q.at, p.at) * 100.) as u32)
            {
                self.know(game, j);
            } else {
                credit(&mut game.towns[0].stock, basic([0, 0, 0, 0, 5, 0, 6]));
            }
        }
        Ok(p.kind == Ruin)
    }
    fn raise(&mut self, game: &mut Game, site: usize) -> Result<(), String> {
        let t = &mut game.towns[0];
        let b = t
            .buildings
            .get(site)
            .and_then(Option::as_ref)
            .filter(|b| b.kind == Kind::Castle && b.built())
            .ok_or("Hier steht noch keine Burg.")?;
        let j = usize::from(b.rank);
        if j >= 2 || b.masons > 0 {
            return Err("Die Burg ist vollendet oder im Ausbau.".into());
        }
        if self.renown < PRESTIGE[j] {
            return Err(format!("Ihr braucht {} Ansehen.", PRESTIGE[j]));
        }
        if j == 1 && !self.houses.iter().any(|h| h.ally) {
            return Err("Schließt zuvor einen Bund mit einem Nachbarhaus.".into());
        }
        self.commission(game, Kind::Castle)?;
        let t = &mut game.towns[0];
        t.pay(self.works.material(RAISE[j]))?;
        t.buildings[site].as_mut().unwrap().masons = self.works.labour(true, works::RAISING[j]);
        game.note(0, "Die Steinmetze beginnen mit dem Ausbau.", "build");
        Ok(())
    }
    fn buildings(&mut self, game: &mut Game) {
        let t = &mut game.towns[0];
        let mut works = vec![];
        let idle = self.works.unpaid;
        for b in t
            .buildings
            .iter_mut()
            .flatten()
            .filter(|b| b.masons > 0 && !idle)
        {
            b.masons = b
                .masons
                .saturating_sub(if self.diet.masons() { 2 } else { 1 });
            if b.masons == 0 && b.rank < 2 {
                b.rank += 1;
                works.push((b.at, b.rank, b.name.clone()));
            }
        }
        for (at, rank, name) in works {
            let place = game.ground().places.iter().position(|p| p.at == at);
            self.renown += 3;
            self.record(
                game,
                format!(
                    "{name} · {} vollendet. Euer Bauland wächst.",
                    if rank == 1 { "Palas" } else { "Steinburg" }
                ),
                place,
                "ready",
            );
        }
        while let Some(&stage) = GUIDE.get(self.chapter) {
            let kind = if stage == Kind::House && game.towns[0].has(Kind::Gable) {
                Kind::Gable
            } else {
                stage
            };
            // The smith waits for iron, whatever else the hills may hold.
            let done = match kind {
                Kind::Mine => game.towns[0]
                    .buildings
                    .iter()
                    .flatten()
                    .any(|b| b.kind == kind && b.built() && b.vein == Some(0)),
                _ => game.towns[0].has(kind),
            };
            if !done {
                break;
            }
            credit(&mut game.towns[0].stock, WELCOME[self.chapter]);
            self.renown += 1;
            let name = kind.plan_in(true).name;
            self.chapter += 1;
            self.record(
                game,
                format!(
                    "{name} · Der Vogt überreicht Euch den Lohn für den {}. Auftrag.",
                    self.chapter
                ),
                None,
                "ready",
            );
        }
    }
}
