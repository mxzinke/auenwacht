//! The handcarts and their shed: two bays side by side, one for each carter. In goes the cart ahead of its pusher, out it comes backwards.
use crate::bauen::{Art, Bau};
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wirkung, drehen};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

/// Left and right of the middle of the shed, and so far in its pusher stands when the cart is where it belongs (zimmerei::BUCHT, EINGESTELLT).
pub const BUCHT: f32 = 0.8;
pub const EINGESTELLT: f32 = 0.12;
/// From the pusher to the wheels.
pub const RAD: f32 = 1.915;
/// How fast a cart goes backwards, in metres a second.
const ZURUECK: f32 = 0.75;

impl Bau {
    /// How many carts have their place here.
    pub fn karrenzahl(&self) -> usize {
        match self.art {
            Art::Karrenschuppen => 2,
            Art::Ochsenstall => 1,
            _ => 0,
        }
    }
    /// Where the pusher stands with his cart in this bay (0 or 1), and where he looks then.
    pub fn karrenbucht(&self, k: usize) -> [Ort; 2] {
        let x = [BUCHT, -BUCHT][k % 2];
        [self.welt([x, EINGESTELLT]), self.welt([x, -9.])]
    }
    /// Before that bay, just outside the roof.
    fn vor_der_bucht(&self, k: usize) -> Ort {
        self.welt([[BUCHT, -BUCHT][k % 2], self.art.plan().mass[1] / 2. + 0.7])
    }
}
impl Welt {
    fn im_schuppen(&self, p: Ort) -> Option<&Bau> {
        self.bauten.iter().find(|b| b.art == Art::Karrenschuppen && b.fertig() && b.drin(p, 0.))
    }
    /// Which of the bays belongs to this carter: the first one hired has the first.
    pub fn welche_bucht(&self, b: &Bau, wer: u32) -> usize {
        self.leute.iter().filter(|m| m.arbeit == Some(b.id) && m.id != 0 && m.id < wer).count() % b.karrenzahl().max(1)
    }
    /// Is the cart that belongs here out in the village?
    pub fn karre_unterwegs(&self, b: &Bau, k: usize) -> bool {
        self.leute.iter().any(|m| m.arbeit == Some(b.id) && m.fuhre != Fuhre::Hand && !m.lose && self.welche_bucht(b, m.id) == k)
    }
    /// So far before the shed that the cart can turn there without its wheels in the posts, or as far as there is room.
    fn wendeplatz(&self, b: &Bau, k: usize) -> Ort {
        let [hier, _] = b.karrenbucht(k);
        let nah = b.vor_der_bucht(k);
        let l = abstand(hier, nah);
        let vor = |r: f32| [0, 1].map(|i| nah[i] + (nah[i] - hier[i]) / l * r);
        [2.3, 1.8, 1.3, 0.8].map(vor).into_iter().find(|&p| self.karte.frei(p) && self.karte.sieht(nah, p)).unwrap_or(nah)
    }
    /// To the bay, and both hands on the shafts.
    pub(crate) fn karre_holen(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) {
        let k = self.welche_bucht(b, m.id);
        let [hier, blick] = b.karrenbucht(k);
        p.extend([Tun::Geh(b.vor_der_bucht(k)), Tun::Geh(hier), Tun::Schau(blick), Tun::Tu(Haltung::Stehen, 1.2, Wirkung::Karre(Fuhre::Karre))]);
    }
    /// Straight in, down with the shafts, and out again on foot.
    pub(crate) fn karre_einstellen(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) {
        let k = self.welche_bucht(b, m.id);
        let [hier, blick] = b.karrenbucht(k);
        if abstand(m.ort, hier) > 0.05 {
            p.extend([Tun::Geh(self.wendeplatz(b, k)), Tun::Geh(b.vor_der_bucht(k)), Tun::Geh(hier)]);
        }
        p.extend([Tun::Schau(blick), Tun::Tu(Haltung::Stehen, 1.2, Wirkung::Karre(Fuhre::Hand)), Tun::Geh(b.vor_der_bucht(k))]);
    }
    /// Whoever stands in the shed with his cart has to back out before he goes anywhere.
    pub(crate) fn karre_heraus(&self, m: &Mensch, p: &mut VecDeque<Tun>) {
        let geht = |t: &Tun| matches!(t, Tun::Geh(_) | Tun::Renn(_));
        if m.fuhre == Fuhre::Karre
            && p.iter().take_while(|t| !matches!(t, Tun::Tu(_, _, Wirkung::Karre(_)))).any(geht)
            && let Some(b) = self.im_schuppen(m.ort)
        {
            let k = self.welche_bucht(b, m.id);
            p.push_front(Tun::Tu(Haltung::Gehen, 20., Wirkung::Zurueck(self.wendeplatz(b, k))));
        }
    }
    /// Is this the way into the shed or a place in it? There the walls are where they belong.
    pub(crate) fn faehrt_ein(&self, m: &Mensch) -> bool {
        self.bauten.iter().any(|b| b.art == Art::Karrenschuppen && b.fertig() && b.drin(m.ort, 3.2) && (b.drin(m.ort, 0.) || m.pfad.iter().any(|&z| b.drin(z, 0.))))
    }
    /// Step by step backwards, the cart before one. True once one is there.
    pub(crate) fn schiebt_zurueck(&self, m: &mut Mensch, z: Ort, dt: f32) -> bool {
        let l = abstand(m.ort, z);
        if l < 0.01 {
            return true;
        }
        let schritt = (ZURUECK * (m.seit / 0.5).min(1.) * dt).min(l);
        let q = [0, 1].map(|i| m.ort[i] + (z[i] - m.ort[i]) / l * schritt);
        // A look over the shoulder: whoever stands there first lets him out, or goes by.
        let hinten = [0, 1].map(|i| q[i] + (z[i] - m.ort[i]) / l * 0.5);
        if m.seit < 9. && self.leute.iter().any(|n| n.id != 0 && n.id != m.id && n.drin.is_none() && n.tot.is_none() && abstand(n.ort, hinten) < 0.55) {
            m.tempo = 0.;
            return false;
        }
        drehen(&mut m.blick, (m.ort[0] - z[0]).atan2(m.ort[1] - z[1]), dt * 2.);
        (m.ort, m.tempo) = (q, schritt / dt);
        abstand(q, z) < 0.01
    }
}
