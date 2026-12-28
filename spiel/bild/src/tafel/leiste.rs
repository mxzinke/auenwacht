//! The edges of the picture: rank and stores, the sundial, the row of buildings.
use super::*;
use crate::merk::{Merk, Merken as _};

/// A button that asks to be pressed.
pub(super) fn leuchte(b: &mut Gd<Button>) {
    let mut k = b.clone();
    b.signals().tree_entered().connect(move || {
        let mut t = k.create_tween();
        t.set_loops();
        t.tween_property(&k, "self_modulate", &Color::from_rgb(1.5, 1.35, 0.95).to_variant(), 0.9);
        t.tween_property(&k, "self_modulate", &Color::from_rgb(1., 1., 1.).to_variant(), 0.9);
    });
}
// Keep each house in the same position, including the ones that only appear
// as proposals in the castle book. The castle button follows its upgrades.
const BAUTEN: [Art; 38] = {
    use Art::*;
    [
        Wohnhaus,
        Forsthuette,
        Holzfaeller,
        Saege,
        Uferhaus,
        Fischer,
        Bauernhof,
        Acker,
        Berghuette,
        Steinbruch,
        Lager,
        Weg,
        Burg,
        Wachturm,
        Muehle,
        Backstube,
        Foerster,
        Marktplatz,
        Kapelle,
        Handwerkerhaus,
        Schmiede,
        Taverne,
        Mauer,
        Tor,
        Braukeller,
        Salzerei,
        Karrenschuppen,
        Vorposten,
        Keller,
        Weide,
        Ochsenstall,
        Stollen,
        Gaestekammer,
        Brunnenhaus,
        Glockenturm,
        Gaestehaus,
        Marktkreuz,
        Stadtkirche,
    ]
};

thread_local! {
    pub(super) static GRAU: Merk<std::collections::HashMap<Art,Gd<Texture2D>>> = Merk::neu(Default::default());
}

fn bau_grau(a: Art) -> Option<Gd<Texture2D>> {
    if let Some(t) = GRAU.with_borrow(|g| g.get(&a).cloned()) {
        return Some(t);
    }
    let mut i = baubild(a)?.get_image()?;
    i.adjust_bcs(1.05, 0.9, 0.);
    let t = ImageTexture::create_from_image(&i)?.upcast::<Texture2D>();
    GRAU.with_borrow_mut(|g| g.insert(a, t.clone()));
    Some(t)
}

