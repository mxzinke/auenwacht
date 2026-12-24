//! Everything drawn over the village: shelf, sundial, build bar, panels.
//! Buttons only leave wishes; the game picks them up in the same picture.
use crate::formen::lade;
use crate::texte;
use godot::builtin::Side;
use godot::classes::control::{GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::*;
use godot::prelude::*;
use regeln::bauen::{Betrieb, Lage};
use regeln::leute::Rolle;
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, REIHE, Stand};
use regeln::{Art, Befehl, Ort, Ware, Welt};
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Wahl {
    #[default]
    Nichts,
    Bau(u32),
    Mensch(u32),
    Ader(usize),
    Gebiet(usize),
    /// The little build menu at a spot of free ground.
    Platz(Ort),
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Modus {
    #[default]
    Schau,
    Bau(Art),
    Reihe(Art),
    Revier(u32),
    Abriss,
    Versetzen(u32),
    Wache,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blatt {
    Regal,
    Karte,
    Markt,
    Leute,
    Menue,
    Laden,
    Namen,
    /// Three valleys to choose from before a new village.
    Tal,
    /// How well this machine draws the village.
    Messung,
    Titel,
}
impl Blatt {
    /// Sheets that open from the title as well.
    pub fn vorn(self) -> bool {
        matches!(self, Blatt::Laden | Blatt::Namen | Blatt::Tal | Blatt::Messung)
    }
}
#[derive(Clone, Debug)]
pub enum Wunsch {
    Tu(Befehl),
    Modus(Modus),
    BauHier(Art, Ort),
    Wahl(Wahl),
    Blatt(Option<Blatt>),
    Tempo(f32),
    Hin(Ort),
    Schwenk(Ort),
    Speichern(u32),
    Laden(u32),
    /// A new village; the number tells the valley.
    Neu(u64),
    /// Shuffles the three valleys on offer.
    Wuerfeln,
    Weiter,
    Ton(f32),
    Musik(f32),
    Vollbild,
    Blut,
    Schein,
    /// Wendelin speaks up by himself, or only when asked.
    Vogt,
    /// Leads to where most of this good lies, the next click to the next place.
    Wo(Ware),
    /// Back to the castle.
    Burg,
    /// Flies over a known village and counts the pictures.
    Messen,
    Ende,
    Bodenschau,
    Gruppe(Option<usize>),
    Gelesen,
    /// Asks the steward what to do next.
    Rat,
}
pub type Post = Rc<RefCell<Vec<Wunsch>>>;

pub fn schluessel(name: &str) -> String {
    name.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss")
}
pub fn bild(ordner: &str, name: &str) -> Option<Gd<Texture2D>> {
    lade(&format!("res://tafel/{ordner}/{name}.png"))
}
pub fn baubild(a: Art) -> Option<Gd<Texture2D>> {
    bild("bau", &if a.burgteil() { "burg".to_string() } else { schluessel(a.name()) })
}
fn ware(w: Ware) -> Option<Gd<Texture2D>> {
    bild("ware", &schluessel(w.name()))
}
fn grund(g: regeln::welt::Grund) -> String {
    use regeln::welt::Grund as G;
    match g {
        G::Abgewiesen => "wortbruch".into(),
        _ => schluessel(&format!("{g:?}")),
    }
}
pub fn lagebild(l: Lage) -> Option<&'static str> {
    Some(match l {
        Lage::Bau => "bau",
        Lage::WartetBau(_) | Lage::Fehlt(_) => "wartet",
        Lage::Arbeitet => "arbeitet",
        Lage::Feierabend => "feierabend",
        Lage::Steht => "steht",
        Lage::KeineHand => "keinehand",
        Lage::Voll => "voll",
        Lage::Genug => "genug",
        Lage::KeinBaum => "keinbaum",
        Lage::Winterruhe => "feierabend",
        Lage::Waechst | Lage::Ruht | Lage::Bewohnt => return None,
    })
}
fn anliegen(a: Anliegen) -> (&'static str, String) {
    match a {
        Anliegen::Dach => ("grund", "dach".into()),
        Anliegen::Holz => ("ware", "brennholz".into()),
        Anliegen::Essen => ("grund", "hunger".into()),
        Anliegen::Speise(w) => ("ware", schluessel(w.name())),
        Anliegen::Bier => ("ware", "bier".into()),
        Anliegen::Tuch => ("ware", "tuch".into()),
        Anliegen::Werkzeug => ("ware", "werkzeug".into()),
        Anliegen::Wache => ("knopf", "wache".into()),
        Anliegen::Weg => ("bau", "weg".into()),
        Anliegen::Fest => ("knopf", "fest".into()),
    }
}

/// The build bar when it has grown: what belongs together.
const GRUPPEN: [&[Art]; 8] = [
    &[Art::Wohnhaus, Art::Lager, Art::Weg, Art::Karrenschuppen, Art::Keller],
    &[Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Foerster],
    &[Art::Uferhaus, Art::Fischer, Art::Salzerei],
    &[Art::Berghuette, Art::Steinbruch, Art::Stollen],
    &[Art::Bauernhof, Art::Acker, Art::Muehle, Art::Weide, Art::Ochsenstall],
    &[Art::Handwerkerhaus, Art::Backstube, Art::Schmiede, Art::Braukeller],
    &[Art::Marktplatz, Art::Taverne, Art::Gaestekammer],
    &[Art::Wachturm, Art::Vorposten, Art::Mauer, Art::Tor],
];
const GRUPPENNAMEN: [&str; 8] = ["Dorf", "Wald", "Wasser", "Berg", "Hof", "Handwerk", "Markt", "Wehr und Land"];
/// Small builders for the pieces of a panel.
#[derive(Clone)]
pub struct Werk {
    pub post: Post,
}
const KARTE: f32 = 196.;
const TINTE: Color = Color::from_rgb(0.2, 0.12, 0.07);
const CREME: Color = Color::from_rgb(1., 0.93, 0.78);
impl Werk {
    fn zeile(&self, luft: i32) -> Gd<HBoxContainer> {
        let mut k = HBoxContainer::new_alloc();
        k.add_theme_constant_override("separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    fn stapel(&self, luft: i32) -> Gd<VBoxContainer> {
        let mut k = VBoxContainer::new_alloc();
        k.add_theme_constant_override("separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    fn raster(&self, spalten: i32, luft: i32) -> Gd<GridContainer> {
        let mut k = GridContainer::new_alloc();
        k.set_columns(spalten);
        k.add_theme_constant_override("h_separation", luft);
        k.add_theme_constant_override("v_separation", luft);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k
    }
    fn rahmen(&self, name: &str, luft: f32) -> Gd<PanelContainer> {
        let mut p = PanelContainer::new_alloc();
        p.add_theme_stylebox_override("panel", &kasten(name, luft));
        p
    }
    fn bild(&self, t: Option<Gd<Texture2D>>, px: f32, hinweis: &str) -> Gd<TextureRect> {
        let mut r = TextureRect::new_alloc();
        if let Some(t) = t {
            r.set_texture(&t);
        }
        r.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
        r.set_stretch_mode(texture_rect::StretchMode::KEEP_ASPECT_CENTERED);
        r.set_custom_minimum_size(Vector2::new(px, px));
        r.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        r.set_tooltip_text(hinweis);
        r.set_mouse_filter(if hinweis.is_empty() { MouseFilter::IGNORE } else { MouseFilter::PASS });
        r
    }
    fn text(&self, t: &str, px: i32, hell: bool) -> Gd<Label> {
        let mut l = Label::new_alloc();
        l.set_text(t);
        l.add_theme_font_size_override("font_size", px);
        l.add_theme_color_override("font_color", if hell { CREME } else { TINTE });
        if hell {
            l.add_theme_color_override("font_shadow_color", Color::from_rgba(0., 0., 0., 0.6));
            l.add_theme_constant_override("shadow_offset_y", 1);
        }
        l.set_mouse_filter(MouseFilter::IGNORE);
        l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        l
    }
    fn titel(&self, t: &str, px: i32, hell: bool) -> Gd<Label> {
        let mut l = self.text(t, px, hell);
        l.add_theme_font_override("font", &schrift("Alegreya", 700.));
        l
    }
    fn satz(&self, t: &str, px: i32, breit: f32) -> Gd<Label> {
        let mut l = self.text(t, px, false);
        l.set_autowrap_mode(text_server::AutowrapMode::WORD_SMART);
        l.set_custom_minimum_size(Vector2::new(breit, 0.));
        l
    }
    /// A button answers when it goes down, not when it comes up.
    fn knopf(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = Button::new_alloc();
        if let Some(t) = t {
            b.set_button_icon(&t);
        }
        b.set_expand_icon(true);
        b.set_icon_alignment(godot::global::HorizontalAlignment::CENTER);
        b.set_custom_minimum_size(Vector2::new(px, px));
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        b.set_tooltip_text(hinweis);
        self.verdrahte(&mut b, if an { "knopf_hell" } else { "knopf" }, w);
        b
    }
    fn wortknopf(&self, t: &str, breit: f32, w: Wunsch) -> Gd<Button> {
        let mut b = Button::new_alloc();
        b.set_text(t);
        b.set_custom_minimum_size(Vector2::new(breit, 46.));
        b.add_theme_font_size_override("font_size", 21);
        for c in ["font_color", "font_hover_color", "font_pressed_color", "font_focus_color"] {
            b.add_theme_color_override(c, CREME);
        }
        self.verdrahte(&mut b, "knopf", w);
        for (art, rahmen) in [("normal", "knopf"), ("hover", "knopf_hell"), ("pressed", "knopf_gedrueckt"), ("disabled", "knopf_gedrueckt")] {
            let mut k = kasten(rahmen, 6.);
            k.set_content_margin(Side::LEFT, 16.);
            k.set_content_margin(Side::RIGHT, 16.);
            b.add_theme_stylebox_override(art, &k);
        }
        b
    }
    fn verdrahte(&self, b: &mut Gd<Button>, rahmen: &str, w: Wunsch) {
        b.set_focus_mode(control::FocusMode::NONE);
        b.set_action_mode(base_button::ActionMode::PRESS);
        b.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        b.add_theme_stylebox_override("normal", &kasten(rahmen, 6.));
        b.add_theme_stylebox_override("hover", &kasten("knopf_hell", 6.));
        b.add_theme_stylebox_override("pressed", &kasten("knopf_gedrueckt", 6.));
        b.add_theme_stylebox_override("disabled", &kasten("knopf_gedrueckt", 6.));
        let post = self.post.clone();
        b.signals().pressed().connect(move || post.borrow_mut().push(w.clone()));
    }
    fn balken(&self, teil: f32, breit: f32, hoch: f32, farbe: Color) -> Gd<ProgressBar> {
        let mut p = ProgressBar::new_alloc();
        p.set_show_percentage(false);
        p.set_max(1.);
        p.set_step(0.001);
        p.set_value(teil.clamp(0., 1.) as f64);
        p.set_custom_minimum_size(Vector2::new(breit, hoch));
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        p.set_mouse_filter(MouseFilter::IGNORE);
        p.add_theme_stylebox_override("background", &kasten("balken_leer", 0.));
        let mut voll = kasten("balken_voll", 0.);
        voll.set_modulate(farbe);
        p.add_theme_stylebox_override("fill", &voll);
        p
    }
    /// A click on a number leads to the thing itself.
    fn fuehrt(&self, z: &mut Gd<HBoxContainer>, w: Ware) {
        z.set_mouse_filter(MouseFilter::STOP);
        z.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        let post = self.post.clone();
        z.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(Wunsch::Wo(w));
            }
        });
    }
    /// A good with its number.
    fn posten(&self, w: Ware, n: impl std::fmt::Display, px: f32, hell: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(3);
        z.set_mouse_filter(MouseFilter::PASS);
        z.set_tooltip_text(w.name());
        z.add_child(&self.bild(ware(w), px, ""));
        z.add_child(&self.text(&n.to_string(), (px * 0.62) as i32, hell));
        z
    }
    fn regler(&self, wert: f32, was: fn(f32) -> Wunsch) -> Gd<HSlider> {
        let mut s = HSlider::new_alloc();
        s.set_max(1.);
        s.set_step(0.02);
        s.set_value(wert as f64);
        s.set_custom_minimum_size(Vector2::new(190., 28.));
        s.set_focus_mode(control::FocusMode::NONE);
        let post = self.post.clone();
        s.signals().value_changed().connect(move |v| post.borrow_mut().push(was(v as f32)));
        s
    }
}
fn schrift(name: &str, dick: f32) -> Gd<FontVariation> {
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
pub fn kasten(name: &str, luft: f32) -> Gd<StyleBoxTexture> {
    let mut s = StyleBoxTexture::new_gd();
    if let Some(t) = bild("rahmen", name) {
        s.set_texture(&t);
    }
    let rand = match name {
        "tafel" => 23.,
        "leiste" => 19.,
        "schild" => 18.,
        "sprechblase" => 15.,
        "balken_leer" | "balken_voll" => 6.,
        _ => 17.,
    };
    for seite in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM] {
        s.set_texture_margin(seite, rand);
        // Never closer than the painted edge of parchment.
        s.set_content_margin(seite, if name == "sprechblase" { luft.max(8.) + 9. } else { luft });
    }
    s
}
fn leeren(k: &Gd<Control>) {
    for mut c in k.get_children().iter_shared() {
        k.clone().remove_child(&c);
        c.queue_free();
    }
}
/// The same thing laid out again stays where it was read, another one begins at the top.
fn merke(g: &mut (u64, i32, u8), was: u64) {
    *g = if g.0 == was { (was, g.1, 4) } else { (was, 0, 0) };
}
fn stempel(f: impl FnOnce(&mut std::hash::DefaultHasher)) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    f(&mut h);
    h.finish()
}

