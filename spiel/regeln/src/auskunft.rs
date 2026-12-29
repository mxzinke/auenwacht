//! What the reference book asks. Nothing here moves the village; it reads the numbers the rules themselves work with.
use crate::bauen::{Rezept, WAFFENREZEPT, Weise};
pub use crate::fuhre::STAPEL;
use crate::leute::{ANGELN, BRECHEN, SCHUERFEN, SPALTEN};
use crate::markt::Gast;
use crate::werk::KORBVOLL;
use crate::wunsch::{REIHE, Rang};
use crate::{Art, Art::*, Ware, Ware::*};

impl Gast {
    pub const ALLE: [Gast; 4] = [Gast::Kraemer, Gast::Salzfuhrmann, Gast::Tuchhaendlerin, Gast::Kornhaendler];
}
impl Ware {
    /// Who has it on the wagon, or loads it for an order.
    pub fn haendler(self) -> impl Iterator<Item = Gast> {
        Gast::ALLE.into_iter().filter(move |g| g.bringt().iter().any(|x| x.0 == self))
    }
    /// Who buys it.
    pub fn kaeufer(self) -> impl Iterator<Item = Gast> {
        Gast::ALLE.into_iter().filter(move |g| g.will().contains(&self))
    }
    /// The places that make it.
    pub fn woher(self) -> impl Iterator<Item = Art> {
        Art::ALLE.into_iter().filter(move |a| a.arbeiten().iter().any(|r| r.2.iter().any(|x| x.0 == self)))
    }
    /// The places that use it up at their work.
    pub fn wohin(self) -> impl Iterator<Item = Art> {
        Art::ALLE.into_iter().filter(move |a| a.arbeiten().iter().any(|r| r.1.iter().any(|x| x.0 == self)))
    }
    /// The houses it is built into.
    pub fn verbaut_in(self) -> impl Iterator<Item = Art> {
        Art::ALLE.into_iter().filter(move |a| a.plan().preis.iter().any(|x| x.0 == self))
    }
}
impl Art {
    /// The rank from which there can be one. A closed wall may come earlier, after the first bad night.
    pub fn ab(self) -> Rang {
        if let Some(i) = Art::BURG.iter().position(|&a| a == self) {
            return Rang::ALLE[i + 1];
        }
        if let Some(i) = Art::VORHABEN.iter().position(|&a| a == self) {
            return match i {
                _ if i < crate::vorhaben::IM_HOFDORF => Rang::Hofdorf,
                _ if i < crate::vorhaben::IM_DORF => Rang::Dorf,
                _ => Rang::Marktflecken,
            };
        }
        if self == Stadtkirche {
            return Rang::Stadt;
        }
        let art = if matches!(self, Weinberg | Kelter) {
            Weide
        } else if self == Hopfengarten {
            Braukeller
        } else if self.wehr() {
            Mauer
        } else {
            self
        };
        let i = REIHE.iter().position(|&a| a == art).unwrap_or(0);
        Rang::ALLE.into_iter().find(|r| i < r.reicht()).unwrap_or(Rang::Weiler)
    }
    /// What is made here: seconds of one pair of hands, in, out. For what grows by itself or stands about there are no seconds.
    pub fn arbeiten(self) -> Vec<Rezept> {
        // The middle of a long and a short wait.
        const FANG: f32 = ANGELN[0] + ANGELN[1] / 2.;
        match self.plan().weise {
            Weise::Werk(d, e, a) if self == Schmiede => vec![(d, e, a), WAFFENREZEPT],
            Weise::Werk(d, e, a) if self == Braukeller => vec![(d, e, a), crate::bauen::HOPFENSUD],
            Weise::Keine if self == Kelter => vec![(0., &[], &[(Wein, 0)])],
            Weise::Keine if self == Hopfengarten => vec![(0., &[], &[(Hopfen, 0)])],
            Weise::Werk(d, e, a) => vec![(d, e, a)],
            Weise::Wald => vec![(0., &[], &[(Stamm, 1)]), (SPALTEN.0, &[(Stamm, 1)], &[(Brennholz, SPALTEN.1)])],
            Weise::Angeln => vec![(FANG, &[], &[(Fisch, KORBVOLL as u16)])],
            Weise::Bruch => vec![(BRECHEN, &[], &[(Stein, 1)])],
            Weise::Stollen => vec![(SCHUERFEN, &[], &[(Eisen, 1)]), (SCHUERFEN, &[], &[(Kohle, 1)])],
            Weise::Acker => vec![(0., &[], &[(Korn, 0)])],
            Weise::Weide => vec![(0., &[], &[(Wolle, crate::not::SCHUR)])],
            Weise::Keine if self == Wohnhaus => vec![(0., &[], &[(Kohl, crate::not::BEET)])],
            _ => vec![],
        }
    }
}
