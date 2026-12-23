use super::*;
use crate::{
    Strike,
    battle::{Arm, Squad},
};

const WARNING: u32 = 38 * HZ;
const PILLAGE: u32 = 22 * HZ;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Incursion {
    /// The announced band has an actual home. Owning it before they set
    /// out stops the raid. Older chronicles did not record the origin.
    #[serde(default)]
    pub camp: Option<usize>,
    #[serde(default)]
    pub bands: u8,
    pub place: Option<usize>,
    pub goal: Point,
    pub arrives: u32,
    pub until: u32,
    pub attackers: Vec<u32>,
    pub plunder: u32,
    pub limit: u32,
}

pub(super) fn spawn(game: &mut Game, at: Point, kind: Job, hp: u32, garrison: bool) -> u32 {
    let id = game.next_id;
    game.next_id += 1;
    let mut u = Squad::spawn(id, 1, kind, at);
    u.hp = hp;
    u.garrison = garrison;
    game.squads.push(u);
    id
}
/// Pick ground on the road from the announced camp. Local walls
/// can slow or redirect an attack. They never spawn an enemy inside a keep.
pub(super) fn approach(
    game: &Game,
    camp: usize,
    goal: Point,
    reach: f32,
) -> Option<(Point, Vec<Point>)> {
    let g = game.ground();
    let nav = Grid::new(g, &game.towns, 1, Travel::March);
    let mut way = nav.route(game.place(camp).door(), goal)?;
    let Some(j) = way.iter().rposition(|&q| distance(q, goal) >= reach) else {
        return Some((game.place(camp).door(), way));
    };
    let a = way[j];
    let b = way[j + 1];
    let mut start = a;
    for i in 0..=distance(a, b).ceil() as u32 {
        let here = lerp(a, b, (i as f32 / distance(a, b).max(0.1)).min(1.));
        if distance(here, goal) >= reach {
            start = here
        }
    }
    Some((start, way.split_off(j + 1)))
}

/// Give an ordinary column a chance to reach a distant parish. This uses
/// the actual friendly march, so a detour around a lake counts as well.
fn warning(game: &Game, goal: Point) -> u32 {
    if distance(gate(0), goal) < 40. {
        return WARNING;
    }
    let grid = Grid::new(game.ground(), &game.towns, 0, Travel::March);
    let Some(path) = grid.route(gate(0), goal) else {
        return WARNING;
    };
    let length: f32 = path.windows(2).map(|p| distance(p[0], p[1])).sum();
    let march = (length / 1.33).ceil() as u32;
    WARNING.max(march.saturating_sub(18) * HZ)
}

