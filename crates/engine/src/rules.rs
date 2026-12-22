//! Single source of truth for prices, recipes, and the orders available in the UI.
use serde::{Deserialize, Serialize};

pub const HZ: u32 = 10;
pub const LIMIT: u32 = 200;
pub const CASTLE_HP: u32 = 480;
pub const KEEP_GAIN: u32 = 240;
pub const ENVOY_TICKS: u32 = 45 * HZ;
/// The two players are 0 and 1. This outcome never names a player.
pub const DRAW: usize = 2;
pub const MAX_ARMY: usize = 10;
pub const WOOD: usize = 0;
pub const STONE: usize = 1;
pub const GRAIN: usize = 2;
pub const FLOUR: usize = 3;
/// The common table. Bakers and fishers both supply it.
pub const BREAD: usize = 4;
pub const IRON: usize = 5;
pub const COINS: usize = 6;
pub type Goods = [u32; 7];
pub const EMPTY: Goods = [0; 7];
pub const GOODS: [&str; 7] = ["Holz", "Stein", "Korn", "Mehl", "Speise", "Eisen", "Taler"];

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Castle,
    Market,
    Woodcutter,
    Quarry,
    Farm,
    Mill,
    Bakery,
    Mine,
    House,
    Gable,
    Smithy,
    Stable,
    Church,
    Tower,
    Fisher,
}

#[derive(Clone, Copy, Serialize)]
pub struct Plan {
    pub kind: Kind,
    pub price: Goods,
    pub name: &'static str,
    pub work: u32,
    pub input: Option<usize>,
    pub output: Option<usize>,
    pub batch: u32,
    pub build: u32,
}

pub const BUILDINGS: [Kind; 12] = [
    Kind::Smithy,
    Kind::House,
    Kind::Gable,
    Kind::Woodcutter,
    Kind::Quarry,
    Kind::Mine,
    Kind::Farm,
    Kind::Mill,
    Kind::Bakery,
    Kind::Fisher,
    Kind::Tower,
    Kind::Stable,
];

