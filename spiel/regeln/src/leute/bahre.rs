//! The fallen: how they lie and where they are buried.
use super::{Mensch, Rolle};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};

/// How the fallen lies, and where to.
#[derive(Clone, Serialize, Deserialize)]
pub struct Bahre {
    #[serde(default)]
    pub wache: bool,
    pub ursprung: Ort,
    pub blick: f32,
    pub weg: Vec<Ort>,
    /// Height above the ground, 1 in the hands of the bearers.
    pub hub: f32,
    pub grab: Ort,
}
impl Bahre {
    /// From the feet of the fallen to the centre of the stretcher.
    pub const MITTE: f32 = 0.81;
    /// The centre of the body where it fell.
    pub fn mitte(&self) -> Ort {
        [self.ursprung[0] - Self::MITTE * self.blick.sin(), self.ursprung[1] - Self::MITTE * self.blick.cos()]
    }
}
/// From the feet to the crown of somebody who lies there.
const LAENGE: f32 = 1.8;
impl Welt {
    pub(crate) fn fall(&self, m: &Mensch) -> Bahre {
        let mut o = m.drin.and_then(|id| self.bau(id)).map_or(m.ort, |b| b.tuer());
        if !self.karte.frei(o)
            && let Some(f) = self.karte.nah(o)
        {
            o = crate::Land::ort(f)
        }
        // Head to toe on the grass, never where somebody lies already.
        let kopf = |o: Ort, w: f32| [o[0] - w.sin() * LAENGE, o[1] - w.cos() * LAENGE];
        let andere: Vec<(Ort, Ort)> = self
            .leute
            .iter()
            .filter(|n| n.id != m.id && n.tot.is_some() && n.drin.is_none())
            .map(|n| match &n.bahre {
                Some(b) if b.ursprung == n.ort => (n.ort, kopf(n.ort, n.blick)),
                _ => (
                    [n.ort[0] + n.blick.sin() * LAENGE / 2., n.ort[1] + n.blick.cos() * LAENGE / 2.],
                    [n.ort[0] - n.blick.sin() * LAENGE / 2., n.ort[1] - n.blick.cos() * LAENGE / 2.],
                ),
            })
            .collect();
        let allein = |o: Ort, z: Ort| {
            (0..=4).all(|k| {
                let p = [0, 1].map(|i| o[i] + (z[i] - o[i]) * k as f32 / 4.);
                andere.iter().all(|a| crate::ring::zur_strecke(p, a.0, a.1).0 > 0.75)
            })
        };
        let blick = |o: Ort| {
            (0..32).map(|k| m.blick + ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 32.).find(|&w| {
                let z = kopf(o, w);
                self.schlagbahn(o, z)
                    && self.karte.frei(z)
                    && !(m.gegner.is_some() && self.land.im_weg(z, 0.2))
                    && allein(o, z)
                    && self.leute.iter().all(|n| n.id == m.id || n.drin.is_some() || n.tot.is_some() || abstand(n.ort, z) > 0.65)
            })
        };
        let (o, blick) = std::iter::once(o)
            .chain(
                (1..=8)
                    .flat_map(|r| (0..4 * r).map(move |k| (r as f32 * 0.8, k as f32 / (4 * r) as f32 * std::f32::consts::TAU)))
                    .map(|(r, w)| [o[0] + r * w.sin(), o[1] + r * w.cos()]),
            )
            .filter(|&p| p == o || self.karte.gut(p) && self.schlagbahn(o, p))
            .find_map(|p| Some((p, blick(p)?)))
            .unwrap_or((o, m.blick));
        let grab = if m.rolle == Rolle::Dorf {
            self.grabplatz().unwrap_or_else(|| self.reihengrab(self.graeber.len() as u32))
        } else {
            self.bauten[0].welt([11. + (m.id % 5) as f32 * 1.5, -17. - (m.id / 5 % 3) as f32 * 2.6])
        };
        let weg = self.karte.suche(o, grab).unwrap_or_default();
        Bahre { wache: self.ist_wache(m), ursprung: o, blick, weg, grab, hub: 0. }
    }
    fn reihengrab(&self, k: u32) -> Ort {
        self.bauten[0].welt([-11. + (k % 9) as f32 * 1.5, -17. - (k / 9) as f32 * 2.6])
    }
    /// Nobody is buried in a rock, under a trunk or on top of somebody else. The mound reaches two metres towards the castle.
    pub(crate) fn grabplatz(&self) -> Option<Ort> {
        let gut = |o: &Ort| {
            let (s, c) = self.bauten[0].dreh.sin_cos();
            let p = |x: f32, z: f32| [o[0] + x * c + z * s, o[1] - x * s + z * c];
            [[0., 0.], [0.6, 0.], [-0.6, 0.], [0., -1.], [0.4, 1.], [-0.4, 1.], [0., 2.]]
                .iter()
                .map(|q| p(q[0], q[1]))
                .all(|p| !self.land.ist_fels(p) && !self.land.nass(p) && !self.land.im_bach(p) && !self.an_der_kapelle(p, 0.5))
                && !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p(0., 0.8)) < 1.6)
                && !self.bauten.iter().any(|b| b.drin(*o, 0.8) || b.drin(p(0., 1.8), 0.4))
                && self.graeber.iter().all(|g| abstand(g.ort, *o) > 0.8)
        };
        let alle = || (0..90).map(|k| self.reihengrab(k)).filter(gut);
        // The bushes are left alone as long as there is room beside them.
        let (s, c) = self.bauten[0].dreh.sin_cos();
        alle().find(|o| !self.land.busch_nah([o[0] + 0.8 * s, o[1] + 0.8 * c], 1.2)).or_else(|| alle().next())
    }
    /// Carried by somebody who is no longer there: down it goes.
    pub(crate) fn bestatten(&mut self, m: &mut Mensch) {
        let Some(b) = &m.bahre else {
            m.bahre = Some(Box::new(self.fall(m)));
            return;
        };
        if b.hub > 0. && !self.tragen.iter().any(|t| t.wen == Some(m.id)) {
            Self::hinlegen(m);
        }
    }
}
