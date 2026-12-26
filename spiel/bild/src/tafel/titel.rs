//! Before and after a village: the first screen, the saves, the three valleys, the year and the end.
use super::*;

impl Werk {
    /// A place to save to, written like the rows one loads from.
    pub(super) fn speicherplatz(&self, i: u32, breit: f32, gefragt: bool) -> Gd<Button> {
        let k = crate::ablage().kopf(i);
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("knopf", "speichern"), 28., ""));
        let hinweis = match &k {
            Some(k) => {
                z.add_child(&self.bild(bild("rang", &k.rang), 38., ""));
                // The sign of the question needs room, the sheet must not grow under the mouse.
                let platz = breit * if gefragt { 0.31 } else { 0.4 };
                let mut n = self.passend(self.titel(&k.name, 20, true), platz);
                n.set_custom_minimum_size(Vector2::new(platz, 0.));
                z.add_child(&n);
                z.add_child(&self.text(&texte::datum(k.tag, k.jahr), 17, true));
                format!("Platz {i} überschreiben? Da wohnen schon {} Leute, gesichert am {}.", k.leute, crate::wann(i))
            }
            None if crate::ablage().gibt_es(i) => {
                z.add_child(&self.text("Diese Seite ist zerrissen", 18, true));
                format!("Platz {i} überschreiben? Da liegt ein Dorf, das ich nicht lesen kann.")
            }
            None => {
                let mut l = self.text(&format!("Platz {i} ist frei"), 18, true);
                l.set_modulate(Color::from_rgba(1., 1., 1., 0.75));
                l.set_custom_minimum_size(Vector2::new(0., 38.));
                l.set_vertical_alignment(godot::global::VerticalAlignment::CENTER);
                z.add_child(&l);
                "Ein Klick sichert dieses Dorf hier.".into()
            }
        };
        if gefragt {
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("grund", "fehlt"), 28., ""));
        }
        stumm(&z.clone().upcast());
        let mut b = self.zeilenknopf(&mut z, breit, Wunsch::Speichern(i));
        b.hinweis(&umbrich(&hinweis));
        b
    }
    /// Every saved village: its rank, its name, how many live there, and when it was left.
    pub(super) fn staende(&self) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        for i in crate::ablage().belegt() {
            let platz = match i {
                crate::ablage::LAUFENDES => "Zuletzt gespielt".to_string(),
                crate::ablage::VORIGES => "Das Dorf davor".into(),
                1..=3 => format!("Gesichert unter {i}"),
                _ => "Zur Seite gelegt".into(),
            };
            let Some(k) = crate::ablage().kopf(i) else {
                // Half a file is still a file: better a torn page than a village that is suddenly gone.
                let mut z = self.zeile(12);
                z.add_child(&self.bild(bild("grund", "trauer"), 54., ""));
                z.add_child(&self.titel("Diese Seite ist zerrissen", 23, false));
                z.add_child(&self.luft());
                z.add_child(&self.text(&platz, 16, false));
                v.add_child(&z);
                continue;
            };
            let mut z = self.zeile(12);
            z.add_child(&self.bild(bild("rang", &k.rang), 54., ""));
            let mut n = self.stapel(0);
            n.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            n.set_custom_minimum_size(Vector2::new(230., 0.));
            n.add_child(&self.titel(&k.name, 23, true));
            n.add_child(&self.text(&platz, 16, true));
            z.add_child(&n);
            z.add_child(&self.bild(bild("knopf", "leute"), 28., ""));
            let mut l = self.text(&k.leute.to_string(), 20, true);
            l.set_custom_minimum_size(Vector2::new(36., 0.));
            z.add_child(&l);
            z.add_child(&self.text(&texte::datum(k.tag, k.jahr), 19, true));
            z.add_child(&self.luft());
            z.add_child(&self.text(&crate::wann(i), 17, true));
            stumm(&z.clone().upcast());
            v.add_child(&self.zeilenknopf(&mut z, BLATTBREITE, Wunsch::Laden(i)));
        }
        v
    }
    /// The last page of a village.
    /// Four numbers, how many we are now, and what one laughed about most.
    pub(super) fn jahresblatt(&self, welt: &Welt, an: bool) -> Option<Gd<VBoxContainer>> {
        let j = welt.jahrbuch.gelesen.as_ref()?;
        let mut v = self.stapel(14);
        let mut z = self.zeile(14);
        let (miene, spruch) = texte::jahresspruch(j);
        z.add_child(&self.bild(vogtbild(miene), 74., "Wendelin"));
        let mut t = self.satz(spruch, 19, 430.);
        t.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&t);
        v.add_child(&z);
        let mut z = self.zeile(12);
        let namen = |n: &[String], leer: &str| if n.is_empty() { leer.to_string() } else { texte::aufzaehlung(n) };
        let rest = j.ein - j.aus;
        for (o, n, zahl, wort, farbe) in [
            ("grund", "wiege", j.geboren.len().to_string(), format!("Geboren: {}", namen(&j.geboren, "keiner. Die Wiege steht bereit")), None),
            ("grund", "trauer", j.gestorben.len().to_string(), format!("Gestorben: {}", namen(&j.gestorben, "keiner. Ich habe zweimal gezählt")), None),
            ("knopf", "bauen", j.gebaut.len().to_string(), "Gebaut".to_string(), None),
            (
                "ware",
                "taler",
                format!("{}{}", if rest < 0 { "−" } else { "+" }, rest.abs()),
                format!("Eingenommen {}, ausgegeben {}", j.ein, j.aus),
                Some(if rest < 0 { SCHLECHT } else { GUT }),
            ),
        ] {
            let mut r = self.rahmen("sprechblase", 12.);
            let mut s = self.stapel(4);
            s.set_custom_minimum_size(Vector2::new(104., 0.));
            let mut b = self.bild(bild(o, n), 62., "");
            b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            s.add_child(&b);
            let mut l = self.text(&zahl, 30, false);
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            if let Some(f) = farbe {
                l.add_theme_color_override("font_color", f);
            }
            s.add_child(&l);
            r.add_child(&s);
            self.sag(&r.clone().upcast(), &wort);
            z.add_child(&r);
        }
        v.add_child(&z);
        // How the number of heads went, what else there was, and the newest houses.
        let mut z = self.zeile(9);
        let wort = format!("Vor einem Jahr waren wir {}, jetzt sind wir {}", j.koepfe[0], j.koepfe[1]);
        z.add_child(&self.bild(bild("knopf", "leute"), 36., &wort));
        z.add_child(&self.zahl(&format!("{} → {}", j.koepfe[0], j.koepfe[1]), 22, false, &wort));
        z.add_child(&self.luft());
        if j.streng {
            z.add_child(&self.bild(bild("grund", "eiszapfen"), 38., "Es war ein strenger Winter"));
        }
        if let Some((h, gut)) = j.fehde {
            let wort = format!("Fehde mit {}: {}", h.name(), if gut { "gewonnen" } else { "verloren" });
            z.add_child(&self.bild(bild("grund", WAPPEN[h as usize]), 40., &wort));
            z.add_child(&self.bild(bild("knopf", if gut { "ja" } else { "nein" }), 24., &wort));
        }
        let mut gebaut: Vec<(Art, usize)> = vec![];
        for a in &j.gebaut {
            match gebaut.iter_mut().find(|g| g.0 == *a) {
                Some(g) => g.1 += 1,
                None => gebaut.push((*a, 1)),
            }
        }
        gebaut.sort_by_key(|g| (std::cmp::Reverse(g.0.vorhaben()), g.1));
        for (a, n) in gebaut.into_iter().take(5) {
            let wort = if n > 1 { format!("{n} × {}", a.name()) } else { a.name().to_string() };
            z.add_child(&self.bild(baubild(a), 44., &wort));
            if n > 1 {
                z.add_child(&self.zahl(&n.to_string(), 18, false, &wort));
            }
        }
        v.add_child(&z);
        if let Some((k, t)) = j.komisch.as_ref().and_then(|k| Some((k, texte::komisch(k)?))) {
            let mut r = self.rahmen("sprechblase", 12.);
            let mut z = self.zeile(12);
            let kopf = match k.wer {
                Some((wer, g)) => bildnis(wer, g),
                None => match &k.was {
                    regeln::welt::Was::Fehde(h, _) => bild("grund", WAPPEN[*h as usize]),
                    _ => bild("grund", "wort"),
                },
            };
            z.add_child(&self.bild(kopf, 70., "Das Komischste vom ganzen Jahr"));
            let mut s = self.stapel(2);
            s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            s.add_child(&self.satz(&t, 20, 400.));
            z.add_child(&s);
            let zeit = ["fruehling", "sommer", "herbst", "winter"][(k.tag / regeln::JAHRESZEIT % 4) as usize];
            let mut b = self.bild(bild("zeit", zeit), 34., "Da war das");
            b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            z.add_child(&b);
            r.add_child(&z);
            v.add_child(&r);
        }
        let mut z = self.zeile(12);
        z.add_child(&self.knopf(
            bild("knopf", "nachlese"),
            46.,
            an,
            if an { "Wendelin liest zu Neujahr vor. Klick für Ruhe." } else { "Klick, dann liest Wendelin zu Neujahr wieder vor." },
            Wunsch::Jahresblatt,
        ));
        z.add_child(&self.luft());
        z.add_child(&self.wortknopf("Auf ein Neues!", 260., Wunsch::Blatt(None)));
        v.add_child(&z);
        Some(v)
    }
    /// It could not be saved. Nothing is lost as long as one stays.
    pub(super) fn ungesichert(&self, welt: &Welt, grund: crate::ablage::Fehler) -> Gd<VBoxContainer> {
        let mut v = self.stapel(16);
        let mut z = self.zeile(18);
        z.add_child(&self.bild(bild("grund", "fehlt"), 74., ""));
        let mut s = self.stapel(4);
        s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&self.satz(grund.wort(), 21, 400.));
        let da = crate::ablage().kopf(crate::ablage::LAUFENDES).filter(|k| (k.saat, k.kennung) == (welt.saat, welt.kennung));
        if let Some(k) = da {
            s.add_child(&self.text(&format!("Zuletzt gesichert: {}", texte::datum(k.tag, k.jahr)), 17, false));
        }
        z.add_child(&s);
        v.add_child(&z);
        for (wort, w, hinweis) in [
            ("Noch mal versuchen", Wunsch::Nochmal, "Mach erst Platz, dann klick hier"),
            ("Hierbleiben", Wunsch::Blatt(None), "Es ist noch alles da"),
            ("Ohne Sicherung weiter", Wunsch::Ohne, "Was seit dem letzten Sichern geschah, ist dann weg"),
        ] {
            let mut b = self.wortknopf(wort, 480., w);
            b.hinweis(hinweis);
            v.add_child(&b);
        }
        v
    }
    pub(super) fn ende(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let mut v = self.stapel(16);
        let mut z = self.zeile(18);
        z.add_child(&self.bild(bild("rang", &schluessel(welt.rang.name())), 96., ""));
        z.add_child(&self.satz(&texte::ende(welt), 20, 400.));
        v.add_child(&z);
        let mut z = self.zeile(26);
        for (o, n, zahl, wort) in [
            ("zeit", "sommer", welt.jahr() + 1, "Jahre"),
            ("knopf", "bauen", welt.bauten.iter().filter(|b| b.fertig() && !b.art.wehr() && !b.art.reihe()).count() as u32, "Häuser"),
            ("grund", "fest", welt.geschichte.feste, "Feste"),
            ("grund", "trauer", welt.geschichte.tote, "Gräber"),
        ] {
            let mut p = self.zeile(6);
            p.add_child(&self.bild(bild(o, n), 38., wort));
            p.add_child(&self.zahl(&zahl.to_string(), 24, false, wort));
            z.add_child(&p);
        }
        v.add_child(&z);
        let mut z = self.zeile(10);
        z.add_child(&self.wortknopf("Neues Dorf", 250., Wunsch::Blatt(Some(Blatt::Tal))));
        z.add_child(&self.wortknopf("Früherer Stand", 250., Wunsch::Blatt(Some(Blatt::Laden))));
        v.add_child(&z);
        v
    }
    /// Three valleys side by side: a look from above, and what is plenty there or scarce.
    pub(super) fn taeler(&self, saat: u64, kenner: bool) -> Gd<VBoxContainer> {
        let mut v = self.stapel(16);
        let mut z = self.zeile(18);
        for saat in regeln::tal::Talart::angebot(saat) {
            let mut r = self.rahmen("sprechblase", 12.);
            let mut s = self.stapel(10);
            // Still being painted: an hourglass on the parchment.
            let (karte, name, gaben) = fernes_tal(saat)
                .map_or((None, "…".into(), [Ware::Korn, Ware::Stamm, Ware::Eisen, Ware::Fisch].map(|w| (w, 0.))), |t| (Some(als_bild(&t.karte)), t.name, t.gaben));
            let mut k = self.knopf(karte.or_else(|| bild("lage", "wartet")), 290., false, "", Wunsch::Neu(saat));
            k.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            s.add_child(&k);
            s.add_child(&self.wortknopf(&name, 290., Wunsch::Neu(saat)));
            let mut o = self.zeile(8);
            o.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            o.add_child(&self.bild(bild("bau", "burg"), 30., ""));
            o.add_child(&self.titel(texte::ortsname(saat), 21, false));
            self.sag(&o.clone().upcast(), "So heißt dein Dorf. Im Menü kannst du es umtaufen.");
            s.add_child(&o);
            let mut g = self.raster(2, 14);
            for (w, n) in gaben {
                let mut p = self.zeile(8);
                p.add_child(&self.bild(ware(w), 34., ""));
                p.add_child(&self.balken(n, 90., 12., Color::from_rgb(1.15, 1., 0.55)));
                self.sag(&p.clone().upcast(), &format!("{}: So viel gibt das Tal her.", w.name()));
                g.add_child(&p);
            }
            s.add_child(&g);
            s.add_child(&self.satz(texte::talspruch(regeln::tal::Talart::aus_saat(saat)), 17, 290.));
            r.add_child(&s);
            z.add_child(&r);
        }
        v.add_child(&z);
        let mut z = self.zeile(18);
        z.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&self.wortknopf("Andere Täler zeigen", 300., Wunsch::Wuerfeln));
        let mut k = self.zeile(8);
        let hinweis = if kenner {
            "An: Du baust vom ersten Tag an alles, was der Rang erlaubt. Wendelin rät nur."
        } else {
            "Aus: Eins nach dem anderen, Wendelin führt dich. An: gleich alles bauen, was der Rang erlaubt."
        };
        k.add_child(&self.knopf(bild("knopf", "bauen"), 46., kenner, hinweis, Wunsch::Kenner));
        k.add_child(&self.schalter("Ich kenne das", 220., kenner, hinweis, Wunsch::Kenner));
        z.add_child(&k);
        v.add_child(&z);
        v
    }
    /// Who made it, and under which licence.
    pub(super) fn namen(&self) -> (Gd<ScrollContainer>, Gd<Control>) {
        let mut rolle = ScrollContainer::new_alloc();
        rolle.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        let mut v = self.stapel(18);
        v.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN, 0.));
        let godot = Engine::singleton().get_license_text().to_string();
        let lies = |n: &str| {
            godot::tools::GFile::open(&format!("res://lizenzen/{n}.txt"), file_access::ModeFlags::READ)
                .ok()
                .and_then(|mut f| f.read_as_gstring_entire().ok())
                .map_or(String::new(), |t| t.to_string())
        };
        let kurz = "Spielwerk: Godot, dazu Rust über gdext (MPL 2.0, github.com/godot-rust/gdext)\nKörper der Menschen: nach MakeHuman, CC0\nInstrumente: Versilian Studios, CC0\nRufe: Qwen3-TTS\nSchriften: Alegreya, Source Sans 3".to_string();
        for (t, text) in [
            ("Auenwacht", kurz),
            ("Klänge", lies("Klang")),
            ("Godot", godot),
            ("Auenwacht: Lizenz", lies("Auenwacht")),
            ("Alegreya", lies("Alegreya")),
            ("Source Sans 3", lies("SourceSans3")),
            ("Rust", lies("Rust")),
        ] {
            v.add_child(&self.titel(t, 26, false));
            // One label per paragraph block keeps long texts quick.
            for stueck in text.split("\n\n") {
                v.add_child(&self.satz(stueck.trim(), 16, (BLATTBREITE - ROLLBALKEN - 20.) / SCHRIFT.get()));
            }
        }
        rolle.add_child(&v);
        (rolle, v.upcast())
    }
    /// The name in the evening sky and a few boards beside it. The town behind is the picture.
    pub(super) fn titelblatt(&self, gross: Vector2) -> Gd<Control> {
        let mut alles = Control::new_alloc();
        alles.set_custom_minimum_size(gross);
        alles.set_mouse_filter(MouseFilter::IGNORE);
        // Dusk from the left, so that the letters stand out before any roof.
        let mut g = Gradient::new_gd();
        g.set_color(0, Color::from_rgba(0.05, 0.025, 0.02, 0.62));
        g.set_color(1, Color::from_rgba(0.05, 0.025, 0.02, 0.));
        let mut t = GradientTexture2D::new_gd();
        t.set_gradient(&g);
        let mut schatten = TextureRect::new_alloc();
        schatten.set_texture(&t);
        schatten.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
        schatten.set_mouse_filter(MouseFilter::IGNORE);
        schatten.set_size(Vector2::new((gross.x * 0.62).min(1000.), gross.y));
        alles.add_child(&schatten);
        crate::auftritt::abnehmen();
        crate::auftritt::haenge(&schatten.clone().upcast(), Vector2::ZERO);
        // The boards hang below the one with the name, each on the chains of the one before.
        let (oben, breit) = crate::auftritt::schildplatz(gross);
        let mut y = oben.y + breit * 0.4 + 16.;
        let mut zeile = |wort: &str, w: Wunsch| {
            let mut b = self.wortknopf(wort, 312., w);
            let g = Vector2::new(312., b.get_combined_minimum_size().y);
            b.set_size(g);
            for x in [0.14, 0.86] {
                let mut k = crate::auftritt::kette(Vector2::new(g.x * x, -26.), Vector2::new(g.x * x, 7.), 9.);
                k.set_draw_behind_parent(true);
                b.add_child(&k);
            }
            let ort = Vector2::new((oben.x - g.x * 0.5).round(), y.round());
            b.set_position(ort);
            y += g.y + 13.;
            crate::auftritt::haenge(&b.clone().upcast(), ort);
            alles.add_child(&b);
        };
        if !crate::ablage().belegt().is_empty() {
            zeile("Weiterspielen", Wunsch::Weiter);
            zeile("Neues Dorf", Wunsch::Blatt(Some(Blatt::Tal)));
            zeile("Laden", Wunsch::Blatt(Some(Blatt::Laden)));
        } else {
            zeile("Neues Dorf", Wunsch::Blatt(Some(Blatt::Tal)));
        }
        zeile("Einstellungen", Wunsch::Blatt(Some(Blatt::Einstellungen)));
        zeile("Mitwirkende", Wunsch::Blatt(Some(Blatt::Namen)));
        zeile("Beenden", Wunsch::Ende);
        alles
    }
}
