//! Ranks of the place, new trades one at a time, and the round at the gate.
use crate::bauen::{Art, Art::*};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{BEGINN, Haushalt, Was};
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Rang {
    Weiler,
    Hofdorf,
    Dorf,
    Marktflecken,
    Stadt,
}
impl Rang {
    pub const ALLE: [Rang; 5] = [Rang::Weiler, Rang::Hofdorf, Rang::Dorf, Rang::Marktflecken, Rang::Stadt];
    pub fn name(self) -> &'static str {
        ["Weiler", "Hofdorf", "Dorf", "Marktflecken", "Stadt"][self as usize]
    }
    /// How far down the row of trades this rank reaches.
    pub fn reicht(self) -> usize {
        [9, 18, 24, 32, 32][self as usize]
    }
}
/// The order in which masters come and ask for a place.
pub const REIHE: [Art; 32] = [
    Burg,
    Forsthuette,
    Holzfaeller,
    Saege,
    Wohnhaus,
    Uferhaus,
    Fischer,
    // The first field must be ready before the time of sowing is over.
    Bauernhof,
    Acker,
    Berghuette,
    Steinbruch,
    Lager,
    Weg,
    Foerster,
    Muehle,
    Handwerkerhaus,
    Backstube,
    Schmiede,
    Marktplatz,
    Karrenschuppen,
    Taverne,
    Braukeller,
    Vorposten,
    Wachturm,
    Mauer,
    Tor,
    Salzerei,
    Keller,
    Weide,
    Ochsenstall,
    Gaestekammer,
    Stollen,
];
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Anliegen {
    Dach,
    Holz,
    Essen,
    Speise(Ware),
    Bier,
    Tuch,
    Werkzeug,
    Wache,
    /// A paved way before the door.
    Weg,
    Fest,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stand {
    Offen,
    Versprochen,
    Gehalten,
    Gebrochen,
    Vorbei,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Bitte {
    pub id: u32,
    pub mensch: u32,
    pub haushalt: u32,
    pub name: String,
    pub was: Anliegen,
    pub stand: Stand,
    pub bis: f64,
}
/// How long somebody goes on asking for a trade, and how much of it standing at the gate.
const FRIST: f64 = 0.6 * TAG as f64;
const AM_TOR: f64 = 150.;
/// After the hut: axe, saw, roof, bank, fisher. The farm comes in the second hour.
const ERSTE: usize = 6;
const ERSTE_STUNDE: f64 = 3600. + BEGINN;
/// Time to look at one new thing before the next.
const ATEM: f64 = 80.;
/// So long nothing has happened that a new trade may come early.
const RUHIG: f64 = 30.;
/// Every new trade comes with somebody who wants it, and gets the work when it stands.
#[derive(Clone, Serialize, Deserialize)]
pub struct Meister {
    pub mensch: u32,
    pub art: Art,
    pub bis: f64,
}
/// What the next rank asks for, and how far the village is: 0..1 each.
pub struct Bedingung {
    pub was: &'static str,
    pub ist: f32,
    pub soll: f32,
}
impl Welt {
    pub fn erlaubt(&self, art: Art) -> bool {
        // Gates and towers come with the wall.
        let art = if art.wehr() { Mauer } else { art };
        art != Burg && (REIHE[..=self.offen.min(REIHE.len() - 1)].contains(&art) || art == Mauer && self.wehr_frei)
    }
    pub fn naechster_rang(&self) -> Option<Rang> {
        Rang::ALLE.get(self.rang as usize + 1).copied()
    }
    pub fn bedingungen(&self) -> Vec<Bedingung> {
        let b = |was, ist: f32, soll: f32| Bedingung { was, ist, soll };
        let leute = self.einwohner() as f32;
        let ganz = self.haushalte.len().max(1) as f32;
        let teil = |n: usize| n as f32 / ganz;
        match self.naechster_rang() {
            Some(Rang::Hofdorf) => vec![
                b("satt", teil(self.haushalte.iter().filter(|h| h.hunger <= 0.).count()), 1.),
                b("warm", teil(self.haushalte.iter().filter(|h| h.kalt < 0.3).count()), 1.),
                b("dach", teil(self.haushalte.iter().filter(|h| h.haus.is_some()).count()), 1.),
            ],
            Some(Rang::Dorf) => vec![b("leute", leute, 35.), b("froh", self.frohe(), 0.5)],
            Some(Rang::Marktflecken) => vec![
                b("leute", leute, 60.),
                b("winter", self.geschichte.winter_ohne_not as u8 as f32, 1.),
                b("strasse", self.hauptstrasse_fest(), 0.8),
            ],
            Some(Rang::Stadt) => vec![b("leute", leute, 120.), b("froh", self.frohe(), 0.75), b("ring", self.ring.zu as u8 as f32, 1.)],
            None if self.geschichte.frei == 0 => {
                let eigen = |g: &&crate::land::Gebiet| g.eigen;
                vec![
                    b("leute", leute, crate::herren::LEUTE_FREI),
                    b("burg", self.bauten[0].stufe as f32, Art::BURG.len() as f32),
                    b("land", self.land.gebiete.iter().filter(eigen).count() as f32, self.land.gebiete.len() as f32),
                    b("ansehen", self.ansehen().max(0) as f32, crate::herren::GUNST_FREI as f32),
                ]
            }
            _ => vec![],
        }
    }
    pub(crate) fn wuensche_stunde(&mut self, h: u32) {
        self.heizen();
        self.fest = (self.fest - 1.).max(0.);
        // A winter from its first to its last day.
        if h == 0 && self.tag() % 16 == 12 {
            self.geschichte.not_im_winter = false;
        }
        if h == 0 && self.tag() % 16 == 0 && self.tag() > 0 && !self.geschichte.not_im_winter {
            self.geschichte.winter_ohne_not = true;
        }
        // A farm without a field is a dead end: what leans on the house just finished is asked for the same evening.
        let anbau = REIHE.get(self.offen + 1).is_some_and(|a| a.plan().an.contains(&REIHE[self.offen]));
        if (7..19).contains(&h) || (19..22).contains(&h) && (self.rang == Rang::Weiler || anbau) {
            self.wehr_einfuehren();
            self.naechstes_gewerk();
        }
        if h == 17 && self.bedingungen().iter().all(|b| b.ist >= b.soll) && self.tag() >= 2 {
            if let Some(r) = self.naechster_rang() {
                self.rang = r;
                self.feste_feiern(8.);
                let ort = self.bauten[0].tuer();
                self.melde(Was::Rang(r), ort);
            }
        }
        if h == 17 {
            self.freie_stadt();
        }
        if h == 19 {
            self.anliegen(3);
        }
        self.bitten_pruefen();
        // Until the next evening there is time for an answer, also for who came at noon.
        if h == 18 {
            for b in &mut self.bitten {
                if b.stand == Stand::Offen && self.zeit - b.bis > 0.5 * TAG as f64 {
                    b.stand = Stand::Vorbei;
                    // To say nothing is to say no.
                    if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == b.haushalt) {
                        h.abgewiesen = 1.;
                    }
                }
            }
        }
    }
    pub(crate) fn feste_feiern(&mut self, stunden: f32) {
        self.fest = stunden;
        self.geschichte.feste += 1;
        self.geschichte.letztes_fest = self.tag();
        let ort = self.bauten[0].tuer();
        self.melde(Was::Fest, ort);
    }
    /// The next master comes when the last trade stands, or when patience runs out.
    fn naechstes_gewerk(&mut self) {
        if self.offen + 1 >= REIHE.len() || self.offen >= self.rang.reicht() - 1 {
            return;
        }
        let wartet = self.zeit - self.geschichte.gewerk_seit;
        // One new thing at a time, and only a handful before the first market.
        if self.gefuehrt && (wartet < ATEM || self.offen >= ERSTE && self.zeit < ERSTE_STUNDE) {
            return;
        }
        let steht = |a: Art| self.bauten.iter().any(|b| b.art == a && b.fertig());
        let (jetzt, dann) = (REIHE[self.offen], REIHE[self.offen + 1]);
        // Nobody asks for a workshop before the house it leans on.
        let an = dann.plan().an;
        if self.gefuehrt && !an.is_empty() && !an.iter().any(|&a| a == Burg || steht(a)) && wartet < TAG as f64 {
            return;
        }
        // Nor for one of stone before there is a quarry.
        let stein = dann.plan().preis.iter().any(|x| x.0 == Stein) && self.bestand(Stein) == 0;
        if self.gefuehrt && stein && !steht(Steinbruch) && wartet < TAG as f64 {
            return;
        }
        // Houses stand from the first day on, so that lesson just takes its time.
        let lief = jetzt == Weg || steht(jetzt) && (jetzt != Wohnhaus || !self.gefuehrt || wartet > 0.2 * TAG as f64);
        let geduld = match self.rang {
            _ if !self.gefuehrt => 0.02,
            Rang::Weiler if self.offen < ERSTE => 2.,
            Rang::Dorf | Rang::Marktflecken | Rang::Stadt => 0.4,
            _ => 0.25,
        };
        // When nothing else is going on, the next one comes sooner, and before anybody comes with a story.
        let still = self.offen >= ERSTE && self.zeit - self.letzter_anlass > RUHIG && self.vorfall.is_none();
        // Neither does a site that waits for its trunks hold up the second lesson.
        let begonnen = self.offen <= 3 && self.bauten.iter().any(|b| b.art == jetzt);
        if lief || still || begonnen || wartet > geduld * TAG as f64 && self.offen > 3 {
            self.oeffne();
        }
    }
    /// After the first bad night somebody wants a fence with points on it.
    fn wehr_einfuehren(&mut self) {
        let g = &self.geschichte;
        let nacht = g.letzter_dieb > 0 || g.letzter_ueberfall > 0;
        if self.erlaubt(Mauer) || !nacht || self.zeit < ERSTE_STUNDE || self.zeit - g.gewerk_seit < ATEM || self.rang < Rang::Hofdorf || self.meister_wartet().next().is_some() {
            return;
        }
        self.wehr_frei = true;
        self.geschichte.gewerk_seit = self.zeit;
        let neu = self.meister_fuer(Mauer);
        self.meister.extend(neu);
        let ort = self.bauten[0].tuer();
        self.melde(Was::Neu(Mauer), ort);
    }
    fn oeffne(&mut self) {
        self.offen += 1;
        // Whoever has a wall has its gate, and perhaps had both already.
        while self.offen + 1 < REIHE.len() && (REIHE[self.offen] == Tor || REIHE[self.offen] == Mauer && self.wehr_frei) {
            self.offen += 1;
        }
        self.geschichte.gewerk_seit = self.zeit;
        let ort = self.bauten[0].tuer();
        let art = REIHE[self.offen];
        let neu = self.meister_fuer(art);
        self.meister.extend(neu);
        self.melde(Was::Neu(art), ort);
    }
    pub(crate) fn meister_fuer(&self, art: Art) -> Option<Meister> {
        self.dorf()
            .filter(|m| m.tauglich() && !m.krank && !self.ist_wache(m) && !self.bitten.iter().any(|b| b.mensch == m.id && b.stand == Stand::Offen))
            .filter(|m| !self.meister.iter().any(|x| x.mensch == m.id))
            .filter(|m| self.vorfall.as_ref().is_none_or(|v| v.mensch != m.id && v.zweiter != Some(m.id)))
            // Those without a trade have the better reason.
            .min_by_key(|m| (m.arbeit.is_some(), m.fest, m.id.wrapping_mul(2654435761) ^ self.offen as u32 * 7919))
            .map(|m| Meister { mensch: m.id, art, bis: self.zeit + FRIST })
    }
    /// Those at the gate, as long as nobody has begun to build for them.
    pub fn meister_wartet(&self) -> impl Iterator<Item = &Meister> {
        self.meister.iter().filter(|x| self.fragt_noch(x) && self.wer(x.mensch).is_some_and(|m| m.tauglich()))
    }
    fn fragt_noch(&self, x: &Meister) -> bool {
        self.zeit < x.bis && !self.bauten.iter().any(|b| b.art == x.art)
    }
    pub(crate) fn meister_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !(6.5..19.).contains(&self.stunde()) || m.traegt.is_some() || m.krank {
            return false;
        }
        let Some(k) = self.meister.iter().filter(|x| self.fragt_noch(x)).position(|x| x.mensch == m.id && self.zeit < x.bis - FRIST + AM_TOR) else { return false };
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let ort = b.welt([3.6 + 1.5 * k as f32, l + 2.6]);
        if abstand(m.ort, ort) > 0.6 {
            p.push_back(Tun::Geh(ort));
        }
        self.warten(p, 0.35);
        true
    }
    /// An eye on the gate, and now and then a wave to the lord over the village.
    fn warten(&mut self, p: &mut VecDeque<Tun>, winkt: f32) {
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let (tor, dorf) = (b.welt([0., l]), b.welt([0.5, l + 9.]));
        let winkt = self.zufall.zahl() < winkt;
        p.push_back(Tun::Schau(if winkt { dorf } else { tor }));
        p.push_back(Tun::Tu(if winkt { Haltung::Winken } else { Haltung::Stehen }, 6., Wirkung::Nichts));
    }
    pub fn fragt_am_tor(&self, m: &Mensch) -> bool {
        let b = &self.bauten[0];
        (self.bitten.iter().any(|b| b.stand == Stand::Offen && b.mensch == m.id) || self.meister.iter().any(|x| x.mensch == m.id && self.fragt_noch(x)))
            && abstand(m.ort, b.welt([0., b.art.plan().mass[1] / 2. + 2.6])) < 7.5
    }
    /// The house stands: whoever asked for it takes the first place in it.
    pub(crate) fn meister_einsetzen(&mut self, baut: &mut Mensch, id: u32, art: Art) {
        let Some(k) = self.meister.iter().position(|x| x.art == art) else { return };
        let x = self.meister.remove(k);
        if art.plan().haende == 0 || self.haende(id) >= art.plan().haende as usize {
            return;
        }
        // Whoever drives the last nail is out of the list right now.
        let wer = if baut.id == x.mensch { Some(baut) } else { self.leute.iter_mut().find(|m| m.id == x.mensch) };
        if let Some(m) = wer.filter(|m| m.tauglich() && !m.fest) {
            m.arbeit = Some(id);
        }
    }
    /// Everything a household could come to the gate for, and how much it weighs.
    fn klagen(&self, h: &Haushalt, kopf: usize) -> Vec<(f32, Anliegen)> {
        let g = &self.geschichte;
        let mut k = vec![];
        let mut wenn = |ja: bool, w: f32, a: Anliegen| {
            if ja {
                k.push((w, a));
            }
        };
        wenn(h.hunger > 0., 3., Anliegen::Essen);
        wenn(h.kalt > 0.2, 2.8, Anliegen::Holz);
        wenn(h.haus.is_none(), 2.5, Anliegen::Dach);
        let schreck = g.letzter_ueberfall > 0 && self.tag() - g.letzter_ueberfall < 4;
        wenn(schreck && self.erlaubt(Wachturm) && !self.bauten.iter().any(|b| b.art == Wachturm), 2., Anliegen::Wache);
        wenn(kopf >= 60 && h.tuch <= 0. && self.rang >= Rang::Marktflecken, 1.5, Anliegen::Tuch);
        wenn(kopf >= 40 && h.bier <= 0. && self.erlaubt(Taverne), 1.3, Anliegen::Bier);
        let stumpf = self.leute.iter().any(|m| m.haushalt == h.id && self.werkt_stumpf(m));
        wenn(stumpf && g.gemacht[Werkzeug as usize] > 0, 1.2, Anliegen::Werkzeug);
        for w in Ware::ESSEN {
            wenn(!h.speisen.contains(&w) && g.gemacht[w as usize] > 0 && w != Kohl, 1., Anliegen::Speise(w));
        }
        let wein = self.bestand(Wein) > 0 || self.bauten.iter().any(|b| b.art == Marktplatz && b.fertig());
        wenn(wein && self.tag().saturating_sub(g.letztes_fest) > 8, 0.9, Anliegen::Fest);
        // Whoever comes with mud up to the knees is heard first.
        wenn(self.erlaubt(Weg) && self.im_matsch(h), if self.regentag() { 1.7 } else { 0.8 }, Anliegen::Weg);
        k
    }
    fn werkt_stumpf(&self, m: &Mensch) -> bool {
        m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| self.stumpf(b))
    }
    /// It has rained since this morning.
    pub fn regentag(&self) -> bool {
        let h = self.stunde();
        (0..=(h as i32 - 5).max(0)).any(|k| crate::wetter::nass(self.zeit - k as f64 * crate::TAG as f64 / 24.) > 0.4)
    }
    /// Neither gravel nor paving anywhere near the door.
    pub fn im_matsch(&self, h: &Haushalt) -> bool {
        let Some(b) = h.haus.and_then(|id| self.bau(id)) else { return false };
        let t = b.tuer();
        !(-7..=7).any(|x| (-7..=7).any(|z| (x * x + z * z) < 49 && self.land.fest([t[0] + x as f32, t[1] + z as f32]) > 0))
    }
    /// In the young village somebody comes by day too, when nobody else has a story to tell.
    pub(crate) fn anliegen_bei_tag(&mut self) {
        let still = self.zeit - self.letzter_anlass > 110. && !self.ohne_vorfaelle && self.zeit > crate::welt::BEGINN + 300.;
        if self.tag() < 8 && still && (6.3..18.).contains(&self.stunde()) && self.vorfall_offen().is_none() && !self.bitten.iter().any(|b| b.stand == Stand::Offen) {
            self.anliegen(1);
        }
    }
    fn anliegen(&mut self, hoechstens: usize) {
        let kopf = self.dorf().count();
        let mut neu: Vec<(f32, u32, Anliegen)> = vec![];
        for h in self.haushalte.iter().filter(|h| !self.bitten.iter().any(|b| b.haushalt == h.id && matches!(b.stand, Stand::Offen | Stand::Versprochen))) {
            for (w, a) in self.klagen(h, kopf) {
                // Hunger may come back the day after next, a fancy only when it is new again.
                let eilt = w >= 2.5;
                let ruhe = if eilt { 1.5 } else if hoechstens == 1 { 2.5 } else { 4.5 } * TAG as f64;
                if !self.bitten.iter().any(|b| b.was == a && (b.haushalt == h.id || !eilt) && self.zeit - b.bis < ruhe) {
                    neu.push((w - h.laune, h.id, a));
                }
            }
        }
        neu.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Never three times the same.
        let mut n = self.bitten.iter().filter(|b| matches!(b.stand, Stand::Offen | Stand::Versprochen)).count();
        let bis = (n + hoechstens).min(3);
        let mut arten: Vec<Anliegen> = vec![];
        let mut gefragt: Vec<u32> = vec![];
        for (_, haushalt, was) in neu {
            if n >= bis {
                break;
            }
            if arten.contains(&was) || gefragt.contains(&haushalt) {
                continue;
            }
            let Some(m) = self.leute.iter().find(|m| m.haushalt == haushalt && m.tauglich() && m.rolle == Rolle::Dorf) else { continue };
            let (mensch, name) = (m.id, m.name.clone());
            arten.push(was);
            gefragt.push(haushalt);
            n += 1;
            self.naechste += 1;
            self.bitten.push(Bitte { id: self.naechste, mensch, haushalt, name: name.clone(), was, stand: Stand::Offen, bis: self.zeit });
            let ort = self.bauten[0].tuer();
            self.melde(Was::Bitte(name), ort);
        }
        let zuviel = self.bitten.len().saturating_sub(24);
        self.bitten.drain(..zuviel);
    }
    /// The time runs from the moment the word is given.
    pub(crate) fn versprich(&mut self, id: u32, ja: bool) {
        let jetzt = self.zeit;
        let zimmermann = self.erlaubt(Wohnhaus);
        if let Some(x) = self.bitten.iter_mut().find(|x| x.id == id && x.stand == Stand::Offen) {
            let frist = match x.was {
                // Leave time for the carpenter, but no open-ended promise.
                Anliegen::Dach if !zimmermann => 4.5,
                Anliegen::Dach | Anliegen::Wache | Anliegen::Weg => 2.5,
                // Wine comes on a market day.
                Anliegen::Fest | Anliegen::Werkzeug => 4.5,
                _ => 1.2,
            };
            (x.stand, x.bis) = (if ja { Stand::Versprochen } else { Stand::Vorbei }, jetzt + frist * TAG as f64);
            let haushalt = x.haushalt;
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt && !ja) {
                h.abgewiesen = 1.;
            }
        }
    }
    fn erfuellt(&self, b: &Bitte) -> bool {
        let Some(h) = self.haushalt(b.haushalt) else { return false };
        match b.was {
            Anliegen::Dach => h.haus.is_some(),
            Anliegen::Holz => h.kalt < 0.05,
            Anliegen::Essen => h.hunger <= 0.,
            Anliegen::Speise(w) => h.speisen.last() == Some(&w),
            Anliegen::Bier => h.bier > 0.,
            Anliegen::Tuch => h.tuch > 0.,
            Anliegen::Werkzeug => !self.leute.iter().any(|m| m.haushalt == b.haushalt && self.werkt_stumpf(m)),
            Anliegen::Wache => self.bauten.iter().any(|b| b.art == Wachturm && b.fertig() && self.haende(b.id) > 0),
            Anliegen::Weg => !self.im_matsch(h),
            Anliegen::Fest => self.fest > 0.,
        }
    }
    pub(crate) fn bitten_pruefen(&mut self) {
        for i in 0..self.bitten.len() {
            if self.bitten[i].stand != Stand::Versprochen {
                continue;
            }
            let b = self.bitten[i].clone();
            let gut = self.erfuellt(&b);
            if !gut && self.zeit < b.bis {
                continue;
            }
            self.bitten[i].stand = if gut { Stand::Gehalten } else { Stand::Gebrochen };
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == b.haushalt) {
                h.versprechen = if gut { 1. } else { -1. };
            }
            let ort = self.wer(b.mensch).map_or(self.bauten[0].tuer(), |m| m.ort);
            self.melde(if gut { Was::Gehalten(b.name) } else { Was::Gebrochen(b.name) }, ort);
        }
        self.launen();
    }
    /// Whoever wants something waits at the gate of the castle.
    pub(crate) fn vor_dem_tor(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(i) = self.bitten.iter().filter(|b| b.stand == Stand::Offen).position(|b| b.mensch == m.id) else { return false };
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let ort = b.welt([-1.8 + 1.8 * i as f32, l + 2.6]);
        if abstand(m.ort, ort) > 0.6 {
            p.push_back(Tun::Geh(ort));
        }
        self.warten(p, 0.3);
        true
    }
    /// The stage on the square during a feast, and the way it faces.
    pub fn buehne(&self) -> Option<(Ort, f32)> {
        self.buehne.and(self.buehnenplatz())
    }
    fn buehnenplatz(&self) -> Option<(Ort, f32)> {
        let b = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig())?;
        let o = b.neben_buehne(0., 6.8);
        Some((o, (b.ort[0] - o[0]).atan2(b.ort[1] - o[1])))
    }
    /// Stage, barrels and stalls come and go. Nobody walks through them, and nobody is lifted or dropped by the boards.
    pub(crate) fn gestelle_pruefen(&mut self) {
        // It goes up once the ground is clear and down once the last one is off the boards.
        let frei = |m: &Mensch| m.drin.is_some() || if self.fest > 0. { self.buehnenplatz().is_some_and(|b| abstand(m.ort, b.0) > 2.9) } else { self.bretter(m.ort) <= 0. };
        if self.buehne.is_none() != (self.fest <= 0.) && self.leute.iter().all(frei) {
            self.buehne = (self.fest > 0.).then_some(self.zeit);
            // Whoever set out before it stood looks for a way around it.
            if let Some((o, _)) = self.buehne() {
                for m in &mut self.leute {
                    let weg: Vec<Ort> = m.pfad.iter().copied().chain([m.ort]).collect();
                    if weg.windows(2).any(|p| crate::ring::zur_strecke(o, p[0], p[1]).0 < 3.2) {
                        m.pfad.clear();
                    }
                }
            }
        }
        let mut neu = vec![];
        let markt = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig());
        if let (Some(m), Some((o, w))) = (markt, self.buehne()) {
            // Half a field's diagonal more, so that no free field reaches under the boards.
            neu.push((o, w, [5.3, 3.6]));
            neu.push(([o[0] + 1.95 * w.sin(), o[1] + 1.95 * w.cos()], w, [2.3, 1.]));
            neu.extend([(0.56, 7.2, 0.4), (-0.56, 7.4, 0.9), (2.6, 7.2, 0.9)].map(|(w, r, l)| (m.neben_buehne(w, r), 0., [l, l])));
        }
        let staende = self.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.blick));
        for (p, z) in self.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick)).chain(staende) {
            let w = (z[0] - p[0]).atan2(z[1] - p[1]);
            neu.push(([p[0] + 0.82 * w.sin(), p[1] + 0.82 * w.cos()], w, [2.1, 0.7]));
        }
        // Ox and wagon behind the stall of a trader.
        for m in self.leute.iter().filter(|m| matches!(m.rolle, Rolle::Haendler(i) if self.haendler.iter().any(|h| h.id == i && (h.da || m.wagen_steht()) && abstand(h.platz, m.ort) < 1.6 || m.drin.is_some()))) {
            let Some([o, w]) = m.zug else { continue };
            let d = (o[0] - w[0]).atan2(o[1] - w[1]);
            let auf = |q: Ort, l: f32| [q[0] + l * d.sin(), q[1] + l * d.cos()];
            neu.push((auf(o, 0.4), d, [0.45, 1.3]));
            neu.push((auf(w, -0.85), d, [1., 1.8]));
        }
        if neu != self.gestelle {
            self.gestelle = neu;
            self.hof_geaendert();
        }
    }
    /// How high the boards of the stage and its steps are at a spot.
    pub fn bretter(&self, p: Ort) -> f32 {
        self.buehne().map_or(0., |b| bretter(b, p))
    }
    /// Onto the stage and down again there is only the way over the steps.
    pub(crate) fn treppenweg(&mut self, von: Ort, nach: Ort, wagen: bool) -> Option<Vec<Ort>> {
        let (a, b) = (self.bretter(von) > 0., self.bretter(nach) > 0.);
        // Already up there, or still on the steps.
        if let (true, true, Some((o, w))) = (a, b, self.buehne()) {
            let oben = [o[0] + 1.2 * w.sin(), o[1] + 1.2 * w.cos()];
            return Some([von].into_iter().chain((self.bretter(von) < 0.78).then_some(oben)).chain([nach]).collect());
        }
        let Some((o, w)) = self.buehne().filter(|_| a || b) else {
            return if wagen { self.karte.fuer_wagen() } else { &mut self.karte }.laufweg(von, nach);
        };
        let [oben, unten] = [1.2, 3.1].map(|z| [o[0] + z * w.sin(), o[1] + z * w.cos()]);
        if a {
            let mut p = vec![von];
            p.extend((self.bretter(von) > 0.78).then_some(oben));
            p.extend(self.karte.laufweg(unten, nach)?);
            Some(p)
        } else {
            let mut p = self.karte.laufweg(von, unten)?;
            p.extend([oben, nach]);
            Some(p)
        }
    }
    /// Dancing in front of the castle or on the market.
    pub(crate) fn festplatz(&self) -> Ort {
        self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map(|b| b.ort).unwrap_or_else(|| self.bauten[0].welt([0., 24.]))
    }
    /// Onto the stage, or to the middle of the square where there is none, facing the village.
    pub(crate) fn auftritt(&self, m: &Mensch, x: f32, p: &mut VecDeque<Tun>) {
        let platz = self.festplatz();
        // The boards want nailing down first.
        let steht = self.buehne.is_some_and(|t| self.zeit > t + 16.);
        let (ort, vorn) = match self.buehnenplatz() {
            Some((o, w)) => {
                let (s, c) = w.sin_cos();
                let auf = |z: f32| [o[0] + x * c + z * s, o[1] - x * s + z * c];
                (auf(if steht { 0.3 } else { 3.8 }), auf(8.))
            }
            None => ([platz[0] + x, platz[1] + 0.4], [platz[0] + x, platz[1] + 5.4]),
        };
        if abstand(m.ort, ort) > 0.5 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(vorn));
    }
    pub(crate) fn feiern(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.fest <= 0. || self.stunde() < 16. {
            return false;
        }
        let platz = self.festplatz();
        // Flute and juggler in the middle, the others around them.
        if let Some(k) = self.spielleute_mit(Some(m)).iter().position(|x| *x == Some(m.id)) {
            self.auftritt(m, 1.1 - 2.2 * k as f32, p);
            p.push_back(Tun::Tu([Haltung::Musizieren, Haltung::Jonglieren][k], 36., Wirkung::Nichts));
            return true;
        }
        // Somebody near has a mug too.
        if m.wer != Wer::Kind && self.zufall.zahl() < 0.35 {
            let wer = self.dorf().filter(|x| {
                x.id != 0 && x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && matches!(x.haltung, Haltung::Tanzen | Haltung::Trinken | Haltung::Reden | Haltung::Stehen)
            });
            if let Some((d, id, z)) = wer.map(|x| (abstand(x.ort, m.ort), x.id, x.ort)).filter(|x| x.0 < 12. && x.0 > 0.3).min_by(|a, b| a.0.total_cmp(&b.0)) {
                let k = 1.1 / d;
                p.push_back(Tun::Geh([z[0] + (m.ort[0] - z[0]) * k, z[1] + (m.ort[1] - z[1]) * k]));
                p.push_back(Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Prost(id)));
                p.push_back(Tun::Tu(Haltung::Anstossen, 2.65, Wirkung::Nichts));
                p.push_back(Tun::Tu(Haltung::Trinken, 7., Wirkung::Nichts));
                return true;
            }
        }
        if self.zufall.zahl() < 0.15 {
            let sitz = self.sitzplatz(m.id, platz, 16.);
            if self.setze_hin(sitz, 22., p) {
                return true;
            }
        }
        let r = 2.5 + (m.id % 4) as f32 * 1.3;
        let mut w = m.id as f32 * 2.4 + self.zufall.zahl();
        let mut ort = [platz[0] + r * w.sin(), platz[1] + r * w.cos()];
        // Nobody dances on the stage, behind it or on a counter, nor with the arms round the post of a stand.
        let luftig = |o: Ort| (0..8).all(|k| self.karte.frei([o[0] + 0.9 * (k as f32 * 0.785).sin(), o[1] + 0.9 * (k as f32 * 0.785).cos()]));
        // Whoever dances alone gets a partner: face to face, and the first one goes on until both are done.
        if m.wer != Wer::Kind && self.zufall.zahl() < 0.5 {
            let tanzt = |x: &&Mensch| x.haltung == Haltung::Tanzen && matches!(x.plan.front(), Some(Tun::Tu(Haltung::Tanzen, _, Wirkung::Nichts)));
            let paar = self
                .leute
                .iter()
                .filter(|x| x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && abstand(x.ort, m.ort) < 12.)
                .filter(tanzt)
                .map(|x| {
                    let k = PAAR / abstand(x.ort, m.ort).max(0.01);
                    (x, [x.ort[0] + (m.ort[0] - x.ort[0]) * k, x.ort[1] + (m.ort[1] - x.ort[1]) * k])
                })
                .filter(|(x, z)| luftig(*z) && !self.leute.iter().any(|y| y.id != x.id && y.id != m.id && (abstand(y.ort, *z) < 1.3 || y.plan.iter().any(|t| matches!(t, Tun::Geh(o) if abstand(*o, x.ort) < 1.3)))))
                .min_by(|a, b| abstand(a.0.ort, m.ort).total_cmp(&abstand(b.0.ort, m.ort)))
                .map(|(x, z)| (x.id, x.ort, z));
            if let Some((id, dort, z)) = paar {
                let weg = abstand(m.ort, z) / 1.2 + 1.;
                if let Some(x) = self.leute.iter_mut().find(|x| x.id == id)
                    && let Some(Tun::Tu(_, d, _)) = x.plan.front_mut()
                {
                    *d = d.max(x.seit + weg + 14.);
                }
                p.extend([Tun::Geh(z), Tun::Schau(dort), Tun::Tu(Haltung::Tanzen, 14., Wirkung::Nichts)]);
                return true;
            }
        }
        for _ in 0..16 {
            if self.karte.frei(ort) && luftig(ort) && self.buehnenplatz().is_none_or(|b| abstand(b.0, ort) >= 3.4) {
                break;
            }
            w += 0.4;
            ort = [platz[0] + r * w.sin(), platz[1] + r * w.cos()];
        }
        if abstand(m.ort, platz) > 9. || !luftig(m.ort) || self.zufall.zahl() < 0.3 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(platz));
        let was = if m.wer == Wer::Kind {
            Haltung::Spielen
        } else {
            [Haltung::Tanzen, Haltung::Tanzen, Haltung::Tanzen, Haltung::Jubeln, Haltung::Trinken, Haltung::Reden][self.zufall.unter(6)]
        };
        p.push_back(Tun::Tu(was, 12., Wirkung::Nichts));
        true
    }
}
/// How far apart two stand who dance together.
const PAAR: f32 = 0.85;
/// How high the boards of this stage and its steps are at a spot.
pub(crate) fn bretter((o, w): (Ort, f32), p: Ort) -> f32 {
    let (s, c) = w.sin_cos();
    let d = [p[0] - o[0], p[1] - o[1]];
    let (x, z) = ((d[0] * c - d[1] * s).abs(), d[0] * s + d[1] * c);
    if x < 2.3 && z.abs() < 1.45 {
        0.79
    } else if x < 0.8 && (1.45..2.45).contains(&z) {
        0.79 * (2.45 - z)
    } else {
        0.
    }
}
