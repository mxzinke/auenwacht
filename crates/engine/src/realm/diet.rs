//! Lasting agreements between houses. The seal is earned by a real journey
//! from the founding keep, so the player can recall a proposal in transit.
//! After three seals the estates offer a renewable, year-long charge.
use super::*;

const WINTER: u32 = 3;
const PROJECTS: [Tale; 5] = [
    Tale {
        title: "Die letzte Saat",
        letter: "Als der Bach im Frost stand, saß vor meinem Ofen eine Mutter mit zwei Kindern. Der letzte Sack war für die Aussaat bestimmt. In diesem Jahr will ich für solche Tage vorsorgen. Was soll aus der alten Scheune werden?",
        place: 0,
        needs: [Need::Protection, Need::Service],
        choices: [
            Grant {
                name: "Winterkorn",
                effect: "Eure Kornhöfe und die Dörfer unter Eurem Schutz liefern im Winter drei Säcke Korn je Fuhre statt eines.",
                ending: "Bis zum Dach liegt Saatgut in der Scheune. Jutta gibt im Winter jedem Hof zwei Säcke mehr.",
                price: basic([10, 4, 8, 0, 0, 0, 2]),
                task: Errand::Grain,
            },
            Grant {
                name: "Armenküche",
                effect: "Geplünderte Orte kommen durch Juttas Suppenwagen in 45 statt 180 Sekunden wieder auf die Beine.",
                ending: "Der erste Kessel steht über dem Feuer. Nach jedem Überfall fahren Juttas Leute den Familien zu Hilfe.",
                price: basic([5, 6, 0, 2, 8, 0, 2]),
                task: Errand::Charity,
            },
        ],
    },
    Tale {
        title: "Die Rappen vom Falkenstein",
        letter: "Auf dem Falkenstein stehen noch die Tröge unserer Väter. Ida hat im Tal drei junge Rappen gekauft. Schickt uns Futter und Eisen. Sollen unsere Reiter die Pässe bewachen oder den Fuhrleuten frische Pferde stellen?",
        place: 7,
        needs: [Need::Keep, Need::Building(Kind::Stable)],
        choices: [
            Grant {
                name: "Berittene Boten",
                effect: "Bei jedem neuen Überfall bleiben Euch 62 statt 38 Sekunden, bis die Räuber anrücken.",
                ending: "Ida wartet mit gesattelten Pferden am Pass. Ihre Boten bringen nun früher Kunde von Räubern.",
                price: basic([5, 0, 6, 0, 4, 4, 4]),
                task: Errand::Blades,
            },
            Grant {
                name: "Pferdewechsel",
                effect: "Alle neuen Fuhren für Bitten und Siegel fahren um ein Drittel schneller.",
                ending: "Die Pferde stehen zum Wechsel bereit. Die Fuhrleute kommen nun um ein Drittel schneller voran.",
                price: basic([11, 0, 8, 0, 0, 3, 5]),
                task: Errand::Beams,
            },
        ],
    },
    Tale {
        title: "Alheyds Kräuterbuch",
        letter: "Unter dem Einband fand ich die Zeichnung eines Pfades zur Abtei. Manche der Kräuter wachsen nur dort oben. Begleitet die Pilger zu den Schwestern. Sollen wir mit ihnen Heiler ausbilden oder die verborgenen Pfade erkunden?",
        place: 14,
        needs: [Need::Building(Kind::Church), Need::Pilgrimage],
        choices: [
            Grant {
                name: "Kräuterkundige",
                effect: "In unversehrten Dörfern Eurer Verbündeten versorgen die Heiler ruhende Trupps. Alle zwei Sekunden kehren fünf Punkte Stärke zurück.",
                ending: "Alheyd hat ihr Buch weitergegeben. In jedem verbündeten Dorf versorgen Heiler die ruhende Wache.",
                price: basic([4, 0, 0, 3, 8, 0, 6]),
                task: Errand::Charity,
            },
            Grant {
                name: "Pfadfinder",
                effect: "Mit jedem Trupp erkundet Ihr das Land und entdeckt neue Orte im Umkreis von 30 statt 18 Schritten.",
                ending: "Die Schwestern haben alle Pässe verzeichnet. Eure Späher blicken weiter übers Land.",
                price: basic([5, 0, 0, 0, 6, 3, 7]),
                task: Errand::Wool,
            },
        ],
    },
    Tale {
        title: "Das Feuer im Schiefergrat",
        letter: "Dietrich und ich haben hinter dem eingestürzten Stollen einen zweiten Gang gefunden. Hier reicht die Wasserkraft für ein einziges Rad. Wem soll es dienen, den Waffenschmieden oder den Steinmetzen?",
        place: 17,
        needs: [Need::Protection, Need::Building(Kind::Smithy)],
        choices: [
            Grant {
                name: "Hammerwerk",
                effect: "Alle Aufträge der Schmiede kommen doppelt so rasch voran. Das gilt auch für Trupps, die Eisen brauchen.",
                ending: "Der Wasserhammer schlägt Tag und Nacht. Mechthild liefert den Schmieden den Stahl in halber Zeit.",
                price: basic([8, 8, 0, 0, 0, 6, 4]),
                task: Errand::Smith,
            },
            Grant {
                name: "Bauhütte",
                effect: "Der Bau Eurer Gebäude und der Ausbau von Burgen gehen doppelt so rasch voran. Der Anmarsch dauert wie bisher.",
                ending: "Dietrich sägt die Quader am Bach. Mit vorgefertigten Steinen bauen die Maurer doppelt so rasch.",
                price: basic([12, 12, 0, 0, 0, 3, 4]),
                task: Errand::Stone,
            },
        ],
    },
    Tale {
        title: "Zwei Schlüssel zum Hafen",
        letter: "Das Salz unserer letzten Fahrt hat uns ein Haus am Kai eingebracht. Elsbeth hat zwei Schlüssel schmieden lassen. Einen behalten wir. Wer erhält den zweiten, die Gilde der Fuhrleute oder Euer Zöllner?",
        place: 23,
        needs: [Need::Protection, Need::Building(Kind::Market)],
        choices: [
            Grant {
                name: "Gilde der Fuhrleute",
                effect: "Ihr könnt fünf Bitten und Siegelfahrten zugleich übernehmen. Bislang waren es drei.",
                ending: "Die Fuhrleute halten Rat in Elsbeths Haus. Fünf Aufträge können gleichzeitig auf die Reise gehen.",
                price: basic([12, 5, 0, 0, 5, 2, 6]),
                task: Errand::Beams,
            },
            Grant {
                name: "Hafenzoll",
                effect: "Jeder unversehrte Hafen unter Eurem Schutz zahlt bei jeder Abgabe drei Taler mehr.",
                ending: "Am Kai hängt das Zollbrett. Die Schiffer entrichten an jedem Eurer Häfen drei Taler mehr.",
                price: basic([8, 9, 0, 0, 0, 3, 7]),
                task: Errand::Salt,
            },
        ],
    },
];

