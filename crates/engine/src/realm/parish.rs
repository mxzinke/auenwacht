//! A church supports one communal work at a time. A pilgrimage is a real
//! journey. Its party shares roads with porters, stops at hostiles and
//! searches for a fresh route when the player builds across its path.
use super::*;
use errands::Delay;

const WALK: f32 = 0.102;
const PROVISIONS: Goods = basic([0, 0, 0, 0, 4, 0, 1]);
const WORKS: [Goods; 3] = [
    basic([0, 0, 0, 0, 7, 0, 0]),
    basic([0, 0, 0, 0, 4, 0, 3]),
    basic([2, 0, 0, 0, 0, 0, 4]),
];

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Parish {
    pub work: Option<usize>,
    pub until: u32,
    pub alms: u32,
    pub walks: u32,
    /// Last year of arrival (one based), separately for each sacred place.
    pub badges: [u32; PLACES.len()],
    pub people: Option<Pilgrims>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pilgrims {
    pub place: usize,
    pub at: Point,
    pub road: Vec<Point>,
    pub wait: Option<Delay>,
    pub redraw: bool,
    pub left: u32,
    pub duration: u32,
}

pub(super) fn catalog() -> serde_json::Value {
    json!({"price":PROVISIONS,"works":WORKS,"duration":YEAR/4})
}
fn holy(i: usize) -> bool {
    PLACES
        .get(i)
        .is_some_and(|p| matches!(p.kind, Abbey | Shrine))
}
fn length(road: &[Point]) -> u32 {
    road.windows(2)
        .map(|p| (distance(p[0], p[1]) / WALK).ceil() as u32)
        .sum::<u32>()
        .max(1)
}
fn churches(t: &Town) -> impl Iterator<Item = &SiteState> {
    t.buildings
        .iter()
        .flatten()
        .filter(|b| b.kind == Kind::Church && b.built() && b.travel > 0)
}
pub(super) fn active(t: &Town) -> bool {
    churches(t).next().is_some()
}

impl Parish {
    pub(super) fn valid(&self, g: &Ground, tick: u32) -> bool {
        self.work.is_none_or(|j| j < WORKS.len())
            && self.until <= tick + YEAR / 4
            && self.alms < 100_000_000
            && self.walks < 100_000_000
            && self
                .badges
                .iter()
                .enumerate()
                .all(|(i, &year)| year == 0 || (holy(i) && year <= tick / YEAR + 1))
            && self.people.as_ref().is_none_or(|w| {
                holy(w.place)
                    && w.road.len() <= g.cm.len()
                    && g.index(w.at).is_some()
                    && w.road.iter().all(|&p| g.index(p).is_some())
                    && w.left <= w.duration
                    && w.duration > 0
                    && w.wait != Some(Delay::Guard)
            })
    }
    pub(super) fn working(&self, option: usize, game: &Game) -> bool {
        self.work == Some(option) && self.until > game.tick && active(&game.towns[0])
    }
}
impl Realm {
    pub(super) fn fund(&mut self, game: &mut Game, option: usize) -> Result<(), String> {
        if !active(&game.towns[0]) {
            return Err("Baut eine Kirche mit freiem Weg zum Markt oder Burgtor.".into());
        }
        let price = WORKS
            .get(option)
            .ok_or("Dieses Werk kennt die Pfarrei nicht.")?;
        if self.parish.until > game.tick {
            return Err("Die Pfarrei hat noch alle Hände voll zu tun.".into());
        }
        if option == 2
            && !self
                .parish
                .badges
                .iter()
                .enumerate()
                .any(|(i, &v)| v > 0 && PLACES[i].kind == Abbey)
        {
            return Err("Pilgert zuerst zu einer Abtei. Dort findet Ihr einen Lehrmeister.".into());
        }
        let village = self
            .visits
            .iter()
            .enumerate()
            .filter(|(i, v)| v.visited && PLACES[*i].kind == Hamlet)
            .min_by_key(|(i, v)| {
                (
                    v.burnt <= game.tick,
                    self.houses[PLACES[*i].house].trust,
                    *i,
                )
            })
            .map(|(i, _)| i);
        if option == 0 && village.is_none() {
            return Err("Besucht zuerst ein Dorf, das Euer Brot braucht.".into());
        }
        game.towns[0].pay(*price)?;
        self.parish.work = Some(option);
        self.parish.until = game.tick + YEAR / 4;
        let (text,place)=match option{
            0=>{
                let i=village.unwrap();
                self.visits[i].burnt=0;
                self.houses[PLACES[i].house].trust+=2;
                self.parish.alms+=1;
                if let Some(c)=self.diet.ongoing(game.tick) { c.alms=true; }
                self.renown+=3;
                (format!("{} · Die Pfarrei teilt Brot aus. Die Familien fassen wieder Vertrauen.",PLACES[i].name),Some(i))
            }
            1=>("Die Schwestern pflegen Eure Verwundeten im Siechenhaus. Sie werden doppelt so rasch gesund.".into(),None),
            _=>("In der Schreibstube entstehen Geleitbriefe. Erfüllte Bitten bringen zwei Taler mehr.".into(),None)
        };
        self.record(game, text, place, "ready");
        Ok(())
    }
    pub(super) fn pilgrim(&mut self, game: &mut Game, i: usize) -> Result<(), String> {
        if !holy(i) || !self.visits[i].known {
            return Err("Sucht eine Abtei oder ein Wegkreuz auf der Karte.".into());
        }
        if self.parish.people.is_some() {
            return Err("Die Pilger sind bereits unterwegs.".into());
        }
        if self.parish.badges[i] == game.tick / YEAR + 1 {
            return Err("Im kommenden Frühling könnt Ihr erneut dorthin pilgern.".into());
        }
        let p = game.place(i);
        let g = game.ground();
        let t = &game.towns[0];
        let mut sites = churches(t).collect::<Vec<_>>();
        sites.sort_by_key(|b| (distance(b.at, p.at) * 100.) as u32);
        if sites.is_empty() {
            return Err("Die Pilger brauchen eine Kirche mit freier Zufahrt.".into());
        }
        let grid = Grid::new(g, &game.towns, 0, Travel::Supply);
        // Trace the route back to the church. The pathfinder chooses a
        // walkable point outside the building footprint at its destination.
        let mut road = sites
            .iter()
            .find_map(|b| grid.route(p.door(), b.at))
            .ok_or("Der Pilgerweg ist abgeschnitten. Öffnet eine Zufahrt.")?;
        road.reverse();
        let duration = length(&road);
        game.towns[0].pay(PROVISIONS)?;
        self.parish.people = Some(Pilgrims {
            place: i,
            at: road.remove(0),
            road,
            left: duration,
            duration,
            wait: None,
            redraw: false,
        });
        self.record(
            game,
            format!(
                "Die Pilger sind auf dem Weg nach {}. Haltet die Straßen frei.",
                p.name
            ),
            Some(i),
            "ready",
        );
        Ok(())
    }
    pub(super) fn call_back(&mut self, game: &mut Game) -> Result<(), String> {
        let w = self
            .parish
            .people
            .take()
            .ok_or("Alle Pilger sind daheim.")?;
        self.record(
            game,
            "Die Pilger treten den Heimweg an. Der Reiseproviant ist aufgebraucht.",
            Some(w.place),
            "click",
        );
        Ok(())
    }

    pub(super) fn parish_step(&mut self, game: &mut Game) {
        if self.parish.work.is_some() && self.parish.until <= game.tick {
            self.parish.work = None;
            self.record(
                game,
                "Die Pfarrei hat ihr Werk vollbracht. Die Gemeinde wartet auf Euren nächsten Rat.",
                None,
                "ready",
            );
        }
        if self.parish.working(1, game) {
            for u in &mut game.squads {
                // Normal muster handles the very last tick, including the
                // bread cost and the existing infirmary improvement.
                if u.side == 0 && u.wounded > 1 {
                    u.wounded -= 1;
                }
            }
        }
        let Some(mut w) = self.parish.people.take() else {
            return;
        };
        let i = w.place;
        let p = game.place(i);
        if w.redraw || w.wait == Some(Delay::Road) && game.tick.is_multiple_of(3 * HZ) {
            w.redraw = false;
            if let Some(mut path) =
                Grid::new(game.ground(), &game.towns, 0, Travel::Supply).route(w.at, p.door())
            {
                w.left = length(&path);
                w.duration = w.duration.max(w.left);
                path.remove(0);
                w.road = path;
                w.wait = None;
            } else {
                w.wait = Some(Delay::Road)
            }
        }
        if w.wait != Some(Delay::Road) {
            let risk = game
                .squads
                .iter()
                .any(|u| u.side == 1 && u.hp > 0 && distance(u.at, w.at) < 7.);
            if risk && w.wait != Some(Delay::Danger) {
                game.note(
                    0,
                    "Räuber am Pilgerweg! Die Pilger warten auf die Wache.",
                    "warning",
                );
            }
            w.wait = risk.then_some(Delay::Danger);
        }
        if w.wait.is_none() {
            if let Some(&next) = w.road.first() {
                let d = distance(w.at, next);
                if d <= WALK {
                    w.at = w.road.remove(0);
                } else {
                    w.at = lerp(w.at, next, WALK / d);
                }
            }
            w.left = w.left.saturating_sub(1);
            if game.tick.is_multiple_of(HZ) {
                self.reveal(w.at, 8., game.ground());
            }
            if w.road.is_empty() {
                let first = self.parish.badges[i] == 0;
                self.parish.badges[i] = game.tick / YEAR + 1;
                self.parish.walks += 1;
                if let Some(c) = self.diet.ongoing(game.tick) {
                    c.holy |= 1 << i;
                }
                self.houses[p.house].trust += 1;
                self.visits[i].visited = true;
                self.renown += if first { 5 } else { 2 };
                let gift = if p.kind == Abbey {
                    credit(&mut game.towns[0].stock, basic([0, 0, 0, 3, 4, 0, 0]));
                    "Die Brüder lehren Eure Schreiber und teilen Mehl und Speise mit den Pilgern."
                } else {
                    credit(&mut game.towns[0].stock, basic([0, 0, 0, 0, 0, 0, 5]));
                    "Die Pilger stiften fünf Taler für die Gemeinde."
                };
                self.record(
                    game,
                    format!("{} · Die Pilger sind angekommen. {gift}", p.name),
                    Some(i),
                    "ready",
                );
                return;
            }
        }
        self.parish.people = Some(w);
    }
}
