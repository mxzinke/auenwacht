//! A post on the boards. The preview reserves the same places as the order.
use super::{Seite, rotte::Wehrposten};
use crate::bauen::{Art::*, Bau, Nein};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::ring::{Aufgang, GANG_Z};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

impl Welt {
    /// Towers stand on joints. The walk itself runs from wall to wall through the tower.
    pub(super) fn wehrzugang(&self, b: &Bau) -> Result<(u32, &Aufgang), Nein> {
        if !b.gangbar() || !b.art.wehr() {
            return Err(Nein::Gesperrt);
        }
        let hier = self.ganganschluss(b).ok_or(Nein::KeinWeg)?;
        let weg = self.gangweite(hier);
        self.ring
            .aufgaenge
            .iter()
            .filter_map(|a| {
                let n = weg.iter().find(|x| x.0 == a.mauer)?.1;
                Some((n, a))
            })
            .min_by_key(|x| x.0)
            .map(|(_, a)| (hier, a))
            .ok_or(Nein::KeinWeg)
    }
    /// Stop short of the ends, especially where a tower takes up the end of a board.
    fn zinnen(&self, b: &Bau) -> Vec<Ort> {
        let w = b.wehr.as_ref().unwrap();
        let stein = b.steht_als() > 0;
        match b.art {
            Eckturm | Tor if stein => [-1., 0., 1.].map(|x| b.welt([x, if b.art == Eckturm { 2.15 } else { 1.55 }])).to_vec(),
            Eckturm => [-0.6, 0.6].map(|x| b.welt([x, 0.25])).to_vec(),
            Tor => [-1., 0., 1.].map(|x| b.welt([x, GANG_Z])).to_vec(),
            _ => {
                let halb = abstand(w.a, w.b) * 0.5;
                let rand = |p| if self.bauten.iter().any(|t| t.art == Eckturm && t.haelt() && abstand(p, t.ort) < 0.25) { 2.05 } else { 0.6 };
                let (a, z) = (-halb + rand(w.a), halb - rand(w.b));
                if z < a {
                    return vec![];
                }
                let n = (((z - a) / 1.12).floor() as usize + 1).min(4);
                (0..n).map(|i| b.welt([if n == 1 { (a + z) * 0.5 } else { a + (z - a) * i as f32 / (n - 1) as f32 }, GANG_Z])).collect()
            }
        }
    }
    pub fn wehrplaetze(&self, ids: &[u32], bau: u32) -> Result<Vec<Wehrposten>, Nein> {
        let b = self.bau(bau).ok_or(Nein::Gesperrt)?;
        let (mauer, _) = self.wehrzugang(b)?;
        if ids.is_empty() {
            return Err(Nein::Gesperrt);
        }
        let mut belegt = vec![];
        for r in self.unsere_rotten().filter(|r| !ids.contains(&r.id)) {
            if let Some(p) = &r.wehr {
                belegt.extend(p.oben.iter().chain(&p.unten).filter(|x| r.leute.contains(&x.0)).map(|x| x.1));
            }
        }
        let plaetze = self.zinnen(b);
        let innen = -self.aussen(b);
        let mut hinten = 0;
        let mut aus = vec![];
        for (k, &id) in ids.iter().enumerate() {
            let r = self.rotte(id).filter(|r| r.seite == Seite::Wir && !ids[..k].contains(&id)).ok_or(Nein::Gesperrt)?;
            let mut posten = Wehrposten { bau, mauer, oben: vec![], unten: vec![] };
            for m in self.rottenleute(r) {
                let frei = |o: Ort| belegt.iter().all(|&p| abstand(p, o) > 0.88);
                if let Some(&o) = plaetze.iter().find(|&&o| frei(o)) {
                    posten.oben.push((m.id, o));
                    belegt.push(o);
                } else {
                    // Leave the passage and the foot of the ladder clear.
                    let o = loop {
                        if hinten >= 180 {
                            return Err(Nein::KeinWeg);
                        }
                        let k = hinten;
                        hinten += 1;
                        let quer = ((k % 10) / 2) as f32 * 1.35 + if b.art == Tor { 2.3 } else { 0.68 };
                        let o = b.welt([if k % 2 == 0 { quer } else { -quer }, innen * (4.1 + (k / 10) as f32 * 1.35)]);
                        if frei(o) && self.karte.gut(o) && !self.land.im_bach(o) && self.ring.aufgaenge.iter().all(|a| abstand(a.fuss, o) > 1.65) {
                            break o;
                        }
                    };
                    posten.unten.push((m.id, o));
                    belegt.push(o);
                }
            }
            aus.push(posten);
        }
        Ok(aus)
    }
    pub(super) fn zum_wehrgang(&self, m: &Mensch, p: &Wehrposten, plan: &mut VecDeque<Tun>) -> bool {
        if !p.oben.iter().any(|x| x.0 == m.id) {
            return false;
        }
        let Some((_, a)) = self.bau(p.bau).and_then(|b| self.wehrzugang(b).ok()) else { return false };
        // Nobody reserves the foot while another is on the way there.
        if self.frei_fuer(m.id, a.fuss) || abstand(m.ort, a.fuss) < 0.55 {
            if abstand(m.ort, a.fuss) > 0.1 {
                plan.push_back(Tun::Renn(a.fuss));
            }
            plan.extend([Tun::Schau(a.oben), Tun::Steig(a.oben, true), Tun::Gang(self.vom_gelaender(a))]);
        } else {
            if abstand(m.ort, a.fuss) > 3. {
                let o = self.daneben(m.id, a.fuss).unwrap_or(a.fuss);
                plan.push_back(Tun::Renn(o));
            }
            plan.push_back(Tun::Tu(Haltung::Stehen, 0.6, Wirkung::Nichts));
        }
        true
    }
    pub(crate) fn auf_dem_wehrgang(&self, m: &Mensch, p: &Wehrposten, plan: &mut VecDeque<Tun>) -> bool {
        let Some(&(_, o)) = p.oben.iter().find(|x| x.0 == m.id) else { return false };
        let Some(b) = self.bau(p.bau).filter(|b| b.gangbar()) else { return false };
        if abstand(m.ort, o) > 0.08 {
            let Some(weg) = self.unter_fuss(m.ort).and_then(|i| self.gang(i, p.mauer)) else { return false };
            plan.extend(self.aus_der_galerie(m.ort));
            plan.extend(weg.into_iter().map(Tun::Gang));
            if b.art == Eckturm {
                plan.push_back(Tun::Gang(self.eckpunkt(b.ort)));
            }
            if b.art == Eckturm || b.art == Tor && b.steht_als() > 0 {
                plan.push_back(Tun::Gang(b.ort));
            }
            plan.push_back(Tun::Gang(o));
            return true;
        }
        if self.schuetze(m)
            && let Some(f) = self
                .gegner_fuer(m)
                .filter(|f| (1.2..crate::streife::SCHUSSWEITE).contains(&abstand(f.ort, m.ort)) && self.schusssicht(m, f))
                .min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)))
        {
            plan.extend([Tun::Schau(f.ort), Tun::Tu(Haltung::Schuss, crate::kampf::LOSLASSEN, Wirkung::Pfeil(f.id)), Tun::Tu(Haltung::Schuss, 0.85, Wirkung::Nichts)]);
        } else {
            let (s, c) = b.dreh.sin_cos();
            plan.push_back(Tun::Schau([o[0] + s * 4., o[1] + c * 4.]));
        }
        plan.push_back(Tun::Tu(Haltung::Stehen, 0.7 + (m.id % 5) as f32 * 0.1, Wirkung::Nichts));
        true
    }
    /// After a breach the broken post is gone. A march across the gap must be planned afresh too.
    pub(crate) fn wehrposten_pruefen(&mut self) {
        let weg: Vec<_> = self
            .unsere_rotten()
            .filter_map(|r| {
                let p = r.wehr.as_ref()?;
                self.bau(p.bau)
                    .is_none_or(|b| {
                        let orte = self.zinnen(b);
                        self.wehrzugang(b).ok().is_none_or(|(m, _)| m != p.mauer) || p.oben.iter().any(|&(_, o)| !orte.contains(&o))
                    })
                    .then_some(r.id)
            })
            .collect();
        let mut gefallen = vec![];
        for id in weg {
            if let Some(p) = self.rotte(id).and_then(|r| r.wehr.as_ref())
                && !self.bau(p.bau).is_some_and(Bau::haelt)
            {
                // A neighbouring wall can be within reach even after the gallery has fallen.
                gefallen.extend(p.oben.iter().filter(|&&(i, o)| self.wer(i).is_some_and(|m| abstand(m.ort, o) < 0.4)).map(|x| x.0));
            }
            self.beauftrage(id, super::rotte::Auftrag::Zurueck);
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.rolle != Rolle::Dorf || m.hoch <= 0. || self.laube(m.ort).is_some() || self.festleiter(m.ort).is_some() || self.fremdes_stueck(m.ort).is_some() {
                continue;
            }
            let bruch = match m.plan().front() {
                // A climber may still be a step to one side of the ladder. Its top counts too.
                Some(Tun::Steig(z, true)) => self.unter_fuss(*z).is_none() && self.festleiter(*z).is_none(),
                Some(Tun::Steig(_, false)) => false,
                _ => m.hoch == 1. && (gefallen.contains(&m.id) || self.unter_fuss(m.ort).is_none()),
            };
            if bruch {
                let mut m = std::mem::take(&mut self.leute[i]);
                // The boards are gone. Land directly below and walk clear of the rubble.
                m.hoch = 0.;
                self.verwerfen(&mut m);
                m.einplanen([Tun::Gang(self.innenfuss(m.ort))]);
                self.leute[i] = m;
            } else if m.plan().iter().any(|t| matches!(t,Tun::Gang(o) if self.unter_fuss(*o).is_none())) {
                self.leute[i].plan_abbrechen();
            }
        }
    }
}
