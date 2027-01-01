//! One tenth of a second of somebody's life.
use super::{Fuhre, Haltung, Mensch, Tagwerk, Tun, Wer, Wirkung, ausgeschlafen, drehen};
use crate::bauen::Art::*;
use crate::welt::Stelle;
use crate::{Welt, abstand};

impl Mensch {
    /// Complete strokes between two stops, including the last one before tying.
    pub fn sicheltempo(&self) -> f32 {
        match self.plan().front() {
            Some(Tun::Tu(Haltung::Sicheln, dauer, _)) if *dauer > 0. => ((dauer / 2.2).round() * 2.2 / dauer).clamp(0.8, 1.2),
            _ => 1.,
        }
    }
}

/// Distance along the swath, two short steps after laying down each handful.
/// Same feet as in bewegung/folgen.py.
fn schnitter(t: f32) -> f32 {
    let runden = t / 2.2;
    let q = ((runden.fract() * 2.2 - 1.55) / 0.64).clamp(0., 1.);
    0.18 * (runden.floor() + q * q * (3. - 2. * q))
}

impl Welt {
    /// Old saves could have two axes swinging at one block. Replan before drawing.
    pub(crate) fn alte_plaetze(&mut self) {
        let h = self.stunde();
        for i in 0..self.leute.len() {
            if self.leute[i].tagwerk.tag != 0 {
                continue;
            }
            let mut m = std::mem::take(&mut self.leute[i]);
            m.tagwerk = Tagwerk { tag: self.tag() + 1, auf: h >= 8., mittag: h >= 13., abend: h >= 20., arbeit: h >= 12., ..Default::default() };
            let arbeit = m.plan().iter().any(|t| {
                matches!(
                    t,
                    Tun::Tu(
                        Haltung::Faellen
                            | Haltung::Schmieden
                            | Haltung::Hacken
                            | Haltung::Saegen
                            | Haltung::Kneten
                            | Haltung::Angeln
                            | Haltung::Schoepfen
                            | Haltung::Kurbeln
                            | Haltung::Kaufen
                            | Haltung::Jaeten,
                        ..
                    )
                )
            });
            let doppelt = m.drin.is_none()
                && m.gegner.is_none()
                && m.tot().is_none()
                && m.hand.is_none()
                && self.leute[..i].iter().any(|x| x.tot().is_none() && x.drin.is_none() && abstand(x.ort, m.ort) < 0.7);
            if doppelt || arbeit && m.traegt().is_none() {
                m.plan_abbrechen();
                m.pfad_verwerfen();
                Self::haltung(&mut m, Haltung::Stehen);
                if doppelt && let Some(o) = self.daneben(m.id, m.ort) {
                    m.ort = o;
                }
            } else {
                let mut p = m.plan().clone();
                self.zufahrt(&m, &mut p);
                self.reserviere(&m, &mut p);
                // Old carts could start on the steps themselves. Resume at their foot, facing the approach.
                if m.fuhre == Fuhre::Karre
                    && let Some(Tun::Geh(z)) = p.front()
                    && let Some(b) = self.bauten.iter().find(|b| b.hofmauer() && abstand(m.ort, b.tuer()) < 1.)
                {
                    let o = b.welt([0., b.mass()[1] * 0.5 + 2.1]);
                    if self.karte.frei(o) {
                        (m.ort, m.blick) = (o, (z[0] - o[0]).atan2(z[1] - o[1]));
                        m.pfad_verwerfen();
                    }
                }
                if p.front() != m.plan().front() {
                    m.pfad_verwerfen();
                }
                m.neuer_plan(p);
            }
            self.leute[i] = m;
        }
    }
    pub(crate) fn mensch_schritt(&mut self, m: &mut Mensch, dt: f32) {
        if m.ruht(dt) {
            self.bestatten(m);
            return;
        }
        if let Some(&Tun::Tu(_, _, Wirkung::Bahre(id))) = m.plan().front() {
            if self.tragen.iter().any(|t| t.id == id && t.helfer.is_some_and(|ids| ids.contains(&m.id))) {
                m.seit += dt;
                return;
            }
            m.schritt_erledigt();
        }
        if let Some(&Tun::Tu(_, _, Wirkung::Ducken(h, seit))) = m.plan().front() {
            // Whoever was running lets him get well ahead first, else he is on his heels again after two steps.
            if self.bedroht(m.ort, if h == Haltung::Rennen { 8. } else { 5. }).is_some() {
                m.seit += dt;
                return;
            }
            m.schritt_erledigt();
            (m.haltung, m.seit) = (h, seit);
        }
        m.seit += dt;
        if m.gegner.is_some() {
            return;
        }
        // The trunk takes him along.
        if let Some(Tun::Tu(Haltung::Gehen, _, Wirkung::Ramme(_))) = m.plan().front() {
            let dort = || self.rammhand(m.id).is_some_and(|r| r.0.hub > 0.);
            if self.rammbande().is_some_and(|(k, _)| self.banden[k].rammhub > 0. && self.banden[k].rammer.contains(&m.id)) || dort() {
                return;
            }
            m.schritt_erledigt();
        }
        if let (Wer::Kind, Some(e)) = (m.wer, m.hand) {
            if self.an_der_hand(m, e, dt) {
                return;
            }
            (m.hand, m.gefasst) = (None, false);
        }
        if self.raeuber_haengt(m) {
            self.verwerfen(m);
        }
        if m.plan().is_empty() {
            m.hand = None;
            self.herauf(m);
            // The buckets go home first, wherever the errand ended.
            let heim = self.bau(self.heim(m.haushalt)).map(|b| (b.id, b.tuer()));
            let mut neu = match heim {
                Some((id, t)) if m.eimer() && m.drin.is_none() && self.zufall.zahl() < 0.97 => {
                    [Tun::Geh(t), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Eimer(false))].into()
                }
                _ => {
                    m.eimer_abstellen();
                    let mut p = self.plane(m);
                    for _ in 0..2 {
                        if !self.gibt_weiter(m, &mut p) {
                            break;
                        }
                        p = self.plane(m);
                    }
                    self.beiladung(m, &mut p);
                    self.zufahrt(m, &mut p);
                    self.hinunter(m, &mut p);
                    p
                }
            };
            self.ins_zelt(m, &mut neu);
            self.vor_die_bank(&mut neu);
            if m.hoch <= 0. {
                self.reserviere(m, &mut neu);
            }
            // Nobody falls onto a bench or jumps up from it.
            if let Some(i) = neu.iter().position(|t| matches!(t, Tun::Tu(Haltung::Sitzen, ..))) {
                let ende = i + neu.iter().skip(i).take_while(|t| matches!(t, Tun::Tu(Haltung::Sitzen, ..))).count();
                neu.insert(ende, Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
                neu.insert(i, Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts));
                // Nor does he get up only to sit down again.
                if m.haltung == Haltung::Sitzen && neu.iter().take(i).all(|t| matches!(t, Tun::Schau(_)) || matches!(t, Tun::Geh(z) if abstand(*z, m.ort) < 0.3)) {
                    neu.drain(..=i);
                }
            }
            if m.haltung == Haltung::Sitzen && !matches!(neu.front(), Some(Tun::Tu(Haltung::Sitzen, ..)) | None) && !self.alarm() && !self.verfolgung() {
                neu.push_front(Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
            }
            self.merke(&neu, 1);
            m.neuer_plan(neu);
            m.pfad_verwerfen();
            // Going where one is already is no pastime: it would be planned again and again, in mid stride.
            if m.plan().is_empty()
                || m.drin.is_none() && m.plan().iter().all(|t| matches!(t, Tun::Schau(_)) || matches!(t, Tun::Geh(z) | Tun::Renn(z) if abstand(*z, m.ort) < 0.01))
            {
                m.einplanen([Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts)]);
            }
        }
        // Interrupted between the rungs one climbs on, down to the grass.
        if m.hoch > 0. && m.hoch < 1. && !matches!(m.plan()[0], Tun::Steig(..) | Tun::Gang(_)) && self.laube(m.ort).is_none() {
            m.vorziehen(Tun::Steig(self.innenfuss(m.ort), false));
        }
        // Whoever is up there comes down the ladder first.
        if m.hoch > 0. && matches!(m.plan()[0], Tun::Geh(_) | Tun::Renn(_)) {
            match self.laubenweg(m.ort).or_else(|| self.hinab(m.ort).filter(|_| m.hoch >= 1.)) {
                Some(p) => p.into_iter().rev().for_each(|t| m.vorziehen(t)),
                // A new errand can reach a guard on an isolated piece of wall.
                // Just as at the end of a watch, climb down before walking off.
                None => {
                    m.pfad_verwerfen();
                    m.vorziehen(Tun::Steig(self.innenfuss(m.ort), false));
                }
            }
        }
        self.an_die_rampe(m);
        let tun = m.plan()[0].clone();
        let mut fertig = false;
        match tun {
            Tun::Geh(mut z) | Tun::Renn(mut z) => {
                // A tower may have gone up between the pickup and the handover.
                if m.pfad().is_empty()
                    && let (Some(Tun::Schau(alt)), Some(Tun::Tu(_, _, Wirkung::Uebergabe(id, _)))) = (m.plan().get(1), m.plan().get(2))
                    && let Some(a) = self.herren.auftrag.as_ref().filter(|a| a.id == *id)
                    && (*alt != a.ort || !self.karte.frei(z))
                {
                    z = self.am_auftrag(a.ort, (z[0] - alt[0]).atan2(z[1] - alt[1]), 1.7);
                    m.schritt_ersetzen(0, Tun::Geh(z));
                    m.schritt_ersetzen(1, Tun::Schau(a.ort));
                }
                let abzug = matches!(m.plan().get(1), Some(Tun::Tu(_, _, Wirkung::Fort))) && (matches!(m.rolle, super::Rolle::Raeuber(_)) || self.vergehen.geht.contains(&m.id));
                if m.pfad().is_empty() {
                    // Out of a mountain nobody finds another way than the one he came in by.
                    let allein = !self.leute.iter().any(|n| n.id != 0 && n.drin.is_some() && n.drin == m.drin);
                    if let Some([von, hinaus @ ..]) = self.bauten.iter().find_map(|b| b.aus_dem_berg(m, allein)) {
                        (m.ort, m.drin) = (von, None);
                        hinaus.into_iter().rev().for_each(|o| m.vorziehen(Tun::Gang(o)));
                        return;
                    }
                    if m.drin.is_none() && abstand(m.ort, z) < 0.01 {
                        fertig = true;
                    } else {
                        // Someone inside steps out at the door.
                        if let Some(b) = m.drin.take().and_then(|id| self.bau(id)) {
                            m.ort = b.tuer();
                            if self.leute.iter().any(|n| n.id != 0 && n.drin.is_none() && abstand(n.ort, m.ort) < 0.6) {
                                m.ort = self.daneben(m.id, m.ort).unwrap_or(m.ort);
                            }
                        }
                        // Onto a stage and off it only at the bank, never across the corner of the water or its thin ice.
                        let steg =
                            [m.ort, z].map(|p| self.bauten.iter().find(|b| b.art == Fischer && b.drin(p, 0.3) && (b.fertig() || self.land.nass(p))).map(|b| (b.id, b.tuer())));
                        let um = |a: crate::Ort, z: crate::Ort, i: usize| steg[i].and_then(|s| self.bau(s.0)).map_or(vec![], |b| b.um_die_bank(a, z));
                        let (hinab, hinaus) = (um(m.ort, steg[0].map_or(z, |s| s.1), 0), um(steg[1].map_or(m.ort, |s| s.1), z, 1));
                        // At work on a field one goes on across it, not out to the fence and round. Only what is ripe stands in the way.
                        let acker = m.fuhre == Fuhre::Hand && self.bauten.iter().any(|b| b.art == Acker && b.reif == 0 && b.drin(m.ort, -0.4) && b.drin(z, -0.4));
                        let direkt = acker || self.bretter(z) <= 0. && self.offen_dazwischen(m.ort, z) && steg[0] == steg[1];
                        // On the way out there is no gatekeeper to let a thief through.
                        match if direkt {
                            Some([m.ort].into_iter().chain(um(m.ort, z, 0)).chain([z]).collect())
                        } else if self.ist_dieb(m) && !matches!(tun, Tun::Renn(_)) {
                            self.schleichweg(m.ort, z)
                        } else if abzug
                            && matches!(m.rolle, super::Rolle::Raeuber(_))
                            && let Some(k) = self.raeuberkarte()
                        {
                            k.suche(m.ort, z)
                        } else if let Some(p) = self.raeuberweg(m, z) {
                            Some(p)
                        } else {
                            let [ab, auf] = steg.map(|s| s.map(|s| s.1));
                            self.anreiseweg(m, ab.unwrap_or(m.ort), auf.unwrap_or(z)).map(|mut p| {
                                if ab.is_some() {
                                    p.splice(0..0, [m.ort].into_iter().chain(hinab));
                                }
                                p.extend(auf.into_iter().flat_map(|_| hinaus.clone()).chain(auf.map(|_| z)));
                                p
                            })
                        } {
                            Some(mut p) => {
                                if self.auf_wachweg(m) && steg == [None, None] {
                                    self.wachweg(&mut p);
                                }
                                p.reverse();
                                // The last step may lead under a roof or into a bed of cabbage, for whoever has something to do there.
                                // Into the water it leads only from a stage.
                                let ende = p[0];
                                let hin = crate::platz::muessig(m.plan().iter().skip(1)) && self.bretter(z) <= 0.;
                                // A field may be built in all round: over its fence to the last sheaf, rather than lift it from out here.
                                let nah = if self.bauten.iter().any(|b| b.art == Acker && b.drin(z, 0.)) { 14. } else { 9. };
                                if !hin && abstand(ende, z) > 0.1 && abstand(ende, z) < nah && (!self.land.nass(z) || steg[1].is_some()) {
                                    p.insert(0, z);
                                    // Turned back at a fence, and this is as near as the way leads: over it, or he would come back here for ever.
                                    if m.rest() < 0. && abstand(m.ort, ende) < 1.5 {
                                        p.drain(1..p.len() - 1);
                                    }
                                }
                                p.pop();
                                let mut letzter = if hin { ende } else { z };
                                // The map does not know the trees, so a corner or the end may lie in one.
                                for (i, o) in p.iter_mut().chain([&mut letzter]).enumerate() {
                                    let weit = if i == 0 { 0.05 } else { 0.2 };
                                    *o = self.land.aus_dem_stamm(*o, weit).filter(|&o| self.karte.frei(o)).unwrap_or(*o);
                                }
                                m.pfad_gefunden(p, letzter);
                                // The way ends where one stands already: stay a moment, or the same plan comes again with every step.
                                if hin && m.plan().len() == 1 && abstand(m.ort, ende) < 0.01 {
                                    m.pfad_verwerfen();
                                    m.schritt_ersetzen(0, Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts));
                                    Self::haltung(m, Haltung::Stehen);
                                }
                                m.nach_der_suche(z);
                            }
                            None => {
                                m.abgang |= abzug;
                                self.verwerfen(m);
                                m.einplanen([Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts)]);
                                return;
                            }
                        }
                    }
                }
                if !fertig && !m.pfad().is_empty() {
                    fertig = self.gehe(m, matches!(tun, Tun::Renn(_)), dt);
                    // In a story one stops beside whoever stands there and goes on with it.
                    // A carter can load from an arm's length away on the same side of the door.
                    if !fertig
                        && m.pfad().len() == 1
                        && m.stau() > 12
                        && abstand(m.ort, z) < 1.4
                        && (self.erzaehlt(m)
                            || m.fuhre != Fuhre::Hand
                                && self.karte.sieht(m.ort, z)
                                && m.plan().iter().skip(1).find(|t| !matches!(t, Tun::Schau(_))).is_some_and(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(..) | Wirkung::Nimm(..)))))
                    {
                        m.pfad_verwerfen();
                        fertig = true;
                    }
                    // A long jam in the middle of the way: make room before trying again.
                    if !fertig && m.steckt() {
                        let weicht = m.kreist();
                        m.abgang |= abzug;
                        self.verwerfen(m);
                        if weicht && let Some(o) = self.aus_der_ecke(m) {
                            m.einplanen([Tun::Geh(o)]);
                            if self.karte.sieht(m.ort, o) {
                                m.zwischenziel(o);
                                m.freie_bahn();
                            }
                        }
                        m.einplanen([Tun::Tu(Haltung::Stehen, 1., Wirkung::Nichts)]);
                        return;
                    }
                }
            }
            Tun::Schau(z) => {
                let ziel = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
                // What one wanted to look at for a while lies behind this wall.
                if matches!(m.plan().get(1), Some(Tun::Tu(Haltung::Stehen | Haltung::Staunen | Haltung::Spielen, d, Wirkung::Nichts)) if *d > 2.)
                    && let Some(z) = self.freie_sicht(m, ziel)
                {
                    m.schritt_ersetzen(0, Tun::Schau(z));
                    return;
                }
                let vorher = m.blick;
                fertig = self.umdrehen(m, ziel, dt);
                // Who faces it already goes on as before, without a twitch in between.
                if !fertig || (m.blick - vorher).abs() > 0.1 {
                    Self::haltung(m, Haltung::Stehen);
                }
            }
            Tun::Tu(h, dauer, wirkung) => {
                if let (Haltung::Kaufen, Wirkung::Nimm(Stelle::Bau(id), w, _)) = (h, wirkung)
                    && (!self.bau(id).is_some_and(|b| b.fertig() && b.lager()[w] > 0)
                        || !self.staende.iter().any(|s| s.offen(self.zeit) && s.ware == w && abstand(s.platz, m.ort) < 3.))
                {
                    self.verwerfen(m);
                    m.einplanen([Tun::Tu(Haltung::Reden, 5., Wirkung::Nichts)]);
                    return;
                }
                // Somebody else was quicker: nobody lifts what is not there any more.
                if let (Haltung::Heben, Wirkung::Nimm(s, w, _)) = (h, wirkung)
                    && m.haltung != h
                    && !match s {
                        Stelle::Bau(id) => self.bau(id).is_some_and(|b| b.lager()[w] > 0),
                        Stelle::Ding(id) => self.dinge.iter().any(|d| d.id == id && d.ware == w),
                    }
                {
                    self.verwerfen(m);
                    return;
                }
                // A stall has gone up or come down on the way: the pile lies elsewhere now.
                if let (Haltung::Ablegen, Wirkung::Gib(Stelle::Bau(id), w, _)) = (h, wirkung)
                    && m.haltung != h
                    && let Some(b) = self.bau(id).filter(|b| b.art == Marktplatz && self.stapel(b, w).is_some())
                    && let (hier, dort) = self.griff(b, w)
                    && abstand(m.ort, dort) > 1.6
                {
                    m.vorziehen(Tun::Schau(dort));
                    m.vorziehen(Tun::Geh(hier));
                    m.seit = 0.;
                    return;
                }
                if wirkung == Wirkung::Nichts && self.gegenueber_sucht(m, h, dauer, dt) {
                    return;
                }
                // Nobody passes the time with his nose to a wall.
                if m.haltung != h
                    && dauer > 4.
                    && matches!(h, Haltung::Stehen | Haltung::Spielen | Haltung::Trinken | Haltung::Essen)
                    && matches!(wirkung, Wirkung::Nichts | Wirkung::Mittag)
                    && let Some(z) = self.freie_sicht(m, m.blick)
                {
                    m.vorziehen(Tun::Schau(z));
                    m.seit = 0.;
                    return;
                }
                Self::haltung(m, h);
                if matches!(
                    h,
                    Haltung::Fegen
                        | Haltung::Heben
                        | Haltung::Ablegen
                        | Haltung::Verkaufen
                        | Haltung::Faellen
                        | Haltung::Hacken
                        | Haltung::Saegen
                        | Haltung::Haemmern
                        | Haltung::Graben
                        | Haltung::Angeln
                        | Haltung::Jaeten
                        | Haltung::Kneten
                        | Haltung::Schmieden
                        | Haltung::Brechen
                        | Haltung::Haspeln
                        | Haltung::Kurbeln
                        | Haltung::Dreschen
                        | Haltung::Gabeln
                        | Haltung::Weben
                        | Haltung::Naehen
                        | Haltung::Schustern
                        | Haltung::Schirren
                        | Haltung::Schmieren
                        | Haltung::Setzen
                        | Haltung::Einmaischen
                        | Haltung::Gluehen
                        | Haltung::Scheren
                        | Haltung::Sicheln
                        | Haltung::Binden
                        | Haltung::Saeen
                        | Haltung::Schoepfen
                ) {
                    m.tagwerk.arbeit = true
                }
                if matches!(h, Haltung::Reden | Haltung::Sitzen | Haltung::Trinken | Haltung::Tanzen) && m.drin.is_none() {
                    m.tagwerk.pause = true
                }
                // Let the one ahead clear the sill before entering.
                if let Wirkung::Rein(id) = wirkung
                    && self.leute.iter().any(|n| {
                        n.drin == Some(id) && n.seit < 0.4 && abstand(m.ort, n.ort) < 0.8 && matches!(n.plan().front(), Some(Tun::Tu(Haltung::Stehen, _, Wirkung::Nichts)))
                    })
                {
                    return;
                }
                if h == Haltung::Sicheln && matches!(wirkung, Wirkung::Nichts) {
                    let tempo = m.sicheltempo();
                    let vor = schnitter(m.seit.min(dauer) * tempo) - schnitter((m.seit - dt).max(0.).min(dauer) * tempo);
                    if vor > 0. {
                        let o = [m.ort[0] + vor * m.blick.sin(), m.ort[1] + vor * m.blick.cos()];
                        // Fields are closed to through traffic. Stay on this side
                        // of the fence, as on the walk between two swaths.
                        if self.bauten.iter().any(|b| b.art == Acker && b.drin(m.ort, 0.) && b.drin(o, -0.65)) {
                            m.ort = o;
                        }
                    }
                }
                fertig = m.seit >= dauer || self.waehrend(m, wirkung, dt);
                if fertig && !self.wirke(m, wirkung) {
                    self.verwerfen(m);
                    return;
                }
                // What comes next is thought of while one still sits.
                if fertig && h == Haltung::Sitzen && m.plan().len() == 2 && matches!(m.plan()[1], Tun::Tu(Haltung::Aufstehen, ..)) {
                    m.schritte_streichen(1..);
                }
                if fertig && matches!(wirkung, Wirkung::Baum(_) | Wirkung::Brocken(_) | Wirkung::Fang(_)) {
                    self.vorfall_zaehlt(m.id);
                }
            }
            Tun::Steig(z, auf) => {
                // Nobody climbs with his head between the legs of the one before him.
                let eng =
                    |x: &&Mensch| x.id != m.id && matches!(x.plan().front(), Some(Tun::Steig(_, a)) if *a == auf) && x.hoch > 0. && x.hoch < 1. && abstand(x.ort, m.ort) < 1.3;
                if m.hoch == if auf { 0. } else { 1. }
                    && !self.alarm()
                    && !matches!(m.rolle, crate::leute::Rolle::Raeuber(_))
                    && self.leute.iter().filter(eng).any(|x| (x.hoch - m.hoch).abs() < 0.65)
                {
                    Self::haltung(m, Haltung::Stehen);
                    return;
                }
                Self::haltung(m, if auf { Haltung::Steigen } else { Haltung::Absteigen });
                let ziel = if auf { 1. } else { 0. };
                let hoch = (self.gang_y(z) - self.land.y(z)).clamp(1.2, 4.5);
                let (weit, rest) = (crate::bauen::KLETTERT * dt / hoch, (ziel - m.hoch).abs());
                // Both ways one faces the rungs.
                let (a, b) = if auf { (m.ort, z) } else { (z, m.ort) };
                if abstand(a, b) > 0.05 {
                    drehen(&mut m.blick, (b[0] - a[0]).atan2(b[1] - a[1]), dt * 5.);
                }
                if rest <= weit {
                    (m.hoch, m.ort, fertig) = (ziel, z, true);
                } else {
                    let k = weit / rest;
                    m.hoch += (ziel - m.hoch) * k;
                    m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
                }
            }
            Tun::Gang(z) => {
                m.drin = None;
                let eilt = self.alarm();
                Self::haltung(m, if eilt { Haltung::Rennen } else { Haltung::Gehen });
                let d = abstand(m.ort, z);
                let v = self.kronentempo(m).unwrap_or(if eilt { 2.4 } else { 1.25 });
                m.tempo = v;
                if d <= v * dt {
                    (m.ort, fertig) = (z, true);
                } else {
                    let ziel = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
                    // Long timber comes round first, then he walks on.
                    let lang = matches!(m.traegt(), Some((crate::Ware::Stamm | crate::Ware::Bretter, _)));
                    let weit = dt * if lang { crate::platz::wendig(m) } else { 7. };
                    drehen(&mut m.blick, ziel, weit);
                    let k = v * dt / d * if lang { (ziel - m.blick).cos().max(0.) } else { 1. };
                    m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
                }
                // Onto the stair of the guest house one simply walks.
                if let Some((_, hoch)) = self.laube(m.ort) {
                    m.hoch = hoch;
                }
            }
            Tun::Eis(z, h) => {
                let vorher = m.plan().len();
                fertig = self.eisschritt(m, z, h, dt);
                if m.plan().len() != vorher {
                    return;
                }
            }
            Tun::Bis(h, stunde) => {
                Self::haltung(m, h);
                fertig = ausgeschlafen(self.stunde(), stunde);
            }
        }
        if fertig {
            m.strecke_beenden();
            if let Some(t) = m.schritt_erledigt() {
                self.merke_eins(&t, -1);
            }
            m.seit = 0.;
        }
    }
}

#[test]
fn der_schnitter_geht_erst_beim_ablegen_weiter() {
    for k in 0..5 {
        let t = k as f32 * 2.2;
        assert!((schnitter(t + 1.55) - schnitter(t)).abs() < 1e-5);
        assert!((schnitter(t + 2.2) - schnitter(t) - 0.18).abs() < 1e-5);
        for i in 0..22 {
            let ab = t + i as f32 * 0.1;
            assert!((-1e-5..0.043).contains(&(schnitter(ab + 0.1) - schnitter(ab))));
        }
    }
}
