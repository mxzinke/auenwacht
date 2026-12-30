//! The winter asks: how warm the parlours shall be, who may stay, what the ice is good for.
//! Told like the little stories in klein.rs, but the answer changes something for days. Nobody freezes or starves of one.
use crate::bauen::Art::*;
use crate::klein::{Frage, KLEIN};
use crate::leben::BETTEN;
use crate::leute::{ANGELN, Mensch, Rolle, WINTERGEDULD, Wer};
use crate::vorfall::{Fremd, Gastbett, Sache, Vorfall};
use crate::werk::KORBVOLL;
use crate::{Ort, TAG, Ware, Ware::*, Welt};

/// So many days an answer holds, and until then nobody asks the next one.
pub const TAGE: u32 = 2;
/// What the ovens want when they are stuffed, and when the logs are counted.
pub const STUBEN: [f32; 2] = [1.5, 0.6];
/// Logs for a fire beside every stage.
pub const EISFEUER: u16 = 4;
/// How long one waits for a bite with a fire at the bank, against a day in summer.
pub const LICHT: f32 = 0.55;
/// Seconds for each fish on top of the waiting: the hook, the basket, the way with it. And the part of the working day left after meals.
const HANDGRIFFE: f32 = 23.;
const AM_WASSER: f32 = 0.83;
/// Nobody is told of fish that then does not come. With luck, ways and full baskets the same fire brought 0.25 to 0.85 of the reckoning in eighteen
/// played winters, half of it on average, and half of that is certain.
const MEIST: f32 = 0.5;
const SICHER: f32 = 0.5;
/// Whoever comes through the snow. The next winter another one.
const WANDERER: [&str; 5] = ["Wastl Weitweg", "Korbinian Kaltfuß", "Schorsch Schneeschuh", "Ignaz Irrweg", "Loisl Langbart"];

