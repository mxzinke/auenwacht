//! Food, hearths and the market in the open march. Both duel formats
//! retain their original rations and quotations. The price table sent to
//! the player is the one the treasury uses for an actual exchange.
use super::linden::Event;
use super::*;
use crate::crafts::BREWERS;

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
    /// The neighbours have already helped out once.
    #[serde(default)]
    pub pitied: bool,
}
impl Default for Borough {
    fn default() -> Self {
        Self {
            serving: 1,
            next: 1,
            cold: false,
            short: false,
            trades: [0; TRADES.len()],
            pitied: false,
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
    pub(crate) fn bargain(
        &mut self,
        town: &mut Town,
        i: usize,
        tick: u32,
        lean: bool,
    ) -> Result<(), String> {
        let mut d = *TRADES.get(i).ok_or("Kein Angebot.")?;
        let pressure = self.trades[i] / ROUNDS;
        let strong = d.price[BEER] > 0 && town.charters.holds(BREWERS, 1);
        // In a lean year the merchants know what a loaf is worth.
        let dear = d.reward[BREAD] > 0 && lean;
        let rate = tariffs(tick / TURN % 4, pressure)[i] + 2 * u32::from(strong || dear);
        if sells(i) {
            d.reward[COINS] = rate;
        } else {
            d.price[COINS] = rate;
        }
        town.exchange(d)?;
        self.trades[i] = (self.trades[i] + 1).min(2 * ROUNDS);
        Ok(())
    }
    /// Whoever feeds the others gets the first bowl.
    pub(crate) fn pace(&self, tick: u32, kind: Kind) -> u32 {
        let hungry = !kind.feeds() && (self.short || self.serving == 0);
        if (self.cold || hungry) && tick.is_multiple_of(4) {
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
        let share = ration(game);
        let t = &mut game.towns[0];
        let winter = now / TURN % 4 == WINTER;
        // The small founding household eats from the bequest in the first
        // spring. Later meals must sustain workers and their families.
        let regular = (t.residents + army).div_ceil(if now < TURN { 9 } else { share });
        let bread = match self.next {
            0 => regular.div_ceil(2),
            2 => regular + regular.div_ceil(2),
            _ => regular,
        } + if winter { t.residents.div_ceil(10) } else { 0 };
        let bread = bread.saturating_sub(u32::from(drink)).max(1);
        let bales = t.residents.div_ceil(t.charters.coats());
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
                if self.next == 0 {
                    "Selbst die schmale Kost reicht nicht für alle. Es fehlt an Fischern, Jägern und Korn."
                } else {
                    "Die Speise reicht nicht für alle. Wählt unter „Vorräte“ die schmale Kost."
                },
                "warning",
            );
        }
        self.cold = cold;
        self.short = short;
        self.serving = self.next;
        famine(game, short);
        self.mercy(game);
        self.pour(game, army);
    }
    /// Whoever starves before the first hut stands gets one basket from the
    /// neighbours. Once.
    fn mercy(&mut self, game: &mut Game) {
        let t = &mut game.towns[0];
        let cooks = |b: &SiteState| {
            matches!(
                b.kind,
                Kind::Fisher | Kind::Hunter | Kind::Bakery | Kind::Market
            ) && b.built()
        };
        if self.pitied || !t.starving() || t.buildings.iter().flatten().any(cooks) {
            return;
        }
        self.pitied = true;
        credit(&mut t.stock, with(EMPTY, BREAD, 10));
        t.hunger = 0;
        game.note(
            0,
            "Erlenheim schickt zehn Speise. Der Müller sagt, einmal sei Nachbarschaft, zweimal sei Gewohnheit.",
            "ready",
        );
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
        let free = t.charters.holds(BREWERS, 0);
        let mut list = [(1, BEER, u32::from(!free)), (2, WINE, 2)];
        if self.serving == 2 {
            list.reverse();
        }
        for (round, good, toll) in list {
            if t.pay(with(EMPTY, good, casks)).is_ok() {
                self.round = round;
                let coins = (casks * toll).min(t.vault.saturating_sub(t.stock[COINS]));
                t.stock[COINS] += coins;
                t.produced[COINS] += coins;
                return;
            }
        }
    }
}

/// Hunger comes in steps, and every step is announced. The families who feed
/// the others always stay, so there is a way back from any winter.
fn famine(game: &mut Game, short: bool) {
    let army = game.army(0).0;
    let gentle = game.calm;
    let t = &mut game.towns[0];
    let old = t.hunger;
    t.hunger = if short {
        (old + 1).min(2 * HUNGER[1])
    } else {
        old.saturating_sub(2)
    };
    let kin = |b: &SiteState| {
        b.built()
            && b.guild.is_none()
            && !b.kind.feeds()
            && (b.yields(true).is_some() || b.kind == Kind::Tavern)
    };
    let mut news = None;
    if t.hunger >= HUNGER[1] && !gentle {
        // The latest to come are the first to go.
        if let Some(b) = t
            .buildings
            .iter_mut()
            .flatten()
            .rev()
            .find(|b| kin(b) && !b.gone)
        {
            b.gone = true;
            news = Some((
                format!(
                    "{}: Die Familie ist fortgezogen. Sie kommt wieder, sobald der Tisch gedeckt ist.",
                    b.kind.plan_in(true).name
                ),
                "warning",
            ));
        }
    } else if old < HUNGER[0] && t.starving() {
        news = Some((
            "Der Ort hungert. Niemand zieht mehr zu, und die Wache wird schwach. Schmale Kost, Fischer oder der Markt helfen."
                .into(),
            "warning",
        ));
    } else if old >= HUNGER[0] && t.hunger == 0 {
        news = Some((
            "Alle sind wieder satt. Das Schlimmste ist überstanden.".into(),
            "ready",
        ));
    }
    if t.hunger == 0
        && t.residents < t.homes
        && let Some(b) = t.buildings.iter_mut().flatten().find(|b| b.gone)
    {
        b.gone = false;
        news = Some((
            format!("{}: Die Familie ist zurück.", b.kind.plan_in(true).name),
            "ready",
        ));
    }
    t.census(army);
    if let Some((text, cue)) = news {
        game.note(0, text, cue);
    }
}

impl Realm {
    pub(super) fn provisions(&mut self, game: &mut Game) {
        if game.tick.is_multiple_of(TITHE) {
            self.borough.trades = [0; TRADES.len()];
        }
        if game.tick.is_multiple_of(MEAL) {
            let moved = |g: &Game| {
                g.towns[0]
                    .buildings
                    .iter()
                    .flatten()
                    .filter(|b| b.gone)
                    .count()
            };
            let before = moved(game);
            self.borough.supper(game, self.guilds.cellar(game.tick));
            if moved(game) > before {
                self.tide.note(game.tick, Turn::Deserted);
            }
            let table = &self.borough;
            let winter = game.tick / TURN % 4 == WINTER;
            for (event, yes) in [
                (Event::WinterTable, winter && !table.short),
                (Event::WarmTable, table.coats),
                (Event::BeerNight, table.round == 1),
                (Event::Treat, table.round == 2 && table.serving == 0),
            ] {
                if yes {
                    self.linden.mark(event);
                }
            }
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
