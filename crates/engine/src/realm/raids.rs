use super::*;
use crate::{Strike, battle::Squad};

const WARNING: u32 = 38 * HZ;
const PILLAGE: u32 = 22 * HZ;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Incursion {
    pub place: Option<usize>,
    pub goal: Point,
    pub arrives: u32,
    pub until: u32,
    pub attackers: Vec<u32>,
    pub plunder: u32,
    pub limit: u32,
}

fn spawn(game: &mut Game, at: Point, kind: Job, hp: u32, garrison: bool) -> u32 {
    let id = game.next_id;
    game.next_id += 1;
    let mut u = Squad::spawn(id, 1, kind, at);
    u.hp = hp;
    u.garrison = garrison;
    game.squads.push(u);
    id
}
/// Pick open ground on the road to the nearest outlaw camp. Local walls
/// can slow or redirect an attack. They never spawn an enemy inside a keep.
fn approach(game: &Game, goal: Point, reach: f32) -> Option<(Point, Vec<Point>)> {
    let g = ground(game.land);
    let nav = Grid::new(g, &game.towns, 1, Travel::March);
    let mut choices = PLACES
        .iter()
        .filter(|p| p.kind == Camp && distance(p.at, goal) > reach)
        .collect::<Vec<_>>();
    choices.sort_by_key(|p| distance(p.at, goal) as i32);
    for p in choices {
        let Some(mut way) = nav.route(p.door(), goal) else {
            continue;
        };
        let Some(j) = way.iter().rposition(|&q| distance(q, goal) >= reach) else {
            continue;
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
        let rest = way.split_off(j + 1);
        return Some((start, rest));
    }
    None
}

impl Realm {
    pub(super) fn valid_raid(&self, game: &Game) -> bool {
        game.raid == self.attack.is_some()
            && self.attack.as_ref().is_none_or(|a| {
                a.place.is_none_or(|i| i < PLACES.len())
                    && a.attackers.len() <= 6
                    && a.limit == PILLAGE
                    && a.plunder <= a.limit
                    && ground(game.land).index(a.goal).is_some()
            })
    }
    pub(super) fn summon_guards(&self, game: &mut Game, i: usize) {
        let p = PLACES[i];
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
        if let Some((origin, path)) = approach(game, at, 5.) {
            spawn(game, origin, Job::Spear, 60, true);
            game.squads.last_mut().unwrap().path = path;
            game.note(
                0,
                "Wegelagerer am Karren! Die Fuhrleute suchen Schutz bei der Wache.",
                "warning",
            );
        }
    }
    pub(crate) fn village_watch(&self, game: &Game, hits: &mut Vec<Strike>) {
        if !game.tick.is_multiple_of(5 * HZ) {
            return;
        }
        for (i, p) in PLACES.iter().enumerate() {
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
                    damage: 13,
                });
            }
        }
    }
    fn alarm(&mut self, game: &mut Game) {
        let mut threatened = vec![0];
        for (i, v) in self.visits.iter().enumerate().skip(1) {
            if v.visited && matches!(PLACES[i].kind, Hamlet | Port | Abbey | Quarry) {
                threatened.push(i)
            }
        }
        let home = game.wave % 3 == 2;
        let place = (!home)
            .then(|| threatened[(game.wave as usize + game.wave as usize / 3) % threatened.len()]);
        if let Some(i) = place {
            self.know(game, i);
        }
        let goal = place.map_or(gate(0), |i| PLACES[i].door());
        game.raid = true;
        game.next_wave = 0;
        game.wave += 1;
        let warning = WARNING + self.diet.advance_warning();
        self.attack = Some(Incursion {
            place,
            goal,
            arrives: game.tick + warning,
            until: game.tick + warning + 120 * HZ,
            attackers: vec![],
            plunder: 0,
            limit: PILLAGE,
        });
        let target = place.map_or(game.towns[0].home_name(), |i| PLACES[i].name);
        self.record(
            game,
            format!("{target} ruft um Hilfe! Räuber sammeln sich. Schickt die Wache."),
            place,
            "warning",
        );
    }
    fn defend(&mut self, game: &mut Game, a: Incursion, won: bool) {
        game.raid = false;
        game.squads.retain(|u| !a.attackers.contains(&u.id));
        game.next_wave = game.tick
            + if game.wave == 1 {
                215 * HZ
            } else {
                (160 + ((game.wave * 37) % 85)) * HZ
            };
        let name = a
            .place
            .map_or(game.towns[0].home_name(), |i| PLACES[i].name)
            .to_owned();
        if won {
            self.renown += 3;
            self.rescued += 1;
            if let Some(c) = self.diet.ongoing(game.tick) {
                c.defended = (c.defended + 1).min(2);
            }
            if let Some(i) = a.place {
                self.houses[PLACES[i].house].trust += 2;
                self.visits[i].burnt = 0;
            }
            credit(&mut game.towns[0].stock, [0, 0, 0, 0, 3, 2, 5]);
            self.record(
                game,
                format!("{name} ist gerettet! Die Wache bringt 3 Brot, 2 Eisen und 5 Taler heim."),
                a.place,
                "ready",
            );
        } else if let Some(i) = a.place {
            self.visits[i].burnt = game.tick + self.diet.recovery();
            self.record(
                game,
                format!(
                    "{name} wurde geplündert. Eine Lieferung hilft dem Ort wieder auf die Beine."
                ),
                a.place,
                "warning",
            );
        } else {
            let t = &mut game.towns[0];
            t.castle = t.max_hp() / 2;
            t.under_fire = 0;
            for k in [BREAD, WOOD, COINS] {
                let lost = (t.stock[k] / 3).min(9);
                t.stock[k] -= lost;
                t.spent[k] += lost;
            }
            self.record(game,"Das Tor fiel. Die Räuber zogen mit Beute ab. Eure Leute haben das Tor notdürftig geflickt.",None,"warning");
        }
    }
    pub(super) fn raid_step(&mut self, game: &mut Game) {
        if game.next_wave > 0 && game.tick >= game.next_wave && self.attack.is_none() {
            self.alarm(game);
        }
        let Some(mut a) = self.attack.take() else {
            return;
        };
        if game.tick >= a.arrives {
            if a.attackers.is_empty() {
                let muster = game
                    .squads
                    .iter()
                    .filter(|s| s.side == 0 && s.kind != Job::Ram)
                    .count();
                let n = if game.wave == 1 {
                    1
                } else {
                    let cap = (game.wave / 2 + 1).min(5) as usize;
                    (muster + usize::from(a.place.is_none())).min(cap).max(1)
                };
                for j in 0..n {
                    if let Some((origin, path)) = approach(game, a.goal, 18. + j as f32 * 2.7) {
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
            let alive = game
                .squads
                .iter()
                .any(|u| u.hp > 0 && a.attackers.contains(&u.id));
            if a.place.is_some() {
                let at = game.squads.iter().any(|u| {
                    u.hp > 0 && a.attackers.contains(&u.id) && distance(u.at, a.goal) < 5.
                });
                let relief = game.squads.iter().any(|u| {
                    u.hp > 0 && u.side == 0 && u.kind != Job::Ram && distance(u.at, a.goal) < 7.
                });
                if at && !relief {
                    a.plunder += 1;
                } else {
                    a.plunder = a.plunder.saturating_sub(1);
                }
            }
            let lost = a.plunder >= a.limit || game.towns[0].castle == 0;
            if !alive || lost || game.tick >= a.until {
                self.defend(game, a, !lost);
                return;
            }
        }
        self.attack = Some(a);
    }
}
