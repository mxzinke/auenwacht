//! Small things worth doing right now: a site to put first, a hand to move, a house to help. Whoever it is about shows it by himself.
//! Nobody has to: whatever is left alone goes on as before.
use crate::bauen::{Art, Art::*, Bau, Betrieb, Lage};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Befehl, Ware, Welt};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Griff {
    Zuerst(u32),
    Hilf(u32),
    /// This one goes to work there.
    Umsetzen(u32, u32),
}
/// Why just this, the heavier the later.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Weil {
    /// Only a load or two is missing, the other site takes long.
    Fast,
    /// Hands without work, and work without hands.
    Muessig,
    /// Every site waits for what is made there.
    Baustoff(Ware),
    /// A family without a house.
    Dach,
    Kalt,
    Hunger,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Handgriff {
    pub griff: Griff,
    pub weil: Weil,
    /// Who shows it.
    pub wer: u32,
}
impl Handgriff {
    pub fn befehl(&self) -> Befehl {
        match self.griff {
            Griff::Zuerst(b) => Befehl::Zuerst(b),
            Griff::Hilf(h) => Befehl::Hilf(h),
            Griff::Umsetzen(mensch, b) => Befehl::Umsetzen { mensch, bau: Some(b) },
        }
    }
}
/// Stores that last for less than so many days are short.
const KNAPP: f32 = 4.;
/// Every so many steps the one it is about lifts an arm.
const WINKT: u64 = 400;

