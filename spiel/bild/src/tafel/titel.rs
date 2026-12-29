//! Before and after a village: the first screen, the saves, the three valleys, the year and the end.
use super::*;
use regeln::gruendung::{Aufbruch, Kiste};

thread_local! {
    /// What somebody has written on the cards of the valleys.
    static TAUFE: std::cell::RefCell<std::collections::HashMap<u64, String>> = Default::default();
    /// Which two crates go on the cart.
    static KISTEN: std::cell::Cell<[Kiste; 2]> = const { std::cell::Cell::new([Kiste::Essen, Kiste::Bretter]) };
    /// Without letters of feud. Stands on the neighbours as they are; the rules ask once more when the first letter would come.
    static FRIEDLICH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// On which card somebody is writing.
    static SCHREIBT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}
/// How the village in this valley will be called.
pub fn taufname(saat: u64) -> String {
    TAUFE.with_borrow(|n| n.get(&saat).map(|t| t.trim().to_string())).filter(|t| !t.is_empty()).unwrap_or_else(|| texte::ortsname(saat).into())
}
pub(super) fn kisten() -> [Kiste; 2] {
    KISTEN.get()
}
/// Who sets out for this valley, and with what.
pub fn aufbruch(saat: u64) -> Aufbruch {
    Aufbruch { kisten: kisten(), friedlich: FRIEDLICH.get(), ..Aufbruch::vorschlag(saat) }
}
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
                z.add_child(&self.text(&texte::datum(k.tag), 17, true));
                format!("Willst du Platz {i} überschreiben? Dort liegt ein Dorf mit {} Einwohnern vom {}.", k.leute, crate::wann(i))
            }
            None if crate::ablage().gibt_es(i) => {
                z.add_child(&self.text("Diese Seite ist zerrissen", 18, true));
                format!("Willst du Platz {i} überschreiben? Der bisherige Spielstand lässt sich nicht lesen.")
            }
            None => {
                let mut l = self.text(&format!("Platz {i} ist frei"), 18, true);
                l.set_modulate(Color::from_rgba(1., 1., 1., 0.75));
                l.set_custom_minimum_size(Vector2::new(0., 38.));
                l.set_vertical_alignment(godot::global::VerticalAlignment::CENTER);
                z.add_child(&l);
                "Klick hier, um dein Dorf auf diesem Platz zu speichern.".into()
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
            z.add_child(&self.text(&texte::datum(k.tag), 19, true));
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
        let mut t = self.stapel(2);
        t.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let letzter = regeln::kalender::im_jahre(j.jahr, 0).saturating_sub(1);
        t.add_child(&self.text(&format!("{} bis {}", texte::datum(j.seit), texte::datum(letzter)), 16, false));
        t.add_child(&self.satz(spruch, 19, 430.));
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
            let zeit = ["fruehling", "sommer", "herbst", "winter"][regeln::kalender::jahreszeit(k.tag) as usize];
            let mut b = self.bild(bild("zeit", zeit), 34., &format!("Das war {}.", regeln::kalender::Datum::von(k.tag).kurz()));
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
            if an { "Wendelin liest zu Neujahr vor. Klick hier, um das Vorlesen auszuschalten." } else { "Klick hier, damit Wendelin zu Neujahr wieder vorliest." },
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
            s.add_child(&self.text(&format!("Zuletzt gesichert: {}", texte::datum(k.tag)), 17, false));
        }
        z.add_child(&s);
        v.add_child(&z);
        for (wort, w, hinweis) in [
            ("Noch mal versuchen", Wunsch::Nochmal, "Mach erst Platz, dann klick hier"),
            ("Hierbleiben", Wunsch::Blatt(None), "Es ist noch alles da"),
            ("Ohne Sicherung weiter", Wunsch::Ohne, "Du verlierst den Fortschritt seit dem letzten Speichern."),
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
            ("zeit", "sommer", welt.jahr() + 1, "Jahre seit dem 1. April 1404"),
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
    /// The name the village will have: thrown already, to be written over, or thrown again.
    fn taufzeile(&self, saat: u64) -> Gd<HBoxContainer> {
        let mut o = self.zeile(6);
        let feld = self.schreibfeld(&taufname(saat), 21, "So heißt dein Dorf. Klick hinein und schreib, was du willst.");
        // The cards are laid out anew when a map is painted: whoever is writing goes on writing.
        let hier = SCHREIBT.get().filter(|&s| s == saat);
        feld.signals().text_changed().connect(move |t| {
            TAUFE.with_borrow_mut(|n| n.insert(saat, t.to_string()));
        });
        feld.signals().focus_entered().connect(move || SCHREIBT.set(Some(saat)));
        feld.signals().text_submitted().connect(move |_| SCHREIBT.set(None));
        if hier.is_some() {
            let mut f = feld.clone();
            feld.signals().ready().connect(move || {
                f.grab_focus();
                f.deselect();
                let ende = f.get_text().len() as i32;
                f.set_caret_column(ende);
            });
        }
        let w = self.knopf(bild("knopf", "wuerfel"), 42., false, "Einen anderen Namen würfeln", Wunsch::Sag(String::new()));
        let mut f = feld.clone();
        w.signals().pressed().connect(move || {
            let jetzt = f.get_text().to_string();
            let i = texte::ORTE.iter().position(|o| *o == jetzt).unwrap_or(saat as usize % texte::ORTE.len());
            let t = texte::ORTE[(i + 7) % texte::ORTE.len()];
            f.set_text(t);
            TAUFE.with_borrow_mut(|n| n.insert(saat, t.into()));
        });
        o.add_child(&feld);
        o.add_child(&w);
        o
    }
    /// The cart is loaded: two crates of four go along, and a click changes one for another.
    fn kistenwahl(&self) -> Gd<HBoxContainer> {
        let mut z = self.zeile(12);
        z.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&self.bild(bild("knopf", "karre"), 44., ""));
        z.add_child(&self.titel(&format!("Aufbruch am {}. Zwei Kisten kommen mit:", texte::GRUENDUNGSTAG), 20, false));
        for k in Kiste::ALLE {
            let (zeichen, wort) = match k {
                Kiste::Essen => (Ware::Salzfisch, "Essen"),
                Kiste::Bretter => (Ware::Bretter, "Bretter"),
                Kiste::Werkzeug => (Ware::Werkzeug, "Werkzeug"),
                Kiste::Saatkorn => (Ware::Korn, "Korn"),
            };
            let drin = k.inhalt().iter().map(|(w, n)| format!("{n} {}", w.name())).collect::<Vec<_>>().join(", ");
            let b = self.knopf(ware(zeichen), 54., kisten().contains(&k), &format!("{wort}: {drin}"), Wunsch::Sag(String::new()));
            b.signals().pressed().connect(move || {
                let mut a = Aufbruch { kisten: kisten(), ..Aufbruch::vorschlag(0) };
                a.lade(k);
                KISTEN.set(a.kisten);
            });
            z.add_child(&b);
        }
        // Small, and already set: nobody has to decide about this before there is a village.
        let friedlich = FRIEDLICH.get();
        let (zeichen, wort) = if friedlich {
            ("ja", "Friedlich: Die Nachbarn handeln und heiraten, aber sie schicken keinen Fehdebrief. Klick hier für ein Spiel mit Gegnern.")
        } else {
            ("wache", "Mit Gegnern: Später kann ein Nachbar Streit suchen, im ersten halben Jahr nie. Klick hier für ein friedliches Spiel.")
        };
        z.add_child(&self.luft());
        let b = self.knopf(bild("knopf", zeichen), 38., false, wort, Wunsch::Sag(String::new()));
        b.signals().pressed().connect(move || FRIEDLICH.set(!friedlich));
        z.add_child(&b);
        z.add_child(&self.text(if friedlich { "Friedlich" } else { "Mit Gegnern" }, 17, false));
        z
    }
    /// Three valleys side by side: a look from above, and what is plenty there or scarce.
    pub(super) fn taeler(&self, saat: u64) -> Gd<VBoxContainer> {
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
            s.add_child(&self.taufzeile(saat));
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
        v.add_child(&self.kistenwahl());
        let mut b = self.wortknopf("Andere Täler zeigen", 300., Wunsch::Wuerfeln);
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        v.add_child(&b);
        v
    }
    /// Who made it, and under which licence.
    pub(super) fn namen(&self) -> (Gd<ScrollContainer>, Gd<Control>) {
        let mut rolle = ScrollContainer::new_alloc();
        rolle.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        let mut v = self.stapel(18);
        v.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN, 0.));
        v.add_child(&self.titel("Ein Spiel von Unclutter", 25, false));
        let innen = BLATTBREITE - ROLLBALKEN;
        let mut g = self.raster(2, 12);
        let breit = (innen - 12.) / 2.;
        for (icon, was, wer, dazu) in [
            ("plausch", "Wendelins Stimme", "ElevenLabs", "Gesprochen von „Callum“, einer künstlichen Stimme. elevenlabs.io"),
            ("fest", "Rufe und Jubel", "Qwen3-TTS", "Künstliche Stimmen, die keinem Menschen gehören"),
            ("musik", "Musik", "Eigene Stücke", "Gespielt auf Instrumenten von Versilian Studios"),
            ("ton", "Klänge", "Gravity Sound, Work With Sounds", "Felix Blume, Diana Tudor, Piotrek Zyla und viele mehr. Alle stehen unten bei den Lizenzen"),
            ("leute", "Menschen", "MakeHuman", "Ihre Körper sind nach diesem freien Modell geformt"),
            ("buch", "Schriften", "Alegreya, Source Sans 3", "Von Huerta Tipográfica und von Adobe"),
            ("bauen", "Technik", "Godot und Rust", "Verbunden durch gdext, godot-rust.github.io"),
        ] {
            let mut r = self.rahmen("sprechblase", 12.);
            r.set_custom_minimum_size(Vector2::new(breit, 0.));
            let mut z = self.zeile(14);
            z.add_child(&self.bild(bild("knopf", icon), 44., ""));
            let mut s = self.stapel(0);
            s.add_child(&self.text(was, 15, false));
            s.add_child(&self.titel(wer, 21, false));
            s.add_child(&self.satz(dazu, 15, (breit - 90.) / SCHRIFT.get()));
            z.add_child(&s);
            r.add_child(&z);
            g.add_child(&r);
        }
        v.add_child(&g);
        let mut l = self.stapel(8);
        l.add_child(&self.titel("Lizenzen", 24, false));
        for (t, wie, datei) in [
            ("Auenwacht", "MIT", "Auenwacht"),
            ("Klänge und Stimmen", "CC BY, gemeinfrei", "Klang"),
            ("Godot", "MIT", ""),
            ("Rust und seine Bausteine", "MIT, Apache 2.0, MPL 2.0", "Rust"),
            ("Alegreya", "SIL Open Font License", "Alegreya"),
            ("Source Sans 3", "SIL Open Font License", "SourceSans3"),
        ] {
            l.add_child(&self.lizenz(t, wie, datei, innen));
        }
        v.add_child(&l);
        rolle.add_child(&v);
        (rolle, v.upcast())
    }
    /// One line; a click unrolls the text below it. It is only read then, for some of them are long.
    fn lizenz(&self, t: &str, wie: &str, datei: &'static str, breit: f32) -> Gd<VBoxContainer> {
        let mut v = self.stapel(6);
        let mut z = self.zeile(12);
        let mut pfeil = self.bild(bild("knopf", "rechts"), 22., "");
        pfeil.set_pivot_offset(Vector2::splat(11.));
        z.add_child(&pfeil);
        let mut l = self.titel(t, 19, false);
        l.set_h_size_flags(SizeFlags::EXPAND_FILL);
        z.add_child(&l);
        z.add_child(&self.text(wie, 15, false));
        let mut b = self.zeilenknopf(&mut z, breit, Wunsch::Sag(String::new()));
        b.hinweis("Lizenz lesen");
        v.add_child(&b);
        let (werk, mut unten) = (self.clone(), v.clone());
        b.signals().pressed().connect(move || {
            if let Some(mut s) = unten.try_get_node_as::<Control>("text") {
                let zu = s.is_visible();
                s.set_visible(!zu);
                pfeil.set_rotation(if zu { 0. } else { std::f32::consts::FRAC_PI_2 });
                return;
            }
            pfeil.set_rotation(std::f32::consts::FRAC_PI_2);
            let text = if datei.is_empty() {
                Engine::singleton().get_license_text().to_string()
            } else {
                godot::tools::GFile::open(&format!("res://lizenzen/{datei}.txt"), file_access::ModeFlags::READ)
                    .ok()
                    .and_then(|mut f| f.read_as_gstring_entire().ok())
                    .map_or(String::new(), |t| t.to_string())
            };
            let mut s = werk.stapel(10);
            s.set_name("text");
            // One label per paragraph block keeps long texts quick.
            for stueck in text.split("\n\n") {
                s.add_child(&werk.satz(stueck.trim(), 15, (breit - 20.) / SCHRIFT.get()));
            }
            unten.add_child(&s);
        });
        v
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
