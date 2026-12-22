//! Food, hearths and the market in the open march. Both duel formats
//! retain their original rations and quotations. The price table sent to
//! the player is the one the treasury uses for an actual exchange.
use super::*;

const MEAL: u32 = 45 * HZ;
const ROUNDS: u8 = 3;
const AUTUMN: u32 = 2;
const WINTER: u32 = 3;
const TURN: u32 = YEAR / 4;
/// Guests who share one cask, and people who share one bale.
const CUPS: u32 = 14;
const COATS: u32 = 12;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Borough {
    /// 0 short commons, 1 ordinary fare, 2 feast. The work rate changes
    /// after a meal has actually been distributed, never when ordered.
    pub serving: u8,
    pub next: u8,
    pub cold: bool,
    pub short: bool,
    pub trades: [u8; TRADES.len()],
    /// What the tavern poured last evening: 0 nothing, 1 beer, 2 wine.
    #[serde(default)]
    pub round: u8,
    /// Everybody has a warm coat this winter.
    #[serde(default)]
    pub coats: bool,
}
impl Default for Borough {
    fn default() -> Self {
        Self {
            serving: 1,
            next: 1,
            cold: false,
            short: false,
            trades: [0; TRADES.len()],
            round: 0,
            coats: false,
        }
    }
}

fn tariffs(season: u32, pressure: u8) -> [u32; TRADES.len()] {
    let costs = [
        2, 2, 3, 3, 2, 2, 3, 4, 3, 2, 5, 5, 3, 8, 3, 4, 6, 4, 5, 5, 6, 9, 6, 7,
    ];
    std::array::from_fn(|i| {
        let interest: i32 = match (season, if i < PLAIN_TRADES { i % 4 } else { 9 }) {
            (0, 1) | (1, 3) | (WINTER, 0 | 2) => 1,
            (AUTUMN, 2) => -1,
            _ => 0,
        };
        let surcharge = i32::from(pressure);
        // Selling never raises the price at which this same good can be
        // sold again. Separate buy and sell books avoid wash-trading.
        (costs[i] + interest + if sells(i) { -surcharge } else { surcharge }).max(1) as u32
    })
}
pub(super) fn catalog() -> serde_json::Value {
    let seasons: Vec<_> = (0..4)
        .map(|s| [tariffs(s, 0), tariffs(s, 1), tariffs(s, 2)])
        .collect();
    json!({"cups":CUPS,"coats":COATS,"meal":MEAL,"rounds":ROUNDS,"prices":seasons})
}

