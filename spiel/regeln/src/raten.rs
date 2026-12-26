//! What the steward goes by: how long things last, what the purse bears, what is on its way, and when the feast is.
use crate::fest::BEGINN;
use crate::not::{BISS, FOLGEN};
use crate::wunsch::Rang;
use crate::{Art, TAG, Ware, Ware::*, Welt};

impl Welt {
    /// Suppers left in stores and homes if everybody eats his fill and nothing comes in.
    pub fn essen_reicht(&self) -> f32 {
        let am_tag: u32 = self.haushalte.iter().map(|h| self.portion(h.id) as u32).sum();
        self.vorrat(crate::pegel::Fach::Essen) as f32 / am_tag.max(1) as f32
    }
    /// Nights the ovens burn on what is there, and no end of them while hardly anybody lights one.
    pub fn feuer_reicht(&self) -> f32 {
        let am_tag = self.heizbedarf() * self.haushalte.len() as f32;
        if self.heizbedarf() < 0.5 || am_tag <= 0. {
            return f32::INFINITY;
        }
        let da = |w| self.gezaehlt(w).iter().sum::<u32>() as f32;
        (da(Brennholz) + 3. * da(Kohle)) / am_tag
    }
    /// Is there an end to the firewood before there is one to the food?
    pub fn holz_vor_essen(&self) -> bool {
        self.feuer_reicht() < self.essen_reicht()
    }
    /// Whether what a dealer brings on that day finds everybody alive who wants for it now.
    pub fn kommt_rechtzeitig(&self, w: Ware, tag: u32) -> bool {
        let arg = |f: fn(&crate::Haushalt) -> f32| self.haushalte.iter().map(f).fold(0., f32::max);
        let frist = if w.essbar() {
            self.essen_reicht().floor() + FOLGEN[3] - arg(|h| h.hunger)
        } else if matches!(w, Brennholz | Kohle) {
            self.feuer_reicht() + (FOLGEN[3] - arg(|h| h.kalt)) / BISS[self.jahreszeit() as usize].max(0.1)
        } else {
            return true;
        };
        // They are on the square from the morning on, and by noon it is carried home.
        tag as f32 + 0.5 - (self.zeit / TAG as f64) as f32 <= frist
    }
    /// So many more of them the purse pays for, beside what is ordered from the same dealer already.
    pub fn bezahlbar(&self, w: Ware) -> u16 {
        let schon = self.bringt_wann(w).map_or(0, |x| self.bestellsumme(x.1));
        ((self.taler - schon).max(0) / self.bestellpreis(w).max(1)).min(u16::MAX as i32) as u16
    }
    /// Ordered, unloaded on the square, in somebody's arms, or in a rack that is not a tower's.
    pub fn waffen_unterwegs(&self) -> u16 {
        let liegt: u16 = self.dinge.iter().filter(|d| d.ware == Waffen).map(|d| d.menge).sum();
        let getragen: u16 = self.leute.iter().filter_map(|m| m.traegt).filter(|t| t.0 == Waffen).map(|t| t.1).sum();
        let regal: u16 = self.bauten.iter().filter(|b| b.art != Art::Wachturm).map(|b| b.lager[Waffen]).sum();
        self.bestellt[Waffen as usize] + liegt + getragen + regal
    }
    /// Spears nobody has seen to yet: every place on a tower wants one, the empty ones and the sites counted in,
    /// for the dealer only comes every few days.
    pub fn spiesse_fehlen(&self) -> u16 {
        let tuerme = self.bauten.iter().filter(|b| b.art == Art::Wachturm && !b.abriss);
        let soll: u16 = tuerme.map(|b| (b.art.plan().haende as u16).saturating_sub(b.lager[Waffen])).sum();
        soll.saturating_sub(self.waffen_unterwegs())
    }
    /// The rank everything is ready for. Free first, that is a day of its own: see `freie_stadt`.
    fn reif(&self) -> bool {
        let b = self.bedingungen();
        !b.is_empty() && b.iter().all(|b| b.ist >= b.soll)
    }
    pub(crate) fn rang_reif(&self) -> Option<Rang> {
        self.naechster_rang().filter(|r| (*r != Rang::Reichsstadt || self.geschichte.frei > 0) && self.reif())
    }
    /// Everything is ready for the next rank: hours until it is given, for the feast begins in the evening. As long as it stays so.
    pub fn rang_steht_an(&self) -> Option<f32> {
        if !self.reif() {
            return None;
        }
        let bis = (BEGINN - self.stunde()).rem_euclid(24.);
        let tag = self.tag() + (self.stunde() >= BEGINN) as u32;
        Some(bis + 24. * ERSTER_RANG.saturating_sub(tag) as f32)
    }
}
/// Nobody is raised in rank before the third evening.
pub(crate) const ERSTER_RANG: u32 = 2;
