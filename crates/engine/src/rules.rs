//! Single source of truth for prices, recipes, and the orders available in the UI.
use serde::{Deserialize, Serialize};

pub const HZ: u32 = 10;
/// Nobody ever stacks more of one thing, not even in the yard.
pub const LIMIT: u32 = 200;
/// Room for each ware in the cellars of the keep, and in every barn.
pub const CELLAR: u32 = 50;
pub const LOFT: u32 = 50;
pub const BARNS: usize = 3;
/// Short meals in a row until nobody moves in any more and the watch grows
/// weak, and until the first families pack their carts.
pub const HUNGER: [u8; 2] = [3, 6];
/// Coins that fit into the treasury, by the rank of the best castle.
pub const VAULT: [u32; 3] = [60, 120, 200];
pub const CASTLE_HP: u32 = 480;
pub const KEEP_GAIN: u32 = 240;
pub const ENVOY_TICKS: u32 = 45 * HZ;
/// The two players are 0 and 1. This outcome never names a player.
pub const DRAW: usize = 2;
pub const MAX_ARMY: usize = 10;
pub const MARCH_ARMY: usize = 16;
pub const WOOD: usize = 0;
pub const STONE: usize = 1;
pub const GRAIN: usize = 2;
pub const FLOUR: usize = 3;
/// The common table. Bakers and fishers both supply it.
pub const BREAD: usize = 4;
pub const IRON: usize = 5;
pub const COINS: usize = 6;
/// Dressed stone, the ores, the fuels and the finished weapons only exist in
/// the march. The short games never see more than the first seven.
pub const ASHLAR: usize = 7;
pub const ORES: [usize; 3] = [8, 9, 10];
pub const COAL: usize = 11;
pub const COPPER: usize = 12;
pub const PITCH: usize = 13;
pub const POWDER: usize = 14;
pub const HALBERDS: usize = 15;
pub const CROSSBOWS: usize = 16;
pub const SWORDS: usize = 17;
/// Boards, drink, leather and cloth. A town lives without them, only
/// not as well.
pub const PLANKS: usize = 18;
pub const HOPS: usize = 19;
pub const BEER: usize = 20;
pub const GRAPES: usize = 21;
pub const WINE: usize = 22;
pub const WOOL: usize = 23;
pub const HIDES: usize = 24;
pub const LEATHER: usize = 25;
pub const CLOTH: usize = 26;
pub const WARES: usize = 27;
pub type Goods = [u32; WARES];
pub const EMPTY: Goods = [0; WARES];
/// One sword, two swords. The other wares are measured, not counted.
pub fn measure(good: usize, n: u32) -> &'static str {
    match (n, good) {
        (1, HALBERDS) => "Hellebarde",
        (1, CROSSBOWS) => "Armbrust",
        (1, SWORDS) => "Schwert",
        (1, PLANKS) => "Brett",
        _ => GOODS[good],
    }
}
pub const GOODS: [&str; WARES] = [
    "Holz",
    "Stein",
    "Korn",
    "Mehl",
    "Speise",
    "Eisen",
    "Taler",
    "Quader",
    "Eisenerz",
    "Kupfererz",
    "Silbererz",
    "Holzkohle",
    "Kupfer",
    "Pech",
    "Pulver",
    "Hellebarden",
    "Armbrüste",
    "Schwerter",
    "Bretter",
    "Hopfen",
    "Bier",
    "Trauben",
    "Wein",
    "Wolle",
    "Häute",
    "Leder",
    "Tuch",
];
/// Timber, stone, grain, flour, food, iron, coins. Nothing of the rest.
pub const fn basic(first: [u32; 7]) -> Goods {
    let mut all = EMPTY;
    let mut i = 0;
    while i < 7 {
        all[i] = first[i];
        i += 1;
    }
    all
}
/// The same list with one more ware.
pub const fn with(mut list: Goods, good: usize, n: u32) -> Goods {
    list[good] = n;
    list
}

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
    Mason,
    Kiln,
    Smelter,
    Armoury,
    Drill,
    Powder,
    Minster,
    Sawmill,
    Hops,
    Brewery,
    Tavern,
    Vineyard,
    Press,
    Sheepfold,
    Tannery,
    Weaver,
    Barn,
    Hunter,
}