impl Borough {
    pub(super) fn valid(&self) -> bool {
        self.serving < 3
            && self.next < 3
            && self.round < 3
            && self.trades.iter().all(|&n| n <= 2 * ROUNDS)
    }
    pub(super) fn fare(&mut self, n: usize) -> Result<(), String> {
        if n > 2 {
            return Err("Diese Kost kennt die Köchin nicht.".into());
        }
        self.next = n as u8;
        Ok(())
    }
    pub(crate) fn bargain(&mut self, town: &mut Town, i: usize, tick: u32) -> Result<(), String> {
        let mut d = *TRADES.get(i).ok_or("Kein Angebot.")?;
        let pressure = self.trades[i] / ROUNDS;
        let rate = tariffs(tick / TURN % 4, pressure)[i];
        if sells(i) {
            d.reward[COINS] = rate;
        } else {
            d.price[COINS] = rate;
        }
        town.exchange(d)?;
        self.trades[i] = (self.trades[i] + 1).min(2 * ROUNDS);
        Ok(())
    }
    pub(crate) fn pace(&self, tick: u32) -> u32 {
        if (self.cold || self.short || self.serving == 0) && tick.is_multiple_of(4) {
            return 0;
        }
        if self.serving == 2 && !self.cold && !self.short && tick.is_multiple_of(4) {
            2
        } else {
            1
        }
    }
    fn supper(&mut self, game: &mut Game, drink: bool) {
        let now = game.tick;
        let army = game.army(0).0 as u32;
        let t = &mut game.towns[0];
        let winter = now / TURN % 4 == WINTER;
        // The small founding household eats from the bequest in the first
        // spring. Later meals must sustain workers and their families.
        let regular = (t.residents + army).div_ceil(if now < TURN {
            9
        } else {
            RATIONS[usize::from(game.trial.min(2))]
        });
        let bread = match self.next {
            0 => regular.div_ceil(2),
            2 => regular + regular.div_ceil(2),
            _ => regular,
        } + if winter { t.residents.div_ceil(10) } else { 0 };
        let bread = bread.saturating_sub(u32::from(drink)).max(1);
        let bales = t.residents.div_ceil(COATS);
        self.coats = winter && t.pay(with(EMPTY, CLOTH, bales)).is_ok();
        let wood = match (winter, self.coats) {
            (false, _) => 0,
            (true, true) => t.residents.div_ceil(6),
            (true, false) => t.residents.div_ceil(3),
        };
        let eaten = bread.min(t.stock[BREAD]);
        // Never burn the last building timbers when no forester can work.
        let reserve = if t.has(Kind::Woodcutter) {
            0
        } else {
            Kind::House.plan().price[WOOD]
        };
        let burnt = wood.min(t.stock[WOOD].saturating_sub(reserve));
        t.stock[BREAD] -= eaten;
        t.spent[BREAD] += eaten;
        t.stock[WOOD] -= burnt;
        t.spent[WOOD] += burnt;
        let cold = burnt < wood;
        let short = eaten < bread;
        if cold && !self.cold {
            game.note(
                0,
                "Die Stuben sind kalt. Sorgt für Feuerholz oder kauft Stämme auf dem Markt.",
                "warning",
            );
        }
        if short && !self.short {
            game.note(
                0,
                "Die Speise reicht nicht für alle. Wählt unter „Vorräte“ die schmale Kost.",
                "warning",
            );
        }
        self.cold = cold;
        self.short = short;
        self.serving = self.next;
        self.pour(game, army);
    }
    /// The evening in the tavern. A rich table asks for wine.
    fn pour(&mut self, game: &mut Game, army: u32) {
        let t = &mut game.towns[0];
        let open = t.buildings.iter().flatten().any(|b| {
            b.kind == Kind::Tavern && b.built() && b.on && b.travel > 0 && b.disruption == 0
        });
        self.round = 0;
        if !open {
            return;
        }
        let casks = (t.residents + army).div_ceil(CUPS);
        let mut list = [(1, BEER, 1), (2, WINE, 2)];
        if self.serving == 2 {
            list.reverse();
        }
        for (round, good, toll) in list {
            if t.pay(with(EMPTY, good, casks)).is_ok() {
                self.round = round;
                let coins = (casks * toll).min(LIMIT - t.stock[COINS]);
                t.stock[COINS] += coins;
                t.produced[COINS] += coins;
                return;
            }
        }
    }
}

impl Realm {
    pub(super) fn provisions(&mut self, game: &mut Game) {
        if game.tick.is_multiple_of(TITHE) {
            self.borough.trades = [0; TRADES.len()];
        }
        if game.tick.is_multiple_of(MEAL) {
            self.borough.supper(game, self.guilds.cellar(game.tick));
        }
        if game.tick.is_multiple_of(YEAR) {
            self.borough.cold = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_money_changer_cannot_pay_for_his_own_goods() {
        for season in 0..4 {
            let at_rest = tariffs(season, 0);
            for level in 0..=2 {
                let rate = tariffs(season, level);
                for (i, j) in (0..4)
                    .map(|i| (i, i + 4))
                    .chain((8..11).map(|i| (i, i + 3)))
                    .chain((14..19).map(|i| (i, i + 5)))
                {
                    let buy = TRADES[j].reward.iter().sum::<u32>();
                    let sell = TRADES[i].price.iter().sum::<u32>();
                    assert!(rate[i] <= at_rest[i] && rate[j] >= at_rest[j]);
                    assert!(rate[i] * buy < rate[j] * sell);
                }
            }
        }
    }
}
