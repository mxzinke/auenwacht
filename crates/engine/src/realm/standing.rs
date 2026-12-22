//! The ladder of titles. Each rung asks only for things the player does
//! anyway, and there is always exactly one next goal to show.
use super::*;

/// Two ceremonies on the same day would tire the herald.
const REST: u32 = 60 * HZ;

struct Rung {
    name: &'static str,
    fame: u32,
    ring: u32,
    castles: u32,
    allies: u32,
    favour: u32,
    gift: Goods,
    tale: &'static str,
}
const LADDER: [Rung; 5] = [
    Rung {
        name: "Ritter",
        fame: 0,
        ring: 0,
        castles: 0,
        allies: 0,
        favour: 0,
        gift: EMPTY,
        tale: "",
    },
    Rung {
        name: "Burgherr",
        fame: 10,
        ring: 1,
        castles: 0,
        allies: 0,
        favour: 0,
        gift: [6, 6, 0, 0, 5, 0, 4],
        tale: "Ihr seid nun Burgherr. Die Nachbarn schicken Holz, Stein, 4 Taler und einen Korb voll Speise.",
    },
    Rung {
        name: "Freiherr",
        fame: 30,
        ring: 0,
        castles: 0,
        allies: 1,
        favour: 50,
        gift: [0, 0, 0, 0, 0, 5, 12],
        tale: "Ihr seid nun Freiherr. Die Schmiede bringen 5 Eisen, die Dörfer legen 12 Taler dazu. Vor Aufregung hat der Schreiber das Siegel verkleckst.",
    },
    Rung {
        name: "Graf",
        fame: 80,
        ring: 0,
        castles: 2,
        allies: 3,
        favour: 55,
        gift: [0, 0, 0, 0, 0, 0, 25],
        tale: "Der Landtag ruft Euch zum Grafen aus. Jedes Haus der Mark schenkt Euch sein Vertrauen und 5 Taler.",
    },
    Rung {
        name: "Fürst der Hirschmark",
        fame: 160,
        ring: 0,
        castles: 3,
        allies: 5,
        favour: 65,
        gift: [0, 0, 0, 0, 25, 0, 30],
        tale: "Fünf Häuser heben Euch auf den Schild. Ihr seid Fürst der Hirschmark! Heute zahlt niemand sein Bier.",
    },
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub key: String,
    pub text: String,
    pub have: u32,
    pub need: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Standing {
    pub rank: usize,
    /// Tick of the latest ceremony.
    pub since: u32,
    pub name: String,
    pub next: Option<String>,
    /// Everything the next title asks for, with the progress so far.
    pub goals: Vec<Goal>,
}
pub(super) fn catalog() -> serde_json::Value {
    json!(LADDER.iter().map(|r| r.name).collect::<Vec<_>>())
}

impl Standing {
    pub(super) fn valid(&self, tick: u32) -> bool {
        self.rank < LADDER.len()
            && self.since <= tick
            && self.goals.len() <= 5
            && self.name.len() <= 40
            && self.next.as_ref().is_none_or(|n| n.len() <= 40)
            && self
                .goals
                .iter()
                .all(|g| g.key.len() <= 20 && g.text.len() <= 100)
    }
}

impl Realm {
    fn goals(&self, game: &Game, rung: &Rung) -> Vec<Goal> {
        let seats = || {
            let sites = game.towns[0].buildings.iter().flatten();
            sites.filter(|b| b.kind == Kind::Castle && b.built())
        };
        let ring = seats().any(|b| b.rank > 0);
        let allies = self.houses.iter().filter(|h| h.ally).count() as u32;
        [
            ("fame", "Ansehen", self.renown, rung.fame),
            ("ring", "Ringmauer um eine Burg", u32::from(ring), rung.ring),
            (
                "castles",
                "Burgen unter Eurem Banner",
                seats().count() as u32,
                rung.castles,
            ),
            ("allies", "Verbündete Häuser", allies, rung.allies),
            ("favour", "Gunst des Volkes", self.favour.value, rung.favour),
        ]
        .into_iter()
        .filter(|g| g.3 > 0)
        .map(|(key, text, have, need)| Goal {
            key: key.into(),
            text: text.into(),
            have: have.min(need),
            need,
        })
        .collect()
    }
    /// Older chronicles know no titles. They open on a complete page and
    /// climb the ladder from there.
    pub(crate) fn untitled(&self) -> bool {
        self.standing.name.is_empty()
    }
    /// Refresh the page shown to the player, without any ceremony.
    pub(crate) fn proclaim(&mut self, game: &Game) {
        let rank = self.standing.rank.min(LADDER.len() - 1);
        let next = LADDER.get(rank + 1);
        self.standing = Standing {
            rank,
            since: self.standing.since,
            name: LADDER[rank].name.into(),
            next: next.map(|r| r.name.into()),
            goals: next.map_or(vec![], |r| self.goals(game, r)),
        };
    }
    pub(super) fn standing_step(&mut self, game: &mut Game) {
        self.proclaim(game);
        // One ceremony at a time, and none while the alarm bell rings.
        if self.standing.goals.is_empty()
            || self.attack.is_some()
            || game.tick < self.standing.since + REST
            || self.standing.goals.iter().any(|g| g.have < g.need)
        {
            return;
        }
        self.standing.rank += 1;
        self.standing.since = game.tick;
        let rung = &LADDER[self.standing.rank];
        credit(&mut game.towns[0].stock, rung.gift);
        if rung.name == "Graf" {
            for h in &mut self.houses {
                h.trust += 1;
            }
        }
        self.record(game, rung.tale, None, "ready");
        self.proclaim(game);
    }
}