impl Werk {
    fn bauplatz_knopf(&self, welt: &Welt, art: Art, px: f32, an: bool) -> Gd<Button> {
        let burg = art == Art::Burg;
        let a = if burg { welt.burg_naechstes().unwrap_or(art) } else { art };
        let frei = welt.bau_frei(art);
        let tu = if burg { Wunsch::Wahl(Wahl::Bau(welt.burgbaustelle().map_or(welt.bauten[0].id, |b| b.id))) } else { Wunsch::Modus(werkzeug(a)) };
        if !frei {
            let n = art.ab_einwohnern();
            let text = format!("{} · ab {n} Einwohnern\n{}", art.name(), texte::wozu(art));
            let mut b = self.knopf(bau_grau(art), px, false, &text, tu);
            b.set_disabled(true);
            b.set_default_cursor_shape(control::CursorShape::ARROW);
            b.add_theme_color_override("icon_disabled_color", Color::from_rgba(0.85, 0.85, 0.85, 0.84));
            let mut z = self.zeile(1);
            let mut zahl = self.titel(&n.to_string(), 15, true);
            zahl.add_theme_constant_override("outline_size", 4);
            zahl.add_theme_color_override("font_outline_color", Color::from_rgb(0.12, 0.07, 0.03));
            z.add_child(&self.bild(bild("knopf", "leute"), 18., ""));
            z.add_child(&zahl);
            stumm(&z.clone().upcast());
            b.add_child(&z);
            let g = z.get_combined_minimum_size();
            z.set_position(Vector2::new((px - g.x) * 0.5, px - g.y));
            return b;
        }
        let mut b = self.bauknopf(welt, a, px, an, tu);
        if (!burg && !welt.erlaubt(a)) || welt.haupthaus_fehlt(a).is_some() {
            self.matt(&mut b);
            b.set_disabled(true);
        }
        if welt.eben_frei(art) {
            leuchte(&mut b);
        }
        b
    }
}
impl Tafel {
    /// The bar while a wall is drawn: the steward's ring, one step back, done.
    pub fn zugleiste(&mut self, s: Option<&Zugstand>) {
        let w = self.werk.clone();
        // While the line is still in the hand the numbers hang at the mouse alone.
        let s = s.cloned().map(|s| if s.bereit { s } else { Zugstand { ring: s.ring, ecken: s.ecken.min(2), ..Zugstand::default() } });
        self.zug.setze(stempel(|h| s.hash(h)) | 1, || {
            let s = s?;
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(12);
            if s.ring > 0 && !s.bereit {
                let mut k = w.knopf(
                    bild("knopf", "ring"),
                    64.,
                    false,
                    if s.ring == 1 { "Wendelin geht noch die Runde" } else { "Ring vorschlagen" },
                    if s.ring == 1 { Wunsch::Sag("Wendelin geht noch die Runde".into()) } else { Wunsch::RingVorschlag },
                );
                if s.ring == 1 {
                    k.set_modulate(Color::from_rgba(1., 1., 1., 0.5));
                } else if s.ecken == 0 {
                    leuchte(&mut k);
                }
                z.add_child(&k);
            }
            if s.bereit {
                z.add_child(&w.bild(bild("knopf", if s.zu { "ring" } else { "mauer" }), 46., if s.zu { "Rundum zu" } else { "Der Mauerring hat noch eine Lücke." }));
                w.zugzahlen(&mut z, &s, true);
            }
            z.add_child(&w.knopf(bild("knopf", "zurueck"), 52., false, "Eine Ecke zurück", Wunsch::ZugZurueck));
            if s.ecken > 1 {
                let mut b = w.knopf(bild("knopf", "ja"), 52., false, if s.versperrt { "Hier steht zu viel im Weg" } else { "So bauen" }, Wunsch::ZugFertig);
                b.set_disabled(s.versperrt);
                if s.versperrt {
                    b.set_modulate(Color::from_rgba(1., 1., 1., 0.4));
                }
                z.add_child(&b);
            }
            r.add_child(&z);
            Some(r.upcast())
        });
        self.widerruf.knoten.set_visible(self.zug.knoten.get_child_count() == 0);
    }
    pub(super) fn rang(&mut self, welt: &Welt) {
        let dorf = welt.dorfstand();
        let koepfe = dorf.einwohner;
        let bed = welt.bedingungen();
        // All ticks are green, and still nothing happens: the feast is in the evening.
        let aufstieg = welt.rang_steht_an().map(|h| ((welt.stunde() + h) / 24.) as u32);
        let st = stempel(|h| {
            (welt.geschichte.frei > 0).hash(h);
            (koepfe, welt.rang as u8, beliebt::gunststempel(&dorf), welt.ortsname(), warum::zuzugstempel(welt)).hash(h);
            bed.iter().for_each(|b| ((b.ist / b.soll * 40.) as i32).hash(h));
            aufstieg.hash(h);
        });
        let w = self.werk.clone();
        self.rang.setze(st, || {
            // Two low lines on a small screen: the terms of the next rank are then one bar, and stand on the slip.
            let eng = schmal();
            let mut r = w.rahmen("schild", if eng { 8. } else { 12. });
            let mut z = w.zeile(if eng { 9 } else { 12 });
            z.add_child(&w.bild(
                bild("rang", &schluessel(welt.rang.name())),
                if eng { 50. } else { 78. },
                &format!("{} ist {}.\nGegründet am {}.", welt.ortsname(), texte::rangwort(welt.rang), texte::GRUENDUNGSTAG),
            ));
            let mut s = w.stapel(if eng { 2 } else { 5 });
            let mut k = w.zeile(8);
            let mut n = w.titel(welt.ortsname(), if eng { 21 } else { 25 }, true);
            n.set_h_size_flags(SizeFlags::EXPAND_FILL);
            k.add_child(&n);
            // Heads are counted once, with what the next rank asks for.
            let ziel = welt.naechster_rang().map_or("", |r| r.name());
            let soll = bed.iter().find(|b| b.was == "leute").map(|b| b.soll);
            let (zahl, wort) = match soll {
                Some(s) => (format!("{koepfe}/{s:.0}"), format!("{ziel} erreichst du ab {s:.0} Einwohnern.")),
                None => (koepfe.to_string(), "So viele wohnen hier".to_string()),
            };
            k.add_child(&w.leutezahl(welt, &zahl, &wort));
            s.add_child(&k);
            let mut zweite = w.gunst(dorf, eng);
            s.add_child(&zweite);
            if aufstieg.is_some() || bed.iter().any(|b| b.was != "leute") {
                let mut k = w.zeile(8);
                let mut alle = vec![];
                for b in bed.iter().filter(|b| b.was != "leute") {
                    let (ordner, name, wort) = bedingung(b.was);
                    let wort = if b.was == "vorhaben" && b.soll > 1. { "Große Vorhaben, egal welche" } else { wort };
                    let mut sp = w.stapel(2);
                    let zahl = if b.soll > 1. {
                        format!(" {}/{}", b.ist, b.soll)
                    } else if matches!(b.was, "ring" | "vorhaben" | "winter" | "strasse") {
                        String::new()
                    } else {
                        format!(" {:.0} von {:.0} %", b.ist * 100., b.soll * 100.)
                    };
                    alle.push(Zusatz { gut: (b.ist >= b.soll).then_some(true), ..Zusatz::neu(ordner, name, format!("{wort}{zahl}")) });
                    let mut kopf = w.zeile(3);
                    kopf.add_child(&w.bild(bild(ordner, name), 30., ""));
                    if b.soll != 1. {
                        let zahl = if b.soll > 1. { format!("{}/{}", b.ist, b.soll) } else { format!("{:.0}/{:.0} %", b.ist * 100., b.soll * 100.) };
                        if b.ist >= b.soll {
                            kopf.add_child(&w.bild(bild("knopf", "ja"), 22., ""));
                        } else {
                            kopf.add_child(&w.text(&zahl, 16, true));
                        }
                    }
                    sp.add_child(&kopf);
                    sp.add_child(&w.balken(
                        b.ist / b.soll,
                        if bed.len() > 3 {
                            46.
                        } else if b.soll != 1. {
                            74.
                        } else {
                            40.
                        },
                        9.,
                        Color::from_rgb(1., 0.95, 0.75),
                    ));
                    stumm(&sp.clone().upcast());
                    if eng {
                        sp.queue_free();
                    } else {
                        k.add_child(&sp);
                    }
                }
                if eng {
                    let weit = bed.iter().map(|b| (b.ist / b.soll).clamp(0., 1.)).sum::<f32>() / bed.len().max(1) as f32;
                    let mut b = w.bild(bild("rang", &schluessel(ziel)), 22., "");
                    let mut l = w.balken(weit, 78., 9., Color::from_rgb(1., 0.95, 0.75));
                    b.set_mouse_filter(MouseFilter::IGNORE);
                    l.set_mouse_filter(MouseFilter::IGNORE);
                    k.add_child(&b);
                    k.add_child(&l);
                }
                // Everything done, and the feast is in the evening.
                if let Some(tage) = aufstieg {
                    let wort = format!("Sind die Bedingungen um 17 Uhr noch erfüllt, feiern die Leute den Aufstieg zum Rang „{}“.", texte::in_tagen(tage));
                    let mut u = w.zeile(3);
                    u.add_child(&w.bild(bild("lage", "wartet"), if eng { 21. } else { 30. }, ""));
                    u.add_child(&w.text("17 Uhr", 16, true));
                    stumm(&u.clone().upcast());
                    k.add_child(&u);
                    alle.push(Zusatz::neu("lage", "wartet", wort));
                }
                // The last one comes in two steps.
                let schritt = match (welt.rang == regeln::wunsch::Rang::Stadt, welt.geschichte.frei > 0) {
                    (true, false) => ", Schritt 1 von 2",
                    (true, true) => ", Schritt 2 von 2",
                    _ => "",
                };
                let (ich, titel) = (w.clone(), format!("Für „{ziel}“{schritt}"));
                k.set_mouse_filter(MouseFilter::STOP);
                let name = titel.clone();
                k.zettel(
                    &name,
                    Rc::new(move || {
                        let mut s = ich.stapel(6);
                        s.add_child(&ich.titel(&titel, 21, false));
                        alle.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
                        s.upcast()
                    }),
                );
                if eng { zweite.add_child(&k) } else { s.add_child(&k) }
            }
            z.add_child(&s);
            if eng {
                z.add_child(&w.spalt(1.));
            }
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    pub(super) fn vorrat(&mut self, welt: &Welt, s: Stand2) {
        // Three to build, two to live, one to pay.
        // Food and firewood count wherever they lie: carried home is not gone.
        let da = |w: Ware| welt.gezaehlt(w).iter().sum::<u32>();
        let essen: u32 = Ware::ESSEN.iter().map(|&w| da(w)).sum();
        let koepfe = welt.einwohner().max(1) as u32;
        let reicht = essen * 4 / koepfe.max(1);
        let zahlen = [Ware::Stamm, Ware::Bretter, Ware::Stein, Ware::Brennholz].map(|x| (x, da(x)));
        // Not enough for two more nights: red, like the bread.
        let frost = da(Ware::Brennholz) as f32 + 3. * (da(Ware::Kohle) as f32) < 2. * welt.heizbedarf() * welt.haushalte.len() as f32 && welt.heizbedarf() > 0.5;
        // Red when sites wait for more than there is, or a trade stands still for it.
        let fehlt = zahlen.map(|(x, _)| {
            let still = welt.bauten.iter().filter(|b| b.fertig() && !b.art.reihe() && welt.lage(b.id) == Lage::Fehlt(x)).count() as u32;
            ((welt.am_bau_fehlt(x) as u32).saturating_sub(welt.gezaehlt(x)[0]), still)
        });
        let markt = !welt.haendler.is_empty();
        let [schuld, fragt] = [true, false].map(|x| welt.anlaesse().iter().any(|a| super::markt::um_schuld(a) == x));
        // What hands and guards lack shows here before it hurts.
        let stumpf = if welt.geschichte.gemacht[Ware::Werkzeug as usize] > 0 { welt.werkzeugnot() as u16 } else { 0 };
        let ohne: u16 = welt.bauten.iter().filter(|b| b.art == Art::Wachturm).map(|b| welt.unbewaffnet(b)).sum();
        let weg = if ohne > 0 { rat::auf_dem_weg(welt) } else { 0 };
        let not = [(Ware::Werkzeug, stumpf, 0), (Ware::Waffen, ohne, weg)].map(|(w, n, weg)| (w, n, welt.bestellt[w as usize] + weg));
        // Only what comes due soon is worth a red number.
        let sold = if welt.zahltag_in() <= 2 { welt.sold_fehlt() } else { 0 };
        let anfang = welt.vor_dem_ersten_haus();
        let st = stempel(|h| {
            anfang.hash(h);
            zahlen.iter().for_each(|z| z.1.hash(h));
            (sold, welt.zahltag_in(), welt.rang as u8, welt.steuer.satz, welt.kasse_gestern()).hash(h);
            Ware::ESSEN.iter().for_each(|&x| welt.gezaehlt(x).hash(h));
            zahlen.iter().map(|z| Fach::Ware(z.0)).chain([Fach::Essen]).for_each(|f| (welt.richtung(f), welt.reicht_tage(f)).hash(h));
            (essen, reicht, frost, welt.taler, (markt, fragt, schuld), [Blatt::Regal, Blatt::Markt].map(|b| s.blatt == Some(b)), not, fehlt, welt.tag()).hash(h);
        });
        let w = self.werk.clone();
        self.vorrat.setze(st, || {
            // Smaller signs on a small screen, the numbers stay easy to read.
            let eng = schmal();
            let (px, taste) = if eng { (30., 36.) } else { (36., 44.) };
            let mut r = w.rahmen("leiste", if eng { 6. } else { 9. });
            let mut z = w.zeile(if SCHRIFT.get() > 1. || eng { 9 } else { 14 });
            for ((x, n), (bau, still)) in zahlen.into_iter().zip(fehlt) {
                // Nobody asks for stone before there is a use for it.
                if x == Ware::Stein && n == 0 && bau == 0 && anfang {
                    continue;
                }
                let mut p = w.posten_still(x, n, px, true);
                let mut mehr = vec![];
                // From the height of summer on it is the winter that counts.
                if x == Ware::Brennholz && welt.jahresgang() >= 0.375 {
                    mehr.push(match welt.holz_fehlt() {
                        n if n > 0 => Zusatz::neu("zeit", "winter", format!("Bis zum Frühling brauchen wir noch {n} Bündel")).wie(false),
                        _ => Zusatz::neu("zeit", "winter", "Das reicht voraussichtlich bis zum Frühling").wie(true),
                    });
                }
                if bau + still > 0 {
                    knapp(&p);
                    if bau > 0 {
                        mehr.push(Zusatz::neu("lage", "bau", format!("Die Baustellen brauchen noch {bau}")).wie(false));
                    }
                    if still > 0 {
                        mehr.push(
                            Zusatz::neu("lage", "steht", if still == 1 { "Ein Betrieb steht deshalb still".into() } else { format!("{still} Betriebe stehen deshalb still") })
                                .wie(false),
                        );
                    }
                }
                if let Some(b) = p.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
                    pfeil(&b, px, welt.richtung(Fach::Ware(x)));
                }
                p.zettel(x.name(), w.vorratszettel(welt, x, mehr));
                w.fuehrt(&mut p, x);
                if x == Ware::Brennholz && frost {
                    p.set_modulate(KNAPP);
                }
                z.add_child(&p);
            }
            let mut e = w.posten_still(Ware::Brot, essen, px, true);
            if let Some(b) = e.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
                pfeil(&b, px, welt.richtung(Fach::Essen));
            }
            e.zettel("Essen", w.essenszettel(welt));
            if let Some(x) = Ware::ESSEN.into_iter().max_by_key(|&x| welt.bestand(x)) {
                w.fuehrt(&mut e, x);
            }
            if reicht < 2 {
                knapp(&e);
            }
            z.add_child(&e);
            let mut t = w.zeile(3);
            t.add_child(&w.bild(bild("ware", "taler"), px, ""));
            t.add_child(&w.text(&welt.taler.to_string(), (px * 0.62) as i32, true));
            if sold > 0 {
                knapp(&t);
            }
            t.zettel("Taler", w.talerzettel(welt));
            w.klickt(&mut t, Wunsch::Blatt(Some(Blatt::Truhe)));
            z.add_child(&t);
            if schuld {
                let mut b = w.knopf(bild("knopf", "truhe"), taste, true, "Eine Familie kann ihre Steuer nicht zahlen", Wunsch::Blatt(Some(Blatt::Truhe)));
                leuchte(&mut b);
                z.add_child(&b);
            }
            for (x, n, kommt) in not.into_iter().filter(|x| x.1 > 0) {
                let wer = match (x, n) {
                    (Ware::Waffen, 1) => "Eine Wache hat keinen Spieß".to_string(),
                    (Ware::Waffen, _) => format!("{n} Wachen haben keinen Spieß"),
                    (_, 1) => "Ein Betrieb hat stumpfes Werkzeug".into(),
                    _ => format!("{n} Betriebe haben stumpfes Werkzeug"),
                };
                // Some on their way do not arm all of them.
                let versorgt = x != Ware::Waffen || welt.spiesse_fehlen() == 0;
                let hilfe = rat::abhilfe(welt, x, 2);
                let (wort, tu) = match (hilfe, welt.bringt_wann(x)) {
                    _ if x == Ware::Waffen && weg > 0 && versorgt => {
                        (format!("Für die Wache gibt es noch {weg} Stück im Vorrat oder in Lieferungen."), Wunsch::Blatt(Some(Blatt::Regal)))
                    }
                    (_, Some((tag, _))) if kommt > 0 && versorgt => {
                        (format!("{wer}. Der Händler bringt etwas mit, er kommt {}.", texte::in_tagen(tag.saturating_sub(welt.tag()))), Wunsch::Blatt(Some(Blatt::Regal)))
                    }
                    (Some(r), _) => (format!("{wer}.\nKlick: Abhilfe"), r.tu),
                    _ => (format!("{wer}. Klick hier, um die Vorräte zu prüfen."), Wunsch::Blatt(Some(Blatt::Regal))),
                };
                let mut b = w.knopf(ware(x), taste, false, &wort, tu);
                if kommt == 0 {
                    fehlzeichen(&b.clone().upcast(), taste);
                    leuchte(&mut b);
                }
                z.add_child(&b);
            }
            z.add_child(&w.knopf(bild("bau", "lager"), taste, s.blatt == Some(Blatt::Regal), "Alle Vorräte", Wunsch::Blatt(Some(Blatt::Regal))));
            // Always in the same place. It is lit while somebody is there, and calls when there is something to decide.
            let wort = match (fragt, markt) {
                (true, _) => "Markt\nHier wartet eine Entscheidung auf dich.",
                (_, true) => "Markt\nHeute ist ein Händler da.",
                _ => "Markt",
            };
            let mut b = w.knopf(bild("knopf", "markt"), taste, markt || fragt || s.blatt == Some(Blatt::Markt), wort, Wunsch::Blatt(Some(Blatt::Markt)));
            if fragt {
                leuchte(&mut b);
            }
            z.add_child(&b);
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    pub(super) fn uhr(&mut self, welt: &Welt, s: Stand2) {
        let jz = welt.jahreszeit() as usize;
        let tempo_zeigen = welt.wendelin_bemerkt() == Some(regeln::einleitung::Lehre::Tempo);
        let st = stempel(|h| {
            tempo_zeigen.hash(h);
            (welt.tag(), welt.termine(), welt.rang as u8, (s.tempo * 10.) as i32, welt.strenger_winter(), welt.jahrbuch.gelesen.is_some()).hash(h);
            if winter::sorgt(welt) {
                let a = welt.winteraussicht();
                ((a.essen * 2.) as i32, (a.holz * 2.) as i32).hash(h);
            }
        });
        let w = self.werk.clone();
        let steht = s.tempo == 0. && s.blatt.is_none();
        // Below the bar over a fight, never on it.
        let kampf = welt.gefecht();
        self.halt.setze(1 + steht as u64 + 2 * kampf as u64, || {
            steht.then(|| {
                let mut s = w.stapel(0);
                let mut luft = Control::new_alloc();
                luft.set_custom_minimum_size(Vector2::new(0., if kampf { 88. } else { 0. }));
                s.add_child(&luft);
                stumm(&s.clone().upcast());
                let eng = schmal();
                let mut r = w.rahmen("schild", if eng { 6. } else { 9. });
                let mut z = w.zeile(if eng { 9 } else { 12 });
                z.add_child(&w.bild(bild("knopf", "pause"), if eng { 26. } else { 34. }, ""));
                z.add_child(&w.titel("Die Zeit steht", if eng { 19 } else { 23 }, true));
                z.add_child(&w.knopf(bild("knopf", "tempo1"), if eng { 32. } else { 40. }, false, "Weiter", Wunsch::Tempo(1.)));
                r.add_child(&z);
                r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                s.add_child(&r);
                s.upcast()
            })
        });
        let (zeiger, nadel, datum) = (&mut self.zeiger, &mut self.nadel, &mut self.datum);
        self.uhr.setze(st, || {
            let eng = schmal();
            let px = if eng { 58. } else { 92. };
            let mut r = w.rahmen("leiste", if eng { 7. } else { 10. });
            let mut z = w.zeile(if eng { 9 } else { 10 });
            let streng = if welt.strenger_winter() { "\nIm strengen Winter brauchst du mehr Brennholz." } else { "" };
            let mut blatt = w.bild(bild("zeit", "sonnenuhr"), px, &format!("Oben steht die Sonne am Mittag, unten der Mond um Mitternacht.{streng}"));
            let mut n = w.bild(bild("zeit", "zeiger"), px, "");
            blatt.add_child(&n);
            n.set_size(Vector2::new(px, px));
            n.set_pivot_offset(Vector2::new(px / 2., px / 2.));
            *zeiger = Some(n);
            if welt.strenger_winter() {
                // They hang from the dial long before the first one hangs from a roof.
                let mut e = w.bild(bild("zeit", "zapfen"), 40., "");
                blatt.add_child(&e);
                e.set_size(Vector2::new(108., 36.) * (px / 92.));
                e.set_position(Vector2::new(-8., 80.) * (px / 92.));
            }
            z.add_child(&blatt);
            let mut sp = w.stapel(if eng { 0 } else { 3 });
            let mut t = w.zeile(6);
            t.add_child(&w.bild(bild("zeit", ["fruehling", "sommer", "herbst", "winter"][jz]), if eng { 24. } else { 32. }, ""));
            t.add_child(&w.datumsblatt(welt, std::mem::replace(datum, welt.tag()) + 1 == welt.tag()));
            if welt.jahrbuch.gelesen.is_some() {
                w.sag(&t.clone().upcast(), "Das alte Jahr");
                w.klickt(&mut t, Wunsch::Blatt(Some(Blatt::Jahr)));
            }
            sp.add_child(&t);
            let (band, spitze) = w.jahresband(welt);
            *nadel = Some(spitze);
            sp.add_child(&band);
            // On a small screen the buttons stand beside the ribbon and not under it.
            let mut rechts = eng.then(|| w.stapel(3));
            if let Some(r) = &mut rechts {
                r.set_alignment(box_container::AlignmentMode::CENTER);
            }
            if winter::sorgt(welt) {
                rechts.as_mut().unwrap_or(&mut sp).add_child(&w.winterzeile(welt));
            }
            let mut t = w.zeile(4);
            for (v, n, wort) in [(0., "pause", "Pause"), (1., "tempo1", "Normal"), (2., "tempo15", "Zügig"), (4., "tempo2", "Schnell")] {
                let mut knopf = w.knopf(bild("knopf", n), if eng { 33. } else { 38. }, s.tempo == v, wort, Wunsch::Tempo(v));
                if tempo_zeigen {
                    leuchte(&mut knopf);
                }
                t.add_child(&knopf);
            }
            match &mut rechts {
                Some(r) => {
                    r.add_child(&t);
                    r.move_child(&t, 0);
                }
                None => sp.add_child(&t),
            }
            z.add_child(&sp);
            if let Some(r) = rechts {
                z.add_child(&r);
            }
            z.add_child(&w.knopf(bild("knopf", "einstellungen"), if eng { 36. } else { 42. }, false, "Menü", Wunsch::Blatt(Some(Blatt::Menue))));
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    pub(super) fn leiste(&mut self, welt: &Welt, s: Stand2) {
        let wein = welt.bestand(Ware::Wein) > 0 && welt.fest <= 0. && !welt.fest_steht_an();
        let wache = welt.bauten.iter().any(|b| b.art == Art::Wachturm && b.fertig());
        // Whoever has troops, could have them, or has made an enemy.
        let heer = wache || welt.unsere_rotten().next().is_some() || welt.herrschaften.liste.iter().any(|h| welt.feindlich(h.nr));
        // The map and its column of buttons keep the bottom right corner.
        let platz = self.wurzel.get_size().x - KARTE - 82.;
        let spalten = if platz >= 944. { 19 } else { 13 };
        let kachel = ((platz - (spalten as f32 * 3. + 59.)) / (spalten + 2) as f32).floor().clamp(35., 57.);
        let st = stempel(|h| {
            (welt.baustufe(), welt.burg_naechstes(), welt.burgbaustelle().map(|b| b.id), spalten, kachel as i32).hash(h);
            for a in BAUTEN {
                (welt.erlaubt(a), welt.eben_frei(a)).hash(h);
            }
            (welt.offen, welt.rang as u8, wein, wache, heer, format!("{:?}{:?}", s.modus, s.gruppe)).hash(h);
            let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
            (welt.bauten.iter().any(|b| b.art == neu), welt.zeit - welt.geschichte.gewerk_seit < LEUCHTET).hash(h);
            // The slips colour what is missing.
            REIHE.iter().filter(|a| welt.erlaubt(**a)).for_each(|a| a.plan().preis.iter().for_each(|&(w, n)| (welt.gezaehlt(w)[0] < n as u32).hash(h)));
            // And which house still has to come first.
            REIHE.iter().for_each(|a| welt.haupthaus_fehlt(*a).map(|n| crate::texte::einwand(welt, n, *a)).hash(h));
            welt.saat_in().hash(h);
        });
        let w = self.werk.clone();
        self.leiste.setze(st, || {
            let alles = welt.baustufe().is_some();
            let px = if alles { kachel } else { 64. };
            // Room for everything that is still to come, so that no button ever moves.
            let platz = |n: usize| Vector2::new(n as f32 * (px + 5.) - 5. + 18., 0.);
            let mut oben: Option<Gd<MarginContainer>> = None;
            let mut z = w.zeile(5);
            let da: Vec<Art> = [Art::Pranger, Art::Garten, Art::Festplatz, Art::Kapelle].into_iter().chain(REIHE).filter(|&a| welt.erlaubt(a)).collect();
            let neu = if welt.kenner { REIHE[welt.offen.min(REIHE.len() - 1)] } else { *da.last().unwrap_or(&Art::Lager) };
            let frisch = welt.zeit - welt.geschichte.gewerk_seit < LEUCHTET && !welt.bauten.iter().any(|b| b.art == neu);
            let an = |a: Art| s.modus == Modus::Bau(a) || s.modus == Modus::Reihe(a) || a == Art::Mauer && s.modus == Modus::Zug;
            let knopf = |a: Art| {
                let m = werkzeug(a);
                let mut b = w.bauknopf(welt, a, px, an(a), Wunsch::Modus(m));
                if a == neu && frisch {
                    leuchte(&mut b);
                }
                b
            };
            // One button for each kind, its houses in a row above.
            for (i, g) in GRUPPEN.iter().enumerate().filter(|_| !alles) {
                let meine: Vec<Art> = g.iter().copied().filter(|a| da.contains(a)).collect();
                let Some(&kopf) = meine.first() else {
                    // An empty place in the shelf: here something is still to come.
                    let mut fach = StyleBoxFlat::new_gd();
                    fach.set_bg_color(Color::from_rgba(0.05, 0.02, 0.01, 0.34));
                    fach.set_border_color(Color::from_rgba(0.95, 0.68, 0.36, 0.12));
                    fach.set_border_width_all(2);
                    fach.set_corner_radius_all(9);
                    let mut leer = PanelContainer::new_alloc();
                    leer.add_theme_stylebox_override("panel", &fach);
                    leer.set_custom_minimum_size(Vector2::new(px, px));
                    leer.set_mouse_filter(MouseFilter::IGNORE);
                    z.add_child(&leer);
                    continue;
                };
                if meine.len() == 1 && kopf != Art::Weg {
                    z.add_child(&knopf(kopf));
                    continue;
                }
                let offen = s.gruppe == Some(i);
                let mut b = w.knopf(bild(GRUPPENBILD[i].0, GRUPPENBILD[i].1), px, offen, GRUPPENNAMEN[i], Wunsch::Gruppe(if offen { None } else { Some(i) }));
                if meine.contains(&neu) && frisch && !offen {
                    leuchte(&mut b);
                }
                z.add_child(&b);
                if offen {
                    // Open only while one chooses, so it may be large: picture, name and price at a glance.
                    let (karte, luft) = (104., 6);
                    let (viele, ganz) = ((meine.len() + usize::from(meine.contains(&Art::Weg))) as f32, platz(GRUPPEN.len()).x + 8. + platz(4).x);
                    let breit = (122. * SCHRIFT.get()).min((ganz - 28.) / viele - luft as f32);
                    let mut r = w.rahmen("leiste", 14.);
                    let mut z = w.zeile(luft);
                    let s_modus = s.modus;
                    for a in meine {
                        let mut s = w.stapel(3);
                        s.set_custom_minimum_size(Vector2::new(breit, 0.));
                        let mut b = w.bauknopf(welt, a, karte, an(a), Wunsch::Modus(werkzeug(a)));
                        if a == neu && frisch {
                            leuchte(&mut b);
                        }
                        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                        s.add_child(&b);
                        let mut l = w.passend(w.titel(a.name(), 18, true), breit);
                        l.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                        s.add_child(&l);
                        let mut p = w.zeile(8);
                        p.set_alignment(box_container::AlignmentMode::CENTER);
                        // Without its house the price is of no use yet.
                        let erst = welt.haupthaus_fehlt(a).zip(a.plan().an.first());
                        if let Some((n, haus)) = erst {
                            w.matt(&mut b);
                            p.add_child(&w.bild(baubild(*haus), 26., &texte::einwand(welt, n, a)));
                            p.add_child(&w.passend(w.text(if n == regeln::bauen::Nein::OhneHaus { "zuerst" } else { "wartet" }, 16, true), breit - 34.));
                        }
                        for (x, n, fehlt) in baupreis(welt, a).into_iter().filter(|_| erst.is_none()) {
                            let q = w.posten_still(x, n, 26., true);
                            if fehlt {
                                knapp(&q);
                            }
                            p.add_child(&q);
                        }
                        if a.taler() > 0 {
                            p.add_child(&w.bild(bild("ware", "taler"), 26., ""));
                            p.add_child(&w.text(&a.taler().to_string(), 16, true));
                        }
                        p.set_custom_minimum_size(Vector2::new(0., 26.));
                        s.add_child(&p);
                        w.anbaukarte(&mut s, a, true);
                        z.add_child(&s);
                        if a == Art::Weg {
                            z.add_child(&w.brueckenkarte(s_modus, breit, karte));
                        }
                    }
                    r.add_child(&z);
                    r.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
                    // Above its own button, but never wider than the bar below, or that would move.
                    let reihe = viele * (breit + luft as f32) - luft as f32 + 28.;
                    let links = (i as f32 * (px + 5.) + px / 2. - reihe / 2.).min(ganz - reihe).max(0.);
                    let mut k = MarginContainer::new_alloc();
                    k.add_theme_constant_override("margin_left", links as i32);
                    k.set_mouse_filter(MouseFilter::IGNORE);
                    k.add_child(&r);
                    oben = Some(k);
                }
            }
            let mut werkzeug = w.zeile(5);
            werkzeug.add_child(&w.knopf(
                bild("knopf", "abriss"),
                px,
                s.modus == Modus::Abriss,
                "Klick auf das Gebäude, das du abreißen willst. Die Leute retten brauchbares Material.",
                Wunsch::Modus(if s.modus == Modus::Abriss { Modus::Schau } else { Modus::Abriss }),
            ));
            if wache {
                werkzeug.add_child(&w.knopf(
                    bild("knopf", "wache"),
                    px,
                    s.modus == Modus::Wache,
                    "Klick auf die Stelle, an der sich alle Wachen sammeln sollen.",
                    Wunsch::Modus(if s.modus == Modus::Wache { Modus::Schau } else { Modus::Wache }),
                ));
            }
            if heer {
                werkzeug.add_child(&w.knopf(
                    wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Spiess, px),
                    px,
                    s.modus == Modus::Heer,
                    "Rotten aufstellen und führen. Wähle sie mit Klick oder Rahmen. Der Pfeil schickt sie los.",
                    Wunsch::Modus(if s.modus == Modus::Heer { Modus::Schau } else { Modus::Heer }),
                ));
            }
            if wein {
                werkzeug.add_child(&w.knopf(bild("knopf", "fest"), px, false, "Ein Fass Wein für alle", Wunsch::Tu(Befehl::Fest)));
            }
            if alles {
                z.queue_free();
                let mut reihen = w.stapel(3);
                for teil in BAUTEN.chunks(spalten) {
                    let mut zeile = w.zeile(3);
                    for &a in teil {
                        zeile.add_child(&w.bauplatz_knopf(welt, a, px, an(a)));
                    }
                    reihen.add_child(&zeile);
                }
                let mut r = w.rahmen("leiste", 8.);
                r.add_child(&reihen);
                let mut e = w.zeile(6);
                e.add_child(&r);
                let mut extra = GridContainer::new_alloc();
                extra.set_columns(2);
                extra.set_custom_minimum_size(Vector2::new(2. * px + 4., 0.));
                for mut k in werkzeug.get_children().iter_shared() {
                    k.reparent(&extra);
                }
                werkzeug.queue_free();
                let mut rechts = w.rahmen("leiste", 8.);
                rechts.add_child(&extra);
                rechts.set_v_size_flags(SizeFlags::SHRINK_END);
                e.add_child(&rechts);
                return Some(e.upcast());
            }
            let mut unten = w.zeile(8);
            for (inhalt, n) in [(z, GRUPPEN.len()), (werkzeug, 4)] {
                let mut r = w.rahmen("leiste", 9.);
                r.add_child(&inhalt);
                r.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
                let mut k = w.zeile(0);
                k.set_custom_minimum_size(platz(n));
                k.add_child(&r);
                unten.add_child(&k);
            }
            let mut beide = w.stapel(5);
            if let Some(o) = oben {
                beide.add_child(&o);
            }
            beide.add_child(&unten);
            Some(beide.upcast())
        });
        let mitte = if welt.baustufe().is_some() { platz } else { self.wurzel.get_size().x };
        let k = &mut self.leiste.knoten;
        let x = (mitte - k.get_combined_minimum_size().x) * 0.5;
        if (k.get_position().x - x).abs() > 0.1 {
            let y = k.get_position().y;
            k.set_position(Vector2::new(x, y));
        }
    }
}
