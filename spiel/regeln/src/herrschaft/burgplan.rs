//! Which castle a lord has, and where its walls stand: the wall pieces and the gate of the rules lie on the line one sees.
//! The drawing is in `zimmerei/src/fremdburg`. The numbers are here once more, and the test at the end holds both together.
use super::platz::{Landstrich, Platz};
use crate::ring::TORWEIT;
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// A box in the frame of the castle: its middle, its turn and its size.
type Kasten = (Ort, f32, Ort);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Burgplan {
    /// A mound with a tower on it, and a hall at its foot.
    Turmhuegel,
    /// Houses in a ring with their backs to the wall.
    Rundling,
    /// A stone house in the middle of its pond.
    Wasserburg,
    /// Steep and narrow on a rock.
    Hoehenburg,
    /// A manor with barn and stable behind a ditch.
    Gutshof,
}
/// What the castle of another lord is: from this follow its door, its walls and the room in its yard.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fremdburg {
    pub plan: Burgplan,
    /// How far its wall is: 0 fence, 1 stakes, 2 stone, 3 stone with a walk.
    pub stufe: u8,
}
/// Water round a castle, from the wall to the bank. Both lines are round, or nearly square the higher the second number is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Graben {
    innen: [f32; 2],
    aussen: [f32; 2],
}
/// The middle of the yard. From the gate to here nothing ever stands in the way.
pub const HOF: Ort = [0., 5.1];
/// Half the width of the bridge.
const STEG: f32 = 1.6;

