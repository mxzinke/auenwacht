//! Nobody walks far with empty hands past something that is wanted where they are going, and nobody walks far for what a neighbour
//! with nothing to do has at his feet.
use super::{Fuhre, Mensch, Plan, Rolle, Tun, Wer, Wirkung};
use crate::bauen::Art::*;
use crate::platz::nah;
use crate::welt::Stelle;
use crate::zweck::Tat;
use crate::{Ort, Ware, Ware::*, Welt, abstand};

/// Shorter ways are not worth bending down for.
const LOHNT: f32 = 18.;
/// So far one looks round for something to take along, and so far from the end of the way it may be wanted.
const UMWEG: f32 = 10.;
/// From here on somebody nearer is asked, if his way is not even half as long.
const RUFT: f32 = 30.;

impl Welt {
    /// Puts a load before the errand if one lies on the way to it.
    pub(super) fn beiladung(&self, m: &Mensch, p: &mut Plan) {
        let Some(&Tun::Geh(ziel)) = p.front() else { return };
        if m.fuhre != Fuhre::Hand || m.rolle != Rolle::Dorf || m.wer == Wer::Kind || m.drin.is_some() || m.traegt().is_some() || m.festlast().is_some() || m.eimer() || m.buendel {
            return;
        }
        if abstand(m.ort, ziel) < LOHNT || !m.tauglich() || !self.arbeitszeit() || self.alarm() || self.ist_wache(m) || m.bote.is_some() || self.erzaehlt(m) {
            return;
        }
        // Whoever has a trade is not slowed down by a trunk.
        let leicht = match self.zweck_von(m, p) {
            Tat::Holt(_) | Tat::Baut | Tat::Heim | Tat::Isst => false,
            Tat::Arbeitet(_) | Tat::Haus(_) => true,
            _ => return,
        };
        let taugt = |w: Ware| w != Fisch && !(leicht && matches!(w, Stamm | Stein));
        let mut wahl: Vec<(bool, u16, Stelle, Ort, Ware, u32)> = vec![];
        let mut biete = |s: Stelle, ort: Ort, w: Ware, da: u16, lager: bool| {
            if let Some((id, n, dringend)) = self.abnehmer(m, ziel, w, da.min(w.last()), lager) {
                wahl.push((dringend, n, s, ort, w, id));
            }
        };
        for b in self.bauten.iter().filter(|b| nah(b.ort, m.ort, UMWEG + 12.)) {
            for (w, _) in b.lager().paare().filter(|x| taugt(x.0) && self.abgabe(b, x.0)) {
                let (ort, da) = (self.griff(b, w).0, self.uebrig(b, w));
                if da > 0 && nah(ort, m.ort, UMWEG) && self.handlast(b, w, da) {
                    biete(Stelle::Bau(b.id), ort, w, da, b.art.lager());
                }
            }
        }
        for d in self.dinge.iter().filter(|d| d.menge > d.verplant && taugt(d.ware) && d.holz == 0 && d.hoch <= 0. && nah(d.ort, m.ort, UMWEG) && self.karte.greifbar(d.ort)) {
            biete(Stelle::Ding(d.id), d.ort, d.ware, d.menge - d.verplant, false);
        }
        let Some((_, n, s, ort, w, id)) = wahl.into_iter().max_by_key(|x| (x.0, x.1)) else { return };
        let mut q = Plan::new();
        self.hole(&mut q, s, ort, w, n);
        self.bringe(&mut q, id, w, n);
        q.append(p);
        *p = q;
    }
    /// Who takes so much of it at the end of this way, how much, and whether somebody waits for it.
    fn abnehmer(&self, m: &Mensch, ziel: Ort, w: Ware, n: u16, aus_dem_lager: bool) -> Option<(u32, u16, bool)> {
        let heim = self.heim(m.haushalt);
        let mut bester: Option<(u32, u16, bool)> = None;
        for b in self.bauten.iter().filter(|b| !b.abriss() && nah(b.ort, ziel, UMWEG + 12.)) {
            if !nah(self.griff(b, w).0, ziel, UMWEG) {
                continue;
            }
            let kommt = self.kommt(b.id, w);
            let (k, dringend) = if !b.fertig() {
                let fehlt = b.fehlt(w).saturating_sub(kommt);
                (if self.mauer_wartet(b, w) || !self.erreichbar(b) { 0 } else { fehlt }, true)
            } else if b.id == heim && b.art == Wohnhaus {
                let voll = if matches!(w, Brennholz) {
                    5
                } else if w.essbar() {
                    4
                } else {
                    0
                };
                (voll.min(b.frei()).saturating_sub(b.lager()[w] + kommt), false)
            } else if b.art.lager() {
                (if aus_dem_lager { 0 } else { b.frei().saturating_sub(self.kommt_alles(b.id)) }, false)
            } else if let Some((_, ein, _)) = b.rezept().filter(|(_, _, aus)| self.nimmt_rohstoff(b, aus[0].0)) {
                let braucht = ein.iter().find(|x| x.0 == w).map_or(0, |x| (2 * x.1 + 1).saturating_sub(b.lager()[w] + kommt));
                (braucht.min(b.frei().saturating_sub(self.kommt_alles(b.id))), true)
            } else {
                (0, false)
            };
            let k = k.min(n);
            if k > 0 && bester.is_none_or(|x| (x.2, x.1) < (dringend, k)) {
                bester = Some((b.id, k, dringend));
            }
        }
        bester
    }
    /// Far to go, and somebody idle stands nearly beside it: then it is his. True if he has it.
    /// In a Rotte everybody fetches the own spear.
    pub(super) fn gibt_weiter(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let (Some(&Tun::Geh(ziel)), true) =
            (p.front(), m.arbeit.is_none() && m.rotte.is_none() && m.bote.is_none() && m.fuhre == Fuhre::Hand && m.rolle == Rolle::Dorf && m.traegt().is_none())
        else {
            return false;
        };
        let traegt = p.iter().find_map(|t| match t {
            Tun::Tu(_, _, w) if *w != Wirkung::Nichts => Some(matches!(w, Wirkung::Nimm(..))),
            _ => None,
        });
        // What one fetches for the own table, one fetches oneself.
        let heim = self.heim(m.haushalt);
        let eigen = p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), ..)) if *id == heim));
        let weit = abstand(m.ort, ziel);
        if traegt != Some(true) || eigen || weit < RUFT || !self.arbeitszeit() || self.alarm() {
            return false;
        }
        let frei = |x: &Mensch| {
            x.id != m.id
                && x.id != 0
                && x.rolle == Rolle::Dorf
                && x.arbeit.is_none()
                && x.rotte.is_none()
                && x.bote.is_none()
                && x.fuhre == Fuhre::Hand
                && x.tauglich()
                && Self::rufbar(x)
                && !Self::beauftragt(x)
                && !x.buendel
                && !x.schlaf
                && x.drin.is_none()
                && !self.liegt_im_sterben(x)
                && !self.erzaehlt(x)
                && abstand(x.ort, ziel) < weit * 0.5
                && matches!(self.zweck(x).tat, Tat::Nichts | Tat::Ruht | Tat::SchautZu | Tat::Plaudert | Tat::Bummelt | Tat::Heim)
        };
        let Some(i) = (0..self.leute.len()).filter(|&i| frei(&self.leute[i])).min_by(|&a, &b| abstand(self.leute[a].ort, ziel).total_cmp(&abstand(self.leute[b].ort, ziel))) else {
            return false;
        };
        let mut x = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut x);
        if x.haltung == super::Haltung::Sitzen {
            p.push_front(Tun::Tu(super::Haltung::Aufstehen, 1.6, Wirkung::Nichts));
        }
        self.hinunter(&x, p);
        self.ins_zelt(&x, p);
        self.reserviere(&x, p);
        self.merke(p, 1);
        x.neuer_plan(std::mem::take(p));
        self.leute[i] = x;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::leute::Haltung;

    /// A forenoon with everybody indoors but one, who stands with nothing on their mind.
    fn vormittag() -> (Welt, usize) {
        let mut w = Welt::neu(1);
        w.zeit = 10. / 24. * crate::TAG as f64;
        w.nach_dem_laden();
        w.leute.iter_mut().for_each(|m| {
            m.drin = Some(0);
            m.plan_abbrechen();
        });
        let i = w.leute.iter().position(|m| m.id != 0 && m.wer == Wer::Mann && m.arbeit.is_none()).unwrap();
        w.leute[i].drin = None;
        (w, i)
    }
    /// Firewood lies at the feet, the store is where the way ends: it comes along. The same way with something in the hand stays as it is.
    #[test]
    fn niemand_geht_leer_an_holz_vorbei_das_ins_lager_soll() {
        let (mut w, i) = vormittag();
        let lager = w.bauten.iter().find(|b| b.art == Lager && b.frei() > 2).map(|b| (b.id, b.tuer())).unwrap();
        let fern = |o: &Ort| w.karte.gut(*o) && w.bauten.iter().all(|b| abstand(b.ort, *o) > 14.);
        let ort = (0..200).map(|k| [lager.1[0] + 34. * (k as f32 * 0.4).sin(), lager.1[1] + 34. * (k as f32 * 0.4).cos()]).find(fern).unwrap();
        w.lege_hin([ort[0] + 2., ort[1]], Brennholz, 2);
        w.leute[i].ort = ort;
        let m = w.leute[i].clone();
        let gang = || Plan::from([Tun::Geh(lager.1), Tun::Tu(Haltung::Haemmern, 5., Wirkung::Bauen(lager.0))]);
        let mut p = gang();
        w.beiladung(&m, &mut p);
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(_), Brennholz, _)))), "{p:?}");
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), Brennholz, _)) if *id == lager.0)), "{p:?}");
        assert!(matches!(p.back(), Some(Tun::Tu(_, _, Wirkung::Bauen(_)))), "Der eigentliche Gang ist weg: {p:?}");
        let (mut voll, mut p) = (m, gang());
        voll.aufnehmen(Bretter, 1);
        w.beiladung(&voll, &mut p);
        assert_eq!(p.len(), 2, "{p:?}");
    }
    /// The errand goes to whoever has nothing to do and stands beside it, with everything that was promised.
    #[test]
    fn den_weiten_gang_macht_der_naechste_freie() {
        let (mut w, i) = vormittag();
        let lager = w.bauten.iter().find(|b| b.art == Lager && b.frei() > 2).map(|b| (b.id, b.tuer())).unwrap();
        let k = w.leute.iter().position(|m| m.id != w.leute[i].id && m.id != 0 && m.wer != Wer::Kind && m.arbeit.is_none()).unwrap();
        let ort = [lager.1[0] + 3., lager.1[1] + 3.];
        w.lege_hin(ort, Brennholz, 1);
        let ding = w.dinge.last().unwrap().id;
        w.leute[k].drin = None;
        w.leute[k].ort = [ort[0] + 1., ort[1]];
        w.leute[k].neuer_plan([Tun::Tu(Haltung::Stehen, 20., Wirkung::Nichts)].into());
        w.leute[i].ort = [ort[0] + 40., ort[1]];
        let m = w.leute[i].clone();
        let mut p = Plan::new();
        w.hole(&mut p, Stelle::Ding(ding), ort, Brennholz, 1);
        w.bringe(&mut p, lager.0, Brennholz, 1);
        assert!(w.gibt_weiter(&m, &mut p));
        assert!(p.is_empty());
        assert!(w.leute[k].plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(d), ..)) if *d == ding)), "{:?}", w.leute[k].plan());
        assert_eq!(w.dinge.last().unwrap().verplant, 1);
        // A soldier's errand is nobody else's, and he takes none.
        for (a, b) in [(Some(9), None), (None, Some(9))] {
            let mut q = Plan::from([Tun::Geh(ort), Tun::Tu(Haltung::Heben, 1., Wirkung::Nimm(Stelle::Ding(ding), Waffen, 1))]);
            let alt = w.leute[k].neuer_plan([Tun::Tu(Haltung::Stehen, 20., Wirkung::Nichts)].into());
            w.leute[k].rotte = b;
            let mut soldat = m.clone();
            soldat.rotte = a;
            assert!(!w.gibt_weiter(&soldat, &mut q));
            w.leute[k].neuer_plan(alt);
            w.leute[k].rotte = None;
        }
        // Whoever is busy is left in peace.
        let mut p = Plan::new();
        w.hole(&mut p, Stelle::Ding(ding), ort, Brennholz, 1);
        assert!(!w.gibt_weiter(&m, &mut p));
    }

    #[test]
    fn kein_korn_zur_muehle_wenn_genug_mehl_da_ist() {
        use crate::bauen::Betrieb;
        let (mut w, i) = vormittag();
        let id = w.stelle_hin(Muehle, [39., 39.], 0.);
        w.leute[i].arbeit = Some(id);
        w.bau_mut(id).unwrap().betrieb = Betrieb::Bedarf;
        let ziel = w.griff(w.bau(id).unwrap(), Korn).0;
        let nimmt = |w: &Welt| w.abnehmer(&w.leute[i], ziel, Korn, 1, true).map(|a| a.0);
        assert_eq!(nimmt(&w), Some(id));
        let genug = w.ziel(Mehl) as u16;
        w.bauten[0].stelle_lager(Mehl, genug);
        assert_eq!(nimmt(&w), None);
        w.bau_mut(id).unwrap().betrieb = Betrieb::Immer;
        assert_eq!(nimmt(&w), Some(id));
    }
}
