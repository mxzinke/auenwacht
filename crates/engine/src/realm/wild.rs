//! What lives in the woods. Every hunting lodge thins out the game around
//! it, and the woods only fill up slowly. In a snowy winter the wolves come
//! down to the flocks. Men, a hunter or a closed wall keep them off.
use super::*;

/// Lodges this close share their deer.
const GROUNDS: f32 = 18.;
/// One bag takes this much of the game, in percent.
pub(crate) const BAG: u32 = 11;
/// Never hunted out completely.
pub(crate) const SCARCE: u32 = 20;
/// Seconds until the woods have won back one percent.
const REGROWTH: [u32; 4] = [3, 4, 4, 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prowl {
    Stalking,
    Feeding,
    Fleeing,
}
/// They are no company and take no orders, so they walk outside the ranks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pack {
    pub count: u32,
    pub step: Prowl,
    pub at: Point,
    /// From the edge of the woods to the fold.
    pub road: Vec<Point>,
    /// How far along the road they are.
    pub gone: f32,
    pub site: usize,
    pub until: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wild {
    pub pack: Option<Pack>,
    pub next: u32,
    /// Visits in the winter of `year`.
    pub year: u32,
    pub visits: u32,
    pub driven: u32,
    pub lost: u32,
}

/// Visits in a mild, a usual and a hard winter, by severity.
const VISITS: [[u32; 3]; 3] = [[0, 0, 1], [0, 1, 2], [1, 2, 3]];
const TROT: f32 = 0.62;
const FLIGHT: f32 = 1.9;
/// Steps at which a company, a hunter and a watchtower are noticed.
const FEAR: f32 = 8.;
const WATCHED: f32 = 16.;

pub(super) fn catalog() -> serde_json::Value {
    json!({"grounds":GROUNDS,"watched":WATCHED,"fear":FEAR,"trot":TROT,"flight":FLIGHT})
}

fn length(road: &[Point]) -> f32 {
    road.windows(2).map(|p| distance(p[0], p[1])).sum()
}
fn along(road: &[Point], mut way: f32) -> Point {
    for p in road.windows(2) {
        let d = distance(p[0], p[1]);
        if way <= d {
            return lerp(p[0], p[1], way / d.max(0.01));
        }
        way -= d;
    }
    *road.last().unwrap()
}

impl Wild {
    pub(super) fn valid(&self, game: &Game) -> bool {
        let g = game.ground();
        self.visits <= 8
            && self.driven < 1_000_000
            && self.lost < 1_000_000
            && self.pack.as_ref().is_none_or(|p| {
                (1..=9).contains(&p.count)
                    && p.site < game.towns[0].buildings.len()
                    && p.gone.is_finite()
                    && (0. ..=1000.).contains(&p.gone)
                    && (2..=g.cm.len()).contains(&p.road.len())
                    && p.road.iter().all(|&q| g.index(q).is_some())
                    && g.index(p.at).is_some()
            })
    }
    /// Where the steward should send somebody.
    pub(super) fn trouble(&self) -> Option<Point> {
        self.pack
            .as_ref()
            .filter(|p| p.step != Prowl::Fleeing)
            .map(|p| *p.road.last().unwrap())
    }
}

impl Realm {
    /// Once a second.
    pub(super) fn wild_step(&mut self, game: &mut Game) {
        regrow(game);
        if self.wild.pack.is_some() {
            self.prowl(game);
        } else if self.wolves_due(game) {
            self.descend(game);
        }
    }

    fn wolves_due(&mut self, game: &Game) -> bool {
        let year = game.tick / YEAR + 1;
        if !frozen(game.tick) || self.sky.snow < 14 {
            return false;
        }
        if self.wild.year != year {
            self.wild.year = year;
            self.wild.visits = 0;
            self.wild.next = game.tick + 25 * HZ;
        }
        // Nobody should lose a flock in the first winter.
        let fierce = usize::from(self.tide.hard(30)) + usize::from(self.tide.hard(75));
        let visits = VISITS[fierce][sky::winter(game.seed, game.tick)];
        let green = game.tick < YEAR;
        !green
            && self.wild.visits < visits
            && game.tick >= self.wild.next
            && self.attack.is_none()
            && self.plots.current.is_none()
            && !self.besieged()
    }

    fn descend(&mut self, game: &mut Game) {
        self.wild.next = game.tick + 20 * HZ;
        let Some((site, road)) = trail(game) else {
            return;
        };
        self.wild.visits += 1;
        self.wild.next = game.tick + 70 * HZ;
        let name = site_name(game, site);
        let text = vary(
            game.tick,
            &[
                "Wölfe heulen am Waldrand.",
                "Die Hunde ziehen den Schwanz ein. Wölfe!",
                "Im Schnee stehen Spuren, größer als die vom Hofhund.",
            ],
        );
        self.record(
            game,
            format!("{text} Sie wollen zum {name}."),
            None,
            "warning",
        );
        self.wild.pack = Some(Pack {
            count: 3 + self.tide.of([0, 1, 2]) + u32::from(self.sky.snow >= 60),
            step: Prowl::Stalking,
            at: road[0],
            road,
            gone: 0.,
            site,
            until: game.tick + 120 * HZ,
        });
    }

    fn prowl(&mut self, game: &mut Game) {
        let mut p = self.wild.pack.take().unwrap();
        let end = length(&p.road);
        match p.step {
            Prowl::Stalking | Prowl::Feeding => {
                let fold = *p.road.last().unwrap();
                if let Some(who) = scared(game, p.at, fold) {
                    self.driven_off(game, &mut p, who);
                } else if p.step == Prowl::Stalking {
                    p.gone = (p.gone + TROT).min(end);
                    if p.gone >= end - 0.9 {
                        p.step = Prowl::Feeding;
                        p.until = game.tick + 7 * HZ;
                    }
                } else if game.tick >= p.until {
                    self.bereave(game, &p);
                    p.step = Prowl::Fleeing;
                }
            }
            Prowl::Fleeing => {
                p.gone -= FLIGHT;
                if p.gone <= 0. {
                    return;
                }
            }
        }
        p.at = along(&p.road, p.gone.max(0.));
        self.wild.pack = Some(p);
    }

    fn driven_off(&mut self, game: &mut Game, p: &mut Pack, who: Guard) {
        p.step = Prowl::Fleeing;
        self.wild.driven += 1;
        self.tide.note(game.tick, Turn::Foiled);
        self.renown += 1;
        let text = match who {
            Guard::Hunter => {
                credit(&mut game.towns[0].stock, with(EMPTY, HIDES, 2));
                "Der Jäger war schneller. Zwei Wolfspelze hängen zum Trocknen."
            }
            Guard::Watch => "Die Wölfe haben die Wache gesehen und plötzlich keinen Hunger mehr.",
            Guard::Tower => "Vom Turm flog ein Pfeil. Die Wölfe sind auf und davon.",
        };
        self.record(game, text, None, "ready");
    }

    fn bereave(&mut self, game: &mut Game, p: &Pack) {
        self.wild.lost += 1;
        self.tide.note(game.tick, Turn::Robbed);
        let town = &mut game.towns[0];
        let mut fold = false;
        if let Some(b) = town.buildings[p.site].as_mut().filter(|b| b.built()) {
            fold = b.kind == Kind::Sheepfold;
            b.disruption = b.disruption.max(60 * HZ);
        }
        // What was to be shorn or slaughtered is gone as well.
        for (good, n) in [(if fold { WOOL } else { GRAIN }, 4), (BREAD, 3)] {
            town.stock[good] = town.stock[good].saturating_sub(n);
        }
        self.record(
            game,
            if fold {
                "Die Wölfe haben drei Schafe geholt. Der Schäfer sucht eine Minute lang die übrigen zusammen."
            } else {
                "Die Wölfe waren im Stall. Bis die Kühe wieder heraustrauen, vergeht eine Minute."
            },
            None,
            "warning",
        );
    }
}

fn site_name(game: &Game, site: usize) -> String {
    game.towns[0].buildings[site]
        .as_ref()
        .map_or("Hof".into(), |b| b.kind.plan_in(true).name.into())
}

#[derive(Clone, Copy)]
enum Guard {
    Watch,
    Hunter,
    Tower,
}
/// A company frightens them anywhere. Tower and hunter look after the fold.
fn scared(game: &Game, pack: Point, fold: Point) -> Option<Guard> {
    let men = game.squads.iter().any(|u| {
        u.side == 0
            && u.hp > 0
            && !u.kind.engine()
            && u.entrance.is_none()
            && distance(u.at, pack) < FEAR
    });
    if men {
        return Some(Guard::Watch);
    }
    if distance(pack, fold) > FEAR {
        return None;
    }
    let near = |kind: Kind| {
        game.towns[0].buildings.iter().flatten().any(|b| {
            b.kind == kind
                && b.built()
                && !b.gone
                && b.disruption == 0
                && distance(b.at, fold) < WATCHED
        })
    };
    if near(Kind::Hunter) {
        Some(Guard::Hunter)
    } else if near(Kind::Tower) {
        Some(Guard::Tower)
    } else {
        None
    }
}

/// The flock comes first, the cows of a farm will do. A fold behind closed
/// walls has no trail that leads to it.
fn trail(game: &Game) -> Option<(usize, Vec<Point>)> {
    let g = game.ground();
    let grid = Grid::new(g, &game.towns, 1, Travel::March);
    let houses = || game.towns[0].buildings.iter().flatten();
    let folds = game.towns[0].buildings.iter().enumerate();
    let mut folds: Vec<_> = folds
        .filter_map(|(i, b)| Some((i, b.as_ref()?)))
        .filter(|(_, b)| {
            matches!(b.kind, Kind::Sheepfold | Kind::Farm) && b.built() && b.disruption == 0
        })
        .collect();
    folds.sort_by_key(|(i, b)| (b.kind != Kind::Sheepfold, *i));
    folds.into_iter().find_map(|(i, b)| {
        // Far enough for a company to get there first, if it can be helped.
        let ring = [26, 30, 22, 34, 18, 14].into_iter().flat_map(|r| {
            (0..12).map(move |k| {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 12. + r as f32).sin_cos();
                (r as f32, s, c)
            })
        });
        ring.map(|(r, s, c)| [b.at[0] + s * r, b.at[1] + c * r])
            .filter(|&p| g.index(p).is_some() && g.zone(p) == WOODS)
            .filter(|&p| houses().all(|h| distance(h.at, p) > 10.))
            .find_map(|p| {
                let road = grid.route(p, b.door())?;
                let far = length(&road);
                (road.len() > 1 && (12. ..70.).contains(&far)).then_some((i, road))
            })
    })
}

fn regrow(game: &mut Game) {
    let pace = REGROWTH[season(game.tick)];
    let second = game.tick / HZ;
    let lodges: Vec<Point> = game.towns[0]
        .buildings
        .iter()
        .flatten()
        .filter(|b| b.kind == Kind::Hunter)
        .map(|b| b.at)
        .collect();
    for b in game.towns[0].buildings.iter_mut().flatten() {
        if b.kind == Kind::Hunter {
            let rivals = lodges
                .iter()
                .filter(|&&p| distance(p, b.at) < GROUNDS)
                .count();
            if second.is_multiple_of(pace * rivals.max(1) as u32) {
                b.catch = b.catch.map(|n| (n + 1).min(100));
            }
        }
    }
}