impl Burgplan {
    pub const ALLE: [Self; 5] = [Self::Turmhuegel, Self::Rundling, Self::Wasserburg, Self::Hoehenburg, Self::Gutshof];
    /// Which plans suit the ground, the best first.
    fn passt(strich: Landstrich) -> [Self; 3] {
        use Burgplan::*;
        match strich {
            Landstrich::Auwald => [Wasserburg, Turmhuegel, Gutshof],
            Landstrich::Heide => [Rundling, Gutshof, Turmhuegel],
            Landstrich::Moor => [Wasserburg, Rundling, Turmhuegel],
            Landstrich::Nadelwald => [Turmhuegel, Hoehenburg, Rundling],
            Landstrich::Wacholder => [Hoehenburg, Rundling, Gutshof],
            Landstrich::Flussaue => [Wasserburg, Gutshof, Rundling],
            Landstrich::Hochalm => [Hoehenburg, Turmhuegel, Gutshof],
            Landstrich::Eichenhain => [Turmhuegel, Gutshof, Rundling],
            Landstrich::Karst => [Hoehenburg, Rundling, Wasserburg],
            Landstrich::Rodung => [Gutshof, Rundling, Turmhuegel],
        }
    }
    /// One plan for each lord of a land, no two alike.
    pub fn verteilt(striche: impl IntoIterator<Item = Landstrich>) -> Vec<Self> {
        let mut weg: Vec<Self> = vec![];
        for s in striche {
            let wahl = Self::passt(s).into_iter().chain(Self::ALLE).find(|p| !weg.contains(p));
            weg.push(wahl.unwrap_or(Self::passt(s)[0]));
        }
        weg
    }
    /// The line of the wall in the frame of the place, from the post right of the gate round to the one left of it.
    /// From corner to corner stands one piece, and between the last and the first the gate.
    pub fn umriss(self) -> Vec<Ort> {
        const TOR: f32 = TORWEIT / 2.;
        let rund = |r: f32| {
            let von = (TOR / r).asin();
            (0..=14).map(|i| (von + (TAU - 2. * von) * i as f32 / 14.).sin_cos()).map(|(s, c)| [r * s, r * c]).collect()
        };
        let gespiegelt = |v: &[Ort]| v.iter().copied().chain(v.iter().rev().filter(|p| p[0] > 0.).map(|p| [-p[0], p[1]])).collect();
        match self {
            Self::Turmhuegel => rund(12.),
            Self::Rundling => rund(11.7),
            Self::Wasserburg => gespiegelt(&[[TOR, 8.1], [8.1, 8.1], [8.1, 2.7], [8.1, -2.7], [8.1, -8.1], [2.7, -8.1]]),
            Self::Hoehenburg => vec![
                [TOR, 11.3],
                [6.6, 10.4],
                [10.3, 6.1],
                [11.3, 0.6],
                [10.8, -2.8],
                [10.4, -5.4],
                [6.4, -10.1],
                [0.6, -11.7],
                [-5.6, -10.6],
                [-10., -6.2],
                [-10.8, -2.8],
                [-11.4, -0.4],
                [-10.6, 5.7],
                [-6.8, 10.3],
                [-TOR, 11.3],
            ],
            Self::Gutshof => gespiegelt(&[[TOR, 10.6], [5.7, 10.46], [9.23, 9.23], [10.46, 4.8], [10.6, 0.], [10.46, -4.8], [9.23, -9.23], [4.8, -10.46], [0., -10.6]]),
        }
    }
    /// The sides of it where rock keeps everybody out and no wall is needed.
    pub fn fels(self) -> std::ops::Range<usize> {
        if self == Self::Hoehenburg { 4..10 } else { 0..0 }
    }
    /// Where its wall pieces stand, end to end, and last of all the gate.
    pub fn stuecke(self) -> Vec<(Ort, Ort)> {
        let u = self.umriss();
        (0..u.len()).filter(|i| !self.fels().contains(i)).map(|i| (u[i], u[(i + 1) % u.len()])).collect()
    }
    /// There is only one dry way in, over the bridge before the gate.
    pub fn graben(self) -> Option<Graben> {
        match self {
            Self::Wasserburg => Some(Graben { innen: [8.5, 12.], aussen: [12.8, 4.] }),
            Self::Gutshof => Some(Graben { innen: [11.1, 5.], aussen: [12.8, 4.] }),
            _ => None,
        }
    }
    /// The buildings within the wall. `hand`: on which side the main thing stands, -1 or 1.
    fn kern(self, stufe: u8, hand: f32) -> Vec<Kasten> {
        let s = hand;
        let mut v: Vec<Kasten> = vec![];
        let mut dazu = |ort: Ort, dreh: f32, mass: Ort| v.push((ort, dreh, mass));
        match self {
            Self::Turmhuegel => {
                for dreh in [0., PI / 4.] {
                    dazu([s * 3.7, -4.7], dreh, [10.4, 10.4]);
                }
                dazu([-s * 6.4, -1.9], s * 0.55, [5.2, 7.8]);
                if stufe > 0 {
                    dazu([s * 7.6, 3.9], -s * 1.35, [4.4, 5.2]);
                }
                dazu([-s * 3.1, 6.6], 0., [1.5, 1.5]);
            }
            Self::Rundling => {
                // Eleven bays, one of them the gate.
                let feld = TAU / 11.;
                let (von, bis) = [(4, 8), (3, 9), (2, 10), (1, 11)][stufe.min(3) as usize];
                for i in von..bis {
                    let a = feld * i as f32;
                    dazu([9.3 * a.sin(), 9.3 * a.cos()], a, [5.4, 3.9]);
                }
                dazu([s * 0.6, -1.9], 0., [4.2, 4.2]);
                dazu([-s * 3.9, 2.6], 0., [1.5, 1.5]);
            }
            Self::Wasserburg => {
                dazu([0., -4.85], 0., if stufe == 0 { [9.2, 5.4] } else { [12.6, 5.8] });
                if stufe > 0 {
                    dazu([-s * 5.5, 1.7], 0., [4.1, 5.8]);
                }
                dazu([s * 5.5, 4.9], 0., [3.6, 3.6]);
                // What is piled up in the corners.
                dazu([-s * 5.6, 5.9], 0., [1.7, 1.7]);
                dazu([s * 5.9, 0.4], 0., [1.7, 1.7]);
            }
            Self::Hoehenburg => {
                dazu([0., -6.6], 0., [20.6, 9.4]);
                // The steps up the rock.
                dazu([0., 0.1], 0., [2., 4.]);
                if stufe > 0 {
                    dazu([-s * 7.3, 3.3], s * 1.45, [4.4, 4.8]);
                }
                dazu([s * 4.1, 4.2], 0., [1.5, 1.5]);
                for o in [[s * 7.7, 3.2], [-s * 4.6, 7.6], [s * 5.1, 7.3]] {
                    dazu(o, 0., [1.7, 1.7]);
                }
            }
            Self::Gutshof => {
                dazu([s * 1.2, -6.6], 0., if stufe == 0 { [9.6, 5.8] } else { [11.2, 6.1] });
                dazu([s * 7.3, 1.9], 0., [5.2, 8.]);
                if stufe > 0 {
                    dazu([-s * 7.7, 1.], 0., [4.4, 6.2]);
                }
                if stufe > 1 {
                    dazu([-s * 4.4, 7.4], 0., [2.2, 2.2]);
                }
                if stufe > 2 {
                    dazu([-s * 2.9, -3.1], 0., [2.8, 2.8]);
                }
                dazu([s * 3.2, 5.2], 0., [1.5, 1.5]);
            }
        }
        let u = self.umriss();
        for i in self.fels() {
            let (a, b) = (u[i], u[i + 1]);
            v.push(([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], crate::ring::richtung(a, b), [abstand(a, b), 1.6]));
        }
        v
    }
}
impl Graben {
    /// Is this in the water? `p` in the frame of the place.
    pub fn nass(self, p: Ort) -> bool {
        let weit = |[r, eckig]: [f32; 2]| (p[0].abs().powf(eckig) + p[1].abs().powf(eckig)).powf(1. / eckig) - r;
        weit(self.innen) > 0. && weit(self.aussen) < 0. && !(p[1] > 0. && p[0].abs() < STEG)
    }
}
impl Fremdburg {
    /// Its buildings on the land. `saat`: that of the castle, by which the drawing chooses the side too.
    pub(crate) fn kaesten(self, b: &crate::bauen::Bau) -> Vec<Kasten> {
        self.plan.kern(self.stufe, if b.saat & 1 == 0 { -1. } else { 1. }).into_iter().map(|(o, d, m)| (b.welt(o), b.dreh + d, m)).collect()
    }
}
impl Welt {
    /// Which castle this lord has. No two in a land are alike.
    pub fn burgplan(&self, nr: u8) -> Burgplan {
        Burgplan::verteilt(self.herrschaften.liste.iter().map(|h| h.platz.strich)).get(nr as usize).copied().unwrap_or(Burgplan::Rundling)
    }
    /// The yard of this lord's castle, where his people stand and whoever takes it has to get to.
    pub fn burghof(&self, nr: u8) -> Option<Ort> {
        self.herrschaften.liste.get(nr as usize).map(|h| h.platz.welt(HOF))
    }
    /// The fields under the water round a castle.
    pub(super) fn graben_sperren(&self, p: &Platz, plan: Burgplan, w: &mut [bool]) {
        let Some(g) = plan.graben() else { return };
        for j in -14..=14 {
            for i in -14..=14 {
                if let Some(f) = self.land.raster.feld([p.ort[0] + i as f32, p.ort[1] + j as f32]) {
                    let o = self.land.raster.ort(f);
                    let ((s, c), d) = (p.dreh.sin_cos(), [o[0] - p.ort[0], o[1] - p.ort[1]]);
                    w[f] |= g.nass([d[0] * c - d[1] * s, d[0] * s + d[1] * c]);
                }
            }
        }
    }
    /// Saves from before the rules knew where a wall is seen: every castle learns its plan, and the ring moves onto its line.
    pub fn burgen_ausrichten(&mut self) {
        for nr in 0..self.herrschaften.liste.len() {
            let stufe = self.herrschaften.liste[nr].buch.mauer;
            if !self.herrschaften.liste[nr].dorf.bauten.is_empty() {
                self.zaun_waechst(nr, stufe);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lang(p: Ort) -> f32 {
        p[0].hypot(p[1])
    }
    /// The rules and the drawing mean the same line, and the gate is as wide as every gate.
    #[test]
    fn die_mauer_steht_wo_man_sie_sieht() {
        for (plan, (_, bild)) in Burgplan::ALLE.into_iter().zip(zimmerei::Burgplan::ALLE) {
            assert_eq!(format!("{plan:?}"), format!("{bild:?}"));
            let (a, b) = (plan.umriss(), bild.umriss());
            assert_eq!((a.len(), plan.fels()), (b.len(), bild.fels()), "{plan:?}");
            assert!(a.iter().zip(&b).all(|(p, q)| abstand(*p, *q) < 0.01), "{plan:?}");
            let v = plan.stuecke();
            let tor = v.last().unwrap();
            assert!((abstand(tor.0, tor.1) - TORWEIT).abs() < 0.01 && (tor.0[1] - tor.1[1]).abs() < 0.01, "{plan:?} {tor:?}");
            for (p, q) in &v[..v.len() - 1] {
                assert!((2.4..6.3).contains(&abstand(*p, *q)), "{plan:?} {p:?} {q:?}");
                // Its outer side looks away from the yard.
                let (s, c) = crate::ring::richtung(*p, *q).sin_cos();
                assert!((p[0] + q[0]) * s + (p[1] + q[1]) * c > 0., "{plan:?} {p:?} {q:?}");
            }
        }
    }
    /// Whoever walks where the rules let him does not walk through a house one sees, and the way in is free.
    #[test]
    fn was_man_sieht_ist_auch_im_weg() {
        std::thread::scope(|s| {
            for (plan, (_, bild)) in Burgplan::ALLE.into_iter().zip(zimmerei::Burgplan::ALLE) {
                s.spawn(move || {
                    for (stufe, saat) in (0..4).flat_map(|t| [(t, 6), (t, 7)]) {
                        let kern = plan.kern(stufe, if saat & 1 == 0 { -1. } else { 1. });
                        let drin = |p: Ort, rand: f32| {
                            kern.iter().any(|(o, d, m)| {
                                let ((s, c), v) = (d.sin_cos(), [p[0] - o[0], p[1] - o[1]]);
                                (v[0] * c - v[1] * s).abs() < m[0] / 2. + rand && (v[0] * s + v[1] * c).abs() < m[1] / 2. + rand
                            })
                        };
                        for k in 0..=40 {
                            for x in [-1., 0., 1.] {
                                assert!(!drin([x, HOF[1] + 0.2 * k as f32], 0.2), "{plan:?} {stufe} {x} {k}");
                            }
                        }
                        let burg = zimmerei::Fremdburg { plan: bild, gemuet: Default::default(), stufe, saat, strich: 0, tuch: 0, fahne: 0, behang: 1, ohne_ring: true };
                        // Whatever stands between knee and head within the wall. Barrels and tools may lie about.
                        let nah = burg.baue().nah;
                        let punkte: Vec<Ort> = nah.iter().flat_map(|n| &n.ort).filter(|p| (0.7..1.7).contains(&p[1])).map(|p| [p[0], p[2]]).filter(|p| lang(*p) < 9.6).collect();
                        let frei = punkte.iter().filter(|p| !drin(**p, 0.6)).count();
                        println!("BURG {plan:?} {stufe} {saat}: {frei} von {} Punkten frei", punkte.len());
                        assert!(frei * 6 < punkte.len(), "{plan:?} {stufe} {saat}: {frei} von {}", punkte.len());
                    }
                });
            }
        });
    }
    #[test]
    fn jeder_herr_hat_seinen_plan() {
        use Landstrich::*;
        let alle = [Auwald, Heide, Moor, Nadelwald, Wacholder, Flussaue, Hochalm, Eichenhain, Karst, Rodung];
        for a in alle {
            for b in alle {
                let v = Burgplan::verteilt([a, b, a, b]);
                assert!((0..4).all(|i| (0..i).all(|j| v[i] != v[j])), "{v:?}");
            }
        }
    }
    /// In a real land: over the gate into the yard, not over the wall and not through the water. And a ring from an old save moves.
    #[test]
    fn in_den_hof_geht_es_nur_durchs_tor() {
        use crate::bauen::Art;
        let mut w = Welt::gross(5003);
        if w.herrschaften.liste.is_empty() {
            w.sitze_beziehen(false);
        }
        for h in &mut w.herrschaften.liste {
            h.buch.mauer = 2;
        }
        w.burgen_ausrichten();
        // As it was: a wide ring, and a castle that knows nothing of itself.
        for h in &mut w.herrschaften.liste {
            let p = h.platz.ort;
            h.dorf.bauten[0].burg = None;
            for b in h.dorf.bauten.iter_mut().filter(|b| b.wehr.is_some()) {
                let weit = |o: Ort| [p[0] + (o[0] - p[0]) * 1.9, p[1] + (o[1] - p[1]) * 1.9];
                b.ort = weit(b.ort);
                let x = b.wehr.as_mut().unwrap();
                (x.a, x.b) = (weit(x.a), weit(x.b));
            }
        }
        let nummern: Vec<u32> = w.herrschaften.liste.iter().map(|h| h.dorf.bauten[0].id).collect();
        let mut w = Welt::laden(&w.speichern()).unwrap();
        for (h, nr) in w.herrschaften.liste.iter().zip(nummern) {
            let plan = w.burgplan(h.nr);
            assert_eq!(h.dorf.bauten[0].id, nr);
            let da: Vec<_> = h.dorf.bauten.iter().filter_map(|b| b.wehr.as_ref().map(|x| (x.a, x.b))).collect();
            let soll: Vec<_> = plan.stuecke().into_iter().map(|(a, b)| (h.platz.welt(a), h.platz.welt(b))).collect();
            assert_eq!(da.len(), soll.len(), "{plan:?}");
            assert!(soll.iter().all(|s| da.iter().any(|d| abstand(s.0, d.0) < 0.05 && abstand(s.1, d.1) < 0.05)), "{plan:?}");
        }
        let burgen: Vec<_> = w.herrschaften.liste.iter().map(|h| (w.burgplan(h.nr), h.platz.clone(), h.dorf.bauten[0].tuer())).collect();
        for (plan, p, hof) in &burgen {
            assert!(abstand(p.welt(HOF), *hof) < 0.01);
            let draussen = p.welt([0., 18.]);
            let weg = w.karte.suche(draussen, *hof).unwrap_or_else(|| panic!("{plan:?}: kein Weg in den Hof"));
            assert!(abstand(*weg.last().unwrap(), *hof) < 1.5, "{plan:?}");
        }
        // With the gate walled up nobody gets in.
        for h in &mut w.herrschaften.liste {
            h.dorf.bauten.iter_mut().filter(|b| b.art == Art::Tor).for_each(|b| b.art = Art::Mauer);
        }
        w.nach_dem_laden();
        for (plan, p, hof) in &burgen {
            let weg = w.karte.suche(p.welt([0., 18.]), *hof);
            assert!(weg.is_none_or(|v| abstand(*v.last().unwrap(), *hof) > 3.), "{plan:?}");
        }
    }
}
