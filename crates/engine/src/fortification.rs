//! An existing stretch can receive an opening without dismantling its
//! neighbours. An assault gives the defenders no time for instant repairs.
use crate::{Game, rules::*, terrain::*, town::Wall};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Work {
    Mend,
    Stone,
    Gate,
    Iron,
}

pub(crate) const IRON_GAIN: u32 = 100;

impl Work {
    pub fn price(self, kind: Fort) -> Goods {
        match self {
            Self::Mend => match kind {
                Fort::Timber => [1, 0, 0, 0, 0, 0, 0],
                Fort::Stone => [0, 1, 0, 0, 0, 0, 0],
                Fort::Gate => [1, 1, 0, 0, 0, 0, 0],
            },
            Self::Stone => Fort::Stone.price(2.),
            Self::Gate => Fort::Gate.price(2.),
            Self::Iron => [0, 0, 0, 0, 0, 2, 0],
        }
    }
}

impl Wall {
    pub fn max_hp(&self) -> u32 {
        self.kind.hp() + if self.iron { IRON_GAIN } else { 0 }
    }

    fn price_for(&self, work: Work) -> Result<Goods, String> {
        let allowed = match work {
            Work::Mend => self.hp < self.max_hp(),
            Work::Stone => self.kind == Fort::Timber,
            Work::Gate => {
                self.kind != Fort::Gate && (1.4..=4.5).contains(&distance(self.a, self.b))
            }
            Work::Iron => self.kind == Fort::Gate && !self.iron,
        };
        if !allowed {
            return Err("Dieser Abschnitt braucht einen anderen Ausbau.".into());
        }
        let price = work.price(self.kind);
        Ok(price)
    }
}

impl Game {
    pub(crate) fn rework(&mut self, side: usize, id: u32, work: Work) -> Result<(), String> {
        let t = &mut self.towns[side];
        let index = t
            .walls
            .iter()
            .position(|w| w.id == id)
            .ok_or("Das ist keine Eurer Mauern.")?;
        let w = &t.walls[index];
        let price = w.price_for(work)?;
        if self.tick < w.quiet_after
            || self
                .squads
                .iter()
                .any(|u| u.side != side && u.hp > 0 && segment_dist(u.at, w.a, w.b) < 2.5)
        {
            return Err("Die Handwerker warten, bis der Kampf an der Mauer ruht.".into());
        }
        if work == Work::Iron && !t.has(Kind::Smithy) {
            return Err("Der Schmied muss erst seine Esse anfachen.".into());
        }
        t.pay(price)?;
        let w = &mut t.walls[index];
        let note = match work {
            Work::Mend => "Der Abschnitt ist wieder heil.",
            Work::Stone => {
                w.kind = Fort::Stone;
                "Anstelle der Pfähle steht nun Stein."
            }
            Work::Gate => {
                w.kind = Fort::Gate;
                "Das neue Tor steht Euren Leuten offen."
            }
            Work::Iron => {
                w.iron = true;
                "Das Fallgitter verstärkt das Tor."
            }
        };
        w.hp = w.max_hp();
        self.note(side, note, "build");
        Ok(())
    }
}
