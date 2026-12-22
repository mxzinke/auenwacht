//! Great works, wages and lessons. A church or a new ring of walls needs a
//! master builder whom the lord has appointed. He leads one work at a time
//! and draws the material of each stage from the common store.
use super::*;
use crate::battle::Lesson;

#[derive(Serialize)]
struct Master {
    key: &'static str,
    name: &'static str,
    trait_: &'static str,
    word: &'static str,
    fee: u32,
    wage: u32,
}
const MASTERS: [Master; 3] = [
    Master {
        key: "ulrich",
        name: "Ulrich Lot",
        trait_: "Spart ein Fünftel aller Steine und Quader. Dafür dauert jeder Abschnitt ein Viertel länger.",
        word: "Ich messe dreimal. Der Turm steht nur einmal.",
        fee: 6,
        wage: 1,
    },
    Master {
        key: "gerlind",
        name: "Gerlind Kranz",
        trait_: "Baut in zwei Dritteln der Zeit und verbraucht ein Zehntel mehr Steine und Quader.",
        word: "Gebt mir Leute, Seile und kein gutes Zureden.",
        fee: 10,
        wage: 2,
    },
    Master {
        key: "anselm",
        name: "Anselm Fiale",
        trait_: "Seine Kirchen bringen anderthalbmal so viel Ansehen. An Burgen baut er ein Viertel länger.",
        word: "Ich sehe den Turm schon. Er ist noch höher als meine Schulden.",
        fee: 8,
        wage: 2,
    },
];
/// One coin from every six people on each pay day.
const TAX: u32 = 6;
/// The first two companies belong to the household.
const HOUSEHOLD: usize = 2;
pub(super) const RAISING: [u32; 2] = [70 * HZ, 130 * HZ];

