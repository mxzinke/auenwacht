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

/// How tall the pictures in the bar are, and the whole button with its word below.
const THEMA: [f32; 2] = [44., 68.];

fn leuchtet(welt: &Welt, art: Art) -> bool {
    welt.eben_frei(art) || art == Art::Burg && welt.lehre() == Some(regeln::einleitung::Lehre::Burgplatz) && welt.burg_naechstes() == Some(art)
}

/// A unique building can be unavailable long before it stands.
fn bauzeichen(welt: &Welt, art: Art) -> Option<(&'static str, &'static str, &'static str)> {
    if !welt.bau_frei(art) {
        return None;
    }
    let bau = if art == Art::Burg {
        if welt.burg_naechstes().is_some() {
            return None;
        }
        if welt.lagerplatz() && welt.burgbaustelle().is_none() {
            return Some(("bau", "wohnhaus", "Zuerst braucht eine Familie ein Dach."));
        }
        welt.burgbaustelle().or_else(|| welt.bauten.iter().find(|b| b.art.burgteil())).unwrap_or(&welt.bauten[0])
    } else {
        if welt.erlaubt(art) {
            return None;
        }
        welt.bauten.iter().find(|b| b.art == art)?
    };
    Some(if bau.abriss() || welt.wird_abgerissen(bau.id) {
        ("knopf", "abriss", "Zum Abriss bestimmt")
    } else if bau.fertig() {
        ("knopf", "ja", "Steht schon")
    } else {
        ("lage", "bau", "Im Bau")
    })
}

