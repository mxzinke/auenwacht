//! Wendelin's house book: chapters at the left, the entry at the right, and every picture in it leads on.
//! What it says stands in `hausbuchtexte`, this only lays it out.
use super::*;
use crate::hausbuchtexte::{Eintrag, Kapitel, Reihe, Seite, Stueck, Thema};

/// Chapters at the left, a gap, and what is left for the entry beside its scroll bar.
const KAPITELBREITE: f32 = 190.;
const SPALT: i32 = 16;
const BREITE: f32 = BLATTBREITE - KAPITELBREITE - SPALT as f32 - ROLLBALKEN - 6.;
/// What it can do in this village is told by colour: later things are pale.
const SPAETER: Color = Color::from_rgba(1., 1., 1., 0.5);

/// How tall chapters and entry are: always the same, so that nothing jumps when a page is turned.
pub(super) fn hoehe(bild: Vector2, oben: f32) -> f32 {
    (blattraum(bild, oben) - 66. - 46. * SCHRIFT.get()).clamp(300., 640.).floor()
}
/// Name of a page, and from when on it can be had.
fn hinweis(s: Seite, welt: &Welt) -> String {
    match s {
        Seite::Bau(a) if !s.offen(welt) && welt.baustufe().is_some() && !welt.bau_frei(a) => format!("{}\nAb {} Einwohnern", s.name(), a.ab_einwohnern()),
        Seite::Bau(a) if !s.offen(welt) && welt.rang_reicht(a.ab()) => format!("{}\nKommt noch", s.name()),
        Seite::Bau(a) if !s.offen(welt) => format!("{}\nGibt es ab {}", s.name(), a.ab().name()),
        _ => s.name().into(),
    }
}
/// From when on it can be had: a sign, a word, the page that tells more, and whether we are that far.
struct Ab {
    zeichen: Option<Gd<Texture2D>>,
    wort: String,
    seite: Seite,
    offen: bool,
    da: bool,
}
impl Ab {
    fn von(welt: &Welt, s: Seite, rang: Option<regeln::wunsch::Rang>) -> Option<Self> {
        let offen = s.offen(welt);
        if let (Seite::Bau(a), true) = (s, welt.baustufe().is_some()) {
            let n = a.ab_einwohnern();
            return (n > regeln::freischalten::STUFEN[0]).then(|| Self {
                zeichen: bild("knopf", "leute"),
                wort: format!("ab {n} Leuten"),
                seite: Seite::Thema(Thema::Zuzug),
                offen,
                da: welt.bau_frei(a),
            });
        }
        rang.map(|r| Self { zeichen: bild("rang", &schluessel(r.name())), wort: format!("ab {}", r.name()), seite: Seite::Rang(r), offen, da: welt.rang >= r })
    }
}
/// The page about what is chosen.
pub fn seite_zu(welt: &Welt, wahl: Wahl) -> Option<Seite> {
    match wahl {
        Wahl::Bau(id) => welt.bau(id).map(|b| Seite::Bau(b.art)),
        Wahl::Mensch(id) => welt.wer(id).map(|m| {
            Seite::Thema(match m.rolle {
                Rolle::Raeuber(_) if welt.ist_dieb(m) => Thema::Diebe,
                Rolle::Raeuber(_) => Thema::Raeuber,
                Rolle::Haendler(_) => Thema::Markttag,
                _ if welt.ist_wache(m) => Thema::Wachen,
                _ => Thema::Laune,
            })
        }),
        Wahl::Ader(_) => Some(Seite::Thema(Thema::Adern)),
        Wahl::Gebiet(_) => Some(Seite::Thema(Thema::Gebiete)),
        _ => None,
    }
}
impl Werk {
    /// The small book in the head of a panel: straight to the entry about just this.
    pub(super) fn buchknopf(&self, px: f32, s: Seite) -> Gd<Button> {
        self.knopf(bild("knopf", "buch"), px, false, &format!("{} im Hausbuch", s.name()), Wunsch::Buch(s))
    }
    /// Before the cross of a side panel, for whatever it is about.
    pub(super) fn buch_im_kopf(&self, welt: &Welt, kopf: &Gd<PanelContainer>, wahl: Wahl) {
        let s = seite_zu(welt, wahl);
        let (Some(s), Some(mut z)) = (s, kopf.get_child(0)) else { return };
        let k = self.buchknopf(34., s);
        z.add_child(&k);
        let platz = z.get_child_count() - 2;
        z.move_child(&k, platz);
    }
    /// A picture that opens its page.
    fn seitenknopf(&self, welt: &Welt, s: Seite, px: f32, hier: bool) -> Gd<Button> {
        let (o, n) = s.zeichen();
        let mut k = self.knopf(bild(o, &n), px, hier, &hinweis(s, welt), Wunsch::Buch(s));
        if !s.offen(welt) {
            k.set_modulate(SPAETER);
        }
        k
    }
    pub(super) fn hausbuch(&self, welt: &Welt, s: Seite, zurueck: bool, hoch: f32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(SPALT);
        let n = Kapitel::ALLE.len() as f32;
        let mut links = self.stapel(3);
        let zeile = ((hoch + 3.) / n - 3.).clamp(24., 46.).floor();
        for k in Kapitel::ALLE {
            links.add_child(&self.kapitelknopf(k, k == s.kapitel(), zeile));
        }
        z.add_child(&links);
        let mut rolle = ScrollContainer::new_alloc();
        rolle.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        rolle.set_custom_minimum_size(Vector2::new(BREITE + ROLLBALKEN + 6., hoch));
        let mut innen = match s.eintrag(welt) {
            Some(e) => self.eintrag(welt, s, &e, zurueck),
            None => self.kapitelseite(welt, s.kapitel(), zurueck),
        };
        innen.set_custom_minimum_size(Vector2::new(BREITE, 0.));
        rolle.add_child(&innen);
        z.add_child(&rolle);
        z
    }
    fn kapitelknopf(&self, k: Kapitel, an: bool, hoch: f32) -> Gd<Button> {
        let mut b = self.schalter("", KAPITELBREITE, an, "", Wunsch::Buch(Seite::Kapitel(k)));
        b.set_custom_minimum_size(Vector2::new(KAPITELBREITE, hoch));
        let mut z = self.zeile(8);
        let (o, n) = k.zeichen();
        z.add_child(&self.bild(bild(o, &n), hoch - 8., ""));
        let mut t = self.passend(self.titel(k.name(), 19, !an), KAPITELBREITE - hoch - 22.);
        t.set_v_size_flags(SizeFlags::EXPAND_FILL);
        t.set_vertical_alignment(godot::global::VerticalAlignment::CENTER);
        z.add_child(&t);
        b.add_child(&z);
        z.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).margin(2).done();
        z.set_offset(Side::LEFT, 10.);
        b
    }
    /// The way back, the picture, and what it is.
    fn buchkopf(&self, bildchen: Option<Gd<Texture2D>>, titel: &str, kurz: &str, ab: Option<Ab>, zurueck: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(12);
        let mut k = self.knopf(
            bild("knopf", "zurueck"),
            42.,
            false,
            if zurueck { "Zurück" } else { "Weiter zurück geht es nicht" },
            if zurueck { Wunsch::BuchZurueck } else { Wunsch::Sag("Das war die erste Seite.".into()) },
        );
        if !zurueck {
            self.matt(&mut k);
        }
        z.add_child(&k);
        let mut b = self.bild(bildchen, 76., "");
        if ab.as_ref().is_some_and(|a| !a.offen) {
            b.set_modulate(SPAETER);
        }
        z.add_child(&b);
        let mut s = self.stapel(1);
        s.set_h_size_flags(SizeFlags::EXPAND_FILL);
        s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&self.titel(titel, 28, false));
        if !kurz.is_empty() {
            let breit = BREITE - 42. - 76. - 36. - if ab.is_some() { 64. + 124. * SCHRIFT.get() } else { 0. };
            s.add_child(&self.satz(kurz, 18, breit / SCHRIFT.get()));
        }
        z.add_child(&s);
        if let Some(x) = ab {
            let mut a = self.zeile(6);
            a.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            a.add_child(&self.knopf(x.zeichen, 46., false, &format!("Gibt es {}", x.wort), Wunsch::Buch(x.seite)));
            let mut l = self.passend(self.text(&x.wort, 17, false), 124. * SCHRIFT.get());
            if !x.da {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            a.add_child(&l);
            z.add_child(&a);
        }
        z
    }
    fn kapitelseite(&self, welt: &Welt, k: Kapitel, zurueck: bool) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        let (o, n) = k.zeichen();
        let alles = k == Kapitel::Alles;
        v.add_child(&self.buchkopf(bild(o, &n), k.name(), if alles { "Wähle ein Bild, um das zugehörige Kapitel zu öffnen." } else { "" }, None, zurueck));
        for (titel, seiten) in k.inhalt() {
            let mut f = self.fluss(if alles { 4 } else { 8 });
            for s in seiten {
                if alles {
                    f.add_child(&self.seitenknopf(welt, s, 42., false));
                    continue;
                }
                let breit = 104. * SCHRIFT.get().sqrt();
                let mut t = self.stapel(1);
                t.set_custom_minimum_size(Vector2::new(breit, 0.));
                let mut b = self.seitenknopf(welt, s, 66., false);
                b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                t.add_child(&b);
                // One long word shrinks, it is not torn apart.
                let mut l = if s.name().contains(' ') { self.satz(s.name(), 16, breit / SCHRIFT.get()) } else { self.passend(self.text(s.name(), 16, false), breit) };
                l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                l.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
                if !s.offen(welt) {
                    l.set_modulate(SPAETER);
                }
                t.add_child(&l);
                f.add_child(&t);
            }
            if alles {
                v.add_child(&self.buchreihe(titel, &f.upcast()));
                continue;
            }
            if !titel.is_empty() {
                v.add_child(&self.titel(titel, 21, false));
            }
            v.add_child(&f);
        }
        v
    }
    fn eintrag(&self, welt: &Welt, s: Seite, e: &Eintrag, zurueck: bool) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        let (o, n) = s.zeichen();
        v.add_child(&self.buchkopf(bild(o, &n), &e.titel, &e.kurz, Ab::von(welt, s, e.ab), zurueck));
        for r in &e.reihen {
            v.add_child(&self.stueckreihe(welt, s, r));
        }
        v.add_child(&self.titel("So funktioniert es", 21, false));
        v.add_child(&self.satz(&e.text, 19, BREITE / SCHRIFT.get()));
        if !e.wendelin.is_empty() {
            let mut z = self.zeile(10);
            let miene = match s {
                Seite::Thema(Thema::Feuer | Thema::Raeuber) => "erschrocken",
                Seite::Thema(Thema::Not | Thema::Essen | Thema::Waerme | Thema::Streng | Thema::Winterkohl) => "besorgt",
                Seite::Thema(Thema::Diebe | Thema::Fehde | Thema::Sold) => "ernst",
                Seite::Thema(Thema::Leben) => "vogt",
                Seite::Rang(_) | Seite::Thema(Thema::Feste) => "froh",
                _ => "schelmisch",
            };
            z.add_child(&self.bild(vogtbild(miene), 58., "Wendelin, der Vogt"));
            let l = self.satz(&e.wendelin, 17, (BREITE - 58. - 60.) / SCHRIFT.get());
            z.add_child(&l);
            v.add_child(&self.streifen(&z, false));
        }
        v
    }
    fn fluss(&self, luft: i32) -> Gd<HFlowContainer> {
        let mut f = HFlowContainer::new_alloc();
        f.add_theme_constant_override("h_separation", luft);
        f.add_theme_constant_override("v_separation", luft.min(6));
        f.set_h_size_flags(SizeFlags::EXPAND_FILL);
        f.set_mouse_filter(MouseFilter::IGNORE);
        f
    }
    /// A word in front, pictures behind it.
    fn buchreihe(&self, was: &str, inhalt: &Gd<Control>) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        let mut l = self.satz(was, 17, 112.);
        l.add_theme_font_override("font", &self.fett);
        z.add_child(&l);
        z.add_child(inhalt);
        z
    }
    fn stueckreihe(&self, welt: &Welt, hier: Seite, r: &Reihe) -> Gd<HBoxContainer> {
        let mut v = self.stapel(5);
        v.set_h_size_flags(SizeFlags::EXPAND_FILL);
        for zeile in r.stuecke.split(|s| matches!(s, Stueck::Zeile)) {
            let mut f = self.fluss(9);
            // Pairs are held together by a row of their own.
            let mut k = 0;
            while k < zeile.len() {
                let mut s = self.stueck(welt, hier, &zeile[k]);
                k += 1;
                while matches!(zeile.get(k), Some(Stueck::Klebt)) && k + 1 < zeile.len() {
                    let mut z = self.zeile(6);
                    z.add_child(&s);
                    z.add_child(&self.stueck(welt, hier, &zeile[k + 1]));
                    (s, k) = (z.upcast(), k + 2);
                }
                f.add_child(&s);
            }
            v.add_child(&f);
        }
        // Beside a long list the word stands at its head.
        let z = self.buchreihe(r.was, &v.upcast());
        if r.stuecke.iter().filter(|s| matches!(s, Stueck::Zelle(..) | Stueck::Wiegt(..))).count() > 3 {
            z.get_child(0).unwrap().cast::<Control>().set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        }
        z
    }
    fn stueck(&self, welt: &Welt, hier: Seite, s: &Stueck) -> Gd<Control> {
        let mit_zahl = |b: Gd<Control>, n: &str| {
            if n.is_empty() {
                return b;
            }
            let mut z = self.zeile(4);
            z.add_child(&b);
            z.add_child(&self.text(n, 18, false));
            z.upcast()
        };
        match s {
            Stueck::Zu(s, n) => mit_zahl(self.seitenknopf(welt, *s, 42., *s == hier).upcast(), n),
            Stueck::Bild((o, name), n, was) => mit_zahl(self.bild(bild(o, name), 34., was).upcast(), n),
            Stueck::Zelle((o, name), was) => {
                let mut z = self.zeile(7);
                let breit = 172. * SCHRIFT.get();
                z.set_custom_minimum_size(Vector2::new(breit, 0.));
                z.add_child(&self.bild(bild(o, name), 34., was));
                z.add_child(&self.satz(was, 16, (breit - 42.) / SCHRIFT.get()));
                z.upcast()
            }
            Stueck::Wort(t) => self.text(t, 18, false).upcast(),
            Stueck::Pfeil => self.text("→", 24, false).upcast(),
            Stueck::Plus => self.text("+", 22, false).upcast(),
            Stueck::Wiegt((o, name), was, x) => {
                let mut z = self.zeile(7);
                let breit = 172. * SCHRIFT.get();
                z.set_custom_minimum_size(Vector2::new(breit, 0.));
                z.add_child(&self.bild(bild(o, name), 34., was));
                let mut v = self.stapel(2);
                v.add_child(&self.satz(was, 16, (breit - 42.) / SCHRIFT.get()));
                // The strongest reason fills the bar.
                v.add_child(&self.balken((x.abs() / 0.6).min(1.), 90., 10., if *x > 0. { Color::from_rgb(0.6, 1.25, 0.5) } else { KNAPP }));
                z.add_child(&v);
                z.upcast()
            }
            Stueck::Klebt | Stueck::Zeile => unreachable!("lines and pairs are made before"),
        }
    }
}
