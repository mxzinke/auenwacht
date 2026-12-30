//! The chapel belongs to the village. Whoever mourns pays one visit a day.
use crate::bauen::Nein;
use crate::leute::{Fuhre, Haltung, Mensch, Plan, Tun, Wirkung};
use crate::{Art, Art::Kapelle, Ort, Welt};

impl Welt {
    pub fn versetzbare_kapelle(&self) -> Option<u32> {
        self.bauten.iter().find(|b| b.art == Kapelle && b.fertig() && b.brand() <= 0. && !self.wird_abgerissen(b.id)).map(|b| b.id)
    }

    /// The same preview serves for a new site and for moving the one existing chapel.
    pub fn platz_in_der_hand(&self, art: Art, ort: Ort, dreh: f32) -> bool {
        if art == Kapelle && self.versetzbare_kapelle().is_some() { self.grund_passt(art, ort, dreh).is_ok() } else { self.pruefe(art, ort, dreh).is_ok() }
    }

    pub(crate) fn kapelle_versetzen(&mut self, ort: Ort, dreh: f32) -> Result<(), Nein> {
        let id = self.versetzbare_kapelle().ok_or(Nein::Gesperrt)?;
        self.grund_passt(Kapelle, ort, dreh)?;
        // Salvage stays at the old door. The new site needs hands and supplies as usual.
        self.grube_raeumen(id);
        let neu = self.setze(Kapelle, ort, dreh, None, false);
        self.ausweichen(neu);
        Ok(())
    }

    pub(crate) fn zur_kapelle(&self, m: &mut Mensch, stunde: f32, p: &mut Plan) -> bool {
        // Stagger the visit so a family does not all stand on the same step.
        let andacht = self.andacht() && m.wer != crate::Wer::Kind && !self.ist_wache(m);
        let trauer = (9. + (m.id % 7) as f32 * 0.6..17.).contains(&stunde) && self.haushalt(m.haushalt).is_some_and(|h| h.trauer() > 0.);
        if !(andacht || trauer) || m.kapellentag == self.tag() + 1 || m.fuhre != Fuhre::Hand || self.alarm() {
            return false;
        }
        let Some(b) = self.bauten.iter().find(|b| b.art == Kapelle && b.fertig() && b.brand() <= 0.) else { return false };
        m.kapellentag = self.tag() + 1;
        let ort = if andacht { self.im_freien(b.tuer(), 1.) } else { b.tuer() };
        p.extend([Tun::Geh(ort), Tun::Schau(b.ort), Tun::Tu(if andacht { Haltung::Stehen } else { Haltung::Trauern }, 24., Wirkung::Kapellenbesuch(b.id))]);
        true
    }
}
