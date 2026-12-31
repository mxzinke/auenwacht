//! The dance round the maypole: everybody takes a ribbon, all wait until they are together, then twice round and a cheer.
use crate::fest::{Aufbau, Feier, Festding};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, TAU};

/// So many ribbons are long enough, and so far from the pole one goes with it.
pub const BAENDER: u8 = 8;
pub const KREIS: f32 = 2.3;
/// Room for the dance, with an elbow's breadth.
pub const TANZBODEN: f32 = KREIS + 0.6;
const RUNDEN: f32 = 2.;
/// A dancing step, metres a second, and how long it takes to get into it.
const SCHRITT: f32 = 0.95;
const ANLAUF: f32 = 1.5;
/// Nobody dances with less. So long one waits: for more, for those on their way, and before giving up.
const MINDESTENS: usize = 4;
const GEDULD: [f32; 3] = [9., 20., 26.];
/// Seconds to catch one's breath before the next dance.
const PAUSE: f32 = 18.;

/// How far round they have come so long after the first step.
pub fn winkel(t: f32) -> f32 {
    let w = SCHRITT / KREIS;
    let bis = RUNDEN * TAU / w + ANLAUF;
    let t = t.clamp(0., bis);
    let rand = |t: f32| if t < ANLAUF { t * t / (2. * ANLAUF) } else { t - ANLAUF / 2. };
    w * if t < bis / 2. { rand(t) } else { bis - ANLAUF - rand(bis - t) }
}
fn dauer() -> f32 {
    RUNDEN * TAU * KREIS / SCHRITT + ANLAUF
}
impl Aufbau {
    /// Which way from the pole ribbon `nr` is by now.
    pub fn bandwinkel(&self, nr: u8) -> f32 {
        self.dreh + nr as f32 / BAENDER as f32 * TAU + winkel(self.reigen)
    }
    fn bandplatz(&self, nr: u8) -> Ort {
        let w = self.bandwinkel(nr);
        [self.ort[0] + KREIS * w.sin(), self.ort[1] + KREIS * w.cos()]
    }
}
/// The ribbon this one has in hand, or is going to take.
fn haelt(m: &Mensch, id: u32, k: u8) -> Option<u8> {
    m.plan().iter().find_map(|t| match t {
        Tun::Tu(_, _, Wirkung::Reigen(i, j, nr)) if (*i, *j) == (id, k) => Some(*nr),
        _ => None,
    })
}
impl Mensch {
    /// Has taken hold of ribbon so and so of the maypole.
    pub fn am_band(&self) -> Option<u8> {
        match self.plan().front() {
            Some(Tun::Tu(_, _, Wirkung::Reigen(.., nr))) => Some(*nr),
            _ => None,
        }
    }
}
impl Welt {
    /// How much of the ground around it is free to dance on: 1 all of it.
    pub(crate) fn tanzboden(&self, o: Ort, dinge: &[Aufbau]) -> f32 {
        let frei = |w: f32, r: f32| {
            let p = [o[0] + r * w.sin(), o[1] + r * w.cos()];
            self.karte.frei(p) && dinge.iter().all(|a| a.weit_weg(p) > 0.4)
        };
        (0..32).filter(|k| frei(*k as f32 / 32. * TAU, [KREIS, TANZBODEN][k % 2])).count() as f32 / 32.
    }
    /// Where on the market the maypole goes: with room to dance around it, and as near to the stage as that allows.
    pub(crate) fn maiplatz(&self, wo: impl Fn(f32, f32) -> Ort, dinge: &[Aufbau]) -> Ort {
        let orte = (0..24).flat_map(|k| [4.4, 4.9, 5.4, 6., 6.6].map(|r| (k as f32 / 24. * TAU, r)));
        let wert = |(w, r): (f32, f32)| {
            let o = wo(w, r);
            let baum = (self.land.baeume.iter()).all(|b| abstand(b.ort, o) > TANZBODEN + 0.6);
            let nah = w.min(TAU - w);
            20. * self.tanzboden(o, dinge) + if self.karte.frei(o) { 5. } else { 0. } + if baum { 3. } else { 0. } - 0.5 * nah
        };
        orte.max_by(|a, b| wert(*a).total_cmp(&wert(*b))).map_or(wo(0.56, 7.2), |(w, r)| wo(w, r))
    }
    /// Takes one of the ribbons, if there is one to be had.
    pub(crate) fn zum_reigen(&self, m: &Mensch, f: &Feier, p: &mut VecDeque<Tun>) -> bool {
        let Some((k, a)) = f.dinge.iter().enumerate().find(|(_, a)| a.was == Festding::Maibaum && a.fertig()) else { return false };
        let k = k as u8;
        if a.reigen != 0. || abstand(m.ort, a.ort) > 24. {
            return false;
        }
        let vergeben: Vec<u8> = self.leute.iter().filter(|x| x.id != m.id).filter_map(|x| haelt(x, f.id, k)).collect();
        let platz = (0..BAENDER).map(|nr| (nr, a.bandplatz(nr)));
        if platz.clone().any(|(_, o)| !self.karte.frei(o)) {
            return false;
        }
        let Some((nr, o)) = platz.filter(|x| !vergeben.contains(&x.0)).min_by(|x, y| abstand(x.1, m.ort).total_cmp(&abstand(y.1, m.ort))) else { return false };
        p.push_back(if m.wer == Wer::Kind { Tun::Renn(o) } else { Tun::Geh(o) });
        p.extend([Tun::Schau(a.ort), Tun::Tu(Haltung::Tanzen, 90., Wirkung::Reigen(f.id, k, nr)), Tun::Schau(a.ort)]);
        p.push_back(Tun::Tu([Haltung::Jubeln, Haltung::Lachen, Haltung::Jubeln][m.id as usize % 3], 2.4, Wirkung::Nichts));
        true
    }
    /// With the ribbon in hand. True ends it.
    pub(crate) fn reigen(&mut self, m: &mut Mensch, id: u32, k: u8, nr: u8, dt: f32) -> bool {
        let n = 1 + self.leute.iter().filter(|x| x.id != m.id && x.am_band().is_some()).count();
        let kommt = self.leute.iter().any(|x| x.id != m.id && x.am_band().is_none() && haelt(x, id, k).is_some());
        let Some(a) = self.feier.as_mut().filter(|f| f.id == id && f.laeuft).and_then(|f| f.dinge.get_mut(k as usize)) else { return true };
        if a.reigen < 0. || a.reigen == 0. && m.seit > GEDULD[2] {
            return true;
        }
        if a.reigen > 0. || n >= BAENDER as usize || n >= MINDESTENS && m.seit > GEDULD[kommt as usize] {
            a.reigen += dt / n as f32;
        }
        if a.reigen >= dauer() {
            a.reigen = -PAUSE;
            m.tempo = 0.;
            return true;
        }
        let ziel = a.bandplatz(nr);
        let d = abstand(m.ort, ziel);
        if a.reigen > 0.3 && d > 0.5 {
            // They have started without him.
            return true;
        }
        let s = (1.6 * dt / d.max(0.001)).min(1.);
        m.ort = [m.ort[0] + (ziel[0] - m.ort[0]) * s, m.ort[1] + (ziel[1] - m.ort[1]) * s];
        m.tempo = d * s / dt;
        // Shoulder to the pole while it goes round, before that one looks at each other.
        let w = a.bandwinkel(nr) + if a.reigen > 0. { FRAC_PI_2 } else { FRAC_PI_2 * 2. };
        crate::leute::drehen(&mut m.blick, w, dt * 4.);
        false
    }
    /// Once a second: a dance everybody has left is over.
    pub(crate) fn reigen_sekunde(&mut self) {
        let tanzt = self.leute.iter().any(|m| m.am_band().is_some());
        for a in self.feier.iter_mut().flat_map(|f| &mut f.dinge).filter(|a| a.reigen != 0.) {
            a.reigen = if a.reigen < 0. {
                (a.reigen + 1.).min(0.)
            } else if tanzt {
                a.reigen
            } else {
                -PAUSE
            };
        }
    }
    /// Is this where they dance round the maypole?
    pub(crate) fn im_reigen(&self, o: Ort) -> bool {
        self.feier.iter().flat_map(|f| &f.dinge).any(|a| a.was == Festding::Maibaum && a.fertig() && abstand(a.ort, o) < TANZBODEN + 0.5)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn der_reigen_beginnt_und_endet_sanft_und_kommt_ganz_herum() {
        let bis = dauer();
        assert_eq!(winkel(0.), 0.);
        assert!((winkel(bis) - RUNDEN * TAU).abs() < 1e-3, "{}", winkel(bis));
        let mut alt = 0.;
        for k in 1..=(bis * 10.) as usize {
            let w = winkel(k as f32 / 10.);
            let v = (w - alt) * KREIS * 10.;
            assert!((-1e-3..SCHRITT + 0.02).contains(&v), "{v} m/s nach {k} Zehnteln");
            alt = w;
        }
    }
}
