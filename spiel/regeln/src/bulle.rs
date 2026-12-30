//! The breeding bull. A cattle dealer brings him on a rope, he stands on one pasture, the cows of the farms calve, and
//! now and then he goes for a walk through the town until somebody with a rope is quicker.
use crate::kasse::Posten;
use crate::leute::{Fuhre, Haltung, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Art::*, Bau, Mensch, Ort, SCHRITT, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Face of the cattle dealer, beside those of the travelling masters.
pub const KOPF: u8 = 215;
pub const HAENDLER: (&str, Wer) = ("Viehhändler Zupf", Wer::Mann);
pub const NAMEN: [&str; 6] = ["Blümchen", "Herzog", "Schnucki", "Donner", "Kaiser Otto", "Hasi"];
pub const PREIS: i32 = 160;
/// What a dealer pays for a calf that has grown.
pub const KALB: i32 = 20;
/// Days until it has, and how many there are at most.
pub const REIF: u32 = 4;
pub const KAELBER: usize = 3;
/// Bundles of wool in spring on the pasture he has dunged, elsewhere it is five.
pub const WOLLE: u16 = 7;
/// Hours of the working day until he has had enough, with a shepherd beside him. Alone it goes so much faster.
pub const GEDULD: f32 = 48.;
pub const ALLEIN: f32 = 5.;
/// The hours in which he gets bored.
pub const LANGWEILIG: std::ops::Range<u32> = 8..16;
/// From the hand on the rope to the middle of him.
const STRICK: f32 = 3.2;
/// Sights in this town.
const SEHENSWERT: u8 = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lage {
    /// On the rope of this person.
    Strick(u32),
    Weide,
    /// Where he likes.
    Los,
}
/// A beast that the rules lead themselves: where it is, where it looks and how fast it goes.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Gang {
    pub ort: Ort,
    pub blick: f32,
    pub tempo: f32,
    weg: Vec<Ort>,
    /// Seconds until it wants something else.
    noch: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bulle {
    pub name: u8,
    pub weide: u32,
    pub gang: Gang,
    pub lage: Lage,
    /// At one he is off.
    pub unruhe: f32,
    pub faenger: Vec<u32>,
    /// Sights already seen on this walk, the first is always his, and how often he has shaken off the rope.
    halte: u8,
    scheut: u8,
    pub ausfluege: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kalb {
    pub id: u32,
    pub gang: Gang,
    /// The day it was born.
    pub tag: u32,
    /// The dealer who has bought it.
    pub folgt: Option<u32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Vieh {
    pub bulle: Option<Bulle>,
    pub kaelber: Vec<Kalb>,
    pub verdient: i32,
    /// The one who brought him, as long as he is about.
    haendler: Option<u32>,
    naechste: u32,
    traechtig: f32,
}
impl Gang {
    pub(crate) fn neu(ort: Ort, blick: f32) -> Self {
        Self { ort, blick, ..Default::default() }
    }
    /// One tenth of a second along its way, turning on its feet. True when there is nothing left of the way.
    fn schritt(&mut self, v: f32, steht: bool) -> bool {
        self.tempo = 0.;
        let Some(&z) = self.weg.last() else { return true };
        let d = abstand(self.ort, z);
        if d < 0.25 {
            self.weg.pop();
            return self.weg.is_empty();
        }
        let hin = (z[0] - self.ort[0]).atan2(z[1] - self.ort[1]);
        let dreh = crate::rest(hin - self.blick + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI;
        self.blick += dreh.clamp(-1.8 * SCHRITT, 1.8 * SCHRITT);
        if steht {
            return false;
        }
        // Close to a corner it turns on the spot, or it would circle round it.
        self.tempo = v * (1. - 0.75 * dreh.abs()).max(if d < 1. { 0. } else { 0.1 });
        let s = self.tempo * SCHRITT;
        self.ort = [self.ort[0] + s * self.blick.sin(), self.ort[1] + s * self.blick.cos()];
        false
    }
    /// Pulled along on a rope of this length.
    fn gezogen(&mut self, hand: Ort, lang: f32) {
        let d = abstand(self.ort, hand);
        let s = (d - lang).clamp(0., 2.8 * SCHRITT);
        self.tempo = s / SCHRITT;
        if s > 0. {
            let hin = (hand[0] - self.ort[0]).atan2(hand[1] - self.ort[1]);
            self.ort = [self.ort[0] + s * hin.sin(), self.ort[1] + s * hin.cos()];
            let dreh = crate::rest(hin - self.blick + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI;
            self.blick += dreh.clamp(-2.5 * SCHRITT, 2.5 * SCHRITT);
        }
    }
    /// How near something is to a body of this half length. The neck reaches further than the tail.
    fn nah(&self, p: Ort, halb: f32) -> (f32, Ort) {
        let (s, c) = self.blick.sin_cos();
        let l = ((p[0] - self.ort[0]) * s + (p[1] - self.ort[1]) * c).clamp(-halb, halb * 1.7);
        let q = [self.ort[0] + l * s, self.ort[1] + l * c];
        (abstand(p, q), q)
    }
}
fn tu(h: Haltung, sek: f32) -> Tun {
    Tun::Tu(h, sek, Wirkung::Nichts)
}
/// Good spots on a pasture, clear of the shed, the trough and the place where the sheep are shorn.
const GRAS: [Ort; 6] = [[4.3, -4.3], [3.9, 0.2], [0.2, 4.6], [-4.2, 3.9], [-4.4, 0.2], [0.8, -4.6]];

impl Welt {
    /// Spots on this grass that one can walk to. None if the gate leads nowhere.
    fn grasplaetze(&self, b: &Bau) -> Vec<Ort> {
        GRAS.map(|g| b.welt(g)).into_iter().filter(|&o| self.karte.nah_ort(o).is_some_and(|p| abstand(p, o) < 2. && b.drin(p, -0.4))).collect()
    }
    /// The pasture for him: one with a shepherd, near a farm.
    fn bullenweide(&self) -> Option<&Bau> {
        let hof = |b: &Bau| self.bauten.iter().filter(|h| h.art == Bauernhof && h.fertig()).map(|h| abstand(h.ort, b.ort)).fold(f32::MAX, f32::min);
        self.bauten
            .iter()
            .filter(|b| b.art == Weide && b.fertig() && !b.abriss() && self.haende(b.id) > 0 && !self.grasplaetze(b).is_empty())
            .min_by(|a, b| hof(a).total_cmp(&hof(b)))
    }
    /// How many farms have cows for him.
    pub fn kuhhoefe(&self) -> usize {
        self.bauten.iter().filter(|b| b.art == Bauernhof && b.fertig()).count().min(3)
    }
    /// Is there somebody who would bring one? All it takes is a pasture with somebody on it.
    pub(crate) fn bulle_geht(&self) -> bool {
        self.rang_reicht(Rang::Marktflecken)
            && (self.hat(Marktkreuz) || self.baustufe().is_some())
            && self.vieh.bulle.is_none()
            && self.vieh.haendler.is_none()
            && self.jahreszeit() != 3
            && (6. ..16.).contains(&self.stunde())
            && self.bullenweide().is_some()
    }
    pub(crate) fn bulle_kaufen(&mut self) -> bool {
        if !self.bulle_geht() || self.taler < PREIS {
            return false;
        }
        let weide = self.bullenweide().unwrap().id;
        self.viehgeld(-PREIS);
        let (von, (name, wer)) = (self.eingang(), HAENDLER);
        let id = self.mensch(name, wer, 0, Rolle::Fremder, von, KOPF);
        let blick = self.wer(id).map_or(0., |m| m.blick);
        self.vieh.haendler = Some(id);
        let gang = Gang::neu([von[0] - STRICK * blick.sin(), von[1] - STRICK * blick.cos()], blick);
        let name = self.zufall.unter(NAMEN.len()) as u8;
        self.vieh.bulle = Some(Bulle { name, weide, gang, lage: Lage::Strick(id), unruhe: 0.5, faenger: vec![], halte: 0, scheut: 0, ausfluege: 0 });
        true
    }
    /// The one place where beasts cost or bring something.
    fn viehgeld(&mut self, n: i32) {
        self.bucht(if n.abs() == PREIS { Posten::Bauen } else { Posten::Verkauf }, n);
    }
    pub fn ist_viehhaendler(&self, id: u32) -> bool {
        self.vieh.haendler == Some(id)
    }
    /// He is on the rope of this one.
    pub fn am_strick(&self, id: u32) -> bool {
        self.vieh.bulle.as_ref().is_some_and(|b| b.lage == Lage::Strick(id))
    }
    fn vieh_faengt(&self, id: u32) -> bool {
        self.vieh.bulle.as_ref().is_some_and(|b| b.lage == Lage::Los && b.faenger.contains(&id))
    }
    /// Where on the pasture he is let go: just inside, seen from where one comes.
    fn anbinden(&self, von: Ort) -> Option<Ort> {
        let b = self.bau(self.vieh.bulle.as_ref()?.weide).filter(|b| b.fertig() && !b.abriss())?;
        self.grasplaetze(b).into_iter().min_by(|a, c| abstand(*a, von).total_cmp(&abstand(*c, von)))
    }
    pub(crate) fn viehhaendler_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        if !self.ist_viehhaendler(m.id) {
            return None;
        }
        let fort = [Tun::Geh(self.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)];
        if !self.am_strick(m.id) {
            return Some(VecDeque::from(fort));
        }
        let Some(ort) = self.anbinden(m.ort) else {
            // The pasture is gone. So is he, and the thalers come back.
            self.viehgeld(PREIS);
            self.vieh.bulle = self.vieh.bulle.take().filter(|b| b.lage != Lage::Strick(m.id));
            return Some(VecDeque::from(fort));
        };
        let mitte = self.vieh.bulle.as_ref().and_then(|b| self.bau(b.weide)).map_or(ort, |b| b.ort);
        Some(VecDeque::from([Tun::Geh(ort), Tun::Schau(mitte), Tun::Tu(Haltung::Zeigen, 3., Wirkung::Vieh(0)), tu(Haltung::Verbeugen, 2.4)]))
    }
    /// Two of the village are after him, or one has him on the rope.
    pub(crate) fn fang_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.am_strick(m.id) {
            let Some(ort) = self.anbinden(m.ort) else {
                p.push_back(Tun::Tu(Haltung::Stehen, 1., Wirkung::Vieh(0)));
                return true;
            };
            p.extend([Tun::Geh(ort), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Vieh(0)), tu(Haltung::Strecken, 3.7)]);
            return true;
        }
        if !self.vieh_faengt(m.id) {
            return false;
        }
        let g = &self.vieh.bulle.as_ref().unwrap().gang;
        let (d, da) = (abstand(m.ort, g.ort), g.ort);
        // As long as he trots nobody throws, he would only pull them along.
        if d < 3.6 {
            p.extend([Tun::Schau(da), if g.weg.is_empty() || g.tempo < 0.05 { Tun::Tu(Haltung::Winken, 1.2, Wirkung::Vieh(1)) } else { tu(Haltung::Stehen, 0.6) }]);
            return true;
        }
        // To where he is going, not to where he was, and up to his shoulder.
        let ziel = g.weg.first().copied().unwrap_or(da);
        let u = [m.ort[0] - ziel[0], m.ort[1] - ziel[1]];
        let l = u[0].hypot(u[1]).max(0.1);
        let vor = [ziel[0] + u[0] / l * 2.6, ziel[1] + u[1] / l * 2.6];
        let vor = self.karte.nah_ort(vor).unwrap_or(ziel);
        if abstand(vor, m.ort) < 0.8 {
            p.extend([Tun::Schau(da), tu(Haltung::Winken, 1.5)]);
        } else if l > 5. {
            p.push_back(Tun::Renn(vor));
        } else {
            p.push_back(Tun::Geh(vor));
        }
        true
    }
    /// 0 off the rope, 1 the rope is thrown.
    pub(crate) fn vieh_wirkt(&mut self, m: &Mensch, was: u8) {
        let hirte = m.arbeit.is_some() && m.arbeit == self.vieh.bulle.as_ref().map(|b| b.weide);
        let wurf = self.zufall.unter(2) as u8;
        let daheim = self.vieh.bulle.as_ref().is_some_and(|b| self.bau(b.weide).is_some_and(|w| w.drin(b.gang.ort, 0.)));
        let Some(b) = &mut self.vieh.bulle else { return };
        let (name, ort) = (b.name, b.gang.ort);
        if was == 0 && b.lage == Lage::Strick(m.id) {
            b.lage = Lage::Weide;
            b.gang.weg.clear();
            b.gang.noch = 3.;
            b.faenger.clear();
            self.melde(Was::Vieh(name, if self.ist_viehhaendler(m.id) { 0 } else { 2 }), ort);
        } else if was == 1 && b.lage == Lage::Los && abstand(m.ort, ort) < 4.4 {
            if daheim || b.halte < if hirte { 2 } else { 2 + wurf } {
                // He looks at the rope, and then he is somewhere else.
                b.scheut += 1;
                b.gang.noch = 0.;
                b.gang.weg.clear();
            } else {
                b.lage = Lage::Strick(m.id);
                b.faenger = vec![m.id];
                b.gang.weg.clear();
            }
        }
    }
    pub(crate) fn vieh_stunde(&mut self, h: u32) {
        let (tag, winter, alarm) = (self.tag(), self.jahreszeit() == 3, self.alarm());
        if self.vieh.haendler.is_some_and(|id| self.wer(id).is_none()) {
            self.vieh.haendler = None;
        }
        let Some(b) = &self.vieh.bulle else { return self.kaelber_verkaufen(h) };
        let (weide, lage) = (b.weide, b.lage);
        let hirte = self.haende(weide) > 0;
        if lage == Lage::Weide {
            if self.bau(weide).is_none_or(|b| b.abriss()) {
                // Nobody has asked him before pulling the fence down.
                self.ausbruch();
            } else if LANGWEILIG.contains(&h) && !winter && !alarm {
                let b = self.vieh.bulle.as_mut().unwrap();
                b.unruhe += if hirte { 1. } else { ALLEIN } / GEDULD;
                if b.unruhe >= 1. {
                    self.ausbruch();
                }
            }
        }
        if h == 7 && lage == Lage::Weide && !winter && self.vieh.kaelber.len() < KAELBER {
            self.vieh.traechtig += self.kuhhoefe() as f32 / REIF as f32;
            let hoefe: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Bauernhof && b.fertig()).map(|b| b.tuer()).collect();
            if self.vieh.traechtig >= 1. && !hoefe.is_empty() {
                self.vieh.traechtig -= 1.;
                let ort = hoefe[self.zufall.unter(hoefe.len())];
                self.vieh.naechste += 1;
                let mut gang = Gang::neu(ort, 0.);
                gang.weg = self.anbinden(ort).map(|z| self.tierweg(ort, z)).unwrap_or_default();
                self.vieh.kaelber.push(Kalb { id: self.vieh.naechste, gang, tag, folgt: None });
                self.melde(Was::Vieh(self.vieh.bulle.as_ref().unwrap().name, 3), ort);
            }
        }
        self.kaelber_verkaufen(h);
    }
    fn ausbruch(&mut self) {
        let Some(b) = &mut self.vieh.bulle else { return };
        (b.lage, b.unruhe, b.halte, b.scheut) = (Lage::Los, 0., 0, 0);
        b.gang.weg.clear();
        b.gang.noch = 0.;
        b.ausfluege += 1;
        let (name, ort) = (b.name, b.gang.ort);
        self.melde(Was::Vieh(name, 1), ort);
    }
    /// In the afternoon of a market day the dealers look over the fence.
    fn kaelber_verkaufen(&mut self, h: u32) {
        if h != 14 {
            return;
        }
        let tag = self.tag();
        let stand = self.haendler.iter().find(|h| h.da).map(|h| h.id);
        let Some(wer) = stand.and_then(|id| self.leute.iter().find(|m| m.rolle == Rolle::Haendler(id))).map(|m| m.id) else { return };
        let mut n = 0;
        for k in self.vieh.kaelber.iter_mut().filter(|k| k.folgt.is_none() && tag >= k.tag + REIF).take(2) {
            (k.folgt, k.gang.noch) = (Some(wer), 0.);
            k.gang.weg.clear();
            n += 1;
        }
        if n > 0 {
            self.viehgeld(n * KALB);
            self.vieh.verdient += n * KALB;
            let ort = self.wer(wer).map_or([0.; 2], |m| m.ort);
            self.melde(Was::Vieh(n as u8, 4), ort);
        }
    }
    /// A way for hoofs, the last step first.
    fn tierweg(&self, von: Ort, nach: Ort) -> Vec<Ort> {
        self.karte.suche(von, nach).unwrap_or_default().into_iter().rev().collect()
    }
    /// What he wants to see today. None when he has seen it all.
    fn sehenswert(&mut self, halte: u8, ort: Ort) -> Option<Ort> {
        let los = self.zufall.unter(3);
        let nah = |art, k: usize| {
            let mut v: Vec<&Bau> = self.bauten.iter().filter(|b| b.art == art && b.fertig()).collect();
            v.sort_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort)));
            v.get(k).or(v.first()).map(|b| (b.ort, b.tuer()))
        };
        let ziel = match halte {
            0 => nah(Acker, 0).map(|a| a.0),
            1 => nah(Brunnenhaus, 0).map(|a| a.1).or(nah(Marktplatz, 0).map(|a| a.0)),
            2 | 4 | 6 => nah(Wohnhaus, los).map(|a| a.1),
            3 => nah(Marktplatz, 0).map(|a| a.0),
            5 => Some(self.bauten[0].tuer()),
            _ => None,
        }?;
        self.karte.nah_ort(ziel)
    }
    pub(crate) fn vieh_schritt(&mut self) {
        if let Some(mut b) = self.vieh.bulle.take() {
            self.bulle_schritt(&mut b);
            self.vieh.bulle = Some(b);
        }
        for i in 0..self.vieh.kaelber.len() {
            let mut k = self.vieh.kaelber[i].clone();
            if !self.kalb_schritt(&mut k, i) {
                k.tag = u32::MAX;
            }
            self.vieh.kaelber[i] = k;
        }
        self.vieh.kaelber.retain(|k| k.tag != u32::MAX);
    }
    /// One that has come from elsewhere on the rope of this person. It is grown, a dealer takes it as soon as he comes by.
    pub(crate) fn tier_am_strick(&mut self, ort: Ort, wer: u32) -> u32 {
        self.vieh.naechste += 1;
        let (id, tag) = (self.vieh.naechste, self.tag().saturating_sub(REIF));
        self.vieh.kaelber.push(Kalb { id, gang: Gang::neu(ort, 0.), tag, folgt: Some(wer) });
        id
    }
    /// Somebody before his nose, or so close that he makes room.
    fn am_tier(&self, g: &mut Gang, halb: f32, breit: f32, frei: impl Fn(Ort) -> bool) -> bool {
        let mut vorn = false;
        let da = g.ort;
        for m in self.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && (m.ort[0] - da[0]).abs() < 2.5 && (m.ort[1] - da[1]).abs() < 2.5) {
            let nase = [g.ort[0] + (halb * 1.7 + 0.5) * g.blick.sin(), g.ort[1] + (halb * 1.7 + 0.5) * g.blick.cos()];
            vorn |= abstand(m.ort, nase) < 0.8;
            let (d, q) = g.nah(m.ort, halb);
            if d < breit {
                let hin = if d > 0.03 { [(q[0] - m.ort[0]) / d, (q[1] - m.ort[1]) / d] } else { [g.blick.cos(), -g.blick.sin()] };
                let p = [g.ort[0] + hin[0] * 0.9 * SCHRITT, g.ort[1] + hin[1] * 0.9 * SCHRITT];
                if frei(p) {
                    g.ort = p;
                }
            }
        }
        vorn
    }
    /// A calf does not stand in another one, nor in the bull: it steps aside and stays there.
    fn weicht(&self, g: &mut Gang, n: usize, frei: impl Fn(Ort) -> bool) {
        let kaelber = self.vieh.kaelber.iter().enumerate().filter(|k| k.0 != n).map(|k| (&k.1.gang, 0.4, 0.8));
        let bulle = self.vieh.bulle.iter().map(|b| (&b.gang, 0.8, 1.));
        for (a, halb, breit) in kaelber.chain(bulle) {
            // From my own middle line: the head counts as well.
            let (_, von) = g.nah(a.ort, 0.4);
            let (d, q) = a.nah(von, halb);
            if d < breit {
                let hin = if d > 0.03 { [(von[0] - q[0]) / d, (von[1] - q[1]) / d] } else { [(n as f32 * 2.4).sin(), (n as f32 * 2.4).cos()] };
                let p = [g.ort[0] + hin[0] * 0.5 * SCHRITT, g.ort[1] + hin[1] * 0.5 * SCHRITT];
                if frei(p) {
                    g.ort = p;
                    g.weg.clear();
                }
            }
        }
    }
    fn bulle_schritt(&mut self, b: &mut Bulle) {
        let g = &mut b.gang;
        g.noch -= SCHRITT;
        match b.lage {
            Lage::Strick(id) => {
                let hand = self.wer(id).filter(|m| m.tot().is_none() && !m.fort && m.drin.is_none()).map(|m| m.ort);
                match hand {
                    Some(o) => g.gezogen(o, STRICK),
                    None => (b.lage, b.halte) = (Lage::Los, 0),
                }
            }
            Lage::Weide => {
                let Some(w) = self.bau(b.weide).cloned() else { return };
                let vorn = self.am_tier(g, 0.8, 0.75, |p| w.drin(p, -1.)) && g.noch > 0.;
                // In the dark he lies where he is.
                if g.schritt(0.75, vorn) && g.noch <= 0. && !self.nacht() {
                    g.noch = self.zufall.zwischen(14., 40.);
                    let o = w.welt(GRAS[self.zufall.unter(GRAS.len())]);
                    // Straight over the grass, but not through the shed.
                    g.weg = if w.drin(g.ort, 0.) { vec![o] } else { self.tierweg(g.ort, o) };
                }
            }
            Lage::Los => {
                // Whoever stands in his way for long is pushed aside.
                let vorn = self.am_tier(g, 0.8, 0.75, |p| self.karte.frei(p)) && g.noch > 8.;
                let da = g.schritt(if b.scheut > 0 { 1.9 } else { 1.5 }, vorn && b.scheut == 0);
                let h = self.stunde();
                if da && g.noch <= 0. {
                    let mut ziel = None;
                    while ziel.is_none() && b.halte < SEHENSWERT && (7. ..19.5).contains(&h) {
                        ziel = self.sehenswert(b.halte, g.ort);
                        b.halte += 1;
                    }
                    match ziel.or_else(|| self.bau(b.weide).map(|w| w.welt(GRAS[1]))) {
                        Some(z) => {
                            g.weg = self.tierweg(g.ort, z);
                            // Where no way leads he does not want to go either.
                            g.noch = if g.weg.is_empty() { 0. } else { 16. };
                        }
                        // No pasture and nothing left to see.
                        None => g.noch = 30.,
                    }
                } else if !g.weg.is_empty() && !vorn && g.tempo > 0. {
                    // The time there counts from when he has arrived.
                    g.noch = 16.;
                } else if g.noch > 15.8 {
                    let ort = g.ort;
                    if let Some(a) = self.bauten.iter_mut().find(|a| a.art == Acker && a.drin(ort, 0.5) && a.wuchs > 0.15) {
                        a.wuchs -= 0.08;
                    }
                }
                // In the evening he is hungry, and at home there is hay.
                if (b.halte >= SEHENSWERT || h >= 19.5) && self.bau(b.weide).is_some_and(|w| w.fertig() && w.drin(g.ort, -1.)) && g.weg.is_empty() {
                    b.lage = Lage::Weide;
                    b.faenger.clear();
                }
                if self.takt % 10 == 0 {
                    self.faenger_suchen(b);
                }
            }
        }
    }
    /// The shepherd first, and whoever is near and has his hands free.
    fn faenger_suchen(&mut self, b: &mut Bulle) {
        let taugt = |m: &Mensch| m.rolle == Rolle::Dorf && m.wer != Wer::Kind && !m.krank() && m.wund() == 0 && m.tot().is_none() && m.drin.is_none() && !m.fort && !m.buendel;
        b.faenger.retain(|id| self.wer(*id).is_some_and(taugt));
        if b.faenger.len() >= 2 || !self.arbeitszeit() || self.alarm() {
            return;
        }
        let frei = |m: &&Mensch| {
            taugt(m)
                && m.traegt().is_none()
                && m.festlast().is_none()
                && m.fuhre == Fuhre::Hand
                && m.posten.is_none()
                && m.hoch == 0.
                && m.gegner.is_none()
                && !Self::oben(m)
                && !self.ist_wache(m)
                && !b.faenger.contains(&m.id)
        };
        let ort = b.gang.ort;
        let eifer = |m: &Mensch| {
            abstand(m.ort, ort)
                + if m.arbeit == Some(b.weide) {
                    -200.
                } else if m.arbeit.is_some() {
                    25.
                } else {
                    0.
                }
        };
        let Some(id) = self.leute.iter().filter(frei).min_by(|x, y| eifer(x).total_cmp(&eifer(y))).map(|m| m.id) else { return };
        b.faenger.push(id);
        if let Some(i) = self.leute.iter().position(|m| m.id == id) {
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            self.leute[i] = m;
        }
    }
    /// False when it has left the valley.
    fn kalb_schritt(&mut self, k: &mut Kalb, n: usize) -> bool {
        let g = &mut k.gang;
        g.noch -= SCHRITT;
        if let Some(id) = k.folgt {
            let Some(m) = self.wer(id) else { return false };
            // Behind the wagon if there is one.
            let z = m.zug.map_or(m.ort, |z| z[1]);
            let (d, tempo) = (abstand(g.ort, z), if m.drin.is_some() { 0. } else { m.tempo });
            let nah = 3.6 + n as f32 * 1.1;
            if d < nah {
                g.weg.clear();
            } else if g.weg.is_empty() || g.noch <= 0. && tempo > 0. {
                g.noch = 2.;
                g.weg = self.tierweg(g.ort, z);
            }
            g.schritt(if d > nah + 2. { 1.7 } else { 1.1 }, false);
            return true;
        }
        // Without a bull any pasture will do.
        let weide = self.vieh.bulle.as_ref().and_then(|b| self.bau(b.weide)).or_else(|| self.bauten.iter().find(|b| b.art == Weide && b.fertig()));
        let Some(w) = weide.filter(|w| w.fertig()).cloned() else {
            g.tempo = 0.;
            return true;
        };
        let drin = w.drin(g.ort, 0.);
        let vorn = self.am_tier(g, 0.4, 0.5, |p| if drin { w.drin(p, -0.8) } else { self.karte.frei(p) }) && (!drin || g.noch > 0.);
        let da = g.schritt(if drin { 0.7 } else { 1.2 }, vorn);
        if drin {
            self.weicht(g, n, |p| w.drin(p, -0.8));
        }
        if da && g.noch <= 0. && !(drin && self.nacht()) {
            g.noch = self.zufall.zwischen(8., 24.);
            // The one with the horns is the most interesting thing in the world.
            let o = self.vieh.bulle.as_ref().filter(|b| b.lage == Lage::Weide && self.zufall.zahl() < 0.6).map(|b| b.gang.nah(g.ort, 0.8).1);
            let o = match o {
                Some(q) => {
                    let (d, r) = (abstand(q, g.ort).max(0.1), 1.5);
                    [q[0] + (g.ort[0] - q[0]) / d * r, q[1] + (g.ort[1] - q[1]) / d * r]
                }
                None => w.welt(GRAS[self.zufall.unter(GRAS.len())]),
            };
            if w.drin(o, -0.8) || !drin {
                g.weg = if drin { vec![o] } else { self.tierweg(g.ort, o) };
            }
        }
        true
    }
}
