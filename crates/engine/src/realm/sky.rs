//! The weather over the march. Bad weather announces itself, never lasts
//! long and always does somebody a favour: rain feeds the fields, a gale
//! drives the mills, and lightning prefers a stone tower to a thatched roof.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Air {
    #[default]
    Clear,
    Clouds,
    Rain,
    Thunder,
    Gale,
    Fog,
    Snow,
    Blizzard,
}
use Air::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub tick: u32,
    pub at: Point,
    /// The building it hit, if it hit any.
    pub hit: Option<usize>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sky {
    pub kind: Air,
    pub since: u32,
    pub until: u32,
    /// 0 to 100.
    pub wind: u8,
    /// How wet the ground is, from 0 to 100. It dries more slowly than it soaks.
    pub wet: u8,
    /// Snow on the ground, 0 to 100, about a hand to a knee deep.
    pub snow: u8,
    /// What the gathering clouds will bring.
    pub ahead: Option<Air>,
    pub bolts: Vec<Bolt>,
    pub next_bolt: u32,
    pub spells: u32,
}

const KINDS: [Air; 8] = [Clear, Clouds, Rain, Thunder, Gale, Fog, Snow, Blizzard];
/// How often each kind comes, by season, in percent.
const ODDS: [[u32; 8]; 4] = [
    [40, 20, 24, 5, 6, 5, 0, 0],
    [52, 16, 14, 14, 4, 0, 0, 0],
    [28, 22, 22, 4, 12, 12, 0, 0],
    [32, 24, 0, 0, 0, 6, 29, 9],
];
/// Shortest and longest spell in seconds.
const SPELL: [[u32; 2]; 8] = [
    [80, 190],
    [50, 110],
    [60, 140],
    [60, 95],
    [55, 95],
    [45, 80],
    [60, 140],
    [55, 85],
];
const WIND: [[u32; 2]; 8] = [
    [8, 30],
    [15, 42],
    [20, 50],
    [55, 80],
    [78, 100],
    [0, 8],
    [8, 32],
    [75, 98],
];
/// What lies anyway in a mild, a usual and a hard winter.
const COVER: [u32; 3] = [16, 42, 64];
/// From here on, whoever carries something wades.
const DEEP: u8 = 70;
/// Every lord arrives in friendly weather.
const CALM: u32 = 300 * HZ;
const NOTICE: u32 = 40 * HZ;
/// A bolt that comes near a village looks for a roof this often, in percent.
const AIM: [u32; 3] = [25, 45, 60];
/// Stone spires draw the lightning from the roofs around them.
const SPIRE: f32 = 10.;

/// What the weather does, for the almanac and the hints.
const EFFECTS: [&str; 8] = [
    "",
    "",
    "Felder, Reben und Hopfen gedeihen um ein Fünftel schneller. Meiler schwelen langsamer.",
    "Kein Fischer fährt hinaus, kein Jäger geht in den Wald. Der Blitz sucht sich ein Dach, es sei denn, ein steinerner Turm steht in der Nähe.",
    "Die Mühlen mahlen um ein Drittel schneller. Fischer, Jäger und Bauleute warten ab.",
    "",
    "Alle Träger brauchen etwas länger. Der Jäger liest jede Spur.",
    "Träger kommen nur mühsam voran, Bauleute, Fischer und Jäger bleiben in der Stube.",
];
pub(super) fn catalog() -> serde_json::Value {
    json!({"kinds":KINDS,"effects":EFFECTS,"spire":SPIRE})
}

