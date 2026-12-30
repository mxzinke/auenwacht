//! A whole wagon from the neighbours: plenty of one thing the village lacks, for a good many thalers. It takes two days, comes
//! over the road behind an ox like everybody else, and is unloaded armful by armful before the castle.
use crate::kasse::Posten;
use crate::leute::{Fuhre, Haltung, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Mensch, Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// What the neighbours have to spare, and how much of it goes on one wagon.
pub const LADUNG: [(Ware, u16); 6] = [(Stein, 20), (Bretter, 20), (Brennholz, 30), (Korn, 24), (Kohl, 24), (Eisen, 12)];
pub const TAGE: u32 = 2;
/// The hour at which he comes out of the wood.
const FRUEH: f32 = 8.;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bestellung {
    pub ware: Ware,
    pub menge: u16,
    pub preis: i32,
    /// The day he comes.
    pub kommt: u32,
    /// The carter, once he is in the valley.
    pub mensch: Option<u32>,
    ort: Ort,
}
impl Bestellung {
    /// Lent, not sold.
    pub(crate) fn geborgt(ware: Ware, menge: u16, kommt: u32) -> Self {
        Self { ware, menge, preis: 0, kommt, mensch: None, ort: [0.; 2] }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Nachbarfuhre {
    pub da: Option<Bestellung>,
    /// In this season, counted from one, so many have come already.
    saison: u32,
    zahl: u8,
}
impl Welt {
    /// Whether the neighbours send one: only to a place whose name they know, and one after the other.
    /// Whether the neighbours' carters know the way to us: with a square, or once we are a village.
    pub fn fuhrleute(&self) -> bool {
        self.rang >= Rang::Dorf || self.baustufe().is_some() && self.bau_frei(crate::Art::Marktplatz)
    }
    pub fn fuhre_geht(&self) -> bool {
        self.fuhrleute() && self.nachbarfuhre.da.is_none() && !self.winter.lagen.iter().any(|o| o.lage == crate::winterlage::Lage::Nachbar && o.wahl == Some(0))
    }
    /// Seasons since the founding, counted from one.
    fn fuhrsaison(&self) -> u32 {
        4 * self.jahr() + self.jahreszeit() + 1
    }
    /// More than three times what it is worth, and dearer each time within a season: the own quarry stays the better one.
    pub fn fuhrpreis(&self, w: Ware) -> Option<i32> {
        let n = LADUNG.iter().find(|x| x.0 == w)?.1 as i32;
        let f = &self.nachbarfuhre;
        let schon = if f.saison == self.fuhrsaison() { f.zahl as i32 } else { 0 };
        Some(w.wert() * n * (4 + schon) / 12 * 10)
    }
    pub(crate) fn fuhre_bestellen(&mut self, w: Ware) -> Result<(), crate::bauen::Nein> {
        use crate::bauen::Nein;
        let preis = self.fuhrpreis(w).filter(|_| self.fuhre_geht()).ok_or(Nein::Gesperrt)?;
        if self.taler < preis {
            return Err(Nein::Taler);
        }
        self.bucht(Posten::Einkauf, -preis);
        let (tag, saison) = (self.tag(), self.fuhrsaison());
        let f = &mut self.nachbarfuhre;
        f.zahl = if f.saison == saison { f.zahl + 1 } else { 1 };
        f.saison = saison;
        let menge = LADUNG.iter().find(|x| x.0 == w).map_or(0, |x| x.1);
        f.da = Some(Bestellung { ware: w, menge, preis, kommt: tag + TAGE, mensch: None, ort: [0.; 2] });
        Ok(())
    }
    /// Room for ox and wagon before the castle.
    pub(crate) fn abladeplatz(&self) -> Ort {
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        [[-5.5, 13.], [5.5, 13.], [-5.5, 17.], [5.5, 17.], [0., 15.], [-9., 10.], [9., 10.]]
            .map(|[x, z]| b.welt([x, l + z]))
            .into_iter()
            .find(|&o| self.karte.gut(o))
            .unwrap_or(b.tuer())
    }
    /// Once a second: he sets out, and nobody waits for one who will not come any more.
    pub(crate) fn fuhre_sekunde(&mut self) {
        let Some(f) = &self.nachbarfuhre.da else { return };
        let (w, n) = (f.ware, f.menge);
        match f.mensch {
            None => {
                let spaet = self.tag() > f.kommt;
                if (self.tag() < f.kommt || self.stunde() < FRUEH) && !spaet || !(6. ..17.).contains(&self.stunde()) || self.alarm() {
                    return;
                }
                let von = self.eingang();
                let id = self.mensch("Fuhrmann", Wer::Mann, 0, Rolle::Fremder, von, 200);
                if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
                    (m.fuhre, m.traegt) = (Fuhre::Ochse, Some((w, n)));
                }
                self.buch.rein[w as usize] += n as i64;
                let ort = self.abladeplatz();
                if let Some(f) = &mut self.nachbarfuhre.da {
                    (f.mensch, f.ort) = (Some(id), ort);
                }
                self.melde(Was::Fuhre(w, n, false), von);
            }
            // Fallen on the road: what lies there belongs to whoever picks it up.
            Some(id) if self.wer(id).is_none_or(|m| m.tot().is_some() || m.fort) => self.nachbarfuhre.da = None,
            _ => {}
        }
    }
    pub(crate) fn fuhrmann_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        let f = self.nachbarfuhre.da.as_ref().filter(|f| f.mensch == Some(m.id))?;
        let burg = self.bauten[0].tuer();
        if m.traegt.is_none() {
            let (w, n) = (f.ware, f.menge);
            self.nachbarfuhre.da = None;
            self.melde(Was::Fuhre(w, n, true), m.ort);
            return Some(VecDeque::from([Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts), Tun::Geh(self.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]));
        }
        if abstand(m.ort, f.ort) > 2.5 {
            return Some(VecDeque::from([Tun::Geh(f.ort), Tun::Schau(burg)]));
        }
        Some(VecDeque::from([Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Abladen)]))
    }
    /// One armful from the wagon onto the heap beside it.
    pub(crate) fn fuhre_abladen(&mut self, m: &mut Mensch) {
        let Some((w, n)) = m.traegt else { return };
        let k = w.last().max(2).min(n);
        m.traegt = Some((w, n - k)).filter(|x| x.1 > 0);
        let (s, c) = m.blick.sin_cos();
        let ort = [m.ort[0] + 1.8 * c + 0.4 * s, m.ort[1] - 1.8 * s + 0.4 * c];
        match self.dinge.iter_mut().find(|d| d.ware == w && abstand(d.ort, ort) < 1.) {
            Some(d) => d.menge += k,
            None => self.lege_dazu(ort, w, k),
        }
    }
}
