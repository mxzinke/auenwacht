//! An urban craft is a resident family with its own address. Food,
//! timber and ore still come from the same stores as the rest of the town.
//! Only the high-value finished goods have their own small guild chests.
use super::*;

const ADMISSION: Goods = basic([4, 2, 0, 0, 4, 1, 0]);
const PRESTIGE: u32 = 9;
const STEP: u32 = 12;
const WORK: u32 = 60 * HZ;
const CAP: u32 = 24;
const TITLES: [&str; 3] = ["Metzger", "Wagner", "Steinmetze"];
const RECIPES: [Goods; 3] = [
    basic([1, 0, 3, 0, 0, 0, 0]),
    basic([4, 0, 0, 0, 0, 1, 0]),
    basic([0, 4, 0, 0, 0, 1, 0]),
];
const PRICE: u32 = 3;
const TERM: u32 = YEAR / 4;
pub(super) fn catalog() -> serde_json::Value {
    json!({"price":ADMISSION,"prestige": PRESTIGE,"step": STEP,"work":WORK,"limit":CAP,
           "names":TITLES,"recipes":RECIPES, "dues":PRICE, "term":TERM})
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Guilds {
    pub wares: [u32; 3],
    pub until: [u32; 3],
    pub taxes: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workshop {
    pub trade: usize,
    pub left: u32,
    pub made: u32,
}

impl Workshop {
    pub(crate) fn valid(&self, b: &SiteState) -> bool {
        self.trade < TITLES.len()
            && self.left <= WORK
            && self.made < 10_000_000
            && matches!(b.kind, Kind::Gable | Kind::House)
            && b.built()
    }
}

fn workshops(town: &Town) -> impl Iterator<Item = &SiteState> {
    town.buildings
        .iter()
        .flatten()
        .filter(|b| b.guild.is_some())
}
/// Neighbours have the same frontage. A house across the lane, at
/// the back or just around a corner has a different customer route.
fn neighbours(town: &Town, seat: &SiteState) -> bool {
    if seat.kind != Kind::Gable {
        return false;
    }
    let (s, c) = seat.bearing.unwrap_or_default().sin_cos();
    workshops(town).any(|other| {
        if other.kind != Kind::Gable
            || other.bearing != seat.bearing
            || !other.on
            || other.travel == 0
        {
            return false;
        }
        let dx = other.at[0] - seat.at[0];
        let dz = other.at[1] - seat.at[1];
        (dx * s + dz * c).abs() < 0.01 && (2.49..2.84).contains(&(dx * c - dz * s).abs())
    })
}

impl Guilds {
    pub(super) fn valid(&self, tick: u32) -> bool {
        self.wares.iter().all(|n| *n <= CAP)
            && self.until.iter().all(|n| *n <= tick.saturating_add(TERM))
    }
    pub(super) fn cellar(&self, tick: u32) -> bool {
        self.until[0] > tick
    }
    pub(crate) fn carts(&self, tick: u32) -> bool {
        self.until[1] > tick
    }
    pub(crate) fn stone(&self, tick: u32) -> bool {
        self.until[2] > tick
    }

    pub(super) fn grant(&mut self, game: &mut Game, i: usize) -> Result<(), String> {
        if i >= 3 {
            return Err("Diesem Handwerk fehlt der Zunftbrief.".into());
        }
        if self.until[i] > game.tick {
            return Err("Diese Arbeit ist schon in guten Händen.".into());
        }
        if self.wares[i] < PRICE {
            return Err("Der Vorrat dieser Zunft reicht noch nicht.".into());
        }
        self.wares[i] -= PRICE;
        self.until[i] = game.tick + TERM;
        game.note(0, [
         "Die Metzger räuchern, was in den Rauch passt. Die Köchin spart bei jeder Mahlzeit eine Portion, solange noch eine bleibt.",
         "Die Wagner rüsten die Karren aus. Eure Träger legen ihren Weg rascher zurück.",
         "Die Steinmetze verstärken Tor, Türme und Mauern für die nächsten vier Minuten."
        ][i], "ready");
        Ok(())
    }

    pub(super) fn work(&mut self, game: &mut Game) {
        let t = &mut game.towns[0];
        if t.starving() {
            return;
        }
        for i in 0..t.buildings.len() {
            let Some(b) = t.buildings[i].as_mut() else {
                continue;
            };
            let Some(w) = &mut b.guild else {
                continue;
            };
            if !b.on || b.travel == 0 || b.disruption > 0 || self.wares[w.trade] >= CAP {
                continue;
            }
            if w.left == 0 && !game.tick.is_multiple_of(HZ) {
                continue;
            }
            w.left = w.left.saturating_sub(1);
            if w.left > 0 {
                continue;
            }
            let job = w.trade;
            if t.pay(RECIPES[job]).is_err() {
                continue;
            }
            let seat = t.buildings[i].as_ref().unwrap();
            let duty =
                (1 + u32::from(neighbours(t, seat))).min(t.vault.saturating_sub(t.stock[COINS]));
            let desk = t.buildings[i].as_mut().unwrap().guild.as_mut().unwrap();
            desk.made += 1;
            desk.left = WORK;
            self.wares[job] += 1;
            t.stock[COINS] += duty;
            t.produced[COINS] = t.produced[COINS].saturating_add(duty);
            self.taxes = self.taxes.saturating_add(duty);
        }
    }
}

impl Realm {
    pub(super) fn settle(
        &mut self,
        game: &mut Game,
        site: usize,
        trade: usize,
    ) -> Result<(), String> {
        let Some(&name) = TITLES.get(trade) else {
            return Err("Diese Zunft ist hier unbekannt.".into());
        };
        let t = &mut game.towns[0];
        let home = t
            .buildings
            .get(site)
            .and_then(Option::as_ref)
            .filter(|b| matches!(b.kind, Kind::House | Kind::Gable) && b.built())
            .ok_or("Wählt zuerst ein fertiges Wohnhaus oder Giebelhaus.")?;
        if home.guild.is_some() {
            return Err("Hier wohnt schon eine Handwerkerfamilie.".into());
        }
        if home.travel == 0 {
            return Err("Lasst den Weg zum Haus frei.".into());
        }
        if self.renown < PRESTIGE {
            return Err(format!(
                "Für den ersten Bürgerbrief braucht Ihr {PRESTIGE} Ansehen."
            ));
        }
        let families = workshops(t).count() as u32;
        if families > self.renown / STEP {
            return Err(format!(
                "Der nächste Bürgerbrief verlangt {} Ansehen.",
                families * STEP
            ));
        }
        if t.starving() {
            return Err("In einen hungernden Ort zieht niemand. Sorgt zuerst für Speise.".into());
        }
        if t.residents + 3 > t.homes {
            return Err("Der Familie fehlen drei freie Wohnplätze.".into());
        }
        t.pay(ADMISSION)?;
        let b = t.buildings[site].as_mut().unwrap();
        b.on = true;
        b.guild = Some(Workshop {
            trade,
            left: WORK,
            made: 0,
        });
        self.record(
            game,
            format!("Die {name} haben den Bürgereid geleistet. Drei neue Bewohner ziehen ein."),
            None,
            "ready",
        );
        Ok(())
    }
    pub(super) fn leave(&mut self, game: &mut Game, site: usize) -> Result<(), String> {
        let b = game.towns[0]
            .buildings
            .get_mut(site)
            .and_then(Option::as_mut)
            .filter(|b| b.guild.is_some())
            .ok_or("Hier wohnt keine Handwerkerfamilie.")?;
        b.guild = None;
        b.on = true;
        game.note(
            0,
            "Eine Familie ist weitergezogen. Drei Wohnplätze sind wieder frei.",
            "ready",
        );
        Ok(())
    }
}