impl Welt {
    /// At most one of each kind, the most useful first.
    pub fn handgriffe(&self) -> Vec<Handgriff> {
        if self.alarm() || self.nur_kinder_da() {
            return vec![];
        }
        let mut v: Vec<_> = [self.griff_hilf(), self.griff_zuerst(), self.griff_umsetzen()].into_iter().flatten().collect();
        v.sort_by_key(|h| std::cmp::Reverse(h.weil));
        v
    }
    /// What this one would like to show.
    pub fn handgriff_von(&self, mensch: u32) -> Option<Handgriff> {
        self.handgriffe().into_iter().find(|h| h.wer == mensch)
    }
    fn erwachsen(&self, m: &Mensch) -> bool {
        m.id != 0 && m.tauglich() && !self.ist_wache(m) && !self.am_tor(m)
    }
    /// Later they are helped anyway. Whoever sends somebody now spares them the evening.
    fn griff_hilf(&self) -> Option<Handgriff> {
        let not = |h: &crate::Haushalt| h.hunger().max(h.kalt());
        let h = self.haushalte.iter().filter(|h| not(h) > 0. && self.hilfe_liegt_bereit(h)).max_by(|a, b| not(a).total_cmp(&not(b)).then(b.id.cmp(&a.id)))?;
        let wer = self.dorf().find(|m| m.haushalt == h.id && m.tot().is_none())?.id;
        Some(Handgriff { griff: Griff::Hilf(h.id), weil: if h.kalt() > h.hunger() { Weil::Kalt } else { Weil::Hunger }, wer })
    }
    /// Two sites and one pair of hands: which of them would help more people?
    fn griff_zuerst(&self) -> Option<Handgriff> {
        let mut offen: Vec<&Bau> = self.bauten.iter().filter(|b| !b.fertig() && !b.abriss() && !b.art.wehr() && b.kirche.is_none()).collect();
        // The order they are seen to, see `bauhilfe`.
        offen.sort_by_key(|b| (self.zuerst != Some(b.id), b.selbst));
        let (dran, andere) = offen.split_first()?;
        let bisher = self.eilt_weil(dran);
        let (weil, b) = andere
            .iter()
            .filter(|b| self.erreichbar(b))
            .filter_map(|b| Some((self.eilt_weil(b).or_else(|| fast_fertig(b, dran).then_some(Weil::Fast))?, *b)))
            .filter(|x| bisher.is_none_or(|w| x.0 > w))
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.id.cmp(&a.1.id)))?;
        let ohne = |m: &&Mensch| self.erwachsen(m) && self.haushalt(m.haushalt).is_some_and(|h| h.haus.is_none());
        let wer = if weil == Weil::Dach { self.dorf().find(ohne) } else { None }.or_else(|| self.dorf().find(|m| self.erwachsen(m) && m.arbeit.is_none()))?.id;
        Some(Handgriff { griff: Griff::Zuerst(b.id), weil, wer })
    }
    /// Whom this site would help today.
    fn eilt_weil(&self, b: &Bau) -> Option<Weil> {
        let fehlt = |w: Ware| self.am_bau_fehlt(w) as u32 > self.bestand(w);
        match b.art {
            Fischer | Uferhaus | Acker | Bauernhof | Muehle | Backstube if self.essen_reicht() < KNAPP => Some(Weil::Hunger),
            Holzfaeller | Forsthuette if self.feuer_reicht() < KNAPP => Some(Weil::Kalt),
            Wohnhaus if self.haushalte.iter().any(|h| h.haus.is_none()) && self.leere_haeuser() == 0 => Some(Weil::Dach),
            Holzfaeller | Forsthuette if fehlt(Ware::Stamm) => Some(Weil::Baustoff(Ware::Stamm)),
            Saege if fehlt(Ware::Bretter) => Some(Weil::Baustoff(Ware::Bretter)),
            Steinbruch | Berghuette if fehlt(Ware::Stein) => Some(Weil::Baustoff(Ware::Stein)),
            _ => None,
        }
    }
    /// A free place at a bench that has work, and somebody whose own bench has none.
    fn griff_umsetzen(&self) -> Option<Handgriff> {
        let offen = |b: &&Bau| b.fertig() && b.betrieb != Betrieb::Steht && self.tag() >= b.kalt_bis && b.art != Wachturm && b.kirche.is_none();
        let stockt = |l: Lage| matches!(l, Lage::Genug | Lage::Voll | Lage::Fehlt(_) | Lage::Winterruhe | Lage::Waechst | Lage::KeinBaum | Lage::Leer | Lage::Steht);
        let mut plaetze: Vec<(Weil, bool, &Bau)> = self
            .bauten
            .iter()
            .filter(offen)
            .filter(|b| self.haende(b.id) < b.stellen() && !self.hindernis(b).is_some_and(stockt))
            .map(|b| (self.not_weil(b.art).unwrap_or(Weil::Muessig), self.haende(b.id) == 0, b))
            .collect();
        // What runs out first, then what stands still altogether.
        plaetze.sort_by_key(|(weil, leer, b)| (std::cmp::Reverse((*weil, *leer)), b.id));
        // Whoever has no bench at all carries and builds. The last one is only spared while there is nothing to build, and nobody of them for a
        // second pair of hands that is not needed.
        let ohne = self.dorf().filter(|m| self.erwachsen(m) && m.arbeit.is_none()).count();
        let entbehrlich = ohne > 1 || !self.bauten.iter().any(|b| !b.fertig());
        let sitzt_fest: Vec<&Mensch> = self.dorf().filter(|m| self.erwachsen(m) && !m.fest && m.arbeit.is_some_and(|id| stockt(self.lage(id)))).collect();
        let frei = self.dorf().find(|m| self.erwachsen(m) && !m.fest && m.arbeit.is_none()).filter(|_| entbehrlich);
        plaetze.into_iter().find_map(|(weil, leer, b)| {
            let wer = sitzt_fest.iter().find(|m| m.arbeit != Some(b.id)).copied().or(frei.filter(|_| leer || weil > Weil::Muessig))?.id;
            Some(Handgriff { griff: Griff::Umsetzen(wer, b.id), weil, wer })
        })
    }
    fn not_weil(&self, a: Art) -> Option<Weil> {
        match a {
            Fischer | Acker | Muehle | Backstube if self.essen_reicht() < KNAPP => Some(Weil::Hunger),
            Holzfaeller if self.feuer_reicht() < KNAPP => Some(Weil::Kalt),
            _ => None,
        }
    }
    /// Now and then the one it is about lifts an arm, if there is nothing else in the hands.
    pub(crate) fn handgriff_schritt(&mut self) {
        if self.takt % WINKT != 0 || !(6. ..20.).contains(&self.stunde()) {
            return;
        }
        let Some(h) = self.handgriffe().first().copied() else { return };
        let ruht = |m: &Mensch| Self::rufbar(m) && m.drin.is_none() && !m.krank() && m.plan().iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_)));
        if self.wer(h.wer).is_some_and(ruht) {
            self.rufe(h.wer, vec![Tun::Tu(Haltung::Winken, 2.45, Wirkung::Nichts)]);
        }
    }
}
/// Both want the same goods, and this one is almost there.
fn fast_fertig(b: &Bau, dran: &Bau) -> bool {
    let fehlt = |b: &Bau| b.posten().iter().map(|p| b.fehlt(p.0)).sum::<u16>();
    let selbe = b.posten().iter().any(|p| b.fehlt(p.0) > 0 && dran.fehlt(p.0) > 0);
    selbe && fehlt(b) <= 3 && fehlt(dran) >= fehlt(b) + 3
}
