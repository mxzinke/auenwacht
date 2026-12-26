//! The ox and its wagon: called out of the stable, backed into the shaft, yoked, and all of that the other way round.
//! The wagon stays where it was unhitched. And what a carter does who has nothing to cart.
use crate::bauen::{Art, Bau};
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wirkung};
use crate::platz::{DEICHSEL, STRICK};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Schirr {
    /// On the rope and out of the stable.
    Heraus,
    /// Backwards to the shaft.
    Zurueck,
    An,
    Ab,
    Hinein,
    /// Grease on the axle.
    Pflege,
}
/// How fast an ox walks backwards.
const RUECKWAERTS: f32 = 0.7;

fn vor([o, w]: [Ort; 2], l: f32) -> Ort {
    let d = abstand(o, w).max(0.01);
    [o[0] + (o[0] - w[0]) / d * l, o[1] + (o[1] - w[1]) / d * l]
}
impl Welt {
    /// Where the ox stands when nobody needs it: under its roof, looking at the hay.
    pub fn ochsenplatz(b: &Bau) -> Ort {
        b.welt([0., 1.3])
    }
    /// Where the ox belongs to be yoked, and where the wagon waits for it.
    pub fn deichsel(&self, b: &Bau) -> [Ort; 2] {
        b.gespann.unwrap_or_else(|| {
            let [_, hier, blick] = self.stellplatz(b);
            [-STRICK, -STRICK - DEICHSEL].map(|l| vor([hier, [2. * hier[0] - blick[0], 2. * hier[1] - blick[1]]], l))
        })
    }
    /// Beside the neck of the ox, on the side where there is room.
    fn am_joch(&self, z: [Ort; 2]) -> Ort {
        let (h, o) = (vor(z, 0.75), z[0]);
        let quer = [(h[1] - o[1]) / 0.75, (o[0] - h[0]) / 0.75];
        [1.05, -1.05].map(|q| [h[0] + quer[0] * q, h[1] + quer[1] * q]).into_iter().find(|&p| self.karte.frei(p)).unwrap_or(vor(z, STRICK))
    }
    pub(crate) fn anspannen(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) {
        let tu = |h, d, s| Tun::Tu(h, d, Wirkung::Gespann(b.id, s));
        let z = self.deichsel(b);
        let hier = vor(z, STRICK);
        let vorn = b.art.plan().mass[1] / 2.;
        if !m.lose {
            p.extend([Tun::Geh(b.welt([0., vorn + 0.9])), Tun::Schau(Self::ochsenplatz(b)), tu(Haltung::Rufen, 2.4, Schirr::Heraus)]);
            // Out into the yard past the wagon, and round in front of it.
            let seite = if abstand(hier, b.welt([1., 0.])) < abstand(hier, b.welt([-1., 0.])) { -1. } else { 1. };
            p.extend([8.2, 6.6].map(|l| b.welt([0.4 * seite, vorn + l])).into_iter().find(|&o| self.karte.frei(o)).map(Tun::Geh));
        }
        // The ox comes to a stand before the shaft, and the carter beside it, out of its way.
        let joch = self.am_joch(z);
        p.extend([Tun::Geh(vor(z, STRICK + 1.)), Tun::Geh(joch), Tun::Schau(vor(z, 2.)), tu(Haltung::Winken, 9., Schirr::Zurueck)]);
        p.extend([Tun::Schau(vor(z, 0.6)), tu(Haltung::Schirren, 5.2, Schirr::An), Tun::Geh(hier)]);
    }
    /// Off with the yoke where one stands, and the ox walks in to its hay.
    pub(crate) fn ausspannen(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) {
        let tu = |h, d, s| Tun::Tu(h, d, Wirkung::Gespann(b.id, s));
        let [_, hier, blick] = self.stellplatz(b);
        if !m.lose {
            let z = [-STRICK, -STRICK - DEICHSEL].map(|l| vor([hier, [2. * hier[0] - blick[0], 2. * hier[1] - blick[1]]], l));
            p.extend([Tun::Geh(self.am_joch(z)), Tun::Schau(vor(z, 0.6)), tu(Haltung::Schirren, 3.9, Schirr::Ab)]);
        }
        let seite = if abstand(hier, b.welt([1., 0.])) < abstand(hier, b.welt([-1., 0.])) { -1.4 } else { 1.4 };
        p.extend([Tun::Geh(b.welt([seite, b.art.plan().mass[1] / 2. + 1.1])), Tun::Schau(Self::ochsenplatz(b)), tu(Haltung::Winken, 2., Schirr::Hinein)]);
    }
    pub(crate) fn schirrt(&mut self, m: &mut Mensch, id: u32, s: Schirr) {
        let Some(b) = self.bau(id).cloned() else { return };
        match s {
            Schirr::Heraus => (m.fuhre, m.lose, m.zug) = (Fuhre::Ochse, true, Some([Self::ochsenplatz(&b), self.deichsel(&b)[1]])),
            Schirr::Zurueck => m.zug = Some(self.deichsel(&b)),
            Schirr::An => m.lose = false,
            Schirr::Ab => {
                m.lose = true;
                // Not where nobody could get it out again.
                let z = m.zug.filter(|z| abstand(z[1], b.ort) < 14. && self.karte.frei(vor(*z, STRICK)));
                self.bau_mut(id).unwrap().gespann = z;
            }
            Schirr::Hinein => (m.fuhre, m.lose) = (Fuhre::Hand, false),
            Schirr::Pflege => {
                let heute = self.tag() + 1;
                self.bau_mut(id).unwrap().pflege = heute;
            }
        }
    }
    /// Step by step towards the shaft. True once it is there.
    pub(crate) fn rueckwaerts(&self, m: &mut Mensch, id: u32, dt: f32) -> bool {
        let (Some(b), Some([o, w])) = (self.bau(id), m.zug) else { return true };
        // It turns first.
        if m.seit < 1.4 {
            return false;
        }
        let z = self.deichsel(b)[0];
        let l = abstand(o, z);
        let k = if l > RUECKWAERTS * dt { RUECKWAERTS * dt / l } else { 1. };
        m.zug = Some([[o[0] + (z[0] - o[0]) * k, o[1] + (z[1] - o[1]) * k], w]);
        k >= 1. && m.seit > 2.
    }
    /// Grease for the wheels, once a day and whenever there is nothing else.
    pub(crate) fn wagenpflege(&mut self, m: &Mensch, nochmal: bool, p: &mut VecDeque<Tun>) -> bool {
        let Some(b) = m.arbeit.and_then(|a| self.bau(a)).filter(|b| matches!(b.art, Art::Karrenschuppen | Art::Ochsenstall) && b.fertig()).cloned() else { return false };
        let andere = |x: &&Mensch| x.id != m.id && x.arbeit == Some(b.id);
        if m.fuhre != Fuhre::Hand
            || m.traegt.is_some()
            || b.pflege == self.tag() + 1 && !nochmal
            || self.leute.iter().filter(andere).any(|x| x.haltung == Haltung::Schmieren || x.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Schmieren, ..))))
        {
            return false;
        }
        let vorn = b.art.plan().mass[1] / 2.;
        // Hub by hub: of the wagon that waits, else of the spare wheels that lean at the shed.
        let raeder: Vec<(Ort, Ort)> = if b.art == Art::Ochsenstall {
            let z = self.deichsel(&b);
            let (achse, o) = (vor([z[1], [2. * z[1][0] - z[0][0], 2. * z[1][1] - z[0][1]]], -0.27), z[0]);
            let l = abstand(o, achse).max(0.01);
            let quer = [(o[1] - achse[1]) / l, (achse[0] - o[0]) / l];
            [1., -1.].map(|s| [1.42, 0.85].map(|q| [achse[0] + quer[0] * q * s, achse[1] + quer[1] * q * s])).map(|[a, b]| (a, b)).to_vec()
        } else if self.leute.iter().filter(andere).any(|x| x.fuhre != Fuhre::Hand) {
            [-2.1, 2.1].map(|x| (b.welt([x, vorn + 0.6]), b.welt([x, vorn]))).to_vec()
        } else {
            let [_, hier, blick] = self.stellplatz(&b);
            let l = abstand(hier, blick).max(0.01);
            let d = [(blick[0] - hier[0]) / l, (blick[1] - hier[1]) / l];
            let achse = [hier[0] + 1.915 * d[0], hier[1] + 1.915 * d[1]];
            [1., -1.].map(|s| [1.14, 0.57].map(|q| [achse[0] + d[1] * q * s, achse[1] - d[0] * q * s])).map(|[a, b]| (a, b)).to_vec()
        };
        let frei: Vec<_> = raeder.into_iter().filter(|(o, _)| self.karte.frei(*o) && self.frei_fuer(m.id, *o)).collect();
        for (o, rad) in &frei {
            p.extend([Tun::Geh(*o), Tun::Schau(*rad), Tun::Tu(Haltung::Schmieren, 12.8, Wirkung::Gespann(b.id, Schirr::Pflege))]);
        }
        !frei.is_empty()
    }
}
