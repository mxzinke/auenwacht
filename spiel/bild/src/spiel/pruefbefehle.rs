//! Carries out the lines of a trace, see `spur` for the simple ones.
use crate::*;

/// What somebody is, does and carries, as words to look for.
pub(crate) fn tat(w: &Welt, m: &regeln::Mensch) -> String {
    format!("{:?} {:?} {:?} {:?} {}", m.haltung, m.traegt(), m.fuhre, m.rolle, if w.ist_wache(m) { "Wache" } else { "" })
}
impl Spiel {
    /// erzaehler, zweiter, nochmal, a number, a posture, a cart, a trade, a role, or whoever carries this ware.
    pub(crate) fn wen(&self, wort: &str) -> Option<u32> {
        let v = self.welt.vorfall.as_ref();
        match wort {
            "erzaehler" => v.map(|v| v.mensch).or(self.welt.szene.as_ref().map(|s| s.mensch)).or(self.nah),
            "zweiter" => v.and_then(|v| v.zweiter),
            "nochmal" => self.nah,
            "neuling" => self.welt.leute.iter().find(|m| m.buendel && m.drin.is_none()).map(|m| m.id),
            n if n.parse::<u32>().is_ok() => n.parse().ok(),
            n => {
                let passt = |m: &&regeln::leute::Mensch| {
                    let art = m.arbeit.and_then(|a| self.welt.bau(a)).map_or(String::new(), |b| tafel::schluessel(b.art.name()));
                    let rolle = format!("{:?}", m.rolle).chars().take_while(|c| c.is_alphabetic()).collect::<String>();
                    let traegt = m.traegt().map_or(String::new(), |t| format!("{:?}", t.0));
                    m.drin.is_none() && [format!("{:?}", m.haltung), format!("{:?}", m.fuhre), format!("{:?}", m.wer), rolle, traegt, art].iter().any(|x| x.eq_ignore_ascii_case(n))
                };
                self.welt.leute.iter().find(passt).map(|m| m.id)
            }
        }
    }
    /// For the picture a workshop wants for nothing.
    fn versorge(&mut self, haus: u32) {
        let Some(b) = self.welt.probenhand().bauten.iter_mut().find(|b| b.id == haus) else { return };
        b.betrieb = regeln::bauen::Betrieb::Immer;
        let (ein, aus) = b.rezept().map_or((&[][..], &[][..]), |r| (r.1, r.2));
        let mal = if b.art == regeln::Art::Salzerei { 1 } else { 2 };
        ein.iter().for_each(|&(w, n)| b.stelle_lager(w, b.lager()[w].max(mal * n)));
        aus.iter().for_each(|&(w, _)| b.stelle_lager(w, b.lager()[w].min(if mal == 1 { 0 } else { 4 })));
    }
    /// The next order of a recorded game.
    pub(crate) fn spielen(&mut self, dt: f32) {
        if self.beobachter.is_some() {
            return;
        }
        #[cfg(werkzeug)]
        if self.live_foto() || self.live_suche(dt * self.tempo.max(0.)) {
            return;
        }
        let mass = self.base().get_window().map_or(1., |f| f.get_content_scale_factor());
        if let Some(s) = &mut self.spur {
            s.mass = mass;
        }
        let sicht = self.base().get_viewport().filter(|_| self.probe.is_some());
        if let (Some(p), Some(sicht)) = (&mut self.probe, sicht) {
            let leer = self.spur.as_ref().is_none_or(|s| s.ereignisse.is_empty());
            if p.bild(&sicht, leer) {
                return;
            }
            if p.fertig() {
                godot_print!("{}", p.zeile());
                self.probe = None;
            }
        }
        // A film counts in pictures of a thirtieth, also when a trial run shows only every third.
        let takt = if Os::singleton().has_feature("movie") { (dt * 30.).round().clamp(1., 6.) as i32 } else { 1 };
        // Whoever clicks in the dark only asks for haste.
        if self.dunkel.as_ref().is_some_and(|d| !d.hebt()) {
            return;
        }
        let Some(l) = self.spur.as_mut().and_then(|s| (0..takt).find_map(|_| s.naechste())) else { return };
        #[cfg(werkzeug)]
        if self.live_befehl(&l) {
            return;
        }
        self.befehl(&l);
    }
    /// One line of a trace.
    pub(crate) fn befehl(&mut self, l: &[String]) {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let rest = l[1..].join(" ");
        if self.messbefehl(l) || self.heerbefehl(l) {
            return;
        }
        if let ("blick", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.kamera.soll = kamera::Blick { x: z(1), z: z(2), dreh: z(3).to_radians(), weit: z(4), neig: z(5) };
            t.kamera.ist = t.kamera.soll;
            // A sixth number is the height looked at, as in `sicht`: under a roof, for films of the work there.
            t.kamera.hoch = l.get(6).map(|_| z(6));
            t.kamera.unterdach = t.kamera.hoch.is_some();
            return;
        }
        // fahrt SECONDS X Z TURN DISTANCE TILT …: glides from where the camera is through these views.
        if let ("fahrt", Some(t)) = (l[0].as_str(), &self.teile) {
            let mut punkte = vec![t.kamera.ist];
            punkte.extend((2..l.len()).step_by(5).map(|i| kamera::Blick { x: z(i), z: z(i + 1), dreh: z(i + 2).to_radians(), weit: z(i + 3), neig: z(i + 4) }));
            self.fahrt = (punkte.len() > 1).then(|| spur::Flug { punkte, um: 0., dauer: z(1).max(0.1) });
            return;
        }
        if l[0] == "tempo" {
            self.tempo = z(1);
            return;
        }
        // bis WORD [@ X Z RADIUS]: time passes unseen until somebody out of doors does or carries this there.
        // vor SECONDS WORD [@ X Z RADIUS]: the same, but stops that long before it happens.
        if l[0] == "vor" || l[0] == "bis" && (l.len() == 2 || l.contains(&"@".to_string())) {
            let frueher = if l[0] == "vor" { z(1) as f64 } else { 0. };
            let was = if l[0] == "vor" { l[2..].join(" ") } else { rest.clone() };
            let (wort, wo) = was.split_once(" @ ").unwrap_or((&was, ""));
            let v: Vec<f32> = wo.split(' ').filter_map(|x| x.parse().ok()).collect();
            let da = |w: &Welt| w.leute.iter().any(|m| m.drin.is_none() && tat(w, m).contains(wort) && (v.len() < 3 || abstand(m.ort, [v[0], v[1]]) < v[2]));
            let von = self.welt.zeit;
            let ende = von + 2. * regeln::TAG as f64;
            if frueher > 0. {
                let mut w = self.welt.clone();
                while !da(&w) && w.zeit < ende {
                    w.schritt();
                }
                while self.welt.zeit < w.zeit - frueher {
                    self.welt.probenhand().schritt();
                }
            } else {
                while !da(&self.welt) && self.welt.zeit < ende {
                    self.welt.probenhand().schritt();
                }
            }
            godot_print!("SPUR {rest} nach {:.0} s um {:.1}", self.welt.zeit - von, self.welt.stunde());
            return;
        }
        // stand sichern|laden|neu N: saves, loads or begins a village, as the menu does.
        if l[0] == "stand" {
            let i = l.get(2).and_then(|i| saatzahl(i)).unwrap_or(0);
            let w = match l.get(1).map(String::as_str) {
                Some("sichern") => Wunsch::Speichern(i as u32),
                Some("laden") => Wunsch::Laden(i as u32),
                Some("neu") => Wunsch::Neu(i),
                _ => return godot_print!("SPUR kennt nicht: {}", l.join(" ")),
            };
            self.post.borrow_mut().push(w);
            return;
        }
        // wo: where the camera is and what time it is there.
        if let ("wo", Some(t)) = (l[0].as_str(), &self.teile) {
            let b = t.kamera.ist;
            godot_print!("SPUR wo blick {} {} {} {} {}, Zeit {} um {:.3}", b.x, b.z, b.dreh.to_degrees(), b.weit, b.neig, self.welt.zeit, self.welt.stunde());
            return;
        }
        // los: the film begins here, whatever came before is cut off.
        if l[0] == "los" {
            godot_print!("SPUR los {:.3}", self.uhr);
            return;
        }
        // still: no music, a film gets its own.
        if let ("still", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.ton.musik_laut = 0.;
            t.ton.regeln();
            return;
        }
        // begleite WORD N: stays with the nth one out of doors who does or carries this,
        // zeltrolle: who has the linen of a tent in both arms. Without a word it lets go.
        if l[0] == "begleite" {
            let wer = l.get(1).map(|w| w.replace('_', " ")).and_then(|w| {
                self.welt.leute.iter().filter(|m| m.drin.is_none() && (tat(&self.welt, m).contains(&w) || w == "zeltrolle" && lagerplatz::traegt(m))).nth(z(2) as usize)
            });
            godot_print!("SPUR begleitet {:?}", wer.map(|m| (&m.name, tat(&self.welt, m), m.ort)));
            self.begleitet = wer.map(|m| (m.id, None));
            return;
        }
        // uhr SEASON(0-3) HOUR [DAY OF THE SEASON 0-5]: forward to that moment without living through it.
        if l[0] == "uhr" {
            let tag = regeln::TAG as f64;
            // uhr heute HOUR: the same day, and the same weather front.
            if l.get(1).is_some_and(|w| w == "heute") {
                self.welt.probenhand().zeit = tag * (self.welt.tag() as f64 + z(2) as f64 / 24.);
                return;
            }
            let im = z(1) as u32 * regeln::JAHRESZEIT + z(3) as u32;
            let ziel = regeln::kalender::im_jahre(self.welt.jahr() + 1, im);
            self.welt.probenhand().zeit = tag * (ziel as f64 + z(2) as f64 / 24.);
            self.welt.probenhand().eis = self.welt.eis_um(self.welt.zeit);
            if let Some(t) = &mut self.teile {
                t.leute.neu_ankleiden();
            }
            return;
        }
        // blitz FAR [SEC]: lightning, so many metres away; it stands still for SEC.
        if l[0] == "blitz" {
            let weit = l.get(1).and_then(|w| w.parse().ok()).unwrap_or(120.);
            if let Some(t) = &mut self.teile {
                t.gewitter.haelt = z(2);
                t.gewitter.schlag(&t.kamera, weit);
            }
            return;
        }
        // spuren: how many prints lie in the valley, and where the wolves came by.
        if let ("spuren", Some(t)) = (l[0].as_str(), &self.teile) {
            let f = &self.welt.winter.faehrte;
            let (n, neu) = t.wirkung.abdruecke.liegen();
            godot_print!("SPUR spuren {n}, zuletzt {neu:.1?}, Fährte {} Schritte {:.1?}", f.len(), f.iter().step_by(8).collect::<Vec<_>>());
            return;
        }
        // regen: forward to the next hour with heavy rain.
        if l[0] == "regen" {
            let h = regeln::TAG as f64 / 24.;
            let k = (1..4000).map(|k| self.welt.zeit + k as f64 * h * 0.5).find(|z| {
                let stunde = (z / h) % 24.;
                // regen abend: it lasts until after supper.
                let abend = rest == "abend";
                self.welt.himmel().front(z / h + if abend { 3. } else { 0. }) > 0.9
                    && regeln::wetter::winter(regeln::kalender::gang(*z)) == 0.
                    && if abend { 15.5..16.5 } else { 9. ..16. }.contains(&stunde)
            });
            self.welt.probenhand().zeit = k.unwrap_or(self.welt.zeit);
            godot_print!("SPUR Regen {k:?}");
            return;
        }
        // hand KIND [NAME]: this house hangs at the mouse, over the nearest spot where it may stand. drueck: click where the mouse is.
        // mauer: the wall tool, ring: its proposal lies there. ecke DX DZ: pull its nearest corner this far. fertig: it gets built.
        // strich X Z X2 Z2: draw on the ground with the road tool.
        // tipp [blase]: a true click on somebody who is walking in the picture, or on what somebody says. mitgang: how far the camera is from them.
        if let ("tipp" | "mitgang", Some(t)) = (l[0].as_str(), &self.teile) {
            let k = &t.kamera.knoten;
            let mitte = [t.kamera.ist.x, t.kamera.ist.z];
            if l[0] == "mitgang" {
                let m = if let Wahl::Mensch(id) = self.wahl { self.welt.wer(id) } else { None };
                let neben = self.maus.distance_to(t.leute.ort(rest.parse().unwrap_or(0)).map_or(Vector2::ZERO, |o| k.unproject_position(o + Vector3::UP)));
                godot_print!(
                    "SPUR Mitgang {:?} {:?} {:?} {:?} {neben}",
                    self.treffer(t),
                    self.wahl,
                    t.kamera.bei,
                    m.map(|m| (&m.name, m.ort, m.tempo, m.drin, abstand(m.ort, mitte)))
                );
                return;
            }
            let geht = self.welt.dorf().filter(|m| m.tempo > 0. && m.drin.is_none() && m.pfad().len() > 3);
            let auge = k.get_position();
            let frei = |o: &Vector3| {
                let r = *o + Vector3::UP - auge;
                k.is_position_in_frustum(*o) && self.durch(t, auge, crate::formen::richtung(r, Vector3::UP), false).0 > r.length()
            };
            let wer = geht
                .filter_map(|m| t.leute.ort(m.id).map(|o| (o, m.id)))
                .filter(|x| frei(&x.0))
                .min_by(|(a, _), (b, _)| abstand([a.x, a.z], mitte).total_cmp(&abstand([b.x, b.z], mitte)));
            let geht_wer = wer.and_then(|x| self.welt.wer(x.1)).map(|m| (m.id, &m.name, m.tempo));
            let wer = wer.map(|x| x.0);
            let p = if rest == "blase" {
                self.blasen.iter().find(|b| matches!(b.2, Wahl::Mensch(_))).map(|b| b.0 - Vector2::new(0., b.1 * 0.5))
            } else {
                wer.map(|o| k.unproject_position(o + Vector3::UP))
            };
            godot_print!("SPUR Tipp {p:?} {:?}", geht_wer);
            if let (Some(p), Some(s)) = (p, &mut self.spur) {
                let p = p / s.mass;
                // One picture later, and that is a quarter of a second here: as long as a hand takes.
                s.zeilen.push_front(vec!["klick".into(), p.x.to_string(), p.y.to_string()]);
            }
            return;
        }
        if let ("hand" | "nimm" | "drueck" | "mauer" | "ring" | "ecke" | "fertig" | "strich", Some(t)) = (l[0].as_str(), &self.teile) {
            let k = &t.kamera.knoten;
            let auf = |o: Ort| k.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1])) / self.spur.as_ref().map_or(1., |s| s.mass);
            let mitte = [t.kamera.ist.x, t.kamera.ist.z];
            let mut post = self.post.borrow_mut();
            match l[0].as_str() {
                "hand" => {
                    let Some(a) = Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == l[1]) else { return };
                    let orte = (0..3000).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.2)).map(|(w, l)| [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()]);
                    let o = orte.map(|o| setze_hin(&self.welt, a, o, &[])).find(|h| h.2);
                    godot_print!("SPUR Hand {rest} {o:?}");
                    let p = o.map_or(self.maus, |o| auf(o.0));
                    let s = &mut self.spur.as_mut().unwrap().zeilen;
                    s.push_front(vec!["zeiger".into(), p.x.to_string(), p.y.to_string()]);
                    s.push_front(vec!["nimm".into(), l[1].clone()]);
                    l.get(2).iter().for_each(|n| s.push_front(vec!["profil".into(), n.to_string()]));
                }
                "nimm" => {
                    let a = Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == rest);
                    a.iter().for_each(|a| post.push(Wunsch::Modus(Modus::Bau(*a))));
                }
                "drueck" => {
                    let p = self.spur.as_ref().unwrap().maus;
                    self.spur.as_mut().unwrap().klick(p, MouseButton::LEFT);
                }
                "mauer" => post.push(Wunsch::Modus(Modus::Zug)),
                "ring" => post.push(Wunsch::RingVorschlag),
                "fertig" => post.push(Wunsch::ZugFertig),
                "ecke" | "strich" => {
                    let (a, b) = if l[0] == "ecke" {
                        let Some(a) = self.entwurf.punkte.iter().copied().min_by(|a, b| abstand(*a, mitte).total_cmp(&abstand(*b, mitte))) else { return };
                        (a, [a[0] + z(1), a[1] + z(2)])
                    } else {
                        post.push(Wunsch::Modus(Modus::Reihe(Art::Weg)));
                        ([z(1), z(2)], [z(3), z(4)])
                    };
                    let (a, b) = (auf(a), auf(b));
                    self.spur.as_mut().unwrap().zeilen.push_front(["zieh".into()].into_iter().chain([a.x, a.y, b.x, b.y].map(|x| x.to_string())).collect());
                }
                _ => {}
            }
            return;
        }
        // ohne: the picture alone.
        if let ("ohne", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.tafel.wurzel.set_modulate(Color::from_rgba(1., 1., 1., 0.));
            self.wahl = Wahl::Nichts;
            return;
        }
        // tier KIND DISTANCE TURN TILT: the nearest of its kind, best one that eats. hunger: all of them go and eat.
        if let ("tier" | "hunger", Some(t)) = (l[0].as_str(), &mut self.teile) {
            if l[0] == "hunger" {
                t.tiere.hungrig();
            } else if let Some((o, blick)) = t.tiere.finde(&l[1], [t.kamera.ist.x, t.kamera.ist.z]) {
                godot_print!("SPUR {} {o:?}", l[1]);
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), o, blick + z(3).to_radians(), z(2), z(4));
                t.kamera.soll = kamera::Blick { x: o[0], z: o[1], dreh, weit: z(2), neig: z(4) };
                t.kamera.ist = t.kamera.soll;
            }
            return;
        }
        // nah WER DISTANCE TURN TILT [HIGH]: HIGH: so many metres above the belt, 0.7 is the face. WER is erzaehler, zweiter, nochmal, a number, a posture, a cart or a trade.
        // The turn counts from the face of that person: 0 looks into it.
        if l[0] == "nah" {
            let id = self.wen(&l[1]);
            let m = id.and_then(|i| self.welt.wer(i));
            godot_print!("SPUR nah {:?}", m.map(|m| (m.id, &m.name, m.ort, m.haltung, m.seit, m.drin, m.plan().front())));
            if let (Some(m), Some(t)) = (m, &mut self.teile) {
                if l.len() > 2 {
                    t.kamera.soll = kamera::Blick { x: 0., z: 0., dreh: m.blick + z(3).to_radians(), weit: z(2), neig: z(4) };
                }
                // The side with the fewest walls and trees between; only an open shed around the person may be in the way.
                let (o, b) = (m.ort, t.kamera.soll);
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), o, b.dreh, b.weit, b.neig);
                t.kamera.unterdach = true;
                t.kamera.hoch = l.get(5).map(|_| z(5));
                t.kamera.springe(o[0], o[1]);
                t.kamera.soll.dreh = dreh;
                t.kamera.ist = t.kamera.soll;
                self.nah = id;
            }
            return;
        }
        // ding: on until somebody has fetched what the story needs.
        if l[0] == "ding" {
            let (n, ab) = (self.welt.requisiten.len(), self.welt.zeit);
            while self.welt.requisiten.len() <= n && self.welt.vorfall.is_some() && self.welt.zeit < ab + 260. {
                self.welt.probenhand().schritt();
            }
            godot_print!("SPUR ding nach {:.0} s: {:?}, offen {}", self.welt.zeit - ab, self.welt.requisiten.last().map(|r| (r.was, r.bei)), self.welt.vorfall.is_some());
            return;
        }
        // buehne DISTANCE TURN TILT [SECONDS EVERY PREFIX]: the story with all that belongs to it, seen from the front of who tells it.
        if l[0] == "buehne" {
            let nr = self.welt.vorfall.as_ref().map(|v| (v.mensch, v.id)).or(self.welt.szene.as_ref().map(|s| (s.mensch, s.requisiten)));
            let Some((id, nr)) = nr else { return };
            let Some((o, blick)) = self.welt.wer(id).map(|m| (m.ort, m.blick)) else { return };
            for r in self.welt.requisiten.iter() {
                godot_print!("SPUR da {:?} {} {:.1?} hoch {:.2} {:?} {:?} {:.2}", r.was, r.i, r.ort, r.hoch, r.bei, r.regung, r.gross);
            }
            let nah = self.welt.requisiten_von(nr).filter(|r| abstand(r.ort, o) < 7. && r.bei == regeln::requisit::Bei::Boden).map(|r| r.ort);
            let alle: Vec<_> = nah.chain([o]).collect();
            let mitte = [0, 1].map(|k| alle.iter().map(|p| p[k]).sum::<f32>() / alle.len() as f32);
            if let Some(t) = &mut self.teile {
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), mitte, blick + z(2).to_radians(), z(1), z(3));
                t.kamera.unterdach = true;
                t.kamera.springe(mitte[0], mitte[1]);
                t.kamera.soll = kamera::Blick { x: mitte[0], z: mitte[1], dreh, weit: z(1), neig: z(3) };
                t.kamera.ist = t.kamera.soll;
            }
            self.nah = Some(id);
            if l.len() > 6 {
                let mut b = beobachten::Beobachter::neu(id, z(4), z(5), l[6].clone());
                b.steht = true;
                self.beobachter = Some(b);
            }
            return;
        }
        // beobachte WER SECONDS EVERY DISTANCE TILT PREFIX [TURN [HIGH]]: the camera walks along, sheets of pictures as PREFIX-0.png …
        // With a turn, counted from the face like in nah, it keeps to that side whatever stands there.
        if l[0] == "beobachte" {
            let mut id = self.wen(&l[1]);
            // Nobody at it just now: two hours go by without a picture until somebody is.
            for _ in 0..(regeln::TAG / 12. / regeln::SCHRITT) as usize {
                if id.is_some() {
                    break;
                }
                self.welt.probenhand().schritt();
                id = self.wen(&l[1]);
            }
            let Some(m) = id.and_then(|i| self.welt.wer(i)).filter(|_| l.len() > 6) else {
                godot_print!("SPUR beobachte: niemand für {}", l[1]);
                return;
            };
            godot_print!("SPUR beobachte {} {} {:?}", m.id, m.name, m.ort);
            if let Some(t) = &mut self.teile {
                let dreh = if l.len() > 7 {
                    m.blick + z(7).to_radians()
                } else {
                    beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), m.ort, m.blick + 0.9, z(4), z(5))
                };
                t.kamera.soll = kamera::Blick { x: m.ort[0], z: m.ort[1], dreh, weit: z(4), neig: z(5) };
                (t.kamera.ist, t.kamera.unterdach, t.kamera.hoch) = (t.kamera.soll, true, l.get(8).map(|_| z(8)));
            }
            let mut b = beobachten::Beobachter::neu(m.id, z(2), z(3), l[6].clone());
            b.bleibt = l.len() > 7;
            self.beobachter = Some(b);
            self.nah = id;
            return;
        }
        // zusehen SECONDS EVERY PREFIX [KIND]: whatever passes before the camera as it stands, or the nearest beast of a kind.
        if let ("zusehen", Some(m)) = (l[0].as_str(), self.welt.leute.first()) {
            let mut b = beobachten::Beobachter::neu(m.id, z(1), z(2), l[3].clone());
            (b.werkstatt, b.bleibt, b.tier) = (true, true, l.get(4).cloned().unwrap_or_default());
            if let Some(t) = &mut self.teile {
                t.kamera.unterdach = true;
            }
            self.beobachter = Some(b);
            return;
        }
        // werkstatt HOUSE SECONDS EVERY DISTANCE TILT PREFIX [TURN [X Z]]: waits for work there, then looks on from one spot.
        // The turn counts from the front of the house, X Z are metres in its own frame.
        if l[0] == "werkstatt" {
            let Some((id, dreh, o)) =
                l[1].parse().ok().and_then(|i| self.welt.bau(i)).map(|b| (b.id, b.dreh, b.welt(if l.len() > 9 { [z(8), z(9)] } else { [0., b.art.plan().mass[1] * 0.3] })))
            else {
                godot_print!("SPUR werkstatt: kein Haus {}", l[1]);
                return;
            };
            self.versorge(id);
            // Where nobody stands at a bench there is nothing to wait for.
            let geduld = if self.welt.bau(id).is_some_and(|b| matches!(b.art.weise(), regeln::bauen::Weise::Keine | regeln::bauen::Weise::Fuhre | regeln::bauen::Weise::Herberge))
                || self.welt.stunde() < 17. && self.welt.bau(id).is_some_and(|b| b.art == regeln::Art::Taverne)
            {
                3.
            } else {
                700.
            };
            // A grip of the trade itself, not of an errand, and at the mine where one sees it.
            let tief = self.welt.bau(id).is_some_and(|b| b.art == regeln::Art::Stollen);
            let arbeitet = |m: &regeln::leute::Mensch| {
                use regeln::leute::{Tun, Wirkung::*};
                matches!(m.plan().front(), Some(Tun::Tu(h, _, w)) if *h == m.haltung && !matches!(w, Nimm(..) | Gib(..)) && (*h != regeln::Haltung::Stehen || m.drin.is_none() && matches!(w, Werkt(_))))
                    && !(tief && m.haltung == regeln::Haltung::Graben)
            };
            let ab = self.welt.zeit;
            let wer = loop {
                let tut = |m: &&regeln::leute::Mensch| {
                    use regeln::Haltung::*;
                    m.arbeit == Some(id)
                        && m.seit < 0.3
                        && arbeitet(m)
                        && matches!(
                            m.haltung,
                            Faellen
                                | Hacken
                                | Saegen
                                | Graben
                                | Angeln
                                | Scheren
                                | Kneten
                                | Schmieden
                                | Gluehen
                                | Einmaischen
                                | Abfuellen
                                | Abschrecken
                                | Brechen
                                | Haspeln
                                | Kurbeln
                                | Heben
                                | Jaeten
                                | Setzen
                                | Saeen
                                | Sicheln
                                | Binden
                                | Fegen
                                | Stehen
                        )
                };
                if let Some(m) = self.welt.leute.iter().find(tut).or_else(|| self.welt.leute.iter().find(|m| m.arbeit == Some(id)).filter(|_| self.welt.zeit > ab + geduld)) {
                    break m.id;
                }
                if self.welt.zeit > ab + geduld + 1. {
                    godot_print!("SPUR werkstatt: niemand arbeitet in {id}");
                    match self.welt.leute.first() {
                        Some(m) => break m.id,
                        None => return,
                    }
                }
                self.welt.probenhand().schritt();
            };
            godot_print!("SPUR werkstatt {id}, {} {:?} nach {:.0} s", self.welt.wer(wer).unwrap().name, self.welt.wer(wer).unwrap().haltung, self.welt.zeit - ab);
            // werkstatt … bei: the camera goes to where the worker is, and looks from before them.
            let (o, dreh) = self.welt.wer(wer).filter(|_| l.get(8).is_some_and(|x| x == "bei")).map_or((o, dreh), |m| (m.ort, m.blick));
            if let Some(t) = &mut self.teile {
                t.kamera.unterdach = true;
                t.kamera.springe(o[0], o[1]);
                t.kamera.soll = kamera::Blick { x: o[0], z: o[1], dreh: dreh + z(7).to_radians(), weit: z(4), neig: z(5) };
                t.kamera.ist = t.kamera.soll;
            }
            let mut b = beobachten::Beobachter::neu(wer, z(2), z(3), l[6].clone());
            (b.steht, b.werkstatt) = (true, true);
            self.beobachter = Some(b);
            self.nah = Some(wer);
            return;
        }
        if l[0] == "tafelweg" {
            if let Some(t) = &mut self.teile {
                t.tafel.wurzel.set_visible(false);
            }
            return;
        }
        // bis WER POSTURE|hand [SECONDS]: time runs unseen until somebody does this. WER can be jemand, or paar for two side by side.
        if l[0] == "bis" {
            let mut n = 0;
            // bis @HOUSE POSTURE: whoever works there, and has all he needs for it.
            let haus = l[1].strip_prefix('@').and_then(|h| h.parse::<u32>().ok());
            haus.into_iter().for_each(|h| self.versorge(h));
            let v = self.welt.vorfall.as_ref();
            let (erster, zweiter) = (v.map(|v| v.mensch), v.and_then(|v| v.zweiter));
            while (n as f32) * SCHRITT < if z(3) > 0. { z(3) } else { 400. } {
                let id = match l[1].as_str() {
                    "erzaehler" => erster,
                    "zweiter" => zweiter,
                    "nochmal" => self.nah,
                    n => n.parse().ok(),
                };
                let tut = |m: &regeln::leute::Mensch| match l[2].as_str() {
                    "hand" => m.gefasst,
                    h => format!("{:?}", m.haltung).eq_ignore_ascii_case(h) && m.seit < 0.3 && m.drin.is_none(),
                };
                // A stretcher in this stage, seen from the one in front.
                if l[1] == "trage"
                    && let Some(h) = self.welt.tragen.iter().filter(|t| format!("{:?}", t.stufe).starts_with(&l[2])).find_map(|t| t.helfer.filter(|_| t.seit > 0.1))
                {
                    self.nah = Some(h[0]);
                    break;
                }
                let zu_zweit = |m: &regeln::leute::Mensch| self.welt.leute.iter().any(|n| n.id != m.id && n.haltung == m.haltung && abstand(n.ort, m.ort) < 1.07);
                if let Some(m) =
                    self.welt.leute.iter().find(|m| (Some(m.id) == id || haus.is_some() && m.arbeit == haus || l[1] == "jemand" || l[1] == "paar" && zu_zweit(m)) && tut(m))
                {
                    self.nah = Some(m.id);
                    break;
                }
                self.welt.probenhand().schritt();
                n += 1;
            }
            godot_print!("SPUR bis {} nach {:.1} s", l[2], n as f32 * SCHRITT);
            return;
        }
        // tu WER POSTURE SECONDS [X Z FACE]: somebody poses, where one can see it.
        if l[0] == "tu" {
            let h = serde_json::from_value::<regeln::leute::Haltung>(serde_json::Value::String(l[2].clone()));
            let id = if l[1] == "nochmal" { self.nah } else { l[1].parse().ok() };
            if let (Ok(h), Some(m)) = (h, self.welt.probenhand().leute.iter_mut().find(|m| Some(m.id) == id)) {
                m.neuer_plan([regeln::leute::Tun::Tu(h, z(3), regeln::leute::Wirkung::Nichts)].into());
                m.pfad_verwerfen();
                m.drin = None;
                m.hergeben();
                if l.len() > 5 {
                    (m.ort, m.blick) = ([z(4), z(5)], z(6).to_radians());
                }
            }
            return;
        }
        // The answer to a story without its panel.
        if l[0] == "antwort" {
            godot_print!("SPUR antwort {:?}", self.welt.befehl(Befehl::Entscheide(z(1) as u8)));
            return;
        }
        // Everybody within reach of the camera, for the record.
        if l[0] == "wer" {
            let Some(t) = &self.teile else { return };
            for m in self.welt.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, [t.kamera.ist.x, t.kamera.ist.z]) < z(1).max(5.)) {
                godot_print!("SPUR wer {} {} {:.2?} {:.2} {:?} {:.1} {:?} {:?}", m.id, m.name, m.ort, m.blick, m.haltung, m.seit, m.traegt(), m.plan().front());
            }
            return;
        }
        let Some(t) = &self.teile else { return };
        if l[0] == "malt" {
            let punkte: Vec<Vector2> =
                (0..l.len() / 2).map(|i| [z(2 * i + 1), z(2 * i + 2)]).map(|o| t.kamera.knoten.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1]))).collect();
            self.spur.as_mut().unwrap().male(&punkte);
            return;
        }
        let ort = match l[0].as_str() {
            "welt" => Some(t.kamera.knoten.unproject_position(Vector3::new(z(1), self.welt.land.y([z(1), z(2)]), z(2)))),
            "platz" => self.plaetze.first().map(|p| t.kamera.knoten.unproject_position(Vector3::new(p.0[0], self.welt.land.y(p.0), p.0[1]))),
            "haus" => self
                .welt
                .bauten
                .iter()
                .find(|b| tafel::schluessel(b.art.name()) == rest)
                .map(|b| t.kamera.knoten.unproject_position(Vector3::new(b.ort[0], self.welt.land.y(b.ort) + 1.5, b.ort[1]))),
            // The thief of the night: over to him, or a click on him.
            // auftrag [N]: to the heap that lies ready for a lord, for the picture with N loads more in it.
            "auftrag" => {
                if let Some(a) = &mut self.welt.probenhand().herren.auftrag {
                    a.gebracht += z(1) as u16;
                    godot_print!("SPUR Auftrag {:?} {} von {}, {:?}", a.ziel, a.gebracht, a.menge(), a.ort);
                    self.post.borrow_mut().push(Wunsch::Hin(a.ort));
                }
                return;
            }
            // szene NR [WORDING]: one of the scenes of the night, and over to it.
            "szene" => {
                self.welt.probenhand().szene = None;
                let geht = self.welt.probenhand().szene_beginnt(z(1) as u8, z(2) as u8, None);
                godot_print!("SPUR Szene {geht} {:?}", self.welt.szene);
                if let Some(s) = &self.welt.szene {
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(s.mensch)));
                }
                return;
            }
            // geschichte NAME [CASE]: lets one of the small stories begin and goes to who tells it.
            "geschichte" => {
                use regeln::vorfall::{Fremd as F, Sache as S};
                let was = match l[1].as_str() {
                    "kind" => S::Verlaufen,
                    "fund" => S::Fund,
                    "wette" => S::Wette,
                    "nachbar" => S::Nachbar,
                    "tausch" => S::Tausch,
                    "hochzeit" => S::Hochzeit,
                    "nickerchen" => S::Nickerchen,
                    "schlafwandler" => S::Schlafwandler,
                    "nachtsuche" => S::Nachtsuche,
                    "feuer" => S::Lagerfeuer,
                    "plan" => S::Morgenplan,
                    "wache" => S::Nachtwache,
                    "saenger" => S::Zecher,
                    "raschelt" => S::Raschelt,
                    "frueh" => S::Fruehauf,
                    "hahn" => S::Hahn,
                    "zettel" => S::Einkauf,
                    "herold" => S::Herold,
                    "bader" => S::Fremder(F::Bader),
                    "soldat" => S::Fremder(F::Soldat),
                    "pilger" => S::Fremder(F::Pilger),
                    "gauner" => S::Fremder(F::Gauner),
                    n if n.parse::<u8>().is_ok_and(|n| (n as usize) < regeln::klein::KLEIN.len()) => S::Klein(n.parse().unwrap()),
                    _ => S::Fremder(F::Spielmann),
                };
                if let S::Klein(k) = was {
                    self.welt.probenhand().vorgeschichte(k);
                }
                self.welt.probenhand().vorfall = None;
                // A second word is the wording or the case, for those that have several.
                let geht = match l.get(2).and_then(|x| x.parse().ok()) {
                    Some(f) if !matches!(was, S::Klein(_)) => self.welt.probenhand().beginne_als(was, f),
                    _ if was == S::Herold => self.welt.probenhand().herold(),
                    _ => self.welt.probenhand().beginne(was),
                };
                godot_print!("SPUR Geschichte {was:?} {geht}");
                for _ in 0..4000 {
                    if self.welt.vorfall_offen().is_some() || self.welt.vorfall.is_none() {
                        break;
                    }
                    // However far the way is: here one wants to see it.
                    let bis = self.welt.zeit + 60.;
                    if let Some(v) = &mut self.welt.probenhand().vorfall {
                        v.bis = v.bis.max(bis);
                    }
                    self.welt.probenhand().schritt();
                }
                return;
            }
            "erzaehler" | "zweiter" => {
                let wer = self
                    .welt
                    .vorfall
                    .as_ref()
                    .and_then(|v| if l[0] == "zweiter" { v.zweiter } else { Some(v.mensch) })
                    .or(self.welt.meister_wartet().next().map(|x| x.mensch))
                    .and_then(|id| self.welt.wer(id));
                godot_print!("SPUR Erzähler {:?}", wer.map(|m| (&m.name, m.ort, m.haltung, m.drin)));
                if let Some(m) = wer {
                    let mut post = self.post.borrow_mut();
                    post.push(Wunsch::Hin(m.ort));
                    post.push(Wunsch::Wahl(Wahl::Mensch(m.id)));
                }
                return;
            }
            "dieb" | "hindieb" => {
                let d = self.welt.leute.iter().find(|m| self.welt.ist_dieb(m));
                godot_print!("SPUR Dieb {:?}", d.map(|d| (d.ort, d.haltung, d.traegt())));
                if l[0] == "hindieb" {
                    d.iter().for_each(|d| self.post.borrow_mut().push(Wunsch::Hin(d.ort)));
                    return;
                }
                d.and_then(|d| t.leute.ort(d.id)).map(|p| t.kamera.knoten.unproject_position(p + Vector3::new(0., 0.9, 0.)))
            }
            // anreden: a click on who has a story to tell, without moving the camera.
            "anreden" => {
                let wer = self.welt.vorfall.as_ref().map(|v| v.mensch);
                wer.and_then(|id| t.leute.ort(id)).map(|p| t.kamera.knoten.unproject_position(p + Vector3::new(0., 0.9, 0.)))
            }
            // Over to the nth cart on its way.
            "hinkarre" => {
                let o = self.welt.leute.iter().filter(|m| m.fuhre != regeln::leute::Fuhre::Hand).nth(z(1) as usize).map(|m| (m.ort, m.fuhre, m.traegt()));
                godot_print!("SPUR Karre {o:?}");
                o.iter().for_each(|o| self.post.borrow_mut().push(Wunsch::Hin(o.0)));
                return;
            }
            // Over to the nth one out of doors who does or carries this.
            "hintat" => {
                let was = |m: &regeln::Mensch| format!("{:?} {:?}", m.haltung, m.traegt());
                let o = self.welt.leute.iter().filter(|m| m.drin.is_none() && was(m).contains(&l[1])).nth(z(2) as usize).map(|m| (m.ort, was(m)));
                godot_print!("SPUR Tat {o:?}");
                o.iter().for_each(|o| self.post.borrow_mut().push(Wunsch::Hin(o.0)));
                return;
            }
            "knopf" => spur::finde(&t.tafel.wurzel, &rest),
            "hin" => {
                let b = self.welt.bauten.iter().find(|b| tafel::schluessel(b.art.name()) == rest);
                self.post.borrow_mut().push(b.map_or(Wunsch::Hin([z(1), z(2)]), |b| Wunsch::Wahl(Wahl::Bau(b.id))));
                return;
            }
            "bild" => {
                if let Some(b) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()) {
                    b.save_png(&rest);
                }
                for m in self.welt.leute.iter().filter(|m| Welt::oben(m)) {
                    godot_print!("SPUR oben {} {:?} {:.0} s, {:?}", m.name, m.haltung, m.seit, t.leute.ort(m.id));
                }
                for b in self.welt.bauten.iter().filter(|b| !b.fertig()) {
                    godot_print!("SPUR baut {} {:.2} da {:.2}, Dach {:?}", b.art.name(), b.fortschritt(), b.deckel(), b.dach.as_ref().map(|d| (d.von, d.bis)));
                }
                return;
            }
            // sturm X Z N: robbers at this spot, and nobody but the guards there are.
            "sturm" => {
                self.welt.probenhand().ueberfall([z(1), z(2)], z(3) as u16);
                return;
            }
            // Everybody idle becomes a guard, and robbers come to meet them.
            "raub" => {
                // The nearest open ground, so that no roof hides it.
                let frei = |p: &Ort| {
                    self.welt.karte_frei(*p) && self.welt.bauten.iter().all(|b| abstand(b.ort, *p) > 8.5) && self.welt.land.baeume.iter().all(|b| abstand(b.ort, *p) > 4.)
                };
                let o = (0..900).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [z(1) + l * a.sin(), z(2) + l * a.cos()]).find(frei).unwrap_or([z(1), z(2)]);
                self.post.borrow_mut().push(Wunsch::Hin(o));
                godot_print!("SPUR Raub {o:?}");
                let turm = self.welt.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig()).map(|b| b.id);
                let turm = turm.or_else(|| {
                    let mut k = (0..4000).map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt())).map(|(a, l)| [o[0] + l * a.sin(), o[1] + l * a.cos()]);
                    k.find(|&p| self.welt.pruefe(Art::Wachturm, p, 0.).is_ok()).map(|p| self.welt.probenhand().stelle_hin(Art::Wachturm, p, 0.))
                });
                if let Some(b) = self.welt.probenhand().bauten.iter_mut().find(|b| Some(b.id) == turm) {
                    b.stelle_lager(Ware::Waffen, 4);
                }
                self.welt.probenhand().ueberfall([o[0], o[1] - z(4)], z(3) as u16);
                // Whoever has had enough goes home, and does not vanish on the square.
                let fern = self.welt.eingang();
                self.welt.probenhand().banden.last_mut().unwrap().start = fern;
                let mut k = 0;
                for m in self.welt.probenhand().leute.iter_mut().filter(|m| m.wer == regeln::Wer::Mann && m.rolle == Rolle::Dorf).take(z(3) as usize) {
                    k += 1;
                    m.arbeit = turm;
                    m.drin = None;
                    let f = (k - 1) as f32;
                    // Each beside his robber, close enough to begin at once.
                    m.ort = [o[0] + (1. + f * 0.35) * (f * 2.4).sin() + 0.2, o[1] + (1. + f * 0.35) * (f * 2.4).cos() + 1.5];
                    m.plan_abbrechen();
                    m.pfad_verwerfen();
                    m.posten = Some(o);
                }
                return;
            }
            // streit: until the next two have something to settle, and opens it. streit WEG: answers that, and stays with them.
            "streit" => {
                let ist = |g: &&regeln::gelegenheit::Gelegenheit| matches!(g.was, regeln::gelegenheit::Fall::Dorf(_)) && g.zweiter.is_some();
                for _ in 0..40_000 {
                    if self.welt.gelegenheiten().iter().any(|g| ist(&g)) {
                        break;
                    }
                    if let Some(g) = self.welt.gelegenheiten().first().map(|g| g.id) {
                        let _ = self.welt.befehl(Befehl::Urteil { frage: g, weg: 0 });
                    }
                    self.welt.probenhand().schritt();
                }
                let Some(g) = self.welt.gelegenheiten().iter().find(ist).cloned() else { return };
                self.nah = Some(g.mensch);
                godot_print!("SPUR streit {:?} {} woran {:?} bei {:?}", g.was, g.namen, g.woran, g.ort);
                if l.len() > 1 {
                    godot_print!("SPUR antwort {:?}", self.welt.befehl(Befehl::Urteil { frage: g.id, weg: z(1) as u8 }));
                } else {
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(g.mensch)));
                }
                return;
            }
            // wieder: until an old verdict comes up again, and looks there.
            "wieder" => {
                let zahl = |w: &regeln::Welt| w.regie.nachspiele.iter().filter(|n| n.kam.is_some()).count();
                let vorher = zahl(&self.welt);
                for _ in 0..60_000 {
                    self.welt.probenhand().schritt();
                    if zahl(&self.welt) > vorher {
                        break;
                    }
                }
                let Some(n) = self.welt.regie.nachspiele.iter().rfind(|n| n.kam.is_some()).cloned() else { return };
                self.nah = Some(n.mensch);
                godot_print!("SPUR wieder {:?} {:?} {} froh {} bei {:?}", n.was, n.kam, n.namen, n.froh, self.welt.wer(n.mensch).map(|m| m.ort));
                self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(n.mensch)));
                return;
            }
            // vergehen NR WEG WEG …: one of the six happens, and the questions about it are answered like this. The next one stays open.
            "vergehen" => {
                let tat = regeln::vergehen::Untat::ALLE[z(1) as usize % 6];
                if self.welt.vergehen.offen.is_none() {
                    godot_print!("SPUR vergehen {tat:?}: {}", self.welt.probenhand().begehen(tat));
                }
                for k in 2..=l.len() {
                    let ist = |g: &&regeln::gelegenheit::Gelegenheit| matches!(g.was, regeln::gelegenheit::Fall::Vergehen(_));
                    for _ in 0..12_000 {
                        if self.welt.vergehen.offen.is_none() || self.welt.gelegenheiten().iter().any(|g| ist(&g)) {
                            break;
                        }
                        self.welt.probenhand().schritt();
                    }
                    let Some(g) = self.welt.gelegenheiten().iter().find(ist).cloned() else { break };
                    self.nah = Some(g.mensch);
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(g.mensch)));
                    godot_print!("SPUR frage {:?} {} bei {:?}, {:?}", g.was, g.namen, g.ort, self.welt.vergehen.offen.as_ref().map(|v| (v.taeter, v.stand)));
                    if k < l.len() {
                        godot_print!("SPUR antwort {:?}", self.welt.befehl(Befehl::Urteil { frage: g.id, weg: z(k) as u8 }));
                    }
                }
                return;
            }
            // ueberfall X Z N: a raid from there, and nobody is put anywhere.
            "ueberfall" => {
                self.welt.probenhand().ueberfall([z(1), z(2)], z(3) as u16);
                return;
            }
            // besiegt NR [ganz]: that lord has given up; ganz: his village is ours at once.
            "besiegt" => {
                let nr = z(1) as u8;
                if let Some(h) = self.welt.probenhand().herrschaften.liste.get_mut(nr as usize) {
                    h.besiegt = true;
                }
                if l.len() > 2 {
                    godot_print!("SPUR besiegt {:?}", self.welt.befehl(Befehl::Siegwort(nr, regeln::herrschaft::eroberung::Siegwahl::Einnehmen)));
                }
                return;
            }
            // steuer: who collects just now and where.
            "steuer" => {
                // steuer warte: on until one of them stands at a door.
                let da = |w: &regeln::Welt| w.leute.iter().any(|m| w.ist_sammler(m.id) && m.haltung == regeln::Haltung::Reden);
                for _ in 0..if l.len() > 1 { (240. * 45. / SCHRITT) as usize } else { 0 } {
                    if da(&self.welt) {
                        break;
                    }
                    self.welt.probenhand().schritt();
                }
                for m in self.welt.leute.iter().filter(|m| self.welt.ist_sammler(m.id)) {
                    godot_print!("SPUR Sammler {} {} {:.1?}", m.id, m.name, m.ort);
                }
                if let Some(m) = self.welt.leute.iter().find(|m| self.welt.ist_sammler(m.id)) {
                    self.post.borrow_mut().push(Wunsch::Hin(m.ort));
                }
                return;
            }
            // vergeht HOURS: that much time passes unseen.
            "vergeht" => {
                for _ in 0..(z(1) * 45. / SCHRITT) as usize {
                    self.welt.probenhand().schritt();
                }
                return;
            }
            // fehde NR [neid]: a letter from the first, second or third lord. fehde suehne|hilfe|nein: the answer. fehde: how it stands.
            "fehde" => {
                use regeln::fehde::Antwort as A;
                let a = match l.get(1).map(|x| x.as_ref()) {
                    Some("suehne") => Some(A::Suehne),
                    Some("hilfe") => Some(A::Hilfe),
                    Some("nein") => Some(A::Standhalten),
                    _ => None,
                };
                match a {
                    Some(a) => godot_print!("SPUR Fehde {a:?} {:?}", self.welt.befehl(Befehl::Fehde(a))),
                    None if l.len() > 1 => self.welt.probenhand().fehde_sofort(regeln::herren::Herr::ALLE[z(1) as usize % 3], l.get(2).is_some()),
                    None => {}
                }
                let f = self.welt.fehde();
                godot_print!(
                    "SPUR Fehde {:?} Pfahl {:?} Feld {:?} Feuer {:?}",
                    f.map(|f| (f.stand, f.seit, f.bis)),
                    self.welt.pfahlplatz(),
                    f.map(|f| f.feld),
                    self.welt.freundesfeuer()
                );
                return;
            }
            "zuzug" => {
                self.welt.probenhand().familie_kommt(4);
                return;
            }
            // Time passes unseen, as if one had waited.
            // zumfest WEIT: as a click on the slip does it.
            "zumfest" => {
                if let (Some(f), Some(t)) = (self.welt.feiert(), &mut self.teile) {
                    t.kamera.soll.weit = z(1).max(8.);
                    t.kamera.springe(f.ort[0], f.ort[1]);
                }
                return;
            }
            "fest" => {
                self.welt.probenhand().feste(if rest == "rang" { regeln::fest::Anlass::Rang } else { regeln::fest::Anlass::Wein });
                return;
            }
            // zeig trauer|lehrling|ader|baustelle|fremde: the rarer sheets.
            "zeig" => {
                let wahl = match rest.as_str() {
                    "trauer" => self.welt.probenhand().haushalte.iter_mut().find(|h| h.haus.is_some()).and_then(|h| {
                        h.trauern(1.);
                        h.haus.map(Wahl::Bau)
                    }),
                    "lehrling" => {
                        let wer = self.welt.dorf().find_map(|m| m.arbeit.map(|a| (m.id, a)));
                        let tag = self.welt.tag();
                        if let Some(b) = wer.and_then(|w| self.welt.probenhand().bauten.iter_mut().find(|b| b.id == w.1)) {
                            b.lehre = wer.map(|w| (w.0, tag));
                        }
                        let bau = wer.map(|w| w.1);
                        bau.map(Wahl::Bau)
                    }
                    "pfad" => {
                        let ort = (0..6000).map(|k| (k as f32 * 2.399, 12. + (k as f32).sqrt() * 0.6)).map(|(w, l)| [l * w.sin(), l * w.cos()]);
                        let o = ort.into_iter().find(|&o| self.welt.land.trampelpfad(o) && self.welt.bauten.iter().all(|b| abstand(b.ort, o) > 13.));
                        self.post.borrow_mut().extend(o.map(Wunsch::Hin));
                        o.map(Wahl::Platz)
                    }
                    "ader" => Some(Wahl::Ader(z(2) as usize)),
                    "baustelle" => self.welt.bauten.iter().rev().find(|b| !b.fertig()).map(|b| Wahl::Bau(b.id)),
                    "bitte" => {
                        for _ in 0..60_000 {
                            if self.welt.bitten.iter().any(|b| b.stand == regeln::wunsch::Stand::Offen) {
                                break;
                            }
                            self.welt.probenhand().schritt();
                        }
                        Some(Wahl::Bau(self.welt.bauten[0].id))
                    }
                    // Lives on until somebody puts timber down at a building site where some lies already, and looks there.
                    "ablegen" => {
                        let legt = |w: &Welt| {
                            w.leute.iter().filter(|m| m.haltung == regeln::Haltung::Ablegen && m.seit > 0.8).find_map(|m| match m.plan().front() {
                                Some(regeln::leute::Tun::Tu(
                                    _,
                                    _,
                                    regeln::leute::Wirkung::Gib(regeln::welt::Stelle::Bau(b), g @ (regeln::Ware::Stamm | regeln::Ware::Bretter), _),
                                )) => w.bau(*b).filter(|b| !b.fertig() && b.lager()[*g] > 0).map(|_| m.ort),
                                _ => None,
                            })
                        };
                        for _ in 0..200_000 {
                            if legt(&self.welt).is_some() {
                                break;
                            }
                            self.welt.probenhand().schritt();
                        }
                        if let (Some(o), Some(t)) = (legt(&self.welt), &mut self.teile) {
                            t.kamera.springe(o[0], o[1]);
                            (t.kamera.soll.weit, t.kamera.soll.neig) = (13., 0.9);
                        }
                        return;
                    }
                    // Lives on until two of them fall out and want to hear what the lord says.
                    "frage" => {
                        for _ in 0..200_000 {
                            if self.welt.gelegenheiten().iter().any(|g| g.zweiter.is_some()) {
                                break;
                            }
                            self.welt.probenhand().schritt();
                        }
                        self.welt.gelegenheiten().iter().find(|g| g.zweiter.is_some()).map(|g| Wahl::Mensch(g.mensch))
                    }
                    "lernt" => self.welt.bauten.iter().find_map(|b| b.lehre).map(|l| Wahl::Mensch(l.0)),
                    _ => self.welt.leute.iter().find(|m| m.rolle != Rolle::Dorf).map(|m| Wahl::Mensch(m.id)),
                };
                if let Some(w) = wahl {
                    self.post.borrow_mut().push(Wunsch::Wahl(w));
                }
                return;
            }
            "schreib" => {
                if let Some(mut f) = FileAccess::open(&rest, file_access::ModeFlags::WRITE) {
                    f.store_string(&self.welt.speichern());
                }
                return;
            }
            // folge DAYS: does nothing but what Wendelin points at, to see how far that leads.
            "folge" => {
                let bis = self.welt.tag() + z(1) as u32;
                folgsam::folge(self.welt.probenhand(), bis, z(2) > 0., &mut |z| godot_print!("SPUR {z}"));
                return;
            }
            "bestohlen" => {
                for _ in 0..80_000 {
                    if self.welt.taten.last().is_some_and(|x| x.weg) {
                        break;
                    }
                    self.welt.probenhand().schritt();
                }
                let b = self.welt.taten.last().map(|x| (x.bau, x.ware, x.menge, x.warum));
                godot_print!("SPUR Tat {b:?}");
                if let Some(b) = b {
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Bau(b.0)));
                }
                return;
            }
            // For werkzeug/sichern: how far a trace has got, and a village without anybody left.
            "marke" => {
                godot_print!("SPUR {}", l.join(" "));
                return;
            }
            "aussterben" => {
                self.welt.probenhand().leute.clear();
                return;
            }
            "lauf" => {
                for _ in 0..(z(1) / SCHRITT) as usize {
                    self.welt.probenhand().schritt();
                }
                return;
            }
            "ende" => {
                if let Some(s) = &mut self.stufen {
                    s.sag();
                }
                // The movie writer mixes sound just once per frame, never after exit_tree.
                self.mach_feierabend();
                self.base().get_tree().quit();
                return;
            }
            _ => None,
        };
        match ort {
            Some(p) => self.spur.as_mut().unwrap().klick(p, MouseButton::LEFT),
            None => godot_print!("SPUR nicht gefunden: {}", l.join(" ")),
        }
        let b: Vec<String> = self.welt.bauten.iter().skip(6).map(|b| format!("{} {:.2}", b.art.name(), b.fortschritt())).collect();
        godot_print!("SPUR {} -> {:?} {:?} {:?} {} | {}", l.join(" "), self.modus, self.wahl, self.blatt, self.welt.offen, b.join(", "));
    }
}