#[derive(Serialize)]
struct Tale {
    title: &'static str,
    letter: &'static str,
    place: usize,
    needs: [Need; 2],
    choices: [Grant; 2],
}
#[derive(Serialize)]
struct Grant {
    name: &'static str,
    effect: &'static str,
    #[serde(skip)]
    ending: &'static str,
    price: Goods,
    #[serde(skip)]
    task: Errand,
}
#[derive(Serialize)]
#[serde(tag = "kind", content = "building", rename_all = "lowercase")]
enum Need {
    Protection,
    Service,
    Keep,
    Building(Kind),
    Pilgrimage,
}

#[derive(Serialize)]
struct Duty {
    name: &'static str,
    tale: &'static str,
    prize: Goods,
}

const DUTIES: [Duty; 4] = [
    Duty {
        name: "Von Haus zu Haus",
        tale: "Drei verschiedene Häuser sollen Eure Hilfe erfahren. Erfüllt für jedes eine Bitte oder bringt ihm ein Siegel.",
        prize: basic([0, 0, 8, 6, 12, 0, 14]),
    },
    Duty {
        name: "Der Landfriede",
        tale: "Wehrt zwei Überfälle ab. Auch der Besuch einer eigenen Grenzwache zählt, jede Wache einmal im Amtsjahr.",
        prize: basic([0, 16, 0, 0, 5, 12, 10]),
    },
    Duty {
        name: "Ein Jahr der Einkehr",
        tale: "Führt die Pilger zu zwei verschiedenen heiligen Stätten und stiftet einmal Armenbrot in der Kirche.",
        prize: basic([0, 4, 6, 5, 10, 0, 18]),
    },
    Duty {
        name: "Die Spiele der Mark",
        tale: "Gebt ein Ritterturnier und sprecht in drei Jahreszeiten ein Urteil am Hof.",
        prize: basic([14, 14, 0, 0, 0, 5, 13]),
    },
];

