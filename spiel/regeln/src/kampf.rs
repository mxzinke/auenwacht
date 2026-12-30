//! Robbers, guards and the few minutes in which they meet.
use crate::bauen::Art::*;
use crate::herrschaft::rotte::{Auftrag, Stand};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{Stelle, Tod, Was};
use crate::{Ort, Ware::*, Welt, abstand, bauen};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// So far from the click a guard still finds a dry spot to stand on.
const UMWEG: i32 = 24;
/// Nights they stay away after a raid.
pub const ATEMPAUSE: u32 = 3;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Bande {
    pub id: u32,
    pub start: Ort,
    pub koepfe: u16,
    /// A camp stays where it is and defends itself.
    pub lager: Option<usize>,
    pub flieht: bool,
    /// One who comes alone and hopes that nobody looks.
    #[serde(default)]
    pub dieb: bool,
    /// The dogs have already barked at him.
    #[serde(default)]
    pub gehoert: bool,
    /// Workplaces frightened by this raid, even after the band moves on.
    #[serde(default)]
    pub gestoert: Vec<u32>,
    /// The gate they have picked, and the piece of wall their ladder leans on.
    #[serde(default)]
    pub tor: Option<u32>,
    #[serde(default)]
    pub leiter: Option<u32>,
    /// Belongs to a bigger band and has no trunk: these climb.
    #[serde(default)]
    pub zweite: bool,
    /// The gate they are heading for, known as soon as the horn blows.
    #[serde(default)]
    pub ziel: Option<u32>,
    /// Guards who have heard the horn.
    #[serde(default)]
    pub gerufen: Vec<u32>,
    /// Where ram and ladder are, and how they lie.
    #[serde(default)]
    pub geraet: [Option<(Ort, f32)>; 2],
    /// Who has which corner of the ram, how far it is lifted, and the way it still has to go, the next point last.
    #[serde(default)]
    pub rammer: [u32; 4],
    #[serde(default)]
    pub rammhub: f32,
    #[serde(default)]
    pub rammweg: Vec<Ort>,
    /// Somebody has stood up to them.
    #[serde(default)]
    pub gegenwehr: bool,
    /// Loads they have behind the bushes already.
    #[serde(default)]
    pub beute: u16,
    /// Thalers out of the chest of the lord, and who has them in his belt. Below zero: nobody goes there again.
    #[serde(default)]
    pub truhe: i32,
    #[serde(default)]
    pub traeger: u32,
    /// When the dogs heard him first, and how often he has hidden.
    #[serde(default)]
    pub seit: f64,
    #[serde(default)]
    pub verstecke: u8,
    /// Somebody has the thief by the collar.
    #[serde(default)]
    pub gefasst: bool,
    /// Sits at its fire with the loot, so many of them, until the evening.
    #[serde(default)]
    pub rast: bool,
    #[serde(default)]
    pub rastende: u16,
    /// What lies there, and what we had before they came.
    #[serde(default)]
    pub hort: crate::Vorrat,
    /// Where they have put it down, heap by heap.
    #[serde(default)]
    pub haufen: Vec<(crate::Ware, Ort, u16)>,
    #[serde(default)]
    pub vorher: crate::Vorrat,
    /// The village knows where they are; it is after them, waits here for the last one, goes in; they have had enough.
    #[serde(default)]
    pub gemeldet: bool,
    #[serde(default)]
    pub verfolgt: bool,
    #[serde(default)]
    pub treff: Ort,
    #[serde(default)]
    pub angriff: bool,
    #[serde(default)]
    pub verjagt: bool,
    /// They have seen somebody with a fork and thought better of it.
    #[serde(default)]
    pub umgekehrt: bool,
    /// The lord lets them go.
    #[serde(default)]
    pub entlassen: bool,
    /// Has settled in the wood for good, see vergehen.rs.
    #[serde(default)]
    pub bleibt: bool,
    /// What they have set fire to.
    #[serde(default)]
    pub brand: Vec<u32>,
    /// Who runs at which of them with bare hands, and how many have a sore head from that.
    #[serde(default)]
    pub held: Option<(u32, u32)>,
    #[serde(default)]
    pub beulen: u16,
    /// Seconds they still stand together and shout, where, and that they have done so once.
    #[serde(default)]
    pub atem: f32,
    #[serde(default)]
    pub sammelplatz: Ort,
    #[serde(default)]
    pub gesammelt: bool,
    /// So much of the hoard is on somebody's back.
    #[serde(default)]
    pub geholt: u16,
    /// Sent by a lord; still in their camp before the gate, for everybody to see.
    #[serde(default)]
    pub herr: Option<crate::herren::Herr>,
    #[serde(default)]
    pub wartet: bool,
    /// The people of this lordship. They do not mind being seen.
    #[serde(default)]
    pub land: Option<u8>,
    /// The horn has blown for them, and it has been told that they went home with nothing.
    #[serde(default = "ja")]
    pub verkuendet: bool,
    #[serde(default)]
    pub abgezogen: bool,
}
/// In villages from before nobody blows the horn a second time.
fn ja() -> bool {
    true
}
impl Bande {
    /// Whoever means to stay has brought a roof.
    pub fn zelte(&self) -> u8 {
        if self.lager.is_some() || self.herr.is_some() { (1 + self.koepfe as u8 / 2).min(3) } else { 0 }
    }
    /// Whether this place is in one of the tents of its camp, or just before the opening.
    pub fn im_zelt(&self, o: Ort) -> bool {
        let [x, y] = [o[0] - self.start[0], o[1] - self.start[1]];
        self.lager.is_some()
            && ZELTE.iter().take(self.zelte() as usize).any(|w| {
                let (s, c) = w.sin_cos();
                (x * c - y * s).abs() < 1.1 && (-1.9..1.4).contains(&(x * s + y * c - ZELTKREIS))
            })
    }
}
/// Two logs at the fire of a camp: the way they lie from it, and how far.
const STAEMME: [f32; 2] = [0.6, 2.7];
pub const STAMMKREIS: f32 = 2.1;
/// Where one stands who stirs the pot over it.
const TOPF: f32 = 1.;
/// The stakes stand outside of everything a camp walks to (6.8 m).
const PFAHLKREIS: f32 = 9.;
const PFAHLKREIS_SCHRITT: f32 = 0.225;
/// Where the tents of a camp stand, and how far from the fire.
pub const ZELTE: [f32; 3] = [1.6, 3.7, 5.7];
pub const ZELTKREIS: f32 = 5.1;
/// The loot of a camp under its blue cloth: the way it lies from the fire, and how far.
pub const BEUTEPLATZ: (f32, f32) = (4.7, 4.4);
/// An arrow on its way, or stuck in the ground or in somebody for a while.
#[derive(Clone, Serialize, Deserialize)]
pub struct Pfeil {
    pub von: Ort,
    pub nach: Ort,
    pub ziel: u32,
    pub seit: f32,
    pub flug: f32,
    pub sitzt: bool,
    /// Metres above the ground from which it was shot.
    #[serde(default)]
    pub hoch: f32,
    /// It has gone into somebody, from here as seen by his chest. Once he has pulled it out, it lies at his feet.
    #[serde(default)]
    pub im: Option<f32>,
}
/// So long arrows lie about, and so many of them.
const LIEGEZEIT: f32 = 240.;
pub const PFEILE: usize = 96;
/// How much worse one hits somebody on a wall from below.
const DECKUNG: f32 = 0.38;
/// Seconds from drawing the bow until the string is let go.
pub const LOSLASSEN: f32 = 1.5;
/// Seconds from the start of a blow until it lands; the picture swings in time.
pub const TREFFER: f32 = 6. * crate::SCHRITT;
/// Map the contact mark of the clip to a whole simulation step.
pub fn schlagzeit(seit: f32, anteil: f32, kontakt: f32) -> f32 {
    let t = seit + anteil * crate::SCHRITT;
    if t < TREFFER { t * kontakt / TREFFER } else { kontakt + (t - TREFFER) * (HIEB - kontakt) / (HIEB - TREFFER) }
}
pub const HIEB: f32 = 1.5;
/// From here on the next blow of a quick exchange may follow.
const RASCH: f32 = 10. * crate::SCHRITT;
/// What a good blow costs somebody without mail.
pub(crate) const SCHNEID: f32 = 0.27;
/// Between the two of a pair: here the blades reach body and shield.
const ABSTAND: f32 = 1.35;
/// From one pair to everybody else: an arm's length.
const LUFT: f32 = 1.3;
/// Whose turn it is not.
const WARTET: f32 = -9.;

