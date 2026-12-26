//! A heavy load goes from the clearing to the yard, then to the store.
use crate::{
    Art::*,
    Bau, Ort, Ware,
    Ware::*,
    Welt, abstand,
    bauen::{Betrieb, REVIER},
    leute::{Mensch, Tun},
    welt::Stelle,
};
use std::collections::VecDeque;

pub const STAPEL: u16 = 7;
const WEIT: f32 = 42.;
impl Bau {
    pub(crate) fn stapel_voll(&self) -> bool {
        match self.art {
            Steinbruch => self.lager[Stein] >= STAPEL,
            Holzfaeller => self.lager[Stamm] >= STAPEL,
            _ => false,
        }
    }
}
impl Welt {
    /// One hand on the approach at a time. Leave a growing stack for the cart.
    pub(crate) fn handlast(&self, b: &Bau, w: Ware, frei: u16) -> bool {
        if !matches!((b.art, w), (Steinbruch, Stein) | (Holzfaeller, Stamm)) || b.abriss {
            return true;
        }
        if frei != b.lager[w] {
            return false;
        }
        if frei == 1 && b.ruhe > 100. {
            return true;
        }
        !self.bauten.iter().any(|k| matches!(k.art, Karrenschuppen | Ochsenstall) && k.fertig() && k.betrieb != Betrieb::Steht && self.haende(k.id) > 0)
    }
    /// A short detour to the nearest store needs no intermediate stack.
    pub(crate) fn holzplatz(&self, ort: Ort) -> Option<&Bau> {
        let nah = self.bauten.iter().filter(|b| b.fertig() && b.art.lager()).any(|b| abstand(b.ort, ort) <= 2. * REVIER);
        if nah {
            return None;
        }
        self.bauten
            .iter()
            .filter(|b| b.art == Holzfaeller && b.fertig() && b.betrieb != Betrieb::Steht && abstand(ort, b.revier) < REVIER + 3.)
            .min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort)))
    }
    /// Farther from every hut and store than a woodcutter should walk with a trunk on the shoulder.
    pub(crate) fn weit_im_wald(&self, ort: Ort) -> bool {
        self.bauten.iter().all(|b| !(b.fertig() && (b.art == Holzfaeller || b.art.lager())) || abstand(b.ort, ort) > WEIT)
    }
    /// Is there anybody without a trade who could carry?
    pub(crate) fn ruecker(&self, ausser: u32) -> bool {
        self.dorf().filter(|m| m.id != ausser && m.tauglich() && m.arbeit.is_none()).count() >= 4
    }
    /// Trunks from a far wood, while the village is short of them. No cart goes that far for a single one.
    pub(crate) fn holzruecken(&self, m: &Mensch, last: u16, p: &mut VecDeque<Tun>) -> bool {
        if self.bestand(Stamm) >= self.ziel(Stamm) {
            return false;
        }
        let da = |d: &&crate::Ding| d.ware == Stamm && d.menge >= d.verplant + if last > Stamm.last() { 2 * Stamm.last() } else { 1 } && self.weit_im_wald(d.ort);
        let Some(d) = self.dinge.iter().filter(da).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort))) else { return false };
        self.schaffe(m, Stelle::Ding(d.id), d.ort, Stamm, d.menge - d.verplant, Some(last), p)
    }
    pub(crate) fn stapel_platz(&self, b: &Bau) -> bool {
        let unterwegs = self.kommt(b.id, Stamm);
        b.lager[Stamm] + unterwegs < STAPEL && b.frei() > unterwegs
    }
}
