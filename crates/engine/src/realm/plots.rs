//! Some people do not write first. They creep up at night with torches, run
//! off with the flour, hide in barrels or carry away the master builder.
//! None of it ends a game, and an attentive lord can turn each of them
//! around. The one raid of his own is the supply train of a declared foe.
use super::raids::{approach, spawn};
use super::*;
use crate::navigation::{Grid, Travel};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ruse {
    Thieves,
    Casks,
    Torches,
    Hostage,
}
use Ruse::*;
/// Whoever knows only thieves is not yet worth a barrel.
const TURNS: [Ruse; 7] = [Thieves, Casks, Hostage, Torches, Thieves, Casks, Torches];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    /// On the way to their prey.
    Creeping,
    /// Filling sacks, or striking sparks.
    Busy,
    Fleeing,
    /// Somebody expects an answer from the lord.
    Asking,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plot {
    pub id: u32,
    pub kind: Ruse,
    pub step: Move,
    pub begun: u32,
    pub until: u32,
    /// The door they are after, the wagon at the gate or the prison.
    pub at: Point,
    pub site: Option<usize>,
    pub place: Option<usize>,
    pub men: Vec<u32>,
    /// How many of them set out.
    pub band: u32,
    /// Somebody has raised the alarm. Until then only a sharp eye helps.
    pub seen: bool,
    pub toil: u32,
    pub sack: Goods,
    /// Coins for the prisoner. Below zero they would rather pay you.
    pub ransom: i32,
    pub clue: usize,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blaze {
    pub site: usize,
    pub at: Point,
    /// At a hundred the roof comes down.
    pub heat: u32,
}
/// Bread and bolts for the host of a declared foe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Convoy {
    pub lord: usize,
    pub at: Point,
    pub road: Vec<Point>,
    pub guards: Vec<u32>,
    /// Oxen in no hurry. They only have to be there before the host.
    pub pace: f32,
    pub load: Goods,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plots {
    pub next: u32,
    pub count: u32,
    pub current: Option<Plot>,
    pub blazes: Vec<Blaze>,
    pub convoy: Option<Convoy>,
    /// The feud whose train has already left, by the tick of its letter.
    pub sent: u32,
    pub foiled: u32,
}

/// What the watchman notices about the wagon, and whether he should worry.
const CLUES: [(&str, bool); 8] = [
    ("Eines der Fässer hat gerade geniest.", true),
    (
        "Aus dem dritten Fass tropft es. Der Torwächter hat gekostet: Apfelwein.",
        false,
    ),
    (
        "Der Händler nennt seine Ware Heringe. Riechen kann man davon nichts.",
        true,
    ),
    (
        "Der Händler kennt jeden Wirt der Mark beim Namen und schuldet keinem etwas.",
        false,
    ),
    (
        "Die Fässer sind leicht zu heben, sagt der Händler. Vier Ochsen ziehen daran und schwitzen.",
        true,
    ),
    (
        "Zwei Hunde folgen dem Wagen seit Erlenheim und lassen die Räucherwürste nicht aus den Augen.",
        false,
    ),
    (
        "Die Fässer haben Luftlöcher. Der Wein müsse atmen, sagt der Händler.",
        true,
    ),
    (
        "Der Händler besteht darauf, dass jemand jedes Fass prüft. Er ist sehr stolz auf sein Kraut.",
        false,
    ),
];
/// The clue with the cold.
const SNEEZE: usize = 0;
/// Peace between two pieces of mischief, by severity.
const LULL: [u32; 3] = [280 * HZ, 200 * HZ, 145 * HZ];
const PATIENCE: u32 = 60 * HZ;
/// The kidnappers lose heart step by step.
const NERVES: u32 = 22 * HZ;
const BOUNTY: i32 = 6;

pub(super) fn catalog() -> serde_json::Value {
    let clues: Vec<_> = CLUES.iter().map(|c| c.0).collect();
    json!({"clues":clues,"patience":PATIENCE,"nerves":NERVES,"bounty":BOUNTY})
}
/// The same night the sky shows, a little shortened at both ends.
fn dark(tick: u32) -> bool {
    (1650..3300).contains(&(tick % 6000))
}
fn alive(game: &Game, men: &[u32]) -> u32 {
    game.squads
        .iter()
        .filter(|u| u.hp > 0 && men.contains(&u.id))
        .count() as u32
}
/// Room for a wagon and its ox near the gate, away from doors and walls.
fn parking(game: &Game) -> Point {
    let g = game.ground();
    let grid = Grid::new(g, &game.towns, 0, Travel::March);
    let home = gate(0);
    let roomy = |p: Point| {
        let houses = game.towns[0].buildings.iter().flatten();
        g.index(p).is_some()
            && g.area(p, 1.7).all(|i| grid.open(g.point(i)))
            && houses
                .map(|b| distance(b.at, p) - b.kind.radius())
                .all(|d| d > 1.8)
            && grid.route(home, p).is_some_and(|w| w.len() < 40)
    };
    let mut ring = (4..13).flat_map(|r| {
        // In front of the gate first, then further round to both sides.
        (0..12).map(move |k| {
            let turn = (k + 1) / 2 * if k % 2 == 0 { 1 } else { -1 };
            let (s, c) = (0.35 + turn as f32 * TAU / 12.).sin_cos();
            [home[0] + s * r as f32 * 0.75, home[1] + c * r as f32 * 0.75]
        })
    });
    ring.find(|&p| roomy(p)).unwrap_or(home)
}
/// A company of the house, on its feet, within so many paces.
fn guard_near(game: &Game, at: Point, r: f32) -> usize {
    game.squads
        .iter()
        .filter(|u| {
            u.side == 0
                && u.hp > 0
                && !u.kind.engine()
                && u.entrance.is_none()
                && distance(u.at, at) < r
        })
        .count()
}

impl Plots {
    pub(super) fn valid(&self, game: &Game) -> bool {
        let g = game.ground();
        let inside = |p: Point| g.index(p).is_some();
        let sites = game.towns[0].buildings.len();
        self.count < 1_000_000
            && self.foiled <= self.count + 1_000_000
            && self.blazes.len() <= 8
            && self
                .blazes
                .iter()
                .all(|b| b.site < sites && b.heat <= 100 && inside(b.at))
            && self.current.as_ref().is_none_or(|p| {
                p.men.len() <= 6
                    && p.band <= 6
                    && p.begun <= game.tick
                    && p.clue < CLUES.len()
                    && p.site.is_none_or(|i| i < sites)
                    && p.place.is_none_or(|i| i < PLACES.len())
                    && p.ransom.abs() <= 1000
                    && p.sack.iter().all(|&n| n <= LIMIT)
                    && inside(p.at)
            })
            && self.convoy.as_ref().is_none_or(|c| {
                c.lord < 5
                    && c.guards.len() <= 4
                    && (0.01..=0.2).contains(&c.pace)
                    && c.load.iter().all(|&n| n <= LIMIT)
                    && c.road.len() <= g.cm.len()
                    && c.road.iter().all(|&p| inside(p))
                    && inside(c.at)
            })
    }
    /// The master builder sits in a robbers' den and finds fault with it.
    pub(crate) fn captive(&self) -> bool {
        self.current.as_ref().is_some_and(|p| p.kind == Hostage)
    }
    /// Where the steward should send somebody, if he has noticed at all.
    pub(super) fn trouble(&self, game: &Game) -> Option<Point> {
        let men = self
            .current
            .as_ref()
            .filter(|p| p.seen && p.step != Move::Asking)
            .and_then(|p| {
                game.squads
                    .iter()
                    .find(|u| u.hp > 0 && p.men.contains(&u.id))
                    .map(|u| u.at)
            });
        men.or_else(|| self.blazes.first().map(|b| b.at))
    }
}

impl Realm {
    fn den(&self, game: &Game, goal: Point) -> Option<usize> {
        let places = &game.ground().places;
        (0..PLACES.len())
            .filter(|&i| PLACES[i].kind == Camp && !self.visits[i].claimed)
            .min_by_key(|&i| (distance(places[i].at, goal) * 100.) as u32)
    }

    pub(super) fn plot_step(&mut self, game: &mut Game) {
        self.convoy_step(game);
        if !game.tick.is_multiple_of(HZ) {
            return;
        }
        self.fire_step(game);
        let trial = usize::from(game.trial.min(2));
        if self.plots.current.is_some() {
            self.pursue(game, trial);
            return;
        }
        if self.plots.next == 0 {
            // An empty barn attracts nobody.
            if self.chapter >= 7 && game.tick >= 300 * HZ {
                self.plots.next = game.tick + [150, 100, 60][trial] * HZ;
            }
            return;
        }
        if game.tick < self.plots.next
            || self.attack.is_some()
            || self.besieged()
            || self.overshadowed(game.tick)
            || game.squads.len() >= 52
        {
            return;
        }
        let turn = self.plots.count as usize;
        let list = (0..TURNS.len()).map(|k| TURNS[(turn + k) % TURNS.len()]);
        for kind in list {
            if self.hatch(game, kind, trial) {
                self.plots.count += 1;
                return;
            }
        }
        self.plots.next = game.tick + 30 * HZ;
    }

    fn hatch(&mut self, game: &mut Game, kind: Ruse, trial: usize) -> bool {
        let mut p = Plot {
            id: self.plots.count + 1,
            kind,
            step: Move::Creeping,
            begun: game.tick,
            until: game.tick + 150 * HZ,
            at: gate(0),
            site: None,
            place: None,
            men: vec![],
            band: 0,
            seen: false,
            toil: 0,
            sack: EMPTY,
            ransom: 0,
            clue: 0,
        };
        match kind {
            Thieves | Torches => {
                if kind == Torches && !dark(game.tick) {
                    return false;
                }
                let Some((site, at)) = self.prey(game, kind) else {
                    return false;
                };
                let Some(den) = self.den(game, at) else {
                    return false;
                };
                let band = 2 + u32::from(trial == 2 || trial == 1 && game.tick > 2 * YEAR);
                let hp = [42, 54, 64][trial];
                for k in 0..band {
                    // A house behind closed walls is left in peace.
                    let Some((from, path)) = approach(game, den, at, 25. + k as f32 * 1.6) else {
                        break;
                    };
                    p.men.push(spawn(game, from, Job::Spear, hp, true));
                    game.squads.last_mut().unwrap().path = path;
                }
                if p.men.is_empty() {
                    return false;
                }
                p.band = p.men.len() as u32;
                p.site = Some(site);
                p.place = Some(den);
                p.at = at;
            }
            Casks => {
                if dark(game.tick) {
                    return false;
                }
                p.step = Move::Asking;
                p.seen = true;
                p.until = game.tick + PATIENCE;
                p.at = parking(game);
                // Never twice the same story in a row, and no fixed rhythm.
                p.clue = (self.plots.count as usize * 5 + game.seed as usize) % CLUES.len();
                self.record(
                    game,
                    "Ein Wagen mit zwölf Fässern steht vor dem Tor und bittet um Einlass.",
                    None,
                    "ready",
                );
            }
            Hostage => {
                // Kunz wrote the notes. He has given his word since.
                if self.feuds.foes[0].sworn {
                    return false;
                }
                let Some(m) = self.works.master else {
                    return false;
                };
                let Some(den) = self.den(game, gate(0)) else {
                    return false;
                };
                self.know(game, den);
                let spot = game.place(den);
                if !game
                    .squads
                    .iter()
                    .any(|u| u.side == 1 && u.hp > 0 && distance(u.at, spot.at) < 10.)
                {
                    self.summon_guards(game, den);
                }
                p.step = Move::Asking;
                p.seen = true;
                p.place = Some(den);
                p.at = spot.door();
                p.ransom = 14 + 5 * trial as i32;
                p.until = game.tick + ((p.ransom + BOUNTY) as u32).div_ceil(4) * NERVES;
                self.record(
                    game,
                    format!(
                        "{} ist auf dem Heimweg verschwunden. Ein Zettel am Tor verlangt Lösegeld.",
                        works::name(m)
                    ),
                    Some(den),
                    "warning",
                );
            }
        }
        self.plots.current = Some(p);
        true
    }

    /// Thieves like a full store. Incendiaries like a lonely roof.
    fn prey(&self, game: &Game, kind: Ruse) -> Option<(usize, Point)> {
        let t = &game.towns[0];
        let guarded = |at: Point| {
            let posts = t
                .buildings
                .iter()
                .flatten()
                .filter(|b| matches!(b.kind, Kind::Tower | Kind::Castle) && b.built())
                .map(|b| b.at);
            let men = game
                .squads
                .iter()
                .filter(|u| u.side == 0 && u.hp > 0)
                .map(|u| u.at);
            posts
                .chain(men)
                .map(|p| distance(p, at))
                .fold(99f32, f32::min)
        };
        t.buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref()?;
                if !b.built() || b.disruption > 0 {
                    return None;
                }
                let (good, _) = b.yields(true)?;
                let score = match kind {
                    Thieves if t.stock[good] < 8 => return None,
                    Thieves => t.stock[good] as f32 * WORTH[good],
                    _ if matches!(
                        b.kind,
                        Kind::Quarry
                            | Kind::Mine
                            | Kind::Woodcutter
                            | Kind::Fisher
                            | Kind::Vineyard
                            | Kind::Tannery
                            | Kind::Hunter
                    ) =>
                    {
                        return None;
                    }
                    _ => guarded(b.at),
                };
                Some((i, b.at, (score * 10.) as u32))
            })
            .max_by_key(|b| (b.2, std::cmp::Reverse(b.0)))
            .map(|b| (b.0, b.1))
    }

    fn pursue(&mut self, game: &mut Game, trial: usize) {
        let mut p = self.plots.current.take().unwrap();
        if p.step == Move::Asking {
            self.wait_for_word(game, p, trial);
            return;
        }
        let left = alive(game, &p.men);
        if left == 0 {
            self.foil(game, p, trial);
            return;
        }
        if !p.seen && self.noticed(game, &p) {
            p.seen = true;
            let name = self.prey_name(game, &p);
            self.record(
                game,
                match p.kind {
                    Torches => format!("Fackeln in der Nacht! Ihr Ziel: {name}."),
                    _ => format!(
                        "{} Ungebetener Besuch: {name}.",
                        vary(
                            game.tick,
                            &[
                                "Ein Hund schlägt an.",
                                "Die Gänse schreien.",
                                "Jemand ist über einen Eimer gefallen.",
                                "Im Dunkeln flüstert es, und nicht leise.",
                            ]
                        )
                    ),
                },
                None,
                "warning",
            );
        }
        match p.step {
            Move::Creeping | Move::Busy => {
                let there = game
                    .squads
                    .iter()
                    .any(|u| u.hp > 0 && p.men.contains(&u.id) && distance(u.at, p.at) < 3.2);
                if there && guard_near(game, p.at, 4.) == 0 {
                    p.step = Move::Busy;
                    p.toil += 1;
                    if p.toil >= 6 {
                        self.strike_and_run(game, &mut p);
                    }
                } else if game.tick >= p.until {
                    self.scatter(game, &mut p);
                } else {
                    for id in &p.men {
                        let stuck = game.squads.iter().any(|u| {
                            u.id == *id && u.hp > 0 && u.path.is_empty() && u.post.is_none()
                        });
                        if stuck && !there {
                            let _ = game.march(1, &[*id], p.at, None);
                        }
                    }
                }
            }
            _ => {
                let home = p.place.map_or(gate(0), |i| game.place(i).door());
                let men = |u: &&Squad| u.hp > 0 && p.men.contains(&u.id);
                let safe = game
                    .squads
                    .iter()
                    .filter(men)
                    .any(|u| distance(u.at, home) < 7.);
                // Behind a closed gate even a barrel has no way out.
                let trapped = game.squads.iter().filter(men).all(|u| u.path.is_empty());
                if trapped && !safe {
                    if game.tick >= p.until {
                        game.squads.retain(|u| !p.men.contains(&u.id));
                        self.foil(game, p, trial);
                        return;
                    }
                    self.head_home(game, &p);
                } else if safe || game.tick >= p.until {
                    self.escape(game, p, trial);
                    return;
                }
            }
        }
        self.plots.current = Some(p);
    }

    /// Guards see farther than the miller's dog, towers farther still.
    fn noticed(&self, game: &Game, p: &Plot) -> bool {
        game.squads
            .iter()
            .filter(|u| u.hp > 0 && p.men.contains(&u.id))
            .any(|m| {
                guard_near(game, m.at, 11.) > 0
                    || game.towns[0].buildings.iter().flatten().any(|b| {
                        b.built()
                            && distance(b.at, m.at)
                                < match b.kind {
                                    Kind::Castle => 15.,
                                    Kind::Tower => 14.,
                                    _ => 5.,
                                }
                    })
            })
    }
    fn prey_name(&self, game: &Game, p: &Plot) -> String {
        p.site
            .and_then(|i| game.towns[0].buildings.get(i)?.as_ref())
            .map_or("Die Burg".into(), |b| b.kind.plan_in(true).name.to_string())
    }

    fn strike_and_run(&mut self, game: &mut Game, p: &mut Plot) {
        let site = p.site.filter(|&i| {
            game.towns[0].buildings[i]
                .as_ref()
                .is_some_and(|b| b.at == p.at && b.built())
        });
        let name = self.prey_name(game, p);
        if p.kind == Torches {
            if let Some(site) = site {
                let b = game.towns[0].buildings[site].as_mut().unwrap();
                b.disruption = 3 * HZ;
                self.plots.blazes.push(Blaze {
                    site,
                    at: p.at,
                    heat: 25,
                });
                self.record(
                    game,
                    format!("Es brennt: {name}! Alle Eimer her!"),
                    None,
                    "warning",
                );
            }
        } else {
            let t = &mut game.towns[0];
            let wanted: Vec<_> = if p.kind == Casks {
                vec![(COINS, 3), (SWORDS, 3), (CROSSBOWS, 3), (HALBERDS, 3)]
            } else {
                site.and_then(|i| t.buildings[i].as_ref()?.yields(true))
                    .map(|y| (y.0, 3))
                    .into_iter()
                    .collect()
            };
            for (good, share) in wanted {
                let n = (t.stock[good] / share).min(8 * p.band);
                t.stock[good] -= n;
                t.spent[good] += n;
                p.sack[good] += n;
            }
            let list = listing(p.sack);
            p.seen = true;
            self.record(
                game,
                if list.is_empty() {
                    "Die Diebe fanden nur Mäuse und ziehen beleidigt ab.".into()
                } else {
                    format!("Haltet die Diebe! Sie rennen davon. In den Säcken: {list}.")
                },
                None,
                "warning",
            );
        }
        self.scatter(game, p);
    }
    /// A full sack is heavy. Horsemen catch up with ease, men on foot must
    /// cut off the way.
    fn scatter(&mut self, game: &mut Game, p: &mut Plot) {
        p.step = Move::Fleeing;
        p.until = game.tick + 90 * HZ;
        self.head_home(game, p);
    }
    fn head_home(&self, game: &mut Game, p: &Plot) {
        let home = p.place.map_or(gate(0), |i| game.place(i).door());
        for id in &p.men {
            let free = game.march(1, &[*id], home, None).is_ok();
            if let Some(u) = game.squads.iter_mut().find(|u| u.id == *id && u.hp > 0) {
                u.routed = free;
                u.formation = crate::Formation::Shield;
            }
        }
    }
    fn close(&mut self, game: &mut Game, trial: usize) {
        self.plots.next = game.tick + LULL[trial] + self.plots.count * 37 % 60 * HZ;
    }
    fn foil(&mut self, game: &mut Game, p: Plot, trial: usize) {
        credit(&mut game.towns[0].stock, p.sack);
        let purse = with(EMPTY, COINS, 2 + p.band);
        credit(&mut game.towns[0].stock, purse);
        self.plots.foiled += 1;
        self.renown += 2;
        self.favour.saved = Some(game.tick);
        let list = listing(p.sack);
        self.record(
            game,
            match (p.kind, list.is_empty()) {
                (Torches, _) => {
                    "Die Nachtbrenner sind gefasst. Ihre Fackeln leuchten nun am Tor.".into()
                }
                (Casks, true) => {
                    "Das Fass ist leer, die Burg ist sicher. Der Wagen bleibt hier.".into()
                }
                (_, true) => vary(
                    game.tick,
                    &[
                        "Die Diebe sind gefasst, noch ehe ein Sack voll war.",
                        "Die Diebe sind gefasst. Einer behauptet, er habe nur das Schloss geprüft.",
                        "Die Diebe sind gefasst. Ihre Säcke behält der Müller, es sind gute Säcke.",
                    ],
                )
                .into(),
                _ => format!("Eingeholt! {list} liegen wieder in der Kammer."),
            },
            None,
            "ready",
        );
        self.close(game, trial);
    }
    fn escape(&mut self, game: &mut Game, p: Plot, trial: usize) {
        // Whatever the slow ones dropped on the road comes home.
        let away = alive(game, &p.men);
        let back = p
            .sack
            .map(|n| n * (p.band - away.min(p.band)) / p.band.max(1));
        credit(&mut game.towns[0].stock, back);
        game.squads.retain(|u| !p.men.contains(&u.id));
        let mut gone = p.sack;
        for (g, b) in gone.iter_mut().zip(back) {
            *g -= b;
        }
        if gone.iter().any(|&n| n > 0) {
            let text = format!(
                "Die Diebe sind entkommen. Es fehlen {}. Ihre Spur führt zum Lager {}.",
                listing(gone),
                p.place.map_or("im Wald", |i| PLACES[i].name)
            );
            if let Some(i) = p.place {
                self.know(game, i);
            }
            self.record(game, text, p.place, "warning");
        } else if p.kind != Torches {
            game.note(0, "Die Diebe machen sich mit leeren Säcken davon.", "ready");
        }
        self.close(game, trial);
    }

    /// Every helping hand counts. A company at the well counts most.
    fn fire_step(&mut self, game: &mut Game) {
        let mut out = vec![];
        for mut b in std::mem::take(&mut self.plots.blazes) {
            let t = &mut game.towns[0];
            let Some(house) = t.buildings[b.site].as_mut().filter(|h| h.at == b.at) else {
                continue;
            };
            house.disruption = house.disruption.max(3 * HZ);
            let kind = house.kind;
            let neighbours = u32::from(t.residents >= 10);
            let rain = self.sky.quench(usize::from(game.trial.min(2)));
            let help = neighbours + rain + 5 * guard_near(game, b.at, 8.).min(2) as u32;
            b.heat = (b.heat + 2).saturating_sub(help).min(100);
            if b.heat == 0 {
                let t = &mut game.towns[0];
                t.buildings[b.site].as_mut().unwrap().disruption = 20 * HZ;
                self.renown += 1;
                self.record(
                    game,
                    format!(
                        "{}: Das Feuer ist aus. {}",
                        kind.plan_in(true).name,
                        vary(
                            game.tick,
                            &[
                                "Es riecht noch tagelang nach nassem Hund.",
                                "Der Hausherr war nicht versichert, das ist noch nicht erfunden.",
                                "Der letzte Eimer traf den Vogt.",
                            ]
                        )
                    ),
                    None,
                    "ready",
                );
                continue;
            }
            if b.heat < 100 {
                out.push(b);
                continue;
            }
            self.burn_down(game, b.site, kind);
        }
        self.plots.blazes = out;
    }
    fn burn_down(&mut self, game: &mut Game, site: usize, kind: Kind) {
        let name = kind.plan_in(true).name;
        self.favour.sacked = Some(game.tick);
        let t = &mut game.towns[0];
        // Gentle years spare the walls, and nobody loses his last forester.
        let only = t
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind == kind)
            .count()
            == 1;
        let sworn = t.buildings[site].as_ref().unwrap().guild.is_some();
        if game.trial == 0 || sworn || only && kind == Kind::Smithy {
            t.buildings[site].as_mut().unwrap().disruption = 120 * HZ;
            self.record(
                game,
                format!("{name}: Das Dach ist verbrannt. Die Arbeit ruht zwei Minuten."),
                None,
                "warning",
            );
            return;
        }
        t.buildings[site] = None;
        let half = kind.plan_in(true).price.map(|n| n / 2);
        if game.trial == 1 {
            credit(&mut t.stock, half);
        }
        self.record(
            game,
            if game.trial == 1 {
                format!(
                    "{name}: niedergebrannt. Balken und Steine reichen für einen halben Neubau."
                )
            } else {
                format!("{name}: bis auf den Grund niedergebrannt.")
            },
            None,
            "warning",
        );
        game.reroute();
    }

    fn wait_for_word(&mut self, game: &mut Game, mut p: Plot, trial: usize) {
        if p.kind == Casks {
            if game.tick >= p.until {
                game.note(0, "Der Fasshändler ist weitergezogen.", "trade");
                self.close(game, trial);
            } else {
                self.plots.current = Some(p);
            }
            return;
        }
        let name = self.works.master.map_or("Der Baumeister", works::name);
        if self.feuds.foes[0].sworn {
            self.record(
                game,
                format!("Kunz hält Wort. {name} ist wieder da, samt Entschuldigung und einem halben Schinken."),
                None,
                "ready",
            );
            self.close(game, trial);
            return;
        }
        let den = p.place.unwrap();
        let spot = game.place(den).at;
        let held = game
            .squads
            .iter()
            .any(|u| u.side == 1 && u.hp > 0 && distance(u.at, spot) < 10.);
        if self.visits[den].claimed || !held && Self::here(game, den) {
            self.renown += 4;
            self.plots.foiled += 1;
            self.favour.saved = Some(game.tick);
            self.record(
                game,
                format!(
                    "{name} ist frei! Zum Dank gibt es eine Liste mit den Mängeln des Räuberlagers."
                ),
                Some(den),
                "ready",
            );
            self.close(game, trial);
            return;
        }
        if (game.tick - p.begun).is_multiple_of(NERVES) && game.tick > p.begun {
            p.ransom = (p.ransom - 4).max(-BOUNTY);
        }
        if game.tick >= p.until || p.ransom == -BOUNTY {
            credit(&mut game.towns[0].stock, with(EMPTY, COINS, BOUNTY as u32));
            self.linden.mark(linden::Event::PaidBack);
            self.record(
                game,
                format!("Die Räuber bringen {name} zurück und legen {BOUNTY} Taler dazu. Sie bitten nur um Ruhe."),
                None,
                "ready",
            );
            self.close(game, trial);
            return;
        }
        self.plots.current = Some(p);
    }

    /// 0 accepts, 1 looks closer, 2 declines.
    pub(super) fn parley(&mut self, game: &mut Game, choice: usize) -> Result<(), String> {
        let trial = usize::from(game.trial.min(2));
        let p = self
            .plots
            .current
            .clone()
            .filter(|p| p.step == Move::Asking)
            .ok_or("Niemand wartet auf Eure Antwort.")?;
        if p.kind == Hostage {
            if choice != 0 {
                return Err("Diese Antwort versteht hier keiner.".into());
            }
            let price = with(EMPTY, COINS, p.ransom.max(0) as u32);
            game.towns[0].pay(price)?;
            let name = self.works.master.map_or("Der Baumeister", works::name);
            self.plots.current = None;
            self.record(
                game,
                format!("{name} ist zurück. Das Räuberlager, heißt es, habe keinen einzigen rechten Winkel."),
                None,
                "ready",
            );
            self.close(game, trial);
            return Ok(());
        }
        let false_barrels = CLUES[p.clue].1;
        match (choice, false_barrels) {
            (0, false) => {
                credit(
                    &mut game.towns[0].stock,
                    with(with(EMPTY, BREAD, 10), PITCH, 2),
                );
                self.favour.feasted = Some(game.tick);
                self.record(
                    game,
                    "Der Fasshändler war ehrlich. Es gibt Räucherwurst für alle und zwei Fässer Pech für die Burg.",
                    None,
                    "trade",
                );
            }
            (1, _) if guard_near(game, gate(0), 14.) == 0 => {
                return Err("Zum Nachsehen braucht es einen Trupp am Tor.".into());
            }
            (1, false) => {
                credit(&mut game.towns[0].stock, with(EMPTY, BREAD, 3));
                self.record(
                    game,
                    "In den Fässern ist genau das, was er sagt. Der Händler zieht gekränkt weiter und lässt eine Kostprobe da.",
                    None,
                    "trade",
                );
            }
            (0, true) | (1, true) => {
                let open = choice == 0;
                if !open && p.clue == SNEEZE {
                    self.linden.mark(linden::Event::Sneeze);
                }
                let mut p = p;
                p.step = Move::Busy;
                p.until = game.tick + 60 * HZ;
                p.at = gate(0);
                p.site = None;
                p.place = self.den(game, gate(0));
                p.band = if open { 3 } else { 2 };
                let hp = if open { [66, 84, 100][trial] } else { 46 };
                for k in 0..p.band {
                    let at = [gate(0)[0] + k as f32 * 0.9 - 0.9, gate(0)[1] + 1.];
                    p.men.push(spawn(game, at, Job::Sword, hp, true));
                }
                self.record(
                    game,
                    if open {
                        "Die Deckel fliegen! Aus den Fässern springen Schwertknechte mitten in den Hof."
                    } else {
                        "Der Spieß klopft ans Fass, und das Fass sagt „Autsch“. Heraus mit Euch!"
                    },
                    None,
                    "warning",
                );
                self.plots.current = Some(p);
                return Ok(());
            }
            (2, _) => game.note(
                0,
                if false_barrels {
                    "Der Wagen wendet. Eines der Fässer flucht leise."
                } else {
                    "Der Fasshändler zuckt mit den Schultern und fährt zum nächsten Herrn."
                },
                "trade",
            ),
            _ => return Err("Diese Antwort versteht hier keiner.".into()),
        }
        self.plots.current = None;
        self.close(game, trial);
        Ok(())
    }

    fn convoy_step(&mut self, game: &mut Game) {
        let feud = self
            .feuds
            .current
            .as_ref()
            .filter(|f| f.stage == Advance::Declared)
            .map(|f| (f.lord, f.declared));
        let Some((lord, declared)) = feud else {
            if let Some(c) = self.plots.convoy.take() {
                game.squads.retain(|u| !c.guards.contains(&u.id));
            }
            return;
        };
        let Some(mut c) = self.plots.convoy.take() else {
            if self.plots.sent != declared.max(1) && game.tick >= declared + 10 * HZ {
                self.plots.sent = declared.max(1);
                self.dispatch_train(game, lord);
            }
            return;
        };
        // The carter stops as soon as blades are drawn.
        if guard_near(game, c.at, 6.) == 0
            && let Some(&next) = c.road.first()
        {
            let d = distance(c.at, next);
            if d <= c.pace {
                c.at = next;
                c.road.remove(0);
            } else {
                c.at = lerp(c.at, next, c.pace / d);
            }
        }
        if game.tick.is_multiple_of(2 * HZ) {
            for (k, id) in c.guards.iter().enumerate() {
                let beside = [c.at[0] + k as f32 * 1.8 - 0.9, c.at[1] + 1.1];
                let lags = game.squads.iter().any(|u| {
                    u.id == *id && u.hp > 0 && u.post.is_none() && distance(u.at, c.at) > 2.4
                });
                if lags && game.march(1, &[*id], beside, None).is_err() {
                    let _ = game.march(1, &[*id], c.at, None);
                }
            }
        }
        let guarded = game
            .squads
            .iter()
            .any(|u| u.hp > 0 && c.guards.contains(&u.id) && distance(u.at, c.at) < 12.);
        if !guarded && guard_near(game, c.at, 5.) > 0 {
            credit(&mut game.towns[0].stock, c.load);
            self.linden.mark(linden::Event::Train);
            game.squads.retain(|u| !c.guards.contains(&u.id));
            let f = self.feuds.current.as_mut().unwrap();
            // Two companies turn back for want of breakfast.
            for _ in 0..2 {
                if f.host.iter().filter(|j| !j.engine()).count() > 1
                    && let Some(k) = f.host.iter().rposition(|j| !j.engine())
                {
                    f.host.remove(k);
                }
            }
            self.renown += 3;
            self.plots.foiled += 1;
            self.record(
                game,
                format!(
                    "Handstreich! Der Proviantzug gehört Euch: {}. {} muss mit weniger Leuten ausrücken.",
                    listing(c.load),
                    feud::name(lord)
                ),
                None,
                "ready",
            );
            return;
        }
        if c.road.is_empty() {
            game.squads.retain(|u| !c.guards.contains(&u.id));
            game.note(
                0,
                format!(
                    "Der Proviantzug ist angekommen. {} hat nun volle Kessel.",
                    feud::name(lord)
                ),
                "warning",
            );
            return;
        }
        self.plots.convoy = Some(c);
    }
    fn dispatch_train(&mut self, game: &mut Game, lord: usize) {
        let from = if lord == 0 {
            PLACES
                .iter()
                .position(|p| p.kind == Camp)
                .unwrap_or_default()
        } else {
            court::HEARTH[lord]
        };
        let start = game.place(from).door();
        // It waits for the host well outside the arrows of the keep.
        let Some((end, _)) = approach(game, from, gate(0), 26.) else {
            return;
        };
        let grid = Grid::new(game.ground(), &game.towns, 1, Travel::March);
        let Some(road) = grid.route(start, end) else {
            return;
        };
        if road.len() < 2 || game.squads.len() >= 52 {
            return;
        }
        let l = lord as u32;
        // Skip the far end of a long road. It must arrive before the host.
        let mut road = road;
        let length = |r: &[Point]| r.windows(2).map(|p| distance(p[0], p[1])).sum::<f32>();
        while road.len() > 2 && length(&road) > [95., 80., 58.][usize::from(game.trial.min(2))] {
            road.remove(0);
        }
        let time = self
            .feuds
            .current
            .as_ref()
            .map_or(1, |f| f.arrives.saturating_sub(feud::MUSTER + game.tick))
            .max(1);
        let pace = (length(&road) / (time as f32 * 0.8)).clamp(0.03, 0.12);
        let at = road.remove(0);
        let guards = [Job::Spear, if lord > 1 { Job::Halberd } else { Job::Spear }]
            .into_iter()
            .enumerate()
            .map(|(k, job)| {
                let hp = 58 + 6 * l + 8 * u32::from(game.trial.min(2));
                spawn(game, [at[0] + k as f32 * 0.8, at[1]], job, hp, true)
            })
            .collect();
        let mut load = with(with(EMPTY, BREAD, 10 + 3 * l), COINS, 5 + 3 * l);
        match lord {
            2 => load[CROSSBOWS] = 1,
            3 => load[SWORDS] = 1,
            4 => load[POWDER] = 6,
            _ => {}
        }
        self.reveal(at, 9., game.ground());
        self.plots.convoy = Some(Convoy {
            lord,
            at,
            road,
            guards,
            pace,
            load,
        });
        self.record(
            game,
            format!(
                "Kundschafter melden: {} lässt Proviant kommen. Nur zwei Trupps begleiten den Wagen.",
                feud::name(lord)
            ),
            None,
            "ready",
        );
    }
}

/// How gladly a thief carries it.
const WORTH: [f32; WARES] = [
    0.4, 0.2, 0.7, 1., 1.4, 2., 3., 0.2, 0.3, 0.5, 1.5, 0.3, 1.5, 0.6, 2., 3., 3., 3., 0.4, 0.5,
    2.5, 0.8, 3., 0.8, 0.8, 2., 2.,
];
pub(super) fn listing(goods: Goods) -> String {
    let parts: Vec<_> = goods
        .iter()
        .enumerate()
        .filter(|g| *g.1 > 0)
        .map(|(i, n)| format!("{n} {}", GOODS[i]))
        .collect();
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} und {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}
