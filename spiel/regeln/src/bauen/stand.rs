//! How a house is doing: hands, stock, what it waits for.
use super::Art::*;
use super::{Bau, Betrieb, Lage, Weise};
use crate::leute::{Tun, Wirkung};
use crate::welt::Stelle;
use crate::{Ware, Ware::*, Welt};

impl Welt {
    /// Hands that belong to a workplace.
    pub fn haende(&self, id: u32) -> usize {
        self.leute.iter().filter(|m| m.arbeit == Some(id)).count()
    }
    /// Guards of a tower for whom no spear stands in the rack.
    pub fn unbewaffnet(&self, turm: &Bau) -> u16 {
        (self.haende(turm.id) as u16).saturating_sub(turm.lager()[Waffen])
    }
    /// The tools of a workplace are worn out.
    pub fn stumpf(&self, b: &Bau) -> bool {
        b.geschirr() <= 0. && b.fertig() && b.art.abnutzung().is_some()
    }
    /// So many pieces of work the tools of a house still last.
    pub fn haelt_noch(&self, b: &Bau) -> Option<u32> {
        b.art.abnutzung().map(|n| (b.geschirr().max(0.) / n).ceil() as u32)
    }
    /// So many times as long everything takes there. Before the first tool was ever forged here nobody knows better.
    pub fn bremst(&self, b: &Bau) -> f32 {
        if self.stumpf(b) && self.geschichte.gemacht[Werkzeug as usize] > 0 { crate::leute::STUMPF } else { 1. }
    }
    /// Workplaces with worn tools, and nothing in store to replace them.
    pub fn werkzeugnot(&self) -> usize {
        let n = self.bauten.iter().filter(|b| self.stumpf(b)).count();
        n.saturating_sub(self.bestand(Werkzeug) as usize)
    }
    /// All loads of a good that lie in stores and workshops, and in houses nobody lives in any more.
    pub fn bestand(&self, w: Ware) -> u32 {
        // A house being taken down can still give out everything inside, including the timber just salvaged.
        self.bauten
            .iter()
            .filter(|b| b.lager()[w] > 0 && (b.abriss() || b.fertig() && b.art != Marktplatz && (b.art != Wohnhaus || !self.bewohnt(b.id))))
            .map(|b| b.lager()[w] as u32)
            .sum()
    }
    pub(crate) fn bewohnt(&self, haus: u32) -> bool {
        self.haushalte.iter().any(|h| h.haus == Some(haus))
    }
    /// What the families have carried home already.
    pub fn daheim(&self, w: Ware) -> u32 {
        self.bauten.iter().filter(|b| b.lager()[w] > 0 && b.fertig() && b.art == Wohnhaus && self.bewohnt(b.id)).map(|b| b.lager()[w] as u32).sum()
    }
    /// The same for whoever reads it: in our stores and in the homes, each with what is on its way there in somebody's hands.
    /// A board between saw and store lies nowhere, but it is not gone.
    pub fn gezaehlt(&self, w: Ware) -> [u32; 2] {
        let mut n = [self.bestand(w), self.daheim(w)];
        for m in &self.leute {
            let Some((_, k)) = m.traegt().filter(|t| t.0 == w) else { continue };
            let Some(id) = m.plan().iter().find_map(|t| if let Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), x, _)) = t { (*x == w).then_some(*id) } else { None }) else { continue };
            match self.bau(id).filter(|b| b.fertig()).map(|b| b.art) {
                Some(Wohnhaus) => n[1] += k as u32,
                None | Some(Marktplatz) => {}
                Some(_) => n[0] += k as u32,
            }
        }
        n
    }
    /// How much of a good the village wants to have in store.
    pub fn ziel(&self, w: Ware) -> u32 {
        let h = self.haushalte.len() as u32;
        let winterlich = matches!(self.jahreszeit(), 2 | 3);
        self.kerben[w as usize].unwrap_or(0) as u32
            + match w {
                // Once a wall is spoken of, the first palings are put by before anybody draws the line.
                Stamm => 8 + h / 2 + self.wehr_bedarf(Stamm) + if !self.ring.gibt_es && self.eingefuehrt(Mauer) { 24 } else { 0 },
                Brennholz => h * if winterlich { 8 } else { 4 },
                Bretter => 12 + h,
                Stein => 14 + h / 2 + self.wehr_bedarf(Stein),
                Korn => h * 12,
                Mehl => 4 + h / 2,
                Brot => 4 + h * 5 / 4,
                Kohl => h * 8,
                Fisch => 4 + h * 3 / 2,
                Salzfisch => h * 4,
                Bier => 4 + h,
                Hopfen => 0,
                Werkzeug => 4 + h / 3,
                Waffen => self.dorf().filter(|m| self.ist_wache(m)).count().max(4) as u32,
                Eisen | Kohle => 20,
                _ => 30,
            }
    }
    /// Trees that still stand on this plot.
    pub(crate) fn zu_roden(&self, b: &Bau) -> impl Iterator<Item = usize> {
        self.land.baeume.iter().enumerate().filter(|(_, t)| (t.gefaellt.is_none() || t.liegt()) && b.baum_stoert(t)).map(|x| x.0)
    }
    /// No load is on its way, on the ground or available in a store.
    pub fn baustoff_fehlt(&self, b: &Bau) -> bool {
        matches!(self.lage(b.id), Lage::WartetBau(x) if self.kommt(b.id, x) == 0 && self.quelle(b.ort, x, 1, Some(b.id)).is_none())
    }
    /// Pieces of this good that building sites still wait for, with nothing on its way.
    pub fn am_bau_fehlt(&self, w: Ware) -> u16 {
        self.bauten.iter().filter(|b| !b.fertig() && !b.abriss() && b.wehr.is_none()).map(|b| b.fehlt(w).saturating_sub(self.kommt(b.id, w))).sum()
    }
    /// Sites come before the saw: no trunk for boards nobody waits for while a house waits for the trunk.
    pub(crate) fn saege_wartet(&self, b: &Bau) -> bool {
        b.art == Saege && self.am_bau_fehlt(Stamm) > 0 && self.bestand(Bretter) >= self.am_bau_fehlt(Bretter) as u32
    }
    /// From sunrise to sunset there is light enough to build, longer than the working day lasts.
    pub fn bauhell(&self) -> bool {
        !self.nacht()
    }
    /// Some house is not finished yet. Walls and roads have time, and the church has its own people.
    pub(crate) fn baustelle(&self) -> bool {
        self.bauten.iter().any(|b| !b.fertig() && !b.abriss() && !b.art.reihe() && b.kirche.is_none())
    }
    /// What a site waits for on which nothing moves.
    pub fn wartet_auf(&self, b: &Bau) -> Option<Warten> {
        if b.fertig() || b.abriss() || b.art.reihe() || b.kirche.is_some() {
            return None;
        }
        if let Lage::WartetBau(w) = self.lage(b.id) {
            return Some(Warten::Ware(w));
        }
        let dran = |t: &Tun| match t {
            Tun::Tu(_, _, Wirkung::Bauen(i) | Wirkung::Decken(i)) => *i == b.id,
            Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(i), ..)) => *i == b.id,
            Tun::Tu(_, _, Wirkung::Baum(i) | Wirkung::Entasten(i, _)) => self.land.baeume.get(*i as usize).is_some_and(|t| b.baum_stoert(t)),
            _ => false,
        };
        // A moment between two strokes is no waiting.
        if b.ruhe < 8. || self.leute.iter().any(|m| m.haltung != crate::leute::Haltung::Tot && m.plan().iter().any(dran)) {
            return None;
        }
        Some(if self.bauhell() { Warten::Haende } else { Warten::Nacht })
    }
    pub fn lage(&self, id: u32) -> Lage {
        let Some(b) = self.bau(id) else { return Lage::Ruht };
        if !b.fertig() {
            if b.abriss() {
                return Lage::Bau;
            }
            // The master waits for his thalers.
            if b.kirche.is_some() && !b.kirche_baut() {
                return Lage::Ruht;
            }
            if self.zu_roden(b).next().is_some() {
                return Lage::Roden;
            }
            // Only the lodge has people of its own; a wall is built by whoever is free.
            if b.stufe > 0 && b.stellen() > 0 && self.haende(id) == 0 {
                return Lage::KeineHand;
            }
            if b.fortschritt() < b.deckel() - 1e-3 {
                return Lage::Bau;
            }
            return b.posten().iter().find(|p| b.fehlt(p.0) > 0).map_or(Lage::Bau, |p| Lage::WartetBau(p.0));
        }
        if !b.heil() {
            return Lage::Kaputt;
        }
        let plan = b.art.plan();
        if plan.haende == 0 {
            return if b.art == Wohnhaus && self.haushalte.iter().any(|h| h.haus == Some(id)) { Lage::Bewohnt } else { Lage::Ruht };
        }
        if b.betrieb == Betrieb::Steht {
            // Not everything that stands still was told to.
            return if b.art == Stollen && self.ader_bei(b.ort).is_none() { Lage::Leer } else { Lage::Steht };
        }
        if self.tag() < b.kalt_bis || self.haende(id) == 0 {
            return Lage::KeineHand;
        }
        if b.stapel_voll() {
            return Lage::Voll;
        }
        // Guards who hold nothing but their breath.
        if b.art == Wachturm {
            let holt = self.kommt(id, Waffen) > 0 || self.quelle(b.ort, Waffen, 1, Some(id)).is_some();
            return if self.unbewaffnet(b) > 0 && !holt { Lage::Fehlt(Waffen) } else { Lage::Arbeitet };
        }
        // An empty tap, and no cask anywhere to put on it.
        if b.art == Taverne && b.lager()[Bier] == 0 && self.kommt(id, Bier) == 0 && self.quelle(b.ort, Bier, 1, Some(id)).is_none() {
            return Lage::Fehlt(Bier);
        }
        if b.ruhe < 25. {
            return Lage::Arbeitet;
        }
        if let Some(nein) = self.hindernis(b) {
            return nein;
        }
        if self.nacht() { Lage::Feierabend } else { Lage::Arbeitet }
    }
    /// What keeps a workplace from its work.
    pub(crate) fn hindernis(&self, b: &Bau) -> Option<Lage> {
        if b.stapel_voll() {
            return Some(Lage::Voll);
        }
        let genug = |aus: Ware| b.betrieb == Betrieb::Bedarf && self.bestand(aus) >= self.ziel(aus);
        match b.art.weise() {
            Weise::Werk(..) => {
                let (_, ein, aus) = b.rezept().unwrap();
                if genug(aus[0].0) {
                    return Some(Lage::Genug);
                }
                // What goes in makes room for what comes out.
                if b.frei() + ein.iter().map(|p| p.1.min(b.lager()[p.0])).sum::<u16>() < aus[0].1 {
                    return Some(Lage::Voll);
                }
                ein.iter().find(|(w, n)| b.lager()[*w] < *n && self.quelle(b.ort, *w, 1, Some(b.id)).is_none()).map(|p| Lage::Fehlt(p.0))
            }
            Weise::Wald if genug(Stamm) && genug(Brennholz) => Some(Lage::Genug),
            Weise::Wald if !genug(Brennholz) && (b.lager()[Stamm] > 0 || self.quelle(b.ort, Stamm, 1, Some(b.id)).is_some()) => None,
            Weise::Wald => self.naechster_baum(b.revier, b.ort).is_none().then_some(Lage::KeinBaum),
            Weise::Angeln if genug(Fisch) => Some(Lage::Genug),
            Weise::Acker if !self.acker_ruft(b) => Some(if b.besaet() { Lage::Waechst } else { Lage::Winterruhe }),
            Weise::Bruch if genug(Stein) => Some(Lage::Genug),
            // Nobody digs where nothing is left.
            Weise::Stollen if self.ader_bei(b.ort).is_none() => Some(Lage::Leer),
            Weise::Stollen if genug(b.schatz.unwrap_or(Kohle)) => Some(Lage::Genug),
            _ => None,
        }
    }
}
/// What an unfinished house waits for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Warten {
    Ware(Ware),
    Haende,
    Nacht,
}
pub type Rezept = (f32, &'static [(Ware, u16)], &'static [(Ware, u16)]);
/// What the smith makes when the guards need it.
pub const WAFFENREZEPT: Rezept = (140., &[(Eisen, 1), (Brennholz, 1)], &[(Waffen, 1)]);
pub const HOPFENSUD: Rezept = (80., &[(Korn, 1), (Brennholz, 1), (Hopfen, 1)], &[(Bier, 3)]);
impl Bau {
    pub fn rezept(&self) -> Option<Rezept> {
        if self.art == Braukeller && self.lager()[Hopfen] > 0 {
            return Some(HOPFENSUD);
        }
        if self.art == Schmiede && (self.waffen || self.eilig) {
            return Some(WAFFENREZEPT);
        }
        match self.art.weise() {
            Weise::Werk(d, e, a) => Some((d, e, a)),
            _ => None,
        }
    }
}

