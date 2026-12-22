//! The court linden. Every guild has a bough with five leaves, and a leaf
//! opens as soon as its one number is full. Three leaves on a bough are
//! proof enough for a letter. A few leaves only show themselves afterwards.
use super::*;
use crate::{battle::Arm, crafts::*};

/// Letters a lord may seal, by title.
const LETTERS: [usize; 5] = [1, 2, 3, 5, 6];
/// Leaves on the bough before its guild may ask.
const ASKING: usize = 3;
const RENEWAL: Goods = with(EMPTY, COINS, 10);
const CROWN: u32 = 3;

/// Things that happen once and leave no trace in any store.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Event {
    WinterTable,
    WarmTable,
    BeerNight,
    AltarWine,
    Train,
    Sneeze,
    PaidBack,
    Toast,
    Stench,
    Pitch,
    Treat,
}
const EVENTS: usize = 11;

#[derive(Clone, Copy)]
enum Gauge {
    Made(&'static [usize]),
    Fish,
    Minster,
    Riders,
    Schooled,
    Foiled,
    Veteran,
    Sworn,
    Count(Event),
}
use Gauge::*;
struct Leaf {
    name: &'static str,
    text: &'static str,
    need: u32,
    gauge: Gauge,
}
const fn leaf(name: &'static str, text: &'static str, need: u32, gauge: Gauge) -> Leaf {
    Leaf {
        name,
        text,
        need,
        gauge,
    }
}
const OPEN: usize = 5 * GUILDS;
const LEAVES: [Leaf; OPEN + 6] = [
    leaf("Ährenwort", "Korn ernten", 30, Made(&[GRAIN])),
    leaf("Weiß wie der Müller", "Mehl mahlen", 60, Made(&[FLOUR])),
    leaf("Unser täglich Brot", "Speise liefern", 200, Made(&[BREAD])),
    leaf("Petri Dank", "Speise aus Fischerhütten", 60, Fish),
    leaf(
        "Der Winter kann kommen",
        "Wintermahlzeiten, die für alle reichen",
        10,
        Count(Event::WinterTable),
    ),
    leaf("Der Wald gibt nach", "Holz schlagen", 100, Made(&[WOOD])),
    leaf("Steinreich", "Stein brechen", 120, Made(&[STONE])),
    leaf("Nach Maß", "Quader hauen", 40, Made(&[ASHLAR])),
    leaf("Ein Brett vorm Kopf", "Bretter sägen", 60, Made(&[PLANKS])),
    leaf("Hoch hinaus", "Ein Münster vollenden", 1, Minster),
    leaf("Glück auf", "Eisenerz fördern", 30, Made(&[ORES[0]])),
    leaf("Schwarzarbeit", "Holzkohle brennen", 60, Made(&[COAL])),
    leaf("Eisen im Feuer", "Eisen schmelzen", 60, Made(&[IRON])),
    leaf(
        "Scharfe Ware",
        "Waffen schmieden",
        12,
        Made(&[HALBERDS, CROSSBOWS, SWORDS]),
    ),
    leaf("Donnerwetter", "Pulver mahlen", 24, Made(&[POWDER])),
    leaf("Hoch die Stangen", "Hopfen ernten", 30, Made(&[HOPS])),
    leaf("Hopfen und Malz", "Bier brauen", 80, Made(&[BEER])),
    leaf(
        "Die letzte Runde",
        "Abende mit Bier in der Schenke",
        20,
        Count(Event::BeerNight),
    ),
    leaf("Unter den Füßen", "Wein keltern", 30, Made(&[WINE])),
    leaf(
        "Messwein",
        "Fässer Wein ans Münster",
        5,
        Count(Event::AltarWine),
    ),
    leaf("Gut geschoren", "Wolle scheren", 30, Made(&[WOOL])),
    leaf("Am seidenen Faden", "Tuch weben", 40, Made(&[CLOTH])),
    leaf("Die zweite Haut", "Leder gerben", 24, Made(&[LEATHER])),
    leaf(
        "Warm ums Herz",
        "Wintermahlzeiten mit Röcken für alle",
        8,
        Count(Event::WarmTable),
    ),
    leaf("Fest im Sattel", "Reitertrupps im Dienst", 3, Riders),
    leaf("Stillgestanden", "Geschulte Trupps", 3, Schooled),
    leaf("An der Nase herum", "Umtriebe vereiteln", 4, Foiled),
    leaf(
        "Frühstück fällt aus",
        "Proviantzüge erbeuten",
        2,
        Count(Event::Train),
    ),
    leaf("Alte Haudegen", "Siege mit demselben Trupp", 5, Veteran),
    leaf("Feder statt Schwert", "Herren schwören Urfehde", 3, Sworn),
    leaf(
        "Das Fass hat geniest",
        "Ihr habt nachgesehen. Gesundheit!",
        1,
        Count(Event::Sneeze),
    ),
    leaf(
        "Man zahlt für Ruhe",
        "Die Räuber gaben den Baumeister gegen Aufpreis zurück.",
        1,
        Count(Event::PaidBack),
    ),
    leaf(
        "Zum Wohl, Herr Feind",
        "Zwanzig Fass Bier haben die Seite gewechselt.",
        1,
        Count(Event::Toast),
    ),
    leaf(
        "Der Wind steht schlecht",
        "Die Gerberei steht dort, wo alle etwas davon haben.",
        1,
        Count(Event::Stench),
    ),
    leaf(
        "Pech gehabt",
        "Der erste Kessel hat sein Ziel gefunden.",
        1,
        Count(Event::Pitch),
    ),
    leaf(
        "Die Zeche zahlt der Herr",
        "Schmale Kost, aber Wein für alle.",
        1,
        Count(Event::Treat),
    ),
];

struct Privilege {
    name: &'static str,
    gain: &'static str,
    cost: &'static str,
}
const fn right(name: &'static str, gain: &'static str, cost: &'static str) -> Privilege {
    Privilege { name, gain, cost }
}
const NAMES: [&str; GUILDS] = [
    "Bauern & Bäcker",
    "Bauhütte",
    "Berg & Feuer",
    "Brauer & Winzer",
    "Tuch & Leder",
    "Wache",
];
const RIGHTS: [[Privilege; 2]; GUILDS] = [
    [
        right(
            "Große Laibe",
            "Aus einem Mehl werden 3 Speise statt 2.",
            "Das Backen dauert um die Hälfte länger.",
        ),
        right(
            "Frühmahd",
            "Kornhöfe arbeiten um ein Viertel schneller.",
            "Im Winter ruhen sie.",
        ),
    ],
    [
        right(
            "Steinrecht",
            "Aus 5 Stein werden 3 Quader. Bisher brauchte es 6.",
            "Jeder Quader dauert um ein Viertel länger.",
        ),
        right(
            "Flößerrecht",
            "Sägemühlen liefern 4 Bretter statt 3.",
            "Ohne Wasser brauchen Sägemühlen doppelt so lange.",
        ),
    ],
    [
        right(
            "Waffenvorrang",
            "Waffen sind um fast ein Drittel schneller fertig.",
            "Jede braucht eine Holzkohle mehr.",
        ),
        right(
            "Münzrecht",
            "Aus einem Silbererz werden 6 Taler statt 4.",
            "Das Silber braucht 2 Holzkohle.",
        ),
    ],
    [
        right(
            "Freibier",
            "Bier in der Schenke hebt die Gunst doppelt.",
            "Es bringt kein Zapfgeld mehr.",
        ),
        right(
            "Starkbier",
            "Der Markt zahlt je Handel 2 Taler mehr für Bier.",
            "Jeder Sud braucht 3 Korn statt 2.",
        ),
    ],
    [
        right(
            "Winterrock",
            "Ein Ballen Tuch kleidet 18 Leute statt 12.",
            "Die Weberei braucht 3 Wolle statt 2.",
        ),
        right(
            "Sattlerrecht",
            "Reiter brauchen 1 Leder weniger.",
            "Dafür brauchen sie 2 Eisen mehr.",
        ),
    ],
    [
        right(
            "Burgfrieden",
            "Trupps an Euren Burgen stecken ein Fünftel weniger ein.",
            "Alle Trupps marschieren etwas langsamer.",
        ),
        right(
            "Reisige",
            "Alle Trupps marschieren um ein Fünftel schneller.",
            "Reiter verlangen 1 Taler mehr Sold.",
        ),
    ],
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Linden {
    /// When each leaf opened, and 0 for the buds.
    pub opened: Vec<u32>,
    /// Progress of the leaves everybody can see.
    pub have: Vec<u32>,
    pub tally: [u32; EVENTS],
    /// The latest letter of each guild.
    pub sealed: [u32; GUILDS],
    /// Guilds that refit their own houses.
    pub trusted: [bool; GUILDS],
}
impl Default for Linden {
    fn default() -> Self {
        Self {
            opened: vec![],
            have: vec![],
            tally: [0; EVENTS],
            sealed: [0; GUILDS],
            trusted: [false; GUILDS],
        }
    }
}

pub(super) fn catalog() -> serde_json::Value {
    let guilds: Vec<_> = (0..GUILDS)
        .map(|g| {
            let kinds: Vec<_> = BUILDINGS
                .iter()
                .chain(&CRAFTS)
                .filter(|k| k.guild() == Some(g))
                .collect();
            let rights: Vec<_> = RIGHTS[g]
                .iter()
                .enumerate()
                .map(|(o, r)| {
                    let mut law = Charters::default();
                    law.0[g] = Some(o as u8);
                    // Whatever this letter changes in the books.
                    let recipes: Vec<_> = CRAFTS
                        .iter()
                        .flat_map(|&k| (0..k.recipes().len()).map(move |i| (k, i)))
                        .filter_map(|(k, i)| {
                            let new = law.recipe(k, i)?;
                            let old = k.recipes()[i];
                            (new.input != old.input || new.batch != old.batch).then(
                                || json!({"kind":k,"index":i,"input":new.input,"batch":new.batch}),
                            )
                        })
                        .collect();
                    json!({"name":r.name,"gain":r.gain,"cost":r.cost,"recipes":recipes})
                })
                .collect();
            json!({"name":NAMES[g],"kinds":kinds,"rights":rights})
        })
        .collect();
    let leaves: Vec<_> = LEAVES
        .iter()
        .enumerate()
        .map(|(i, l)| {
            json!({"name":l.name,"text":l.text,"need":l.need,
                "guild":(i < OPEN).then_some(i / 5)})
        })
        .collect();
    json!({"guilds":guilds,"leaves":leaves,"letters":LETTERS,"asking":ASKING,"renewal":RENEWAL,
        "crown":CROWN,"proof":PROOF,"sign":SIGN,"refit":REFIT})
}

impl Linden {
    /// Bare boughs for a new march.
    pub(super) fn planted() -> Self {
        Self {
            opened: vec![0; LEAVES.len()],
            have: vec![0; OPEN],
            ..Self::default()
        }
    }
    pub(super) fn valid(&self, tick: u32) -> bool {
        self.opened.len() <= LEAVES.len()
            && self.have.len() <= OPEN
            && self.opened.iter().chain(&self.sealed).all(|&t| t <= tick)
            && self.tally.iter().all(|&n| n <= 1_000_000)
    }
    pub(super) fn mark(&mut self, event: Event) {
        let n = &mut self.tally[event as usize];
        *n = (*n + 1).min(1_000_000);
    }
    pub(super) fn leaves(&self, guild: usize) -> usize {
        self.opened
            .iter()
            .skip(guild * 5)
            .take(5)
            .filter(|&&t| t > 0)
            .count()
    }
}

impl Realm {
    fn gauge(&self, game: &Game, gauge: Gauge) -> u32 {
        let t = &game.towns[0];
        let watch = || game.squads.iter().filter(|u| u.side == 0);
        match gauge {
            Made(goods) => goods.iter().map(|&g| t.produced[g]).sum(),
            Fish => {
                let huts = t.buildings.iter().flatten();
                huts.filter(|b| b.kind == Kind::Fisher)
                    .map(|b| b.made)
                    .sum()
            }
            Minster => u32::from(t.has(Kind::Minster)),
            Riders => watch().filter(|u| u.kind == Job::Rider).count() as u32,
            Schooled => watch().filter(|u| u.school.is_some()).count() as u32,
            Foiled => self.plots.foiled,
            Veteran => watch().map(|u| u.feats).max().unwrap_or(0),
            Sworn => self.feuds.foes.iter().filter(|f| f.sworn).count() as u32,
            Count(event) => self.linden.tally[event as usize],
        }
    }

    /// Once a second. A chronicle from before the linden finds its old deeds
    /// already in leaf, without forty trumpets.
    pub(crate) fn linden_step(&mut self, game: &mut Game, aloud: bool) {
        self.linden.opened.resize(LEAVES.len(), 0);
        self.linden.have.resize(OPEN, 0);
        let poured = |s: &crate::battle::Strike| s.side == 0 && s.arm == Arm::Pitch;
        if self.linden.tally[Event::Pitch as usize] == 0 && game.strikes.iter().any(poured) {
            self.linden.mark(Event::Pitch);
        }
        for (i, l) in LEAVES.iter().enumerate() {
            if self.linden.opened[i] > 0 {
                continue;
            }
            let have = self.gauge(game, l.gauge).min(l.need);
            if i < OPEN {
                // What was once achieved does not wither.
                self.linden.have[i] = self.linden.have[i].max(have);
            }
            if have < l.need {
                continue;
            }
            self.linden.opened[i] = game.tick.max(1);
            let bough = i / 5;
            let full = i < OPEN && self.linden.leaves(bough) == 5;
            if full {
                self.renown += CROWN;
            }
            if !aloud {
                continue;
            }
            let more = if i < OPEN && self.linden.leaves(bough) == ASKING {
                format!(" Die Zunft {} bittet um einen Zunftbrief.", NAMES[bough])
            } else if full {
                format!(" Der Ast steht in vollem Laub: {CROWN} Ansehen.")
            } else {
                String::new()
            };
            self.record(
                game,
                format!("Die Linde treibt aus: {}.{more}", l.name),
                None,
                "leaf",
            );
        }
    }

    pub(super) fn letters(&self) -> usize {
        LETTERS[self.standing.rank.min(LETTERS.len() - 1)]
    }
    pub(super) fn bestow(
        &mut self,
        game: &mut Game,
        guild: usize,
        option: usize,
    ) -> Result<(), String> {
        let right = RIGHTS
            .get(guild)
            .and_then(|r| r.get(option))
            .ok_or("Dieses Vorrecht steht in keinem Buch.")?;
        if self.linden.leaves(guild) < ASKING {
            return Err(format!(
                "Dafür braucht der Ast der Zunft {ASKING} Blätter an der Linde."
            ));
        }
        let t = &mut game.towns[0];
        let law = &mut t.charters;
        match law.0[guild] {
            Some(old) if usize::from(old) == option => {
                return Err("Dieses Vorrecht gilt schon.".into());
            }
            Some(_) if game.tick < self.linden.sealed[guild] + YEAR => {
                return Err("Ein Zunftbrief gilt mindestens ein Jahr.".into());
            }
            Some(_) => t.pay(RENEWAL)?,
            None if law.count() >= self.letters() => {
                return Err(
                    "Für einen weiteren Zunftbrief braucht Ihr einen höheren Titel.".into(),
                );
            }
            None => {}
        }
        game.towns[0].charters.0[guild] = Some(option as u8);
        self.linden.sealed[guild] = game.tick;
        self.record(
            game,
            format!("Zunftbrief für {}: {}.", NAMES[guild], right.name),
            None,
            "letter",
        );
        Ok(())
    }
    pub(super) fn entrust(&mut self, game: &Game, guild: usize, on: bool) -> Result<(), String> {
        if guild >= WATCH || on && game.towns[0].charters.0[guild].is_none() {
            return Err("Dafür braucht die Zunft einen Brief.".into());
        }
        self.linden.trusted[guild] = on;
        Ok(())
    }

    /// The masters look after their own houses, one at a time, and only
    /// with what nobody else needs.
    pub(super) fn masters(&mut self, game: &mut Game) {
        let due = self.wages(game);
        let t = &mut game.towns[0];
        let mut news = vec![];
        for b in t.buildings.iter_mut().flatten().filter(|b| b.refit > 0) {
            b.refit = b.refit.saturating_sub(HZ);
            if b.refit == 0 {
                b.master = true;
                news.push(b.kind.plan_in(true).name);
            }
        }
        for name in news {
            let line = vary(
                game.tick,
                &[
                    "Das neue Schild hängt fast gerade.",
                    "Der Meister trägt nun auch sonntags seine Schürze.",
                    "Zwei Lehrlinge haben sich schon beworben, einer davon freiwillig.",
                    "Die Nachbarn grüßen jetzt zuerst.",
                    "Gefeiert wurde bis zum Morgen, gearbeitet wird ab Mittag.",
                ],
            );
            game.note(
                0,
                format!("{name}: jetzt ein Meisterbetrieb. {line}"),
                "ready",
            );
        }
        let t = &mut game.towns[0];
        if !game.tick.is_multiple_of(5 * HZ)
            || t.hunger > 0
            || t.buildings.iter().flatten().any(|b| b.refit > 0)
        {
            return;
        }
        let spare = [(COINS, due + 8), (PLANKS, 6), (ASHLAR, 8)];
        if spare.iter().any(|&(g, n)| t.stock[g] < SIGN[g] + n) {
            return;
        }
        let next = t.buildings.iter().position(|b| {
            b.as_ref()
                .is_some_and(|b| b.ripe() && b.kind.guild().is_some_and(|g| self.linden.trusted[g]))
        });
        if let Some(i) = next {
            let _ = t.refine(i);
        }
    }
}