impl Sky {
    fn dice(&self, game: &Game, salt: u32) -> u32 {
        let mut n =
            game.seed ^ self.spells.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
        n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
        n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
        n ^ (n >> 16)
    }
    fn between(&self, game: &Game, salt: u32, [low, high]: [u32; 2]) -> u32 {
        low + self.dice(game, salt) % (high - low + 1)
    }
    /// Extra ticks a trade gains in this weather, or loses.
    pub(crate) fn labour(&self, tick: u32, kind: Kind) -> i32 {
        let every = |n: u32| i32::from(tick.is_multiple_of(n));
        match (self.kind, kind) {
            (Rain, Kind::Farm | Kind::Vineyard | Kind::Hops) => every(5),
            (Rain, Kind::Kiln) => -every(5),
            (Gale, Kind::Mill) => every(3),
            (Snow, Kind::Hunter) => every(5),
            (Thunder | Gale | Blizzard, Kind::Fisher | Kind::Hunter) => -1,
            _ => 0,
        }
    }
    pub(crate) fn masons(&self) -> i32 {
        -i32::from(matches!(self.kind, Gale | Blizzard))
    }
    pub(crate) fn carriers(&self, tick: u32) -> i32 {
        match self.kind {
            Snow => -i32::from(tick.is_multiple_of(6)),
            Blizzard => -i32::from(tick.is_multiple_of(3)),
            _ if self.snow >= DEEP => -i32::from(tick.is_multiple_of(8)),
            _ => 0,
        }
    }
    /// Rain helps with the buckets, less so in hard times.
    pub(super) fn quench(&self, trial: usize) -> u32 {
        match self.kind {
            Rain | Thunder | Snow | Blizzard => [2, 1, 0][trial],
            _ => 0,
        }
    }
    pub(super) fn valid(&self, game: &Game) -> bool {
        self.wind <= 100
            && self.wet <= 100
            && self.snow <= 100
            && self.since <= game.tick
            && self.spells < 10_000_000
            && self.bolts.len() <= 8
            && self.bolts.iter().all(|b| {
                b.tick <= game.tick && b.at.iter().all(|v| v.is_finite() && v.abs() < 10_000.)
            })
    }
    fn turn(&mut self, game: &Game, kind: Air, ahead: Option<Air>) {
        let k = KINDS.iter().position(|&a| a == kind).unwrap();
        self.spells += 1;
        self.kind = kind;
        self.ahead = ahead;
        self.since = game.tick;
        let span = if ahead.is_some() {
            NOTICE
        } else {
            self.between(game, 2, SPELL[k]) * HZ
        };
        self.until = game.tick + span;
        self.wind = self.between(game, 3, WIND[k]) as u8;
        self.next_bolt = game.tick + self.between(game, 4, [6, 14]) * HZ;
    }
    fn choose(&self, game: &Game) -> Air {
        let odds = ODDS[season(game.tick)];
        let mut n = self.dice(game, 1) % 100;
        let mut k = 0;
        while n >= odds[k] {
            n -= odds[k];
            k += 1;
        }
        // Two storms in a row would be a mood, not weather.
        if KINDS[k] == self.kind {
            Clear
        } else {
            KINDS[k]
        }
    }
}

/// How hard the winter of a year is: 0 mild, 1 usual, 2 hard. The first is
/// always a usual one, nobody should learn the trade in a snowdrift.
pub(super) fn winter(seed: u32, tick: u32) -> usize {
    let year = tick / YEAR;
    if year == 0 {
        return 1;
    }
    let mut n = seed ^ year.wrapping_mul(0x9e37_79b9) ^ 0x51ed_270b;
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    [0, 1, 1, 2][((n ^ (n >> 16)) % 4) as usize]
}

impl Realm {
    /// Snow gathers while it falls and settles afterwards, never below what
    /// this winter keeps lying. In spring it is gone within a minute.
    fn snow_step(&mut self, game: &mut Game) {
        let second = game.tick / HZ;
        let since = game.tick % YEAR;
        let start = YEAR / 4 * 3;
        let hard = winter(game.seed, game.tick);
        if game.tick >= YEAR && since == start - YEAR / 16 {
            let text = [
                "Die Eichhörnchen trödeln. Der Vogt erwartet einen milden Winter.",
                "",
                "Die Zwiebeln tragen drei Röcke übereinander. Das wird ein harter Winter, sagt der Vogt, und tief der Schnee.",
            ][hard];
            if !text.is_empty() {
                game.note(0, text, "storm");
            }
        }
        let snow = self.sky.snow;
        if !frozen(game.tick) {
            self.sky.snow = snow.saturating_sub(2);
            return;
        }
        let floor = (COVER[hard] * (since - start).min(YEAR / 24) / (YEAR / 24)) as u8;
        let next = match self.sky.kind {
            Snow => snow + u8::from(second.is_multiple_of(2)),
            Blizzard => snow + 1,
            _ => snow - u8::from(snow > 0 && second.is_multiple_of(10)),
        };
        self.sky.snow = next.clamp(floor, 100);
        if snow < DEEP && self.sky.snow >= DEEP {
            game.note(
                0,
                "Der Schnee reicht bis zum Knie. Wer trägt, der watet, und wer watet, der flucht.",
                "storm",
            );
        }
    }

