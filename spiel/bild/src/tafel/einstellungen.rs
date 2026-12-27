//! The pause, the settings and the sheet of measurements.
use super::*;

/// How high one line is.
const ZEILE: f32 = 48.;
/// What it is about, what that means, and what one can choose.
type Einstellzeile = (&'static str, String, Gd<Control>);
fn prozent(v: f32) -> String {
    format!("{:.0} %", v * 100.)
}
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
        plaetze.add_child(&self.titel("Speichern", 21, false));
        for i in 1..=3 {
            plaetze.add_child(&self.speicherplatz(i, breit, s.sicher == Some(i)));
        }
        v.add_child(&plaetze);
        beide.add_child(&v);
        let mut v = self.stapel(10);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        for (t, w) in [
            ("Weiterspielen", Wunsch::Blatt(None)),
            ("Einstellungen", Wunsch::Blatt(Some(Blatt::Einstellungen))),
            ("Laden", Wunsch::Blatt(Some(Blatt::Laden))),
            ("Mitwirkende", Wunsch::Blatt(Some(Blatt::Namen))),
            ("Zum Anfang", Wunsch::Blatt(Some(Blatt::Titel))),
        ] {
            v.add_child(&self.wortknopf(t, breit, w));
        }
        let mut b = self.wortknopf("Beenden", breit, Wunsch::Ende);
        b.hinweis("Das Dorf wird vorher gesichert");
        v.add_child(&b);
        beide.add_child(&v);
        beide
    }
    /// Four short pages instead of one long one. On each line stands what it is about, and beside it what one can choose.
    pub(super) fn einstellungen(&self, s: Stand2) -> Gd<VBoxContainer> {
        let mut v = self.stapel(14);
        let seiten =
            [("Bild", "Fenster, Schatten und Schrift"), ("Ton", "Klänge, Stimmen und Musik"), ("Spiel", "Wendelin, Kamera und Kampf"), ("Technik", "Messen und Ausprobieren")];
        let viertel = (BLATTBREITE - 24.) / 4.;
        let alle = seiten.iter().enumerate().map(|(i, (t, was))| self.schalter(t, viertel, s.reiter == i, was, Wunsch::Reiter(i))).collect();
        v.add_child(&self.gleich(4, alle));
        let mut r = self.rahmen("sprechblase", 20.);
        let mut z = self.stapel(6);
        // The longest page tells how high all of them are, or the sheet would jump under the mouse.
        z.set_custom_minimum_size(Vector2::new(BLATTBREITE - 40., 5. * ZEILE * SCHRIFT.get() + 4. * 21.));
        let zeilen = match s.reiter {
            0 => self.bildseite(s),
            1 => self.tonseite(s),
            2 => self.spielseite(s),
            _ => self.technikseite(s),
        };
        for (i, (t, was, k)) in zeilen.into_iter().enumerate() {
            if i > 0 {
                let mut strich = ColorRect::new_alloc();
                strich.set_color(Color::from_rgba(0.36, 0.24, 0.12, 0.22));
                strich.set_custom_minimum_size(Vector2::new(0., 1.));
                strich.set_mouse_filter(MouseFilter::IGNORE);
                z.add_child(&strich);
            }
            let mut reihe = self.zeile(16);
            reihe.set_custom_minimum_size(Vector2::new(0., ZEILE * SCHRIFT.get()));
            let mut l = self.titel(t, 21, false);
            l.set_custom_minimum_size(Vector2::new(BLATTBREITE * 0.33, 0.));
            self.sag(&l.clone().upcast(), &umbrich(&was));
            reihe.add_child(&l);
            reihe.add_child(&k);
            z.add_child(&reihe);
        }
        r.add_child(&z);
        v.add_child(&r);
        v
    }
    fn bildseite(&self, s: Stand2) -> Vec<Einstellzeile> {
        let fenster = [
            ("Vollbild", "Das Dorf und sonst nichts"),
            ("Groß", "Ein Fenster, so groß es geht"),
            ("Mittel", "Ein Fenster, vier Fünftel vom Schirm"),
            ("Klein", "Ein kleines Fenster. Daneben passt noch Arbeit"),
        ];
        let grafik = [("Schlicht", "Harte Schatten. Für kleine Rechner"), ("Schön", "Weiche Schatten"), ("Prächtig", "Feinste Schatten, dunkle Winkel")];
        let kanten = [("Glatt", "So läuft es am ruhigsten"), ("Sehr glatt", "Auch in schneller Fahrt. Dafür läuft es etwas langsamer")];
        let mut schrift = self.wahl([("Aa", "Klein"), ("Aa", "Mittel"), ("Aa", "Groß")], s.schrift, Wunsch::Schrift);
        for (mut b, px) in schrift.get_children().iter_shared().filter_map(|b| b.try_cast::<Button>().ok()).zip([18, 23, 29]) {
            b.add_theme_font_size_override("font_size", px);
        }
        schrift.set_h_size_flags(SizeFlags::EXPAND_FILL);
        vec![
            ("Fenster", "Wie viel vom Schirm das Spiel bekommt".into(), self.wahl(fenster, s.fenster, Wunsch::Fenster).upcast()),
            ("Schatten", "Je feiner, desto mehr hat der Rechner zu tun".into(), self.wahl(grafik, s.grafik, Wunsch::Grafik).upcast()),
            ("Kanten", "Wie glatt Dächer, Balken und Zäune gezeichnet sind".into(), self.wahl(kanten, s.volle_kanten as usize, |i| Wunsch::Kanten(i == 1)).upcast()),
            ("Schrift", "Wie groß die Schrift ist".into(), schrift.upcast()),
            ("Lichtschein", "Feuer und Laternen leuchten weicher".into(), self.riegel(s.schein, Wunsch::Schein).upcast()),
        ]
    }
    fn tonseite(&self, s: Stand2) -> Vec<Einstellzeile> {
        [
            ("Klänge", "Hämmer, Tiere, Wind und Regen", s.ton, Wunsch::Ton as fn(f32) -> Wunsch),
            ("Stimmen", "Wer redet, ruft und jubelt", s.stimmen, Wunsch::Stimmen),
            ("Musik", "Die Lieder", s.musik, Wunsch::Musik),
        ]
        .map(|(t, was, wert, w)| {
            let mut z = self.zeile(14);
            z.set_h_size_flags(SizeFlags::EXPAND_FILL);
            let r = self.regler(wert, w);
            let mut l = self.titel(&prozent(wert), 20, false);
            l.set_custom_minimum_size(Vector2::new(64. * SCHRIFT.get(), 0.));
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
            let mut zahl = l.clone();
            r.signals().value_changed().connect(move |v| zahl.set_text(&prozent(v as f32)));
            z.add_child(&r);
            z.add_child(&l);
            (t, was.into(), z.upcast())
        })
        .into()
    }
    fn spielseite(&self, s: Stand2) -> Vec<Einstellzeile> {
        let mut alle: Vec<Einstellzeile> = vec![
            ("Wendelin redet", "An: Er meldet sich von selbst. Aus: nur auf Zuruf".into(), self.riegel(s.vogt, Wunsch::Vogt).upcast()),
            ("Blut", "Im Kampf".into(), self.riegel(s.blut, Wunsch::Blut).upcast()),
            ("Kamera bebt", "Wenn die Ramme ans Tor schlägt oder ein Baum fällt".into(), self.riegel(s.beben, Wunsch::Beben).upcast()),
        ];
        // Only there do two fingers arrive as two fingers, elsewhere they are a wheel already.
        if Os::singleton().has_feature("macos") || DisplayServer::singleton().get_name() == "Wayland" || Os::singleton().has_environment("WISCHT") {
            let was = "Mit zwei Fingern übers Land schieben oder heran und zurück. Heran ist gut für die Magic Mouse";
            let w = self.wahl([("Schiebt", "Wischen schiebt das Tal"), ("Holt heran", "Wischen holt heran, wie ein Mausrad")], s.wischt_nah as usize, |_| Wunsch::Wischen);
            alle.push(("Wischen", was.into(), w.upcast()));
        }
        alle
    }
    fn technikseite(&self, s: Stand2) -> Vec<Einstellzeile> {
        let sichert = if s.tempo < 0. { "" } else { " Dein Dorf wird vorher gesichert." };
        let knopf = |t: &str, w: Wunsch| {
            let mut b = self.wortknopf(t, 220., w);
            b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            b.upcast::<Control>()
        };
        let mut alle: Vec<Einstellzeile> = vec![
            (
                "Leistung messen",
                format!(
                    "Eine große Stadt bei Tag, Nacht und Regen, dreißig gegen dreißig, dann verschwinden kurz einzelne Teile vom Bild: So zeigt sich, was sie kosten.{sichert} Fassung {}.",
                    env!("CARGO_PKG_VERSION")
                ),
                knopf(&format!("Los, {}", crate::messung::dauert(false)), Wunsch::Messen(false)),
            ),
            (
                "Dauerlauf",
                format!("Fliegt immer dieselbe Runde und achtet darauf, ob etwas langsamer wird.{sichert}"),
                knopf(&format!("Los, {}", crate::messung::dauert(true)), Wunsch::Messen(true)),
            ),
        ];
        let was = if landschaft::vorab::zwischenbilder_moeglich() {
            "Das Spiel malt nur jedes zweite Bild, das dazwischen errechnet der Mac"
        } else {
            "Das Spiel malt halb so viele Bilder"
        };
        let aus = ("Aus", "Immer alle Bilder");
        let wahl = if s.akku {
            self.wahl([aus, ("Auf Akku", "Sobald das Kabel ab ist"), ("Immer", "Auch am Kabel. Der Rechner bleibt kühler")], s.strom, Wunsch::Strom)
        } else {
            self.wahl([aus, ("An", "Der Rechner bleibt kühler und leiser")], (s.strom == 2) as usize, |i| Wunsch::Strom(2 * i))
        };
        alle.insert(0, ("Strom sparen", was.into(), wahl.upcast()));
        if crate::zeichenfaden::moeglich() {
            let was = "Das Bild wird auf einem eigenen Kern vorbereitet. Gilt ab dem nächsten Start, noch in der Erprobung";
            alle.push(("Rechner ausreizen", was.into(), self.riegel(s.zeichenfaden, Wunsch::Zeichenfaden).upcast()));
        }
        alle
    }
    /// One of a few, side by side.
    fn wahl<const N: usize>(&self, worte: [(&str, &str); N], jetzt: usize, was: impl Fn(usize) -> Wunsch) -> Gd<GridContainer> {
        let alle = worte.into_iter().enumerate().map(|(i, (t, sinn))| {
            let mut b = self.schalter(t, 60., jetzt == i, sinn, was(i));
            b.add_theme_font_size_override("font_size", gross(17).min(21));
            self.schmal(&mut b, jetzt == i);
            b
        });
        let mut g = self.gleich(N as i32, alle.collect());
        g.set_h_size_flags(SizeFlags::EXPAND_FILL);
        g.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        g
    }
    /// On or off: a bolt that is pushed across.
    fn riegel(&self, an: bool, w: Wunsch) -> Gd<Button> {
        const G: Vector2 = Vector2::new(74., 36.);
        let mut b = Button::new_alloc();
        b.set_custom_minimum_size(G);
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        self.verdrahte(&mut b, "knopf", w);
        let flaeche = |c: Color, rund: i32, rand: Color| {
            let mut k = StyleBoxFlat::new_gd();
            k.set_bg_color(c);
            k.set_corner_radius_all(rund);
            k.set_border_width_all(2);
            k.set_border_color(rand);
            k
        };
        let rand = Color::from_rgb(0.24, 0.15, 0.07);
        let bahn = if an { Color::from_rgb(0.42, 0.52, 0.22) } else { Color::from_rgb(0.55, 0.45, 0.32) };
        for art in ["normal", "pressed"] {
            b.add_theme_stylebox_override(art, &flaeche(bahn, 18, rand));
        }
        b.add_theme_stylebox_override("hover", &flaeche(bahn.lightened(0.12), 18, rand));
        let mut k = Panel::new_alloc();
        k.add_theme_stylebox_override("panel", &flaeche(Color::from_rgb(0.96, 0.87, 0.66), 14, rand));
        k.set_mouse_filter(MouseFilter::IGNORE);
        k.set_size(Vector2::new(28., 28.));
        k.set_position(Vector2::new(if an { G.x - 32. } else { 4. }, 4.));
        b.add_child(&k);
        b.hinweis(if an { "An" } else { "Aus" });
        b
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
