//! The big sheet of a wide land: names and shields on the map itself, everything else under the mouse. Beside it a short list.
use super::*;
use crate::wappen;
use regeln::orte::{Besitzer, Engenart, Flurart, Fundstand, Kenntnis, NIEMAND, Reiz, SPIELER};

const BLATT: Color = Color::from_rgb(0.93, 0.85, 0.69);

pub(super) fn gebietsname(welt: &Welt, i: usize) -> &str {
    match welt.land.gebiete.get(i) {
        Some(g) if g.kenntnis > Kenntnis::Unbekannt => {
            // Our own seat is called what we christened it.
            let heim = g.eigen && welt.land.orte.sitze.iter().any(|s| s.besitzer == SPIELER && s.gebiet == i);
            if heim { welt.ortsname() } else { &g.name }
        }
        _ => "Unbekanntes Land",
    }
}
pub(super) fn herrensitz(welt: &Welt, b: Besitzer) -> &str {
    welt.land.orte.sitze.iter().find(|s| s.besitzer == b).map_or("", |s| &s.name)
}
/// Who sits in this territory, if somebody of ours was there: his face and what he is called.
pub(super) fn hausherr(welt: &Welt, i: usize) -> Option<(regeln::leute::Wer, u8, String)> {
    let g = welt.land.gebiete.get(i).filter(|g| g.kenntnis == Kenntnis::Erkundet && g.herr > SPIELER)?;
    welt.land.orte.sitze.iter().find(|s| s.gebiet == i && s.besitzer == g.herr)?;
    let p = &welt.herrschaft(g.herr - 2)?.haus.herr;
    Some((p.wer, p.gesicht, p.name.clone()))
}
/// The picture of why one would want it, and in words.
pub(super) fn reizbild(r: Reiz) -> (&'static str, &'static str, &'static str) {
    match r {
        Reiz::Erz => ("ware", "eisen", "Erz"),
        Reiz::Salz => ("ware", "salz", "Salz"),
        Reiz::Acker => ("ware", "korn", "Guter Acker"),
        Reiz::Furt => ("knopf", "weg", "Übergang"),
        Reiz::Aussicht => ("bau", "wachturm", "Weite Sicht"),
        Reiz::Altwald => ("ware", "stamm", "Alter Wald"),
        Reiz::Fischwasser => ("ware", "fisch", "Fischwasser"),
    }
}
/// The three heaps of the list, in this order.
#[derive(Clone, Copy)]
enum Haufen {
    Herr,
    Frei,
    Unser,
}
impl Werk {
    /// The painted sheet comes at once, names and rows follow one in each picture.
    pub(super) fn landtafel(&self, welt: &Welt, px: f32) -> (Gd<HBoxContainer>, Gd<ScrollContainer>, Nachzug) {
        let mut z = self.zeile(18);
        let mut r = self.bild(Some(landkarte(welt)), px, "");
        r.set_mouse_filter(MouseFilter::STOP);
        r.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        karte::leuchten(welt, &r, px);
        let gegend = Gegend::von(&welt.land);
        let post = self.post.clone();
        r.signals().gui_input().connect(move |e| {
            if let Ok(e) = e.try_cast::<InputEventMouseButton>()
                && e.is_pressed()
                && e.get_button_index() == godot::global::MouseButton::LEFT
            {
                let p = e.get_position() / px;
                post.borrow_mut().push(Wunsch::Hin(gegend.im_land([p.x, p.y])));
            }
        });
        // Passes, fords, bridges and finds are drawn on the sheet, here they only get their names.
        let kennt = |g: usize| welt.land.gebiete.get(g).map_or(Kenntnis::Unbekannt, |x| x.kenntnis);
        let mut merk = |o: Ort, was: String| {
            let mut k = Control::new_alloc();
            k.set_mouse_filter(MouseFilter::PASS);
            k.set_size(Vector2::splat(24.));
            k.set_position(Vector2::from_array(gegend.auf_der_karte(o)) * px - Vector2::splat(12.));
            k.hinweis(&was);
            r.add_child(&k);
        };
        for e in welt.land.orte.engen.iter().filter(|e| e.gebiete.iter().any(|&g| kennt(g) > Kenntnis::Unbekannt)) {
            let art = match e.art {
                Engenart::Pass => "Pass",
                Engenart::Furt => "Furt",
                Engenart::Bruecke => "Brücke",
            };
            merk(e.ort, if e.name.to_lowercase().contains(&art.to_lowercase()) { e.name.clone() } else { format!("{}, {art}", e.name) });
        }
        for f in welt.land.orte.fundorte.iter().filter(|f| f.stand != Fundstand::Verborgen) {
            merk(f.ort, f.art.name().into());
        }
        z.add_child(&r);
        let mut s = self.stapel(12);
        s.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN - 18. - px, 0.));
        for wort in ["Nachbarn", "Noch frei", "Unser Land"] {
            let mut h = self.stapel(5);
            h.add_child(&self.titel(wort, 20, false));
            h.hide();
            s.add_child(&h);
        }
        let mut l = ScrollContainer::new_alloc();
        l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        l.add_child(&s);
        z.add_child(&l);
        let schritte = welt.land.gebiete.len() + welt.land.orte.fluren.len();
        (z, l, Nachzug { px, karte: r, liste: s, naechstes: 0, offen: 0, schritte, belegt: vec![] })
    }
    /// The next name: first the territories, those of the lords before all others, then woods and waters where room is left.
    pub(super) fn landschritt(&self, welt: &Welt, n: &mut Nachzug, k: usize) {
        let g = welt.land.gebiete.len();
        if k >= g {
            return self.flurname(welt, n, k - g);
        }
        if welt.land.gebiete[k].kenntnis == Kenntnis::Unbekannt {
            return;
        }
        let herr = welt.land.besitzer(k);
        let sitz = welt.land.orte.sitze.iter().find(|s| s.gebiet == k);
        self.ortsname(welt, n, k, herr, sitz.map(|s| s.burg.ort));
        // A lord stands in the list once, however much is his. Of the free ones only those next to us, the others are on the map.
        let neben = || welt.land.angrenzend(k).into_iter().any(|g| welt.land.gebiete[g].eigen);
        if herr == SPIELER || sitz.is_some() || herr == NIEMAND && neben() {
            self.gebietszeile(welt, n, k, herr);
        }
    }
    fn ortsname(&self, welt: &Welt, n: &mut Nachzug, i: usize, herr: Besitzer, burg: Option<Ort>) {
        let x = &welt.land.gebiete[i];
        let (px, gegend) = (n.px, Gegend::von(&welt.land));
        let zu = |p: Ort| Vector2::from_array(gegend.auf_der_karte(p)) * px;
        let mut b = Button::new_alloc();
        b.set_text(gebietsname(welt, i));
        self.verdrahte(&mut b, "", Wunsch::Wahl(Wahl::Gebiet(i)));
        for art in ["normal", "hover", "pressed", "focus"] {
            b.add_theme_stylebox_override(art, &StyleBoxEmpty::new_gd());
        }
        b.add_theme_font_override("font", &self.fett);
        b.add_theme_font_size_override("font_size", gross(if burg.is_some() { 17 } else { 15 }));
        b.add_theme_constant_override("outline_size", 7);
        b.add_theme_color_override("font_outline_color", Color::from_rgba(BLATT.r, BLATT.g, BLATT.b, 0.82));
        let tinte = match herr {
            SPIELER => Color::from_rgb(0.07, 0.2, 0.42),
            _ if x.kenntnis == Kenntnis::Erkundet => TINTE,
            _ => Color::from_rgb(0.36, 0.25, 0.16),
        };
        b.add_theme_color_override("font_color", tinte);
        for c in ["font_hover_color", "font_pressed_color", "font_hover_pressed_color"] {
            b.add_theme_color_override(c, SCHLECHT);
        }
        b.zettel(gebietsname(welt, i), self.gebietszettel(welt, i));
        n.karte.add_child(&b);
        let gr = b.get_combined_minimum_size();
        let wunsch = burg.map_or_else(|| zu(x.mitte) - gr / 2., |o| zu(o) + Vector2::new(-gr.x / 2., if herr == SPIELER { -gr.y - 6. } else { 5. }));
        let p = haenge(n, wunsch, gr).unwrap_or(wunsch);
        n.belegt.push(Rect2::new(p, gr));
        b.set_position(p.round());
        // The shield hangs over his castle.
        if let (Some(o), Some(w)) = (burg, wappen::des_besitzers(welt, herr)) {
            let mut s = self.bild(wappen::schild(w, 34.), 34., "");
            s.set_mouse_filter(MouseFilter::IGNORE);
            n.karte.add_child(&s);
            s.set_size(Vector2::splat(34.));
            let q = zu(o) - Vector2::new(17., 45.);
            s.set_position(Vector2::new(q.x, q.y.max(3.)).round());
            n.belegt.push(Rect2::new(q, Vector2::splat(34.)));
        }
        if x.lager.is_some() {
            let mut d = self.bild(bild("gesicht", "raeuber"), 30., "Räuberlager");
            n.karte.add_child(&d);
            let q = Vector2::new(if p.x > 34. { p.x - 31. } else { p.x + gr.x + 1. }, p.y + gr.y / 2. - 15.);
            d.set_position(q.round());
            n.belegt.push(Rect2::new(q, Vector2::splat(30.)));
        }
    }
    /// Mountains and waters in slanted letters along what they name, if somebody has seen them and nothing else is there.
    fn flurname(&self, welt: &Welt, n: &mut Nachzug, k: usize) {
        let f = &welt.land.orte.fluren[k];
        let (px, gegend) = (n.px, Gegend::von(&welt.land));
        if welt.land.gebiete[welt.land.gebiet(f.ort)].kenntnis == Kenntnis::Unbekannt {
            return;
        }
        let mut l = self.text(&f.name, 14, false);
        let mut schrift = schrift("Alegreya", 600.);
        schrift.set_variation_transform(Transform2D::from_cols(Vector2::new(1., 0.22), Vector2::new(0., 1.), Vector2::ZERO));
        l.add_theme_font_override("font", &schrift);
        l.add_theme_constant_override("outline_size", 5);
        l.add_theme_color_override("font_outline_color", Color::from_rgba(BLATT.r, BLATT.g, BLATT.b, 0.7));
        let nass = matches!(f.art, Flurart::Fluss | Flurart::See);
        l.add_theme_color_override("font_color", if nass { Color::from_rgb(0.1, 0.28, 0.42) } else { Color::from_rgb(0.34, 0.22, 0.14) });
        n.karte.add_child(&l);
        let gr = l.get_combined_minimum_size();
        // The way a river runs: where most of it is wet a few steps on.
        let dreh = if f.art == Flurart::Fluss {
            let lauf = |w: f32| (-12..=12).filter(|i| welt.land.y([f.ort[0] + w.sin() * *i as f32 * 4., f.ort[1] + w.cos() * *i as f32 * 4.]) < 0.).count();
            (0..24).map(|i| i as f32 / 24. * std::f32::consts::PI).max_by_key(|w| lauf(*w)).unwrap_or(0.)
        } else if f.art == Flurart::See {
            std::f32::consts::FRAC_PI_2
        } else {
            f.dreh
        };
        let (s, c) = dreh.sin_cos();
        let (s, c) = if s < 0. || s < 0.05 && c > 0. { (-s, -c) } else { (s, c) };
        let mitte = Vector2::from_array(gegend.auf_der_karte(f.ort)) * px;
        let um = Vector2::new(gr.x * s.abs() + gr.y * c.abs(), gr.x * c.abs() + gr.y * s.abs());
        let hin = if f.art == Flurart::See { mitte + Vector2::new(0., f.weit / 2. / gegend.n as f32 * px + gr.y * 0.4) } else { mitte };
        let Some(p) = haenge(n, hin - um / 2., um).filter(|p| p.distance_to(hin - um / 2.) < 60.) else {
            l.queue_free();
            return;
        };
        n.belegt.push(Rect2::new(p, um));
        l.set_size(gr);
        l.set_pivot_offset(gr / 2.);
        l.set_rotation(c.atan2(s));
        l.set_position((p + um / 2. - gr / 2.).round());
    }
    /// Whose it is, what it is worth and what it costs.
    fn gebietszettel(&self, welt: &Welt, i: usize) -> Zettel {
        let (w, x) = (self.clone(), &welt.land.gebiete[i]);
        let herr = welt.land.besitzer(i);
        let arme = wappen::des_besitzers(welt, herr);
        let sitz = welt.land.orte.sitze.iter().find(|s| s.gebiet == i && herr > SPIELER && x.kenntnis == Kenntnis::Erkundet).map(|s| (s.ueberfluss, s.mangel));
        let stand = match herr {
            SPIELER => "Gehört uns".to_string(),
            NIEMAND if x.lager.is_some() => "Hier sitzen Räuber".into(),
            NIEMAND if welt.zieht_aus(i) => "Wird gerade abgesteckt".into(),
            NIEMAND => String::new(),
            _ if welt.land.orte.sitze.iter().any(|s| s.gebiet == i) => String::new(),
            _ => format!("Gehört zu {}", herrensitz(welt, herr)),
        };
        let person = hausherr(welt, i);
        let preis = (herr == NIEMAND && x.lager.is_none() && !welt.zieht_aus(i)).then_some((x.preis, x.preis <= welt.taler));
        let (name, reiz, sicher) = (gebietsname(welt, i).to_string(), x.reiz, x.kenntnis == Kenntnis::Erkundet);
        Rc::new(move || {
            let mut s = w.stapel(5);
            let mut k = w.zeile(8);
            if let Some(a) = arme {
                k.add_child(&w.bild(wappen::schild(a, 40.), 40., ""));
            }
            k.add_child(&w.titel(&name, 21, false));
            s.add_child(&k);
            if let Some((wer, gesicht, name)) = &person {
                let mut z = w.zeile(8);
                z.add_child(&w.bild(bildnis(*wer, *gesicht), 40., ""));
                z.add_child(&w.text(name, 18, false));
                s.add_child(&z);
            }
            if !stand.is_empty() {
                s.add_child(&w.text(&stand, 17, false));
            }
            let mut z = w.zeile(8);
            if let Some((ordner, bildname, wort)) = reiz.map(reizbild) {
                let mut b = w.bild(bild(ordner, bildname), 28., "");
                if !sicher {
                    b.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
                }
                z.add_child(&b);
                z.add_child(&w.text(&if sicher { wort.to_string() } else { format!("{wort}, sagt man") }, 17, false));
            }
            s.add_child(&z);
            if let Some((viel, wenig)) = sitz {
                let mut z = w.zeile(10);
                for (was, wort) in [(viel, "hat er reichlich"), (wenig, "fehlt ihm")] {
                    z.add_child(&w.bild(ware(was), 28., ""));
                    z.add_child(&w.text(wort, 17, false));
                }
                s.add_child(&z);
            }
            if let Some((taler, reicht)) = preis {
                let mut z = w.zeile(5);
                z.add_child(&w.bild(bild("ware", "taler"), 26., ""));
                let mut l = w.text(&taler.to_string(), 19, false);
                if !reicht {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
                s.add_child(&z);
            }
            s.upcast()
        })
    }
    /// One line of the list. A click goes there, and the panel beside it has all that can be done.
    fn gebietszeile(&self, welt: &Welt, n: &mut Nachzug, i: usize, herr: Besitzer) {
        let x = &welt.land.gebiete[i];
        let haufen = match herr {
            NIEMAND => Haufen::Frei,
            SPIELER => Haufen::Unser,
            _ => Haufen::Herr,
        };
        let mut z = self.zeile(7);
        if let Some(a) = wappen::des_besitzers(welt, herr) {
            z.add_child(&self.bild(wappen::schild(a, 32.), 32., ""));
        }
        z.add_child(&self.titel(gebietsname(welt, i), 18, true));
        z.add_child(&self.luft());
        match haufen {
            Haufen::Herr => {
                let hat = (0..welt.land.gebiete.len()).filter(|&g| welt.land.besitzer(g) == herr && welt.land.gebiete[g].kenntnis > Kenntnis::Unbekannt).count();
                z.add_child(&self.bild(bild("knopf", "karte"), 24., ""));
                z.add_child(&self.text(&hat.to_string(), 18, true));
            }
            _ => {
                if let Some((ordner, name, _)) = x.reiz.map(reizbild) {
                    let mut b = self.bild(bild(ordner, name), 26., "");
                    if x.kenntnis != Kenntnis::Erkundet {
                        b.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
                    }
                    z.add_child(&b);
                }
                if welt.zieht_aus(i) {
                    let steht = x.marken.iter().filter(|m| m.steht).count();
                    z.add_child(&self.text(&format!("{steht}/{}", x.marken.len()), 18, true));
                } else if x.lager.is_some() {
                    z.add_child(&self.bild(bild("gesicht", "raeuber"), 30., ""));
                } else if herr == NIEMAND {
                    z.add_child(&self.bild(bild("ware", "taler"), 24., ""));
                    let mut l = self.text(&x.preis.to_string(), 18, true);
                    if x.preis > welt.taler {
                        l.add_theme_color_override("font_color", Color::from_rgb(1., 0.62, 0.5));
                    }
                    z.add_child(&l);
                }
            }
        }
        stumm(&z.clone().upcast());
        let mut b = self.zeilenknopf(&mut z, 0., Wunsch::Wahl(Wahl::Gebiet(i)));
        b.set_h_size_flags(SizeFlags::EXPAND_FILL);
        b.zettel(gebietsname(welt, i), self.gebietszettel(welt, i));
        if let Some(mut h) = n.liste.get_child(haufen as i32).and_then(|h| h.try_cast::<VBoxContainer>().ok()) {
            h.add_child(&b);
            h.show();
        }
    }
}
/// The nearest place where nothing hangs yet and that is still on the sheet.
fn haenge(n: &Nachzug, wunsch: Vector2, gr: Vector2) -> Option<Vector2> {
    let rand = |p: Vector2| Vector2::new(p.x.clamp(8., (n.px - gr.x - 8.).max(8.)), p.y.clamp(6., (n.px - gr.y - 6.).max(6.)));
    let frei = |p: &Vector2| n.belegt.iter().all(|o| !o.intersects(Rect2::new(*p, gr)));
    let w = rand(wunsch);
    (0..99).map(|k| rand(w + Vector2::new((k / 11 - 4) as f32 * 16., (k % 11 - 5) as f32 * 11.))).filter(frei).min_by(|a, b| a.distance_to(w).total_cmp(&b.distance_to(w)))
}