#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diet {
    /// A house's final choice. None includes an undecided proposal in transit.
    pub seals: [Option<usize>; 5],
    pub honours: [u32; 4],
    pub charge: Option<Charge>,
    pub rounds: u32,
    /// -1 a lean year, 0 like any other, 1 a fat one.
    #[serde(default)]
    pub crop: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    pub kind: usize,
    pub until: u32,
    pub houses: u8,
    pub defended: u8,
    #[serde(default)]
    pub posts: u32,
    pub holy: u32,
    pub alms: bool,
    pub judgments: u8,
    pub tourney: bool,
    pub done: bool,
}

impl Charge {
    fn fulfilled(&self) -> bool {
        match self.kind {
            0 => self.houses.count_ones() >= 3,
            1 => self.defended >= 2,
            2 => self.holy.count_ones() >= 2 && self.alms,
            3 => self.judgments >= 3 && self.tourney,
            _ => false,
        }
    }
}

pub(super) fn catalog() -> serde_json::Value {
    json!({"tales":PROJECTS,"duties":DUTIES,"winter":WINTER})
}

/// A lean year, an ordinary one and a fat one.
pub(super) const CROPS: [[u32; 4]; 3] = [[3, 2, 2, 1], HARVEST, [3, 5, 7, 1]];
/// Lean years in a hundred, by severity. Two never follow each other.
const LEAN: [u32; 3] = [20, 35, 50];
const FAT: u32 = 25;
/// The peasants read the weather in the second month of spring.
const OMEN: u32 = YEAR / 16;
const SAYINGS: [[&str; 2]; 3] = [
    [
        "Bauernregel: Ist der Mai recht heiß und trocken, kriegt der Bauer kleine Brocken. Legt Vorräte an!",
        "Der Storch ist wieder abgereist und sagt nicht, warum. Die Bauern rechnen mit einer mageren Ernte. Legt Vorräte an!",
    ],
    [
        "Bauernregel: Kräht der Hahn auf dem Mist, ändert sich das Wetter, oder es bleibt, wie es ist.",
        "Die Bauern haben den Himmel befragt. Er war bewölkt.",
    ],
    [
        "Bauernregel: Ist der Mai kühl und nass, füllt's dem Bauern Scheun und Fass. Schafft Platz für das Korn!",
        "Die Störche bauen an, die Bauern reiben sich die Hände. Es wird ein fettes Jahr. Schafft Platz für das Korn!",
    ],
];

impl Diet {
    pub(crate) fn harvest(&self, tick: u32) -> u32 {
        let i = (tick / (YEAR / 4) % 4) as usize;
        if i == 3 && self.seals[0] == Some(0) {
            WINTER
        } else {
            CROPS[(self.crop + 1) as usize][i]
        }
    }
    /// From the first thin sheaves until the year turns.
    pub(crate) fn lean(&self, tick: u32) -> bool {
        self.crop < 0 && tick % YEAR >= YEAR / 4
    }
    pub(super) fn recovery(&self) -> u32 {
        if self.seals[0] == Some(1) {
            45 * HZ
        } else {
            180 * HZ
        }
    }
    pub(super) fn advance_warning(&self) -> u32 {
        if self.seals[1] == Some(0) { 24 * HZ } else { 0 }
    }
    pub(super) fn fresh_horses(&self) -> bool {
        self.seals[1] == Some(1)
    }
    pub(super) fn sight(&self) -> f32 {
        if self.seals[2] == Some(1) { 30. } else { 18. }
    }
    pub(crate) fn hammers(&self) -> bool {
        self.seals[3] == Some(0)
    }
    pub(crate) fn masons(&self) -> bool {
        self.seals[3] == Some(1)
    }
    pub(super) fn capacity(&self) -> usize {
        if self.seals[4] == Some(0) { 5 } else { 3 }
    }
    pub(super) fn toll(&self) -> u32 {
        if self.seals[4] == Some(1) { 3 } else { 0 }
    }

    pub(super) fn count(&self) -> usize {
        self.seals.iter().flatten().count()
    }
    pub(super) fn ongoing(&mut self, tick: u32) -> Option<&mut Charge> {
        self.charge.as_mut().filter(|c| !c.done && tick <= c.until)
    }
}

fn petition(id: u32, house: usize, choice: usize) -> Option<Petition> {
    let tale = PROJECTS.get(house)?;
    let grant = tale.choices.get(choice)?;
    Some(Petition {
        id,
        place: tale.place,
        task: grant.task,
        price: grant.price,
        reward: EMPTY,
        fame: 8,
        seal: Some(choice),
    })
}

