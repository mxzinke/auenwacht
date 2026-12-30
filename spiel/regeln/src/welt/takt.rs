//! The world moves on by a tenth of a second.
use super::Welt;
use crate::bauen::{Art, Art::*, Bau};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::weg::Karte;
use crate::{Ort, SCHRITT, abstand};

/// How many make up their minds in one step.
const BEDACHT: u32 = 12;
/// How many fields may be looked at for ways in one step, before the rest have to wait for the next. In a small valley nobody waits.
const GESUCHT: usize = 40_000;
impl Welt {
    pub(crate) fn hof_geaendert(&mut self) {
        self.sitzholz.take();
        self.grund.take();
        self.waende_neu = true;
        self.gelaende_neu = true;
    }
    pub(crate) fn karte_pruefen(&mut self) {
        if self.gelaende_neu {
            self.gelaende_neu = false;
            if self.waende_neu {
                self.waende_neu = false;
                for i in 0..self.bauten.len() {
                    if self.bauten[i].abriss {
                        self.raeume_bau(self.bauten[i].id, false);
                    }
                }
                self.dickicht_neu();
                self.land.dickicht_pruefen();
                let mut alt = std::mem::take(&mut self.karte);
                alt.beet = self.beete();
                let mut wand = vec![false; self.land.felder()];
                self.waende_haeuser(&mut wand);
                let haeuser = wand.clone();
                self.wehr_waende(&mut wand);
                self.pfahl_waende(&mut wand);
                self.fremde_waende(&mut wand);
                let vorher = alt.kosten.clone();
                self.karte = Karte::neu(&self.land, &wand, alt);
                self.karte.umzaeunt(&self.zaeune(), &self.arbeitsorte());
                let steht = |b: &&Bau| matches!(b.art, Art::Mauer | Art::Eckturm) && b.haelt() && b.wehr.as_ref().is_some_and(|w| !w.pforte);
                self.karte.ummauert(&self.bauten.iter().filter(steht).map(|b| (b.ort, b.dreh, [b.mass()[0] + 0.2, 0.2])).collect::<Vec<_>>());
                self.wege_neu(&vorher);
                self.ring_pruefen(&haeuser);
                self.wehrposten_pruefen();
                // What lay on a stage that is gone now lies ashore, and what a wall or a house was built over lies beside
                // it: whoever came for it walked into the masonry.
                for i in 0..self.dinge.len() {
                    let ort = self.dinge[i].ort;
                    let wand = self.bauten.iter().find(|b| matches!(b.art, Art::Mauer | Art::Eckturm) && b.haelt() && b.drin(ort, 0.3));
                    if let Some(b) = wand {
                        // Clear of the posts of the walk, on the village side if there is room.
                        let (s, c) = b.dreh.sin_cos();
                        let x = (ort[0] - b.ort[0]) * c - (ort[1] - b.ort[1]) * s;
                        let aus = self.aussen(b);
                        let neben = [-2., 2.].map(|z| b.welt([x, z * aus]));
                        let dreh = b.dreh + std::f32::consts::FRAC_PI_2;
                        let ort = self.legeplatz(neben.into_iter().find(|&p| self.karte.frei(p)).unwrap_or(neben[0]));
                        (self.dinge[i].ort, self.dinge[i].dreh) = (ort, dreh);
                    } else if self.land.nass(ort) || !self.karte.frei(ort) && self.bauten.iter().any(|b| b.fertig() && !b.art.offen() && !b.art.begehbar() && b.drin(ort, 0.3)) {
                        self.dinge[i].ort = self.legeplatz(ort);
                    }
                }
                // The lord's delivery is a heap too, even though its count belongs to the order.
                if let Some(a) = self.herren.auftrag.as_ref().filter(|a| matches!(a.ziel, crate::herren::Ziel::Waren(..)))
                    && !self.karte.frei(a.ort)
                {
                    let ort = self.legeplatz(a.ort);
                    self.herren.auftrag.as_mut().unwrap().ort = ort;
                }
                let eng = self.bauten.iter().filter(|b| b.haelt() && b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.ort).collect();
                let gelaender = self
                    .bruecken()
                    .iter()
                    .flat_map(|b| b.decke.map(|d| b.gelaender().map(move |(o, dreh, [l, _])| (o, dreh, [l + crate::weg::VOR_DER_BRUECKE, d.breite() - 1.1]))))
                    .flatten();
                let gelaender = gelaender.collect();
                self.karte.pforten(eng, gelaender);
            } else {
                self.dickicht_neu();
                self.land.dickicht_pruefen();
                self.karte.auffrischen(&self.land);
            }
        }
        // Whoever asks looks whether it still fits; here it only makes room for a new one.
        if self.raub.get().is_some_and(|r| self.banden.is_empty() || self.takt % 10 == 0 && r.0 != self.waende_wie()) {
            self.raub.take();
        }
    }
    /// Whoever is on a way that has just been built over looks for another one.
    pub(super) fn wege_neu(&mut self, vorher: &[u8]) {
        let zu: Vec<bool> = vorher.iter().zip(&self.karte.kosten).map(|(a, b)| *a > 0 && *b == 0).collect();
        // A parapet is thinner than a field, no field is closed for it.
        let gelaender: Vec<_> = self.bruecken().iter().flat_map(|b| b.gelaender()).collect();
        if !zu.contains(&true) && gelaender.is_empty() {
            return;
        }
        let raster = self.land.raster;
        let versperrt = |p: Ort| raster.feld(p).is_some_and(|f| zu.get(f) == Some(&true));
        // Who stands or works right there steps out first.
        for m in self
            .leute
            .iter_mut()
            .filter(|m| m.pfad.is_empty() && m.drin.is_none() && m.hoch <= 0. && m.tot().is_none() && m.gegner.is_none() && m.hand.is_none() && versperrt(m.ort))
        {
            let frei = !matches!(m.plan.front(), None | Some(Tun::Geh(_) | Tun::Renn(_) | Tun::Tu(_, _, Wirkung::Bahre(_))));
            if let Some(o) = self.karte.nah(m.ort).filter(|_| frei && !self.bauten.iter().any(|b| b.art.begehbar() && b.drin(m.ort, 1.))) {
                m.plan.push_front(Tun::Geh(raster.ort(o)));
                m.seit = 0.;
            }
        }
        let quer = |mut von: Ort, pfad: &[Ort]| {
            pfad.iter().rev().any(|&z| {
                let n = (abstand(von, z) / 0.4).ceil().max(1.);
                let (a, b) = (std::mem::replace(&mut von, z), z);
                gelaender.iter().any(|g| crate::weg::kreuzt(a, b, g))
                    || (1..=n as u32).any(|k| versperrt([a[0] + (b[0] - a[0]) * k as f32 / n, a[1] + (b[1] - a[1]) * k as f32 / n]))
            })
        };
        self.leute.iter_mut().filter(|m| quer(m.ort, &m.pfad)).for_each(|m| m.pfad.clear());
        self.tragen_neu(quer);
    }
    /// A tenth of a second.
    pub fn schritt(&mut self) {
        let vorher = (self.tag(), self.stunde());
        let sekunde = self.zeit.round();
        self.takt += 1;
        self.zeit += SCHRITT as f64 * self.uhrgang();
        self.abbruch_schritt();
        self.gestelle_pruefen();
        self.karte_pruefen();
        for b in &mut self.bauten {
            b.ruhe += SCHRITT;
        }
        self.stuempfe.retain(|&i| {
            let Some(t) = self.land.baeume[i].gefaellt else { return false };
            // While it still topples the picture has to follow.
            let b = if t < 1. { &mut self.land.baeume[i] } else { self.land.baeume.still(i) };
            b.gefaellt = Some(t + SCHRITT);
            if b.arbeit <= 0. {
                b.arbeit = (b.arbeit - SCHRITT).max(crate::land::laengst());
            }
            true
        });
        let stunde = self.stunde();
        self.verkehr.erfasse(&self.leute);
        self.tore_schritt(SCHRITT);
        self.hauptweg_weiter();
        self.pforte_waehlen();
        let (buehne, baenke) = (self.buehne(), self.fischbaenke());
        let lager: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Art::Lager && b.fertig()).map(|b| b.tuer()).collect();
        let regen = self.regnet();
        let kommt_an = |m: &Mensch, z: Ort| lager.iter().any(|&t| crate::platz::nah(t, z, 0.01) && crate::platz::nah(t, m.ort, crate::platz::ANKUNFT));
        let mut bedacht = 0;
        crate::weg::gesucht(true);
        for i in 0..self.leute.len() {
            // Walkers on a known route, sleepers and simple waits stay in place in the vector.
            let m = &self.leute[i];
            let offen = !self.karte.frei(m.ort) && m.pfad.last().is_some_and(|&z| self.offen_dazwischen(m.ort, z));
            let wachweg = self.auf_wachweg(m).then_some(self.bruecken.as_slice());
            let m = &mut self.leute[i];
            if m.tot().is_none() && m.gegner.is_none() && m.hand.is_none() {
                let wartet = match m.plan.front() {
                    Some(t @ (Tun::Geh(z) | Tun::Renn(z))) if !m.pfad.is_empty() && !m.steckt() && !kommt_an(m, *z) && !matches!(m.rolle, Rolle::Raeuber(_)) => {
                        let rennt = matches!(t, Tun::Renn(_));
                        let (vor, rest) = self.leute.split_at_mut(i);
                        let (m, nach) = rest.split_first_mut().unwrap();
                        let weg = crate::platz::Weg {
                            land: &mut self.land,
                            karte: &self.karte,
                            verkehr: &self.verkehr,
                            tore: &self.ring.tore,
                            wachweg,
                            vor,
                            nach,
                            nass: self.nass,
                            schnee: self.winter.tief,
                            regen,
                            buehne,
                            baenke: &baenke,
                            offen,
                            nahe: ([0; crate::platz::UMSTEHENDE], 0),
                        };
                        m.seit += SCHRITT;
                        if Self::weitergehen(weg, m, rennt, SCHRITT, None, false) {
                            m.plan.pop_front();
                            m.umweg = None;
                            m.seit = 0.;
                        }
                        continue;
                    }
                    Some(Tun::Bis(h, bis)) => *h == m.haltung && !crate::leute::ausgeschlafen(stunde, *bis),
                    Some(Tun::Tu(h, bis, Wirkung::Nichts)) => *h == m.haltung && m.seit + SCHRITT < *bis,
                    // Work that has begun and only takes its time. The sawyer moves on with it.
                    Some(Tun::Tu(h, bis, w)) if *h == m.haltung && m.seit > 0. && m.seit + SCHRITT < *bis && !matches!(h, Haltung::Kaufen | Haltung::Saegen) => {
                        match w.dauert(m.arbeit) {
                            Some(bank) => {
                                if let Some(b) = bank.and_then(|id| self.bauten.iter_mut().find(|b| b.id == id)) {
                                    b.ruhe = 0.;
                                }
                                true
                            }
                            None => false,
                        }
                    }
                    _ => false,
                };
                if wartet {
                    m.seit += SCHRITT;
                    m.tempo = 0.;
                    continue;
                }
            }
            // Whoever has yet to look for a way waits a moment when many do.
            if m.rolle == Rolle::Dorf && m.tot().is_none() && m.gegner.is_none() && m.hand.is_none() && m.pfad.is_empty() && !self.land.raster.klein() {
                let will = matches!(m.plan.front(), None | Some(Tun::Geh(_) | Tun::Renn(_)));
                if will && crate::weg::gesucht(false) > GESUCHT {
                    m.tempo = 0.;
                    continue;
                }
            }
            // When the bell rings, the whole village thinks at once: a few with every step, the others a moment later.
            if m.plan.is_empty() && m.rolle == Rolle::Dorf && m.tot().is_none() && m.gegner.is_none() && m.hand.is_none() {
                if bedacht == BEDACHT {
                    m.seit += SCHRITT;
                    m.tempo = 0.;
                    continue;
                }
                bedacht += 1;
            }
            let mut m = std::mem::take(m);
            self.mensch_schritt(&mut m, SCHRITT);
            self.leute[i] = m;
        }
        self.zuege_ziehen(SCHRITT);
        self.kirche_schritt(SCHRITT);
        self.vieh_schritt();
        self.kampf_schritt(SCHRITT);
        self.tragen_schritt();
        self.requisiten_schritt(SCHRITT);
        self.handgriff_schritt();
        if self.takt % 4 == 0 {
            self.platz_machen();
        }
        if self.leute.iter().any(|m| m.fort) {
            self.weiter_bis_zum_wald();
        }
        if self.leute.iter().any(|m| m.fort) {
            for m in self.leute.iter().filter(|m| m.fort).cloned().collect::<Vec<_>>() {
                self.merke(&m.plan, -1);
                self.mit_leeren_haenden(&m);
                if m.waffe && m.rolle == Rolle::Dorf {
                    self.verbrauche(crate::Ware::Waffen, 1);
                }
                if let Some((w, n)) = m.traegt() {
                    self.verbrauche(w, n);
                    if matches!(m.rolle, Rolle::Raeuber(_)) {
                        let laut = !self.raeuber_rastet(&m);
                        self.gestohlen(m.id, m.ort, w, n, laut);
                    }
                }
            }
            let mut gegangen: Vec<u32> = self.dorf().filter(|m| m.fort && m.tot().is_none()).map(|m| m.haushalt).collect();
            let kinder: Vec<String> = self.dorf().filter(|m| m.fort && m.tot().is_none() && self.muhme.is_some()).map(|m| m.name.clone()).collect();
            self.geschichte.abgeholt.extend(kinder);
            self.leute.retain(|m| !m.fort);
            gegangen.dedup();
            gegangen.into_iter().for_each(|h| self.weggezogen(h));
            self.bitten_ohne();
            self.meister_ohne();
            // Nobody keeps after a man who has left the valley.
            let da: std::collections::HashSet<u32> = self.leute.iter().map(|m| m.id).collect();
            for b in &mut self.bauten {
                b.lehre = b.lehre.filter(|(id, _)| da.contains(id));
            }
            self.leute.iter_mut().filter(|m| m.ziel.is_some_and(|z| !da.contains(&z))).for_each(|m| m.ziel = None);
            let (leute, tag) = (&self.leute, self.tag());
            self.taten.retain(|t| if t.weg { t.tag + 4 > tag } else { leute.iter().any(|m| m.id == t.dieb) });
        }
        let jetzt = (self.tag(), self.stunde());
        // Once a second, once an hour, once a day.
        let takt = self.takt;
        self.ankunft_vorbereiten();
        self.markt_vorbereiten(takt);
        if takt % 10 == 0 {
            self.nass = self.himmel().nass(self.uhr());
            self.eis_sekunde(takt);
            self.winter_sekunde();
            self.verteile_arbeit();
            self.fertige_melden();
            self.ausliefern();
            self.vorfall_sekunde();
            self.regie_sekunde();
            self.vergehen_sekunde();
            self.vollzug_sekunde();
            self.szene_sekunde();
            self.requisiten_sekunde();
            self.fest_sekunde();
            self.gelaeut_sekunde();
            self.auszug_sekunde();
            self.maurer_sekunde();
            self.erlass_sekunde();
            self.steuer_sekunde();
            self.herren_sekunde();
            self.fuhre_sekunde();
            self.fehde_sekunde();
            self.rotten_sekunde();
            self.doerfer_sekunde();
            self.zuege_sekunde();
            self.mehl_im_freien();
            self.wehr_sekunde();
            self.stunde_sekunde();
            self.einleitung_sekunde();
            self.zelte_pruefen();
            self.vormerkungen_bauen();
            if takt % 50 == 0 {
                self.pflegen();
                self.anbauen();
            }
        }
        // Each household has one second on the village clock. Sampling it once a real second
        // misses some of them at night and visits others twice by day.
        if self.zeit.round() != sekunde {
            self.folgen();
        }
        if jetzt.1 as u32 != vorher.1 as u32 {
            self.stundenschlag(jetzt.1 as u32);
        }
        self.neben_die_bank();
    }
    fn stundenschlag(&mut self, h: u32) {
        // Paths and trees change slowly.
        self.gelaende_neu |= h % 4 == 0;
        match h {
            0 => {
                let mut z = self.zufall.clone();
                self.land.ein_tag(&mut z, &self.bauten);
                self.zufall = z;
                // What has sprouted where no tree may stand goes at once, not only when the save is loaded.
                self.stuempfe_weg();
                self.lager_lichten();
                self.verderben();
                self.felder_wachsen();
                self.weintag();
                self.brautag();
            }
            5 => {
                self.arbeitspforte();
                self.herrschaften_tag();
                for id in self.bauten.iter().filter(|b| b.art == crate::Art::Bauernhof).map(|b| b.id).collect::<Vec<_>>() {
                    self.tenne_suchen(id);
                }
            }
            11 | 17 => self.arbeitspforte(),
            // Before the ranks are judged at four.
            15 => {
                self.hauptweg_planen();
                self.bruecken_neu();
            }
            7 => self.ofen_kalt(),
            20..=23 => self.abendessen(h),
            _ => {}
        }
        // By daylight, so that one sees them come.
        self.zuzug(h);
        self.beistand_stunde(h);
        self.wuensche_stunde(h);
        self.vorrat_stunde(h);
        self.markt_stunde(h);
        self.termin_stunde(h);
        self.anlass_stunde(h);
        self.gefahr_stunde();
        self.wunden_heilen();
        if h == 6 {
            self.feierabend_miliz();
        }
        self.nacht_stunde(h);
        self.pegel_stunde();
        self.nachtleben_stunde(h);
        self.herren_stunde(h);
        self.vorhaben_stunde(h);
        self.kasse_stunde(h);
        self.erlass_stunde(h);
        self.steuer_stunde(h);
        self.leben_stunde(h);
        self.winter_stunde(h);
        self.winterlage_stunde(h);
        self.fehde_stunde(h);
        self.jahr_stunde(h);
        self.kirche_stunde(h);
        self.gasthaus_stunde(h);
        self.meister_stunde(h);
        self.vieh_stunde(h);
        self.nachspiel_stunde(h);
        self.vergehen_stunde(h);
    }
    fn fertige_melden(&mut self) {
        let mut weg = vec![];
        for b in &self.bauten {
            if b.abriss && b.fortschritt <= 0. && b.lager.summe() == 0 {
                weg.push(b.id);
            }
        }
        if !weg.is_empty() {
            self.bauten_fort(&weg);
        }
        self.strassen_fertig();
        let neu: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Vorposten && b.fertig()).map(|b| b.ort).collect();
        for o in neu {
            self.erwerben(self.land.gebiet(o));
        }
        self.einziehen();
    }
}

#[test]
fn dauerlauf_mit_dem_lehrling_endet_die_lehre() {
    let mut w = crate::Welt::neu(1);
    let id = w.dorf().find(|m| m.wer == crate::Wer::Kind).unwrap().id;
    w.bauten[0].lehre = Some((id, 1));
    w.leute.iter_mut().find(|m| m.id == id).unwrap().fort = true;
    w.schritt();
    assert!(w.wer(id).is_none());
    assert!(w.bauten[0].lehre.is_none());
}