#[test]
fn beim_abriss_bleiben_die_bretter_im_vorrat() {
    use crate::{Befehl, abbruch::BEDENKZEIT};
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Lager, [30., 28.], 0.);
    w.bau_mut(id).unwrap().stelle_lager(Bretter, 160);
    w.buch.rein[Bretter as usize] += 160;
    let vorher = w.gezaehlt(Bretter);
    w.befehl(Befehl::Abriss(id)).unwrap();
    w.zeit += BEDENKZEIT;
    w.schritt();
    assert!(w.bau(id).unwrap().abriss());
    assert_eq!(w.gezaehlt(Bretter), vorher);
    w.bilanz().unwrap();
}
/// A tavern without a drop says so, and shows where the brew house goes. Once one stands anywhere, no tavern asks for another.
#[test]
fn die_leere_taverne_ruft_nach_bier() {
    use super::anbauten::{Abstecken, daneben};
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Taverne, [30., 28.], 0.);
    let wirt = w.leute.iter().position(|m| m.wer != crate::Wer::Kind && m.id != 0).unwrap();
    w.leute[wirt].arbeit = Some(id);
    w.bauten.iter_mut().for_each(|b| b.stelle_lager(Bier, 0));
    assert_eq!(w.lage(id), Lage::Fehlt(Bier));
    assert_eq!(daneben(Taverne), [Braukeller]);
    let ruft = |w: &Welt| Abstecken::neu(w).plaetze(None).iter().any(|p| p.haus == id);
    assert!(ruft(&w));
    w.bau_mut(id).unwrap().stelle_lager(Bier, 1);
    assert_ne!(w.lage(id), Lage::Fehlt(Bier));
    w.stelle_hin(Braukeller, [-34., 30.], 0.);
    assert!(w.genug_daneben(id, Braukeller) && !ruft(&w));
}
