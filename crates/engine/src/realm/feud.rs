//! Feuds are declared in writing. A lord names his price and the day of his
//! coming, gathers his host in plain sight and marches on the keep. He can
//! be paid, met at the walls or surprised in his own camp. Whoever has been
//! beaten often enough swears peace for good.
use super::raids::{approach, spawn};
use super::*;

#[derive(Serialize)]
struct Lord {
    key: &'static str,
    name: &'static str,
    /// Defeats until he swears peace.
    pride: u32,
    #[serde(skip)]
    host: &'static [Job],
    #[serde(skip)]
    least: usize,
    #[serde(skip)]
    oath: &'static str,
}
use Job::*;
const LORDS: [Lord; 5] = [
    Lord {
        key: "kunz",
        name: "Kunz Kahlfuß",
        pride: 2,
        host: &[Spear, Spear, Bow, Spear, Ram, Bow],
        least: 2,
        oath: "Kunz Kahlfuß schwört Urfehde. Seine besten Leute stehen nun in Eurem Dienst.",
    },
    Lord {
        key: "wulf",
        name: "Ritter Wulf von Krähenstein",
        pride: 2,
        host: &[Rider, Spear, Rider, Bow, Ram, Rider, Sword],
        least: 5,
        oath: "Wulf von Krähenstein schwört Urfehde. Er schenkt Euch eine Schar Reiter und verlangt die Feder zurück.",
    },
    Lord {
        key: "adelgund",
        name: "Gräfin Adelgund von Dornach",
        pride: 2,
        host: &[
            Crossbow, Halberd, Crossbow, Ram, Halberd, Crossbow, Sword, Halberd,
        ],
        least: 6,
        oath: "Adelgund von Dornach schwört Urfehde und schickt sechs Armbrüste. Sie seien ohnehin aus der Mode.",
    },
    Lord {
        key: "pankraz",
        name: "Abt Pankraz von Fettenau",
        pride: 2,
        host: &[
            Sword, Halberd, Sword, Bow, Ram, Spear, Sword, Crossbow, Halberd,
        ],
        least: 6,
        oath: "Abt Pankraz schwört Urfehde. Drei Wagen mit Würsten und Talern folgen, der vierte ging unterwegs verloren.",
    },
    Lord {
        key: "ottokar",
        name: "Herzog Ottokar der Eiserne",
        pride: 3,
        host: &[
            Sword, Halberd, Gun, Crossbow, Rider, Sword, Halberd, Ram, Gun, Rider, Sword,
        ],
        least: 7,
        oath: "Herzog Ottokar legt sein Schwert vor Euch nieder. Die Mark hat keinen Feind mehr, der schreiben kann.",
    },
];
/// Letter to letter, in quiet, usual and hard times.
const REST: [u32; 3] = [430 * HZ, 310 * HZ, 220 * HZ];
/// Letter to march.
const NOTICE: [u32; 3] = [220 * HZ, 165 * HZ, 125 * HZ];
/// How long the host stands in its camp before it marches.
pub(super) const MUSTER: u32 = 55 * HZ;
/// Beer or wine enough for a whole camp.
const TOAST: [(usize, u32); 2] = [(BEER, 20), (WINE, 10)];
/// What is left of a man the morning after, in percent.
const SOBER: u32 = 75;
const SIEGE: u32 = 210 * HZ;
const ROUT: u32 = 16 * HZ;

