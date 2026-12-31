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
            Steinbruch => self.lager()[Stein] >= STAPEL,
            Holzfaeller => self.lager()[Stamm] >= STAPEL,
            _ => false,
        }
    }
}
impl Welt {
    /// One hand on the approach at a time. Leave a growing stack for the cart.
    pub(crate) fn handlast(&self, b: &Bau, w: Ware, frei: u16) -> bool {
        if !matches!((b.art, w), (Steinbruch, Stein) | (Holzfaeller, Stamm)) || b.abriss() {
            return true;
        }
        if frei != b.lager()[w] {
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
    /// The nearest site that still waits for what lies here. It goes there at once and not by way of the store, as long as that is a whole load:
    /// how many of it.
    pub(crate) fn gleich_zum_bau(&self, ort: Ort, w: Ware, n: u16) -> Option<(u32, u16)> {
        self.bauten
            .iter()
            .filter(|b| !b.fertig() && !b.abriss() && b.kirche.is_none() && b.preis()[w] > 0)
            .filter_map(|b| {
                // What still stands on the plot falls right there.
                let steht: u16 = if w == Stamm { self.zu_roden(b).map(|i| self.land.baeume[i].stamm()).sum() } else { 0 };
                let fehlt = b.fehlt(w).saturating_sub(self.kommt(b.id, w) + steht);
                (fehlt >= n.min(2) && !self.mauer_wartet(b, w) && self.erreichbar(b)).then_some((b, fehlt.min(n)))
            })
            .min_by(|a, b| abstand(a.0.ort, ort).total_cmp(&abstand(b.0.ort, ort)))
            .map(|(b, n)| (b.id, n))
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
        let platz = STAPEL.saturating_sub(b.lager()[Stamm] + self.kommt(b.id, Stamm));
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
        w.bau_mut(id).unwrap().stelle_lager(Bretter, 2);
        for b in w.bauten.iter_mut().filter(|b| b.art.lager()) {
            b.einlagern(Stein, b.frei() - 1);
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
        b.stelle_lager(Stamm, STAPEL - 1);
        w.lege_hin(ort, Stamm, 3);
        let d = w.dinge.last().unwrap();
        assert_eq!(w.holzplatz(d.ort).unwrap().id, id);
        let mut p = VecDeque::new();
        assert!(w.schaffe(&w.leute[0], Stelle::Ding(d.id), d.ort, Stamm, 3, Some(5), &mut p));
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(z), Stamm, 1)) if *z == id)), "{p:?}");
    }

    /// What falls at the edge of a plot belongs into the house, not first into the store and then all the way back.
    #[test]
    fn ein_stamm_neben_der_baustelle_geht_nicht_erst_ins_lager() {
        let mut w = Welt::neu(2);
        let ort = [30., 30.];
        let bau = w.setze(Wohnhaus, ort, 0., None, false);
        w.lege_hin([ort[0] + 7., ort[1]], Stamm, 1);
        let d = w.dinge.last().unwrap().clone();
        let wohin = |w: &Welt| {
            let mut p = VecDeque::new();
            assert!(w.schaffe(&w.leute[0], Stelle::Ding(d.id), d.ort, Stamm, 1, None, &mut p));
            p.iter().find_map(|t| if let Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), Stamm, _)) = t { Some(*id) } else { None }).unwrap()
        };
        assert_eq!(wohin(&w), bau);
        // It has all it needs: now the store may have it.
        let b = w.bau_mut(bau).unwrap();
        b.stelle_lager(Stamm, b.preis()[Stamm]);
        assert_ne!(wohin(&w), bau);
    }
}
