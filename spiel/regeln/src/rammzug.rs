//! The ram on its way: four men take it into their hands, carry it to the gate between them and swing it there.
use crate::bauen::Bau;
use crate::kampf::Bande;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung, drehen};
use crate::ring::TORFLUCHT;
use crate::{Ort, SCHRITT, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Beside the trunk, and along it from its middle: two in front, two behind.
const PLATZ: [Ort; 4] = [[0.52, 0.65], [-0.52, 0.65], [0.52, -0.75], [-0.52, -0.75]];
const TEMPO: f32 = 1.15;
/// The last metres straight at the gate.
const ANLAUF: f32 = 3.2;
/// So fast whoever comes late or walks round the outside of a bend catches up.
const EILE: f32 = 1.9;

fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(2. * PI) - PI
}
fn vor(o: Ort, w: f32, l: f32) -> Ort {
    [o[0] + l * w.sin(), o[1] + l * w.cos()]
}
/// Where this pair of hands belongs.
pub fn rammplatz((o, w): (Ort, f32), k: usize) -> Ort {
    let (s, c) = w.sin_cos();
    let [x, z] = PLATZ[k % 4];
    [o[0] + x * c + z * s, o[1] - x * s + z * c]
}
/// The middle of the trunk between two blows, before the outer face of this gate.
pub fn rammmitte(tor: &Bau) -> f32 {
    2.67 + TORFLUCHT[(tor.steht_als() > 0) as usize][0]
}
/// Has his hands at the trunk of that gate, or stands ready at his place.
pub fn an_der_ramme(m: &Mensch) -> bool {
    let hier = match m.plan().front() {
        Some(t) => matches!(t, Tun::Tu(_, _, Wirkung::Ramme(_))),
        // Between two rows of blows.
        None => m.haltung == Haltung::Ramme,
    };
    m.gegner.is_none() && hier
}