/// One thing a workshop can make. Places with several recipes choose by
/// themselves until the player settles on one.
#[derive(Clone, Copy, Serialize)]
pub struct Recipe {
    pub name: &'static str,
    pub input: Goods,
    pub output: usize,
    pub batch: u32,
    pub work: u32,
    /// Left to himself the master stops at this stock.
    pub enough: u32,
}
const fn recipe(
    name: &'static str,
    input: Goods,
    output: usize,
    batch: u32,
    work: u32,
    enough: u32,
) -> Recipe {
    Recipe {
        name,
        input,
        output,
        batch,
        work: work * HZ,
        enough,
    }
}
const fn from(good: usize, n: u32) -> Goods {
    with(EMPTY, good, n)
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
    pub recipes: &'static [Recipe],
    /// Led by an appointed master builder, stage by stage.
    pub stages: &'static [Stage],
}

/// A stretch of work on a church. Its material is taken when it begins.
#[derive(Clone, Copy, Serialize)]
pub struct Stage {
    pub name: &'static str,
    pub price: Goods,
    pub work: u32,
}
const fn stage(name: &'static str, price: Goods, work: u32) -> Stage {
    Stage {
        name,
        price,
        work: work * HZ,
    }
}
const CHURCH: [Stage; 3] = [
    stage("Fundament", basic([4, 8, 0, 0, 0, 0, 0]), 35),
    stage("Mauern", with(basic([5, 2, 0, 0, 0, 0, 0]), ASHLAR, 8), 50),
    stage(
        "Dach und Turm",
        with(basic([10, 0, 0, 0, 0, 2, 0]), ASHLAR, 3),
        45,
    ),
];
const MINSTER: [Stage; 5] = [
    stage(
        "Fundament",
        with(basic([8, 24, 0, 0, 0, 0, 0]), ASHLAR, 6),
        100,
    ),
    stage("Chor", with(basic([12, 6, 0, 0, 0, 3, 0]), ASHLAR, 18), 130),
    stage(
        "Langhaus",
        with(with(basic([8, 8, 0, 0, 0, 5, 0]), ASHLAR, 26), PLANKS, 24),
        160,
    ),
    stage("Turm", with(basic([18, 4, 0, 0, 0, 6, 0]), ASHLAR, 26), 160),
    stage(
        "Glocken",
        with(basic([8, 0, 0, 0, 0, 2, 12]), COPPER, 10),
        90,
    ),
];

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

/// Only the open march has room for these trades.
pub const CRAFTS: [Kind; 20] = [
    Kind::Market,
    Kind::Church,
    Kind::Mason,
    Kind::Kiln,
    Kind::Smelter,
    Kind::Armoury,
    Kind::Drill,
    Kind::Powder,
    Kind::Minster,
    Kind::Sawmill,
    Kind::Hops,
    Kind::Brewery,
    Kind::Tavern,
    Kind::Vineyard,
    Kind::Press,
    Kind::Sheepfold,
    Kind::Tannery,
    Kind::Weaver,
    Kind::Barn,
    Kind::Hunter,
];

