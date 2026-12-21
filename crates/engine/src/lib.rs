//! Auenwacht. One authoritative, fixed-step simulation for native play, the
//! WebAssembly client and LAN rooms. Time is supplied by the host, never read
//! from the system clock. All player actions go through Game::command.
mod battle;
mod map;
mod navigation;
mod rules;
mod terrain;
mod town;

use battle::{Squad, Strike};
use map::network;
use navigation::{Grid, Travel};
pub use rules::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
pub use terrain::Landscape;
use terrain::*;
use town::{Phase, Town, Wall, can_place, supply_route};

pub const SAVE_VERSION: u32 = 1;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Campaign,
    Free,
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
    pub tick: u32,
    pub truce: u32,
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

pub fn catalog(land: Landscape) -> String {
    json!({
        "hz":HZ, "limit":LIMIT, "maxArmy":MAX_ARMY, "net":network(), "ground":ground(land),
        "plans":BUILDINGS.map(Kind::plan), "orders":JOBS.map(Job::order),
        "trades":TRADES, "goods":GOODS, "pact":PACT,
    })
    .to_string()
}

impl Game {
    pub fn duel() -> Self {
        Self::new(Mode::Duel, Landscape::Forst)
    }
    pub fn new(mode: Mode, land: Landscape) -> Self {
        let mut game = Self {
            version: SAVE_VERSION,
            mode,
            land,
            tick: 0,
            truce: if mode == Mode::Duel { 60 * HZ } else { 0 },
            towns: [Town::new(0), Town::new(1)],
            squads: vec![],
            strikes: vec![],
            log: vec![],
            wave: 0,
            raid: false,
            next_wave: 0,
            winner: None,
            ending: String::new(),
            next_id: 1,
        };
        for side in 0..if mode == Mode::Duel { 2 } else { 1 } {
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
                game.towns[side].stock = [85, 65, 20, 20, 60, 30, 50];
            }
        }
        if mode != Mode::Duel {
            game.towns[1].buildings.truncate(1);
            game.towns[1].census(0);
        }
        let greeting = match mode {
            Mode::Campaign => {
                "Die Wacht ist besetzt. Sichere das Tal mit der Klinge oder einem Handelspakt."
            }
            Mode::Free => "Baue in Ruhe. Mit dem Horn kannst du einen Angriff auslösen.",
            Mode::Duel => {
                "Beide Burgen sind besetzt. Nach einer Minute endet der Waffenstillstand."
            }
        };
        game.note(2, greeting, "ready");
        game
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
    fn end(&mut self, side: usize, why: &str) {
        self.winner = Some(side);
        self.ending = why.to_owned();
    }

    pub fn snapshot(&self) -> String {
        serde_json::to_string(self).expect("serializable game state")
    }

    pub fn restore(data: &str) -> Result<Self, String> {
        if data.len() > 2_000_000 {
            return Err("Spielstand ist zu groß.".into());
        }
        let state: Self =
            serde_json::from_str(data).map_err(|_| "Der Spielstand ist beschädigt.")?;
        if state.version != SAVE_VERSION
            || state.mode == Mode::Duel
            || state.tick > 1_000_000_000
            || state.next_id > 1_000_000_000
            || state.wave > 10_000
            || state.squads.len() > 64
            || state.squads.iter().any(|u| {
                u.side > 1
                    || u.hp > 150
                    || !u.kind.recruit()
                    || index(u.at).is_none()
                    || u.path.iter().any(|p| index(*p).is_none())
            })
        {
            return Err("Dieser Spielstand wird nicht unterstützt.".into());
        }
        for town in &state.towns {
            if town.seals > 3
                || town.queue.len() > 5
                || town.buildings.len() > 64
                || town.walls.len() > 240
                || town.stock.iter().any(|&v| v > LIMIT)
                || town.buildings.iter().flatten().any(|b| {
                    index(b.at).is_none()
                        || b.path.is_empty()
                        || b.path.iter().any(|&p| index(p).is_none())
                        || (b.kind.plan().output.is_none()
                            && !matches!(b.phase, Phase::Ready | Phase::Building | Phase::Arriving))
                })
            {
                return Err("Unvollständige Siedlungsdaten.".into());
            }
        }
        Ok(state)
    }