    /// Once a second.
    pub(super) fn sky_step(&mut self, game: &mut Game) {
        self.sky.bolts.retain(|b| game.tick - b.tick < 6 * HZ);
        if self.sky.kind == Thunder && game.tick >= self.sky.next_bolt {
            self.bolt(game);
        }
        self.snow_step(game);
        let wet = self.sky.wet;
        self.sky.wet = match self.sky.kind {
            Rain => (wet + 3).min(80),
            Thunder => (wet + 5).min(100),
            Fog => wet,
            _ => wet - u8::from(wet > 0 && (game.tick / HZ).is_multiple_of(2)),
        };
        // Winter does not rain, and spring does not snow.
        let frozen = frozen(game.tick);
        let thawed = match self.sky.kind {
            Rain | Thunder | Gale => frozen,
            Snow | Blizzard => !frozen,
            _ => false,
        };
        if game.tick < self.sky.until && !thawed {
            return;
        }
        if game.tick < CALM {
            let sky = Sky {
                until: CALM,
                wind: 14,
                ..Sky::default()
            };
            self.sky = sky;
            return;
        }
        let due = self.sky.ahead.filter(|k| match k {
            Blizzard => frozen,
            _ => !frozen,
        });
        let mut sky = std::mem::take(&mut self.sky);
        if let Some(kind) = due {
            sky.turn(game, kind, None);
            self.sky = sky;
            return;
        }
        let kind = sky.choose(game);
        if matches!(kind, Thunder | Gale | Blizzard) {
            sky.turn(game, Clouds, Some(kind));
            let text = match kind {
                Thunder => {
                    "Im Westen türmt es sich schwarz. Die Hühner sind schon im Stall und haben abgeschlossen."
                }
                Gale => {
                    "Die Krähen fliegen rückwärts. Der Vogt lässt festbinden, was nicht adlig ist."
                }
                _ => {
                    "Der Himmel wird bleigrau. Wer jetzt noch Holz holt, nimmt besser ein Seil mit."
                }
            };
            game.note(0, text, "storm");
        } else {
            sky.turn(game, kind, None);
        }
        self.sky = sky;
    }

    fn bolt(&mut self, game: &mut Game) {
        let trial = usize::from(game.trial.min(2));
        let salt = game.tick;
        let turn = (self.sky.dice(game, salt) % 628) as f32 / 100.;
        let far = 14. + (self.sky.dice(game, salt ^ 1) % 26) as f32;
        let home = castle(0);
        let mut at = [home[0] + turn.sin() * far, home[1] + turn.cos() * far];
        let mut hit = None;
        let b = &game.towns[0].buildings;
        // Whoever has just learnt to bake is not yet struck by lightning.
        let aimed = self.chapter >= 7
            && self.plots.blazes.is_empty()
            && !self.sky.bolts.iter().any(|b| b.hit.is_some())
            && self.sky.dice(game, salt ^ 2) % 100 < AIM[trial];
        if aimed {
            let roofs: Vec<_> = (1..b.len())
                .filter(|&i| {
                    b[i].as_ref()
                        .is_some_and(|b| b.built() && b.kind.plan_in(true).price[WOOD] > 0)
                })
                .collect();
            if !roofs.is_empty() {
                let i = roofs[self.sky.dice(game, salt ^ 3) as usize % roofs.len()];
                let own = b[i].as_ref().unwrap().at;
                let spire = b.iter().position(|s| {
                    s.as_ref().is_some_and(|s| {
                        s.built()
                            && matches!(s.kind, Kind::Tower | Kind::Church | Kind::Minster)
                            && distance(s.at, own) < SPIRE
                    })
                });
                at = spire.map_or(own, |s| b[s].as_ref().unwrap().at);
                hit = Some(spire.unwrap_or(i));
                if spire.is_some() {
                    self.record(game, "Der Blitz fährt in den Turm. Stein brennt nicht, nur die Frisur des Türmers.", None, "ready");
                } else {
                    let name = b[i].as_ref().unwrap().kind.plan_in(true).name;
                    self.plots.blazes.push(Blaze {
                        site: i,
                        at: own,
                        heat: 40,
                    });
                    self.record(
                        game,
                        format!("{name}: Der Blitz hat eingeschlagen! Das Dach brennt. Ein Trupp am Brunnen löscht am schnellsten."),
                        None,
                        "warning",
                    );
                }
            }
        }
        self.sky.bolts.push(Bolt {
            tick: game.tick,
            at,
            hit,
        });
        self.sky.next_bolt = game.tick + (7 + self.sky.dice(game, salt ^ 4) % 14) * HZ;
    }
}
