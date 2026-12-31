//! What a raid costs and how one gets it back: the hoard in the wood, the torch on the roof, the brave one with the pan.
use crate::bauen::Art::*;
use crate::bauen::Weise;
use crate::ereignis::Ereignis;
use crate::kampf::{Bande, HIEB};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::truppe::{Beutel, Vorsorge};
use crate::welt::{Stelle, Was};
use crate::{Bau, Ort, Ware::*, Welt, abstand};
use std::collections::VecDeque;

type Plan = VecDeque<Tun>;
/// A band makes its fire at least so far from every house and wall.
const FERN: f32 = 45.;
/// Nearer than this nobody would dare to sit and count the loot.
const RASTBAR: f32 = 30.;
/// What they can shoulder when they leave for good, in loads.
const SACK: u16 = 3;
/// From the feet to what the hands put down.
const GRIFF: f32 = 0.5;
/// So far off the hunters wait for each other.
const SAMMELN: f32 = 24.;
/// People with buckets at one fire.
pub const LOESCHER: usize = 5;
/// By day more of them dare to come along.
const GABELN: usize = 6;
/// Mended by one board.
pub const JE_BRETT: f32 = 0.25;
/// More than this never burns: the walls stand.
pub const VERBRANNT: f32 = 0.9;

/// So near a fight nobody of the band looks away.
const BEISTAND: f32 = 12.;
/// So long nobody takes the place of the fallen.
const SCHRECK: f32 = 6.;
/// So far from the enemy he keeps. Nearer, and the wounded could not get away any more (`verwundet`).
const BEISEITE: f32 = 3.2;

