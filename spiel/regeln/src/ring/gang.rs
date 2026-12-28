//! On top of the wall.
use super::{Aufgang, BRUECKE, GANG, GANG_Z, PFOSTEN, zur_strecke};
use crate::bauen::{Art::*, Bau};
use crate::leute::Mensch;
use crate::{Ort, Welt, abstand};
use std::collections::{HashMap, VecDeque};

impl Welt {
    // On top
    /// The boards under somebody's feet up there.
    pub fn gang_y(&self, p: Ort) -> f32 {
        if let Some((_, y)) = self.festleiter(p) {
            return y;
        }
        if let Some((y, _)) = self.laube(p) {
            return y;
        }
        let boden = self.land.y(p);
        let nah = self
            .bauten
            .iter()
            .chain(self.fremdes_stueck(p))
            .filter(|b| b.art != Eckturm)
            .filter_map(|b| b.wehr.as_ref().map(|w| (zur_strecke(p, w.a, w.b), b, w)))
            .min_by(|a, b| a.0.0.total_cmp(&b.0.0));
        let Some(((d, t), b, w)) = nah else { return boden };
        if d > 3.2 {
            return boden;
        }
        let g = GANG[b.steht_als().min(2) as usize];
        // A wooden gate stands level between its posts, with steps on both sides.
        let (mut t, mut steigt) = (t, 0.);
        if b.art == Tor && b.steht_als() == 0 {
            let l = abstand(w.a, w.b);
            let x = (t - 0.5) * l;
            steigt = ((l / 2. - x.abs()) / 0.95).clamp(0., 1.) * (BRUECKE - g);
            t = 0.5 + x.signum() * (x.abs() - PFOSTEN).max(0.) / (l - 2. * PFOSTEN).max(0.1);
        }
        let grund = self.land.y(w.a) * (1. - t) + self.land.y(w.b) * t;
        grund + g + steigt
    }
    /// Behind stone, in a tower or the room over a gate.
    pub fn verborgen(&self, m: &Mensch) -> bool {
        m.hoch > 0.9
            && self.bauten.iter().chain(self.burgtore()).any(|b| match b.art {
                Eckturm => b.steht_als() > 0 && b.haelt() && abstand(b.ort, m.ort) < 1.75,
                Tor => b.steht_als() > 0 && b.haelt() && b.drin(m.ort, 0.1),
                _ => false,
            })
    }
    /// The point on the boards at a joint.
    fn eckpunkt(&self, p: Ort) -> Ort {
        let mut n = [0f32; 2];
        for b in self.bauten.iter().filter(|b| b.art != Eckturm && b.ende(p)) {
            let (s, c) = b.dreh.sin_cos();
            n = [n[0] + s, n[1] + c];
        }
        let l = n[0].hypot(n[1]).max(0.2);
        // Two pieces at an angle: the boards meet a little further in.
        let weit = GANG_Z / (l / 2.).clamp(0.6, 1.);
        [p[0] + n[0] / l * weit, p[1] + n[1] / l * weit]
    }
    /// Over the boards from one piece to another: the corners on the way.
    pub(crate) fn gang(&self, von: u32, nach: u32) -> Option<Vec<Ort>> {
        let stein = self.bau(von)?.stufe > 0;
        let geht = |id: u32| self.bau(id).is_some_and(|b| b.gangbar() && (b.stufe > 0) == stein);
        let mut her: HashMap<u32, u32> = HashMap::from([(von, von)]);
        let mut offen = VecDeque::from([von]);
        while let Some(i) = offen.pop_front() {
            if i == nach {
                break;
            }
            for &j in self.ring.nachbarn.get(&i).into_iter().flatten() {
                if !her.contains_key(&j) && geht(j) {
                    her.insert(j, i);
                    offen.push_back(j);
                }
            }
        }
        let mut k = nach;
        let mut kette = vec![k];
        while k != von {
            k = *her.get(&k)?;
            kette.push(k);
        }
        kette.reverse();
        let ecke = |i: u32, j: u32| {
            let (a, b) = (self.bau(i)?.wehr.as_ref()?, self.bau(j)?);
            Some(if b.ende(a.a) { a.a } else { a.b })
        };
        kette.windows(2).map(|p| ecke(p[0], p[1]).map(|e| self.eckpunkt(e))).collect()
    }
    /// Pieces one can reach on top from this one, and how many joints away.
    pub(crate) fn gangweite(&self, von: u32) -> Vec<(u32, usize)> {
        let Some(b) = self.bau(von) else { return vec![] };
        let stein = b.stufe > 0;
        let mut aus = vec![(von, 0)];
        let mut k = 0;
        while k < aus.len() {
            let (i, n) = aus[k];
            k += 1;
            for &j in self.ring.nachbarn.get(&i).into_iter().flatten() {
                if aus.iter().all(|x| x.0 != j) && self.bau(j).is_some_and(|b| b.gangbar() && (b.stufe > 0) == stein) {
                    aus.push((j, n + 1));
                }
            }
        }
        aus
    }
    /// The piece somebody stands on.
    pub(crate) fn unter_fuss(&self, p: Ort) -> Option<u32> {
        let auf = |b: &&Bau| b.art != Eckturm && b.gangbar();
        self.bauten
            .iter()
            .filter(auf)
            .filter_map(|b| b.wehr.as_ref().map(|w| (zur_strecke(p, w.a, w.b).0, b.id)))
            .filter(|x| x.0 < 2.)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Off the ladder one steps onto the middle of the boards.
    pub(crate) fn vom_gelaender(&self, a: &Aufgang) -> Ort {
        let Some(m) = self.bau(a.mauer) else { return a.oben };
        let (s, c) = m.dreh.sin_cos();
        m.welt([(a.oben[0] - m.ort[0]) * c - (a.oben[1] - m.ort[1]) * s, GANG_Z])
    }
    /// Climbing down: along the boards to the nearest ladder and down it.
    pub(crate) fn hinab(&self, ort: Ort) -> Option<Vec<crate::leute::Tun>> {
        use crate::leute::Tun;
        if let Some((fuss, _)) = self.festleiter(ort) {
            return Some(vec![Tun::Steig(fuss, false)]);
        }
        if let Some(fuss) = self.fremder_fuss(ort) {
            return Some(vec![Tun::Steig(fuss, false)]);
        }
        let hier = self.unter_fuss(ort)?;
        let weg = |a: &Aufgang| self.gang(hier, a.mauer).map(|w| (w.len(), w));
        let (a, (_, w)) = self.ring.aufgaenge.iter().filter_map(|a| weg(a).map(|w| (a, w))).min_by_key(|x| x.1.0)?;
        let mut p: Vec<Tun> = w.into_iter().map(Tun::Gang).collect();
        p.push(Tun::Gang(a.oben));
        p.push(Tun::Steig(a.fuss, false));
        Some(p)
    }
}
