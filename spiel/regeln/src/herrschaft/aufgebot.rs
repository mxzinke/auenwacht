//! Calling people up, sending them somewhere, sending them home.
use super::rotte::{Auftrag, GROESSTE, KLEINSTE, Klick, Rotte, Rottenbefehl, Stand, Truppenart};
use super::{Seite, Tat};
use crate::bauen::{Art::*, Nein};
use crate::gefecht::Kampfart;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::{Ort, Ware::*, Welt, abstand};
use std::collections::VecDeque;

/// Seconds to take the shield off the wall and tie the belt.
const RUESTEN: f32 = 3.;
/// Time to turn from one opponent to the next.
const ZIELWECHSEL: f32 = 0.5;
/// They look for the highest ground this near to the click.
const KUPPE: i32 = 6;

impl Welt {
    /// What they would do if one clicked here, or why they would not. The picture asks for the pointer, the order for itself.
    pub fn rottenziel(&self, id: u32, k: Klick) -> Result<Auftrag, Nein> {
        self.rotte(id).filter(|r| r.seite == Seite::Wir).ok_or(Nein::Gesperrt)?;
        match k {
            Klick::Mensch(m) => {
                let m = self.wer(m).filter(|m| m.tot().is_none() && !m.fort).ok_or(Nein::Gesperrt)?;
                match m.rolle {
                    Rolle::Raeuber(_) if !self.ist_dieb(m) => Ok(Auftrag::Angreifen(m.id)),
                    Rolle::Nachbar(nr) if m.wer != Wer::Kind && self.angreifbar(nr) => Ok(Auftrag::Angreifen(m.id)),
                    _ => Err(Nein::Gesperrt),
                }
            }
            Klick::Bau(b) => {
                if let Some((nr, b)) = self.fremder_bau(b) {
                    if !self.angreifbar(nr) {
                        return self.postenplatz(b.tuer()).map(Auftrag::Halten);
                    }
                    return Ok(match b.art {
                        Tor | Mauer | Eckturm | Burg => Auftrag::Belagern(b.id),
                        Wachturm => Auftrag::Angreifen(b.id),
                        _ => Auftrag::Pluendern(b.id),
                    });
                }
                let b = self.bau(b).ok_or(Nein::Gesperrt)?;
                if b.art.wehr() {
                    self.wehrzugang(b)?;
                    return Ok(Auftrag::Halten(b.ort));
                }
                self.postenplatz(b.tuer()).map(Auftrag::Halten)
            }
            Klick::Boden(o) => self.postenplatz(o).map(Auftrag::Halten),
        }
    }
    pub(super) fn angreifbar(&self, nr: u8) -> bool {
        self.herrschaft(nr).is_some_and(|h| h.vogtei.is_none() && !h.besiegt)
    }
    /// Weapons that lie in a store and are not promised to a tower.
    pub fn freie_waffen(&self) -> u16 {
        let lager: u16 = self.bauten.iter().filter(|b| b.lager()[Waffen] > 0 && b.art != Wachturm && self.abgabe(b, Waffen)).map(|b| self.uebrig(b, Waffen)).sum();
        let liegt: u16 = self.dinge.iter().filter(|d| d.ware == Waffen).map(|d| d.menge.saturating_sub(d.verplant)).sum();
        let holt =
            self.leute.iter().filter(|m| self.holt_waffe(m) && !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(_, Waffen, _)))) && m.traegt().is_none()).count();
        (lager + liegt).saturating_sub(holt as u16)
    }
    fn holt_waffe(&self, m: &Mensch) -> bool {
        !m.waffe && m.rolle == Rolle::Dorf && m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| matches!(r.art, Truppenart::Spiess | Truppenart::Bogen))
    }
    /// Who could come if one called: grown, whole, with free hands. Those who like to first, then those without a trade.
    /// The rest has to be made to: see `dienstpflicht`.
    pub fn aufgebot(&self) -> Vec<u32> {
        let mut v: Vec<_> = self.dorf().filter(|m| self.kann_dienen(m, self.haushalt(m.haushalt))).collect();
        v.sort_by_cached_key(|m| (!self.kommt_gern(m), m.arbeit.is_some(), m.fest, m.siege == 0, m.id.wrapping_mul(7919) % 1009, m.id));
        v.into_iter().map(|m| m.id).collect()
    }
    pub(crate) fn rottenbefehl(&mut self, b: Rottenbefehl) -> Result<(), Nein> {
        match b {
            Rottenbefehl::Aufstellen { art, zahl, zwang } => self.aufstellen(art, zahl as usize, zwang, None),
            Rottenbefehl::Anwerben { art, zahl, bis } => self.aufstellen(art, zahl as usize, 0, Some(bis)),
            Rottenbefehl::Aufloesen(id) => {
                let r = self.rotte(id).filter(|r| r.seite == Seite::Wir && r.art != Truppenart::Wache).ok_or(Nein::Gesperrt)?;
                let ids: Vec<u32> = r.leute.clone();
                self.aus_dem_zug(id);
                self.entlasse(&ids);
                Ok(())
            }
            Rottenbefehl::Dazu(id, ids, zwang) => {
                let r = self.rotte(id).filter(|r| r.seite == Seite::Wir).ok_or(Nein::Gesperrt)?;
                let (art, da) = (r.art, r.leute.len());
                let frei = self.aufgebot();
                // Guards only change among themselves, for their spears belong to the tower.
                let passt = |w: &Welt, i: u32| {
                    if art == Truppenart::Wache { w.wer(i).is_some_and(|m| m.rotte != Some(id) && w.turmwache(m)) } else { frei.contains(&i) }
                };
                if ids.is_empty() || ids.iter().enumerate().any(|(i, id)| ids[..i].contains(id)) || !ids.iter().all(|&i| passt(self, i)) {
                    return Err(Nein::Gesperrt);
                }
                if da + ids.len() > GROESSTE {
                    return Err(Nein::Voll);
                }
                if matches!(art, Truppenart::Spiess | Truppenart::Bogen) && (self.freie_waffen() as usize) < ids.len() {
                    return Err(Nein::Waffen);
                }
                if art != Truppenart::Wache {
                    let (gezwungen, nothelfer) = self.dienstpflicht(&ids, zwang)?;
                    if let Some(r) = self.rotte_mut(id) {
                        r.gezwungen.extend(gezwungen);
                        r.nothelfer.extend(nothelfer);
                    }
                }
                self.rotten_austragen(&ids);
                self.einreihen(id, &ids);
                Ok(())
            }
            Rottenbefehl::Weg(ids) => {
                if ids.is_empty()
                    || ids.iter().enumerate().any(|(i, id)| ids[..i].contains(id))
                    || !ids.iter().all(|&i| self.wer(i).is_some_and(|m| m.rolle == Rolle::Dorf && m.rotte.is_some() && !self.turmwache(m)))
                {
                    return Err(Nein::Gesperrt);
                }
                self.entlasse(&ids);
                Ok(())
            }
            Rottenbefehl::Besetzen(ids, bau) => {
                let plaetze = self.wehrplaetze(&ids, bau)?;
                let b = self.bau(bau).unwrap();
                let (ort, blick) = (b.ort, b.dreh);
                for (id, posten) in ids.into_iter().zip(plaetze) {
                    self.aus_dem_zug(id);
                    self.dienst(id, Auftrag::Halten(ort), ort);
                    let r = self.rotte_mut(id).unwrap();
                    r.wehr = Some(posten);
                    r.blick = blick;
                    self.rottenruf(id, true);
                }
                Ok(())
            }
            Rottenbefehl::Ziel(id, Klick::Bau(bau)) if self.bau(bau).is_some_and(|b| b.art.wehr()) => self.rottenbefehl(Rottenbefehl::Besetzen(vec![id], bau)),
            Rottenbefehl::Ziel(id, k) => {
                let a = self.rottenziel(id, k)?;
                self.aus_dem_zug(id);
                self.beauftrage(id, a);
                Ok(())
            }
            Rottenbefehl::Patrouille(ids, mut punkte) => {
                if ids.is_empty() || ids.iter().any(|&id| self.rotte(id).is_none_or(|r| r.seite != Seite::Wir)) {
                    return Err(Nein::Gesperrt);
                }
                for p in &mut punkte {
                    *p = self.postenplatz(*p)?;
                }
                if punkte.len() < 2 || punkte.iter().all(|&o| abstand(o, punkte[0]) < 1.) {
                    return Err(Nein::KeinWeg);
                }
                for id in ids {
                    self.aus_dem_zug(id);
                    self.dienst(id, Auftrag::Halten(punkte[0]), punkte[0]);
                    self.rotte_mut(id).unwrap().runde = punkte.clone();
                    self.rottenruf(id, true);
                }
                Ok(())
            }
            Rottenbefehl::Linie(ids, a, b) => {
                let mut reihe = self.rottenlinie(&ids, a, b);
                if reihe.is_empty() {
                    return Err(Nein::Gesperrt);
                }
                // Validate the entire front before moving anyone.
                for p in &mut reihe {
                    p.ort = self.postenplatz(p.ort)?;
                }
                for p in reihe {
                    self.aus_dem_zug(p.id);
                    self.dienst(p.id, Auftrag::Halten(p.ort), p.ort);
                    self.rotte_mut(p.id).unwrap().blick = p.blick;
                    self.rottenruf(p.id, true);
                }
                Ok(())
            }
            Rottenbefehl::Haltung(id, art) => {
                self.rotte_mut(id).filter(|r| r.seite == Seite::Wir).ok_or(Nein::Gesperrt)?.haltung = art;
                self.umstellen(id);
                Ok(())
            }
            Rottenbefehl::Formation(id, art) => {
                self.rotte_mut(id).filter(|r| r.seite == Seite::Wir).ok_or(Nein::Gesperrt)?.formation = art;
                self.umstellen(id);
                Ok(())
            }
            Rottenbefehl::Zurueck(id) => {
                self.rotte(id).filter(|r| r.seite == Seite::Wir).ok_or(Nein::Gesperrt)?;
                if let Some(z) = self.im_raub(id).map(|z| z.id) {
                    let _ = self.zugwort(z, super::zug::Zugwort::Umkehren);
                }
                self.beauftrage(id, Auftrag::Zurueck);
                Ok(())
            }
        }
    }
    /// Changing ranks does not cancel an attack, break off a duel or recall somebody on the way home.
    fn umstellen(&mut self, id: u32) {
        let Some(r) = self.rotte(id) else { return };
        if !r.im_dienst() {
            let ort = if r.stand == Stand::Sammelt { r.sammelplatz } else { self.rottenmitte(r) };
            self.dienst(id, Auftrag::Halten(ort), ort);
        } else {
            self.rotte_mut(id).unwrap().verfolgt = None;
        }
        self.rottenruf(id, false);
    }
    fn aufstellen(&mut self, art: Truppenart, zahl: usize, zwang: u8, bis: Option<i32>) -> Result<(), Nein> {
        if art == Truppenart::Wache || !(KLEINSTE..=GROESSTE).contains(&zahl) {
            return Err(Nein::Gesperrt);
        }
        if art != Truppenart::Landsturm && (self.freie_waffen() as usize) < zahl {
            return Err(Nein::Waffen);
        }
        let ids: Vec<u32> = self.aufgebot().into_iter().take(zahl).collect();
        if ids.len() < zahl {
            return Err(Nein::Leute);
        }
        let (gezwungen, nothelfer) = self.anwerben(&ids, zwang, bis)?;
        self.rotte_bilden(art, ids, gezwungen, nothelfer);
        Ok(())
    }
    pub(super) fn rotte_bilden(&mut self, art: Truppenart, ids: Vec<u32>, gezwungen: Vec<u32>, nothelfer: Vec<u32>) {
        let zahl = ids.len();
        let platz = self.sammelplatz();
        let id = self.herrschaften.nummer();
        self.herrschaften.rotten.push(Rotte {
            id,
            art,
            stand: Stand::Sammelt,
            herz: match art {
                Truppenart::Landsturm => 0.55,
                Truppenart::Bogen => 0.7,
                _ => 0.75,
            },
            gezwungen,
            nothelfer,
            sammelplatz: platz,
            platz,
            blick: self.bauten[0].dreh,
            start: zahl as u16,
            ..Default::default()
        });
        self.einreihen(id, &ids);
    }
    /// Even a troop out on a raid returns to the new gate. Keep orders to hold a particular place.
    pub(crate) fn sammelplaetze_verlegen(&mut self) {
        let burg = &self.bauten[0];
        for i in 0..self.herrschaften.rotten.len() {
            let r = &self.herrschaften.rotten[i];
            if r.seite != Seite::Wir {
                continue;
            }
            let ort = if r.art == Truppenart::Wache { burg.tuer() } else { self.sammelplatz() };
            let r = &mut self.herrschaften.rotten[i];
            r.sammelplatz = ort;
            if matches!(r.auftrag, Auftrag::Bereit | Auftrag::Zurueck) {
                (r.platz, r.blick) = (ort, burg.dreh);
                r.weg.clear();
            }
        }
    }
    /// Before the castle, beside those who stand there already.
    fn sammelplatz(&self) -> Ort {
        let b = &self.bauten[0];
        let weit = |o: Ort| self.unsere_rotten().filter(|r| r.art != Truppenart::Wache).all(|r| abstand(r.sammelplatz, o) > 6.5);
        (0..60)
            .map(|k| (b.mass()[1] / 2. + 6. + (k / 6) as f32 * 3., ((k % 6) as f32 - 2.5) * 7.))
            .map(|(z, x)| b.welt([x, z]))
            .find(|&o| weit(o) && self.karte.gut(o) && self.land.fest(o) == 0 && !self.bauten.iter().any(|b| b.drin(o, 1.5)))
            .unwrap_or(b.tuer())
    }
    fn einreihen(&mut self, id: u32, ids: &[u32]) {
        let wache = self.rotte(id).is_some_and(|r| r.art == Truppenart::Wache);
        for i in 0..self.leute.len() {
            if !ids.contains(&self.leute[i].id) {
                continue;
            }
            self.leute[i].rotte = Some(id);
            if !wache {
                let m = &mut self.leute[i];
                (m.arbeit, m.fest) = (None, true);
                self.neu_planen(i);
            }
        }
        if let Some(r) = self.rotte_mut(id) {
            r.leute.extend(ids);
            Self::zwangsanteil(r);
            r.start = r.start.max(r.leute.len() as u16);
        }
    }
    fn zwangsanteil(r: &mut Rotte) {
        r.gezwungen.retain(|i| r.leute.contains(i));
        r.nothelfer.retain(|i| r.leute.contains(i));
        let neu = r.gezwungen.len() as f32 / r.leute.len().max(1) as f32;
        if neu > r.zwang {
            r.herz = (r.herz - Self::unwillig(neu - r.zwang)).max(0.);
        }
        r.zwang = neu;
    }
    fn rotten_austragen(&mut self, ids: &[u32]) {
        for r in &mut self.herrschaften.rotten {
            if r.leute.iter().any(|i| ids.contains(i)) {
                r.leute.retain(|i| !ids.contains(i));
                Self::zwangsanteil(r);
            }
        }
    }
    /// The spear goes back to the store on their shoulder, then everybody goes about their work again.
    pub(crate) fn entlasse(&mut self, ids: &[u32]) {
        self.rotten_austragen(ids);
        for i in 0..self.leute.len() {
            if !ids.contains(&self.leute[i].id) {
                continue;
            }
            if self.leute[i].gegner.is_some() {
                self.loesen(i);
            }
            self.neu_planen(i);
            let m = &mut self.leute[i];
            (m.rotte, m.fest, m.ziel, m.posten, m.marsch) = (None, false, None, None, false);
            if std::mem::take(&mut m.waffe) {
                if m.traegt().is_none() {
                    m.aufnehmen(Waffen, 1);
                } else {
                    let o = m.ort;
                    self.lege_dazu(o, Waffen, 1);
                }
            }
        }
        self.herrschaften.rotten.retain(|r| r.seite != Seite::Wir || !r.leute.is_empty());
    }
    pub(crate) fn turmwache(&self, m: &Mensch) -> bool {
        m.rolle == Rolle::Dorf
            && m.tot().is_none()
            && m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.art == Wachturm)
            && self.haushalt(m.haushalt).is_none_or(|h| !h.koffer())
    }
    /// Once a second: the guards of the towers are a Rotte of their own accord, and who is dead or gone is in none.
    pub(crate) fn rotten_sekunde(&mut self) {
        let mut frei: Vec<u32> = vec![];
        let tuerme = self.bauten.iter().any(|b| b.art == Wachturm);
        if !tuerme && self.herrschaften.rotten.is_empty() {
            return;
        }
        if self.unsere_rotten().any(|r| !r.nothelfer.is_empty()) && !self.alle_wehren_sich() {
            let ids: Vec<_> = self.unsere_rotten().flat_map(|r| r.nothelfer.iter().copied()).collect();
            self.entlasse(&ids);
        }
        let mut raus = vec![];
        for m in self.leute.iter().filter(|m| m.rolle == Rolle::Dorf) {
            let art = m.rotte.and_then(|r| self.rotte(r)).map(|r| r.art);
            match (art, self.turmwache(m)) {
                (None, true) => frei.push(m.id),
                (Some(Truppenart::Wache), false) => raus.push(m.id),
                _ if m.rotte.is_some() && (art.is_none() || m.tot().is_some()) => raus.push(m.id),
                _ => {}
            }
        }
        if !raus.is_empty() {
            self.leute.iter_mut().filter(|m| raus.contains(&m.id)).for_each(|m| m.rotte = None);
        }
        for id in frei {
            let platz = self.herrschaften.rotten.iter().find(|r| r.seite == Seite::Wir && r.art == Truppenart::Wache && r.leute.len() < GROESSTE).map(|r| r.id);
            let r = platz.unwrap_or_else(|| {
                let id = self.herrschaften.nummer();
                let ort = self.bauten[0].tuer();
                self.herrschaften.rotten.push(Rotte { id, herz: 0.8, sammelplatz: ort, platz: ort, blick: self.bauten[0].dreh, ..Default::default() });
                id
            });
            self.einreihen(r, &[id]);
        }
        let da: std::collections::HashMap<u32, u32> = self.leute.iter().filter_map(|m| Some((m.id, m.rotte?))).collect();
        for r in &mut self.herrschaften.rotten {
            r.leute.retain(|i| da.get(i) == Some(&r.id));
            Self::zwangsanteil(r);
            if !r.im_dienst() {
                r.start = r.leute.len() as u16;
            }
        }
        self.herrschaften.rotten.retain(|r| r.seite != Seite::Wir || !r.leute.is_empty());
    }
    pub(super) fn beauftrage(&mut self, id: u32, a: Auftrag) {
        let Some(r) = self.rotte(id) else { return };
        let wir = r.seite == Seite::Wir;
        let ziel = if wir && let Auftrag::Angreifen(z) = a { self.wer(z).map(|m| m.ort) } else { None };
        let platz = match a {
            // In a yard there is no hill.
            Auftrag::Halten(o) if self.herrschaften.liste.iter().any(|h| self.in_der_burg(h.nr, o)) => o,
            Auftrag::Halten(o) => self.kuppe(o),
            Auftrag::Bereit | Auftrag::Zurueck => self.rotte(id).unwrap().sammelplatz,
            _ => ziel.unwrap_or_else(|| self.rottenmitte(r)),
        };
        self.dienst(id, a, platz);
        if let Some(o) = ziel {
            self.rotte_mut(id).unwrap().angriffsort = Some(o);
        }
        if wir && matches!(a, Auftrag::Belagern(_) | Auftrag::Pluendern(_) | Auftrag::Angreifen(_)) && ziel.is_none() {
            self.rottenanmarsch(id);
        }
        self.rottenruf(id, true);
    }
    /// One order replaces all earlier individual errands, including those given during an alarm.
    pub(super) fn rottenruf(&mut self, id: u32, abloesen: bool) {
        let Some(r) = self.rotte(id) else { return };
        let wir = r.seite == Seite::Wir;
        let ziel = self.angriffsziel(r);
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.rotte != Some(id) || !m.tauglich() || self.holt_waffe(m) {
                continue;
            }
            // Repeating the order must not expose somebody already fighting that very opponent.
            if abloesen && wir && m.gegner.is_some() && m.gegner != ziel {
                self.loesen(i);
                if ziel.is_some() {
                    self.leute[i].loest = self.leute[i].loest.min(ZIELWECHSEL);
                }
            }
            let m = &self.leute[i];
            let oben = wir && abloesen && m.hoch > 0. && self.laube(m.ort).is_none() && self.festleiter(m.ort).is_none();
            let m = &mut self.leute[i];
            (m.ziel, m.posten, m.marsch, m.marschiert) = (None, None, false, false);
            if m.gegner.is_none() {
                if oben {
                    // Finish the rung underfoot. From there the new order chooses the way.
                    m.schritte_streichen(usize::from(matches!(m.plan().front(), Some(Tun::Steig(..))))..);
                } else {
                    self.neu_planen(i);
                }
            }
        }
    }
    fn dienst(&mut self, id: u32, a: Auftrag, platz: Ort) {
        let lebt = self.rotte(id).map_or(0, |r| self.rottenleute(r).count());
        let mitte = self.rotte(id).map(|r| self.rottenmitte(r)).unwrap_or(platz);
        let weg = if abstand(mitte, platz) > super::heerweg::WEIT { self.fernweg(mitte, platz).unwrap_or_default() } else { vec![] };
        if let Some(r) = self.rotte_mut(id) {
            (r.auftrag, r.platz, r.anlauf, r.seit, r.weg) = (a, platz, None, 0., weg);
            r.runde.clear();
            r.wehr = None;
            r.angriffsort = None;
            r.verfolgt = None;
            if r.seite != Seite::Wir {
                r.haltung = if r.torwache {
                    Kampfart::Halten
                } else if matches!(a, Auftrag::Angreifen(_)) {
                    Kampfart::Drauf
                } else {
                    Kampfart::Frei
                };
            }
            r.start = lebt as u16;
            r.stand = if a == Auftrag::Bereit { Stand::Bereit } else { Stand::Marschiert };
            if abstand(mitte, platz) > 1. {
                r.blick = (platz[0] - mitte[0]).atan2(platz[1] - mitte[1]);
            }
        }
    }
    /// Told to hold a hill, nobody stands at its foot.
    fn kuppe(&self, o: Ort) -> Ort {
        let hier = self.land.y(o);
        let felder = (-KUPPE..=KUPPE).flat_map(|j| (-KUPPE..=KUPPE).map(move |i| [o[0] + i as f32, o[1] + j as f32]));
        let gut = |q: &Ort| abstand(*q, o) <= KUPPE as f32 && self.karte.gut(*q) && self.karte.sieht(o, *q);
        // Only where it is worth the steps.
        felder.filter(gut).map(|q| (self.land.y(q) - 0.05 * abstand(q, o), q)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 > hier + 0.3).map_or(o, |x| x.1)
    }
    /// Called up, but without a weapon yet: to the store, take one, put it on. False if there is none for them.
    pub(super) fn waffe_holen(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !self.holt_waffe(m) || m.fuhre != Fuhre::Hand {
            return false;
        }
        let anlegen = Tun::Tu(Haltung::Strecken, RUESTEN, Wirkung::Ruesten);
        if let Some((w, n)) = m.traegt() {
            if w == Waffen {
                p.push_back(anlegen);
            } else if let Some((id, _)) = self.senke(m.ort, w, n) {
                self.bringe(p, id, w, n);
            } else {
                p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Gib(crate::welt::Stelle::Ding(0), w, n)));
            }
            return true;
        }
        let Some((s, ort, _)) = self.quelle(m.ort, Waffen, 1, None) else { return false };
        self.hole(p, s, ort, Waffen, 1);
        p.push_back(anlegen);
        true
    }
    /// The first blow is a deed they will remember.
    pub(super) fn werde_feind(&mut self, nr: u8, ort: Ort) {
        let neu = !self.feindlich(nr);
        let bis = self.spaeter(60.);
        if let Some(h) = self.herrschaften.liste.get_mut(nr as usize) {
            h.offen_bis = h.offen_bis.max(bis);
        }
        if neu {
            self.tat_merken(nr, Seite::Wir, Tat::Ueberfall, 0.5);
            self.wort_brechen(Seite::Wir, Seite::Herr(nr));
            let name = self.herrschaft(nr).map_or(String::new(), |h| h.name.clone());
            self.melde(crate::welt::Was::Herrschaft(nr, name, super::Kunde::Feindlich), ort);
        }
    }
}
