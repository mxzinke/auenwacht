//! A hamlet watches the village over several mornings. A celebration counts only once it has actually begun.
use super::Seite;
use crate::{Welt, welt::Was};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Anschluss {
    pub tage: Vec<u8>,
    zuletzt: Option<u32>,
}
#[derive(Clone, Copy, Debug, Hash)]
pub struct Aussicht {
    pub tage: u8,
    pub ziel: u8,
    pub taler: i32,
    pub beliebt: bool,
    pub wohlhabend: bool,
    pub gefeiert: bool,
    pub sicher: bool,
}
impl Aussicht {
    pub fn waechst(self) -> bool {
        self.beliebt && self.wohlhabend && self.gefeiert && self.sicher
    }
}
impl Welt {
    pub(super) fn friedlicher_erwerb(&mut self, g: usize) {
        self.land.gebiete[g].kenntnis = crate::orte::Kenntnis::Erkundet;
        self.gebiet_geht(g, Seite::Wir);
    }
    pub fn weiler_aussicht(&self, k: usize) -> Option<Aussicht> {
        if !self.weiler_frei(k) {
            return None;
        }
        let taler = 60 + 10 * k as i32;
        Some(Aussicht {
            tage: self.herrschaften.anschluss.tage.get(k).copied().unwrap_or(0),
            ziel: 4 + (k as u8).min(3),
            taler,
            beliebt: self.beliebtheit() >= 70.,
            wohlhabend: self.taler >= taler,
            gefeiert: self.geschichte.feste > 0 && self.tag().saturating_sub(self.geschichte.letztes_fest) <= 7,
            sicher: !self.herrschaften.zuege.iter().any(|z| z.weiler == Some(k as u8) && z.im_gang()),
        })
    }
    pub(super) fn anschluss_tag(&mut self) {
        let tag = self.tag();
        let an = &mut self.herrschaften.anschluss;
        if an.zuletzt == Some(tag) || self.land.orte.weiler.is_empty() {
            return;
        }
        an.zuletzt = Some(tag);
        an.tage.resize(self.land.orte.weiler.len(), 0);
        for k in 0..self.land.orte.weiler.len() {
            let Some(a) = self.weiler_aussicht(k) else {
                self.herrschaften.anschluss.tage[k] = 0;
                continue;
            };
            let tage = if a.waechst() { a.tage.saturating_add(1) } else { a.tage.saturating_sub(1) };
            if tage < a.ziel {
                self.herrschaften.anschluss.tage[k] = tage;
                continue;
            }
            let w = &self.land.orte.weiler[k];
            let (g, name, ort) = (w.gebiet, w.name.clone(), w.platz.ort);
            self.herrschaften.anschluss.tage[k] = 0;
            self.friedlicher_erwerb(g);
            self.melde(Was::Weiler(name, true), ort);
        }
    }
}