/// A trunk on its way: who has which corner of it, how far it is lifted, the way it still has to go, the next point last, and where it is.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Ramme {
    pub rammer: [u32; 4],
    pub hub: f32,
    pub weg: Vec<Ort>,
    pub lage: Option<(Ort, f32)>,
}
impl Ramme {
    pub(crate) fn von(b: &Bande) -> Self {
        Self { rammer: b.rammer, hub: b.rammhub, weg: b.rammweg.clone(), lage: b.geraet[0] }
    }
    /// The first four take the trunk; each keeps his side of it, and only who falls is replaced.
    pub(crate) fn mannschaft(&mut self, davor: &[u32]) {
        for k in 0..4 {
            if !davor.contains(&self.rammer[k]) {
                self.rammer[k] = davor.iter().copied().find(|i| !self.rammer.contains(i)).unwrap_or(0);
            }
        }
    }
}
impl Welt {
    /// Where the trunk hangs while they swing it at this gate.
    pub fn ramme_am_tor(&self, tor: &Bau) -> (Ort, f32) {
        let s = self.aussen(tor);
        (tor.welt([0., s * rammmitte(tor)]), bogen(tor.dreh + if s > 0. { PI } else { 0. }))
    }
    /// Where the trunk is, which way it points and how far it is lifted.
    pub fn ramme_lage(&self) -> Option<(Ort, f32, f32)> {
        let r = match self.rammbande() {
            Some((k, _)) => Ramme::von(&self.banden[k]),
            None => self.herrschaften.liste.iter().find_map(|h| h.dorf.ramme.clone())?,
        };
        r.lage.map(|(o, w)| (o, w, r.hub))
    }
    /// The band that has the trunk. Only one at a time brings one.
    pub(crate) fn rammbande(&self) -> Option<(usize, &Bau)> {
        self.banden.iter().enumerate().filter(|(_, b)| b.lager.is_none() && !b.dieb && !b.flieht && !b.zweite).find_map(|(k, b)| Some((k, self.bau(b.tor?)?)))
    }
    /// Those of a band who are still before the wall.
    pub(crate) fn davor(&self, b: &Bande) -> Vec<u32> {
        let rolle = Rolle::Raeuber(b.id);
        let mut v: Vec<u32> = self.leute.iter().filter(|x| x.rolle == rolle && x.tot().is_none() && x.hoch <= 0. && !self.drinnen(x.ort)).map(|x| x.id).collect();
        v.sort_unstable();
        v
    }
    pub(crate) fn mannschaft(&mut self, bande: u32, davor: &[u32]) {
        let Some(b) = self.banden.iter_mut().find(|b| b.id == bande && !b.zweite) else { return };
        let mut r = Ramme { rammer: b.rammer, ..Default::default() };
        r.mannschaft(davor);
        b.rammer = r.rammer;
    }
    pub(crate) fn rammzug(&mut self) {
        let Some((k, tor)) = self.rammbande() else { return };
        let (haelt, id, ziel) = (tor.haelt(), tor.id, self.ramme_am_tor(tor));
        let davor = self.davor(&self.banden[k]);
        let bande = self.banden[k].id;
        self.mannschaft(bande, &davor);
        let r = self.rammschritt(Ramme::von(&self.banden[k]), id, haelt, ziel);
        let b = &mut self.banden[k];
        (b.geraet[0], b.rammhub, b.rammweg) = (r.lage, r.hub, r.weg);
    }
    /// One step of a trunk: it lies until enough of them stand around it, then it goes with them.
    pub(crate) fn rammschritt(&mut self, r: Ramme, id: u32, haelt: bool, ziel: (Ort, f32)) -> Ramme {
        let Ramme { rammer, hub, mut weg, lage } = r;
        let wo = |i: u32| self.leute.iter().position(|m| m.id == i && i != 0);
        // Once they have it before them. In a village from before it is at the gate already.
        let mut ort = lage.unwrap_or_else(|| {
            let Some(m) = wo(rammer[0]).map(|i| &self.leute[i]) else { return ziel };
            let w = (ziel.0[0] - m.ort[0]).atan2(ziel.0[1] - m.ort[1]);
            // Clear of the logs around their fire.
            let platz = |l: f32| Some(self.liegeplatz(vor(m.ort, w, l), w)).filter(|&o| [-2.2, -1.1, 0., 1.1, 2.2].iter().all(|&l| self.lagerfrei(vor(o, w, l))));
            if abstand(m.ort, ziel.0) < 6. { ziel } else { ([2.6, 3.4, 4.2, 5., 5.8].into_iter().find_map(platz).unwrap_or(vor(m.ort, w, 2.6)), w) }
        });
        let da: Vec<(usize, usize)> = rammer.iter().enumerate().filter_map(|(k, &i)| Some((k, wo(i).filter(|&i| an_der_ramme(&self.leute[i]))?))).collect();
        let alle = rammer.iter().filter(|&&i| i != 0).count();
        // Two can lift it, so nobody waits for the slowest.
        let genug = haelt && da.len() >= 2 && (hub > 0. || da.len() + 1 >= alle);
        if !genug {
            for &(_, i) in &da {
                // Let go: only who has it in his hands thinks again.
                if hub > 0. {
                    let m = &mut self.leute[i];
                    m.plan_abbrechen();
                    Self::haltung(m, Haltung::Stehen);
                }
            }
            if self.takt % 5 == 0 {
                ort.0 = self.liegeplatz(ort.0, ort.1);
            }
            return Ramme { rammer, hub: 0., weg: vec![], lage: Some(ort) };
        }
        let dt = SCHRITT;
        let hub = (hub + dt / 0.9).min(1.);
        let am_ziel = |o: (Ort, f32)| abstand(o.0, ziel.0) < 0.02 && bogen(o.1 - ziel.1).abs() < 0.01;
        if hub >= 1. && !am_ziel(ort) {
            let nase = vor(ort.0, ort.1, PLATZ[0][1]);
            let anlauf = vor(ziel.0, ziel.1, PLATZ[0][1] - ANLAUF);
            if abstand(ort.0, ziel.0) < ANLAUF + 0.2 {
                // Straight in, and level with the leaves.
                weg.clear();
                let d = abstand(ort.0, ziel.0);
                let v = (0.8 * dt).min(d);
                if d > 0.001 {
                    ort.0 = [0, 1].map(|k| ort.0[k] + (ziel.0[k] - ort.0[k]) * v / d);
                }
                drehen(&mut ort.1, ziel.1, dt * 0.6);
            } else {
                if weg.first().is_none_or(|&e| abstand(e, anlauf) > 0.5) {
                    let karte = self.raeuberkarte();
                    weg = karte.as_deref().unwrap_or(&self.karte).suche(nase, anlauf).unwrap_or_default();
                    weg.reverse();
                    weg.pop();
                    match weg.first_mut() {
                        Some(e) => *e = anlauf,
                        None => weg.push(anlauf),
                    }
                }
                let mut v = TEMPO * dt;
                let mut neu = nase;
                while let Some(&z) = weg.last() {
                    let d = abstand(neu, z);
                    if d > v {
                        neu = [0, 1].map(|k| neu[k] + (z[k] - neu[k]) * v / d);
                        break;
                    }
                    (neu, v) = (z, v - d);
                    if weg.len() == 1 {
                        break;
                    }
                    weg.pop();
                }
                // The hands behind follow like the wheels of a cart.
                let ende = vor(ort.0, ort.1, PLATZ[2][1]);
                let w = (neu[0] - ende[0]).atan2(neu[1] - ende[1]);
                ort = (vor(neu, w, -PLATZ[0][1]), w);
            }
            if am_ziel(ort) {
                ort = ziel;
            }
        }
        let da_ist = am_ziel(ort);
        for (p, i) in da {
            let z = rammplatz(ort, p);
            let m = &mut self.leute[i];
            let d = abstand(m.ort, z);
            let v = (EILE * dt).min(d);
            if d > 0. {
                m.ort = [0, 1].map(|k| m.ort[k] + (z[k] - m.ort[k]) * v / d);
            }
            drehen(&mut m.blick, ort.1, dt * 3.);
            let geht = v > 0.02;
            if da_ist && !geht {
                if !matches!(m.plan().front(), None | Some(Tun::Tu(Haltung::Ramme, ..))) {
                    m.neuer_plan([Tun::Tu(Haltung::Ramme, 6., Wirkung::Ramme(id))].into());
                    Self::haltung(m, Haltung::Ramme);
                }
            } else {
                m.neuer_plan([Tun::Tu(Haltung::Gehen, 999., Wirkung::Ramme(id))].into());
                Self::haltung(m, if geht { Haltung::Gehen } else { Haltung::Stehen });
                m.tempo = v / dt;
            }
        }
        Ramme { rammer, hub, weg, lage: Some(ort) }
    }
    /// What one of the four does next: to his place at the trunk, wherever that is now, and hands on it.
    pub(crate) fn an_die_ramme(&self, m: &Mensch, b: &Ramme, k: usize, tor: u32, p: &mut std::collections::VecDeque<Tun>) {
        let Some(ramme) = b.lage else {
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Nichts));
            return;
        };
        let ort = rammplatz(ramme, k);
        // It is on its way: towards where it will be, and the last step beside it.
        let rollt = !b.weg.is_empty();
        let weit = abstand(m.ort, ort);
        if weit > if b.hub > 0. { 0.9 } else { 0.15 } {
            // Ahead of it he waits until it comes by.
            let voraus = (m.ort[0] - ort[0]) * ramme.1.sin() + (m.ort[1] - ort[1]) * ramme.1.cos();
            match () {
                _ if rollt && weit < 2.4 && voraus > 0. => p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Nichts)),
                _ if rollt => p.push_back(Tun::Renn(vor(ort, ramme.1, 1.6))),
                _ => p.push_back(Tun::Geh(ort)),
            }
            if rollt {
                return;
            }
        } else if m.haltung == Haltung::Ramme {
            // From one row of blows to the next without letting go.
            p.push_back(Tun::Tu(Haltung::Ramme, 6., Wirkung::Ramme(tor)));
            return;
        }
        if weit > 0.15 && b.hub <= 0. || bogen(m.blick - ramme.1).abs() > 0.01 {
            p.push_back(Tun::Schau(vor(if b.hub > 0. { m.ort } else { ort }, ramme.1, 4.)));
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 0.7, Wirkung::Ramme(tor)));
    }
}