impl Welt {
    /// By how much more or less the ovens burn than usual, as agreed. Stuffing stops before the store is bare.
    pub fn stuben(&self) -> f32 {
        let Some((wie, _)) = self.winter.stuben.filter(|s| self.zeit < s.1) else { return 1. };
        if wie > 1. && !self.holz_uebrig(1) { 1. } else { wie }
    }
    /// So many logs for every family in the store.
    fn holz_uebrig(&self, je: u32) -> bool {
        self.bestand(Brennholz) + 3 * self.bestand(Kohle) >= je * self.haushalte.len() as u32
    }
    /// The fires beside the stages: the light draws the fish.
    pub fn eisfeuer(&self) -> &[Ort] {
        if self.zeit < self.winter.feuer.1 { &self.winter.feuer.0 } else { &[] }
    }
    /// Work can wait, the slide cannot.
    pub(crate) fn rutschtag(&self) -> bool {
        self.zeit < self.winter.rutsch
    }
    /// Logs that go into the ovens on top because of it, or stay in the store.
    fn stubenholz(&self, k: u8) -> i32 {
        let glatt = self.heizbedarf() / self.stuben();
        ((STUBEN[k as usize % 2] - 1.) * glatt * TAGE as f32 * self.haushalte.len() as f32).round() as i32
    }
    /// The house with the most room at the table, if there is a bed.
    fn freies_bett(&self) -> Option<u32> {
        let koepfe = |h: u32| self.dorf().filter(|m| m.haushalt == h).count();
        self.haushalte.iter().filter(|h| !h.koffer() && h.haus.is_some() && koepfe(h.id) < BETTEN).min_by_key(|h| koepfe(h.id)).map(|h| h.id)
    }
    /// Whether the winter has this question today: one every other day, each once a winter, the one about the ice every other winter, and only where there is a choice.
    pub(crate) fn frage_moeglich(&self, f: Frage) -> bool {
        let tag = self.tag();
        let ruht = |g: Frage| match f {
            _ if g != f => TAGE,
            Frage::Eis => 20,
            _ => 8,
        };
        let frage = |nr: u8| KLEIN.get(nr.wrapping_sub(crate::klein::AB) as usize).and_then(|k| k.frage);
        let eben = |a: &crate::schritte::Akte| frage(a.nr).is_some_and(|g| a.tag + ruht(g) > tag);
        if self.chronik().iter().rev().any(eben) {
            return false;
        }
        match f {
            Frage::Holz => self.holz_uebrig(2),
            Frage::Quartier => self.nachtgast.is_none() && self.freies_bett().is_some() && self.essen() >= 2 * self.haushalte.len() as u32,
            Frage::Eis => self.feuer_bringt() > 0,
            // They come with it as a question of the director now, see handelsfrage.rs. Only a save may still be in the middle of it.
            Frage::Steuer => false,
        }
    }
    /// Fish that comes in more in these days beside a fire. Only where the ice carries: at open water they fish as in summer, and a fire draws nothing.
    /// And no more than is wanted, for with full stores they lay down the line.
    fn feuer_bringt(&self) -> i32 {
        let (auf, ab) = self.sonne();
        let tags = |h: f32| (auf..ab).contains(&((self.stunde() + h) % 24.));
        let stunden: Vec<f32> = (0..TAGE * 12).map(|k| 2. * k as f32).filter(|&h| tags(h)).collect();
        let haelt = |b: &crate::Bau| stunden.iter().filter(|&&h| self.eis_haelt(b.eisloch(0), h * TAG / 24.)).count() as f32 / stunden.len().max(1) as f32;
        let stege = self.bauten.iter().filter(|b| b.art == Fischer && b.fertig() && self.haende(b.id) > 0 && self.eis_haelt(b.eisloch(0), 0.));
        let (mut n, mut bedarf) = (0., false);
        for b in stege {
            n += self.haende(b.id) as f32 * haelt(b);
            bedarf |= b.betrieb == crate::bauen::Betrieb::Bedarf;
        }
        // On long days the store may be full without any fire: that part it does not bring.
        let platz = if bedarf { self.ziel(Fisch) as f32 - self.bestand(Fisch) as f32 } else { f32::MAX };
        let fang = |geduld: f32| (n * self.fang(geduld) * MEIST).min(platz);
        ((fang(LICHT) - fang(WINTERGEDULD)) * SICHER) as i32
    }
    /// Fish that one pair of hands lands in these days, the longer they wait for a bite the less.
    fn fang(&self, geduld: f32) -> f32 {
        let (auf, ab) = self.sonne();
        let zeit = TAGE as f32 * (ab - auf - 0.55) / (ab - auf) * (TAG - crate::welt::NACHT as f32) * AM_WASSER;
        zeit / ((ANGELN[0] + ANGELN[1] / 2.) * geduld / KORBVOLL as f32 + HANDGRIFFE)
    }
    /// One of them could be asked today.
    pub(crate) fn winter_fragt(&self) -> bool {
        self.jahreszeit() == 3 && [Frage::Holz, Frage::Quartier, Frage::Eis].into_iter().any(|f| self.frage_moeglich(f))
    }
    fn essen(&self) -> u32 {
        Ware::ESSEN.iter().map(|&w| self.lieferbar(w)).sum()
    }
    /// Whether this answer can be borne. Nobody may stuff the ovens with what the end of winter needs.
    pub(crate) fn frage_geht(&self, f: Frage, k: u8) -> bool {
        match (f, k) {
            (Frage::Holz, 0) => self.holz_uebrig(2) && self.holz_fehlt() + self.stubenholz(0) <= 0,
            (Frage::Quartier, 0) => self.freies_bett().is_some() && self.essen() > 0,
            (Frage::Quartier, _) => self.essen() > 0,
            _ => true,
        }
    }
    /// What it will cost or bring in goods.
    pub(crate) fn fragezuege(&self, f: Frage, k: u8) -> Vec<(crate::dank::Zug, bool)> {
        use crate::dank::Zug::{Kopf, Ware as Last};
        match f {
            Frage::Holz => vec![(Last(Brennholz, -self.stubenholz(k)), false)],
            Frage::Quartier => {
                let mut z = vec![(Last(Ware::ESSEN.into_iter().find(|&w| self.lieferbar(w) > 0).unwrap_or(Brot), -1), true)];
                z.extend((k == 0).then_some((Kopf(1), true)));
                z
            }
            Frage::Eis if k == 0 => {
                let n = self.feuer_bringt();
                (n > 0).then_some((Last(Fisch, n), false)).into_iter().collect()
            }
            Frage::Eis => vec![],
            // What they have at home is known only at the door.
            Frage::Steuer if k == 2 => vec![(crate::dank::Zug::Taler(self.steuer.fall.map_or(0, |h| self.pfaendbar(h))), true)],
            Frage::Steuer => vec![],
        }
    }
    /// The one who comes up the road through the snow.
    pub(crate) fn wanderer(&mut self, leer: impl Fn(&Mensch, Ort) -> Vorfall) -> Option<Vorfall> {
        let platz = self.vor_der_burg(0.8).0;
        let start = self.eingang();
        self.karte.suche(start, platz)?;
        self.freies_bett()?;
        let jahr = self.jahr() as usize;
        let name = (0..WANDERER.len()).map(|i| WANDERER[(jahr + self.saat as usize + i) % WANDERER.len()]).find(|n| self.leute.iter().all(|m| m.name != *n))?;
        let id = self.mensch(name, Wer::Mann, 0, Rolle::Fremder, start, 4 + (jahr % 3) as u8);
        let mut v = leer(self.wer(id)?, platz);
        v.bis = self.zeit + 0.3 * TAG as f64;
        Some(v)
    }
    /// The word is given: from now on it holds.
    pub(crate) fn frage_entschieden(&mut self, v: &Vorfall, f: Frage, k: u8) {
        let bis = self.zeit + TAGE as f64 * TAG as f64;
        match (f, k) {
            (Frage::Holz, k) => self.winter.stuben = Some((STUBEN[k as usize % 2], bis)),
            (Frage::Quartier, k) => {
                if let Some(w) = Ware::ESSEN.into_iter().find(|&w| self.lieferbar(w) > 0) {
                    self.nimm_irgendwo(w, 1);
                }
                let bett = self.freies_bett().filter(|_| k == 0);
                match (bett, self.leute.iter_mut().find(|m| m.id == v.mensch)) {
                    (Some(h), Some(m)) => (m.rolle, m.haushalt) = (Rolle::Dorf, h),
                    _ => self.nachtgast = Some(Gastbett { mensch: v.mensch, wer: Fremd::Pilger, tag: self.tag() }),
                }
            }
            (Frage::Eis, 0) => {
                let stege: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Fischer && b.fertig()).map(|b| b.tuer()).collect();
                self.winter.feuer = (stege.into_iter().map(|o| self.im_freien([o[0] + 1.6, o[1] + 1.6], 2.2)).collect(), bis);
            }
            (Frage::Eis, _) => self.winter.rutsch = bis,
            (Frage::Steuer, k) => {
                if let Some(h) = self.wer(v.mensch).map(|m| m.haushalt) {
                    self.schuldspruch(h, k);
                }
            }
        }
    }
    /// The question behind a story, if the winter asks it.
    pub(crate) fn winterfrage(was: Sache) -> Option<Frage> {
        if let Sache::Klein(k) = was { KLEIN.get(k as usize)?.frage } else { None }
    }
}