impl Werk {
    /// One theme of the bar: picture above, word below, the whole tile answers.
    pub(super) fn themenknopf(&self, zeichen: Option<Gd<Texture2D>>, name: &str, breit: f32, an: bool, matt: bool, hinweis: &str, tu: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(None, breit, an, hinweis, tu);
        b.set_custom_minimum_size(Vector2::new(breit, THEMA[1]));
        let mut z = self.bild(zeichen, THEMA[0], "");
        let mut l = self.passend(self.titel(name, 14, !an), breit - 8.);
        l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        l.set_mouse_filter(MouseFilter::IGNORE);
        if matt {
            self.matt(&mut b);
            z.set_modulate(Color::from_rgba(0.72, 0.7, 0.68, 0.6));
            l.set_modulate(Color::from_rgba(1., 1., 1., 0.55));
        }
        b.add_child(&z);
        b.add_child(&l);
        z.set_size(Vector2::splat(THEMA[0]));
        z.set_position(Vector2::new(((breit - THEMA[0]) / 2.).round(), 4.));
        let hoch = l.get_combined_minimum_size().y;
        l.set_size(Vector2::new(breit, hoch));
        l.set_position(Vector2::new(0., (THEMA[1] - 12. - hoch / 2.).round()));
        b
    }
    /// How many people it takes, as a small sign on a picture that is still locked.
    fn ab_leuten(&self, n: usize, px: f32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(3);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        z.add_child(&self.text("ab", 15, true));
        z.add_child(&self.titel(&n.to_string(), 17, true));
        z.add_child(&self.bild(bild("knopf", "leute"), px, ""));
        z
    }
    /// A house in the open panel: picture, name and what it takes. Whatever is still to come stands there in grey.
    fn baukarte(&self, welt: &Welt, art: Art, breit: f32, s: Stand2) -> Gd<VBoxContainer> {
        let burg = art == Art::Burg && welt.burg_naechstes() != Some(Art::Burg);
        let a = if burg { welt.burg_naechstes().unwrap_or(art) } else { art };
        let px = breit.min(96.);
        let frei = welt.bau_frei(art);
        let burgwahl = Wahl::Bau(welt.burgbaustelle().map_or(welt.bauten[0].id, |b| b.id));
        let an = if burg { s.wahl == burgwahl } else { s.modus == Modus::Bau(a) || s.modus == Modus::Reihe(a) || a == Art::Mauer && s.modus == Modus::Zug };
        let tu = if burg { Wunsch::Wahl(burgwahl) } else { Wunsch::Modus(if an { Modus::Schau } else { werkzeug(a) }) };
        let mut karte = self.stapel(2);
        karte.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut b = if frei {
            self.bauknopf(welt, a, px, an, tu)
        } else {
            let mut b = self.knopf(bau_grau(art), px, false, &format!("{} · ab {} Einwohnern\n{}", art.name(), art.ab_einwohnern(), texte::wozu(art)), tu);
            b.set_default_cursor_shape(control::CursorShape::ARROW);
            b.add_theme_color_override("icon_disabled_color", Color::from_rgba(0.8, 0.8, 0.8, 0.6));
            b.set_disabled(true);
            b
        };
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        karte.add_child(&b);
        let mut l = self.passend(self.titel(a.name(), 17, true), breit);
        l.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        karte.add_child(&l);
        let mut p = self.zeile(6);
        p.set_alignment(box_container::AlignmentMode::CENTER);
        p.set_custom_minimum_size(Vector2::new(0., 26.));
        // Without its house the price is of no use yet.
        let erst = welt.haupthaus_fehlt(a).zip(a.plan().an.first());
        if !frei {
            l.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
            p.add_child(&self.ab_leuten(art.ab_einwohnern(), 24.));
        } else if let Some((ordner, zeichen, hinweis)) = bauzeichen(welt, art) {
            if !burg {
                b.set_disabled(true);
                self.matt(&mut b);
            }
            p.add_child(&self.bild(bild(ordner, zeichen), 24., hinweis));
        } else if let Some((n, haus)) = erst {
            self.matt(&mut b);
            b.set_disabled(true);
            p.add_child(&self.bild(baubild(*haus), 26., &texte::einwand(welt, n, a)));
            p.add_child(&self.passend(self.text(if n == regeln::bauen::Nein::OhneHaus { "zuerst" } else { "wartet" }, 16, true), breit - 34.));
        } else {
            // Never wider than the card: whatever takes four or five things says so in two rows.
            let preis = baupreis(welt, a);
            let viele = preis.len() + usize::from(a.taler() > 0);
            let px = [25., 21., 18.][usize::from(viele > 2) + usize::from(viele > 3)];
            let je = if viele > 3 { viele.div_ceil(2) } else { viele };
            let mut posten: Vec<Gd<Control>> = vec![];
            for (x, n, fehlt) in preis {
                let mut q = self.zeile(2);
                q.set_mouse_filter(MouseFilter::PASS);
                q.hinweis(x.name());
                q.add_child(&self.bild(ware(x), px, ""));
                q.add_child(&self.text(&n.to_string(), if px < 25. { 14 } else { 16 }, true));
                if fehlt {
                    knapp(&q);
                }
                posten.push(q.upcast());
            }
            if a.taler() > 0 {
                let mut q = self.zeile(2);
                q.add_child(&self.bild(bild("ware", "taler"), px, ""));
                q.add_child(&self.text(&a.taler().to_string(), if px < 25. { 14 } else { 16 }, true));
                posten.push(q.upcast());
            }
            let mut reihen = self.stapel(0);
            for teil in posten.chunks(je.max(1)) {
                let mut r = self.zeile(if px < 25. { 3 } else { 6 });
                r.set_alignment(box_container::AlignmentMode::CENTER);
                teil.iter().for_each(|q| r.add_child(q));
                reihen.add_child(&r);
            }
            p.add_child(&reihen);
        }
        if frei && leuchtet(welt, art) {
            leuchte(&mut b);
        }
        karte.add_child(&p);
        karte
    }
    /// An order that belongs to a theme but is no house.
    fn tatkarte(&self, zeichen: Option<Gd<Texture2D>>, name: &str, breit: f32, an: bool, geht: bool, hinweis: &str, tu: Wunsch) -> Gd<VBoxContainer> {
        let mut karte = self.stapel(2);
        karte.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut b = self.knopf(zeichen, breit.min(96.), an, hinweis, tu);
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        let mut l = self.passend(self.titel(name, 17, true), breit);
        l.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        if !geht {
            b.set_disabled(true);
            self.matt(&mut b);
            b.add_theme_color_override("icon_disabled_color", Color::from_rgba(0.75, 0.72, 0.7, 0.6));
            l.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
        }
        karte.add_child(&b);
        karte.add_child(&l);
        karte
    }
    /// What the open theme has to offer. Workshops stand in one tray with the house they lean on.
    fn fach(&self, welt: &Welt, g: usize, platz: f32, s: Stand2) -> Gd<PanelContainer> {
        let alles = welt.baustufe().is_some();
        let da: Vec<Art> = GRUPPEN[g].iter().copied().filter(|&a| alles || a == Art::Burg || welt.erlaubt(a)).collect();
        let (weg, wehr, feiern) = (da.contains(&Art::Weg), da.contains(&Art::Burg), GRUPPEN[g].contains(&Art::Festplatz));
        let viele = (da.len() + usize::from(weg) + usize::from(wehr) + usize::from(feiern)) as f32;
        let breit = ((platz - 40.) / viele - 14.).min(112. * SCHRIFT.get()).floor();
        let mut z = self.zeile(8);
        for lade in laden(&da) {
            let (a, dazu) = (lade[0], &lade[1..]);
            let karte = self.baukarte(welt, a, breit, s);
            if dazu.is_empty() {
                let mut r = MarginContainer::new_alloc();
                r.add_theme_constant_override("margin_top", 6);
                r.set_mouse_filter(MouseFilter::IGNORE);
                r.add_child(&karte);
                z.add_child(&r);
                continue;
            }
            let mut kasten = StyleBoxFlat::new_gd();
            kasten.set_bg_color(Color::from_rgba(0.05, 0.02, 0.01, 0.32));
            kasten.set_border_color(Color::from_rgba(0.95, 0.68, 0.36, 0.2));
            kasten.set_border_width_all(1);
            kasten.set_corner_radius_all(10);
            kasten.set_content_margin_all(5.);
            let mut lade = PanelContainer::new_alloc();
            lade.add_theme_stylebox_override("panel", &kasten);
            let mut r = self.zeile(4);
            r.add_child(&karte);
            for &x in dazu {
                r.add_child(&self.baukarte(welt, x, breit, s));
            }
            lade.add_child(&r);
            z.add_child(&lade);
        }
        if wehr {
            let da = welt.bauten.iter().any(|b| b.art == Art::Wachturm && b.fertig());
            let an = s.modus == Modus::Wache;
            let hinweis = if da { "Klick auf die Stelle, an der sich alle Wachen sammeln sollen." } else { "Dafür brauchst du erst einen Wachturm." };
            let mut r = MarginContainer::new_alloc();
            r.add_theme_constant_override("margin_top", 6);
            r.add_child(&self.tatkarte(bild("knopf", "wache"), "Sammelplatz", breit, an, da, hinweis, Wunsch::Modus(if an { Modus::Schau } else { Modus::Wache })));
            z.add_child(&r);
        }
        if feiern {
            let geht = weinfest(welt);
            let hinweis = if geht { "Ein Fass Wein für alle" } else { "Dafür brauchst du ein Fass Wein, und es darf gerade kein Fest sein." };
            let mut r = MarginContainer::new_alloc();
            r.add_theme_constant_override("margin_top", 6);
            r.add_child(&self.tatkarte(bild("knopf", "fest"), "Weinfest", breit, false, geht, hinweis, Wunsch::Tu(Befehl::Fest)));
            z.add_child(&r);
        }
        let mut r = self.rahmen("leiste", 12.);
        r.add_child(&z);
        r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        r
    }
}
/// Each house with everything that leans on it, also what leans on its workshop: the hops stand by the brewhouse, and that by the tavern.
fn laden(da: &[Art]) -> Vec<Vec<Art>> {
    let haus = |a: Art| a.plan().an.iter().copied().find(|h| da.contains(h));
    let oben = |a: Art| std::iter::successors(Some(a), |&a| haus(a)).last().unwrap();
    let mit = |a: Art| std::iter::once(a).chain(da.iter().copied().filter(move |&x| x != a && oben(x) == a)).collect();
    da.iter().copied().filter(|&a| haus(a).is_none()).map(mit).collect()
}
#[test]
fn jede_karte_liegt_in_einer_lade() {
    for g in GRUPPEN {
        let mut da: Vec<Art> = laden(g).concat();
        assert_eq!(da.len(), g.len(), "{da:?}");
        da.retain(|a| !g.contains(a));
        assert!(da.is_empty(), "{da:?}");
    }
}
fn weinfest(welt: &Welt) -> bool {
    welt.bestand(Ware::Wein) > 0 && welt.fest <= 0. && !welt.fest_steht_an()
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
            // Heads are counted once: with how many there is more to build, and after that with what the next rank asks for.
            let ziel = welt.naechster_rang().map_or("", |r| r.name());
            let soll = bed.iter().find(|b| b.was == "leute" && b.ist < b.soll).map(|b| b.soll);
            let mehr = welt.naechste_baustufe();
            let bauen = mehr.map(|n| format!("Ab {n} Einwohnern kannst du mehr bauen."));
            let rang = soll.map(|s| format!("{ziel} erreichst du ab {s:.0} Einwohnern."));
            let zahl = mehr.map(|n| n as f32).or(soll).map_or(koepfe.to_string(), |s| format!("{koepfe}/{s:.0}"));
            let wort = [bauen, rang].into_iter().flatten().collect::<Vec<_>>().join("\n");
            let wort = if wort.is_empty() { "So viele wohnen hier".to_string() } else { wort };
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
        let essen_knapp = welt.essen_reicht() < 2.;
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
            (essen, essen_knapp, frost, welt.taler, (markt, fragt, schuld), [Blatt::Regal, Blatt::Markt].map(|b| s.blatt == Some(b)), not, fehlt, welt.tag()).hash(h);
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
            if essen_knapp {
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
    /// One row of themes. A click opens what belongs to one, large and with its price, in a panel above.
    pub(super) fn leiste(&mut self, welt: &Welt, s: Stand2) {
        let wache = welt.bauten.iter().any(|b| b.art == Art::Wachturm && b.fertig());
        // Whoever has troops, could have them, or has made an enemy.
        let heer = wache || welt.unsere_rotten().next().is_some() || welt.herrschaften.liste.iter().any(|h| welt.feindlich(h.nr));
        // The map and its column of buttons keep the bottom right corner.
        let platz = self.wurzel.get_size().x - KARTE - 82.;
        let breit = ((platz - 50.) / (GRUPPEN.len() + 2) as f32 - 4.).floor().clamp(58., 84.);
        let alle = || GRUPPEN.iter().flat_map(|g| g.iter().copied());
        let st = stempel(|h| {
            (welt.baustufe(), welt.burg_naechstes(), welt.burgbaustelle().map(|b| b.id), platz as i32).hash(h);
            (heer, wache, weinfest(welt), format!("{:?}{:?}", s.modus, s.gruppe)).hash(h);
            alle().for_each(|a| (welt.erlaubt(a), leuchtet(welt, a)).hash(h));
            if let Some(g) = s.gruppe {
                format!("{:?}", s.wahl).hash(h);
                for &a in GRUPPEN[g] {
                    // The cards colour what is missing, and say which house still has to come first.
                    bauzeichen(welt, a).hash(h);
                    baupreis(welt, a).iter().for_each(|p| (p.1, p.2).hash(h));
                    welt.haupthaus_fehlt(a).map(|n| crate::texte::einwand(welt, n, a)).hash(h);
                }
                welt.saat_in().hash(h);
            }
        });
        let w = self.werk.clone();
        self.leiste.setze(st, || {
            let mut z = w.zeile(4);
            for (i, g) in GRUPPEN.iter().enumerate() {
                // Roads have a tool of their own and nothing to choose from first.
                let wege = g == &[Art::Weg] && welt.erlaubt(Art::Weg);
                let offen = if wege { s.modus == Modus::Reihe(Art::Weg) } else { s.gruppe == Some(i) };
                let ab = g.iter().map(|a| a.ab_einwohnern()).min().unwrap_or(0);
                let zu = !g.iter().any(|&a| welt.bau_frei(a));
                let hinweis = if zu { format!("{} · ab {ab} Einwohnern", GRUPPENNAMEN[i]) } else { String::new() };
                let mut b = w.themenknopf(
                    bild(GRUPPENBILD[i].0, GRUPPENBILD[i].1),
                    GRUPPENNAMEN[i],
                    breit,
                    offen,
                    zu && !offen,
                    &hinweis,
                    match offen {
                        true if wege => Wunsch::Modus(Modus::Schau),
                        _ if wege => Wunsch::Weg(crate::strecke::Arbeit::Ziehen),
                        _ => Wunsch::Gruppe(if offen { None } else { Some(i) }),
                    },
                );
                if !offen && g.iter().any(|&a| leuchtet(welt, a)) {
                    leuchte(&mut b);
                }
                z.add_child(&b);
            }
            let mut strich = ColorRect::new_alloc();
            strich.set_color(Color::from_rgba(0.95, 0.68, 0.36, 0.3));
            strich.set_custom_minimum_size(Vector2::new(2., THEMA[1] - 14.));
            strich.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            strich.set_mouse_filter(MouseFilter::IGNORE);
            z.add_child(&strich);
            let an = s.modus == Modus::Heer;
            let mut b = w.themenknopf(
                wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Spiess, THEMA[0]),
                "Truppen",
                breit,
                an,
                !heer,
                if heer { "Rotten aufstellen und führen. Wähle sie mit Klick oder Rahmen. Der Pfeil schickt sie los." } else { "Dafür brauchst du erst einen Wachturm." },
                Wunsch::Modus(if an { Modus::Schau } else { Modus::Heer }),
            );
            b.set_disabled(!heer);
            z.add_child(&b);
            let an = s.modus == Modus::Abriss;
            z.add_child(&w.themenknopf(
                bild("knopf", "abriss"),
                "Abriss",
                breit,
                an,
                false,
                "Klick auf das Gebäude, das du abreißen willst. Die Leute retten brauchbares Material.",
                Wunsch::Modus(if an { Modus::Schau } else { Modus::Abriss }),
            ));
            let mut r = w.rahmen("leiste", 8.);
            r.add_child(&z);
            r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            let mut beide = w.stapel(5);
            if let Some(g) = s.gruppe {
                beide.add_child(&w.fach(welt, g, platz, s));
            }
            beide.add_child(&r);
            Some(beide.upcast())
        });
        // In the middle of what the map leaves free. It grows from there to both sides, so the row itself never moves.
        let x = ((platz - self.wurzel.get_size().x) / 2.).round();
        for seite in [Side::LEFT, Side::RIGHT] {
            for e in [&mut self.leiste, &mut self.zug] {
                if e.knoten.get_offset(seite) != x {
                    e.knoten.set_offset(seite, x);
                }
            }
        }
    }
}
