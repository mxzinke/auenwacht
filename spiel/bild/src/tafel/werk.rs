//! The small builders every panel is put together from: text, picture, button, bar, slip.
use super::*;

thread_local! {
    /// How large all letters are, chosen by hand.
    pub(super) static SCHRIFT: std::cell::Cell<f32> = const { std::cell::Cell::new(1.) };
}
thread_local! {
    /// The picture is small in the hand: whatever hangs at its upper edge keeps to one or two low rows.
    static SCHMAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Up to this size, in inches from corner to corner, a window counts as small: the notebooks, not the screens on a desk.
const KLEIN: f32 = 17.;
pub(super) fn schmal() -> bool {
    SCHMAL.get()
}
/// Looks at the window anew. True when the edges have to be written again.
pub fn vermiss(punkte: godot::builtin::Vector2i, je_zoll: i32) -> bool {
    let zoll = (punkte.x as f32).hypot(punkte.y as f32) / je_zoll.max(1) as f32;
    let klein = punkte.x <= 1500 || je_zoll > 0 && zoll < KLEIN;
    SCHMAL.replace(klein) != klein
}
pub const SCHRIFTEN: [f32; 3] = [1., 1.16, 1.32];
pub fn schriftgroesse(stufe: usize) {
    SCHRIFT.set(SCHRIFTEN[stufe.min(2)]);
}
pub(super) fn gross(px: i32) -> i32 {
    (px as f32 * SCHRIFT.get()).round() as i32
}
/// Small builders for the pieces of a panel.
#[derive(Clone)]
pub struct Werk {
    pub post: Post,
    pub(super) schrift: Gd<FontVariation>,
    pub(super) fett: Gd<FontVariation>,
}
pub(super) const TINTE: Color = Color::from_rgb(0.2, 0.12, 0.07);
pub(super) const CREME: Color = Color::from_rgb(1., 0.93, 0.78);
pub(super) const GUT: Color = Color::from_rgb(0.13, 0.42, 0.1);
pub(super) const SCHLECHT: Color = Color::from_rgb(0.68, 0.12, 0.07);
/// Not there yet, not enough of it.
pub(super) const KNAPP: Color = Color::from_rgb(1.3, 0.55, 0.4);
pub(super) const WEISS: Color = Color::from_rgb(1., 1., 1.);
/// One line on a slip: a small picture and a word or two, green or red where it is good or bad for us.
pub(super) struct Zusatz {
    pub(super) bild: (&'static str, &'static str),
    pub(super) wort: String,
    pub(super) gut: Option<bool>,
}
impl Zusatz {
    pub(super) fn neu(ordner: &'static str, name: &'static str, wort: impl Into<String>) -> Self {
        Self { bild: (ordner, name), wort: wort.into(), gut: None }
    }
    pub(super) fn wie(self, gut: bool) -> Self {
        Self { gut: Some(gut), ..self }
    }
    /// What one piece costs and why it costs that today.
    pub(super) fn preis(preis: i32, gruende: &[(regeln::markt::Preisgrund, i32)], kauf: bool) -> Vec<Self> {
        let mut alle = vec![Self::neu("ware", "taler", if preis > 0 { format!("{preis} je Stück") } else { "Davon hat er genug".into() })];
        alle.extend(gruende.iter().map(|&(g, n)| Self { gut: Some((n > 0) != kauf), ..Self::neu("ware", "taler", texte::preisgrund(g, n)) }));
        alle
    }
}
/// Too little of it: a red number, and a small red sign at the corner of the picture, which keeps its colours.
pub(super) fn knapp(p: &Gd<HBoxContainer>) {
    rot(p);
    if let Some(b) = p.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
        fehlzeichen(&b, b.get_custom_minimum_size().x);
    }
}
/// A small picture `g` wide on another, with its upper left corner at `wo`.
pub(super) fn eckzeichen(auf: &Gd<Control>, t: Option<Gd<Texture2D>>, g: f32, wo: Vector2) {
    let mut z = TextureRect::new_alloc();
    if let Some(t) = t {
        z.set_texture(&t);
    }
    z.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    z.set_mouse_filter(MouseFilter::IGNORE);
    auf.clone().add_child(&z);
    z.set_size(Vector2::splat(g));
    z.set_position(wo.round());
}
/// The sign for what is missing, on a picture or a button of this size.
pub(super) fn fehlzeichen(auf: &Gd<Control>, px: f32) {
    let g = (px * 0.46).max(13.).round();
    eckzeichen(auf, bild("grund", "fehlt"), g, Vector2::new(px - g * 0.85, -g * 0.1));
}
/// Whether it grows or shrinks, at the lower corner of its picture.
pub(super) fn pfeil(auf: &Gd<Control>, px: f32, richtung: i8) {
    let Some(t) = pfeilname(richtung).and_then(|n| bild("grund", n)) else { return };
    let g = (px * 0.5).max(16.).round();
    eckzeichen(auf, Some(t), g, Vector2::new(px - g * 0.8, px - g * 0.85));
}
pub(super) fn pfeilname(richtung: i8) -> Option<&'static str> {
    match richtung {
        1 => Some("steigt"),
        -1 => Some("faellt"),
        _ => None,
    }
}
/// The same in words, for the slip.
pub(super) fn pfeilwort(welt: &Welt, f: Fach) -> Option<String> {
    match welt.richtung(f) {
        1 => Some("zurzeit kommt genug nach".into()),
        -1 => Some(match welt.reicht_tage(f) {
            Some(0) => "reicht keinen Tag mehr".into(),
            Some(1) => "reicht noch 1 Tag".into(),
            Some(n) => format!("reicht noch {n} Tage"),
            None => "wird weniger, reicht aber lange".into(),
        }),
        // Food and fire are worth a word also when nothing moves.
        _ if matches!(f, Fach::Essen | Fach::Ware(Ware::Brennholz)) => Some("zurzeit bleibt es gleich".into()),
        _ => None,
    }
}
/// The number turns red, dark on parchment and light on wood.
pub(super) fn rot(p: &Gd<HBoxContainer>) {
    let Some(mut l) = p.get_child(1).and_then(|k| k.try_cast::<Label>().ok()) else { return };
    let holz = l.get_theme_color("font_color").r > 0.6;
    l.add_theme_color_override("font_color", if holz { Color::from_rgb(1., 0.5, 0.36) } else { SCHLECHT });
}
pub(super) fn gross_anfang(t: &str) -> String {
    let mut z = t.chars();
    z.next().map_or(String::new(), |c| c.to_uppercase().chain(z).collect())
}
/// Hints and calls break their lines themselves.
pub(super) fn umbrich(t: &str) -> String {
    umbrich_auf(t, 42)
}
pub(super) fn umbrich_auf(t: &str, breit: usize) -> String {
    let mut aus = String::new();
    for (i, z) in t.lines().enumerate() {
        if i > 0 {
            aus.push('\n');
        }
        let mut n = 0;
        for w in z.split(' ') {
            let l = w.chars().count() + 1;
            if n > 0 && n + l > breit {
                aus.push('\n');
                n = 0;
            } else if n > 0 {
                aus.push(' ');
            }
            aus.push_str(w);
            n += l;
        }
    }
    aus
}
pub fn schrift(name: &str, dick: f32) -> Gd<FontVariation> {
    let mut f = FontVariation::new_gd();
    if let Some(b) = lade::<Font>(&format!("res://tafel/schrift/{name}.ttf")) {
        f.set_base_font(&b);
    }
    let mut d = VarDictionary::new();
    if let Some(ts) = TextServerManager::singleton().get_primary_interface() {
        d.set(ts.name_to_tag("wght"), dick);
    }
    f.set_variation_opentype(&d);
    f
}
/// One line on the bare table, in the middle.
pub fn zettel(was: &str) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(was);
    l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
    l.set_vertical_alignment(godot::global::VerticalAlignment::CENTER);
    l.set_mouse_filter(MouseFilter::IGNORE);
    l.add_theme_font_override("font", &schrift("SourceSans3", 620.));
    l.add_theme_font_size_override("font_size", 21);
    l.add_theme_color_override("font_color", Color::from_rgb(0.93, 0.80, 0.56));
    l
}
/// Never stands in the way of the mouse.
pub(super) fn stumm(k: &Gd<Control>) {
    k.clone().set_mouse_filter(MouseFilter::IGNORE);
    for c in k.get_children().iter_shared() {
        if let Ok(c) = c.try_cast::<Control>() {
            stumm(&c);
        }
    }
}
pub(super) fn leeren(k: &Gd<Control>) {
    for mut c in k.get_children().iter_shared() {
        k.clone().remove_child(&c);
        c.queue_free();
    }
}
pub(super) fn launenfarbe(l: f32) -> Color {
    if l > 0.2 {
        Color::from_rgb(1., 1., 1.)
    } else if l > -0.2 {
        Color::from_rgb(1.35, 1., 0.55)
    } else {
        Color::from_rgb(1.5, 0.55, 0.45)
    }
}
/// The fonts bring a lot of air above and below. Lines of one sentence belong together, so most of it goes.
fn zeilenluft<T: Inherits<Font>>(schrift: &Gd<T>, px: i32) -> i32 {
    (px as f32 * 1.3 - schrift.clone().upcast::<Font>().get_height_ex().font_size(px).done()).round() as i32
}
impl Werk {
    pub(super) fn neu(post: Post) -> Self {
        Self { post, schrift: schrift("SourceSans3", 620.), fett: schrift("Alegreya", 700.) }
    }
    /// Whoever touches a picture or a number learns what it means.
    pub(super) fn sag(&self, k: &Gd<Control>, was: &str) {
        let mut c = k.clone();
        c.hinweis(&umbrich(was));
        c.set_mouse_filter(MouseFilter::STOP);
        let (post, was) = (self.post.clone(), was.to_string());
        c.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(Wunsch::Sag(was.clone()));
            }
        });
    }
    /// Takes what is left of a row.
    pub(super) fn luft(&self) -> Gd<Control> {
        let mut l = Control::new_alloc();
        l.set_h_size_flags(SizeFlags::EXPAND_FILL);
        l.set_mouse_filter(MouseFilter::IGNORE);
        l
    }
    /// A number that explains itself.
    pub(super) fn zahl(&self, t: &str, px: i32, hell: bool, was: &str) -> Gd<Label> {
        let l = self.text(t, px, hell);
        self.sag(&l.clone().upcast(), was);
        l
    }
    /// One line to write on, in the hand of the headings.
    pub(super) fn schreibfeld(&self, name: &str, px: i32, hinweis: &str) -> Gd<LineEdit> {
        let mut feld = LineEdit::new_alloc();
        feld.set_text(name);
        feld.set_max_length(regeln::befehl::NAMENSLAENGE as i32);
        feld.set_h_size_flags(SizeFlags::EXPAND_FILL);
        feld.set_select_all_on_focus(true);
        feld.hinweis(hinweis);
        feld.add_theme_font_override("font", &self.fett);
        feld.add_theme_font_size_override("font_size", gross(px));
        for c in ["font_color", "caret_color"] {
            feld.add_theme_color_override(c, TINTE);
        }
        for art in ["normal", "focus"] {
            feld.add_theme_stylebox_override(art, &kasten("sprechblase", 9.));
        }
        feld
    }
    pub(super) fn zeile(&self, luft: i32) -> Gd<HBoxContainer> {
        let mut k = HBoxContainer::new_alloc();
        k.add_theme_constant_override("separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    pub(super) fn stapel(&self, luft: i32) -> Gd<VBoxContainer> {
        let mut k = VBoxContainer::new_alloc();
        k.add_theme_constant_override("separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    pub(super) fn raster(&self, spalten: i32, luft: i32) -> Gd<GridContainer> {
        let mut k = GridContainer::new_alloc();
        k.set_columns(spalten);
        k.add_theme_constant_override("h_separation", luft);
        k.add_theme_constant_override("v_separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    pub(super) fn rahmen(&self, name: &str, luft: f32) -> Gd<PanelContainer> {
        let mut p = PanelContainer::new_alloc();
        p.add_theme_stylebox_override("panel", &rahmenkasten(name, luft));
        p
    }
    pub(super) fn bild(&self, t: Option<Gd<Texture2D>>, px: f32, hinweis: &str) -> Gd<TextureRect> {
        let mut r = TextureRect::new_alloc();
        if let Some(t) = t {
            r.set_texture(&t);
            // Painted by code, with smaller copies of itself for smaller places.
            if t.is_class("ImageTexture") {
                r.set_texture_filter(canvas_item::TextureFilter::LINEAR_WITH_MIPMAPS);
            }
        }
        r.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
        r.set_stretch_mode(texture_rect::StretchMode::KEEP_ASPECT_CENTERED);
        r.set_custom_minimum_size(Vector2::new(px, px));
        r.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        r.set_mouse_filter(MouseFilter::IGNORE);
        if !hinweis.is_empty() {
            self.sag(&r.clone().upcast(), hinweis);
        }
        r
    }
    pub(super) fn text(&self, t: &str, px: i32, hell: bool) -> Gd<Label> {
        let mut l = Label::new_alloc();
        l.set_text(t);
        l.add_theme_font_override("font", &self.schrift);
        l.add_theme_font_size_override("font_size", gross(px));
        l.add_theme_color_override("font_color", if hell { CREME } else { TINTE });
        if hell {
            l.add_theme_color_override("font_shadow_color", Color::from_rgba(0., 0., 0., 0.6));
            l.add_theme_constant_override("shadow_offset_y", 1);
        }
        l.add_theme_constant_override("line_spacing", zeilenluft(&self.schrift, gross(px)));
        l.set_mouse_filter(MouseFilter::IGNORE);
        l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        l
    }
    pub(super) fn titel(&self, t: &str, px: i32, hell: bool) -> Gd<Label> {
        let mut l = self.text(t, px, hell);
        l.add_theme_font_override("font", &self.fett);
        l.add_theme_constant_override("line_spacing", zeilenluft(&self.fett, gross(px)));
        l
    }
    /// A word for which there is only so much room: it gets smaller rather than losing its ends.
    pub(super) fn passend(&self, mut l: Gd<Label>, breit: f32) -> Gd<Label> {
        if let Some(f) = l.get_theme_font("font") {
            let (t, px) = (l.get_text(), l.get_theme_font_size("font_size"));
            let lang = f.get_string_size_ex(&t).font_size(px).done().x;
            if lang > breit {
                l.add_theme_font_size_override("font_size", ((px as f32 * breit / lang) as i32).max(11));
            }
        }
        l
    }
    pub(super) fn satz(&self, t: &str, px: i32, breit: f32) -> Gd<Label> {
        let mut l = self.text(t, px, false);
        l.set_autowrap_mode(text_server::AutowrapMode::WORD_SMART);
        l.set_custom_minimum_size(Vector2::new(breit * SCHRIFT.get(), 0.));
        l
    }
    /// The same button with a slip of pictures for a hint.
    pub(super) fn knopf_mit(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, zettel: Zettel, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        b.zettel(hinweis, zettel);
        b
    }
    /// A round portrait: the painted medallion itself is the button.
    pub(super) fn kopfknopf(&self, m: &regeln::leute::Mensch, px: f32, an: bool, hinweis: &str) -> Gd<Button> {
        self.medaillon(gesicht(m), px, an, hinweis, Wunsch::Wahl(Wahl::Mensch(m.id)))
    }
    pub(super) fn medaillon(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        b.set_theme_type_variation(if an { "MedaillonAn" } else { "Medaillon" });
        b
    }
    /// Something that does not go right now: the click tells why.
    pub(super) fn matt(&self, b: &mut Gd<Button>) {
        b.add_theme_stylebox_override("normal", &kasten("knopf_matt", 6.));
        for c in ["icon_normal_color", "icon_hover_color"] {
            b.add_theme_color_override(c, Color::from_rgba(0.75, 0.72, 0.7, 0.8));
        }
    }
    /// A button answers when it goes down, not when it comes up.
    pub(super) fn knopf(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        self.mach_knopf(Button::new_alloc(), t, px, an, hinweis, w)
    }
    fn mach_knopf(&self, mut b: Gd<Button>, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        if let Some(t) = t {
            b.set_button_icon(&t);
        }
        b.set_expand_icon(true);
        b.set_icon_alignment(godot::global::HorizontalAlignment::CENTER);
        b.set_custom_minimum_size(Vector2::new(px, px));
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        b.hinweis(&umbrich(hinweis));
        self.verdrahte(&mut b, if an { "knopf_an" } else { "knopf" }, w);
        b
    }
    /// A house to build; the slip under the mouse shows what it costs and what it is for.
    pub(super) fn bauknopf(&self, welt: &Welt, a: Art, px: f32, an: bool, tu: Wunsch) -> Gd<Button> {
        let w = self.clone();
        let preis = baupreis(welt, a);
        let saat = Some(welt.saat_in()).filter(|&n| n > 0 && a == Art::Acker);
        let taler = a.taler();
        let erst = welt.haupthaus_fehlt(a).map(|n| texte::einwand(welt, n, a));
        let zettel: Zettel = Rc::new(move || {
            let mut s = w.stapel(5);
            s.add_child(&w.titel(a.name(), 21, false));
            w.anbaukarte(&mut s, a, false);
            s.add_child(&w.text(&umbrich(texte::wozu(a)), 17, false));
            let mut z = w.zeile(12);
            for &(x, n, fehlt) in &preis {
                let p = w.posten_still(x, n, 28., false);
                if fehlt {
                    knapp(&p);
                }
                z.add_child(&p);
            }
            if taler > 0 {
                z.add_child(&w.bild(bild("ware", "taler"), 28., ""));
                z.add_child(&w.text(&taler.to_string(), 18, false));
            }
            s.add_child(&z);
            if a.anbau() {
                // Which house it leans on.
                let mut z = w.zeile(6);
                if let Some(e) = &erst {
                    let t = w.text(e, 17, false);
                    a.plan().an.iter().take(1).for_each(|&x| z.add_child(&w.bild(baubild(x), 38., "")));
                    z.add_child(&t);
                } else {
                    z.add_child(&w.text("kommt neben", 17, false));
                    a.plan().an.iter().for_each(|&x| z.add_child(&w.bild(baubild(x), 38., "")));
                }
                s.add_child(&z);
            }
            if let Some(n) = saat {
                s.add_child(&w.text(&format!("Nächste Saat {}", texte::in_tagen(n)), 17, false));
            }
            s.upcast()
        });
        let zeichen = if a == Art::Mauer { wehrbild(a, welt.neue_stufe()) } else { baubild(a) };
        let b = self.knopf_mit(zeichen, px, an, a.name(), zettel, tu);
        if welt.haupthaus_fehlt(a) == Some(regeln::bauen::Nein::OhneHaus) {
            eckzeichen(&b.clone().upcast(), bild("grund", "anbau_fehlt"), px * 0.76, Vector2::splat(px * 0.12));
        }
        if let Some((ordner, name)) = gibt(a) {
            let g = (px * 0.44).round();
            let mut z = self.bild(bild(ordner, name), g, "");
            b.clone().add_child(&z);
            z.set_size(Vector2::new(g, g));
            z.set_position(Vector2::new(px - g - 3., px - g - 3.));
        }
        b
    }
    /// One word that is on or off.
    pub(super) fn schalter(&self, t: &str, breit: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.wortknopf(t, breit, w);
        b.hinweis(&umbrich(hinweis));
        if an {
            for art in ["normal", "hover"] {
                b.add_theme_stylebox_override(art, &kasten("knopf_an", 6.));
            }
            for c in ["font_color", "font_hover_color"] {
                b.add_theme_color_override(c, TINTE);
            }
        } else {
            b.add_theme_color_override("font_color", Color::from_rgba(1., 0.93, 0.78, 0.85));
        }
        b
    }
    /// A whole row of pictures and words as one button.
    pub(super) fn zeilenknopf(&self, z: &mut Gd<HBoxContainer>, breit: f32, w: Wunsch) -> Gd<Button> {
        let mut b = self.wortknopf("", breit, w);
        b.add_child(&*z);
        // The letters only know their size once they hang in the picture.
        let passt = move |b: &mut Gd<Button>, z: &Gd<HBoxContainer>| {
            let g = z.get_combined_minimum_size();
            b.set_custom_minimum_size(Vector2::new(breit.max(g.x + 32.), g.y + 14.));
        };
        passt(&mut b, z);
        let (mut knopf, zeile) = (b.clone(), z.clone());
        z.signals().minimum_size_changed().connect(move || passt(&mut knopf, &zeile));
        z.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).margin(7).done();
        z.set_offset(Side::LEFT, 16.);
        z.set_offset(Side::RIGHT, -16.);
        b
    }
    pub(super) fn wortknopf(&self, t: &str, breit: f32, w: Wunsch) -> Gd<Button> {
        let mut b = Button::new_alloc();
        b.set_text(t);
        b.set_custom_minimum_size(Vector2::new(breit, 46. * SCHRIFT.get().sqrt()));
        self.verdrahte(&mut b, "knopf", w);
        b.set_theme_type_variation("Wortknopf");
        b
    }
    pub(super) fn verdrahte(&self, b: &mut Gd<Button>, rahmen: &str, w: Wunsch) {
        b.set_focus_mode(control::FocusMode::NONE);
        b.set_action_mode(base_button::ActionMode::PRESS);
        b.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        match rahmen {
            "knopf" => b.set_theme_type_variation("Knopf"),
            "knopf_an" => b.set_theme_type_variation("KnopfAn"),
            _ => {
                for (art, r) in [("normal", rahmen), ("hover", "knopf_hell"), ("pressed", "knopf_gedrueckt"), ("disabled", "knopf_matt")] {
                    b.add_theme_stylebox_override(art, &rahmenkasten(r, 6.));
                }
            }
        }
        let post = self.post.clone();
        b.signals().pressed().connect(move || post.borrow_mut().push(w.clone()));
    }
    pub(super) fn balken(&self, teil: f32, breit: f32, hoch: f32, farbe: Color) -> Gd<ProgressBar> {
        let mut p = ProgressBar::new_alloc();
        p.set_show_percentage(false);
        p.set_max(1.);
        p.set_step(0.001);
        p.set_value(teil.clamp(0., 1.) as f64);
        p.set_custom_minimum_size(Vector2::new(breit, hoch));
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        p.set_mouse_filter(MouseFilter::IGNORE);
        p.add_theme_stylebox_override("background", &rahmenkasten("balken_leer", 0.));
        let mut voll = kasten("balken_voll", 0.);
        voll.set_modulate(farbe);
        p.add_theme_stylebox_override("fill", &voll);
        p
    }
    /// A bar that explains itself.
    pub(super) fn messer(&self, teil: f32, breit: f32, hoch: f32, farbe: Color, was: &str) -> Gd<ProgressBar> {
        let b = self.balken(teil, breit, hoch, farbe);
        self.sag(&b.clone().upcast(), was);
        b
    }
    /// A click on a number leads to the thing itself.
    pub(super) fn fuehrt(&self, z: &mut Gd<HBoxContainer>, w: Ware) {
        self.klickt(z, Wunsch::Wo(w));
    }
    pub(super) fn klickt(&self, z: &mut Gd<HBoxContainer>, w: Wunsch) {
        z.set_mouse_filter(MouseFilter::STOP);
        z.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        let post = self.post.clone();
        z.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(w.clone());
            }
        });
    }
    /// A good with its number; a touch tells what it is and where it comes from.
    pub(super) fn posten(&self, w: Ware, n: impl std::fmt::Display, px: f32, hell: bool) -> Gd<HBoxContainer> {
        let z = self.posten_still(w, n, px, hell);
        self.sag(&z.clone().upcast(), &texte::ware(w));
        z
    }
    pub(super) fn posten_still(&self, w: Ware, n: impl std::fmt::Display, px: f32, hell: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(3);
        z.set_mouse_filter(MouseFilter::PASS);
        z.hinweis(w.name());
        z.add_child(&self.bild(ware(w), px, ""));
        z.add_child(&self.text(&n.to_string(), (px * 0.62) as i32, hell));
        z
    }
    /// All one may want to know of a good: how much lies where, what is special about it, and whatever else the place has to say.
    pub(super) fn warenzettel(&self, welt: &Welt, w: Ware, mehr: Vec<Zusatz>) -> Zettel {
        let (ich, [lager, haus]) = (self.clone(), welt.gezaehlt(w));
        Rc::new(move || {
            let mut s = ich.stapel(6);
            s.add_child(&ich.titel(w.name(), 21, false));
            s.add_child(&ich.text(&umbrich(texte::woher(w)), 17, false));
            let mut z = ich.zeile(5);
            for (a, n) in [("lager", lager), ("wohnhaus", haus)] {
                if n > 0 || a == "lager" {
                    z.add_child(&ich.bild(bild("bau", a), 30., ""));
                    z.add_child(&ich.text(&n.to_string(), 19, false));
                    z.add_child(&ich.spalt(8.));
                }
            }
            s.add_child(&z);
            let mut alle = vec![];
            if let Some(t) = w.haltbar() {
                alle.push(Zusatz::neu("lage", "wartet", format!("hält {t} Tage, dann verdirbt jede Nacht 1 von {}", regeln::not::VERDIRBT)));
            }
            if w.last() == 1 {
                alle.push(Zusatz::neu("knopf", "karre", "schwer, eins je Gang"));
            }
            for &(j, wort) in texte::erntezeit(w) {
                alle.push(Zusatz::neu("zeit", ["fruehling", "sommer", "herbst", "winter"][j], wort));
            }
            for x in alle.iter().chain(&mehr) {
                s.add_child(&ich.zusatz(x));
            }
            s.upcast()
        })
    }
    /// What a choice means in a sentence, and below it what it brings, costs and needs.
    pub(super) fn wahlzettel(&self, satz: &str, zeilen: Vec<Zusatz>) -> Zettel {
        let (ich, satz) = (self.clone(), umbrich(satz));
        Rc::new(move || {
            let mut s = ich.stapel(6);
            s.add_child(&ich.text(&satz, 18, false));
            zeilen.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
            s.upcast()
        })
    }
    pub(super) fn zusatz(&self, x: &Zusatz) -> Gd<HBoxContainer> {
        let mut z = self.zeile(7);
        z.add_child(&self.bild(bild(x.bild.0, x.bild.1), 26., ""));
        let mut l = self.text(&umbrich(&x.wort), 17, false);
        if let Some(gut) = x.gut {
            l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
        }
        z.add_child(&l);
        z
    }
    /// Metres, goods and days of a wall that is being drawn.
    pub(super) fn zugzahlen(&self, z: &mut Gd<HBoxContainer>, s: &Zugstand, hell: bool) {
        if s.meter == 0 {
            return;
        }
        z.add_child(&self.text(&format!("{} m", s.meter), 19, hell));
        for &(x, n, fehlt) in &s.preis {
            let p = self.posten_still(Ware::ALLE[x as usize], n, 28., hell);
            if fehlt {
                knapp(&p);
            }
            z.add_child(&p);
        }
        z.add_child(&self.bild(bild("lage", "wartet"), 28., "So lange dauert der Bau voraussichtlich. Die Leute bauen weiter, sobald Holz eintrifft."));
        z.add_child(&self.text(&format!("{} {}", s.tage, if s.tage == 1 { "Tag" } else { "Tage" }), 19, hell));
        // The line takes a farm its fields: so many are left.
        if let Some(n) = s.felder {
            let mut p = self.zeile(3);
            p.set_mouse_filter(MouseFilter::PASS);
            p.hinweis("So viele Äcker bleiben dem Hof. Plane nach Möglichkeit zwei ein.");
            p.add_child(&self.bild(baubild(Art::Acker), 34., ""));
            p.add_child(&self.text(&n.to_string(), 21, hell));
            knapp(&p);
            z.add_child(&p);
        }
    }
    pub(super) fn regler(&self, wert: f32, was: fn(f32) -> Wunsch) -> Gd<HSlider> {
        let mut s = HSlider::new_alloc();
        s.set_max(1.);
        s.set_step(0.02);
        s.set_value(wert as f64);
        s.set_custom_minimum_size(Vector2::new(190., 34.));
        s.set_h_size_flags(SizeFlags::EXPAND_FILL);
        s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        s.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        s.set_focus_mode(control::FocusMode::NONE);
        let post = self.post.clone();
        s.signals().value_changed().connect(move |v| post.borrow_mut().push(was(v as f32)));
        s
    }
    /// How much faster on foot and on wheels.
    pub(super) fn schneller(&self, [fuss, rad]: [i32; 2], px: f32, hell: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(4);
        for (n, bildchen, wort) in [(fuss, "schuh", "Zu Fuß schneller"), (rad, "karre", "Mit Karren schneller")] {
            if n > 0 {
                z.add_child(&self.bild(bild("knopf", bildchen), px, wort));
                z.add_child(&self.text(&format!("+{n} %"), (px * 0.68) as i32, hell));
            }
        }
        z
    }
    /// What it costs, centred under its button.
    pub(super) fn preiszeile(&self, preis: &[(u8, u16, bool)]) -> Gd<HBoxContainer> {
        let mut z = self.zeile(5);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        for &(x, n, fehlt) in preis {
            let p = self.posten_still(Ware::ALLE[x as usize], n, 24., false);
            if fehlt {
                knapp(&p);
            }
            z.add_child(&p);
        }
        z
    }
    /// The picture, and beside it how things are.
    pub(super) fn kopf(&self, t: Option<Gd<Texture2D>>, daneben: &Gd<VBoxContainer>) -> Gd<HBoxContainer> {
        let mut z = self.zeile(12);
        let mut b = self.bild(t, 84., "");
        b.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        z.add_child(&b);
        let mut d = daneben.clone();
        d.set_h_size_flags(SizeFlags::EXPAND_FILL);
        d.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&d);
        z
    }
    /// A pale slip inside a panel, for what is out of the ordinary.
    pub(super) fn streifen(&self, inhalt: &Gd<HBoxContainer>, schlimm: bool) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 5.);
        if schlimm {
            r.set_self_modulate(Color::from_rgb(1., 0.8, 0.72));
        }
        r.add_child(inhalt);
        r
    }
    pub(super) fn spalt(&self, px: f32) -> Gd<Control> {
        let mut l = Control::new_alloc();
        l.set_custom_minimum_size(Vector2::new(px, 0.));
        l.set_mouse_filter(MouseFilter::IGNORE);
        l
    }
    /// One of several that exclude each other: the others step back.
    pub(super) fn wahlknopf(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        if !an {
            b.add_theme_color_override("icon_normal_color", Color::from_rgba(0.72, 0.66, 0.6, 0.85));
        }
        b
    }
    pub(super) fn klein(&self, t: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.wortknopf(t, 34., w);
        for (art, rahmen) in [("normal", "knopf"), ("hover", "knopf_hell"), ("pressed", "knopf_gedrueckt"), ("disabled", "knopf_matt")] {
            b.add_theme_stylebox_override(art, &rahmenkasten(rahmen, 5.));
        }
        b.add_theme_font_size_override("font_size", gross(18));
        b.set_custom_minimum_size(Vector2::new(36., 34.));
        b
    }
    /// A panel under its board. The board overlaps the frame: the frame is drawn first.
    pub(super) fn mit_kopf(&self, kopf: &Gd<PanelContainer>, innen: &Gd<Control>, rand: f32, breit: f32) -> Gd<VBoxContainer> {
        let mut s = self.stapel(-14);
        s.add_child(kopf);
        let mut r = PanelContainer::new_alloc();
        let mut k = kasten("tafel", rand);
        k.set_content_margin(Side::TOP, rand.max(24.) + 8.);
        r.add_theme_stylebox_override("panel", &k);
        r.set_custom_minimum_size(Vector2::new(breit, 0.));
        r.set_draw_behind_parent(true);
        r.add_child(innen);
        s.add_child(&r);
        s
    }
    /// Less wood at both ends, for a word that has little room.
    pub(super) fn schmal(&self, b: &mut Gd<Button>, an: bool) {
        for (art, r) in ["normal", "hover", "pressed"].into_iter().zip(if an { ["knopf_an", "knopf_an", "knopf_gedrueckt"] } else { ["knopf", "knopf_hell", "knopf_gedrueckt"] }) {
            b.add_theme_stylebox_override(art, &rahmenkasten(r, 6.));
        }
    }
}
