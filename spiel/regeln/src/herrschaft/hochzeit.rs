//! A marriage joins two houses once. The existing marriage register survives succession and rebuilding.
use super::{Seite, rotte::Truppenart, wesen::Person};
use crate::{
    Ware, Welt,
    bauen::Nein,
    leute::Wer,
    orte::{NIEMAND, SPIELER},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mitgift {
    Taler,
    Truppen,
    Land,
}
impl Mitgift {
    pub fn ansehen(self) -> i32 {
        match self {
            Self::Taler => 1,
            Self::Truppen => 2,
            Self::Land => 4,
        }
    }
    pub fn menge(self) -> u16 {
        match self {
            Self::Taler => 30,
            Self::Truppen => 4,
            Self::Land => 1,
        }
    }
}
impl Welt {
    pub fn hochzeiten_frei(&self) -> usize {
        (2 + self.bauten[0].stufe as usize).saturating_sub(self.herrschaften.ehen.len())
    }
    pub fn hochzeitskind(&self) -> Person {
        let i = self.herrschaften.ehen.len();
        let wer = if i % 2 == 0 { Wer::Frau } else { Wer::Mann };
        let name = ["Adelheid", "Konrad", "Hedwig", "Friedrich"][i % 4];
        Person { wer, name: name.into(), gesicht: (self.saat.wrapping_add(i as u64) % crate::leute::koepfe(wer) as u64) as u8, alter: 22, vergeben: None }
    }
    // A house with only its seat can settle a free border tract on the couple. No hamlet, camp or pending purchase changes hands.
    pub fn hochzeitsland(&self, nr: u8) -> Option<usize> {
        let h = self.herrschaft(nr)?;
        let sitz = self.land.gebiet(h.platz.mitte());
        h.gebiete.iter().copied().find(|&g| g != sitz && self.land.besitzer(g) == SPIELER + 1 + nr).or_else(|| {
            self.land
                .angrenzend(sitz)
                .into_iter()
                .filter(|&g| {
                    let x = &self.land.gebiete[g];
                    self.land.besitzer(g) == NIEMAND
                        && x.kauf.is_none()
                        && x.lager.is_none()
                        && x.preis > 0
                        && !self.bebaut(g)
                        && !self.land.orte.weiler.iter().any(|w| w.gebiet == g)
                })
                .min_by_key(|&g| self.land.gebiete[g].preis)
        })
    }
    pub fn hochzeit_fehlt(&self, nr: u8, was: Mitgift) -> Option<String> {
        let Some(h) = self.herrschaft(nr).filter(|h| !h.besiegt && h.vogtei.is_none() && !self.feindlich(nr)) else {
            return Some("Ihr braucht ein freies Haus, mit dem ihr in Frieden lebt.".into());
        };
        if self.herrschaften.ehen.contains(&nr) {
            return Some("Eure Häuser sind schon verwandt.".into());
        }
        if self.hochzeiten_frei() == 0 {
            return Some("Baue die Burg weiter aus, damit du wieder eine Hochzeit frei hast.".into());
        }
        let gunst = self.gunst_von(nr, Seite::Wir);
        if gunst < was.ansehen() as f32 {
            let fehlt = ((was.ansehen() as f32 - gunst) * 10.).ceil() as i32;
            let zahl = if fehlt % 10 == 0 { (fehlt / 10).to_string() } else { format!("{},{}", fehlt / 10, fehlt % 10) };
            return Some(format!("Dir fehlen noch {zahl} Ansehen."));
        }
        match was {
            Mitgift::Taler if h.buch.taler < was.menge() as f32 => Some("In ihrer Truhe liegen noch keine 30 Taler.".into()),
            Mitgift::Land if self.hochzeitsland(nr).is_none() => Some("Sie haben kein Land, das sie dem Paar geben können.".into()),
            _ => None,
        }
    }
    pub(crate) fn hochzeit(&mut self, nr: u8, was: Mitgift) -> Result<(), Nein> {
        if self.hochzeit_fehlt(nr, was).is_some() {
            return Err(Nein::Gesperrt);
        }
        let n = was.menge();
        match was {
            Mitgift::Land => {
                let g = self.hochzeitsland(nr).ok_or(Nein::Gesperrt)?;
                self.friedlicher_erwerb(g);
            }
            Mitgift::Truppen => {
                // Two households come with their spears. They can be dismissed like any other company.
                let start = self.leute.len();
                for _ in 0..n / 2 {
                    self.familie(2, None, None);
                }
                let ids = self.leute[start..].iter().map(|m| m.id).collect();
                self.bauten[0].einlagern(Ware::Waffen, n);
                self.mache(Ware::Waffen, n);
                self.rotte_bilden(Truppenart::Spiess, ids, vec![], vec![]);
            }
            Mitgift::Taler => {}
        }
        self.heiraten(Seite::Herr(nr), Seite::Wir, if was == Mitgift::Taler { n as i32 } else { 0 });
        Ok(())
    }
}
