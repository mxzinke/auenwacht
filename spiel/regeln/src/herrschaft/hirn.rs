//! What a Rotte does with an order: where it comes from, when it goes in, when its heart breaks. Both sides think with the same head.
use super::raubzug::VERFOLGEN;
use super::rotte::{Auftrag, BRICHT, FASST_SICH, KLEINSTE, Klick, LANDSTURM, Macht, RUFT, Rotte, Stand, Truppenart, aussicht};
use super::zug::Zugstand;
use super::{Kunde, Seite};
use crate::gefecht::Kampfart;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

/// Half a second between two thoughts.
const TAKT: f32 = 0.5;
/// So far they look round for somebody to fight, and so near they feel who is beside them.
const BLICK: f32 = 60.;
const RUND: f32 = 22.;
/// Seconds before the castle until they go for those who stand outside of it.
const ABWARTEN: f32 = 15.;
/// A line forms this far from the goal: spears one good run off, bows where the arrow still carries.
const ANLAUF: f32 = 21.;
const SCHUSS: f32 = 15.5;
/// Seconds they wait for the others before they go in alone.
const GEDULD: f32 = 45.;
/// Soldiers this near to the road are in the way.
const IM_WEG: f32 = 25.;
/// Whoever holds a place lets them come this near, and does not run after them further than that.
const HERAN: f32 = 9.;
const VERTEIDIGEN: f32 = 12.;
const LEINE: f32 = 14.;

