//! Robbers, guards and the few minutes in which they meet.
use crate::bauen::Art::*;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{Stelle, Tod, Was};
use crate::{Ort, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Serialize, Deserialize)]
pub struct Bande {
    pub id: u32,
    pub start: Ort,
    pub koepfe: u16,
    /// A camp stays where it is and defends itself.
    pub lager: Option<usize>,
    pub flieht: bool,
}
/// Seconds from the start of a blow until it lands; the picture swings in time.
pub const TREFFER: f32 = 0.55;
pub const HIEB: f32 = 1.5;

impl Welt {
    fn feinde(&self) -> impl Iterator<Item = &Mensch> {
        self.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot.is_none())
    }
    /// Full stores and dark ways draw robbers.
    pub fn verlockung(&self) -> f32 {
        let wert: i32 = [Salzfisch, Bier, Wolle, Eisen, Werkzeug, Waffen, Tuch, Wein, Brot].iter().map(|&w| self.bestand(w) as i32 * w.wert()).sum();
        wert as f32 + self.taler as f32 * 1.5
    }
    pub(crate) fn gefahr_stunde(&mut self, h: u32) {
        // Camps in land that is not ours.
        for g in 0..self.land.gebiete.len() {
            let Some(ort) = self.land.gebiete[g].lager else { continue };
            if self.rang >= crate::wunsch::Rang::Dorf && !self.banden.iter().any(|b| b.lager == Some(g)) {
                self.bande(ort, 5, Some(g));
            }
        }
        if h != 23 || self.tag() < 12 || self.rang < crate::wunsch::Rang::Dorf {
            return;
        }
        let ruhe = self.tag().saturating_sub(self.geschichte.letzter_ueberfall.max(6));
        let v = self.verlockung();
        let wachen = self.dorf().filter(|m| self.ist_wache(m)).count() as f32;
        let gefahr = (v / 400.).min(0.8) * (ruhe as f32 / 8.).min(1.) / (1. + wachen * 0.15);
        if ruhe >= 3 && self.zufall.zahl() < gefahr {
            let n = (2. + v / 160.).min(3. + 0.75 * wachen + 1.).min(10.) as u16;
            let von = self.eingang();
            let von = if self.zufall.zahl() < 0.5 { von } else { [-von[0] - 40., -76.] };
            let start = self.karte.nah(von).map_or(von, crate::Land::ort);
            self.bande(start, n, None);
            self.geschichte.letzter_ueberfall = self.tag();
            self.melde(Was::Raeuber(n), start);
        }
    }
    fn bande(&mut self, start: Ort, n: u16, lager: Option<usize>) {
        self.naechste += 1;
        let id = self.naechste;
        self.banden.push(Bande { id, start, koepfe: n, lager, flieht: false });
        for k in 0..n {
            let w = k as f32 * 2.4;
            let r = 1. + k as f32 * 0.35;
            let gesicht = 100 + self.zufall.unter(16) as u8;
            self.mensch("Räuber", Wer::Mann, 0, Rolle::Raeuber(id), [start[0] + r * w.sin(), start[1] + r * w.cos()], gesicht);
        }
    }
    pub(crate) fn ist_wache(&self, m: &Mensch) -> bool {
        m.tauglich() && m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.art == Wachturm)
    }
    pub(crate) fn raeuber_plan(&mut self, m: &mut Mensch, id: u32) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let Some(b) = self.banden.iter().find(|b| b.id == id).cloned() else {
            m.fort = true;
            return p;
        };
        if let Some(_) = b.lager {
            let w = self.zufall.zwischen(0., 6.28);
            p.push_back(Tun::Geh([b.start[0] + 3. * w.sin(), b.start[1] + 3. * w.cos()]));
            p.push_back(Tun::Schau(b.start));
            let t = self.zufall.zwischen(10., 30.);
            p.push_back(Tun::Tu([Haltung::Sitzen, Haltung::Stehen, Haltung::Reden][self.zufall.unter(3)], t, Wirkung::Nichts));
            return p;
        }
        let hell = self.stunde() > 5. && self.stunde() < 20.;
        if m.traegt.is_some() || b.flieht || hell {
            p.push_back(Tun::Renn(b.start));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort));
            return p;
        }
        // The dearest thing that is easy to carry.
        let beute = self
            .bauten
            .iter()
            .filter(|x| x.fertig() && !matches!(x.art, Wohnhaus | Burg | Wachturm))
            .flat_map(|x| x.lager.paare().map(move |(w, _)| (x, w)))
            .map(|(x, w)| (self.uebrig(x, w), x.id, x.tuer(), w))
            .filter(|x| x.0 > 0 && x.3 != Stamm && x.3 != Stein)
            .max_by_key(|x| x.3.wert() * 10 + x.0 as i32);
        match beute {
            Some((n, bau, ort, w)) => {
                p.push_back(Tun::Geh(ort));
                p.push_back(Tun::Tu(Haltung::Heben, 3., Wirkung::Nimm(Stelle::Bau(bau), w, n.min(w.last()))));
            }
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
        let turm = self.bau(m.arbeit.unwrap()).unwrap().clone();
        // Everyone fetches a spear and shield for the rack of the tower.
        let soll = self.haende(turm.id) as u16 + 1;
        if turm.lager[Waffen] + self.kommt(turm.id, Waffen) < soll {
            if let Some((s, ort, n)) = self.quelle(turm.ort, Waffen, 1, Some(turm.id)) {
                self.hole(p, s, ort, Waffen, n.min(2));
                self.bringe(p, turm.id, Waffen, n.min(2));
                return true;
            }
        }
        let mitte = m.posten.unwrap_or(turm.ort);
        let blick = if m.posten.is_some() { 16. } else { 60. };
        let feind = self.feinde().filter(|f| abstand(f.ort, mitte) < blick || abstand(f.ort, m.ort) < 14.).map(|f| f.ort).min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
        if let Some(f) = feind {
            let d = abstand(f, m.ort).max(0.1);
            // Short runs, so that the aim follows the enemy.
            let l = (d - 0.8).clamp(0., 9.) / d;
            p.push_back(Tun::Renn([m.ort[0] + (f[0] - m.ort[0]) * l, m.ort[1] + (f[1] - m.ort[1]) * l]));
            return true;
        }
        if let Some(z) = m.posten {
            let w = m.id as f32 * 2.4;
            let ort = [z[0] + 1.4 * w.sin(), z[1] + 1.4 * w.cos()];
            if abstand(m.ort, ort) > 1. {
                p.push_back(Tun::Geh(ort));
            }
            p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Nichts));
            return true;
        }
        let nachts = self.stunde() > 19.5 || self.stunde() < 5.5;
        // Half of them sleep in the morning.
        if nachts || (14. ..17.).contains(&self.stunde()) {
            let ziele: Vec<Ort> = self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Lager | Burg | Wohnhaus | Marktplatz | Taverne)).map(|b| b.tuer()).collect();
            let z = ziele[self.zufall.unter(ziele.len())];
            p.push_back(Tun::Geh(z));
            p.push_back(Tun::Tu(Haltung::Stehen, 9., Wirkung::Nichts));
            return true;
        }
        if self.stunde() < 11. {
            let b = self.bau(self.heim(m.haushalt)).unwrap();
            if m.drin != Some(b.id) {
                p.push_back(Tun::Geh(b.tuer()));
                p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)));
            }
            p.push_back(Tun::Bis(Haltung::Liegen, 11.));
            return true;
        }
        false
    }
    fn staerke(&self, m: &Mensch) -> f32 {
        if self.ist_wache(m) {
            let b = self.bau(m.arbeit.unwrap()).unwrap();
            let n = self.leute.iter().filter(|x| x.arbeit == m.arbeit && x.id <= m.id).count() as u16;
            if n <= b.lager[Waffen] { 1. } else { 0.45 }
        } else {
            0.62
        }
    }
    pub(crate) fn kampf_schritt(&mut self, dt: f32) {
        if self.banden.is_empty() {
            return;
        }
        // Who stands within reach of whom.
        let frei: Vec<(usize, Ort, bool)> = self
            .leute
            .iter()
            .enumerate()
            .filter(|(_, m)| m.tot.is_none() && m.gegner.is_none() && m.drin.is_none())
            .filter_map(|(i, m)| match m.rolle {
                Rolle::Raeuber(_) => Some((i, m.ort, true)),
                _ if self.ist_wache(m) => Some((i, m.ort, false)),
                _ => None,
            })
            .collect();
        let mut paare = vec![];
        for &(i, a, _) in frei.iter().filter(|x| !x.2) {
            let g = frei.iter().filter(|x| x.2 && !paare.iter().any(|p: &(usize, usize)| p.1 == x.0)).map(|x| (abstand(a, x.1), x.0)).filter(|x| x.0 < 2.2).min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((_, j)) = g {
                paare.push((i, j));
            }
        }
        for (i, j) in paare {
            for (x, y) in [(i, j), (j, i)] {
                let plan = std::mem::take(&mut self.leute[x].plan);
                self.merke(&plan, -1);
                let (gid, z) = (self.leute[y].id, self.leute[y].ort);
                let m = &mut self.leute[x];
                m.pfad.clear();
                m.gegner = Some(gid);
                m.schlag = if x == i { 0. } else { HIEB * 0.5 };
                m.blick = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
                m.tempo = 0.;
                (m.haltung, m.seit) = (Haltung::Abwehr, 0.);
            }
        }
        let mut tote = vec![];
        for i in 0..self.leute.len() {
            let Some(g) = self.leute[i].gegner else { continue };
            let Some(j) = self.leute.iter().position(|m| m.id == g && m.tot.is_none()) else {
                let m = &mut self.leute[i];
                (m.gegner, m.haltung, m.seit) = (None, Haltung::Stehen, 0.);
                continue;
            };
            let kraft = self.staerke(&self.leute[i]);
            let m = &mut self.leute[i];
            m.seit += dt;
            let vorher = m.schlag;
            m.schlag += dt;
            if vorher < HIEB && m.schlag >= HIEB {
                (m.haltung, m.seit) = (Haltung::Schlag, 0.);
            }
            if vorher < HIEB + TREFFER && m.schlag >= HIEB + TREFFER {
                let glueck = self.zufall.zahl();
                let ziel = &mut self.leute[j];
                if glueck < 0.58 {
                    ziel.leben -= 0.34 * kraft * (0.7 + 0.6 * glueck);
                    (ziel.haltung, ziel.seit) = (Haltung::Getroffen, 0.);
                    ziel.schlag = ziel.schlag.min(HIEB * 0.7);
                } else {
                    (ziel.haltung, ziel.seit) = (Haltung::Abwehr, 0.);
                }
                if ziel.leben <= 0. {
                    tote.push(ziel.id);
                }
            }
            let m = &mut self.leute[i];
            if m.schlag >= HIEB + 1.1 {
                m.schlag = self.zufall.zwischen(-0.4, 0.5);
                (m.haltung, m.seit) = (Haltung::Abwehr, 0.);
            }
        }
        for t in tote {
            self.sterben(t, Tod::Kampf);
        }
        for m in self.leute.iter_mut().filter(|m| m.gegner.is_none() && m.leben < 1. && m.tot.is_none()) {
            m.leben = (m.leben + dt / 900.).min(1.);
        }
        // Half of them down, the rest run. An empty camp is ours to take.
        let mut leer = vec![];
        for k in 0..self.banden.len() {
            let id = self.banden[k].id;
            let n = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot.is_none()).count() as u16;
            if n == 0 {
                leer.push(k);
            } else if n * 2 < self.banden[k].koepfe && self.banden[k].lager.is_none() && !self.banden[k].flieht {
                self.banden[k].flieht = true;
                for i in 0..self.leute.len() {
                    if self.leute[i].rolle == Rolle::Raeuber(id) && self.leute[i].gegner.is_none() {
                        let plan = std::mem::take(&mut self.leute[i].plan);
                        self.merke(&plan, -1);
                        self.leute[i].pfad.clear();
                    }
                }
            }
        }
        for k in leer.into_iter().rev() {
            let b = self.banden.remove(k);
            let tot = self.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id) && m.tot.is_some()).count();
            if tot > 0 {
                self.melde(Was::Sieg(b.koepfe), b.start);
            }
            if let Some(g) = b.lager {
                self.erwerben(g);
            }
        }
    }
    pub(crate) fn wache_senden(&mut self, ids: &[u32], ort: Option<Ort>) {
        for i in 0..self.leute.len() {
            if ids.contains(&self.leute[i].id) && self.ist_wache(&self.leute[i]) {
                self.leute[i].posten = ort;
                if self.leute[i].gegner.is_none() {
                    let plan = std::mem::take(&mut self.leute[i].plan);
                    self.merke(&plan, -1);
                    self.leute[i].pfad.clear();
                    self.leute[i].drin = None;
                }
            }
        }
    }
}