impl Kind {
    /// What is made here in the march. The mine digs for whatever its vein
    /// holds, in the order of the ores.
    pub fn recipes(self) -> &'static [Recipe] {
        const MINE: [Recipe; 3] = [
            recipe("Eisenerz", EMPTY, ORES[0], 2, 18, LIMIT),
            recipe("Kupfererz", EMPTY, ORES[1], 2, 22, LIMIT),
            recipe("Silbererz", EMPTY, ORES[2], 1, 26, LIMIT),
        ];
        const MASON: [Recipe; 1] = [recipe("Quader", from(STONE, 2), ASHLAR, 1, 11, 60)];
        const KILN: [Recipe; 2] = [
            recipe("Holzkohle", from(WOOD, 2), COAL, 3, 20, 18),
            recipe("Pech", from(WOOD, 2), PITCH, 2, 24, 8),
        ];
        const SMELTER: [Recipe; 3] = [
            recipe("Eisen", with(from(ORES[0], 2), COAL, 1), IRON, 2, 16, 40),
            recipe("Kupfer", with(from(ORES[1], 2), COAL, 1), COPPER, 2, 18, 24),
            recipe(
                "Silbertaler",
                with(from(ORES[2], 1), COAL, 1),
                COINS,
                4,
                20,
                120,
            ),
        ];
        const ARMOURY: [Recipe; 3] = [
            recipe(
                "Hellebarden",
                with(from(WOOD, 2), IRON, 1),
                HALBERDS,
                1,
                18,
                2,
            ),
            recipe(
                "Armbrüste",
                with(from(WOOD, 2), IRON, 1),
                CROSSBOWS,
                1,
                22,
                2,
            ),
            recipe("Schwerter", with(from(IRON, 2), COAL, 1), SWORDS, 1, 26, 2),
        ];
        const POWDER_MILL: [Recipe; 1] = [recipe(
            "Pulver",
            with(from(COAL, 1), COINS, 1),
            POWDER,
            2,
            24,
            12,
        )];
        const SAWMILL: [Recipe; 1] = [recipe("Bretter", from(WOOD, 2), PLANKS, 3, 14, 40)];
        const BREWERY: [Recipe; 1] = [recipe(
            "Bier",
            with(from(GRAIN, 2), HOPS, 1),
            BEER,
            4,
            26,
            40,
        )];
        const PRESS: [Recipe; 1] = [recipe("Wein", from(GRAPES, 3), WINE, 2, 34, 40)];
        const SHEEPFOLD: [Recipe; 2] = [
            recipe("Wolle", EMPTY, WOOL, 2, 22, 24),
            recipe("Häute", EMPTY, HIDES, 2, 26, 16),
        ];
        const TANNERY: [Recipe; 1] = [recipe(
            "Leder",
            with(from(HIDES, 2), WOOD, 1),
            LEATHER,
            2,
            30,
            24,
        )];
        const HUNTER: [Recipe; 2] = [
            recipe("Wildbret", EMPTY, BREAD, 3, 24, 60),
            recipe("Felle", EMPTY, HIDES, 2, 24, 12),
        ];
        const WEAVER: [Recipe; 1] = [recipe("Tuch", from(WOOL, 2), CLOTH, 2, 24, 24)];
        match self {
            Kind::Sawmill => &SAWMILL,
            Kind::Brewery => &BREWERY,
            Kind::Press => &PRESS,
            Kind::Sheepfold => &SHEEPFOLD,
            Kind::Tannery => &TANNERY,
            Kind::Weaver => &WEAVER,
            Kind::Hunter => &HUNTER,
            Kind::Mine => &MINE,
            Kind::Mason => &MASON,
            Kind::Kiln => &KILN,
            Kind::Smelter => &SMELTER,
            Kind::Armoury => &ARMOURY,
            Kind::Powder => &POWDER_MILL,
            _ => &[],
        }
    }
    /// What the seasons leave on the vines and the poles, from spring to
    /// winter. The gardener rests when there is nothing to pick.
    pub fn seasons(self) -> Option<[u32; 4]> {
        match self {
            Kind::Hops => Some([1, 2, 4, 0]),
            Kind::Vineyard => Some([0, 1, 5, 0]),
            _ => None,
        }
    }
    pub fn stages(self) -> &'static [Stage] {
        match self {
            Kind::Church => &CHURCH,
            Kind::Minster => &MINSTER,
            _ => &[],
        }
    }
    /// The same trades take longer in the march, where houses grow under
    /// the eyes of their lord and the masons serve one site after another.
    pub fn plan_in(self, march: bool) -> Plan {
        use Kind::*;
        let mut plan = self.plan();
        if !march {
            return plan;
        }
        // Seconds on the scaffold: long enough to watch the masons at their
        // work. The trades of the guided start stay brisker, so the first
        // quarter of an hour keeps its pace; the great works take longest.
        let (dressed, time) = match self {
            Woodcutter => (0, 20),
            Quarry => (0, 20),
            Fisher | Hunter => (0, 24),
            House => (0, 28),
            Farm => (0, 32),
            Gable => (0, 42),
            Bakery | Mason | Kiln => (0, 40),
            Market => (0, 42),
            Mill => (0, 48),
            Mine => (2, 56),
            Smelter => (4, 64),
            Smithy => (3, 60),
            Drill => (0, 52),
            Stable => (3, 74),
            Tower => (5, 70),
            Armoury => (6, 76),
            Powder => (4, 72),
            Hops => (0, 30),
            Sheepfold => (0, 36),
            Vineyard => (0, 44),
            Tannery => (0, 48),
            Sawmill | Weaver => (0, 52),
            Tavern | Barn => (0, 58),
            Brewery | Press => (2, 62),
            _ => (0, 36),
        };
        plan.price[ASHLAR] = dressed;
        plan.price[PLANKS] = match self {
            Tavern => 4,
            Press => 3,
            _ => 0,
        };
        plan.build = time * HZ;
        plan.recipes = self.recipes();
        plan.stages = self.stages();
        if self == Mine {
            plan.name = "Bergwerk";
        }
        if let Some(first) = plan.recipes.first() {
            plan.output = Some(first.output);
            plan.input = (0..WARES).find(|&i| first.input[i] > 0);
            plan.batch = first.batch;
            plan.work = first.work;
        }
        plan
    }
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
            Mason => ("Steinmetzhütte", 7, 3, 0, None, None, 0),
            Kiln => ("Köhlerei", 6, 2, 0, None, None, 0),
            Smelter => ("Schmelzhütte", 6, 6, 0, None, None, 0),
            Armoury => ("Waffenschmiede", 8, 4, 0, None, None, 0),
            Drill => ("Übungsplatz", 10, 3, 0, None, None, 0),
            Powder => ("Pulvermühle", 8, 5, 0, None, None, 0),
            Minster => ("Münster", 8, 8, 0, None, None, 0),
            Sawmill => ("Sägemühle", 7, 3, 0, None, None, 0),
            Hops => ("Hopfengarten", 5, 0, 18, None, Some(HOPS), 2),
            Brewery => ("Brauhaus", 6, 5, 0, None, None, 0),
            Tavern => ("Schenke", 4, 4, 0, None, None, 0),
            Vineyard => ("Weinberg", 6, 2, 24, None, Some(GRAPES), 2),
            Press => ("Kelterei", 5, 4, 0, None, None, 0),
            Sheepfold => ("Weidehof", 6, 0, 0, None, None, 0),
            Tannery => ("Gerberei", 6, 3, 0, None, None, 0),
            Weaver => ("Weberei", 4, 3, 0, None, None, 0),
            Barn => ("Speicher", 9, 5, 0, None, None, 0),
            Hunter => ("Jagdhaus", 6, 0, 0, None, None, 0),
        };
        Plan {
            kind: self,
            name,
            price: basic([wood, stone, 0, 0, 0, 0, 0]),
            work: work * HZ,
            input,
            output,
            batch,
            build: (5 + stone) * HZ,
            recipes: &[],
            stages: &[],
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            Self::Castle => 5.,
            Self::Market => 2.1,
            Self::Tower => 1.15,
            Self::Gable | Self::Fisher => 1.65,
            Self::Stable | Self::Church | Self::Vineyard | Self::Sheepfold => 2.45,
            Self::Mill | Self::Farm | Self::Drill | Self::Hops => 2.25,
            Self::Tavern | Self::Brewery | Self::Barn => 2.,
            Self::Minster => 4.4,
            _ => 1.85,
        }
    }
    pub fn buildable(self, march: bool) -> bool {
        BUILDINGS.contains(&self) || (march && CRAFTS.contains(&self))
    }
    pub fn needs_worker(self) -> bool {
        !matches!(
            self,
            Kind::House | Kind::Gable | Kind::Market | Kind::Castle | Kind::Drill | Kind::Minster
        )
    }
    /// Whatever ends on a plate, and the forester who heats the oven. These
    /// families stay even when the others leave.
    pub fn feeds(self) -> bool {
        matches!(
            self,
            Kind::Farm | Kind::Mill | Kind::Bakery | Kind::Fisher | Kind::Hunter | Kind::Woodcutter
        )
    }
    /// Lives on what swims or runs, and that can run short.
    pub fn roams(self) -> bool {
        matches!(self, Kind::Fisher | Kind::Hunter)
    }
    /// Works that need an appointed master builder.
    pub fn great(self) -> bool {
        matches!(self, Kind::Church | Kind::Minster)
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
    Sword,
    Halberd,
    Crossbow,
    Gun,
    Cauldron,
}
pub const JOBS: [Job; 14] = [
    Job::Spear,
    Job::Bow,
    Job::Rider,
    Job::Shield,
    Job::Mail,
    Job::Ram,
    Job::Infirmary,
    Job::Keep,
    Job::Repair,
    Job::Sword,
    Job::Halberd,
    Job::Crossbow,
    Job::Gun,
    Job::Cauldron,
];
/// What a company learns on the drill ground. One school each.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum School {
    /// Stands firm: a fifth less harm.
    Wall,
    /// Marches a quarter faster.
    Pace,
    /// Strikes a fifth harder.
    Blade,
}
pub const LESSON: u32 = 45 * HZ;
pub const TUITION: Goods = basic([0, 0, 0, 0, 3, 0, 3]);

