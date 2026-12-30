//! Tearing down gets a moment to think it over, and can be taken back whole.
use crate::{Art::*, *};
use serde::{Deserialize, Serialize};

/// So long nothing happens to the house, in seconds of the game.
pub const BEDENKZEIT: f64 = 16.;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Abbruch {
    pub bau: u32,
    pub seit: f64,
    pub laeuft: bool,
    /// Who lived and worked there: families, and people with their house and whether they were set there by hand.
    haushalte: Vec<u32>,
    arbeiter: Vec<(u32, u32, bool)>,
}
/// What hangs on a house.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folgen {
    pub leute: usize,
    pub haende: usize,
    pub zurueck: Vorrat,
    pub anbauten: usize,
}

impl Welt {
    /// The house and what leans on it. What only belongs to it and stands somewhere else stays.
    pub(crate) fn mit_anbauten(&self, id: u32) -> Vec<u32> {
        if self.bau(id).is_none() {
            return vec![];
        }
        let mut alle = vec![id];
        let mut i = 0;
        while i < alle.len() {
            let haus = self.bau(alle[i]).unwrap();
            for b in &self.bauten {
                if b.an == Some(haus.id) && abstand(b.ort, haus.ort) <= b.art.plan().weit + 3. && !alle.contains(&b.id) {
                    alle.push(b.id);
                }
            }
            i += 1;
        }
        alle
    }
    /// A workshop whose house is gone belongs to the nearest other one with room, as soon as there is one. It works all the same meanwhile.
    pub(crate) fn anbauten_hoert(&mut self) {
        self.anhaengen();
    }
    fn anhaengen(&mut self) {
        for i in 0..self.bauten.len() {
            let b = &self.bauten[i];
            if !b.art.anbau() || b.abriss() || b.an.is_some_and(|id| self.bau(id).is_some()) {
                continue;
            }
            let frei = |h: &&Bau| {
                h.fertig()
                    && b.art.plan().an.contains(&h.art)
                    && (!matches!(b.art, Hopfengarten | Kelter) || abstand(h.ort, b.ort) <= b.art.plan().weit)
                    && self.bauten.iter().filter(|x| x.an == Some(h.id)).count() < bauen::ANBAUTEN
            };
            let neu = self.bauten.iter().filter(frei).min_by(|x, y| abstand(x.ort, b.ort).total_cmp(&abstand(y.ort, b.ort))).map(|h| h.id);
            self.bauten[i].an = neu;
        }
    }
    pub fn abriss_folgen(&self, id: u32) -> Folgen {
        let alle = self.mit_anbauten(id);
        let mut f = Folgen {
            leute: self.haushalte.iter().filter(|h| h.haus == Some(id)).map(|h| self.leute.iter().filter(|m| m.haushalt == h.id && m.haltung != Haltung::Tot).count()).sum(),
            haende: self.leute.iter().filter(|m| m.arbeit.is_some_and(|a| alle.contains(&a))).count(),
            anbauten: alle.len().saturating_sub(1),
            ..Folgen::default()
        };
        for b in alle.iter().filter_map(|&i| self.bau(i)) {
            b.lager.paare().for_each(|(w, n)| f.zurueck[w] += n);
            b.verbaut().abriss_ertrag(&mut f.zurueck);
        }
        f
    }
    /// Lived in, worked in or full: worth a second look.
    pub fn will_frage(&self, id: u32) -> bool {
        self.bau(id).is_some_and(|b| b.fertig()) && {
            let f = self.abriss_folgen(id);
            f.leute + f.haende + f.anbauten > 0 || self.mit_anbauten(id).iter().any(|&i| self.bau(i).is_some_and(|b| b.lager.summe() > 0))
        }
    }
    /// The last house to go that can still be kept as it is, and how much of the time is left.
    pub fn widerruf(&self) -> Option<(u32, f32)> {
        let a = self.abbrueche.iter().rfind(|a| !a.laeuft)?;
        Some((a.bau, (1. - self.her(a.seit) / BEDENKZEIT).clamp(0., 1.) as f32))
    }
    /// Marked, but nobody has touched it yet.
    pub fn wird_abgerissen(&self, id: u32) -> bool {
        self.abbrueche.iter().any(|a| a.bau == id && !a.laeuft)
    }
    /// The castle stays, and so does a church once people pray in it.
    pub fn reissbar(&self, id: u32) -> bool {
        self.bau(id).is_some_and(|b| (b.art != Burg || b.id != self.bauten[0].id) && (b.kirche.is_none() || b.stufe == 0))
    }
    /// Down with it, or back again.
    pub(crate) fn abreissen(&mut self, id: u32) -> Result<(), bauen::Nein> {
        // A road is given up as a whole, or laid back as a whole.
        if let Some(b) = self.bau(id).filter(|b| b.art == Weg) {
            let (zug, weg) = (b.an.unwrap_or(b.id), !b.abriss());
            let mut stuecke = vec![];
            for b in self.bauten.iter_mut().filter(|b| b.art == Weg && b.an.unwrap_or(b.id) == zug) {
                if weg {
                    b.abriss_beginnen()
                } else {
                    b.abriss_absagen()
                }
                stuecke.push(b.id);
            }
            if weg {
                stuecke.iter().for_each(|&id| self.raeume_bau(id, false));
                stuecke.retain(|&id| self.bau(id).is_some_and(Bau::unberuehrt));
                self.bauten_fort(&stuecke);
            }
            return Ok(());
        }
        let Some(b) = self.bau(id).filter(|_| self.reissbar(id)) else { return Err(bauen::Nein::Gesperrt) };
        // What leans on a house that goes only stays together with it.
        if let Some(h) = b.an.filter(|_| b.abriss()) {
            match self.bau(h) {
                Some(h) if h.abriss() => return self.abreissen(h.id),
                None => return Err(bauen::Nein::Gesperrt),
                _ => {}
            }
        }
        // Where nothing stands yet there is nothing to take down: the site is gone at once, and what was carried there lies beside it.
        if !b.abriss() && (b.unberuehrt() || b.baugrube()) {
            self.grube_raeumen(id);
            return Ok(());
        }
        let (fertig, weg) = (b.fertig(), b.abriss());
        if let Some(i) = self.abbrueche.iter().position(|a| a.bau == id) {
            let a = self.abbrueche.remove(i);
            if a.laeuft {
                self.behalten(a);
            }
        } else if weg {
            self.behalten(Abbruch { bau: id, ..Abbruch::default() });
        } else {
            self.abbrueche.push(Abbruch { bau: id, seit: self.zeit, ..Abbruch::default() });
            if !fertig {
                self.abbruch_beginnt(id);
            }
        }
        Ok(())
    }
    pub(crate) fn grube_raeumen(&mut self, id: u32) {
        if let Some(b) = self.bau_mut(id) {
            let heil = b.heraus(0);
            heil.into_iter().for_each(|w| self.buch.rein[w as usize] += 1);
        }
        self.bauten_fort(&[id]);
    }
    fn abbruch_beginnt(&mut self, id: u32) {
        self.herberge_raeumen(id);
        let alle = self.mit_anbauten(id);
        let haushalte = self.haushalte.iter_mut().filter(|h| h.haus == Some(id));
        let haushalte = haushalte.map(|h| (h.haus = None, h.id).1).collect();
        let arbeiter = self.leute.iter().filter_map(|m| m.arbeit.filter(|a| alle.contains(a)).map(|a| (m.id, a, m.fest))).collect();
        for i in alle {
            self.bau_mut(i).unwrap().abriss_beginnen();
        }
        if let Some(a) = self.abbrueche.iter_mut().find(|a| a.bau == id) {
            (a.laeuft, a.haushalte, a.arbeiter) = (true, haushalte, arbeiter);
        }
        self.hof_geaendert();
    }
    /// The boards stay up, and whoever has found nothing else comes back.
    fn behalten(&mut self, mut a: Abbruch) {
        let alle = self.mit_anbauten(a.bau);
        // Sheds that were to go by themselves stay as well.
        for x in self.abbrueche.extract_if(.., |x| alle.contains(&x.bau)) {
            a.arbeiter.extend(x.arbeiter);
        }
        for i in alle {
            self.bau_mut(i).unwrap().abriss_absagen();
        }
        // A partly dismantled home goes through the usual allocation once it is rebuilt.
        if self.bau(a.bau).is_some_and(Bau::fertig)
            && !self.bewohnt(a.bau)
            && let Some(h) = self.haushalte.iter_mut().find(|h| h.haus.is_none() && a.haushalte.contains(&h.id))
        {
            h.haus = Some(a.bau);
        }
        for (m, b, fest) in a.arbeiter {
            if self.bau(b).is_some_and(|h| self.haende(b) < h.art.plan().haende.max(1) as usize)
                && let Some(m) = self.leute.iter_mut().find(|x| x.id == m && x.arbeit.is_none() && x.tot().is_none() && !x.fort)
            {
                (m.arbeit, m.fest) = (Some(b), fest);
            }
        }
        self.hof_geaendert();
    }
    /// Gone for good, and nothing may name them any more. Goods left inside lie before the door.
    pub(crate) fn bauten_fort(&mut self, weg: &[u32]) {
        for &id in weg {
            self.raeume_bau(id, true);
            let Some(b) = self.bau(id) else { continue };
            let (tuer, rest) = (b.tuer(), b.lager);
            for (w, n) in rest.paare() {
                self.lege_dazu(tuer, w, n);
            }
        }
        self.bauten.retain(|b| !weg.contains(&b.id));
        self.anhaengen();
        self.zuerst = self.zuerst.filter(|id| !weg.contains(id));
        for h in &mut self.haushalte {
            h.haus = h.haus.filter(|id| !weg.contains(id));
        }
        self.hof_geaendert();
    }
    pub(crate) fn abbruch_schritt(&mut self) {
        if self.abbrueche.is_empty() {
            return;
        }
        let bauten = &self.bauten;
        self.abbrueche.retain(|a| bauten.binary_search_by_key(&a.bau, |b| b.id).is_ok());
        let faellig: Vec<u32> = self.abbrueche.iter().filter(|a| !a.laeuft && self.her(a.seit) >= BEDENKZEIT).map(|a| a.bau).collect();
        faellig.into_iter().for_each(|id| self.abbruch_beginnt(id));
    }
}

impl Vorrat {
    pub(crate) fn abriss_ertrag(self, ertrag: &mut Vorrat) {
        // Every third piece breaks, see `Wirkung::Abtragen`.
        let mut rest = self;
        while let Some((w, _)) = rest.paare().last() {
            rest[w] -= 1;
            ertrag[w] += (rest.summe() % 3 != 0) as u16;
        }
    }
}
