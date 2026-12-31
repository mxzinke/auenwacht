//! What the evening at the tavern and the dark bring: gossip, quarrels, thieves.
use crate::bauen::Art::*;
use crate::ereignis::Ereignis;
use crate::gebiet::Wissen;
use crate::kampf::Bande;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::markt::Gast;
use crate::welt::Was;
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Who sets out for our stores tonight. Decided at dusk, so that somebody may know.
#[derive(Clone, Serialize, Deserialize)]
pub struct Vorhaben {
    pub start: Ort,
    pub koepfe: u16,
    /// In the dusk already, while people are still about.
    #[serde(default)]
    pub frueh: bool,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Klatsch {
    /// Somebody saw the colour of the rock.
    Ader(u32),
    /// This dealer needs this badly and pays more, on that day.
    Markt(Gast, Ware, u32),
    Raeuber(Ort, u16),
    Dieb,
    /// Two families do not talk any more, and which story it is.
    Zank(u32, u32, u8),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Geruecht {
    pub mensch: u32,
    pub name: String,
    pub was: Klatsch,
    pub gehoert: bool,
    pub tag: u32,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Urteil {
    /// A round of beer for both.
    Runde,
    /// This family is right.
    Recht(u32),
}
/// Thalers on top for what a dealer needs badly.
pub const DRINGEND: i32 = 2;
/// How near a guard with a lantern must come to see a thief.
pub const LATERNE: f32 = 9.;
const LANGFINGER: [&str; 6] = ["Klau-Klaus", "Langfinger-Lutz", "Der leise Lothar", "Greif-Gisbert", "Mopps", "Stibitz-Fritz"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gruende {
    pub voll: bool,
    pub dunkel: bool,
    pub unbewacht: bool,
}

struct Nacht {
    lichter: Vec<(Ort, f32)>,
    wachen: Vec<Ort>,
}

impl Nacht {
    fn neu(w: &Welt) -> Self {
        let wachen: Vec<_> = w.dorf().filter(|m| m.drin.is_none() && w.ist_wache(m)).map(|m| m.ort).collect();
        let mut lichter: Vec<_> = w
            .bauten
            .iter()
            .filter(|b| b.fertig())
            .filter_map(|b| {
                let radius = match b.art {
                    Burg => 14.,
                    Taverne | Gaestehaus => 11.,
                    Wachturm => 10.,
                    Tor => 8.,
                    Wohnhaus if w.haushalte.iter().any(|h| w.heim(h.id) == b.id) => 5. + (b.saat % 5) as f32 * 0.5,
                    _ => return None,
                };
                Some((if b.art == Tor { b.ort } else { b.tuer() }, radius))
            })
            .collect();
        lichter.extend(wachen.iter().map(|&o| (o, LATERNE)));
        Self { lichter, wachen }
    }
    fn licht(&self, o: Ort) -> f32 {
        self.lichter.iter().map(|&(p, r)| 1. - abstand(o, p) / r).fold(0., f32::max)
    }
    fn frei(&self, o: Ort) -> f32 {
        self.wachen.iter().map(|&p| abstand(o, p)).fold(40., f32::min)
    }
    fn gruende(&self, b: &crate::Bau) -> Gruende {
        Gruende { voll: b.lager().summe() >= b.raum().max(2) / 2, dunkel: self.licht(b.tuer()) < 0.25, unbewacht: self.frei(b.tuer()) > LATERNE }
    }
}

impl Welt {
    pub(crate) fn dieb(&self, bande: u32) -> bool {
        self.banden.iter().any(|b| b.id == bande && b.dieb)
    }
    pub fn ist_dieb(&self, m: &Mensch) -> bool {
        matches!(m.rolle, Rolle::Raeuber(b) if self.dieb(b)) && m.tot().is_none()
    }
    /// How the raid went, told once it is over: at six for whoever slept through it, by day within the hour.
    /// What lies at their fire is missing, whatever the others came home with.
    fn raubbilanz(&mut self, h: u32) {
        if self.alarm() || !(6..20).contains(&h) {
            return;
        }
        let Some((tot, fort)) = self.geschichte.nachtwerk.take() else { return };
        let am_tag = std::mem::take(&mut self.geschichte.tagwerk);
        let feuer = self.banden.iter().filter(|b| b.lager.is_none() && !b.dieb && !b.entlassen);
        let im_wald = feuer.clone().fold((0, 0), |s, b| {
            let traegt: u16 = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id) && m.tot().is_none()).filter_map(|m| m.traegt()).map(|x| x.1).sum();
            (s.0 + b.hort.summe() + traegt, s.1 + b.truhe.max(0))
        });
        let ort = feuer.max_by_key(|b| b.hort.summe() as i32 + b.truhe.max(0)).filter(|_| im_wald != (0, 0)).map_or(self.bauten[0].ort, |b| b.start);
        self.melde(Was::Bilanz { tot, fort, am_tag, im_wald }, ort);
    }
    pub(crate) fn nacht_stunde(&mut self, h: u32) {
        self.raubbilanz(h);
        match h {
            0 => {
                for h in &mut self.haushalte {
                    h.streittag_vorbei();
                }
            }
            18 => self.dunkle_plaene(),
            8 if !self.geschichte.gefallene.is_empty() => {
                let namen = std::mem::take(&mut self.geschichte.gefallene);
                let ort = self.graeber.iter().rev().find(|g| namen.contains(&g.name)).map_or(self.bauten[0].ort, |g| g.ort);
                self.melde(Was::Abschied(namen), ort);
            }
            // A band comes early: a gate takes its time, and by daylight they have to be gone.
            20 | 22 if self.vorhaben.as_ref().is_some_and(|v| v.koepfe > 0 && (h == 22 || v.frueh)) => {
                let Some(v) = self.vorhaben.take() else { return };
                self.naechste += 1;
                // Before a closed ring a big band splits: the trunk here, a ladder over there.
                let dort = if self.ring.zu && v.koepfe >= 8 { self.andere_seite(v.start) } else { None };
                let leise = if dort.is_some() { v.koepfe.div_ceil(3) } else { 0 };
                self.bande(v.start, v.koepfe - leise, None);
                self.verbannte_dabei();
                if let Some(o) = dort {
                    self.zweite_bande(o, leise);
                }
                self.geschichte.letzter_ueberfall = self.tag();
                self.geschichte.ueberfaelle += 1;
                self.verkuenden();
            }
            23 => {
                let Some(v) = self.vorhaben.take() else { return };
                // The way through the wood is no secret: he shows up where the dogs begin to listen.
                let start = self.am_waldrand(v.start);
                self.naechste += 1;
                let id = self.naechste;
                self.banden.push(Bande { id, start, koepfe: 1, lager: None, dieb: true, gehoert: false, ..Bande::default() });
                let name = LANGFINGER[self.zufall.unter(LANGFINGER.len())];
                let gesicht = 100 + self.zufall.unter(16) as u8;
                self.mensch(name, Wer::Mann, 0, Rolle::Raeuber(id), start, gesicht);
                self.geschichte.letzter_dieb = self.tag();
            }
            _ => {}
        }
    }
    fn dunkle_plaene(&mut self) {
        let wurf = self.zufall.zahl();
        // The whole valley is searched for it, so only when somebody comes.
        let start = |w: &Self| w.karte.nah_ort(w.versteck_nach(wurf)).filter(|&o| !w.drinnen(o)).unwrap_or_else(|| w.eingang());
        let wachen = self.dorf().filter(|m| self.ist_wache(m)).count() as f32;
        if self.vorhaben.is_none()
            && let Some(koepfe) = self.ueberfall_heute(wachen)
        {
            let ein = self.eingang();
            let von = if !self.land.zufahrt.is_empty() && self.rastbar(ein) && !self.drinnen(ein) { ein } else { start(self) };
            self.vorhaben = Some(Vorhaben { start: von, koepfe, frueh: self.tag() > 24 && (self.tag() ^ self.saat as u32) % 3 == 0 });
        }
        if self.vorhaben.is_none() && self.nacht_am_karren() {
            self.vorhaben = Some(Vorhaben { start: start(self), koepfe: 0, frueh: false });
        }
        let seit = self.tag().saturating_sub(self.geschichte.letzter_dieb.max(4));
        if self.vorhaben.is_none()
            && self.rang >= crate::wunsch::Rang::Hofdorf
            && seit >= 3
            && self.verlockung() > 60.
            && self.zufall.zahl() < 0.5 * self.diebesgefahr() * self.schutz(true) / (1. + 0.12 * wachen)
        {
            self.vorhaben = Some(Vorhaben { start: start(self), koepfe: 0, frueh: false });
        }
        self.feuerschein();
    }
    /// Fires in the wood do not stay a secret: whoever comes home late has seen them, and says so at once.
    fn feuerschein(&mut self) {
        let Some(v) = self.vorhaben.as_ref().filter(|v| v.koepfe > 0) else { return };
        let was = Klatsch::Raeuber(v.start, v.koepfe);
        let start = v.start;
        let Some((id, name, ort)) = self
            .dorf()
            .filter(|m| m.id != 0 && m.tauglich() && !self.ist_wache(m))
            .map(|m| (m, abstand(m.ort, start) + if m.drin.is_some() { 100. } else { 0. }))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(m, _)| (m.id, m.name.clone(), m.ort))
        else {
            return;
        };
        self.geruecht = Some(Geruecht { mensch: id, name: name.clone(), was, gehoert: false, tag: self.tag() });
        self.melde(Was::Feuerschein(name), ort);
    }
    /// The same night-time assessment is available the morning after.
    pub fn diebstahlgruende(&self, bau: u32) -> Option<Gruende> {
        Some(Nacht::neu(self).gruende(self.bau(bau)?))
    }
    /// As things stood when the hand was in the shelf, less what is gone already.
    pub(crate) fn merke_tat(&mut self, dieb: u32, bau: u32, ware: Ware, menge: u16) {
        let Some(b) = self.bau(bau) else { return };
        let mut vorher = b.clone();
        vorher.einlagern(ware, menge);
        let warum = Nacht::neu(self).gruende(&vorher);
        let tag = self.tag();
        self.taten.push(crate::welt::Tat { dieb, bau, ware, menge, tag, warum, weg: false });
    }
    pub(crate) fn diebesgut_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Fortgegangen { mensch: m } = e else { return };
        if let (Rolle::Raeuber(_), Some((w, n))) = (m.rolle, m.traegt()) {
            let laut = !self.raeuber_rastet(m);
            self.gestohlen(m.id, m.ort, w, n, laut);
        }
    }
    pub(crate) fn taten_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Ausgetragen { da, .. } = e else { return };
        let tag = self.tag();
        self.taten.retain(|t| if t.weg { t.tag + 4 > tag } else { da.contains(&t.dieb) });
    }
    /// Out of reach with it.
    pub(crate) fn gestohlen(&mut self, wer: u32, wo: Ort, w: Ware, n: u16, laut: bool) {
        let tag = self.tag();
        let bau = self.taten.iter_mut().find(|t| t.dieb == wer && !t.weg).map(|t| {
            (t.weg, t.tag) = (true, tag);
            t.bau
        });
        // One wants to see the shelf, not the edge of the wood.
        let ort = bau.and_then(|b| self.bau(b)).map_or(wo, |b| b.tuer());
        if laut {
            self.melde(Was::Diebstahl(w, n), ort);
        }
        if let Some(k) = self.karren() {
            self.merke_entschieden(crate::stunde::Tat::Gestohlen, k.ort);
        }
        // They live on it, but not that fast.
        self.geschichte.raubgut.push((w, n));
        let zuviel = self.geschichte.raubgut.len().saturating_sub(10);
        self.geschichte.raubgut.drain(..zuviel);
    }
    /// The last theft from a house, as long as people still talk about it.
    pub fn bestohlen(&self, bau: u32) -> Option<&crate::welt::Tat> {
        self.taten.iter().rev().find(|t| t.weg && t.bau == bau && self.tag() <= t.tag + 1)
    }
    pub(crate) fn schleichweg(&self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let mut k = self.raeuberkarte().map_or_else(|| self.karte.nackt(), |k| k.nackt());
        // Clear cached daylight paths before adding the light of windows and lanterns.
        k.auffrischen(&self.land);
        for (o, r) in Nacht::neu(self).lichter {
            let n = r.ceil() as i32;
            for x in -n..=n {
                for z in -n..=n {
                    let Some(f) = self.land.feld([o[0] + x as f32, o[1] + z as f32]) else { continue };
                    if k.kosten[f] > 0 {
                        let hell = (1. - abstand(o, self.land.ort(f)) / r).max(0.);
                        k.kosten[f] = k.kosten[f].saturating_add((hell * 90.) as u8);
                    }
                }
            }
        }
        k.suche(von, nach)
    }
    /// In and out through the dark, where no guard stands.
    pub(crate) fn dieb_plan(&mut self, m: &Mensch, b: &Bande) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let hell = (5. ..21.).contains(&self.stunde());
        if m.traegt().is_some() || b.flieht || hell {
            p.push_back(if b.flieht || hell { Tun::Renn(b.start) } else { Tun::Geh(b.start) });
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort));
            return p;
        }
        let hin = self.raeuberkarte().map(|k| k.von_hier(m.ort));
        let kommt = |o: Ort| hin.as_ref().is_none_or(|h| self.karte.nah(o).is_some_and(|f| h[f]));
        let beute = self.diebesgut(&kommt);
        let Some((n, id, mitte, tuer, w)) = beute else {
            if hin.is_some() && self.ring.zu {
                self.vor_verschlossenem_tor(m, b, &mut p);
                return p;
            }
            p.push_back(Tun::Geh(b.start));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort));
            return p;
        };
        // He stops, listens to both sides, and only then goes to the door.
        let l = abstand(tuer, mitte).max(0.1);
        let v = [(tuer[0] - mitte[0]) / l, (tuer[1] - mitte[1]) / l];
        p.push_back(Tun::Geh([tuer[0] + v[0] * 5., tuer[1] + v[1] * 5.]));
        for s in [1., -1.] {
            p.push_back(Tun::Schau([tuer[0] + v[0] * 5. - v[1] * s * 4., tuer[1] + v[1] * 5. + v[0] * s * 4.]));
            p.push_back(Tun::Tu(Haltung::Stehen, 2.2, Wirkung::Nichts));
        }
        p.push_back(Tun::Geh(tuer));
        p.push_back(Tun::Schau(mitte));
        p.push_back(Tun::Tu(Haltung::Heben, 7., Wirkung::Nimm(crate::welt::Stelle::Bau(id), w, n.min(w.last()).min(4))));
        p
    }
    /// What he is after: how much, in which house, its middle and its door.
    pub(crate) fn diebesgut(&self, kommt: &dyn Fn(Ort) -> bool) -> Option<(u16, u32, Ort, Ort, Ware)> {
        let nacht = Nacht::neu(self);
        self.bauten
            .iter()
            // The cart of the camp stands in the open.
            .filter(|x| x.fertig() && (x.zeltlager || !matches!(x.art, Wohnhaus | Burg | Wachturm | Marktplatz)) && kommt(x.tuer()))
            .flat_map(|x| x.lager().paare().map(move |(w, _)| (x, w)))
            .map(|(x, w)| (self.uebrig(x, w), x, w))
            .filter(|x| x.0 > 0 && !matches!(x.2, Stamm | Stein | Brennholz | Bretter | Korn))
            .map(|(n, x, w)| {
                let g = nacht.gruende(x);
                let frei = nacht.frei(x.tuer()) + if g.unbewacht { 12. } else { 0. };
                let dunkel = if g.dunkel { 16. } else { -40. * nacht.licht(x.tuer()) };
                let voll = if g.voll { 20. } else { 0. };
                // At the cart he reaches for the pile itself.
                let griff = self.lagergriff(w).filter(|_| x.zeltlager);
                let (mitte, tuer) = griff.map_or((x.ort, x.tuer()), |(o, d)| ([o[0] + d.sin(), o[1] + d.cos()], o));
                (w.wert() as f32 * 6. + frei + dunkel + voll + self.zufall_ort(x.id), n, x.id, mitte, tuer, w)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n, id, mitte, tuer, w)| (n, id, mitte, tuer, w))
    }
    fn zufall_ort(&self, id: u32) -> f32 {
        (id.wrapping_mul(2654435761) ^ self.tag().wrapping_mul(97)) as f32 / u32::MAX as f32 * 20.
    }
    /// The gossip that is told right now and has not been heard yet.
    pub fn getuschel(&self) -> Option<&Geruecht> {
        self.geruecht.as_ref().filter(|g| !g.gehoert && g.tag == self.tag() && self.stunde() < crate::not::SPERRSTUNDE)
    }
    /// What was heard stays in mind until the next evening.
    pub fn gehoertes(&self) -> Option<&Geruecht> {
        self.geruecht.as_ref().filter(|g| g.gehoert && (g.tag == self.tag() || g.tag + 1 == self.tag() && self.stunde() < 18.))
    }
    /// A guest at the tavern knows something, once an evening.
    pub(crate) fn tuscheln(&mut self, m: &Mensch) {
        if self.stunde() < 18.6 || self.stunde() > 22.4 || m.rolle != Rolle::Dorf {
            return;
        }
        self.erzaehlen(m);
    }
    /// One piece of news an evening, from a neighbour or from whoever comes up the road. Only the village knows who is at odds.
    pub(crate) fn erzaehlen(&mut self, m: &Mensch) {
        let tag = self.tag();
        if self.geruecht.as_ref().is_some_and(|g| g.tag == tag) {
            return;
        }
        let was = match &self.vorhaben {
            Some(v) if v.koepfe > 0 => Klatsch::Raeuber(v.start, v.koepfe),
            Some(_) if self.zufall.zahl() < 0.6 => Klatsch::Dieb,
            _ => {
                let alt = self.geruecht.as_ref().map(|g| std::mem::discriminant(&g.was));
                let mut v = vec![];
                v.extend(self.unbekannte_ader(m));
                v.extend(self.dringend());
                if m.rolle == Rolle::Dorf {
                    v.extend(self.streit());
                }
                v.retain(|k| Some(std::mem::discriminant(k)) != alt);
                if v.is_empty() {
                    return;
                }
                v.swap_remove(self.zufall.unter(v.len()))
            }
        };
        match was {
            Klatsch::Zank(a, b, _) => {
                for h in self.haushalte.iter_mut().filter(|h| h.id == a || h.id == b) {
                    h.streiten(3.);
                }
            }
            Klatsch::Markt(g, w, t) => self.gesucht = Some((g, w, t)),
            _ => {}
        }
        self.geruecht = Some(Geruecht { mensch: m.id, name: m.name.clone(), was, gehoert: false, tag });
    }
    fn unbekannte_ader(&self, m: &Mensch) -> Option<Klatsch> {
        let offen = |a: &&(usize, &crate::gebiet::Ader)| a.1.wissen == Wissen::Vielleicht && a.1.menge > 0;
        let v: Vec<_> = self.adern.iter().enumerate().collect();
        let n = v.iter().filter(offen).count();
        v.iter().filter(offen).nth((m.id + self.tag()) as usize % n.max(1)).map(|a| Klatsch::Ader(a.0 as u32))
    }
    /// The next dealer and what he would pay more for, if we have it.
    fn dringend(&self) -> Option<Klatsch> {
        let tag = (self.tag() + 1..=self.tag() + crate::markt::SPANNE).find(|t| self.haendlertag(*t))?;
        let gibt = |w: &Ware| self.bestand(*w) >= 4 || self.bauten.iter().any(|b| b.rezept().is_some_and(|r| r.2.iter().any(|x| x.0 == *w)));
        let mut v: Vec<(Gast, Ware)> =
            self.gaeste(tag).into_iter().flat_map(|g| g.will().iter().copied().filter(move |w| g.bringt().iter().all(|b| b.0 != *w)).filter(gibt).map(move |w| (g, w))).collect();
        v.sort_by_key(|x| std::cmp::Reverse(self.bestand(x.1)));
        v.truncate(3);
        (!v.is_empty()).then(|| {
            let (g, w) = v[self.tag() as usize % v.len()];
            Klatsch::Markt(g, w, tag)
        })
    }
    fn streit(&mut self) -> Option<Klatsch> {
        let v: Vec<u32> = self.haushalte.iter().filter(|h| h.zank() <= 0. && !h.koffer() && h.trauer() <= 0.).map(|h| h.id).collect();
        if v.len() < 4 || self.haushalte.iter().any(|h| h.zank() > 0.) {
            return None;
        }
        let a = self.zufall.unter(v.len());
        let b = (a + 1 + self.zufall.unter(v.len() - 1)) % v.len();
        Some(Klatsch::Zank(v[a], v[b], self.zufall.unter(6) as u8))
    }
    pub(crate) fn zuhoeren(&mut self) -> bool {
        if self.getuschel().is_none() {
            return false;
        }
        let g = self.geruecht.as_mut().unwrap();
        g.gehoert = true;
        if let Klatsch::Ader(i) = g.was {
            let a = &mut self.adern[i as usize];
            if a.wissen == Wissen::Vielleicht {
                a.wissen = Wissen::Wahrscheinlich;
            }
        }
        true
    }
    pub fn runde_moeglich(&self) -> bool {
        self.bauten.iter().any(|b| b.art == Taverne && b.lager()[Bier] > 0)
    }
    /// Ends the quarrel somebody told about.
    pub(crate) fn schlichten(&mut self, u: Urteil) -> bool {
        let Some(Klatsch::Zank(a, b, _)) = self.gehoertes().map(|g| g.was.clone()) else { return false };
        if !self.haushalte.iter().any(|h| (h.id == a || h.id == b) && h.zank() > 0.) {
            return false;
        }
        let ziel = match u {
            Urteil::Runde => {
                let Some(t) = self.bauten.iter_mut().find(|b| b.art == Taverne && b.lager()[Bier] > 0) else { return false };
                t.entnehmen(Bier, 1);
                self.verbrauche(Bier, 1);
                self.ausschenken(a);
                self.ausschenken(b);
                [(a, 0.), (b, 0.)]
            }
            Urteil::Recht(x) if x == a || x == b => [(x, 0.), (a + b - x, 3.)],
            _ => return false,
        };
        for (id, z) in ziel {
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == id) {
                h.entscheidung(|h| h.streiten(z));
            }
        }
        if let Some(g) = &mut self.geruecht {
            g.tag = 0;
        }
        self.launen();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lieber_im_schatten() {
        let mut w = Welt::neu(1);
        w.zeit = 23. * 45.;
        let id = w.stelle_hin(Lager, [25., 22.], 0.);
        let z = w.bau(id).unwrap().tuer();
        let anzahl = w.bau(id).unwrap().raum() / 2;
        w.bau_mut(id).unwrap().stelle_lager(Wein, anzahl);
        w.buch.rein[Wein as usize] += anzahl as i64;
        assert_eq!(w.diebstahlgruende(id), Some(Gruende { voll: true, dunkel: true, unbewacht: true }));
        let turm = w.stelle_hin(Wachturm, [25., z[1] + 4.], std::f32::consts::PI);
        let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
        m.arbeit = Some(turm);
        m.ort = z;
        assert_eq!(w.diebstahlgruende(id), Some(Gruende { voll: true, dunkel: false, unbewacht: false }));
        let anderes = w.stelle_hin(Lager, [-25., -16.], 0.);
        w.bau_mut(anderes).unwrap().stelle_lager(Wein, anzahl);
        w.buch.rein[Wein as usize] += anzahl as i64;
        w.ueberfall([0., 40.], 1);
        w.banden[0].dieb = true;
        w.schritt();
        assert!(w.leute.last().unwrap().plan().iter().any(|t| matches!(t,Tun::Tu(_,_,Wirkung::Nimm(crate::welt::Stelle::Bau(i),Wein,_)) if *i==anderes)));
        w.bilanz().unwrap();
    }
    #[test]
    fn um_die_laterne() {
        let mut w = Welt::neu(1);
        w.stelle_hin(Tor, [18., 15.], 0.);
        w.schritt();
        let (a, b) = ([4., 15.], [32., 15.]);
        let weg = w.schleichweg(a, b).unwrap();
        let licht = Nacht::neu(&w);
        let hell = weg
            .windows(2)
            .flat_map(|p| {
                (0..=50).map(move |k| {
                    let t = k as f32 / 50.;
                    lichtpunkt(p[0], p[1], t)
                })
            })
            .map(|o| licht.licht(o))
            .fold(0., f32::max);
        assert!(hell < 0.6, "{weg:?} {hell}");
        fn lichtpunkt(a: Ort, b: Ort, t: f32) -> Ort {
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        }
    }
}