    pub fn command(&mut self, side: usize, cmd: Command) -> Result<(), String> {
        if side > 1 || (side == 1 && self.mode != Mode::Duel) {
            return Err("Ungültige Seite.".into());
        }
        if self.winner.is_some() {
            if cmd == Command::Continue && self.mode != Mode::Duel {
                self.winner = None;
                self.ending.clear();
                self.mode = Mode::Free;
                self.raid = false;
                self.next_wave = 0;
                self.squads.retain(|s| s.side == 0);
                for t in &mut self.towns {
                    t.castle = t.max_hp();
                }
                return Ok(());
            }
            return Err("Die Schlacht ist entschieden.".into());
        }
        let g = ground(self.land);
        let (army, shields, mail) = self.army(side);
        let mut reroute = false;
        match cmd {
            Command::Build { kind, at } => {
                let at = at.map(|n| (n * 2.).round() / 2.);
                can_place(&self.towns, side, g, at, kind.radius(), false)?;
                let path = supply_route(&self.towns, side, g, at)?;
                self.towns[side].build(kind, at, path, g)?;
                self.note(
                    side,
                    format!("{} in Auftrag gegeben.", kind.plan().name),
                    "build",
                );
                reroute = true;
            }
            Command::Demolish { site } => {
                self.towns[side].demolish(site)?;
                self.note(side, "Der Bauplatz ist wieder frei.", "build");
                reroute = true;
            }
            Command::Toggle { site } => {
                let b = self.towns[side]
                    .buildings
                    .get_mut(site)
                    .and_then(Option::as_mut)
                    .filter(|b| b.built() && b.kind.plan().output.is_some())
                    .ok_or("Kein aktiver Betrieb.")?;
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
                self.note(side, "Weg zum Markt gepflastert.", "build");
            }
            Command::Road { a, b } => {
                let d = distance(a, b);
                if !(1.0..=32.).contains(&d) {
                    return Err("Ziehe einen Weg von 1 bis 32 m.".into());
                }
                for n in 0..=d.ceil() as u32 {
                    let p = lerp(a, b, n as f32 / d.ceil());
                    if index(p).is_none()
                        || mirror(p, side)[0] > 16.
                        || matches!(g.zone(p), WATER | CLIFF)
                    {
                        return Err("Dieser Weg verlässt dein Bauland.".into());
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
                credit(
                    &mut t.stock,
                    wall.kind.price(distance(wall.a, wall.b)).map(|n| n / 2),
                );
                reroute = true;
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
            Command::Hold { ids } => self.hold(side, &ids, None)?,
            Command::March { ids, at, target } => self.march(side, &ids, at, target)?,
            Command::Trade { deal } => {
                self.towns[side].trade(deal)?;
                self.note(side, "Waren getauscht.", "trade");
            }
            Command::Envoy => {
                if self.mode != Mode::Campaign {
                    return Err("Der Handelspakt gehört zur Mission.".into());
                }
                let t = &mut self.towns[side];
                if t.envoy > 0 || self.raid {
                    return Err("Der Handelsweg ist belegt oder umkämpft.".into());
                }
                let price = *PACT
                    .get(t.seals as usize)
                    .ok_or("Der Vertrag ist besiegelt.")?;
                t.pay(price)?;
                t.envoy = 30 * HZ;
                self.note(
                    side,
                    "Ein Gesandter macht sich auf den Weg zur Gegenburg.",
                    "trade",
                );
            }
            Command::Horn => {
                if self.mode == Mode::Duel {
                    return Err("Im Duell greift dein Mitspieler an.".into());
                }
                if self.raid {
                    return Err("Die Gegner stehen bereits im Tal.".into());
                }
                if self.towns[0].envoy > 0 {
                    return Err("Warte auf die Rückkehr des Gesandten.".into());
                }
                self.invade();
            }
            Command::Surrender => self.end(1 - side, "surrender"),
            Command::Continue => return Err("Die Partie läuft noch.".into()),
        }
        if self.mode == Mode::Campaign && self.next_wave == 0 && !self.raid {
            self.next_wave = self.tick + 240 * HZ;
        }
        if reroute {
            self.reconnect(side);
            self.reroute();
        }
        self.towns[side].census(army);
        Ok(())
    }

    fn fortify(&mut self, side: usize, a: Point, b: Point, kind: Fort) -> Result<(), String> {
        let d = distance(a, b);
        let max = if kind == Fort::Gate { 4.5 } else { 24. };
        if !(1.4..=max).contains(&d) {
            return Err(format!("Ziehe einen Abschnitt von 1,4 bis {max} m."));
        }
        let n = if kind == Fort::Gate {
            1
        } else {
            (d / 2.).round().max(1.) as u32
        };
        let g = ground(self.land);
        let checks = (d * 2.).ceil() as u32;
        for i in 1..checks {
            let at = lerp(a, b, i as f32 / checks as f32);
            can_place(&self.towns, side, g, at, 0.1, true)?;
            if self
                .squads
                .iter()
                .any(|u| u.hp > 0 && u.side != side && distance(u.at, at) < 2.5)
            {
                return Err("Zu nah an feindlichen Truppen.".into());
            }
        }
        let t = &mut self.towns[side];
        if t.walls.len() + n as usize > 240 {
            return Err("Zu viele Mauersegmente.".into());
        }
        t.pay(kind.price(d))?;
        for i in 0..n {
            t.walls.push(Wall {
                id: self.next_id,
                kind,
                hp: kind.hp(),
                open: false,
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
            if !b.kind.needs_worker() {
                continue;
            }
            let blocked = b.path.windows(2).any(|e| {
                let steps = (distance(e[0], e[1]) * 2.).ceil().max(1.) as u32;
                (0..steps).any(|k| {
                    let p = lerp(e[0], e[1], k as f32 / steps as f32);
                    t.walls
                        .iter()
                        .any(|w| w.kind != Fort::Gate && segment_dist(p, w.a, w.b) < 0.55)
                        || t.buildings.iter().flatten().any(|o| {
                            o.at != b.at
                                && o.kind != Kind::Market
                                && distance(o.at, p) < o.kind.radius() - 0.4
                        })
                })
            });
            if b.travel == 0 || blocked {
                let grid = grid.get_or_insert_with(|| {
                    Grid::new(ground(self.land), &self.towns, side, Travel::Supply)
                });
                updates.push((i, grid.route(square(side), b.at)));
            }
        }
        for (i, path) in updates {
            let t = &mut self.towns[side];
            let b = t.buildings[i].as_mut().unwrap();
            if let Some(mut path) = path {
                path.push(b.at);
                b.path = path;
                b.travel = town::travel_time(&b.path, &t.paving);
            } else {
                b.travel = 0;
            }
        }
    }

    fn invade(&mut self) {
        self.raid = true;
        self.wave += 1;
        self.next_wave = 0;
        let count = match self.wave {
            1 => 2,
            2 => 4,
            _ => 6,
        };
        let mut ids = vec![];
        for i in 0..count {
            let kind = if i == count - 1 && self.wave >= 3 {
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
            for side in 0..if self.mode == Mode::Duel { 2 } else { 1 } {
                let army = self.army(side).0;
                let mut finished = vec![];
                if let Some(job) = self.towns[side].tick(self.tick, army, &mut finished) {
                    self.muster(side, job);
                    self.note(side, format!("{} bereit.", job.order().name), "ready");
                }
                for kind in finished {
                    self.note(
                        side,
                        format!("{} fertiggestellt.", kind.plan().name),
                        "ready",
                    );
                }
                let n = self.army(side).0;
                self.towns[side].census(n);
            }
            if self.tick == self.truce {
                self.note(2, "Der Waffenstillstand endet.", "warning");
            }
            if self.mode == Mode::Campaign {
                let t = &mut self.towns[0];
                if t.envoy > 0 {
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
                if self.next_wave != 0 && self.tick >= self.next_wave && self.towns[0].envoy == 0 {
                    self.invade();
                }
            }
            let walls = [self.towns[0].walls.len(), self.towns[1].walls.len()];
            self.battle();
            for (side, n) in walls.into_iter().enumerate() {
                if self.towns[side].walls.len() != n {
                    self.reconnect(side);
                }
                if self.towns[side].castle == 0 {
                    self.end(1 - side, "castle");
                    return;
                }
            }
            if self.raid && !self.squads.iter().any(|s| s.side == 1) {
                self.raid = false;
                credit(&mut self.towns[0].stock, [0, 0, 0, 0, 0, 2, 6]);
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
    if let Some(s) = save {
        return Game::restore(s);
    }
    let mode = match mode {
        "campaign" => Mode::Campaign,
        "free" => Mode::Free,
        "duel" => Mode::Duel,
        _ => return Err("Unbekannter Modus.".into()),
    };
    Ok(Game::new(mode, landscape(land)?))
}
pub fn landscape(name: &str) -> Result<Landscape, String> {
    match name {
        "aue" => Ok(Landscape::Aue),
        "forst" => Ok(Landscape::Forst),
        _ => Err("Unbekannte Karte.".into()),
    }
}
pub fn apply(game: &mut Game, side: usize, command: &str) -> Result<(), String> {
    let cmd = serde_json::from_str(command).map_err(|_| "Ungültiger Befehl.")?;
    game.command(side, cmd)
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub struct Engine(Game);
    #[wasm_bindgen]
    impl Engine {
        #[wasm_bindgen(constructor)]
        pub fn new(mode: &str, land: &str, save: Option<String>) -> Result<Self, String> {
            Ok(Self(configured(mode, land, save.as_deref())?))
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
            catalog(self.0.land)
        }
    }
}
