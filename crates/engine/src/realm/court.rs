//! Alliances belong to places, marriages to named people. The consent at
//! court, the cost of the feast and its lasting marriage gift are separate
//! from the recurring duties of a liege.
use super::*;

const OATH: Goods = basic([5, 0, 0, 0, 3, 0, 4]);
const WEDDING: Goods = basic([4, 0, 4, 0, 9, 0, 8]);
const TOURNAMENT: Goods = basic([5, 0, 0, 0, 6, 2, 4]);
const LETTER: Goods = basic([0, 0, 0, 0, 3, 0, 3]);
const COURTS: [(&str, &str, &str, &str); 5] = [
    (
        "Erlenheim",
        "Jutta von Erlenheim",
        "Konrad",
        "Jutta führt den Kornspeicher der Erlenhöfe. Konrad hat nach der Fehde den alten Backofen für sie wieder aufgebaut.",
    ),
    (
        "Rabenau",
        "Hartwig von Rabenau",
        "Ida",
        "Hartwig und Ida ritten einst gemeinsam den Pass ab. Nun wollen sie auf dem Falkenstein das alte Gestüt erneuern.",
    ),
    (
        "Grünau",
        "Berthold von Grünau",
        "Alheyd",
        "Alheyd schrieb die Kräuterbücher von Sankt Veit ab. Berthold brachte ihr aus dem Süden die seltensten Samen.",
    ),
    (
        "Nordhalde",
        "Mechthild von Nordhalde",
        "Dietrich",
        "Mechthild kennt die Stollen im Schiefergrat. Dietrich hat auf der Passhöhe so manchen Winter an ihrer Seite verbracht.",
    ),
    (
        "Auenfels",
        "Friedrich von Auenfels",
        "Elsbeth",
        "Friedrich und Elsbeth teilen sich seit Jahren einen Salzkahn. Sie wünschen sich ein Haus am Kai von Grafenhafen.",
    ),
];
// The village at which a house receives the player's emissaries.
pub(super) const HEARTH: [usize; 5] = [0, 6, 11, 16, 21];
const DOWRY: [Goods; 3] = [
    basic([0, 0, 3, 0, 3, 0, 0]),
    basic([0, 2, 0, 0, 0, 2, 0]),
    basic([2, 0, 0, 0, 0, 0, 4]),
];
const TRIBUTE: [Goods; 5] = [
    basic([3, 0, 0, 0, 2, 0, 0]),
    basic([5, 1, 0, 0, 0, 0, 0]),
    basic([0, 0, 4, 1, 1, 0, 0]),
    basic([0, 4, 0, 0, 0, 1, 0]),
    basic([0, 0, 0, 0, 0, 0, 4]),
];
const SEASON: u32 = YEAR / 4;
const DURATION: u32 = 75 * HZ;
const COOLDOWN: u32 = 180 * HZ;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Gift {
    Fields,
    Forge,
    Trade,
}

#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub trust: u32,
    pub ally: bool,
    pub gift: Option<Gift>,
    pub missions: u32,
    pub letter: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Festival {
    pub house: Option<usize>,
    pub until: u32,
    pub prize: Goods,
}