impl Realm {
    fn camps(&self) -> impl Iterator<Item = usize> + '_ {
        PLACES
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p.kind == Camp && !self.visits[i].claimed).then_some(i))
    }
    fn nearest_camp(&self, places: &[Place], goal: Point) -> Option<usize> {
        self.camps()
            .min_by_key(|&i| (distance(places[i].at, goal) * 100.) as u32)
    }
    fn district_camp(&self, place: usize) -> Option<usize> {
        self.camps()
            .find(|&i| PLACES[i].house == PLACES[place].house)
    }
    pub(super) fn secured(&mut self, game: &mut Game, i: usize) {
        if self
            .attack
            .as_ref()
            .is_some_and(|a| a.camp == Some(i) && a.attackers.is_empty())
        {
            let a = self.attack.take().unwrap();
            self.defend(game, a, true);
        }
        if self.camps().next().is_none() {
            game.next_wave = 0;
            self.record(
                game,
                "Fünf Grenzwachen hüten die Mark. Aus den Lagern ziehen keine Räuber mehr aus.",
                Some(i),
                "ready",
            );
        }
    }
    // A force already on the road must still be faced in the field.
    // In peaceful years the Landfriede can be kept by visiting two posts.
    pub(super) fn patrol(&mut self, game: &mut Game) {
        if !self
            .diet
            .charge
            .as_ref()
            .is_some_and(|c| c.kind == 1 && !c.done)
        {
            return;
        }
        for (i, p) in PLACES.iter().enumerate() {
            if p.kind != Camp || !self.visits[i].claimed || !Self::here(game, i) {
                continue;
            }
            let Some(c) = self.diet.ongoing(game.tick) else {
                return;
            };
            let bit = 1 << i;
            if c.posts & bit == 0 && c.defended < 2 {
                c.posts |= bit;
                c.defended += 1;
                self.record(
                    game,
                    format!(
                        "{} · Die Grenzwache hat vor Eurem Hauptmann Bericht erstattet.",
                        p.name
                    ),
                    Some(i),
                    "ready",
                );
            }
        }
    }
    pub(super) fn valid_raid(&self, game: &Game) -> bool {
        game.raid
            == (self.attack.is_some()
                || self
                    .feuds
                    .current
                    .as_ref()
                    .is_some_and(|f| f.stage == Advance::Marching))
            && self.attack.as_ref().is_none_or(|a| {
                a.place.is_none_or(|i| i < PLACES.len())
                    && a.camp
                        .is_none_or(|i| PLACES.get(i).is_some_and(|p| p.kind == Camp))
                    && a.bands <= 5
                    && a.attackers.len() <= 6
                    && a.limit == PILLAGE
                    && a.plunder <= a.limit
                    && game.ground().index(a.goal).is_some()
            })
    }
    pub(super) fn summon_guards(&self, game: &mut Game, i: usize) {
        let p = game.place(i);
        if self.visits[i].claimed || game.squads.len() >= 52 {
            return;
        }
        spawn(game, p.door(), Job::Spear, 82, true);
        if i != 3 {
            spawn(game, [p.at[0] - 3., p.at[1] + 2.7], Job::Bow, 65, true);
        }
    }
    pub(super) fn ambush(&self, game: &mut Game, at: Point) {
        if game.squads.iter().filter(|u| u.side == 1).count() > 14 {
            return;
        }
        let Some(camp) = self.nearest_camp(&game.ground().places, at) else {
            return;
        };
        if let Some((origin, path)) = approach(game, camp, at, 5.) {
            spawn(game, origin, Job::Spear, 60, true);
            game.squads.last_mut().unwrap().path = path;
            if !self.steward.escorts() {
                game.note(
                    0,
                    "Wegelagerer am Karren! Die Fuhrleute suchen Schutz bei der Wache.",
                    "warning",
                );
            }
        }
    }
    pub(crate) fn village_watch(&self, game: &Game, hits: &mut Vec<Strike>) {
        if !game.tick.is_multiple_of(25) {
            return;
        }
        for (i, p) in game.ground().places.iter().enumerate() {
            if !self.visits[i].known || self.visits[i].burnt > game.tick {
                continue;
            }
            let guard = match p.kind {
                Hamlet => self.houses[p.house].ally,
                Camp => self.visits[i].claimed,
                _ => false,
            };
            if !guard {
                continue;
            }
            if let Some(u) = game
                .squads
                .iter()
                .filter(|u| u.side == 1 && u.hp > 0 && distance(u.at, p.at) <= 11.)
                .min_by_key(|u| (distance(p.at, u.at) * 10.) as u32)
            {
                hits.push(Strike {
                    from: p.at,
                    to: u.at,
                    at: game.tick,
                    ranged: true,
                    side: 0,
                    hit: Target::Squad { id: u.id },
                    arm: Arm::Arrow,
                    by: 0,
                    damage: if self.visits[i].claimed { 20 } else { 16 },
                });
            }
        }
    }
    fn alarm(&mut self, game: &mut Game) {
        let Some(nearest) = self.nearest_camp(&game.ground().places, gate(0)) else {
            game.next_wave = 0;
            return;
        };
        let mut threatened = self
            .visits
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                ((i == 0 || v.visited || v.known && game.wave >= 4)
                    && matches!(PLACES[i].kind, Hamlet | Port | Abbey | Quarry)
                    && self.district_camp(i).is_some())
                .then_some(i)
            })
            .collect::<Vec<_>>();
        // Once the local district is pacified, a rider from the next
        // threatened village can ask for help before its first visit.
        if threatened.is_empty() {
            threatened.push(court::HEARTH[PLACES[nearest].house]);
        }
        let home = game.wave % 3 == 2;
        let place = (!home)
            .then(|| threatened[(game.wave as usize + game.wave as usize / 3) % threatened.len()]);
        let origin = place.and_then(|i| self.district_camp(i)).unwrap_or(nearest);
        if let Some(i) = place {
            self.know(game, i);
        }
        let goal = place.map_or(gate(0), |i| game.place(i).door());
        // The size of an escort is the player's advantage, not a budget for
        // spawning its enemies. Older and richer estates draw larger bands.
        let wealthy =
            self.visits.iter().filter(|v| v.claimed).count() >= 5 || self.diet.count() >= 3;
        let bands = (1u8
            + ((game.wave + 1) / 4).min(2) as u8
            + u8::from(home)
            + u8::from(wealthy && game.wave >= 4)
            + u8::from(self.tide.hard(85) && game.wave >= 2))
        .min(if game.calm { 2 } else { 5 });
        game.raid = true;
        game.next_wave = 0;
        game.wave += 1;
        let warning = warning(game, goal) + self.diet.advance_warning();
        self.attack = Some(Incursion {
            camp: Some(origin),
            bands,
            place,
            goal,
            arrives: game.tick + warning,
            until: game.tick + warning + if home { 52 * HZ } else { 120 * HZ },
            attackers: vec![],
            plunder: 0,
            limit: PILLAGE,
        });
        let target = place.map_or(game.towns[0].home_name(), |i| PLACES[i].name);
        self.record(
            game,
            format!(
                "{} In der Gegend von {} sammeln sich Räuber. {}",
                if home {
                    format!("Alarm auf {target}!")
                } else {
                    format!("{target} ruft um Hilfe!")
                },
                PLACES[origin].name,
                if self.steward.guard {
                    "Der Vogt ruft die Wache."
                } else {
                    "Schickt die Wache."
                }
            ),
            place,
            "warning",
        );
    }
    fn defend(&mut self, game: &mut Game, a: Incursion, won: bool) {
        game.raid = false;
        game.squads.retain(|u| !a.attackers.contains(&u.id));
        self.tide.note(
            game.tick,
            match (won, a.place) {
                (true, _) => Turn::Rescued,
                (false, Some(_)) => Turn::Plundered,
                (false, None) => Turn::Sacked,
            },
        );
        game.next_wave = if self.camps().next().is_none() {
            0
        } else {
            let pause = if game.wave == 1 {
                215
            } else {
                160 + ((game.wave * 37) % 85)
            };
            let pause = pause * self.tide.of([115, 100, 85]) / 100;
            game.tick + pause * HZ * (1 + u32::from(game.calm))
        };
        let name = a
            .place
            .map_or(game.towns[0].home_name(), |i| PLACES[i].name)
            .to_owned();
        if let Some(i) = a.camp {
            self.know(game, i);
        }
        // A larger band carries more, and more of it is stolen anyway.
        let n = u32::from(a.bands.max(1));
        // What they carry depends on whom they met before.
        let mut spoils = match game.wave % 4 {
            0 => with(basic([0, 0, 0, 0, 0, n, 2 + n]), HIDES, 1 + n),
            1 => basic([0, 0, 0, 0, 2 + n, 1 + n, 3 + 2 * n]),
            2 => with(basic([0, 0, 3 + 2 * n, 0, 3 + n, 0, 1 + n]), BEER, n),
            _ => basic([0, 0, 0, 0, 1, 2 + 2 * n, 5 + 2 * n]),
        };
        let led = won
            && !game.calm
            && self.steward.relief() == 0
            && game
                .squads
                .iter()
                .any(|u| u.side == 0 && u.hp > 0 && distance(u.at, a.goal) < 14.);
        if led {
            spoils[COINS] += 2 + n;
        }
        let listed = plots::listing(spoils);
        let report = self.steward.verdict(&name, won, a.place.is_none(), &listed);
        if won {
            self.renown += 3;
            self.rescued += 1;
            self.favour.saved = Some(game.tick);
            if let Some(c) = self.diet.ongoing(game.tick) {
                c.defended = (c.defended + 1).min(2);
            }
            if let Some(i) = a.place {
                self.houses[PLACES[i].house].trust += 2;
                self.visits[i].burnt = 0;
            }
            credit(&mut game.towns[0].stock, spoils);
            self.record(
                game,
                if led {
                    format!("{name} ist gerettet, und Ihr wart selbst dabei. Das bringt {listed}, einen Zuschlag für den Herrn eingerechnet.")
                } else {
                    report.unwrap_or_else(|| {
                        format!("{name} ist gerettet! Die Wache bringt {listed} heim.")
                    })
                },
                a.place,
                "ready",
            );
        } else if let Some(i) = a.place {
            self.visits[i].burnt = game.tick + self.diet.recovery();
            let bond = &mut self.houses[PLACES[i].house];
            bond.trust = bond.trust.saturating_sub(1);
            self.record(
                game,
                report.unwrap_or_else(|| format!(
                    "{name} wurde geplündert. Eine Lieferung hilft dem Ort wieder auf die Beine."
                )),
                a.place,
                "warning",
            );
        } else {
            self.sack(game);
            self.record(game,"Das Tor fiel. Die Räuber nahmen ein Drittel des Holzes, der Speise und des Geldes und ein Fünftel der übrigen Waren. Bessert das Tor unter „Burg“ aus.",None,"warning");
        }
    }
    /// What they carried off.
    pub(super) fn sack(&mut self, game: &mut Game) -> Goods {
        let mut taken = EMPTY;
        self.favour.sacked = Some(game.tick);
        let t = &mut game.towns[0];
        // The broken gate stays broken. A subsequent attack must
        // physically reach and hit it again, even with no strength left.
        t.under_fire = 0;
        for (k, taken) in taken.iter_mut().enumerate() {
            let lost = t.stock[k]
                / if matches!(k, WOOD | BREAD | COINS) {
                    3
                } else {
                    5
                };
            t.stock[k] -= lost;
            t.spent[k] += lost;
            *taken = lost;
        }
        taken
    }
    pub(super) fn raid_step(&mut self, game: &mut Game) {
        if game.next_wave > 0 && game.tick >= game.next_wave && self.attack.is_none() {
            // First a roof and something to eat, then the robbers.
            if game.wave == 0 && self.chapter < 4 && game.tick < 240 * HZ {
                game.next_wave = game.tick + 5 * HZ;
            } else if self.overshadowed(game.tick) || self.plots.trouble(game).is_some() {
                game.next_wave = game.tick + 40 * HZ;
            } else {
                self.alarm(game);
            }
        }
        let Some(mut a) = self.attack.take() else {
            return;
        };
        if game.tick >= a.arrives {
            if a.attackers.is_empty() {
                let origin = a
                    .camp
                    .or_else(|| self.nearest_camp(&game.ground().places, a.goal));
                let Some(camp) = origin.filter(|&i| !self.visits[i].claimed) else {
                    self.defend(game, a, true);
                    return;
                };
                for j in 0..a.bands.max(1) {
                    if let Some((origin, path)) =
                        approach(game, camp, a.goal, 18. + f32::from(j) * 2.7)
                    {
                        let kind = if j == 1 && a.place.is_none() {
                            Job::Ram
                        } else if j == 0 && game.wave >= 7 && game.wave % 2 == 1 {
                            Job::Rider
                        } else if j == 2 {
                            Job::Bow
                        } else {
                            Job::Spear
                        };
                        let hp = if game.wave == 1 {
                            60
                        } else if kind == Job::Ram {
                            140
                        } else {
                            (80 + game.wave * 4).min(120)
                        };
                        let hp = self.tide.of([hp * 4 / 5, hp, hp * 21 / 20]);
                        let id = spawn(game, origin, kind, hp, false);
                        let u = game.squads.last_mut().unwrap();
                        u.path = path;
                        if kind == Job::Rider {
                            u.formation = crate::Formation::Wedge;
                        }
                        u.shield = game.wave >= 4 && j == 0;
                        if a.place.is_none() {
                            u.target = Some(Target::Castle);
                        }
                        a.attackers.push(id);
                    }
                }
                // Without relief on the way the player should know by now.
                if self.steward.relief() == 0 {
                    game.note(
                        0,
                        format!(
                            "{} · Die Räuber sind im Anmarsch!",
                            a.place
                                .map_or(game.towns[0].home_name(), |i| PLACES[i].name)
                        ),
                        "warning",
                    );
                }
            }
            let alive = game
                .squads
                .iter()
                .any(|u| u.hp > 0 && a.attackers.contains(&u.id));
            if a.place.is_some() {
                let at = game.squads.iter().any(|u| {
                    u.hp > 0 && a.attackers.contains(&u.id) && distance(u.at, a.goal) < 5.
                });
                let relief = game.squads.iter().any(|u| {
                    u.hp > 0 && u.side == 0 && !u.kind.engine() && distance(u.at, a.goal) < 7.
                });
                if at && !relief {
                    a.plunder += 1;
                } else {
                    a.plunder = a.plunder.saturating_sub(1);
                }
            }
            let lost = a.plunder >= a.limit
                || (a.place.is_none() && game.towns[0].castle == 0 && game.towns[0].under_fire > 0);
            if !alive || lost || game.tick >= a.until {
                self.defend(game, a, !lost);
                return;
            }
        }
        self.attack = Some(a);
    }
}
