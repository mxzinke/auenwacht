//! The lookout: by turns one guard of each watchtower stands on its platform, and on a quiet afternoon one of them walks out to an outpost.
//! He counts as standing at the foot of it, as he would at any other door on his round: that is where he is met, and where he
//! runs from when the horn blows. The picture takes him up and down, see bild/src/leute/ausguck.rs.
use crate::bauen::{Art::*, Bau};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

/// Hours one of them stays up there before it is the next one's turn.
const WACHE: f32 = 1.5;
/// Seconds until he thinks again whether he is still needed there.
const BLEIBT: f32 = 30.;
/// As long as it takes to come down.
const HERAB: f32 = 15.;

impl Welt {
    /// Where he stands for the rules: beside the door of the tower, beside the ladder of the outpost.
    fn fuss_des_turms(&self, b: &Bau) -> Option<Ort> {
        let vorn = b.mass()[1] / 2. + 0.9;
        [1.3, -1.3, 1.9, -1.9].map(|x| b.welt([x, vorn])).into_iter().find(|&o| self.karte.frei(o))
    }
    /// Up for his turn, and when it is over the rules wait for him at the foot.
    pub(crate) fn ausguck(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.zieht_auf(m, p) {
            return true;
        }
        let Some(turm) = m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.art == Wachturm && !self.alarm() && self.am_fuss(m, b)) else { return false };
        let vorn = turm.mass()[1] / 2. + 2.4;
        let weg = [0., 1.4, -1.4].map(|x| turm.welt([x, vorn])).into_iter().find(|&o| self.karte.frei(o)).unwrap_or(turm.tuer());
        p.extend([Tun::Tu(Haltung::Stehen, HERAB, Wirkung::Nichts), Tun::Geh(weg)]);
        true
    }
    fn am_fuss(&self, m: &Mensch, b: &Bau) -> bool {
        self.fuss_des_turms(b).is_some_and(|o| abstand(m.ort, o) < 0.05)
    }
    /// Who has his turn on which tower.
    fn zieht_auf(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let h = self.stunde();
        let tags = (14. ..17.).contains(&h);
        let runde = (h / WACHE) as usize;
        // In the dead of night only every other watch, for the streets want their lanterns too.
        let dran = tags || h > 19.5 && h < 22.5 || h < 5.5 && runde.is_multiple_of(2);
        if !dran || self.alarm() || m.miliz > 0 || m.posten.is_some() {
            return false;
        }
        let Some(turm) = m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.art == Wachturm && b.fertig() && !b.abriss()) else { return false };
        // Where there is a walk on the wall the bows belong up there.
        let mauer = !self.ring.aufgaenge.is_empty();
        let taugt = |x: &&Mensch| x.arbeit == Some(turm.id) && self.ist_wache(x) && !(mauer && self.schuetze(x));
        // First the straw man: nobody learns more slowly because the tower is manned.
        if !taugt(&m) || self.will_ueben(m).is_some() {
            return false;
        }
        // Whoever is planning is not in the list while he does.
        let mut wachen: Vec<&Mensch> = self.leute.iter().filter(|x| x.id != m.id).filter(taugt).chain([m]).collect();
        wachen.sort_unstable_by_key(|x| x.id);
        // A single guard has the whole village to go round at night.
        if wachen.len() < 2 && !tags {
            return false;
        }
        let n = wachen.len();
        wachen.rotate_left((self.tag() as usize + runde) % n);
        let nr = wachen.iter().position(|x| x.id == m.id).unwrap_or(0);
        // Whoever has his turn may be at table, far off or at the straw man, then the next one steps in, and stays till the watch changes.
        let weg = |x: &&Mensch| x.drin.is_some() || abstand(x.ort, turm.ort) > 45. || self.will_ueben(x).is_some();
        let besetzt = wachen.iter().any(|x| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Ausguck(i)) if *i == turm.id)));
        let oben = nr + 1 < n && self.am_fuss(m, turm);
        let hoch = if (oben || wachen[..nr].iter().all(weg)) && !besetzt {
            Some(turm)
        } else if nr > 0 && h < 15.8 && tags && !self.bauten.iter().any(|b| b.art == Wachturm && b.id < turm.id) && !self.leute.iter().any(|x| self.zum_vorposten(x)) {
            // One outpost a day, and there before it is dark: some fifty metres an hour.
            let posten: Vec<&Bau> =
                self.bauten.iter().filter(|b| b.art == Vorposten && b.fertig() && !b.abriss() && !self.banden.iter().any(|x| abstand(x.start, b.ort) < 45.)).collect();
            posten
                .get(self.tag() as usize % posten.len().max(1))
                .copied()
                .filter(|b| self.fuss_des_turms(b).and_then(|o| self.karte.suche(m.ort, o)).is_some_and(|weg| h + crate::strasse::laenge(&weg) / 50. < 17.3))
        } else {
            None
        };
        let Some((b, ort)) = hoch.and_then(|b| Some((b, self.fuss_des_turms(b)?))) else { return false };
        if abstand(m.ort, ort) > 0.05 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Tu(Haltung::Stehen, if b.art == Vorposten { 2. * BLEIBT } else { BLEIBT }, Wirkung::Ausguck(b.id)));
        if b.art == Vorposten {
            p.push_back(Tun::Tu(Haltung::Stehen, HERAB, Wirkung::Nichts));
        }
        true
    }
    fn zum_vorposten(&self, m: &Mensch) -> bool {
        m.plan().iter().any(|t| matches!(*t, Tun::Tu(_, _, Wirkung::Ausguck(i)) if self.bau(i).is_some_and(|b| b.art == Vorposten)))
    }
    /// The tower or outpost somebody is on just now, as far as the picture goes.
    pub fn auf_ausguck(&self, m: &Mensch) -> Option<u32> {
        match m.plan().front() {
            Some(&Tun::Tu(_, _, Wirkung::Ausguck(id))) if m.gegner.is_none() && m.tot().is_none() && self.bau(id).is_some_and(|b| b.fertig()) => Some(id),
            _ => None,
        }
    }
}
