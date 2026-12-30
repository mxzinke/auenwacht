//! A meeting place or a camp may stand in the open. From there one still has to get out of sight.
use crate::leute::{Haltung, Mensch, Plan, Rolle, Tun, Wirkung};
use crate::{Ort, Welt, abstand};

impl Welt {
    /// A single tree beside the road does not hide a man.
    pub(crate) fn ausser_sicht(&self, ort: Ort) -> bool {
        if self.land.raster.zum_rand(ort) < 1. {
            return true;
        }
        let (mut nah, mut zahl) = (false, 0);
        for b in self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.4) {
            let d = abstand(b.ort, ort);
            if d < 6. {
                zahl += 1;
                nah |= d < 2.5;
                if nah && zahl >= 3 {
                    return true;
                }
            }
        }
        false
    }

    /// The nearest reachable cover. The wood may have been cleared, or a gate closed since the way in.
    pub(crate) fn schlupfloch(&self, von: Ort, tore_zu: bool) -> Option<Ort> {
        let raub = if tore_zu { self.raeuberkarte() } else { None };
        let karte = raub.as_deref().unwrap_or(&self.karte);
        let hin = karte.von_hier(von);
        let n = self.land.raster.n();
        let rand = (0..n)
            .flat_map(|i| [i, n * n - 1 - i, i * n, i * n + n - 1])
            .filter(|&f| hin[f])
            .map(|f| self.land.ort(f))
            .min_by(|a, b| abstand(*a, von).total_cmp(&abstand(*b, von)));
        let bis = rand.map_or(f32::MAX, |r| abstand(r, von));
        let mut baeume: Vec<_> =
            self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.4).map(|b| (abstand(von, b.ort), b.ort)).filter(|(d, _)| *d < bis + 2.).collect();
        baeume.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, o) in baeume {
            let w = (von[0] - o[0]).atan2(von[1] - o[1]);
            for i in [0, 1, -1, 2, -2, 3, -3, 4] {
                let (s, c) = (w + i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let p = [o[0] + 1.4 * s, o[1] + 1.4 * c];
                if self.land.feld(p).is_some_and(|f| hin[f]) && karte.gut(p) && self.ausser_sicht(p) && karte.suche(von, p).is_some() {
                    return Some(p);
                }
            }
        }
        rand.filter(|&o| karte.suche(von, o).is_some())
    }

    pub(crate) fn fluchtplan(&self, m: &Mensch) -> Plan {
        let fort = Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort);
        if self.ausser_sicht(m.ort) {
            return [fort].into();
        }
        let rennt = matches!(m.rolle, Rolle::Raeuber(_));
        let Some(z) = self.schlupfloch(m.ort, rennt) else {
            // No way through. Wait for a breach, a gate to open or the watch.
            return [Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts)].into();
        };
        [if rennt { Tun::Renn(z) } else { Tun::Geh(z) }, fort].into()
    }

    /// Also catches a departing neighbour's band and last steps from old saves.
    pub(crate) fn weiter_bis_zum_wald(&mut self) {
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.fort && m.tot().is_none() && (m.abgang || matches!(m.rolle, Rolle::Raeuber(_)) || self.vergehen.geht.contains(&m.id)) && !self.ausser_sicht(m.ort) {
                self.neu_planen(i);
                let m = &mut self.leute[i];
                (m.fort, m.abgang) = (false, true);
            }
        }
    }
}

#[test]
fn eingeschlossen_und_nach_dem_laden_wieder_frei() {
    let mut w = Welt::neu(93);
    let ort = w.bauten[0].tuer();
    w.ueberfall(ort, 1);
    w.karte_pruefen();
    let i = w.leute.len() - 1;
    let id = w.leute[i].id;
    let ort = w.karte.nah_ort(ort).unwrap();
    (w.leute[i].ort, w.leute[i].fort) = (ort, true);
    w.weiter_bis_zum_wald();
    assert!(w.leute[i].abgang && !w.leute[i].fort);
    let mut zu = vec![true; w.land.felder()];
    zu[w.land.feld(ort).unwrap()] = false;
    w.karte = w.karte.ohne(&zu);
    assert!(matches!(w.fluchtplan(&w.leute[i]).front(), Some(Tun::Tu(_, _, Wirkung::Nichts))));
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert!(w.wer(id).unwrap().abgang);
    let mut vorher = ort;
    for _ in 0..2500 {
        w.schritt();
        let Some(m) = w.wer(id) else {
            assert!(w.ausser_sicht(vorher));
            return;
        };
        assert!(abstand(vorher, m.ort) < 0.7);
        vorher = m.ort;
    }
    panic!("Kein Ausweg bei {vorher:?}");
}

#[test]
fn ohne_wald_bis_ans_letzte_feld() {
    let mut w = Welt::neu(105);
    w.karte_pruefen();
    w.land.baeume = Default::default();
    let z = w.schlupfloch(w.eingang(), true).unwrap();
    assert!(w.land.raster.zum_rand(z) < 1.);
}