pub(super) fn name(lord: usize) -> &'static str {
    LORDS[lord].name
}
pub(super) fn catalog() -> serde_json::Value {
    json!({"lords":LORDS,"notice":NOTICE,"muster":MUSTER,"toast":TOAST,"sober":SOBER})
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Advance {
    /// The letter has arrived and the host is still at home.
    Declared,
    /// Tents by the road.
    Gathered,
    Marching,
}
/// What the steward is told to do with the watch until the feud is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tactic {
    /// Everybody to the gate when the host sets out.
    Gate,
    /// First the supply train on the road, then the gate.
    Train,
}
/// The bill of a battle, for the letter that follows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Toll {
    /// Own companies fit to fight when the host set out.
    pub stood: Vec<u32>,
    /// Those carried off the field since.
    pub fallen: Vec<u32>,
    pub foes: u32,
    pub slain: u32,
    /// The first piece of wall to fall, and how long that took.
    pub breach: Option<(Fort, Point, u32)>,
    pub lost: Goods,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feud {
    pub lord: usize,
    pub stage: Advance,
    /// The answer has been sent. Without one he comes all the same.
    pub defied: bool,
    pub demand: Goods,
    pub declared: u32,
    pub arrives: u32,
    pub until: u32,
    pub host: Vec<Job>,
    pub camp: Option<Point>,
    pub attackers: Vec<u32>,
    /// They have had their drink. Some of them have had two.
    #[serde(default)]
    pub tipsy: bool,
    #[serde(default)]
    pub plan: Option<Tactic>,
    #[serde(default)]
    pub toll: Toll,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Foe {
    pub met: u32,
    pub beaten: u32,
    pub paid: u32,
    pub sworn: bool,
    /// He took the keep last time and comes with fewer men.
    pub smug: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    /// He declares the feud.
    Declare,
    /// He took the money.
    Paid,
    /// He lost.
    Beaten,
    /// He won.
    Triumph,
    /// He swears peace.
    Oath,
}
/// The words themselves belong to the front end, which also speaks them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Missive {
    pub id: u32,
    pub lord: usize,
    pub tone: Tone,
    pub tick: u32,
    pub spoils: Goods,
    #[serde(default)]
    pub toll: Toll,
}
impl Toll {
    fn valid(&self, g: &Ground) -> bool {
        self.stood.len() <= MAX_ARMY
            && self.fallen.len() <= MAX_ARMY
            && self.lost.iter().all(|&n| n <= LIMIT)
            && self.breach.as_ref().is_none_or(|b| g.index(b.1).is_some())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feuds {
    pub foes: [Foe; 5],
    pub current: Option<Feud>,
    /// Tick of the next letter. Zero as long as nobody has heard of you.
    pub next: u32,
    pub count: u32,
    pub letter: Option<Missive>,
    pub routed: Vec<u32>,
    pub gone: u32,
}

impl Feuds {
    pub(super) fn valid(&self, game: &Game) -> bool {
        let g = game.ground();
        self.count < 1_000_000
            && self.routed.len() <= 16
            && self.letter.as_ref().is_none_or(|l| {
                l.lord < LORDS.len()
                    && l.tick <= game.tick
                    && l.spoils.iter().all(|&n| n <= LIMIT)
                    && l.toll.valid(g)
            })
            && self.current.as_ref().is_none_or(|f| {
                f.lord < LORDS.len()
                    && f.attackers.len() <= 16
                    && f.host.len() <= 16
                    && f.demand.iter().all(|&n| n <= LIMIT)
                    && f.declared <= game.tick
                    && f.toll.valid(g)
                    && f.camp.is_none_or(|p| g.index(p).is_some())
            })
    }
    fn write(&mut self, tick: u32, lord: usize, tone: Tone, spoils: Goods) {
        self.letter = Some(Missive {
            id: self.letter.as_ref().map_or(0, |l| l.id) + 1,
            lord,
            tone,
            tick,
            spoils,
            toll: Toll::default(),
        });
    }
    /// The first gap in the ring decides most sieges, so it is remembered.
    pub(crate) fn burst(&mut self, kind: Fort, at: Point, tick: u32) {
        if let Some(f) = self
            .current
            .as_mut()
            .filter(|f| f.stage == Advance::Marching && f.toll.breach.is_none())
        {
            f.toll.breach = Some((kind, at, tick.saturating_sub(f.arrives)));
        }
    }
}

impl Realm {
    /// The keep itself is under attack, by whomever.
    pub(crate) fn besieged(&self) -> bool {
        self.attack.as_ref().is_some_and(|a| a.place.is_none())
            || self
                .feuds
                .current
                .as_ref()
                .is_some_and(|f| f.stage == Advance::Marching)
    }
    /// Bandits stay at home while a real army is on the road.
    pub(super) fn overshadowed(&self, tick: u32) -> bool {
        self.feuds
            .current
            .as_ref()
            .is_some_and(|f| f.arrives < tick + MUSTER + 60 * HZ)
    }
    /// The steward sees a host at the gate as he sees any other raid.
    pub(super) fn siege(&self, tick: u32) -> Option<Incursion> {
        let f = self.feuds.current.as_ref()?;
        (f.stage == Advance::Marching || f.stage == Advance::Gathered && f.arrives < tick + 12 * HZ)
            .then(|| Incursion {
                camp: None,
                bands: f.host.len() as u8,
                place: None,
                goal: gate(0),
                arrives: f.arrives,
                until: f.until,
                attackers: f.attackers.clone(),
                plunder: 0,
                limit: 0,
            })
    }

    pub(super) fn feud_step(&mut self, game: &mut Game) {
        self.rout(game);
        if self.feuds.current.is_none() {
            if self.feuds.foes.iter().all(|f| f.sworn) {
                self.feuds.next = 0;
                return;
            }
            if self.feuds.next == 0 {
                // Fame travels slowly. Nobody robs a man without a market.
                if self.chapter >= 8 || game.tick >= YEAR + YEAR / 4 {
                    self.feuds.next = game.tick + self.tide.of([120, 75, 40]) * HZ;
                }
                return;
            }
            if game.tick >= self.feuds.next && self.attack.is_none() {
                self.declare(game);
            }
            return;
        }
        let f = self.feuds.current.as_ref().unwrap();
        match f.stage {
            Advance::Declared if game.tick + MUSTER >= f.arrives => self.gather(game),
            Advance::Gathered => {
                self.count_fallen(game);
                let f = self.feuds.current.as_ref().unwrap();
                // Who has lost half his men in their sleep does not march.
                let men = |u: &&Squad| u.hp > 0 && f.attackers.contains(&u.id);
                let left = game.squads.iter().filter(men).count();
                let shy = game.tick >= f.arrives && left * 2 <= f.host.len();
                if shy || self.broken(game) {
                    self.conclude(game, true);
                } else if game.tick >= self.feuds.current.as_ref().unwrap().arrives {
                    self.advance(game);
                }
            }
            Advance::Marching => {
                self.count_fallen(game);
                let f = self.feuds.current.as_ref().unwrap();
                let lost = game.towns[0].castle == 0 && game.towns[0].under_fire > 0;
                let late = game.tick >= f.until;
                if lost {
                    self.conclude(game, false);
                } else if late || self.broken(game) {
                    self.conclude(game, true);
                } else if game.tick.is_multiple_of(2 * HZ) {
                    self.press_on(game);
                }
            }
            _ => {}
        }
    }

    /// From one letter to the next.
    fn peace(&self, game: &Game) -> u32 {
        self.tide.of(REST) * (1 + u32::from(game.calm))
    }
    /// The lord changes his mind about what kind of march this is. A feud
    /// that is still a piece of paper is forgotten along the way.
    pub(super) fn ease(&mut self, game: &mut Game, on: bool) {
        if game.calm == on {
            return;
        }
        game.calm = on;
        self.tide.afresh();
        self.tide.turn(game.tick, on);
        let f = &mut self.feuds;
        if on && let Some(c) = f.current.take_if(|f| f.stage == Advance::Declared) {
            f.next = game.tick + 2 * REST[0];
            self.record(
                game,
                format!(
                    "Landfriede! {} bläst die Fehde ab und tut, als sei es seine Idee gewesen.",
                    LORDS[c.lord].name
                ),
                None,
                "ready",
            );
        }
    }

    fn declare(&mut self, game: &mut Game) {
        // Two of them are always at odds with you, the milder one first.
        let open: Vec<_> = (0..LORDS.len())
            .filter(|&i| !self.feuds.foes[i].sworn)
            .take(2)
            .collect();
        let lord = if self.feuds.count < 2 {
            open[0]
        } else {
            open[self.feuds.count as usize % open.len()]
        };
        let l = &LORDS[lord];
        let foe = &self.feuds.foes[lord];
        // Every year the stakes rise with the walls.
        let years = (game.tick / YEAR) as usize;
        // A neighbour who drills many companies makes the others call up more.
        let heat = self.tide.heat as usize;
        let envy = (game.army(0).0.saturating_sub(5) * heat / 150).min(6);
        let size = (l.least
            + foe.beaten as usize * 2
            + foe.met.min(2) as usize
            + self.tide.of([0, 2, 3]) as usize
            // Silver buys more men, his as well as yours.
            + 2 * foe.paid.saturating_sub(1).min(2) as usize
            + envy
            + (years * (50 + heat) / 150).min(5))
        .saturating_sub(if foe.smug { 4 } else { 1 })
        .max(2);
        let most = if game.calm { 3 + lord / 2 } else { 16 };
        let men = l.host.iter().copied();
        let men = men.filter(|k| !game.calm || !k.engine());
        let host: Vec<_> = men.cycle().take(size.min(most)).collect();
        let claims = self.visits.iter().filter(|v| v.claimed).count() as u32;
        // Word of a full treasury travels faster than any messenger.
        let hoard = &game.towns[0].stock;
        let coins = 8 + 6 * lord as u32 + claims + hoard[COINS] / 3;
        // Whoever has paid once is asked for double the next time.
        let more = 1 + foe.paid.min(3);
        let demand = with(
            with(
                EMPTY,
                COINS,
                (coins * more).min(150).min(game.towns[0].vault * 9 / 10),
            ),
            BREAD,
            4 + 4 * lord as u32 * more.min(2) + hoard[BREAD] / 6,
        );
        let arrives = game.tick + self.tide.of(NOTICE);
        self.feuds.foes[lord].met += 1;
        self.feuds.count += 1;
        self.feuds.current = Some(Feud {
            lord,
            stage: Advance::Declared,
            defied: false,
            demand,
            declared: game.tick,
            arrives,
            until: arrives + SIEGE,
            host,
            camp: None,
            attackers: vec![],
            tipsy: false,
            plan: None,
            toll: Toll::default(),
        });
        self.feuds.write(game.tick, lord, Tone::Declare, EMPTY);
        self.record(
            game,
            format!("{} hat Euch die Fehde erklärt.", l.name),
            None,
            "warning",
        );
    }

    pub(super) fn answer(
        &mut self,
        game: &mut Game,
        pay: bool,
        plan: Option<Tactic>,
    ) -> Result<(), String> {
        let green = game.calm || self.green();
        let f = self
            .feuds
            .current
            .as_mut()
            .filter(|f| f.stage == Advance::Declared && !f.defied)
            .ok_or("Dafür ist es zu spät.")?;
        if !pay {
            f.defied = true;
            // He shows once how a train is taken. After that, the road is
            // the lord's own business.
            f.plan = plan.filter(|&p| p == Tactic::Gate || green);
            if f.plan.is_some() {
                // This is a personal order as well, and the latest one.
                self.steward.reserved.clear();
            }
            return Ok(());
        }
        game.towns[0].pay(f.demand)?;
        let lord = f.lord;
        self.feuds.current = None;
        self.feuds.foes[lord].paid += 1;
        self.tide.note(game.tick, Turn::Ransomed);
        self.feuds.next = game.tick + self.peace(game);
        self.favour.yielded = Some(game.tick);
        self.feuds.write(game.tick, lord, Tone::Paid, EMPTY);
        self.record(
            game,
            format!(
                "{} nahm Euer Geld. Beim nächsten Mal wird es teurer.",
                LORDS[lord].name
            ),
            None,
            "trade",
        );
        Ok(())
    }

    /// Nobody refuses a gift before a battle. That is the whole trick.
    pub(super) fn toast(&mut self, game: &mut Game, wine: bool) -> Result<(), String> {
        let f = self
            .feuds
            .current
            .as_mut()
            .filter(|f| f.stage != Advance::Marching)
            .ok_or("Dafür ist es zu spät.")?;
        if f.tipsy {
            return Err("Sie singen schon.".into());
        }
        let (good, n) = if wine { TOAST[1] } else { TOAST[0] };
        game.towns[0].pay(with(EMPTY, good, n))?;
        f.tipsy = true;
        if !wine {
            self.linden.mark(linden::Event::Toast);
        }
        if f.stage == Advance::Gathered {
            f.arrives += 15 * HZ;
            f.until += 15 * HZ;
            for u in game
                .squads
                .iter_mut()
                .filter(|u| f.attackers.contains(&u.id) && !u.kind.engine())
            {
                u.hp = (u.hp * SOBER / 100).max(1);
            }
        }
        let name = LORDS[f.lord].name;
        self.record(
            game,
            format!("{n} Fass {} für den Feind. {name} hält es für Respekt, seine Leute halten sich aneinander fest.", GOODS[good]),
            None,
            "trade",
        );
        Ok(())
    }

    fn gather(&mut self, game: &mut Game) {
        let f = self.feuds.current.as_ref().unwrap();
        let (lord, host) = (f.lord, f.host.clone());
        let from = if lord == 0 {
            PLACES
                .iter()
                .position(|p| p.kind == Camp)
                .unwrap_or_default()
        } else {
            court::HEARTH[lord]
        };
        // Neither beside a village with a watch of its own nor on top of
        // companies that wait there by chance, and out of range of the town:
        // his guns would open fire in the middle of the night.
        let quiet = |p: Point, village: f32, watch: f32, town: f32| {
            game.ground().index(p).is_some()
                && PLACES.iter().enumerate().all(|(i, q)| {
                    q.kind == Camp || i == from || distance(game.place(i).at, p) >= village
                })
                && !game
                    .squads
                    .iter()
                    .any(|u| u.side == 0 && u.hp > 0 && distance(u.at, p) < watch)
                && !game.towns[0]
                    .walls
                    .iter()
                    .flat_map(|w| [w.a, w.b])
                    .chain(game.towns[0].buildings.iter().flatten().map(|b| b.at))
                    .any(|q| distance(q, p) < town)
        };
        let road: Vec<_> = [38., 41., 44., 47., 35., 32., 29., 26., 23., 20.]
            .into_iter()
            .filter_map(|reach| approach(game, from, gate(0), reach).map(|a| a.0))
            .collect();
        let camp = [
            (15., 11., 17.),
            (12., 8., 17.),
            (8., 8., 17.),
            (12., 8., 11.),
            (0., 6., 0.),
            (0., 0., 0.),
        ]
        .into_iter()
        .find_map(|(village, watch, town)| {
            road.iter()
                .copied()
                .find(|&p| quiet(p, village, watch, town))
        })
        .unwrap_or_else(|| game.place(from).door());
        let g = game.ground();
        let mut spots: Vec<Point> = vec![];
        let mut cells: Vec<_> = g.area(camp, 9.).collect();
        cells.sort_by_key(|&i| ((distance(g.point(i), camp) * 100.) as u32, i));
        // Nobody pitches his tent behind rocks he cannot come out of.
        let walk = Grid::new(g, &game.towns, 1, Travel::March).flood(&[camp]);
        for i in cells {
            let p = g.point(i);
            if walk[i] != u32::MAX
                && !game.towns[0]
                    .buildings
                    .iter()
                    .flatten()
                    .any(|b| b.blocks(p, 0.))
                && spots.iter().all(|&q| distance(p, q) >= 1.9)
            {
                spots.push(p);
            }
        }
        spots.resize(host.len().max(spots.len()), camp);
        let beaten = self.feuds.foes[lord].beaten;
        let hp = (self.tide.of([68, 94, 110]) + 6 * lord as u32 + 6 * beaten).min(120);
        let drunk = if f.tipsy { hp * SOBER / 100 } else { hp };
        let mut ids = vec![];
        for (k, &kind) in host.iter().enumerate() {
            let hp = match kind {
                Ram => 140,
                _ if kind.engine() => hp,
                _ => drunk,
            };
            ids.push(spawn(game, spots[k], kind, hp, true));
            let u = game.squads.last_mut().unwrap();
            u.shield = lord > 0 && k % 2 == 0 && !kind.engine();
            u.mail = lord >= 3 && k % 3 == 1 && !kind.engine();
            u.feats = if lord == 4 { 2 } else { 0 };
            if kind == Rider {
                u.formation = Formation::Wedge;
            }
        }
        let g = game.ground();
        self.reveal(camp, 13., g);
        let f = self.feuds.current.as_mut().unwrap();
        f.stage = Advance::Gathered;
        f.camp = Some(camp);
        f.attackers = ids;
        f.toll.foes = f.host.len() as u32;
        self.muster(game);
        self.record(
            game,
            format!(
                "{} lässt an der Straße Zelte aufschlagen. Noch schlafen dort alle.",
                LORDS[lord].name
            ),
            None,
            "warning",
        );
    }

    fn advance(&mut self, game: &mut Game) {
        let f = self.feuds.current.as_mut().unwrap();
        f.stage = Advance::Marching;
        let (lord, ids, camp) = (f.lord, f.attackers.clone(), f.camp.unwrap_or(gate(0)));
        self.muster(game);
        game.raid = true;
        // While the host storms the gate, a troop looks for easier prey.
        let prey = game.towns[0]
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref()?;
                (b.built() && b.yields(true).is_some()).then_some((i, b.at))
            })
            .min_by_key(|b| (distance(b.1, camp) * 100.) as u32)
            .map(|b| b.0);
        for (k, id) in ids.into_iter().enumerate() {
            let Some(u) = game.squads.iter_mut().find(|u| u.id == id && u.hp > 0) else {
                continue;
            };
            u.garrison = false;
            u.post = None;
            let raider = k % 4 == 1 && !u.kind.engine();
            let target = prey
                .filter(|_| raider)
                .map_or(Target::Castle, |site| Target::Workshop { site });
            let _ = game
                .march(1, &[id], gate(0), Some(target))
                .or_else(|_| game.march(1, &[id], gate(0), Some(Target::Castle)));
        }
        game.note(
            2,
            format!("{} rückt an! Alle Mann ans Tor!", LORDS[lord].name),
            "warning",
        );
    }
    /// Everybody fit to fight is on the bill, from the first tent on.
    fn muster(&mut self, game: &Game) {
        let toll = &mut self.feuds.current.as_mut().unwrap().toll;
        for u in &game.squads {
            if u.side == 0
                && u.hp > 0
                && !u.kind.engine()
                && !toll.stood.contains(&u.id)
                && toll.stood.len() < MAX_ARMY
            {
                toll.stood.push(u.id);
            }
        }
    }
    fn count_fallen(&mut self, game: &mut Game) {
        let toll = &mut self.feuds.current.as_mut().unwrap().toll;
        let mut down = vec![];
        for &id in &toll.stood {
            if !toll.fallen.contains(&id) && !game.squads.iter().any(|u| u.id == id && u.hp > 0) {
                toll.fallen.push(id);
                down.extend(game.squads.iter().find(|u| u.id == id).map(|u| u.kind));
            }
        }
        for kind in down {
            game.note(
                0,
                format!(
                    "{} außer Gefecht. Die Pfleger holen sie vom Feld.",
                    kind.order().name
                ),
                "warning",
            );
        }
    }
    fn press_on(&mut self, game: &mut Game) {
        for id in self.feuds.current.as_ref().unwrap().attackers.clone() {
            if game.squads.iter().any(|u| {
                u.id == id
                    && u.hp > 0
                    && u.target.is_none()
                    && u.path.is_empty()
                    && u.post.is_none()
            }) {
                let _ = game.march(1, &[id], gate(0), Some(Target::Castle));
            }
        }
    }
    /// A host gives up long before its last man has fallen.
    fn broken(&self, game: &Game) -> bool {
        let f = self.feuds.current.as_ref().unwrap();
        let standing = game
            .squads
            .iter()
            .filter(|u| u.hp > 0 && f.attackers.contains(&u.id));
        let men: Vec<_> = standing.collect();
        men.iter().filter(|u| !u.kind.engine()).count() * 4 <= f.host.len()
            || men.iter().map(|u| u.hp).sum::<u32>() < 26 * f.host.len() as u32
    }