/// What made them turn round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Umkehr {
    Mauer,
    Wache,
    Gabeln,
    Hell,
}

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
/// Where his hands come down.
fn hand(m: &Mensch) -> Ort {
    [m.ort[0] + GRIFF * m.blick.sin(), m.ort[1] + GRIFF * m.blick.cos()]
}
/// Where one stands in front of a heap, with the fire behind.
fn davor(haufen: Ort, feuer: Ort) -> Ort {
    let l = abstand(haufen, feuer).max(0.1);
    [haufen[0] + (feuer[0] - haufen[0]) / l * GRIFF, haufen[1] + (feuer[1] - haufen[1]) / l * GRIFF]
}
impl Bande {
    /// Sits at its fire and wants nothing from anybody just now.
    pub fn ruht(&self) -> bool {
        self.lager.is_some() || self.rast || self.wartet
    }
    /// Lives in the wood and is no danger to anybody's life, as long as nobody goes there.
    pub fn haust(&self) -> bool {
        self.bleibt && !self.verfolgt && !self.verjagt
    }
}
impl Welt {
    /// The first time they come to a small village they only try their luck.
    pub fn schont(&self) -> bool {
        self.geschichte.ueberfaelle < 2 && (self.tag() < 20 || self.haushalte.len() < 9)
    }
    /// So few, and so new to it, that two forks are enough to turn them round.
    pub fn feige(&self, koepfe: u16) -> bool {
        self.schont() && koepfe <= 4
    }
    pub fn rastbar(&self, start: Ort) -> bool {
        self.bauten.iter().filter(|b| b.art != Weg).all(|b| abstand(b.ort, start) > RASTBAR)
    }
    /// A clearing with trees around it, out of sight of the village, and somewhere one gets to on foot.
    pub fn versteck(&mut self) -> Ort {
        let wurf = self.zufall.zahl();
        self.versteck_nach(wurf)
    }
    /// One throw for the whole valley, so that an evening without robbers leaves the dice as they were.
    /// As far off as this, but on the far side of the village: from there the second lot comes with a ladder.
    pub(crate) fn andere_seite(&self, von: Ort) -> Option<Ort> {
        let mitte = self.bauten[0].ort;
        let weit = abstand(von, mitte);
        let weg = (von[0] - mitte[0]).atan2(von[1] - mitte[1]) + std::f32::consts::PI;
        let hin = self.karte.von_hier(von);
        let haus: Vec<Ort> = self.bauten.iter().filter(|b| b.art != Weg).map(|b| b.ort).collect();
        let da =
            |o: &Ort| self.land.feld(*o).is_some_and(|f| hin[f]) && self.karte.frei(*o) && !self.drinnen(*o) && !self.land.nass(*o) && haus.iter().all(|&h| abstand(h, *o) > 26.);
        (0..11 * 14)
            .map(|k| {
                (weg + [0., 0.2, -0.2, 0.4, -0.4, 0.6, -0.6, 0.8, -0.8, 1., -1.][k / 14], weit + [0., 5., -5., 10., -10., 15., -15., 20., -20., 25., -25., 30., -30., -35.][k % 14])
            })
            .map(|(w, r)| [mitte[0] + r * w.sin(), mitte[1] + r * w.cos()])
            .find(da)
    }
    pub(crate) fn versteck_nach(&self, wurf: f32) -> Ort {
        let streu = |k: usize| {
            let x = (k as u32 ^ wurf.to_bits()).wrapping_mul(0x9E37_79B1);
            let x = (x ^ x >> 15).wrapping_mul(0x85EB_CA77);
            (x ^ x >> 13) as f32 / u32::MAX as f32
        };
        let hin = self.karte.von_hier(self.eingang());
        let wald: Vec<Ort> = self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.4).map(|b| b.ort).collect();
        let haus: Vec<Ort> = self.bauten.iter().filter(|b| b.art != Weg).map(|b| b.ort).collect();
        let lager: Vec<Ort> = self.land.gebiete.iter().filter_map(|g| g.lager).collect();
        for fern in [FERN, 38., RASTBAR + 2.] {
            let mut best: Option<(f32, Ort)> = None;
            for k in 0..37 * 37 {
                let o = [(k % 37) as f32 * 6. - 108.5, (k / 37) as f32 * 6. - 108.5];
                let eben = |p: Ort| self.land.feld(p).is_some_and(|f| hin[f]) && self.land.y(p) > 0.4 && !self.land.nass(p);
                if ![[0., 0.], [2.5, 0.], [-2.5, 0.], [0., 2.5], [0., -2.5]].iter().all(|d| eben([o[0] + d[0], o[1] + d[1]])) || self.land.steil(o) > 0.3 {
                    continue;
                }
                let d = haus.iter().map(|&h| abstand(h, o)).fold(f32::MAX, f32::min);
                if d < fern || lager.iter().any(|&l| abstand(l, o) < 35.) || wald.iter().any(|&b| abstand(b, o) < 2.9) {
                    continue;
                }
                let dicht = wald.iter().filter(|&&b| abstand(b, o) < 10.).count().min(14) as f32;
                let wert = dicht * 2. - (d - fern) * 0.6 + streu(k) * 16.;
                if best.is_some_and(|b| wert <= b.0) {
                    continue;
                }
                // Nobody lights a fire in a bush, or sits down in one, if there is another place.
                let eng = self.land.buesche.iter().map(|b| abstand(b.0, o) - b.1).fold(f32::MAX, f32::min);
                let wert = wert
                    - if eng < 0.9 {
                        14.
                    } else if eng < 2.4 {
                        5.
                    } else {
                        0.
                    };
                if best.is_none_or(|b| wert > b.0) {
                    best = Some((wert, o));
                }
            }
            if let Some((_, o)) = best {
                return o;
            }
        }
        self.eingang()
    }
    /// Out of the valley, the short way.
    pub(crate) fn talrand(&self, von: Ort) -> Ort {
        let hin = self.karte.von_hier(von);
        let rand = |o: &Ort| self.land.raster.zum_rand(*o) < 6.;
        (0..self.land.felder()).filter(|&f| hin[f]).map(|f| self.land.ort(f)).filter(rand).min_by(|a, b| abstand(*a, von).total_cmp(&abstand(*b, von))).unwrap_or(self.eingang())
    }
    pub(crate) fn im_zug(&self, m: &Mensch) -> bool {
        m.posten.is_some() && self.verfolgung()
    }
    /// Our people are after a band that has the loot.
    pub fn verfolgung(&self) -> bool {
        self.banden.iter().any(|b| b.rast && b.verfolgt)
    }
    pub(crate) fn raeuber_rastet(&self, m: &Mensch) -> bool {
        matches!(m.rolle, Rolle::Raeuber(b) if self.banden.iter().any(|x| x.id == b && x.rast))
    }
    /// They never take the last: a third of everything stays, and half of what one eats.
    pub(crate) fn darf_weg(&self, b: &Bande, w: crate::Ware) -> bool {
        let rest = b.vorher[w] as u32;
        let hand: u32 = self
            .leute
            .iter()
            .filter(|m| matches!(m.rolle, Rolle::Raeuber(_)))
            .flat_map(|m| m.plan())
            .map(|t| if let Tun::Tu(_, _, Wirkung::Nimm(_, x, n)) = t { if *x == w { *n as u32 } else { 0 } } else { 0 })
            .sum();
        self.bestand(w) > hand + if w.essbar() { rest / 2 } else { rest / 3 }
    }

    // The hoard

    /// Where they pile it up: on the open side of the fire.
    pub(crate) fn hortplatz(&self, feuer: Ort) -> Ort {
        let w = self.lagerstaemme(feuer)[0] + 4.1;
        let auf = |w: f32, r: f32| [feuer[0] + r * w.sin(), feuer[1] + r * w.cos()];
        // Where one can stand in front of it with a sack.
        let gut = |w: f32| [2.4, 3.9].iter().all(|&r| self.karte.gut(auf(w, r))) && [-0.35, 0.35].iter().all(|q| self.karte.gut(auf(w + q, 2.5)));
        let w = (0..20).map(|k| w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.31 } else { -0.31 }).find(|&w| gut(w)).unwrap_or(w);
        auf(w, 3.9)
    }
    /// The next free place of the pile, from its middle outwards, where one can stand in front of it.
    fn haufenplatz(&self, feuer: Ort, belegt: &[Ort]) -> Ort {
        let mitte = self.hortplatz(feuer);
        let ort = |k: usize| {
            let (a, r) = (k as f32 * 2.399, 0.8 * (k as f32).sqrt());
            [mitte[0] + r * a.sin(), mitte[1] + r * a.cos()]
        };
        let frei = |o: &Ort| belegt.iter().all(|&b| abstand(b, *o) > 0.75);
        (0..60).map(ort).filter(frei).find(|&o| self.karte.gut(davor(o, feuer))).or_else(|| (0..200).map(ort).find(frei)).unwrap_or(mitte)
    }
    /// Heap by heap, what lies there: where they put it down, and what no hand has put there in the gaps.
    pub fn hortlage(&self, b: &Bande) -> Vec<(crate::Ware, Ort, u16)> {
        let mut v = vec![];
        for (w, n) in b.hort.paare() {
            let mut rest = n;
            for &(_, o, k) in b.haufen.iter().filter(|h| h.0 == w) {
                let teil = k.min(rest);
                v.extend((teil > 0).then_some((w, o, teil)));
                rest -= teil;
            }
            while rest > 0 {
                let teil = rest.min(w.last());
                let belegt: Vec<Ort> = v.iter().chain(&b.haufen).map(|x| x.1).collect();
                v.push((w, self.haufenplatz(b.start, &belegt), teil));
                rest -= teil;
            }
        }
        v
    }
    /// Which heaps the others are on their way to, to put something there or to take it.
    fn haufen_vergeben(&self, m: &Mensch) -> Vec<Ort> {
        let zum = |x: &Mensch| {
            // Bent over one already.
            if matches!(x.plan().front(), Some(Tun::Tu(_, _, Wirkung::Beiseite))) {
                return Some(hand(x));
            }
            if let (Some(Tun::Tu(_, _, Wirkung::Schultern)), Rolle::Raeuber(b)) = (x.plan().front(), x.rolle) {
                let lage = self.banden.iter().find(|y| y.id == b).map(|b| self.hortlage(b)).unwrap_or_default();
                return lage.iter().map(|h| h.1).min_by(|p, q| abstand(*p, hand(x)).total_cmp(&abstand(*q, hand(x))));
            }
            x.plan().iter().zip(x.plan().iter().skip(1)).find_map(|t| match t {
                (Tun::Schau(o), Tun::Tu(_, _, Wirkung::Beiseite | Wirkung::Schultern)) => Some(*o),
                _ => None,
            })
        };
        self.leute.iter().filter(|x| x.rolle == m.rolle && x.id != m.id).filter_map(zum).collect()
    }
    /// To the pile with it, everybody to a free place of it.
    pub(crate) fn zum_haufen(&self, m: &Mensch, b: &Bande, p: &mut Plan, eilt: bool) {
        let belegt: Vec<Ort> = self.hortlage(b).into_iter().map(|x| x.1).chain(self.haufen_vergeben(m)).collect();
        let h = self.haufenplatz(b.start, &belegt);
        let o = davor(h, b.start);
        p.extend([if eilt { Tun::Renn(o) } else { Tun::Geh(o) }, Tun::Schau(h), Tun::Tu(Haltung::Ablegen, 1.8, Wirkung::Beiseite)]);
    }
    /// The heap somebody of the band bends down for, and what of it he takes on his back.
    pub fn schultert(&self, m: &Mensch) -> Option<(crate::Ware, Ort, u16)> {
        let (Rolle::Raeuber(b), Some(Tun::Tu(_, _, Wirkung::Schultern)), None) = (m.rolle, m.plan().front(), m.traegt()) else { return None };
        self.greift(m, b).filter(|x| abstand(x.1, m.ort) < 1.5)
    }
    fn greift(&self, m: &Mensch, bande: u32) -> Option<(crate::Ware, Ort, u16)> {
        let b = self.banden.iter().find(|x| x.id == bande)?;
        // Nobody takes from under another one's hands.
        let vergeben = self.haufen_vergeben(m);
        let mut lage = self.hortlage(b);
        lage.retain(|x| vergeben.iter().all(|&v| abstand(v, x.1) > 0.3));
        let &(w, o, _) = lage.iter().min_by(|x, y| abstand(x.1, hand(m)).total_cmp(&abstand(y.1, hand(m))))?;
        Some((w, o, lage.iter().filter(|x| x.0 == w).map(|x| x.2).sum::<u16>().min(w.last() * SACK)))
    }
    /// The night's work is done: back to the fire with it, and there they stay till the evening.
    pub(crate) fn zum_feuer(&mut self, m: &mut Mensch, b: &Bande, p: &mut Plan) {
        let w = m.id as f32 * 2.4;
        let platz = [b.start[0] + 2.4 * w.sin(), b.start[1] + 2.4 * w.cos()];
        // Their camp lies in the open: whoever is off is off over the hills.
        let fort = |w: &Self| if b.herr.is_some() { w.talrand(b.start) } else { b.start };
        if !self.rastbar(b.start) {
            p.extend([Tun::Renn(fort(self)), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        } else if m.traegt().is_some() {
            self.zum_haufen(m, b, p, true);
        } else if abstand(m.ort, b.start) > 9. {
            p.extend([Tun::Renn(platz), Tun::Schau(b.start), tu(Haltung::Stehen, 0.4)]);
        } else if b.hort.summe() == 0 && b.truhe <= 0 && !self.leute.iter().any(|x| x.rolle == m.rolle && x.traegt().is_some()) {
            p.extend(b.herr.map(|_| Tun::Geh(fort(self))));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort));
        } else {
            self.am_lagerfeuer(m, b, p);
        }
    }
    /// A band with loot, by day: some sleep, some brag. When the spears come they reach for the clubs, at dusk they leave for good.
    pub(crate) fn rast_plan(&mut self, m: &mut Mensch, b: &Bande, p: &mut Plan) {
        if b.verjagt {
            p.extend([Tun::Renn(self.talrand(b.start)), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            return;
        }
        let nah = self
            .leute
            .iter()
            .filter(|x| x.drin.is_none() && x.gegner.is_none() && self.ist_wache(x))
            .map(|x| (abstand(x.ort, m.ort), x.ort))
            .filter(|x| x.0 < 13.)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, o)) = nah {
            if d > 1.6 {
                let t = 1.2 / d;
                p.push_back(Tun::Renn([o[0] + (m.ort[0] - o[0]) * t, o[1] + (m.ort[1] - o[1]) * t]));
            } else {
                p.extend([Tun::Schau(o), tu(Haltung::Stehen, 0.6)]);
            }
            return;
        }
        let h = self.stunde();
        if b.gemeldet && !b.bleibt && (b.entlassen && !b.verfolgt || !(4. ..if b.verfolgt { 20. } else { 18.3 }).contains(&h)) {
            if m.traegt().is_none() && b.hort.summe() > 0 {
                // The dearest first, and nobody bends down where another one does already.
                let vergeben = self.haufen_vergeben(m);
                let wert = |w: crate::Ware| w.wert() * b.hort[w].min(w.last() * SACK) as i32;
                let frei = self.hortlage(b).into_iter().filter(|x| vergeben.iter().all(|&v| abstand(v, x.1) > 0.3));
                match frei.max_by_key(|&(w, o, _)| (wert(w), -(abstand(o, m.ort) * 10.) as i32)) {
                    Some((_, h, _)) => p.extend([Tun::Geh(davor(h, b.start)), Tun::Schau(h), Tun::Tu(Haltung::Heben, 2.4, Wirkung::Schultern)]),
                    None => p.push_back(tu(Haltung::Stehen, 1.2)),
                }
            } else {
                p.extend([Tun::Geh(self.talrand(b.start)), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            }
            return;
        }
        if m.traegt().is_some() {
            return self.zum_feuer(m, b, p);
        }
        // It has been a long night.
        if m.id % 3 == 0 && (4. ..12.).contains(&h) {
            let w = m.id as f32 * 2.4;
            p.extend([Tun::Geh([b.start[0] + 3.6 * w.sin(), b.start[1] + 3.6 * w.cos()]), tu(Haltung::Liegen, 40.)]);
            return;
        }
        self.am_lagerfeuer(m, b, p);
    }
    /// Puts the load down with the others.
    pub(crate) fn zum_hort(&mut self, m: &Mensch, bande: u32, w: crate::Ware, n: u16) {
        if let Some(b) = self.banden.iter_mut().find(|x| x.id == bande) {
            b.hort[w] += n;
            b.haufen.push((w, hand(m), n));
            b.beute += 1;
        }
    }
    pub(crate) fn schultern(&mut self, m: &mut Mensch) {
        let (Rolle::Raeuber(b), None) = (m.rolle, m.traegt()) else { return };
        let Some((w, o, n)) = self.greift(m, b) else { return };
        let vergeben = self.haufen_vergeben(m);
        let Some(b) = self.banden.iter_mut().find(|x| x.id == b) else { return };
        b.hort.nimm(w, n);
        b.geholt += n;
        // His heap first, then the next ones of the same.
        let mut rest = n;
        b.haufen.sort_by(|x, y| abstand(x.1, o).total_cmp(&abstand(y.1, o)));
        for h in b.haufen.iter_mut().filter(|h| h.0 == w && vergeben.iter().all(|&v| abstand(v, h.1) > 0.3)) {
            let teil = h.2.min(rest);
            (h.2, rest) = (h.2 - teil, rest - teil);
        }
        b.haufen.retain(|h| h.2 > 0);
        m.aufnehmen(w, n);
    }
    /// The hoard lies in the grass, for whoever comes.
    pub(crate) fn hort_liegt(&mut self, b: &mut Bande) -> (u16, i32) {
        let mut stueck = 0;
        for (w, o, n) in self.hortlage(b) {
            let o = if self.karte.gut(o) { o } else { b.start };
            self.lege_hin(o, w, n);
            stueck += n;
        }
        (b.hort, b.haufen) = Default::default();
        let taler = std::mem::replace(&mut b.truhe, -1).max(0);
        if taler > 0 {
            self.naechste += 1;
            self.beutel.push(Beutel { id: self.naechste, ort: [b.start[0] + 0.9, b.start[1] + 0.4], taler });
        }
        (stueck, taler)
    }
    /// The last of them is gone. Either we have it back, or they are over the hills with it.
    pub(crate) fn hort_zu_ende(&mut self, b: &mut Bande) {
        let gefallen = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id) && m.tot().is_some()).count();
        if b.verjagt || b.geholt == 0 {
            if !b.verjagt {
                self.zurueckerobert(b);
            }
            self.nach_dem_kampf(gefallen, true, 0);
            return;
        }
        // What nobody could carry stays there.
        let (n, taler) = (b.geholt, b.truhe.max(0));
        b.truhe = -1;
        self.hort_liegt(b);
        self.melde(Was::Verloren(n, taler), b.start);
    }
    /// The loot is ours again: a cheer, and everybody takes home what the arms hold.
    pub(crate) fn zurueckerobert(&mut self, b: &mut Bande) {
        let (n, taler) = self.hort_liegt(b);
        self.melde(Was::Zurueck(n, taler), b.start);
        let mut beutel = self.beutel.iter().filter(|x| abstand(x.ort, b.start) < 25. && self.karte.gut(x.ort)).map(|x| (x.id, x.ort)).collect::<Vec<_>>().into_iter();
        let (start, treff) = (b.start, b.treff);
        let geschickt = |m: &Mensch| m.posten.is_some_and(|p| abstand(p, treff) < 0.1 || abstand(p, start) < 0.1);
        let wer: Vec<u32> = self.leute.iter().filter(|m| geschickt(m)).map(|m| m.id).collect();
        for m in self.leute.iter_mut().filter(|m| wer.contains(&m.id)) {
            (m.posten, m.marsch, m.ziel) = (None, false, None);
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if !m.tauglich() || m.gegner.is_some() || abstand(m.ort, b.start) > 40. || !self.ist_wache(m) {
                continue;
            }
            let ort = m.ort;
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            m.miliz = 0;
            m.einplanen([tu(Haltung::Jubeln, 2.4 + (m.id % 5) as f32 * 0.4)]);
            if let Some((id, o)) = beutel.next() {
                m.einplanen([Tun::Geh(o), Tun::Tu(Haltung::Heben, 1.2, Wirkung::Beutel(id))]);
            }
            let ding = self
                .dinge
                .iter()
                .filter(|d| d.menge > d.verplant && abstand(d.ort, b.start) < 12.)
                .max_by_key(|d| (d.ware.wert(), d.id))
                .map(|d| (d.id, d.ort, d.ware, d.menge - d.verplant));
            if let Some((id, o, w, n)) = ding.filter(|_| m.traegt().is_none())
                && let Some((ziel, _)) = self.senke(ort, w, n)
            {
                let mut q = VecDeque::new();
                self.hole(&mut q, Stelle::Ding(id), o, w, n);
                self.bringe(&mut q, ziel, w, n);
                self.merke(&q, 1);
                m.einplanen(q);
            }
            self.leute[i] = m;
        }
    }
    /// What the village can send after them now: guards, and those who would take a pitchfork.
    pub fn verfolger(&self) -> [usize; 2] {
        [self.dorf().filter(|m| m.arbeit.is_some() && self.ist_wache(m)).count(), self.mutige(GABELN).len()]
    }
    /// How it would probably end, from 0 to 1: heads count twice, spears more than forks, and they are tired.
    pub fn aussicht(&self, id: u32, gabeln: bool) -> f32 {
        let [_, mutige] = self.verfolger();
        let (mut n, mut kraft) = (0., 0.);
        for m in self.dorf().filter(|m| self.ist_wache(m) && m.miliz == 0 && m.tauglich()) {
            (n, kraft) = (n + 1., kraft + if self.bewaffnet(m) { 2.2 } else { 0.45 });
        }
        if gabeln {
            (n, kraft) = (n + mutige as f32, kraft + mutige as f32 * 0.45);
        }
        let sie = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none()).map(|m| self.staerke(m)).sum::<f32>();
        let koepfe = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none()).count() as f32;
        n * kraft / (n * kraft + koepfe * sie).max(0.1)
    }
    pub fn nachsetzen_moeglich(&self) -> bool {
        (4.5..18.).contains(&self.stunde())
    }
    /// Not worth a sore head: they shoulder it and are gone.
    pub(crate) fn ziehen_lassen(&mut self, id: u32) -> bool {
        let Some(b) = self.banden.iter_mut().find(|b| b.id == id && b.rast && !b.bleibt && !b.verfolgt && !b.verjagt && !b.entlassen) else { return false };
        (b.entlassen, b.gemeldet) = (true, true);
        true
    }
    /// After them. They meet out of sight of the camp and go in together.
    pub(crate) fn nachsetzen(&mut self, id: u32, gabeln: bool) -> bool {
        let Some(k) = self.banden.iter().position(|b| b.id == id && b.rast && !b.verfolgt && !b.verjagt) else { return false };
        if !self.nachsetzen_moeglich() {
            return false;
        }
        let mut wer: Vec<u32> = self.dorf().filter(|m| self.ist_wache(m)).map(|m| m.id).collect();
        if gabeln {
            let ids = self.mutige(GABELN);
            let tag = self.tag() + 1;
            for m in self.leute.iter_mut().filter(|m| ids.contains(&m.id)) {
                m.miliz = tag;
            }
            self.verschlafen.extend(ids.iter().map(|&i| (i, tag)));
            wer.extend(ids);
        }
        if wer.is_empty() {
            return false;
        }
        let (start, burg) = (self.banden[k].start, self.bauten[0].tuer());
        let weg = self.karte.suche(burg, start).unwrap_or_default();
        let treff = weg.iter().rev().copied().find(|&o| abstand(o, start) > SAMMELN).unwrap_or(burg);
        // Between two corners of the way they may be far apart: come up to the right distance.
        let d = abstand(treff, start).max(0.1);
        let naeher = [start[0] + (treff[0] - start[0]) * SAMMELN / d, start[1] + (treff[1] - start[1]) * SAMMELN / d];
        let treff = if self.karte.gut(naeher) { naeher } else { treff };
        let b = &mut self.banden[k];
        (b.verfolgt, b.angriff, b.treff) = (true, false, treff);
        for i in 0..self.leute.len() {
            if wer.contains(&self.leute[i].id) {
                let mut m = std::mem::take(&mut self.leute[i]);
                self.verwerfen(&mut m);
                (m.posten, m.ziel, m.marsch, m.drin) = (Some(treff), None, true, None);
                self.leute[i] = m;
            }
        }
        true
    }

    /// Nobody comes unannounced, wherever they have come from: the horn, and where they are making for.
    pub(crate) fn verkuenden(&mut self) {
        if self.banden.iter().all(|b| b.verkuendet || !b.stuermt()) {
            return;
        }
        self.alarmieren();
        let alle: u16 = self.banden.iter().filter(|b| !b.verkuendet && b.stuermt()).map(|b| b.koepfe).sum();
        for k in 0..self.banden.len() {
            let b = &self.banden[k];
            if b.verkuendet || !b.stuermt() {
                continue;
            }
            // The message leads to the gate they are making for, not to where they came from.
            let hin = b.ziel.and_then(|t| self.bau(t)).map_or(b.start, |t| t.ort);
            // A lord has himself announced.
            let was = if b.zweite { Was::Leiter(b.koepfe) } else { Was::Raeuber(alle) };
            let stumm = b.herr.is_some() || b.land.is_some();
            self.banden[k].verkuendet = true;
            if !stumm {
                self.melde(was, hin);
            }
        }
    }
    /// They stop short, one points at it, and they go home with nothing. Somebody of ours has seen it and tells it.
    pub(crate) fn umkehren(&mut self, k: usize, warum: Umkehr, ort: Ort) {
        let b = &mut self.banden[k];
        (b.flieht, b.abgezogen) = (true, true);
        let (id, n) = (b.id, b.koepfe);
        self.hinterlassen(id);
        if let Some(name) = self.zeuge(ort, warum) {
            self.melde(Was::Umgekehrt(n, warum, name), ort);
        }
    }
    /// Who has watched them go: a guard rather than others, somebody out of doors rather than behind a window.
    fn zeuge(&mut self, ort: Ort, warum: Umkehr) -> Option<String> {
        let gut = |m: &Mensch| m.rolle == Rolle::Dorf && m.id != 0 && m.wer != Wer::Kind && m.tauglich() && m.gegner.is_none();
        let fern = |m: &Mensch| abstand(m.ort, ort) + if self.ist_wache(m) { 0. } else { 30. } + if m.drin.is_some() { 60. } else { 0. };
        let i = (0..self.leute.len()).filter(|&i| gut(&self.leute[i])).min_by(|&a, &b| fern(&self.leute[a]).total_cmp(&fern(&self.leute[b])))?;
        let m = &self.leute[i];
        // Whoever has frightened them off has his hands full already, and nobody laughs with a robber's nose in his face.
        let frei = m.drin.is_none()
            && m.hoch <= 0.
            && m.traegt().is_none()
            && m.fuhre == Fuhre::Hand
            && (7. ..45.).contains(&abstand(m.ort, ort))
            && !matches!(m.plan().front(), Some(Tun::Renn(_)));
        if frei && matches!(warum, Umkehr::Mauer | Umkehr::Hell) {
            self.neu_planen(i);
            self.leute[i].einplanen([Tun::Schau(ort), tu(Haltung::Zeigen, 1.8), tu(Haltung::Lachen, 1.84)]);
        }
        Some(self.leute[i].name.clone())
    }
    /// In broad daylight everybody sees them: whoever has nothing yet gives it up.
    fn tagscheu(&mut self, k: usize) -> bool {
        let b = &self.banden[k];
        let rolle = Rolle::Raeuber(b.id);
        if !(5. ..20.).contains(&self.stunde()) || !b.stuermt() || b.herr.is_some() || b.land.is_some() || b.beute > 0 || b.truhe > 0 || b.hort.summe() > 0 {
            return false;
        }
        let sie: Vec<usize> = (0..self.leute.len()).filter(|&i| self.leute[i].rolle == rolle && self.leute[i].tot().is_none()).collect();
        if sie.is_empty() || sie.iter().any(|&i| self.leute[i].gegner.is_some() || self.leute[i].traegt().is_some()) {
            return false;
        }
        // Where a spear is near it is up to him.
        if self.leute.iter().any(|m| m.drin.is_none() && self.ist_wache(m) && sie.iter().any(|&i| abstand(self.leute[i].ort, m.ort) < 30.)) {
            return false;
        }
        let vorn = sie.iter().map(|&i| self.leute[i].ort).min_by(|a, b| abstand(*a, self.bauten[0].ort).total_cmp(&abstand(*b, self.bauten[0].ort))).unwrap();
        self.umkehren(k, Umkehr::Hell, vorn);
        self.stutzen(&sie, self.bauten[0].ort);
        true
    }
    /// A start, one of them points, one waves the others off.
    fn stutzen(&mut self, sie: &[usize], wohin: Ort) {
        for (n, &i) in sie.iter().enumerate() {
            if self.leute[i].hoch > 0. || self.leute[i].drin.is_some() {
                continue;
            }
            self.losreissen(i);
            let m = &mut self.leute[i];
            m.loest = 8.;
            m.einplanen([Tun::Schau(wohin), tu(Haltung::Erwischt, 0.9), tu([Haltung::Zeigen, Haltung::Staunen, Haltung::Stehen][n % 3], 1.6 + (n % 4) as f32 * 0.3)]);
        }
    }

    /// Twice a second: who sits down with the loot, who goes in, what burns.
    pub(crate) fn raub_takt(&mut self) {
        self.verkuenden();
        for k in 0..self.banden.len() {
            let b = &self.banden[k];
            if b.lager.is_some() || b.dieb || b.wartet {
                continue;
            }
            let (id, start, rolle, rast) = (b.id, b.start, Rolle::Raeuber(b.id), b.rast);
            if rast {
                // Where they sit all day the grass does not get up again.
                let da = self.land.feld(start).map_or(0., |f| self.land.pfad[f]);
                self.niedertreten(start, 2.6, (da + 0.004).min(0.42));
            }
            let b = &self.banden[k];
            let lebt = self.leute.iter().filter(|m| m.rolle == rolle && m.tot().is_none()).count() as u16;
            if !b.rast {
                let alle = lebt > 0
                    && (b.hort.summe() > 0 || b.truhe > 0)
                    && self.leute.iter().filter(|m| m.rolle == rolle && m.tot().is_none()).all(|m| m.gegner.is_none() && m.traegt().is_none() && abstand(m.ort, start) < 11.);
                if alle && (b.flieht || !self.ungestoert(id)) {
                    let gefallen = self.leute.iter().filter(|m| m.rolle == rolle && m.tot().is_some()).count();
                    let b = &mut self.banden[k];
                    (b.rast, b.flieht, b.rastende) = (true, true, lebt);
                    let (wehr, beute) = (b.gegenwehr, b.beute);
                    self.hof_geaendert();
                    self.hinterlassen(id);
                    self.nach_dem_kampf(gefallen, wehr, beute);
                } else if !b.flieht && !self.tagscheu(k) && !self.kehrt_um(k) {
                    self.beherzt(k);
                }
                continue;
            }
            if !b.gemeldet && (5.5..18.).contains(&self.stunde()) {
                let (n, t) = (b.hort.summe(), b.truhe.max(0));
                self.banden[k].gemeldet = true;
                self.melde(Was::Geraubt(n, t), start);
                continue;
            }
            if !b.verfolgt {
                continue;
            }
            let (treff, angriff) = (b.treff, b.angriff);
            let jaeger: Vec<usize> = (0..self.leute.len())
                .filter(|&i| self.leute[i].posten.is_some_and(|p| abstand(p, treff) < 0.1 || abstand(p, start) < 0.1) && self.ist_wache(&self.leute[i]))
                .collect();
            // Half of them down: the rest has seen enough.
            if !self.banden[k].verjagt && lebt < self.banden[k].rastende && lebt * 2 <= self.banden[k].rastende {
                self.banden[k].verjagt = true;
                let mut b = std::mem::take(&mut self.banden[k]);
                b.verfolgt = false;
                for i in 0..self.leute.len() {
                    if self.leute[i].rolle == rolle && self.leute[i].tot().is_none() {
                        self.losreissen(i);
                    }
                }
                self.zurueckerobert(&mut b);
                self.banden[k] = b;
                continue;
            }
            if jaeger.is_empty() {
                // They are back without it. The fire still burns, and there is still time to send others.
                self.melde(Was::Abgeblasen, start);
                let b = &mut self.banden[k];
                (b.verfolgt, b.angriff) = (false, false);
                self.leute.iter_mut().filter(|m| m.gegner.is_none()).for_each(|m| m.miliz = 0);
                continue;
            }
            let da = jaeger.iter().filter(|&&i| abstand(self.leute[i].ort, treff) < 6.).count();
            let kampf = jaeger.iter().any(|&i| self.leute[i].gegner.is_some());
            if !angriff && (da == jaeger.len() || kampf) {
                self.banden[k].angriff = true;
                for i in jaeger {
                    if self.leute[i].gegner.is_none() {
                        self.neu_planen(i);
                    }
                    (self.leute[i].posten, self.leute[i].marsch) = (Some(start), true);
                }
            }
        }
        self.beistand();
        self.braende();
    }
    /// The comrade close by who needs somebody at his side, and the one he fights with.
    fn bedraengt(&self, m: &Mensch) -> Option<(Ort, Ort)> {
        if m.gegner.is_some() || m.traegt().is_some() || m.drin.is_some() || m.hoch > 0. || m.loest > 0. || matches!(m.haltung, Haltung::Ramme | Haltung::Heben) {
            return None;
        }
        self.leute
            .iter()
            .filter(|x| x.id != m.id && x.rolle == m.rolle && x.tot().is_none() && x.hoch <= 0. && abstand(x.ort, m.ort) < BEISTAND)
            .filter_map(|x| Some((abstand(x.ort, m.ort), x.ort, self.wer(x.gegner?)?.ort)))
            // Two at his side are enough, the others look after the loot.
            .filter(|(_, x, _)| {
                self.leute
                    .iter()
                    .filter(|y| {
                        y.id != m.id
                            && y.rolle == m.rolle
                            && y.tot().is_none()
                            && y.gegner.is_none()
                            && (abstand(y.ort, *x) < 3.4 || matches!(y.plan().front(), Some(Tun::Renn(o)) if abstand(*o, *x) < 3.4))
                    })
                    .count()
                    < 2
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, x, f)| (x, f))
    }
    /// Beside the comrade with the weapon up: he covers him and takes his place when he falls.
    pub(crate) fn beistehen(&self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((er, feind)) = self.bedraengt(m) else { return false };
        let w = (er[0] - feind[0]).atan2(er[1] - feind[1]);
        // On the side he comes from: nobody runs through between two blades.
        let quer = (m.ort[0] - feind[0]) * w.cos() - (m.ort[1] - feind[1]) * w.sin();
        let seite = if quer >= 0. { 1. } else { -1. };
        let da = |q: Ort| abstand(m.ort, q) < 0.6;
        // He is never still for long: he threatens, waits, and looks for a better place.
        let zug = (self.zeit / 1.3) as u32 + m.id * 7;
        let weiter = |k: f32| (k == 0.75) == (zug / 4 % 2 == 0);
        let mut platz = [0.75, 1.2, 0.4, -0.75, -1.2, -0.4].map(|k: f32| (k.abs() != 0.4 && !weiter(k.abs()), w + k * seite));
        platz.sort_by_key(|x| x.0);
        let platz = platz.map(|(_, w)| [feind[0] + BEISEITE * w.sin(), feind[1] + BEISEITE * w.cos()]);
        let Some(q) = platz.into_iter().find(|&q| da(q) || self.karte.frei(q) && self.frei_fuer(m.id, q) && self.schlagbahn(q, feind)) else { return false };
        if !da(q) {
            p.extend([Tun::Renn(q), Tun::Schau(feind), tu(if zug % 3 == 0 { Haltung::Rufen } else { Haltung::Stehen }, 0.9)]);
        } else if zug % 2 == 0 {
            // Too far off to hit, and near enough to be minded.
            p.extend([Tun::Schau(feind), tu(Haltung::Schlag, HIEB)]);
        } else {
            p.extend([Tun::Schau(feind), tu(Haltung::Stehen, 0.7 + (zug % 3) as f32 * 0.3)]);
        }
        true
    }
    /// One of them falls: those at his side start back instead of stepping over him, and he who struck gets his breath.
    pub(crate) fn bande_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Gestorben { mensch: gefallen, woran: crate::welt::Tod::Kampf, .. } = e else { return };
        if !matches!(gefallen.rolle, Rolle::Raeuber(_)) {
            return;
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            let frei = m.id != gefallen.id && m.rolle == gefallen.rolle && m.tot().is_none() && m.gegner.is_none() && m.traegt().is_none() && m.drin.is_none() && m.hoch <= 0.;
            if !frei
                || abstand(m.ort, gefallen.ort) > 6.
                || !matches!(m.haltung, Haltung::Stehen | Haltung::Rufen | Haltung::Schlag | Haltung::Gehen | Haltung::Rennen)
                || !self.banden.iter().any(|b| m.rolle == Rolle::Raeuber(b.id) && b.stuermt())
            {
                continue;
            }
            self.neu_planen(i);
            let m = &mut self.leute[i];
            m.loest = SCHRECK;
            m.einplanen([Tun::Schau(gefallen.ort), tu(Haltung::Erwischt, 0.9)]);
        }
    }
    /// Nobody walks past while a comrade fights.
    fn beistand(&mut self) {
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            let Rolle::Raeuber(b) = m.rolle else { continue };
            if m.tot().is_none()
                && matches!(m.plan().front(), Some(Tun::Geh(_)))
                && self.banden.iter().any(|x| x.id == b && x.stuermt() && x.atem <= 0.)
                && self.bedraengt(m).is_some()
            {
                self.neu_planen(i);
            }
        }
    }
    /// Tears one out of the fight; he thinks again.
    pub(crate) fn losreissen(&mut self, i: usize) {
        if let Some(g) = self.leute[i].gegner.take() {
            self.leute[i].loest = 2.;
            if let Some(z) = self.leute.iter_mut().find(|x| x.id == g) {
                (z.gegner, z.haltung, z.seit) = (None, Haltung::Stehen, 0.);
            }
        }
        self.neu_planen(i);
    }

    /// Who only tries his luck does not fight for it: two who stand up to them, and they are off.
    fn kehrt_um(&mut self, k: usize) -> bool {
        let b = &self.banden[k];
        if !b.stuermt() || !self.feige(b.koepfe) {
            return false;
        }
        let rolle = Rolle::Raeuber(b.id);
        let sie: Vec<usize> = (0..self.leute.len()).filter(|&i| self.leute[i].rolle == rolle && self.leute[i].tot().is_none()).collect();
        let wehr: Vec<(usize, Ort)> = self
            .leute
            .iter()
            .enumerate()
            .filter(|(_, m)| m.drin.is_none() && self.ist_wache(m))
            .filter_map(|(i, m)| {
                sie.iter().map(|&j| self.leute[j].ort).min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort))).filter(|&o| abstand(o, m.ort) < 14.).map(|o| (i, o))
            })
            .collect();
        if wehr.len() < 2 || !wehr.iter().any(|(i, o)| abstand(self.leute[*i].ort, *o) < 7.) {
            return false;
        }
        let b = &mut self.banden[k];
        (b.umgekehrt, b.gegenwehr) = (true, true);
        let gabeln = wehr.iter().filter(|(i, _)| self.leute[*i].miliz > 0).count() * 2 > wehr.len();
        let ort = self.leute[wehr[0].0].ort;
        self.umkehren(k, if gabeln { Umkehr::Gabeln } else { Umkehr::Wache }, ort);
        self.stutzen(&sie, ort);
        for (n, (i, o)) in wehr.into_iter().enumerate() {
            self.neu_planen(i);
            let m = &mut self.leute[i];
            m.loest = 8.;
            m.einplanen([Tun::Schau(o), tu(if n % 2 == 0 { Haltung::Rufen } else { Haltung::Zeigen }, 1.8), tu(Haltung::Jubeln, 2.4 + (m.id % 4) as f32 * 0.4)]);
        }
        true
    }

    // Somebody gets hurt

    /// A door flies open: one comes out with nothing but a loud voice. It ends the way it has to.
    fn beherzt(&mut self, k: usize) {
        let b = &self.banden[k];
        if let Some((held, dieb)) = b.held {
            let (Some(i), Some(j)) =
                (self.leute.iter().position(|m| m.id == held && m.tauglich()), self.leute.iter().position(|m| m.id == dieb && m.tot().is_none() && m.gegner.is_none()))
            else {
                self.banden[k].held = None;
                return;
            };
            if self.leute[i].plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Beule(_)))) {
                return;
            }
            let (a, z) = (self.leute[i].ort, self.leute[j].ort);
            let d = abstand(a, z);
            if d > 55. {
                self.banden[k].held = None;
                return;
            }
            if d > 1.9 || self.leute[j].drin.is_some() || self.leute[j].hoch > 0. {
                if !matches!(self.leute[i].plan().front(), Some(Tun::Renn(o)) if abstand(*o, z) < 2.5) {
                    self.neu_planen(i);
                    let t = 1.3 / d.max(1.3);
                    self.leute[i].einplanen([Tun::Renn([z[0] + (a[0] - z[0]) * t, z[1] + (a[1] - z[1]) * t])]);
                }
                return;
            }
            self.neu_planen(i);
            self.leute[i].einplanen([Tun::Schau(z), tu(Haltung::Rufen, 1.6), tu(Haltung::Zeigen, 1.4), Tun::Tu(Haltung::Getroffen, 0.95, Wirkung::Beule(dieb))]);
            // He puts nothing down for that, and is amused first.
            let r = &mut self.leute[j];
            r.pfad_verwerfen();
            (r.seit, r.haltung, r.tempo) = (0., Haltung::Stehen, 0.);
            for t in [tu(Haltung::Stehen, 0.5), tu(Haltung::Schlag, HIEB), tu(Haltung::Lachen, 1.84), Tun::Schau(a)] {
                r.vorziehen(t);
            }
            return;
        }
        let genug = if b.koepfe >= 8 { 2 } else { 1 };
        if b.beulen >= genug || b.gegenwehr || b.beute == 0 || self.schont() || self.zufall.zahl() > 0.15 {
            return;
        }
        let rolle = Rolle::Raeuber(b.id);
        let diebe: Vec<(u32, Ort)> =
            self.leute.iter().filter(|m| m.rolle == rolle && m.tot().is_none() && m.haltung == Haltung::Heben && m.hoch <= 0.).map(|m| (m.id, m.ort)).collect();
        let held = self
            .dorf()
            .filter(|m| {
                m.id != 0
                    && m.tauglich()
                    && m.leben() > 0.9
                    && !self.ist_wache(m)
                    && m.miliz == 0
                    && m.traegt().is_none()
                    && m.fuhre == Fuhre::Hand
                    && m.hand.is_none()
                    && m.drin.is_some()
            })
            .flat_map(|m| diebe.iter().map(move |d| (abstand(m.ort, d.1), m.id, d.0)))
            .filter(|x| x.0 < 45.)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, m, d)) = held {
            self.banden[k].held = Some((m, d));
        }
    }
    pub(crate) fn ist_held(&self, id: u32) -> bool {
        self.banden.iter().any(|b| b.held.is_some_and(|h| h.0 == id))
    }
    /// A sore head and a day in bed. Never more than that.
    pub(crate) fn beule(&mut self, m: &mut Mensch, dieb: u32) {
        for b in self.banden.iter_mut().filter(|b| b.held.is_some_and(|h| h.0 == m.id)) {
            b.held = None;
            b.beulen += 1;
        }
        if self.wer(dieb).is_none_or(|d| d.tot().is_some() || abstand(d.ort, m.ort) > 4.) {
            return;
        }
        m.beule();
        let heim = self.heim(m.haushalt);
        if let Some(b) = self.bau(heim) {
            m.einplanen([Tun::Renn(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(heim))]);
        }
        self.melde(Was::Verwundet(m.name.clone()), m.ort);
    }

    // Fire

    /// The second of them has brought a torch, for when nobody disturbs them. Behind rattling windows he does not dare.
    pub(crate) fn zuendeln(&self, m: &Mensch, b: &Bande, p: &mut Plan, kommt: &dyn Fn(Ort) -> bool) -> bool {
        // One roof on the first walk; a big band comes back for another.
        let genug = if b.koepfe >= 8 && b.beute > 0 { 2 } else { 1 };
        let vor = self.leute.iter().filter(|x| x.rolle == m.rolle && x.tot().is_none() && x.id != 0 && x.id < m.id).count();
        if vor != 1
            || b.gegenwehr
            || self.himmel().nass(self.uhr()) > 0.3
            || b.brand.len() >= genug
            || b.brand.len() + b.gestoert.len() >= 3
            || self.schont()
            || self.vorsorge == Some(Vorsorge::Topfdeckel)
        {
            return false;
        }
        let allein = |x: &Bau| self.bauten.iter().filter(|y| y.art == x.art && y.heil()).count() < 2;
        let ziel = self
            .bauten
            .iter()
            .filter(|x| {
                x.fertig()
                    && x.heil()
                    && (x.art.plan().haende > 0 || matches!(x.art, Bauernhof | Forsthuette | Uferhaus | Berghuette))
                    && !x.art.offen()
                    && !matches!(x.art, Wachturm | Burg | Taverne)
                    && !matches!(x.art.weise(), Weise::Acker)
                    && kommt(x.tuer())
            })
            // The oven only where there are two.
            .filter(|x| x.art != Backstube || !allein(x))
            .min_by(|x, y| abstand(x.ort, m.ort).total_cmp(&abstand(y.ort, m.ort)));
        let Some(x) = ziel else { return false };
        // Not under the nose of the watch.
        if self.dorf().any(|w| self.ist_wache(w) && w.drin.is_none() && abstand(w.ort, x.ort) < 36.) {
            return false;
        }
        p.extend([Tun::Geh(x.tuer()), Tun::Schau(x.ort), Tun::Tu(Haltung::Suchen, 4.5, Wirkung::Brand(x.id)), tu(Haltung::Lachen, 1.84)]);
        true
    }
    pub(crate) fn angezuendet(&mut self, m: &Mensch, id: u32) {
        let Rolle::Raeuber(b) = m.rolle else { return self.fremd_angezuendet(id) };
        let Some(b) = self.banden.iter_mut().find(|x| x.id == b && !x.gegenwehr) else { return };
        b.brand.push(id);
        if let Some(x) = self.bau_mut(id).filter(|x| x.fertig()) {
            x.anzuenden();
            let (art, ort) = (x.art, x.ort);
            self.melde(Was::Brand(art), ort);
        }
    }
    fn braende(&mut self) {
        if self.bauten.iter().all(|b| b.brand() <= 0.) {
            return;
        }
        let nass = self.himmel().nass(self.uhr());
        for i in 0..self.bauten.len() {
            let b = &mut self.bauten[i];
            if b.brand() <= 0. {
                continue;
            }
            b.brennen(nass > 0.3);
            let (id, ort, aus) = (b.id, b.ort, b.brand() <= 0.);
            if aus {
                self.feuer_aus(id);
                continue;
            }
            self.loeschkette(id, ort);
        }
    }
    /// Out of bed and to the well, the nearest first. Not under the clubs of robbers; whoever carries our barrel has no hand free for one.
    fn loeschkette(&mut self, id: u32, ort: Ort) {
        if self.feinde().any(|f| !self.raeuber_rastet(f) && f.traegt().is_none() && abstand(f.ort, ort) < 9.) {
            return;
        }
        let loescht = |m: &Mensch| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Loeschen(i)) if *i == id));
        let n = self.leute.iter().filter(|m| loescht(m)).count();
        if n >= LOESCHER {
            return;
        }
        let Some((brunnen, rund)) = self.wasser(ort) else { return };
        let wer = (0..self.leute.len())
            .filter(|&i| {
                let m = &self.leute[i];
                m.id != 0
                    && m.rolle == Rolle::Dorf
                    && m.wer != Wer::Kind
                    && m.tauglich()
                    && m.gegner.is_none()
                    && m.hoch <= 0.
                    && m.traegt().is_none()
                    && m.festlast().is_none()
                    && !m.buendel
                    && m.fuhre == Fuhre::Hand
                    && m.hand.is_none()
                    && !self.ist_held(m.id)
                    && !(self.alarm() && self.ist_wache(m))
                    && !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Loeschen(_) | Wirkung::Bahre(_))))
            })
            .min_by(|&a, &b| {
                let weit = |i: usize| abstand(self.leute[i].ort, ort) - if self.leute[i].guss() { 60. } else { 0. };
                weit(a).total_cmp(&weit(b))
            });
        let Some(i) = wer.filter(|&i| abstand(self.leute[i].ort, ort) < 110.) else { return };
        let mid = self.leute[i].id;
        let am_brunnen = (0..8)
            .map(|k| (k + mid as usize) as f32 * std::f32::consts::TAU / 8.)
            .map(|w| [brunnen[0] + rund * w.sin(), brunnen[1] + rund * w.cos()])
            .find(|&o| self.karte.gut(o) && self.frei_fuer(mid, o));
        let b = self.bau(id).unwrap();
        let [x, z] = b.mass().map(|d| d / 2. + 1.5);
        let am_feuer = [[-0.9, z], [0.9, z], [x, 0.8], [-x, 0.8], [x, -0.8], [-x, -0.8], [0., -z], [2.1, z], [-2.1, z]].map(|p| b.welt(p));
        let am_feuer = am_feuer.into_iter().filter(|&o| self.karte.frei(o) && self.frei_fuer(mid, o)).min_by(|a, b| abstand(*a, brunnen).total_cmp(&abstand(*b, brunnen)));
        let (Some(w), Some(f)) = (am_brunnen, am_feuer) else { return };
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        (m.drin, m.schlaf) = (None, false);
        if !m.guss() {
            m.einplanen([tu(Haltung::Aufschrecken, 1.2)]);
        }
        m.zum_giessen(true);
        m.eimer_nehmen();
        m.einplanen([
            Tun::Renn(w),
            Tun::Schau(brunnen),
            tu(Haltung::Schoepfen, 3.8),
            Tun::Renn(f),
            Tun::Schau(ort),
            Tun::Tu(Haltung::Giessen, 1.35, Wirkung::Loeschen(id)),
            tu(Haltung::Giessen, 0.9),
        ]);
        self.leute[i] = m;
    }
    /// The next well that has not been built over, else the next shore, and how far from its middle one stands.
    fn wasser(&self, ort: Ort) -> Option<(Ort, f32)> {
        let brunnen = self.bauten.iter().filter(|b| b.fertig()).flat_map(|b| self.hof(b)).filter(|s| s.was == crate::hof::Zeug::Brunnen).map(|s| s.ort);
        let brunnen = brunnen.min_by(|a, b| abstand(*a, ort).total_cmp(&abstand(*b, ort))).map(|o| (o, 1.53));
        brunnen.or_else(|| {
            (0..24 * 40)
                .map(|k| ((k % 24) as f32 * std::f32::consts::TAU / 24., 6. + 2. * (k / 24) as f32))
                .map(|(w, r)| [ort[0] + r * w.sin(), ort[1] + r * w.cos()])
                .find(|&o| self.land.nass(o))
                .map(|o| (o, 2.6))
        })
    }
    pub(crate) fn geloescht(&mut self, id: u32) {
        let Some(b) = self.bau_mut(id).filter(|b| b.brand() > 0.) else { return };
        if b.loeschen() {
            self.feuer_aus(id);
        }
    }
    /// Everybody with a bucket goes home and puts it back.
    fn feuer_aus(&mut self, id: u32) {
        if self.bauten.iter().any(|b| b.id != id && b.brand() > 0.) {
            return;
        }
        for i in 0..self.leute.len() {
            if !self.leute[i].guss()
                || self.leute[i].rolle != Rolle::Dorf
                || self.vorfall.as_ref().is_some_and(|v| v.mensch == self.leute[i].id || v.zweiter == Some(self.leute[i].id))
            {
                continue;
            }
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            let heim = self.heim(m.haushalt);
            let t = self.bau(heim).map_or(m.ort, |b| b.tuer());
            m.einplanen([
                tu(if m.id % 2 == 0 { Haltung::Strecken } else { Haltung::Jubeln }, 2.4),
                Tun::Geh(t),
                Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(heim)),
                Tun::Tu(Haltung::Stehen, 1., Wirkung::Eimer(false)),
            ]);
            self.leute[i] = m;
        }
    }
    /// Boards over the hole, before work begins there again. Where there is not one board it takes longer.
    pub(crate) fn ausbessern(&self, m: &Mensch, p: &mut Plan) -> bool {
        if self.alarm() {
            return false;
        }
        for b in self.bauten.iter().filter(|b| b.brand() <= 0. && b.schaden() > 0. && !b.abriss()) {
            let dran = |x: &&Mensch| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Ausbessern(i, _)) if *i == b.id));
            if self.leute.iter().filter(dran).count() >= 2 {
                continue;
            }
            let mit = self.quelle(b.ort, Bretter, 1, None);
            let mut q = Plan::new();
            if let Some((s, o, n)) = mit {
                let n = n.min((b.schaden() / JE_BRETT).ceil() as u16).min(Bretter.last()).max(1);
                self.hole(&mut q, s, o, Bretter, n);
            }
            // The boards are laid down at the wall and nailed on from there.
            let mut hin = Plan::new();
            if !self.baue(m, b, &mut hin, Wirkung::Nichts) {
                continue;
            }
            hin.retain(|t| !matches!(t, Tun::Tu(..)));
            q.extend(hin);
            if mit.is_some() {
                q.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Ausbessern(b.id, true)));
            }
            q.push_back(Tun::Tu(Haltung::Haemmern, if mit.is_some() { 14. } else { 22. }, Wirkung::Ausbessern(b.id, false)));
            p.extend(q);
            return true;
        }
        false
    }
    /// First the boards leave the hands, then the hammer is done with them.
    pub(crate) fn ausgebessert(&mut self, m: &mut Mensch, id: u32, legt: bool) -> bool {
        if legt {
            let Some((w, n)) = m.traegt().filter(|t| t.0 == Bretter) else { return false };
            if self.bau(id).is_none_or(|b| b.schaden() <= 0.) {
                return false;
            }
            m.hergeben();
            self.verbrauche(w, n);
            if let Some(b) = self.bau_mut(id) {
                b.bretter_ablegen(n);
            }
            return true;
        }
        let Some(b) = self.bau_mut(id) else { return false };
        if b.ausbessern() {
            let (art, tuer) = (b.art, b.tuer());
            self.melde(Was::Heil(art), tuer);
        }
        true
    }
}

