//! Guilds, their letters and the master's sign. A guild that has shown what
//! it can do may ask for a letter. The lord grants one of two privileges,
//! and each of them has its price.
use crate::rules::*;
use serde::{Deserialize, Serialize};

pub const GUILDS: usize = 6;
pub const FARMERS: usize = 0;
pub const MASONS: usize = 1;
pub const MINERS: usize = 2;
pub const BREWERS: usize = 3;
pub const WEAVERS: usize = 4;
pub const WATCH: usize = 5;

/// Deliveries until a workshop may hang out the sign, its price, the work
/// on the house and what a master saves of every hour.
pub const PROOF: u32 = 12;
pub const SIGN: Goods = with(with(basic([0, 0, 0, 0, 0, 0, 4]), ASHLAR, 2), PLANKS, 4);
pub const REFIT: u32 = 30 * HZ;
const MASTERY: u32 = 80;

impl Kind {
    pub fn guild(self) -> Option<usize> {
        use Kind::*;
        Some(match self {
            Farm | Mill | Bakery | Fisher => FARMERS,
            Woodcutter | Quarry | Mason | Sawmill => MASONS,
            Mine | Kiln | Smelter | Smithy | Armoury | Powder => MINERS,
            Hops | Brewery | Tavern | Vineyard | Press => BREWERS,
            Sheepfold | Tannery | Weaver => WEAVERS,
            Drill | Stable | Tower => WATCH,
            _ => return None,
        })
    }
}

/// The privilege of every guild: none yet, the first or the second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Charters(pub [Option<u8>; GUILDS]);

impl Charters {
    pub fn count(&self) -> usize {
        self.0.iter().flatten().count()
    }
    pub fn holds(&self, guild: usize, option: u8) -> bool {
        self.0[guild] == Some(option)
    }
    /// The recipe as the guild works it today.
    pub fn recipe(&self, kind: Kind, i: usize) -> Option<Recipe> {
        let mut r = *kind.recipes().get(i)?;
        match kind {
            Kind::Mason if self.holds(MASONS, 0) => {
                r.input[STONE] = 5;
                r.batch = 3;
                r.work = r.work * 3 * 5 / 4;
            }
            Kind::Sawmill if self.holds(MASONS, 1) => r.batch = 4,
            Kind::Armoury if self.holds(MINERS, 0) => {
                r.input[COAL] += 1;
                r.work = r.work * 10 / 13;
            }
            Kind::Smelter if r.output == COINS && self.holds(MINERS, 1) => {
                r.input[COAL] += 1;
                r.batch = 6;
            }
            Kind::Brewery if self.holds(BREWERS, 1) => r.input[GRAIN] = 3,
            Kind::Weaver if self.holds(WEAVERS, 0) => r.input[WOOL] = 3,
            _ => {}
        }
        Some(r)
    }
    /// Time at the bench in percent, for guild and master together.
    pub fn time(&self, kind: Kind, master: bool) -> u32 {
        let own = match kind {
            Kind::Bakery if self.holds(FARMERS, 0) => 150,
            Kind::Farm if self.holds(FARMERS, 1) => 80,
            _ => 100,
        };
        own * if master { MASTERY } else { 100 } / 100
    }
    /// The raft needs a river, and an early harvest leaves nothing for winter.
    pub fn rests(&self, kind: Kind, near: bool, season: usize) -> bool {
        match kind {
            Kind::Sawmill => self.holds(MASONS, 1) && !near,
            Kind::Farm => self.holds(FARMERS, 1) && season == 3,
            _ => false,
        }
    }
    pub fn loaf(&self) -> u32 {
        u32::from(self.holds(FARMERS, 0))
    }
    pub fn coats(&self) -> u32 {
        if self.holds(WEAVERS, 0) { 18 } else { 12 }
    }
    pub fn order(&self, job: Job, march: bool) -> Order {
        let mut o = job.order_in(march);
        if job == Job::Rider && self.holds(WEAVERS, 1) {
            o.price[LEATHER] = o.price[LEATHER].saturating_sub(1);
            o.price[IRON] += 2;
        }
        o
    }
    pub fn wage(&self, job: Job) -> u32 {
        job.wage() + u32::from(job == Job::Rider && self.holds(WATCH, 1))
    }
}
