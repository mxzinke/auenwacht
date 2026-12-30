//! The sheet of another lord: his arms and family, what he is after, what he has and lacks, and how he stands with us and why.
use super::*;
use regeln::herrschaft::abhaengig::{Handel, LAST, TAGE};
use regeln::herrschaft::eroberung::Siegwahl;
use regeln::herrschaft::gedaechtnis::Tat;
use regeln::herrschaft::hochzeit::Mitgift;
use regeln::herrschaft::wesen::{Person, Trachten};
use regeln::herrschaft::{Herrschaft, Seite};
use regeln::leute::{Mensch, Wer};
use regeln::orte::Kenntnis;

/// The sign and the sentence for the deed that weighs most.
fn grund(t: Tat) -> (&'static str, &'static str, &'static str) {
    match t {
        Tat::Handel => ("knopf", "markt", "Sie handeln gern mit dir."),
        Tat::Geschenk => ("grund", "dank", "Über dein Geschenk freuen sie sich noch immer."),
        Tat::Hilfe => ("knopf", "leute", "Du hast ihnen geholfen, als sie dich brauchten."),
        Tat::Heirat => ("grund", "fest", "Eure Häuser sind durch eine Hochzeit verbunden."),
        Tat::Wort => ("grund", "wort", "Du hast dein Wort gehalten."),
        Tat::Wortbruch => ("grund", "wortbruch", "Du hast dein Wort gebrochen."),
        Tat::Drohung => ("grund", "angst", "Du hast ihnen gedroht."),
        Tat::Ueberfall => ("knopf", "dieb", "Du hast sie überfallen."),
        Tat::Brand => ("grund", "warm", "Deine Leute haben bei ihnen ein Haus angezündet."),
        Tat::Tote => ("grund", "trauer", "Einer von ihnen ist durch deine Leute gestorben."),
        Tat::Eroberung => ("knopf", "karte", "Du hast ihnen Land abgenommen."),
        Tat::Unrecht => ("knopf", "karte", "Du hast ihnen Land genommen, auf das du kein Recht hattest."),
        Tat::Neid => ("grund", "groll", "Du wirst ihnen langsam zu mächtig."),
        Tat::Erbfeind => ("grund", "zank", "Eure Häuser sind schon seit Generationen verfeindet."),
    }
}
fn trachten(z: Trachten) -> (&'static str, &'static str, &'static str) {
    match z {
        Trachten::Land => ("knopf", "karte", "Dieses Haus möchte vor allem mehr Land."),
        Trachten::Taler => ("ware", "taler", "Dieses Haus möchte vor allem reich werden."),
        Trachten::Ansehen => ("grund", "stolz", "Diesem Haus ist sein Ansehen am wichtigsten."),
        Trachten::Ruhe => ("grund", "sicher", "Dieses Haus möchte am liebsten in Ruhe leben."),
    }
}
/// How things are between us, in two words.
fn stimmung(g: f32, feind: bool) -> &'static str {
    if feind {
        "Im Streit mit dir"
    } else if g < -4. {
        "Verfeindet"
    } else if g < -1. {
        "Misstrauisch"
    } else if g < 1. {
        "Noch fremd"
    } else if g < 4. {
        "Freundlich"
    } else {
        "Eng befreundet"
    }
}
/// Nobody counts them exactly from over here.
pub(super) fn etwa(n: u16) -> u16 {
    if n < 3 { n } else { (n + 2) / 5 * 5 }.max(n.min(3))
}
pub(super) fn nachbarstempel(welt: &Welt, id: u32, h: &mut impl Hasher) {
    let Some((nr, _)) = welt.fremder_bau(id) else { return };
    let Some(x) = welt.herrschaft(nr) else { return };
    (5, id, nr, (welt.gunst_von(nr, Seite::Wir) * 4.) as i32, welt.gunst_grund(nr, Seite::Wir).map(|t| t as u8), welt.feindlich(nr)).hash(h);
    (
        welt.hochzeiten_frei(),
        welt.herrschaften.ehen.contains(&nr),
        x.buch.taler >= 30.,
        welt.gunst_von(nr, Seite::Wir).floor() as i32,
        welt.land.gebiete.iter().filter(|g| g.eigen).count(),
    )
        .hash(h);
    let w = x.wesen.mangel;
    (welt.bindung_an_uns(nr), welt.lieferbar(w).min(LAST as u32), x.buch.taler >= (w.wert() * LAST as i32) as f32).hash(h);
    botentafel::stempel(welt, h);
    welt.siegwahlen(nr).iter().for_each(|w| format!("{w:?}").hash(h));
    (x.besiegt, x.vogtei.as_ref().map(|v| (v.gaerung * 20.) as u8), welt.besatzung(nr)).hash(h);
    (raubtafel::unsere_spiesse(welt), welt.anspruch_auf(nr), x.buch.haeuser).hash(h);
    (etwa(x.buch.heer()), x.buch.mauer, x.buch.einwohner as i32, x.haus.kinder.len(), x.haus.herr.name.as_str(), welt.tag()).hash(h);
}
impl Werk {
    fn verwandter(&self, p: &Person, px: f32, was: &str) -> Gd<TextureRect> {
        let m = Mensch::default().anders(|x| (x.wer, x.gesicht, x.name) = (p.wer, p.gesicht, p.name.clone()));
        self.bild(gesicht(&m), px, &format!("{}, {was}, {} Jahre alt", p.name, p.alter))
    }
    /// A bar with its zero in the middle: red to the left, gold to the right.
    fn waage(&self, g: f32, breit: f32, wort: &str) -> Gd<HBoxContainer> {
        let teil = (g.abs() / 10.).clamp(0., 1.);
        let mut z = self.zeile(2);
        let mut links = self.balken(if g < 0. { teil } else { 0. }, breit / 2., 14., KNAPP);
        links.set_fill_mode(progress_bar::FillMode::END_TO_BEGIN);
        z.add_child(&links);
        z.add_child(&self.balken(if g > 0. { teil } else { 0. }, breit / 2., 14., WEISS));
        self.sag(&z.clone().upcast(), wort);
        z
    }
    /// They have given up: what we may ask for, the least first. Under each what it brings and what it costs.
    fn siegzeile(&self, welt: &Welt, nr: u8) -> Option<Gd<HBoxContainer>> {
        let (wahlen, h) = (welt.siegwahlen(nr), welt.herrschaft(nr)?);
        // Without a right to it the others mind as well.
        let boese = 1 + if welt.anspruch_auf(nr) { 0 } else { welt.herrschaften.liste.iter().filter(|x| x.nr != nr && x.vogtei.is_none()).count() };
        let groll = || {
            let wort = if boese == 1 {
                format!("Nur {} nimmt uns das übel. Die anderen wissen, dass wir ein Recht darauf haben.", h.name)
            } else {
                format!("{boese} Nachbarn nehmen uns das übel.")
            };
            Zusatz::neu("grund", "groll", wort).wie(false)
        };
        let mut z = self.zeile(8);
        for w in &wahlen {
            // What stands under it: sign, number and whether it is good for us.
            let mut kurz: Vec<((&str, &str), String, bool)> = vec![];
            let (b, wort, lang) = match w {
                Siegwahl::Abziehen => (
                    bild("knopf", "schuh"),
                    "Ohne Forderung heimgehen".to_string(),
                    vec![Zusatz::neu("grund", "dank", "Bringt nichts ein, aber sie mögen uns danach lieber.").wie(true)],
                ),
                Siegwahl::Loesegeld(t) => {
                    kurz.push((("ware", "taler"), format!("+{t}"), true));
                    let v = vec![
                        Zusatz::neu("ware", "taler", format!("Bringt {t} Taler, und zwar gleich.")).wie(true),
                        Zusatz::neu("grund", "sicher", "Danach ist zwei Jahreszeiten lang Frieden."),
                    ];
                    (bild("ware", "taler"), format!("{t} Taler verlangen und Frieden schließen"), v)
                }
                Siegwahl::Gebiet(g) => {
                    let g = &welt.land.gebiete[*g];
                    let mut v = vec![];
                    if let Some((ordner, name, wort)) = g.reiz.filter(|_| g.kenntnis > Kenntnis::Unbekannt).map(landtafel::reizbild) {
                        v.push(Zusatz::neu(ordner, name, wort).wie(true));
                        kurz.push(((ordner, name), "+1".into(), true));
                    }
                    // What one would have to pay for it if it were free.
                    if g.preis > 0 {
                        v.push(Zusatz::neu("ware", "taler", format!("So ein Stück Land kostet sonst {} Taler.", g.preis)).wie(true));
                        if kurz.is_empty() {
                            kurz.push((("ware", "taler"), g.preis.to_string(), true));
                        }
                    }
                    v.push(groll());
                    kurz.push((("grund", "groll"), boese.to_string(), false));
                    (bild("knopf", "karte"), format!("Das Gebiet „{}“ verlangen", g.name), v)
                }
                Siegwahl::Lehen(t) => {
                    kurz.extend([(("ware", "taler"), format!("+{t}"), true), (("grund", "groll"), boese.to_string(), false)]);
                    let v = vec![
                        Zusatz::neu("ware", "taler", format!("Bringt jede Jahreszeit {t} Taler.")).wie(true),
                        Zusatz::neu("ware", "waffen", "Wird einer von uns angegriffen, hilft der andere."),
                        groll(),
                    ];
                    (bild("grund", "wort"), "Treue verlangen".into(), v)
                }
                Siegwahl::Einnehmen => {
                    let (haeuser, soll) = (h.buch.haeuser, welt.besatzung(nr).1);
                    kurz.extend([
                        (("bau", "wohnhaus"), format!("+{haeuser}"), true),
                        (("knopf", "wache"), soll.to_string(), false),
                        (("grund", "groll"), boese.to_string(), false),
                    ]);
                    let v = vec![
                        Zusatz::neu("bau", "wohnhaus", format!("{haeuser} Haushalte gehören dann zu uns und schicken Abgaben.")).wie(true),
                        Zusatz::neu("knopf", "wache", format!("{soll} von unseren Leuten müssen dort bleiben, sonst jagen sie den Vogt davon.")).wie(false),
                        groll(),
                    ];
                    (wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Wache, 56.), "Das Dorf übernehmen".to_string(), v)
                }
            };
            let mut s = self.stapel(2);
            s.add_child(&self.knopf_mit(b, 56., false, &wort, self.wahlzettel(&wort, lang), Wunsch::Tu(Befehl::Siegwort(nr, *w))));
            for ((ordner, name), n, gut) in kurz {
                let mut k = self.zeile(3);
                k.set_alignment(box_container::AlignmentMode::CENTER);
                k.add_child(&self.bild(bild(ordner, name), 22., ""));
                let mut l = self.text(&n, 16, false);
                l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
                k.add_child(&l);
                s.add_child(&k);
            }
            z.add_child(&s);
        }
        (!wahlen.is_empty()).then_some(z)
    }
    pub(super) fn weilerzeile(&self, welt: &Welt, k: usize) -> Option<Gd<HBoxContainer>> {
        let a = welt.weiler_aussicht(k)?;
        let w = &welt.land.orte.weiler[k];
        let mut z = self.zeile(5);
        let mut fehlt = vec![];
        if !a.beliebt {
            fehlt.push("70 Beliebtheit".into());
        }
        if !a.wohlhabend {
            fehlt.push(format!("{} Taler in der Truhe", a.taler));
        }
        if !a.gefeiert {
            fehlt.push("ein Fest in den letzten sieben Tagen".into());
        }
        if !a.sicher {
            fehlt.push("Ruhe im Weiler".into());
        }
        let grund = if a.waechst() {
            format!("Halte 70 Beliebtheit und {} Taler. Das letzte Fest darf höchstens sieben Tage her sein.", a.taler)
        } else {
            format!("Für den Anschluss von {} brauchst du noch {}.", w.name, fehlt.join(", "))
        };
        z.add_child(&self.knopf(baubild(Art::Wohnhaus), 32., false, &format!("Zum Weiler {}", w.name), Wunsch::Zeig(w.platz.ort)));
        z.add_child(&self.zahl(&w.name, 15, false, &grund));
        z.add_child(&self.luft());
        z.add_child(&self.messer(a.tage as f32 / a.ziel as f32, 72., 10., if a.waechst() { WEISS } else { KNAPP }, &grund));
        z.add_child(&self.zahl(&format!("{}/{}", a.tage, a.ziel), 15, false, &grund));
        Some(z)
    }
    fn handelszeile(&self, welt: &Welt, h: &Herrschaft) -> Gd<HBoxContainer> {
        let mut z = self.zeile(5);
        let nr = h.nr;
        let w = h.wesen.mangel;
        let b = welt.bindung_an_uns(nr);
        let grund = format!(
            "Liefere an {TAGE} Tagen je {LAST} {}. Dann kannst du ihnen anbieten, sich dir anzuschließen. Ab dem dritten Tag ohne Lieferung sinkt die Abhängigkeit.",
            w.name()
        );
        z.add_child(&self.bild(ware(w), 31., &grund));
        z.add_child(&self.zahl(&format!("{}/{}", b.tage, TAGE), 16, false, &grund));
        z.add_child(&self.messer(b.tage as f32 / TAGE as f32, 62., 10., if b.gesperrt { KNAPP } else { WEISS }, &grund));
        z.add_child(&self.luft());
        let knopf = |was, ordner, zeichen, wort: String| {
            let fehlt = welt.handel_fehlt(nr, was);
            let info = fehlt.iter().map(|g| Zusatz::neu("grund", "fehlt", g.clone()).wie(false)).collect();
            let mut k = self.knopf_mit(bild(ordner, zeichen), 40., b.gesperrt, &wort, self.wahlzettel(&wort, info), Wunsch::Tu(Befehl::Nachbarhandel(nr, was)));
            k.set_disabled(fehlt.is_some());
            k.add_theme_color_override("icon_disabled_color", Color::from_rgba(1., 1., 1., 0.4));
            k
        };
        if b.gesperrt {
            z.add_child(&knopf(Handel::Oeffnen, "knopf", "markt", "Handel wieder zulassen".into()));
        } else {
            if b.tage >= TAGE {
                z.add_child(&knopf(Handel::Fuegen, "knopf", "karte", format!("{} den Anschluss anbieten. Du erhältst ihr Land und Abgaben. Sie brauchen keine Wache.", h.name)));
            } else {
                z.add_child(&knopf(Handel::Verkaufen, "ware", "taler", format!("{LAST} {} für {} Taler verkaufen", w.name(), w.wert() * LAST as i32)));
                z.add_child(&knopf(Handel::Schenken, "grund", "dank", format!("{LAST} {} schenken", w.name())));
            }
            let mut hinweis = String::from("Handel sperren. Du verlierst Ansehen.");
            if b.tage > 0 {
                hinweis.push_str(&format!(" Ersatz kostet sie morgen bis zu {} Taler.", b.tage));
            }
            z.add_child(&knopf(Handel::Sperren, "grund", "wortbruch", hinweis));
        }
        z
    }
    fn hochzeitszeile(&self, welt: &Welt, nr: u8) -> Gd<VBoxContainer> {
        let mut t = self.stapel(4);
        let mut z = self.zeile(6);
        let pflicht = "Vier Jahre lang steht ihr einander bei. Bleibst du bei einem Angriff zu Hause, verlierst du viel Ansehen.";
        if welt.herrschaften.ehen.contains(&nr) {
            z.add_child(&self.bild(bild("grund", "fest"), 34., pflicht));
            z.add_child(&self.text("Verschwägert", 17, false));
        } else if welt.hochzeiten_frei() == 0 {
            z.add_child(&self.bild(bild("grund", "fest"), 34., "Mit jeder Ausbaustufe deiner Burg hast du eine Hochzeit mehr."));
            z.add_child(&self.text("Keine Hochzeit frei", 16, false));
        } else {
            let kind = welt.hochzeitskind();
            let mut auswahl = self.zeile(12);
            auswahl.set_alignment(box_container::AlignmentMode::CENTER);
            for (was, ordner, zeichen, wort) in [
                (Mitgift::Taler, "ware", "taler", "30 Taler für deine Truhe".to_owned()),
                (Mitgift::Truppen, "ware", "waffen", "Vier Spießleute ziehen mit ein. Sie brauchen Wohnraum und Sold.".to_owned()),
                (Mitgift::Land, "knopf", "karte", welt.hochzeitsland(nr).map_or("Ein Gebiet".into(), |g| format!("Das Gebiet „{}“ als Mitgift", welt.land.gebiete[g].name))),
            ] {
                let fehlt = welt.hochzeit_fehlt(nr, was);
                let mut info = vec![Zusatz::neu("grund", "wort", pflicht)];
                if let Some(grund) = &fehlt {
                    info.insert(0, Zusatz::neu("grund", "fehlt", grund.clone()).wie(false));
                }
                let mut k = self.knopf_mit(bild(ordner, zeichen), 46., false, &wort, self.wahlzettel(&wort, info), Wunsch::Tu(Befehl::Hochzeit(nr, was)));
                k.set_disabled(fehlt.is_some());
                k.add_theme_color_override("icon_disabled_color", Color::from_rgba(1., 1., 1., 0.38));
                let mut paar = self.zeile(2);
                paar.add_child(&k);
                paar.add_child(&self.zahl(&was.menge().to_string(), 17, false, &wort));
                auswahl.add_child(&paar);
            }
            auswahl.set_visible(false);
            let mut auf = Button::new_alloc();
            auf.set_text(&format!("Hochzeit · {}", welt.hochzeiten_frei()));
            auf.set_theme_type_variation("Wortknopf");
            auf.set_custom_minimum_size(Vector2::new(136., 42.));
            auf.set_focus_mode(control::FocusMode::NONE);
            auf.set_toggle_mode(true);
            auf.hinweis(pflicht);
            let mut zeige = auswahl.clone();
            auf.signals().toggled().connect(move |offen| zeige.set_visible(offen));
            z.add_child(&auf);
            z.add_child(&self.verwandter(&kind, 40., if kind.wer == Wer::Frau { "deine Tochter" } else { "dein Sohn" }));
            z.add_child(&self.text(&kind.name, 16, false));
            t.add_child(&z);
            t.add_child(&auswahl);
            return t;
        }
        t.add_child(&z);
        t
    }
    pub(super) fn nachbartafel(&self, welt: &Welt, id: u32) -> Option<Gd<VBoxContainer>> {
        let (nr, _) = welt.fremder_bau(id)?;
        let h: &Herrschaft = welt.herrschaft(nr)?;
        let mut t = self.stapel(10);
        // Keep the head of the house in view. The whole family fits on the slip by the arms.
        let mut z = self.zeile(10);
        let mut schild = self.bild(wappen::schild(wappen::von(&h.wappen), 72.), 72., &format!("Das Wappen von {}", h.name));
        let (w, haus, name) = (self.clone(), h.haus.clone(), h.name.clone());
        let frau = haus.herr.wer == Wer::Frau;
        schild.zettel(
            &h.name,
            Rc::new(move || {
                let mut s = w.stapel(6);
                s.add_child(&w.titel(&name, 20, false));
                let mut zeige = |p: &Person, rolle: &str| {
                    let mut z = w.zeile(8);
                    z.add_child(&w.verwandter(p, 40., rolle));
                    z.add_child(&w.text(&format!("{}, {} Jahre, {rolle}", p.name, p.alter), 16, false));
                    s.add_child(&z);
                };
                zeige(&haus.herr, if frau { "die Herrin" } else { "der Herr" });
                if let Some(g) = &haus.gatte {
                    zeige(g, if frau { "ihr Mann" } else { "seine Frau" });
                }
                for k in haus.kinder.iter().filter(|k| k.vergeben.is_none()) {
                    zeige(k, if haus.erbe() == Some(k) { "erbt das Haus" } else { "Kind des Hauses" });
                }
                s.upcast()
            }),
        );
        z.add_child(&schild);
        z.add_child(&self.verwandter(&h.haus.herr, 58., if frau { "die Herrin" } else { "der Herr" }));
        z.add_child(&self.titel(&h.haus.herr.name, 22, false));
        z.add_child(&self.luft());
        let (ordner, name, wort) = trachten(h.wesen.ziel);
        z.add_child(&self.bild(bild(ordner, name), 40., wort));
        t.add_child(&z);
        if let Some(f) = self.forderungszeile(welt, nr) {
            let mut r = self.rahmen("sprechblase", 11.);
            r.add_child(&f);
            t.add_child(&r);
        }
        if let Some(z) = self.siegzeile(welt, nr) {
            t.add_child(&self.text(&format!("{} gibt auf. Was verlangst du?", h.name), 18, false));
            t.add_child(&self.streifen(&z, false));
        }
        // How they stand with us, and why.
        let (g, feind) = (welt.gunst_von(nr, Seite::Wir), welt.feindlich(nr));
        let mut z = self.zeile(10);
        let warum = welt.gunst_grund(nr, Seite::Wir).map(grund);
        if let Some((ordner, name, wort)) = warum {
            z.add_child(&self.bild(bild(ordner, name), 40., wort));
        }
        let mut s = self.stapel(3);
        s.add_child(&self.text(if h.vogtei.is_some() { "Gehört jetzt dir" } else { stimmung(g, feind) }, 18, false));
        s.add_child(&self.waage(g, 200., warum.map_or("Bisher hattet ihr noch kaum miteinander zu tun.", |w| w.2)));
        z.add_child(&s);
        t.add_child(&self.streifen(&z, feind));
        if h.vogtei.is_none() && !h.besiegt {
            t.add_child(&self.hochzeitszeile(welt, nr));
        }
        let mut z = self.zeile(8);
        let (viel, fehlt) = (h.wesen.ueberfluss, h.wesen.mangel);
        let wort = format!("{} haben sie mehr, als sie selbst brauchen.", viel.name());
        let b = self.bild(ware(viel), 36., &wort);
        pfeil(&b.clone().upcast(), 36., 1);
        z.add_child(&b);
        z.add_child(&self.zahl(viel.name(), 16, false, &wort));
        z.add_child(&self.luft());
        let wort = format!("{} fehlt ihnen am meisten.", fehlt.name());
        let b = self.bild(ware(fehlt), 36., &wort);
        fehlzeichen(&b.clone().upcast(), 36.);
        z.add_child(&b);
        z.add_child(&self.zahl(fehlt.name(), 16, false, &wort));
        t.add_child(&z);
        if h.vogtei.is_none() && !h.besiegt {
            t.add_child(&self.handelszeile(welt, h));
        }
        // Each hamlet already has its own progress on the sheet of its territory.
        // How strong, as far as one can see it from outside.
        let mut z = self.zeile(8);
        let heer = etwa(h.buch.heer());
        let wort = format!("Ungefähr {heer} von ihnen tragen Waffen.");
        z.add_child(&self.bild(ware(Ware::Waffen), 34., &wort));
        z.add_child(&self.zahl(&format!("~{heer}"), 19, false, &wort));
        z.add_child(&self.spalt(10.));
        let stufe = h.buch.mauer.min(3);
        let wort = ["Um die Burg steht nur ein Zaun.", "Um die Burg stehen Pfähle.", "Um die Burg steht eine Mauer aus Stein.", "Um die Burg steht eine Steinmauer mit Wehrgang."]
            [stufe as usize];
        z.add_child(&self.bild(baubild(Art::Mauer), 34., wort));
        z.add_child(&self.messer(stufe as f32 / 3., 60., 11., WEISS, wort));
        z.add_child(&self.luft());
        // Whom they hate already: an ally for us, or a warning.
        if let Some(Seite::Herr(n)) = h.wesen.erbfeind
            && let Some(x) = welt.herrschaft(n)
        {
            let wort = format!("Mit {} sind sie seit Generationen verfeindet.", x.name);
            z.add_child(&self.bild(bild("grund", "zank"), 30., &wort));
            z.add_child(&self.bild(wappen::schild(wappen::von(&x.wappen), 34.), 34., &wort));
        }
        t.add_child(&z);
        // What is ours needs no messengers but somebody who stays there.
        if let Some(v) = &h.vogtei {
            let (da, soll) = welt.besatzung(nr);
            let mut z = self.zeile(8);
            if soll == 0 {
                z.add_child(&self.text("Freiwillig angeschlossen", 16, false));
            } else {
                let wort = "So unruhig sind die Leute dort. Ist der Balken voll, jagen sie deinen Vogt davon.";
                z.add_child(&self.bild(bild("grund", "groll"), 36., wort));
                z.add_child(&self.messer(v.gaerung, 84., 12., if v.gaerung > 0.6 { KNAPP } else { WEISS }, wort));
            }
            z.add_child(&self.luft());
            // What it is good for: the next cart with their dues.
            let tage = v.naechster_karren.saturating_sub(welt.tag());
            let wort = match tage {
                _ if v.gaerung >= 0.45 => "Erst wenn es dort ruhiger wird, schicken sie wieder Abgaben.".to_string(),
                0 => "Heute schicken sie dir einen Karren mit Abgaben.".to_string(),
                1 => "Morgen schicken sie dir einen Karren mit Abgaben.".to_string(),
                n => format!("In {n} Tagen schicken sie dir wieder einen Karren mit Abgaben."),
            };
            z.add_child(&self.bild(bild("knopf", "markt"), 34., &wort));
            z.add_child(&self.zahl(&if v.gaerung >= 0.45 { "–".to_string() } else { tage.to_string() }, 18, false, &wort));
            z.add_child(&self.spalt(8.));
            if soll > 0 {
                let wort = format!("{da} von deinen Leuten stehen dort, {soll} braucht es, damit Ruhe bleibt.");
                z.add_child(&self.bild(bild("knopf", "wache"), 34., &wort));
                z.add_child(&self.zahl(&format!("{da}/{soll}"), 18, false, &wort));
            }
            t.add_child(&self.streifen(&z, da < soll));
        } else if let Some(z) = self.botenzeile(welt, nr).filter(|_| !h.besiegt) {
            t.add_child(&self.streifen(&z, false));
        }
        let mut z = self.zeile(12);
        z.add_child(&self.knopf(bild("knopf", "suche"), 56., false, "Zu ihrer Burg", Wunsch::Schwenk(h.platz.ort)));
        if h.vogtei.is_none()
            && !h.besiegt
            && let Some(k) = self.raubknopf(welt, id)
        {
            z.add_child(&k);
        }
        t.add_child(&z);
        Some(t)
    }
}
#[test]
fn ihre_staerke_bleibt_ungefaehr() {
    assert_eq!([0, 1, 2, 3, 6, 8, 12, 13].map(etwa), [0, 1, 2, 5, 5, 10, 10, 15]);
}
#[test]
fn die_stimmung_folgt_der_gunst() {
    let v: Vec<_> = [-8., -2., 0., 2., 8.].map(|g| stimmung(g, false)).into();
    assert!(v.windows(2).all(|w| w[0] != w[1]), "{v:?}");
    assert_eq!(stimmung(8., true), "Im Streit mit dir");
}
