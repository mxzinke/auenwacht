//! What they make of it. Once a day a lord weighs what there is, in thalers: what it would bring, how likely it is, what it could cost
//! and what stands against it. No dice: whoever looks at their books, their traits and their memory can tell what comes next.
use super::rotte::{Macht, Truppenart, aussicht};
use super::wesen::{Kriegsart, Trachten};
use super::zug::Tageszeit;
use super::{Herrschaft, Seite, zug::Beutewunsch};
use crate::Welt;
use crate::bauen::Art::Wachturm;

/// Before that day nobody has heard of us, and nobody comes for less than so many of them.
pub const SCHONZEIT: u32 = 3;
const WENIGSTENS: u16 = 2;
/// What a man is worth to his lord, and what one of them carries home, in thalers.
const MANN: f32 = 22.;
const LAST: f32 = 14.;
/// The part of what we have that can be found in a night.
const GREIFBAR: f32 = 0.25;

/// Something a lord could do, and what he thinks of it. Above nought he does it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Erwaegung {
    pub gegen: Seite,
    pub koepfe: u16,
    pub tageszeit: Tageszeit,
    pub wunsch: Beutewunsch,
    pub aussicht: f32,
    pub wert: f32,
}
impl Herrschaft {
    /// 0 to 1.5: how much they lack what one has to eat, to burn and to pay with.
    pub fn not(&self) -> f32 {
        let b = &self.buch;
        ((6. - b.vorrat_tage()).max(0.) / 6. + (b.hunger as f32 * 0.2).min(0.6) + (b.taler < 15.) as u8 as f32 * 0.2).min(1.5)
    }
    /// How they go about it.
    pub(super) fn art_zu_kommen(&self) -> (Tageszeit, f32) {
        match self.wesen.kriegsart {
            // Out again before anybody has found his boots.
            Kriegsart::Viehdieb => (Tageszeit::Nacht, 0.35),
            Kriegsart::Belagerer => (Tageszeit::Morgen, 0.),
            Kriegsart::Droher => (Tageszeit::Abend, 0.15),
        }
    }
}
impl Welt {
    /// What stands against somebody who comes to us: spears, forks, towers and the wall.
    pub fn unsere_wehr(&self) -> (f32, f32) {
        let wachen = self.dorf().filter(|m| m.tauglich() && (self.ist_wache(m) || m.waffe)).count() as f32;
        let tuerme = self.bauten.iter().filter(|b| b.art == Wachturm && b.fertig()).count() as f32;
        let gabeln = (self.dorf().filter(|m| m.tauglich() && m.id != 0 && m.wer != crate::leute::Wer::Kind).count() as f32 * 0.25).min(4.) * 0.45;
        (wachen + gabeln, 1. + 0.1 * tuerme.min(4.) + 0.35 * self.ring.zu as u8 as f32 + 0.08 * self.bauten[0].stufe as f32)
    }
    /// Whether he would come to us, and what he expects from it.
    pub fn erwaegt(&self, nr: u8) -> Option<Erwaegung> {
        let h = self.herrschaft(nr)?;
        let koepfe = h.buch.heer().min(if self.tag() < 2 * crate::JAHRESZEIT { 4 } else { 40 });
        if koepfe < WENIGSTENS {
            return None;
        }
        let (tageszeit, heimlich) = h.art_zu_kommen();
        let (wehr, lage) = self.unsere_wehr();
        let sie = Macht { koepfe: koepfe as f32, kraft: 1.05, lage: if tageszeit == Tageszeit::Nacht { 1.2 } else { 1. } };
        let feld = aussicht(sie, Macht { koepfe: wehr, kraft: 1., lage });
        let p = heimlich + (1. - heimlich) * feld;
        let gunst = self.gunst_von(nr, Seite::Wir);
        let beute = (self.verlockung() * GREIFBAR).min(koepfe as f32 * LAST) * (1. + 0.8 * h.not());
        // Who has been robbed the other day has hidden what is left and sleeps with one eye open.
        let ruhig = if self.geschichte.ueberfaelle > 0 { ((self.tag() - self.geschichte.letzter_ueberfall) as f32 / 8.).min(1.) } else { 1. };
        let beute = beute * (0.4 + 0.6 * ruhig);
        let mut hemmt = 10.
            + 7. * gunst.max(0.)
            + match h.wesen.ziel {
                // Only for bread, or because of something he cannot forgive.
                Trachten::Ruhe => 30.,
                Trachten::Ansehen => 14.,
                Trachten::Land => 0.,
                Trachten::Taler => -3.,
            }
            - 8. * h.wesen.wagemut;
        hemmt += self.herrschaften.bindung(Seite::Herr(nr), Seite::Wir) * 60. * h.wesen.wort;
        let wert = p * beute + p * 6. * (-gunst).max(0.) - (1. - p) * koepfe as f32 * MANN * (1.4 - 0.8 * h.wesen.wagemut) - hemmt;
        let wunsch = if h.buch.vorrat_tage() < 6. { Beutewunsch::Vorraete } else { Beutewunsch::Alles };
        Some(Erwaegung { gegen: Seite::Wir, koepfe, tageszeit, wunsch, aussicht: feld, wert })
    }
    /// Once a day, after the books. One trouble at a time: while somebody is on his way to us nobody else gets ready.
    pub(super) fn sinnen(&mut self, nr: u8) {
        let tag = self.tag();
        let Some(h) = self.herrschaft(nr).filter(|h| h.vogtei.is_none() && !h.besiegt) else { return };
        let ich = Seite::Herr(nr);
        let beschaeftigt = self.herrschaften.zuege.iter().any(|z| z.im_gang() && (z.von == ich || z.gegen == ich));
        if self.herrschaften.friedlich || tag < SCHONZEIT.max(h.naechste_tat) || beschaeftigt || h.buch.fort > 0 {
            return;
        }
        let zu_uns = self.fehde().is_none() && !self.herrschaften.zuege.iter().any(|z| z.im_gang() && z.von != Seite::Wir && z.gegen == Seite::Wir);
        let wir = self.erwaegt(nr).filter(|_| zu_uns);
        // And how does it look with the others? The best of it is done, if any of it is good.
        let andere = (0..self.herrschaften.liste.len() as u8).filter_map(|n| self.erwaegt_gegen(nr, n));
        let Some(e) = wir.into_iter().chain(andere).filter(|e| e.wert > 0.).max_by(|a, b| a.wert.total_cmp(&b.wert)) else {
            // As long as we live in tents nobody asks us for help, for we have none to give.
            if !self.lagerplatz() {
                self.weiler_sinnen(nr);
            }
            return;
        };
        match e.gegen {
            Seite::Wir => self.ruesten(nr, e),
            Seite::Herr(n) => self.ruesten_gegen(nr, n, e),
        }
    }
    /// How many of the people of a lord stand where he is, by kind. For the map.
    pub fn herrenheer(&self, nr: u8) -> Vec<(Truppenart, u16)> {
        let Some(h) = self.herrschaft(nr) else { return vec![] };
        let (n, bogen) = (h.buch.heer(), if h.buch.heer() >= 6 { h.buch.heer() / 3 } else { 0 });
        [(Truppenart::Spiess, n - bogen), (Truppenart::Bogen, bogen)].into_iter().filter(|x| x.1 > 0).collect()
    }
}
