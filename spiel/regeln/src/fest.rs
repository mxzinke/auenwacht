//! A feast is an evening on one spot: planned, built up, a toast or a wedding in the middle, then everybody goes home.
use crate::bauen::Art::*;
use crate::festzeit::{Festzeit, festzeit};
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wer, Wirkung};
use crate::reigen::TANZBODEN;
use crate::vorfall::Sache;
use crate::welt::Was;
use crate::{Ort, TAG, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Anlass {
    Rang,
    /// The first tower of the castle stands.
    Turm,
    /// The lord opens a barrel.
    Wein,
    Markt,
    /// A fiddler came through.
    Spielmann,
    Hochzeit,
    /// The robbers are gone, the beer is still there.
    Sieg,
    /// Players, guests from all around, and the lord pays.
    Kirchweih,
    /// A feud is over, and whoever began it pays for nothing but likes the beer.
    Friede,
    /// The first stone of the church is laid, its bells ring for the first time, and the day of an imperial town.
    Grundstein,
    Kirchweihe,
    Reichstag,
    /// It is the day for it: May tree, midsummer, harvest home.
    Kalender,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Festding {
    Feuer,
    Stamm,
    Tisch,
    Fahne,
    Maibaum,
    Laterne,
    Buehne,
    Kette,
    /// Midsummer: more wood than one carries, and wreaths of flowers on poles.
    Grossfeuer,
    Kranzpfahl,
    /// Harvest: the crown of ears, sheaves and pumpkins at its foot.
    Krone,
    Gaben,
    /// Before Christmas: a fir from our own wood, and booths with somebody behind the counter.
    Tanne,
    Bude,
}
/// Something that stands there for one evening, once somebody has put it up. How that goes: festbau.rs.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Aufbau {
    pub was: Festding,
    pub ort: Ort,
    pub dreh: f32,
    pub da: bool,
    /// Loads that have been brought, and how much of it is built: 0 nothing, 1 all of it.
    #[serde(default)]
    pub geholt: u8,
    #[serde(default)]
    pub stand: f32,
    /// A ladder leans here.
    #[serde(default)]
    pub leiter: Option<u8>,
    /// Seconds they have been dancing round it, below 0 they rest.
    #[serde(default)]
    pub reigen: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feier {
    pub id: u32,
    pub anlass: Anlass,
    /// Follows from the day it begins, and stays until the last pole is down.
    #[serde(default)]
    pub zeit: Option<Festzeit>,
    /// It has had its first evening and stays for the next one, open all day.
    #[serde(default)]
    pub steht: bool,
    /// The middle, where the couple stands and the toast is given.
    pub ort: Ort,
    pub ab: f64,
    pub bis: f64,
    pub dinge: Vec<Aufbau>,
    /// Where the music plays when there is no stage.
    pub musik: Ort,
    pub paar: Option<(u32, u32)>,
    /// What is drunk or eaten, and how much of it has been carried there.
    pub ware: Option<(Ware, u16)>,
    pub gebracht: u16,
    pub laeuft: bool,
    /// When everybody cheered.
    pub hoch: Option<f64>,
    /// The great fire burns, and until then somebody lays on: johanni.rs.
    #[serde(default)]
    pub feuer: Option<f64>,
    /// It is over, the last ones take down what stands there.
    #[serde(default)]
    pub raeumt: bool,
    /// What stands there is left from a feast of another season: down with it first, then this one is put up.
    #[serde(default)]
    pub altes: bool,
    /// Who puts it up and takes it down.
    #[serde(default)]
    pub trupp: Vec<u32>,
    /// The houses its things come from, and how far one walks from there.
    #[serde(default)]
    pub lager: Vec<(u32, f32)>,
}
impl Feier {
    /// What stands there comes down.
    pub(crate) fn baut_ab(&self) -> bool {
        self.raeumt || self.altes
    }
}
/// Work ends early on such a day: everybody comes while there is still light.
pub const BEGINN: f32 = 17.;
/// Below this many people a feast is put up with less.
pub(crate) const KLEIN: usize = 30;
pub const SCHLUSS: f32 = 22.4;
/// How far apart two stand who dance together.
const PAAR: f32 = 0.85;
const KREIS: f32 = 6.2;

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
fn um(o: Ort, w: f32, r: f32) -> Ort {
    [o[0] + r * w.sin(), o[1] + r * w.cos()]
}
fn richtung(von: Ort, nach: Ort) -> f32 {
    (nach[0] - von[0]).atan2(nach[1] - von[1])
}
impl Welt {
    /// The feast that is going on right now.
    pub fn feiert(&self) -> Option<&Feier> {
        self.feier.as_ref().filter(|f| f.laeuft)
    }
    /// For tests and trials.
    pub fn feste(&mut self, anlass: Anlass) {
        self.feste_feiern(anlass);
    }
    /// Plans a feast for this evening, or for the next one when it is too late for that. One at a time.
    pub(crate) fn feste_feiern(&mut self, anlass: Anlass) {
        self.feier_fuer(anlass, None, None);
    }
    /// True if it still happens today.
    pub(crate) fn feier_fuer(&mut self, anlass: Anlass, paar: Option<(u32, u32)>, ware: Option<(Ware, u16)>) -> bool {
        let h = self.stunde();
        let heute = h < 20.;
        // What still stands from the last one is used again.
        let rest = self.feier.take_if(|f| f.raeumt);
        if let Some(f) = &mut self.feier {
            // Two reasons, one feast.
            if paar.is_some() {
                (f.paar, f.ware, f.gebracht, f.anlass) = (paar, ware, 0, Anlass::Hochzeit);
                f.hoch = None;
            }
            return self.zeit + 0.5 * TAG as f64 > f.ab;
        }
        let wann = if h < BEGINN {
            BEGINN - h
        } else if heute {
            0.
        } else {
            BEGINN + 24. - h
        };
        let ab = self.zeit + (wann / 24. * TAG) as f64;
        self.naechste += 1;
        let ort = rest.as_ref().map_or_else(|| self.festmitte(), |f| f.ort);
        let bis = self.schluss(ab);
        // What stands there already is not carried away for one evening, unless it belongs to another season.
        let neu = Some(festzeit((ab / TAG as f64) as u32));
        let altes = rest.as_ref().is_some_and(|f| f.zeit.is_some() && f.zeit != neu && !f.dinge.is_empty());
        let zeit = if altes { neu } else { rest.as_ref().map_or(neu, |f| f.zeit) };
        let (dinge, musik, feuer) = rest.map_or((vec![], ort, None), |f| (f.dinge, f.musik, f.feuer));
        self.feier = Some(Feier {
            id: self.naechste,
            anlass,
            zeit,
            steht: false,
            ort,
            ab,
            bis,
            dinge,
            musik,
            paar,
            ware,
            gebracht: 0,
            laeuft: false,
            hoch: None,
            feuer,
            raeumt: false,
            altes,
            trupp: vec![],
            lager: vec![],
        });
        if wann <= 0. && !altes {
            self.fest_beginnt();
        }
        heute
    }
    fn schluss(&self, ab: f64) -> f64 {
        let tag = TAG as f64;
        (ab / tag).floor() * tag + (SCHLUSS / 24. * TAG) as f64
    }
    /// Where everybody meets: in front of the stage, or wherever there is most room near the well.
    fn festmitte(&self) -> Ort {
        if let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) {
            return b.neben_buehne(self.land.strasse(), 0., 3.3);
        }
        let c = crate::hof::PLATZ;
        let nah = self.land.baeume.iter().filter(|b| abstand(b.ort, c) < 46.).map(|b| b.ort).collect::<Vec<_>>();
        let wert = |o: Ort| {
            let frei = |q: Ort| self.karte.gut(q) && !nah.iter().any(|&b| abstand(b, q) < 1.);
            let n = (0..48).filter(|&k| frei(um(o, k as f32 * 2.399, (k as f32 / 48.).sqrt() * (KREIS + 0.8)))).count();
            let kern = (0..8).all(|k| frei(um(o, k as f32 * 0.785, 1.6)));
            n as f32 / 48. + kern as u8 as f32 - 0.016 * abstand(o, c)
        };
        (0..260).map(|k| um(c, k as f32 * 2.399, (k as f32).sqrt() * 1.9)).max_by(|a, b| wert(*a).total_cmp(&wert(*b))).unwrap_or(c)
    }
    pub fn festplatz(&self) -> Ort {
        self.feier.as_ref().map_or_else(|| self.festmitte(), |f| f.ort)
    }
    /// Fire, barrels and flags round the middle, each where it leaves room for the dancers.
    fn festplan(&self, o: Ort, zeit: Festzeit) -> (Vec<Aufbau>, Ort) {
        if let Some(v) = self.marktbau(zeit) {
            return (v, o);
        }
        let mut v: Vec<Aufbau> = vec![];
        let platz = |v: &[Aufbau], p: Ort, r: f32| {
            (0..8).all(|k| self.karte.gut(um(p, k as f32 * 0.785, r)))
                && self.karte.gut(p)
                && self.bauten.iter().all(|b| b.art == Weg || abstand(b.tuer(), p) > r + 1.4)
                && self.land.baeume.iter().all(|b| abstand(b.ort, p) > r + 0.6)
                && v.iter().all(|a| abstand(a.ort, p) > r + if a.was == Festding::Maibaum { TANZBODEN + 0.3 } else { 1.3 })
        };
        // The fire lies behind the middle as one mostly looks at it.
        let wohin = |v: &mut Vec<Aufbau>, was: Festding, w: f32, r: f32, luft: f32| {
            let ort = (0..16).map(|k| w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.3 } else { -0.3 }).flat_map(|w| [um(o, w, r), um(o, w, r + 0.8)]).find(|&p| platz(v, p, luft));
            if let Some(ort) = ort {
                v.push(Aufbau::neu(was, ort, if was.baum() { self.baumlage(ort, o, if was == Festding::Maibaum { v } else { &[] }) } else { richtung(ort, o) }));
            }
        };
        let gross = zeit == Festzeit::Johanni;
        let (feuer, luft, sitz) = if gross { (Festding::Grossfeuer, 1.7, 0.7) } else { (Festding::Feuer, 1.1, 0.) };
        wohin(&mut v, feuer, std::f32::consts::PI, 4.7 + sitz, luft);
        if let Some(f) = v.first().copied() {
            for d in [0.9f32, -0.9, std::f32::consts::PI] {
                let p = um(f.ort, f.dreh + d, crate::nachtleben::STAMMKREIS + sitz);
                if platz(&[], p, 0.7) {
                    v.push(Aufbau::neu(Festding::Stamm, p, richtung(p, f.ort)));
                }
            }
        }
        match self.festmitte_ding(zeit, o) {
            was @ Festding::Tanne => wohin(&mut v, was, 1.9, 6.8, 2.1),
            // With room to dance around it, further out if need be, and where there is none at least somewhere.
            was @ Festding::Maibaum => {
                for (r, luft) in [(6.2, TANZBODEN), (7.8, TANZBODEN), (6., 1.2)] {
                    if v.iter().all(|a| a.was != was) {
                        wohin(&mut v, was, 1.9, r, luft);
                    }
                }
            }
            was @ Festding::Krone => wohin(&mut v, was, 1.9, 6., 1.2),
            _ => {}
        }
        let (r, luft) = if zeit == Festzeit::Weihnacht { (5.8, 1.7) } else { (5.2, 0.9) };
        wohin(&mut v, zeit.tisch(), 1.2, r, luft);
        wohin(&mut v, zeit.tisch(), -1.3, r, luft);
        if let Some(was) = zeit.beiwerk().filter(|w| *w != Festding::Laterne) {
            // What is given for thanks lies to both sides of the crown.
            let seiten = if was == Festding::Gaben { [1.55, 2.25] } else { [0.1, -0.4] };
            seiten.into_iter().for_each(|w| wohin(&mut v, was, w, 5.6, 0.6));
        }
        wohin(&mut v, Festding::Laterne, 0.5, 4.8, 0.4);
        // A handful of people have houses to build as well: one lantern and one flag will do.
        if self.einwohner() >= KLEIN {
            wohin(&mut v, Festding::Laterne, -0.6, 4.8, 0.4);
            wohin(&mut v, Festding::Laterne, -2., 4.8, 0.4);
            wohin(&mut v, Festding::Fahne, 2.4, 6.6, 0.5);
        }
        wohin(&mut v, Festding::Fahne, -2.3, 6.6, 0.5);
        let musik = [-2.2f32, 2.3, -1.9, 1.7, 0.].map(|w| um(o, w, 3.9)).into_iter().find(|&p| platz(&v, p, 0.6)).unwrap_or(um(o, -2.2, 3.));
        (v, musik)
    }
    /// Where it will be and what will stand there. What was free yesterday may be a building site today.
    fn fest_einrichten(&mut self) {
        if self.feier.as_ref().is_none_or(|f| !f.dinge.is_empty()) {
            return;
        }
        let ort = self.festmitte();
        // An alarm may have put it off into another season.
        let zeit = festzeit((self.uhr().max(self.feier.as_ref().map_or(0., |f| f.ab)) / TAG as f64) as u32);
        let (dinge, musik) = self.festplan(ort, zeit);
        if let Some(f) = &mut self.feier {
            (f.ort, f.dinge, f.musik, f.zeit) = (ort, dinge, musik, Some(zeit));
        }
    }
    fn fest_beginnt(&mut self) {
        self.fest_einrichten();
        let bis = self.schluss(self.zeit);
        let Some(f) = &mut self.feier else { return };
        (f.bis, f.laeuft) = (bis, true);
        let (ort, trupp) = (f.ort, f.trupp.clone());
        let (anlass, steht) = (f.anlass, f.steht);
        self.fest = ((bis - self.zeit) / TAG as f64 * 24.) as f32;
        self.geschichte.feste += !steht as u32;
        self.geschichte.letztes_fest = self.tag();
        // The rank and the tower have messages of their own.
        if !matches!(anlass, Anlass::Rang | Anlass::Turm) && !steht {
            self.melde(Was::Fest, ort);
            self.nachspiel_fest(matches!(anlass, Anlass::Wein | Anlass::Kirchweih));
        }
        // Tools down, but for those who still hammer at the stage, and whoever is in the middle of a story finishes it first. So does the one at the bell rope: it rings the feast in.
        let am_seil = self.glockenlaeuter().map(|m| m.id);
        let erzaehlt = |m: &Mensch| self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id));
        for id in self
            .dorf()
            .filter(|m| m.drin.is_none() && self.gast(m) && !trupp.contains(&m.id) && !erzaehlt(m) && Some(m.id) != am_seil && !self.am_hackklotz(m))
            .map(|m| m.id)
            .collect::<Vec<_>>()
        {
            self.rufe(id, vec![]);
        }
    }
    /// While the woodpile is low the axes stay at the block until dusk, whatever is being celebrated.
    pub(crate) fn am_hackklotz(&self, m: &Mensch) -> bool {
        self.holz_knapp() && self.arbeitszeit() && m.arbeit.and_then(|id| self.bau(id)).is_some_and(|b| b.art == crate::Art::Holzfaeller)
    }
    /// Who comes. The guards stay at their post, the sick in bed, and who mourns does not dance.
    pub(crate) fn gast(&self, m: &Mensch) -> bool {
        !m.krank() && m.tot().is_none() && !self.ist_wache(m) && self.haushalt(m.haushalt).is_none_or(|h| h.trauer() < 0.6 && !h.koffer())
    }
    /// How many of those who could come are there.
    pub fn festgaeste(&self) -> (usize, usize) {
        let Some(f) = &self.feier else { return (0, 0) };
        let alle: Vec<_> = self.dorf().filter(|m| self.gast(m)).collect();
        (alle.iter().filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < KREIS + 4.).count(), alle.len())
    }
    /// A little later, or tomorrow.
    fn festaufschub(&self) -> f64 {
        (if self.stunde() > 19.5 { (24. + BEGINN - self.stunde()) / 24. * TAG } else { 20. }) as f64
    }
    /// Once a second.
    pub(crate) fn fest_sekunde(&mut self) {
        if self.feier.is_none() && self.fest > 0. {
            // Saves from before a feast had a plan.
            let bis = self.zeit + (self.fest.min(24.) / 24. * TAG) as f64;
            self.feste_feiern(Anlass::Wein);
            let schluss = self.schluss(self.zeit);
            if let Some(f) = &mut self.feier {
                f.bis = bis.min(schluss);
            }
        }
        self.festbau_sekunde();
        self.johannisfeuer();
        self.reigen_sekunde();
        let Some(f) = self.feier.clone() else { return };
        if f.baut_ab() {
            let leer = f.dinge.iter().all(|a| a.geholt == 0 && a.leiter.is_none());
            if leer && f.raeumt {
                self.feier = None;
            } else if !leer && self.festwach() && !self.alarm() {
                self.trupp_rufen(&f);
            }
            let (spaeter, zeit) = (self.festaufschub(), self.zeit);
            self.naechste += (leer && f.altes) as u32;
            if let Some(f) = self.feier.as_mut().filter(|f| f.altes) {
                if leer {
                    // Whoever still carries the last pole home has nothing to do with the new ones.
                    f.id = self.naechste;
                    f.dinge.clear();
                    f.trupp.clear();
                    f.altes = false;
                    f.feuer = None;
                } else if zeit >= f.ab {
                    f.ab += spaeter;
                }
            }
            return;
        }
        let fertig = f.dinge.iter().all(|a| a.fertig() && a.leiter.is_none());
        if !self.alarm() && self.zeit >= f.ab - self.vorlauf() && (f.dinge.is_empty() || !fertig) {
            self.fest_einrichten();
            if let Some(f) = self.feier.clone() {
                self.trupp_rufen(&f);
            }
        } else if fertig && let Some(f) = &mut self.feier {
            f.trupp.clear();
        }
        if !f.laeuft {
            if self.zeit < f.ab {
                return;
            }
            if self.alarm() {
                // Not with the enemy at the gate.
                let warte = self.festaufschub();
                self.feier.as_mut().unwrap().ab += warte;
                return;
            }
            return self.fest_beginnt();
        }
        if self.zeit >= f.bis {
            self.fest = 0.;
            let bleibt = f.zeit == Some(Festzeit::Weihnacht) && festzeit(self.tag() + 1) == Festzeit::Weihnacht;
            let morgen = (self.tag() + 1) as f64 * TAG as f64 + (BEGINN / 24. * TAG) as f64;
            if let Some(f) = &mut self.feier {
                (f.laeuft, f.raeumt) = (false, !bleibt);
                f.trupp.clear();
                if bleibt {
                    (f.ab, f.bis, f.hoch, f.paar, f.ware, f.gebracht) = (morgen, morgen + 1., None, None, None, 0);
                    (f.anlass, f.steht) = (Anlass::Markt, true);
                }
            }
            // Whoever dances on is told.
            // Not those in the middle of a story of their own.
            for id in self.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < 12. && !self.ist_wache(m) && !self.erzaehlt(m)).map(|m| m.id).collect::<Vec<_>>() {
                self.rufe(id, vec![tu(Haltung::Winken, 1.6)]);
            }
            return;
        }
        self.fest = ((f.bis - self.zeit) / TAG as f64 * 24.) as f32;
        let seit = self.her(f.ab);
        if f.hoch.is_none() && !self.alarm() {
            let (da, alle) = self.festgaeste();
            let paar = f.paar.is_none_or(|(a, b)| [a, b].iter().all(|&i| self.wer(i).is_some_and(|m| m.pfad().is_empty() && m.drin.is_none() && abstand(m.ort, f.ort) < 1.)));
            let fass = f.ware.is_none_or(|(_, n)| f.gebracht >= n);
            let genug = da * 10 >= alle * 7;
            if seit > 30. && paar && (genug && fass || seit > 62.) || seit > 150. {
                self.hochrufen(f);
            }
        }
    }
    /// The moment everybody came for.
    fn hochrufen(&mut self, f: Feier) {
        if let Some(f) = &mut self.feier {
            f.hoch = Some(self.zeit);
        }
        let mut mitte = vec![];
        if let Some((a, b)) = f.paar.filter(|&(a, b)| [a, b].iter().all(|&i| self.wer(i).is_some_and(|m| m.tot().is_none()))) {
            let name = |id: u32| self.wer(id).map_or(String::new(), |m| m.name.clone());
            let namen = format!("{} und {}", name(a), name(b));
            self.trauung(a, b);
            for id in [a, b] {
                self.danke_mensch(id, 0.4);
            }
            self.melde(Was::Ausgang(Sache::Hochzeit, namen, 1), f.ort);
            self.in_die_arme(b, a);
            mitte = vec![a, b];
        }
        for (id, ort) in self
            .leute
            .iter()
            .filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < KREIS + 5. && self.gast(m) && !mitte.contains(&m.id))
            .map(|m| (m.id, m.ort))
            .collect::<Vec<_>>()
        {
            if abstand(ort, f.ort) < 0.3 || self.spielleute().contains(&Some(id)) {
                continue;
            }
            // Not all at once, that would be a drill.
            let spaet = (id * 7 % 10) as f32 * 0.15;
            let danach = [tu(Haltung::Winken, 2.45), tu(Haltung::Lachen, 1.84), tu(Haltung::Jubeln, 2.4)][id as usize % 3].clone();
            self.rufe(id, vec![Tun::Schau(f.ort), tu(Haltung::Stehen, 0.2 + spaet), tu(Haltung::Jubeln, 4.8), danach]);
        }
    }
    /// Barrels and bread for the couple.
    pub(crate) fn fest_traegt(&mut self, p: &mut VecDeque<Tun>) -> bool {
        let Some(f) = &self.feier else { return false };
        let Some((w, n)) = f.ware else { return false };
        let ort = f.dinge.iter().find(|a| matches!(a.was, Festding::Tisch | Festding::Bude)).map_or(um(f.ort, 1.2, 4.4), |a| a.ort);
        let (id, mitte) = (f.id, f.ort);
        let gehen: u16 = self.leute.iter().flat_map(|m| &m.plan).map(|t| if let Tun::Tu(_, _, Wirkung::Uebergabe(i, k)) = t { if *i == id { *k } else { 0 } } else { 0 }).sum();
        let fehlt = n.saturating_sub(f.gebracht + gehen);
        // An hour before, not at noon: beer in the sun does nobody any good.
        if fehlt == 0 || self.zeit < f.ab - (TAG / 12.) as f64 {
            return false;
        }
        let Some((s, von, da)) = self.quelle(ort, w, 1, None) else { return false };
        let k = da.min(w.last()).min(fehlt);
        self.hole(p, s, von, w, k);
        let hin = um(ort, richtung(ort, mitte) + self.zufall.zwischen(-0.9, 0.9), 1.3);
        p.extend([Tun::Geh(hin), Tun::Schau(ort), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(id, k))]);
        true
    }
    /// What a guest does next. False for whoever is not one.
    pub(crate) fn fest_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.festgriff(m, p) {
            return true;
        }
        let Some(f) = self.feiert().cloned() else { return false };
        let jung = m.wer == Wer::Kind;
        // One after the other they get tired, the small ones first.
        let geht = f.bis - ((if jung { 1.3 } else { 0. } + (m.id % 6) as f32 * 0.09) / 24. * TAG) as f64;
        if self.zeit > geht || self.alarm() || !self.gast(m) || self.am_hackklotz(m) || self.bedroht(m.ort, 14.).is_some() {
            return false;
        }
        if let Some((a, b)) = f.paar.filter(|x| x.0 == m.id || x.1 == m.id) {
            return self.brautpaar(m, &f, if a == m.id { (b, -1.) } else { (a, 1.) }, p);
        }
        // Bread for the shelf at home first, that is quickly done.
        if !jung && (self.regal_leer(m.haushalt) || self.ofen_leer(m.haushalt)) && self.besorgung(m, p) {
            return true;
        }
        // The beer the lord has given his word for comes before the dance: tomorrow nobody would think of it.
        if !jung && m.fuhre == Fuhre::Hand && m.traegt().is_none() && self.wort_bier(m) && self.schankplatz(m, p) {
            return true;
        }
        if !jung && self.fest_traegt(p) {
            return true;
        }
        self.feiern(m, &f, p);
        true
    }
    /// Side by side in the middle; married, they dance first.
    fn brautpaar(&mut self, m: &Mensch, f: &Feier, (wer, seite): (u32, f32), p: &mut VecDeque<Tun>) -> bool {
        let platz = |s: f32, l: f32| [f.ort[0] + s * l / 2., f.ort[1]];
        let weit = if f.hoch.is_some() { PAAR } else { 1.12 };
        let ort = platz(seite, weit);
        if abstand(m.ort, ort) > 0.12 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(platz(-seite, weit)));
        let da = self.wer(wer).is_some_and(|x| abstand(x.ort, f.ort) < 1.5);
        match f.hoch {
            Some(t) if self.her(t) < 95. => p.push_back(tu(if da { Haltung::Tanzen } else { Haltung::Winken }, if da { 14. } else { 2. })),
            Some(_) => {
                p.clear();
                self.feiern(m, f, p);
            }
            None if self.zufall.zahl() < 0.4 => {
                let w = self.zufall.zwischen(-1., 1.);
                p.extend([Tun::Schau(um(f.ort, w, 5.)), tu(Haltung::Winken, 2.45)]);
            }
            None => p.push_back([tu(Haltung::Reden, 4.), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 3.)][self.zufall.unter(3)].clone()),
        }
        true
    }
    /// Onto the stage, or beside the fire where there is none, facing the dancers.
    pub(crate) fn auftritt(&self, m: &Mensch, x: f32, p: &mut VecDeque<Tun>) {
        // The boards want nailing down first.
        let steht = self.buehne.is_some();
        let (ort, vorn) = match (self.buehnenplatz(), &self.feier) {
            (Some((o, w)), _) => {
                let (s, c) = w.sin_cos();
                let auf = |z: f32| [o[0] + x * c + z * s, o[1] - x * s + z * c];
                (auf(if steht { 0.3 } else { 3.8 }), auf(8.))
            }
            (_, Some(f)) => {
                let w = richtung(f.musik, f.ort);
                let quer = |z: f32| [f.musik[0] + x * w.cos() + z * w.sin(), f.musik[1] - x * w.sin() + z * w.cos()];
                (quer(0.), quer(4.))
            }
            _ => (m.ort, um(m.ort, m.blick, 3.)),
        };
        if abstand(m.ort, ort) > 0.5 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(vorn));
    }
    /// The squares of the map lie crosswise to most booths, so one of them has to be found that the counter leaves free.
    fn hinter_der_theke(&self, a: &Aufbau) -> Option<Ort> {
        [[0.1, -0.2], [-0.4, -0.25], [0.5, -0.25], [0., -0.5], [-0.6, -0.5], [0.6, -0.5]].into_iter().map(|p| a.welt(p)).find(|&o| self.karte.frei(o))
    }
    /// Somebody has to stand behind the counter, one after the other.
    fn budendienst(&self, m: &Mensch, f: &Feier, p: &mut VecDeque<Tun>) -> bool {
        if m.wer == Wer::Kind || f.paar.is_some_and(|(a, b)| a == m.id || b == m.id) {
            return false;
        }
        let steht = |o: Ort| {
            self.leute.iter().any(|x| {
                x.id != m.id
                    && x.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Verkaufen, ..)))
                    && (abstand(x.ort, o) < 1.1 || x.plan.iter().any(|t| matches!(t, Tun::Geh(z) if abstand(*z, o) < 1.1)))
            })
        };
        let frei = f.dinge.iter().filter(|a| a.was == Festding::Bude && a.fertig() && !steht(a.innen())).filter_map(|a| Some((self.hinter_der_theke(a)?, a.ort, a.dreh)));
        let Some((o, hier, w)) = frei.min_by(|a, b| abstand(a.0, m.ort).total_cmp(&abstand(b.0, m.ort))) else { return false };
        p.extend([Tun::Geh(o), Tun::Schau(um(hier, w, 3.)), tu(Haltung::Verkaufen, 26.)]);
        true
    }
    /// The candles, the stars, and how high it is. In autumn the crown, and what lies below it.
    fn vor_der_tanne(&mut self, m: &Mensch, f: &Feier, p: &mut VecDeque<Tun>) -> bool {
        let Some(a) = f.dinge.iter().find(|a| matches!(a.was, Festding::Tanne | Festding::Krone) && a.fertig()) else { return false };
        let von = richtung(a.ort, f.ort) + self.zufall.zwischen(-0.9, 0.9);
        let Some(o) = (0..8)
            .map(|k| um(a.ort, von + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.4 } else { -0.4 }, if a.was == Festding::Tanne { 3.1 } else { 2.7 }))
            .find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o))
        else {
            return false;
        };
        p.push_back(if m.wer == Wer::Kind { Tun::Renn(o) } else { Tun::Geh(o) });
        p.extend([Tun::Schau(a.ort), tu(Haltung::Staunen, 5.), tu([Haltung::Zeigen, Haltung::Lachen, Haltung::Winken][m.id as usize % 3], 2.4)]);
        true
    }
    /// The market before Christmas is open all day: whoever has time buys something hot and looks at the tree.
    pub(crate) fn weihnachtsmarkt(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(f) = self.feier.as_ref().filter(|f| f.zeit == Some(Festzeit::Weihnacht) && !f.laeuft && !f.baut_ab()).cloned() else { return false };
        if !(8.5..22.).contains(&self.stunde()) || self.alarm() || !self.gast(m) || !f.dinge.iter().any(|a| a.was == Festding::Bude && a.fertig()) {
            return false;
        }
        if self.budendienst(m, &f, p) {
            return true;
        }
        let z = self.zufall.zahl();
        if z > 0.6 {
            return false;
        }
        if m.wer == Wer::Kind || z < 0.15 {
            return self.vor_der_tanne(m, &f, p);
        }
        let hier = f
            .dinge
            .iter()
            .filter(|a| a.was == Festding::Bude && a.fertig())
            .flat_map(Aufbau::theke)
            .filter(|x| self.karte.frei(x.0) && self.feste_baenke().iter().all(|b| b.abstand(x.0) > 0.34) && self.frei_fuer(m.id, x.0));
        let Some((o, dort)) = hier.min_by(|a, b| abstand(a.0, m.ort).total_cmp(&abstand(b.0, m.ort))) else { return false };
        p.extend([Tun::Geh(o), Tun::Schau(dort), tu([Haltung::Trinken, Haltung::Essen][self.zufall.unter(2)], 8.)]);
        p.push_back([tu(Haltung::Reden, 6.), tu(Haltung::Lachen, 1.84), tu(Haltung::Zeigen, 3.26)][self.zufall.unter(3)].clone());
        true
    }
    /// Dance, drink, sit by the fire, eat something in between.
    fn feiern(&mut self, m: &Mensch, f: &Feier, p: &mut VecDeque<Tun>) {
        let platz = f.ort;
        let jung = m.wer == Wer::Kind;
        if f.zeit == Some(Festzeit::Weihnacht) && self.budendienst(m, f, p) {
            return;
        }
        // Flute and juggler, the others around them.
        if let Some(k) = self.spielleute_mit(Some(m)).iter().position(|x| *x == Some(m.id)) {
            self.auftritt(m, 0.8 - 1.6 * k as f32, p);
            p.push_back(tu([Haltung::Musizieren, Haltung::Jonglieren][k], 36.));
            return;
        }
        let r = 2.3 + (m.id % 4) as f32 * 0.85 + (self.leute.len() / 60) as f32;
        let mut w = m.id as f32 * 2.4 + self.zufall.zahl();
        // Nobody dances on the stage, behind it or on a counter, nor with the arms round the post of a stand.
        let bude = |o: Ort| f.dinge.iter().any(|a| a.was == Festding::Bude && abstand(a.ort, o) < 2.);
        let luftig = |w: &Welt, o: Ort| {
            w.feste_baenke().iter().all(|b| b.abstand(o) > 0.85)
                && !w.zu_heiss(o)
                && !bude(o)
                && !w.im_reigen(o)
                && (0..8).all(|k| w.karte.frei(um(o, k as f32 * 0.785, 0.9)))
                && w.buehnenplatz().is_none_or(|b| abstand(b.0, o) >= 3.4)
        };
        let mut ort = um(platz, w, r);
        // Where the ring is full, one stands a step further out.
        for k in 1..48 {
            if luftig(self, ort) && self.frei_fuer(m.id, ort) {
                break;
            }
            w += 0.4;
            ort = um(platz, w, r + 0.85 * (k / 16) as f32);
        }
        let fern = abstand(m.ort, platz) > KREIS + 2.5;
        let paar = f.paar.filter(|_| f.hoch.is_none_or(|t| self.her(t) < 95.));
        // Until the great moment one stands around the middle and looks.
        if f.hoch.is_none() {
            if fern || abstand(m.ort, platz) < 2.2 || !luftig(self, m.ort) {
                p.push_back(if jung { Tun::Renn(ort) } else { Tun::Geh(ort) });
            }
            p.push_back(Tun::Schau(platz));
            let was = if jung { [Haltung::Spielen, Haltung::Staunen, Haltung::Winken] } else { [Haltung::Stehen, Haltung::Reden, Haltung::Winken] };
            p.push_back(tu(was[self.zufall.unter(3)], 4.));
            return;
        }
        if paar.is_none() && self.zum_reigen(m, f, p) {
            return;
        }
        let abends = self.stunde() > 18.2 && !m.tagwerk.abend;
        if jung && self.zufall.zahl() < 0.5 && self.vor_der_tanne(m, f, p) {
            return;
        }
        if jung {
            // Once round everybody.
            let n = self.zufall.unter(4);
            for k in 0..=n {
                let o = um(platz, w + k as f32 * 0.9, KREIS + 1. - (k % 2) as f32);
                if self.karte.frei(o) && !bude(o) && !self.zu_heiss(o) {
                    p.push_back(Tun::Renn(o));
                }
            }
            // No way round: then at least away from the heat.
            if self.zu_heiss(m.ort) && !p.iter().any(|t| matches!(t, Tun::Renn(_))) {
                p.push_back(Tun::Renn(ort));
            }
            p.push_back(Tun::Schau(platz));
            p.push_back(tu([Haltung::Spielen, Haltung::Tanzen, Haltung::Lachen][self.zufall.unter(3)], 5.));
            return;
        }
        let z = self.zufall.zahl();
        // A log by the fire, a bench, or standing at a barrel.
        if abends || z < 0.1 {
            let feuer = f.dinge.iter().filter(|a| a.fertig() && a.was == Festding::Stamm).flat_map(|a| {
                let hin = um(a.ort, a.dreh, 4.);
                [-0.47f32, 0.47].map(|q| ([a.ort[0] + q * a.dreh.cos() + 0.15 * a.dreh.sin(), a.ort[1] - q * a.dreh.sin() + 0.15 * a.dreh.cos()], hin))
            });
            let sitz = feuer.into_iter().find(|x| self.frei_fuer(m.id, x.0)).or_else(|| self.sitzplatz(m.id, platz, 12.));
            if self.setze_hin(sitz, 18., p) {
                if abends {
                    p.push_back(Tun::Tu(Haltung::Sitzen, 6., Wirkung::Abend));
                }
                return;
            }
        }
        if abends || z < 0.2 {
            let tisch = f.dinge.iter().filter(|a| a.fertig()).flat_map(Aufbau::theke);
            let hier = tisch
                .into_iter()
                .filter(|x| self.karte.frei(x.0) && self.feste_baenke().iter().all(|b| b.abstand(x.0) > 0.34) && self.frei_fuer(m.id, x.0))
                .min_by(|a, b| abstand(a.0, m.ort).total_cmp(&abstand(b.0, m.ort)));
            if let Some((o, z)) = hier {
                p.extend([Tun::Geh(o), Tun::Schau(z)]);
                p.push_back(if abends { Tun::Tu(Haltung::Essen, 14., Wirkung::Abend) } else { tu(Haltung::Trinken, 7.) });
                p.push_back([tu(Haltung::Reden, 5.), tu(Haltung::Lachen, 1.84), tu(Haltung::Zeigen, 3.26)][self.zufall.unter(3)].clone());
                return;
            }
        }
        // Somebody near has a mug too.
        if self.zufall.zahl() < 0.18 {
            let wer = self
                .dorf()
                .filter(|x| x.id != 0 && x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && matches!(x.haltung, Haltung::Trinken | Haltung::Reden | Haltung::Stehen));
            let wer = wer.filter(|x| paar.is_none_or(|(a, b)| x.id != a && x.id != b));
            if let Some((d, id, z)) = wer.map(|x| (abstand(x.ort, m.ort), x.id, x.ort)).filter(|x| x.0 < 12. && x.0 > 0.3).min_by(|a, b| a.0.total_cmp(&b.0)) {
                let k = 1.1 / d;
                p.push_back(Tun::Geh([z[0] + (m.ort[0] - z[0]) * k, z[1] + (m.ort[1] - z[1]) * k]));
                p.push_back(Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Prost(id)));
                p.push_back(tu(Haltung::Anstossen, 2.65));
                p.push_back(tu(Haltung::Trinken, 7.));
                return;
            }
        }
        // Whoever dances alone gets a partner: face to face, and the first one goes on until both are done.
        if self.zufall.zahl() < 0.75 {
            let tanzt = |x: &&Mensch| x.haltung == Haltung::Tanzen && matches!(x.plan.front(), Some(Tun::Tu(Haltung::Tanzen, _, Wirkung::Nichts)));
            let solo = self
                .leute
                .iter()
                .filter(|x| x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && abstand(x.ort, m.ort) < 12.)
                .filter(|x| paar.is_none_or(|(a, b)| x.id != a && x.id != b))
                .filter(tanzt)
                .map(|x| {
                    let k = PAAR / abstand(x.ort, m.ort).max(0.01);
                    (x, [x.ort[0] + (m.ort[0] - x.ort[0]) * k, x.ort[1] + (m.ort[1] - x.ort[1]) * k])
                })
                .filter(|(x, z)| {
                    luftig(self, *z)
                        && !self
                            .leute
                            .iter()
                            .any(|y| y.id != x.id && y.id != m.id && (abstand(y.ort, *z) < 1.3 || y.plan.iter().any(|t| matches!(t, Tun::Geh(o) if abstand(*o, x.ort) < 1.3))))
                })
                .min_by(|a, b| abstand(a.0.ort, m.ort).total_cmp(&abstand(b.0.ort, m.ort)))
                .map(|(x, z)| (x.id, x.ort, z));
            if let Some((id, dort, z)) = solo {
                let weg = abstand(m.ort, z) / 1.2 + 1.;
                if let Some(x) = self.leute.iter_mut().find(|x| x.id == id)
                    && let Some(Tun::Tu(_, d, _)) = x.plan.front_mut()
                {
                    *d = d.max(x.seit + weg + 14.);
                }
                p.extend([Tun::Geh(z), Tun::Schau(dort), tu(Haltung::Tanzen, 14.)]);
                return;
            }
        }
        if fern || !luftig(self, m.ort) || self.zufall.zahl() < 0.3 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(platz));
        let was = [Haltung::Tanzen, Haltung::Tanzen, Haltung::Tanzen, Haltung::Tanzen, Haltung::Tanzen, Haltung::Jubeln, Haltung::Reden][self.zufall.unter(7)];
        p.push_back(tu(was, 12.));
    }
}
impl Welt {
    /// Turn about the shared midpoint. The two clips put the palms 42.5 cm
    /// ahead of each dancer. Keep that reach even as the couple turns.
    pub(crate) fn paartanz(&mut self, dt: f32) {
        let tanzt = |m: &Mensch| {
            m.haltung == Haltung::Tanzen
                && m.am_band().is_none()
                && m.wer != Wer::Kind
                && m.drin.is_none()
                && m.tot().is_none()
                && matches!(m.plan.front(), Some(Tun::Tu(Haltung::Tanzen, _, Wirkung::Nichts)))
        };
        let mut leute: Vec<_> = self.leute.iter().enumerate().filter(|(_, m)| tanzt(m)).map(|(i, _)| i).collect();
        // Same order as the hands in the picture: established couples first.
        leute.sort_by(|&i, &j| self.leute[j].seit.total_cmp(&self.leute[i].seit).then(self.leute[i].id.cmp(&self.leute[j].id)));
        while let Some(&i) = leute.first() {
            leute.remove(0);
            let a = &self.leute[i];
            let Some(k) = leute.iter().position(|&j| {
                let b = &self.leute[j];
                (0.64..=1.07).contains(&abstand(a.ort, b.ort)) && (self.boden_hoehe(a.ort) - self.boden_hoehe(b.ort)).abs() <= 0.038
            }) else {
                continue;
            };
            let j = leute.remove(k);
            // The approach is an estimate. When the partners meet with
            // different clocks, allow one complete turn and finish together.
            // A scheduled next action (e.g. watching the fire) takes precedence.
            let rest = |m: &Mensch| match m.plan.front() {
                Some(Tun::Tu(_, bis, _)) => *bis - m.seit,
                _ => 0.,
            };
            let (x, y) = (rest(a), rest(&self.leute[j]));
            if (x - y).abs() > 0.05 && a.plan.len() == 1 && self.leute[j].plan.len() == 1 {
                for k in [i, j] {
                    let m = &mut self.leute[k];
                    if let Some(Tun::Tu(_, bis, _)) = m.plan.front_mut() {
                        *bis = m.seit + x.max(y).max(7.2);
                    }
                }
            }
            let (a, b) = (&self.leute[i], &self.leute[j]);
            let mitte = [0, 1].map(|n| (a.ort[n] + b.ort[n]) * 0.5);
            // Three measures of 2.4 s for one turn.
            let winkel = richtung(a.ort, b.ort) + dt * std::f32::consts::TAU / 7.2;
            let [mut p, mut q] = [-0.5, 0.5].map(|r| um(mitte, winkel, r * PAAR));
            // A passer-by at the rim of the circle: make a small sidestep
            // together. The hands stay joined and the turn need not stop.
            let mut schritt = [0.; 2];
            for o in [p, q] {
                self.verkehr.nachbarn(o, 1.12, |k| {
                    let Some(m) = self.leute.get(k) else {
                        return;
                    };
                    // A third dancer within hand reach would separate an established couple.
                    let radius = if m.haltung == Haltung::Tanzen && m.wer != Wer::Kind { 1.12 } else { 0.82 };
                    if k == i || k == j || m.drin.is_some() || m.tot().is_some() || !crate::platz::nah(o, m.ort, radius) {
                        return;
                    }
                    let d = abstand(o, m.ort).max(0.01);
                    for l in 0..2 {
                        schritt[l] += (o[l] - m.ort[l]) * (radius - d) / d;
                    }
                });
            }
            let faktor = (0.45 * dt / abstand(schritt, [0.; 2]).max(0.001)).min(1.);
            for k in 0..2 {
                p[k] += faktor * schritt[k];
                q[k] += faktor * schritt[k];
            }
            if [p, q].iter().any(|&o| {
                !self.karte.frei(o)
                    || self.land.im_weg(o, 0.34)
                    || self.zu_heiss(o)
                    || self.feier.iter().flat_map(|f| &f.dinge).any(|a| a.was == Festding::Tisch && a.da && crate::platz::nah(o, a.ort, 1.1))
                    || self.feste_baenke().iter().any(|b| b.abstand(o) < 0.4)
                    || self.leute.iter().any(|m| m.id != a.id && m.id != b.id && m.drin.is_none() && m.tot().is_none() && crate::platz::nah(o, m.ort, 0.75))
            }) || (self.boden_hoehe(p) - self.boden_hoehe(q)).abs() > 0.038
            {
                continue;
            }
            for (k, o, z) in [(i, p, q), (j, q, p)] {
                let m = &mut self.leute[k];
                m.ort = o;
                m.blick = richtung(o, z);
            }
        }
    }
}
