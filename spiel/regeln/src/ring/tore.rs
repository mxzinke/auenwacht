//! Gates and posterns, and who gets through.
use super::{TORWEIT, Torzu, WEIT, mitte, zur_strecke, zwischen};
use crate::bauen::{Art::*, Bau, Nein};
use crate::leute::{Fuhre, Haltung, Rolle};
use crate::{Ort, Welt, abstand};

impl Welt {
    /// Puts a gate where a piece of wall stands or is staked out.
    pub(crate) fn tor_setzen(&mut self, ort: Ort) -> Result<(), Nein> {
        let (id, a, b, dreh, stufe) = self.tor_moeglich(ort).ok_or(Nein::Belegt)?;
        let l = abstand(a, b);
        let m = mitte(a, b);
        let (u, v) = (zwischen(a, b, (0.5 - TORWEIT / 2. / l).max(0.)), zwischen(a, b, (0.5 + TORWEIT / 2. / l).min(1.)));
        // The ends stay where the neighbours are.
        let (u, v) = if l < TORWEIT + 1.6 { (a, b) } else { (u, v) };
        self.pruefe_tor(m)?;
        let alt = self.bau(id).unwrap().clone();
        self.bauten_fort(&[id]);
        if u != a {
            self.setze_wehr(Mauer, a, u, dreh, stufe, alt.fortschritt() >= 1.);
            self.setze_wehr(Mauer, v, b, dreh, stufe, alt.fortschritt() >= 1.);
        }
        self.setze_wehr(Tor, u, v, dreh, stufe.min(1), false);
        Ok(())
    }
    fn pruefe_tor(&self, ort: Ort) -> Result<(), Nein> {
        if !self.erlaubt(Tor) {
            return Err(Nein::Gesperrt);
        }
        if self.bauten.iter().any(|b| b.art == Tor && abstand(b.ort, ort) < 9.) {
            return Err(Nein::Belegt);
        }
        if [-2., 0., 2.].iter().any(|x| [-2., 0., 2.].iter().any(|z| self.land.nass([ort[0] + x, ort[1] + z]) || self.land.im_bach([ort[0] + x, ort[1] + z])))
            || self.land.am_bach(ort, 2.4)
        {
            return Err(Nein::Wasser);
        }
        Ok(())
    }
    /// The piece of wall under the pointer that could become a gate.
    pub fn tor_moeglich(&self, ort: Ort) -> Option<(u32, Ort, Ort, f32, u8)> {
        let nah = |b: &&Bau| b.art == Mauer && !b.abriss() && b.wehr.as_ref().is_some_and(|w| w.steht.is_none() && abstand(w.a, w.b) > 3.6 && zur_strecke(ort, w.a, w.b).0 < 3.);
        let b = self.bauten.iter().filter(nah).min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort)))?;
        self.pruefe_tor(b.ort).ok()?;
        let w = b.wehr.as_ref()?;
        Some((b.id, w.a, w.b, b.dreh, b.stufe))
    }
    /// Walls from before the plan kept clear of the end of the road: strangers came out of the grass inside, and the
    /// ring never counted as shut. The wall stays, they come from farther out.
    pub(crate) fn alte_einfahrt(&mut self) {
        if !self.ring.gibt_es || self.ring.zu {
            return;
        }
        let Ok(Some(p)) = self.haelt_dicht(&self.waende_mit(true)).1 else { return };
        self.einfahrt = Some(p);
        // Nobody blows a trumpet for a wall that has stood for years.
        self.geschichte.ring = true;
        self.nach_dem_laden();
    }
    /// Whoever walks half round the village to his trees gets a little door in the morning.
    pub(crate) fn arbeitspforte(&mut self) {
        let pforten = self.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|w| w.pforte)).count();
        if !self.ring.zu || pforten >= 4 || self.bauten.iter().any(|b| b.wehr.is_some() && !b.haelt()) {
            return;
        }
        let mut wege: Vec<(Ort, Ort)> = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && !b.art.wehr()) {
            match b.art {
                Forsthuette | Holzfaeller => {
                    let mut nah: Vec<Ort> = self
                        .land
                        .baeume
                        .iter()
                        .filter(|x| x.reif() && abstand(x.ort, b.ort) < crate::bauen::REVIER && self.land.gebiete[self.land.gebiet(x.ort)].eigen)
                        .map(|x| x.ort)
                        .collect();
                    nah.sort_by(|p, q| abstand(*p, b.ort).total_cmp(&abstand(*q, b.ort)));
                    wege.extend(nah.into_iter().step_by(2).take(4).map(|z| (b.tuer(), z)));
                }
                Fischer | Uferhaus | Steinbruch | Berghuette | Bauernhof | Muehle | Stollen | Weide => {
                    let ziel = self
                        .bauten
                        .iter()
                        .filter(|x| matches!(x.art, Lager | Burg) && x.fertig())
                        .map(|x| x.tuer())
                        .min_by(|p, q| abstand(*p, b.ort).total_cmp(&abstand(*q, b.ort)));
                    wege.extend(ziel.map(|z| (b.tuer(), z)));
                }
                _ => {}
            }
        }
        let tore: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Tor || b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.ort).collect();
        let kann: Vec<&Bau> =
            self.bauten.iter().filter(|b| b.art == Mauer && tore.iter().all(|t| abstand(*t, b.ort) > 20.) && b.wehr.as_ref().is_some_and(|w| abstand(w.a, w.b) > 3.2)).collect();
        let kann: Vec<&Bau> = kann.into_iter().filter(|b| [2.5, -2.5].iter().all(|z| self.karte.frei(b.welt([0., *z])))).collect();
        let wert = kann.iter().map(|b| (b.id, 0.)).collect();
        self.pfortenwahl = Some((wege, wert));
    }
    /// One of the ways with every step, and after the last the wall that saves the most gets its postern.
    pub(crate) fn pforte_waehlen(&mut self) {
        let Some((mut wege, mut wert)) = self.pfortenwahl.take() else { return };
        if let Some((von, nach)) = wege.pop() {
            if let Some(p) = self.karte.suche(von, nach) {
                let um = p.windows(2).map(|q| abstand(q[0], q[1])).sum::<f32>() - 1.25 * abstand(von, nach);
                for (id, x) in wert.iter_mut().filter(|_| um >= 12.) {
                    if let Some(b) = self.bau(*id) {
                        *x += (um - 2.5 * zur_strecke(b.ort, von, nach).0).max(0.);
                    }
                }
            }
            self.pfortenwahl = Some((wege, wert));
            return;
        }
        let Some((id, _)) = wert.into_iter().filter(|x| x.1 > 12.).max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        // The piece may be gone by now, or somebody has begun to take it down.
        let Some(w) = self.bau_mut(id).filter(|b| b.haelt() && !b.abriss()).and_then(|b| b.wehr.as_mut()) else { return };
        (w.pforte, w.arbeit) = (true, true);
        self.hof_geaendert();
    }
    /// A wall that would lock somebody in or out gets a little door.
    pub(super) fn pforten(&mut self, haeuser: &[bool]) {
        let vorher: Vec<u32> = self.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.id).collect();
        for b in &mut self.bauten {
            if let Some(w) = &mut b.wehr {
                w.pforte = w.arbeit;
            }
        }
        let ziele: Vec<Ort> = std::iter::once(self.eingang_roh())
            .chain(self.bauten.iter().filter(|b| !b.art.wehr() && b.art != Weg && !b.an.is_some_and(|_| b.art == Fischer)).map(|b| b.tuer()))
            .collect();
        let waende = |s: &Self| {
            let mut w = haeuser.to_vec();
            s.wehr_waende(&mut w);
            w
        };
        let ohne = self.karte.erreicht(haeuser, self.bauten[0].tuer(), ziele[0]).0;
        let mut neu = !vorher.is_empty();
        for _ in 0..8 {
            let w = waende(self);
            let innen = self.karte.erreicht(&w, self.bauten[0].tuer(), ziele[0]).0;
            let abseits = ziele.iter().filter_map(|&z| self.karte.nah_in(&ohne, z)).find(|&f| !innen[f] && !w[f]);
            let Some(f) = abseits else { break };
            let dort = self.karte.erreicht(&w, self.land.ort(f), ziele[0]).0;
            // The piece with us on one side and them on the other, an old door first.
            let seite = |b: &Bau, s: f32, feld: &[bool]| (2..5).any(|r| self.land.feld(b.welt([0., s * r as f32 * 0.6])).is_some_and(|f| feld[f]));
            let gut = |b: &&Bau| b.art == Mauer && b.haelt() && !b.wehr.as_ref().unwrap().pforte;
            let trennt = |b: &&Bau| gut(b) && (seite(b, 1., &innen) && seite(b, -1., &dort) || seite(b, -1., &innen) && seite(b, 1., &dort));
            let rand = |b: &&Bau| gut(b) && (seite(b, 1., &dort) || seite(b, -1., &dort));
            let wert = |b: &&Bau| (!vorher.contains(&b.id), (abstand(b.ort, self.land.ort(f)) * 10.) as u32);
            let id = self.bauten.iter().filter(trennt).min_by_key(wert).or_else(|| self.bauten.iter().filter(rand).min_by_key(wert)).map(|b| b.id);
            let Some(id) = id else { break };
            self.bau_mut(id).unwrap().wehr.as_mut().unwrap().pforte = true;
            neu = true;
        }
        if neu {
            let mut alt = std::mem::take(&mut self.karte);
            alt.beet = self.beete();
            self.karte = crate::weg::Karte::neu(&self.land, &waende(self), alt);
            self.karte.sperre();
        }
    }
    pub fn drinnen(&self, p: Ort) -> bool {
        self.ring.zu && self.land.feld(p).is_some_and(|f| self.ring.innen[f])
    }
    /// Gates open and shut by themselves, and for whoever knocks.
    pub(crate) fn tore_schritt(&mut self, dt: f32) {
        self.ring.tore.clear();
        self.fremde_tore(dt);
        if !self.ring.gibt_es {
            return;
        }
        let h = self.stunde();
        let alarm = self.alarm();
        // With an army on the meadow nobody leaves the door open. Whoever knocks gets in.
        let offen = (5.4..20.8).contains(&h) && !alarm && !self.banden.iter().any(|b| b.wartet);
        for i in 0..self.bauten.len() {
            let b = &self.bauten[i];
            if b.art != Tor || !b.haelt() {
                if b.art == Tor && b.wehr.as_ref().is_some_and(|w| w.offen < 1.) {
                    self.bauten[i].wehr.as_mut().unwrap().offen = 1.;
                }
                continue;
            }
            let ist = b.wehr.as_ref().unwrap().offen;
            let mut soll = if offen { 1. } else { 0. };
            if !offen {
                let t = Torzu::neu(b, ist);
                // The field right behind the leaves belongs to nobody: ask three steps further in.
                let innen = if self.drinnen(b.welt([0., 3.])) { 1. } else { -1. };
                for m in &self.leute {
                    let fuhre = m.fuhre != Fuhre::Hand;
                    let nah = if fuhre { 9.5 } else { 3. };
                    if (m.ort[0] - b.ort[0]).abs() > nah || (m.ort[1] - b.ort[1]).abs() > nah || m.drin.is_some() || m.tot().is_some() || m.hoch > 0. {
                        continue;
                    }
                    if matches!(m.rolle, Rolle::Raeuber(_)) && t.lokal(m.ort)[1] * innen <= 0. {
                        continue;
                    }
                    // With a cart or an ox one cannot get to the wood: the watch sees who waits.
                    let wartet = fuhre && m.haltung == Haltung::Stehen && t.haelt_auf(m);
                    let klopft = (m.haltung == Haltung::Klopfen || wartet) && m.seit > if alarm { 0.8 } else { 2.2 };
                    // Nobody gets a leaf in the back, nor does what follows or rolls ahead.
                    let mitten = ist > 0.02
                        && crate::platz::umriss(m).any(|(o, _)| {
                            let [x, z] = t.lokal(o);
                            x.abs() < 1.5 && z.abs() < if fuhre { 1.6 } else { 0.9 }
                        });
                    if mitten || t.davor(m, 0.15) && (klopft || ist > 0.2 && (m.tempo > 0. || wartet)) {
                        // One leaf for whoever walks, both for wheels and horns.
                        soll = f32::max(soll, if fuhre { 1. } else { 0.5 });
                    }
                }
            }
            let w = self.bauten[i].wehr.as_mut().unwrap();
            w.offen += (soll - w.offen).clamp(-dt / if alarm { 2.6 } else { 5. }, dt / 2.2);
            let offen = w.offen;
            if offen < WEIT {
                self.ring.tore.push(Torzu::neu(&self.bauten[i], offen));
            }
        }
    }
}