pub(super) fn name(master: usize) -> &'static str {
    MASTERS[master].name
}
pub(super) fn catalog() -> serde_json::Value {
    let masters: Vec<_> = MASTERS
        .iter()
        .map(|m| {
            json!({"key":m.key,"name":m.name,"effect":m.trait_,"word":m.word,
                "fee":m.fee,"wage":m.wage})
        })
        .collect();
    json!({"masters":masters,"tax":TAX,"household":HOUSEHOLD,"tuition":TUITION,"lesson":LESSON})
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Works {
    pub master: Option<usize>,
    /// His wages are due. He waits, and so does the work.
    pub unpaid: bool,
    /// The material of the present stage lies at the site.
    pub stocked: bool,
    /// The first ware missing for the next stage.
    pub lacks: Option<usize>,
}

fn ceil(n: u32, up: u32, down: u32) -> u32 {
    (n * up).div_ceil(down)
}
impl Works {
    pub(super) fn valid(&self) -> bool {
        self.master.is_none_or(|m| m < MASTERS.len()) && self.lacks.is_none_or(|g| g < WARES)
    }
    /// What this master would really take from the store.
    pub fn material(&self, mut price: Goods) -> Goods {
        let (up, down) = match self.master {
            Some(0) => (4, 5),
            Some(1) => (11, 10),
            _ => (1, 1),
        };
        for good in [STONE, ASHLAR] {
            price[good] = ceil(price[good], up, down);
        }
        price
    }
    pub fn labour(&self, castle: bool, ticks: u32) -> u32 {
        match self.master {
            Some(0) => ticks * 5 / 4,
            Some(1) => ticks * 2 / 3,
            Some(2) if castle => ticks * 5 / 4,
            _ => ticks,
        }
    }
}
/// The church or castle under construction, if there is one.
fn site(t: &Town) -> Option<usize> {
    t.buildings.iter().position(|b| {
        b.as_ref()
            .is_some_and(|b| b.masons > 0 || b.kind.great() && !b.built())
    })
}

impl Realm {
    /// May a new great work begin?
    pub(crate) fn commission(&self, game: &Game, kind: Kind) -> Result<(), String> {
        if self.works.master.is_none() {
            return Err("Ernennt zuerst einen Baumeister.".into());
        }
        if self.plots.captive() {
            return Err("Euer Baumeister sitzt im Räuberlager.".into());
        }
        if site(&game.towns[0]).is_some() {
            return Err("Euer Baumeister führt schon einen Bau.".into());
        }
        if kind == Kind::Minster {
            if self.standing.rank < 2 {
                return Err("Ein Münster steht erst einem Freiherrn zu.".into());
            }
            if !game.towns[0].has(Kind::Church) {
                return Err("Vor dem Münster kommt die Dorfkirche.".into());
            }
        }
        Ok(())
    }
    pub(super) fn appoint(&mut self, game: &mut Game, i: usize) -> Result<(), String> {
        let m = MASTERS.get(i).ok_or("Diesen Baumeister kennt niemand.")?;
        if self.plots.captive() {
            return Err("Holt erst den alten Meister aus dem Räuberlager.".into());
        }
        if self.works.master == Some(i) {
            return Err("Er steht bereits in Euren Diensten.".into());
        }
        if site(&game.towns[0]).is_some() && self.works.master.is_some() {
            return Err("Mitten im Bau wechselt man den Meister nicht.".into());
        }
        game.towns[0].pay(with(EMPTY, COINS, m.fee))?;
        self.works.master = Some(i);
        self.works.unpaid = false;
        self.record(
            game,
            format!("{} ist Euer Baumeister. „{}“", m.name, m.word),
            None,
            "ready",
        );
        Ok(())
    }
    pub(super) fn dismiss(&mut self, game: &mut Game) -> Result<(), String> {
        let Some(m) = self.works.master else {
            return Err("Es ist kein Baumeister im Dienst.".into());
        };
        if self.plots.captive() {
            return Err("Holt den Meister erst aus dem Räuberlager.".into());
        }
        if site(&game.towns[0]).is_some() {
            return Err("Mitten im Bau wechselt man den Meister nicht.".into());
        }
        self.works = Works::default();
        game.note(
            0,
            format!("{} packt Lot und Zirkel ein.", MASTERS[m].name),
            "click",
        );
        Ok(())
    }

    pub(super) fn works_step(&mut self, game: &mut Game) {
        game.towns[0].gangs = 2 + self.standing.rank.min(3);
        if game.tick.is_multiple_of(TITHE) {
            self.payday(game);
        }
        if self.works.unpaid && game.tick.is_multiple_of(5 * HZ) {
            self.settle_master(game);
        }
        let pace = 1 + u32::from(self.diet.masons());
        let Some(i) = site(&game.towns[0]) else {
            self.works.stocked = false;
            self.works.lacks = None;
            return;
        };
        let b = game.towns[0].buildings[i].as_ref().unwrap();
        if b.masons > 0 || b.phase != town::Phase::Building || b.travel == 0 {
            return;
        }
        if self.works.master.is_none() || self.works.unpaid || self.plots.captive() {
            game.towns[0].buildings[i].as_mut().unwrap().waits = true;
            return;
        }
        // Nobody climbs a minster in a gale.
        if self.sky.masons() < 0 {
            return;
        }
        let (kind, stages, k) = (b.kind, b.kind.stages(), b.doing);
        let t = &mut game.towns[0];
        if !self.works.stocked {
            let price = self.works.material(stages[k].price);
            let b = t.buildings[i].as_mut().unwrap();
            b.waits = true;
            self.works.lacks = (0..WARES).find(|&g| t.stock[g] < price[g]);
            if self.works.lacks.is_some() || t.pay(price).is_err() {
                return;
            }
            self.works.stocked = true;
            let b = t.buildings[i].as_mut().unwrap();
            b.waits = false;
            b.set(
                town::Phase::Building,
                self.works.labour(false, stages[k].work),
            );
            return;
        }
        let b = t.buildings[i].as_mut().unwrap();
        b.left = b.left.saturating_sub(pace);
        if b.left > 0 {
            return;
        }
        b.doing += 1;
        self.works.stocked = false;
        if b.doing < stages.len() {
            b.left = 1;
            let text = format!(
                "{} · Abschnitt fertig: {}.",
                kind.plan().name,
                stages[k].name
            );
            game.note(0, text, "build");
            return;
        }
        b.waits = false;
        b.set(town::Phase::Ready, 1);
        b.left = 0;
        let glory = if kind == Kind::Minster { 30 } else { 4 };
        self.renown += if self.works.master == Some(2) {
            glory * 3 / 2
        } else {
            glory
        };
        self.favour.feasted = Some(game.tick);
        self.record(
            game,
            if kind == Kind::Minster {
                "Das Münster ist geweiht. Seine Glocken hört man noch hinter den Bergen."
            } else {
                "Die Kirche ist geweiht. Zum ersten Mal läutet es über dem Tal."
            },
            None,
            "ready",
        );
    }

    fn settle_master(&mut self, game: &mut Game) {
        let Some(m) = self.works.master else {
            self.works.unpaid = false;
            return;
        };
        let due = with(EMPTY, COINS, MASTERS[m].wage);
        let failed = game.towns[0].pay(due).is_err();
        if failed && !self.works.unpaid {
            game.note(
                0,
                format!(
                    "{} legt die Kelle nieder und wartet auf den Lohn.",
                    MASTERS[m].name
                ),
                "warning",
            );
        }
        self.works.unpaid = failed;
    }
    /// Coins every company beyond the household asks for.
    pub(super) fn wages(&self, game: &Game) -> u32 {
        let mut pay: Vec<_> = game
            .squads
            .iter()
            .filter(|u| u.side == 0)
            .map(|u| game.towns[0].charters.wage(u.kind))
            .collect();
        pay.sort();
        let due: u32 = pay.iter().skip(HOUSEHOLD).sum();
        if game.trial == 0 {
            due.div_ceil(2)
        } else {
            due
        }
    }
    fn payday(&mut self, game: &mut Game) {
        // The canons need a cask for the altar. They are generous about it.
        if game.towns[0].has(Kind::Minster) && game.towns[0].pay(with(EMPTY, WINE, 1)).is_ok() {
            game.towns[0].income(with(EMPTY, COINS, 3));
            self.renown += 1;
            self.linden.mark(linden::Event::AltarWine);
        }
        // Nobody asks the starving for taxes.
        let tax = if game.towns[0].hunger >= HUNGER[1] {
            0
        } else {
            game.towns[0].residents / TAX
        };
        let lost = game.towns[0].income(with(EMPTY, COINS, tax));
        game.towns[0].produced[COINS] += tax - lost[COINS];
        self.settle_master(game);
        let due = self.wages(game);
        let t = &mut game.towns[0];
        if t.pay(with(EMPTY, COINS, due)).is_ok() {
            if t.arrears > 0 {
                t.arrears = 0;
                game.note(0, "Der Sold ist bezahlt. Die Wache grüßt wieder.", "ready");
            }
            return;
        }
        let rest = t.stock[COINS];
        t.stock[COINS] = 0;
        t.spent[COINS] += rest;
        t.arrears = (t.arrears + 1).min(9);
        if t.arrears == 1 {
            game.note(
                0,
                format!("Für den Sold fehlen {} Taler. Die Wache murrt.", due - rest),
                "warning",
            );
        } else if self.attack.is_none()
            && !self.besieged()
            && let Some(id) = game
                .squads
                .iter()
                .filter(|u| u.side == 0 && u.kind.wage() > 0)
                .min_by_key(|u| (u.feats, std::cmp::Reverse(u.id)))
                .map(|u| u.id)
            && game.army(0).0 > HOUSEHOLD
        {
            game.squads.retain(|u| u.id != id);
            self.record(
                game,
                "Ein Trupp ist über Nacht gegangen. Sein Sold war zum zweiten Mal ausgeblieben.",
                None,
                "warning",
            );
        }
    }
}

impl Game {
    pub(crate) fn teach(&mut self, side: usize, id: u32, school: School) -> Result<(), String> {
        if !self.towns[side].march {
            return Err("Diese Kunst kennt man hier noch nicht.".into());
        }
        let u = self
            .squads
            .iter()
            .find(|u| u.id == id && u.side == side && u.hp > 0 && !u.kind.engine())
            .ok_or("Dieser Trupp kann nicht üben.")?;
        if u.school.is_some() || u.lesson.is_some() {
            return Err("Dieser Trupp hat seine Schule schon gewählt.".into());
        }
        let busy = |site: usize| {
            self.squads.iter().any(|u| {
                u.side == side && u.lesson.as_ref().is_some_and(|lesson| lesson.site == site)
            })
        };
        let grounds: Vec<_> = self.towns[side]
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref()?;
                (b.kind == Kind::Drill && b.built()).then_some((i, b.at))
            })
            .collect();
        if grounds.is_empty() {
            return Err("Baut zuerst einen Übungsplatz.".into());
        }
        let &(site, at) = grounds
            .iter()
            .find(|g| !busy(g.0))
            .ok_or("Auf dem Übungsplatz übt schon ein Trupp.")?;
        pay(&mut self.towns[side].stock.clone(), TUITION)?;
        self.march(side, &[id], at, None)?;
        self.towns[side].pay(TUITION)?;
        let u = self.squads.iter_mut().find(|u| u.id == id).unwrap();
        u.lesson = Some(Lesson {
            school,
            site,
            left: LESSON,
        });
        self.note(side, "Der Trupp zieht zum Übungsplatz.", "click");
        Ok(())
    }
    /// Once the alarm is over and nobody has given other orders for a while,
    /// a company finishes the lesson it was called away from.
    fn recall_pupils(&mut self) {
        let Some(r) = &self.realm else { return };
        if r.attack.is_some() || r.besieged() || r.plots.trouble(self).is_some() {
            return;
        }
        let away: Vec<_> = self
            .squads
            .iter()
            .filter(|u| {
                u.side == 0
                    && u.hp > 0
                    && u.path.is_empty()
                    && u.target.is_none()
                    && u.post.is_none()
                    && !r.steward.taken(u.id, self.tick)
            })
            .filter_map(|u| {
                let site = u.lesson.as_ref()?.site;
                let at = self.towns[0].buildings.get(site)?.as_ref()?.at;
                (distance(u.at, at) > 4.6).then_some((u.id, at))
            })
            .collect();
        for (id, at) in away {
            let _ = self.march(0, &[id], at, None);
        }
    }

    /// Lessons only count on the drill ground. A company called away comes
    /// back to where it left off.
    pub(crate) fn drill_step(&mut self) {
        if self.tick.is_multiple_of(5 * HZ) && self.towns[0].march {
            self.recall_pupils();
        }
        let mut done = vec![];
        for u in &mut self.squads {
            let Some(lesson) = &mut u.lesson else {
                continue;
            };
            let ground = self.towns[u.side]
                .buildings
                .get(lesson.site)
                .and_then(Option::as_ref)
                .filter(|b| b.kind == Kind::Drill && b.built());
            let Some(b) = ground else {
                u.lesson = None;
                continue;
            };
            if u.hp == 0 || !u.path.is_empty() || distance(u.at, b.at) > 4.6 {
                continue;
            }
            lesson.left = lesson.left.saturating_sub(1);
            if lesson.left == 0 {
                u.school = Some(lesson.school);
                u.lesson = None;
                done.push((u.side, u.school.unwrap()));
            }
        }
        for (side, school) in done {
            self.note(
                side,
                match school {
                    School::Wall => "Der Trupp steht nun wie eine Mauer.",
                    School::Pace => "Der Trupp hat den Eilmarsch gelernt.",
                    School::Blade => "Der Waffenmeister ist zufrieden. Das kommt selten vor.",
                },
                "ready",
            );
        }
    }
}