#[test]
fn brand_vorbei_erst_nach_dem_letzten_feuer_gehen_die_loescher_heim() {
    let mut w = Welt::neu(1);
    let eins = w.stelle_hin(Wohnhaus, [21., 21.], 0.);
    let zwei = w.stelle_hin(Wohnhaus, [34., 21.], 0.);
    let i = w.leute.iter().position(|m| m.rolle == Rolle::Dorf && m.tauglich()).unwrap();
    let heim = w.heim(w.leute[i].haushalt);
    w.leute[i].zum_giessen(true);
    w.leute[i].eimer_nehmen();
    for eimer in [true, false] {
        w.bau_mut(eins).unwrap().stelle_brand(0.1, 0.);
        w.bau_mut(zwei).unwrap().stelle_brand(0.1, VERBRANNT - 0.0001);
        w.leute[i].neuer_plan(Plan::from([Tun::Tu(Haltung::Giessen, 1., Wirkung::Loeschen(zwei))]));
        w.geloescht(eins);
        assert!(matches!(w.leute[i].plan().back(), Some(Tun::Tu(_, _, Wirkung::Loeschen(_)))));
        if eimer {
            w.geloescht(zwei);
        } else {
            w.braende();
        }
        let p = w.leute[i].plan();
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(id)) if *id == heim)));
        assert!(matches!(p.back(), Some(Tun::Tu(_, _, Wirkung::Eimer(false)))));
    }
}