#[derive(Serialize)]
pub struct Order {
    pub job: Job,
    pub name: &'static str,
    pub price: Goods,
    pub duration: u32,
    pub forge: bool,
    /// Only in the march, with the drill ground, the smelter and the rest.
    pub march: bool,
    /// Coins per pay day.
    pub wage: u32,
}
impl Job {
    pub fn wage(self) -> u32 {
        match self {
            Self::Spear | Self::Bow => 1,
            Self::Sword | Self::Halberd | Self::Crossbow => 2,
            Self::Rider | Self::Gun => 3,
            _ => 0,
        }
    }
    pub fn ranged(self) -> bool {
        matches!(self, Self::Bow | Self::Crossbow | Self::Gun)
    }
    /// Drawn by oxen or pushed by hand. No use against people at arm's length.
    pub fn engine(self) -> bool {
        matches!(self, Self::Ram | Self::Gun)
    }
    pub fn order(self) -> Order {
        use Job::*;
        let (name, price, duration, forge) = match self {
            Spear => ("Speerträger", basic([2, 0, 0, 0, 2, 0, 1]), 9, false),
            Rider => ("Lanzenreiter", basic([3, 0, 5, 0, 4, 3, 3]), 18, true),
            Bow => ("Bogenschütze", basic([3, 0, 0, 0, 2, 1, 1]), 12, true),
            Shield => ("Eichenschild", basic([2, 0, 0, 0, 0, 1, 0]), 8, true),
            Mail => ("Kettenhemd", basic([0, 0, 0, 0, 0, 3, 1]), 14, true),
            Ram => ("Rammbock", basic([10, 0, 0, 0, 2, 2, 0]), 24, true),
            Infirmary => ("Lazarett", basic([6, 6, 0, 0, 0, 0, 2]), 15, false),
            Keep => ("Wehrgang", basic([5, 14, 0, 0, 0, 2, 0]), 25, false),
            Repair => ("Tor ausbessern", basic([3, 3, 0, 0, 0, 0, 0]), 8, false),
            Sword => (
                "Schwertknechte",
                with(basic([0, 0, 0, 0, 3, 0, 2]), SWORDS, 1),
                16,
                false,
            ),
            Halberd => (
                "Hellebardiere",
                with(basic([0, 0, 0, 0, 3, 0, 2]), HALBERDS, 1),
                14,
                false,
            ),
            Crossbow => (
                "Armbrustschützen",
                with(basic([0, 0, 0, 0, 3, 0, 2]), CROSSBOWS, 1),
                16,
                false,
            ),
            Gun => (
                "Steinbüchse",
                with(basic([6, 0, 0, 0, 2, 3, 6]), COPPER, 6),
                40,
                true,
            ),
            Cauldron => ("Pechkessel", basic([4, 4, 0, 0, 0, 3, 0]), 20, false),
        };
        Order {
            job: self,
            name,
            price,
            duration: duration * HZ,
            forge,
            march: matches!(self, Sword | Halberd | Crossbow | Gun | Cauldron),
            wage: self.wage(),
        }
    }
    /// Lessons in the march take half as long again, and nobody there rides
    /// without a saddle.
    pub fn order_in(self, march: bool) -> Order {
        let mut order = self.order();
        if march {
            order.price[LEATHER] = match self {
                Self::Rider => 2,
                Self::Mail => 1,
                _ => 0,
            };
        }
        if march && self.recruit() {
            order.duration = order.duration * 3 / 2;
        }
        order
    }
    pub fn recruit(self) -> bool {
        matches!(
            self,
            Self::Spear
                | Self::Bow
                | Self::Ram
                | Self::Rider
                | Self::Sword
                | Self::Halberd
                | Self::Crossbow
                | Self::Gun
        )
    }
}

