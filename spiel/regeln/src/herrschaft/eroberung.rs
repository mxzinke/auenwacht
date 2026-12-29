//! What comes after a fight. The winner says what he wants, a village that was taken goes on under a bailiff, and whoever has lost pays
//! or gives land and is left alone for a while. Nobody drops out of the world.
use super::rotte::{Auftrag, KLEINSTE, Stand, Truppenart};
use super::vertrag::{Angebot, JAHR, Vertrag, Vertragsart};
use super::zug::{Zug, Zugart};
use super::{Kunde, Seite, Tat};
use crate::bauen::Nein;
use crate::welt::Was;
use crate::{JAHRESZEIT, Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};

/// So many seconds the village has to be in our hands, and how near that is.
const HALTEN: f32 = 25.;
const NAH: f32 = 34.;
/// Heads a Rotte can keep an eye on, how far from the square it may stand, and days until it boils over without one.
pub const JE_ROTTE: f32 = 40.;
const POSTEN: f32 = 60.;
const GAERT: f32 = 4.;
/// The part of what is left over that goes to the lord, and days between two carts.
const ABGABE: f32 = 0.3;
const KARREN: u32 = 4;
/// Years a vassal pays.
const LEHEN: u32 = 25;

/// What the winner asks for.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Siegwahl {
    /// Nothing. They will wonder about it.
    Abziehen,
    /// So many thalers at once, and peace for two seasons.
    Loesegeld(i32),
    /// This territory of theirs.
    Gebiet(usize),
    /// He stays lord in his house, pays each season and stands by us.
    Lehen(i32),
    /// All of it. A bailiff moves in, and somebody has to keep watch.
    Einnehmen,
}
/// A village we have taken.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vogtei {
    pub seit: u32,
    /// 0 to 1. At one they throw us out.
    pub gaerung: f32,
    /// The territories that came with it, and the weapons somebody has buried in the wood.
    pub gebiete: Vec<usize>,
    pub vergraben: u16,
    pub naechster_karren: u32,
}
/// We have lost, and somebody wants something for it.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Forderung {
    pub nr: u8,
    pub taler: i32,
    /// What he takes instead. None if there is nothing he could take.
    pub gebiet: Option<usize>,
    pub bis: f64,
}
impl Welt {
    /// Once a second: whether a village is ours for the moment.
    pub(super) fn siege_pruefen(&mut self) {
        for nr in 0..self.herrschaften.liste.len() as u8 {
            let h = &self.herrschaften.liste[nr as usize];
            if !h.dorf.da || h.vogtei.is_some() || !h.besiegt && h.bedraengt == 0. && !self.feindlich(nr) {
                continue;
            }
            let platz = h.platz.clone();
            let zieht = |r: &super::rotte::Rotte| {
                r.im_dienst() && !matches!(r.auftrag, Auftrag::Zurueck | Auftrag::Pluendern(_)) && r.stand != Stand::Flieht && self.im_raub(r.id).is_none()
            };
            let da: Vec<u32> = self.unsere_rotten().filter(|r| zieht(r) && platz.fern(self.rottenmitte(r)) < NAH).map(|r| r.id).collect();
            let wir: usize = da.iter().filter_map(|&r| self.rotte(r)).map(|r| self.rottenleute(r).count()).sum();
            let p = if da.is_empty() { 0. } else { self.aussicht_gegen(&da, nr) };
            let steht = |r: &&super::rotte::Rotte| r.seite == Seite::Herr(nr) && r.stand != Stand::Flieht;
            let sie: usize = self.herrschaften.rotten.iter().filter(steht).map(|r| self.rottenleute(r).filter(|m| m.drin.is_none()).count()).sum();
            // With a wall it is the yard that counts.
            let hof = self.burgtor(nr).map(|t| (t.haelt(), self.im_burghof(nr)));
            let h = &mut self.herrschaften.liste[nr as usize];
            if h.besiegt {
                // Whoever goes away without a word wanted nothing.
                if wir == 0 {
                    (h.besiegt, h.bedraengt) = (false, 0.);
                }
                continue;
            }
            h.bedraengt += if wir < KLEINSTE {
                -2.
            } else if let Some((heil, (dort, drin))) = hof {
                if !heil && drin >= KLEINSTE && dort == 0 && sie * 4 <= wir { 1. } else { -0.5 }
            } else if sie * 4 <= wir {
                1.
            } else if p > 0.55 {
                // No hope of getting out, and an empty barn makes it shorter.
                0.35 * (p - 0.4) / 0.6 * if h.buch.vorrat_tage() < 4. { 2. } else { 1. }
            } else {
                -0.5
            };
            h.bedraengt = h.bedraengt.max(0.);
            if h.bedraengt >= HALTEN {
                (h.besiegt, h.offen_bis) = (true, 0.);
                let name = h.name.clone();
                self.melde(Was::Herrschaft(nr, name, Kunde::Besiegt), platz.mitte());
                self.alle_halten(nr, platz.dorf.unwrap_or(platz.wachplatz(0., 4.)));
            }
        }
    }
    /// The fight is over: ours stand on the square, and nobody lifts a hand any more.
    fn alle_halten(&mut self, nr: u8, mitte: Ort) {
        self.forderung_streichen(nr);
        let da: Vec<u32> = self.unsere_rotten().filter(|r| r.im_dienst() && abstand(self.rottenmitte(r), mitte) < 90.).map(|r| r.id).collect();
        let hier = self.karte.nah_ort(mitte).unwrap_or(mitte);
        da.into_iter().for_each(|id| self.beauftrage(id, Auftrag::Halten(hier)));
        for i in 0..self.leute.len() {
            if self.leute[i].rolle == crate::leute::Rolle::Nachbar(nr) && self.leute[i].gegner.is_some() {
                self.loesen(i);
            }
        }
    }
    /// What he could give, worst for him last. Empty as long as he is not beaten.
    pub fn siegwahlen(&self, nr: u8) -> Vec<Siegwahl> {
        let Some(h) = self.herrschaft(nr).filter(|h| h.besiegt && h.vogtei.is_none()) else { return vec![] };
        let mut v = vec![Siegwahl::Abziehen, Siegwahl::Loesegeld((h.buch.taler * 0.7) as i32), Siegwahl::Lehen(self.zins(nr))];
        let sitz = self.land.gebiet(h.platz.mitte());
        v.extend(h.gebiete.iter().filter(|g| **g != sitz).map(|g| Siegwahl::Gebiet(*g)));
        v.push(Siegwahl::Einnehmen);
        v
    }
    /// Thalers a season that he can spare.
    fn zins(&self, nr: u8) -> i32 {
        self.herrschaft(nr).map_or(0, |h| (h.buch.haende[2] * 1.1 * JAHRESZEIT as f32 * ABGABE).clamp(6., 40.) as i32)
    }
    pub(crate) fn siegwort(&mut self, nr: u8, w: Siegwahl) -> Result<(), Nein> {
        if !self.siegwahlen(nr).contains(&w) {
            return Err(Nein::Gesperrt);
        }
        let (wir, er) = (Seite::Wir, Seite::Herr(nr));
        let anspruch = self.anspruch_auf(nr);
        self.forderung_streichen(nr);
        match w {
            Siegwahl::Abziehen => self.tat_merken(nr, wir, Tat::Geschenk, 1.5),
            Siegwahl::Loesegeld(t) => self.gilt(er, wir, Angebot::Frieden(t), true),
            Siegwahl::Gebiet(g) => {
                self.gebiet_geht(g, wir);
                self.tat_merken(nr, wir, Tat::Eroberung, 1.);
                self.uebel_nehmen(nr, anspruch, 0.6);
            }
            Siegwahl::Lehen(t) => {
                let bis = self.tag() + LEHEN * JAHR;
                self.herrschaften.vertraege.retain(|v| !((v.a, v.b) == (er, wir) || (v.a, v.b) == (wir, er)));
                let neu = |a, b, was| Vertrag { a, b, was, bis };
                self.herrschaften.vertraege.extend([neu(er, wir, Vertragsart::Tribut(t)), neu(er, wir, Vertragsart::Bund)]);
                self.tat_merken(nr, wir, Tat::Eroberung, 0.6);
                self.uebel_nehmen(nr, anspruch, 0.5);
            }
            Siegwahl::Einnehmen => self.einnehmen(nr, anspruch),
        }
        let h = &mut self.herrschaften.liste[nr as usize];
        (h.besiegt, h.bedraengt, h.offen_bis) = (false, 0., 0.);
        h.naechste_tat = (self.zeit / TAG as f64) as u32 + 12;
        self.herrschaften.ansprueche.retain(|a| a.0 != nr);
        Ok(())
    }
    /// Land taken without a reason: the others talk about it, and they are not wrong.
    fn uebel_nehmen(&mut self, nr: u8, anspruch: bool, mass: f32) {
        if anspruch {
            return;
        }
        for n in (0..self.herrschaften.liste.len() as u8).filter(|n| *n != nr) {
            self.tat_merken(n, Seite::Wir, Tat::Unrecht, mass);
        }
    }
    fn einnehmen(&mut self, nr: u8, anspruch: bool) {
        self.vogtei_gruenden(nr);
        self.tat_merken(nr, Seite::Wir, Tat::Eroberung, 1.5);
        self.uebel_nehmen(nr, anspruch, 1.5);
    }
    pub(super) fn vogtei_gruenden(&mut self, nr: u8) {
        self.forderung_streichen(nr);
        let tag = self.tag();
        let gebiete = self.herrschaften.liste[nr as usize].gebiete.clone();
        for &g in &gebiete {
            if self.bindung_an_uns(nr).freiwillig {
                self.friedlicher_erwerb(g);
            } else {
                self.gebiet_geht(g, Seite::Wir);
            }
        }
        let er = Seite::Herr(nr);
        self.herrschaften.vertraege.retain(|v| v.a != er && v.b != er);
        self.zinspflicht();
        self.herrschaften.zuege.retain(|z| z.von != er);
        // Spears and bows are taken from them. Not all of them are found.
        self.leute.iter_mut().filter(|m| m.rolle == crate::leute::Rolle::Nachbar(nr) && (m.waffe || m.rotte.is_some())).for_each(|m| {
            (m.waffe, m.rotte, m.plan) = (false, None, Default::default());
        });
        self.herrschaften.rotten.retain(|r| r.seite != er);
        let h = &mut self.herrschaften.liste[nr as usize];
        h.vogtei = Some(Vogtei { seit: tag, gaerung: 0., gebiete, vergraben: h.buch.waffen, naechster_karren: tag + KARREN });
        (h.buch.waffen, h.buch.fort) = (0, 0);
        let (name, ort) = (self.herrschaften.liste[nr as usize].name.clone(), self.herrschaften.liste[nr as usize].platz.mitte());
        if self.bindung_an_uns(nr).freiwillig {
            self.melde(Was::Weiler(name, true), ort);
        } else {
            self.melde(Was::Herrschaft(nr, name, Kunde::Eingenommen), ort);
        }
    }
    /// How many of ours keep watch over there, and how many it takes.
    pub fn besatzung(&self, nr: u8) -> (u16, u16) {
        let Some(h) = self.herrschaft(nr) else { return (0, 0) };
        if self.bindung_an_uns(nr).freiwillig {
            return (0, 0);
        }
        let da: usize = self
            .unsere_rotten()
            .filter(|r| r.im_dienst() && r.art != Truppenart::Landsturm && h.platz.fern(self.rottenmitte(r)) < POSTEN)
            .map(|r| self.rottenleute(r).count())
            .sum();
        (da as u16, ((h.buch.einwohner / JE_ROTTE).ceil().max(1.) as usize * KLEINSTE) as u16)
    }
    /// Once a day: whether it boils over there, and whether a cart sets out.
    pub(super) fn vogteien_tag(&mut self) {
        let tag = self.tag();
        for nr in 0..self.herrschaften.liste.len() as u8 {
            let (da, braucht) = self.besatzung(nr);
            let h = &mut self.herrschaften.liste[nr as usize];
            let Some(v) = &mut h.vogtei else { continue };
            // Hunger does the rest.
            let vorher = v.gaerung;
            v.gaerung = (v.gaerung + if da >= braucht { -0.34 } else { (1. - 0.5 * da as f32 / braucht as f32) / GAERT } + 0.1 * (h.buch.hunger > 1) as u8 as f32).clamp(0., 1.);
            let (jetzt, name, ort) = (v.gaerung, h.name.clone(), h.platz.mitte());
            if jetzt >= 1. {
                self.aufstand(nr);
                continue;
            }
            if vorher < 0.45 && jetzt >= 0.45 {
                self.melde(Was::Herrschaft(nr, name, Kunde::Gaert), ort);
            }
            let h = &mut self.herrschaften.liste[nr as usize];
            let v = h.vogtei.as_mut().unwrap();
            if tag >= v.naechster_karren && jetzt < 0.45 {
                v.naechster_karren = tag + KARREN;
                let taler = (h.buch.haende[2] * 1.1 * KARREN as f32 * ABGABE).min(h.buch.taler).max(0.) as i32;
                let last = (h.buch.waren * 0.5).min(10.) as u16;
                h.buch.taler -= taler as f32;
                h.buch.waren -= last as f32;
                let was = Angebot::Abgabe(h.wesen.ueberfluss, last, taler);
                self.karren_schicken(nr, was);
            }
        }
    }
    /// They have had enough of us: the old lord is back before sunrise, and the spears come out of the wood.
    fn aufstand(&mut self, nr: u8) {
        let Some(v) = self.herrschaften.liste[nr as usize].vogtei.take() else { return };
        for g in v.gebiete {
            // Where we have built it stays ours.
            if !self.bebaut(g) {
                self.gebiet_geht(g, Seite::Herr(nr));
            }
        }
        let tag = self.tag();
        let h = &mut self.herrschaften.liste[nr as usize];
        h.buch.waffen = v.vergraben.max(3);
        h.naechste_tat = tag + 8;
        let (name, ort) = (h.name.clone(), h.platz.mitte());
        self.melde(Was::Herrschaft(nr, name, Kunde::Aufstand), ort);
    }
    pub(super) fn bebaut(&self, g: usize) -> bool {
        self.bauten.iter().any(|b| self.land.gebiet(b.ort) == g)
    }
    /// They came to stay and nobody could stop them. What they want for going home again.
    pub(super) fn verloren_gegen(&mut self, z: &Zug, nr: u8) {
        if z.art != Zugart::Belagerung || self.herrschaften.forderung.is_some() {
            return;
        }
        let sein = &self.herrschaften.liste[nr as usize].gebiete;
        let angrenzt = |g: usize| sein.iter().any(|&m| self.land.angrenzend(m).contains(&g));
        let mut geht: Vec<usize> = (0..self.land.gebiete.len()).filter(|&g| self.land.gebiete[g].eigen && !self.bebaut(g)).collect();
        geht.sort_by_key(|&g| !angrenzt(g));
        // Not every one of them asks for the same: the bold want more, and a full chest tempts them all.
        let mindestens = 20 + (25. * self.herrschaften.liste[nr as usize].wesen.wagemut) as i32;
        let taler = (self.taler / 2).clamp(mindestens, 40 + 10 * z.heim as i32);
        let f = Forderung { nr, taler, gebiet: geht.first().copied(), bis: self.spaeter(TAG as f64) };
        self.herrschaften.forderung = Some(f);
        let name = self.herrschaften.liste[nr as usize].name.clone();
        self.melde(Was::Herrschaft(nr, name, Kunde::Forderung(taler)), self.bauten[0].tuer());
    }
    fn forderung_streichen(&mut self, nr: u8) {
        self.herrschaften.forderung = self.herrschaften.forderung.filter(|f| f.nr != nr);
    }
    /// Thalers, or land. If there is neither he takes what is in the chest.
    pub(crate) fn nachgeben(&mut self, zahlt: bool) -> Result<(), Nein> {
        let f = self.herrschaften.forderung.ok_or(Nein::Gesperrt)?;
        if !self.angreifbar(f.nr) {
            self.forderung_streichen(f.nr);
            return Err(Nein::Gesperrt);
        }
        if zahlt && self.taler < f.taler && f.gebiet.is_some() {
            return Err(Nein::Taler);
        }
        if !zahlt && f.gebiet.is_none() {
            return Err(Nein::Gesperrt);
        }
        self.herrschaften.forderung = None;
        let t = if zahlt { f.taler.min(self.taler) } else { 0 };
        if let Some(g) = f.gebiet.filter(|_| !zahlt) {
            self.gebiet_geht(g, Seite::Herr(f.nr));
        }
        // Two seasons nobody of them comes back for more.
        self.gilt(Seite::Wir, Seite::Herr(f.nr), Angebot::Frieden(t), true);
        Ok(())
    }
    /// Who does not answer until the next day has answered.
    pub(super) fn forderung_sekunde(&mut self) {
        if let Some(f) = self.herrschaften.forderung.filter(|f| self.zeit > f.bis) {
            let zahlt = self.taler >= f.taler || f.gebiet.is_none();
            self.nachgeben(zahlt).ok();
        }
    }
}
