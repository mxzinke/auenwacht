//! Deliveries to a particular house. Only what has left our stores counts, at most one load a day.
//! The goods a house sells us are never eligible, even if an old order asks us for them.
use super::{Seite, Tat, vertrag::Angebot};
use crate::{Ware, Welt, bauen::Nein, orte::SPIELER};
use serde::{Deserialize, Serialize};

pub const LAST: u16 = 4;
pub const TAGE: u8 = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handel {
    Verkaufen,
    Schenken,
    Sperren,
    Oeffnen,
    Fuegen,
}
#[derive(Clone, Copy, Debug, Default, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Bindung {
    pub tage: u8,
    pub zuletzt: Option<u32>,
    pub gesperrt: bool,
    pub freiwillig: bool,
}
impl Welt {
    pub fn bindung_an_uns(&self, nr: u8) -> Bindung {
        let mut b = self.herrschaften.handel.get(nr as usize).copied().unwrap_or_default();
        if let Some(tag) = b.zuletzt {
            let pause = self.tag().saturating_sub(tag).saturating_sub(2);
            b.tage = b.tage.saturating_sub(pause.min(TAGE as u32) as u8);
        }
        b
    }
    fn bindung_mut(&mut self, nr: u8) -> &mut Bindung {
        let v = &mut self.herrschaften.handel;
        if v.len() <= nr as usize {
            v.resize(nr as usize + 1, Default::default());
        }
        &mut v[nr as usize]
    }
    pub(super) fn handelsgut_geliefert(&mut self, nr: u8, w: Ware, n: u16) {
        let Some(h) = self.herrschaft(nr) else { return };
        let b = self.bindung_an_uns(nr);
        if h.vogtei.is_some() || w == h.wesen.ueberfluss || n < LAST || b.gesperrt || b.zuletzt == Some(self.tag()) {
            return;
        }
        *self.bindung_mut(nr) = Bindung { tage: (b.tage + 1).min(TAGE), zuletzt: Some(self.tag()), ..b };
    }
    pub fn lieferbar(&self, w: Ware) -> u32 {
        self.bauten.iter().filter(|b| b.art.lager() && b.fertig()).map(|b| self.uebrig(b, w) as u32).sum()
    }
    pub fn handel_fehlt(&self, nr: u8, was: Handel) -> Option<String> {
        let Some(h) = self.herrschaft(nr).filter(|h| !h.besiegt && h.vogtei.is_none()) else { return Some("Das Haus ist nicht mehr frei.".into()) };
        let b = self.bindung_an_uns(nr);
        let w = h.wesen.mangel;
        if b.gesperrt != (was == Handel::Oeffnen) {
            return Some("Der Handel ist gesperrt.".into());
        }
        if matches!(was, Handel::Oeffnen | Handel::Sperren) {
            return None;
        }
        if self.feindlich(nr) {
            return Some("Schließe zuerst Frieden.".into());
        }
        if was == Handel::Fuegen {
            let er = Seite::Herr(nr);
            if b.tage < TAGE {
                return Some(format!("Liefere an {TAGE} Tagen Waren."));
            }
            if h.gebiete.is_empty() || h.gebiete.iter().any(|&g| self.land.besitzer(g) != SPIELER + 1 + nr) {
                return Some("Sie haben kein eigenes Land mehr.".into());
            }
            if self.herrschaften.zuege.iter().any(|z| z.im_gang() && (z.von == er || z.gegen == er)) || self.herrschaften.forderung.is_some_and(|f| f.nr == nr) {
                return Some("Warte, bis ihre Waffen wieder ruhen.".into());
            }
            return None;
        }
        if b.zuletzt == Some(self.tag()) {
            return Some("Heute haben sie schon eine Lieferung bekommen.".into());
        }
        if w == h.wesen.ueberfluss {
            return Some("Davon haben sie selbst genug.".into());
        }
        let da = self.lieferbar(w);
        if da < LAST as u32 {
            return Some(format!("Im Lager fehlen noch {} {}.", LAST as u32 - da, w.name()));
        }
        if was == Handel::Verkaufen && h.buch.taler < (LAST as i32 * w.wert()) as f32 {
            return Some("Sie können die Lieferung nicht bezahlen.".into());
        }
        None
    }
    pub(crate) fn nachbarhandel(&mut self, nr: u8, was: Handel) -> Result<(), Nein> {
        if self.handel_fehlt(nr, was).is_some() {
            return Err(Nein::Gesperrt);
        }
        let b = self.bindung_an_uns(nr);
        let w = self.herrschaften.liste[nr as usize].wesen.mangel;
        match was {
            Handel::Verkaufen | Handel::Schenken => {
                let preis = if was == Handel::Verkaufen { w.wert() * LAST as i32 } else { 0 };
                self.nimm_irgendwo(w, LAST);
                self.gilt(Seite::Wir, Seite::Herr(nr), Angebot::Handel(w, LAST, preis), true);
                if preis == 0 {
                    self.tat_merken(nr, Seite::Wir, Tat::Geschenk, 0.5);
                }
            }
            Handel::Sperren => {
                self.bindung_mut(nr).gesperrt = true;
                self.tat_merken(nr, Seite::Wir, Tat::Drohung, 1. + b.tage as f32 * 0.5);
            }
            Handel::Oeffnen => self.bindung_mut(nr).gesperrt = false,
            Handel::Fuegen => {
                *self.bindung_mut(nr) = Bindung { freiwillig: true, ..Default::default() };
                self.vogtei_gruenden(nr);
            }
        }
        Ok(())
    }
    pub(super) fn handel_tag(&mut self, nr: u8) {
        let b = self.bindung_an_uns(nr);
        if b.gesperrt && b.tage > 0 && self.herrschaften.liste[nr as usize].vogtei.is_none() {
            // Buying substitutes elsewhere costs more for as long as they still rely on our deliveries.
            self.kasse_von(Seite::Herr(nr), -(b.tage as i32));
        }
    }
}
