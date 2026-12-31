//! Ranks of the place, new trades one at a time, and the round at the gate.
use crate::bauen::{Art, Art::*};
use crate::ereignis::Ereignis;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::welt::{BEGINN, Haushalt, Was};
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Rang {
    Weiler,
    Hofdorf,
    Dorf,
    Marktflecken,
    Stadt,
    /// A free town with a church one sees from the next valley.
    Reichsstadt,
}
impl Rang {
    pub const ALLE: [Rang; 6] = [Rang::Weiler, Rang::Hofdorf, Rang::Dorf, Rang::Marktflecken, Rang::Stadt, Rang::Reichsstadt];
    pub fn name(self) -> &'static str {
        ["Weiler", "Hofdorf", "Dorf", "Marktflecken", "Stadt", "Reichsstadt"][self as usize]
    }
    /// How far down the row of trades this rank reaches. The quarry belongs to the first: what comes with the next one is built of stone.
    pub fn reicht(self) -> usize {
        [11, 18, 24, 32, 32, 32][self as usize]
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
    // Flour without an oven feeds nobody: the baker asks as soon as the mill turns, before anybody else takes the stone.
    Muehle,
    Backstube,
    Handwerkerhaus,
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
    /// Thalers the family gives when the word is kept.
    #[serde(default)]
    pub lohn: i32,
    /// They are still on the way with them.
    #[serde(default)]
    pub dank: bool,
    /// Until then somebody makes a scene before the castle.
    #[serde(default)]
    pub trotz: f64,
    /// So often this family has asked for just that before.
    #[serde(default)]
    pub mal: u8,
    /// Since the word was given it has been there for the taking. Then it counts as kept, whatever the family made of it.
    #[serde(default)]
    pub besorgt: bool,
    /// When they came with it.
    #[serde(default)]
    pub seit: f64,
    /// Only a wish: nobody has to give his word for it, and nobody breaks it.
    #[serde(default)]
    pub still: bool,
}
impl Anliegen {
    /// Days a word has time.
    pub fn frist(self, zimmermann: bool) -> f64 {
        match self {
            // Leave time for the carpenter, but no open-ended promise.
            Anliegen::Dach if !zimmermann => 4.5,
            Anliegen::Dach | Anliegen::Wache | Anliegen::Weg => 2.5,
            // Wine comes on a market day.
            Anliegen::Fest | Anliegen::Werkzeug => 4.5,
            _ => 1.2,
        }
    }
}
/// So much of a kept or broken word is left after an evening, and so much of a no; and below what nobody speaks of it.
pub(crate) const WORT: (f32, f32) = (0.75, 0.15);
pub(crate) const ABSAGE: (f32, f32) = (0.6, 0.3);
/// Days a family remembers a word, or a no.
pub fn nachtragend(g: crate::welt::Grund) -> u32 {
    let (bleibt, still) = if g == crate::welt::Grund::Abgewiesen { ABSAGE } else { WORT };
    let (mut x, mut n) = (1f32, 0);
    while x > still {
        (x, n) = (x * bleibt, n + 1);
    }
    n
}
/// Days a family stays away from the gate once it has had its say, from the market town on.
const PAUSE: f64 = 7.;
/// So long nobody else comes with what somebody has just asked for.
const NOCHMAL: f64 = 1.2 * TAG as f64;
/// How long somebody goes on asking for a trade, and how much of it standing at the gate.
const FRIST: f64 = 0.6 * TAG as f64;
const AM_TOR: f64 = 150.;
/// After the hut: axe, saw, roof, bank, fisher. The farm follows them, whatever the hour.
const ERSTE: usize = 6;
/// Before that nobody speaks of walls.
const ERSTE_STUNDE: f64 = 2610. + BEGINN;
/// Time to look at one new thing before the next.
const ATEM: f64 = 80.;
const ABSTAND: f64 = 0.15 * TAG as f64;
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
impl Haushalt {
    /// Notes it down, and tells how often it was so before.
    fn gebeten_um(&mut self, was: Anliegen) -> u8 {
        match self.gebeten.iter_mut().find(|g| g.0 == was) {
            Some(g) => {
                g.1 = g.1.saturating_add(1);
                g.1 - 1
            }
            None => {
                self.gebeten.push((was, 1));
                0
            }
        }
    }
}
impl Welt {
    pub fn erlaubt(&self, art: Art) -> bool {
        if art == Burg {
            return self.burg_naechstes() == Some(Burg);
        }
        if self.baustufe().is_some() {
            return self.eingefuehrt(art);
        }
        let voraus = |a: Art| a != Burg && REIHE[..self.rang.reicht()].contains(&a);
        let frueh = self.gruendung.is_some() && matches!(art, Lager | Weg);
        frueh || self.eingefuehrt(art) || self.kenner && voraus(if art.wehr() { Mauer } else { art })
    }
    /// A house may be built from the first day on. Only when the boards are gone, what makes new ones is missing, one after the other.
    pub fn fehlt_zum_haus(&self) -> Option<Art> {
        let reicht = Wohnhaus.plan().preis.iter().all(|&(w, n)| w != Bretter || self.bestand(w) >= n as u32);
        [Forsthuette, Holzfaeller, Saege].into_iter().find(|&a| !reicht && !self.hat(a))
    }
    /// Whether somebody has asked for it by now. The steward and the people at the gate talk about nothing else, also to one who may build ahead.
    pub fn eingefuehrt(&self, art: Art) -> bool {
        if art == Kapelle {
            let frei = self.baustufe().map_or_else(|| self.einwohner() >= art.ab_einwohnern(), |_| self.bau_frei(art));
            return frei && !self.bauten.iter().any(|b| b.art == art);
        }
        if self.baustufe().is_some() {
            return art != Burg && !art.burgteil() && self.bau_frei(art) && (!art.vorhaben() || !self.bauten.iter().any(|b| b.art == art));
        }
        // In the old succession of trades the garden comes with the brewery, and the vines come with the sheep.
        if art == Hopfengarten {
            return self.eingefuehrt(Braukeller);
        }
        if matches!(art, Weinberg | Kelter) {
            return self.eingefuehrt(Weide);
        }
        if matches!(art, Pranger | Garten | Festplatz) {
            return true;
        }
        if art.vorhaben() {
            return self.vorhaben().contains(&crate::vorhaben::Vorhaben::Bau(art));
        }
        // Gates and towers come with the wall.
        let art = if art.wehr() { Mauer } else { art };
        // First the house: with axe and saw beside it nobody would find it on the first day. Unless the boards are gone.
        let spaeter = matches!(art, Holzfaeller | Saege) && self.vor_dem_ersten_haus() && self.fehlt_zum_haus().is_none();
        if spaeter && self.bauten.iter().all(|b| b.art != art) {
            return false;
        }
        // A roof is nobody's lesson, and what follows a house by itself is known with it.
        if art == Wohnhaus || crate::folgt::eltern(art).is_some_and(|h| self.eingefuehrt(h)) {
            return true;
        }
        // Who begins with a cart chooses what to live on, and looks for stone when the time has come: nothing of that is locked.
        let frei = self.gruendung.is_some() && matches!(art, Forsthuette | Uferhaus | Bauernhof | Acker | Berghuette);
        frei || art != Burg && (REIHE[..=self.offen.min(REIHE.len() - 1)].contains(&art) || art == Mauer && self.wehr_frei || self.vorgebaut(art))
    }
    /// The first day of a camp, as long as nobody has staked out a house.
    pub fn vor_dem_ersten_haus(&self) -> bool {
        self.gruendung.is_some() && self.wird_gelehrt() && self.tag() == 0 && self.bauten.iter().all(|b| b.art != Wohnhaus)
    }
    /// Built before anybody asked. Houses and a store stand from the first day on.
    fn vorgebaut(&self, art: Art) -> bool {
        (self.kenner || self.gruendung.is_some()) && !matches!(art, Wohnhaus | Lager) && self.bauten.iter().any(|b| b.art == art)
    }
    pub fn naechster_rang(&self) -> Option<Rang> {
        Rang::ALLE.get(self.rang as usize + 1).copied()
    }
    pub fn bedingungen(&self) -> Vec<Bedingung> {
        self.naechster_rang().map_or(vec![], |r| self.bedingungen_fuer(r, self.geschichte.frei > 0))
    }
    /// What it takes to become this. The last rank has two steps: free first, then the church.
    pub fn bedingungen_fuer(&self, rang: Rang, frei: bool) -> Vec<Bedingung> {
        let b = |was, ist: f32, soll: f32| Bedingung { was, ist, soll };
        let leute = self.einwohner() as f32;
        let ganz = self.haushalte.len().max(1) as f32;
        let teil = |n: usize| n as f32 / ganz;
        match rang {
            Rang::Hofdorf => vec![
                b("satt", teil(self.haushalte.iter().filter(|h| h.hunger() <= 0.).count()), 1.),
                b("warm", teil(self.haushalte.iter().filter(|h| h.kalt() < 0.3).count()), 1.),
                b("dach", teil(self.haushalte.iter().filter(|h| h.haus.is_some()).count()), 1.),
            ],
            Rang::Dorf => {
                let mut v = vec![b("leute", leute, 40.), b("gewerke", self.gewerke() as f32, 6.), b("froh", self.frohe(), 0.5)];
                // Nobody calls it a village as long as its lord sleeps in a tent.
                if self.gruendung.is_some() {
                    v.push(b("herrensitz", !self.lagerplatz() as u8 as f32, 1.));
                }
                v
            }
            Rang::Marktflecken => vec![b("leute", leute, 55.), b("winter", self.geschichte.winter_ohne_not as u8 as f32, 1.), b("strasse", self.hauptstrasse_fest(), 0.8)],
            Rang::Stadt => vec![b("leute", leute, 110.), b("froh", self.frohe(), 0.75), b("ring", self.ring.zu as u8 as f32, 1.), b("vorhaben", self.vorhaben_fertig() as f32, 1.)],
            Rang::Reichsstadt if !frei => {
                let eigen = |g: &&crate::land::Gebiet| g.eigen;
                vec![
                    b("leute", leute, crate::herren::LEUTE_FREI),
                    b("burg", self.bauten[0].stufe as f32, Art::BURG.len() as f32),
                    b("land", self.land.gebiete.iter().filter(eigen).count() as f32, self.land.gebiete.len() as f32),
                    b("vorhaben", self.vorhaben_fertig() as f32, 3.),
                    b("ansehen", self.ansehen().max(0) as f32, crate::herren::GUNST_FREI as f32),
                ]
            }
            Rang::Reichsstadt => vec![b("kirche", self.kirche().map_or(0., |b| b.stufe as f32), crate::kirche::TEILE as f32), b("froh", self.frohe(), 0.8)],
            Rang::Weiler => vec![],
        }
    }
    /// How many different trades are at work: a village is more than its heads.
    pub fn gewerke(&self) -> usize {
        Art::ALLE.into_iter().filter(|a| a.plan().haende > 0 && !a.wehr() && *a != Wachturm && self.hat(*a)).count()
    }
    pub(crate) fn wuensche_stunde(&mut self, h: u32) {
        self.heizen();
        self.holz_behalten();
        self.fest = (self.fest - 1.).max(0.);
        // A save from before anybody counted.
        if self.geschichte.befohlen == 0 {
            self.geschichte.befohlen = self.tag() + 1;
        }
        // A winter from its first to its last day.
        if h == 0 && self.im_jahr() == crate::kalender::WINTER {
            self.geschichte.not_im_winter = false;
        }
        if h == 0 && self.im_jahr() == 0 && self.tag() > 0 && !self.geschichte.not_im_winter {
            self.geschichte.winter_ohne_not = true;
        }
        // A farm without a field is a dead end: what leans on the house just finished is asked for the same evening.
        let anbau = self.naechste_lehre().is_some_and(|k| REIHE[k].plan().an.contains(&REIHE[self.offen]));
        if self.baustufe().is_none() && ((7..19).contains(&h) || (19..22).contains(&h) && (self.rang == Rang::Weiler || anbau)) {
            self.wehr_einfuehren();
            self.naechstes_gewerk();
        }
        // Once a day, for a feast goes with it: see `rang_steht_an`.
        if h == crate::fest::BEGINN as u32 {
            if self.tag() >= crate::raten::ERSTER_RANG
                && let Some(r) = self.rang_reif()
            {
                self.rang = r;
                self.feste_feiern(crate::fest::Anlass::Rang);
                let ort = self.bauten[0].tuer();
                self.melde(Was::Rang(r), ort);
            }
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
                    // To say nothing is not to say no: they still lack it, but nobody holds it against the lord.
                    b.stand = Stand::Vorbei;
                }
            }
        }
    }
    /// The next master comes when the last trade stands, or when patience runs out.
    fn naechstes_gewerk(&mut self) {
        // In the first hour the village shows what there is to do, see einleitung.rs, and nobody stands at the gate for it besides.
        if self.erste_stunde() {
            return;
        }
        let Some(k) = self.naechste_lehre() else { return };
        let wartet = self.her(self.geschichte.gewerk_seit);
        // One new thing at a time, and only a handful before the first market. Later a good while lies between two trades,
        // but what leans on a new house follows it at once.
        let anbau = REIHE[k].plan().an.contains(&REIHE[self.offen]);
        let atem = if self.offen >= ERSTE && !anbau { ABSTAND } else { ATEM };
        if self.gefuehrt && wartet < atem {
            return;
        }
        let steht = |a: Art| self.bauten.iter().any(|b| b.art == a && b.fertig());
        let (jetzt, dann) = (REIHE[self.offen], REIHE[k]);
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
            // The first lessons go on by the clock: nothing ever stands still for want of a click.
            Rang::Weiler if self.offen < ERSTE => 0.25,
            Rang::Dorf | Rang::Marktflecken | Rang::Stadt | Rang::Reichsstadt => 0.4,
            _ => 0.25,
        };
        // When nothing else is going on, the next one comes sooner, and before anybody comes with a story.
        let still = self.offen >= ERSTE && self.her(self.letzter_anlass) > RUHIG && self.vorfall.is_none();
        // No wall left where it could lean: then the next house is wanted at once, for it may have one.
        let an = jetzt.plan().an;
        let eng = !steht(jetzt) && an.iter().any(|&a| steht(a)) && self.anbauplaetze(jetzt).is_empty();
        if lief || still || eng || wartet > geduld * TAG as f64 {
            self.oeffne();
        }
    }
    /// After the first bad night somebody wants a fence with points on it.
    fn wehr_einfuehren(&mut self) {
        let g = &self.geschichte;
        let nacht = g.letzter_dieb > 0 || g.letzter_ueberfall > 0;
        if self.eingefuehrt(Mauer) || !nacht || self.zeit < ERSTE_STUNDE || self.her(g.gewerk_seit) < ATEM || self.rang < Rang::Hofdorf || self.meister_wartet().next().is_some() {
            return;
        }
        self.wehr_frei = true;
        self.geschichte.gewerk_seit = self.zeit;
        let neu = self.meister_fuer(Mauer);
        self.meister.extend(neu);
        let ort = self.beim_herrn();
        self.melde(Was::Neu(Mauer), ort);
    }
    /// A house that is useless alone calls for its other half the moment it stands: a hut for an axe, a bank for a fisher.
    pub(crate) fn gewerk_hoert(&mut self, e: &Ereignis) {
        let Ereignis::HausFertig { art, .. } = *e else { return };
        let folgt = REIHE[self.offen] == art && self.naechste_lehre().is_some_and(|k| REIHE[k].plan().an.contains(&art));
        if self.baustufe().is_none() && self.gefuehrt && folgt {
            self.oeffne();
        }
    }
    /// Which trade is spoken of next. What follows its house by itself needs no lesson.
    fn naechste_lehre(&self) -> Option<usize> {
        (self.offen + 1..self.rang.reicht().min(REIHE.len())).find(|&k| crate::folgt::eltern(REIHE[k]).is_none())
    }
    fn oeffne(&mut self) {
        self.offen = self.naechste_lehre().unwrap_or(self.offen + 1);
        // Whoever has a wall has its gate, and perhaps had both already.
        while self.offen + 1 < REIHE.len() && (REIHE[self.offen] == Tor || REIHE[self.offen] == Mauer && self.wehr_frei) {
            self.offen += 1;
        }
        // Nobody asks for what the lord has long built ahead.
        while self.vorgebaut(REIHE[self.offen])
            && let Some(k) = self.naechste_lehre()
        {
            self.offen = k;
        }
        self.geschichte.gewerk_seit = self.zeit;
        let ort = self.beim_herrn();
        let art = REIHE[self.offen];
        let neu = self.meister_fuer(art);
        self.meister.extend(neu);
        self.melde(Was::Neu(art), ort);
    }
    pub(crate) fn meister_fuer(&self, art: Art) -> Option<Meister> {
        self.dorf()
            // Whoever is just taking his step has left an empty place in the list.
            .filter(|m| m.id != 0 && m.tauglich() && !m.krank() && !self.ist_wache(m) && !self.bitten.iter().any(|b| b.mensch == m.id && b.stand == Stand::Offen))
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
    /// Who asked for a trade and is gone now leaves the asking to another, and the place in the finished house as well.
    pub(crate) fn meister_hoert(&mut self, e: &mut Ereignis) {
        if let Ereignis::HausFertig { id, art, baut, .. } = e {
            return self.meister_einsetzen(baut, *id, *art);
        }
        let fort = |id: u32| match &*e {
            Ereignis::Gestorben { mensch, .. } => mensch.id == id,
            Ereignis::Ausgetragen { da, .. } => !da.contains(&id),
            _ => false,
        };
        let (weg, bleiben): (Vec<_>, Vec<_>) = std::mem::take(&mut self.meister).into_iter().partition(|x| fort(x.mensch));
        self.meister = bleiben;
        for x in weg.into_iter().filter(|x| !self.bauten.iter().any(|b| b.art == x.art && b.fertig())) {
            let neu = self.meister_fuer(x.art).map(|n| Meister { bis: x.bis, ..n });
            self.meister.extend(neu);
        }
    }
    pub(crate) fn meister_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !(6.5..19.).contains(&self.stunde()) || m.traegt().is_some() || m.krank() {
            return false;
        }
        let Some(k) = self.meister.iter().filter(|x| self.fragt_noch(x)).position(|x| x.mensch == m.id && self.zeit < x.bis - FRIST + AM_TOR) else { return false };
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let ort = self.wartet_am_feuer(5 + k).map_or(b.welt([3.6 + 1.5 * k as f32, l + 2.6]), |p| p.0);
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
        let (tor, dorf) = (self.feuerstelle().map_or(b.welt([0., l]), |f| f.ort), b.welt([0.5, l + 9.]));
        let winkt = self.zufall.zahl() < winkt;
        p.push_back(Tun::Schau(if winkt { dorf } else { tor }));
        p.push_back(Tun::Tu(if winkt { Haltung::Winken } else { Haltung::Stehen }, 6., Wirkung::Nichts));
    }
    pub fn fragt_am_tor(&self, m: &Mensch) -> bool {
        let b = &self.bauten[0];
        let platz = self.feuerstelle().map_or(b.welt([0., b.art.plan().mass[1] / 2. + 2.6]), |f| f.ort);
        (self.bitten.iter().any(|b| b.stand == Stand::Offen && b.mensch == m.id) || self.meister.iter().any(|x| x.mensch == m.id && self.fragt_noch(x)))
            && abstand(m.ort, platz) < 7.5
    }
    /// The house stands: whoever asked for it takes the first place in it.
    fn meister_einsetzen(&mut self, baut: &mut Mensch, id: u32, art: Art) {
        let Some(k) = self.meister.iter().position(|x| x.art == art) else { return };
        let x = self.meister.remove(k);
        // Whoever drives the last nail is out of the list right now, and may have been given the place long ago.
        if self.haende(id) + (baut.arbeit == Some(id)) as usize >= art.plan().haende as usize {
            return;
        }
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
        wenn(h.hunger() > 0., 3., Anliegen::Essen);
        wenn(h.kalt() > 0.2, 2.8, Anliegen::Holz);
        wenn(h.haus.is_none(), 2.5, Anliegen::Dach);
        let schreck = g.letzter_ueberfall > 0 && self.tag() - g.letzter_ueberfall < 4;
        wenn(schreck && self.eingefuehrt(Wachturm) && !self.bauten.iter().any(|b| b.art == Wachturm), 2., Anliegen::Wache);
        wenn(kopf >= 60 && h.tuch <= 0. && self.rang >= Rang::Marktflecken, 1.5, Anliegen::Tuch);
        wenn(kopf >= 40 && h.bier <= 0. && self.eingefuehrt(Taverne), 1.3, Anliegen::Bier);
        let stumpf = self.leute.iter().any(|m| m.haushalt == h.id && self.werkt_stumpf(m));
        wenn(stumpf && g.gemacht[Werkzeug as usize] > 0, 1.2, Anliegen::Werkzeug);
        for w in Ware::ESSEN {
            let da = h.haus.and_then(|b| self.bau(b)).is_some_and(|b| b.lager()[w] > 0);
            wenn(!h.speisen.contains(&w) && !da && g.gemacht[w as usize] > 0 && w != Kohl, 1., Anliegen::Speise(w));
        }
        let wein = self.bestand(Wein) > 0 || self.bauten.iter().any(|b| b.art == Marktplatz && b.fertig());
        wenn(wein && !self.beschafft(Anliegen::Fest) && self.tag().saturating_sub(g.letztes_fest) > 8, 0.9, Anliegen::Fest);
        // Whoever comes with mud up to the knees is heard first.
        wenn(self.eingefuehrt(Weg) && self.im_matsch(h), if self.regentag() { 1.7 } else { 0.8 }, Anliegen::Weg);
        k
    }
    fn werkt_stumpf(&self, m: &Mensch) -> bool {
        m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| self.stumpf(b))
    }
    /// It has rained since this morning.
    pub fn regentag(&self) -> bool {
        let h = self.stunde();
        (0..=(h as i32 - 5).max(0)).any(|k| self.himmel().nass(self.zeit - k as f64 * crate::TAG as f64 / 24.) > 0.4)
    }
    /// Neither gravel nor paving anywhere near the door.
    pub fn im_matsch(&self, h: &Haushalt) -> bool {
        let Some(b) = h.haus.and_then(|id| self.bau(id)) else { return false };
        let t = b.tuer();
        !(-7..=7).any(|x| (-7..=7).any(|z| (x * x + z * z) < 49 && self.land.fest([t[0] + x as f32, t[1] + z as f32]) > 0))
    }
    /// In the young village somebody comes by day too, when nobody else has a story to tell. Later on after a long quiet.
    pub(crate) fn anliegen_bei_tag(&mut self) {
        // What the winter asks comes before what somebody would like to have.
        let still = (self.tag() < 8 && self.her(self.letzter_anlass) > 110. || self.lange_still() && !self.winter_fragt())
            && !self.ohne_vorfaelle
            && self.zeit > crate::welt::BEGINN + 300.;
        if still && (6.3..18.).contains(&self.stunde()) && self.vorfall_fragt().is_none() && !self.bitten.iter().any(|b| b.stand == Stand::Offen || self.her(b.seit) < 110.) {
            self.anliegen(1);
        }
    }
    fn anliegen(&mut self, hoechstens: usize) {
        // In the first hour one at a time, and on the first day only in the evening: that is when they sit together.
        let (erste, hoechstens) = (self.erste_stunde(), if self.erste_stunde() { 1 } else { hoechstens });
        if erste && self.tag() == 0 && self.stunde() < 18. {
            return;
        }
        let kopf = self.einwohner();
        let gross = self.rang >= Rang::Marktflecken;
        let mut neu: Vec<(f32, u32, Anliegen)> = vec![];
        for h in self.haushalte.iter().filter(|h| !self.bitten.iter().any(|b| b.haushalt == h.id && matches!(b.stand, Stand::Offen | Stand::Versprochen))) {
            for (w, a) in self.klagen(h, kopf) {
                // Hunger may come back the day after next, a fancy only when it is new again.
                let eilt = w >= 2.5;
                // With the suitcase packed nobody thinks of beer.
                if h.koffer() && !eilt {
                    continue;
                }
                // One word at the gate a week. Whoever is hungry or cold may come any day.
                if !eilt && gross && self.bitten.iter().any(|b| b.haushalt == h.id && self.zeit - b.bis < PAUSE * TAG as f64) {
                    continue;
                }
                let ruhe = if eilt {
                    1.5
                } else if hoechstens == 1 {
                    2.5
                } else {
                    4.5
                } * TAG as f64;
                // Never the same twice in a row: while one waits for it, and the evening after, another family has something else to say.
                let eben = self.bitten.iter().any(|b| b.was == a && (matches!(b.stand, Stand::Offen | Stand::Versprochen) || self.zeit - b.seit < NOCHMAL));
                if !eben && !self.bitten.iter().any(|b| b.was == a && (b.haushalt == h.id || !eilt) && self.zeit - b.bis < ruhe) {
                    neu.push((w - h.laune(), h.id, a));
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
            // Only a feast costs so much that they have to ask. The rest they fetch as soon as it is there.
            let still = was != Anliegen::Fest;
            if arten.contains(&was) || gefragt.contains(&haushalt) || !still && (self.regie_ruht() || !self.frage_passt(true) || !self.herr_hat_ruhe()) {
                continue;
            }
            let Some(m) = self.leute.iter().find(|m| m.haushalt == haushalt && m.tauglich() && m.rolle == Rolle::Dorf) else { continue };
            let (mensch, name) = (m.id, m.name.clone());
            arten.push(was);
            gefragt.push(haushalt);
            n += 1;
            self.naechste += 1;
            let mal = self.haushalte.iter_mut().find(|h| h.id == haushalt).map_or(0, |h| h.gebeten_um(was));
            let mal = if gross { mal } else { 0 };
            let frist = was.frist(self.hat(Saege)) * TAG as f64;
            self.bitten.push(Bitte {
                id: self.naechste,
                mensch,
                haushalt,
                name: name.clone(),
                was,
                stand: if still { Stand::Versprochen } else { Stand::Offen },
                bis: self.zeit + if still { frist } else { 0. },
                lohn: was.lohn(),
                dank: false,
                trotz: 0.,
                mal,
                besorgt: false,
                seit: self.zeit,
                still,
            });
            if !still {
                let ort = self.beim_herrn();
                self.melde(Was::Bitte(name), ort);
            }
        }
        let zuviel = self.bitten.len().saturating_sub(if gross { 60 } else { 24 });
        self.bitten.drain(..zuviel);
    }
    /// The time runs from the moment the word is given.
    pub(crate) fn versprich(&mut self, id: u32, ja: bool) {
        self.bitten_ohne();
        let jetzt = self.zeit;
        // The boards from the wagon may go elsewhere: only a saw makes the time short.
        let zimmermann = self.hat(Saege);
        if let Some(x) = self.bitten.iter_mut().find(|x| x.id == id && x.stand == Stand::Offen) {
            let frist = x.was.frist(zimmermann);
            (x.stand, x.bis) = (if ja { Stand::Versprochen } else { Stand::Vorbei }, jetzt + frist * TAG as f64);
            let (haushalt, dach) = (x.haushalt, x.was == Anliegen::Dach);
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt && !ja) {
                h.entscheidung(crate::Haushalt::absage);
                self.launen();
            }
            if let Some((_, zelt)) = self.zelteingang(haushalt).filter(|_| ja && dach) {
                self.merke_entschieden(crate::stunde::Tat::Wort, zelt);
            }
        }
    }
    /// Has what was asked for come true?
    pub fn erfuellt(&self, b: &Bitte) -> bool {
        let Some(h) = self.haushalt(b.haushalt) else { return false };
        if self.genug_daheim(b) {
            return true;
        }
        match b.was {
            Anliegen::Dach => h.haus.is_some(),
            Anliegen::Holz => h.kalt() < 0.05,
            Anliegen::Essen => h.hunger() <= 0.,
            // It was not among the last meals when they asked.
            Anliegen::Speise(w) => h.speisen.contains(&w),
            Anliegen::Bier => h.bier > 0.,
            Anliegen::Tuch => h.tuch > 0.,
            Anliegen::Werkzeug => !self.leute.iter().any(|m| m.haushalt == b.haushalt && self.werkt_stumpf(m)),
            Anliegen::Wache => self.bauten.iter().any(|b| b.art == Wachturm && b.fertig() && self.haende(b.id) > 0),
            Anliegen::Weg => !self.im_matsch(h),
            Anliegen::Fest => self.fest > 0.,
        }
    }
    /// The lord has done his part: it lies there, and only the family has not come for it yet.
    fn beschafft(&self, was: Anliegen) -> bool {
        let da = |w: Ware| self.bauten.iter().any(|b| b.lager()[w] > 0 && b.fertig() && (b.art == Marktplatz || self.abgabe(b, w)));
        match was {
            Anliegen::Holz => da(Brennholz) || da(Kohle),
            Anliegen::Essen => Ware::ESSEN.into_iter().any(da),
            Anliegen::Speise(w) => da(w),
            Anliegen::Tuch => da(Tuch),
            Anliegen::Werkzeug => da(Werkzeug),
            Anliegen::Bier => self.bauten.iter().any(|b| b.art == Taverne && b.fertig() && b.lager()[Bier] > 0),
            Anliegen::Fest => self.fest > 0. || self.feier.is_some(),
            Anliegen::Dach => self.leere_haeuser() > 0,
            // These count from the moment they stand.
            Anliegen::Wache | Anliegen::Weg => false,
        }
    }
    pub(crate) fn bitten_hoert(&mut self, e: &Ereignis) {
        if !matches!(e, Ereignis::Gestorben { mensch, .. } if mensch.rolle != Rolle::Dorf) {
            self.bitten_ohne();
        }
    }
    /// Who is dead or gone asks for nothing any more, and nobody lies in bed wishing for a feast.
    fn bitten_ohne(&mut self) {
        let leute = &self.leute;
        let fest = self.beschafft(Anliegen::Fest);
        for b in self.bitten.iter_mut().filter(|b| matches!(b.stand, Stand::Offen | Stand::Versprochen)) {
            let m = leute.iter().find(|m| m.id == b.mensch && m.tot().is_none() && !m.fort);
            let dringend = matches!(b.was, Anliegen::Essen | Anliegen::Holz | Anliegen::Dach);
            if m.is_none_or(|m| m.krank() && !dringend && b.stand == Stand::Offen) || fest && b.was == Anliegen::Fest && b.stand == Stand::Offen {
                b.stand = Stand::Vorbei;
            }
        }
    }
    pub(crate) fn bitten_pruefen(&mut self) {
        self.bitten_ohne();
        for i in 0..self.bitten.len() {
            if self.bitten[i].stand != Stand::Versprochen {
                continue;
            }
            let b = self.bitten[i].clone();
            self.bitten[i].besorgt |= self.beschafft(b.was);
            let gut = self.erfuellt(&b) || self.zeit >= b.bis && self.bitten[i].besorgt;
            if !gut && self.zeit < b.bis {
                continue;
            }
            if b.still && !gut {
                self.bitten[i].stand = Stand::Vorbei;
                continue;
            }
            self.bitten[i].stand = if gut { Stand::Gehalten } else { Stand::Gebrochen };
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == b.haushalt) {
                h.entscheidung(|h| h.wort_gehalten(gut));
            }
            let ort = self.wer(b.mensch).map_or(self.bauten[0].tuer(), |m| m.ort);
            // Whoever brings thalers says thank you when they are there.
            if gut && b.lohn > 0 && self.wer(b.mensch).is_some_and(|m| m.tauglich()) {
                self.bitten[i].dank = true;
                continue;
            }
            self.bitten[i].trotz = self.trotz_bis();
            if !b.still {
                self.melde(if gut { Was::Gehalten(b.name) } else { Was::Gebrochen(b.name) }, ort);
            }
        }
        self.launen();
    }
    /// Whoever wants something waits at the gate of the castle, before that at the fire.
    pub(crate) fn vor_dem_tor(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(i) = self.bitten.iter().filter(|b| b.stand == Stand::Offen).position(|b| b.mensch == m.id) else { return false };
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let ort = self.wartet_am_feuer(2 + i).map_or(b.welt([-1.8 + 1.8 * i as f32, l + 2.6]), |p| p.0);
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
    pub(crate) fn buehnenplatz(&self) -> Option<(Ort, f32)> {
        let b = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig())?;
        let o = b.neben_buehne(self.land.strasse(), 0., 6.8);
        Some((o, (b.ort[0] - o[0]).atan2(b.ort[1] - o[1])))
    }
    /// Stage, barrels and stalls come and go. Nobody walks through them, and nobody is lifted or dropped by the boards.
    pub(crate) fn gestelle_pruefen(&mut self) {
        // Boards carry once the last nail is in and nobody is where they lie, and nobody pulls one out while somebody stands on them.
        let steht = self.feier.iter().flat_map(|f| f.dinge.iter().map(|a| (a, f.baut_ab()))).any(|(a, ab)| a.was == crate::fest::Festding::Buehne && a.fertig() && !ab);
        let platz = self.buehnenplatz();
        if self.buehne.is_none() == steht && self.leute.iter().all(|m| m.drin.is_some() || platz.is_none_or(|b| bretter(b, m.ort) <= 0.)) {
            self.buehne = steht.then_some(self.zeit);
            // Whoever set out before it stood looks for a way around it.
            if let Some((o, _)) = self.buehne() {
                for m in &mut self.leute {
                    let weg: Vec<Ort> = m.pfad().iter().copied().chain([m.ort]).collect();
                    if weg.windows(2).any(|p| crate::ring::zur_strecke(o, p[0], p[1]).0 < 3.2) {
                        m.pfad_verwerfen();
                    }
                }
            }
        }
        let mut neu = vec![];
        let staende = self.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.blick));
        neu.extend(self.festgestelle());
        neu.extend(self.lagergestelle());
        for (p, z) in self.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick)).chain(staende) {
            let w = (z[0] - p[0]).atan2(z[1] - p[1]);
            neu.push(([p[0] + 0.82 * w.sin(), p[1] + 0.82 * w.cos()], w, [2.1, 0.7]));
        }
        // Ox and wagon behind the stall of a trader.
        for m in self.leute.iter().filter(
            |m| matches!(m.rolle, Rolle::Haendler(i) if self.haendler.iter().any(|h| h.id == i && (h.da || m.wagen_steht()) && abstand(h.platz, m.ort) < 1.6 || m.drin.is_some())),
        ) {
            let Some(zug) = m.zug else { continue };
            neu.extend(crate::platz::abgestellt(zug));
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
}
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
