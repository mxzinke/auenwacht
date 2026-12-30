//! What work brings about, while it lasts and when it is done.
use super::{Fuhre, Haltung, LEERER_HAKEN, Mensch, Rolle, SPALTEN, TORHAELT, Tun, Wirkung, ZAUNHAELT, drehen, griffweite};
use crate::bauen::{Art::*, Bau, HOFMAUER};
use crate::welt::Stelle;
use crate::{Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;

impl Welt {
    /// Put down where the hands are, not under the own feet, and lying as it was carried.
    fn setzt_ab(&mut self, m: &Mensch, w: Ware, n: u16) {
        let ([rechts, vor], (s, c)) = (griffweite(w), m.blick.sin_cos());
        let vorn = [m.ort[0] + vor * s - rechts * c, m.ort[1] + vor * c + rechts * s];
        let neu = self.naechste;
        self.lege_dazu(if self.karte.frei(vorn) { vorn } else { m.ort }, w, n);
        if let Some(d) = self.dinge.last_mut().filter(|d| d.id > neu) {
            d.holz = if w == Stamm { m.holz() } else { 0 };
            // A heap of long timber lies across, a trunk with its own face along.
            d.dreh = m.blick - if matches!(w, Stamm | Bretter) && d.holz == 0 { FRAC_PI_2 } else { 0. };
        }
    }
    /// Work that grows with every second. True ends it early.
    pub(super) fn waehrend(&mut self, m: &mut Mensch, w: Wirkung, dt: f32) -> bool {
        match w {
            Wirkung::Gespann(id, crate::gespann::Schirr::Zurueck) => self.rueckwaerts(m, id, dt),
            Wirkung::Zurueck(z) => self.schiebt_zurueck(m, z, dt),
            Wirkung::Stube(id, k) => self.an_der_arbeit(m, id, k, dt),
            Wirkung::Gelaeut(_) => self.wartet_auf_die_stunde(m),
            Wirkung::Bauen(id) => {
                // One of the carpenters goes straight to the ladder while the others
                // finish the frame. Only start early if there is enough timber for the roof.
                if m.plan.len() == 1
                    && m.traegt().is_none()
                    && m.haltung != Haltung::Decken
                    && let Some(b) = self.bau(id).filter(|b| !b.abriss)
                    && let Some(d) = b.dach.as_ref().filter(|d| d.von < 1. && (0.25..d.bis).contains(&b.fortschritt))
                    && self.dachholz_unterwegs(b, d.bis)
                    && (d.offen(b.fortschritt)
                        || b.fortschritt < d.von && self.leute.iter().any(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == id))))
                    && self.dach_decken(b, &mut m.plan)
                {
                    return true;
                }
                // The way up and down the ladder is not lost: from the boards the work goes quicker.
                let oben = if m.haltung == Haltung::Decken && self.bau(id).is_some_and(|b| b.kirche.is_none()) { 1.4 } else { 1. };
                let dt = dt * oben * self.meister_treibt(id);
                use crate::bauen::UNTER_BAEUMEN;
                if self.bau(id).is_some_and(|b| b.fortschritt < UNTER_BAEUMEN && b.fortschritt + dt / b.muehe() >= UNTER_BAEUMEN && self.zu_roden(b).next().is_some()) {
                    return true;
                }
                let Some(b) = self.bau_mut(id) else { return true };
                if b.fortschritt >= 1. {
                    return true;
                }
                // The roof is the work of the one on the roof.
                if b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt)) {
                    // Prepare the fittings on the ground, leave the roof itself to the roofer.
                    return b.deckel() < 1.
                        || m.haltung != Haltung::Haemmern
                        || !self.leute.iter().any(|x| matches!(x.plan.front(), Some(Tun::Tu(_, _, Wirkung::Decken(i))) if *i == id));
                }
                let deckel = b.dach.as_ref().filter(|d| b.fortschritt < d.von).map_or(1., |d| d.von).min(b.baubar());
                let alt = b.fortschritt;
                b.fortschritt = (alt + dt / b.muehe()).min(deckel);
                let legt = alt < UNTER_BAEUMEN && b.fortschritt >= UNTER_BAEUMEN;
                // A square is dug level in a few goes, before the first stone lies.
                if (b.art.planiert() || b.art == Burg || b.am_hang || b.kirche.is_some() && b.stufe == 0) && alt < 0.13 && (alt * 40.) as u32 != (b.fortschritt * 40.) as u32 {
                    let teil = if b.fortschritt >= 0.125 { 1. } else { 0.35 };
                    if b.am_hang { self.ebne_hang(id, teil) } else { self.ebne(id, teil) }
                }
                if legt {
                    self.reisig_fort(id);
                }
                let Some(b) = self.bau_mut(id) else { return true };
                b.ruhe = 0.;
                // Now comes the fence. Older saves think it stands already.
                if b.fortschritt >= 1. && b.hof_steht == crate::bauen::ALLES {
                    b.hof_steht = 0;
                }
                let weg = b.verbauen();
                let voll = b.fortschritt >= deckel;
                let mauer = b.hofmauer() && alt <= HOFMAUER;
                // From here on its walls stand in the way.
                let steht = alt <= HOFMAUER && b.fortschritt > HOFMAUER;
                let (fertig, art, tuer) = (b.fortschritt >= 1., b.art, b.tuer());
                for (w, n) in weg.paare() {
                    self.verbrauche(w, n);
                }
                self.gelaende_neu |= steht;
                if fertig && art == Stadtkirche {
                    self.abschnitt_fertig(id);
                    return true;
                }
                if mauer || legt && art == Burg {
                    self.hof_geaendert();
                }
                if fertig && art.wehr() {
                    self.wehr_fertig(id);
                    self.meister_einsetzen(m, id, art);
                    self.stuempfe_weg();
                } else if fertig {
                    self.melde(crate::welt::Was::Fertig(art), tuer);
                    self.andere_haelfte(art);
                    self.anhaengen();
                    self.meister_einsetzen(m, id, art);
                    self.hof_geaendert();
                    self.stuempfe_weg();
                    if art == Burg {
                        self.burg_steht(id);
                    }
                    if art.burgteil() {
                        // The yard is cleared, its stones stand in the castle.
                        self.bauten_fort(&[id]);
                        self.bauten[0].stufe += 1;
                    }
                }
                voll
            }
            Wirkung::Schmuck(id) => self.schmueckt(m, id, dt),
            Wirkung::Treten(id) => self.treten(id, dt),
            Wirkung::Decken(id) => {
                let schnell = self.meister_treibt(id);
                let Some(b) = self.bau_mut(id) else { return true };
                let Some(d) = b.dach.as_ref().filter(|d| (d.von..d.bis).contains(&b.fortschritt)).cloned() else { return true };
                let deckel = b.deckel().min(d.bis);
                // First over the roof to the place, then the hammer.
                if m.seit * crate::bauen::KLETTERT > d.wege[d.stelle(b.fortschritt)] {
                    b.fortschritt = (b.fortschritt + 2.4 * schnell * dt / b.muehe()).min(deckel).max(b.fortschritt);
                }
                b.ruhe = 0.;
                let fertig = b.fortschritt >= deckel - 1e-4 || b.abriss;
                let weg = b.verbauen();
                let heim = (d.hoch + d.wege[d.stelle(b.fortschritt)]) / crate::bauen::KLETTERT;
                for (w, n) in weg.paare() {
                    self.verbrauche(w, n);
                }
                if let Some(Tun::Tu(Haltung::Absteigen, t, _)) = m.plan.get_mut(1) {
                    *t = heim;
                }
                fertig
            }
            Wirkung::Abtragen(id) => {
                // Taken back while the hammer was in the air: the house stays as it is.
                let Some(b) = self.bau_mut(id).filter(|b| b.abriss) else { return true };
                let (stand, alt) = (b.hofmauer(), b.fortschritt);
                b.fortschritt = (b.fortschritt - dt * 2.5 / b.muehe()).max(0.);
                let faellt = alt > HOFMAUER && b.fortschritt <= HOFMAUER;
                b.ruhe = 0.;
                let mauer = stand != b.hofmauer();
                let ganz: u16 = b.preis().summe();
                let neu = b.heraus((b.fortschritt * ganz as f32).ceil() as u16);
                let fertig = b.fortschritt <= 0.;
                for w in neu {
                    self.buch.rein[w as usize] += 1;
                }
                self.gelaende_neu |= faellt;
                if mauer {
                    self.hof_geaendert();
                }
                fertig
            }
            Wirkung::Festbau(id, k) => self.festbau(m, id, k, dt),
            Wirkung::Festheben(id, k, platz) => self.festheben(m, id, k, platz, dt),
            // Standing ready at it or carrying it does no harm.
            Wirkung::Leiter(id) => {
                self.leiter_stellen(m, id, dt);
                false
            }
            Wirkung::Ramme(_) if m.haltung != Haltung::Ramme => false,
            Wirkung::Reigen(id, k, nr) => self.reigen(m, id, k, nr, dt),
            // Nobody swings a trunk alone.
            Wirkung::Ramme(_) if m.seit > 1.2 && !self.leute.iter().any(|x| x.id != 0 && x.id != m.id && x.haltung == Haltung::Ramme) => true,
            Wirkung::Ramme(id) => self.beschaedigen(id, dt / (4. * TORHAELT[self.bau(id).or(self.fremder_bau(id).map(|b| b.1)).map_or(0, |b| b.steht_als().min(1)) as usize])),
            Wirkung::Grab(wer) => self.grab_graben(wer, dt),
            Wirkung::Zuschuetten(wer) => self.grab_zuschuetten(wer, dt),
            Wirkung::Hauen(id) => self.beschaedigen(id, dt / ZAUNHAELT),
            Wirkung::Flicken(id) => {
                let Some(b) = self.bau_mut(id) else { return true };
                b.ruhe = 0.;
                let w = b.wehr.as_mut().unwrap();
                w.schaden = (w.schaden - dt / 40.).max(0.);
                w.schaden <= 0.
            }
            Wirkung::Rezept(id) | Wirkung::Werkt(id) | Wirkung::Spalten(id) | Wirkung::Fang(id) | Wirkung::Brocken(id) | Wirkung::Feld(id) | Wirkung::Zapfen(id) => {
                if let Some(b) = self.bau_mut(id) {
                    b.ruhe = 0.;
                }
                if let (Some((u, _)), Some(b)) = (crate::werk::saegt(m), m.arbeit.and_then(|id| self.bau(id))) {
                    let [von, bis] = crate::werk::SCHNITT;
                    m.ort = b.welt([von + (bis - von) * u, 0.2]);
                }
                false
            }
            Wirkung::Pfeil(ziel) => {
                // The bow follows the one it is meant for.
                if let Some(z) = self.leute.iter().find(|x| x.id == ziel && x.tot().is_none()) {
                    let w = (z.ort[0] - m.ort[0]).atan2(z.ort[1] - m.ort[1]);
                    drehen(&mut m.blick, w, dt * 3.);
                }
                false
            }
            Wirkung::Baum(_) | Wirkung::Entasten(..) | Wirkung::Setzling(_) => {
                let mut fertig = false;
                if let Wirkung::Entasten(i, bis) = w {
                    // Somebody else was quicker, or the tree is gone.
                    let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.liegt()) else { return true };
                    b.arbeit = (b.arbeit - dt).max(0.01);
                    let offen = b.muehe() - b.abschnitte().nth(bis as usize).unwrap_or(0.);
                    // Timber cut to fit on the spot needs just one stroke at each cut.
                    if m.seit >= crate::land::HIEB - 0.75 && self.bauten.iter().any(|h| !h.fertig() && !h.abriss && h.baum_stoert(b)) {
                        b.arbeit = b.arbeit.min(offen.max(0.01));
                    }
                    fertig = b.arbeit <= offen + 0.02;
                }
                if let Some(b) = m.arbeit.and_then(|id| self.bau_mut(id)) {
                    b.ruhe = 0.;
                }
                fertig
            }
            _ => false,
        }
    }
    /// On a ladder or a roof.
    pub fn oben(m: &Mensch) -> bool {
        m.hoch > 0. || matches!(m.haltung, Haltung::Steigen | Haltung::Decken | Haltung::Absteigen)
    }
    /// The result of finished work. False if it came to nothing.
    pub(super) fn wirke(&mut self, m: &mut Mensch, w: Wirkung) -> bool {
        match w {
            Wirkung::Mittag => m.tagwerk.mittag = true,
            Wirkung::Abend => {
                m.tagwerk.abend = true;
                self.setzt_sich(m);
            }
            Wirkung::Pause => m.tagwerk.pause = true,
            Wirkung::Bahre(_)
            | Wirkung::Ducken(..)
            | Wirkung::Ausguck(_)
            | Wirkung::Gelaeut(_)
            | Wirkung::Nichts
            | Wirkung::Kapellenbesuch(_)
            | Wirkung::Werkt(_)
            | Wirkung::Bauen(_)
            | Wirkung::Treten(_)
            | Wirkung::Decken(_)
            | Wirkung::Abtragen(_)
            | Wirkung::Ramme(_)
            | Wirkung::Grab(_)
            | Wirkung::Zuschuetten(_)
            | Wirkung::Hauen(_)
            | Wirkung::Schmuck(_)
            | Wirkung::Zurueck(_) => {}
            Wirkung::Opfer(id) => self.opfer(id, m.id),
            Wirkung::Leiter(id) => {
                if let Rolle::Raeuber(b) = m.rolle
                    && let Some(b) = self.banden.iter_mut().find(|x| x.id == b)
                {
                    b.leiter = Some(id);
                }
            }
            Wirkung::Abzug => {
                if let Rolle::Raeuber(b) = m.rolle
                    && self.banden.iter().any(|x| x.id == b && !x.flieht)
                {
                    let k = self.banden.iter().position(|x| x.id == b).unwrap();
                    if self.banden[k].dieb {
                        self.hinterlassen(b);
                        self.banden[k].flieht = true;
                        self.melde(crate::welt::Was::Abgezogen(1), m.ort);
                    } else {
                        self.umkehren(k, crate::raub::Umkehr::Mauer, m.ort);
                    }
                }
            }
            Wirkung::Flicken(id) => self.geflickt(id),
            Wirkung::Zerlegen(id, ramme) => return self.zerlegt(id, ramme),
            Wirkung::Aufraeumen(id) => return self.abgebaut(id),
            Wirkung::Hof(id, auf) => self.hof_getan(id, auf),
            Wirkung::Fallen => {
                if let Some((w, n)) = m.hergeben() {
                    self.setzt_ab(m, w, n);
                }
            }
            Wirkung::Pfeil(ziel) => self.schiesse(m, ziel),
            Wirkung::Eimer(true) => m.eimer_nehmen(),
            Wirkung::Eimer(false) => m.eimer_abstellen(),
            Wirkung::Tat(id) => {
                // The poured bucket is still in his hands.
                (m.hand, m.gefasst) = (None, false);
                if !m.guss() {
                    m.eimer_abstellen();
                }
                self.tat(id, Some(m));
            }
            Wirkung::Uebergabe(id, _) => self.uebergabe(m, id),
            Wirkung::Stellen(id, k) => return self.stell_hin(m, id, k),
            Wirkung::Festlast(l) => m.festlast_nehmen(Some(l)),
            Wirkung::Festtanne(i) => return self.festtanne_auf(m, i),
            Wirkung::Festweg => {
                m.festlast_abgeben();
            }
            Wirkung::Hofwerk(id, g) => self.hofwerk(m, id, g),
            Wirkung::Stube(id, k) => self.stubenwerk(m, id, k),
            Wirkung::Waesche(id, auf) => self.waesche_wirkt(m, id, auf),
            Wirkung::Gespann(id, s) => self.schirrt(m, id, s),
            Wirkung::Festbau(..) | Wirkung::Festheben(..) | Wirkung::Reigen(..) => {}
            Wirkung::Festleiter(id, k, nr, hin) => return self.leiter_um(m, id, k, nr, hin),
            Wirkung::Zuenden(id) => self.entzuendet(id),
            Wirkung::Abbauen(id, k) => return self.bau_ab(m, id, k),
            Wirkung::Umarme(id) => self.umarme(m, id),
            Wirkung::Arme(id) => self.arme(m, id),
            Wirkung::Aus(id) => self.klein_aus(Some(m), id),
            Wirkung::Nass(id) => self.nass_gemacht(id),
            Wirkung::Alle(h, t) => self.alle_nahen(m, h, t),
            Wirkung::Requisit(nr, i, akt) => self.requisit_tut(m, nr, i, akt),
            Wirkung::Heile(id) => self.heile(id),
            Wirkung::Lohn(id) => self.lohn(id),
            Wirkung::Sold => self.auszahlen(m),
            Wirkung::Unterhalt => self.unterhalten(),
            Wirkung::Steuer(h) => self.einfordern(m.id, h),
            Wirkung::Marktkasse => self.marktkasse(m.id),
            Wirkung::Steuerbeutel => self.steuerbeutel(m.id, m.ort),
            Wirkung::Wiege(k) => self.wiege_steht(m, k),
            Wirkung::Fehde(a) => self.fehde_akt(m, a),
            Wirkung::Winter(id) => self.wintertat(id),
            Wirkung::Zahltisch => self.kasse.tisch = true,
            Wirkung::Zahltruhe(da) => {
                self.kasse.truhe = da;
                m.festlast_nehmen((!da).then_some(crate::festbau::Festlast::Truhe));
            }
            Wirkung::Gefangen(id) => {
                let (ich, w) = (m.ort, self.zufall.zwischen(-0.6, 0.6));
                if let Some(k) = self.leute.iter_mut().find(|k| {
                    k.id == id
                        && k.drin.is_none()
                        && k.hand.is_none()
                        && abstand(k.ort, ich) < 1.
                        && matches!(k.plan.front(), Some(Tun::Tu(Haltung::Spielen | Haltung::Stehen | Haltung::Staunen, _, Wirkung::Nichts)))
                }) {
                    let w = w + (k.ort[0] - ich[0]).atan2(k.ort[1] - ich[1]);
                    let ziel = [k.ort[0] + 4.5 * w.sin(), k.ort[1] + 4.5 * w.cos()];
                    k.plan.clear();
                    k.plan.push_back(Tun::Schau(ich));
                    k.plan.push_back(Tun::Tu(Haltung::Lachen, 0.9, Wirkung::Nichts));
                    if self.karte.frei(ziel) {
                        k.plan.push_back(Tun::Renn(ziel));
                    }
                    k.plan.push_back(Tun::Tu(Haltung::Spielen, 4., Wirkung::Nichts));
                }
            }
            Wirkung::AnHand(id) => {
                let Some(i) = self.leute.iter().position(|k| k.id == id && k.hand.is_none() && k.drin.is_none() && abstand(k.ort, m.ort) < 4.) else { return true };
                let mut k = std::mem::take(&mut self.leute[i]);
                self.verwerfen(&mut k);
                k.hand = Some(m.id);
                m.hand = Some(id);
                self.leute[i] = k;
            }
            Wirkung::Zusehen(id) => {
                if self.wer(id).is_some_and(|x| x.drin.is_none() && crate::zweck::sehenswert(x.haltung) && abstand(x.ort, m.ort) < 4.5) {
                    return true;
                }
                // The axe rests, so there is nothing to stay for.
                while matches!(m.plan.get(1), Some(Tun::Tu(_, _, Wirkung::Nichts))) {
                    m.plan.remove(1);
                }
                return false;
            }
            Wirkung::Anrede(id, zeit) => {
                let ort = m.ort;
                // Whoever plays a part in a story sticks to it.
                if self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)) || self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id)) {
                    return false;
                }
                let werktag = self.arbeitszeit();
                let Some(z) = self.leute.iter_mut().find(|x| x.id == id) else { return false };
                let frei = z.tot().is_none() && z.drin.is_none() && z.gegner.is_none() && z.hand.is_none() && z.pfad.is_empty() && z.traegt().is_none() && z.fuhre == Fuhre::Hand;
                let steht = matches!(z.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Staunen | Haltung::Strecken | Haltung::Zeigen)
                    && z.plan.iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_)));
                // Gone already: nobody talks to the air.
                if z.drin.is_some() || z.tot().is_some() || abstand(z.ort, ort) > 2.8 {
                    while matches!(m.plan.get(1), Some(Tun::Tu(Haltung::Reden | Haltung::Lachen | Haltung::Zeigen, _, Wirkung::Nichts))) {
                        m.plan.remove(1);
                    }
                    return false;
                }
                // In the middle of a gesture nobody spins round.
                if frei && steht && abstand(z.ort, ort) < 2.8 && !matches!(z.plan.front(), Some(Tun::Tu(Haltung::Strecken | Haltung::Zeigen, ..))) {
                    // At work one answers without staying longer than one would have.
                    let eigen: f32 = z.plan.iter().map(|t| if let Tun::Tu(_, d, _) = t { *d } else { 0. }).sum::<f32>() - z.seit - 2.4;
                    let rest = if werktag { eigen.min(zeit) } else { zeit - 1.5 };
                    if rest < 1.5 {
                        return false;
                    }
                    z.plan = [
                        Tun::Schau(ort),
                        Tun::Tu(Haltung::Stehen, 1.4, Wirkung::Nichts),
                        Tun::Tu(Haltung::Reden, rest, Wirkung::Nichts),
                        Tun::Tu(Haltung::Stehen, 1., Wirkung::Nichts),
                    ]
                    .into();
                    z.seit = 0.;
                }
            }
            Wirkung::Prost(id) => {
                let Some(i) = self.leute.iter().position(|x| x.id == id) else { return false };
                let z = &self.leute[i];
                let d = abstand(z.ort, m.ort);
                let frei = z.tot().is_none() && z.drin.is_none() && z.gegner.is_none() && z.pfad.is_empty() && z.plan.len() < 3 && !z.auf_bank();
                if !frei || !(0.7..1.8).contains(&d) || z.plan.iter().any(|t| !matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_))) {
                    return false;
                }
                // Face to face, at the length of two arms, in the same moment.
                let (rx, rz) = ((z.ort[0] - m.ort[0]) / d, (z.ort[1] - m.ort[1]) / d);
                let ort = [z.ort[0] - rx * 1.1, z.ort[1] - rz * 1.1];
                if !self.frei_fuer(m.id, ort) {
                    return false;
                }
                let (hin, her) = (rx.atan2(rz), (-rx).atan2(-rz));
                // The second try is good enough or not at all.
                let nochmal = matches!(m.plan.front(), Some(Tun::Tu(_, d, _)) if *d > 0.5);
                let schief = |a: f32, b: f32| (a - b).cos() < if nochmal { 0.8 } else { 0.95 };
                let (steht, z) = (schief(m.blick, hin), &mut self.leute[i]);
                if steht || schief(z.blick, her) || abstand(m.ort, ort) > if nochmal { 0.25 } else { 0.1 } {
                    if nochmal {
                        return false;
                    }
                    // First the last step and a look at each other.
                    z.plan = [Tun::Schau(ort), Tun::Tu(Haltung::Stehen, 4., Wirkung::Nichts)].into();
                    let blick = z.ort;
                    for t in [Tun::Tu(Haltung::Stehen, 0.6, Wirkung::Prost(id)), Tun::Schau(blick), Tun::Geh(ort)] {
                        m.plan.insert(1, t);
                    }
                    return true;
                }
                z.plan = VecDeque::from([Tun::Tu(Haltung::Anstossen, 2.65, Wirkung::Nichts), Tun::Tu(Haltung::Trinken, 7., Wirkung::Nichts)]);
                (z.haltung, z.seit) = (Haltung::Anstossen, 0.);
            }
            Wirkung::Nimm(Stelle::Bau(id), w, n) => {
                let Some(b) = self.bau_mut(id) else { return false };
                let n = b.lager.nimm(w, n);
                if n == 0 {
                    return false;
                }
                m.aufladen(w, n, if w == Stamm { b.oberster() } else { 0 });
                if m.haltung == Haltung::Kaufen {
                    self.geschichte.marktkauf += 1;
                }
                if matches!(m.rolle, Rolle::Raeuber(_)) {
                    self.merke_tat(m.id, id, w, n);
                }
            }
            Wirkung::Nimm(Stelle::Ding(id), w, n) => {
                let Some(i) = self.dinge.iter().position(|d| d.id == id && d.ware == w) else { return false };
                let n = n.min(self.dinge[i].menge);
                let holz = self.dinge[i].holz;
                self.dinge[i].menge -= n;
                if self.dinge[i].menge == 0 {
                    self.dinge.swap_remove(i);
                }
                m.aufladen(w, n, holz);
            }
            Wirkung::Gib(s, _, _) => {
                let Some((w, n)) = m.hergeben() else { return false };
                match s {
                    Stelle::Bau(id) if self.bau(id).is_some_and(|b| b.fertig() || b.fehlt(w) > 0) => {
                        if w == Bier && id == self.heim(m.haushalt) && self.bau(id).unwrap().art == Wohnhaus {
                            self.verbrauche(w, n);
                            self.ausschenken(m.haushalt);
                        } else {
                            let b = self.bau_mut(id).unwrap();
                            b.lager[w] += n;
                            if w == Stamm {
                                b.stapelt(m.holz());
                            }
                        }
                    }
                    _ => {
                        self.setzt_ab(m, w, n);
                        return false;
                    }
                }
            }
            Wirkung::Verkauf(id, _, _) => {
                let Some((w, n)) = m.traegt() else { return false };
                m.teil_hergeben(self.verkaufe(id, w, n));
            }
            Wirkung::Baum(i) => {
                if !self.land.baeume.get(i as usize).is_some_and(|b| self.fall_frei(b.ort, m.blick) || !self.faellbar(b.ort)) {
                    return false;
                }
                let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.gefaellt.is_none()) else { return false };
                (b.gefaellt, b.sturz) = (Some(0.), m.blick);
                b.arbeit = b.muehe();
                self.stuempfe.push(i as usize);
                self.gelaende_neu = true;
                // One stroke through a trunk takes less from the axe than splitting it.
                if let Some(b) = m.arbeit.and_then(|a| self.bau_mut(a)).filter(|b| b.art == Holzfaeller) {
                    b.nutze_ab(0.33);
                }
            }
            Wirkung::Entasten(i, _) => return self.entastet(i),
            Wirkung::Rezept(id) => {
                let Some((_, ein, aus)) = self.bau(id).and_then(|b| b.rezept()) else { return false };
                let b = self.bau_mut(id).unwrap();
                if ein.iter().any(|(w, n)| b.lager[*w] < *n) {
                    return false;
                }
                b.nutze_ab(1.);
                if b.art == Braukeller {
                    b.sude += 1;
                }
                for &(w, n) in ein {
                    b.lager[w] -= n;
                }
                for &(w, n) in ein {
                    self.verbrauche(w, n);
                }
                let &[(w, n)] = aus else { unreachable!() };
                if w == Bier {
                    self.gehopft = ein.iter().any(|x| x.0 == Hopfen);
                }
                self.ertrag(m, id, w, n);
            }
            Wirkung::Spalten(id) => {
                let Some(b) = self.bau_mut(id).filter(|b| b.lager[Stamm] > 0) else { return false };
                b.lager[Stamm] -= 1;
                b.nutze_ab(1.);
                self.verbrauche(Stamm, 1);
                self.ertrag(m, id, Brennholz, SPALTEN.1);
            }
            Wirkung::Fang(id) => {
                // Through the hole they bite when one waits long enough, in cold open water not always.
                let kalt = self.jahreszeit() == 3 && !self.bau(id).is_some_and(|b| b.loch.contains(&(self.tag() + 1)));
                let n = if kalt && self.zufall.zahl() < LEERER_HAKEN { 0 } else { 1 };
                if let Some(b) = self.bau_mut(id) {
                    b.nutze_ab(1. / crate::werk::KORBVOLL as f32);
                    if n > 0 {
                        self.in_den_korb(m, id);
                    }
                }
            }
            Wirkung::Korb(id, was) => self.korb(m, id, was),
            Wirkung::Eisloch(id, i) => {
                let tag = self.tag() + 1;
                if let Some(b) = self.bau_mut(id) {
                    b.loch[i as usize] = tag;
                }
            }
            Wirkung::Brocken(id) => {
                if self.bau(id).is_some_and(Bau::stapel_voll) {
                    return false;
                }
                let Some(was) = self.brocken(id) else { return false };
                let b = self.bau_mut(id).unwrap();
                b.nutze_ab(1.);
                self.ertrag(m, id, was, 1);
            }
            Wirkung::Setzling(ort) => {
                // Somebody staked out a house here while he was digging.
                if self.bauten.iter().any(|h| h.drin(ort, 3.)) {
                    return false;
                }
                if let Some(b) = m.arbeit.and_then(|a| self.bau_mut(a)).filter(|b| b.art == Foerster) {
                    b.nutze_ab(1.);
                }
                let jung = crate::Baum::setzling_fuer(ort);
                match self.land.baeume.iter().position(|b| b.gefaellt.is_some() && !b.liegt() && abstand(b.ort, ort) < b.daneben() + 0.1) {
                    Some(i) => self.land.baeume[i].beerben(jung),
                    None => self.land.baeume.push(jung),
                }
            }
            Wirkung::Reben(id, nr) => self.reben(m, id, nr),
            Wirkung::Trauben(id) => self.trauben(id),
            Wirkung::Keltern(id) => self.keltern(id),
            Wirkung::Feld(id) => self.feldarbeit(m, id),
            Wirkung::Schuerfen(a) => self.schuerfen(a),
            Wirkung::Marke(g, k) => self.marke_steht(g, k),
            Wirkung::Ruesten => {
                if matches!(m.traegt(), Some((Waffen, 1))) && m.rotte.is_some() && !m.waffe {
                    m.waffe = true;
                    m.hergeben();
                }
            }
            Wirkung::Beute(z) => self.beute_nehmen(m, z),
            Wirkung::Rein(id) => {
                m.drin = Some(id);
                m.buendel = false;
            }
            Wirkung::Abendbrot => self.abendbrot(m),
            Wirkung::Zeche => self.bezahlen(m),
            Wirkung::Standgeld(id) => self.standgeld_zahlen(id, m.ort),
            Wirkung::Meister(was) => self.meister_wirkt(m, was),
            Wirkung::Vieh(was) => self.vieh_wirkt(m, was),
            Wirkung::Abladen => self.fuhre_abladen(m),
            Wirkung::Karre(f) => m.fuhre = f,
            Wirkung::Fort => m.fort = true,
            Wirkung::Stoss(z) => self.stoss(m, z),
            Wirkung::Verschnaufen => {
                m.verschnaufen(crate::gefecht::ATEMPAUSE);
                m.loest = 0.;
            }
            Wirkung::Beiseite => self.beiseite(m),
            Wirkung::Truhe => self.truhe_auf(m),
            Wirkung::Schultern => self.schultern(m),
            Wirkung::Brand(id) => self.angezuendet(m, id),
            Wirkung::Loeschen(id) => self.geloescht(id),
            Wirkung::Ausbessern(id, legt) => return self.ausgebessert(m, id, legt),
            Wirkung::Beule(d) => self.beule(m, d),
            Wirkung::Beutel(id) => self.beutel_auf(id, m.ort),
            Wirkung::Uebung => {
                self.ausgebildet(m.id);
                m.geuebt = (m.geuebt + 1).min(crate::truppe::GEUEBT);
                m.uebung = self.tag() + 1;
            }
            Wirkung::Zapfen(id) => {
                if self.schankpause() {
                    return false;
                }
                if let Some(b) = self.bau_mut(id).filter(|b| b.lager[Bier] > 0) {
                    b.lager[Bier] -= 1;
                    self.verbrauche(Bier, 1);
                    self.ausschenken(m.haushalt);
                }
            }
        }
        true
    }
}