impl Kind {
    pub fn plan(self) -> Plan {
        use Kind::*;
        let (name, wood, stone, work, input, output, batch) = match self {
            Church => ("Dorfkirche", 7, 8, 0, None, None, 0),
            Stable => ("Marstall", 8, 5, 0, None, None, 0),
            Tower => ("Wachturm", 7, 9, 0, None, None, 0),
            Castle => ("Burg", 0, 0, 0, None, None, 0),
            Market => ("Marktplatz", 6, 3, 0, None, None, 0),
            Woodcutter => ("Forsthaus", 4, 0, 12, None, Some(WOOD), 4),
            Quarry => ("Steinbruch", 5, 0, 16, None, Some(STONE), 4),
            Farm => ("Kornhof", 5, 2, 14, None, Some(GRAIN), 3),
            Mill => ("Windmühle", 6, 4, 10, Some(GRAIN), Some(FLOUR), 2),
            Bakery => ("Backstube", 4, 3, 10, Some(FLOUR), Some(BREAD), 2),
            Fisher => ("Fischerhütte", 6, 0, 24, None, Some(BREAD), 2),
            Mine => ("Eisenmine", 7, 4, 18, None, Some(IRON), 2),
            House => ("Wohnhaus", 5, 2, 0, None, None, 0),
            Gable => ("Giebelhaus", 7, 5, 0, None, None, 0),
            Smithy => ("Schmiede", 6, 4, 0, None, None, 0),
        };
        Plan {
            kind: self,
            name,
            price: [wood, stone, 0, 0, 0, 0, 0],
            work: work * HZ,
            input,
            output,
            batch,
            build: (5 + stone) * HZ,
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Self::Castle => 5.,
            Self::Market => 2.1,
            Self::Tower => 1.15,
            Self::Gable | Self::Fisher => 1.65,
            Self::Stable | Self::Church => 2.45,
            Self::Mill | Self::Farm => 2.25,
            _ => 1.85,
        }
    }
    pub fn buildable(self, march: bool) -> bool {
        BUILDINGS.contains(&self) || (march && matches!(self, Self::Market | Self::Church))
    }
    pub fn needs_worker(self) -> bool {
        !matches!(
            self,
            Kind::House | Kind::Gable | Kind::Market | Kind::Castle
        )
    }
    pub fn beds(self) -> u32 {
        match self {
            Self::House => 4,
            Self::Gable => 6,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Job {
    Spear,
    Bow,
    Rider,
    Shield,
    Mail,
    Ram,
    Infirmary,
    Keep,
    Repair,
}
pub const JOBS: [Job; 9] = [
    Job::Spear,
    Job::Bow,
    Job::Rider,
    Job::Shield,
    Job::Mail,
    Job::Ram,
    Job::Infirmary,
    Job::Keep,
    Job::Repair,
];

#[derive(Serialize)]
pub struct Order {
    pub job: Job,
    pub name: &'static str,
    pub price: Goods,
    pub duration: u32,
    pub forge: bool,
}
impl Job {
    pub fn order(self) -> Order {
        use Job::*;
        let (name, price, duration, forge) = match self {
            Spear => ("Speerträger", [2, 0, 0, 0, 2, 0, 1], 9, false),
            Rider => ("Lanzenreiter", [3, 0, 5, 0, 4, 3, 3], 18, true),
            Bow => ("Bogenschütze", [3, 0, 0, 0, 2, 1, 1], 12, true),
            Shield => ("Eichenschild", [2, 0, 0, 0, 0, 1, 0], 8, true),
            Mail => ("Kettenhemd", [0, 0, 0, 0, 0, 3, 1], 14, true),
            Ram => ("Rammbock", [10, 0, 0, 0, 2, 2, 0], 24, true),
            Infirmary => ("Lazarett", [6, 6, 0, 0, 0, 0, 2], 15, false),
            Keep => ("Wehrgang", [5, 14, 0, 0, 0, 2, 0], 25, false),
            Repair => ("Tor ausbessern", [3, 3, 0, 0, 0, 0, 0], 8, false),
        };
        Order {
            job: self,
            name,
            price,
            duration: duration * HZ,
            forge,
        }
    }
    pub fn recruit(self) -> bool {
        matches!(self, Self::Spear | Self::Bow | Self::Ram | Self::Rider)
    }
}

#[derive(Copy, Clone, Serialize)]
pub struct Deal {
    pub price: Goods,
    pub reward: Goods,
}
pub const TRADES: [Deal; 8] = [
    Deal {
        price: [6, 0, 0, 0, 0, 0, 0],
        reward: [0, 0, 0, 0, 0, 0, 2],
    },
    Deal {
        price: [0, 4, 0, 0, 0, 0, 0],
        reward: [0, 0, 0, 0, 0, 0, 2],
    },
    Deal {
        price: [0, 0, 0, 0, 5, 0, 0],
        reward: [0, 0, 0, 0, 0, 0, 3],
    },
    Deal {
        price: [0, 0, 0, 0, 0, 2, 0],
        reward: [0, 0, 0, 0, 0, 0, 3],
    },
    Deal {
        price: [0, 0, 0, 0, 0, 0, 2],
        reward: [4, 0, 0, 0, 0, 0, 0],
    },
    Deal {
        price: [0, 0, 0, 0, 0, 0, 2],
        reward: [0, 3, 0, 0, 0, 0, 0],
    },
    Deal {
        price: [0, 0, 0, 0, 0, 0, 3],
        reward: [0, 0, 0, 0, 4, 0, 0],
    },
    Deal {
        price: [0, 0, 0, 0, 0, 0, 4],
        reward: [0, 0, 0, 0, 0, 2, 0],
    },
];
// The three seals provide a peaceful route to victory in the solo scenario.
pub const PACT: [Goods; 3] = [
    [6, 0, 0, 0, 4, 0, 2],
    [0, 6, 3, 0, 5, 4, 4],
    [10, 0, 3, 0, 14, 5, 10],
];

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum Formation {
    #[default]
    Line,
    Shield,
    Wedge,
}
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Fort {
    Timber,
    Stone,
    Gate,
}
impl Fort {
    pub fn price(self, len: f32) -> Goods {
        let n = (len / 2.).ceil() as u32;
        match self {
            Self::Timber => [n, 0, 0, 0, 0, 0, 0],
            Self::Stone => [0, 2 * n, 0, 0, 0, 0, 0],
            Self::Gate => [3, 2, 0, 0, 0, 0, 0],
        }
    }
    pub fn hp(self) -> u32 {
        match self {
            Self::Timber => 70,
            Self::Stone => 170,
            Self::Gate => 110,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Target {
    Squad { id: u32 },
    Wall { id: u32 },
    Castle,
    Tower { site: usize },
    Workshop { site: usize },
}

#[derive(Deserialize, Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Command {
    Name {
        site: usize,
        name: String,
    },
    Build {
        at: [f32; 2],
        kind: Kind,
        /// Explicit direction in eighths of a turn, otherwise face the road.
        #[serde(default)]
        facing: Option<u8>,
    },
    Street {
        at: [f32; 2],
        facing: u8,
        count: u8,
    },
    Wall {
        a: [f32; 2],
        b: [f32; 2],
        kind: Fort,
    },
    Rework {
        id: u32,
        work: crate::Work,
    },
    Open {
        id: u32,
    },
    Remove {
        id: u32,
    },
    Road {
        a: [f32; 2],
        b: [f32; 2],
    },
    Demolish {
        site: usize,
    },
    Toggle {
        site: usize,
    },
    Pave {
        site: usize,
    },
    Order {
        job: Job,
    },
    Equip {
        id: u32,
        job: Job,
    },
    Cancel {
        slot: usize,
    },
    Station {
        id: u32,
        site: usize,
    },
    Withdraw {
        id: u32,
    },
    March {
        ids: Vec<u32>,
        at: [f32; 2],
        target: Option<Target>,
    },
    Waypoint {
        ids: Vec<u32>,
        at: [f32; 2],
        target: Option<Target>,
    },
    Form {
        ids: Vec<u32>,
        formation: Formation,
    },
    Hold {
        ids: Vec<u32>,
    },
    Guard {
        ids: Vec<u32>,
    },
    Trade {
        deal: usize,
    },
    Deed {
        deed: crate::Deed,
    },
    Envoy,
    Horn,
    Surrender,
    Continue,
}

pub fn pay(stock: &mut Goods, price: Goods) -> Result<(), String> {
    for (i, &amount) in price.iter().enumerate() {
        if amount > stock[i] {
            return Err(format!("Es fehlen {} {}.", amount - stock[i], GOODS[i]));
        }
    }
    for (i, &amount) in price.iter().enumerate() {
        stock[i] -= amount;
    }
    Ok(())
}

pub fn credit(stock: &mut Goods, items: Goods) {
    for (i, amount) in items.into_iter().enumerate() {
        stock[i] = (stock[i] + amount).min(LIMIT);
    }
}
