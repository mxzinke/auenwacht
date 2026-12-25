//! A feast is an evening on one spot: planned, built up, a toast or a wedding in the middle, then everybody goes home.
use crate::bauen::Art::*;
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::vorfall::Sache;
use crate::welt::Was;
use crate::{Ort, TAG, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Anlass {
    Rang,
    /// The lord opens a barrel.
    Wein,
    Markt,
    /// A fiddler came through.
    Spielmann,
    Hochzeit,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Festding {
    Feuer,
    Stamm,
    Tisch,
    Fahne,
    Maibaum,
    Laterne,
}
/// Something that stands there for one evening, once somebody has put it up.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Aufbau {
    pub was: Festding,
    pub ort: Ort,
    pub dreh: f32,
    pub da: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feier {
    pub id: u32,
    pub anlass: Anlass,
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
    /// It is over, the last ones take down what stands there.
    #[serde(default)]
    pub raeumt: bool,
}
/// Work ends early on such a day: everybody comes while there is still light.
const BEGINN: f32 = 17.;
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
/// What the hands do at it: stooping over logs and barrels, standing at a post. No bench comes along for that.
fn griff(was: Festding) -> Haltung {
    match was {
        Festding::Feuer | Festding::Stamm | Festding::Tisch => Haltung::Jaeten,
        Festding::Fahne | Festding::Maibaum | Festding::Laterne => Haltung::Klopfen,
    }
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
        // What is left of the last one makes room.
        if self.feier.as_ref().is_some_and(|f| f.raeumt) {
            self.feier = None;
        }
        if let Some(f) = &mut self.feier {
            // Two reasons, one feast.
            if paar.is_some() {
                (f.paar, f.ware, f.gebracht, f.anlass) = (paar, ware, 0, Anlass::Hochzeit);
                f.hoch = None;
            }
            return self.zeit + 0.5 * TAG as f64 > f.ab;
        }
        let wann = if h < BEGINN { BEGINN - h } else if heute { 0. } else { BEGINN + 24. - h };
        let ab = self.zeit + (wann / 24. * TAG) as f64;
        self.naechste += 1;
        let ort = self.festmitte();
        let bis = self.schluss(ab);
        self.feier = Some(Feier { id: self.naechste, anlass, ort, ab, bis, dinge: vec![], musik: ort, paar, ware, gebracht: 0, laeuft: false, hoch: None, raeumt: false });
        if wann <= 0. {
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
            return b.neben_buehne(0., 3.3);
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
    pub(crate) fn festplatz(&self) -> Ort {
        self.feier.as_ref().map_or_else(|| self.festmitte(), |f| f.ort)
    }
    /// Fire, barrels and flags round the middle, each where it leaves room for the dancers.
    fn festbau(&self, o: Ort) -> (Vec<Aufbau>, Ort) {
        if self.buehnenplatz().is_some() {
            return (vec![], o);
        }
        let mut v: Vec<Aufbau> = vec![];
        let platz = |v: &[Aufbau], p: Ort, r: f32| {
            (0..8).all(|k| self.karte.gut(um(p, k as f32 * 0.785, r)))
                && self.karte.gut(p)
                && self.bauten.iter().all(|b| b.art == Weg || abstand(b.tuer(), p) > r + 1.4)
                && self.land.baeume.iter().all(|b| abstand(b.ort, p) > r + 0.6)
                && v.iter().all(|a| abstand(a.ort, p) > r + 1.3)
        };
        // The fire lies behind the middle as one mostly looks at it.
        let wohin = |v: &mut Vec<Aufbau>, was: Festding, w: f32, r: f32, luft: f32| {
            let ort = (0..16).map(|k| w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.3 } else { -0.3 }).flat_map(|w| [um(o, w, r), um(o, w, r + 0.8)]).find(|&p| platz(v, p, luft));
            if let Some(ort) = ort {
                v.push(Aufbau { was, ort, dreh: richtung(ort, o), da: false });
            }
        };
        wohin(&mut v, Festding::Feuer, std::f32::consts::PI, 4.7, 1.1);
        if let Some(f) = v.first().copied() {
            for d in [0.9f32, -0.9, std::f32::consts::PI] {
                let p = um(f.ort, f.dreh + d, crate::nachtleben::STAMMKREIS);
                if platz(&[], p, 0.7) {
                    v.push(Aufbau { was: Festding::Stamm, ort: p, dreh: richtung(p, f.ort), da: false });
                }
            }
        }
        if self.jahreszeit() < 2 {
            wohin(&mut v, Festding::Maibaum, 1.9, 6., 1.2);
        }
        wohin(&mut v, Festding::Tisch, 1.2, 5.2, 0.9);
        wohin(&mut v, Festding::Tisch, -1.3, 5.2, 0.9);
        wohin(&mut v, Festding::Laterne, 0.5, 4.8, 0.4);
        wohin(&mut v, Festding::Laterne, -0.6, 4.8, 0.4);
        wohin(&mut v, Festding::Laterne, -2., 4.8, 0.4);
        wohin(&mut v, Festding::Fahne, 2.4, 6.6, 0.5);
        wohin(&mut v, Festding::Fahne, -2.3, 6.6, 0.5);
        let musik = [-2.2f32, 2.3, -1.9, 1.7, 0.].map(|w| um(o, w, 3.9)).into_iter().find(|&p| platz(&v, p, 0.6)).unwrap_or(um(o, -2.2, 3.));
        (v, musik)
    }
    fn fest_beginnt(&mut self) {
        // What was free yesterday may be a building site today.
        let ort = self.festmitte();
        let (dinge, musik) = self.festbau(ort);
        let bis = self.schluss(self.zeit);
        let Some(f) = &mut self.feier else { return };
        (f.ort, f.dinge, f.musik, f.bis, f.laeuft) = (ort, dinge, musik, bis, true);
        let anlass = f.anlass;
        self.fest = ((bis - self.zeit) / TAG as f64 * 24.) as f32;
        self.geschichte.feste += 1;
        self.geschichte.letztes_fest = self.tag();
        // The rank has a message of its own.
        if anlass != Anlass::Rang {
            self.melde(Was::Fest, ort);
        }
        // Tools down, but whoever is in the middle of a story finishes it first.
        let erzaehlt = |m: &Mensch| self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id));
        for id in self.dorf().filter(|m| m.drin.is_none() && self.gast(m) && !erzaehlt(m)).map(|m| m.id).collect::<Vec<_>>() {
            self.rufe(id, vec![]);
        }
    }
    /// Who comes. The guards stay at their post, the sick in bed, and who mourns does not dance.
    fn gast(&self, m: &Mensch) -> bool {
        !m.krank && m.tot.is_none() && !self.ist_wache(m) && self.haushalt(m.haushalt).is_none_or(|h| h.trauer < 0.6 && !h.koffer)
    }
    /// How many of those who could come are there.
    pub fn festgaeste(&self) -> (usize, usize) {
        let Some(f) = &self.feier else { return (0, 0) };
        let alle: Vec<_> = self.dorf().filter(|m| self.gast(m)).collect();
        (alle.iter().filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < KREIS + 4.).count(), alle.len())
    }
    pub(crate) fn festgestelle(&self) -> Vec<(Ort, f32, [f32; 2])> {
        let da = self.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.da);
        da.map(|a| {
            let l = match a.was {
                Festding::Feuer => [1.2, 1.2],
                Festding::Stamm => [1.7, 0.3],
                Festding::Tisch => [0.8, 0.8],
                Festding::Fahne | Festding::Laterne => [0.3, 0.3],
                Festding::Maibaum => [0.4, 0.4],
            };
            (a.ort, a.dreh, l)
        })
        .collect()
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
        let Some(f) = self.feier.clone() else { return };
        if f.raeumt {
            return self.fest_raeumen(f);
        }
        if !f.laeuft {
            if self.zeit < f.ab {
                return;
            }
            if self.alarm() {
                // Not with the enemy at the gate: later, or tomorrow.
                let warte = if self.stunde() > 19.5 { (24. + BEGINN - self.stunde()) / 24. * TAG } else { 20. };
                self.feier.as_mut().unwrap().ab += warte as f64;
                return;
            }
            return self.fest_beginnt();
        }
        if self.zeit >= f.bis {
            self.fest = 0.;
            if let Some(f) = &mut self.feier {
                (f.laeuft, f.raeumt) = (false, true);
            }
            // Whoever dances on is told.
            // Not those in the middle of a story of their own.
            let erzaehlt = |id: u32| self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)) || self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id));
            for id in self.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < 12. && !self.ist_wache(m) && !erzaehlt(m.id)).map(|m| m.id).collect::<Vec<_>>() {
                self.rufe(id, vec![tu(Haltung::Winken, 1.6)]);
            }
            return self.fest_raeumen(f);
        }
        self.fest = ((f.bis - self.zeit) / TAG as f64 * 24.) as f32;
        // Nobody came to put it up: then the first guest does it by the way.
        let seit = self.zeit - f.ab;
        if seit > 50. && f.dinge.iter().any(|a| !a.da) {
            for k in 0..f.dinge.len() {
                self.stell_hin(f.id, k as u8);
            }
        }
        if f.hoch.is_none() && !self.alarm() {
            let (da, alle) = self.festgaeste();
            let paar = f.paar.is_none_or(|(a, b)| [a, b].iter().all(|&i| self.wer(i).is_some_and(|m| m.pfad.is_empty() && m.drin.is_none() && abstand(m.ort, f.ort) < 1.)));
            let fass = f.ware.is_none_or(|(_, n)| f.gebracht >= n);
            let genug = da * 10 >= alle * 7;
            if seit > 30. && paar && (genug && fass || seit > 62.) || seit > 150. {
                self.hochrufen(f);
            }
        }
    }
    /// The last four take down what stands there, each what is next to him. Nothing goes by itself.
    fn fest_raeumen(&mut self, f: Feier) {
        if f.dinge.iter().all(|a| !a.da) || self.alarm() || self.zeit > f.bis + (2.5 / 24. * TAG) as f64 {
            self.feier = None;
            return;
        }
        let hat = |m: &Mensch, k: usize| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Abbauen(i, j)) if *i == f.id && *j as usize == k));
        let mut offen: Vec<usize> = (0..f.dinge.len()).filter(|&k| f.dinge[k].da && !self.leute.iter().any(|m| hat(m, k))).collect();
        if offen.is_empty() {
            return;
        }
        let erzaehlt = |id: u32| self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)) || self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id));
        let mut wer: Vec<(u32, Ort)> = self
            .dorf()
            .filter(|m| m.wer != Wer::Kind && m.drin.is_none() && Self::rufbar(m) && self.gast(m) && !erzaehlt(m.id) && f.paar.is_none_or(|(a, b)| m.id != a && m.id != b))
            .filter(|m| abstand(m.ort, f.ort) < 40. && !(0..f.dinge.len()).any(|k| hat(m, k)))
            .map(|m| (m.id, m.ort))
            .collect();
        wer.sort_by(|a, b| abstand(a.1, f.ort).total_cmp(&abstand(b.1, f.ort)));
        wer.truncate(4);
        let mut plaene: Vec<Vec<Tun>> = vec![vec![]; wer.len()];
        while !offen.is_empty() && !wer.is_empty() {
            for (w, plan) in wer.iter_mut().zip(&mut plaene) {
                let Some(i) = (0..offen.len()).min_by(|&a, &b| abstand(f.dinge[offen[a]].ort, w.1).total_cmp(&abstand(f.dinge[offen[b]].ort, w.1))) else { break };
                let k = offen.swap_remove(i);
                let a = f.dinge[k];
                let hin = um(a.ort, richtung(a.ort, w.1), 1.4);
                w.1 = hin;
                plan.extend([Tun::Geh(hin), Tun::Schau(a.ort), tu(griff(a.was), 3.), Tun::Tu(Haltung::Heben, 1.4, Wirkung::Abbauen(f.id, k as u8))]);
            }
        }
        for ((id, _), plan) in wer.into_iter().zip(plaene).filter(|x| !x.1.is_empty()) {
            self.rufe(id, plan);
        }
    }
    pub(crate) fn bau_ab(&mut self, id: u32, k: u8) {
        if let Some(a) = self.feier.as_mut().filter(|f| f.id == id).and_then(|f| f.dinge.get_mut(k as usize)) {
            a.da = false;
        }
    }
    /// Barrels do not come up under somebody's feet.
    pub(crate) fn stell_hin(&mut self, id: u32, k: u8) {
        let Some(f) = self.feier.as_mut().filter(|f| f.id == id) else { return };
        let Some(a) = f.dinge.get_mut(k as usize).filter(|a| !a.da) else { return };
        let o = a.ort;
        if self.leute.iter().all(|m| m.drin.is_some() || abstand(m.ort, o) > 0.95) {
            a.da = true;
        }
    }
    /// The moment everybody came for.
    fn hochrufen(&mut self, f: Feier) {
        if let Some(f) = &mut self.feier {
            f.hoch = Some(self.zeit);
        }
        let mut mitte = vec![];
        if let Some((a, b)) = f.paar.filter(|&(a, b)| [a, b].iter().all(|&i| self.wer(i).is_some_and(|m| m.tot.is_none()))) {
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
        for (id, ort) in self.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, f.ort) < KREIS + 5. && self.gast(m) && !mitte.contains(&m.id)).map(|m| (m.id, m.ort)).collect::<Vec<_>>() {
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
        let ort = f.dinge.iter().find(|a| a.was == Festding::Tisch).map_or(um(f.ort, 1.2, 4.4), |a| a.ort);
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
        let Some(f) = self.feiert().cloned() else { return false };
        let jung = m.wer == Wer::Kind;
        // One after the other they get tired, the small ones first.
        let geht = f.bis - ((if jung { 1.3 } else { 0. } + (m.id % 6) as f32 * 0.09) / 24. * TAG) as f64;
        if self.zeit > geht || self.alarm() || !self.gast(m) || self.bedroht(m.ort, 14.).is_some() {
            return false;
        }
        let seit = self.zeit - f.ab;
        if let Some((a, b)) = f.paar.filter(|x| x.0 == m.id || x.1 == m.id) {
            return self.brautpaar(m, &f, if a == m.id { (b, -1.) } else { (a, 1.) }, p);
        }
        // Bread for the shelf at home first, that is quickly done.
        if !jung && (self.regal_leer(m.haushalt) || self.ofen_leer(m.haushalt)) && self.besorgung(m, p) {
            return true;
        }
        if !jung && self.fest_traegt(p) {
            return true;
        }
        if !jung && seit < 45. {
            let frei = |a: &Aufbau| !self.leute.iter().any(|x| x.id != m.id && x.plan.iter().any(|t| matches!(t, Tun::Geh(o) if abstand(*o, a.ort) < 1.9)));
            let k = f.dinge.iter().enumerate().filter(|(_, a)| !a.da && frei(a)).min_by(|a, b| abstand(a.1.ort, m.ort).total_cmp(&abstand(b.1.ort, m.ort))).map(|x| x.0);
            if let Some(k) = k {
                let a = f.dinge[k];
                let hin = um(a.ort, richtung(a.ort, f.ort), 1.5);
                p.extend([Tun::Geh(hin), Tun::Schau(a.ort), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Stellen(f.id, k as u8)), tu(griff(a.was), 4.5)]);
                return true;
            }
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
            Some(t) if self.zeit - t < 95. => p.push_back(tu(if da { Haltung::Tanzen } else { Haltung::Winken }, if da { 14. } else { 2. })),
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
        let steht = self.buehne.is_some_and(|t| self.zeit > t + 16.);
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
    /// Dance, drink, sit by the fire, eat something in between.
    fn feiern(&mut self, m: &Mensch, f: &Feier, p: &mut VecDeque<Tun>) {
        let platz = f.ort;
        let jung = m.wer == Wer::Kind;
        // Flute and juggler, the others around them.
        if let Some(k) = self.spielleute_mit(Some(m)).iter().position(|x| *x == Some(m.id)) {
            self.auftritt(m, 0.8 - 1.6 * k as f32, p);
            p.push_back(tu([Haltung::Musizieren, Haltung::Jonglieren][k], 36.));
            return;
        }
        let r = 2.3 + (m.id % 4) as f32 * 0.85 + (self.leute.len() / 60) as f32;
        let mut w = m.id as f32 * 2.4 + self.zufall.zahl();
        // Nobody dances on the stage, behind it or on a counter, nor with the arms round the post of a stand.
        let luftig = |w: &Welt, o: Ort| (0..8).all(|k| w.karte.frei(um(o, k as f32 * 0.785, 0.9))) && w.buehnenplatz().is_none_or(|b| abstand(b.0, o) >= 3.4);
        let mut ort = um(platz, w, r);
        for _ in 0..16 {
            if luftig(self, ort) && self.frei_fuer(m.id, ort) {
                break;
            }
            w += 0.4;
            ort = um(platz, w, r);
        }
        let fern = abstand(m.ort, platz) > KREIS + 2.5;
        let paar = f.paar.filter(|_| f.hoch.is_none_or(|t| self.zeit - t < 95.));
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
        let abends = self.stunde() > 18.2 && !m.tagwerk.abend;
        if jung {
            // Once round everybody.
            let n = self.zufall.unter(4);
            for k in 0..=n {
                let o = um(platz, w + k as f32 * 0.9, KREIS + 1. - (k % 2) as f32);
                if self.karte.frei(o) {
                    p.push_back(Tun::Renn(o));
                }
            }
            p.push_back(Tun::Schau(platz));
            p.push_back(tu([Haltung::Spielen, Haltung::Tanzen, Haltung::Lachen][self.zufall.unter(3)], 5.));
            return;
        }
        let z = self.zufall.zahl();
        // A log by the fire, a bench, or standing at a barrel.
        if abends || z < 0.1 {
            let feuer = f.dinge.iter().filter(|a| a.da && a.was == Festding::Stamm).flat_map(|a| {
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
            let tisch = f.dinge.iter().filter(|a| a.da && a.was == Festding::Tisch).flat_map(|a| (0..6).map(|k| (um(a.ort, a.dreh + k as f32 * 1.047, 1.35), a.ort)));
            let hier = tisch.into_iter().filter(|x| self.karte.frei(x.0) && self.frei_fuer(m.id, x.0)).min_by(|a, b| abstand(a.0, m.ort).total_cmp(&abstand(b.0, m.ort)));
            if let Some((o, z)) = hier {
                p.extend([Tun::Geh(o), Tun::Schau(z)]);
                p.push_back(if abends { Tun::Tu(Haltung::Essen, 14., Wirkung::Abend) } else { tu(Haltung::Trinken, 7.) });
                p.push_back([tu(Haltung::Reden, 5.), tu(Haltung::Lachen, 1.84), tu(Haltung::Zeigen, 3.26)][self.zufall.unter(3)].clone());
                return;
            }
        }
        // Somebody near has a mug too.
        if self.zufall.zahl() < 0.18 {
            let wer = self.dorf().filter(|x| {
                x.id != 0 && x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && matches!(x.haltung, Haltung::Tanzen | Haltung::Trinken | Haltung::Reden | Haltung::Stehen)
            });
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
                    luftig(self, *z) && !self.leute.iter().any(|y| y.id != x.id && y.id != m.id && (abstand(y.ort, *z) < 1.3 || y.plan.iter().any(|t| matches!(t, Tun::Geh(o) if abstand(*o, x.ort) < 1.3))))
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