/// What the picture knows beside the world.
#[derive(Clone, Copy)]
pub struct Stand2 {
    pub wahl: Wahl,
    pub modus: Modus,
    pub blatt: Option<Blatt>,
    pub tempo: f32,
    pub bodenschau: bool,
    pub gruppe: Option<usize>,
    pub ton: f32,
    pub musik: f32,
    pub blut: bool,
    pub schein: bool,
    pub vogt: bool,
    pub regen: bool,
    pub saat: u64,
}
struct Ecke {
    knoten: Gd<Control>,
    stempel: u64,
}
impl Ecke {
    fn neu(wurzel: &mut Gd<Control>, wo: LayoutPreset, x: f32, y: f32) -> Self {
        let mut k = MarginContainer::new_alloc();
        k.set_mouse_filter(MouseFilter::IGNORE);
        wurzel.add_child(&k);
        k.set_anchors_and_offsets_preset(wo);
        use LayoutPreset as L;
        let (gx, gy) = match wo {
            L::TOP_LEFT => (GrowDirection::END, GrowDirection::END),
            L::TOP_RIGHT => (GrowDirection::BEGIN, GrowDirection::END),
            L::CENTER_TOP => (GrowDirection::BOTH, GrowDirection::END),
            L::CENTER_BOTTOM => (GrowDirection::BOTH, GrowDirection::BEGIN),
            L::BOTTOM_LEFT => (GrowDirection::END, GrowDirection::BEGIN),
            L::BOTTOM_RIGHT => (GrowDirection::BEGIN, GrowDirection::BEGIN),
            _ => (GrowDirection::BOTH, GrowDirection::BOTH),
        };
        k.set_h_grow_direction(gx);
        k.set_v_grow_direction(gy);
        let p = k.get_position();
        k.set_position(p + Vector2::new(x, y));
        Self { knoten: k.upcast(), stempel: 0 }
    }
    /// Builds anew only when something it shows has changed.
    fn setze(&mut self, stempel: u64, baue: impl FnOnce() -> Option<Gd<Control>>) {
        if self.stempel == stempel {
            return;
        }
        self.stempel = stempel;
        leeren(&self.knoten);
        if let Some(k) = baue() {
            self.knoten.add_child(&k);
        }
    }
}
pub struct Tafel {
    pub wurzel: Gd<Control>,
    pub werk: Werk,
    rang: Ecke,
    vorrat: Ecke,
    uhr: Ecke,
    leiste: Ecke,
    seite: Ecke,
    mitte: Ecke,
    post: Ecke,
    karte: Ecke,
    rahmen: Option<Gd<Panel>>,
    platz: Gd<Control>,
    platz_stempel: u64,
    schleier: Gd<ColorRect>,
    zeiger: Option<Gd<TextureRect>>,
    takt: f32,
    gelesen: u64,
    zettel: Vec<(u64, f32)>,
    pub schwebe: Gd<Control>,
    schwebend: Vec<Gd<TextureRect>>,
    pub vogt_sagt: Option<(String, f32)>,
    /// A short word beside the mouse, and how long it stays.
    ruf: Option<(Gd<PanelContainer>, f32)>,
    /// The scrolled inside of the side panel.
    rolle: Option<(Gd<ScrollContainer>, Gd<Control>)>,
    /// The same for the sheet in the middle.
    blattrolle: Option<(Gd<ScrollContainer>, Gd<Control>)>,
    /// Of the side panel and the sheet: what lies open, how far it was read, for how many pictures to go back there.
    lesestand: [(u64, i32, u8); 2],
}
impl Tafel {
    pub fn neu(eltern: &mut Gd<Node3D>, post: Post) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        eltern.add_child(&schicht);
        let mut wurzel = Control::new_alloc();
        schicht.add_child(&wurzel);
        wurzel.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        wurzel.set_mouse_filter(MouseFilter::IGNORE);
        let mut thema = Theme::new_gd();
        thema.set_default_font(&schrift("SourceSans3", 620.));
        thema.set_default_font_size(18);
        thema.set_stylebox("panel", "TooltipPanel", &kasten("sprechblase", 10.));
        thema.set_color("font_color", "TooltipLabel", TINTE);
        wurzel.set_theme(&thema);
        let mut schwebe = Control::new_alloc();
        schwebe.set_mouse_filter(MouseFilter::IGNORE);
        wurzel.add_child(&schwebe);
        let mut platz = Control::new_alloc();
        platz.set_mouse_filter(MouseFilter::IGNORE);
        wurzel.add_child(&platz);
        use LayoutPreset as L;
        let rang = Ecke::neu(&mut wurzel, L::TOP_LEFT, 12., 10.);
        let vorrat = Ecke::neu(&mut wurzel, L::CENTER_TOP, 0., 10.);
        let uhr = Ecke::neu(&mut wurzel, L::TOP_RIGHT, -12., 10.);
        let leiste = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -10.);
        let seite = Ecke::neu(&mut wurzel, L::BOTTOM_LEFT, 12., -112.);
        let zettel = Ecke::neu(&mut wurzel, L::TOP_RIGHT, -12., 128.);
        let karte = Ecke::neu(&mut wurzel, L::BOTTOM_RIGHT, -12., -10.);
        let mut schleier = ColorRect::new_alloc();
        wurzel.add_child(&schleier);
        schleier.set_anchors_and_offsets_preset(L::FULL_RECT);
        schleier.set_color(Color::from_rgba(0.06, 0.04, 0.03, 0.45));
        schleier.set_visible(false);
        let mitte = Ecke::neu(&mut wurzel, L::CENTER, 0., 0.);
        Self {
            wurzel,
            werk: Werk { post },
            rang,
            vorrat,
            uhr,
            leiste,
            seite,
            mitte,
            post: zettel,
            karte,
            rahmen: None,
            platz,
            platz_stempel: 0,
            schleier,
            zeiger: None,
            takt: 0.,
            gelesen: 0,
            zettel: vec![],
            schwebe,
            schwebend: vec![],
            vogt_sagt: None,
            ruf: None,
            rolle: None,
            blattrolle: None,
            lesestand: [(0, 0, 0); 2],
        }
    }
    /// Says beside the mouse why something does not go.
    pub fn rufe(&mut self, was: &str, wo: Vector2) {
        if let Some((mut k, _)) = self.ruf.take() {
            k.queue_free();
        }
        let w = self.werk.clone();
        let mut r = w.rahmen("schild", 9.);
        r.set_mouse_filter(MouseFilter::IGNORE);
        r.add_child(&w.text(was, 19, true));
        self.wurzel.add_child(&r);
        r.reset_size();
        let (g, k) = (self.wurzel.get_size(), r.get_size());
        r.set_position(Vector2::new((wo.x + 18.).min(g.x - k.x - 8.), (wo.y - k.y - 6.).max(8.)));
        self.ruf = Some((r, 2.2));
    }
    /// Messages of a loaded village are old news.
    pub fn vergiss(&mut self, welt: &Welt) {
        self.gelesen = welt.gemeldet;
        self.zettel.clear();
    }
    /// Skips the pause between two looks at the world, after every click.
    pub fn sofort(&mut self) {
        self.takt = 0.;
    }
    fn rolle_anpassen(&mut self) {
        // Neither the side panel nor a sheet grows beyond the picture.
        let hoch = self.wurzel.get_size().y;
        for (x, frei) in [(&mut self.rolle, hoch - 336.), (&mut self.blattrolle, hoch - 170.)] {
            let Some((r, i)) = x else { continue };
            let soll = i.get_combined_minimum_size();
            let soll = Vector2::new(soll.x + if soll.y > frei { 12. } else { 0. }, soll.y.min(frei));
            if r.get_custom_minimum_size() != soll {
                r.set_custom_minimum_size(soll);
            }
        }
        for (x, g) in [&mut self.rolle, &mut self.blattrolle].into_iter().zip(&mut self.lesestand) {
            let Some((r, _)) = x else { continue };
            // A new sheet knows its length only after a few pictures.
            if g.2 > 0 {
                g.2 -= 1;
                r.set_v_scroll(g.1);
            } else {
                g.1 = r.get_v_scroll();
            }
        }
    }
    pub fn zeige(&mut self, welt: &Welt, s: Stand2, gemessen: &str, dt: f32) {
        self.takt -= dt;
        for z in &mut self.zettel {
            z.1 -= dt;
        }
        if let Some(v) = self.vogt_sagt.as_mut().filter(|_| s.blatt.is_none()) {
            v.1 -= dt;
        }
        if let Some((k, t)) = &mut self.ruf {
            *t -= dt;
            k.set_modulate(Color::from_rgba(1., 1., 1., (*t * 2.5).clamp(0., 1.)));
            if *t <= 0. {
                k.queue_free();
                self.ruf = None;
            }
        }
        self.rolle_anpassen();
        if let Some(z) = &mut self.zeiger {
            z.set_rotation(welt.stunde() / 24. * std::f32::consts::TAU);
        }
        if self.takt > 0. {
            return;
        }
        self.takt = 0.2;
        let titel = matches!(s.blatt, Some(Blatt::Titel)) || s.blatt.is_some_and(Blatt::vorn) && s.tempo < 0.;
        for e in [&mut self.rang, &mut self.vorrat, &mut self.uhr, &mut self.leiste, &mut self.seite, &mut self.post, &mut self.karte] {
            e.knoten.set_visible(!titel);
        }
        self.schwebe.set_visible(!titel);
        self.schleier.set_visible(s.blatt.is_some() && !titel);
        self.rang(welt);
        self.vorrat(welt, s);
        self.uhr(welt, s);
        self.leiste(welt, s);
        self.seite(welt, s);
        // At once, or a new panel would show cut off for a moment.
        self.rolle_anpassen();
        self.post(welt, s.blatt.is_some());
        self.eckkarte(welt, s);
        self.mitte(welt, s, gemessen);
        self.rolle_anpassen();
    }
    fn rang(&mut self, welt: &Welt) {
        let koepfe = welt.dorf().count();
        let bed = welt.bedingungen();
        let laune = welt.haushalte.iter().map(|h| h.laune).sum::<f32>() / welt.haushalte.len().max(1) as f32;
        let st = stempel(|h| {
            (koepfe, welt.rang as u8, (laune * 12.) as i32).hash(h);
            bed.iter().for_each(|b| ((b.ist / b.soll * 40.) as i32).hash(h));
        });
        let w = self.werk.clone();
        self.rang.setze(st, || {
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(12);
            z.add_child(&w.bild(bild("rang", &schluessel(welt.rang.name())), 78., ""));
            let mut s = w.stapel(4);
            let mut k = w.zeile(8);
            let mut n = w.titel(welt.rang.name(), 25, true);
            n.set_h_size_flags(SizeFlags::EXPAND_FILL);
            k.add_child(&n);
            k.add_child(&w.bild(bild("knopf", "leute"), 28., "Einwohner"));
            k.add_child(&w.text(&koepfe.to_string(), 21, true));
            s.add_child(&k);
            let mut k = w.zeile(8);
            k.set_mouse_filter(MouseFilter::PASS);
            k.set_tooltip_text("Stimmung im Dorf");
            k.add_child(&w.bild(bild("grund", if laune > 0. { "fest" } else { "trauer" }), 24., ""));
            k.add_child(&w.balken((laune + 1.) / 2., 130., 12., launenfarbe(laune)));
            s.add_child(&k);
            if let Some(n) = welt.naechster_rang() {
                let mut k = w.zeile(8);
                for b in &bed {
                    let (ordner, name, wort) = match b.was {
                        "satt" => ("grund", "satt", "Alle satt"),
                        "warm" => ("grund", "warm", "Alle warm"),
                        "dach" => ("grund", "dach", "Alle unter eigenem Dach"),
                        "leute" => ("knopf", "leute", "Einwohner"),
                        "winter" => ("zeit", "winter", "Ein Winter ohne Not"),
                        _ => ("grund", "fest", "Zufriedene Haushalte"),
                    };
                    let mut sp = w.stapel(2);
                    sp.set_mouse_filter(MouseFilter::PASS);
                    let zahl = if b.soll > 1. { format!(" {}/{}", b.ist, b.soll) } else { format!(" {:.0} von {:.0} %", b.ist * 100., b.soll * 100.) };
                    sp.set_tooltip_text(&format!("Für „{}“: {wort}{zahl}", n.name()));
                    let mut kopf = w.zeile(3);
                    kopf.add_child(&w.bild(bild(ordner, name), 25., ""));
                    if b.soll != 1. {
                        let zahl = if b.soll > 1. { format!("{}/{}", b.ist, b.soll) } else { format!("{:.0}/{:.0} %", b.ist * 100., b.soll * 100.) };
                        if b.ist >= b.soll {
                            kopf.add_child(&w.bild(bild("knopf", "ja"), 22., ""));
                        } else {
                            kopf.add_child(&w.text(&zahl, 15, true));
                        }
                    }
                    sp.add_child(&kopf);
                    sp.add_child(&w.balken(b.ist / b.soll, if b.soll != 1. { 74. } else { 40. }, 9., Color::from_rgb(1., 0.95, 0.75)));
                    k.add_child(&sp);
                }
                s.add_child(&k);
            }
            z.add_child(&s);
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    fn vorrat(&mut self, welt: &Welt, s: Stand2) {
        // Three to build, two to live, one to pay.
        let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
        let koepfe = welt.dorf().count().max(1) as u32;
        let reicht = essen * 4 / koepfe.max(1);
        let zahlen = [Ware::Stamm, Ware::Bretter, Ware::Stein, Ware::Brennholz].map(|x| (x, welt.bestand(x)));
        let markt = !welt.haendler.is_empty();
        let st = stempel(|h| {
            zahlen.iter().for_each(|z| z.1.hash(h));
            (essen, reicht, welt.taler, markt, s.blatt == Some(Blatt::Regal)).hash(h);
        });
        let w = self.werk.clone();
        self.vorrat.setze(st, || {
            let mut r = w.rahmen("leiste", 9.);
            let mut z = w.zeile(14);
            for (x, n) in zahlen {
                let mut p = w.posten(x, n, 36., true);
                w.fuehrt(&mut p, x);
                z.add_child(&p);
            }
            let mut e = w.posten(Ware::Brot, essen, 36., true);
            e.set_tooltip_text(&format!("Essen im Lager\n{}", Ware::ESSEN.iter().map(|&x| format!("{} {}", welt.bestand(x), x.name())).collect::<Vec<_>>().join("\n")));
            if let Some(x) = Ware::ESSEN.into_iter().max_by_key(|&x| welt.bestand(x)) {
                w.fuehrt(&mut e, x);
            }
            if reicht < 2 {
                e.set_modulate(Color::from_rgb(1., 0.62, 0.5));
            }
            z.add_child(&e);
            let mut t = w.zeile(3);
            t.add_child(&w.bild(bild("ware", "taler"), 36., "Taler"));
            t.add_child(&w.text(&welt.taler.to_string(), 22, true));
            z.add_child(&t);
            z.add_child(&w.knopf(bild("bau", "lager"), 44., s.blatt == Some(Blatt::Regal), "Alle Vorräte", Wunsch::Blatt(Some(Blatt::Regal))));
            if markt {
                z.add_child(&w.knopf(bild("knopf", "markt"), 44., true, "Heute ist Markt", Wunsch::Blatt(Some(Blatt::Markt))));
            }
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    fn uhr(&mut self, welt: &Welt, s: Stand2) {
        let jz = welt.jahreszeit() as usize;
        let st = stempel(|h| (welt.tag(), (s.tempo * 10.) as i32).hash(h));
        let w = self.werk.clone();
        let zeiger = &mut self.zeiger;
        self.uhr.setze(st, || {
            let mut r = w.rahmen("leiste", 10.);
            let mut z = w.zeile(10);
            let mut blatt = w.bild(bild("zeit", "sonnenuhr"), 92., &format!("Jahr {}, {}, Tag {}", welt.jahr() + 1, texte::JAHRESZEIT[jz], welt.tag() % 4 + 1));
            let mut n = w.bild(bild("zeit", "zeiger"), 92., "");
            blatt.add_child(&n);
            n.set_size(Vector2::new(92., 92.));
            n.set_pivot_offset(Vector2::new(46., 46.));
            *zeiger = Some(n);
            z.add_child(&blatt);
            let mut sp = w.stapel(6);
            let mut t = w.zeile(5);
            t.add_child(&w.bild(bild("zeit", ["fruehling", "sommer", "herbst", "winter"][jz]), 32., ""));
            t.add_child(&w.titel(texte::JAHRESZEIT[jz], 21, true));
            for k in 0..4 {
                // Four days, the fourth is market day.
                let heute = welt.tag() % 4;
                let mut p =
                    w.bild(if k == 3 { bild("knopf", "markt") } else { bild("rahmen", "balken_voll") }, if k == 3 { 25. } else { 12. }, if k == 3 { "Markttag" } else { "" });
                p.set_modulate(if k == heute {
                    Color::from_rgb(1., 1., 1.)
                } else if k < heute {
                    Color::from_rgba(0.5, 0.45, 0.4, 0.8)
                } else {
                    Color::from_rgba(0.75, 0.7, 0.6, 0.5)
                });
                t.add_child(&p);
            }
            sp.add_child(&t);
            let mut t = w.zeile(4);
            for (v, n, wort) in [(0., "pause", "Pause"), (1., "tempo1", "Normal"), (1.5, "tempo15", "Zügig"), (2., "tempo2", "Schnell")] {
                t.add_child(&w.knopf(bild("knopf", n), 38., s.tempo == v, wort, Wunsch::Tempo(v)));
            }
            sp.add_child(&t);
            z.add_child(&sp);
            z.add_child(&w.knopf(bild("knopf", "einstellungen"), 42., false, "Menü", Wunsch::Blatt(Some(Blatt::Menue))));
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    fn leiste(&mut self, welt: &Welt, s: Stand2) {
        let wein = welt.bestand(Ware::Wein) > 0 && welt.fest <= 0.;
        let wache = welt.bauten.iter().any(|b| b.art == Art::Wachturm && b.fertig());
        let st = stempel(|h| {
            (welt.offen, welt.rang as u8, wein, wache, format!("{:?}{:?}", s.modus, s.gruppe)).hash(h);
            let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
            welt.bauten.iter().any(|b| b.art == neu).hash(h)
        });
        let w = self.werk.clone();
        self.leiste.setze(st, || {
            let mut oben: Option<Gd<PanelContainer>> = None;
            let px = 64.;
            let mut r = w.rahmen("leiste", 9.);
            let mut z = w.zeile(5);
            let da: Vec<Art> = REIHE.into_iter().filter(|&a| welt.erlaubt(a)).collect();
            let neu = *da.last().unwrap_or(&Art::Lager);
            let frisch = !welt.bauten.iter().any(|b| b.art == neu);
            let an = |a: Art| s.modus == Modus::Bau(a) || s.modus == Modus::Reihe(a);
            let knopf = |a: Art| {
                let m = if a.reihe() { Modus::Reihe(a) } else { Modus::Bau(a) };
                let mut b = w.knopf(bild("bau", &schluessel(a.name())), px, an(a), &bauzettel(welt, a), Wunsch::Modus(if an(a) { Modus::Schau } else { m }));
                if a == neu && frisch {
                    leuchte(&mut b);
                }
                b
            };
            if da.len() <= 9 {
                for a in da {
                    z.add_child(&knopf(a));
                }
            } else {
                // Many trades: one button for each kind, its houses in a row above.
                for (i, g) in GRUPPEN.iter().enumerate() {
                    let meine: Vec<Art> = g.iter().copied().filter(|a| da.contains(a)).collect();
                    let Some(&kopf) = meine.first() else { continue };
                    let offen = s.gruppe == Some(i);
                    let mut b = w.knopf(bild("bau", &schluessel(kopf.name())), px, offen, GRUPPENNAMEN[i], Wunsch::Gruppe(if offen { None } else { Some(i) }));
                    if meine.contains(&neu) && frisch && !offen {
                        leuchte(&mut b);
                    }
                    z.add_child(&b);
                    if offen {
                        let mut r = w.rahmen("leiste", 9.);
                        let mut z = w.zeile(5);
                        for a in meine {
                            z.add_child(&knopf(a));
                        }
                        r.add_child(&z);
                        r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                        oben = Some(r);
                    }
                }
            }
            if wache {
                z.add_child(&w.knopf(bild("knopf", "wache"), px, s.modus == Modus::Wache, "Alle Wachen schicken", Wunsch::Modus(Modus::Wache)));
            }
            if wein {
                z.add_child(&w.knopf(bild("knopf", "fest"), px, false, "Ein Fass Wein für alle", Wunsch::Tu(Befehl::Fest)));
            }
            z.add_child(&w.knopf(
                bild("knopf", "abriss"),
                px,
                s.modus == Modus::Abriss,
                "Abreißen",
                Wunsch::Modus(if s.modus == Modus::Abriss { Modus::Schau } else { Modus::Abriss }),
            ));
            r.add_child(&z);
            r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            let mut beide = w.stapel(5);
            if let Some(o) = oben {
                beide.add_child(&o);
            }
            beide.add_child(&r);
            Some(beide.upcast())
        });
    }
    fn seite(&mut self, welt: &Welt, s: Stand2) {
        let w = self.werk.clone();
        let st = match s.wahl {
            Wahl::Bau(id) => stempel(|h| {
                let Some(b) = welt.bau(id) else { return };
                (1, id, b.lager.0, b.betrieb as u8, b.waffen, b.abriss, (b.fortschritt * 40.) as i32, format!("{:?}{:?}", welt.lage(id), s.modus)).hash(h);
                (welt.tag(), welt.zuerst == Some(id), b.reif, (b.wuchs * 20.) as i32, (b.geschirr * 10.) as i32).hash(h);
                welt.leute.iter().filter(|m| m.arbeit == Some(id)).for_each(|m| (m.id, m.fest).hash(h));
                welt.bitten.iter().for_each(|b| (b.id, b.stand as u8).hash(h));
                klatschstempel(welt, h);
                welt.haushalte.iter().for_each(|x| (x.haus, (x.laune * 10.) as i32, x.gruende.len()).hash(h));
            }),
            Wahl::Mensch(id) => stempel(|h| {
                let Some(m) = welt.wer(id) else { return };
                klatschstempel(welt, h);
                (2, id, m.arbeit, m.krank, m.traegt, m.fest, format!("{:?}{:?}", m.haltung, s.modus)).hash(h);
                welt.haushalt(m.haushalt).map(|x| ((x.laune * 10.) as i32, x.gruende.len())).hash(h);
            }),
            Wahl::Ader(i) => stempel(|h| (3, i, welt.adern[i].auftrag, welt.adern[i].wissen as u8, welt.adern[i].menge / 10).hash(h)),
            Wahl::Gebiet(i) => stempel(|h| (4, i, welt.land.gebiete[i].eigen, welt.taler >= welt.land.gebiete[i].preis).hash(h)),
            _ => 1,
        };
        let (rolle, gelesen, wen) = (&mut self.rolle, &mut self.lesestand[0], format!("{:?}", s.wahl));
        if self.seite.stempel != st {
            *rolle = None;
        }
        self.seite.setze(st, || {
            let (name, innen): (String, Gd<Control>) = match s.wahl {
                Wahl::Bau(id) => (welt.bau(id)?.art.name().into(), w.bautafel(welt, id, s)?.upcast()),
                Wahl::Mensch(id) => (welt.wer(id)?.name.clone(), w.menschentafel(welt, id, s)?.upcast()),
                Wahl::Ader(i) => (welt.adern[i].was.name().into(), w.adertafel(welt, i).upcast()),
                Wahl::Gebiet(i) => (welt.land.gebiete[i].name.clone(), w.gebietstafel(welt, i).upcast()),
                _ => return None,
            };
            let mut s = w.stapel(-14);
            let mut z = w.rahmen("schild", 7.);
            let mut k = w.zeile(8);
            let mut t = w.titel(&name, 28, true);
            t.set_h_size_flags(SizeFlags::EXPAND_FILL);
            t.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            k.add_child(&t);
            k.add_child(&w.knopf(bild("knopf", "schliessen"), 34., false, "", Wunsch::Wahl(Wahl::Nichts)));
            z.add_child(&k);
            z.set_z_index(1);
            s.add_child(&z);
            let mut r = w.rahmen("tafel", 22.);
            r.add_theme_stylebox_override("panel", &{
                let mut k = kasten("tafel", 22.);
                k.set_content_margin(Side::TOP, 30.);
                k
            });
            r.set_custom_minimum_size(Vector2::new(330., 0.));
            let mut l = ScrollContainer::new_alloc();
            l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
            l.add_child(&innen);
            l.set_custom_minimum_size(innen.get_combined_minimum_size());
            r.add_child(&l);
            *rolle = Some((l, innen));
            merke(gelesen, stempel(|h| wen.hash(h)));
            s.add_child(&r);
            Some(s.upcast())
        });
    }
    fn post(&mut self, welt: &Welt, blatt: bool) {
        let neu = (welt.gemeldet - self.gelesen).min(welt.meldungen.len() as u64);
        for k in 0..neu {
            self.zettel.push((welt.gemeldet - neu + k, 26.));
        }
        self.gelesen = welt.gemeldet;
        // Whoever waits at the gate stays on the list until there is an answer.
        let wartet = |n: &str| welt.bitten.iter().any(|b| b.stand == Stand::Offen && b.name == n);
        self.zettel.retain(|z| {
            welt.gemeldet - z.0 <= welt.meldungen.len() as u64
                && match &welt.meldungen[welt.meldungen.len() - (welt.gemeldet - z.0) as usize].was {
                    Was::Bitte(n) => wartet(n),
                    Was::Vorfall(s, _) => welt.vorfall_offen().is_some_and(|v| v.was == *s),
                    _ => z.1 > 0.,
                }
        });
        let zuviel = self.zettel.len().saturating_sub(16);
        self.zettel.drain(..zuviel);
        let zettel = self.zettel.clone();
        let spricht = self.vogt_sagt.is_some();
        self.vogt_sagt.take_if(|v| v.1 <= 0.);
        // Behind an open sheet he waits with his words.
        let sagt = self.vogt_sagt.as_ref().filter(|_| !blatt).map(|v| v.0.clone());
        let w = self.werk.clone();
        let st = stempel(|h| {
            sagt.hash(h);
            zettel.iter().for_each(|z| z.0.hash(h));
        });
        self.post.setze(st | 1, || {
            let mut s = w.stapel(6);
            match sagt {
                Some(t) => s.add_child(&w.vogt(&t)),
                None => {
                    let mut b = w.knopf(lade("res://bilder/vogt_still.webp"), 58., false, "Was jetzt, Wendelin?", Wunsch::Rat);
                    b.set_h_size_flags(SizeFlags::SHRINK_END);
                    s.add_child(&b);
                }
            }
            // The same news come as one: four pieces of a way, five boards sold.
            let mut bund: Vec<(regeln::welt::Meldung, u32)> = vec![];
            for (nr, _) in zettel.iter().rev() {
                let m = &welt.meldungen[welt.meldungen.len() - (welt.gemeldet - nr) as usize];
                let gleich = bund.iter_mut().find_map(|(x, mal)| match (&mut x.was, &m.was) {
                    (Was::Verkauf(w, n, t), Was::Verkauf(w2, n2, t2)) if w == w2 => {
                        (*n, *t) = (*n + n2, *t + t2);
                        Some(mal)
                    }
                    (Was::Fertig(a), Was::Fertig(b)) => (a == b).then_some(mal),
                    (Was::Verdorben(w, n), Was::Verdorben(w2, n2)) if w == w2 => {
                        *n += n2;
                        Some(mal)
                    }
                    _ => None,
                });
                match gleich {
                    Some(n) => *n += 1,
                    None => bund.push((m.clone(), 1)),
                }
            }
            for (m, mal) in bund.iter().take(if spricht { 4 } else { 6 }) {
                let Some((ordner, name, mut wort, schlimm)) = texte::meldung(&m.was) else {
                    continue;
                };
                if let (Was::Fertig(_), 2..) = (&m.was, mal) {
                    wort = format!("{mal} × {wort}");
                }
                let mut b = Button::new_alloc();
                b.set_text(&wort);
                b.add_theme_font_size_override("font_size", 18);
                b.add_theme_constant_override("icon_max_width", 34);
                b.add_theme_constant_override("h_separation", 8);
                for c in ["font_color", "font_hover_color", "font_pressed_color"] {
                    b.add_theme_color_override(c, TINTE);
                }
                if let Some(t) = bild(ordner, &name) {
                    b.set_button_icon(&t);
                }
                let hin = match &m.was {
                    Was::Schleicher => welt.leute.iter().find(|x| welt.ist_dieb(x)).map_or(Wunsch::Hin(m.ort), |x| Wunsch::Wahl(Wahl::Mensch(x.id))),
                    Was::Vorfall(s, _) => welt.vorfall_offen().filter(|v| v.was == *s).map_or(Wunsch::Hin(m.ort), |v| Wunsch::Wahl(Wahl::Mensch(v.mensch))),
                    Was::Bitte(_) => Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)),
                    Was::Neu(a) => welt.meister_wartet().find(|x| x.art == *a).map_or(Wunsch::Hin(m.ort), |x| Wunsch::Wahl(Wahl::Mensch(x.mensch))),
                    Was::Fertig(a) => {
                        welt.bauten.iter().find(|b| b.art == *a && regeln::abstand(b.tuer(), m.ort) < 1.).map_or(Wunsch::Hin(m.ort), |b| Wunsch::Wahl(Wahl::Bau(b.id)))
                    }
                    _ => Wunsch::Hin(m.ort),
                };
                w.verdrahte(&mut b, "sprechblase", hin);
                b.add_theme_stylebox_override("normal", &kasten("sprechblase", 9.));
                b.add_theme_stylebox_override("hover", &kasten("knopf_hell", 9.));
                if schlimm {
                    b.set_self_modulate(Color::from_rgb(1., 0.76, 0.68));
                }
                b.set_h_size_flags(SizeFlags::SHRINK_END);
                s.add_child(&b);
            }
            Some(s.upcast())
        });
    }
    /// The valley in the corner with what one looks at, and the buttons for overviews.
    fn eckkarte(&mut self, welt: &Welt, s: Stand2) {
        let st = stempel(|h| (welt.bauten.len(), welt.stunde() as i32 / 3, s.bodenschau, format!("{:?}", s.blatt), welt.land.gebiete.iter().filter(|g| g.eigen).count()).hash(h));
        let w = self.werk.clone();
        let rahmen = &mut self.rahmen;
        self.karte.setze(st, || {
            let mut z = w.zeile(5);
            let mut sp = w.stapel(5);
            sp.set_v_size_flags(SizeFlags::SHRINK_END);
            sp.add_child(&w.knopf(bild("bau", "burg"), 42., false, "Zur Burg", Wunsch::Burg));
            sp.add_child(&w.knopf(bild("knopf", "karte"), 42., s.blatt == Some(Blatt::Karte), "Ländereien", Wunsch::Blatt(Some(Blatt::Karte))));
            sp.add_child(&w.knopf(bild("knopf", "boden"), 42., s.bodenschau, "Was liegt hier?", Wunsch::Bodenschau));
            sp.add_child(&w.knopf(bild("knopf", "markt"), 42., s.blatt == Some(Blatt::Markt), "Markt", Wunsch::Blatt(Some(Blatt::Markt))));
            sp.add_child(&w.knopf(bild("knopf", "leute"), 42., s.blatt == Some(Blatt::Leute), "Leute", Wunsch::Blatt(Some(Blatt::Leute))));
            z.add_child(&sp);
            let mut r = w.rahmen("leiste", 10.);
            let mut b = w.bild(Some(landkarte(welt)), KARTE, "");
            b.set_mouse_filter(MouseFilter::STOP);
            b.set_clip_contents(true);
            let mut p = Panel::new_alloc();
            let mut k = StyleBoxFlat::new_gd();
            k.set_draw_center(false);
            k.set_border_width_all(2);
            k.set_border_color(Color::from_rgb(1., 0.96, 0.82));
            p.add_theme_stylebox_override("panel", &k);
            p.set_mouse_filter(MouseFilter::IGNORE);
            b.add_child(&p);
            *rahmen = Some(p);
            let post = w.post.clone();
            b.signals().gui_input().connect(move |e| {
                let gedrueckt = e.clone().try_cast::<InputEventMouse>().is_ok_and(|m| m.get_button_mask().is_set(godot::global::MouseButtonMask::LEFT));
                if let (true, Ok(e)) = (gedrueckt, e.try_cast::<InputEventMouse>()) {
                    let p = e.get_position() / KARTE - Vector2::new(0.5, 0.5);
                    post.borrow_mut().push(Wunsch::Schwenk([p.x * 256., p.y * 256.]));
                }
            });
            r.add_child(&b);
            z.add_child(&r);
            Some(z.upcast())
        });
    }
    /// Moves the frame on the little map with the eye.
    pub fn blick(&mut self, b: crate::kamera::Blick) {
        if let Some(r) = &mut self.rahmen {
            let g = (b.weit * 0.95).max(14.) / 256. * KARTE;
            r.set_size(Vector2::new(g * 1.35, g));
            r.set_pivot_offset(Vector2::new(g * 0.675, g * 0.5));
            r.set_rotation(-b.dreh);
            r.set_position(Vector2::new((b.x / 256. + 0.5) * KARTE - g * 0.675, (b.z / 256. + 0.5) * KARTE - g * 0.5));
        }
    }
    /// What may stand on this spot, right beside the mouse.
    pub fn platzmenue(&mut self, welt: &Welt, wahl: Wahl, wo: Option<Vector2>) {
        let arten = match wahl {
            Wahl::Platz(o) => welt_passt(welt, o),
            _ => vec![],
        };
        let st = stempel(|h| arten.iter().for_each(|a| (*a as u8).hash(h))) | 1;
        if st != self.platz_stempel {
            self.platz_stempel = st;
            leeren(&self.platz);
            if let Wahl::Platz(o) = wahl {
                if !arten.is_empty() {
                    let w = self.werk.clone();
                    let mut r = w.rahmen("tafel", 17.);
                    let mut g = w.raster(4.min(arten.len() as i32), 5);
                    for a in arten {
                        g.add_child(&w.knopf(bild("bau", &schluessel(a.name())), 66., false, &bauzettel(welt, a), Wunsch::BauHier(a, o)));
                    }
                    r.add_child(&g);
                    self.platz.add_child(&r);
                }
            }
        }
        if let (Some(p), Some(k)) = (wo, self.platz.get_children().iter_shared().next()) {
            let gr = self.wurzel.get_size();
            let k = k.cast::<Control>().get_size();
            self.platz.set_position(Vector2::new((p.x + 14.).min(gr.x - k.x - 8.), (p.y - k.y - 12.).max(110.)));
        }
    }
    /// Signs that float over houses and heads.
    pub fn schweben(&mut self, zeichen: &[(Vector2, Option<Gd<Texture2D>>, f32)]) {
        while self.schwebend.len() < zeichen.len() {
            let r = self.werk.bild(None, 10., "");
            self.schwebe.add_child(&r);
            self.schwebend.push(r);
        }
        for (i, r) in self.schwebend.iter_mut().enumerate() {
            let Some((p, t, px)) = zeichen.get(i) else {
                r.set_visible(false);
                continue;
            };
            r.set_visible(true);
            if r.get_texture() != *t {
                r.set_texture(t.as_ref());
            }
            r.set_custom_minimum_size(Vector2::ZERO);
            r.set_size(Vector2::new(*px, *px));
            r.set_position(*p - Vector2::new(px / 2., *px));
        }
    }
    fn mitte(&mut self, welt: &Welt, s: Stand2, gemessen: &str) {
        let w = self.werk.clone();
        let st = stempel(|h| {
            format!("{:?}", s.blatt).hash(h);
            match s.blatt {
                Some(Blatt::Regal) => (welt.kerben, Ware::ALLE.map(|x| welt.bestand(x))).hash(h),
                Some(Blatt::Markt) => {
                    welt.taler.hash(h);
                    welt.haendler.iter().for_each(|x| (x.id, x.wagen.0, x.gehandelt, x.taler, x.da, welt.leiht(x), welt.schuld).hash(h));
                    welt.kerben.hash(h);
                }
                Some(Blatt::Karte) => (welt.taler, welt.bauten.len(), welt.land.gebiete.iter().map(|g| g.eigen).collect::<Vec<_>>(), welt.stunde() as i32).hash(h),
                Some(Blatt::Leute) => welt.dorf().for_each(|m| (m.id, m.arbeit, m.krank).hash(h)),
                Some(Blatt::Menue) => (s.blut, s.schein, s.vogt).hash(h),
                Some(Blatt::Tal) => s.saat.hash(h),
                _ => {}
            }
        });
        let (rolle, gelesen) = (&mut self.blattrolle, &mut self.lesestand[1]);
        self.mitte.setze(st | 1, || {
            *rolle = None;
            let blatt = s.blatt?;
            // The same sheet again stays where it was read, another one begins at the top.
            merke(gelesen, stempel(|h| format!("{blatt:?}").hash(h)));
            let (titel, innen): (&str, Gd<Control>) = match blatt {
                Blatt::Regal => ("Vorräte", w.regal(welt).upcast()),
                Blatt::Markt => ("Markt", w.markt(welt).upcast()),
                Blatt::Karte => ("Ländereien", w.karte(welt).upcast()),
                Blatt::Leute => ("Leute", w.leute(welt).upcast()),
                Blatt::Menue => ("Auenwacht", w.menue(s).upcast()),
                Blatt::Laden => ("Laden", w.staende().upcast()),
                Blatt::Tal => ("Wohin?", w.taeler(s.saat).upcast()),
                Blatt::Messung => ("Leistung", w.messblatt(gemessen).upcast()),
                Blatt::Namen => ("Mitwirkende", w.namen().upcast()),
                Blatt::Titel => ("Auenwacht", w.titelblatt().upcast()),
            };
            let mut r = w.rahmen("tafel", 28.);
            let mut sp = w.stapel(14);
            let mut z = w.zeile(12);
            let mut t = w.titel(titel, if blatt == Blatt::Titel { 58 } else { 34 }, false);
            t.set_h_size_flags(SizeFlags::EXPAND_FILL);
            if blatt == Blatt::Titel {
                t.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            }
            z.add_child(&t);
            if matches!(blatt, Blatt::Markt | Blatt::Karte) {
                // The sheet covers the purse at the top, and here it is needed.
                z.add_child(&w.bild(bild("ware", "taler"), 34., "Unser Beutel"));
                let mut l = w.text(&welt.taler.to_string(), 26, false);
                l.set_custom_minimum_size(Vector2::new(64., 0.));
                z.add_child(&l);
            }
            if blatt != Blatt::Titel {
                z.add_child(&w.knopf(bild("knopf", "schliessen"), 40., false, "", Wunsch::Blatt(None)));
            }
            sp.add_child(&z);
            if matches!(blatt, Blatt::Markt | Blatt::Regal | Blatt::Leute) {
                let mut l = ScrollContainer::new_alloc();
                l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
                l.add_child(&innen);
                l.set_custom_minimum_size(innen.get_combined_minimum_size());
                sp.add_child(&l);
                *rolle = Some((l, innen));
            } else {
                sp.add_child(&innen);
            }
            r.add_child(&sp);
            Some(r.upcast())
        });
    }
}
/// A button that asks to be pressed.
fn leuchte(b: &mut Gd<Button>) {
    let mut k = b.clone();
    b.signals().tree_entered().connect(move || {
        let mut t = k.create_tween();
        t.set_loops();
        t.tween_property(&k, "self_modulate", &Color::from_rgb(1.5, 1.35, 0.95).to_variant(), 0.9);
        t.tween_property(&k, "self_modulate", &Color::from_rgb(1., 1., 1.).to_variant(), 0.9);
    });
}
fn launenfarbe(l: f32) -> Color {
    if l > 0.2 {
        Color::from_rgb(1., 1., 1.)
    } else if l > -0.2 {
        Color::from_rgb(1.35, 1., 0.55)
    } else {
        Color::from_rgb(1.5, 0.55, 0.45)
    }
}
/// Name, price and what it is for; only under the resting mouse.
fn bauzettel(welt: &Welt, a: Art) -> String {
    let preis = a.plan().preis.iter().map(|&(w, n)| format!("{n} {}{}", w.name(), if welt.bestand(w) < n as u32 { " (fehlt)" } else { "" })).collect::<Vec<_>>().join(", ");
    let an = if a.anbau() { format!("\nAn: {}", a.plan().an.iter().map(|x| x.name()).collect::<Vec<_>>().join(", ")) } else { String::new() };
    let saat = match welt.saat_in() {
        n if n > 0 && a == Art::Acker => format!("\nNächste Saat in {n} {}", if n == 1 { "Tag" } else { "Tagen" }),
        _ => String::new(),
    };
    format!("{}\n{}{}{}{}", a.name(), texte::wozu(a), if preis.is_empty() { String::new() } else { format!("\n{preis}") }, an, saat)
}
/// What belongs on this spot, the houses still missing first.
fn welt_passt(welt: &Welt, o: Ort) -> Vec<Art> {
    let wald = welt.land.baeume.iter().filter(|b| b.reif() && regeln::abstand(b.ort, o) < 14.).count();
    let fels = (0..12).any(|k| welt.land.ist_fels([o[0] + 9. * (k as f32 * 0.52).sin(), o[1] + 9. * (k as f32 * 0.52).cos()]));
    let mut alle: Vec<(i32, Art)> = REIHE
        .into_iter()
        .filter(|&a| welt.erlaubt(a) && !a.reihe() && crate::setze_hin(welt, a, o).2)
        .map(|a| {
            let gut = match a {
                Art::Forsthuette | Art::Holzfaeller | Art::Foerster => wald > 6,
                Art::Berghuette | Art::Steinbruch | Art::Stollen => fels,
                Art::Uferhaus | Art::Fischer => true,
                _ => wald <= 6 && !fels,
            };
            let da = welt.bauten.iter().any(|b| b.art == a);
            (!gut as i32 * 2 + da as i32, a)
        })
        .collect();
    if welt.erlaubt(Art::Weg) && welt.land.trampelpfad(o) {
        alle.push((-1, Art::Weg));
    }
    alle.sort_by_key(|a| a.0);
    // What does not belong here stays on the building sheet, unless nothing else is left.
    if alle.iter().any(|a| a.0 < 2) {
        alle.retain(|a| a.0 < 2);
    }
    alle.into_iter().map(|a| a.1).take(8).collect()
}
impl Werk {
    /// The steward says one thing at a time; a click and he is quiet.
    fn vogt(&self, t: &str) -> Gd<HBoxContainer> {
        let mut z = self.zeile(-6);
        z.set_h_size_flags(SizeFlags::SHRINK_END);
        let mut b = self.rahmen("sprechblase", 14.);
        b.add_child(&self.satz(t, 19, 290.));
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let post = self.post.clone();
        b.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed()) {
                post.borrow_mut().push(Wunsch::Gelesen);
            }
        });
        z.add_child(&b);
        let mut p = self.rahmen("leiste", 7.);
        p.add_child(&self.bild(lade("res://bilder/vogt_froh.webp"), 96., "Wendelin, der Vogt"));
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&p);
        z
    }
    fn kopf(&self, t: Option<Gd<Texture2D>>, drunter: Option<Gd<Control>>) -> Gd<HBoxContainer> {
        let mut z = self.zeile(12);
        z.add_child(&self.bild(t, 74., ""));
        if let Some(d) = drunter {
            z.add_child(&d);
        }
        z
    }
    fn haendereihe(&self, welt: &Welt, id: u32, modus: Modus) -> Gd<HBoxContainer> {
        let mut z = self.zeile(6);
        let voll = welt.bau(id).map_or(0, |b| b.art.plan().haende as usize);
        let da: Vec<_> = welt.leute.iter().filter(|m| m.arbeit == Some(id)).collect();
        for m in &da {
            z.add_child(&self.knopf(gesicht(m), 50., m.fest || modus == Modus::Versetzen(m.id), &m.name, Wunsch::Wahl(Wahl::Mensch(m.id))));
        }
        for _ in da.len()..voll {
            // An empty place: one click brings the nearest free pair of hands.
            let frei = welt.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).min_by(|a, b| {
                let o = welt.bau(id).map_or([0.; 2], |b| b.ort);
                regeln::abstand(a.ort, o).total_cmp(&regeln::abstand(b.ort, o))
            });
            let mut b = match frei {
                Some(m) => self.knopf(bild("lage", "keinehand"), 50., false, &format!("{} einstellen", m.name), Wunsch::Tu(Befehl::Umsetzen { mensch: m.id, bau: Some(id) })),
                None => self.knopf(bild("lage", "keinehand"), 50., false, "Alle haben schon Arbeit", Wunsch::Blatt(Some(Blatt::Leute))),
            };
            b.set_modulate(Color::from_rgba(1., 1., 1., 0.75));
            z.add_child(&b);
        }
        z
    }
    fn lagerreihe(&self, lager: &regeln::Vorrat, spalten: i32) -> Gd<GridContainer> {
        let mut g = self.raster(spalten, 8);
        for (w, n) in lager.paare().filter(|p| p.1 > 0) {
            g.add_child(&self.posten(w, n, 30., false));
        }
        g
    }
    fn bautafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let b = welt.bau(id)?;
        let lage = welt.lage(id);
        let mut t = self.stapel(12);
        let mut z = self.zeile(6);
        if let Some(l) = lagebild(lage) {
            z.add_child(&self.bild(bild("lage", l), 28., texte::lage(lage)));
        }
        if let Lage::Fehlt(w) | Lage::WartetBau(w) = lage {
            z.add_child(&self.bild(ware(w), 28., &format!("{} fehlt", w.name())));
        } else if lagebild(lage).is_some() {
            z.add_child(&self.text(texte::lage(lage), 17, false));
        }
        t.add_child(&self.kopf(baubild(b.art), Some(z.upcast())));
        if !b.fertig() {
            t.add_child(&self.balken(b.fortschritt, 300., 16., Color::from_rgb(1., 1., 1.)));
            let mut z = self.zeile(14);
            for &(w, n) in b.art.plan().preis {
                let da = b.verbaut[w] + b.lager[w];
                let mut p = self.posten(w, format!("{da}/{n}"), 34., false);
                if da < n && welt.bestand(w) == 0 {
                    p.set_modulate(Color::from_rgb(1.3, 0.55, 0.4));
                }
                z.add_child(&p);
            }
            t.add_child(&z);
            let mut z = self.zeile(8);
            z.add_child(&self.knopf(bild("knopf", "ja"), 48., welt.zuerst == Some(id), "Zuerst bauen", Wunsch::Tu(Befehl::Zuerst(id))));
            z.add_child(&self.knopf(bild("knopf", "abriss"), 48., b.abriss, "Abbrechen", Wunsch::Tu(Befehl::Abriss(id))));
            t.add_child(&z);
            return Some(t);
        }
        if b.art == Art::Burg {
            for x in welt.bitten.iter().filter(|x| matches!(x.stand, Stand::Offen | Stand::Versprochen)) {
                let mut r = self.rahmen("sprechblase", 9.);
                let mut z = self.zeile(9);
                if let Some(m) = welt.wer(x.mensch) {
                    z.add_child(&self.bild(gesicht(m), 46., &x.name));
                }
                let (ordner, name) = anliegen(x.was);
                z.add_child(&self.bild(bild(ordner, &name), 40., texte::bitte(x.was)));
                let mut satz = self.satz(texte::bittet(x.was, x.id), 17, 190.);
                satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
                z.add_child(&satz);
                // An answer has time until the next evening, a word until its day.
                let bis = if x.stand == Stand::Offen { x.bis + 0.95 * regeln::TAG as f64 } else { x.bis };
                let rest = ((bis - welt.zeit) / (regeln::TAG as f64) * 24.).max(0.) as i32;
                if x.stand == Stand::Offen {
                    z.add_child(&self.knopf(bild("knopf", "ja"), 42., false, "Versprochen!", Wunsch::Tu(Befehl::Versprich(x.id))));
                    z.add_child(&self.knopf(bild("knopf", "nein"), 42., false, "Nein. Das gibt lange Gesichter", Wunsch::Tu(Befehl::Ablehnen(x.id))));
                    z.add_child(&self.text(&format!("{rest} h"), 16, false));
                } else {
                    z.add_child(&self.bild(bild("grund", "wort"), 34., "Dein Wort gilt"));
                    z.add_child(&self.text(&format!("{rest} h"), 18, false));
                }
                r.add_child(&z);
                t.add_child(&r);
            }
        }
        if b.art == Art::Taverne {
            if let Some(g) = welt.gehoertes() {
                t.add_child(&self.klatsch(welt, g));
            }
        }
        if b.art == Art::Burg {
            let art = Art::BURG[(b.stufe as usize).min(3)];
            if let Some(site) = welt.bauten.iter().find(|x| x.art.burgteil()) {
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(bild("bau", "burg"), 46., false, art.name(), Wunsch::Wahl(Wahl::Bau(site.id))));
                z.add_child(&self.balken(site.fortschritt, 220., 14., Color::from_rgb(1., 1., 1.)));
                t.add_child(&z);
            } else if welt.burg_naechstes().is_some() {
                t.add_child(&self.titel(&format!("Ausbau: {}", art.name()), 20, false));
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(bild("knopf", "bauen").or_else(|| bild("bau", "burg")), 50., false, &bauzettel(welt, art), Wunsch::Tu(Befehl::Burg)));
                for &(w, n) in art.plan().preis {
                    let mut p = self.posten(w, format!("{}/{n}", welt.bestand(w).min(n as u32)), 32., false);
                    if welt.bestand(w) < n as u32 {
                        p.set_modulate(Color::from_rgb(1.3, 0.55, 0.4));
                    }
                    z.add_child(&p);
                }
                t.add_child(&z);
            }
        }
        // Who lives here, and how they are.
        for h in welt.haushalte.iter().filter(|h| if b.art == Art::Burg { h.haus.is_none() } else { h.haus == Some(id) }) {
            t.add_child(&self.haushalt(welt, h));
        }
        if b.art.plan().haende > 0 {
            t.add_child(&self.haendereihe(welt, id, s.modus));
        }
        // What could lean on this house.
        let an: Vec<Art> = REIHE.into_iter().filter(|a| a.anbau() && welt.erlaubt(*a) && a.plan().an.contains(&b.art)).collect();
        if !an.is_empty() {
            let mut z = self.zeile(6);
            for a in an {
                let hell = s.modus == Modus::Bau(a);
                let mut k = self.knopf(bild("bau", &schluessel(a.name())), 62., hell, &bauzettel(welt, a), Wunsch::Modus(if hell { Modus::Schau } else { Modus::Bau(a) }));
                if !welt.bauten.iter().any(|x| x.art == a) {
                    leuchte(&mut k);
                }
                z.add_child(&k);
            }
            t.add_child(&z);
        }
        if let Some((_, ein, aus)) = b.rezept() {
            let mut z = self.zeile(9);
            for &(w, n) in ein {
                z.add_child(&self.posten(w, n, 36., false));
            }
            z.add_child(&self.text("→", 30, false));
            for &(w, n) in aus {
                z.add_child(&self.posten(w, n, 36., false));
            }
            t.add_child(&z);
        }
        if matches!(b.art, Art::Acker | Art::Weide) {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(ware(if b.art == Art::Acker { Ware::Korn } else { Ware::Wolle }), 32., ""));
            z.add_child(&self.balken(b.wuchs, 200., 15., Color::from_rgb(1.2, 1., 0.5)));
            if b.reif > 0 {
                z.add_child(&self.text(&b.reif.to_string(), 20, false));
            } else if b.art == Art::Acker {
                let (wort, mehr) = match welt.saat_in() {
                    n if b.wuchs < 0.05 && n > 0 => (format!("Saat in {n} {}", if n == 1 { "Tag" } else { "Tagen" }), "Gesät wird im Frühling und im Herbst"),
                    _ if b.wuchs >= 0.05 => (
                        format!("{} in {} {}", (welt.garben(b.ort)) as i32, welt.ernte_in(), if welt.ernte_in() == 1 { "Tag" } else { "Tagen" }),
                        "Die nächste Ernte, wenn der Acker gut gepflegt wird",
                    ),
                    _ => (format!("bis {:.0}", welt.garben(b.ort)), "So viel trägt der Boden hier im Jahr"),
                };
                let mut n = self.text(&wort, 18, false);
                n.set_mouse_filter(MouseFilter::PASS);
                n.set_tooltip_text(mehr);
                z.add_child(&n);
            }
            t.add_child(&z);
        }
        if b.lager.summe() > 0 {
            t.add_child(&self.lagerreihe(&b.lager, 5));
        }
        if b.art.lager() {
            t.add_child(&self.balken(b.lager.summe() as f32 / b.raum() as f32, 300., 13., Color::from_rgb(1.1, 0.95, 0.6)));
        }
        let mut z = self.zeile(6);
        if b.art.plan().haende > 0 && b.art != Art::Wachturm {
            for (x, n, wort) in [(Betrieb::Steht, "steht", "Steht still"), (Betrieb::Bedarf, "genug", "Arbeitet nach Bedarf"), (Betrieb::Immer, "arbeitet", "Arbeitet immer")] {
                z.add_child(&self.knopf(bild("lage", n), 46., b.betrieb == x, wort, Wunsch::Tu(Befehl::Betrieb(id, x))));
            }
        }
        if matches!(b.art, Art::Holzfaeller | Art::Foerster) {
            let an = s.modus == Modus::Revier(id);
            z.add_child(&self.knopf(bild("knopf", "boden"), 46., an, "Arbeitsort versetzen", Wunsch::Modus(if an { Modus::Schau } else { Modus::Revier(id) })));
        }
        if b.art == Art::Schmiede {
            z.add_child(&self.knopf(ware(Ware::Werkzeug), 46., !b.waffen, "Werkzeug schmieden", Wunsch::Tu(Befehl::Waffen(id, false))));
            z.add_child(&self.knopf(ware(Ware::Waffen), 46., b.waffen, "Waffen schmieden", Wunsch::Tu(Befehl::Waffen(id, true))));
        }
        if b.art != Art::Burg {
            z.add_child(&self.knopf(bild("knopf", "abriss"), 46., false, "Abreißen", Wunsch::Tu(Befehl::Abriss(id))));
        }
        t.add_child(&z);
        Some(t)
    }
    fn haushalt(&self, welt: &Welt, h: &regeln::welt::Haushalt) -> Gd<VBoxContainer> {
        let mut s = self.stapel(5);
        let mut z = self.zeile(8);
        z.add_child(&self.titel(&h.name, 21, false));
        z.add_child(&self.balken((h.laune + 1.) / 2., 120., 12., launenfarbe(h.laune)));
        if h.koffer {
            z.add_child(&self.bild(bild("grund", "koffer"), 30., "Packt die Koffer"));
        }
        s.add_child(&z);
        let mut z = self.zeile(4);
        for m in welt.leute.iter().filter(|m| m.haushalt == h.id) {
            z.add_child(&self.knopf(gesicht(m), 42., false, &m.name, Wunsch::Wahl(Wahl::Mensch(m.id))));
        }
        s.add_child(&z);
        s.add_child(&self.gruende(h));
        s
    }
    fn gruende(&self, h: &regeln::welt::Haushalt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(7);
        let mut g = h.gruende.clone();
        g.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (was, wie) in g.into_iter().take(5) {
            let mut p = self.stapel(1);
            p.set_mouse_filter(MouseFilter::PASS);
            p.set_tooltip_text(texte::grund(was));
            p.add_child(&self.bild(bild("grund", &grund(was)), 34., ""));
            p.add_child(&self.balken(wie.abs() * 1.6, 34., 7., if wie > 0. { Color::from_rgb(1., 1., 1.) } else { Color::from_rgb(1.7, 0.45, 0.4) }));
            z.add_child(&p);
        }
        z
    }
    fn menschentafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let m = welt.wer(id)?;
        let mut t = self.stapel(11);
        let mut z = self.zeile(7);
        let arbeit = m.arbeit.and_then(|a| welt.bau(a));
        match (m.rolle, arbeit) {
            (Rolle::Dorf, Some(b)) => {
                z.add_child(&self.bild(baubild(b.art), 30., b.art.name()));
                z.add_child(&self.text(b.art.name(), 17, false));
            }
            (Rolle::Dorf, None) if m.wer == regeln::leute::Wer::Kind => z.add_child(&self.text("Kind", 17, false)),
            (Rolle::Dorf, None) => z.add_child(&self.text("Baut und trägt", 17, false)),
            (Rolle::Haendler(_), _) => z.add_child(&self.text("Händler", 17, false)),
            (Rolle::Raeuber(_), _) => z.add_child(&self.text("Räuber", 17, false)),
            (Rolle::Fremder, _) => z.add_child(&self.text("Nicht von hier", 17, false)),
        }
        if let Some((w, n)) = m.traegt {
            z.add_child(&self.posten(w, n, 28., false));
        }
        if m.krank {
            z.add_child(&self.bild(bild("grund", "krank"), 28., "Krank"));
        }
        t.add_child(&self.kopf(gesicht(m), Some(z.upcast())));
        if let Some(v) = &welt.vorfall {
            if let Some(b) = self.geschichte(welt, v, id) {
                t.add_child(&b);
                return Some(t);
            }
        }
        if let Some(x) = welt.meister_wartet().find(|x| x.mensch == id) {
            let mut r = self.rahmen("sprechblase", 11.);
            let mut s = self.stapel(8);
            s.add_child(&self.satz(texte::meister(x.art), 17, 262.));
            let a = texte::grundlage(welt, x.art);
            let mut z = self.zeile(10);
            z.add_child(&self.knopf(baubild(a), 66., false, &bauzettel(welt, a), Wunsch::Modus(if a.reihe() { Modus::Reihe(a) } else { Modus::Bau(a) })));
            z.add_child(&self.text(a.name(), 20, false));
            s.add_child(&z);
            r.add_child(&s);
            t.add_child(&r);
            return Some(t);
        }
        if let Some(g) = welt.gehoertes().filter(|g| g.mensch == id) {
            t.add_child(&self.klatsch(welt, g));
            return Some(t);
        }
        if let Rolle::Haendler(_) = m.rolle {
            if let Some(h) = welt.haendler.iter().find(|h| m.rolle == Rolle::Haendler(h.id)) {
                t.add_child(&self.satz(texte::haendler(h.gast, welt.tag()), 17, 290.));
            }
            t.add_child(&self.wortknopf("Handeln", 260., Wunsch::Blatt(Some(Blatt::Markt))));
            return Some(t);
        }
        t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
        if let Some(h) = welt.haushalt(m.haushalt) {
            let mut z = self.zeile(8);
            z.add_child(&self.text(&h.name, 18, false));
            z.add_child(&self.balken((h.laune + 1.) / 2., 120., 12., launenfarbe(h.laune)));
            t.add_child(&z);
            t.add_child(&self.gruende(h));
        }
        if m.tauglich() && m.rolle == Rolle::Dorf {
            let mut z = self.zeile(6);
            let an = s.modus == Modus::Versetzen(id);
            z.add_child(&self.knopf(bild("knopf", "leute"), 48., an, "Woanders einsetzen", Wunsch::Modus(if an { Modus::Schau } else { Modus::Versetzen(id) })));
            if m.arbeit.is_some() {
                z.add_child(&self.knopf(bild("lage", "steht"), 48., false, "Freistellen", Wunsch::Tu(Befehl::Umsetzen { mensch: id, bau: None })));
            }
            t.add_child(&z);
        }
        Some(t)
    }
    /// What this one has on their mind, and the answers with what they cost.
    fn geschichte(&self, welt: &Welt, v: &regeln::vorfall::Vorfall, id: u32) -> Option<Gd<PanelContainer>> {
        use regeln::vorfall::{Sache, Stand as S};
        let zweiter = v.zweiter == Some(id);
        let kind = v.was == Sache::Verlaufen && zweiter && v.stand != S::Heim;
        if v.mensch != id && !zweiter || !kind && v.stand != S::Offen && (v.was != Sache::Wette || v.stand != S::Laeuft) {
            return None;
        }
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(8);
        t.add_child(&self.satz(&texte::erzaehlt(welt, v, zweiter), 17, 262.));
        if v.stand == S::Laeuft && !kind {
            // The bet is on: who is ahead?
            for (k, m) in [Some(v.mensch), v.zweiter].into_iter().flatten().enumerate() {
                let mut z = self.zeile(8);
                let m = welt.wer(m)?;
                z.add_child(&self.bild(gesicht(m), 38., &m.name));
                let mut l = self.text(&m.name, 17, false);
                l.set_custom_minimum_size(Vector2::new(120., 0.));
                z.add_child(&l);
                z.add_child(&self.text(&v.punkte[k].to_string(), 24, false));
                if v.wahl == Some(k as u8) {
                    z.add_child(&self.bild(bild("ware", "taler"), 28., "Darauf hast du gesetzt"));
                }
                t.add_child(&z);
            }
            r.add_child(&t);
            return Some(r);
        }
        for (k, wort, preis) in texte::antworten(welt, v, zweiter) {
            let mut z = self.zeile(8);
            let mut b = self.wortknopf(&wort, 186., Wunsch::Tu(Befehl::Entscheide(k)));
            b.set_disabled(!welt.wahl_moeglich(k));
            z.add_child(&b);
            if let Some((w, n)) = preis {
                z.add_child(&self.bild(w.map_or_else(|| bild("ware", "taler"), ware), 30., w.map_or("Taler", |w| w.name())));
                z.add_child(&self.text(&if n > 0 { format!("+{n}") } else { format!("−{}", -n) }, 19, false));
            }
            t.add_child(&z);
        }
        r.add_child(&t);
        Some(r)
    }
    /// What was whispered, and what one can do about it at once.
    fn klatsch(&self, welt: &Welt, g: &regeln::nacht::Geruecht) -> Gd<PanelContainer> {
        use regeln::nacht::{Klatsch as K, Urteil};
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(9);
        let mut z = self.zeile(9);
        if let Some(m) = welt.wer(g.mensch) {
            z.add_child(&self.bild(gesicht(m), 46., &g.name));
        }
        let mut satz = self.satz(&texte::klatsch(welt, &g.was), 17, 235.);
        satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
        z.add_child(&satz);
        t.add_child(&z);
        let mut z = self.zeile(8);
        match &g.was {
            K::Ader(i) => {
                let a = &welt.adern[*i as usize];
                z.add_child(&self.bild(ware(a.was), 40., a.was.name()));
                z.add_child(&self.knopf(bild("knopf", "karte"), 46., false, "Zeig mir das", Wunsch::Hin(a.ort)));
                z.add_child(&self.knopf(bild("knopf", "schuerfer"), 46., a.auftrag, "Schürfer schicken", Wunsch::Tu(Befehl::Schuerfen(*i))));
            }
            K::Markt(_, w, _) => {
                let k = welt.kerben[*w as usize];
                z.add_child(&self.bild(ware(*w), 40., w.name()));
                z.add_child(&self.bild(bild("ware", "taler"), 26., ""));
                z.add_child(&self.text(&format!("+{}", regeln::nacht::DRINGEND), 20, false));
                let neu = if k.is_some() { None } else { Some((welt.ziel(*w) as u16).min(welt.bestand(*w) as u16 / 2)) };
                z.add_child(&self.knopf(bild("knopf", "markt"), 46., k.is_some(), if k.is_some() { "Wird verkauft" } else { "Verkaufen" }, Wunsch::Tu(Befehl::Kerbe(*w, neu))));
            }
            K::Raeuber(ort, n) => {
                z.add_child(&self.bild(bild("gesicht", "raeuber"), 42., "Räuber"));
                z.add_child(&self.text(&format!("{n}"), 21, false));
                z.add_child(&self.knopf(bild("knopf", "karte"), 46., false, "Von dort kommen sie", Wunsch::Hin(*ort)));
                z.add_child(&self.knopf(bild("knopf", "wache"), 46., false, "Wache schicken", Wunsch::Modus(Modus::Wache)));
            }
            K::Dieb => {
                z.add_child(&self.bild(bild("knopf", "dieb"), 46., "Wer ihn anklickt, verjagt ihn"));
                z.add_child(&self.knopf(bild("knopf", "wache"), 46., false, "Wache schicken", Wunsch::Modus(Modus::Wache)));
            }
            K::Zank(a, b, _) => {
                let mut runde = self.knopf(bild("ware", "bier"), 48., false, "Eine Runde für beide", Wunsch::Tu(Befehl::Schlichten(Urteil::Runde)));
                runde.set_disabled(!welt.runde_moeglich());
                z.add_child(&runde);
                for x in [*a, *b] {
                    if let Some(h) = welt.haushalt(x) {
                        z.add_child(&self.wortknopf(&h.name, 0., Wunsch::Tu(Befehl::Schlichten(Urteil::Recht(x)))));
                    }
                }
            }
        }
        t.add_child(&z);
        r.add_child(&t);
        r
    }
    fn adertafel(&self, welt: &Welt, i: usize) -> Gd<VBoxContainer> {
        let a = &welt.adern[i];
        let mut t = self.stapel(12);
        let wie = match a.wissen {
            regeln::gebiet::Wissen::Vielleicht => "vielleicht",
            regeln::gebiet::Wissen::Wahrscheinlich => "wahrscheinlich",
            regeln::gebiet::Wissen::Sicher => "sicher",
        };
        t.add_child(&self.kopf(ware(a.was), Some(self.text(wie, 18, false).upcast())));
        if a.wissen == regeln::gebiet::Wissen::Sicher {
            let mut z = self.zeile(8);
            z.add_child(&self.balken(a.menge as f32 / 200., 200., 15., Color::from_rgb(0.9, 0.9, 1.)));
            z.add_child(&self.text(&a.menge.to_string(), 20, false));
            t.add_child(&z);
        } else {
            t.add_child(&self.knopf(bild("knopf", "schuerfer"), 54., a.auftrag, "Schürfer schicken", Wunsch::Tu(Befehl::Schuerfen(i as u32))));
        }
        t
    }
    fn gebietstafel(&self, welt: &Welt, i: usize) -> Gd<VBoxContainer> {
        let g = &welt.land.gebiete[i];
        let mut t = self.stapel(12);
        t.add_child(&self.kopf(bild("knopf", "karte"), None));
        t.add_child(&self.satz(&g.schatz, 18, 290.));
        if g.lager.is_some() {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(bild("knopf", "wache"), 40., ""));
            z.add_child(&self.text("Räuberlager", 19, false));
            t.add_child(&z);
        } else if !g.eigen {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(bild("ware", "taler"), 34., ""));
            z.add_child(&self.text(&format!("{} / {}", welt.taler, g.preis), 21, false));
            let mut b = self.knopf(bild("knopf", "ja"), 48., false, "Kaufen", Wunsch::Tu(Befehl::Gebiet(i)));
            b.set_disabled(welt.taler < g.preis);
            z.add_child(&b);
            t.add_child(&z);
        }
        t
    }
    fn regal(&self, welt: &Welt) -> Gd<GridContainer> {
        let mut g = self.raster(4, 12);
        for w in Ware::ALLE {
            let mut r = self.rahmen("sprechblase", 9.);
            r.set_tooltip_text(&texte::ware(w));
            let mut s = self.stapel(4);
            let mut z = self.zeile(8);
            self.fuehrt(&mut z, w);
            z.add_child(&self.bild(ware(w), 46., ""));
            let n = welt.bestand(w);
            let mut v = self.stapel(0);
            v.add_child(&self.text(&n.to_string(), 26, false));
            v.add_child(&self.balken(n as f32 / welt.ziel(w).max(1) as f32, 76., 8., Color::from_rgb(1., 1., 1.)));
            z.add_child(&v);
            s.add_child(&z);
            // The notch: what lies above it goes to market.
            let k = welt.kerben[w as usize];
            let mut z = self.zeile(4);
            let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
            z.add_child(&self.knopf(
                bild("knopf", "markt"),
                32.,
                k.is_some(),
                if k.is_some() { "Nicht mehr verkaufen" } else { "Verkaufen, was übrig ist" },
                setze(if k.is_some() { None } else { Some((welt.ziel(w) as u16).max(4)) }),
            ));
            if let Some(k) = k {
                z.add_child(&self.klein("−", setze(Some(k.saturating_sub(5)))));
                let mut l = self.text(&k.to_string(), 18, false);
                l.set_tooltip_text("So viel bleibt hier");
                l.set_mouse_filter(MouseFilter::PASS);
                l.set_custom_minimum_size(Vector2::new(26., 0.));
                l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                z.add_child(&l);
                z.add_child(&self.klein("+", setze(Some(k + 5))));
            }
            s.add_child(&z);
            r.add_child(&s);
            g.add_child(&r);
        }
        g
    }
    fn klein(&self, t: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.wortknopf(t, 32., w);
        b.set_custom_minimum_size(Vector2::new(32., 32.));
        b
    }
    fn markt(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let mut s = self.stapel(14);
        if welt.haendler.is_empty() {
            let rest = (3 + 4 - welt.tag() % 4) % 4;
            s.add_child(&self.text(
                &match rest {
                    0 => "Für heute ist Schluss.".to_string(),
                    1 => "Morgen ist Markttag.".into(),
                    n => format!("Der nächste Markttag: in {n} Tagen"),
                },
                21,
                false,
            ));
            return s;
        }
        for h in &welt.haendler {
            let mut z = self.zeile(10);
            z.add_child(&self.titel(h.gast.name(), 24, false));
            z.add_child(&self.bild(bild("ware", "taler"), 28., "Sein Beutel"));
            z.add_child(&self.text(&h.taler.to_string(), 20, false));
            if !h.da {
                z.add_child(&self.bild(bild("lage", "wartet"), 28., "Noch unterwegs"));
            }
            s.add_child(&z);
            // What he brought keeps its place, sold out or not.
            let mut z = self.zeile(8);
            z.add_child(&self.schild("Kaufen"));
            for &(w, _) in h.gast.bringt() {
                let n = h.wagen[w];
                let mut r = self.rahmen("sprechblase", 8.);
                let mut v = self.stapel(3);
                let p = welt.kaufpreis(h, w);
                v.add_child(&self.angebot(w, n, p, &welt.preisgruende(h, w, true), true));
                let mut k = self.zeile(4);
                k.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
                for menge in [1, 5] {
                    let mut b = self.klein(&format!("+{menge}"), Wunsch::Tu(Befehl::Kaufe { haendler: h.id, ware: w, menge }));
                    b.set_tooltip_text(&format!("{menge} {} für {} Taler", w.name(), welt.gesamtpreis(h, w, menge)));
                    b.set_disabled(!h.da || n < menge || welt.taler < welt.gesamtpreis(h, w, menge));
                    k.add_child(&b);
                }
                v.add_child(&k);
                r.add_child(&v);
                if n == 0 {
                    r.set_modulate(Color::from_rgba(1., 1., 1., 0.5));
                }
                z.add_child(&r);
            }
            s.add_child(&z);
            if welt.leiht(h) || h.gast == regeln::markt::Gast::Kornhaendler && welt.schuld > 0 {
                let mut z = self.zeile(8);
                if welt.leiht(h) {
                    let mut b = self.wortknopf(&format!("{} Korn leihen", regeln::markt::LEIHE.0), 0., Wunsch::Tu(Befehl::Leihen(h.id)));
                    b.set_tooltip_text("Einmal je Winter, wenn das Essen knapp wird");
                    z.add_child(&b);
                    z.add_child(&self.text(&format!("Am Jahrmarkt will er {} zurück.", regeln::markt::LEIHE.1), 18, false));
                } else {
                    z.add_child(&self.posten(Ware::Korn, welt.schuld, 34., false));
                    z.add_child(&self.text("bekommt er noch am Jahrmarkt.", 18, false));
                }
                s.add_child(&z);
            }
            // What he takes off our hands; the notch decides how much stays.
            let mut z = self.zeile(8);
            z.add_child(&self.schild("Verkaufen"));
            for &w in h.gast.will() {
                let (kerbe, zahlt, da) = (welt.kerben[w as usize], welt.erloes(h, w), welt.bestand(w) as u16);
                let mut r = self.rahmen("sprechblase", 8.);
                let mut v = self.stapel(3);
                v.add_child(&self.angebot(w, da, zahlt, &welt.preisgruende(h, w, false), false));
                let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
                let mut k = self.zeile(4);
                k.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
                if let Some(n) = kerbe {
                    k.add_child(&self.klein("−", setze(n.checked_sub(5))));
                    let mut l = self.text(&format!("{n} bleiben"), 16, false);
                    l.set_tooltip_text("Alles darüber wird verkauft");
                    l.set_mouse_filter(MouseFilter::PASS);
                    k.add_child(&l);
                    k.add_child(&self.klein("+", setze(Some(n + 5))));
                } else {
                    let mut b = self.wortknopf("Verkaufen", 0., setze(Some((welt.ziel(w) as u16).min(da / 2))));
                    b.set_custom_minimum_size(Vector2::new(96., 32.));
                    b.add_theme_font_size_override("font_size", 16);
                    b.set_disabled(zahlt == 0 && da == 0);
                    k.add_child(&b);
                }
                v.add_child(&k);
                r.add_child(&v);
                if kerbe.is_some() && da > kerbe.unwrap_or(0) && zahlt > 0 {
                    r.add_theme_stylebox_override("panel", &kasten("knopf_hell", 16.));
                } else if zahlt == 0 {
                    r.set_modulate(Color::from_rgba(1., 1., 1., 0.6));
                }
                z.add_child(&r);
            }
            s.add_child(&z);
        }
        s
    }
    /// The word before a row of tiles.
    fn schild(&self, wort: &str) -> Gd<Label> {
        let mut l = self.text(wort, 18, false);
        l.set_custom_minimum_size(Vector2::new(88., 0.));
        l
    }
    /// How much there is of a good and what one load costs.
    fn angebot(&self, w: Ware, n: u16, preis: i32, gruende: &[(regeln::markt::Preisgrund, i32)], kauf: bool) -> Gd<HBoxContainer> {
        let mut z = self.posten(w, n, 38., false);
        z.set_custom_minimum_size(Vector2::new(136., 0.));
        let mut luft = Control::new_alloc();
        luft.set_h_size_flags(SizeFlags::EXPAND_FILL);
        luft.set_mouse_filter(MouseFilter::IGNORE);
        z.add_child(&luft);
        if preis > 0 {
            // Green is good for us, red is not; the reason stands under the mouse.
            let warum: Vec<_> = gruende.iter().map(|&(g, n)| texte::preisgrund(g, n)).collect();
            let warum = if warum.is_empty() { "Preis je Stück".to_string() } else { warum.join("\n") };
            z.add_child(&self.bild(bild("ware", "taler"), 24., &warum));
            let mut l = self.text(&preis.to_string(), 19, false);
            let summe: i32 = gruende.iter().map(|x| x.1).sum::<i32>() * if kauf { -1 } else { 1 };
            if summe != 0 {
                l.add_theme_color_override("font_color", if summe > 0 { Color::from_rgb(0.13, 0.42, 0.1) } else { Color::from_rgb(0.68, 0.12, 0.07) });
            }
            l.set_tooltip_text(&warum);
            l.set_mouse_filter(MouseFilter::PASS);
            z.add_child(&l);
        } else {
            z.add_child(&self.text("hat genug", 15, false));
        }
        z
    }
    fn karte(&self, welt: &Welt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(18);
        let px = 520.;
        let mut r = self.bild(Some(landkarte(welt)), px, "");
        r.set_mouse_filter(MouseFilter::STOP);
        let zu = move |p: [f32; 2]| Vector2::new((p[0] / 256. + 0.5) * px, (p[1] / 256. + 0.5) * px);
        for (i, g) in welt.land.gebiete.iter().enumerate() {
            let mut b = self.wortknopf(&g.name, 0., Wunsch::Wahl(Wahl::Gebiet(i)));
            b.add_theme_font_size_override("font_size", 16);
            b.set_custom_minimum_size(Vector2::new(0., 30.));
            r.add_child(&b);
            b.set_position(zu(g.mitte) - Vector2::new(g.name.chars().count() as f32 * 4.6 + 12., 15.));
            if !g.eigen {
                b.set_self_modulate(Color::from_rgb(0.75, 0.75, 0.8));
            }
        }
        for a in welt.adern.iter().filter(|a| a.menge > 0) {
            let mut b = self.bild(ware(a.was), 26., a.was.name());
            r.add_child(&b);
            b.set_position(zu(a.ort) - Vector2::new(13., 13.));
            b.set_modulate(Color::from_rgba(1., 1., 1., [0.55, 0.8, 1.][a.wissen as usize]));
        }
        let post = self.post.clone();
        r.signals().gui_input().connect(move |e| {
            if let Ok(e) = e.try_cast::<InputEventMouseButton>() {
                if e.is_pressed() {
                    let p = e.get_position() / px - Vector2::new(0.5, 0.5);
                    post.borrow_mut().push(Wunsch::Hin([p.x * 256., p.y * 256.]));
                }
            }
        });
        z.add_child(&r);
        let mut s = self.stapel(9);
        for (i, g) in welt.land.gebiete.iter().enumerate().filter(|g| !g.1.eigen) {
            let mut r = self.rahmen("sprechblase", 10.);
            let mut v = self.stapel(3);
            let mut k = self.zeile(8);
            let mut n = self.titel(&g.name, 20, false);
            n.set_h_size_flags(SizeFlags::EXPAND_FILL);
            k.add_child(&n);
            if g.lager.is_some() {
                k.add_child(&self.bild(bild("knopf", "wache"), 32., "Räuber sitzen dort. Schick die Wache oder lass es."));
            } else {
                k.add_child(&self.bild(bild("ware", "taler"), 26., ""));
                k.add_child(&self.text(&g.preis.to_string(), 19, false));
                let mut b = self.knopf(bild("knopf", "ja"), 34., false, "Kaufen", Wunsch::Tu(Befehl::Gebiet(i)));
                b.set_disabled(welt.taler < g.preis);
                k.add_child(&b);
            }
            v.add_child(&k);
            v.add_child(&self.satz(&g.schatz, 16, 270.));
            r.add_child(&v);
            s.add_child(&r);
        }
        z.add_child(&s);
        z
    }
    fn leute(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let mut s = self.stapel(14);
        s.set_custom_minimum_size(Vector2::new(848., 0.));
        // Two beside each other: the place, how it goes, and who is there.
        let mut g = self.raster(2, 12);
        for b in welt.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0) {
            let mut r = self.rahmen("sprechblase", 9.);
            r.set_custom_minimum_size(Vector2::new(408., 0.));
            let mut z = self.zeile(10);
            z.add_child(&self.knopf(baubild(b.art), 58., false, "", Wunsch::Wahl(Wahl::Bau(b.id))));
            let mut n = self.stapel(2);
            n.set_custom_minimum_size(Vector2::new(142., 0.));
            n.add_child(&self.titel(b.art.name(), 20, false));
            let lage = welt.lage(b.id);
            let mut k = self.zeile(5);
            if let Some(l) = lagebild(lage) {
                k.add_child(&self.bild(bild("lage", l), 22., ""));
                k.add_child(&self.text(texte::lage(lage), 14, false));
            }
            n.add_child(&k);
            z.add_child(&n);
            z.add_child(&self.haendereihe(welt, b.id, Modus::Schau));
            r.add_child(&z);
            g.add_child(&r);
        }
        s.add_child(&g);
        let gruppe = |titel: &str, wer: Vec<&regeln::leute::Mensch>| {
            let mut v = self.stapel(6);
            v.add_child(&self.titel(&format!("{titel} ({})", wer.len()), 22, false));
            let mut g = self.raster(9, 8);
            for m in wer {
                let mut k = self.stapel(0);
                let mut b = self.knopf(gesicht(m), 56., false, "", Wunsch::Wahl(Wahl::Mensch(m.id)));
                b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                k.add_child(&b);
                let mut n = self.text(&m.name, 14, false);
                n.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                n.set_custom_minimum_size(Vector2::new(84., 0.));
                n.set_clip_text(true);
                k.add_child(&n);
                g.add_child(&k);
            }
            v.add_child(&g);
            v
        };
        let krank: Vec<_> = welt.dorf().filter(|m| m.krank).collect();
        if !krank.is_empty() {
            s.add_child(&gruppe("Krank", krank));
        }
        s.add_child(&gruppe("Bauen und tragen", welt.dorf().filter(|m| m.arbeit.is_none() && !m.krank && m.wer != regeln::leute::Wer::Kind).collect()));
        s.add_child(&gruppe("Kinder", welt.dorf().filter(|m| !m.krank && m.wer == regeln::leute::Wer::Kind).collect()));
        s
    }
    fn menue(&self, s: Stand2) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        v.add_child(&self.wortknopf("Weiter", 320., Wunsch::Blatt(None)));
        let mut z = self.zeile(8);
        for i in 1..=3 {
            z.add_child(&self.wortknopf(&format!("Sichern {i}"), 101., Wunsch::Speichern(i)));
        }
        v.add_child(&z);
        v.add_child(&self.wortknopf("Laden", 320., Wunsch::Blatt(Some(Blatt::Laden))));
        for (n, wert, was) in [("ton", s.ton, Wunsch::Ton as fn(f32) -> Wunsch), ("musik", s.musik, Wunsch::Musik)] {
            let mut z = self.zeile(12);
            z.add_child(&self.bild(bild("knopf", n), 40., if n == "ton" { "Klänge" } else { "Musik" }));
            z.add_child(&self.regler(wert, was));
            v.add_child(&z);
        }
        v.add_child(&self.wortknopf("Vollbild", 320., Wunsch::Vollbild));
        v.add_child(&self.wortknopf(if s.schein { "Lichtschein: an" } else { "Lichtschein: aus" }, 320., Wunsch::Schein));
        v.add_child(&self.wortknopf(if s.vogt { "Wendelin: redet" } else { "Wendelin: nur auf Zuruf" }, 320., Wunsch::Vogt));
        v.add_child(&self.wortknopf(if s.blut { "Blut: an" } else { "Blut: aus" }, 320., Wunsch::Blut));
        v.add_child(&self.wortknopf("Mitwirkende", 320., Wunsch::Blatt(Some(Blatt::Namen))));
        v.add_child(&self.wortknopf("Zum Anfang", 320., Wunsch::Blatt(Some(Blatt::Titel))));
        v
    }
    fn staende(&self) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        for i in [0, 1, 2, 3, crate::VORIGES] {
            if let Some(t) = crate::spielstand_name(i) {
                v.add_child(&self.wortknopf(&t, 560., Wunsch::Laden(i)));
            }
        }
        v
    }
    fn messblatt(&self, t: &str) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        for (i, z) in t.lines().enumerate() {
            v.add_child(&self.text(z, if i == 0 { 30 } else { 19 }, false));
        }
        v.add_child(&self.satz("Der Text liegt schon in der Zwischenablage.", 17, 420.));
        v
    }
    /// Three valleys side by side: a look from above, and what is plenty there or scarce.
    fn taeler(&self, saat: u64) -> Gd<VBoxContainer> {
        let mut v = self.stapel(16);
        let mut z = self.zeile(18);
        for i in 0..3 {
            let welt = Welt::neu(saat + i);
            let tal = &regeln::land::TAELER[i as usize];
            let mut r = self.rahmen("sprechblase", 12.);
            let mut s = self.stapel(10);
            let mut k = self.knopf(Some(landkarte(&welt)), 290., false, "", Wunsch::Neu(saat + i));
            k.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            s.add_child(&k);
            s.add_child(&self.wortknopf(tal.name, 290., Wunsch::Neu(saat + i)));
            let mut g = self.raster(2, 14);
            for (w, n) in texte::talgaben(i as usize) {
                let mut p = self.zeile(8);
                p.add_child(&self.bild(ware(w), 34., w.name()));
                p.add_child(&self.balken(n, 90., 12., Color::from_rgb(1.15, 1., 0.55)));
                g.add_child(&p);
            }
            s.add_child(&g);
            s.add_child(&self.satz(texte::talspruch(i as usize), 17, 290.));
            r.add_child(&s);
            z.add_child(&r);
        }
        v.add_child(&z);
        let mut k = self.wortknopf("Andere Täler zeigen", 300., Wunsch::Wuerfeln);
        k.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        v.add_child(&k);
        v
    }
    /// Who made it, and under which licence.
    fn namen(&self) -> Gd<ScrollContainer> {
        let mut rolle = ScrollContainer::new_alloc();
        rolle.set_custom_minimum_size(Vector2::new(660., 520.));
        rolle.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        let mut v = self.stapel(18);
        v.set_h_size_flags(SizeFlags::EXPAND_FILL);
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
                v.add_child(&self.satz(stueck.trim(), 15, 620.));
            }
        }
        rolle.add_child(&v);
        rolle
    }
    fn titelblatt(&self) -> Gd<VBoxContainer> {
        let mut v = self.stapel(12);
        if (0..=crate::VORIGES).any(crate::gibt_es) {
            v.add_child(&self.wortknopf("Weiterspielen", 380., Wunsch::Weiter));
            v.add_child(&self.wortknopf("Laden", 380., Wunsch::Blatt(Some(Blatt::Laden))));
        }
        v.add_child(&self.wortknopf("Neues Dorf", 380., Wunsch::Blatt(Some(Blatt::Tal))));
        v.add_child(&self.wortknopf("Mitwirkende", 380., Wunsch::Blatt(Some(Blatt::Namen))));
        v.add_child(&self.wortknopf("Leistung messen", 380., Wunsch::Messen));
        v.add_child(&self.wortknopf("Beenden", 380., Wunsch::Ende));
        v
    }
}
fn klatschstempel(welt: &Welt, h: &mut impl std::hash::Hasher) {
    if let Some(v) = &welt.vorfall {
        (v.id, v.stand as u8, v.punkte, (0..3).map(|k| welt.wahl_moeglich(k)).collect::<Vec<_>>()).hash(h);
    }
    welt.meister_wartet().for_each(|x| (x.mensch, x.art as u8).hash(h));
    let Some(g) = welt.gehoertes() else { return };
    (g.mensch, g.tag, welt.runde_moeglich()).hash(h);
    match g.was {
        regeln::nacht::Klatsch::Ader(i) => welt.adern[i as usize].auftrag.hash(h),
        regeln::nacht::Klatsch::Markt(_, w, _) => welt.kerben[w as usize].hash(h),
        _ => {}
    }
}
/// A face for each figure.
pub fn gesicht(m: &regeln::leute::Mensch) -> Option<Gd<Texture2D>> {
    let art = match m.wer {
        regeln::leute::Wer::Mann => "mann",
        regeln::leute::Wer::Frau => "frau",
        regeln::leute::Wer::Kind => "kind",
    };
    match (m.rolle, art) {
        // A thief has a name, a robber only a grudge.
        (Rolle::Raeuber(_), _) => return bild("gesicht", if m.name == "Räuber" { "raeuber" } else { "dieb" }),
        (Rolle::Haendler(_), _) => {
            let n = [("Krämer", "kraemer"), ("Salz", "salz"), ("Tuch", "tuch"), ("Korn", "korn")].into_iter().find(|n| m.name.starts_with(n.0));
            return bild("gesicht", &format!("haendler_{}", n.map_or("kraemer", |n| n.1)));
        }
        (Rolle::Fremder, _) => {
            let n = ["spielmann", "bader", "soldat", "pilger", "gauner"].get((m.gesicht.max(40) as usize - 40) / 7);
            return bild("gesicht", &format!("fremd_{}", n.unwrap_or(&"bote")));
        }
        _ => {}
    }
    let n = if art == "kind" { 6 } else { 8 };
    bild("gesicht", &format!("{art}{}", m.gesicht % n)).or_else(|| bild("knopf", "leute"))
}
/// The valley from above, painted from the rules.
fn landkarte(welt: &Welt) -> Gd<Texture2D> {
    let n = regeln::land::N;
    let mut d = vec![[0u8; 3]; n * n];
    let l = &welt.land;
    for (i, p) in d.iter_mut().enumerate() {
        let o = regeln::Land::ort(i);
        let (y, r) = (l.y(o), l.y([o[0] + 1.5, o[1] + 1.5]));
        let licht = 1. + (y - r) * 0.28;
        let c = if y < 0. {
            [92., 140., 156.]
        } else if l.fels[i] {
            [158., 150., 138.]
        } else if l.belag[i] || l.pfad[i] > 0.4 {
            [205., 172., 120.]
        } else {
            [166., 178., 110.]
        };
        let g = l.gebiet(o);
        let rand = [[1., 0.], [0., 1.]].iter().any(|d| l.gebiet([o[0] + d[0], o[1] + d[1]]) != g);
        let f = if rand {
            0.55
        } else if l.gebiete[g].eigen {
            1.06
        } else {
            0.8
        } * licht.clamp(0.7, 1.3);
        *p = c.map(|x: f32| (x * f).clamp(0., 255.) as u8);
    }
    let mut punkt = |o: Ort, c: [u8; 3], r: i32| {
        for j in -r..=r {
            for i in -r..=r {
                if let Some(f) = regeln::Land::feld([o[0] + i as f32, o[1] + j as f32]).filter(|_| i * i + j * j <= r * r + 1) {
                    d[f] = c;
                }
            }
        }
    };
    for b in l.baeume.iter().filter(|b| b.reif()) {
        punkt(b.ort, if b.form > 2 { [62, 92, 60] } else { [96, 124, 62] }, 1);
    }
    for b in &welt.bauten {
        punkt(b.ort, if b.art == Art::Burg { [120, 60, 44] } else { [172, 82, 54] }, if b.art == Art::Burg { 8 } else { 3 });
    }
    let bytes: PackedByteArray = d.into_iter().flatten().collect();
    let b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGB8, &bytes).unwrap();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
