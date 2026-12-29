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
    pub(crate) fn stapel_frei(&self, b: &Bau) -> u16 {
        let platz = STAPEL.saturating_sub(b.lager[Stamm] + self.kommt(b.id, Stamm));
        platz.min(b.frei().saturating_sub(self.kommt_alles(b.id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{leute::Wirkung, welt::Stelle};

    #[test]
    fn die_letzte_luecke_im_lager_wird_genutzt() {
        let mut w = Welt::neu(2);
        let id = w.stelle_hin(Saege, [15., 20.], 0.);
        w.bau_mut(id).unwrap().lager[Bretter] = 2;
        for b in w.bauten.iter_mut().filter(|b| b.art.lager()) {
            b.lager[Stein] += b.frei() - 1;
        }
        let mut p = VecDeque::new();
        assert!(w.schaffe(&w.leute[0], Stelle::Bau(id), w.bau(id).unwrap().tuer(), Bretter, 2, None, &mut p));
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(_, Bretter, 1)))));
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(_, Bretter, 1)))));
    }

    #[test]
    fn der_karren_ueberfuellt_den_stapel_nicht() {
        let mut w = Welt::neu(2);
        let ort = [90., 90.];
        let id = w.stelle_hin(Holzfaeller, ort, 0.);
        let b = w.bau_mut(id).unwrap();
        b.revier = ort;
        b.lager[Stamm] = STAPEL - 1;
        w.lege_hin(ort, Stamm, 3);
        let d = w.dinge.last().unwrap();
        assert_eq!(w.holzplatz(d.ort).unwrap().id, id);
        let mut p = VecDeque::new();
        assert!(w.schaffe(&w.leute[0], Stelle::Ding(d.id), d.ort, Stamm, 3, Some(5), &mut p));
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(z), Stamm, 1)) if *z == id)), "{p:?}");
    }
}