/// How close the straight way from `a` to `b` comes to `o`.
pub(crate) fn zum_weg(a: Ort, b: Ort, o: Ort) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((o[0] - a[0]) * d[0] + (o[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(0.01)).clamp(0., 1.);
    abstand([a[0] + d[0] * t, a[1] + d[1] * t], o)
}

impl Welt {
    pub(crate) fn feinde(&self) -> impl Iterator<Item = &Mensch> {
        self.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(b) if !self.dieb(b)) && m.tot().is_none() || self.feindlicher_nachbar(m))
    }
    /// Full stores and dark ways draw robbers.
    pub fn verlockung(&self) -> f32 {
        let wert: i32 = [Salzfisch, Bier, Wolle, Eisen, Werkzeug, Waffen, Tuch, Wein, Brot].iter().map(|&w| self.bestand(w) as i32 * w.wert()).sum();
        wert as f32 + self.taler as f32 * 1.5
    }
    /// Weapons the towers want and nobody has made yet. The racks are already included in the stock.
    pub fn waffen_fehlen(&self) -> u32 {
        let soll: u32 = self.bauten.iter().filter(|b| b.art == Wachturm).map(|b| self.gestell_soll(b) as u32).sum();
        soll.saturating_sub(self.bestand(Waffen))
    }
    pub(crate) fn gefahr_stunde(&mut self) {
        let fehlt = self.waffen_fehlen() > 0;
        let eilig = fehlt && self.bestand(Werkzeug) >= 2;
        for b in self.bauten.iter_mut().filter(|b| b.art == Schmiede) {
            b.eilig = eilig;
        }
        // Camps in land that is not ours.
        for g in 0..self.land.gebiete.len() {
            let Some(ort) = self.land.gebiete[g].lager else { continue };
            if self.rang >= crate::wunsch::Rang::Dorf && !self.banden.iter().any(|b| b.lager == Some(g)) {
                self.bande(ort, 5, Some(g));
            }
            // A camp left alone grows, by one in a night.
            let (soll, stunde) = ((5 + self.tag() / 14).min(9) as usize, self.stunde() as u32);
            if stunde == 3
                && let Some((id, start)) = self.banden.iter().find(|b| b.lager == Some(g)).map(|b| (b.id, b.start))
                && self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id)).count() < soll
                && !self.leute.iter().any(|m| m.rolle == Rolle::Raeuber(id) && m.gegner.is_some())
            {
                let gesicht = 100 + self.zufall.unter(16) as u8;
                self.mensch("Räuber", Wer::Mann, 0, Rolle::Raeuber(id), [start[0], start[1] + 2.2], gesicht);
                self.banden.iter_mut().filter(|b| b.id == id).for_each(|b| b.koepfe += 1);
            }
        }
    }
    /// Whether a band sets out tonight, and how many.
    pub(crate) fn ueberfall_heute(&mut self, wachen: f32) -> Option<u16> {
        // One trouble at a time. Robbers do not like to be seen near a lord's people either.
        if self.fehde().is_some() || self.herr_kommt() {
            return None;
        }
        let winter = self.land.wesen.raeuber_ab_winter;
        if self.tag() < crate::kalender::im_jahre(winter.saturating_sub(1), crate::kalender::WINTER) || self.rang < crate::wunsch::Rang::Dorf {
            return None;
        }
        // Friends of those from the camp.
        if self.geschichte.rache == self.tag() && self.tag() > 0 {
            return Some(6);
        }
        let ruhe = self.tag().saturating_sub(self.geschichte.letzter_ueberfall.max(6));
        let v = self.verlockung();
        // Where nobody stands up to them they soon come back, and bring others.
        let wehrlos = self.geschichte.wehrlos.min(3) as f32;
        let gefahr = self.schutz(false) * (v / 400.).min(0.8) * (1. + 0.4 * wehrlos) * (ruhe as f32 / 8.).min(1.) / (1. + wachen * 0.15 + 0.2 * self.bauten[0].stufe as f32);
        (ruhe >= ATEMPAUSE && self.zufall.zahl() < gefahr)
            .then(|| (2. + v / 160. + 2. * wehrlos).min(3.5 + self.tag() as f32 / 14. + 1.5 * wehrlos).min(10.) as u16)
            .map(|n| n.saturating_sub(self.beschuetzt()).max(2))
    }
    /// Robbers at a chosen place, for trying out a fight.
    pub fn ueberfall(&mut self, ort: Ort, n: u16) {
        self.bande(ort, n, None);
    }
    /// Those who come quietly from the other side, with nothing but a ladder.
    pub fn zweite_bande(&mut self, ort: Ort, n: u16) {
        self.bande(ort, n, None);
        self.banden.last_mut().unwrap().zweite = true;
    }
    pub(crate) fn bande(&mut self, start: Ort, n: u16, lager: Option<usize>) {
        self.naechste += 1;
        let id = self.naechste;
        let mut vorher = crate::Vorrat::default();
        for w in crate::Ware::ALLE {
            vorher[w] = self.bestand(w).min(u16::MAX as u32) as u16;
        }
        self.banden.push(Bande { id, start, koepfe: n, lager, vorher, ..Bande::default() });
        if lager.is_some() {
            self.lagerboden(start);
        }
        self.hof_geaendert();
        for k in 0..n {
            let w = k as f32 * 2.4;
            let r = 1. + k as f32 * 0.35;
            let gesicht = 100 + self.zufall.unter(16) as u8;
            self.mensch("Räuber", Wer::Mann, 0, Rolle::Raeuber(id), [start[0] + r * w.sin(), start[1] + r * w.cos()], gesicht);
            // The band sets off one at a time, one path search per tick.
            if lager.is_none() && k > 0 {
                self.leute.last_mut().unwrap().plan.push_back(Tun::Tu(Haltung::Stehen, k as f32 * crate::SCHRITT, Wirkung::Nichts));
            }
        }
    }
    /// Which way from the fire the logs lie to sit on: turned until neither ends in the rock or a tree.
    pub fn lagerstaemme(&self, feuer: Ort) -> [f32; 2] {
        let baeume: Vec<Ort> = self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && crate::platz::nah(b.ort, feuer, STAMMKREIS + 2.5)).map(|b| b.ort).collect();
        let frei = |w: f32| {
            let (s, c) = w.sin_cos();
            [-1.3f32, -0.65, 0., 0.65, 1.3].iter().all(|&q| {
                [STAMMKREIS - 0.6, STAMMKREIS + 0.6].iter().all(|r| {
                    let p = [feuer[0] + r * s + q * c, feuer[1] + r * c - q * s];
                    !self.land.ist_fels(p) && !baeume.iter().any(|&b| abstand(b, p) < 0.5)
                })
            })
        };
        let w = (0..24).map(|k| ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.26 } else { -0.26 }).find(|d| STAEMME.iter().all(|w| frei(w + d))).unwrap_or(0.);
        STAEMME.map(|x| x + w)
    }
    /// Stakes in half a ring on the side towards the village, wider than anybody of the camp walks, with a gap for the way in.
    /// Each with the direction it points.
    pub fn pfahlring(&self, lager: Ort) -> Vec<(Ort, f32)> {
        let hin = (-lager[0]).atan2(-lager[1]);
        (-6..=6)
            .filter(|k: &i32| k.abs() > 1)
            .map(|k| hin + k as f32 * PFAHLKREIS_SCHRITT)
            .map(|w| ([lager[0] + PFAHLKREIS * w.sin(), lager[1] + PFAHLKREIS * w.cos()], w))
            .filter(|&(o, w)| {
                let (s, c) = w.sin_cos();
                [-0.9f32, 0., 0.9].iter().all(|q| self.pfahlgrund([o[0] + q * c, o[1] - q * s], 0.7))
            })
            .collect()
    }
    /// Beside the gap in the ring, where the watch has its fire: clear of trunks and of the tents.
    pub fn pfahltor(&self, lager: Ort) -> (Ort, f32) {
        let hin = (-lager[0]).atan2(-lager[1]);
        let ort = |k: f32, r: f32| [lager[0] + r * (hin + k * PFAHLKREIS_SCHRITT).sin(), lager[1] + r * (hin + k * PFAHLKREIS_SCHRITT).cos()];
        // Nobody lights a basket behind a bush: from outside there would only be a glow in the grass.
        let offen = |o: Ort| self.land.buesche.iter().all(|b| abstand(b.0, o) > b.1 + 1.1);
        let gut: Vec<Ort> = [1.3, -1.3, 1.8, -1.8, 2.4, -2.4, 3., -3.]
            .into_iter()
            .flat_map(|k| [1.2, 2.].map(|r| ort(k, PFAHLKREIS - r)))
            .filter(|&o| self.pfahlgrund(o, 1.3) && ZELTE.iter().all(|w| abstand(o, [lager[0] + ZELTKREIS * w.sin(), lager[1] + ZELTKREIS * w.cos()]) > 3.4))
            .collect();
        let o = gut.iter().find(|&&o| offen(o)).or(gut.first()).copied();
        (o.unwrap_or(ort(1.3, PFAHLKREIS - 1.2)), hin)
    }
    /// Firm ground without a road, a house or a trunk this near.
    fn pfahlgrund(&self, p: Ort, luft: f32) -> bool {
        let l = &self.land;
        self.land.feld(p).is_some()
            && l.y(p) > 0.2
            && !l.ist_fels(p)
            && !l.nass(p)
            && l.fest(p) == 0
            && !l.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p) < luft)
            && !self.bauten.iter().any(|b| b.drin(p, 1.))
    }
    /// Where a band has its fire, now or tonight.
    fn lagerfeuer(&self) -> impl Iterator<Item = &Bande> {
        self.banden.iter().filter(|b| b.lager.is_some() || !b.dieb && self.rastbar(b.start))
    }
    pub(crate) fn pfahl_waende(&self, wand: &mut [bool]) {
        // Not even in a crowd is anybody pushed into the fire.
        for f in self.lagerfeuer().filter_map(|b| self.land.feld(b.start)) {
            wand[f] = true;
        }
        for b in self.banden.iter().filter(|b| b.lager.is_some()) {
            for (o, w) in self.pfahlring(b.start) {
                let (s, c) = w.sin_cos();
                for q in [-0.7f32, 0., 0.7] {
                    if let Some(f) = self.land.feld([o[0] + q * c, o[1] - q * s]) {
                        wand[f] = true;
                    }
                }
            }
        }
    }
    pub fn ist_wache(&self, m: &Mensch) -> bool {
        m.tauglich()
            && (m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.art == Wachturm)
                || m.miliz > 0 && (self.alarm() || self.verfolgung())
                || self.ist_freund(m)
                || self.rotte_ruft(m))
    }
    /// Nobody walks through a fire, over the logs beside it or through a tent, neither they nor whoever comes by.
    pub(crate) fn lagerzaeune(&self) -> impl Iterator<Item = (Ort, f32, Ort)> + '_ {
        self.lagerfeuer().flat_map(|b| {
            let um = move |w: f32, r: f32, mass: Ort| ([b.start[0] + r * w.sin(), b.start[1] + r * w.cos()], w, mass);
            // Whoever sits has the log behind him.
            let staemme = self.lagerstaemme(b.start).map(|w| um(w, STAMMKREIS + 0.12, [2., 0.16]));
            // One gets into a tent only from the fire.
            let zelte = ZELTE.into_iter().take(b.zelte() as usize).flat_map(move |w| {
                let seite = |q: f32| ([b.start[0] + ZELTKREIS * w.sin() + q * w.cos(), b.start[1] + ZELTKREIS * w.cos() - q * w.sin()], w, [0.2, 2.8]);
                [seite(-1.05), seite(1.05), um(w, ZELTKREIS + 1.4, [2.2, 0.2])]
            });
            let beute = b.lager.map(|_| um(BEUTEPLATZ.0, BEUTEPLATZ.1, [2.5, 1.5]));
            staemme.into_iter().chain([um(0., 0., [1.3, 1.3])]).chain(zelte).chain(beute)
        })
    }
    /// Life at the fire of a band.
    pub(crate) fn am_lagerfeuer(&mut self, m: &Mensch, b: &Bande, p: &mut VecDeque<Tun>) {
        let zeit = self.zufall.zwischen(20., 60.);
        let h = self.stunde();
        // By night half of them sleep, one to a tent, the feet to the fire.
        if b.lager.is_some() && m.id % 4 != 0 && !(5.5..22.).contains(&h) {
            let bett = |w: f32, r: f32| [b.start[0] + r * w.sin(), b.start[1] + r * w.cos()];
            if let Some(w) = ZELTE.into_iter().take(b.zelte() as usize).find(|&w| self.frei_fuer(m.id, bett(w, ZELTKREIS))) {
                p.extend([
                    Tun::Geh(bett(w, ZELTKREIS - 2.2)),
                    Tun::Geh(bett(w, ZELTKREIS)),
                    Tun::Schau(b.start),
                    Tun::Tu(Haltung::Liegen, zeit * 1.5, Wirkung::Nichts),
                    Tun::Geh(bett(w, ZELTKREIS - 2.2)),
                ]);
                return;
            }
        }
        // Towards supper and before breakfast one of them stirs what is in the pot, out of the smoke.
        if ((5.5..9.).contains(&h) || (15.5..21.).contains(&h)) && self.zufall.zahl() < 0.5 {
            let w = self.lagerstaemme(b.start)[0] - 1.1;
            let o = [b.start[0] + TOPF * w.sin(), b.start[1] + TOPF * w.cos()];
            if self.frei_fuer(m.id, o) && self.karte.gut(o) {
                p.extend([Tun::Geh(o), Tun::Schau(b.start), Tun::Tu(Haltung::Kneten, zeit * 0.7, Wirkung::Nichts)]);
                return;
            }
        }
        let mut sitze = self.lagerstaemme(b.start).into_iter().flat_map(|w| {
            let (s, c) = w.sin_cos();
            [-0.56f32, 0.56].map(|q| [b.start[0] + (STAMMKREIS - 0.15) * s + q * c, b.start[1] + (STAMMKREIS - 0.15) * c - q * s])
        });
        let sitz = sitze.find(|&o| self.frei_fuer(m.id, o)).map(|o| (o, b.start));
        if self.zufall.zahl() < 0.6 && self.setze_hin(sitz, zeit, p) {
            return;
        }
        // The others keep an eye on the wood.
        let w = self.zufall.zwischen(0., 6.28);
        let da = |w: f32| [b.start[0] + 6.8 * w.sin(), b.start[1] + 6.8 * w.cos()];
        let frei = |o: Ort| !self.land.ist_fels(o) && !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, o) < 1.1);
        // Behind a tent he sees nothing of the camp, and would push into it from there.
        let am_zelt = |w: f32| ZELTE.iter().take(b.zelte() as usize).any(|z| (w - z).cos() > 0.95);
        let w = (0..21).map(|k| w + k as f32 * 0.3).find(|&w| frei(da(w)) && !am_zelt(w)).unwrap_or(w);
        let ort = da(w);
        p.push_back(Tun::Geh(ort));
        p.push_back(Tun::Schau([ort[0] + 5. * w.sin(), ort[1] + 5. * w.cos()]));
        p.push_back(Tun::Tu([Haltung::Stehen, Haltung::Trinken][self.zufall.unter(2)], zeit * 0.5, Wirkung::Nichts));
    }
    /// A raider on the way to the loot whom the day has caught up with, or before whom a gate was shut on the way.
    pub(crate) fn raeuber_haengt(&self, m: &Mensch) -> bool {
        let Rolle::Raeuber(id) = m.rolle else { return false };
        if m.traegt().is_some() || m.drin.is_some() || m.hoch > 0. || !matches!(m.plan.front(), Some(Tun::Geh(_) | Tun::Tu(Haltung::Stehen, _, Wirkung::Nichts))) {
            return false;
        }
        if !self.banden.iter().any(|b| b.id == id && !b.dieb && b.lager.is_none()) || !m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(..)))) {
            return false;
        }
        let vor_dem_tor = matches!(m.haltung, Haltung::Klopfen | Haltung::Stehen) && !m.pfad().is_empty() && m.tempo == 0. && m.seit > 3.;
        self.hell() && self.banden.iter().any(|b| b.id == id && b.land.is_none()) || vor_dem_tor
    }
    /// Raiders shun the light.
    fn hell(&self) -> bool {
        self.stunde() > 5. && self.stunde() < 20.
    }
    pub(crate) fn raeuber_plan(&mut self, m: &mut Mensch, id: u32) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let Some(b) = self.banden.iter().find(|b| b.id == id).cloned() else {
            m.fort = true;
            return p;
        };
        if b.dieb {
            return self.dieb_plan(m, &b);
        }
        if b.wartet {
            self.feldlager_plan(m, &b, &mut p);
            return p;
        }
        if b.rast {
            self.rast_plan(m, &b, &mut p);
            return p;
        }
        if b.lager.is_some() {
            self.am_lagerfeuer(m, &b, &mut p);
            return p;
        }
        // Nobody is gone again before anybody has seen him.
        if !b.verkuendet && b.stuermt() {
            p.push_back(Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Nichts));
            return p;
        }
        // Before the cocks crow nobody sets out once more.
        let hell = b.land.is_none() && self.stunde() > if b.beute > 0 && abstand(m.ort, b.start) < 12. { 4.6 } else { 5. } && self.stunde() < 20.;
        if b.atem > 0. && !b.flieht && m.traegt().is_none() && !self.drinnen(m.ort) {
            self.luft_holen(m, &b, &mut p);
            return p;
        }
        if !b.flieht && self.beistehen(m, &mut p) {
            return p;
        }
        if m.traegt().is_some() && self.ungestoert(id) {
            if self.rastbar(b.start) {
                self.zum_haufen(m, &b, &mut p, false);
            } else {
                p.extend([Tun::Geh(b.start), Tun::Tu(Haltung::Ablegen, 1.8, Wirkung::Beiseite)]);
            }
            return p;
        }
        if m.traegt().is_some() || b.flieht || hell || b.beute > 0 && !self.ungestoert(id) && (b.gegenwehr || abstand(m.ort, b.start) < 9.) || b.traeger == m.id && b.truhe > 0 {
            self.zum_feuer(m, &b, &mut p);
            return p;
        }
        // Only through a hole or a broken gate; the rest is behind the wall.
        let hin = self.raeuberkarte().map(|k| k.von_hier(m.ort));
        let kommt = |o: Ort| hin.as_ref().is_none_or(|h| self.karte.nah(o).is_some_and(|f| h[f]));
        // The dearest thing that is easy to carry.
        let beute = self
            .bauten
            .iter()
            .filter(|x| x.fertig() && !matches!(x.art, Wohnhaus | Burg | Wachturm))
            .flat_map(|x| x.lager.paare().map(move |(w, _)| (x, w)))
            .map(|(x, w)| (self.uebrig(x, w), x.id, x.tuer(), w))
            .filter(|x| x.0 > 0 && x.3 != Stamm && x.3 != Stein && self.darf_weg(&b, x.3))
            // For cabbage nobody walks that far twice.
            .filter(|x| b.beute < b.koepfe || x.3.wert() >= 5)
            .map(|x| (kommt(x.2), x))
            // Whoever has climbed in takes what is there.
            .filter(|x| x.0 || !self.drinnen(m.ort))
            .max_by_key(|(da, x)| (*da as i32 * 25 + x.3.wert() * 10 + x.0 as i32, x.1));
        let zur_burg = kommt(self.bauten[0].tuer());
        let mut fackel = VecDeque::new();
        let brennt = zur_burg && self.zuendeln(m, &b, &mut fackel, &kommt);
        if beute.is_some_and(|x| !x.0) && (b.zweite || b.koepfe > crate::streife::KLEIN) && self.belagern(m, &b, &mut p) {
            return p;
        }
        let beute = beute.filter(|x| x.0).map(|x| x.1);
        if zur_burg && self.an_die_truhe(m, &b, &mut p) {
            return p;
        }
        if brennt {
            return fackel;
        }
        if beute.is_none() && hin.is_some() && self.ring.zu {
            self.vor_verschlossenem_tor(m, &b, &mut p);
            return p;
        }
        match beute {
            Some((n, bau, ort, w)) => {
                // Side by side before the door, not one inside the other.
                let (quer, w0) = ((m.id % 3) as f32 * 0.75 - 0.75, self.bau(bau).map_or(0., |x| x.dreh));
                let platz = [ort[0] + quer * w0.cos(), ort[1] - quer * w0.sin()];
                p.push_back(Tun::Geh(if self.karte.gut(platz) && self.karte.tritt(ort, platz) { platz } else { ort }));
                // One rummages, the others keep a lookout until it is their turn. All at once they would be gone before anybody comes.
                if !m.id.is_multiple_of(3) {
                    p.push_back(Tun::Tu(Haltung::Suchen, (m.id % 3) as f32 * 4., Wirkung::Nichts));
                }
                p.push_back(Tun::Schau(self.bau(bau).map_or(ort, |x| x.ort)));
                p.push_back(Tun::Tu(Haltung::Heben, 3., Wirkung::Nimm(Stelle::Bau(bau), w, n.min(w.last()))));
            }
            // Nothing left worth a sore back.
            None if b.beute > 0 => self.zum_feuer(m, &b, &mut p),
            None => p.push_back(Tun::Tu(Haltung::Stehen, 4., Wirkung::Nichts)),
        }
        p
    }
    /// Guards walk their round at night and run when there is trouble.
    pub(crate) fn wach_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !self.ist_wache(m) {
            m.posten = None;
            return false;
        }
        if self.auf_ihn(m, p) {
            return true;
        }
        let zug = self.im_zug(m);
        if let (true, Some(z)) = (m.marsch && (zug || self.alarm()), m.posten) {
            // Round a fire, not into it.
            let feuer = self.banden.iter().any(|b| b.ruht() && abstand(b.start, z) < 0.1);
            if abstand(m.ort, z) > if feuer { 4.2 } else { 2.5 } {
                // To the meeting point in one's own time, each to his own spot.
                let w = m.id as f32 * 2.4;
                let r = if feuer { 3.6 } else { 1.8 };
                let platz = (0..9).map(|k| w + k as f32 * 0.7).map(|w| [z[0] + r * w.sin(), z[1] + r * w.cos()]).find(|&o| self.karte.gut(o) && self.lagerfrei(o)).unwrap_or(z);
                let ruhig = zug && !self.banden.iter().any(|b| b.angriff);
                p.push_back(if ruhig { Tun::Geh(platz) } else { Tun::Renn(if feuer { platz } else { z }) });
                return true;
            }
            m.marsch = false;
        }
        let turm = m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.art == Wachturm);
        let hier = turm.map_or(m.ort, |t| t.ort);
        let turm = turm.unwrap_or(&self.bauten[0]);
        // Everyone fetches a spear and shield for the rack of the tower.
        // The spare one can wait until the street is quiet.
        let alarm = self.alarm() || self.naechster_feind(m.ort).is_some_and(|f| f.2 < 40.);
        let soll = self.gestell_soll(turm) + !alarm as u16;
        let fehlt = if turm.art == Wachturm && !zug { soll.saturating_sub(turm.lager[Waffen] + self.kommt(turm.id, Waffen)) } else { 0 };
        if fehlt > 0 {
            let weit = if alarm { 25. } else { f32::MAX };
            if let Some((s, ort, n)) = self.quelle(turm.ort, Waffen, 1, Some(turm.id)).filter(|q| abstand(q.1, m.ort) < weit) {
                let n = n.min(fehlt).min(Waffen.last());
                self.hole(p, s, ort, Waffen, n);
                self.bringe(p, turm.id, Waffen, n);
                if alarm {
                    for t in p.iter_mut() {
                        if let Tun::Geh(z) = *t {
                            *t = Tun::Renn(z)
                        }
                    }
                }
                return true;
            }
        }
        let halt = self.halteplatz(m);
        let mitte = halt.map(|h| h.0).or(m.posten).unwrap_or(hier);
        let blick = if let Some((_, r)) = halt {
            r
        } else if self.haltung_im_kampf(m) == crate::gefecht::Kampfart::Drauf {
            250.
        } else if m.posten.is_some() {
            16.
        } else if self.ring.zu && self.alarm() {
            250.
        } else if m.miliz > 0 {
            85.
        } else {
            60.
        };
        // Whoever stands before the wall is met from the wall.
        if self.ring.zu && m.posten.is_none() && self.alarm() && self.wehren(m, p) {
            return true;
        }
        let feind = self
            .feinde()
            .filter(|f| !self.laesst(m, f) || abstand(f.ort, m.ort) < 7.)
            .filter(|f| !(self.ring.zu && m.posten.is_none()) || self.drinnen(f.ort))
            .filter(|f| abstand(f.ort, mitte) < blick || abstand(f.ort, m.ort) < 14.)
            .map(|f| (f.gegner.is_some(), f.ort, f.id))
            .min_by(|a, b| a.0.cmp(&b.0).then(abstand(a.1, m.ort).total_cmp(&abstand(b.1, m.ort))));
        if let Some(f) = feind {
            return self.auf_den_feind(m, p, f);
        }
        if !zug && (5.5..11.).contains(&self.stunde()) {
            self.heimwaerts(m, p);
            p.push_back(Tun::Bis(Haltung::Liegen, 11.));
            return true;
        }
        if let Some(z) = m.posten.or(halt.map(|h| h.0).filter(|_| self.alarm())) {
            let ort = (0..14)
                .map(|k| (m.id as f32 * 2.4 + k as f32 * 0.9, 1.4 + 0.5 * k as f32))
                .map(|(w, r)| [z[0] + r * w.sin(), z[1] + r * w.cos()])
                .find(|&o| self.karte.frei(o) && self.lagerfrei(o))
                .unwrap_or(z);
            if abstand(m.ort, ort) > 1. {
                p.push_back(if self.alarm() { Tun::Renn(ort) } else { Tun::Geh(ort) });
            }
            p.push_back(Tun::Tu(Haltung::Stehen, if self.alarm() { 1.5 } else { 6. }, Wirkung::Nichts));
            return true;
        }
        if m.miliz > 0 {
            if !self.alarm() {
                return false;
            }
            // Nobody in sight yet: four at the gate of the castle, trying to look dangerous.
            let (t, w) = (self.bauten[0].tuer(), m.id as f32 * 1.7);
            let ort = [t[0] + 2.2 * w.sin(), t[1] + 1.5 + 1.4 * w.cos()];
            if abstand(m.ort, ort) > 3. {
                p.push_back(Tun::Renn(if self.karte.gut(ort) { ort } else { t }));
            }
            p.push_back(Tun::Tu(if m.id % 3 == 0 { Haltung::Zeigen } else { Haltung::Stehen }, 2.4, Wirkung::Nichts));
            return true;
        }
        if self.ausguck(m, p) || !self.alarm() && self.ueben(m, p) || self.streife(m, p) {
            return true;
        }
        let [ab, bis] = crate::streife::NACHTWACHE;
        let nachts = !(bis..ab).contains(&self.stunde());
        if nachts || (14. ..17.).contains(&self.stunde()) {
            let ziele: Vec<(Ort, Ort)> =
                self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Lager | Burg | Wohnhaus | Marktplatz | Taverne)).map(|b| (b.ort, b.tuer())).collect();
            let (haus, z) = ziele[self.zufall.unter(ziele.len())];
            // Beside the door, the back to the house, and nobody has to squeeze past.
            let [x, y] = [z[0] - haus[0], z[1] - haus[1]].map(|q| q / abstand(z, haus).max(0.1));
            let ort = [1.3, -1.3].map(|s| [z[0] - y * s + 0.7 * x, z[1] + x * s + 0.7 * y]).into_iter().find(|&q| self.karte.frei(q)).unwrap_or(z);
            p.push_back(Tun::Geh(ort));
            p.push_back(Tun::Schau([ort[0] + 6. * x, ort[1] + 6. * y]));
            p.push_back(Tun::Tu(Haltung::Stehen, 9., Wirkung::Nichts));
            return true;
        }
        false
    }
    /// At this one: an arrow if there is a bow and room, else the blade, on a side that is still free.
    pub(crate) fn auf_den_feind(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>, (belegt, f, fid): (bool, Ort, u32)) -> bool {
        if self.schuetze(m) {
            let gut = |x: &&Mensch| (4.5..19.).contains(&abstand(x.ort, m.ort)) && self.schusssicht(m, x);
            let ziel = self.gegner_fuer(m).filter(gut).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort))).map(|x| (x.id, x.ort));
            if let Some((id, ort)) = ziel {
                // No bow is drawn in the middle of other people's blades.
                let klingen: Vec<Ort> = self.leute.iter().filter(|x| x.gegner.is_some() && x.hoch <= 0. && abstand(x.ort, m.ort) < 5.).map(|x| x.ort).collect();
                if self.haltung_im_kampf(m) != crate::gefecht::Kampfart::Halten && m.hoch <= 0. && klingen.iter().any(|&o| abstand(o, m.ort) < 1.5) {
                    let w = (m.ort[0] - ort[0]).atan2(m.ort[1] - ort[1]);
                    let platz = (0..18)
                        .map(|k| (w + ((k % 6 + 1) / 2) as f32 * if k % 2 == 0 { 0.6 } else { -0.6 }, 1.8 + (k / 6) as f32 * 0.8))
                        .map(|(w, r)| [m.ort[0] + r * w.sin(), m.ort[1] + r * w.cos()])
                        .find(|&q| self.karte.frei(q) && self.frei_fuer(m.id, q) && klingen.iter().all(|&o| abstand(o, q) > 1.6));
                    if let Some(q) = platz {
                        p.push_back(Tun::Renn(q));
                        return true;
                    }
                }
                p.push_back(Tun::Schau(ort));
                p.push_back(Tun::Tu(Haltung::Schuss, LOSLASSEN, Wirkung::Pfeil(id)));
                p.push_back(Tun::Tu(Haltung::Schuss, 0.85, Wirkung::Nichts));
                let pause = self.zufall.zwischen(0.3, 1.1);
                p.push_back(Tun::Tu(Haltung::Stehen, pause, Wirkung::Nichts));
                return true;
            }
        }
        // Approach an open side of the opponent, including through the gate.
        // Where two are at it already, the third stabs from the side; the fourth waits a spear's length off.
        let seite = belegt
            && m.hoch <= 0.
            && !self.schuetze(m)
            && !self.leute.iter().any(|x| x.id != m.id && x.gegner.is_none() && x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Stoss(z)) if *z == fid)));
        if seite && abstand(m.ort, f) < 1.75 && self.schlagbahn(m.ort, f) {
            let pause = self.zufall.zwischen(0.9, 2.2);
            Self::von_der_seite(f, fid, pause, p);
            return true;
        }
        let weit = if seite {
            1.4
        } else if belegt {
            2.6
        } else {
            ABSTAND
        };
        let a = (m.ort[0] - f[0]).atan2(m.ort[1] - f[1]);
        // Never into the back of somebody else's fight.
        let kampf: Vec<Ort> = self.leute.iter().filter(|x| x.id != m.id && x.gegner.is_some() && abstand(x.ort, f) < 5.).map(|x| x.ort).collect();
        let platz = (0..24)
            .map(|k| {
                let w = a + ((k % 12 + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 12.;
                (k > 11, [f[0] + weit * w.sin(), f[1] + weit * w.cos()])
            })
            // In the bushes only where there is nothing else.
            .filter(|&(notfalls, q)| notfalls || !self.land.im_weg(q, 0.25))
            .map(|x| x.1)
            .find(|&q| {
                self.karte.frei(q) && self.lagerfrei(q) && self.frei_fuer(m.id, q) && kampf.iter().all(|&o| abstand(o, q) > 1.2 || seite && o == f) && self.schlagbahn(q, f)
            });
        let ziel = platz.unwrap_or(f);
        if abstand(m.ort, ziel) > 0.12 {
            // Round other people's fights, not through them.
            let paar = |x: &Mensch| self.wer(x.gegner?).filter(|g| g.id != m.id && g.hoch <= 0.).map(|g| [(g.ort[0] + x.ort[0]) / 2., (g.ort[1] + x.ort[1]) / 2.]);
            let im_weg = self
                .leute
                .iter()
                .filter(|x| x.id != m.id)
                .filter_map(paar)
                .filter(|&o| (1.8..14.).contains(&abstand(o, m.ort)) && abstand(o, ziel) > 1.8 && zum_weg(m.ort, ziel, o) < 1.7)
                .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
            if let Some(o) = im_weg {
                let l = abstand(m.ort, ziel);
                let q = [(ziel[1] - m.ort[1]) / l, (m.ort[0] - ziel[0]) / l];
                let seite = if (m.ort[0] - o[0]) * q[0] + (m.ort[1] - o[1]) * q[1] > 0. { 1. } else { -1. };
                let um = [seite, -seite].map(|s| [o[0] + 2.4 * s * q[0], o[1] + 2.4 * s * q[1]]).into_iter().find(|&u| self.karte.frei(u) && self.schlagbahn(m.ort, u));
                p.extend(um.map(Tun::Renn));
            }
            p.push_back(Tun::Renn(ziel));
        } else {
            p.push_back(Tun::Schau(f));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.6, Wirkung::Nichts));
        }
        true
    }
    /// Every second guard of a tower carries a bow.
    pub fn schuetze(&self, m: &Mensch) -> bool {
        if let Some(r) = m.rotte.and_then(|r| self.rotte(r)).filter(|r| r.art != crate::herrschaft::rotte::Truppenart::Wache) {
            return m.waffe && r.art == crate::herrschaft::rotte::Truppenart::Bogen;
        }
        self.ist_wache(m) && m.miliz == 0 && m.arbeit.is_some() && self.leute.iter().filter(|x| x.arbeit == m.arbeit && x.id < m.id).count() % 2 == 1
    }
    pub(crate) fn schlagbahn(&self, a: Ort, z: Ort) -> bool {
        let kreuzt = |o: Ort, w: f32, mass: Ort| crate::weg::kreuzt(a, z, &(o, w, mass));
        !self.bauten.iter().chain(self.fremde_bauten()).any(|b| {
            if (b.ort[0] - a[0]).abs().max((b.ort[1] - a[1]).abs()) > 22. {
                return false;
            }
            if b.fertig() && matches!(b.art, Acker | Weide) {
                return b.feldzaun().into_iter().any(|(o, w, m)| kreuzt(o, w, m));
            }
            // Leaves that are shut stop a blade as well.
            let zu = b.art == Tor && b.haelt() && b.wehr.as_ref().is_some_and(|w| w.offen < 0.5);
            let steht = b.fortschritt() > 0.3 || b.haelt();
            // Before the gate of a castle they fight right up to the leaves.
            if zu && self.bau(b.id).is_none() {
                return kreuzt(b.ort, b.dreh, [b.mass()[0], 1.]);
            }
            if (steht && !b.art.offen() && b.wehr.as_ref().is_none_or(|w| !w.bruch) || zu) && b.kaesten().into_iter().any(|(o, w, m)| kreuzt(o, w, m)) {
                return true;
            }
            self.gartenzaun(b, |s| kreuzt(s.ort, s.dreh, s.was.mass())).next().is_some()
        })
    }
    /// No house between the two.
    pub(crate) fn sicht(&self, a: Ort, b: Ort) -> bool {
        self.sicht_von(a, b, false)
    }
    /// Between the open leaves of a gate there is no room to swing: the fight wanders out to the nearer side.
    fn aus_dem_tor(&self, a: Ort, b: Ort) -> Option<Ort> {
        let m = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let t = self.bauten.iter().find(|t| t.art == Tor && t.haelt() && abstand(t.ort, m) < 5.)?;
        let (s, c) = t.dreh.sin_cos();
        let vor = |p: Ort| (p[0] - t.ort[0]) * s + (p[1] - t.ort[1]) * c;
        let drin = |p: Ort| (-3.1..0.9).contains(&vor(p));
        let v = if vor(m) > -1.1 { 0.7 } else { -0.7 };
        (drin(a) || drin(b)).then_some([s * v, c * v])
    }
    /// Which way a pair moves on so that no bench stands between the blades and nobody else in reach. None if it is fine here, or nowhere better.
    fn kampfplatz(&self, i: usize, j: usize) -> Option<Ort> {
        let (a, b) = (self.leute[i].ort, self.leute[j].ort);
        if self.leute[i].hoch > 0. || self.leute[j].hoch > 0. {
            return None;
        }
        let andere: Vec<Ort> = self
            .leute
            .iter()
            .enumerate()
            .filter(|&(k, m)| k != i && k != j && m.id != 0 && m.drin.is_none() && m.tot().is_none() && m.hoch <= 0. && abstand(m.ort, a) < 7.)
            .map(|x| x.1.ort)
            .collect();
        // The grid of the paths is too coarse for a bench: ask the thing itself.
        let dinge: Vec<_> = self.bauten.iter().filter(|h| abstand(h.ort, a) < 45.).flat_map(|h| self.hof_bei(h, a, 8.)).collect();
        let passt = |v: Ort| {
            let (a, b) = ([a[0] + v[0], a[1] + v[1]], [b[0] + v[0], b[1] + v[1]]);
            [0., 0.33, 0.67, 1.].iter().all(|t| {
                let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                self.karte.frei(p) && self.lagerfrei(p) && !self.land.im_weg(p, 0.3) && !dinge.iter().any(|s| s.drin(p, 0.45))
            }) && andere.iter().all(|&o| abstand(a, o) > LUFT && abstand(b, o) > LUFT)
        };
        if passt([0.; 2]) {
            return None;
        }
        (0..12 * 10)
            .map(|k| ((k / 12 + 1) as f32 * 0.4, (k % 12) as f32 * 0.5236))
            .map(|(r, w)| ([r * w.sin(), r * w.cos()], r))
            .find(|&(v, _)| {
                let p = |o: Ort| [o[0] + v[0], o[1] + v[1]];
                passt(v) && self.schlagbahn(a, p(a)) && self.schlagbahn(b, p(b)) && self.schlagbahn(p(a), p(b))
            })
            .map(|(v, r)| [v[0] / r, v[1] / r])
    }
    /// Whoever aims from the wall leans out between the points, a step before the walk.
    fn an_den_zinnen(&self, a: Ort) -> Ort {
        let Some(b) = self.standbrett(a).or_else(|| self.fremdes_stueck(a)).filter(|b| b.art == Mauer) else { return a };
        let (s, c) = b.dreh.sin_cos();
        let x = (a[0] - b.ort[0]) * c - (a[1] - b.ort[1]) * s;
        b.welt([x, 0.1])
    }
    /// From up there one looks over the wall itself.
    pub(crate) fn sicht_von(&self, a: Ort, b: Ort, hoch: bool) -> bool {
        let a = if hoch { self.an_den_zinnen(a) } else { a };
        // The towers rise above it.
        if hoch && self.bauten.iter().chain(self.burgtore()).any(|t| t.turmrund().into_iter().flatten().any(|(o, r)| abstand(a, o) > r && zum_weg(a, b, o) < r)) {
            return false;
        }
        let n = abstand(a, b).ceil().max(1.);
        (1..n as i32).all(|k| {
            let t = k as f32 / n;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            !self.bauten.iter().chain(self.fremde_bauten()).any(|b| {
                let steht = if b.art.wehr() { !hoch && b.haelt() && !(b.art == Tor && b.wehr.as_ref().is_some_and(|w| w.offen > 0.5)) } else { b.fortschritt() > 0.3 };
                steht && !matches!(b.art, Acker | Weide | Weg | Marktplatz) && b.in_der_wand(p, 0.)
            })
        })
    }
    pub(crate) fn schiesse(&mut self, m: &Mensch, ziel: u32) {
        let Some(z) = self.leute.iter().find(|x| x.id == ziel && x.tot().is_none()) else { return };
        let (d, im_kampf, tempo, blick, ort, haltung) = (abstand(z.ort, m.ort), z.gegner.is_some(), z.tempo, z.blick, z.ort, z.haltung);
        if d < 0.5 || !self.schusssicht(m, z) {
            return;
        }
        let flug = (d / (26. * crate::SCHRITT)).ceil() * crate::SCHRITT;
        let lage = self.schusslage(m, z);
        // From above one aims better. Whoever stands under the trunk has a roof of a kind.
        // Behind the points of a wall there is little of him to be seen.
        let deckung = if z.hoch > 0.5 {
            DECKUNG
        } else if m.hoch > 0.5 && matches!(m.rolle, Rolle::Nachbar(_)) && haltung != Haltung::Ramme {
            // Before a wall everybody holds his shield over his head.
            0.1
        } else {
            0.
        };
        let sitzt = self.zufall.zahl()
            < 0.75 + if m.hoch > 0.5 { 0.1 } else { 0. } - 0.02 * d - if im_kampf { 0.15 } else { 0. } - if haltung == Haltung::Ramme { 0.25 } else { 0. } - deckung + lage;
        let mut nach = [ort[0] + tempo * flug * blick.sin(), ort[1] + tempo * flug * blick.cos()];
        if !sitzt {
            // Past the man and into the ground.
            let w = self.zufall.zwischen(0., 6.28);
            nach = [nach[0] + (nach[0] - m.ort[0]) / d * 1.8 + 0.7 * w.sin(), nach[1] + (nach[1] - m.ort[1]) / d * 1.8 + 0.7 * w.cos()];
        }
        let hoch = if m.hoch > 0.5 { self.gang_y(m.ort) - self.land.y(m.ort) } else { 0. };
        let von = if m.hoch > 0.5 { self.an_den_zinnen(m.ort) } else { m.ort };
        self.pfeile.push(Pfeil { von, nach, ziel, seit: -crate::SCHRITT, flug, sitzt, hoch, im: None });
    }
    pub(crate) fn pfeile_fliegen(&mut self, dt: f32) {
        let mut tote = vec![];
        for i in 0..self.pfeile.len() {
            let vorher = self.pfeile[i].seit;
            self.pfeile[i].seit = (vorher / dt).round().mul_add(dt, dt);
            let p = self.pfeile[i].clone();
            if p.sitzt && vorher >= p.flug {
                self.pfeil_steckt(i);
            }
            if !p.sitzt || vorher >= p.flug {
                continue;
            }
            let glueck = self.zufall.zahl();
            let Some(z) = self.leute.iter_mut().find(|m| m.id == p.ziel && m.tot().is_none()) else {
                self.pfeile[i].sitzt = false;
                continue;
            };
            self.pfeile[i].nach = z.ort;
            if p.seit >= p.flug {
                if z.gegner.is_none() {
                    z.blick = (p.von[0] - z.ort[0]).atan2(p.von[1] - z.ort[1]);
                    z.tempo = 0.;
                    z.haltung = Haltung::Getroffen;
                }
                self.pfeile[i].im = Some((p.von[0] - z.ort[0]).atan2(p.von[1] - z.ort[1]) - z.blick);
                if z.getroffen(0.2 + 0.15 * glueck) {
                    tote.push(z.id);
                } else if z.gegner.is_none() {
                    // He staggers, then goes on with what he was about.
                    z.pfad_verwerfen();
                    z.seit = 0.;
                    z.plan.push_front(Tun::Tu(Haltung::Getroffen, 0.95, Wirkung::Nichts));
                }
            }
        }
        for t in tote {
            self.sterben(t, Tod::Kampf);
        }
        self.pfeile.retain(|p| p.seit < p.flug + if p.sitzt && p.im.is_none() { 0.05 } else { LIEGEZEIT });
        let zuviel = self.pfeile.len().saturating_sub(PFEILE);
        self.pfeile.drain(..zuviel);
    }
    /// Robbers run with it, and the fallen keep it. Our people pull it out as soon as they have their hands free.
    fn pfeil_steckt(&mut self, i: usize) {
        let p = &mut self.pfeile[i];
        let Some(z) = self.leute.iter().find(|m| m.id == p.ziel && m.drin.is_none()) else {
            p.seit = f32::MAX;
            return;
        };
        p.nach = z.ort;
        if z.tot().is_none() && z.gegner.is_none() && !matches!(z.rolle, Rolle::Raeuber(_)) && p.seit > p.flug + 3. {
            let w = z.blick + 1.3;
            (p.sitzt, p.nach) = (false, [z.ort[0] + 0.45 * w.sin(), z.ort[1] + 0.45 * w.cos()]);
        }
    }
    pub(crate) fn staerke(&self, m: &Mensch) -> f32 {
        if self.bewaffnet(m) {
            1.
        } else if !matches!(m.rolle, Rolle::Raeuber(_)) {
            0.45
        } else if self.raeuber_rastet(m) {
            // Tired, and full of our beer.
            0.42
        } else if self.herr_von(m).is_some() {
            // They have learnt it, and somebody pays them.
            0.74
        } else {
            0.62
        }
    }
    /// Robbers on the move within sight of a place.
    pub(crate) fn bedroht(&self, ort: Ort, weit: f32) -> Option<Ort> {
        let lager = |b: u32| self.banden.iter().any(|x| x.id == b && x.ruht());
        self.feinde().filter(|f| abstand(f.ort, ort) < weit && !matches!(f.rolle, Rolle::Raeuber(b) if lager(b) && f.gegner.is_none())).map(|f| f.ort).next()
    }
    pub(crate) fn kampf_schritt(&mut self, dt: f32) {
        self.pfeile_fliegen(dt);
        if self.takt % 5 == 0 {
            self.raub_takt();
            self.zweite_welle(0.5);
            self.rotten_takt();
        }
        if self.banden.is_empty() && !self.irgendwo_feindlich() && !self.leute.iter().any(|m| m.gegner.is_some()) {
            self.alarmposten.clear();
            return;
        }
        if self.takt % 5 == 0 {
            self.alarmieren();
            self.fliehen();
            self.diebe_sehen();
            self.hinterher();
        }
        for m in self.leute.iter_mut().filter(|m| m.loest > 0.) {
            m.loest -= dt;
        }
        self.geraet_merken();
        self.unsere_rammen();
        // Look up the towers once, not every workplace for every passer-by.
        let tuerme: Vec<_> = self.bauten.iter().filter(|b| b.art == Wachturm).map(|b| b.id).collect();
        let horn = self.alarm() || self.verfolgung();
        let geschickt = |o: Ort| self.leute.iter().any(|m| m.posten.is_some() && m.drin.is_none() && abstand(m.ort, o) < 4. && self.ist_wache(m));
        let frei: Vec<(usize, Ort, bool)> = self
            .leute
            .iter()
            .enumerate()
            .filter(|(_, m)| m.tot().is_none() && m.gegner.is_none() && m.drin.is_none() && m.loest <= 0.)
            .filter_map(|(i, m)| match m.rolle {
                // Before our gate they only shout: whoever wants to fight them now has to be sent.
                Rolle::Raeuber(b) if self.banden.iter().any(|x| x.id == b && x.wartet) && !geschickt(m.ort) => None,
                Rolle::Raeuber(b) if !self.dieb(b) => Some((i, m.ort, true)),
                Rolle::Nachbar(_) => self.feindlicher_nachbar(m).then_some((i, m.ort, true)),
                // First the load goes to the ground, then the spear comes up.
                _ if m.tauglich()
                    && (m.traegt().is_none() || m.fuhre != Fuhre::Hand)
                    && (m.miliz > 0 && horn || self.ist_freund(m) || self.rotte_ruft(m) || m.arbeit.is_some_and(|id| tuerme.contains(&id))) =>
                {
                    Some((i, m.ort, false))
                }
                _ => None,
            })
            .collect();
        // On a ladder nobody fights: he would stay there, half way up in the air.
        let steht = |i: usize| self.leute[i].hoch <= 0. || self.leute[i].hoch >= 1.;
        let mut paare = vec![];
        for &(i, a, _) in frei.iter().filter(|x| !x.2 && steht(x.0)) {
            let r = self.leute[i].rotte.and_then(|id| self.rotte(id));
            // Do not start a fresh duel on the way home, or lose an explicit target in the crowd.
            if r.is_some_and(|r| r.auftrag == Auftrag::Zurueck || r.stand == Stand::Marschiert && r.wehr.is_none() && r.runde.is_empty() && matches!(r.auftrag, Auftrag::Halten(_)))
            {
                continue;
            }
            let nur = r.and_then(|r| self.angriffsziel(r)).or(self.leute[i].ziel);
            let g = frei
                .iter()
                .filter(|x| nur.is_none_or(|z| self.leute[x.0].id == z))
                .filter(|x| x.2 && steht(x.0) && !paare.iter().any(|p: &(usize, usize)| p.1 == x.0))
                .map(|x| (abstand(a, x.1), x.0))
                .filter(|x| x.0 < 2.2 && (self.leute[i].hoch - self.leute[x.1].hoch).abs() < 0.2 && (self.leute[i].hoch > 0.9 || self.schlagbahn(a, self.leute[x.1].ort)))
                .min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((_, j)) = g {
                paare.push((i, j));
            }
        }
        for (i, j) in paare {
            self.leute[i].gekaempft = true;
            if let Rolle::Raeuber(b) = self.leute[j].rolle
                && let Some(b) = self.banden.iter_mut().find(|x| x.id == b)
            {
                b.gegenwehr = true;
            }
            for (x, y) in [(i, j), (j, i)] {
                let plan = std::mem::take(&mut self.leute[x].plan);
                self.merke(&plan, -1);
                // Nobody fights with a trunk on the shoulder.
                if let Some((w, n)) = self.leute[x].hergeben() {
                    let ort = self.leute[x].ort;
                    self.lege_dazu(ort, w, n);
                }
                let (gid, z) = (self.leute[y].id, self.leute[y].ort);
                let m = &mut self.leute[x];
                m.pfad_verwerfen();
                m.gegner = Some(gid);
                m.schlag = if x == i { -0.9 } else { WARTET };
                m.blick = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
                m.tempo = 0.;
                (m.haltung, m.seit) = (Haltung::Stehen, 0.);
            }
        }
        // Whoever draws a bow right beside them steps back first.
        let klingen: Vec<Ort> = self.leute.iter().filter(|m| m.gegner.is_some() && m.hoch <= 0.).map(|m| m.ort).collect();
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.haltung == Haltung::Schuss
                && m.gegner.is_none()
                && m.hoch <= 0.
                && self.haltung_im_kampf(m) != crate::gefecht::Kampfart::Halten
                && klingen.iter().any(|&o| abstand(o, m.ort) < 1.2)
            {
                self.neu_planen(i);
            }
        }
        // Both close in until the blades reach.
        for i in 0..self.leute.len() {
            let Some(j) = self.leute[i].gegner.and_then(|g| self.leute.iter().position(|m| m.id == g && m.tot().is_none())).filter(|j| *j > i) else { continue };
            let (a, b) = (self.leute[i].ort, self.leute[j].ort);
            let d = abstand(a, b);
            // At a fixed post the opponent takes the last step. The duel must not drag the line along.
            let fest = [i, j].map(|k| {
                self.leute[k]
                    .rotte
                    .and_then(|id| self.rotte(id))
                    .is_some_and(|r| r.wehr.is_some() || r.haltung == crate::gefecht::Kampfart::Halten && matches!(r.auftrag, Auftrag::Halten(_)))
            });
            if fest == [false, false]
                && let Some(v) = self.aus_dem_tor(a, b).filter(|_| self.leute[i].hoch < 0.5)
            {
                let p = |o: Ort| [o[0] + v[0] * dt, o[1] + v[1] * dt];
                if self.schlagbahn(p(a), p(b)) {
                    (self.leute[i].ort, self.leute[j].ort) = (p(a), p(b));
                    continue;
                }
            }
            let v = if fest == [false, false] { self.kampfplatz(i, j) } else { None };
            if v.is_some() || (d - ABSTAND).abs() > 0.2 {
                let v = v.unwrap_or_default();
                for k in [i, j] {
                    let m = &mut self.leute[k];
                    m.ort = [m.ort[0] + 1.4 * v[0] * dt, m.ort[1] + 1.4 * v[1] * dt];
                    // Nobody swings on the move, for a while at least.
                    if (-0.25..0.).contains(&m.schlag) && m.seit < 4. {
                        m.schlag = -0.25;
                    }
                }
            }
            if (d - ABSTAND).abs() < 0.01 {
                continue;
            }
            // Two on the same spot part to either side.
            let (rx, rz) = if d > 0.05 { ((b[0] - a[0]) / d, (b[1] - a[1]) / d) } else { (1., 0.) };
            let weit = ((d - ABSTAND) / 2.).clamp(-0.9 * dt, 0.9 * dt);
            let mut schritte = match fest {
                [true, false] => [0., -2. * weit],
                [false, true] => [2. * weit, 0.],
                [true, true] => [0., 0.],
                _ => [weit, -weit],
            };
            if weit < 0. {
                let p = |o: Ort, t: f32| [o[0] + rx * t, o[1] + rz * t];
                let hoch = self.leute[i].hoch > 0.5;
                let frei = |x: f32, y: f32| hoch || self.schlagbahn(p(a, x), p(b, y));
                if !frei(schritte[0], schritte[1]) {
                    if frei(weit * 2., 0.) {
                        schritte = [weit * 2., 0.]
                    } else if frei(0., -weit * 2.) {
                        schritte = [0., -weit * 2.]
                    } else {
                        for k in [i, j] {
                            self.leute[k].gegner = None;
                        }
                        continue;
                    }
                }
            }
            for (k, s, weg) in [(i, 1., schritte[0]), (j, -1., schritte[1])] {
                let m = &mut self.leute[k];
                m.ort = [m.ort[0] + rx * weg, m.ort[1] + rz * weg];
                m.blick = (rx * s).atan2(rz * s);
            }
        }
        let mut tote = vec![];
        let mut wunde = vec![];
        for i in 0..self.leute.len() {
            let Some(g) = self.leute[i].gegner else { continue };
            let Some(j) = self.leute.iter().position(|m| m.id == g && m.tot().is_none()) else {
                let m = &mut self.leute[i];
                (m.gegner, m.haltung, m.seit) = (None, Haltung::Stehen, 0.);
                continue;
            };

            if self.leute[i].schlag <= WARTET {
                continue;
            }
            // One strikes, the other parries or is hit; then perhaps they change.
            let vorher = self.leute[i].schlag;
            let jetzt = if vorher < 0. { if vorher + dt >= -0.00001 { 0. } else { vorher + dt } } else { ((vorher / dt).round() + 1.) * dt };
            self.leute[i].schlag = jetzt;
            if jetzt >= 0. {
                self.leute[i].seit = jetzt;
                self.leute[j].seit = jetzt;
            }
            if vorher < 0. && jetzt >= 0. {
                let sitzt = self.zufall.zahl() < self.treffsicher(&self.leute[i]);
                let angreifer = &self.leute[i];
                let stich = match angreifer.rolle {
                    Rolle::Raeuber(_) => angreifer.id % 3 == 2,
                    _ => !self.schuetze(angreifer),
                };
                self.leute[i].stich = stich;
                self.leute[j].stich = stich;
                let m = &mut self.leute[i];
                (m.haltung, m.seit, m.sitzt) = (Haltung::Schlag, 0., sitzt);
                // Both begin together; the body answers when the blade arrives.
                let z = &mut self.leute[j];
                (z.haltung, z.seit) = (if sitzt { Haltung::Getroffen } else { Haltung::Abwehr }, 0.);
            }
            if vorher < TREFFER && jetzt >= TREFFER && self.leute[i].sitzt {
                let kraft = self.staerke(&self.leute[i])
                    * self.schutzhemd(&self.leute[j])
                    * self.wucht(&self.leute[i])
                    * self.deckung(&self.leute[j])
                    * self.kampflage(&self.leute[i], &self.leute[j]);
                let glueck = self.zufall.zahl();
                let z = &mut self.leute[j];
                if z.getroffen(SCHNEID * kraft * (0.7 + 0.6 * glueck)) {
                    tote.push(z.id);
                }
            }
            // Now and then one blow comes hard on the other: the answer after a parry, or straight after him. In between
            // they get their breath back and circle, so that a fight lasts as long as with an even beat.
            let rasch = if vorher < RASCH && jetzt >= RASCH && self.leute[j].leben() > 0. {
                let antwort = self.zufall.zahl() < 0.62;
                ((!antwort || !self.leute[i].sitzt) && self.zufall.zahl() < if antwort { 0.7 } else { 0.315 }).then_some(antwort)
            } else {
                None
            };
            if rasch.is_some() || vorher < HIEB && jetzt >= HIEB {
                let wechsel = rasch.unwrap_or_else(|| self.zufall.zahl() < 0.62);
                let pause = -if rasch.is_some() {
                    0.1
                } else if self.zufall.zahl() < 0.75 {
                    self.zufall.zwischen(0.25, 1.1)
                } else {
                    self.zufall.zwischen(1.9, 3.4)
                };
                let m = &mut self.leute[i];
                (m.haltung, m.seit) = (Haltung::Stehen, 0.);
                m.schlag = if wechsel { WARTET } else { pause };
                let z = &mut self.leute[j];
                (z.haltung, z.seit) = (Haltung::Stehen, 0.);
                if wechsel {
                    z.schlag = pause;
                }
                wunde.push(j);
            }
        }
        for j in wunde {
            self.verwundet(j);
        }
        for t in tote {
            self.sterben(t, Tod::Kampf);
        }
        // Half of them down, the rest run. An empty camp is ours to take.
        let mut leer = vec![];
        for k in 0..self.banden.len() {
            let id = self.banden[k].id;
            let n = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none()).count() as u16;
            if n == 0 {
                leer.push(k);
            } else if n * 2 < self.banden[k].koepfe && self.banden[k].lager.is_none() && !self.banden[k].flieht {
                self.hinterlassen(id);
                self.banden[k].flieht = true;
                for i in 0..self.leute.len() {
                    // Whoever runs tears himself away.
                    if self.leute[i].rolle == Rolle::Raeuber(id) && self.leute[i].tot().is_none() {
                        if let Some(g) = self.leute[i].gegner.take() {
                            self.leute[i].loest = 2.;
                            if let Some(z) = self.leute.iter_mut().find(|x| x.id == g) {
                                (z.gegner, z.haltung, z.seit) = (None, Haltung::Stehen, 0.);
                            }
                        }
                        let plan = std::mem::take(&mut self.leute[i].plan);
                        self.merke(&plan, -1);
                        self.leute[i].pfad_verwerfen();
                    }
                }
            }
        }
        for k in leer.into_iter().rev() {
            self.hinterlassen(self.banden[k].id);
            let mut b = self.banden.remove(k);
            self.feuer_aus_im_wald(&b);
            // The fire and the two logs are on the map even before the first rest.
            if b.lager.is_some() || !b.dieb {
                self.hof_geaendert();
            }
            if b.rast || b.hort.summe() > 0 {
                self.hort_zu_ende(&mut b);
                continue;
            }
            if b.truhe > 0 {
                self.geschichte.wehrlos += 1;
            }
            let gefallen: Vec<Ort> = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id) && m.tot().is_some()).map(|m| m.ort).collect();
            // Whoever was announced is also seen off, unless somebody has told it already.
            let leer = b.verkuendet && !b.abgezogen && b.lager.is_none() && b.beute == 0 && b.truhe <= 0;
            if (!gefallen.is_empty() || leer) && !self.alarm() {
                if b.herr.is_none() && b.land.is_none() {
                    self.melde(Was::Sieg(b.koepfe), b.start);
                }
                // Relief: whoever stood there throws up the arms, one a little later than the other.
                for i in 0..self.leute.len() {
                    let m = &self.leute[i];
                    if !self.ist_wache(m) || m.tot().is_some() || m.gegner.is_some() || m.drin.is_some() || gefallen.iter().all(|&o| abstand(m.ort, o) > 24.) {
                        continue;
                    }
                    let (atem, freude) = (self.zufall.zwischen(0.3, 1.4), self.zufall.zwischen(2.4, 4.4));
                    let plan = std::mem::take(&mut self.leute[i].plan);
                    self.merke(&plan, -1);
                    let m = &mut self.leute[i];
                    m.pfad_verwerfen();
                    m.plan.extend([Tun::Tu(Haltung::Stehen, atem, Wirkung::Nichts), Tun::Tu(Haltung::Jubeln, freude, Wirkung::Nichts)]);
                }
            }
            if b.lager.is_none() && !b.dieb {
                self.nach_dem_kampf(gefallen.len(), b.gegenwehr, b.beute);
                // Who was seen turning round has been told of already; only the dead are news in the morning.
                if b.beute == 0 && b.truhe <= 0 && !(b.abgezogen && gefallen.is_empty()) {
                    let alt = self.geschichte.nachtwerk.unwrap_or_default();
                    let n = gefallen.len() as u16;
                    self.geschichte.nachtwerk = Some((alt.0 + n, alt.1 + b.koepfe.saturating_sub(n)));
                    self.geschichte.tagwerk = (8. ..20.).contains(&self.stunde());
                }
            }
            if let Some(g) = b.lager {
                self.erwerben(g);
            }
        }
    }
    /// Where a guard can really stand when sent to this spot: there, or on the nearest ground people can walk to.
    pub fn postenplatz(&self, ort: Ort) -> Result<Ort, bauen::Nein> {
        // The map keeps one connected piece and closes the rest: open means one gets there. The pointer asks this many times a second.
        let nah = |weit: i32| {
            let felder = (-weit..=weit).flat_map(|j| (-weit..=weit).map(move |i| [ort[0] + i as f32, ort[1] + j as f32]));
            felder.filter_map(|p| self.land.feld(p)).filter(|&f| self.karte.kosten[f] > 0).map(|f| self.land.ort(f)).min_by(|a, b| abstand(*a, ort).total_cmp(&abstand(*b, ort)))
        };
        // On arrival a few steps more or less do not matter, and a camp keeps its own spot.
        match nah(2).filter(|&p| abstand(p, ort) < 2.4).map(|_| ort).or_else(|| nah(UMWEG)) {
            Some(p) => Ok(p),
            None if self.land.y(ort) < 0.4 => Err(bauen::Nein::Wasser),
            None => Err(bauen::Nein::KeinWeg),
        }
    }
    /// Orders from before anybody looked where they led.
    pub(crate) fn posten_pruefen(&mut self) {
        for i in 0..self.leute.len() {
            let Some(o) = self.leute[i].posten else { continue };
            let neu = self.postenplatz(o).ok();
            if neu != Some(o) {
                (self.leute[i].posten, self.leute[i].marsch) = (neu, neu.is_some());
            }
        }
    }
    pub(crate) fn wache_senden(&mut self, ids: &[u32], ort: Option<Ort>) {
        self.alarmposten.retain(|i| !ids.contains(i));
        if ort.is_some() && self.alarm() {
            self.alarmposten.extend(ids);
        }
        for i in 0..self.leute.len() {
            if ids.contains(&self.leute[i].id) && self.ist_wache(&self.leute[i]) {
                (self.leute[i].posten, self.leute[i].ziel, self.leute[i].marsch) = (ort, None, ort.is_some());
                // An order counts now, not after the fight.
                if ort.is_some() {
                    self.loesen(i);
                }
                if self.leute[i].gegner.is_none() && self.leute[i].hoch <= 0. {
                    let plan = std::mem::take(&mut self.leute[i].plan);
                    self.merke(&plan, -1);
                    self.leute[i].pfad_verwerfen();
                    self.leute[i].drin = None;
                }
            }
        }
    }
}
