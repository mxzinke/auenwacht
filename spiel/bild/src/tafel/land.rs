//! The lands around the valley, and the veins in the rock.
use super::*;
use regeln::orte::Kenntnis;

/// What is still to come on the map sheet.
pub(super) struct Nachzug {
    /// Side of the map.
    pub(super) px: f32,
    pub(super) karte: Gd<TextureRect>,
    pub(super) liste: Gd<VBoxContainer>,
    pub(super) naechstes: usize,
    /// How many of the list are still to be had.
    pub(super) offen: i32,
    pub(super) schritte: usize,
    /// Where names and shields hang already.
    pub(super) belegt: Vec<Rect2>,
}
/// Everything the sheets about territories show.
pub(super) fn landstempel(welt: &Welt) -> u64 {
    stempel(|h| {
        welt.herrschaften.anschluss.tage.hash(h);
        // On the sheet of a wide land nothing but what one can afford depends on the purse.
        let beutel = if karte::weit(&welt.land) { welt.land.gebiete.iter().filter(|g| g.preis <= welt.taler).count() as i32 } else { welt.taler };
        (beutel, welt.bauten.len(), welt.erlaubt(Art::Vorposten), karte::gefordert(welt)).hash(h);
        welt.land.gebiete.iter().for_each(|g| (g.eigen, g.herr, g.kenntnis, g.name.as_str()).hash(h));
        welt.land.gebiete.iter().for_each(|g| (g.lager.is_some(), g.kauf.is_some(), g.marken.iter().filter(|m| m.steht).count()).hash(h));
        welt.adern.iter().for_each(|a| (a.menge > 0, a.auftrag, a.wissen as u8, a.was as u8).hash(h));
        welt.banden.iter().for_each(|b| (b.lager, b.koepfe).hash(h));
        welt.dorf().filter(|m| welt.ist_wache(m)).count().hash(h);
    })
}
impl Werk {
    pub(super) fn adertafel(&self, welt: &Welt, i: usize) -> Gd<VBoxContainer> {
        use regeln::gebiet::Wissen as W;
        let a = &welt.adern[i];
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        let wie = match a.wissen {
            W::Vielleicht => "vielleicht",
            W::Wahrscheinlich => "wahrscheinlich",
            W::Sicher => "sicher",
        };
        r.add_child(&self.zahl(wie, 19, false, "So sicher sind wir, dass hier wirklich etwas liegt"));
        if a.wissen == W::Sicher {
            let mut z = self.zeile(8);
            z.add_child(&self.balken(a.menge as f32 / 200., 130., 14., WEISS));
            z.add_child(&self.zahl(&a.menge.to_string(), 20, false, "So viel liegt noch im Berg"));
            r.add_child(&z);
        }
        t.add_child(&self.kopf(ware(a.was), &r));
        let mut z = self.zeile(8);
        if a.wissen != W::Sicher {
            z.add_child(&self.knopf(
                bild("knopf", "schuerfer"),
                54.,
                a.auftrag,
                if a.auftrag { "Der Schürfer ist unterwegs. Klick noch einmal, um ihn zurückzurufen." } else { "Schick einen Schürfer, um das Vorkommen prüfen zu lassen." },
                Wunsch::Tu(Befehl::Schuerfen(i as u32)),
            ));
        }
        let hier = welt.land.gebiet(a.ort);
        if !welt.land.gebiete[hier].eigen {
            z.add_child(&self.knopf(
                bild("knopf", "karte"),
                54.,
                false,
                &format!("Die Stelle liegt im fremden Gebiet „{}“.", welt.land.gebiete[hier].name),
                Wunsch::Wahl(Wahl::Gebiet(hier)),
            ));
        } else if welt.erlaubt(Art::Stollen) {
            // A mine leans on a hut, and that has to stand near the vein.
            let art = if crate::rat::huette_bei(welt, a.ort) { Art::Stollen } else { Art::Berghuette };
            z.add_child(&self.bauknopf(welt, art, 54., false, Wunsch::Modus(Modus::Bau(art))));
        }
        if z.get_child_count() > 0 {
            t.add_child(&z);
        } else {
            z.free();
        }
        t
    }
    /// What a territory yields, as pictures; ore only as far as one knows.
    pub(super) fn ertrag(&self, welt: &Welt, i: usize, px: f32) -> Gd<HBoxContainer> {
        let g = &welt.land.gebiete[i];
        let mut z = self.zeile(8);
        if g.kenntnis == Kenntnis::Unbekannt {
            return z;
        }
        if let Some((ordner, name, sagt)) = g.reiz.map(landtafel::reizbild) {
            let mut b = self.bild(bild(ordner, name), px, if g.kenntnis == Kenntnis::Erkundet { sagt } else { "Das erzählt man sich, gesehen hat es noch keiner." });
            if g.kenntnis != Kenntnis::Erkundet {
                b.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
            }
            z.add_child(&b);
        }
        // What draws people here says it already, in a picture of its own.
        for (wort, w, sagt) in [
            ("Wald", Ware::Stamm, "Viel Wald"),
            ("Fels", Ware::Stein, "Guter Fels"),
            ("Fisch", Ware::Fisch, "Fischreiches Wasser"),
            ("cker", Ware::Korn, "Der beste Ackerboden im Tal"),
        ] {
            if g.reiz.is_none() && g.schatz.contains(wort) {
                z.add_child(&self.bild(ware(w), px, sagt));
            }
        }
        for a in welt.adern.iter().filter(|a| a.menge > 0 && g.kenntnis == Kenntnis::Erkundet && welt.land.gebiet(a.ort) == i) {
            let wie = a.wissen as usize;
            let mut b = self.bild(ware(a.was), px, &format!("{}, {}", a.was.name(), ["vielleicht", "wahrscheinlich", "ganz sicher"][wie]));
            b.set_modulate(Color::from_rgba(1., 1., 1., [0.5, 0.75, 1.][wie]));
            z.add_child(&b);
        }
        z
    }
    /// How it becomes ours: buy it, settle it, or drive the robbers out.
    pub(super) fn erwerb(&self, welt: &Welt, i: usize) -> Gd<HBoxContainer> {
        let g = &welt.land.gebiete[i];
        let mut z = self.zeile(9);
        if let Some(w) = crate::wappen::des_besitzers(welt, welt.land.besitzer(i)).filter(|_| g.kenntnis > Kenntnis::Unbekannt) {
            z.add_child(&self.bild(crate::wappen::schild(w, 44.), 44., ""));
            if let Some((wer, gesicht, name)) = landtafel::hausherr(welt, i) {
                z.add_child(&self.bild(bildnis(wer, gesicht), 44., ""));
                z.add_child(&self.text(&format!("Hier wohnt {name}."), 18, false));
            } else {
                let sitz = landtafel::herrensitz(welt, welt.land.besitzer(i));
                let sagt = if sitz == landtafel::gebietsname(welt, i) { "Hier hat ein Nachbar seine Burg.".to_string() } else { format!("Gehört zu {sitz}") };
                z.add_child(&self.text(&sagt, 18, false));
            }
        } else if g.kenntnis == Kenntnis::Unbekannt {
            z.add_child(&self.text("Hier war noch niemand von uns.", 18, false));
        } else if g.eigen {
            z.add_child(&self.bild(bild("knopf", "ja"), 34., ""));
            z.add_child(&self.text("Gehört uns", 18, false));
        } else if welt.zieht_aus(i) {
            let steht = g.marken.iter().filter(|m| m.steht).count();
            let hin = g.marken.iter().find(|m| !m.steht).map_or(g.mitte, |m| m.ort);
            z.add_child(&self.knopf(bild("knopf", "karte"), 44., true, "Du hast das Gebiet bezahlt. Klick hier, um zu sehen, wo deine Leute es abstecken.", Wunsch::Hin(hin)));
            z.add_child(&self.balken(steht as f32 / g.marken.len().max(1) as f32, 110., 14., WEISS));
            z.add_child(&self.zahl(&format!("{steht}/{}", g.marken.len()), 20, false, "Sobald die letzte Fahne steht, gehört das Gebiet dir."));
        } else if g.lager.is_some() {
            let n = welt.banden.iter().find(|b| b.lager == Some(i)).map_or(5, |b| b.koepfe);
            let wir = welt.dorf().filter(|m| welt.ist_wache(m)).count();
            let ohne: u16 = welt.bauten.iter().filter(|b| b.art == Art::Wachturm).map(|b| welt.unbewaffnet(b)).sum();
            z.add_child(&self.bild(bild("gesicht", "raeuber"), 42., "Hier lagern Räuber. Du kannst das Gebiet nicht kaufen, solange sie dort sind."));
            z.add_child(&self.zahl(&n.to_string(), 22, false, "So viele Räuber sitzen dort"));
            z.add_child(&self.text("gegen", 17, false));
            z.add_child(&self.bild(bild("gesicht", "wache"), 42., "Unsere Wachen"));
            let mut l = self.zahl(
                &wir.to_string(),
                22,
                false,
                &if ohne > 0 { format!("So viele Wachen stehen bereit. Davon fehlt bei {ohne} die Waffe.") } else { "So viele Wachen haben wir".into() },
            );
            l.add_theme_color_override("font_color", if wir as u16 > n + ohne { GUT } else { SCHLECHT });
            z.add_child(&l);
            z.add_child(&self.luft());
            let mut b = self.knopf(
                bild("knopf", "wache"),
                48.,
                false,
                "Schick alle Wachen gegen das Räuberlager.",
                if wir > 0 { Wunsch::Erobern(i) } else { Wunsch::Sag("Dafür brauchst du Wachen. Bau einen Wachturm und besetze ihn.".into()) },
            );
            if wir == 0 {
                self.matt(&mut b);
            }
            z.add_child(&b);
        } else {
            let reich = welt.taler >= g.preis;
            let mut k = self.zeile(4);
            k.add_child(&self.bild(bild("ware", "taler"), 34., ""));
            let mut l = self.text(&g.preis.to_string(), 23, true);
            if !reich {
                l.add_theme_color_override("font_color", Color::from_rgb(1., 0.62, 0.5));
            }
            k.add_child(&l);
            stumm(&k.clone().upcast());
            // A purse is not opened by a slip of the hand: the price asks back in its own place.
            let mut b = self.zeilenknopf(&mut k, 96., Wunsch::Sag(String::new()));
            b.hinweis(&umbrich(&if reich {
                format!("Du kaufst „{}“. Danach stecken drei Leute das Gebiet ab.", g.name)
            } else {
                format!("Für den Kauf hast du {} von {} Talern.", welt.taler, g.preis)
            }));
            z.add_child(&b);
            if reich {
                let mut frage = self.zeile(7);
                let mut l = self.zahl(&format!("−{}", g.preis), 23, false, "So viel geht aus dem Beutel");
                l.add_theme_color_override("font_color", SCHLECHT);
                frage.add_child(&l);
                frage.add_child(&self.bild(bild("ware", "taler"), 28., ""));
                frage.add_child(&self.knopf(bild("knopf", "ja"), 46., false, &format!("Klick hier, um „{}“ zu kaufen.", g.name), Wunsch::Tu(Befehl::Gebiet(i))));
                let nein = self.knopf(bild("knopf", "nein"), 46., false, "Doch nicht", Wunsch::Sag(String::new()));
                frage.add_child(&nein);
                frage.hide();
                z.add_child(&frage);
                let (mut x, mut y) = (b.clone(), frage.clone());
                b.signals().pressed().connect(move || {
                    x.hide();
                    y.show();
                });
                let (mut x, mut y) = (b.clone(), frage.clone());
                nein.signals().pressed().connect(move || {
                    x.show();
                    y.hide();
                });
            } else {
                self.matt(&mut b);
            }
            z.add_child(&self.text("oder", 17, false));
            if welt.bauten.iter().any(|b| b.art == Art::Vorposten && welt.land.gebiet(b.ort) == i) {
                z.add_child(&self.bild(baubild(Art::Vorposten), 48., "Der Vorposten ist im Bau. Wenn er fertig ist, gehört das Gebiet dir."));
            } else if welt.erlaubt(Art::Vorposten) {
                z.add_child(&self.bauknopf(welt, Art::Vorposten, 50., false, Wunsch::Besiedeln(i)));
            } else {
                let wort = "Du kannst hier später einen Vorposten bauen, um das Land zu gewinnen.";
                let mut b = self.knopf(baubild(Art::Vorposten), 50., false, wort, Wunsch::Sag(wort.into()));
                self.matt(&mut b);
                z.add_child(&b);
            }
        }
        z
    }
    pub(super) fn gebietstafel(&self, welt: &Welt, i: usize) -> Gd<VBoxContainer> {
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        r.add_child(&self.ertrag(welt, i, 36.));
        t.add_child(&self.kopf(bild("knopf", "karte"), &r));
        if let Some(k) = welt.land.orte.weiler.iter().position(|w| w.gebiet == i)
            && let Some(z) = self.weilerzeile(welt, k)
        {
            t.add_child(&z);
        }
        // Nothing to be bought where nobody has been, or where a lord sits.
        if welt.land.besitzer(i) > regeln::orte::SPIELER || welt.land.gebiete[i].kenntnis == Kenntnis::Unbekannt {
            t.add_child(&self.erwerb(welt, i));
            return t;
        }
        // As long as neither coins nor an outpost could win it, it is simply somebody else's.
        if welt.taler < welt.land.gebiete[i].preis && !welt.erlaubt(Art::Vorposten) && !welt.land.gebiete[i].eigen {
            t.add_child(&self.satz("Dieses Gebiet gehört dir noch nicht.", 17, 230.));
        } else {
            t.add_child(&self.erwerb(welt, i));
        }
        t
    }
    /// The painted sheet comes at once, names and offers follow one territory in each picture.
    pub(super) fn karte(&self, welt: &Welt, px: f32) -> (Gd<HBoxContainer>, Gd<ScrollContainer>, Nachzug) {
        let mut z = self.zeile(18);
        let mut r = self.bild(Some(landkarte(welt)), px, "");
        r.set_mouse_filter(MouseFilter::STOP);
        r.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        karte::leuchten(welt, &r, px);
        let gegend = Gegend::von(&welt.land);
        let zu = move |p: Ort| Vector2::from_array(gegend.auf_der_karte(p)) * px;
        let adern: Vec<_> = welt.adern.iter().enumerate().filter(|(_, a)| a.menge > 0).collect();
        for (i, a) in adern {
            let wie = a.wissen as usize;
            let sicher = a.wissen == regeln::gebiet::Wissen::Sicher;
            let tut = if sicher {
                "Klick hier, um das Gebiet zu sehen."
            } else if a.auftrag {
                "Der Schürfer ist unterwegs. Klick noch einmal, um ihn zurückzurufen."
            } else {
                "Klick hier, damit ein Schürfer das Vorkommen prüft."
            };
            let tu = if sicher { Wunsch::Wahl(Wahl::Ader(i)) } else { Wunsch::Tu(Befehl::Schuerfen(i as u32)) };
            let mut b = if sicher { Self::medaillon } else { Self::knopf }(
                self,
                ware(a.was),
                36.,
                a.auftrag,
                &format!("{}, {}. {tut}", a.was.name(), ["vielleicht", "wahrscheinlich", "ganz sicher"][wie]),
                tu,
            );
            r.add_child(&b);
            b.set_position(zu(a.ort) - Vector2::new(18., 18.));
            if !sicher {
                // On the way: the man with the pick. Else a question mark, the paler the less one knows.
                let mut z = if a.auftrag { self.bild(bild("knopf", "schuerfer"), 22., "").upcast::<Control>() } else { self.text("?", 17, true).upcast() };
                z.set_mouse_filter(MouseFilter::IGNORE);
                b.add_child(&z);
                z.set_position(Vector2::new(20., if a.auftrag { 17. } else { 11. }));
                b.add_theme_color_override("icon_normal_color", Color::from_rgba(1., 1., 1., if a.auftrag { 1. } else { [0.5, 0.75, 1.][wie] }));
            }
        }
        let post = self.post.clone();
        r.signals().gui_input().connect(move |e| {
            if let Ok(e) = e.try_cast::<InputEventMouseButton>() {
                if e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT {
                    let p = e.get_position() / px;
                    post.borrow_mut().push(Wunsch::Hin(gegend.im_land([p.x, p.y])));
                }
            }
        });
        z.add_child(&r);
        // The map stays, only the offers beside it are rolled.
        let mut s = self.stapel(9);
        s.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN - 18. - px, 0.));
        let mut l = ScrollContainer::new_alloc();
        l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        l.add_child(&s);
        z.add_child(&l);
        (z, l, Nachzug { px, karte: r, liste: s, naechstes: 0, offen: 0, schritte: welt.land.gebiete.len(), belegt: vec![] })
    }
    /// Name, camp and offer of one territory.
    pub(super) fn landzeile(&self, welt: &Welt, n: &mut Nachzug, i: usize) {
        let g = &welt.land.gebiete[i];
        let (px, r) = (n.px, &mut n.karte);
        let gegend = Gegend::von(&welt.land);
        let zu = move |p: Ort| Vector2::from_array(gegend.auf_der_karte(p)) * px;
        // What hangs there already: veins, camps and the names before this one.
        let orte: Vec<Rect2> =
            r.get_children().iter_shared().filter_map(|k| k.try_cast::<Control>().ok()).map(|k| Rect2::new(k.get_position(), k.get_combined_minimum_size())).collect();
        let mut b = self.wortknopf(&g.name, 0., Wunsch::Wahl(Wahl::Gebiet(i)));
        b.add_theme_font_size_override("font_size", gross(17));
        for (art, name) in [("normal", "schild"), ("hover", "knopf_hell"), ("pressed", "knopf_gedrueckt")] {
            let mut k = kasten(name, 3.);
            for s in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM] {
                k.set_texture_margin(s, 9.);
            }
            k.set_content_margin(Side::LEFT, 11.);
            k.set_content_margin(Side::RIGHT, 11.);
            b.add_theme_stylebox_override(art, &k);
        }
        b.set_custom_minimum_size(Vector2::ZERO);
        if !g.eigen {
            b.add_theme_color_override("font_color", Color::from_rgb(0.86, 0.8, 0.7));
        }
        b.hinweis(if g.eigen {
            "Gehört uns"
        } else if welt.zieht_aus(i) {
            "Wird gerade abgesteckt"
        } else if g.lager.is_some() {
            "Hier sitzen Räuber"
        } else {
            "Noch zu haben"
        });
        r.add_child(&b);
        // Never on top of any of it, never beyond the edge.
        let gr = b.get_combined_minimum_size();
        let m = zu(g.mitte) - gr / 2.;
        let m = Vector2::new(m.x.clamp(4., px - gr.x - 4.), m.y);
        let frei = |p: &Vector2| orte.iter().all(|o| !o.intersects(Rect2::new(*p, gr)));
        let p = (0..63)
            .map(|k| Vector2::new(((k / 9) as f32 - 3.) * 24., (k % 9 - 4) as f32 * 20.))
            .map(|d| Vector2::new((m.x + d.x).clamp(4., px - gr.x - 4.), (m.y + d.y).clamp(4., px - gr.y - 4.)))
            .filter(frei)
            .min_by(|a, b| a.distance_to(m).total_cmp(&b.distance_to(m)))
            .unwrap_or(m);
        b.set_position(p);
        if g.lager.is_some() {
            let mut d = self.bild(bild("gesicht", "raeuber"), 40., "Räuberlager");
            r.add_child(&d);
            d.set_position(Vector2::new(if p.x > 44. { p.x - 42. } else { p.x + gr.x + 2. }, p.y + gr.y / 2. - 20.));
        }
        if i == 0 {
            return;
        }
        let mut r = self.rahmen("sprechblase", 9.);
        r.set_h_size_flags(SizeFlags::EXPAND_FILL);
        let mut v = self.stapel(5);
        let mut k = self.zeile(8);
        if g.eigen {
            k.add_child(&self.bild(bild("knopf", "ja"), 26., "Gehört uns"));
        }
        k.add_child(&self.titel(&g.name, 21, false));
        k.add_child(&self.luft());
        k.add_child(&self.ertrag(welt, i, 28.));
        v.add_child(&k);
        if !g.eigen {
            v.add_child(&self.erwerb(welt, i));
        }
        r.add_child(&v);
        n.liste.add_child(&r);
        // What is still to be had stands on top, ours below.
        if !g.eigen {
            n.liste.move_child(&r, n.offen);
            n.offen += 1;
        }
    }
}
