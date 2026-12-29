//! What there is to get in their village, who carries it, and what of it is left lying.
use super::zug::{Beutewunsch, Zug, Zugstand};
use super::{Herrschaft, Seite, Tat};
use crate::bauen::{Art, Art::*};
use crate::bulle::KALB;
use crate::leute::{Fuhre, Mensch, Rolle};
use crate::raub::VERBRANNT;
use crate::{Ort, Vorrat, Ware, Welt, abstand};

/// So much of it can be found, the rest stays where it is.
const FINDET: f32 = 2. / 3.;
/// Of the chest in the castle a quarter, and a little less for each stage of the wall round it.
const TRUHE: f32 = 0.25;
const JE_STUFE: f32 = 0.03;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Last {
    Truhe(i32),
    Tier,
    Ware(Ware, u16),
}
impl Herrschaft {
    /// What the next one carries out of this door, after so much has gone already.
    pub(super) fn naechste_last(&self, art: Art, wunsch: Beutewunsch, weg: (&Vorrat, i32, u16)) -> Option<Last> {
        let b = &self.buch;
        // What part of grain, goods and beasts is behind this door, and whether the chest is.
        let (korn, waren, tiere, truhe) = match art {
            Lager => (1., 1., 0., false),
            Bauernhof => (0.6, 0., 1., false),
            Weide => (0., 0., 1., false),
            Acker => (0.08, 0., 0., false),
            Burg => (0.4, 0.5, 0., true),
            Handwerkerhaus | Taverne => (0.05, 0.6, 0., false),
            Wohnhaus => (0.06, 0., 0., false),
            _ => (0., 0., 0., false),
        };
        let will = |w| wunsch == w || wunsch == Beutewunsch::Alles;
        // What has gone counts as if it were still there, or a third of a third would be left in the end.
        let da = |jetzt: f32, weg: u16, teil: f32| ((jetzt + weg as f32) * FINDET * teil) as u16;
        if will(Beutewunsch::Taler) && truhe && weg.1 == 0 {
            let n = (b.taler * (TRUHE - JE_STUFE * b.mauer as f32)) as i32;
            if n > 0 {
                return Some(Last::Truhe(n));
            }
        }
        if will(Beutewunsch::Vieh) && da(b.vieh, weg.2, tiere) > weg.2 {
            return Some(Last::Tier);
        }
        // Whoever came for the chest does not go home with empty hands either.
        if !matches!(wunsch, Beutewunsch::Vieh) {
            for (w, n) in [(self.wesen.ueberfluss, da(b.waren, weg.0[self.wesen.ueberfluss], waren)), (Ware::Korn, da(b.essen, weg.0[Ware::Korn], korn))] {
                let n = n.saturating_sub(weg.0[w]).min(w.last());
                if n > 0 {
                    return Some(Last::Ware(w, n));
                }
            }
        }
        None
    }
    /// What so many people bring home if nothing comes in between.
    pub(super) fn beute_fuer(&self, art: Art, wunsch: Beutewunsch, leute: usize) -> (Vorrat, i32, u16) {
        let (mut v, mut taler, mut tiere) = (Vorrat::default(), 0, 0);
        let mut h = self.clone();
        for _ in 0..leute {
            let Some(last) = h.naechste_last(art, wunsch, (&v, taler, tiere)) else { break };
            h.nimm(last);
            match last {
                Last::Truhe(n) => taler = n,
                Last::Tier => tiere += 1,
                Last::Ware(w, n) => v[w] += n,
            }
        }
        (v, taler, tiere)
    }
    /// All of it at once, for somebody who came when we were not there.
    pub(super) fn beraubt(&mut self, v: &Vorrat, taler: i32, tiere: u16) {
        self.nimm(Last::Truhe(taler));
        (0..tiere).for_each(|_| self.nimm(Last::Tier));
        v.paare().for_each(|(w, n)| self.nimm(Last::Ware(w, n)));
    }
    /// Out of their book.
    fn nimm(&mut self, last: Last) {
        let b = &mut self.buch;
        match last {
            Last::Truhe(n) => b.taler -= n as f32,
            Last::Tier => b.vieh -= 1.,
            Last::Ware(w, n) if w == self.wesen.ueberfluss && b.waren >= n as f32 => b.waren -= n as f32,
            Last::Ware(_, n) => b.essen = (b.essen - n as f32).max(0.),
        }
    }
}
pub(super) fn wert(v: &Vorrat, taler: i32, tiere: u16) -> i32 {
    v.paare().map(|(w, n)| w.wert() * n as i32).sum::<i32>() + taler + tiere as i32 * KALB
}
impl Welt {
    /// One of ours has held a torch to it. That is remembered longer than any sack.
    pub(crate) fn fremd_angezuendet(&mut self, id: u32) {
        let Some((nr, _)) = self.fremder_bau(id) else { return };
        self.herrschaften.zuege.iter_mut().filter(|z| z.ziel == Some(id)).for_each(|z| z.brand = Some(true));
        let h = &mut self.herrschaften.liste[nr as usize];
        let Some(b) = h.dorf.bauten.iter_mut().find(|b| b.id == id && b.brand <= 0. && b.schaden <= 0.) else { return };
        b.brand = 0.25;
        if matches!(b.art, Lager | Bauernhof) {
            h.buch.essen *= 0.75;
        }
        self.tat_merken(nr, Seite::Wir, Tat::Brand, 1.);
    }
    /// Fire over there: it eats for a while, and once nobody strikes at them any more they put it out.
    pub(super) fn fremde_braende(&mut self) {
        let nass = self.himmel().nass(self.uhr()) > 0.3;
        for nr in 0..self.herrschaften.liste.len() {
            // While somebody else is at them they have no hands for buckets either.
            let andere = |z: &Zug| z.von != Seite::Wir && z.gegen == Seite::Herr(nr as u8) && z.stand == Zugstand::Rueckweg && self.her(z.seit) < 120.;
            let ruhig = !self.feindlich(nr as u8) && !self.herrschaften.zuege.iter().any(andere);
            for b in self.herrschaften.liste[nr].dorf.bauten.iter_mut().filter(|b| b.brand > 0.) {
                b.brand = (b.brand + if nass || ruhig { -1. / 45. } else { 1. / 65. }).min(1.);
                b.schaden = (b.schaden + b.brand / 95.).min(VERBRANNT);
                if b.brand <= 0. || b.schaden >= VERBRANNT {
                    b.brand = 0.;
                }
            }
        }
    }
    pub(super) fn zug_last(&self, z: &Zug) -> Option<Last> {
        let Seite::Herr(nr) = z.gegen else { return None };
        let art = z.ziel.and_then(|b| self.fremder_bau(b))?.1.art;
        self.herrschaft(nr)?.naechste_last(art, z.wunsch, (&z.beute, z.taler, z.tiere.len() as u16))
    }
    /// Has his share in his hands, on his back or on a rope.
    pub(super) fn beladen(&self, z: &Zug, m: &Mensch) -> bool {
        m.traegt.is_some() || m.treibt || z.truhe == Some(m.id)
    }
    pub(crate) fn beute_nehmen(&mut self, m: &mut Mensch, id: u32) {
        let Some(k) = self.herrschaften.zuege.iter().position(|z| z.id == id) else { return };
        let z = self.herrschaften.zuege[k].clone();
        let Seite::Herr(nr) = z.gegen else { return };
        if !self.angreifbar(nr) || self.beladen(&z, m) || m.fuhre != Fuhre::Hand {
            return;
        }
        let Some(last) = self.zug_last(&z) else { return };
        self.herrschaften.liste[nr as usize].nimm(last);
        match last {
            Last::Truhe(n) => {
                let z = &mut self.herrschaften.zuege[k];
                (z.taler, z.truhe) = (n, Some(m.id));
            }
            Last::Tier => {
                let t = self.tier_am_strick(m.ort, m.id);
                m.treibt = true;
                self.herrschaften.zuege[k].tiere.push(t);
            }
            Last::Ware(w, n) => {
                m.traegt = Some((w, n));
                self.buch.rein[w as usize] += n as i64;
                self.herrschaften.zuege[k].beute[w] += n;
            }
        }
    }
    /// Everything to the ground, and run.
    pub(super) fn alles_fallen(&mut self, z: &mut Zug) {
        for i in 0..self.leute.len() {
            if self.leute[i].rotte.is_none_or(|r| !z.rotten.contains(&r)) {
                continue;
            }
            self.leute[i].treibt = false;
            if let Some((w, n)) = self.leute[i].traegt.take() {
                let ort = self.leute[i].ort;
                self.lege_dazu(ort, w, n);
            }
        }
        // The purse goes the same way, only that nobody of ours finds it again.
        if let Seite::Herr(nr) = z.gegen
            && let Some(h) = self.herrschaften.liste.get_mut(nr as usize)
        {
            h.buch.taler += std::mem::take(&mut z.taler) as f32;
        }
        z.truhe = None;
        self.tiere_los(z);
    }
    /// The beasts of this raid belong to nobody for the moment.
    fn tiere_los(&mut self, z: &Zug) {
        self.vieh.kaelber.iter_mut().filter(|k| z.tiere.contains(&k.id)).for_each(|k| k.folgt = None);
    }
    /// Goods in the grass and beasts without a rope near a village are theirs again.
    pub(super) fn liegengebliebenes(&mut self, nr: u8, tiere: &mut Vec<u32>) {
        let Some(h) = self.herrschaft(nr) else { return };
        let (platz, ueberfluss) = (h.platz.clone(), h.wesen.ueberfluss);
        let burg = self.bauten[0].ort;
        let dort = |o: Ort| platz.fern(o) < abstand(o, burg);
        let mut korn = 0.;
        let mut waren = 0.;
        let mut raus = vec![];
        self.dinge.retain(|d| {
            let weg = d.verplant == 0 && dort(d.ort);
            if weg {
                *if d.ware == ueberfluss { &mut waren } else { &mut korn } += d.menge as f32;
                raus.push((d.ware, d.menge));
            }
            !weg
        });
        raus.into_iter().for_each(|(w, n)| self.verbrauche(w, n));
        let mut vieh = 0.;
        self.vieh.kaelber.retain(|k| {
            let weg = tiere.contains(&k.id) && k.folgt.is_none() && dort(k.gang.ort);
            vieh += weg as u8 as f32;
            !weg
        });
        tiere.retain(|t| self.vieh.kaelber.iter().any(|k| k.id == *t));
        let b = &mut self.herrschaften.liste[nr as usize].buch;
        (b.essen, b.waren, b.vieh) = (b.essen + korn, b.waren + waren, b.vieh + vieh);
    }
    /// Whoever led a beast and cannot any more hands the rope to somebody with free hands.
    pub(super) fn stricke_pruefen(&mut self, z: &Zug) {
        for t in &z.tiere {
            let Some(k) = self.vieh.kaelber.iter().position(|k| k.id == *t) else { continue };
            let Some(wer) = self.vieh.kaelber[k].folgt else { continue };
            if self.wer(wer).is_some_and(|m| m.tauglich() && m.treibt) {
                continue;
            }
            let ort = self.vieh.kaelber[k].gang.ort;
            let frei = |m: &&mut Mensch| {
                m.rolle == Rolle::Dorf
                    && m.rotte.is_some_and(|r| z.rotten.contains(&r))
                    && m.tauglich()
                    && !m.treibt
                    && m.traegt.is_none()
                    && z.truhe != Some(m.id)
                    && abstand(m.ort, ort) < 25.
            };
            let neu = self.leute.iter_mut().find(frei).map(|m| {
                m.treibt = true;
                m.id
            });
            self.vieh.kaelber[k].folgt = neu;
        }
    }
}