impl Realm {
    /// What the coming summer holds is known early enough to act on it.
    pub(super) fn omens(&mut self, game: &mut Game) {
        if game.tick % YEAR != OMEN || game.tick < YEAR {
            return;
        }
        let year = game.tick / YEAR;
        let dice = (game.seed ^ year.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
        let dice = (dice ^ (dice >> 15)) % 100;
        let lean = LEAN[usize::from(game.trial.min(2))];
        let old = self.diet.crop;
        self.diet.crop = match dice {
            n if n < lean && old >= 0 => -1,
            n if n >= 100 - FAT => 1,
            _ => 0,
        };
        let text = SAYINGS[(self.diet.crop + 1) as usize][year as usize % 2];
        let cue = if self.diet.crop < 0 {
            "warning"
        } else {
            "ready"
        };
        self.record(game, text, None, cue);
    }
    pub(super) fn valid_diet(&self, game: &Game) -> bool {
        if self.diet.crop.abs() > 1 {
            return false;
        }
        let mut pending = [false; 5];
        for q in self.wagons.iter().map(|w| &w.quest) {
            let Some(choice) = q.seal else {
                continue;
            };
            let Some(p) = PLACES.get(q.place) else {
                return false;
            };
            if pending[p.house]
                || !self.houses[p.house].ally
                || !self.visits[q.place].known
                || self.diet.seals[p.house].is_some()
                || petition(q.id, p.house, choice).as_ref() != Some(q)
            {
                return false;
            }
            pending[p.house] = true;
        }
        let d = &self.diet;
        d.seals.iter().enumerate().all(|(i, slot)| {
            slot.is_none_or(|j| {
                j < 2 && self.houses[i].ally && self.visits[PROJECTS[i].place].known
            })
        }) && d.rounds <= game.tick / YEAR + 1
            && d.honours.iter().map(|&i| u64::from(i)).sum::<u64>() <= u64::from(d.rounds)
            && d.charge.as_ref().is_none_or(|c| {
                d.count() >= 3
                    && d.rounds > 0
                    && c.kind < DUTIES.len()
                    && c.until > game.tick
                    && c.until <= game.tick + YEAR
                    && c.houses < 1 << 5
                    && c.holy < 1 << PLACES.len()
                    && c.judgments <= 3
                    && c.defended <= 2
                    && c.posts.count_ones() <= u32::from(c.defended)
                    && c.posts < 1 << PLACES.len()
                    && PLACES.iter().enumerate().all(|(i, p)| {
                        c.posts & (1 << i) == 0 || p.kind == Camp && self.visits[i].claimed
                    })
                    && c.done == c.fulfilled()
            })
    }

    pub(super) fn invitation(&mut self, game: &mut Game, house: usize) {
        let tale = &PROJECTS[house];
        self.know(game, tale.place);
        self.record(
            game,
            format!(
                "{} · Ein Bote bringt einen Brief mit schwerem Siegel.",
                tale.title
            ),
            Some(tale.place),
            "ready",
        );
    }

    pub(super) fn propose(
        &mut self,
        game: &mut Game,
        house: usize,
        choice: usize,
    ) -> Result<(), String> {
        let q = petition(self.serial + 1, house, choice)
            .ok_or("Dieses Siegel ist dem Schreiber fremd.")?;
        let i = q.place;
        if !self.houses[house].ally {
            return Err("Schließt zuerst einen Bund mit diesem Haus.".into());
        }
        if self.diet.seals[house].is_some()
            || self
                .wagons
                .iter()
                .any(|w| w.quest.seal.is_some() && w.quest.place == i)
        {
            return Err(
                "Dieses Haus hat Euren Bescheid schon erhalten oder erwartet den Wagen.".into(),
            );
        }
        for need in &PROJECTS[house].needs {
            match need {
                Need::Protection if !self.visits[i].claimed => {
                    return Err(format!("Nehmt {} unter Euren Schutz.", PLACES[i].name));
                }
                Need::Service if self.houses[house].missions == 0 => {
                    return Err("Erfüllt eine Bitte für dieses Haus.".into());
                }
                Need::Keep
                    if !game.towns[0].buildings.iter().flatten().any(|b| {
                        b.kind == Kind::Castle && b.at == game.place(i).at && b.built()
                    }) =>
                {
                    return Err("Vollendet zuerst die neue Burg.".into());
                }
                Need::Building(k) if !game.towns[0].has(*k) => {
                    return Err(format!("{} fehlt noch.", k.plan_in(true).name));
                }
                Need::Pilgrimage if self.parish.badges[i] == 0 => {
                    return Err("Geleitet die Pilger nach Sankt Veit.".into());
                }
                _ => {}
            }
        }
        self.send(game, q)?;
        self.serial += 1;
        Ok(())
    }

    pub(super) fn seal(&mut self, game: &mut Game, house: usize, choice: usize) {
        let tale = &PROJECTS[house];
        let grant = &tale.choices[choice];
        self.diet.seals[house] = Some(choice);
        if house == 0 && choice == 1 {
            for v in &mut self.visits {
                v.burnt = v.burnt.min(game.tick + self.diet.recovery());
            }
        }
        self.record(
            game,
            format!(
                "{} · {} Euer Haus gewinnt ein Siegel und acht Ansehen.",
                grant.name, grant.ending
            ),
            Some(tale.place),
            "ready",
        );
        if self.diet.count() == 3 {
            self.record(game,"Drei Siegel am Pergament! Der Landtag ist eröffnet. Bei Hofe könnt Ihr nun ein Amt für ein Jahr übernehmen.",None,"ready");
        }
        if self.diet.count() == 5 {
            self.record(game,"Alle fünf Häuser tragen Euer Wort mit. Die Mark verleiht Euch die Würde des Landvogts. Der Landtag wird Euch weiterhin rufen.",None,"ready");
        }
    }

    pub(super) fn pledge(&mut self, game: &mut Game, kind: usize) -> Result<(), String> {
        if self.diet.count() < 3 {
            return Err("Bringt dem Landtag zuerst drei Siegel.".into());
        }
        if self.diet.charge.is_some() {
            return Err("Euer Amtsjahr ist noch nicht vorüber.".into());
        }
        let duty = DUTIES
            .get(kind)
            .ok_or("Dieses Amt kennt der Landtag nicht.")?;
        if kind == 3
            && !game.towns[0].buildings[0]
                .as_ref()
                .is_some_and(|b| b.rank >= 1)
        {
            return Err("Baut für die Spiele zuerst die Stammburg zur Ringburg aus.".into());
        }
        self.diet.rounds += 1;
        self.diet.charge = Some(Charge {
            kind,
            until: game.tick + YEAR,
            houses: 0,
            defended: 0,
            posts: 0,
            holy: 0,
            alms: false,
            judgments: 0,
            tourney: false,
            done: false,
        });
        self.record(game,format!("{} · Vor dem Landtag versprecht Ihr, diese Pflicht binnen eines Jahres zu erfüllen.",duty.name),None,"ready");
        Ok(())
    }

    pub(super) fn check_pledge(&mut self, game: &mut Game) {
        let Some(c) = &mut self.diet.charge else {
            return;
        };
        let duty = &DUTIES[c.kind];
        if !c.done && c.fulfilled() {
            c.done = true;
            self.renown += 12;
            self.diet.honours[c.kind] += 1;
            credit(&mut game.towns[0].stock, duty.prize);
            self.record(game,format!("{} · Ihr habt Euer Wort gehalten! Der Landtag schenkt Euch zwölf Ansehen und schickt die versprochene Gabe.",duty.name),None,"ready");
        }
        if self
            .diet
            .charge
            .as_ref()
            .is_some_and(|c| game.tick >= c.until)
        {
            let c = self.diet.charge.take().unwrap();
            let text = if c.done {
                "Euer Amtsjahr ist um. Wählt ein neues Amt vor dem Landtag."
            } else {
                "Euer Jahr ist um. Euer Versprechen blieb unerfüllt. Der Landtag bietet Euch ein neues Amt an."
            };
            self.record(game, text, None, "ready");
        }
    }

    pub(super) fn healers(&self, game: &mut Game) {
        if self.diet.seals[2] != Some(0) || !game.tick.is_multiple_of(2 * HZ) {
            return;
        }
        let places = &game.ground().places;
        for u in &mut game.squads {
            if u.side == 0
                && !u.kind.engine()
                && u.hp > 0
                && u.hp < 120
                && u.path.is_empty()
                && u.target.is_none()
                && court::HEARTH.iter().any(|&i| {
                    let p = places[i];
                    self.houses[p.house].ally
                        && self.visits[i].burnt <= game.tick
                        && distance(u.at, p.at) < 10.
                })
            {
                u.hp = (u.hp + 5).min(120);
            }
        }
    }
}