    fn conclude(&mut self, game: &mut Game, won: bool) {
        let f = self.feuds.current.take().unwrap();
        let name = LORDS[f.lord].name;
        game.raid = self.attack.is_some();
        self.tide.note(
            game.tick,
            if won {
                let (stood, fell) = (f.toll.stood.len(), f.toll.fallen.len());
                Turn::Repelled((fell * 10).div_ceil(stood.max(1)) as u32)
            } else {
                Turn::Broken
            },
        );
        self.feuds.next = game.tick
            + if won {
                self.peace(game)
            } else {
                REST[0].max(self.peace(game))
            };
        self.feuds.foes[f.lord].smug = !won;
        let home = f.camp.unwrap_or(gate(0));
        let foes = game
            .squads
            .iter()
            .filter(|u| u.hp > 0 && f.attackers.contains(&u.id));
        let foes = foes.count();
        let mut toll = f.toll;
        toll.foes = f.host.len() as u32;
        toll.slain = toll.foes.saturating_sub(foes as u32);
        self.feuds.routed = vec![];
        self.feuds.gone = game.tick + ROUT;
        for id in f.attackers {
            let _ = game.march(1, &[id], home, None);
            if let Some(u) = game.squads.iter_mut().find(|u| u.id == id && u.hp > 0) {
                u.routed = true;
                u.garrison = true;
                self.feuds.routed.push(id);
            }
        }
        if !won {
            let near = |u: &&Squad| u.hp > 0 && distance(u.at, gate(0)) < 16.;
            let own = game.squads.iter().filter(near).filter(|u| u.side == 0);
            let stood = match own.count() {
                0 => "Vor dem Tor stand niemand mehr.".to_string(),
                1 => format!("Ein einziger Trupp hielt noch gegen {foes}."),
                n => format!("{n} Trupps hielten gegen {foes}."),
            };
            toll.lost = self.sack(game);
            self.torch(game, home);
            // Whoever sweeps up the yard is left alone for a moment.
            self.plots.next = self.plots.next.max(game.tick + 120 * HZ);
            if game.next_wave > 0 {
                game.next_wave = game.next_wave.max(game.tick + 120 * HZ);
            }
            // Without a ring the gate of the keep is the first to go.
            toll.breach
                .get_or_insert((Fort::Gate, gate(0), game.tick.saturating_sub(f.arrives)));
            self.feuds.write(game.tick, f.lord, Tone::Triumph, EMPTY);
            self.feuds.letter.as_mut().unwrap().toll = toll;
            self.record(
                game,
                format!("{name} hat das Tor gebrochen und Eure Kammern geleert. {stood}"),
                None,
                "warning",
            );
            return;
        }
        let l = f.lord as u32;
        let foe = &mut self.feuds.foes[f.lord];
        foe.beaten += 1;
        let sworn = foe.beaten >= LORDS[f.lord].pride;
        foe.sworn = sworn;
        let mut spoils = with(with(EMPTY, COINS, 8 + 6 * l + 3 * foe.beaten), IRON, 2 + l);
        self.renown += 5 + 3 * l;
        self.favour.saved = Some(game.tick);
        if let Some(c) = self.diet.ongoing(game.tick) {
            c.defended = (c.defended + 1).min(2);
        }
        if sworn {
            self.renown += 10 + 4 * l;
            match f.lord {
                0 | 1 => {
                    let kind = if f.lord == 0 { Spear } else { Rider };
                    if game.army(0).0 < game.towns[0].muster_roll() {
                        game.muster(0, kind);
                        let u = game.squads.last_mut().unwrap();
                        u.shield = true;
                        u.feats = 2;
                    }
                }
                2 => spoils[CROSSBOWS] += 6,
                3 => {
                    spoils[BREAD] += 30;
                    spoils[COINS] += 15;
                }
                _ => spoils[COINS] += 50,
            }
        }
        credit(&mut game.towns[0].stock, spoils);
        let tone = if sworn { Tone::Oath } else { Tone::Beaten };
        self.feuds.write(game.tick, f.lord, tone, spoils);
        self.feuds.letter.as_mut().unwrap().toll = toll;
        let text = if sworn {
            LORDS[f.lord].oath.to_string()
        } else {
            format!(
                "{name} ist geschlagen. {} Taler und {} Eisen bleiben auf dem Feld zurück.",
                spoils[COINS], spoils[IRON]
            )
        };
        self.record(game, text, None, "ready");
    }
    /// On his way home he sets one roof alight, outside the ring if there is
    /// one. Every bucket still counts.
    fn torch(&mut self, game: &Game, camp: Point) {
        let walls = &game.towns[0].walls;
        let outside = |p: Point| {
            let mut ring = walls.iter();
            ring.any(|w| crate::ring::crosses(p, castle(0), w.a, w.b))
        };
        let town = game.towns[0].buildings.iter().enumerate();
        let prey = town
            .filter_map(|(i, b)| b.as_ref().map(|b| (i, b)))
            .filter(|(i, b)| {
                b.built()
                    && b.yields(true).is_some()
                    && b.guild.is_none()
                    && self.plots.blazes.iter().all(|f| f.site != *i)
            })
            .min_by_key(|(_, b)| (!outside(b.at), (distance(b.at, camp) * 100.) as u32));
        if let Some((site, b)) = prey {
            self.plots.blazes.push(plots::Blaze {
                site,
                at: b.at,
                heat: 35,
            });
        }
    }
    fn rout(&mut self, game: &mut Game) {
        if !self.feuds.routed.is_empty()
            && (game.tick >= self.feuds.gone
                || !game
                    .squads
                    .iter()
                    .any(|u| self.feuds.routed.contains(&u.id) && !u.path.is_empty()))
        {
            let gone = std::mem::take(&mut self.feuds.routed);
            game.squads.retain(|u| !gone.contains(&u.id));
        }
    }
}
