//! Archers of another lord on the walk beside his gate. As long as it is shut they shoot at whoever swings the trunk; once it is down they
//! come down as well. The walk is the one our own guards have, on his wall.
use super::Seite;
use super::rotte::{Macht, Rotte, Stand, Truppenart};
use crate::bauen::{Art, Bau};
use crate::kampf::LOSLASSEN;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::ring::{GANG_Z, zur_strecke};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

/// By how far the wall is: men who keep watch at the gate beside the soldiers of the book, and archers who find room on the walk.
pub(super) const TORWACHE: [u16; 4] = [0, 1, 2, 4];
pub(super) const SCHARTEN: [usize; 4] = [0, 2, 4, 6];
/// How far he shoots from up there.
const WEIT: f32 = 22.;
/// Seconds between two arrows: they have few, and wait until somebody shows himself.
const LAUERT: [f32; 2] = [6., 10.];
/// Men one archer up there costs us until the gate is down, if nobody shoots back.
const KOSTET: f32 = 1.3;

impl Welt {
    /// Men at the gate of this lord whom the book does not count as soldiers.
    pub fn torwache(&self, nr: u8) -> u16 {
        let Some(h) = self.herrschaft(nr).filter(|h| h.vogtei.is_none()) else { return 0 };
        TORWACHE[h.buch.mauer.min(3) as usize].min((h.buch.erwachsene() / 5.) as u16)
    }
    /// Our people are before the shut gate.
    fn vom_wall(&self, nr: u8) -> bool {
        self.belagert(nr) && self.burgtor(nr).is_some_and(super::tor::zu)
    }
    /// The piece of wall of another lord under this spot, or right beside it.
    pub(crate) fn fremdes_stueck(&self, p: Ort) -> Option<&Bau> {
        let h = self.herrschaften.liste.iter().find(|h| abstand(h.platz.ort, p) < 16.)?;
        let nah = h.dorf.bauten.iter().filter(|b| b.haelt()).filter_map(|b| b.wehr.as_ref().map(|w| (zur_strecke(p, w.a, w.b).0, b)));
        nah.filter(|x| x.0 < 1.6).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// The foot of the ladder below somebody on such a wall.
    pub(crate) fn fremder_fuss(&self, p: Ort) -> Option<Ort> {
        let b = self.fremdes_stueck(p)?;
        self.leiterfuss(b, b.hier(p)[0])
    }
    fn leiterfuss(&self, b: &Bau, x: f32) -> Option<Ort> {
        let frei = |v: [f32; 2]| Some(b.welt(v)).filter(|&o| self.karte.frei(o));
        [0., 0.6, -0.6, 1.2, -1.2].into_iter().find_map(|d| [-2.1, -2.5, -1.8, -2.9].into_iter().find_map(|z| frei([x + d, z])))
    }
    /// Where an archer stands on the wall of this lord, the nearest to the gate first, and the foot of his ladder.
    fn scharten(&self, nr: u8) -> Vec<(Ort, Ort)> {
        let (Some(tor), Some(h), Some(hof)) = (self.burgtor(nr), self.herrschaft(nr), self.burghof(nr)) else { return vec![] };
        let vorn = tor.welt([0., 3.]);
        let mauern = h.dorf.bauten.iter().filter(|b| b.art == Art::Mauer && b.haelt() && abstand(b.ort, tor.ort) < 12.);
        let mut v: Vec<(f32, Ort, Ort)> = mauern
            .flat_map(|b| [-1.5, 0., 1.5].map(|x| (b, x)))
            .filter_map(|(b, x)| {
                let o = b.welt([x, GANG_Z]);
                let fuss = self.leiterfuss(b, x).filter(|&f| self.in_der_burg(nr, f))?;
                Some((abstand(o, vorn), o, fuss)).filter(|_| self.sicht_von(o, vorn, true))
            })
            .collect();
        // Where houses lean against the wall there is still the room over the gate.
        v.extend([-0.8, 0.8].map(|x| (100., tor.welt([x, GANG_Z]), tor.welt([x, -2.3]))));
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Whoever cannot get to the foot from the yard has no business there.
        let geht = |f: Ort| self.karte.sieht(hof, f) || self.karte.suche(hof, f).is_some_and(|w| w.iter().all(|&o| self.in_der_burg(nr, o)));
        v.into_iter().map(|x| (x.1, x.2)).filter(|x| geht(x.1)).take(SCHARTEN[h.buch.mauer.min(3) as usize]).collect()
    }
    /// Up to a free place on the wall. False: there is none, or nothing to shoot at.
    pub(super) fn auf_den_wall(&self, m: &Mensch, r: &Rotte, p: &mut VecDeque<Tun>) -> bool {
        let Seite::Herr(nr) = r.seite else { return false };
        if r.art != Truppenart::Bogen || r.stand == Stand::Flieht || !m.waffe || !self.vom_wall(nr) || !self.in_der_burg(nr, m.ort) {
            return false;
        }
        let rolle = Rolle::Nachbar(nr);
        let besetzt: Vec<Ort> = self
            .leute
            .iter()
            .filter(|x| x.id != m.id && x.rolle == rolle && x.tot().is_none())
            .filter_map(|x| x.plan().iter().find_map(|t| if let Tun::Steig(z, true) = t { Some(*z) } else { None }).or((x.hoch > 0.).then_some(x.ort)))
            .collect();
        let Some((oben, fuss)) = self.scharten(nr).into_iter().find(|s| besetzt.iter().all(|&o| abstand(o, s.0) > 1.)) else { return false };
        if abstand(m.ort, fuss) > 0.05 {
            p.push_back(Tun::Renn(fuss));
        }
        p.extend([Tun::Schau(oben), Tun::Steig(oben, true)]);
        true
    }
    /// What he does up there.
    pub(crate) fn schuetze_oben(&mut self, m: &Mensch, nr: u8, p: &mut VecDeque<Tun>) {
        let flieht = m.rotte.and_then(|r| self.rotte(r)).is_none_or(|r| r.stand == Stand::Flieht);
        if flieht || m.hoch < 1. || !self.vom_wall(nr) {
            p.push_back(Tun::Steig(self.innenfuss(m.ort), false));
            return;
        }
        let sieht = |x: &&Mensch| (1.2..WEIT).contains(&abstand(x.ort, m.ort)) && self.sicht_von(m.ort, x.ort, true);
        // First those at the trunk.
        let wert = |x: &Mensch| abstand(x.ort, m.ort) + if self.rammhand(x.id).is_some() { 0. } else { 30. };
        let ziel = self.gegner_fuer(m).filter(sieht).min_by(|a, b| wert(a).total_cmp(&wert(b))).map(|x| (x.id, x.ort));
        let warten = self.zufall.zwischen(LAUERT[0], LAUERT[1]);
        match ziel {
            Some((id, ort)) => p.extend([
                Tun::Schau(ort),
                Tun::Tu(Haltung::Schuss, LOSLASSEN, Wirkung::Pfeil(id)),
                Tun::Tu(Haltung::Schuss, 0.85, Wirkung::Nichts),
                Tun::Tu(Haltung::Stehen, warten, Wirkung::Nichts),
            ]),
            None => {
                let vorn = self.burgtor(nr).map_or(m.ort, |t| t.welt([0., 12.]));
                p.extend([Tun::Schau(vorn), Tun::Tu(Haltung::Stehen, 1., Wirkung::Nichts)]);
            }
        }
    }
    /// What is left of ours once the gate is down. Bows of our own clear the wall, without them it costs a man for every few arrows.
    pub(super) fn unter_dem_wall(&self, wir: Macht, rotten: &[u32], nr: u8) -> Macht {
        let Some(h) = self.herrschaft(nr).filter(|_| self.burgtor(nr).is_some_and(|t| t.haelt())) else { return wir };
        let zahl = |r: &Rotte| self.rottenleute(r).count();
        let dort = if h.dorf.da {
            self.herrschaften.rotten.iter().filter(|r| r.seite == Seite::Herr(nr) && r.art == Truppenart::Bogen).map(zahl).sum()
        } else {
            let heer = h.buch.heer();
            (self.torwache(nr) + if heer >= 6 { heer / 3 } else { 0 }) as usize
        };
        let oben = dort.min(SCHARTEN[h.buch.mauer.min(3) as usize]) as f32;
        let bogen = rotten.iter().filter_map(|&r| self.rotte(r)).filter(|r| r.art == Truppenart::Bogen).map(zahl).sum::<usize>() as f32;
        Macht { koepfe: (wir.koepfe - KOSTET * oben / (1. + bogen / 2.)).max(0.), ..wir }
    }
    /// Archers above who can reach this spot.
    pub(super) fn unter_pfeilen(&self, o: Ort) -> bool {
        self.leute.iter().any(|x| matches!(x.rolle, Rolle::Nachbar(_)) && x.hoch >= 1. && x.tot().is_none() && abstand(x.ort, o) < WEIT)
    }
    /// Ours from below at one on the wall, or anybody on level ground.
    pub(crate) fn schusssicht(&self, a: &Mensch, z: &Mensch) -> bool {
        if z.hoch > 0.5 && matches!(z.rolle, Rolle::Nachbar(_)) { self.sicht_von(z.ort, a.ort, true) } else { self.sicht_von(a.ort, z.ort, a.hoch > 0.5) }
    }
}
#[cfg(test)]
mod tests {
    use crate::Welt;
    use crate::herrschaft::platz::{Landstrich, Platz};
    /// Behind every wall there is a place for an archer, and he can get to it.
    #[test]
    fn auf_jeder_mauer_steht_einer() {
        use Landstrich::*;
        for strich in [Auwald, Heide, Nadelwald, Hochalm, Rodung] {
            let mut w = Welt::probeland(1, None);
            w.herrschaften_gruenden(&[Platz { ort: [104., -100.], dreh: -0.8, strich, ..Default::default() }], true);
            assert!(w.torwache(0) == 0 && w.scharten(0).is_empty(), "ohne Mauer");
            let mut wache = 0;
            for mauer in 1..=3 {
                w.herrschaften.liste[0].buch.mauer = mauer;
                w.burgen_ausrichten();
                w.schritt();
                let v = w.scharten(0);
                assert!(w.torwache(0) >= wache.max(1), "{mauer}: {}", w.torwache(0));
                wache = w.torwache(0);
                assert!(v.len() >= 2 && v.iter().all(|x| w.fremder_fuss(x.0).is_some()), "{:?} {mauer}", w.burgplan(0));
            }
        }
    }
}