#[derive(Clone, Copy)]
struct Feind {
    id: u32,
    ort: Ort,
    kraft: f32,
}
fn winkel(von: Ort, nach: Ort) -> f32 {
    (nach[0] - von[0]).atan2(nach[1] - von[1])
}
fn naechster(sie: &[Feind], o: Ort) -> Option<Feind> {
    sie.iter().min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o))).copied()
}
impl Welt {
    /// Whom this one would strike at: for our people whoever means us harm, for a soldier of a lordship our people under arms.
    pub(crate) fn gegner_fuer<'a>(&'a self, m: &Mensch) -> Box<dyn Iterator<Item = &'a Mensch> + 'a> {
        match m.rolle {
            Rolle::Nachbar(h) if self.feindlich(h) => Box::new(self.leute.iter().filter(|x| x.rolle == Rolle::Dorf && x.drin.is_none() && self.ist_wache(x))),
            Rolle::Nachbar(_) => Box::new(std::iter::empty()),
            _ => Box::new(self.feinde()),
        }
    }
    /// A soldier of another lordship who goes for us on sight. Behind a door nobody can get at him.
    pub(crate) fn feindlicher_nachbar(&self, m: &Mensch) -> bool {
        matches!(m.rolle, Rolle::Nachbar(h) if m.waffe_oder_gabel() && self.feindlich(h)) && m.tauglich() && m.drin.is_none()
    }
    /// Called up, and there is something to do: then they count as guards.
    pub(crate) fn rotte_ruft(&self, m: &Mensch) -> bool {
        m.rolle == Rolle::Dorf && m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| r.art != Truppenart::Wache && (r.im_dienst() || self.alarm() || self.verfolgung()))
    }
    /// In a fight under orders the ground and the neighbour count. What a blow of `a` against `z` is worth there.
    pub(crate) fn kampflage(&self, a: &Mensch, z: &Mensch) -> f32 {
        let dienst = |m: &Mensch| m.rotte.and_then(|r| self.rotte(r)).filter(|r| r.im_dienst() || r.seite != Seite::Wir);
        let (ra, rz) = (dienst(a), dienst(z));
        if ra.is_none() && rz.is_none() {
            return 1.;
        }
        let hoch = 1. + 0.14 * (self.land.y(a.ort) - self.land.y(z.ort)).clamp(-1.5, 1.5);
        // Up to the knees in water nobody strikes well.
        let nass = if self.land.nass(a.ort) { 0.75 } else { 1. };
        let bei = |wer: &Mensch, r: Option<&Rotte>, weit: f32| {
            r.is_some_and(|r| self.leute.iter().any(|x| x.id != wer.id && x.rotte == Some(r.id) && x.tot.is_none() && x.drin.is_none() && crate::platz::nah(x.ort, wer.ort, weit)))
        };
        // One more of us at his side, and he has to look two ways. A shield beside his own helps him.
        let flanke = if self
            .leute
            .iter()
            .any(|x| x.id != a.id && x.gegner != Some(z.id) && x.rolle == a.rolle && x.rotte.is_some() && x.tot.is_none() && crate::platz::nah(x.ort, z.ort, 2.6))
        {
            1.2
        } else {
            1.
        };
        let schulter = if bei(z, rz, 2.6) { 0.88 } else { 1. };
        let herz = ra.map_or(1., |r| 0.8 + 0.3 * r.herz);
        hoch * nass * flanke * schulter * herz * rz.map_or(1., |r| r.formation.nahkampf())
    }
    /// How much worse one hits from here: trunks in between, and the night.
    pub(crate) fn schusslage(&self, a: &Mensch, z: &Mensch) -> f32 {
        let reihen = z.rotte.and_then(|id| self.rotte(id)).map_or(0., |r| r.formation.pfeil());
        if a.rotte.and_then(|r| self.rotte(r)).is_none_or(|r| !r.im_dienst() && r.seite == Seite::Wir) {
            return reihen;
        }
        let wald = self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && crate::platz::nah(b.ort, z.ort, 4.)).count().min(3) as f32;
        let nacht = if (5.5..20.5).contains(&self.stunde()) { 0. } else { 0.2 };
        let hoch = (self.land.y(a.ort) - self.land.y(z.ort)).clamp(-2., 2.) * 0.04;
        hoch - 0.08 * wald - nacht + reihen
    }
    /// One of a Rotte has fallen, and the others have seen it.
    pub(crate) fn rotte_verliert(&mut self, m: &Mensch) {
        if let Some(r) = m.rotte.and_then(|r| self.rotte_mut(r)).filter(|r| r.im_dienst()) {
            r.herz = (r.herz - 0.7 / r.start.max(1) as f32).max(0.);
        }
    }
    pub(crate) fn rotten_takt(&mut self) {
        if self.herrschaften.rotten.iter().all(|r| r.seite == Seite::Wir && !r.im_dienst() && r.stand == Stand::Bereit) {
            return;
        }
        self.naehe_pruefen();
        if self.takt % 20 == 0 {
            for nr in 0..self.herrschaften.liste.len() {
                self.verteidigen(nr);
            }
        }
        for id in self.herrschaften.rotten.iter().map(|r| r.id).collect::<Vec<_>>() {
            self.rotte_denkt(id);
        }
    }
    /// Whose house or man an order is about.
    pub(super) fn gegen(&self, a: Auftrag) -> Option<u8> {
        match a {
            Auftrag::Angreifen(z) | Auftrag::Belagern(z) | Auftrag::Pluendern(z) => match self.wer(z).map(|m| m.rolle) {
                Some(Rolle::Nachbar(h)) => Some(h),
                _ => self.fremder_bau(z).map(|b| b.0),
            },
            _ => None,
        }
    }
    /// Armed people with an order against a village, within a stone's throw of it: from now on it is a fight.
    fn naehe_pruefen(&mut self) {
        let mut neu = vec![];
        for r in self.unsere_rotten().filter(|r| r.im_dienst() && !self.heimlich(r.id)) {
            let mitte = self.rottenmitte(r);
            for h in &self.herrschaften.liste {
                if h.besiegt || h.vogtei.is_some() {
                    continue;
                }
                let will = self.gegen(r.auftrag) == Some(h.nr);
                if (will || self.feindlich(h.nr))
                    && r.auftrag != Auftrag::Zurueck
                    && h.platz.fern(mitte) < if self.burgtor(h.nr).is_some() && self.will_hinein(r, h.nr) { super::tor::VOR_DER_BURG } else { 58. }
                {
                    neu.push((h.nr, mitte));
                }
            }
        }
        neu.into_iter().for_each(|(h, o)| self.werde_feind(h, o));
    }
    fn rottenfeinde(&self, r: &Rotte, mitte: Ort) -> Vec<Feind> {
        let Some(m) = r.leute.iter().find_map(|&i| self.wer(i)) else { return vec![] };
        self.gegner_fuer(m)
            .filter(|x| x.hoch <= 0. && crate::platz::nah(x.ort, mitte, BLICK) && !self.getrennt(x.ort, m.ort))
            .map(|x| Feind { id: x.id, ort: x.ort, kraft: self.staerke(x) * x.leben })
            .collect()
    }
    /// The heart they have by themselves.
    fn grundmut(&self, r: &Rotte) -> f32 {
        let art = match r.art {
            Truppenart::Wache => 0.8,
            Truppenart::Spiess => 0.75,
            Truppenart::Bogen => 0.7,
            Truppenart::Landsturm => 0.55,
        };
        match r.seite {
            Seite::Wir => art - Self::unwillig(r.zwang) + self.truppenmut(r.zwang),
            Seite::Herr(h) => art - 0.15 + 0.25 * self.herrschaft(h).map_or(0.5, |h| h.wesen.wagemut),
        }
    }
    fn rotte_denkt(&mut self, id: u32) {
        let Some(r) = self.rotte(id).cloned() else { return };
        if r.seite == Seite::Wir && !r.im_dienst() && r.stand == Stand::Bereit {
            return;
        }
        let da: Vec<(usize, Ort)> = (0..self.leute.len())
            .filter(|&i| self.leute[i].rotte == Some(id) && self.leute[i].tauglich() && self.leute[i].drin.is_none())
            .map(|i| (i, self.leute[i].ort))
            .collect();
        if da.is_empty() {
            // Behind the door of the castle they get their breath back. Ours lie in bed, and their order is over.
            let grund = self.grundmut(&r);
            let lebt = self.rottenleute(&r).count();
            let r = self.rotte_mut(id).unwrap();
            (r.seit, r.herz) = (r.seit + TAKT, r.herz + (grund - r.herz) * 0.01);
            if r.seite == Seite::Wir && r.stand != Stand::Sammelt && lebt == 0 {
                r.auftrag = Auftrag::Bereit;
                r.stand(Stand::Bereit);
            }
            return;
        }
        let n = da.len() as f32;
        let mitte = da.iter().fold([0.; 2], |s, x| [s[0] + x.1[0] / n, s[1] + x.1[1] / n]);
        let sie = self.rottenfeinde(&r, mitte);
        let mut neu = r.clone();
        neu.seit += TAKT;
        self.fuehle(&mut neu, &da, mitte, &sie);
        if neu.stand != Stand::Flieht && neu.herz < BRICHT && (!sie.is_empty() || r.seite == Seite::Wir && self.unter_pfeilen(mitte)) {
            self.brich(neu, &da, mitte);
            return;
        }
        if neu.stand == Stand::Flieht {
            self.sammle_dich(neu, &da, mitte, &sie);
            return;
        }
        self.fuehre(&mut neu, &da, mitte, &sie);
        let (platz, blick) = (neu.platz, neu.blick);
        if let Some(r) = self.rotte_mut(id) {
            *r = Rotte { leute: std::mem::take(&mut r.leute), ..neu };
        }
        let gedreht = abstand(platz, r.platz) > 0.5 || (blick - r.blick).abs() > 0.3;
        let weiter = !r.runde.is_empty() && self.rotte(id).is_some_and(|neu| neu.auftrag != r.auftrag || neu.stand != r.stand || neu.verfolgt != r.verfolgt);
        if weiter || r.angriffsort.is_some() && self.rotte(id).is_some_and(|r| r.angriffsort.is_none()) {
            self.rottenruf(id, false);
        } else {
            self.wecke(id, &da, &sie, gedreht);
        }
    }
    /// Courage goes towards what they see: how many we are here, how many they are, how many are missing already, who stands higher.
    fn fuehle(&self, r: &mut Rotte, da: &[(usize, Ort)], mitte: Ort, sie: &[Feind]) {
        let grund = self.grundmut(r);
        let dort: Vec<&Feind> = sie.iter().filter(|f| abstand(f.ort, mitte) < RUND + 6.).collect();
        if dort.is_empty() && r.seite == Seite::Wir && self.unter_pfeilen(mitte) {
            // Nobody to strike at, and one after the other falls.
            let fehlt = 1. - (da.len() as f32 / r.start.max(1) as f32).min(1.);
            r.herz += ((grund - 1.1 * fehlt).max(0.) - r.herz) * 0.06;
            return;
        }
        if dort.is_empty() {
            r.herz += (grund.max(FASST_SICH + 0.05) - r.herz) * 0.03;
            return;
        }
        let rolle = self.leute[da[0].0].rolle;
        let wir: f32 = self
            .leute
            .iter()
            .filter(|x| x.rolle == rolle && x.rotte.is_some() && x.tauglich() && x.drin.is_none() && crate::platz::nah(x.ort, mitte, RUND))
            .map(|x| self.staerke(x) * x.leben)
            .sum();
        let andere: f32 = dort.iter().map(|f| f.kraft).sum();
        let hoehe = dort.iter().map(|f| self.land.y(f.ort)).sum::<f32>() / dort.len() as f32;
        let fehlt = 1. - (da.len() as f32 / r.start.max(1) as f32).min(1.);
        let daheim = matches!(r.seite, Seite::Herr(h) if self.herrschaft(h).is_some_and(|h| h.platz.fern(mitte) < 45.)) as u8 as f32;
        let soll = grund + 0.9 * (wir / (wir + andere).max(0.01) - 0.5) - 1.1 * fehlt + 0.05 * (self.land.y(mitte) - hoehe).clamp(-2., 2.) + 0.08 * daheim;
        let soll = soll.clamp(0., 1.);
        // Fear is quicker than courage.
        r.herz = (r.herz + (soll - r.herz) * if soll < r.herz { 0.12 } else { 0.06 }).clamp(0., 1.);
    }
    /// They run. Ours for home, theirs behind the door of the castle.
    fn brich(&mut self, mut r: Rotte, da: &[(usize, Ort)], mitte: Ort) {
        let (id, seite) = (r.id, r.seite);
        r.stand(Stand::Flieht);
        r.platz = match seite {
            Seite::Wir => r.sammelplatz,
            Seite::Herr(h) => self.herrschaft(h).and_then(|h| h.dorf.bauten.first()).map_or(r.sammelplatz, |b| b.tuer()),
        };
        // One way home for all of them.
        r.weg = if abstand(mitte, r.platz) > super::heerweg::WEIT { self.fernweg(mitte, r.platz).unwrap_or_default() } else { vec![] };
        if let Some(x) = self.rotte_mut(id) {
            *x = r;
        }
        for &(i, _) in da {
            self.losreissen(i);
        }
        match seite {
            Seite::Wir => self.melde(Was::Herrschaft(u8::MAX, String::new(), Kunde::Gewichen), mitte),
            // The last of them who stood has turned his back.
            Seite::Herr(h) if self.herrschaften.rotten.iter().all(|r| r.seite != seite || r.stand == Stand::Flieht || self.rottenleute(r).next().is_none()) => {
                let ruhe = self.spaeter(90.);
                self.herrschaften.liste[h as usize].dorf.ruhe_bis = ruhe;
                let name = self.herrschaften.liste[h as usize].name.clone();
                self.melde(Was::Herrschaft(h, name, Kunde::Geschlagen), mitte);
            }
            _ => {}
        }
    }
    /// Out of reach they count heads. Enough of them left, and they come again; else they go home.
    fn sammle_dich(&mut self, mut r: Rotte, da: &[(usize, Ort)], mitte: Ort, sie: &[Feind]) {
        let id = r.id;
        let frei = naechster(sie, mitte).is_none_or(|f| abstand(f.ort, mitte) > 28.);
        if frei {
            r.herz += 0.02;
        }
        let gefasst = frei && r.herz > FASST_SICH;
        let (genug, wir) = (da.len() * 2 > r.start as usize && da.len() >= 2, r.seite == Seite::Wir);
        // Not a second time under the same arrows, unless there are enough of us.
        let sturm = || self.gegen(r.auftrag).filter(|&nr| self.burgtor(nr).is_some_and(|t| t.haelt()));
        let genug =
            genug && sturm().is_none_or(|nr| self.aussicht_gegen(&self.unsere_rotten().filter(|x| self.gegen(x.auftrag) == Some(nr)).map(|x| x.id).collect::<Vec<_>>(), nr) > 0.4);
        if gefasst {
            r.start = da.len() as u16;
            r.anlauf = None;
            r.stand(Stand::Marschiert);
            if let Auftrag::Halten(o) = r.auftrag {
                r.platz = o;
                r.weg.clear();
                r.verfolgt = None;
            }
        }
        if let Some(x) = self.rotte_mut(id) {
            *x = r;
        }
        if gefasst {
            if !genug || !wir {
                self.beauftrage(id, Auftrag::Zurueck);
            } else if self.rotte(id).is_some_and(|r| matches!(r.auftrag, Auftrag::Halten(_))) {
                for &(i, _) in da {
                    self.neu_planen(i);
                }
            }
        }
    }
    /// Where the goal of an order is now. None if there is nothing left to do.
    fn auftragsort(&self, a: Auftrag) -> Option<Ort> {
        let (Auftrag::Angreifen(z) | Auftrag::Belagern(z) | Auftrag::Pluendern(z)) = a else { return None };
        if let Some(m) = self.wer(z) {
            return (m.tot.is_none() && !m.fort).then_some(m.ort);
        }
        let (nr, b) = self.fremder_bau(z)?;
        // Through the gate, and then the yard.
        if let (Auftrag::Belagern(_), Some(tor)) = (a, self.burgtor(nr)) {
            return if tor.haelt() { Some(tor.welt([0., 1.6])) } else { self.burghof(nr) };
        }
        Some(match b.wehr {
            Some(_) => b.welt([0., 1.6]),
            None => b.tuer(),
        })
    }
    fn fuehre(&mut self, r: &mut Rotte, da: &[(usize, Ort)], mitte: Ort, sie: &[Feind]) {
        let dort = |o: Ort, weit: f32| da.iter().filter(|x| abstand(x.1, o) < weit).count() * 10 >= da.len() * 7;
        let nah = naechster(sie, mitte);
        let kampf = da.iter().any(|x| self.leute[x.0].gegner.is_some());
        match r.auftrag {
            Auftrag::Bereit => {
                if r.stand != Stand::Bereit && da.iter().all(|x| self.leute[x.0].waffe || r.art == Truppenart::Landsturm || r.art == Truppenart::Wache) {
                    r.stand(Stand::Bereit);
                }
            }
            Auftrag::Zurueck => {
                r.platz = r.sammelplatz;
                r.stand(Stand::Marschiert);
                if if r.seite == Seite::Wir { da.iter().all(|x| abstand(x.1, r.sammelplatz) < 8.) } else { dort(r.sammelplatz, 7.) } {
                    (r.auftrag, r.start) = (Auftrag::Bereit, r.leute.len() as u16);
                    r.stand(Stand::Bereit);
                }
            }
            Auftrag::Halten(_) => {
                // A drawn front keeps its bearing, even when somebody passes behind it.
                if let Seite::Herr(h) = r.seite {
                    if let Some(f) = nah {
                        r.blick = winkel(r.platz, f.ort);
                    } else if self.in_der_burg(h, r.platz) {
                        r.blick = self.herrschaft(h).map_or(r.blick, |h| h.platz.dreh);
                    }
                }
                if r.seite == Seite::Wir && self.im_raub(r.id).is_none() {
                    if let Some(p) = &r.wehr {
                        let steht = p.oben.iter().all(|&(i, o)| self.wer(i).is_none_or(|m| !m.tauglich() || m.hoch == 1. && abstand(m.ort, o) < 0.4));
                        r.stand(if kampf {
                            Stand::Kaempft
                        } else if steht {
                            Stand::Haelt
                        } else {
                            Stand::Marschiert
                        });
                        return;
                    }
                    if r.runde.len() >= 2 {
                        return self.runde_gehen(r, mitte, sie, kampf);
                    }
                    if r.stand == Stand::Marschiert && !dort(r.platz, (r.breite() * 0.5).max(5.5)) {
                        return;
                    }
                    r.weg.clear();
                    r.verfolgt = self.verfolgungsziel(r, mitte, sie);
                    if kampf || r.stand != Stand::Fertig {
                        r.stand(if kampf { Stand::Kaempft } else { Stand::Haelt });
                    }
                    return;
                }
                if kampf {
                    r.stand(Stand::Kaempft);
                } else if dort(r.platz, 5.5) {
                    if r.stand != Stand::Fertig {
                        r.stand(Stand::Haelt);
                    }
                } else if r.stand != Stand::Haelt && r.stand != Stand::Fertig {
                    r.stand(Stand::Marschiert);
                }
            }
            Auftrag::Angreifen(_) | Auftrag::Belagern(_) | Auftrag::Pluendern(_) => self.greife(r, da, mitte, sie, kampf),
        }
    }
    /// Keep the route while fighting. The leash starts here, never at the next waypoint.
    fn runde_gehen(&self, r: &mut Rotte, mitte: Ort, sie: &[Feind], kampf: bool) {
        let unterwegs = r.stand == Stand::Marschiert;
        if unterwegs {
            r.platz = mitte;
        }
        r.verfolgt = self.verfolgungsziel(r, mitte, sie);
        let bogen = r.art == Truppenart::Bogen && sie.iter().any(|f| (4.5..18.).contains(&abstand(mitte, f.ort)) && self.sicht(mitte, f.ort));
        if kampf || r.verfolgt.is_some() || bogen {
            r.stand(Stand::Kaempft);
            r.weg.clear();
            return;
        }
        // Even a short beat must go to both ends rather than change direction on the spot.
        let dort = abstand(mitte, r.runde[0]) < (abstand(r.runde[0], r.runde[1]) * 0.42).clamp(0.35, 1.8);
        if dort {
            r.runde.rotate_left(1);
        }
        r.platz = r.runde[0];
        r.auftrag = Auftrag::Halten(r.platz);
        if dort || !unterwegs {
            r.blick = winkel(mitte, r.platz);
            r.weg = if abstand(mitte, r.platz) > super::heerweg::WEIT { self.fernweg(mitte, r.platz).unwrap_or_default() } else { vec![] };
        }
        r.stand(Stand::Marschiert);
    }
    /// One target for the whole troop. Measure from the post, never from a moving pursuer.
    fn verfolgungsziel(&self, r: &Rotte, mitte: Ort, sie: &[Feind]) -> Option<u32> {
        let weit = match r.haltung {
            Kampfart::Halten => return None,
            Kampfart::Frei => VERTEIDIGEN,
            Kampfart::Drauf => BLICK,
        };
        let mut ziel = None;
        let mut ab = f32::MAX;
        for f in sie.iter().filter(|f| crate::platz::nah(f.ort, r.platz, weit)) {
            if Some(f.id) == r.verfolgt {
                return r.verfolgt;
            }
            let d = abstand(mitte, f.ort);
            if d < ab && (r.haltung != Kampfart::Drauf || self.sicht(mitte, f.ort)) {
                (ziel, ab) = (Some(f.id), d);
            }
        }
        ziel
    }
    /// Set the shared approach before the first walker plans, even between two half-second ticks.
    pub(super) fn rottenanmarsch(&mut self, id: u32) {
        let Some(mut r) = self.rotte(id).cloned() else { return };
        let Some(z) = self.tor_im_weg(&r).map(|t| t.welt([0., 1.6])).or_else(|| self.auftragsort(r.auftrag)) else { return };
        let mitte = self.rottenmitte(&r);
        let weit = if r.art == Truppenart::Bogen { SCHUSS } else { ANLAUF };
        r.anlauf = self.anlauf(&r, mitte, z, weit);
        r.platz = r.anlauf.unwrap_or(z);
        r.blick = winkel(r.platz, z);
        *self.rotte_mut(id).unwrap() = r;
    }
    fn greife(&mut self, r: &mut Rotte, da: &[(usize, Ort)], mitte: Ort, sie: &[Feind], kampf: bool) {
        let nah = naechster(sie, mitte);
        let (rammt, gebrochen) = (self.tor_im_weg(r).map(|t| (t.welt([0., 1.6]), self.neben_der_ramme(r, t))), self.tor_gebrochen(r));
        if let Some(anker) = r.angriffsort
            && rammt.is_none()
        {
            if let Some(z) = self.auftragsort(r.auftrag).filter(|&z| abstand(z, anker) <= BLICK) {
                r.platz = z;
                r.blick = winkel(mitte, z);
                r.stand(if kampf || abstand(mitte, z) < 12. { Stand::Kaempft } else { Stand::Marschiert });
            } else {
                (r.auftrag, r.platz, r.angriffsort) = (Auftrag::Halten(anker), anker, None);
                r.stand(Stand::Haelt);
                r.weg.clear();
            }
            return;
        }
        let Some(z) = rammt.map(|t| t.0).or(self.auftragsort(r.auftrag)) else {
            // This one is done with. Whoever else still stands there comes next.
            match nah.filter(|f| abstand(f.ort, mitte) < 40.) {
                Some(f) => r.auftrag = Auftrag::Angreifen(f.id),
                None => {
                    (r.auftrag, r.platz) = (Auftrag::Halten(mitte), mitte);
                    r.stand(Stand::Fertig);
                }
            }
            return;
        };
        let bogen = r.art == Truppenart::Bogen;
        let belagert = matches!(r.auftrag, Auftrag::Belagern(_));
        let da_vorn = nah.is_some_and(|f| abstand(f.ort, mitte) < 12.);
        let dort = |o: Ort| da.iter().filter(|x| abstand(x.1, o) < 5.5).count() * 10 >= da.len() * 7;
        match r.stand {
            Stand::Kaempft => {
                if let Some((_, (platz, blick))) = rammt.filter(|_| !kampf && nah.is_none_or(|f| abstand(f.ort, mitte) > LEINE)) {
                    // Four at the trunk, the others wait beside it.
                    (r.platz, r.blick) = (platz, blick);
                    return;
                }
                if belagert && !gebrochen && !kampf && nah.is_none_or(|f| abstand(f.ort, mitte) > LEINE) {
                    r.stand(Stand::Marschiert);
                    return;
                }
                let ziel = nah.filter(|f| abstand(f.ort, mitte) < 34.);
                let hin = ziel.map_or(z, |f| f.ort);
                r.blick = winkel(mitte, hin);
                if bogen && ziel.is_some() {
                    let d = abstand(r.platz, hin);
                    if !(8. ..18.).contains(&d) || !self.sicht(r.platz, hin) {
                        r.platz = self.anlauf(r, mitte, hin, SCHUSS).unwrap_or(r.platz);
                    }
                } else {
                    r.platz = self.karte.nah(hin).map_or(hin, |f| self.land.ort(f));
                }
                // Nobody left who fights for it, and they stand at the door: it is theirs for now.
                let steht = da.iter().filter(|x| abstand(x.1, z) < 6.).count() * 2 >= da.len();
                if ziel.is_none() && !kampf && steht && r.seit > 4. {
                    if let Auftrag::Angreifen(_) = r.auftrag {
                        r.auftrag = Auftrag::Halten(r.platz);
                    }
                    r.stand(Stand::Fertig);
                }
            }
            Stand::Stellung => {
                r.blick = winkel(r.platz, nah.filter(|f| abstand(f.ort, mitte) < IM_WEG + 6.).map_or(z, |f| f.ort));
                let gegen = self.gegen(r.auftrag);
                let warten = self
                    .unsere_oder_ihre(r.seite)
                    .any(|x| x.id != r.id && x.stand == Stand::Marschiert && gegen.is_some() && self.gegen(x.auftrag) == gegen && abstand(self.rottenmitte(x), z) < 110.);
                // As a line, not one after the other.
                let steht = r.seit > 3. && dort(r.platz);
                if da_vorn || (!belagert || rammt.is_some() || gebrochen) && (steht && !warten || r.seit > GEDULD) {
                    r.stand(Stand::Kaempft);
                } else if let Some(f) = Some(r.seit > ABWARTEN && belagert && steht && !warten).filter(|x| *x).and_then(|_| self.steht_draussen(r, z)) {
                    // The gate does not run away. First those who stand before it and wait for us to go.
                    (r.auftrag, r.anlauf) = (Auftrag::Angreifen(f), None);
                    r.stand(Stand::Marschiert);
                }
            }
            Stand::Fertig => {
                if da_vorn {
                    r.stand(Stand::Kaempft);
                }
            }
            _ => {
                let weit = if bogen { SCHUSS } else { ANLAUF };
                if r.anlauf.is_none_or(|a| !(weit - 9. ..weit + 9.).contains(&abstand(a, z))) {
                    r.anlauf = self.anlauf(r, mitte, z, weit).or(self.karte.nah(z).map(|f| self.land.ort(f)));
                }
                r.platz = r.anlauf.unwrap_or(z);
                r.blick = winkel(r.platz, z);
                r.stand(Stand::Marschiert);
                let im_weg = nah.filter(|f| abstand(f.ort, mitte) < IM_WEG);
                if da_vorn {
                    r.stand(Stand::Kaempft);
                } else if let Some(f) = im_weg.filter(|_| !dort(r.platz)) {
                    // Somebody stands in the way: they close up here, whatever was planned.
                    let hier = self.karte.nah(mitte).map_or(mitte, |f| self.land.ort(f));
                    (r.anlauf, r.platz, r.blick) = (Some(hier), hier, winkel(mitte, f.ort));
                    r.stand(Stand::Stellung);
                } else if dort(r.platz) {
                    r.stand(Stand::Stellung);
                }
            }
        }
    }
    /// The nearest spear of theirs outside of the walls, if all of ours who lie before this castle could have them.
    fn steht_draussen(&self, r: &Rotte, z: Ort) -> Option<u32> {
        let nr = self.gegen(r.auftrag).filter(|_| r.seite == Seite::Wir)?;
        let alle: Vec<u32> = self.unsere_oder_ihre(Seite::Wir).filter(|x| self.gegen(x.auftrag) == Some(nr)).map(|x| x.id).collect();
        if self.aussicht_gegen(&alle, nr) < 0.45 {
            return None;
        }
        let draussen = |m: &&crate::leute::Mensch| m.rolle == Rolle::Nachbar(nr) && m.rotte.is_some() && m.tauglich() && m.drin.is_none() && abstand(m.ort, z) < 90.;
        self.leute.iter().filter(draussen).min_by(|a, b| abstand(a.ort, z).total_cmp(&abstand(b.ort, z))).map(|m| m.id)
    }
    fn unsere_oder_ihre(&self, s: Seite) -> impl Iterator<Item = &Rotte> {
        self.herrschaften.rotten.iter().filter(move |r| r.seite == s)
    }
    /// From where to go in: high, dry, a clear run, trees at the back, and another side than the one a comrade has taken.
    fn anlauf(&mut self, r: &Rotte, mitte: Ort, z: Ort, weit: f32) -> Option<Ort> {
        let bogen = r.art == Truppenart::Bogen;
        let andere: Vec<f32> =
            self.unsere_oder_ihre(r.seite).filter(|x| x.id != r.id && x.im_dienst()).filter_map(|x| x.anlauf).filter(|&a| abstand(a, z) < 45.).map(|a| winkel(z, a)).collect();
        // Whoever stands there with a spear is reckoned with before the first blow already.
        let feinde: Vec<Ort> = match self.gegen(r.auftrag) {
            Some(h) => self.leute.iter().filter(|m| m.rolle == Rolle::Nachbar(h) && m.waffe && m.tauglich() && m.drin.is_none()).map(|m| m.ort).collect(),
            None => self.rottenfeinde(r, z).iter().map(|f| f.ort).collect(),
        };
        let boden = self.land.y(z);
        let mut v: Vec<(f32, Ort)> = (0..20)
            .flat_map(|k| [weit, weit - 4.].map(|d| (k as f32 * std::f32::consts::TAU / 20., d)))
            .filter_map(|(w, d)| {
                let q = [z[0] + d * w.sin(), z[1] + d * w.cos()];
                if !self.karte.gut(q) {
                    return None;
                }
                let baeume = self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && crate::platz::nah(b.ort, q, 6.)).count().min(4) as f32;
                let seite = andere.iter().map(|&a| (a - w).sin().atan2((a - w).cos()).abs()).fold(3.2, f32::min);
                let frei = if bogen { self.sicht(q, z) } else { self.karte.sieht(q, z) };
                let punkte = 0.9 * (self.land.y(q) - boden).clamp(-3., 3.) + 0.15 * baeume - 2. * self.land.nass(q) as u8 as f32 - if frei { 0. } else { 3. }
                    // Spears take them from two sides, bows stay where the spears can cover them.
                    + if seite < if bogen { 0.35 } else { 1. } { -1.6 } else if seite < if bogen { 1.1 } else { 2.5 } { 0.6 } else { 0. }
                    - 0.05 * abstand(mitte, q)
                    // Not past their spears to get there.
                    - 1.5 * feinde.iter().filter(|&&f| abstand(f, q) < 11. || crate::kampf::zum_weg(mitte, q, f) < 7.).count().min(2) as f32;
                Some((punkte, q))
            })
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().take(5).map(|x| x.1).find(|&q| self.karte.suche(mitte, q).is_some())
    }
    fn rottenplatz(&self, r: &Rotte, id: u32) -> Ort {
        // While planning, the walker himself is out of self.leute. He still counts, including for his own rank.
        let (mut k, mut n) = (0, 0);
        for &i in &r.leute {
            if i == id {
                k = n;
                n += 1;
            } else if self.wer(i).is_some_and(|m| m.tauglich()) {
                n += 1;
            }
        }
        let o = r.formation.platz(r.platz, r.blick, k, n);
        if self.karte.gut(o) { o } else { self.karte.nah(o).map(|f| self.land.ort(f)).filter(|&q| abstand(q, r.platz) < 9.).unwrap_or(r.platz) }
    }
    fn greifweite(r: &Rotte) -> f32 {
        if r.auftrag == Auftrag::Zurueck || matches!(r.auftrag, Auftrag::Halten(_)) && r.haltung == Kampfart::Halten {
            return 0.;
        }
        match r.stand {
            Stand::Kaempft if !matches!(r.auftrag, Auftrag::Halten(_)) => 30.,
            Stand::Marschiert => 7.,
            _ => HERAN,
        }
    }
    /// Whoever walks where nobody is any more, or past somebody who has come near, thinks again.
    fn wecke(&mut self, id: u32, da: &[(usize, Ort)], sie: &[Feind], gedreht: bool) {
        let Some(r) = self.rotte(id).cloned() else { return };
        if r.auftrag == Auftrag::Zurueck || r.wehr.is_some() {
            return;
        }
        let weit = Self::greifweite(&r);
        let posten = r.seite == Seite::Wir && matches!(r.auftrag, Auftrag::Halten(_)) && self.im_raub(id).is_none();
        let ziel = r.verfolgt.and_then(|id| self.wer(id)).map(|m| m.ort);
        for &(i, _) in da {
            let m = &self.leute[i];
            if m.gegner.is_some() || m.hoch > 0. || m.traegt.is_some() || matches!(m.haltung, Haltung::Schuss | Haltung::Getroffen) {
                continue;
            }
            if posten {
                if r.stand == Stand::Marschiert {
                    continue;
                }
                let neu = match m.plan.front() {
                    Some(Tun::Geh(o) | Tun::Renn(o)) => match ziel {
                        Some(z) => abstand(*o, z) > 3.,
                        None => !m.marschiert && abstand(*o, self.rottenplatz(&r, m.id)) > 1.,
                    },
                    Some(Tun::Tu(Haltung::Stehen, ..)) => ziel.is_some() || gedreht,
                    _ => false,
                };
                if neu {
                    self.neu_planen(i);
                }
                continue;
            }
            if self.angriffsziel(&r).is_some() {
                // In striking distance hinterher() follows the individual target.
                if m.ziel.is_none() && abstand(m.ort, r.platz) < 35. {
                    self.neu_planen(i);
                }
                continue;
            }
            let nah = naechster(sie, m.ort);
            let hand = self.rammhand(m.id).map(|r| r.0.lage.map_or(m.ort, |l| l.0));
            let neu = match m.plan.front() {
                Some(Tun::Geh(o) | Tun::Renn(o)) => {
                    let zum_feind = sie.iter().any(|f| abstand(f.ort, *o) < 3.);
                    let soll = self.rottenplatz(&r, m.id);
                    !zum_feind && (nah.is_some_and(|f| abstand(f.ort, m.ort) < weit) || !self.leute[i].marschiert && hand.map_or(abstand(soll, *o) > 3., |l| abstand(l, *o) > 5.))
                }
                Some(Tun::Tu(Haltung::Stehen, ..)) => gedreht && hand.is_none() || nah.is_some_and(|f| abstand(f.ort, m.ort) < weit),
                _ => false,
            };
            if neu {
                self.neu_planen(i);
            }
        }
    }
    /// An explicit target takes precedence, unless they still have to get through the gate.
    pub(crate) fn angriffsziel(&self, r: &Rotte) -> Option<u32> {
        match r.auftrag {
            Auftrag::Angreifen(id) if r.angriffsort.is_some() && self.tor_im_weg(r).is_none() => Some(id),
            _ => None,
        }
    }
    /// What one of them does next. False: nothing out of the ordinary, they live like everybody else.
    pub(crate) fn rotten_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !m.tauglich() {
            return false;
        }
        let Some(r) = m.rotte.and_then(|r| self.rotte(r)).cloned() else { return false };
        let wir = r.seite == Seite::Wir;
        if wir && r.art == Truppenart::Wache && !r.im_dienst() {
            return false;
        }
        m.marschiert = false;
        if wir && self.waffe_holen(m, p) {
            return true;
        }
        let raub = if wir { self.im_raub(r.id).cloned() } else { None };
        if wir && raub.is_none() && (m.traegt.is_some() || m.buendel || m.eimer) {
            return false;
        }
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        let h = self.stunde();
        let platz = self.rottenplatz(&r, m.id);
        if !r.im_dienst() {
            if wir && (self.alarm() || self.verfolgung() || m.ziel.is_some() || m.posten.is_some()) {
                return false;
            }
            let tag = (6. ..18.9).contains(&h);
            if wir && (!tag || h > 12. && !m.tagwerk.mittag) {
                return false;
            }
            // Of theirs two keep watch at night, and more where one has been robbed.
            let wachen = if let Seite::Herr(h) = r.seite { self.nachtwache(h) } else { 0 };
            let wacht = r.leute.iter().take(wachen).any(|&i| i == m.id);
            if !wir && !tag && !wacht {
                let burg = if let Seite::Herr(h) = r.seite { self.herrschaft(h).and_then(|h| h.dorf.bauten.first()).map(|b| (b.id, b.tuer())) } else { None };
                if let Some((id, t)) = burg {
                    if m.drin.is_none() {
                        p.extend([Tun::Geh(t), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))]);
                    }
                    p.push_back(tu(Haltung::Liegen, 20.));
                    return true;
                }
            }
            if abstand(m.ort, platz) > 0.8 {
                p.push_back(Tun::Geh(platz));
            }
            let vor = |l: f32| [platz[0] + l * r.blick.sin(), platz[1] + l * r.blick.cos()];
            p.push_back(Tun::Schau(vor(5.)));
            // They lunge at the air from time to time, all of them at once.
            if (h * 4.) as u32 % 5 == 1 {
                (0..3).for_each(|_| p.extend([tu(Haltung::Schlag, crate::kampf::HIEB), tu(Haltung::Stehen, 0.8)]));
            } else {
                p.push_back(tu(Haltung::Stehen, 5. + (m.id % 5) as f32));
            }
            return true;
        }
        if r.stand == Stand::Flieht {
            match r.seite {
                Seite::Herr(h) => {
                    let Some((id, t)) = self.herrschaft(h).and_then(|h| h.dorf.bauten.first()).map(|b| (b.id, b.tuer())) else { return false };
                    // Too late for the gate: behind the next door.
                    let haus = self.herrschaften.liste[h as usize].dorf.bauten.iter().filter(|b| b.art == crate::bauen::Art::Wohnhaus && b.fertig() && self.ausgesperrt(h, m.ort));
                    let haus = haus.map(|b| (b.id, b.tuer())).min_by(|a, b| abstand(a.1, m.ort).total_cmp(&abstand(b.1, m.ort)));
                    let (id, t) = haus.unwrap_or((id, t));
                    if m.drin.is_none() {
                        p.extend([Tun::Renn(t), Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Rein(id))]);
                    }
                    p.push_back(tu(Haltung::Stehen, 8.));
                }
                Seite::Wir => {
                    if abstand(m.ort, platz) > 1. {
                        p.push_back(Tun::Renn(self.heerstueck(&r, m, platz).unwrap_or(platz)));
                    }
                    p.push_back(tu(Haltung::Stehen, 1.));
                }
            }
            return true;
        }
        if let Some(post) = &r.wehr {
            if let Some(&(_, ort)) = post.unten.iter().find(|x| x.0 == m.id) {
                return self.einruecken(&r, m, p, ort, true);
            }
            if self.zum_wehrgang(m, post, p) {
                return true;
            }
        }
        if let Some(z) = self.angriffsziel(&r) {
            if abstand(m.ort, r.platz) < 35. {
                m.ziel = Some(z);
                if self.auf_ihn(m, p) {
                    return true;
                }
            }
            m.ziel = None;
            return self.einruecken(&r, m, p, platz, true);
        }
        if wir && raub.is_none() && (matches!(r.auftrag, Auftrag::Halten(_)) || r.auftrag == Auftrag::Zurueck) {
            if r.auftrag != Auftrag::Zurueck && r.stand != Stand::Marschiert {
                let bogen = self.schuetze(m);
                if bogen && (!r.runde.is_empty() || abstand(m.ort, platz) < 1.) {
                    let ziel = self
                        .gegner_fuer(m)
                        .filter(|f| (4.5..19.).contains(&abstand(f.ort, m.ort)) && self.schusssicht(m, f))
                        .min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))
                        .map(|f| (f.gegner.is_some(), f.ort, f.id));
                    if let Some(f) = ziel {
                        return self.auf_den_feind(m, p, f);
                    }
                }
                if let Some(f) = r.verfolgt.and_then(|id| self.wer(id)).filter(|m| m.tot.is_none()) {
                    return self.auf_den_feind(m, p, (f.gegner.is_some(), f.ort, f.id));
                }
            }
            return self.einruecken(&r, m, p, platz, r.runde.is_empty());
        }
        let weit = Self::greifweite(&r);
        let leine = matches!(r.auftrag, Auftrag::Halten(_) | Auftrag::Belagern(_));
        let nah: Vec<(bool, Ort, u32)> = self
            .gegner_fuer(m)
            .filter(|f| f.hoch <= 0. && crate::platz::nah(f.ort, m.ort, 34.) && !self.getrennt(f.ort, m.ort))
            .filter(|f| !leine || f.gegner.is_some() && abstand(f.ort, m.ort) < HERAN || abstand(f.ort, r.platz) < LEINE)
            .map(|f| (f.gegner.is_some(), f.ort, f.id))
            .collect();
        let eilig = nah.iter().any(|f| abstand(f.1, m.ort) < 30.);
        if self.auf_den_wall(m, &r, p) {
            return true;
        }
        if r.art == Truppenart::Bogen && m.waffe {
            // Too close for a bow: behind the spears, if there are any.
            let dicht = nah.iter().filter(|f| !f.0 && abstand(f.1, m.ort) < 6.).min_by(|a, b| abstand(a.1, m.ort).total_cmp(&abstand(b.1, m.ort)));
            if let Some(f) = dicht.filter(|_| r.haltung != Kampfart::Halten || !matches!(r.auftrag, Auftrag::Halten(_))) {
                let w = winkel(f.1, m.ort);
                let zurueck = (0..7).map(|k| w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.4 } else { -0.4 }).map(|w| [m.ort[0] + 7. * w.sin(), m.ort[1] + 7. * w.cos()]);
                let platz = zurueck.into_iter().find(|&q| self.karte.gut(q) && self.karte.sieht(m.ort, q) && nah.iter().all(|f| abstand(f.1, q) > 6.));
                if let Some(q) = platz.filter(|_| abstand(f.1, m.ort) > 2.5) {
                    p.push_back(Tun::Renn(q));
                    return true;
                }
                return self.auf_den_feind(m, p, *f);
            }
            let schuss = self.gegner_fuer(m).filter(|f| (4.5..19.).contains(&abstand(f.ort, m.ort)) && self.schusssicht(m, f)).map(|f| (f.gegner.is_some(), f.ort, f.id)).next();
            if let Some(f) = schuss {
                return self.auf_den_feind(m, p, f);
            }
        } else {
            // Whoever is free first; where two are at it already, the third comes from the side.
            let f = nah.iter().filter(|f| abstand(f.1, m.ort) < weit).min_by(|a, b| {
                let w = |f: &(bool, Ort, u32)| abstand(f.1, m.ort) + if f.0 { 7. } else { 0. };
                w(a).total_cmp(&w(b))
            });
            if let Some(f) = f {
                return self.auf_den_feind(m, p, *f);
            }
        }
        if let Some((ramme, k, tor)) = self.rammhand(m.id) {
            self.an_die_ramme(m, ramme, k, tor, p);
            return true;
        }
        // One of them has a torch under his coat.
        if let Some((z, ziel)) = raub.as_ref().and_then(|z| Some((z, z.ziel?)))
            && z.stand == Zugstand::Beute
            && z.brand == Some(false)
            && self.beladen(z, m)
            && self.himmel().nass(self.uhr()) <= 0.3
            && !self.leute.iter().any(|x| x.id != m.id && x.rotte == m.rotte && x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Brand(_)))))
        {
            p.extend([Tun::Geh(z.ort), Tun::Schau(self.fremder_bau(ziel).map_or(z.ort, |b| b.1.ort)), Tun::Tu(Haltung::Suchen, 3., Wirkung::Brand(ziel))]);
            return true;
        }
        // The door is open: everybody takes his share.
        if let Some(z) = raub.filter(|z| z.stand == Zugstand::Beute && !self.beladen(z, m) && self.zug_last(z).is_some()) {
            let w = m.id as f32 * 2.4;
            let o = [z.ort[0] + 1.3 * w.sin(), z.ort[1] + 1.3 * w.cos()];
            let o = if self.karte.gut(o) { o } else { z.ort };
            if abstand(m.ort, o) > 0.9 {
                p.push_back(Tun::Renn(o));
            }
            p.push_back(Tun::Tu(Haltung::Heben, 3. + (m.id % 4) as f32 * 0.5, Wirkung::Beute(z.id)));
            return true;
        }
        self.einruecken(&r, m, p, platz, eilig || r.stand == Stand::Kaempft)
    }
    fn einruecken(&self, r: &Rotte, m: &mut Mensch, p: &mut VecDeque<Tun>, platz: Ort, eilig: bool) -> bool {
        // Close ranks at a post. On the way into a fight a step either way is fine.
        let genau = r.seite == Seite::Wir && matches!(r.auftrag, Auftrag::Halten(_));
        if abstand(m.ort, platz) > if genau { 0.45 } else { 0.8 } {
            let stueck = self.heerstueck(r, m, platz);
            m.marschiert = stueck.is_some() || abstand(m.ort, platz) > 30.;
            let hin = stueck.unwrap_or(platz);
            let heim = matches!(r.seite, Seite::Herr(h) if self.in_der_burg(h, r.platz));
            p.push_back(if eilig || heim { Tun::Renn(hin) } else { Tun::Geh(hin) });
        } else {
            let o = if genau { m.ort } else { platz };
            p.push_back(Tun::Schau([o[0] + 6. * r.blick.sin(), o[1] + 6. * r.blick.cos()]));
            p.push_back(Tun::Tu(Haltung::Stehen, 1.2, Wirkung::Nichts));
        }
        true
    }

    // Theirs, at home

    /// Every other second whoever commands over there looks at who is coming: meet them, wait on good ground, or call up the forks.
    fn verteidigen(&mut self, nr: usize) {
        let h = &self.herrschaften.liste[nr];
        let seite = Seite::Herr(nr as u8);
        if !h.dorf.da {
            return;
        }
        let (platz, wagemut, ruhe) = (h.platz.clone(), h.wesen.wagemut, h.dorf.ruhe_bis > self.zeit);
        let (mitte, vor) = (platz.mitte(), platz.wachplatz(0., 1.5));
        // Whoever has been here with a sack is followed a good way.
        let jagd: Vec<u32> = self
            .herrschaften
            .zuege
            .iter()
            .filter(|z| z.bemerkt && z.gegen == seite && matches!(z.stand, Zugstand::Beute | Zugstand::Rueckweg))
            .flat_map(|z| z.rotten.iter().copied())
            .collect();
        let sicht = if self.belagert(nr as u8) { super::tor::VOR_DER_BURG } else { 75. };
        let weit = |r: u32| if jagd.contains(&r) { VERFOLGEN } else { sicht };
        let unsere: Vec<(u32, Ort, Macht)> = self
            .unsere_rotten()
            .filter(|r| !self.heimlich(r.id))
            .map(|r| (r.id, self.rottenmitte(r), self.rottenmacht(r)))
            .filter(|r| r.2.koepfe > 0. && platz.fern(r.1) < weit(r.0))
            .collect();
        let stehen: Vec<u32> = self.unsere_oder_ihre(seite).filter(|r| r.stand != Stand::Flieht && self.rottenleute(r).any(|m| m.drin.is_none())).map(|r| r.id).collect();
        // The watch at the gate only knows the castle.
        let (tor, stehen): (Vec<u32>, Vec<u32>) = stehen.into_iter().partition(|&r| self.rotte(r).is_some_and(|r| r.torwache));
        if !self.feindlich(nr as u8) || unsere.is_empty() {
            for id in stehen.into_iter().chain(tor) {
                if self.rotte(id).is_some_and(|r| r.im_dienst() && r.auftrag != Auftrag::Zurueck) {
                    self.beauftrage(id, Auftrag::Zurueck);
                }
            }
            return;
        }
        if ruhe {
            return;
        }
        // Nobody sleeps through that.
        let burg = self.herrschaften.liste[nr].dorf.bauten.first().map(|b| b.tuer()).unwrap_or(vor);
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.rolle == Rolle::Nachbar(nr as u8)
                && m.waffe
                && m.tauglich()
                && m.drin.is_some()
                && m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| r.stand != Stand::Flieht || r.herz > FASST_SICH)
            {
                self.leute[i].ort = burg;
                self.neu_planen(i);
            }
        }
        let wir = Macht::zusammen(stehen.iter().filter_map(|&i| self.rotte(i)).map(|r| self.rottenmacht(r)));
        // One after the other is easier than all at once: whom of them could we have before the rest is there?
        let ziel = unsere
            .iter()
            .filter(|u| platz.fern(u.1) < weit(u.0) - 13.)
            .map(|u| {
                let dabei = unsere.iter().filter(|x| abstand(x.1, u.1) < 26.).map(|x| x.2);
                (aussicht(wir, Macht::zusammen(dabei)) - 0.002 * abstand(u.1, mitte), u.0, u.1)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let alle = aussicht(wir, Macht::zusammen(unsere.iter().map(|u| u.2)));
        if alle < RUFT && !self.unsere_oder_ihre(seite).any(|r| r.art == Truppenart::Landsturm) {
            self.landsturm(nr);
        }
        // Behind a wall one waits, unless they are few enough to be chased off.
        let hof = self.burghof(nr as u8).filter(|_| self.belagert(nr as u8));
        let (heil, offen) = self.burgtor(nr as u8).and_then(|t| Some((t.haelt(), t.wehr.as_ref()?.offen > 0.5))).unwrap_or((false, true));
        let greift = ziel.filter(|z| z.0 > 0.68 - 0.3 * wagemut + if hof.is_some() { 0.2 } else { 0. } && (hof.is_none() || heil));
        for id in tor {
            if let Some(o) = hof.filter(|&o| self.rotte(id).is_some_and(|r| r.auftrag != Auftrag::Halten(o))) {
                self.beauftrage(id, Auftrag::Halten(o));
            }
        }
        for id in stehen {
            let Some(r) = self.rotte(id) else { continue };
            // An order stands for a while, or they would only run to and fro.
            let laeuft = r.im_dienst() && r.auftrag != Auftrag::Zurueck && r.seit < 6. && hof.is_none();
            if laeuft || greift.is_some() && matches!(r.auftrag, Auftrag::Angreifen(z) if self.wer(z).is_some_and(|m| m.tot.is_none())) {
                continue;
            }
            // Whoever is shut out does what he would do without a wall.
            let hof = hof.filter(|_| offen || self.rotte(id).is_some_and(|r| self.in_der_burg(nr as u8, self.rottenmitte(r))));
            if let Some(o) = hof.filter(|_| greift.is_none()) {
                if self.rotte(id).is_some_and(|r| r.auftrag != Auftrag::Halten(o)) {
                    self.beauftrage(id, Auftrag::Halten(o));
                }
                continue;
            }
            let a = match greift {
                Some((_, u, _)) => {
                    let o = self.rottenmitte(self.rotte(id).unwrap());
                    let mann = self.rotte(u).and_then(|u| self.rottenleute(u).min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o))).map(|m| m.id));
                    mann.map(Auftrag::Angreifen)
                }
                None => {
                    // The castle at the back, the bows behind the spears, and as high as it goes.
                    let von = unsere.iter().min_by(|a, b| abstand(a.1, mitte).total_cmp(&abstand(b.1, mitte))).map_or(vor, |u| u.1);
                    let hinten = if r.art == Truppenart::Bogen { 5. } else { 0. };
                    let w = winkel(mitte, von);
                    let gut = (-3..=3).map(|k| w + k as f32 * 0.3).map(|w| [mitte[0] + (19.5 - hinten * 0.4) * w.sin(), mitte[1] + (19.5 - hinten * 0.4) * w.cos()]);
                    let gut = gut.filter(|&q| self.karte.gut(q)).max_by(|a, b| {
                        let p = |q: Ort| self.land.y(q) - 0.08 * abstand(q, vor) - 0.04 * abstand(q, von);
                        p(*a).total_cmp(&p(*b))
                    });
                    Some(Auftrag::Halten(gut.unwrap_or(vor)))
                }
            };
            // They turn with whoever goes round them, but not for every step.
            let steht = matches!((self.rotte(id).map(|r| r.auftrag), a), (Some(Auftrag::Halten(x)), Some(Auftrag::Halten(y))) if abstand(x, y) < 10.);
            if let Some(a) = a.filter(|_| !steht) {
                self.beauftrage(id, a);
            }
        }
    }
    /// Forks and flails: whoever is grown and near comes out, but never more than half of them.
    fn landsturm(&mut self, nr: usize) {
        let rolle = Rolle::Nachbar(nr as u8);
        let kann: Vec<u32> = self.leute.iter().filter(|m| m.rolle == rolle && !m.waffe && m.rotte.is_none() && m.wer != Wer::Kind && m.tauglich()).map(|m| m.id).collect();
        let n = (kann.len() / 2).min(LANDSTURM);
        if n < KLEINSTE {
            return;
        }
        let id = self.herrschaften.nummer();
        let hof = self.burghof(nr as u8).filter(|_| self.belagert(nr as u8));
        let ort = hof.unwrap_or(self.herrschaften.liste[nr].platz.wachplatz(5., 1.5));
        let dreh = self.herrschaften.liste[nr].platz.dreh;
        let ids: Vec<u32> = kann.into_iter().take(n).collect();
        self.herrschaften.rotten.push(Rotte {
            id,
            seite: Seite::Herr(nr as u8),
            art: Truppenart::Landsturm,
            leute: ids.clone(),
            herz: 0.55,
            sammelplatz: ort,
            platz: ort,
            blick: dreh,
            start: n as u16,
            ..Default::default()
        });
        for i in 0..self.leute.len() {
            if ids.contains(&self.leute[i].id) {
                self.leute[i].rotte = Some(id);
                self.neu_planen(i);
            }
        }
        self.beauftrage(id, Auftrag::Halten(ort));
    }
    /// For the pointer: what a click there would do for all of these at once.
    pub fn rottenziele(&self, ids: &[u32], k: Klick) -> Vec<(u32, Result<Auftrag, crate::bauen::Nein>)> {
        ids.iter().map(|&i| (i, self.rottenziel(i, k))).collect()
    }
}
impl Mensch {
    /// Of a lordship: under arms, or called out with a fork.
    pub(crate) fn waffe_oder_gabel(&self) -> bool {
        self.waffe || self.rotte.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::rotte::Formation;
    use super::*;

    #[test]
    fn aufstellung_schuetzt_vor_klingen_oder_pfeilen() {
        let mut w = Welt::probeland(4, None);
        let a = Mensch { id: 501, ort: [-35., 30.], ..Default::default() };
        let z = Mensch { id: 502, ort: [-34., 30.], rotte: Some(5), ..Default::default() };
        w.herrschaften.rotten.push(Rotte { id: 5, auftrag: Auftrag::Halten(z.ort), ..Default::default() });
        let mut schutz = |formation| {
            w.rotte_mut(5).unwrap().formation = formation;
            (w.kampflage(&a, &z), w.schusslage(&a, &z))
        };
        let (k, p) = schutz(Formation::Reihe);
        assert_eq!((k, p), (1., 0.));
        for (f, faktor) in [(Formation::Block, -1.), (Formation::Locker, 1.)] {
            let (nah, fern) = schutz(f);
            assert!((0.05..0.1).contains(&((nah / k - 1.) * faktor)));
            assert!((0.04..0.08).contains(&((p - fern) * faktor)));
        }
    }
}
