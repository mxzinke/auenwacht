//! What the year still holds for this village: feasts and work that wait for their date. The bar at the top shows it.
use crate::Welt;
use crate::bauen::Art;
use crate::fest::Anlass;
use crate::kalender::{self, ERNTE, JAHRMARKT, KOHL, MAIMARKT, SAATSCHLUSS, SCHUR, WINTER, am};
use crate::kirche::REICHSTAG;
use crate::wunsch::Rang;

/// From so many people on a village keeps its feasts, as with the market before Christmas.
const FEIERT: usize = 16;
pub const MAITANZ: u32 = am(5, 1);
pub const JOHANNI: u32 = am(6, 24);
pub const ERNTEDANK: u32 = am(9, 29);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Termin {
    Fruehling,
    Maitanz,
    Maimarkt,
    Schur,
    Johanni,
    /// The last summer corn has to be in the ground.
    Saat,
    Reichstag,
    Ernte,
    Kohl,
    Erntedank,
    Jahrmarkt,
    Weihnachtsmarkt,
    Winter,
}
impl Termin {
    /// Its day of the year.
    pub fn im(self) -> u32 {
        match self {
            Termin::Fruehling => 0,
            Termin::Maitanz => MAITANZ,
            Termin::Maimarkt => MAIMARKT,
            Termin::Schur => SCHUR,
            Termin::Johanni => JOHANNI,
            Termin::Saat => SAATSCHLUSS,
            Termin::Reichstag => REICHSTAG,
            Termin::Ernte => ERNTE,
            Termin::Kohl => KOHL,
            Termin::Erntedank => ERNTEDANK,
            Termin::Jahrmarkt | Termin::Weihnachtsmarkt => JAHRMARKT,
            Termin::Winter => WINTER,
        }
    }
    pub fn fest(self) -> bool {
        use Termin::*;
        matches!(self, Maitanz | Johanni | Erntedank | Weihnachtsmarkt | Reichstag)
    }
}
impl Welt {
    pub(crate) fn feiert_mit(&self) -> bool {
        self.einwohner() >= FEIERT
    }
    /// What comes within a year, each with its day, the next one first. What is today still counts.
    pub fn termine(&self) -> Vec<(u32, Termin)> {
        use Termin::*;
        let hat = |a: Art| self.bauten.iter().any(|b| b.art == a && b.fertig());
        let kommt = |t: Termin| match t {
            Fruehling | Winter => true,
            Maitanz | Johanni | Erntedank | Weihnachtsmarkt => self.feiert_mit(),
            Maimarkt => hat(Art::Marktkreuz),
            Jahrmarkt => hat(Art::Marktplatz),
            Schur => hat(Art::Weide),
            Saat | Ernte => hat(Art::Acker),
            Kohl => hat(Art::Wohnhaus),
            Reichstag => self.rang >= Rang::Reichsstadt,
        };
        let alle = [Fruehling, Maitanz, Maimarkt, Schur, Johanni, Saat, Reichstag, Ernte, Kohl, Erntedank, Jahrmarkt, Weihnachtsmarkt, Winter];
        let mut v: Vec<(u32, Termin)> = alle.into_iter().filter(|&t| kommt(t)).map(|t| (kalender::naechster(self.tag(), t.im()), t)).collect();
        v.sort_by_key(|x| x.0);
        v
    }
    /// May tree, midsummer fire and harvest home are kept on their day, whoever lives there and whatever the lord has planned.
    /// Not where people go hungry: there nobody dances.
    pub(crate) fn termin_stunde(&mut self, h: u32) {
        let heute = [MAITANZ, JOHANNI, ERNTEDANK].contains(&self.im_jahr());
        if h == 8 && heute && self.feiert_mit() && self.feier.is_none() && !self.alarm() && self.haushalte.iter().all(|h| h.hunger() < 1.) {
            self.feste_feiern(Anlass::Kalender);
        }
    }
}