#[derive(Serialize, Clone, Copy)]
struct Choice {
    name: &'static str,
    price: Goods,
    income: Goods,
    glory: u32,
}
const fn choice(name: &'static str, price: Goods, income: Goods, glory: u32) -> Choice {
    Choice {
        name,
        price,
        income,
        glory,
    }
}
#[derive(Serialize)]
struct Case {
    title: &'static str,
    tale: &'static str,
    options: [Choice; 2],
}
const CASES: [Case; 8] = [
    Case {
        title: "Das Weiderecht",
        tale: "Die Hirten finden das Gatter verschlossen. Wofür gebt Ihr die Allmende frei?",
        options: [
            choice(
                "Schafe weiden lassen",
                basic([0, 0, 0, 0, 3, 0, 0]),
                basic([0, 0, 0, 0, 0, 0, 3]),
                2,
            ),
            choice(
                "Korn säen lassen",
                basic([4, 0, 0, 0, 0, 0, 0]),
                basic([0, 0, 4, 0, 0, 0, 0]),
                1,
            ),
        ],
    },
    Case {
        title: "Ein langer Markttag",
        tale: "Die Kaufleute bitten um einen zweiten Markttag. Die Zünfte wollen dafür freie Stände.",
        options: [
            choice(
                "Den Zünften die Miete erlassen",
                basic([0, 0, 0, 0, 0, 0, 4]),
                basic([0, 0, 0, 0, 0, 2, 0]),
                4,
            ),
            choice(
                "Neue Stände errichten",
                basic([8, 0, 0, 0, 0, 0, 0]),
                basic([0, 0, 0, 0, 0, 0, 5]),
                1,
            ),
        ],
    },
    Case {
        title: "Die Nachlese",
        tale: "Noch steht Korn auf den Stoppeln. Die Armen bitten um das Recht zur Nachlese.",
        options: [
            choice(
                "Den Armen die Ähren lassen",
                basic([0, 0, 3, 0, 0, 0, 0]),
                basic([0, 0, 0, 0, 2, 0, 0]),
                6,
            ),
            choice(
                "Einen Speicher füllen",
                basic([5, 4, 0, 0, 0, 0, 0]),
                basic([0, 0, 5, 2, 0, 0, 0]),
                1,
            ),
        ],
    },
    Case {
        title: "Ein strenger Frost",
        tale: "Am Burgtor bitten Reisende um Einlass. Der Vorrat an Feuerholz schwindet.",
        options: [
            choice(
                "Die Halle öffnen",
                basic([7, 0, 0, 0, 3, 0, 0]),
                basic([0, 0, 0, 0, 0, 0, 4]),
                7,
            ),
            choice(
                "Einen Schuppen zimmern",
                basic([4, 0, 0, 0, 0, 0, 0]),
                basic([3, 0, 0, 0, 0, 0, 0]),
                2,
            ),
        ],
    },
    Case {
        title: "Nach der Schneeschmelze",
        tale: "Schlamm liegt in der Furt. Müller und Fuhrleute bitten um Eure Hilfe.",
        options: [
            choice(
                "Den Mühlgraben räumen",
                basic([3, 0, 0, 0, 4, 0, 0]),
                basic([0, 0, 0, 4, 0, 0, 0]),
                3,
            ),
            choice(
                "Einen Steg schlagen",
                basic([11, 2, 0, 0, 0, 0, 0]),
                basic([0, 0, 0, 0, 0, 1, 4]),
                2,
            ),
        ],
    },
    Case {
        title: "Das Recht der Falkner",
        tale: "Eine seltene Brut nistet im alten Forst. Die Falkner und die Holzhauer sind im Streit.",
        options: [
            choice(
                "Den Horst unter Schutz stellen",
                basic([0, 0, 0, 0, 0, 0, 5]),
                basic([0, 0, 0, 0, 0, 0, 3]),
                5,
            ),
            choice(
                "Am Waldrand schlagen lassen",
                basic([0, 0, 0, 0, 3, 1, 0]),
                basic([8, 0, 0, 0, 0, 0, 0]),
                1,
            ),
        ],
    },
    Case {
        title: "Eine neue Glocke",
        tale: "Die zersprungene Glocke ruft niemanden mehr zum Abendgebet. Wer nimmt sich ihrer an?",
        options: [
            choice(
                "Die Glockengießer holen",
                basic([0, 0, 0, 0, 0, 3, 5]),
                basic([0, 0, 0, 0, 3, 0, 2]),
                7,
            ),
            choice(
                "Die Schmiede beauftragen",
                basic([0, 0, 0, 0, 0, 1, 2]),
                basic([0, 2, 0, 0, 0, 1, 0]),
                2,
            ),
        ],
    },
    Case {
        title: "Die Lichter der Mark",
        tale: "Zur längsten Nacht ziehen die Sänger von Hof zu Hof. Wo sollen sie einkehren?",
        options: [
            choice(
                "An den Feuerstellen der Dörfer",
                basic([3, 0, 0, 0, 5, 0, 0]),
                basic([0, 0, 3, 1, 0, 0, 0]),
                6,
            ),
            choice(
                "Am reichen Tisch der Gilde",
                basic([0, 0, 0, 3, 3, 0, 0]),
                basic([0, 0, 0, 0, 0, 0, 6]),
                1,
            ),
        ],
    },
];
pub(super) fn catalog() -> serde_json::Value {
    let houses:Vec<_>=COURTS.iter().enumerate().map(|(i,(name,spouse,kin,tale))|json!({
        "name":name,"spouse":spouse,"kin":kin,"tale":tale,"home":HEARTH[i],"tribute":TRIBUTE[i]
    })).collect();
    json!({"houses":houses,"oath":OATH,"wedding":WEDDING,"letter":LETTER,"tourney":TOURNAMENT,"gifts":DOWRY,"cases":CASES,"duration":DURATION})
}
impl Realm {
    pub(super) fn valid_court(&self) -> bool {
        self.houses.iter().all(|h| {
            h.trust < 100_000_000 && h.missions <= self.quests && (h.gift.is_none() || h.ally)
        }) && self.feast.as_ref().is_none_or(|f| {
            f.house.is_none_or(|i| i < COURTS.len()) && f.prize.iter().all(|v| *v <= LIMIT)
        }) && self.decree.is_none_or(|i| i < 2)
    }
    pub(super) fn court(&mut self, game: &mut Game, act: Deed) -> Result<(), String> {
        let t = &mut game.towns[0];
        if let Deed::Charter { option } = act {
            if game.tick < 90 * HZ || self.decree.is_some() {
                return Err("Es liegt keine neue Bitte vor.".into());
            }
            let case = &CASES[(game.tick / SEASON) as usize % CASES.len()];
            let c = case
                .options
                .get(option)
                .ok_or("Dieses Urteil steht Euch nicht zu.")?;
            t.pay(c.price)?;
            self.decree = Some(option);
            self.chartered += 1;
            if let Some(c) = self.diet.ongoing(game.tick) {
                c.judgments = (c.judgments + 1).min(3);
            }
            self.renown += c.glory;
            self.record(game, format!("{} · {}", case.title, c.name), None, "trade");
            return Ok(());
        }
        let festive = matches!(act, Deed::Tourney | Deed::Marry { .. });
        if festive {
            if self.feast.is_some() || game.tick < self.next_feast {
                return Err("Lasst dem Hof nach dem letzten Fest etwas Ruhe.".into());
            }
            if t.buildings[0].as_ref().is_none_or(|b| b.rank < 1) {
                return Err("Baut die Stammburg für den Festsaal aus.".into());
            }
            if t.under_fire > 0 {
                return Err("Verteidigt zuerst das Burgtor.".into());
            }
        }
        if act == Deed::Tourney {
            let fighters = game
                .squads
                .iter()
                .filter(|u| {
                    u.side == 0 && u.hp > 0 && !u.kind.engine() && distance(u.at, castle(0)) < 14.
                })
                .count();
            if fighters < 2 {
                return Err("Versammelt zwei kampfbereite Trupps an der Stammburg.".into());
            }
            t.pay(TOURNAMENT)?;
            if let Some(c) = self.diet.ongoing(game.tick) {
                c.tourney = true;
            }
            let prize = basic([0, 0, 0, 0, 0, 1, 5 + fighters.min(5) as u32]);
            self.feast = Some(Festival {
                house: None,
                until: game.tick + DURATION,
                prize,
            });
            self.next_feast = game.tick + COOLDOWN;
            self.renown += 4;
            self.record(
                game,
                "Die Herolde rufen zum Turnier. Gäste aus allen Teilen der Mark finden sich ein.",
                None,
                "ready",
            );
            return Ok(());
        }
        let i = match act {
            Deed::Alliance { house } | Deed::Reconcile { house } | Deed::Marry { house, .. } => {
                house
            }
            _ => return Err("Dieser Wunsch gehört nicht vor den Hof.".into()),
        };
        let h = self.houses.get_mut(i).ok_or("Unbekanntes Haus.")?;
        let (name, spouse, kin, _) = COURTS[i];
        if !self.visits[HEARTH[i]].visited {
            return Err(format!("Besucht zuerst {name}."));
        }
        if self
            .attack
            .as_ref()
            .is_some_and(|a| a.place == Some(HEARTH[i]))
        {
            return Err("Das Dorf bittet zuerst um Schutz vor den Räubern.".into());
        }
        match act {
            Deed::Reconcile { .. } => {
                if game.tick < h.letter {
                    return Err("Der Bote ist noch nicht zurück.".into());
                }
                t.pay(LETTER)?;
                h.trust += 1;
                self.visits[HEARTH[i]].burnt = 0;
                h.letter = game.tick + 150 * HZ;
                self.record(
                    game,
                    format!("Speise und Taler für {name} · Das Haus dankt Euch für die Hilfe."),
                    Some(HEARTH[i]),
                    "trade",
                );
            }
            Deed::Alliance { .. } => {
                if h.ally {
                    return Err("Der Bund wurde bereits besiegelt.".into());
                }
                if h.trust < 2 {
                    return Err(format!("Gewinnt zuerst zweimal das Vertrauen von {name}."));
                }
                t.pay(OATH)?;
                h.ally = true;
                self.invitation(game, i);
                self.renown += 4;
                self.record(
                    game,
                    format!("Haus {name} steht Euch bei. Seine Schützen wachen über das Dorf."),
                    Some(HEARTH[i]),
                    "ready",
                );
            }
            Deed::Marry { gift, .. } => {
                if !h.ally || h.trust < 5 || h.missions == 0 {
                    return Err(
                        "Schließt einen Bund, erfüllt eine Bitte und gewinnt fünfmal Vertrauen."
                            .into(),
                    );
                }
                if h.gift.is_some() {
                    return Err("Dieses Paar hat bereits geheiratet.".into());
                }
                t.pay(WEDDING)?;
                h.gift = Some(gift);
                let blessing = if parish::active(t) {
                    self.renown += 3;
                    h.trust += 1;
                    "Der Pfarrer segnet den Bund. Die Hochzeitsglocken läuten!"
                } else {
                    "Die Gäste ziehen zum Festplatz."
                };
                self.renown += 9;
                self.feast = Some(Festival {
                    house: Some(i),
                    until: game.tick + DURATION,
                    prize: EMPTY,
                });
                self.next_feast = game.tick + COOLDOWN;
                let kin = format!("{kin} von {}", t.home_name());
                self.record(
                    game,
                    format!("{kin} und {spouse} haben einander das Jawort gegeben. {blessing}"),
                    Some(HEARTH[i]),
                    "ready",
                );
            }
            _ => unreachable!(),
        }
        Ok(())
    }
    pub(super) fn court_step(&mut self, game: &mut Game) {
        if self.feast.as_ref().is_some_and(|f| game.tick >= f.until) {
            let f = self.feast.take().unwrap();
            credit(&mut game.towns[0].stock, f.prize);
            if f.house.is_none() {
                self.record(
                    game,
                    format!(
                        "Das Turnier ist entschieden. {} Taler und ein Eisen gehen an die Wache.",
                        f.prize[COINS]
                    ),
                    None,
                    "ready",
                );
            } else {
                self.record(
                    game,
                    "Die letzten Gäste ziehen heim. Die Morgengabe bleibt dem jungen Paar.",
                    None,
                    "trade",
                );
            }
        }
        if game.tick.is_multiple_of(TITHE) {
            let mut total = EMPTY;
            for (i, v) in self.visits.iter().enumerate().filter(|(_, v)| v.claimed) {
                if v.burnt <= game.tick {
                    let mut due = yield_of(i);
                    if PLACES[i].kind == Hamlet {
                        due[GRAIN] = self.diet.harvest(game.tick - 1);
                    } else if PLACES[i].kind == Port {
                        due[COINS] += self.diet.toll();
                    }
                    credit(&mut total, due);
                }
            }
            for (i, h) in self.houses.iter().enumerate() {
                if h.ally && self.visits[HEARTH[i]].burnt <= game.tick {
                    credit(&mut total, TRIBUTE[i]);
                }
                if let Some(g) = h.gift {
                    credit(&mut total, DOWRY[g as usize]);
                }
            }
            // The final harvest of a season belongs to the decree that was in force.
            if let Some(j) = self.decree {
                credit(
                    &mut total,
                    CASES[((game.tick - 1) / SEASON) as usize % CASES.len()].options[j].income,
                );
            }
            if total != EMPTY {
                let lost = game.towns[0].income(total);
                let text = if lost[COINS] > 0 {
                    "Die Abgaben aus der Mark sind da, aber die Schatzkammer ist voll. Der Rest bleibt bei den Bauern."
                } else if lost != EMPTY {
                    "Die Abgaben aus der Mark sind da, aber die Kammern sind voll. Der Rest bleibt bei den Bauern."
                } else {
                    "Die Abgaben aus der Mark treffen in der Burg ein."
                };
                game.note(0, text, "trade");
            }
        }
        if game.tick == 90 * HZ || game.tick.is_multiple_of(SEASON) {
            self.decree = None;
            let matter = &CASES[(game.tick / SEASON) as usize % CASES.len()];
            game.note(
                0,
                format!("{} · Der Hof bittet um Euer Urteil.", matter.title),
                "ready",
            );
        }
    }
}
