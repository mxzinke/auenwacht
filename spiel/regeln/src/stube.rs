//! Before the house of the craftsmen: rag rugs on the upright loom, needle and last on the bench.
//! No goods: the rags are the village's own, and what gets done goes back into the house.
use crate::bauen::{Art, Bau};
use crate::festbau::Festlast;
use crate::hof::Zeug;
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wer, Wirkung};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Turns at the loom until a rug is done, and how long one takes: eight times there and back.
pub const TEPPICH: u8 = 5;
const BAHN: f32 = 35.2;
const WUERFE: f32 = 8.;
/// Where the loom stands and where the weaver does, seen from the house.
pub const WEBSTUHL: Ort = [0.55, 6.02];
/// Where the cloth looks, so that one sees it from the street past the weaver's shoulder.
pub const WEBBLICK: f32 = -50. * std::f32::consts::PI / 180.;
pub const WEBER: Ort = [0.13, 6.37];
/// As far as somebody walks from home to work here.
const NACHBAR: f32 = 48.;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stube {
    /// How much of the rug is woven, in turns.
    pub bahnen: u8,
    /// How far the turn after those has come: whoever leaves the loom leaves it as it is.
    #[serde(default)]
    pub angefangen: f32,
    /// Rugs that have come off this loom. Each has a pattern of its own, and the last one airs beside the door.
    #[serde(default)]
    pub fertig: u32,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kunst {
    Webt,
    /// The rug comes off the loom.
    Fertig,
    Flickt,
    Schustert,
}

impl Bau {
    /// The number of the rug on the loom, by which it is striped. The one before it hangs beside the door.
    pub fn teppich(&self) -> u32 {
        self.id + self.stube.as_ref().map_or(0, |s| s.fertig)
    }
}
impl Welt {
    /// Somebody carries the rug just finished: until it is in the house the one before still hangs outside.
    pub fn teppich_unterwegs(&self, b: &Bau) -> bool {
        self.leute
            .iter()
            .any(|m| m.festlast() == Some(Festlast::Teppich) && (m.drin == Some(b.id) || m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(i)) if *i == b.id))))
    }
    pub(crate) fn an_der_stube(&self, id: u32, was: &[Kunst]) -> Option<&Mensch> {
        self.leute.iter().find(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Stube(i, k)) if *i == id && was.contains(k))))
    }
    /// Idle hands from around: one at the loom, two on the bench.
    pub(crate) fn stubentag(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if m.wer == Wer::Kind || m.arbeit.is_some() || m.traegt().is_some() || m.fuhre != Fuhre::Hand || self.fremder_markt() || self.himmel().faellt(self.uhr()) {
            return false;
        }
        let Some(von) = self.bau(self.heim(m.haushalt)).map(|b| b.ort) else { return false };
        let nah = |b: &&Bau| b.art == Art::Handwerkerhaus && b.fertig() && b.heil() && abstand(b.ort, von) < NACHBAR;
        let Some(b) = self.bauten.iter().filter(nah).min_by(|a, b| abstand(a.ort, von).total_cmp(&abstand(b.ort, von))).cloned() else { return false };
        let id = b.id;
        let tu = |h, d, k| Tun::Tu(h, d, Wirkung::Stube(id, k));
        let weben = |w: &Self| w.an_der_stube(id, &[Kunst::Webt, Kunst::Fertig]).is_none() && w.frei_fuer(m.id, b.welt(WEBER));
        if weben(self) {
            let (da, rest) = b.stube.as_ref().map_or((0, 1.), |s| (s.bahnen, 1. - s.angefangen));
            p.extend([Tun::Geh(b.welt(WEBER)), Tun::Schau(b.welt(WEBSTUHL))]);
            for k in 0..2.min(TEPPICH - da.min(TEPPICH)) {
                if k > 0 {
                    p.push_back(Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts));
                }
                // What somebody else has begun takes only the throws still missing.
                let wuerfe = if k == 0 { (rest * WUERFE).ceil().max(1.) } else { WUERFE };
                p.push_back(tu(Haltung::Weben, BAHN * wuerfe / WUERFE, Kunst::Webt));
            }
            if da + 2 >= TEPPICH {
                p.extend([tu(Haltung::Heben, 1.4, Kunst::Fertig), Tun::Geh(b.tuer()), Tun::Schau(b.ort)]);
                p.extend([Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg)]);
            }
            return true;
        }
        let Some((o, blick, links)) = self.werkbank(&b, m.id) else { return false };
        // Needle on the one end, hammer on the other.
        let (h, d, k) = if links { (Haltung::Naehen, 26., Kunst::Flickt) } else { (Haltung::Schustern, 24., Kunst::Schustert) };
        p.extend([Tun::Geh(o), Tun::Schau(blick), Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts), tu(h, d, k), tu(h, d, k), Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts)]);
        true
    }
    /// A free seat on the bench of this house, the way it faces, and whether it is the left one.
    fn werkbank(&self, b: &Bau, wer: u32) -> Option<(Ort, Ort, bool)> {
        let s = self.hof(b).into_iter().take(b.hof_steht as usize).find(|s| s.was == Zeug::Bank)?;
        let s = self.feste_baenke().iter().find(|bank| bank.ort == s.ort)?;
        [-0.47, 0.47].map(|q| (s.stand(q), s.welt(q, 4.), q < 0.)).into_iter().find(|x| self.frei_fuer(wer, x.0))
    }
    /// While somebody is at it. True ends this grip: when it is done, or when it starts to rain, and then the whole work.
    pub(crate) fn an_der_arbeit(&mut self, m: &mut Mensch, id: u32, k: Kunst, dt: f32) -> bool {
        if k == Kunst::Webt {
            let Some(b) = self.bau_mut(id) else { return true };
            let s = b.stube.get_or_insert_default();
            s.angefangen = (s.angefangen + dt / BAHN).min(1.);
        }
        let regen = k != Kunst::Fertig && self.himmel().faellt(self.uhr());
        if regen {
            let mut weg: VecDeque<_> = m.schritte_streichen(1..).collect();
            // Up from the bench first.
            m.einplanen(weg.iter().position(|t| matches!(t, Tun::Tu(Haltung::Aufstehen, ..))).and_then(|i| weg.remove(i)));
            self.merke(&weg, -1);
        }
        regen
    }
    pub(crate) fn stubenwerk(&mut self, m: &mut Mensch, id: u32, k: Kunst) {
        let Some(b) = self.bau_mut(id) else { return };
        let s = b.stube.get_or_insert_default();
        match k {
            // Rounded up to whole throws, the last one may be a little short.
            Kunst::Webt if s.angefangen > 1. - 0.5 / WUERFE => (s.bahnen, s.angefangen) = ((s.bahnen + 1).min(TEPPICH), 0.),
            Kunst::Fertig if s.bahnen >= TEPPICH => {
                s.bahnen = 0;
                s.fertig += 1;
                m.festlast_nehmen(Some(Festlast::Teppich));
            }
            _ => {}
        }
    }
}
