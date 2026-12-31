//! The great fire of midsummer: set alight at dusk by somebody with a torch, burnt down before the morning, and then its ashes
//! are carried away in baskets. The wood is brought and set up like everything else at a feast, see festbau.rs.
use crate::fest::{Aufbau, Feier, Festding};
use crate::festbau::Festlast;
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::{Ort, TAG, Welt, abstand};

/// Hour at which the torch goes to it, and hours after which it catches without one.
const DAEMMERT: f32 = 19.5;
const SPAETESTENS: f32 = 1.3;
/// Hours after the last log until the last flame is gone, and until nothing glows any more and somebody takes the ashes away.
pub const LODERT: f32 = 5.;
pub const GLIMMT: f32 = 8.2;
/// Nearer than this nobody dances.
const HITZE: f32 = 2.8;
/// Where whoever has the torch stands.
const ARM: f32 = 1.55;

impl Feier {
    /// None as long as it is only wood. Then hours since somebody laid on the last log, below nought while they still do.
    pub fn abgebrannt(&self, zeit: f64) -> Option<f32> {
        self.feuer.map(|bis| ((zeit - bis) / TAG as f64 * 24.) as f32)
    }
    /// Nobody touches it before it is cold.
    pub(crate) fn kalt(&self, a: &Aufbau, zeit: f64) -> bool {
        a.was != Festding::Grossfeuer || self.abgebrannt(zeit).is_none_or(|h| h > GLIMMT)
    }
    /// One of the loads a thing was built of, as it is carried or lies there now: of the wood only the ashes are left.
    pub fn last(&self, a: &Aufbau, nr: u8) -> Option<Festlast> {
        let l = *a.was.lasten().get(nr as usize)?;
        Some(if a.was == Festding::Grossfeuer && self.feuer.is_some() { Festlast::Korb } else { l })
    }
}
/// The torch has been fetched and is on its way to the wood.
pub fn traegt_feuer(m: &Mensch) -> bool {
    m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Zuenden(_)))) && !m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Heben, ..)))
}
impl Welt {
    fn holzstoss(&self) -> Option<(&Feier, &Aufbau)> {
        let f = self.feier.as_ref()?;
        Some((f, f.dinge.iter().find(|a| a.was == Festding::Grossfeuer)?))
    }
    /// Also before it is lit: whoever dances there when the torch comes would stand in the flames.
    pub(crate) fn zu_heiss(&self, o: Ort) -> bool {
        self.holzstoss().is_some_and(|(_, a)| abstand(a.ort, o) < HITZE)
    }
    /// On the square: where most room is left between everything else that stands there, and not behind everybody's back.
    pub(crate) fn feuerplatz(&self, markt: &crate::Bau, dinge: &[Aufbau]) -> Ort {
        let strasse = self.land.strasse();
        let tanz = markt.neben_buehne(strasse, 0., 3.3);
        let luft = |o: Ort| {
            let seil = |a: &Aufbau| [-3.758, 0., 3.758].map(|x| abstand(a.welt([x, 0.]), o)).into_iter().fold(9., f32::min);
            let ding = dinge.iter().map(|a| match a.was {
                Festding::Kette => seil(a) - 0.2,
                Festding::Buehne => abstand(a.ort, o) - 2.8,
                Festding::Tisch => abstand(a.ort, o) - 1.2,
                _ => abstand(a.ort, o) - 0.3,
            });
            let haus = self.bauten.iter().any(|b| b.id != markt.id && b.zug.is_empty() && b.drin(o, 3.));
            // The lime tree with its crown, the scales, the cross.
            let fest = [(crate::markt::LINDE, 3.4), ([7.5, 5.95], 1.3), ([-8.45, -4.1], 1.5)].map(|(p, r)| abstand(markt.welt(p), o) - r);
            ding.chain(fest).fold(4., f32::min) - 0.12 * abstand(o, tanz) - 3. * haus as u8 as f32
        };
        // Halfway between two places of the stalls, like all the rest, and not under the roof of the well.
        let orte = [1.57f32, -1.57, 2.62, -2.62].into_iter().flat_map(|w| [5.9, 6.5].map(|r| markt.neben_buehne(strasse, w, r)));
        orte.max_by(|a, b| luft(*a).total_cmp(&luft(*b))).unwrap_or(markt.ort)
    }
    /// Once a second.
    pub(crate) fn johannisfeuer(&mut self) {
        let Some((f, a)) = self.holzstoss() else { return };
        if f.feuer.is_some() {
            // Another feast on the day after: that needs new wood.
            if !f.baut_ab()
                && self.fest <= 0.
                && f.kalt(a, self.zeit)
                && let Some(f) = &mut self.feier
            {
                f.feuer = None;
                f.dinge.iter_mut().filter(|a| a.was == Festding::Grossfeuer).for_each(|a| (a.geholt, a.stand, a.da) = (0, 0., false));
            }
            return;
        }
        let spaet = self.stunde() - DAEMMERT;
        if !f.laeuft || f.hoch.is_none() || spaet < 0. || !a.fertig() || self.alarm() {
            return;
        }
        let (id, o, mitte) = (f.id, a.ort, f.ort);
        let wer = self.leute.iter().find(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Zuenden(_)))));
        // Whoever has the torch is waited for a little longer.
        if spaet > SPAETESTENS + wer.is_some() as u8 as f32 {
            return self.entzuendet(id);
        }
        if let Some(m) = wer {
            if traegt_feuer(m) {
                self.gasse(m.id);
            }
            return;
        }
        let paar = |i: u32| f.paar.is_some_and(|(a, b)| a == i || b == i);
        let kann = |m: &&Mensch| {
            m.wer != Wer::Kind
                && self.gast(m)
                && m.drin.is_none()
                && Self::rufbar(m)
                && !Self::beauftragt(m)
                && !paar(m.id)
                && !self.erzaehlt(m)
                && !self.spielleute().contains(&Some(m.id))
        };
        let Some(wer) = self.dorf().filter(kann).min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o))).map(|m| m.id) else { return };
        let w = (mitte[0] - o[0]).atan2(mitte[1] - o[1]);
        let platz =
            (0..12).map(|k| w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.4 } else { -0.4 }).map(|w| [o[0] + ARM * w.sin(), o[1] + ARM * w.cos()]).find(|&p| self.karte.frei(p));
        let Some(platz) = platz else { return self.entzuendet(id) };
        let zurueck = Some([0, 1].map(|k| o[k] + (platz[k] - o[k]) * (HITZE + 0.7) / ARM)).filter(|&p| self.karte.frei(p)).unwrap_or(platz);
        let haus = self.festlager(o, 0);
        let (tuer, dort) = (haus.tuer(), haus.ort);
        let plan = vec![
            Tun::Geh(tuer),
            Tun::Schau(dort),
            Tun::Tu(Haltung::Heben, 1.4, Wirkung::Nichts),
            Tun::Geh(platz),
            Tun::Schau(o),
            Tun::Tu(Haltung::Zeigen, 3.2, Wirkung::Zuenden(id)),
            Tun::Geh(zurueck),
            Tun::Schau(o),
            Tun::Tu(Haltung::Jubeln, 5., Wirkung::Nichts),
        ];
        self.rufe(wer, plan);
    }
    /// They make way for the torch, and look after it.
    fn gasse(&mut self, wer: u32) {
        let Some((o, z)) = self.wer(wer).and_then(|m| Some((m.ort, *m.pfad().last()?))) else { return };
        let l = abstand(o, z).max(0.01);
        let (x, y) = ((z[0] - o[0]) / l, (z[1] - o[1]) / l);
        let spielt = self.spielleute();
        let raus: Vec<(u32, Ort)> = self
            .dorf()
            .filter(|m| m.id != wer && m.drin.is_none() && matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Tanzen | Haltung::Winken | Haltung::Staunen))
            .filter(|m| self.gast(m) && !self.erzaehlt(m) && !Self::beauftragt(m) && m.festlast().is_none() && !spielt.contains(&Some(m.id)))
            .filter_map(|m| {
                let (a, b) = (m.ort[0] - o[0], m.ort[1] - o[1]);
                let (vor, quer) = (a * x + b * y, b * x - a * y);
                let weg = (1.15 - quer.abs()).copysign(quer);
                let p = [m.ort[0] - y * weg, m.ort[1] + x * weg];
                ((-0.3..3.).contains(&vor) && quer.abs() < 0.75 && self.karte.frei(p)).then_some((m.id, p))
            })
            .collect();
        for (i, p) in raus {
            self.rufe(i, vec![Tun::Geh(p), Tun::Schau(o), Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts)]);
        }
    }
    /// It has caught, and everybody near by turns round to it.
    pub(crate) fn entzuendet(&mut self, id: u32) {
        let Some(f) = self.feier.as_mut().filter(|f| f.id == id && f.laeuft && f.feuer.is_none()) else { return };
        f.feuer = Some(f.bis);
        let Some(o) = self.holzstoss().map(|x| x.1.ort) else { return };
        let frei = |m: &&Mensch| {
            matches!(
                m.haltung,
                Haltung::Stehen
                    | Haltung::Reden
                    | Haltung::Lachen
                    | Haltung::Tanzen
                    | Haltung::Winken
                    | Haltung::Gehen
                    | Haltung::Rennen
                    | Haltung::Spielen
                    | Haltung::Zeigen
                    | Haltung::Jubeln
            )
        };
        let alle: Vec<u32> = self
            .dorf()
            .filter(|m| m.drin.is_none() && abstand(m.ort, o) < 13. && self.gast(m) && !self.erzaehlt(m) && !Self::beauftragt(m) && m.festlast().is_none())
            .filter(frei)
            .map(|m| m.id)
            .collect();
        let spielt = self.spielleute();
        for i in alle.into_iter().filter(|i| !spielt.contains(&Some(*i))) {
            let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
            let mal = i as usize * 7 % 10;
            let Some(m) = self.wer(i) else { continue };
            let von = m.ort;
            // Keep the beat until it is time to turn to the flames. Restarting
            // the clip here would also exchange partners in the middle of a turn.
            let tanzt = (abstand(von, o) >= HITZE && matches!(m.plan().front(), Some(Tun::Tu(Haltung::Tanzen, _, Wirkung::Nichts)))).then_some(m.seit);
            // First out of the heat, straight away from it.
            let w = (von[0] - o[0]).atan2(von[1] - o[1]);
            let weg = [0f32, 0.5, -0.5, 1., -1.].map(|q| [o[0] + (HITZE + 0.7) * (w + q).sin(), o[1] + (HITZE + 0.7) * (w + q).cos()]).into_iter().find(|&p| self.karte.frei(p));
            let warte = 0.4 + 0.18 * mal as f32;
            let zuerst = if abstand(von, o) < HITZE { weg.map(Tun::Geh) } else { None }
                .unwrap_or_else(|| tanzt.map_or_else(|| tu(Haltung::Stehen, warte), |seit| tu(Haltung::Tanzen, seit + 2.4)));
            if self.rufe(i, vec![zuerst, Tun::Schau(o), tu(Haltung::Staunen, 3.), tu([Haltung::Jubeln, Haltung::Zeigen, Haltung::Jubeln, Haltung::Lachen][mal % 4], 4.)])
                && let Some(seit) = tanzt
                && let Some(m) = self.leute.iter_mut().find(|m| m.id == i)
            {
                m.seit = seit;
            }
        }
    }
}
