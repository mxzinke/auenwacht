//! The pause, the settings and the sheet of measurements.
use super::*;

impl Werk {
    /// Left what belongs to this village, right what belongs to this machine.
    pub(super) fn menue(&self, welt: &Welt, s: Stand2) -> Gd<HBoxContainer> {
        // As wide as every other sheet, in any size of letters.
        let breit = (BLATTBREITE - 28.) / 2.;
        let mut beide = self.zeile(24);
        let mut v = self.stapel(12);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        // What the place is called: typed, or thrown with a die.
        let mut z = self.zeile(8);
        let mut feld = LineEdit::new_alloc();
        feld.set_text(welt.ortsname());
        feld.set_max_length(24);
        feld.set_h_size_flags(SizeFlags::EXPAND_FILL);
        feld.hinweis("So heißt unser Ort. Schreib etwas anderes hin, wenn du willst.");
        feld.add_theme_font_override("font", &self.fett);
        feld.add_theme_font_size_override("font_size", gross(23));
        for c in ["font_color", "caret_color"] {
            feld.add_theme_color_override(c, TINTE);
        }
        for art in ["normal", "focus"] {
            feld.add_theme_stylebox_override(art, &kasten("sprechblase", 9.));
        }
        let post = self.post.clone();
        feld.signals().text_changed().connect(move |t| post.borrow_mut().push(Wunsch::Name(t.to_string())));
        z.add_child(&feld);
        let w = self.knopf(bild("knopf", "wuerfel"), 50., false, "Einen Namen würfeln", Wunsch::Sag(String::new()));
        let (post, mut f, mut n) = (self.post.clone(), feld.clone(), welt.saat as usize + welt.tag() as usize);
        w.signals().pressed().connect(move || {
            n += 7;
            let t = texte::ORTE[n % texte::ORTE.len()];
            f.set_text(t);
            post.borrow_mut().push(Wunsch::Name(t.into()));
        });
        z.add_child(&w);
        v.add_child(&z);
        let mut plaetze = self.stapel(5);
        for i in 1..=3 {
            plaetze.add_child(&self.speicherplatz(i, breit, s.sicher == Some(i)));
        }
        v.add_child(&plaetze);
        v.add_child(&self.wortknopf("Laden", breit, Wunsch::Blatt(Some(Blatt::Laden))));
        v.add_child(&self.wortknopf("Mitwirkende", breit, Wunsch::Blatt(Some(Blatt::Namen))));
        v.add_child(&self.wortknopf("Zum Anfang", breit, Wunsch::Blatt(Some(Blatt::Titel))));
        let mut b = self.wortknopf("Beenden", breit, Wunsch::Ende);
        b.hinweis("Das Dorf wird vorher gesichert");
        v.add_child(&b);
        beide.add_child(&v);
        beide.add_child(&self.einstellungen(s));
        beide
    }
    pub(super) fn einstellungen(&self, s: Stand2) -> Gd<VBoxContainer> {
        let breit = (BLATTBREITE - 28.) / 2.;
        let halb = (breit - 8.) / 2.;
        let mut v = self.stapel(12);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        for (n, sinn, wert, was) in [
            ("ton", "Klänge", s.ton, Wunsch::Ton as fn(f32) -> Wunsch),
            ("plausch", "Stimmen: wer redet, ruft und jubelt", s.stimmen, Wunsch::Stimmen),
            ("musik", "Musik", s.musik, Wunsch::Musik),
        ] {
            let mut z = self.zeile(12);
            z.set_custom_minimum_size(Vector2::new(0., 42.));
            z.add_child(&self.bild(bild("knopf", n), 38., sinn));
            z.add_child(&self.regler(wert, was));
            v.add_child(&z);
        }
        let viertel = (breit - 24.) / 4.;
        let mut z = vec![];
        for (i, (t, was)) in [
            ("Vollbild", "Das Dorf und sonst nichts"),
            ("Groß", "Ein Fenster, so groß es geht"),
            ("Mittel", "Ein Fenster, vier Fünftel vom Schirm"),
            ("Klein", "Ein kleines Fenster. Daneben passt noch Arbeit"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut b = self.schalter(t, viertel, s.fenster == i, was, Wunsch::Fenster(i));
            b.add_theme_font_size_override("font_size", gross(17).min(20));
            self.schmal(&mut b, s.fenster == i);
            z.push(b);
        }
        v.add_child(&self.gleich(4, z));
        let g = vec![
            self.schalter("Lichtschein", halb, s.schein, "Feuer und Laternen leuchten weicher", Wunsch::Schein),
            self.schalter("Wendelin redet", halb, s.vogt, "Von selbst, oder nur auf Zuruf", Wunsch::Vogt),
            self.schalter("Blut", halb, s.blut, "Im Kampf", Wunsch::Blut),
            self.schalter("Fortgeschritten", halb, s.fortgeschritten, "Was die wenigsten brauchen", Wunsch::Fortgeschritten),
        ];
        v.add_child(&self.gleich(2, g));
        let drittel = (breit - 16.) / 3.;
        let mut z = vec![];
        for (i, px) in [18, 23, 29].into_iter().enumerate() {
            let mut b = self.schalter("Aa", drittel, s.schrift == i, "Schrift", Wunsch::Schrift(i));
            b.add_theme_font_size_override("font_size", px);
            z.push(b);
        }
        v.add_child(&self.gleich(3, z));
        let mut z = vec![];
        for (i, (t, was)) in
            [("Schlicht", "Harte Schatten. Für kleine Rechner"), ("Schön", "Weiche Schatten"), ("Prächtig", "Feinste Schatten, dunkle Winkel")].into_iter().enumerate()
        {
            z.push(self.schalter(t, drittel, s.grafik == i, was, Wunsch::Grafik(i)));
        }
        v.add_child(&self.gleich(3, z));
        let z = [("Flinke Kanten", "So läuft es am ruhigsten", false), ("Feine Kanten", "Schärfer, auch in schneller Fahrt. Dafür läuft es etwas langsamer", true)];
        let z = z.map(|(t, was, voll)| self.schalter(t, halb, s.volle_kanten == voll, was, Wunsch::Kanten(voll)));
        v.add_child(&self.gleich(2, z.into()));
        if s.fortgeschritten {
            let sichert = if s.tempo < 0. { "" } else { " Dein Dorf wird vorher gesichert." };
            let mut m = self.wortknopf("Leistung messen", halb, Wunsch::Messen(false));
            m.hinweis(&umbrich(&format!(
                "Dauert {}. Eine große Stadt bei Tag, Nacht und Regen, dreißig gegen dreißig, dann verschwinden kurz einzelne Teile vom Bild: So zeigt sich, was sie kosten.{sichert} Version {}.",
                crate::messung::dauert(false),
                env!("CARGO_PKG_VERSION")
            )));
            let mut d = self.wortknopf("Dauerlauf", halb, Wunsch::Messen(true));
            d.hinweis(&umbrich(&format!("Dauert {}. Fliegt immer dieselbe Runde und achtet darauf, ob etwas langsamer wird.{sichert}", crate::messung::dauert(true))));
            let mut alle = vec![m, d];
            if crate::zeichenfaden::moeglich() {
                let was = "Das Bild wird auf einem eigenen Kern vorbereitet. Gilt ab dem nächsten Start, noch in der Erprobung";
                alle.push(self.schalter("Mehr Kerne", halb, s.zeichenfaden, was, Wunsch::Zeichenfaden));
            }
            alle.push(self.schalter("Kamera bebt", halb, s.beben, "Die Ramme am Tor, ein Baum, der fällt", Wunsch::Beben));
            // Only there do two fingers arrive as two fingers, elsewhere they are a wheel already.
            if Os::singleton().has_feature("macos") || DisplayServer::singleton().get_name() == "Wayland" || Os::singleton().has_environment("WISCHT") {
                let was = "Aus: Wischen schiebt das Tal. An: Es holt heran, wie ein Mausrad. Gut für die Magic Mouse";
                alle.push(self.schalter("Wischen zoomt", halb, s.wischt_nah, was, Wunsch::Wischen));
            }
            // With an odd number the measuring takes a whole row, so that no switch is left alone.
            if alle.len() % 2 == 1 {
                v.add_child(&alle.remove(0));
            }
            v.add_child(&self.gleich(2, alle));
        }
        v
    }
    /// Buttons side by side, all of one width, from edge to edge.
    fn gleich(&self, spalten: i32, alle: Vec<Gd<Button>>) -> Gd<GridContainer> {
        let mut g = self.raster(spalten, 8);
        for mut b in alle {
            b.set_h_size_flags(SizeFlags::EXPAND_FILL);
            g.add_child(&b);
        }
        g
    }
    /// The first line large, then the flight, and beside each other what the single parts of a picture cost.
    pub(super) fn messblatt(&self, t: &str) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        let mut teile = t.split("\n\n");
        let mut oben = self.stapel(2);
        for (i, z) in teile.next().unwrap_or("").lines().enumerate() {
            oben.add_child(&if i == 0 { self.titel(z, 34, false) } else { self.text(z, 18, false) });
        }
        v.add_child(&oben);
        let mut z = self.zeile(34);
        // How long the loading took only stands in the text to send.
        for t in teile.take_while(|t| !t.starts_with("Strecke")).take(2) {
            let mut s = self.stapel(4);
            let mut g = self.raster(2, 2);
            g.add_theme_constant_override("h_separation", 22);
            for (i, t) in t.lines().enumerate() {
                if i == 0 {
                    s.add_child(&self.text(t, 17, false));
                } else if let Some((was, zahl)) = t.rsplit_once(' ') {
                    let mut l = self.text(was, 15, false);
                    l.set_h_size_flags(SizeFlags::EXPAND_FILL);
                    g.add_child(&l);
                    let mut l = self.text(zahl, 15, false);
                    l.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
                    g.add_child(&l);
                }
            }
            s.add_child(&g);
            z.add_child(&s);
        }
        v.add_child(&z);
        let mut z = self.zeile(14);
        z.add_child(&self.wortknopf("Datei zeigen", 200., Wunsch::Messdatei));
        let mut l = self.satz("Zum Verschicken. Derselbe Text liegt auch in der Zwischenablage.", 17, 330.);
        l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&l);
        v.add_child(&z);
        v
    }
}
