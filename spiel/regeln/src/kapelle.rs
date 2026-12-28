//! The village chapel: a small house of its own, which nobody builds and nobody tears down.
use crate::hof::{Stueck, Zeug};
use crate::{Land, Ort, Welt, abstand};

impl Welt {
    pub(crate) fn kapelle(&self) -> Option<Stueck> {
        self.kapelle.map(|(ort, dreh)| Stueck { was: Zeug::Kapellchen, ort, dreh })
    }
    /// So close to its walls, or on the few steps before its door.
    pub(crate) fn an_der_kapelle(&self, p: Ort, rand: f32) -> bool {
        self.kapelle().is_some_and(|k| (k.ort[0] - p[0]).abs() < 9. && k.drin(p, rand) || k_vorplatz(&k, p))
    }
    /// Looks for its place once, at the foot of the castle hill towards the village: dry, level and out of everybody's way.
    /// In a village that has its wall already it stands inside.
    pub(crate) fn kapelle_setzen(&mut self) {
        // It comes with the castle.
        if self.kapelle.is_some() || self.lagerplatz() {
            return;
        }
        let b = &self.bauten[0];
        let [w, t] = Zeug::Kapellchen.mass().map(|m| m / 2.);
        // Before the castle and off to the side: there a wall round the village takes it in without a detour.
        let wunsch = b.welt([-17., 13.]);
        let ring = (17..64).step_by(2).flat_map(|r| (0..40).map(move |k| (r as f32, k as f32 * std::f32::consts::TAU / 40.))).map(|(r, a)| b.welt([r * a.sin(), r * a.cos()]));
        let graeber = |p: Ort| self.graeber.iter().any(|g| abstand(g.ort, p) < 3.4);
        let mut plaetze: Vec<(f32, Ort)> =
            std::iter::once(wunsch).chain(ring).map(|o| (abstand(o, wunsch) + if self.ring.zu && !self.drinnen(o) { 200. } else { 0. }, o)).collect();
        plaetze.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Its door looks down the hill or to the castle, whichever way there is room to come in.
        let blick = |o: Ort| (b.ort[0] - o[0]).atan2(b.ort[1] - o[1]);
        let passt = |ort: Ort, dreh: f32, im_wald: bool, hang: f32| {
            let k = Stueck { was: Zeug::Kapellchen, ort, dreh };
            // Nobody builds a chapel on coal or ore.
            if self.adern.iter().any(|a| abstand(a.ort, ort) < 12.) {
                return false;
            }
            let mut hoehen = (f32::MAX, f32::MIN);
            // The yard of graves behind the castle stays free for them.
            let l = {
                let (s, c) = b.dreh.sin_cos();
                let d = [ort[0] - b.ort[0], ort[1] - b.ort[1]];
                [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
            };
            if (-12.5..2.5).contains(&(l[0] - w.max(t) * (l[0] + 5.).signum())) && (-32. ..-14.5).contains(&(l[1] + t * 0.5)) {
                return false;
            }
            let mut frei = |x: i32, z: i32| {
                let p = k.welt([w * x as f32 / 3., t * z as f32 / 3.]);
                let y = self.land.y(p);
                hoehen = (hoehen.0.min(y), hoehen.1.max(y));
                Land::feld(p).is_some_and(|f| im_wald || self.land.pfad[f] < 0.3 && self.karte.frei(p))
                    && y > 0.6
                    && self.land.fest(p) == 0
                    && !self.land.ist_fels(p)
                    && !self.land.am_bach(p, 1.)
                    && !graeber(p)
                    && !self.bauten.iter().any(|h| h.drin(p, 1.) || h.im_garten(p, 0.7) || h.im_fluegel(p, 1.))
            };
            (-4..=4).all(|x| (-4..=6).all(|z| frei(x, z)))
                && hoehen.1 - hoehen.0 < hang
                && (im_wald || !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, ort) < 4.2))
        };
        // Where the wood comes close to the castle a few trees make room, see `stuempfe_weg`; in a crowded village it takes a slope as well.
        let wahl = |im_wald: bool, hang: f32| plaetze.iter().flat_map(|&(_, o)| [0f32, 1.57, -1.57, 3.14].map(|d| (o, blick(o) + d))).find(|&(o, d)| passt(o, d, im_wald, hang));
        let wahl = wahl(false, 1.3).or_else(|| wahl(true, 1.3)).or_else(|| wahl(true, 2.4));
        self.kapelle = wahl;
        self.stuempfe_weg();
    }
}
fn k_vorplatz(k: &Stueck, p: Ort) -> bool {
    let (s, c) = k.dreh.sin_cos();
    let d = [p[0] - k.ort[0], p[1] - k.ort[1]];
    let t = k.was.mass()[1] / 2.;
    (d[0] * c - d[1] * s).abs() < 1. && (0. ..t + 1.6).contains(&(d[0] * s + d[1] * c))
}
