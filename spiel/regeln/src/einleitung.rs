//! The first evening and the first roof, and one word about winter in autumn: eight things a new lord learns, each in one
//! short sentence. There is room for more, see `Lehren::fertig`. None of them holds
//! anything up: whoever plays on has learned it, and whoever clicks it away as well.
use crate::bauen::Art::*;
use crate::leute::{Tun, Wirkung};
use crate::{Welt, welt::BEGINN};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lehre {
    /// Light the fire: a click does something.
    Feuer,
    /// A forester's hut, and how the trunks get there.
    Forst,
    /// Somebody takes the axe by himself.
    Posten,
    /// The first house.
    Haus,
    /// The working day ends.
    Abend,
    /// Supper comes off the cart.
    Vorrat,
    /// In so many days it snows. Said once, on the first morning of autumn, long after all the others.
    Winter,
    /// Smoke from a chimney: from now on the steward only gives advice.
    Einzug,
}
impl Lehre {
    pub const ALLE: [Lehre; 8] = [Lehre::Feuer, Lehre::Forst, Lehre::Posten, Lehre::Haus, Lehre::Abend, Lehre::Vorrat, Lehre::Winter, Lehre::Einzug];
}
/// If nobody lights it, one of them does it himself, seconds after the start.
const VON_ALLEIN: f64 = 60.;
/// So long a lesson that only tells something stays.
const LESEZEIT: f64 = 25.;

/// Which of them are learned, and since when the present one is there.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Lehren {
    /// One bit each, with room for more of them.
    fertig: u16,
    dran: Option<(Lehre, f64)>,
}
impl Lehren {
    fn kann(&self, l: Lehre) -> bool {
        self.fertig >> l as u8 & 1 == 1
    }
    fn gelernt(&mut self, l: Lehre) {
        self.fertig |= 1 << l as u8;
        if self.dran.is_some_and(|d| d.0 == l) {
            self.dran = None;
        }
    }
}
impl Welt {
    /// What the steward is teaching right now.
    pub fn lehre(&self) -> Option<Lehre> {
        self.gruendung.as_ref()?.lehren.dran.map(|d| d.0)
    }
    /// How many are learned, of eight.
    pub fn gelernt(&self) -> usize {
        self.gruendung.as_ref().map_or(Lehre::ALLE.len(), |g| Lehre::ALLE.into_iter().filter(|&l| g.lehren.kann(l)).count())
    }
    /// One lesson less, or all of them.
    pub(crate) fn lehre_weiter(&mut self, alle: bool) -> bool {
        let Some(g) = &mut self.gruendung else { return false };
        let Some((l, _)) = g.lehren.dran else { return false };
        g.lehren.gelernt(l);
        if alle {
            (g.lehren.fertig, g.lehren.dran) = (u16::MAX, None);
        }
        if l == Lehre::Feuer || alle {
            self.anzuenden();
        }
        true
    }
    /// Once a second: what has happened is learned, and the next thing gets its turn.
    pub(crate) fn einleitung_sekunde(&mut self) {
        let Some(g) = &self.gruendung else { return };
        if Lehre::ALLE.into_iter().all(|l| g.lehren.kann(l)) && g.angezuendet {
            return;
        }
        let (h, tag, jahreszeit, zeit) = (self.stunde(), self.tag(), self.jahreszeit(), self.zeit);
        if !g.angezuendet && (self.her(BEGINN) > VON_ALLEIN || self.nacht()) {
            self.anzuenden();
        }
        let Some(g) = &self.gruendung else { return };
        let da = |a| self.bauten.iter().any(|b| b.art == a);
        let trug = self.leute.iter().any(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(_)))));
        let seit = |l: Lehre| g.lehren.dran.filter(|d| d.0 == l).map_or(0., |d| self.her(d.1));
        // Learned by what stands in the village, however it came about.
        let gelernt = |l: Lehre| match l {
            Lehre::Feuer => g.angezuendet,
            Lehre::Forst => self.hat(Forsthuette) || da(Forsthuette) && trug && seit(l) > LESEZEIT,
            Lehre::Posten => self.hat(Saege) || seit(l) > LESEZEIT,
            Lehre::Haus => da(Wohnhaus),
            Lehre::Abend => tag > 0 || h >= 20.,
            Lehre::Vorrat => tag > 0,
            Lehre::Winter => jahreszeit > 2 || seit(l) > LESEZEIT,
            Lehre::Einzug => seit(l) > LESEZEIT,
        };
        // What the hour brings goes before what still has to be built.
        let kommt = |l: Lehre| match l {
            Lehre::Feuer | Lehre::Forst => true,
            Lehre::Posten => self.bauten.iter().any(|b| b.art == Holzfaeller && self.haende(b.id) > 0),
            Lehre::Haus => self.hat(Forsthuette),
            Lehre::Abend => h >= 18.,
            Lehre::Vorrat => h >= 20.,
            Lehre::Winter => jahreszeit == 2 && (6. ..12.).contains(&h),
            Lehre::Einzug => self.haushalte.iter().any(|h| h.haus.is_some()),
        };
        const VORRANG: [Lehre; 8] = [Lehre::Feuer, Lehre::Abend, Lehre::Vorrat, Lehre::Winter, Lehre::Einzug, Lehre::Posten, Lehre::Forst, Lehre::Haus];
        let neu: Vec<Lehre> = Lehre::ALLE.into_iter().filter(|&l| !g.lehren.kann(l) && gelernt(l)).collect();
        let dran = VORRANG.into_iter().find(|&l| !g.lehren.kann(l) && !neu.contains(&l) && kommt(l));
        let g = self.gruendung.as_mut().unwrap();
        neu.into_iter().for_each(|l| g.lehren.gelernt(l));
        if g.lehren.dran.map(|d| d.0) != dran {
            g.lehren.dran = dran.map(|l| (l, zeit));
        }
    }
}
