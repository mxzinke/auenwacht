//! One picture after the other: wishes, rules, camera, valley, people, panels, in this order.
use crate::*;

/// The hours at which the title may stay as it is.
const TITELTAG: std::ops::Range<f32> = 8.5..17.6;
/// The time of day this picture shows, between the last step of the rules and the one before, as the people walk.
fn zwischen(welt: &Welt, rest: f32) -> f64 {
    welt.steht.unwrap_or(welt.zeit + ((rest.clamp(-1., 1.) - 1.) * SCHRITT) as f64 * welt.uhrgang())
}

impl Spiel {
    pub(crate) fn naechstes_bild(&mut self, dt: f64) {
        if self.feierabend {
            return;
        }
        #[cfg(werkzeug)]
        self.live_weiter();
        profil::bild();
        einstellungen_sichern(false);
        profil::ladebild(|| self.laderuhe());
        let ganz = profil::teil("Eigenes");
        let start = (self.bilder.is_some() || self.messung.is_some()).then(std::time::Instant::now);
        let dt = (dt as f32).min(0.1);
        self.fundbuero.heim(&mut self.teile);
        self.halte_vollbild(dt);
        self.halte_maus();
        if let Some(mut f) = self.base().get_window() {
            let g = f.get_size();
            let k = (g.x as f32 / 1440.).min(g.y as f32 / 900.).clamp(0.7, 4.);
            if (f.get_content_scale_factor() - k).abs() > 0.005 {
                f.set_content_scale_factor(k);
                self.feinheit();
            }
            // Carried to another screen, or made smaller: now and then is soon enough.
            if self.bildzahl.is_multiple_of(30) {
                let je_zoll = DisplayServer::singleton().screen_get_dpi_ex().screen(f.get_current_screen()).done();
                if crate::tafel::vermiss(g, je_zoll) {
                    self.auf_dem_tisch(|t| t.neu_schreiben());
                }
            }
        }
        let g = self.base().get_viewport().map_or(Vector2::new(1440., 900.), |v| v.get_visible_rect().size);
        let titel = self.blatt == Some(Blatt::Titel) && self.vorhang.as_ref().is_none_or(|v| v.titel);
        if let Some(a) = &mut self.auftritt {
            if a.verabschiedet() {
                if a.geht(g, dt) {
                    self.mach_feierabend();
                    self.base().get_tree().quit();
                }
                return;
            }
            if self.dunkel.as_ref().is_none_or(|d| d.hebt()) {
                a.redselig = self.vogt;
                a.luft = self.teile.as_ref().filter(|_| self.vorhang.is_none()).map_or(auftritt::MORGENLUFT, |t| {
                    let w = t.natur.wetter();
                    auftritt::Luft { tag: t.natur.tag() * (1. - 0.4 * w.regen), wind: w.wind[0].hypot(w.wind[1]), nass: w.nass, schnee: w.schnee }
                });
                a.weiter(g, titel, dt);
            }
        }
        self.im_dunkeln(g, dt);
        if self.unterwegs(dt) {
            return;
        }
        if self.verdeckt() && self.umzug.is_none() && self.beiwagen.is_none() {
            return self.nur_menue(dt);
        }
        // The glibc arenas fill up again as seasons change. Give unused pages back in the
        // background every few minutes, without waiting for the next village to load.
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        if (self.uhr / 180.) as u32 != ((self.uhr + dt) / 180.) as u32 {
            formen::platz_zurueck();
        }
        self.uhr += dt;
        let zu = self.hinter_vorhang() && self.vorhang.as_ref().is_some_and(|v| !v.titel);
        let anfang = std::time::Instant::now();
        heil::teil("Wünsche", || self.wuensche());
        self.tafel_ms = anfang.elapsed().as_secs_f32() * 1000.;
        let titel = self.blatt == Some(Blatt::Titel) || self.blatt.is_some_and(Blatt::vorn) && self.tempo < 0.;
        let steht = self.blatt.is_some_and(|b| matches!(b, Blatt::Menue | Blatt::Ende | Blatt::Jahr | Blatt::Hausbuch | Blatt::Urkunde) || b.vorn()) && !titel;
        let tempo = if titel {
            1.
        } else if steht || zu {
            0.
        } else {
            self.tempo.max(0.).min(if self.moment > 0. { 0.5 } else { 9. })
        };
        self.moment = (self.moment - dt).max(0.);
        // Where nothing moves the machine may rest; the first touch of the mouse wakes it.
        self.still += dt;
        self.kette = self.kette.map(|(w, noch)| (w, noch - dt)).filter(|k| k.1 > 0.);
        let da = self.base().get_window().is_none_or(|w| w.has_focus());
        let da = self.spur.as_ref().map_or(da, |s| s.rast < 2);
        let hoechstens = if self.spur.as_ref().is_some_and(|s| s.rast == 0) || self.bilder.is_some() || self.messung.is_some() {
            0
        } else if tempo == 0. && self.still > 30. {
            // Whoever has not touched the mouse for so long is not at the table.
            12
        } else if !da || tempo == 0. && self.still > 1.5 {
            20
        } else if spart() {
            // With the chip working out every other one it is sixty to see and still thirty to paint. A screen of sixty needs no brake for that.
            if !zwischenbilder() {
                30
            } else if DisplayServer::singleton().screen_get_refresh_rate() > 75. {
                60
            } else {
                0
            }
        } else {
            0
        };
        if hoechstens != self.hoechstens {
            self.hoechstens = hoechstens;
            Engine::singleton().set_max_fps(hoechstens);
        }
        // Not while it rests, is measured or filmed, and not behind the curtain: there every picture is one of its own.
        let gezaehlt = self.bilder.is_some() || self.messung.is_some() || self.vermesser.is_some();
        let gerechnet = matches!(hoechstens, 0 | 60) && !gezaehlt && self.dunkel.is_none() && !self.hinter_vorhang() && zwischenbilder();
        if gerechnet != self.zwischen
            && let Some(v) = self.base().get_viewport()
        {
            self.zwischen = gerechnet;
            landschaft::vorab::zwischenbilder(&v, gerechnet);
        }
        // Should this picture break off, the parts find their way back by themselves.
        let Some(mut leihe) = self.leihe() else { return };
        let t = &mut *leihe;
        heil::stolpere("Bild");
        if let Some(b) = &mut self.beobachter {
            b.messen(&self.welt, &t.leute, dt * tempo);
        }
        if self.tagt {
            // Whoever leaves by night sees the morning come in two or three breaths. The village itself lies on the shelf already.
            let h = self.welt.stunde();
            self.tagt = titel && !TITELTAG.contains(&h);
            if self.tagt {
                let noch = (TITELTAG.start - h).rem_euclid(24.);
                self.welt.zeit += (dt * (noch * 1.6).clamp(0.6, 6.)) as f64 * regeln::TAG as f64 / 24.;
                self.leute_zeit = self.welt.zeit;
            }
        }
        // Behind the title sun, weather and calendar stand still for as long as somebody looks, and everybody goes on with his work.
        let steht = titel && self.sanft && !self.tagt && self.vermesser.is_none() && self.partie != ablage::Partie::Eigene;
        if steht != self.welt.steht.is_some() {
            self.welt.steht = steht.then_some(self.welt.zeit);
        }
        self.rest += dt * tempo / SCHRITT;
        let mut n = 0;
        // Whoever is being read to waits with the end of the story.
        self.welt.baut = self.modus.baut();
        self.welt.eile = tempo;
        self.welt.liest = if let Wahl::Mensch(id) = self.wahl { Some(id) } else { None };
        // Where he looks the other villages are full of people.
        let blick = t.kamera.ist;
        self.welt.herrschaften.schaut = (blick.weit < 150.).then_some([blick.x, blick.z]);
        // The step that ran beside the last picture counts even if that picture was a little shorter than expected.
        let mut voraus = self.welt.voraus();
        while (self.rest >= 1. || voraus) && self.vermesser.is_none() {
            self.rest -= 1.;
            n += 1;
            // At four times the speed a slow picture owes four steps and what was left over.
            if n <= 5 {
                if !std::mem::take(&mut voraus) {
                    self.welt.weiter();
                }
                heil::teil("Leute Schritt", || {
                    t.leute.schritt(&self.welt, &t.haeuser);
                    t.requisiten.schritt(&self.welt);
                });
                self.leute_zeit = self.welt.zeit;
            }
        }
        // Half a step is no village to go on with. It stands still, and the words come again for whoever lets the time run.
        if self.welt.zerbrochen() {
            self.rest = 0.;
            if tempo > 0. && self.partie != ablage::Partie::Schaustadt && self.uhr - self.bruch_gesagt > 20. {
                self.bruch_gesagt = self.uhr;
                t.tafel.rufe("Mir ist der Faden gerissen, die Zeit steht still. Ladet bitte einen Spielstand.", self.maus);
            }
        }
        // The clock was put forward by hand: the figures follow at once.
        if (self.welt.zeit - self.leute_zeit).abs() > 0.05 {
            self.leute_zeit = self.welt.zeit;
            t.leute.nachholen(&self.welt, &t.haeuser);
            t.requisiten.schritt(&self.welt);
        }
        heil::teil("Kamera", || {
            self.fuehre_kamera(t, titel, dt);
        });
        // While time stands still and nobody stirs, only wind, water and the sheets move. Everybody else is looked after now and then.
        let lage = t.kamera.knoten.get_global_transform();
        let vorher = std::mem::replace(&mut self.stand, lage);
        let gleich = vorher == lage;
        // No flight is that fast: the eye was put somewhere else.
        if self.zwischen
            && vorher.origin.distance_to(lage.origin) > t.kamera.ist.weit * 0.3
            && let Some(v) = self.base().get_viewport()
        {
            landschaft::vorab::schnitt(&v);
        }
        let ruht = hoechstens > 0 && tempo == 0. && self.still > 1.5 && gleich && !self.bildzahl.is_multiple_of(5) && self.vermesser.is_none() && t.ruht();
        if ruht {
            t.leute.schlaege.clear();
        }
        heil::teil("Landschaft Flächen", || {
            self.flaechen(t);
            t.schau.zeige(&self.welt, self.bodenschau, self.modus == Modus::Bau(Art::Weinberg), dt);
        });
        heil::teil("Landschaft", || {
            t.natur.blickweite = t.kamera.ist.weit;
            t.natur.zeige(&self.welt, zwischen(&self.welt, self.rest), &t.kamera.knoten, dt * tempo.max(0.25));
        });
        let abend = abend(&self.welt);
        heil::regt(ruht, "Häuser", || {
            t.haeuser.rammstoss = self.welt.ramme().filter(|r| r.1 > 1).map(|r| (r.0, wehr::seit_stoss(t.leute.rammtakt)));
            t.haeuser.wind = Vector2::from_array(t.natur.wetter().wind).length();
            t.haeuser.auge = t.kamera.knoten.get_global_position();
            t.haeuser.zeige(&self.welt, abend, tempo, dt);
            t.haeuser.burgturm(&self.welt);
            t.haeuser.muehlen(&self.welt, &t.natur, dt * tempo);
            if let Some(orte) = t.haeuser.hochbauten(&self.welt) {
                t.natur.hochbauten(orte);
            }
        });
        self.bildzahl = self.bildzahl.wrapping_add(1);
        zeichenfaden::anlauf(self.zeichenfaden);
        if self.bildzahl == 5 {
            let _p = profil::lade("Speicher holen");
            formen::speicher_holen();
            formen::platz_zurueck();
        }
        #[allow(unused_mut)]
        let mut feld = blickfeld::Blickfeld::neu(&t.kamera.knoten, t.natur.sonne(), self.bildzahl, dt);
        #[cfg(werkzeug)]
        self.live.iter().for_each(|l| feld.alle = l.sucht_alle());
        heil::regt(ruht, "Leute", || {
            let mut uhr = profil::strecke();
            t.leute.regen = t.natur.wetter().regen;
            t.leute.schnee = (t.natur.fallend() - t.leute.regen).max(0.);
            t.leute.nass = t.leute.regen > 0.3;
            t.leute.schneedecke = t.natur.wetter().schnee > 0.3;
            t.leute.staemme.clear();
            for m in &self.welt.leute {
                if let Some(regeln::leute::Tun::Tu(regeln::Haltung::Faellen, _, regeln::leute::Wirkung::Baum(i))) = m.plan.front()
                    && m.haltung == regeln::Haltung::Faellen
                    && let Some(b) = self.welt.land.baeume.get(*i as usize)
                {
                    t.leute.staemme.insert(m.id, t.natur.stamm(&self.welt.land, b, leute::HIEBHOCH));
                }
            }
            t.leute.zeige(&self.welt, &t.haeuser, self.rest.clamp(0., 1.), abend, tempo, dt, t.wirkung.blut, &feld);
            let junge = t.leute.setzlinge(&self.welt, dt * tempo);
            t.natur.setzlinge(&self.welt, t.kamera.knoten.get_global_position(), &junge);
            uhr.bis("Leute vor Geräte");
            t.geraetschaft.zeige(&self.welt, &t.haeuser, &mut t.leute);
            uhr.bis("Leute vor Gewerke");
            t.gewerke.zeige(&self.welt, &t.haeuser, &mut t.leute, t.kamera.knoten.get_position(), abend, tempo, dt);
            uhr.bis("Leute vor Brunnen");
            t.brunnen.zeige(&self.welt, &t.haeuser, &mut t.leute, dt * tempo);
            uhr.bis("Leute vor Gruben");
            t.gruben.zeige(&self.welt, &t.haeuser, &t.leute, t.kamera.knoten.get_position(), dt * tempo);
            uhr.bis("Leute vor Türen");
            t.haeuser.tueren(&t.leute.tueren(&self.welt, &t.haeuser), dt * tempo);
            t.leute.schauen(&self.welt, t.kamera.knoten.get_position(), dt * tempo);
            let (wahl, rotten) = (self.wahl, &self.fuehrung.wahl);
            uhr.bis("Leute vor Umriss");
            t.leute.umreisse(&self.welt, &t.haeuser, &t.natur, t.kamera.knoten.get_position(), |m| wahl == Wahl::Mensch(m.id) || m.rotte.is_some_and(|r| rotten.contains(&r)));
        });
        heil::regt(ruht, "Tiere", || {
            t.tiere.zeige(&self.welt, &t.haeuser, &feld, tempo, dt, &mut t.leute);
        });
        heil::regt(ruht, "Requisiten", || {
            t.requisiten.zeige(&self.welt, &t.haeuser, &mut t.leute, &mut t.tiere, &feld, self.rest.clamp(0., 1.), abend, tempo, dt);
        });
        heil::regt(ruht, "Wirkung", || {
            self.schlaege(t, n, tempo, dt);
        });
        heil::teil("Gewitter", || {
            if t.gewitter.zeige(self.welt.himmel(), t.natur.wetterzeit(&self.welt), &mut t.kamera, tempo, dt) {
                let b = t.kamera.ist;
                t.leute.schlaege.push(leute::Schlag { was: "hund", ort: Vector3::new(b.x + 9., self.welt.land.y([b.x + 9., b.z]) + 0.5, b.z - 6.), blick: 0. });
            }
            t.natur.blitz(t.gewitter.schein.0, t.gewitter.schein.1);
        });
        heil::regt(ruht, "Aufbau", || {
            let bande = t.truppe.feuer(&self.welt);
            t.leute.lagern(&self.welt, bande, t.kamera.knoten.get_position());
            t.lager.zeige(&self.welt, &mut t.haeuser, &t.leute, abend, dt * tempo);
            (t.aufbau.lager, t.aufbau.lagerglut) = t.lager.stuecke(abend);
            t.aufbau.zeige(&self.welt, &t.haeuser, bande, abend, &t.natur.wetter(), tempo, dt);
            for ort in t.braende.zeige(&self.welt, &mut t.haeuser, dt * tempo) {
                t.leute.schlaege.push(leute::Schlag { was: "loescht", ort, blick: 0. });
            }
            t.fest.zeige(&self.welt);
            t.fest.schmuecke(&self.welt, &t.haeuser.stoffe, &t.aufbau, &t.leute, &t.natur, dt * tempo);
            if let Some(ort) = t.winter.zeige(&self.welt, self.rest.max(0.) * SCHRITT, (t.natur.wetter(), t.natur.fallend()), dt * tempo) {
                t.leute.schlaege.push(leute::Schlag { was: "gaense", ort, blick: 0. });
            }
            t.belagerung.zeige(&self.welt, &t.haeuser, t.leute.traeger(), t.leute.stellt(), t.leute.ramme(), t.leute.rammtakt, dt * tempo);
            t.truppe.zeige(&self.welt, &t.leute, t.kamera.knoten.get_position(), abend, dt * tempo);
            let befiehlt = self.welt.gefecht() || matches!(self.modus, Modus::Wache | Modus::Posten(_));
            let wahl = self.wahl;
            t.truppe.faehnchen(&self.welt, |m| befiehlt || wahl == Wahl::Mensch(m.id) || m.arbeit.is_some_and(|b| wahl == Wahl::Bau(b)), dt);
        });
        heil::teil("Höfe", || {
            t.eisloecher.zeige(&self.welt);
            t.boote.zeige(&self.welt, &t.haeuser, t.kamera.knoten.get_position(), &mut t.natur, dt * tempo.min(1.));
            t.hoefe.zeige(&self.welt, &mut t.haeuser, &t.tiere, &t.leute, t.natur.obst(), abend, tempo, dt);
            t.haeuser.schein.zeige();
            t.wirkung.spuren(&self.welt, &t.haeuser, &mut t.leute, &mut t.tiere, &t.hoefe, t.natur.wetter(), t.natur.fallend(), if ruht { 0. } else { dt * tempo });
            t.lampen.zeige(t.kamera.knoten.get_position(), t.natur.wetter().wind, dt * tempo.min(1.));
        });
        heil::teil("Rotten", || {
            self.heer_pflegen(t, dt);
        });
        heil::teil("Zeichen", || {
            self.zeichne(t);
        });
        if matches!(self.wahl, Wahl::Zelt(id) if !self.welt.zelte().iter().any(|z| z.haushalt == id)) {
            self.wahl = Wahl::Nichts;
        }
        // A panel at the left and the open row would lie on top of each other.
        if self.modus == Modus::Schau && matches!(self.wahl, Wahl::Bau(_) | Wahl::Zelt(_) | Wahl::Mensch(_) | Wahl::Ader(_) | Wahl::Gebiet(_)) {
            self.gruppe = None;
        }
        self.rueckweg_gilt(t);
        let stand = self.stand2(Some(t));
        heil::teil("Tafel", || {
            let anfang = std::time::Instant::now();
            t.tafel.maus = self.maus;
            t.tafel.zeige(&self.welt, stand, &self.gemessen, dt);
            self.tafel_ms += anfang.elapsed().as_secs_f32() * 1000.;
            t.tafel.blick(t.kamera.ist);
            t.tafel.streiter(&self.welt);
            let wo = match self.wahl {
                Wahl::Platz(o) => Some(t.kamera.knoten.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1]))),
                _ => None,
            };
            self.vorschlag_noch(t, wo);
            t.tafel.platzmenue(&self.welt, self.wahl, wo);
        });
        heil::regt(ruht, "Schweben", || {
            self.schweben(t);
        });
        heil::teil("Mahnen", || {
            self.mahnen(t, dt);
        });
        heil::teil("Zeigen", || {
            self.zeigen(t);
        });
        heil::teil("Ton", || {
            if self.bilder.is_none() {
                let w = t.natur.wetter();
                t.ton.zeige(&self.welt, &t.haeuser, (w, t.natur.brise([t.kamera.ist.x, t.kamera.ist.z])), &t.kamera, &t.leute.schlaege, tempo, dt);
            }
        });
        let p = profil::teil("Sichern");
        self.teile = leihe.zurueck();
        self.umblaettern(titel);
        drop(p);
        drop(ganz);
        if self.zaehle(start) {
            return;
        }
        self.begleiten(dt * tempo);
        // A trace counts the pictures somebody sees.
        if !self.hinter_vorhang() {
            self.spielen(dt);
        }
        // Is the next step due with the next picture? Then it runs while this one is drawn.
        if self.rest + dt * tempo / SCHRITT >= 1. && tempo > 0. && self.vermesser.is_none() && self.bilder.is_none() {
            self.welt.voran();
        }
        profil::weiter();
    }
    /// Leads the eye and says what lies under the mouse.
    fn fuehre_kamera(&mut self, t: &mut Teile, titel: bool, dt: f32) {
        self.neuigkeiten(t);
        if titel {
            if self.partie == ablage::Partie::Schaustadt {
                // Before the finest view the eye only sways a little.
                let u = (self.uhr - self.titel_seit) * 0.06;
                t.kamera.soll =
                    kamera::Blick { x: TITELBLICK.x + 4. * u.sin(), dreh: TITELBLICK.dreh + 0.10 * u.sin(), weit: TITELBLICK.weit - 5. * (u * 0.7).sin().powi(2), ..TITELBLICK };
            } else {
                t.kamera.soll.dreh += dt * 0.025;
                t.kamera.soll.weit = 42.;
            }
        }
        if let Some(f) = &mut self.fahrt {
            t.kamera.soll = f.weiter(dt);
            t.kamera.ist = t.kamera.soll;
            if f.um >= 1. {
                self.fahrt = None;
            }
        }
        // Behind a closed door there is nothing to see: the picture waits before it until they come out.
        if self.fahrt.is_some() || self.modus != Modus::Schau || !matches!((self.wahl, t.kamera.bei), (Wahl::Mensch(a), Some(b)) if a == b) {
            t.kamera.bei = None;
        } else if let Some(m) = t.kamera.bei.and_then(|id| self.welt.wer(id)).filter(|m| m.drin.is_none()) {
            t.kamera.geh_mit(t.leute.ort(m.id).map_or(m.ort, |p| [p.x, p.z]));
        }
        if let Some((id, da)) = &mut self.begleitet {
            if let Some(p) = t.leute.ort(*id) {
                let p = Vector2::new(p.x, p.z);
                let o = da.map_or(p, |d| d.lerp(p, 1. - (-3. * dt).exp()));
                *da = Some(o);
                t.kamera.springe(o.x, o.y);
                (t.kamera.ist.x, t.kamera.ist.z) = (o.x, o.y);
            }
        }
        if let Some(s) = self.spur.as_ref().filter(|s| s.film) {
            let bild = formen::lade::<Texture2D>(&format!("res://tafel/zeiger/{}_64.png", if self.zeiger.is_empty() { "hand" } else { self.zeiger }));
            // A new village builds its sheets anew, and the hand goes with the old ones.
            if !self.filmzeiger.as_ref().is_some_and(|z| z.is_instance_valid()) {
                let mut schicht = CanvasLayer::new_alloc();
                schicht.set_layer(100);
                let mut z = Sprite2D::new_alloc();
                z.set_centered(false);
                z.set_scale(Vector2::splat(0.62));
                schicht.add_child(&z);
                t.tafel.wurzel.add_child(&schicht);
                self.filmzeiger = Some(z);
            }
            if let Some(z) = &mut self.filmzeiger {
                z.set_position(s.maus);
                if let Some(b) = bild {
                    z.set_texture(&b);
                }
            }
        }
        let frei = self.bilder.is_none() && !titel && self.blatt.is_none();
        let maus = frei.then_some(self.maus);
        t.kamera.zeige(
            &self.welt,
            dt,
            maus.filter(|_| self.base().get_window().is_some_and(|w| w.has_focus())),
            |p| t.haeuser.dach(&self.welt, p),
            |p| t.haeuser.hindernis(&self.welt, p),
        );
        self.unter = t.kamera.boden(&self.welt, self.maus);
    }
    /// Everything that hits something in these `n` steps of the rules: trees, arrows, the ram.
    fn schlaege(&mut self, t: &mut Teile, n: i32, tempo: f32, dt: f32) {
        // A tree that has just hit the ground.
        for b in self.welt.land.baeume.iter().filter(|b| b.gefaellt.is_some_and(|g| (1.9..1.9 + SCHRITT * n as f32).contains(&g))) {
            t.leute.schlaege.push(leute::Schlag { was: "baum", ort: Vector3::new(b.ort[0], self.welt.land.y(b.ort), b.ort[1]), blick: b.sturz });
        }
        for m in self.welt.leute.iter().filter(|m| m.tot.is_some_and(|x| (1.2..1.2 + SCHRITT * n as f32).contains(&x)) && m.leben <= 0.) {
            // Under the chest: one falls on his back, and not always where the rules have him.
            let (r, w) = (-1.05, t.leute.blick(m.id).unwrap_or(m.blick));
            let o = t.leute.ort(m.id).map_or(m.ort, |p| [p.x, p.z]);
            t.wirkung.klecks([o[0] + r * w.sin(), o[1] + r * w.cos()], 1.3, &self.welt);
        }
        // Arrows go into the turf, into the water or into somebody.
        for p in self.welt.pfeile.iter().filter(|p| (p.flug..p.flug + SCHRITT * n as f32).contains(&p.seit)) {
            let blick = (p.nach[0] - p.von[0]).atan2(p.nach[1] - p.von[1]);
            let (y, nass) = crate::pfeile::grund(&self.welt, p.nach);
            let (was, ort) = match p.sitzt {
                true => ("pfeil", t.leute.ort(p.ziel)),
                false => (if nass { "wasser" } else { "boden" }, Some(Vector3::new(p.nach[0], y, p.nach[1]))),
            };
            t.leute.schlaege.extend(ort.map(|ort| leute::Schlag { was, ort, blick }));
        }
        let rammt = self.welt.ramme().filter(|r| r.1 > 1 && wehr::seit_stoss(t.leute.rammtakt) < dt * tempo && t.leute.rammtakt > 0.);
        if let Some((ort, blick)) = rammt.and_then(|r| wehr::trefferstelle(&self.welt, r.0)) {
            t.leute.schlaege.push(leute::Schlag { was: "torstoss", ort, blick });
        }
        t.leute.schlaege.append(&mut t.haeuser.torlaute);
        // The gate that was rammed a moment ago gives way.
        if let Some((ort, blick)) = self.gerammt.filter(|id| self.welt.tor(*id).is_some_and(|b| !b.haelt())).and_then(|id| wehr::trefferstelle(&self.welt, id)) {
            t.leute.schlaege.push(leute::Schlag { was: "torbruch", ort, blick });
        }
        self.gerammt = self.welt.ramme().filter(|r| r.1 > 0 && self.welt.tor(r.0).is_some_and(|b| b.haelt())).map(|r| r.0);
        for s in &t.leute.schlaege {
            let kraft = match s.was {
                "torbruch" => 2.,
                "torstoss" => 1.,
                "baum" => 0.7,
                "sturz" => 0.12,
                _ => continue,
            };
            t.kamera.trifft(s.ort, kraft);
        }
        t.leute.gaenger(t.kamera.knoten.get_position());
        t.wirkung.umfeld(&self.welt, &t.leute, &t.tiere, &t.haeuser, &t.aufbau, &t.kamera.knoten, t.natur.wetter(), dt * tempo);
        t.wirkung.guesse.feuer.clear();
        t.wirkung.guesse.feuer.extend(t.braende.orte());
        t.wirkung.zeige(&self.welt, &t.leute, self.rest.clamp(0., 1.), tempo, dt);
    }
    /// The last page, the page of the year, and the save of every morning.
    fn umblaettern(&mut self, titel: bool) {
        if !titel && !self.vorbei && ablage::ausgestorben(&self.welt) {
            self.vorbei = true;
            (self.blatt, self.wahl, self.modus) = (Some(Blatt::Ende), Wahl::Nichts, Modus::Schau);
            self.klick("bell");
        }
        // He waits with the book until nobody holds a tool and nobody blows a horn, but not for ever.
        if self.neues_jahr && self.blatt.is_none() && self.modus == Modus::Schau && !self.welt.alarm() && self.bilder.is_none() && !titel {
            self.neues_jahr = false;
            if self.jahresblatt && self.welt.stunde() < 20. {
                (self.blatt, self.wahl) = (Some(Blatt::Jahr), Wahl::Nichts);
                self.klick("jahresblatt");
            }
        }
        // The last page stays, whatever was opened from it.
        if self.vorbei && !titel && self.blatt.is_none() && self.bilder.is_none() {
            self.blatt = Some(Blatt::Ende);
        }
        if self.welt.tag() != self.sicherung {
            self.sicherung = self.welt.tag();
            self.sichere_nebenbei();
        }
    }
}
