//! The road the settlers came by. The stretch to the fire wears away once the camp is gone.
use crate::{Land, Ort, Welt, abstand, hof::PLATZ, strasse};

impl Welt {
    /// The first highway runs from our square to a neighbour. Keep the old distance to the village
    /// but let travellers appear on that highway, out of the water and clear of any bridge.
    pub(crate) fn einfahrt_waehlen(&mut self) {
        let Some(s) = self.land.orte.strassen.first() else { return };
        // Beyond the entrance wheels are already running on the old road.
        let bis = s.punkte.iter().position(|&p| abstand(p, PLATZ) > 110.).map_or(s.punkte.len(), |i| i + 1);
        self.land.zufahrt = s.punkte[..bis].to_vec();
        let weit = abstand(self.land.strasse(), PLATZ);
        let ziel = self.land.zufahrt.iter().copied().filter(|&p| self.karte.gut(p) && !self.land.nass(p) && self.land.enge(p).is_none());
        let delta = |&p: &Ort| (abstand(p, PLATZ) - weit).abs();
        if let Some(p) = ziel.min_by(|a, b| delta(a).total_cmp(&delta(b))) {
            self.land.wesen.einfahrt = Some(p);
        }
    }

    /// The next wagon waits farther down the same road, even when it bends behind the entrance.
    pub(crate) fn hinter_der_einfahrt(&self, ein: Ort, weiter: f32) -> Option<Ort> {
        let weg = &self.land.zufahrt;
        let (quer, laengs) = strasse::naechster(weg, ein);
        (quer < 2.).then(|| strasse::punkt(weg, laengs + weiter).0)
    }

    /// Follow the road for the approach, then turn off towards the house. Both stretches
    /// still use the ordinary search, so later building, fences and gates take precedence.
    pub(crate) fn anreiseweg(&mut self, m: &crate::Mensch, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        use crate::leute::{Fuhre, Rolle};
        let wagen = m.fuhre != Fuhre::Hand;
        let gast = m.buendel || matches!(m.rolle, Rolle::Fremder | Rolle::Haendler(_) | Rolle::Raeuber(_));
        if gast && !self.land.zufahrt.is_empty() && abstand(von, self.eingang_roh()) < 6. && abstand(nach, PLATZ) < 48. {
            let (quer, s) = strasse::naechster(&self.land.zufahrt, von);
            let ab = strasse::punkt(&self.land.zufahrt, s - 32.).0;
            if quer < 6.
                && s > 50.
                && self.karte.gut(ab)
                && abstand(ab, nach) < abstand(von, nach)
                && let Some(mut hin) = self.treppenweg(von, ab, wagen)
                && strasse::laenge(&hin) < 42.
                && let Some(rest) = self.treppenweg(ab, nach, wagen)
            {
                hin.extend(rest.into_iter().skip(1));
                return Some(hin);
            }
        }
        self.treppenweg(von, nach, wagen)
    }

    /// The pass points at a side or corner of the square map. Follow the nearest open way
    /// through it, including the very last row of fields.
    fn passweg(&self, ein: Ort) -> Option<Vec<Ort>> {
        let k = (self.land.n() as f32 - 1.) * 0.5 / ein[0].abs().max(ein[1].abs());
        let ziel = ein.map(|x| x * k);
        let l = &self.land;
        let rand = (0..l.n()).flat_map(|i| {
            let n = l.n();
            [i, n * (n - 1) + i, n * i, n * i + n - 1]
        });
        let p = rand.map(|f| l.ort(f)).filter(|&p| self.karte.frei(p)).min_by(|a, b| abstand(*a, ziel).total_cmp(&abstand(*b, ziel)))?;
        self.karte.suche(ein, p)
    }

    pub(crate) fn zufahrt_anlegen(&mut self) {
        if self.land.raster.klein() {
            let ein = self.eingang();
            if let Some(mut weg) = self.karte.suche(PLATZ, ein) {
                if let Some(pass) = self.passweg(ein) {
                    weg.extend(pass.into_iter().skip(1));
                }
                // Keep the village wood supply. Beyond the entrance the road continues
                // through the otherwise untouched mountain wood.
                self.land.baeume.retain(|b| abstand(b.ort, PLATZ) < 60. || strasse::naechster(&weg, b.ort).0 > 1.8);
                self.land.zufahrt = weg;
            }
            // Keep the familiar paths between the stores, the gate and the square.
            self.austreten();
        } else {
            // The supply racks have just been placed beside the loaded cart.
            self.karte_pruefen();
            // The old road predates the camp. Where a tent or the cart now stands
            // in its path, join the free sections by the way a traveller can take.
            let mut weg = vec![PLATZ];
            for &p in &self.land.zufahrt {
                if !self.karte.frei(p) {
                    continue;
                }
                let von = *weg.last().unwrap();
                if strasse::gleichmaessig(&[von, p], 0.4).iter().all(|&q| self.karte.frei(q)) {
                    weg.push(p);
                } else if let Some(umweg) = self.karte.suche(von, p) {
                    weg.extend(umweg.into_iter().skip(1));
                }
            }
            self.land.zufahrt = weg;
        }
        self.land.zufahrt_eintreten();
        // Leave room to pass the well whichever side the road and the camp are on.
        self.niedertreten(PLATZ, 5.2, 0.9);
        if let Some(weg) = self.feuerstelle().and_then(|f| self.karte.suche(PLATZ, f.ort)) {
            for p in tritte(&weg) {
                self.land.tritt(p, 0.7);
            }
        }
    }
}

fn tritte(weg: &[Ort]) -> impl Iterator<Item = Ort> + '_ {
    weg.windows(2).flat_map(|w| {
        let n = (abstand(w[0], w[1]) * 2.).ceil() as usize;
        (0..=n).flat_map(move |i| {
            let [x, z] = [0, 1].map(|a| w[0][a] + (w[1][a] - w[0][a]) * i as f32 / n.max(1) as f32);
            [[x, z], [x + 0.9, z], [x - 0.9, z], [x, z + 0.9], [x, z - 0.9]]
        })
    })
}

impl Land {
    pub fn zufahrt(&self) -> &[Ort] {
        &self.zufahrt
    }
    /// Last field of the road, where it passes under the trees beyond the valley.
    pub fn passausgang(&self) -> Option<Ort> {
        self.zufahrt.last().copied().filter(|&p| self.raster.klein() && self.raster.zum_rand(p) <= 1.)
    }

    /// Firm earth like the other old roads. No free gravel, and paving is still an improvement.
    pub(crate) fn zufahrt_eintreten(&mut self) {
        for p in tritte(&self.zufahrt) {
            if let Some(f) = self.raster.feld(p)
                && self.pfad[f] < 0.85
            {
                self.pfad[f] = 0.85;
            }
        }
    }
}

#[test]
fn auch_die_bande_kommt_an_der_einfahrt() {
    use crate::{TAG, gruendung::Aufbruch, leute::Rolle, wunsch::Rang};
    let mut w = Welt::gegruendet(8613, &Aufbruch::vorschlag(8613));
    w.zeit = 120.75 * TAG as f64;
    w.steht = None;
    w.rang = Rang::Dorf;
    w.geschichte.rache = w.tag();
    w.nacht_stunde(18);
    let ein = w.eingang();
    assert_eq!(w.vorhaben.as_ref().unwrap().start, ein);
    w.nacht_stunde(22);
    let b = w.banden.last().unwrap();
    assert_eq!(b.start, ein);
    let leute: Vec<_> = w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id)).collect();
    assert_eq!(leute.len(), 6);
    assert!(leute.iter().all(|m| abstand(m.ort, ein) < 5.));
}
