//! What the people think of their lord. One number follows bread, warmth,
//! safety and justice at walking pace, so a single bad supper costs little
//! and a single feast does not buy a year.
use super::*;

const TURN: u32 = YEAR / 4;
const STEP: u32 = 12 * HZ;
const MIDDLE: i32 = 50;
/// Limits of goodwill and grievance. Each holds until five points past it.
const FOND: u32 = 70;
const SORE: u32 = 30;
const EASE: u32 = 5;
const THANKS: u32 = 65;
const THANKSGIVING: Goods = basic([0, 0, 4, 0, 6, 0, 4]);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reason {
    pub key: String,
    pub delta: i32,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mood {
    Sore,
    #[default]
    Calm,
    Fond,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Favour {
    pub value: u32,
    /// Direction of the slow drift: -1, 0 or 1.
    pub trend: i32,
    pub mood: Mood,
    /// The strongest three, for better or worse.
    pub reasons: Vec<Reason>,
    pub saved: Option<u32>,
    pub sacked: Option<u32>,
    pub feasted: Option<u32>,
    pub judged: Option<u32>,
    /// The lord paid instead of standing his ground.
    pub yielded: Option<u32>,
    pub joined: u32,
}
impl Default for Favour {
    fn default() -> Self {
        Self {
            value: MIDDLE as u32,
            trend: 0,
            mood: Mood::Calm,
            reasons: vec![],
            saved: None,
            sacked: None,
            feasted: None,
            judged: None,
            yielded: None,
            joined: 0,
        }
    }
}

impl Favour {
    pub(super) fn valid(&self, tick: u32) -> bool {
        self.value <= 100
            && self.trend.abs() <= 1
            && self.reasons.len() <= 3
            && self
                .reasons
                .iter()
                .all(|r| r.key.len() <= 20 && r.text.len() <= 200 && r.delta.abs() <= 50)
            && [
                self.saved,
                self.sacked,
                self.feasted,
                self.judged,
                self.yielded,
            ]
            .iter()
            .all(|t| t.is_none_or(|t| t <= tick))
            && self.joined <= tick
    }
    /// Ticks gained or lost by builders and families moving in.
    pub(crate) fn arrivals(&self, tick: u32) -> i32 {
        i32::from(tick.is_multiple_of(4)) * self.sign()
    }
    /// The same for everybody at work, a third as strong.
    pub(crate) fn labour(&self, tick: u32) -> i32 {
        i32::from(tick.is_multiple_of(12)) * self.sign()
    }
    fn sign(&self) -> i32 {
        match self.mood {
            Mood::Sore => -1,
            Mood::Calm => 0,
            Mood::Fond => 1,
        }
    }
    fn feel(&mut self) -> Option<&'static str> {
        let v = self.value;
        let next = match self.mood {
            _ if v >= FOND => Mood::Fond,
            _ if v < SORE => Mood::Sore,
            Mood::Fond if v >= FOND - EASE => Mood::Fond,
            Mood::Sore if v < SORE + EASE => Mood::Sore,
            _ => Mood::Calm,
        };
        let turned = next != self.mood;
        self.mood = next;
        match next {
            Mood::Fond if turned => Some(
                "Auf dem Markt spricht man gut von Euch. Neue Familien packen rascher an, und die Arbeit geht leichter von der Hand.",
            ),
            Mood::Sore if turned => Some(
                "Am Brunnen wird gemurrt. Neue Familien lassen sich Zeit, und die Arbeit stockt. Fragt den Vogt, woran es fehlt.",
            ),
            _ => None,
        }
    }
}

impl Realm {
    fn opinions(&self, game: &Game) -> Vec<Reason> {
        let now = game.tick;
        let t = &game.towns[0];
        let mut list = vec![];
        let mut say = |key: &str, delta: i32, text: &str| {
            list.push(Reason {
                key: key.into(),
                delta,
                text: text.into(),
            });
        };
        let kitchen = &self.borough;
        let meals = t.stock[BREAD] / self.meal(game);
        match kitchen.serving {
            _ if t.starving() => say("bread", -22, "Der Ort hungert"),
            _ if kitchen.short => say("bread", -14, "Die Speise reicht nicht für alle"),
            0 => say("bread", -6, "Die Kost ist schmal"),
            2 => say("bread", 10, "Der Tisch ist reich gedeckt"),
            _ if meals >= 6 => say("bread", 6, "Die Kammern sind voll"),
            _ if meals < 2 => say("bread", -3, "Die Kammern sind fast leer"),
            _ => {}
        }
        if kitchen.cold {
            say("warmth", -12, "Die Stuben sind kalt");
        } else if frozen(now) && t.stock[WOOD] >= t.residents {
            say("warmth", 4, "In jedem Herd brennt Feuer");
        }
        if kitchen.coats && frozen(now) {
            say("coats", 4, "Alle tragen warme Röcke");
        }
        match kitchen.round {
            1 if t.charters.holds(crate::crafts::BREWERS, 0) => {
                say("tavern", 10, "In der Schenke gibt es Freibier")
            }
            1 => say("tavern", 5, "In der Schenke fließt Bier"),
            2 => say("tavern", 8, "In der Schenke gibt es Wein"),
            _ if t.has(Kind::Tavern) => say("tavern", -3, "Die Schenke ist trocken"),
            _ if t.residents >= 20 && self.known.contains(&Kind::Tavern) => {
                say("tavern", -3, "Abends fehlt eine Schenke")
            }
            _ => {}
        }
        // Half a day's wind is enough to know where the hides hang.
        let stink = t.buildings.iter().flatten().any(|b| {
            b.kind == Kind::Tannery
                && b.built()
                && t.buildings
                    .iter()
                    .flatten()
                    .any(|h| h.kind.beds() > 0 && h.built() && distance(h.at, b.at) < 10.)
        });
        if stink {
            say("stench", -4, "Die Gerberei stinkt bis in die Stuben");
        }
        if t.homes <= t.residents {
            say("homes", -5, "Für neue Familien fehlt ein Dach");
        } else if t.homes >= t.residents + 4 {
            say("homes", 4, "Neue Familien finden ein Dach");
        }
        let burnt = self
            .visits
            .iter()
            .filter(|v| v.known && v.burnt > now)
            .count();
        match burnt {
            0 => {}
            1 => say("villages", -5, "Ein geplündertes Dorf wartet auf Hilfe"),
            _ => say("villages", -10, "Geplünderte Dörfer warten auf Hilfe"),
        }
        let within = |at: Option<u32>, span: u32| at.is_some_and(|t| now < t + span);
        if within(self.favour.sacked, TURN) {
            say("safety", -10, "Die Räuber standen im Burghof");
        } else if within(self.favour.saved, 2 * TURN) {
            say("safety", 8, "Die Wache hält die Räuber fern");
        }
        if within(self.favour.yielded, TURN) {
            say("tribute", -7, "Ihr habt Euch die Ruhe erkauft");
        }
        if t.arrears > 0 {
            say("wages", -6, "Die Wache wartet auf ihren Sold");
        }
        if t.has(Kind::Minster) {
            say("minster", 10, "Alle sind stolz auf das Münster");
        }
        if within(self.favour.feasted, YEAR) {
            say("feast", 8, "Vom Fest erzählt noch das ganze Dorf");
        } else if now > YEAR {
            say("feast", -3, "Lange hat niemand mehr gefeiert");
        }
        if within(self.favour.judged, TURN) {
            say("justice", 6, "Euer Urteil fand man gerecht");
        } else if now > TURN {
            say("justice", -4, "Das Hofgericht wartet auf Euer Wort");
        }
        if self.parish.working(0, game) {
            say("alms", 6, "Die Pfarrei sorgt für die Armen");
        }
        let (mut hands, mut idle) = (0, 0);
        for b in t.buildings.iter().flatten().filter(|b| b.built()) {
            let plan = b.kind.plan_in(true);
            if plan.output.is_none() {
                continue;
            }
            // A smelter between two loads of ore has earned its rest.
            if !b.kind.recipes().is_empty() {
                continue;
            }
            hands += 1;
            let starved = b.phase == town::Phase::Waiting
                && plan.input.is_some_and(|good| t.stock[good] == 0);
            idle += u32::from(!b.on || b.travel == 0 || b.disruption > 0 || starved);
        }
        if idle > 0 && idle * 4 >= hands {
            say("work", -4, "Viele Hände haben nichts zu tun");
        } else if hands >= 4 && idle == 0 {
            say("work", 3, "Jede Hand hat Arbeit");
        }
        list
    }

    pub(super) fn favour_step(&mut self, game: &mut Game) {
        let now = game.tick;
        if self.feast.is_some() {
            self.favour.feasted = Some(now);
        }
        if self.decree.is_some() {
            self.favour.judged = Some(now);
        }
        if now.is_multiple_of(STEP) {
            let mut reasons = self.opinions(game);
            if reasons.iter().any(|r| r.key == "stench") {
                self.linden.mark(linden::Event::Stench);
            }
            let goal = MIDDLE + reasons.iter().map(|r| r.delta).sum::<i32>();
            let f = &mut self.favour;
            let trend = (goal.clamp(0, 100) - f.value as i32).signum();
            f.value = f.value.saturating_add_signed(trend).min(100);
            f.trend = trend;
            reasons.sort_by_key(|r| std::cmp::Reverse(r.delta.abs()));
            reasons.truncate(3);
            f.reasons = reasons;
            if let Some(text) = f.feel() {
                let cue = if f.mood == Mood::Fond {
                    "ready"
                } else {
                    "warning"
                };
                self.record(game, text, None, cue);
            }
        }
        if now % YEAR == 2 * TURN + TURN / 3 && self.favour.value >= THANKS {
            credit(&mut game.towns[0].stock, THANKSGIVING);
            self.record(
                game,
                "Erntedank · Die Bauern stellen Euch 6 Speise, 4 Korn und 4 Taler vors Tor. Niemand hat sie darum gebeten.",
                None,
                "ready",
            );
        }
        self.volunteers(game);
    }

    /// Goodwill fills a small watch, never a large army.
    fn volunteers(&mut self, game: &mut Game) {
        let t = &game.towns[0];
        if self.favour.value < FOND + 5
            || !game.tick.is_multiple_of(STEP)
            || game.tick < self.favour.joined + 2 * TURN
            || self.attack.is_some()
            || t.hunger > 0
            || game.army(0).0 >= 5
            || !t.queue.is_empty()
            || t.homes < t.residents + 4
        {
            return;
        }
        self.favour.joined = game.tick;
        game.muster(0, Job::Spear);
        let army = game.army(0).0;
        game.towns[0].census(army);
        self.record(
            game,
            "Freiwillige am Tor! Drei Bauernsöhne haben sich Speere geschnitzt und wollen Euch dienen.",
            None,
            "ready",
        );
    }
}
