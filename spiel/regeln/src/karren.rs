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
    /// On the way into the shed or out of it, or standing in there: its walls are where they belong, and the cart is not turned aside by them.
    pub(crate) fn faehrt_ein(&self, m: &Mensch) -> bool {
        if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Zurueck(_)))) {
            return true;
        }
        let hin = |b: &Bau| m.plan().iter().take(2).any(|t| matches!(t, Tun::Geh(z) if b.drin(*z, 0.)));
        self.bauten.iter().any(|b| b.art == Art::Karrenschuppen && b.fertig() && b.drin(m.ort, 3.2) && (b.drin(m.ort, 0.) || hin(b)))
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
        if m.seit < 9. && self.leute.iter().any(|n| n.id != 0 && n.id != m.id && n.drin.is_none() && n.tot().is_none() && abstand(n.ort, hinten) < 0.55) {
            m.tempo = 0.;
            return false;
        }
        drehen(&mut m.blick, (m.ort[0] - z[0]).atan2(m.ort[1] - z[1]), dt * 2.);
        (m.ort, m.tempo) = (q, schritt / dt);
        abstand(q, z) < 0.01
    }
}

#[cfg(test)]
fn mit_schuppen() -> (Welt, u32, [u32; 2]) {
    let mut w = Welt::neu(1);
    w.zeit = 0.4 * crate::TAG as f64;
    w.ohne_vorfaelle = true;
    let mut da = 0;
    w.leute.retain(|m| {
        da += (m.id != 0 && m.wer == crate::leute::Wer::Mann) as u32;
        m.id == 0 || m.wer == crate::leute::Wer::Mann && da < 3
    });
    let id = w.stelle_hin(Art::Karrenschuppen, [16., -15.], 0.);
    let mut zwei: Vec<u32> = w.leute.iter().map(|m| m.id).filter(|&m| m != 0).collect();
    zwei.sort();
    w.leute.iter_mut().filter(|m| m.id != 0).for_each(|m| m.arbeit = Some(id));
    w.nach_dem_laden();
    (w, id, [zwei[0], zwei[1]])
}
/// In ahead of its pusher, each into his own bay, and backwards out of it again: nobody goes through a wall, and nobody turns round in there.
#[test]
fn hinein_vorwaerts_und_rueckwaerts_heraus() {
    let (mut w, id, zwei) = mit_schuppen();
    for (k, wer) in zwei.into_iter().enumerate() {
        let b = w.bau(id).unwrap().clone();
        assert_eq!(w.welche_bucht(&b, wer), k);
        let i = w.leute.iter().position(|m| m.id == wer).unwrap();
        let mut m = w.leute[i].clone();
        (m.ort, m.drin, m.fuhre) = (b.welt([0., 9.]), None, Fuhre::Karre);
        m.plan_abbrechen();
        m.pfad_verwerfen();
        let mut p = VecDeque::new();
        w.karre_einstellen(&m, &b, &mut p);
        m.neuer_plan(p);
        w.leute[i] = m;
        // Where he stands in the frame of the shed, and whether that is in the way between the two rows of posts.
        let lokal = |w: &Welt| {
            let (d, (s, c)) = ([0, 1].map(|i| w.leute[i_von(w, wer)].ort[i] - b.ort[i]), b.dreh.sin_cos());
            [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
        };
        let mitte = [BUCHT, -BUCHT][k];
        let gut = |p: Ort| p[1] > 3. || (p[0] - mitte).abs() < 0.35;
        for _ in 0..600 {
            w.schritt();
            assert!(gut(lokal(&w)), "{k}: neben der Bucht {:?}", lokal(&w));
            if w.wer(wer).unwrap().fuhre == Fuhre::Hand {
                break;
            }
        }
        let p = lokal(&w);
        assert!(w.wer(wer).unwrap().fuhre == Fuhre::Hand && abstand(p, [mitte, EINGESTELLT]) < 0.1, "{k}: abgestellt bei {p:?}");
        // And out again in the morning.
        let ziel = b.welt([-3., 12.]);
        let i = i_von(&w, wer);
        let mut m = w.leute[i].clone();
        m.fuhre = Fuhre::Karre;
        let mut p: VecDeque<Tun> = [Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
        w.karre_heraus(&m, &mut p);
        assert!(matches!(p[0], Tun::Tu(_, _, Wirkung::Zurueck(_))));
        m.neuer_plan(p);
        m.seit = 0.;
        m.pfad_verwerfen();
        w.leute[i] = m;
        let (blick, mut da) = (w.leute[i].blick, false);
        for _ in 0..600 {
            w.schritt();
            let p = lokal(&w);
            assert!(gut(p), "{k}: hinaus neben der Bucht {p:?}, {:?}", w.wer(wer).unwrap().plan());
            assert!(p[1] > 3.2 || (w.wer(wer).unwrap().blick - blick).cos() > 0.9, "{k}: dreht im Schuppen um");
            // Once he is there he is free to bring it back before noon.
            da |= abstand(w.wer(wer).unwrap().ort, ziel) < 1.5;
            if da {
                break;
            }
        }
        assert!(da, "{k}: kommt nicht an, steht bei {:?}", lokal(&w));
    }
}
#[cfg(test)]
fn i_von(w: &Welt, wer: u32) -> usize {
    w.leute.iter().position(|m| m.id == wer).unwrap()
}
/// The town wall runs close past the shed: whoever turns there with his cart must not stand in the wall or beyond it.
#[test]
fn gewendet_wird_diesseits_der_mauer() {
    for vor in [2., 2.6, 3.2, 3.8, 4.4, 5., 5.6, 6.2] {
        let (mut w, id, _) = mit_schuppen();
        let b = w.bau(id).unwrap().clone();
        for x in [-10., -5., 0., 5., 10.] {
            w.stelle_hin(Art::Mauer, b.welt([x, b.mass()[1] / 2. + vor]), 0.);
        }
        w.nach_dem_laden();
        for k in 0..2 {
            let platz = w.wendeplatz(w.bau(id).unwrap(), k);
            let lang = w.karte.suche(b.tuer(), platz).map(|p| p.iter().fold((0., b.tuer()), |(l, a), &o| (l + abstand(a, o), o)).0);
            assert!(w.karte.frei(platz) && lang.is_some_and(|l| l < 7.), "Mauer {vor} m vor dem Schuppen: {platz:?}, {lang:?} m von der Tür {:?}", b.tuer());
        }
    }
}
