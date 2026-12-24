//! A heavy load goes from the clearing to the yard, then to the store.
use crate::{
    Art::*,
    Bau, Ort, Ware,
    Ware::*,
    Welt, abstand,
    bauen::{Betrieb, REVIER},
};

const STAPEL: u16 = 7;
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
    pub(crate) fn stapel_platz(&self, b: &Bau) -> bool {
        let unterwegs = self.kommt(b.id, Stamm);
        b.lager[Stamm] + unterwegs < STAPEL && b.frei() > unterwegs
    }
}