#[derive(Copy, Clone, Serialize)]
pub struct Deal {
    pub price: Goods,
    pub reward: Goods,
}
/// The first four sell, the next four buy. The march adds three of each
/// for the builders and five for the table and the wardrobe.
pub const TRADES: [Deal; 24] = [
    Deal {
        price: basic([6, 0, 0, 0, 0, 0, 0]),
        reward: basic([0, 0, 0, 0, 0, 0, 2]),
    },
    Deal {
        price: basic([0, 4, 0, 0, 0, 0, 0]),
        reward: basic([0, 0, 0, 0, 0, 0, 2]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 5, 0, 0]),
        reward: basic([0, 0, 0, 0, 0, 0, 3]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 0, 2, 0]),
        reward: basic([0, 0, 0, 0, 0, 0, 3]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 0, 0, 2]),
        reward: basic([4, 0, 0, 0, 0, 0, 0]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 0, 0, 2]),
        reward: basic([0, 3, 0, 0, 0, 0, 0]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 0, 0, 3]),
        reward: basic([0, 0, 0, 0, 4, 0, 0]),
    },
    Deal {
        price: basic([0, 0, 0, 0, 0, 0, 4]),
        reward: basic([0, 0, 0, 0, 0, 2, 0]),
    },
    Deal {
        price: from(ASHLAR, 3),
        reward: from(COINS, 3),
    },
    Deal {
        price: from(COAL, 5),
        reward: from(COINS, 2),
    },
    Deal {
        price: from(COPPER, 2),
        reward: from(COINS, 5),
    },
    Deal {
        price: from(COINS, 5),
        reward: from(ASHLAR, 3),
    },
    Deal {
        price: from(COINS, 3),
        reward: from(COAL, 4),
    },
    Deal {
        price: from(COINS, 8),
        reward: from(COPPER, 2),
    },
    Deal {
        price: from(PLANKS, 5),
        reward: from(COINS, 3),
    },
    Deal {
        price: from(BEER, 3),
        reward: from(COINS, 4),
    },
    Deal {
        price: from(WINE, 2),
        reward: from(COINS, 6),
    },
    Deal {
        price: from(LEATHER, 2),
        reward: from(COINS, 4),
    },
    Deal {
        price: from(CLOTH, 2),
        reward: from(COINS, 5),
    },
    Deal {
        price: from(COINS, 5),
        reward: from(PLANKS, 5),
    },
    Deal {
        price: from(COINS, 6),
        reward: from(BEER, 3),
    },
    Deal {
        price: from(COINS, 9),
        reward: from(WINE, 2),
    },
    Deal {
        price: from(COINS, 6),
        reward: from(LEATHER, 2),
    },
    Deal {
        price: from(COINS, 7),
        reward: from(CLOTH, 2),
    },
];
/// Deals known to the short games.
pub const PLAIN_TRADES: usize = 8;
pub const fn sells(deal: usize) -> bool {
    deal < 4 || deal >= 8 && deal < 11 || deal >= 14 && deal < 19
}
// The three seals provide a peaceful route to victory in the solo scenario.
pub const PACT: [Goods; 3] = [
    basic([6, 0, 0, 0, 4, 0, 2]),
    basic([0, 6, 3, 0, 5, 4, 4]),
    basic([10, 0, 3, 0, 14, 5, 10]),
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
            Self::Timber => from(WOOD, n),
            Self::Stone => from(STONE, 2 * n),
            Self::Gate => basic([3, 2, 0, 0, 0, 0, 0]),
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
    /// A closed ring. Without points the master builder proposes one.
    Ring {
        #[serde(default)]
        points: Vec<[f32; 2]>,
        kind: Fort,
    },
    /// Replace all palisades by stone.
    Petrify,
    /// Pull out the stakes that have not been built yet.
    Halt,
    /// Take down a whole connected wall.
    Raze {
        id: u32,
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
    /// Send a company to its lessons on the drill ground.
    Teach {
        id: u32,
        school: School,
    },
    /// Settle on one product, or leave the choice to the master.
    Craft {
        site: usize,
        recipe: Option<usize>,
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
            let (n, good) = (amount - stock[i], GOODS[i]);
            let verb = if n == 1 { "fehlt" } else { "fehlen" };
            return Err(format!("Es {verb} {n} {good}."));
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
