//! What thalers are for once everybody is fed: a few big things that cost money, change the village for good and do something for it.
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Art, Art::*, Ort, Welt, abstand, kalender::RUNDE};
use serde::{Deserialize, Serialize};

/// Days between two parish fairs.
pub const RUHE: u32 = 2 * RUNDE;
/// So many of the great works may begin in a village, the others wait for a market town.
pub const IM_DORF: usize = 2;
/// And so many in a hamlet, which has thalers from its second market on.
pub const IM_HOFDORF: usize = 1;
/// With so many thalers in the chest two of them may be under way at once.
pub const VOLLE_TRUHE: i32 = 500;
/// What a fair costs before anybody has come to it.
pub const KIRCHWEIH: i32 = 40;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Plaene {
    /// What somebody has already come up with at the castle.
    #[serde(default)]
    pub gesagt: Vec<Art>,
    /// What there have been thalers enough for: that is said once and not again.
    #[serde(default)]
    pub bezahlbar: Vec<Art>,
    /// The day of the last parish fair, counted from one.
    #[serde(default)]
    pub kirchweih: u32,
    /// The guest house is big: today there is no room for it, so the next one comes up.
    #[serde(default)]
    pub eng: bool,
}
/// Something to put the money into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vorhaben {
    Bau(Art),
    /// A feast with players from outside. Can be had again and again.
    Kirchweih,
    /// For the pasture, see bulle.rs.
    Zuchtbulle,
}
impl Art {
    /// In the order in which they come to somebody's mind.
    pub const VORHABEN: [Art; 4] = [Brunnenhaus, Glockenturm, Gaestehaus, Marktkreuz];
    pub fn vorhaben(self) -> bool {
        Self::VORHABEN.contains(&self) || self == Stadtkirche
    }
    /// Thalers for the master who can do it. The goods are ours to carry.
    pub fn taler(self) -> i32 {
        match self {
            Brunnenhaus => 85,
            Glockenturm => 100,
            Gaestehaus => 130,
            Marktkreuz => 200,
            Stadtkirche => crate::kirche::GRUNDSTEIN,
            _ => 0,
        }
    }
}
impl Welt {
    /// Stands and does its work.
    pub fn hat(&self, art: Art) -> bool {
        self.bauten.iter().any(|b| b.art == art && b.fertig() && !b.abriss())
    }
    pub fn vorhaben_fertig(&self) -> usize {
        Art::VORHABEN.into_iter().filter(|a| self.hat(*a)).count()
    }
    /// What is on offer, two at once, three with a full chest. The well house comes with the first summer, when everybody is fed and has a roof;
    /// everything else waits until the hamlet is a village.
    pub fn vorhaben(&self) -> Vec<Vorhaben> {
        if !self.rang_reicht(Rang::Hofdorf) {
            return vec![];
        }
        let da = |a: Art| self.bauten.iter().any(|b| b.art == a);
        // One thing after the other: the next comes up when the one before is being built.
        // The cross needs cloth, and only dealers on a real square bring any.
        let frei = match self.rang {
            _ if self.baustufe().is_some() && self.hat(Marktplatz) => Art::VORHABEN.len(),
            Rang::Hofdorf => IM_HOFDORF,
            Rang::Dorf => IM_DORF,
            _ if !self.hat(Marktplatz) => IM_DORF,
            _ => Art::VORHABEN.len(),
        };
        let voll = self.taler >= VOLLE_TRUHE;
        let mut v: Vec<Vorhaben> = Art::VORHABEN[..frei]
            .iter()
            .filter(|a| !da(**a) && self.bau_frei(**a) && !(self.plaene.eng && **a == Gaestehaus))
            .take(1 + voll as usize)
            .map(|a| Vorhaben::Bau(*a))
            .collect();
        // The big one, for a town that can afford to begin what it will not finish this year.
        if self.rang_reicht(Rang::Stadt) && self.bau_frei(Stadtkirche) && !da(Stadtkirche) {
            v.push(Vorhaben::Bau(Stadtkirche));
        }
        let platz = 2 + voll as usize;
        if v.len() < platz && self.bulle_geht() {
            v.push(Vorhaben::Zuchtbulle);
        }
        if v.len() < platz && (da(Art::VORHABEN[0]) || self.baustufe().is_some() && self.hat(Marktplatz)) && self.kirchweih_geht() {
            v.push(Vorhaben::Kirchweih);
        }
        v
    }
    pub fn vorhaben_preis(&self, v: Vorhaben) -> i32 {
        match v {
            Vorhaben::Bau(a) => a.taler(),
            Vorhaben::Zuchtbulle => crate::bulle::PREIS,
            // The more people, the more players, and the more that gets broken.
            Vorhaben::Kirchweih => KIRCHWEIH + self.einwohner() as i32,
        }
    }
    fn kirchweih_geht(&self) -> bool {
        let letzte = self.plaene.kirchweih;
        self.jahreszeit() != 3 && !self.fest_steht_an() && self.fest <= 0. && (letzte == 0 || self.tag() + 1 >= letzte + RUHE)
    }
    pub(crate) fn kirchweih(&mut self) -> bool {
        let preis = self.vorhaben_preis(Vorhaben::Kirchweih);
        if !self.vorhaben().contains(&Vorhaben::Kirchweih) || preis > self.taler {
            return false;
        }
        self.bucht(crate::kasse::Posten::Bauen, -preis);
        self.plaene.kirchweih = self.tag() + 1;
        self.feste_feiern(crate::fest::Anlass::Kirchweih);
        self.nachbar_einladen();
        true
    }
    /// Good places for it: close to the market, looking at it, not all on one spot.
    pub fn vorhabenplaetze(&self, art: Art) -> Vec<(Ort, f32)> {
        if art == Stadtkirche {
            return self.kirchenplaetze();
        }
        let m = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).unwrap_or(&self.bauten[0]).ort;
        let mut v: Vec<(Ort, f32)> = vec![];
        // Behind the wall first, outside only when there is no room.
        // An inn may lie further out on the road.
        let weit = if art == Gaestehaus { 1300 } else { 260 };
        for (k, drinnen) in (0..260).map(|k| (k, true)).chain((0..weit).filter(|k| *k < 260 || k % 4 == 0).map(|k| (k, false))) {
            let (w, r) = (k as f32 * 2.399, 11. + (k as f32).sqrt() * 1.6);
            let o = [m[0] + r * w.sin(), m[1] + r * w.cos()];
            let mut dreh = (m[0] - o[0]).atan2(m[1] - o[1]);
            if drinnen && self.ring.zu && !self.drinnen(o) {
                continue;
            }
            if v.iter().any(|p| abstand(p.0, o) <= 12.) {
                continue;
            }
            // Its stair and gallery want to be seen: no wall and no gable right before them.
            if art == Gaestehaus {
                let Some(frei) = [0., 1., -1., 2.2].into_iter().map(|d| dreh + d).find(|d| self.pruefe(art, o, *d).is_ok() && self.vorne_frei(o, *d)) else { continue };
                dreh = frei;
            }
            if self.pruefe(art, o, dreh).is_ok() && !self.auf_dem_hauptweg(art, o, dreh) {
                v.push((o, dreh));
                if v.len() == 4 {
                    break;
                }
            }
        }
        v
    }
    fn vorne_frei(&self, o: Ort, dreh: f32) -> bool {
        (6..=11).all(|r| {
            [-0.35f32, 0., 0.35].iter().all(|w| {
                let p = [o[0] + r as f32 * (dreh + w).sin(), o[1] + r as f32 * (dreh + w).cos()];
                self.bauten.iter().all(|b| abstand(b.ort, p) > 30. || !b.drin(p, 0.5))
            })
        })
    }
    /// Once an hour by day: somebody has an idea, as soon as the purse is not laughing at it. The master of the church comes for the
    /// first stone alone: once it lies there everybody puts something aside for the next part, and who waits for four times as much waits for ever.
    pub(crate) fn vorhaben_stunde(&mut self, h: u32) {
        if !(8..18).contains(&h) {
            return;
        }
        if h == 8 && self.rang > Rang::Dorf && self.hat(Glockenturm) && !self.bauten.iter().any(|b| b.art == Gaestehaus) {
            // A place counts only while the house is on offer, so the old answer must go first.
            self.plaene.eng = false;
            self.plaene.eng = self.vorhabenplaetze(Gaestehaus).is_empty();
        }
        let bleibt = self.eiserne_taler();
        let ort = self.bauten[0].tuer();
        for v in self.vorhaben() {
            let Vorhaben::Bau(a) = v else { continue };
            let preis = a.taler();
            let (neu, reicht) = (!self.plaene.gesagt.contains(&a), self.taler >= preis + bleibt && !self.plaene.bezahlbar.contains(&a));
            if neu && (reicht || a != Stadtkirche && self.taler >= preis / 2) {
                self.plaene.gesagt.push(a);
                if !reicht {
                    return self.melde(Was::Vorhaben(a), ort);
                }
            }
            if reicht {
                self.plaene.bezahlbar.push(a);
                // One idea an hour, also when the chest is full.
                return self.melde(Was::Bezahlbar(a), ort);
            }
        }
    }
    /// Nothing done yet: the master gives the money back, if with a sigh.
    pub(crate) fn vorhaben_zurueck(&mut self, id: u32) {
        if let Some(b) = self.bau(id).filter(|b| b.art.vorhaben() && b.stufe == 0 && b.fortschritt() <= 0. && !b.abriss()) {
            let n = b.art.taler();
            self.bucht(crate::kasse::Posten::Bauen, n);
        }
    }
}
