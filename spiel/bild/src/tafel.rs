//! Everything drawn over the village: shelf, sundial, build bar, panels.
//! Buttons only leave wishes; the game picks them up in the same picture.
use crate::formen::lade;
use crate::rat;
use crate::strecke::Angebot;
use crate::texte;
use crate::wendelin::{self, Spruch};
use crate::zettel::{self, Hinweis, Zettel};
use crate::zug::Zugstand;
use godot::builtin::Side;
use godot::classes::control::{GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::*;
use godot::prelude::*;
use regeln::bauen::{Betrieb, Lage};
use regeln::leute::Rolle;
use regeln::pegel::Fach;
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, REIHE, Stand};
use regeln::{Art, Befehl, Ort, Ware, Welt, strasse::Decke};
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
    /// Corner after corner of a wall.
    Zug,
    Revier(u32),
    Abriss,
    Versetzen(u32),
    Wache,
    /// Only the guards of this tower.
    Posten(u32),
}
/// Something large that asks once before it begins.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Vorsatz {
    Burg,
    Mauer,
    Kirche(regeln::kirche::Wahl),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blatt {
    Regal,
    Karte,
    Markt,
    Leute,
    /// What comes and goes in a day.
    Beutel,
    Menue,
    Laden,
    Namen,
    /// Three valleys to choose from before a new village.
    Tal,
    /// How well this machine draws the village.
    Messung,
    /// Sound, letters and light, before there is a village.
    Einstellungen,
    /// Wendelin's house book.
    Hausbuch,
    Titel,
    /// Nobody lives here any more.
    Ende,
    /// On the first morning of spring: what the last year was like.
    Jahr,
}
impl Blatt {
    /// Sheets that open from the title as well.
    pub fn vorn(self) -> bool {
        matches!(self, Blatt::Laden | Blatt::Namen | Blatt::Tal | Blatt::Messung | Blatt::Einstellungen)
    }
}
#[derive(Clone, Debug)]
pub enum Wunsch {
    Tu(Befehl),
    Modus(Modus),
    BauHier(Art, Ort),
    /// The ring the steward has drawn.
    RingVorschlag,
    ZugZurueck,
    ZugFertig,
    /// Down with all of the wall, or with what is only staked out.
    MauerWeg,
    /// To the hole in the ring, with the line for a new piece in hand.
    Luecke,
    Wahl(Wahl),
    Blatt(Option<Blatt>),
    /// Opens the house book at this page, or turns to it.
    Buch(crate::hausbuchtexte::Seite),
    BuchZurueck,
    Tempo(f32),
    /// Twice as fast until the morning, then as before.
    Nachttempo,
    Hin(Ort),
    /// There as well, but the panel stays.
    Zeig(Ort),
    /// There and close, onto a crowd.
    Nah(Ort),
    Schwenk(Ort),
    Speichern(u32),
    Laden(u32),
    /// A new village; the number tells the valley.
    Neu(u64),
    /// Shuffles the three valleys on offer.
    Wuerfeln,
    Kenner,
    Weiter,
    Ton(f32),
    Musik(f32),
    /// Those who talk, shout and cheer.
    Stimmen(f32),
    /// 0 the full screen, 1 the largest window, 2 and 3 smaller ones.
    Fenster(usize),
    /// What only few need: measuring, and what is still being tried out.
    Fortgeschritten,
    Blut,
    Beben,
    Wischen,
    Schein,
    /// Size of the letters and richness of the picture, three steps each, only ever chosen by hand.
    Schrift(usize),
    Grafik(usize),
    /// Wendelin speaks up by himself, or only when asked.
    Vogt,
    Zeichenfaden,
    /// He reads out the year on the first morning of spring, or keeps it to himself.
    Jahresblatt,
    /// Leads to where most of this good lies, the next click to the next place.
    Wo(Ware),
    /// Back to the castle.
    Burg,
    /// Flies over a known village and counts the pictures.
    Messen,
    /// Opens the folder with its numbers.
    Messdatei,
    Ende,
    Bodenschau,
    /// The older news.
    Nachlese,
    /// Only what the people were up to, or only what became of the village.
    Nachlesen(bool),
    /// The market with this order laid out ready, for a second click.
    Vorschlag(Ware, u16),
    Gruppe(Option<usize>),
    Gelesen,
    /// Asks the steward what to do next.
    Rat,
    /// The nearest free pair of hands comes to this place.
    Einstellen(u32),
    /// The axe, which asks before it falls on what is lived in or full.
    Abriss(u32),
    /// Over to a neighbouring territory with an outpost in the hand.
    Besiedeln(usize),
    /// All guards against the camp in this territory.
    Erobern(usize),
    /// The new name of the place.
    Name(String),
    /// The stretch that glows gets this surface.
    Strasse(Decke),
    /// The street from the castle over the market glows.
    Hauptstrasse,
    /// The stones of the glowing stretch come out again.
    Rueckbau,
    /// Explains what was touched, in few words beside the mouse.
    Sag(String),
}
pub type Post = Rc<RefCell<Vec<Wunsch>>>;

pub fn schluessel(name: &str) -> String {
    name.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss")
}
thread_local! {
    /// Every sign stays in memory, or each opened sheet would read its pictures from the disk again.
    static BILDER: RefCell<std::collections::HashMap<String, Option<Gd<Texture2D>>>> = RefCell::default();
    /// The valley from above, as long as nothing on it has changed.
    static KAESTEN: RefCell<std::collections::HashMap<(String, u32), Gd<StyleBoxTexture>>> = RefCell::default();
    static KARTE_HIER: RefCell<Option<(u64, u64, Gd<Texture2D>)>> = RefCell::default();
}
pub fn vergiss() {
    BILDER.with(|b| b.borrow_mut().clear());
    KARTE_HIER.with(|b| b.borrow_mut().take());
    KAESTEN.with(|b| b.borrow_mut().clear());
}
pub fn bild(ordner: &str, name: &str) -> Option<Gd<Texture2D>> {
    gemerkt(format!("res://tafel/{ordner}/{name}.png"))
}
fn vogtbild(name: &str) -> Option<Gd<Texture2D>> {
    gemerkt(format!("res://bilder/{}.webp", wendelin::bildname(name)))
}
fn gemerkt(pfad: String) -> Option<Gd<Texture2D>> {
    if let Some(da) = BILDER.with_borrow(|b| b.get(&pfad).cloned()) {
        return da;
    }
    // While it is on its way the menu may ask for others.
    let neu = crate::formen::hole(&pfad);
    BILDER.with_borrow_mut(|b| b.insert(pfad, neu.clone()));
    neu
}
/// The tool behind a button of the build bar.
pub fn werkzeug(a: Art) -> Modus {
    match a {
        Art::Mauer => Modus::Zug,
        Art::Weg => Modus::Reihe(a),
        _ => Modus::Bau(a),
    }
}
/// Reads all signs at the start, so that no click has to wait for them.
pub fn vorrat_an_bildern() {
    for name in wendelin::MIENEN {
        landschaft::atem::atme();
        vogtbild(name);
    }
    for ordner in ["ware", "knopf", "bau", "grund", "lage", "gesicht", "rahmen", "rang", "zeit"] {
        for n in ResourceLoader::singleton().list_directory(&format!("res://tafel/{ordner}")).as_slice() {
            if let Some(n) = n.to_string().strip_suffix(".png") {
                landschaft::atem::atme();
                bild(ordner, n);
            }
        }
    }
}
pub fn baubild(a: Art) -> Option<Gd<Texture2D>> {
    bild("bau", &if a.burgteil() { "burg".to_string() } else { schluessel(a.name()) })
}
/// A wall shows the stage it has reached.
fn wehrbild(a: Art, stufe: u8) -> Option<Gd<Texture2D>> {
    if a == Art::Mauer && stufe == 0 { bild("bau", "palisade") } else { baubild(a) }
}
fn ware(w: Ware) -> Option<Gd<Texture2D>> {
    bild("ware", &schluessel(w.name()))
}
pub fn grund(g: regeln::welt::Grund) -> String {
    use regeln::welt::Grund as G;
    match g {
        G::Abgewiesen => "wortbruch".into(),
        G::Schoen => "schoen".into(),
        G::Allein => "groll".into(),
        _ => schluessel(&format!("{g:?}")),
    }
}
/// The church as it looks when this part has just been finished.
pub fn kirchenbild(a: regeln::kirche::Abschnitt) -> &'static str {
    use regeln::kirche::Abschnitt::*;
    match a {
        Grundstein => "kirche_stein",
        Chor => "kirche_chor",
        Langhaus => "kirche_langhaus",
        Turm => "kirche_turm",
        Dach => "kirche_dach",
        Glocken => "kirche_glocken",
    }
}
pub fn lagebild(l: Lage) -> Option<&'static str> {
    Some(match l {
        Lage::Bau => "bau",
        Lage::WartetBau(_) | Lage::Fehlt(_) => "wartet",
        Lage::Arbeitet => "arbeitet",
        Lage::Feierabend => "feierabend",
        Lage::Steht | Lage::Leer => "steht",
        Lage::KeineHand => "keinehand",
        Lage::Voll => "voll",
        Lage::Genug => "genug",
        Lage::KeinBaum => "keinbaum",
        Lage::Roden | Lage::Kaputt => "bau",
        Lage::Winterruhe => "feierabend",
        Lage::Waechst | Lage::Ruht | Lage::Bewohnt => return None,
    })
}
pub fn anliegen(a: Anliegen) -> (&'static str, String) {
    match a {
        Anliegen::Dach => ("grund", "dach".into()),
        Anliegen::Holz => ("ware", "brennholz".into()),
        Anliegen::Essen => ("grund", "hunger".into()),
        Anliegen::Speise(w) => ("ware", schluessel(w.name())),
        Anliegen::Bier => ("ware", "bier".into()),
        Anliegen::Tuch => ("ware", "tuch".into()),
        Anliegen::Werkzeug => ("ware", "werkzeug".into()),
        Anliegen::Wache => ("knopf", "wache".into()),
        Anliegen::Weg => ("grund", "matsch".into()),
        Anliegen::Fest => ("knopf", "fest".into()),
    }
}

const LEHRLING: &str = "Lernt noch. Am Anfang fragt er oft und trifft selten.";
/// Does the open row of houses belong to what the hand holds? Only one thing lights up at a time.
pub fn passt_ins_fach(m: Modus, g: usize) -> bool {
    match m {
        Modus::Bau(a) | Modus::Reihe(a) => GRUPPEN[g].contains(&a),
        Modus::Zug => GRUPPEN[g].contains(&Art::Mauer),
        Modus::Schau => true,
        _ => false,
    }
}
/// What the hand takes up when a row opens: what the steward asks for, else what was built last, else the first. A build button always gives a tool.
pub fn vorwahl(welt: &Welt, g: usize) -> Option<Modus> {
    let hier = |a: &Art| GRUPPEN[g].contains(a) && welt.erlaubt(*a);
    let zuletzt = || welt.bauten.iter().rev().map(|b| b.art).find(hier);
    rat::rat(welt).art.filter(hier).or_else(zuletzt).or_else(|| GRUPPEN[g].iter().copied().find(|a| welt.erlaubt(*a))).map(werkzeug)
}
/// The build bar when it has grown: what belongs together.
/// In the order in which they open, within a kind too: what is new goes to the end, nothing moves.
pub const GRUPPEN: [&[Art]; 8] = [
    &[Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Foerster],
    &[Art::Wohnhaus, Art::Lager, Art::Weg, Art::Karrenschuppen, Art::Keller],
    &[Art::Uferhaus, Art::Fischer, Art::Salzerei],
    &[Art::Bauernhof, Art::Acker, Art::Muehle, Art::Weide, Art::Ochsenstall],
    &[Art::Berghuette, Art::Steinbruch, Art::Stollen],
    &[Art::Handwerkerhaus, Art::Backstube, Art::Schmiede, Art::Braukeller],
    &[Art::Marktplatz, Art::Taverne, Art::Gaestekammer],
    &[Art::Vorposten, Art::Wachturm, Art::Mauer, Art::Tor],
];
/// What a kind is about, not its first house: at this size one little roof looks like the next.
const GRUPPENBILD: [(&str, &str); 8] =
    [("ware", "stamm"), ("bau", "wohnhaus"), ("ware", "fisch"), ("ware", "korn"), ("ware", "stein"), ("ware", "werkzeug"), ("ware", "taler"), ("knopf", "mauer")];
/// What it takes, and whether that is missing.
fn baupreis(welt: &Welt, a: Art) -> Vec<(Ware, u16, bool)> {
    let preis = regeln::ring::kosten(a, welt.neue_stufe()).map_or(a.plan().preis, |k| k.0);
    preis.iter().map(|&(x, n)| (x, n, welt.gezaehlt(x)[0] < n as u32)).collect()
}
/// What a house gives us, as a small sign on its picture.
fn gibt(a: Art) -> Option<(&'static str, &'static str)> {
    Some(match a {
        Art::Holzfaeller => ("ware", "stamm"),
        Art::Saege => ("ware", "bretter"),
        Art::Foerster => ("knopf", "setzling"),
        Art::Wohnhaus => ("knopf", "leute"),
        Art::Lager => ("knopf", "speichern"),
        Art::Karrenschuppen => ("knopf", "karre"),
        Art::Keller => ("lage", "wartet"),
        Art::Gaestekammer => ("gesicht", "haendler_kraemer"),
        Art::Fischer => ("ware", "fisch"),
        Art::Salzerei => ("ware", "salzfisch"),
        Art::Acker => ("ware", "korn"),
        Art::Muehle => ("ware", "mehl"),
        Art::Weide => ("ware", "wolle"),
        Art::Steinbruch => ("ware", "stein"),
        Art::Stollen => ("ware", "eisen"),
        Art::Backstube => ("ware", "brot"),
        Art::Schmiede => ("ware", "werkzeug"),
        Art::Braukeller => ("ware", "bier"),
        Art::Marktplatz => ("ware", "taler"),
        Art::Taverne => ("grund", "dank"),
        Art::Vorposten => ("knopf", "karte"),
        Art::Wachturm => ("knopf", "wache"),
        // The four huts others lean on.
        Art::Forsthuette | Art::Uferhaus | Art::Bauernhof | Art::Berghuette | Art::Handwerkerhaus => ("knopf", "anbau"),
        _ => return None,
    })
}
const GRUPPENNAMEN: [&str; 8] = ["Wald", "Dorf", "Wasser", "Hof", "Berg", "Handwerk", "Markt", "Land und Wehr"];
thread_local! {
    /// How large all letters are, chosen by hand.
    static SCHRIFT: std::cell::Cell<f32> = const { std::cell::Cell::new(1.) };
}
pub const SCHRIFTEN: [f32; 3] = [1., 1.16, 1.32];
pub fn schriftgroesse(stufe: usize) {
    SCHRIFT.set(SCHRIFTEN[stufe.min(2)]);
}
fn gross(px: i32) -> i32 {
    (px as f32 * SCHRIFT.get()).round() as i32
}
/// How long a new trade glows in the menu, in game seconds.
const LEUCHTET: f64 = 60.;
#[path = "antwort.rs"]
pub mod antwort;
#[path = "aushang.rs"]
mod aushang;
#[path = "bogen.rs"]
pub mod bogen;
#[path = "hausbuch.rs"]
mod hausbuch;
#[path = "warum.rs"]
mod warum;
#[path = "wehrtafel.rs"]
mod wehrtafel;
/// Small builders for the pieces of a panel.
#[derive(Clone)]
pub struct Werk {
    pub post: Post,
    schrift: Gd<FontVariation>,
    fett: Gd<FontVariation>,
}
/// So many seconds an idle mouse keeps what lies under it.
const RUHT: f32 = 3.;
const KARTE: f32 = 226.;
const TINTE: Color = Color::from_rgb(0.2, 0.12, 0.07);
const CREME: Color = Color::from_rgb(1., 0.93, 0.78);
const GUT: Color = Color::from_rgb(0.13, 0.42, 0.1);
const SCHLECHT: Color = Color::from_rgb(0.68, 0.12, 0.07);
/// What is marked on the little map, the last on top.
#[derive(Clone, Copy, PartialEq)]
enum Punkt {
    Ziel,
    Feuer,
    Wache,
    Feind,
}
/// Not there yet, not enough of it.
const KNAPP: Color = Color::from_rgb(1.3, 0.55, 0.4);
const WEISS: Color = Color::from_rgb(1., 1., 1.);
/// One line on a slip: a small picture and a word or two, green or red where it is good or bad for us.
struct Zusatz {
    bild: (&'static str, &'static str),
    wort: String,
    gut: Option<bool>,
}
impl Zusatz {
    fn neu(ordner: &'static str, name: &'static str, wort: impl Into<String>) -> Self {
        Self { bild: (ordner, name), wort: wort.into(), gut: None }
    }
    /// What one piece costs and why it costs that today.
    fn preis(preis: i32, gruende: &[(regeln::markt::Preisgrund, i32)], kauf: bool) -> Vec<Self> {
        let mut alle = vec![Self::neu("ware", "taler", if preis > 0 { format!("{preis} je Stück") } else { "Davon hat er genug".into() })];
        alle.extend(gruende.iter().map(|&(g, n)| Self { gut: Some((n > 0) != kauf), ..Self::neu("ware", "taler", texte::preisgrund(g, n)) }));
        alle
    }
}
/// Too little of it: a red number, and a small red sign at the corner of the picture, which keeps its colours.
fn knapp(p: &Gd<HBoxContainer>) {
    rot(p);
    if let Some(b) = p.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
        fehlzeichen(&b, b.get_custom_minimum_size().x);
    }
}
/// The sign for what is missing, on a picture or a button of this size.
fn fehlzeichen(auf: &Gd<Control>, px: f32) {
    let g = (px * 0.46).max(13.).round();
    let mut z = TextureRect::new_alloc();
    if let Some(t) = bild("grund", "fehlt") {
        z.set_texture(&t);
    }
    z.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    z.set_mouse_filter(MouseFilter::IGNORE);
    auf.clone().add_child(&z);
    z.set_size(Vector2::new(g, g));
    z.set_position(Vector2::new((px - g * 0.85).round(), -(g * 0.1).round()));
}
/// Whether it grows or shrinks, at the lower corner of its picture.
fn pfeil(auf: &Gd<Control>, px: f32, richtung: i8) {
    let Some(t) = pfeilname(richtung).and_then(|n| bild("grund", n)) else { return };
    let g = (px * 0.5).max(16.).round();
    let mut z = TextureRect::new_alloc();
    z.set_texture(&t);
    z.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    z.set_mouse_filter(MouseFilter::IGNORE);
    auf.clone().add_child(&z);
    z.set_size(Vector2::new(g, g));
    z.set_position(Vector2::new((px - g * 0.8).round(), (px - g * 0.85).round()));
}
fn pfeilname(richtung: i8) -> Option<&'static str> {
    match richtung {
        1 => Some("steigt"),
        -1 => Some("faellt"),
        _ => None,
    }
}
/// The same in words, for the slip.
fn pfeilwort(welt: &Welt, f: Fach) -> Option<String> {
    match welt.richtung(f) {
        1 => Some("wird mehr".into()),
        -1 => Some(match welt.reicht_tage(f) {
            Some(0) => "reicht keinen Tag mehr".into(),
            Some(1) => "reicht noch 1 Tag".into(),
            Some(n) => format!("reicht noch {n} Tage"),
            None => "wird weniger, reicht aber lange".into(),
        }),
        _ => None,
    }
}
/// The number turns red, dark on parchment and light on wood.
fn rot(p: &Gd<HBoxContainer>) {
    let Some(mut l) = p.get_child(1).and_then(|k| k.try_cast::<Label>().ok()) else { return };
    let holz = l.get_theme_color("font_color").r > 0.6;
    l.add_theme_color_override("font_color", if holz { Color::from_rgb(1., 0.5, 0.36) } else { SCHLECHT });
}
impl Werk {
    fn neu(post: Post) -> Self {
        Self { post, schrift: schrift("SourceSans3", 620.), fett: schrift("Alegreya", 700.) }
    }
    /// Whoever touches a picture or a number learns what it means.
    fn sag(&self, k: &Gd<Control>, was: &str) {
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
    fn luft(&self) -> Gd<Control> {
        let mut l = Control::new_alloc();
        l.set_h_size_flags(SizeFlags::EXPAND_FILL);
        l.set_mouse_filter(MouseFilter::IGNORE);
        l
    }
    /// A number that explains itself.
    fn zahl(&self, t: &str, px: i32, hell: bool, was: &str) -> Gd<Label> {
        let l = self.text(t, px, hell);
        self.sag(&l.clone().upcast(), was);
        l
    }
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
        p.add_theme_stylebox_override("panel", &rahmenkasten(name, luft));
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
        r.set_mouse_filter(MouseFilter::IGNORE);
        if !hinweis.is_empty() {
            self.sag(&r.clone().upcast(), hinweis);
        }
        r
    }
    fn text(&self, t: &str, px: i32, hell: bool) -> Gd<Label> {
        let mut l = Label::new_alloc();
        l.set_text(t);
        l.add_theme_font_override("font", &self.schrift);
        l.add_theme_font_size_override("font_size", gross(px));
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
        l.add_theme_font_override("font", &self.fett);
        l
    }
    /// A word for which there is only so much room: it gets smaller rather than losing its ends.
    fn passend(&self, mut l: Gd<Label>, breit: f32) -> Gd<Label> {
        if let Some(f) = l.get_theme_font("font") {
            let (t, px) = (l.get_text(), l.get_theme_font_size("font_size"));
            let lang = f.get_string_size_ex(&t).font_size(px).done().x;
            if lang > breit {
                l.add_theme_font_size_override("font_size", ((px as f32 * breit / lang) as i32).max(11));
            }
        }
        l
    }
    fn satz(&self, t: &str, px: i32, breit: f32) -> Gd<Label> {
        let mut l = self.text(t, px, false);
        l.set_autowrap_mode(text_server::AutowrapMode::WORD_SMART);
        l.set_custom_minimum_size(Vector2::new(breit * SCHRIFT.get(), 0.));
        l
    }
    /// The same button with a slip of pictures for a hint.
    fn knopf_mit(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, zettel: Zettel, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        b.zettel(hinweis, zettel);
        b
    }
    /// A round portrait: the painted medallion itself is the button.
    fn kopfknopf(&self, m: &regeln::leute::Mensch, px: f32, an: bool, hinweis: &str) -> Gd<Button> {
        self.medaillon(gesicht(m), px, an, hinweis, Wunsch::Wahl(Wahl::Mensch(m.id)))
    }
    fn medaillon(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        b.set_theme_type_variation(if an { "MedaillonAn" } else { "Medaillon" });
        b
    }
    /// Something that does not go right now: the click tells why.
    fn matt(&self, b: &mut Gd<Button>) {
        b.add_theme_stylebox_override("normal", &kasten("knopf_matt", 6.));
        for c in ["icon_normal_color", "icon_hover_color"] {
            b.add_theme_color_override(c, Color::from_rgba(0.75, 0.72, 0.7, 0.8));
        }
    }
    /// A button answers when it goes down, not when it comes up.
    fn knopf(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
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
    fn bauknopf(&self, welt: &Welt, a: Art, px: f32, an: bool, tu: Wunsch) -> Gd<Button> {
        let w = self.clone();
        let preis = baupreis(welt, a);
        let saat = Some(welt.saat_in()).filter(|&n| n > 0 && a == Art::Acker);
        let taler = a.taler();
        let zettel: Zettel = Rc::new(move || {
            let mut s = w.stapel(5);
            s.add_child(&w.titel(a.name(), 21, false));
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
                z.add_child(&w.text("neben", 17, false));
                a.plan().an.iter().for_each(|&x| z.add_child(&w.bild(baubild(x), 38., "")));
                s.add_child(&z);
            }
            if let Some(n) = saat {
                s.add_child(&w.text(&format!("Nächste Saat {}", texte::in_tagen(n)), 17, false));
            }
            s.upcast()
        });
        let zeichen = if a == Art::Mauer { wehrbild(a, welt.neue_stufe()) } else { baubild(a) };
        let b = self.knopf_mit(zeichen, px, an, a.name(), zettel, tu);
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
    fn schalter(&self, t: &str, breit: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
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
    fn zeilenknopf(&self, z: &mut Gd<HBoxContainer>, breit: f32, w: Wunsch) -> Gd<Button> {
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
    fn wortknopf(&self, t: &str, breit: f32, w: Wunsch) -> Gd<Button> {
        let mut b = Button::new_alloc();
        b.set_text(t);
        b.set_custom_minimum_size(Vector2::new(breit, 46. * SCHRIFT.get().sqrt()));
        self.verdrahte(&mut b, "knopf", w);
        b.set_theme_type_variation("Wortknopf");
        b
    }
    fn verdrahte(&self, b: &mut Gd<Button>, rahmen: &str, w: Wunsch) {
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
    fn balken(&self, teil: f32, breit: f32, hoch: f32, farbe: Color) -> Gd<ProgressBar> {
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
    fn messer(&self, teil: f32, breit: f32, hoch: f32, farbe: Color, was: &str) -> Gd<ProgressBar> {
        let b = self.balken(teil, breit, hoch, farbe);
        self.sag(&b.clone().upcast(), was);
        b
    }
    /// A click on a number leads to the thing itself.
    fn fuehrt(&self, z: &mut Gd<HBoxContainer>, w: Ware) {
        self.klickt(z, Wunsch::Wo(w));
    }
    fn klickt(&self, z: &mut Gd<HBoxContainer>, w: Wunsch) {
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
    fn posten(&self, w: Ware, n: impl std::fmt::Display, px: f32, hell: bool) -> Gd<HBoxContainer> {
        let z = self.posten_still(w, n, px, hell);
        self.sag(&z.clone().upcast(), &texte::ware(w));
        z
    }
    fn posten_still(&self, w: Ware, n: impl std::fmt::Display, px: f32, hell: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(3);
        z.set_mouse_filter(MouseFilter::PASS);
        z.hinweis(w.name());
        z.add_child(&self.bild(ware(w), px, ""));
        z.add_child(&self.text(&n.to_string(), (px * 0.62) as i32, hell));
        z
    }
    /// All one may want to know of a good: how much lies where, what is special about it, and whatever else the place has to say.
    fn warenzettel(&self, welt: &Welt, w: Ware, mehr: Vec<Zusatz>) -> Zettel {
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
    fn zusatz(&self, x: &Zusatz) -> Gd<HBoxContainer> {
        let mut z = self.zeile(7);
        z.add_child(&self.bild(bild(x.bild.0, x.bild.1), 26., ""));
        let mut l = self.text(&x.wort, 17, false);
        if let Some(gut) = x.gut {
            l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
        }
        z.add_child(&l);
        z
    }
    /// Metres, goods and days of a wall that is being drawn.
    fn zugzahlen(&self, z: &mut Gd<HBoxContainer>, s: &Zugstand, hell: bool) {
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
        z.add_child(&self.bild(bild("lage", "wartet"), 28., "So viele Tage, bis alles steht. Es wächst Stück für Stück, wie das Holz kommt."));
        z.add_child(&self.text(&format!("{} {}", s.tage, if s.tage == 1 { "Tag" } else { "Tage" }), 19, hell));
        // The line takes a farm its fields: so many are left.
        if let Some(n) = s.felder {
            let mut p = self.zeile(3);
            p.set_mouse_filter(MouseFilter::PASS);
            p.hinweis("So viele Äcker hätte der Hof dann noch. Zwei will er.");
            p.add_child(&self.bild(baubild(Art::Acker), 34., ""));
            p.add_child(&self.text(&n.to_string(), 21, hell));
            knapp(&p);
            z.add_child(&p);
        }
    }
    fn regler(&self, wert: f32, was: fn(f32) -> Wunsch) -> Gd<HSlider> {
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
}
fn gross_anfang(t: &str) -> String {
    let mut z = t.chars();
    z.next().map_or(String::new(), |c| c.to_uppercase().chain(z).collect())
}
/// Hints and calls break their lines themselves.
fn umbrich(t: &str) -> String {
    let mut aus = String::new();
    for (i, z) in t.lines().enumerate() {
        if i > 0 {
            aus.push('\n');
        }
        let mut n = 0;
        for w in z.split(' ') {
            let l = w.chars().count() + 1;
            if n > 0 && n + l > 42 {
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
/// Between a sheet and what hangs around it.
const LUFT: f32 = 8.;
/// All sheets with lists are as wide as this inside, with the scroll bar.
const BLATTBREITE: f32 = 920.;
const ROLLBALKEN: f32 = 22.;
/// Between the slips on a sheet.
const BOGENLUFT: i32 = 12;
/// Before the price on a tile of the market: what goes, or why nothing does. Below, every button keeps its place.
fn halt_oben<T: Inherits<Node>>(o: &mut Gd<HBoxContainer>, was: &Gd<T>) {
    o.add_child(was);
    o.move_child(was, 4);
}
/// Room for a face with its name, and how many of them stand side by side.
fn kopfbreite() -> f32 {
    ((BLATTBREITE - ROLLBALKEN + 6.) / kopfspalten() as f32 - 6.).floor()
}
fn kopfspalten() -> i32 {
    ((BLATTBREITE - ROLLBALKEN + 6.) / (94. * SCHRIFT.get() + 6.)) as i32
}
/// Between the tiles on the market.
const KACHELLUFT: i32 = 8;
/// A tile on the market, when so many stand beside each other. It keeps this width whatever is written on it.
fn kachelbreite(je_reihe: i32) -> f32 {
    ((BLATTBREITE - ROLLBALKEN - (KACHELLUFT * (je_reihe - 1)) as f32) / je_reihe as f32).floor()
}
/// The little map with its buttons at the right, and the build bar below: no sheet covers them.
const ECKKARTE: f32 = 297.;
const LEISTE: f32 = 88.;
/// How tall a sheet may be.
fn blattraum(bild: Vector2, oben: f32) -> f32 {
    bild.y - oben - LEISTE - LUFT
}
/// A list as long as what is on it, or as the room it has.
fn strecke((r, i): &mut (Gd<ScrollContainer>, Gd<Control>), frei: f32, immer: bool) {
    let soll = i.get_combined_minimum_size();
    let soll = Vector2::new(soll.x + if immer || soll.y > frei { ROLLBALKEN } else { 0. }, soll.y.min(frei));
    if r.get_custom_minimum_size() != soll {
        r.set_custom_minimum_size(soll);
    }
}
/// The same inside a sheet: heading and frame want their share.
fn passe(ecke: &mut Gd<Control>, rolle: &mut (Gd<ScrollContainer>, Gd<Control>), frei: f32) {
    let rest = ecke.get_combined_minimum_size().y - rolle.0.get_combined_minimum_size().y;
    strecke(rolle, frei - rest, true);
}
/// A sheet hangs from the common edge, in the middle as long as the little map stays free. Without an edge it floats.
fn lege(ecke: &mut Gd<Control>, bild: Vector2, oben: Option<f32>) {
    let g = ecke.get_combined_minimum_size();
    let x = (bild.x - ECKKARTE - (bild.x + g.x) / 2.).min(0.).max((g.x - bild.x) / 2. + LUFT);
    let mitte = (bild.y - g.y) / 2.;
    // What is taller than the room between the bars moves up; a hair does not count.
    let y = oben.map_or(mitte, |o| if g.y > blattraum(bild, o) + 3. { mitte.min(o) } else { o });
    // The title fills the picture to its edges.
    let y = if g.y >= bild.y { 0. } else { y.max(LUFT) };
    let x = if oben.is_some() { x.round() } else { 0. };
    for (s, v) in [(Side::LEFT, x), (Side::RIGHT, x), (Side::TOP, y.round()), (Side::BOTTOM, y.round())] {
        if ecke.get_offset(s) != v {
            ecke.set_offset(s, v);
        }
    }
}
/// The small sign beside the mouse.
fn schildchen() -> Gd<StyleBoxTexture> {
    let mut k = kasten("schild", 9.);
    k.set_content_margin(Side::LEFT, 16.);
    k.set_content_margin(Side::RIGHT, 16.);
    k
}
/// The same frame for everybody; nobody may change it.
fn rahmenkasten(name: &str, luft: f32) -> Gd<StyleBoxTexture> {
    KAESTEN.with(|k| k.borrow_mut().entry((name.into(), luft.to_bits())).or_insert_with(|| kasten(name, luft)).clone())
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
/// Never stands in the way of the mouse.
fn stumm(k: &Gd<Control>) {
    k.clone().set_mouse_filter(MouseFilter::IGNORE);
    for c in k.get_children().iter_shared() {
        if let Ok(c) = c.try_cast::<Control>() {
            stumm(&c);
        }
    }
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
pub fn stempel(f: impl FnOnce(&mut std::hash::DefaultHasher)) -> u64 {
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
    pub beben: bool,
    pub wischt_nah: bool,
    pub schein: bool,
    pub vogt: bool,
    pub zeichenfaden: bool,
    pub jahr: bool,
    pub kenner: bool,
    pub regen: bool,
    pub saat: u64,
    pub schrift: usize,
    pub grafik: usize,
    pub frage: Option<u32>,
    /// What was asked for and waits for a second click.
    pub will: Option<Vorsatz>,
    pub stimmen: f32,
    /// Fullscreen, or how large the window is, see `Wunsch::Fenster`.
    pub fenster: usize,
    pub fortgeschritten: bool,
    /// The place where another village lies that one more click would write over.
    pub sicher: Option<u32>,
    /// The open page of the house book, and whether there is one before it.
    pub buch: (crate::hausbuchtexte::Seite, bool),
}
/// A layer over the whole picture that catches no mouse.
fn ganzflaeche(eltern: &mut Gd<Control>) -> Gd<Control> {
    let mut k = Control::new_alloc();
    k.set_mouse_filter(MouseFilter::IGNORE);
    eltern.add_child(&k);
    k.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    k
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
/// What the hand holds beside the tool itself.
#[derive(Clone, PartialEq, Hash, Default)]
pub enum Hand {
    #[default]
    Leer,
    /// The price, why not, and what a field would bear.
    Preis(Vec<(u8, u16, bool)>, Option<String>, Option<u16>),
    Kopf(u32),
    /// Somebody chosen and a house under the mouse: the right button sends them there, perhaps in exchange for another.
    Umsetzen(u32, u32, bool),
    /// A road: metres, price, how much faster on foot and on wheels.
    Strasse(u32, Vec<(u8, u16, bool)>, [i32; 2], Option<String>),
    Zug(Zugstand),
    /// The house under the axe, and whether it was asked already.
    Abriss(u32, bool),
}
pub struct Tafel {
    hand: Ecke,
    pub wurzel: Gd<Control>,
    pub werk: Werk,
    rang: Ecke,
    vorrat: Ecke,
    uhr: Ecke,
    /// Time stands still, and nobody should wonder why.
    halt: Ecke,
    leiste: Ecke,
    seite: Ecke,
    mitte: Ecke,
    gewicht: crate::gewicht::Gewicht,
    /// The large sheets that stay, and which of them is looked after next.
    boegen: Vec<bogen::Bogen>,
    bogenort: Gd<Control>,
    reihum: usize,
    pub aushang: aushang::Aushang,
    /// Where the mouse is, also when a recorded hand moves it.
    pub maus: Vector2,
    vogt: Ecke,
    widerruf: Ecke,
    /// A lord wants something of us, and the days are running.
    fehde: Ecke,
    zug: Ecke,
    karte: Ecke,
    kampf: Ecke,
    rahmen: Option<Gd<Panel>>,
    /// The dots of those who fight.
    streiter: Option<Gd<Control>>,
    pub platz: Gd<Control>,
    platz_stempel: u64,
    passend: Passend,
    schleier: Gd<ColorRect>,
    zeiger: Option<Gd<TextureRect>>,
    takt: f32,
    /// The part that had to wait last time: it does not wait twice, or a slow machine never sees it.
    dran: usize,
    pub schwebe: Gd<Control>,
    schwebend: Vec<Gd<TextureRect>>,
    /// Where the guard is needed.
    warnung: Vec<Gd<Panel>>,
    pub vogt_sagt: Option<(Spruch, f32)>,
    /// A click just now: the steward may move even under the mouse.
    geruehrt: bool,
    /// Where the mouse lay last, and for how long it has not stirred.
    ruht: (Vector2, f32),
    /// How much height he takes as he hangs there.
    rede: f32,
    /// The common upper edge of the sheets and the steward, right below the bars at the top.
    oben: f32,
    /// The slip that explains what the mouse rests on: its words, how long it has rested, the slip itself.
    hinweis: (String, f32, Option<Gd<Control>>),
    /// A short word beside the mouse, and how long it stays.
    ruf: Option<(Gd<PanelContainer>, f32)>,
    /// The scrolled inside of the side panel.
    rolle: Option<(Gd<ScrollContainer>, Gd<Control>)>,
    /// The same for the sheet in the middle.
    blattrolle: Option<(Gd<ScrollContainer>, Gd<Control>)>,
    /// The plate with the time a measurement still takes, its words and the seconds on it.
    messuhr: Option<(Gd<Control>, Gd<Label>, i32)>,
    nachzug: Option<Nachzug>,
    /// Of the side panel and the sheet: what lies open, how far it was read, for how many pictures to go back there.
    lesestand: [(u64, i32, u8); 2],
    /// The build bar shows its second row.
    /// For so many pictures nothing has been under a mouse that rests on the side panel.
    verdutzt: u8,
    gruppe_offen: bool,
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
        thema.set_default_font_size(gross(18));
        // One look for all buttons of a kind: laid down once, not once for every button.
        let mut art = |name: &str, k: [Gd<StyleBoxTexture>; 4]| {
            thema.set_type_variation(name, "Button");
            for (n, k) in ["normal", "hover", "pressed", "disabled"].into_iter().zip(k) {
                thema.set_stylebox(n, name, &k);
            }
        };
        let ring = |n: &str| {
            let mut k = StyleBoxTexture::new_gd();
            if let Some(t) = Some(n).filter(|n| !n.is_empty()).and_then(|n| bild("rahmen", n)) {
                k.set_texture(&t);
            }
            k.set_content_margin_all(3.);
            k
        };
        let reihe = ["knopf", "knopf_hell", "knopf_gedrueckt", "knopf_matt"];
        art("Knopf", reihe.map(|r| kasten(r, 6.)));
        art("KnopfAn", ["knopf_an", "knopf_an", "knopf_gedrueckt", "knopf_matt"].map(|r| kasten(r, 6.)));
        art("Medaillon", ["", "ring_hell", "ring_an", ""].map(ring));
        art("MedaillonAn", ["ring_an", "ring_an", "ring_an", ""].map(ring));
        art(
            "Wortknopf",
            reihe.map(|r| {
                let mut k = kasten(r, 6.);
                k.set_content_margin(Side::LEFT, 16.);
                k.set_content_margin(Side::RIGHT, 16.);
                k
            }),
        );
        thema.set_font("font", "Wortknopf", &schrift("SourceSans3", 620.));
        thema.set_font_size("font_size", "Wortknopf", gross(21));
        for c in ["font_color", "font_hover_color", "font_pressed_color", "font_focus_color"] {
            thema.set_color(c, "Wortknopf", CREME);
        }
        // Sliders and scroll bars of wood and brass.
        for (n, r) in [("slider", "balken_leer"), ("grabber_area", "balken_voll"), ("grabber_area_highlight", "balken_voll")] {
            thema.set_stylebox(n, "HSlider", &kasten(r, 7.));
        }
        if let Some(g) = bild("rahmen", "griff").and_then(|t| t.get_image()).and_then(|mut b| {
            b.decompress();
            b.resize(30, 30);
            ImageTexture::create_from_image(&b)
        }) {
            for n in ["grabber", "grabber_highlight", "grabber_disabled"] {
                thema.set_icon(n, "HSlider", &g);
            }
        }
        for (n, r) in [("scroll", "balken_leer"), ("scroll_focus", "balken_leer"), ("grabber", "knopf"), ("grabber_highlight", "knopf_hell"), ("grabber_pressed", "knopf_hell")] {
            let mut k = kasten(r, 7.);
            if r != "balken_leer" {
                for s in [Side::LEFT, Side::RIGHT] {
                    k.set_texture_margin(s, 6.);
                }
            }
            thema.set_stylebox(n, "VScrollBar", &k);
        }
        wurzel.set_theme(&thema);
        let mut schwebe = Control::new_alloc();
        schwebe.set_mouse_filter(MouseFilter::IGNORE);
        wurzel.add_child(&schwebe);
        let mut platz = Control::new_alloc();
        platz.set_mouse_filter(MouseFilter::IGNORE);
        wurzel.add_child(&platz);
        use LayoutPreset as L;
        // Behind an open sheet the world is dimmed, but not the slips and buttons: they still answer.
        // A click on the world closes the sheet and does what it would have done.
        let mut schleier = ColorRect::new_alloc();
        wurzel.add_child(&schleier);
        schleier.set_anchors_and_offsets_preset(L::FULL_RECT);
        // Only a breath: the village goes on behind the sheet and stays bright.
        schleier.set_color(Color::from_rgba(0.16, 0.1, 0.05, 0.14));
        schleier.set_mouse_filter(MouseFilter::IGNORE);
        schleier.set_visible(false);
        let rang = Ecke::neu(&mut wurzel, L::TOP_LEFT, 12., 10.);
        let vorrat = Ecke::neu(&mut wurzel, L::CENTER_TOP, 0., 10.);
        let uhr = Ecke::neu(&mut wurzel, L::TOP_RIGHT, -12., 10.);
        let halt = Ecke::neu(&mut wurzel, L::CENTER_TOP, 0., 84.);
        let leiste = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -10.);
        let seite = Ecke::neu(&mut wurzel, L::BOTTOM_LEFT, 12., -112.);
        // The slips grow upwards from the little map, the steward talks downwards: neither moves the other.
        let vogt = Ecke::neu(&mut wurzel, L::TOP_RIGHT, -12., 146.);
        let widerruf = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -112.);
        let fehde = Ecke::neu(&mut wurzel, L::TOP_LEFT, 12., 146.);
        let zug = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -184.);
        let karte = Ecke::neu(&mut wurzel, L::BOTTOM_RIGHT, -12., -10.);
        let kampf = Ecke::neu(&mut wurzel, L::CENTER_TOP, 0., 84.);
        let bogenort = ganzflaeche(&mut wurzel);
        let mitte = Ecke::neu(&mut wurzel, L::CENTER_TOP, 0., 0.);
        let aushang = aushang::Aushang::neu(&mut wurzel);
        let hand = Ecke::neu(&mut wurzel, L::TOP_LEFT, 0., 0.);
        let mut tafel = Self {
            hand,
            wurzel,
            werk: Werk::neu(post),
            boegen: vec![],
            bogenort,
            reihum: 0,
            rang,
            vorrat,
            uhr,
            halt,
            leiste,
            seite,
            mitte,
            gewicht: Default::default(),
            aushang,
            maus: Vector2::new(-1., -1.),
            vogt,
            widerruf,
            fehde,
            zug,
            karte,
            kampf,
            rahmen: None,
            streiter: None,
            platz,
            platz_stempel: 0,
            passend: Passend::default(),
            schleier,
            zeiger: None,
            takt: 0.,
            dran: 0,
            schwebe,
            schwebend: vec![],
            warnung: vec![],
            vogt_sagt: None,
            geruehrt: true,
            ruht: (Vector2::ZERO, 0.),
            rede: 80.,
            oben: 146.,
            hinweis: Default::default(),
            ruf: None,
            rolle: None,
            blattrolle: None,
            messuhr: None,
            nachzug: None,
            lesestand: [(0, 0, 0); 2],
            gruppe_offen: false,
            verdutzt: 0,
        };
        tafel.boegen_neu();
        tafel
    }
    /// After a click nobody needs the hint any more, until the mouse moves on to something else.
    pub fn hinweis_weg(&mut self) {
        if let Some(mut k) = self.hinweis.2.take() {
            k.queue_free();
        }
        self.hinweis.1 = f32::MIN;
    }
    /// The slip beside whatever the mouse rests on.
    fn hinweisen(&mut self, dt: f32) {
        let sicht = self.wurzel.get_viewport();
        let hier = sicht.as_ref().and_then(|v| v.gui_get_hovered_control());
        // The panel was written anew under a mouse that rests: Godot only notices when it is told, and the slip waits for that.
        if hier.is_none() && self.seite.knoten.is_visible() && self.seite.knoten.get_global_rect().contains_point(self.maus) {
            self.verdutzt += 1;
            if self.verdutzt < 4 {
                sicht.unwrap().call_deferred("update_mouse_cursor_state", &[]);
                return;
            }
        } else {
            self.verdutzt = 0;
        }
        let Some((k, wort)) = hier.and_then(zettel::unter) else {
            self.hinweis_weg();
            self.hinweis.0.clear();
            return;
        };
        if self.hinweis.0 != wort {
            // From one to the next it goes on without a pause.
            let offen = self.hinweis.2.is_some();
            self.hinweis_weg();
            (self.hinweis.0, self.hinweis.1) = (wort, if offen { 1. } else { 0. });
        }
        self.hinweis.1 += dt;
        if self.hinweis.1 < 0.25 || self.hinweis.2.is_some() {
            return;
        }
        let gemalt = zettel::gemalt(&k);
        let gross = gemalt.is_some();
        let innen = gemalt.map_or_else(|| self.werk.text(&self.hinweis.0, 18, false).upcast(), |z| z());
        let mut r = self.werk.rahmen("sprechblase", 10.);
        r.add_child(&innen);
        stumm(&r.clone().upcast());
        self.wurzel.add_child(&r);
        r.reset_size();
        let (g, b, z) = (r.get_combined_minimum_size(), self.wurzel.get_size(), k.get_global_rect());
        let hier = |e: &Ecke| e.knoten.is_ancestor_of(&k).then(|| e.knoten.get_global_rect());
        let mitte = z.center() - g / 2.;
        let p = if let Some(f) = hier(&self.leiste) {
            Vector2::new(mitte.x, f.position.y - g.y - 6.)
        } else if let Some(f) = [&self.rang, &self.vorrat, &self.uhr].into_iter().find_map(hier) {
            Vector2::new(mitte.x, f.end().y + 6.)
        } else if let Some(f) = hier(&self.karte) {
            Vector2::new(f.position.x - g.x - 6., mitte.y)
        } else if let Some(f) = hier(&self.seite) {
            Vector2::new(f.end().x + 6., mitte.y)
        } else if gross && z.end().x + g.x + 24. < b.x {
            // A big slip stands beside its tile: the buttons below belong to it and stay free.
            Vector2::new(z.end().x + 16., z.position.y - 12.)
        } else if gross && z.position.x > g.x + 24. {
            Vector2::new(z.position.x - g.x - 16., z.position.y - 12.)
        } else if z.end().y + g.y + 14. < b.y {
            // On a sheet the number one is changing stands above its buttons.
            Vector2::new(mitte.x, z.end().y + 6.)
        } else {
            Vector2::new(mitte.x, z.position.y - g.y - 6.)
        };
        r.set_position(Vector2::new(p.x.min(b.x - g.x - 8.).max(8.), p.y.min(b.y - g.y - 8.).max(8.)).round());
        self.hinweis.2 = Some(r.upcast());
    }
    /// What was called out over the last sheet has no business on the next.
    pub fn ruf_weg(&mut self) {
        if let Some((mut k, _)) = self.ruf.take() {
            k.queue_free();
        }
    }
    /// Says beside the mouse why something does not go.
    pub fn rufe(&mut self, was: &str, wo: Vector2) {
        self.ruf_weg();
        let w = self.werk.clone();
        let mut r = PanelContainer::new_alloc();
        r.add_theme_stylebox_override("panel", &schildchen());
        r.set_mouse_filter(MouseFilter::IGNORE);
        r.add_child(&w.text(&umbrich(was), 19, true));
        self.wurzel.add_child(&r);
        r.reset_size();
        let (g, k) = (self.wurzel.get_size(), r.get_size());
        // Never over the little map and its buttons.
        let rechts = if wo.y > g.y - 290. { g.x - 330. } else { g.x - 8. };
        r.set_position(Vector2::new((wo.x + 18.).min(rechts - k.x), (wo.y - k.y - 6.).max(8.)));
        self.ruf = Some((r, 1.6 + was.chars().count() as f32 * 0.045));
    }
    /// Whether this spot is on the bar with the houses. Right after a click the buttons are new, and Godot does not know yet that the mouse is on one.
    pub fn auf_leiste(&self, wo: Vector2) -> bool {
        let k = &self.leiste.knoten;
        k.get_child_count() > 0 && k.get_global_rect().contains_point(wo)
    }
    /// Price, reason or face right beside the mouse, as long as the hand is full.
    pub fn halte(&mut self, welt: &Welt, was: &Hand, wo: Vector2) {
        let w = self.werk.clone();
        let st = match was {
            Hand::Leer => 1,
            Hand::Abriss(id, _) => stempel(|h| (was, format!("{:?}", welt.abriss_folgen(*id))).hash(h)) | 2,
            _ => stempel(|h| was.hash(h)) | 2,
        };
        self.hand.setze(st, || {
            // Nothing is made before it is sure to be hung up: a row left behind stays until the end.
            let da = match was {
                Hand::Leer => false,
                Hand::Kopf(id) => welt.wer(*id).is_some(),
                Hand::Umsetzen(id, b, _) => welt.wer(*id).is_some() && welt.bau(*b).is_some(),
                _ => true,
            };
            if !da {
                return None;
            }
            let mut z = w.zeile(10);
            match was {
                Hand::Leer => {}
                Hand::Preis(preis, nein, ernte) => {
                    for &(x, n, fehlt) in preis {
                        let Some(&ware) = Ware::ALLE.get(x as usize) else {
                            // Not a ware: the master's thalers.
                            z.add_child(&w.bild(bild("ware", "taler"), 26., ""));
                            z.add_child(&w.text(&n.to_string(), 18, true));
                            continue;
                        };
                        let p = w.posten_still(ware, n, 26., true);
                        if fehlt {
                            knapp(&p);
                        }
                        z.add_child(&p);
                    }
                    if let Some(n) = nein {
                        z.add_child(&w.text(n, 17, true));
                    }
                    if let Some(n) = ernte {
                        z.add_child(&w.text("→", 19, true));
                        z.add_child(&w.posten_still(Ware::Korn, n, 30., true));
                    }
                }
                Hand::Strasse(m, preis, schnell, nein) => {
                    if *m > 0 {
                        z.add_child(&w.text(&format!("{m} m"), 19, true));
                        for &(x, n, fehlt) in preis {
                            let p = w.posten_still(Ware::ALLE[x as usize], n, 26., true);
                            if fehlt {
                                knapp(&p);
                            }
                            z.add_child(&p);
                        }
                        z.add_child(&w.schneller(*schnell, 24., true));
                    }
                    if let Some(n) = nein {
                        z.add_child(&w.text(n, 17, true));
                    }
                }
                Hand::Abriss(id, gefragt) => {
                    z.add_child(&w.verlust(welt, *id, true));
                    if *gefragt {
                        z.add_child(&w.text("Noch ein Klick", 19, true));
                    }
                }
                Hand::Zug(s) => {
                    w.zugzahlen(&mut z, s, true);
                    if let Some(n) = &s.nein {
                        z.add_child(&w.text(n, 17, true));
                    }
                }
                Hand::Umsetzen(id, b, voll) => {
                    z.add_child(&w.bild(bild("knopf", "rechts"), 34., ""));
                    z.add_child(&w.bild(gesicht(welt.wer(*id)?), 46., ""));
                    z.add_child(&w.text(if *voll { "↔" } else { "→" }, 22, true));
                    z.add_child(&w.bild(baubild(welt.bau(*b)?.art), 46., ""));
                }
                Hand::Kopf(id) => z.add_child(&w.bild(gesicht(welt.wer(*id)?), 50., "")),
            }
            let mut r = PanelContainer::new_alloc();
            r.add_theme_stylebox_override("panel", &schildchen());
            if matches!(was, Hand::Kopf(_)) {
                r.add_theme_stylebox_override("panel", &StyleBoxEmpty::new_gd());
            }
            stumm(&r.clone().upcast());
            stumm(&z.clone().upcast());
            r.add_child(&z);
            Some(r.upcast())
        });
        if *was != Hand::Leer {
            self.hand.knoten.reset_size();
            let (g, k) = (self.wurzel.get_size(), self.hand.knoten.get_size());
            self.hand.knoten.set_position(Vector2::new((wo.x + 24.).min(g.x - k.x - 6.), (wo.y + 24.).min(g.y - k.y - 6.)));
        }
    }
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
                z.add_child(&w.bild(bild("knopf", if s.zu { "ring" } else { "mauer" }), 46., if s.zu { "Rundum zu" } else { "Die Mauer hat noch eine Lücke" }));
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
    /// Whatever takes a moment says so before it begins.
    pub fn moment(&mut self, was: &str, (ordner, name): (&str, &str)) {
        let w = self.werk.clone();
        let mut r = w.rahmen("schild", 20.);
        let mut z = w.zeile(14);
        z.add_child(&w.bild(bild(ordner, name), 44., ""));
        z.add_child(&w.titel(was, 28, true));
        r.add_child(&z);
        self.schleier.set_visible(true);
        self.mitte.stempel = 0;
        leeren(&self.mitte.knoten);
        self.mitte.knoten.add_child(&r);
        self.takt = 9.;
    }
    /// While it is being measured nobody should think that the game hangs: how long it still takes.
    pub fn messzeit(&mut self, rest: Option<f32>) {
        let Some(s) = rest.map(|r| r.ceil() as i32) else {
            if let Some((mut k, ..)) = self.messuhr.take() {
                k.queue_free();
            }
            return;
        };
        let w = self.werk.clone();
        let oben = self.oben + LUFT;
        let (k, l, da) = self.messuhr.get_or_insert_with(|| {
            let mut mitte = CenterContainer::new_alloc();
            mitte.set_mouse_filter(MouseFilter::IGNORE);
            mitte.set_anchors_and_offsets_preset(LayoutPreset::TOP_WIDE);
            let mut r = w.rahmen("schild", 12.);
            let l = w.titel("", 24, true);
            r.add_child(&l);
            mitte.add_child(&r);
            self.wurzel.add_child(&mitte);
            (mitte.upcast(), l, -1)
        });
        if k.get_offset(Side::TOP) != oben {
            k.set_offset(Side::TOP, oben);
        }
        if *da != s {
            *da = s;
            l.set_text(&format!("Es wird gemessen, noch {}:{:02}", s / 60, s % 60));
        }
    }
    /// Messages of a loaded village are old news.
    pub fn vergiss(&mut self, welt: &Welt) {
        self.aushang.vergiss(welt);
    }
    /// Everything is written anew in letters of another size.
    pub fn schrift(&mut self, stufe: usize) {
        schriftgroesse(stufe);
        if let Some(mut t) = self.wurzel.get_theme() {
            t.set_default_font_size(gross(18));
            t.set_font_size("font_size", "Wortknopf", gross(21));
        }
        for e in [
            &mut self.hand,
            &mut self.rang,
            &mut self.vorrat,
            &mut self.uhr,
            &mut self.halt,
            &mut self.leiste,
            &mut self.seite,
            &mut self.mitte,
            &mut self.vogt,
            &mut self.fehde,
            &mut self.widerruf,
            &mut self.zug,
            &mut self.karte,
        ] {
            e.stempel = 0;
        }
        self.aushang.schrift();
        self.boegen_neu();
        self.takt = 0.;
    }
    /// Skips the pause between two looks at the world, after every click.
    pub fn sofort(&mut self) {
        self.takt = 0.;
        self.geruehrt = true;
    }
    fn rolle_anpassen(&mut self) {
        // Neither the side panel nor a sheet grows beyond the picture.
        let bild = self.wurzel.get_size();
        // An open group of the build bar stands on it as a row of cards: what hangs above the bar makes room for them.
        let gross = |e: &Ecke| e.knoten.get_combined_minimum_size();
        let reihe = if self.gruppe_offen { (gross(&self.leiste).y - 86.).max(0.) } else { 0. };
        let zug = if reihe > 0. && self.zug.knoten.get_child_count() > 0 { 72. } else { 0. };
        // The panel at the side only where the window is so narrow that they would meet.
        let eng = (bild.x - gross(&self.leiste).x) / 2. < gross(&self.seite).x + 24.;
        for (e, y) in
            [(&mut self.seite, -112. - if eng { reihe } else { 0. }), (&mut self.widerruf, -112. - reihe - zug), (&mut self.zug, if reihe > 0. { -112. - reihe } else { -184. })]
        {
            if e.knoten.get_offset(Side::BOTTOM) != y {
                e.knoten.set_offset(Side::TOP, y);
                e.knoten.set_offset(Side::BOTTOM, y);
            }
        }
        if self.rang.knoten.is_visible() {
            let unten = |e: &Ecke| e.knoten.get_position().y + e.knoten.get_combined_minimum_size().y;
            self.oben = unten(&self.rang).max(unten(&self.uhr)).max(unten(&self.vorrat)) + LUFT;
        }
        // The stores hang in the middle, but between the two others.
        let breit = |e: &Ecke| e.knoten.get_combined_minimum_size().x;
        let (von, bis) = (12. + breit(&self.rang) + 6., bild.x - 12. - breit(&self.uhr) - 6.);
        let b = breit(&self.vorrat);
        let x = (((bild.x - b) / 2.).min(bis - b).max(von) + (b - bild.x) / 2.).round();
        for s in [Side::LEFT, Side::RIGHT] {
            if self.vorrat.knoten.get_offset(s) != x {
                self.vorrat.knoten.set_offset(s, x);
            }
        }
        let y = self.oben;
        for e in [&mut self.vogt, &mut self.fehde] {
            e.knoten.set_offset(Side::TOP, y);
            e.knoten.set_offset(Side::BOTTOM, y);
        }
        // Larger letters make the plate above taller too.
        if let Some(r) = &mut self.rolle {
            // From the bar at the bottom up to the plate of the village, whatever hangs around the list.
            let schild = self.rang.knoten.get_position().y + self.rang.knoten.get_combined_minimum_size().y + LUFT;
            let rest = self.seite.knoten.get_combined_minimum_size().y - r.0.get_combined_minimum_size().y;
            strecke(r, bild.y - 112. - reihe - schild - rest, false);
        }
        // The sheets that lie ready too, so that they fit the moment they are asked for.
        let frei = blattraum(bild, y);
        for b in &mut self.boegen {
            passe(&mut b.ecke, &mut b.rolle, frei);
            lege(&mut b.ecke, bild, Some(y));
        }
        if let Some(r) = self.blattrolle.as_mut().filter(|r| self.mitte.knoten.is_ancestor_of(&r.0)) {
            passe(&mut self.mitte.knoten, r, frei);
        }
        lege(&mut self.mitte.knoten, bild, Some(y).filter(|_| self.rang.knoten.is_visible()));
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
        self.gruppe_offen = s.gruppe.is_some();
        self.aushang.takt(dt, self.maus, s.blatt.is_some());
        self.ruht = if self.maus.distance_to(self.ruht.0) > 1. { (self.maus, 0.) } else { (self.maus, self.ruht.1 + dt) };
        let liest = self.aushang.liest();
        if let Some(v) = self.vogt_sagt.as_mut().filter(|_| s.blatt.is_none() && !liest) {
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
        self.gewicht.weiter(s.blatt, dt);
        if self.gewicht.faellt() {
            self.gewicht.stelle(&mut self.mitte.knoten);
            for b in &mut self.boegen {
                self.gewicht.stelle(&mut b.ecke);
            }
        }
        self.hinweisen(dt);
        if let Some(z) = &mut self.zeiger {
            // Noon stands above, midnight below with the moon.
            z.set_rotation((welt.stunde() / 24. + 0.5) * std::f32::consts::TAU);
        }
        if s.blatt.is_none() {
            self.boegen_fuellen(welt);
        }
        if let Some(n) = &mut self.nachzug {
            if !n.liste.is_instance_valid() || s.blatt != Some(Blatt::Karte) || n.naechstes >= welt.land.gebiete.len() {
                self.nachzug = None;
            } else {
                n.naechstes += 1;
                self.werk.landzeile(welt, n, n.naechstes - 1);
            }
        }
        if self.takt > 0. {
            return;
        }
        self.takt = 0.2;
        if s.blatt == Some(Blatt::Titel) {
            taeler_malen(s.saat);
        }
        let titel = matches!(s.blatt, Some(Blatt::Titel | Blatt::Tal)) || s.blatt.is_some_and(Blatt::vorn) && s.tempo < 0.;
        for e in [
            &mut self.rang,
            &mut self.vorrat,
            &mut self.uhr,
            &mut self.halt,
            &mut self.leiste,
            &mut self.seite,
            &mut self.vogt,
            &mut self.fehde,
            &mut self.widerruf,
            &mut self.karte,
        ] {
            e.knoten.set_visible(!titel);
        }
        self.aushang.zeigen(!titel, s.blatt.is_some());
        self.schwebe.set_visible(!titel);
        self.schleier.set_visible(s.blatt.is_some() && !titel);
        // What a click opens comes first. When a new day changes everything at once, the rest follows in the next pictures.
        let anfang = crate::profil::faden();
        let fest = if s.blatt.is_some() { 4 } else { 3 };
        let rest = 10 - fest;
        for k in 0..10 {
            // A sheet that is asked for never waits. The others take turns, so that each gets one however busy it is.
            let nr = if k < fest { k } else { fest + (self.dran + k - fest) % rest };
            if k > fest && (crate::profil::faden() - anfang > 1.5 || crate::profil::genug()) {
                self.takt = 0.;
                self.dran = (self.dran + k - fest) % rest;
                break;
            }
            let _p = crate::profil::teil(
                ["Tafel Seite", "Tafel Mitte", "Tafel Leiste", "Tafel Bögen", "Tafel Post", "Tafel Widerruf", "Tafel Vorrat", "Tafel Uhr", "Tafel Rang", "Tafel Eckkarte"][nr],
            );
            match nr {
                0 => {
                    self.seite(welt, s);
                    self.kampfleiste(welt, s);
                    // At once, or a new panel would show cut off for a moment.
                    self.rolle_anpassen();
                }
                1 => self.mitte(welt, s, gemessen),
                2 => self.leiste(welt, s),
                3 => self.boegen(welt, s.blatt, s.blatt.is_none()),
                4 => self.post(welt, s.blatt.is_some()),
                5 => {
                    self.widerruf(welt);
                    self.fehde(welt, s.blatt.is_some());
                }
                6 => self.vorrat(welt, s),
                7 => self.uhr(welt, s),
                8 => self.rang(welt),
                _ => self.eckkarte(welt, s),
            }
        }
        self.rolle_anpassen();
    }
    fn rang(&mut self, welt: &Welt) {
        let koepfe = welt.einwohner();
        let bed = welt.bedingungen();
        let laune = welt.haushalte.iter().map(|h| h.laune).sum::<f32>() / welt.haushalte.len().max(1) as f32;
        let st = stempel(|h| {
            (koepfe, welt.rang as u8, (laune * 12.) as i32, welt.ortsname(), warum::zuzugstempel(welt)).hash(h);
            bed.iter().for_each(|b| ((b.ist / b.soll * 40.) as i32).hash(h));
        });
        let w = self.werk.clone();
        self.rang.setze(st, || {
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(12);
            z.add_child(&w.bild(bild("rang", &schluessel(welt.rang.name())), 78., &format!("{} ist {}.", welt.ortsname(), texte::rangwort(welt.rang))));
            let mut s = w.stapel(5);
            let mut k = w.zeile(8);
            let mut n = w.titel(welt.ortsname(), 25, true);
            n.set_h_size_flags(SizeFlags::EXPAND_FILL);
            k.add_child(&n);
            // Heads are counted once, with what the next rank asks for.
            let ziel = if welt.rang == regeln::wunsch::Rang::Stadt && welt.geschichte.frei == 0 { "Freie Stadt" } else { welt.naechster_rang().map_or("", |r| r.name()) };
            let soll = bed.iter().find(|b| b.was == "leute").map(|b| b.soll);
            let (zahl, wort) = match soll {
                Some(s) => (format!("{koepfe}/{s:.0}"), format!("So viele wohnen hier. Für „{ziel}“ braucht es {s:.0}.")),
                None => (koepfe.to_string(), "So viele wohnen hier".to_string()),
            };
            k.add_child(&w.leutezahl(welt, &zahl, &wort));
            s.add_child(&k);
            let mut k = w.zeile(8);
            k.add_child(&w.bild(bild("grund", if laune > 0. { "dank" } else { "groll" }), 26., ""));
            k.add_child(&w.balken((laune + 1.) / 2., 150., 13., launenfarbe(laune)));
            w.sag(&k.clone().upcast(), "Stimmung im Dorf. Wer satt, warm und trocken ist, brummt weniger.");
            s.add_child(&k);
            if bed.iter().any(|b| b.was != "leute") {
                let mut k = w.zeile(8);
                let mut alle = vec![];
                for b in bed.iter().filter(|b| b.was != "leute") {
                    let (ordner, name, wort) = bedingung(b.was);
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
                    k.add_child(&sp);
                }
                let (ich, titel) = (w.clone(), format!("Für „{ziel}“"));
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
                s.add_child(&k);
            }
            z.add_child(&s);
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    fn vorrat(&mut self, welt: &Welt, s: Stand2) {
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
        // What hands and guards lack shows here before it hurts.
        let stumpf = if welt.geschichte.gemacht[Ware::Werkzeug as usize] > 0 { welt.werkzeugnot() as u16 } else { 0 };
        let turm = welt.bauten.iter().any(|b| b.art == Art::Wachturm && welt.unbewaffnet(b) > 0);
        let not = [(Ware::Werkzeug, stumpf), (Ware::Waffen, if turm { rat::spiesse(welt).max(1) } else { 0 })].map(|(w, n)| (w, n, welt.bestellt[w as usize]));
        // Only what comes due soon is worth a red number.
        let sold = if welt.zahltag_in() <= 2 { welt.sold_fehlt() } else { 0 };
        let st = stempel(|h| {
            zahlen.iter().for_each(|z| z.1.hash(h));
            (sold, welt.zahltag_in(), welt.rang as u8).hash(h);
            zahlen.iter().map(|z| Fach::Ware(z.0)).chain([Fach::Essen]).for_each(|f| (welt.richtung(f), welt.reicht_tage(f)).hash(h));
            (essen, reicht, frost, welt.taler, markt, s.blatt == Some(Blatt::Regal), not, fehlt, welt.tag()).hash(h);
        });
        let w = self.werk.clone();
        self.vorrat.setze(st, || {
            let mut r = w.rahmen("leiste", 9.);
            let mut z = w.zeile(if SCHRIFT.get() > 1. { 9 } else { 14 });
            for ((x, n), (bau, still)) in zahlen.into_iter().zip(fehlt) {
                let mut p = w.posten_still(x, n, 36., true);
                let wo = if x == Ware::Brennholz {
                    {
                        let [lager, haus] = welt.gezaehlt(x);
                        format!("\n{lager} im Lager, {haus} in den Häusern.")
                    }
                } else {
                    String::new()
                };
                let mut not = String::new();
                if bau + still > 0 {
                    knapp(&p);
                    if bau > 0 {
                        not += &format!("\nAm Bau fehlen noch {bau}.");
                    }
                    if still > 0 {
                        not += &if still == 1 { "\nEin Betrieb steht deshalb still.".to_string() } else { format!("\n{still} Betriebe stehen deshalb still.") };
                    }
                }
                if let Some(b) = p.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
                    pfeil(&b, 36., welt.richtung(Fach::Ware(x)));
                }
                let geht = pfeilwort(welt, Fach::Ware(x)).map_or(String::new(), |t| format!("\n{}.", gross_anfang(&t)));
                p.hinweis(&umbrich(&format!("{}{geht}{wo}{not}\nKlick zeigt, wo es liegt.", texte::ware(x))));
                w.fuehrt(&mut p, x);
                if x == Ware::Brennholz && frost {
                    p.set_modulate(KNAPP);
                }
                z.add_child(&p);
            }
            let mut e = w.posten_still(Ware::Brot, essen, 36., true);
            if let Some(b) = e.get_child(0).and_then(|k| k.try_cast::<Control>().ok()) {
                pfeil(&b, 36., welt.richtung(Fach::Essen));
            }
            let geht = pfeilwort(welt, Fach::Essen).map_or(String::new(), |t| format!("\n{}.", gross_anfang(&t)));
            e.hinweis(&format!(
                "Essen im Dorf, davon {} in den Häusern{geht}\n{}",
                Ware::ESSEN.iter().map(|&x| welt.gezaehlt(x)[1]).sum::<u32>(),
                Ware::ESSEN.iter().map(|&x| format!("{} {}", da(x), x.name())).collect::<Vec<_>>().join("\n")
            ));
            if let Some(x) = Ware::ESSEN.into_iter().max_by_key(|&x| welt.bestand(x)) {
                w.fuehrt(&mut e, x);
            }
            if reicht < 2 {
                knapp(&e);
            }
            z.add_child(&e);
            let mut t = w.zeile(3);
            t.add_child(&w.bild(bild("ware", "taler"), 36., ""));
            t.add_child(&w.text(&welt.taler.to_string(), 22, true));
            if welt.rang >= regeln::wunsch::Rang::Marktflecken {
                if sold > 0 {
                    knapp(&t);
                }
                let wann = texte::in_tagen(welt.zahltag_in());
                t.hinweis(&umbrich(&if sold > 0 {
                    format!("Zahltag ist {wann}. Uns fehlen {sold} Taler.\nKlick zeigt, wo das Geld bleibt.")
                } else {
                    "Taler. Klick zeigt, wo sie bleiben.".into()
                }));
                w.klickt(&mut t, Wunsch::Blatt(Some(Blatt::Beutel)));
            } else {
                w.sag(&t.clone().upcast(), "Taler. Mehr davon gibt es am Markttag, wenn wir etwas verkaufen.");
            }
            z.add_child(&t);
            for (x, n, kommt) in not.into_iter().filter(|x| x.1 > 0) {
                let wer = match (x, n) {
                    (Ware::Waffen, 1) => "Eine Wache hat keinen Spieß".to_string(),
                    (Ware::Waffen, _) => format!("{n} Wachen haben keinen Spieß"),
                    (_, 1) => "Ein Betrieb hat stumpfes Werkzeug".into(),
                    _ => format!("{n} Betriebe haben stumpfes Werkzeug"),
                };
                let hilfe = rat::abhilfe(welt, x, n.min(6), 2);
                let (wort, tu) = match (hilfe, welt.bringt_wann(x)) {
                    (_, Some((tag, _))) if kommt > 0 => (format!("{wer}. Bestellt, kommt {}.", texte::in_tagen(tag.saturating_sub(welt.tag()))), Wunsch::Blatt(Some(Blatt::Regal))),
                    (Some(r), _) => (format!("{wer}. Klick: {}", r.text), r.tu),
                    _ => (format!("{wer}. Es ist schon etwas in Arbeit."), Wunsch::Blatt(Some(Blatt::Regal))),
                };
                let mut b = w.knopf(ware(x), 44., false, &wort, tu);
                if kommt == 0 {
                    fehlzeichen(&b.clone().upcast(), 44.);
                    leuchte(&mut b);
                }
                z.add_child(&b);
            }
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
        let st = stempel(|h| (welt.tag(), welt.rang as u8, (s.tempo * 10.) as i32, welt.strenger_winter(), welt.jahrbuch.gelesen.is_some()).hash(h));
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
                let mut r = w.rahmen("schild", 9.);
                let mut z = w.zeile(12);
                z.add_child(&w.bild(bild("knopf", "pause"), 34., ""));
                z.add_child(&w.titel("Die Zeit steht", 23, true));
                z.add_child(&w.knopf(bild("knopf", "tempo1"), 40., false, "Weiter", Wunsch::Tempo(1.)));
                r.add_child(&z);
                r.set_h_size_flags(SizeFlags::SHRINK_CENTER);
                s.add_child(&r);
                s.upcast()
            })
        });
        let zeiger = &mut self.zeiger;
        self.uhr.setze(st, || {
            let mut r = w.rahmen("leiste", 10.);
            let mut z = w.zeile(10);
            let mut blatt = w.bild(
                bild("zeit", "sonnenuhr"),
                92.,
                &format!(
                    "Jahr {}, {}, Tag {}{}",
                    welt.jahr() + 1,
                    texte::JAHRESZEIT[jz],
                    welt.tag() % 4 + 1,
                    if welt.strenger_winter() { "\nStrenger Winter: mehr Brennholz" } else { "" }
                ),
            );
            let mut n = w.bild(bild("zeit", "zeiger"), 92., "");
            blatt.add_child(&n);
            n.set_size(Vector2::new(92., 92.));
            n.set_pivot_offset(Vector2::new(46., 46.));
            *zeiger = Some(n);
            if welt.strenger_winter() {
                // They hang from the dial long before the first one hangs from a roof.
                let mut e = w.bild(bild("zeit", "zapfen"), 40., "");
                blatt.add_child(&e);
                e.set_size(Vector2::new(108., 36.));
                e.set_position(Vector2::new(-8., 80.));
            }
            z.add_child(&blatt);
            let mut sp = w.stapel(6);
            let mut t = w.zeile(5);
            t.add_child(&w.bild(bild("zeit", ["fruehling", "sommer", "herbst", "winter"][jz]), 32., ""));
            t.add_child(&w.titel(texte::JAHRESZEIT[jz], 21, true));
            for k in 0..4 {
                // Four days, the fourth is market day.
                let heute = welt.tag() % 4;
                // Once a year the fourth is more than that.
                let reichstag = k == 3 && jz as u32 == regeln::kirche::REICHSTAG / 4 && welt.rang >= regeln::wunsch::Rang::Reichsstadt;
                let mut p = if reichstag {
                    w.bild(bild("rang", "reichsstadt"), 29., "Reichstag. Und Markttag, damit es sich lohnt")
                } else {
                    w.bild(if k == 3 { bild("knopf", "markt") } else { bild("rahmen", "balken_voll") }, if k == 3 { 25. } else { 12. }, if k == 3 { "Markttag" } else { "" })
                };
                p.set_modulate(if k == heute {
                    Color::from_rgb(1., 1., 1.)
                } else if k < heute {
                    Color::from_rgba(0.5, 0.45, 0.4, 0.8)
                } else {
                    Color::from_rgba(0.75, 0.7, 0.6, 0.5)
                });
                t.add_child(&p);
            }
            if welt.jahrbuch.gelesen.is_some() {
                w.sag(&t.clone().upcast(), "Das alte Jahr");
                w.klickt(&mut t, Wunsch::Blatt(Some(Blatt::Jahr)));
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
        let wein = welt.bestand(Ware::Wein) > 0 && welt.fest <= 0. && !welt.fest_steht_an();
        let wache = welt.bauten.iter().any(|b| b.art == Art::Wachturm && b.fertig());
        let st = stempel(|h| {
            (welt.offen, welt.rang as u8, wein, wache, format!("{:?}{:?}", s.modus, s.gruppe)).hash(h);
            let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
            (welt.bauten.iter().any(|b| b.art == neu), welt.zeit - welt.geschichte.gewerk_seit < LEUCHTET).hash(h);
            // The slips colour what is missing.
            REIHE.iter().filter(|a| welt.erlaubt(**a)).for_each(|a| a.plan().preis.iter().for_each(|&(w, n)| (welt.gezaehlt(w)[0] < n as u32).hash(h)));
            welt.saat_in().hash(h);
        });
        let w = self.werk.clone();
        self.leiste.setze(st, || {
            let px = 64.;
            // Room for everything that is still to come, so that no button ever moves.
            let platz = |n: usize| Vector2::new(n as f32 * (px + 5.) - 5. + 18., 0.);
            let mut oben: Option<Gd<MarginContainer>> = None;
            let mut z = w.zeile(5);
            let da: Vec<Art> = REIHE.into_iter().filter(|&a| welt.erlaubt(a)).collect();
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
            for (i, g) in GRUPPEN.iter().enumerate() {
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
                if meine.len() == 1 {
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
                    let (viele, ganz) = (meine.len() as f32, platz(GRUPPEN.len()).x + 8. + platz(3).x);
                    let breit = (122. * SCHRIFT.get()).min((ganz - 28.) / viele - luft as f32);
                    let mut r = w.rahmen("leiste", 14.);
                    let mut z = w.zeile(luft);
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
                        for (x, n, fehlt) in baupreis(welt, a) {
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
                        z.add_child(&s);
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
                "Klick zum Abreißen aufs Haus. Wir retten, was heil bleibt.",
                Wunsch::Modus(if s.modus == Modus::Abriss { Modus::Schau } else { Modus::Abriss }),
            ));
            if wache {
                werkzeug.add_child(&w.knopf(
                    bild("knopf", "wache"),
                    px,
                    s.modus == Modus::Wache,
                    "Alle Wachen dorthin: klick auf die Stelle",
                    Wunsch::Modus(if s.modus == Modus::Wache { Modus::Schau } else { Modus::Wache }),
                ));
            }
            if wein {
                werkzeug.add_child(&w.knopf(bild("knopf", "fest"), px, false, "Ein Fass Wein für alle", Wunsch::Tu(Befehl::Fest)));
            }
            let mut unten = w.zeile(8);
            for (inhalt, n) in [(z, GRUPPEN.len()), (werkzeug, 3)] {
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
    }
    fn seite(&mut self, welt: &Welt, s: Stand2) {
        let w = self.werk.clone();
        let st = match s.wahl {
            Wahl::Bau(id) => stempel(|h| {
                let Some(b) = welt.bau(id) else { return };
                (1, id, b.lager.0, b.betrieb as u8, b.waffen, b.abriss, (b.fortschritt * 40.) as i32, format!("{:?}{:?}", welt.lage(id), s.modus)).hash(h);
                (
                    b.wehr.as_ref().map(|x| ((x.schaden * 20.) as i32, x.bruch)),
                    b.wehr.as_ref().and(welt.ausbau()).map(|a| (a.0, a.1.paare().map(|(w, n)| (n, welt.gezaehlt(w)[0].min(n as u32))).collect::<Vec<_>>())),
                    b.wehr.is_some().then(|| (welt.ring.zu, welt.wehrfortschritt())),
                )
                    .hash(h);
                (s.frage == Some(id), welt.wird_abgerissen(id), s.will).hash(h);
                if b.art == Art::Burg {
                    welt.fehlt_zum_haus().map(|a| a as u8).hash(h);
                    welt.bedingungen().iter().for_each(|x| ((x.ist / x.soll * 40.) as i32).hash(h));
                    let preis = Art::BURG[(b.stufe as usize).min(3)].plan().preis;
                    preis.iter().for_each(|&(w, n)| welt.gezaehlt(w)[0].min(n as u32).hash(h));
                }
                if b.wehr.is_some() {
                    welt.ausbau_haltbar().hash(h);
                }
                welt.bauten.iter().filter(|x| x.art.burgteil()).for_each(|x| ((x.fortschritt * 40.) as i32, x.unberuehrt()).hash(h));
                if let Some(k) = &b.kirche {
                    let angebot = welt.kirchenangebot();
                    let teuer = angebot.iter().map(|a| a.1).max().unwrap_or(0);
                    (b.stufe, k.bezahlt, k.kasten, k.kamen, k.opfer, k.wer, b.verbaut.0, angebot.len(), welt.taler.min(teuer)).hash(h);
                }
                welt.bauten.iter().filter(|x| x.art.vorhaben()).for_each(|x| (x.id, (x.fortschritt * 40.) as i32).hash(h));
                (welt.vorhaben().len(), welt.rang as u8, welt.meister_angebot(), welt.baumeister.da.as_ref().map(|g| (g.wer, g.bau, g.phase as u8))).hash(h);
                b.art
                    .eq(&Art::Weide)
                    .then(|| {
                        (
                            welt.vieh.bulle.as_ref().map(|x| (x.weide, x.lage == regeln::bulle::Lage::Los, (x.unruhe * 24.) as i32)),
                            welt.vieh.kaelber.len(),
                            welt.vieh.verdient,
                            welt.haende(id),
                        )
                    })
                    .hash(h);
                b.art.eq(&Art::Gaestehaus).then(|| (welt.herberge.naechte, welt.herberge.zimmer.iter().map(|z| (z.mensch, z.satt)).collect::<Vec<_>>())).hash(h);
                (welt.tag(), welt.zuerst == Some(id), b.reif, (b.wuchs * 20.) as i32, (b.geschirr * 10.) as i32, warum::haltstempel(welt, b)).hash(h);
                welt.leute.iter().filter(|m| m.arbeit == Some(id)).for_each(|m| (m.id, m.fest).hash(h));
                welt.bitten.iter().for_each(|b| (b.id, b.stand as u8).hash(h));
                klatschstempel(welt, h);
                welt.haushalte.iter().for_each(|x| (x.haus, (x.laune * 10.) as i32, x.gruende.len(), x.trauer > 0.1, x.koffer, x.kind.is_some()).hash(h));
                (b.lehre, welt.bestohlen(id).map(|x| (x.ware as u8, x.menge)), welt.unbewaffnet(b), welt.bestellt, welt.taler, welt.stunde() as i32).hash(h);
                (
                    welt.leute.iter().filter(|m| m.arbeit == Some(id) && m.posten.is_some()).count(),
                    welt.offen,
                    b.preis().paare().map(|(w, _)| welt.gezaehlt(w)[0] == 0).collect::<Vec<_>>(),
                )
                    .hash(h);
                if let Lage::Fehlt(w) | Lage::WartetBau(w) = welt.lage(id) {
                    rat::abhilfe(welt, w, 4, 2).map(|r| r.text).hash(h);
                }
            }),
            Wahl::Mensch(id) => stempel(|h| {
                let Some(m) = welt.wer(id) else { return };
                klatschstempel(welt, h);
                wehrtafel::raeuberstempel(welt, m, h);
                welt.baumeister.da.as_ref().filter(|g| g.mensch == id).map(|g| (g.bau, g.phase as u8)).hash(h);
                (2, id, (m.arbeit, welt.traegt_kind(m), welt.liegt_im_sterben(m)), m.krank, m.traegt, m.fest, format!("{:?}{:?}", m.haltung, s.modus)).hash(h);
                welt.haushalt(m.haushalt).map(|x| ((x.laune * 10.) as i32, x.gruende.len(), x.haus, x.trauer > 0.1, x.koffer)).hash(h);
                (m.posten.is_some(), welt.tag(), m.arbeit.and_then(|a| welt.bau(a)).map(|b| (b.lehre, b.lager[Ware::Waffen]))).hash(h);
            }),
            Wahl::Ader(i) => stempel(|h| (3, i, welt.adern[i].auftrag, welt.adern[i].wissen as u8, welt.adern[i].menge / 10).hash(h)),
            Wahl::Gebiet(i) => stempel(|h| (4, i, landstempel(welt)).hash(h)),
            _ => 1,
        };
        let (rolle, gelesen, wen) = (&mut self.rolle, &mut self.lesestand[0], format!("{:?}", s.wahl));
        if self.seite.stempel != st {
            *rolle = None;
        }
        self.seite.setze(st, || {
            let (name, innen): (String, Gd<Control>) = match s.wahl {
                Wahl::Bau(id) => (texte::bauname(welt.bau(id)?).into(), w.bautafel(welt, id, s)?.upcast()),
                Wahl::Mensch(id) => (welt.wer(id)?.name.clone(), w.menschentafel(welt, id, s)?.upcast()),
                Wahl::Ader(i) => (welt.adern[i].was.name().into(), w.adertafel(welt, i).upcast()),
                Wahl::Gebiet(i) => (welt.land.gebiete[i].name.clone(), w.gebietstafel(welt, i).upcast()),
                _ => return None,
            };
            let (kopf, _) = w.kopfbrett(&name, false, Some(Wunsch::Wahl(Wahl::Nichts)));
            w.buch_im_kopf(welt, &kopf, s.wahl);
            let mut l = ScrollContainer::new_alloc();
            l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
            let mut innen = innen;
            innen.set_h_size_flags(SizeFlags::EXPAND_FILL);
            l.add_child(&innen);
            *rolle = Some((l.clone(), innen));
            merke(gelesen, stempel(|h| wen.hash(h)));
            Some(w.mit_kopf(&kopf, &l.upcast(), 22., 360. + 90. * (SCHRIFT.get() - 1.)).upcast())
        });
    }
    fn post(&mut self, welt: &Welt, blatt: bool) {
        self.vogt_sagt.take_if(|v| v.1 <= 0.);
        let mut faden = rat::rat(welt);
        let spruch = self.vogt_sagt.as_ref().filter(|_| !blatt && !self.aushang.liest()).map(|v| &v.0);
        // Keep the new trade beside his words until the first site appears.
        if let Some(Spruch::Neu(a)) = spruch
            && !faden.eilt
            && welt.bauten.iter().all(|b| b.art != *a)
        {
            faden = rat::neubau(*a, false);
        }
        // He introduces himself in the morning, not after supper.
        if faden.art == Some(Art::Forsthuette) && welt.stunde() > 10. {
            faden.text = faden.text.replace("Guten Morgen, Herrschaft! Ich bin Wendelin, der Vogt.", "Da ist sie ja wieder, die Herrschaft!");
        }
        let sagt = spruch.map(|s| match s {
            Spruch::Rat | Spruch::Neu(_) => faden.text.as_str(),
            Spruch::Baustelle(_, t) | Spruch::Abriss(t) => t.as_str(),
            Spruch::Freude(t) => *t,
        });
        let miene = wendelin::miene(spruch, &faden, welt.nacht(), welt.jahreszeit() == 3);
        let w = self.werk.clone();
        // Nothing slips away under the mouse, unless the click itself asked for it. A mouse left lying there does not silence him.
        // Beside an open sheet there is no room for the price.
        let kosten = if let (false, Wunsch::Tu(Befehl::Bestelle(x, n))) = (blatt, &faden.tu) {
            {
                let n = bogen::reicht(welt, *x, *n).max(1);
                Some((*x, n, welt.bestellpreis(*x) * n as i32, welt.taler))
            }
        } else {
            None
        };
        if std::mem::take(&mut self.geruehrt) || self.ruht.1 > RUHT || !self.vogt.knoten.get_global_rect().contains_point(self.maus) {
            self.rede = sagt.map_or(80., |t| 110. + 31. * (umbrich(t).lines().count() as f32 * 1.35).ceil());
            let st = stempel(|h| (sagt, miene, &faden.text, &faden.warum, &faden.was, faden.eilt, kosten).hash(h));
            // Beside other words the next step would pass for the answer to them.
            let mit = sagt.is_none_or(|t| t == faden.text);
            self.vogt.setze(st | 1, || Some(w.vogt(miene, sagt, Some(&faden).filter(|_| mit), kosten).upcast()));
        }
        let g = self.wurzel.get_size();
        self.aushang.richte(&w, welt, self.maus, g.y - self.oben - 254. - self.rede);
    }
    /// A house that is about to go: for a while one hand brings it all back.
    fn widerruf(&mut self, welt: &Welt) {
        let w = self.werk.clone();
        let weg = welt.widerruf().filter(|x| welt.bau(x.0).is_some());
        let st = stempel(|h| weg.map(|x| (x.0, (x.1 * 60.) as i32)).hash(h));
        self.widerruf.setze(st | 1, || {
            let (id, rest) = weg?;
            let b = welt.bau(id)?;
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(12);
            z.add_child(&w.bild(baubild(b.art), 52., b.art.name()));
            let mut s = w.stapel(6);
            s.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
            s.add_child(&w.verlust(welt, id, true));
            s.add_child(&w.balken(rest, 220., 12., WEISS));
            z.add_child(&s);
            z.add_child(&w.knopf(bild("knopf", "zurueck"), 52., false, "Halt! Es bleibt stehen", Wunsch::Abriss(id)));
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    /// Whose arms, how many days, and the three answers with their price.
    fn fehde(&mut self, welt: &Welt, blatt: bool) {
        use regeln::fehde::{Antwort as A, LOESEGELD, Stand};
        let w = self.werk.clone();
        let f = welt.fehde().filter(|f| !blatt && (f.pfahl || f.stand != Stand::Brief));
        let st = stempel(|h| {
            let Some(f) = f else { return };
            (f.herr as u8, f.stand as u8, f.antwort.map(|a| a as u8), welt.tag(), welt.suehne(), f.gewonnen).hash(h);
            [A::Suehne, A::Hilfe, A::Standhalten].map(|a| welt.fehde_geht(a)).hash(h);
            (f.stand == Stand::Lager).then(|| (welt.stunde() as i32, welt.banden.iter().find(|b| b.id == f.bande).map(|b| b.koepfe))).hash(h);
        });
        self.fehde.setze(st | 1, || {
            let f = f?;
            let mut r = w.rahmen(if f.stand == Stand::Lager { "schild_rot" } else { "schild" }, 12.);
            let mut t = w.stapel(9);
            let mut z = w.zeile(10);
            let hin = if matches!(f.stand, Stand::Lager | Stand::Sturm) {
                f.feld
            } else if f.stand == Stand::Friede {
                welt.festplatz()
            } else {
                welt.pfahlplatz().0
            };
            z.add_child(&w.knopf(bild("grund", WAPPEN[f.herr as usize]), 62., false, f.herr.name(), Wunsch::Nah(hin)));
            let mut s = w.stapel(3);
            s.add_child(&w.titel(f.herr.name(), 22, true));
            let mut k = w.zeile(7);
            match f.stand {
                Stand::Brief => {
                    let n = f.bis.saturating_sub(welt.tag());
                    let wort = if n == 0 { "Heute kommen seine Leute" } else { "So lange noch, dann stehen seine Leute vor dem Tor" };
                    k.add_child(&w.bild(bild("lage", "wartet"), 28., wort));
                    k.add_child(&w.zahl(&if n == 0 { "heute".into() } else { texte::in_tagen(n) }, 19, true, wort));
                }
                Stand::Lager => {
                    let n = welt.banden.iter().find(|b| b.id == f.bande).map_or(0, |b| b.koepfe);
                    k.add_child(&w.bild(bild("gesicht", "fremd_soldat"), 30., "So viele lagern auf der Wiese"));
                    k.add_child(&w.zahl(&n.to_string(), 20, true, "So viele lagern auf der Wiese"));
                    let bis = (regeln::fehde::STURM as f32 - welt.stunde()).ceil().max(0.);
                    k.add_child(&w.bild(bild("lage", "wartet"), 28., "Wenn es dunkel ist, kommen sie"));
                    k.add_child(&w.zahl(&format!("{bis:.0} h"), 19, true, "Wenn es dunkel ist, kommen sie"));
                }
                Stand::Truhe => {
                    k.add_child(&w.bild(bild("ware", "taler"), 28., "Die Truhe steht vor der Burg und wird geholt"));
                    k.add_child(&w.bild(bild("knopf", "ja"), 24., "Die Truhe steht vor der Burg und wird geholt"));
                }
                Stand::Pfand => {
                    k.add_child(&w.bild(bild("ware", "taler"), 28., "Lösegeld für seinen Hauptmann. Bis dahin fegt er den Hof."));
                    k.add_child(&w.zahl(&format!("+{LOESEGELD}"), 20, true, "Lösegeld für seinen Hauptmann. Bis dahin fegt er den Hof."));
                }
                Stand::Friede => {
                    k.add_child(&w.bild(bild("knopf", "fest"), 32., "Friede. Heute sitzen alle an einem Tisch."));
                }
                Stand::Sturm => {
                    k.add_child(&w.bild(bild("knopf", "wache"), 30., "Sie kommen!"));
                }
                Stand::Besiegt => {
                    k.add_child(&w.bild(bild("grund", "wortbruch"), 30., "Sein Banner steht vor unserer Burg. Zum Glück will er bald wieder heim."));
                }
            }
            s.add_child(&k);
            z.add_child(&s);
            t.add_child(&z);
            if matches!(f.stand, Stand::Brief | Stand::Lager) {
                if f.stand == Stand::Brief {
                    let mut l = w.satz(texte::fehdebrief(f), 17, 262.);
                    l.add_theme_color_override("font_color", Color::from_rgb(1., 0.95, 0.82));
                    t.add_child(&l);
                }
                let mut z = w.zeile(10);
                let freund = welt.fehdefreund().or(f.freund);
                let n = welt.suehne();
                let hilfe = match freund {
                    Some(h) if f.freund.is_some() || welt.fehde_geht(A::Hilfe) => {
                        format!("{} um Leute bitten. Fünf kommen zu Fuß, helfen und haben Hunger. Den Gefallen ist man dann los.", h.name())
                    }
                    Some(_) => "Dafür ist es zu spät. Die brauchen einen Tag her.".into(),
                    None => "Leute schickt nur, wer uns mag. Zurzeit mag uns keiner genug.".into(),
                };
                for (a, b, zahl, wort) in [
                    (
                        A::Suehne,
                        bild("ware", "taler"),
                        format!("−{n}"),
                        if welt.taler >= n { "Sühne zahlen. Dann ist es vergessen, und es gibt ein Fest." } else { "Sühne zahlen. So viel ist nicht im Beutel." }.to_string(),
                    ),
                    (A::Hilfe, freund.map_or(bild("knopf", "leute"), |h| bild("grund", WAPPEN[h as usize])), format!("+{}", regeln::fehde::HELFER), hilfe),
                    (A::Standhalten, bild("knopf", "wache"), String::new(), "Standhalten. Dann zählen Spieße, Türme und Mauern.".into()),
                ] {
                    if f.stand == Stand::Lager && a != A::Suehne {
                        continue;
                    }
                    let mut s: Gd<godot::classes::BoxContainer> = if f.stand == Stand::Lager { w.zeile(9).upcast() } else { w.stapel(2).upcast() };
                    let mut k = w.knopf(b, 62., false, &wort, Wunsch::Tu(Befehl::Fehde(a)));
                    if f.antwort == Some(a) || a == A::Hilfe && f.freund.is_some() {
                        w.bestellt(&mut k);
                    } else {
                        k.set_disabled(!welt.fehde_geht(a));
                    }
                    s.add_child(&k);
                    let mut l = w.zahl(&zahl, 18, true, &wort);
                    l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                    if a == A::Suehne && welt.taler < n {
                        l.add_theme_color_override("font_color", KNAPP);
                    }
                    s.add_child(&l);
                    if let (A::Hilfe, Some(h)) = (a, freund.filter(|_| f.freund.is_none())) {
                        s.add_child(&w.ansehen(1, true, &format!("Kostet Ansehen: {} hat dann einen gut", h.name())));
                    }
                    z.add_child(&s);
                }
                t.add_child(&z);
            }
            r.add_child(&t);
            Some(r.upcast())
        });
    }
    /// The valley in the corner with what one looks at, and the buttons for overviews.
    fn eckkarte(&mut self, welt: &Welt, s: Stand2) {
        let liest = self.aushang.liest();
        let st = stempel(|h| {
            (liest, kartenstand(), welt.bauten.len(), welt.stunde() as i32 / 3, s.bodenschau, format!("{:?}", s.blatt), welt.land.gebiete.iter().filter(|g| g.eigen).count())
                .hash(h)
        });
        let w = self.werk.clone();
        let (rahmen, streiter) = (&mut self.rahmen, &mut self.streiter);
        self.karte.setze(st, || {
            let mut z = w.zeile(5);
            let mut sp = w.stapel(1);
            sp.set_v_size_flags(SizeFlags::SHRINK_END);
            sp.add_child(&w.knopf(bild("knopf", "nachlese"), 38., liest, "Was war los?", Wunsch::Nachlese));
            sp.add_child(&w.knopf(bild("bau", "burg"), 38., false, "Zur Burg", Wunsch::Burg));
            sp.add_child(&w.knopf(bild("knopf", "karte"), 38., s.blatt == Some(Blatt::Karte), "Ländereien", Wunsch::Blatt(Some(Blatt::Karte))));
            sp.add_child(&w.knopf(bild("knopf", "boden"), 38., s.bodenschau, "Bodenschau. Grün: Da wächst Korn gern. Dazu das Erz, soweit wir eins kennen.", Wunsch::Bodenschau));
            sp.add_child(&w.knopf(bild("knopf", "markt"), 38., s.blatt == Some(Blatt::Markt), "Markt", Wunsch::Blatt(Some(Blatt::Markt))));
            sp.add_child(&w.knopf(bild("knopf", "leute"), 38., s.blatt == Some(Blatt::Leute), "Leute", Wunsch::Blatt(Some(Blatt::Leute))));
            sp.add_child(&w.knopf(
                bild("knopf", "buch"),
                38.,
                s.blatt == Some(Blatt::Hausbuch),
                "Wendelins Hausbuch: nachschlagen, wie etwas geht",
                Wunsch::Blatt(Some(Blatt::Hausbuch)),
            ));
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
            let mut q = Control::new_alloc();
            q.set_mouse_filter(MouseFilter::IGNORE);
            b.add_child(&q);
            *streiter = Some(q);
            b.add_child(&p);
            *rahmen = Some(p);
            let post = w.post.clone();
            b.signals().gui_input().connect(move |e| {
                // The click itself counts, not only the pull.
                let links = |m: Gd<InputEventMouseButton>| m.is_pressed() && m.get_button_index() == godot::global::MouseButton::LEFT;
                let gedrueckt = e
                    .clone()
                    .try_cast::<InputEventMouseButton>()
                    .map_or_else(|e| e.try_cast::<InputEventMouse>().is_ok_and(|m| m.get_button_mask().is_set(godot::global::MouseButtonMask::LEFT)), links);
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
    /// While the horn blows: where they are, dark red, and where our guards are, blue; a ring where they strike. And
    /// where the fires burn at which our things lie.
    pub fn streiter(&mut self, welt: &Welt) {
        let Some(k) = &mut self.streiter else { return };
        let puls = 0.5 + 0.5 * (Time::singleton().get_ticks_msec() as f32 * 0.005).sin();
        let mut wer: Vec<(Ort, Punkt)> = vec![];
        // Also whoever is already making off again: one wants to see that he goes.
        let gefecht = welt.gefecht();
        if !welt.banden.is_empty() {
            let ruht = |id: u32| welt.banden.iter().any(|b| b.id == id && b.ruht() && !b.verfolgt);
            let feind = |m: &regeln::Mensch| matches!(m.rolle, Rolle::Raeuber(b) if m.gegner.is_some() || !ruht(b)) && !welt.ist_dieb(m);
            wer.extend(
                welt.leute.iter().filter(|m| m.tot.is_none() && (feind(m) || gefecht && welt.ist_wache(m))).map(|m| (m.ort, if feind(m) { Punkt::Feind } else { Punkt::Wache })),
            );
        }
        if gefecht {
            wer.extend(welt.brennpunkte().into_iter().map(|b| (b.1, Punkt::Ziel)));
        }
        wer.extend(welt.banden.iter().filter(|b| b.rast && b.gemeldet && !b.verjagt && !b.entlassen).map(|b| (b.start, Punkt::Feuer)));
        wer.sort_by_key(|x| x.1 as u8);
        for i in wer.len() as i32..k.get_child_count() {
            k.get_child(i).unwrap().cast::<Control>().set_visible(false);
        }
        for (i, (o, art)) in wer.into_iter().enumerate() {
            let mut p = match (i < k.get_child_count() as usize).then(|| k.get_child(i as i32)).flatten() {
                Some(p) => p.cast::<Panel>(),
                None => {
                    let mut p = Panel::new_alloc();
                    p.set_mouse_filter(MouseFilter::IGNORE);
                    k.add_child(&p);
                    p
                }
            };
            // Only another kind needs another look.
            if !p.has_meta("art") || p.get_meta("art") != (art as u8).to_variant() {
                p.set_meta("art", &(art as u8).to_variant());
                let mut s = StyleBoxFlat::new_gd();
                s.set_bg_color(match art {
                    Punkt::Wache => Color::from_rgb(0.2, 0.5, 0.95),
                    Punkt::Feuer => Color::from_rgb(1., 0.55, 0.08),
                    _ => Color::from_rgb(0.56, 0.02, 0.03),
                });
                s.set_draw_center(art != Punkt::Ziel);
                s.set_corner_radius_all(16);
                s.set_border_width_all(if matches!(art, Punkt::Wache | Punkt::Feind) { 1 } else { 3 });
                s.set_border_color(if matches!(art, Punkt::Wache | Punkt::Feind) { Color::from_rgb(1., 0.95, 0.84) } else { Color::from_rgb(0.86, 0.05, 0.03) });
                p.add_theme_stylebox_override("panel", &s);
            }
            let gross = match art {
                Punkt::Ziel => 20. + 9. * puls,
                Punkt::Wache => 9.,
                Punkt::Feind => 11.,
                Punkt::Feuer => 14. + 3. * puls,
            };
            p.set_visible(true);
            p.set_size(Vector2::splat(gross));
            // Whoever comes over the rim of the map is seen at its rim.
            let q = Vector2::new(o[0] / 256. + 0.5, o[1] / 256. + 0.5) * KARTE;
            p.set_position(Vector2::new(q.x.clamp(6., KARTE - 6.), q.y.clamp(6., KARTE - 6.)) - Vector2::splat(gross * 0.5));
        }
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
    pub fn platzmenue(&mut self, welt: &Welt, wahl: Wahl, strasse: Option<&Angebot>, wo: Option<Vector2>) {
        let boden = match wahl {
            Wahl::Platz(o) if strasse.is_none() => Some(boden(welt, o)),
            _ => None,
        };
        let arten = match wahl {
            // Where everybody walks nobody builds a house.
            Wahl::Platz(o) if boden.as_ref().is_some_and(|b| !b.2) => self.passend.fuer(welt, o),
            _ => Some(vec![]),
        };
        // Still trying: the ring on the ground shows already, the card comes when it is whole.
        let boden = boden.filter(|_| arten.is_some());
        let arten = arten.unwrap_or_default();
        let st = stempel(|h| {
            arten.iter().for_each(|a| (*a as u8).hash(h));
            boden.hash(h);
            strasse.hash(h);
        }) | 1;
        if st != self.platz_stempel {
            self.platz_stempel = st;
            leeren(&self.platz);
            if let Some(s) = strasse {
                self.platz.add_child(&self.werk.strassenkarte(s));
            } else if let (Wahl::Platz(o), Some((zeichen, was, _))) = (wahl, boden) {
                let w = self.werk.clone();
                let mut r = w.rahmen("tafel", 17.);
                let mut s = w.stapel(6);
                let mut kopf = w.zeile(8);
                kopf.add_child(&w.bild(bild(zeichen.0, &zeichen.1), 26., ""));
                kopf.add_child(&w.text(&was, 19, false));
                // The frame's post on the right would touch the last letter.
                let mut luft = Control::new_alloc();
                luft.set_custom_minimum_size(Vector2::new(4., 0.));
                kopf.add_child(&luft);
                s.add_child(&kopf);
                if !arten.is_empty() {
                    let mut g = w.raster(4.min(arten.len() as i32), 5);
                    for a in arten {
                        g.add_child(&w.bauknopf(welt, a, 66., false, Wunsch::BauHier(a, o)));
                    }
                    s.add_child(&g);
                }
                r.add_child(&s);
                self.platz.add_child(&r);
            }
        }
        if let (Some(p), Some(k)) = (wo, self.platz.get_children().iter_shared().next()) {
            let gr = self.wurzel.get_size();
            let k = k.cast::<Control>().get_size();
            let mut o = Vector2::new((p.x + 14.).min(gr.x - k.x - 8.), (p.y - k.y - 12.).max(110.));
            // The steward's words hang there, he does not step aside.
            if o.x + k.x > gr.x - 450. && o.y < 400. {
                o.x = (p.x - k.x - 14.).min(gr.x - 450. - k.x).max(8.);
            }
            self.platz.set_position(o);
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
    /// What hangs over the picture already: a shield that calls for help stands beside it, never behind it.
    pub fn verstellt(&self) -> Vec<Rect2> {
        let da = |k: &Gd<Control>| k.is_visible_in_tree().then(|| k.get_global_rect()).filter(|r| r.size.x > 1. && r.size.y > 1.);
        [&self.kampf, &self.halt, &self.vogt, &self.seite].into_iter().filter_map(|e| da(&e.knoten.clone().upcast())).chain(self.aushang.orte()).collect()
    }
    /// A shield on red that breathes, at this spot of the picture.
    pub fn warnen(&mut self, wo: &[(Vector2, usize)]) {
        for p in self.warnung.iter_mut().skip(wo.len()) {
            p.set_visible(false);
        }
        while self.warnung.len() < wo.len() {
            let mut p = Panel::new_alloc();
            let mut rot = StyleBoxFlat::new_gd();
            rot.set_bg_color(Color::from_rgb(0.72, 0.09, 0.06));
            rot.set_border_color(Color::from_rgb(1., 0.82, 0.45));
            rot.set_border_width_all(4);
            rot.set_corner_radius_all(38);
            rot.set_shadow_color(Color::from_rgba(1., 0.15, 0.05, 0.5));
            rot.set_shadow_size(10);
            p.add_theme_stylebox_override("panel", &rot);
            p.set_mouse_filter(MouseFilter::IGNORE);
            p.set_size(Vector2::new(76., 76.));
            p.set_pivot_offset(Vector2::new(38., 38.));
            let mut b = self.werk.bild(bild("knopf", "wache"), 48., "");
            b.set_position(Vector2::new(14., 14.));
            p.add_child(&b);
            let mut n = self.werk.text("", 22, true);
            n.set_name("zahl");
            n.set_position(Vector2::new(52., 44.));
            p.add_child(&n);
            self.schwebe.add_child(&p);
            self.warnung.push(p);
        }
        let puls = (Time::singleton().get_ticks_msec() as f32 * 0.005).sin();
        for (p, (wo, koepfe)) in self.warnung.iter_mut().zip(wo) {
            p.set_visible(true);
            if let Some(mut n) = p.try_get_node_as::<Label>("zahl") {
                n.set_text(&koepfe.to_string());
            }
            p.set_scale(Vector2::ONE * (1. + 0.09 * puls));
            p.set_position(*wo - Vector2::new(38., 38.));
        }
    }
    fn mitte(&mut self, welt: &Welt, s: Stand2, gemessen: &str) {
        let w = self.werk.clone();
        let buchhoehe = hausbuch::hoehe(self.wurzel.get_size(), self.oben);
        let st = stempel(|h| {
            format!("{:?}", s.blatt).hash(h);
            match s.blatt {
                Some(Blatt::Karte) => (landstempel(welt), kartenstand(), welt.stunde() as i32).hash(h),
                Some(Blatt::Jahr) => (welt.jahrbuch.gelesen.as_ref().map(|j| j.jahr), s.jahr).hash(h),
                Some(Blatt::Beutel) => (welt.woche(), welt.taler, welt.zahltag_in(), welt.sold_gesamt(), welt.unterhalt(), welt.kassentage()).hash(h),
                Some(Blatt::Laden) => crate::staende_stempel().hash(h),
                Some(Blatt::Menue | Blatt::Einstellungen) => (
                    (s.blut, s.wischt_nah),
                    s.beben,
                    s.schein,
                    s.vogt,
                    s.zeichenfaden,
                    (s.fenster, s.fortgeschritten, s.sicher, s.tempo < 0.),
                    s.schrift,
                    s.grafik,
                    crate::staende_stempel(),
                )
                    .hash(h),
                Some(Blatt::Tal) => (s.saat, s.kenner, taeler_malen(s.saat)).hash(h),
                Some(Blatt::Hausbuch) => (s.buch, buchhoehe as i32, welt.tag(), welt.rang, welt.offen).hash(h),
                Some(Blatt::Titel) => ([self.wurzel.get_size().x as i32, self.wurzel.get_size().y as i32], crate::staende_stempel()).hash(h),
                _ => {}
            }
        });
        // As large as the sheet allows, with room for heading and frame.
        let kartenbreite = (blattraum(self.wurzel.get_size(), self.oben) - 66. - 46. * SCHRIFT.get()).clamp(420., 620.).floor();
        let gross = self.wurzel.get_size();
        let (rolle, gelesen, nachzug) = (&mut self.blattrolle, &mut self.lesestand[1], &mut self.nachzug);
        self.mitte.setze(st | 1, || {
            *rolle = None;
            let blatt = s.blatt?;
            // The same sheet again stays where it was read, another one begins at the top.
            merke(gelesen, stempel(|h| format!("{blatt:?}").hash(h)));
            let innen: Gd<Control> = match blatt {
                Blatt::Karte => {
                    let (k, l, n) = w.karte(welt, kartenbreite);
                    *rolle = Some((l, n.liste.clone().upcast()));
                    *nachzug = Some(n);
                    k.upcast()
                }
                Blatt::Regal | Blatt::Leute | Blatt::Markt => return None,
                Blatt::Beutel => w.beutel(welt).upcast(),
                Blatt::Jahr => w.jahresblatt(welt, s.jahr)?.upcast(),
                Blatt::Menue => w.menue(welt, s).upcast(),
                Blatt::Einstellungen => w.einstellungen(s).upcast(),
                Blatt::Hausbuch => w.hausbuch(welt, s.buch.0, s.buch.1, buchhoehe).upcast(),
                Blatt::Laden => w.staende().upcast(),
                Blatt::Tal => w.taeler(s.saat, s.kenner).upcast(),
                Blatt::Messung => w.messblatt(gemessen).upcast(),
                Blatt::Namen => {
                    let (l, v) = w.namen();
                    *rolle = Some((l.clone(), v));
                    l.upcast()
                }
                Blatt::Titel => return Some(w.titelblatt(gross).upcast()),
                Blatt::Ende => w.ende(welt).upcast(),
            };
            let (kopf, beutel) = w.blattkopf(blatt, !welt.geschichte.abgeholt.is_empty());
            if let Some(mut b) = beutel {
                b.set_text(&welt.taler.to_string());
            }
            Some(w.mit_kopf(&kopf, &innen, 28., 0.).upcast())
        });
    }
}
/// What is still to come on the map sheet.
struct Nachzug {
    /// Side of the map.
    px: f32,
    karte: Gd<TextureRect>,
    liste: Gd<VBoxContainer>,
    naechstes: usize,
    /// How many of the list are still to be had.
    offen: i32,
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
/// What belongs on this spot, the houses still missing first.
/// What one has clicked on where nothing stands, and whether it is a way.
fn boden(welt: &Welt, o: Ort) -> (rat::Zeichen, String, bool) {
    let ringsum = |r: f32, was: &dyn Fn(Ort) -> bool| was(o) || (0..12).any(|k| was([o[0] + r * (k as f32 * 0.5236).sin(), o[1] + r * (k as f32 * 0.5236).cos()]));
    let baeume = |r: f32| welt.land.baeume.iter().filter(move |b| b.gefaellt.is_none() && regeln::abstand(b.ort, o) < r);
    if welt.land.trampelpfad(o) {
        return (("knopf", "schuh".into()), "Trampelpfad".into(), true);
    }
    if regeln::land::Land::feld(o).is_some_and(|f| welt.land.belag[f] != 0) {
        return (("bau", "weg".into()), "Weg".into(), true);
    }
    if regeln::land::Land::feld(o).is_some_and(|f| welt.land.pfad[f] > 0.3) && baeume(2.2).next().is_none() {
        return (("knopf", "schuh".into()), "Platz".into(), false);
    }
    if ringsum(1.5, &|p| welt.land.ist_fels(p)) {
        return (rat::warenbild(Ware::Stein), "Fels".into(), false);
    }
    if baeume(2.2).next().is_some() || baeume(9.).count() > 4 {
        let reif = baeume(14.).filter(|b| b.reif()).count();
        return (rat::warenbild(Ware::Stamm), format!("Wald, {}", texte::stueck(reif as u32, Ware::Stamm)), false);
    }
    if welt.land.y(o) < 0. {
        return (rat::warenbild(Ware::Fisch), if welt.eisdicke(o) > 0. { "Eis" } else { "Wasser" }.into(), false);
    }
    if ringsum(3., &|p| welt.land.nass(p)) {
        return (rat::warenbild(Ware::Fisch), "Ufer".into(), false);
    }
    (("knopf", "boden".into()), "Wiese".into(), false)
}
/// What could stand on a spot. Trying every house takes several pictures' time, so it goes bit by bit, once for each spot.
#[derive(Default)]
struct Passend {
    wo: Ort,
    stand: u64,
    geprueft: usize,
    gut: Vec<(i32, Art)>,
    fertig: Option<Vec<Art>>,
}
impl Passend {
    /// None until all houses are tried. When the village has changed meanwhile the old answer holds until the new one is there.
    fn fuer(&mut self, welt: &Welt, o: Ort) -> Option<Vec<Art>> {
        let stand = crate::platzsuche::stempel(welt);
        if self.wo != o {
            *self = Self { wo: o, stand, ..Self::default() };
        } else if self.stand != stand {
            (self.stand, self.geprueft) = (stand, 0);
            self.gut.clear();
        }
        if self.geprueft == REIHE.len() {
            return self.fertig.clone();
        }
        let wald = welt.land.baeume.iter().filter(|b| b.reif() && regeln::abstand(b.ort, o) < 14.).count();
        let fels = (0..12).any(|k| welt.land.ist_fels([o[0] + 9. * (k as f32 * 0.52).sin(), o[1] + 9. * (k as f32 * 0.52).cos()]));
        let seit = crate::profil::faden();
        while self.geprueft < REIHE.len() && crate::profil::faden() - seit < 3. {
            let a = REIHE[self.geprueft];
            self.geprueft += 1;
            if !welt.erlaubt(a) || a.reihe() || !crate::setze_hin(welt, a, o).2 {
                continue;
            }
            let gut = match a {
                Art::Forsthuette | Art::Holzfaeller | Art::Foerster => wald > 6,
                Art::Berghuette | Art::Steinbruch | Art::Stollen => fels,
                Art::Uferhaus | Art::Fischer => true,
                _ => wald <= 6 && !fels,
            };
            let da = welt.bauten.iter().any(|b| b.art == a);
            self.gut.push((!gut as i32 * 2 + da as i32, a));
        }
        if self.geprueft == REIHE.len() {
            let mut alle = self.gut.clone();
            alle.sort_by_key(|a| a.0);
            // What does not belong here stays on the building sheet.
            alle.retain(|a| a.0 < 2);
            self.fertig = Some(alle.into_iter().map(|a| a.1).take(8).collect());
        }
        self.fertig.clone()
    }
}
impl Werk {
    /// How much faster on foot and on wheels.
    fn schneller(&self, [fuss, rad]: [i32; 2], px: f32, hell: bool) -> Gd<HBoxContainer> {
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
    fn preiszeile(&self, preis: &[(u8, u16, bool)]) -> Gd<HBoxContainer> {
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
    /// What can become of the glowing stretch: gravel, stone, the whole main street, or grass again.
    fn strassenkarte(&self, s: &Angebot) -> Gd<PanelContainer> {
        let w = self;
        let mut r = w.rahmen("tafel", 15.);
        let mut z = w.zeile(8);
        // The main street counts only what it still lacks, so each price says for how many metres.
        let meter = |n: u32| {
            let mut m = w.text(&format!("{n} m"), 16, false);
            m.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            m
        };
        for (p, name, titel) in [(&s.kies, "kiesweg", "Kiesweg"), (&s.pflaster, "pflaster", "Pflasterstraße")] {
            let Some(p) = p else { continue };
            let mut v = w.stapel(3);
            let zu = {
                let (w, p, text) = (w.clone(), p.clone(), if name == "pflaster" { texte::PFLASTER } else { texte::KIES });
                move || {
                    let mut v = w.stapel(5);
                    v.add_child(&w.titel(titel, 21, false));
                    v.add_child(&w.text(&umbrich(text), 17, false));
                    v.add_child(&w.schneller(p.trocken, 28., false));
                    let mut n = w.zeile(6);
                    n.add_child(&w.text("Bei Regen", 17, false));
                    n.add_child(&w.schneller(p.nass, 28., false));
                    v.add_child(&n);
                    v.upcast()
                }
            };
            v.add_child(&w.knopf_mit(bild("bau", name), 74., p.erste, titel, Rc::new(zu), Wunsch::Strasse(p.decke)));
            v.add_child(&w.preiszeile(&p.preis));
            v.add_child(&meter(p.meter));
            z.add_child(&v);
        }
        if let Some(p) = &s.haupt {
            let mut v = w.stapel(3);
            v.add_child(&w.knopf(bild("bau", "hauptstrasse"), 74., false, texte::HAUPTSTRASSE, Wunsch::Hauptstrasse));
            v.add_child(&w.preiszeile(&p.preis));
            v.add_child(&meter(p.meter));
            z.add_child(&v);
        }
        if s.fest > 0 {
            let mut v = w.stapel(3);
            v.add_child(&w.knopf(bild("knopf", "strasse_weg"), 52., false, "Aufreißen. Die meisten Steine kommen zurück.", Wunsch::Rueckbau));
            v.add_child(&meter(s.fest));
            z.add_child(&v);
        }
        // Length and use stand at the pointer.
        let mut alles = w.stapel(5);
        alles.add_child(&z);
        if let Some(n) = &s.nein {
            let mut t = w.satz(n, 16, 150.);
            t.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            alles.add_child(&t);
        }
        r.add_child(&alles);
        r
    }
    /// The steward, what he says, and always the next sensible step: the reason, then the deed.
    fn vogt(&self, miene: &str, sagt: Option<&str>, faden: Option<&rat::Rat>, kosten: Option<(Ware, u16, i32, i32)>) -> Gd<HBoxContainer> {
        let mut z = self.zeile(-6);
        z.set_h_size_flags(SizeFlags::SHRINK_END);
        let mut b = self.rahmen("sprechblase", if sagt.is_some() { 14. } else { 6. });
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let mut v = self.stapel(8);
        if let Some(t) = sagt {
            v.add_child(&self.satz(t, 19, 290.));
        }
        if let Some(faden) = faden {
            let mut weg = self.zeile(8);
            let px = if sagt.is_some() { 48. } else { 42. };
            weg.set_h_size_flags(SizeFlags::SHRINK_END);
            weg.add_child(&self.bild(bild(faden.warum.0, &faden.warum.1), px, &faden.text));
            let tut = !matches!(faden.tu, Wunsch::Rat);
            if faden.was != faden.warum {
                weg.add_child(&self.text("→", 26, false));
                if tut {
                    let mut k = self.hilfe(faden, px + 10.);
                    if faden.eilt {
                        k.set_modulate(Color::from_rgb(1.25, 0.85, 0.72));
                    }
                    // How much it would be, and what it will cost.
                    if let Some((x, n, preis, taler)) = kosten {
                        weg.add_child(&k);
                        weg.add_child(&self.posten_still(x, n, 30., false));
                        let mut p = self.zeile(3);
                        p.add_child(&self.bild(bild("ware", "taler"), 26., ""));
                        let mut l = self.text(&format!("−{preis}"), 18, false);
                        if preis > taler {
                            l.add_theme_color_override("font_color", SCHLECHT);
                        }
                        p.add_child(&l);
                        weg.add_child(&p);
                    } else {
                        weg.add_child(&k);
                    }
                } else {
                    weg.add_child(&self.bild(bild(faden.was.0, &faden.was.1), px, &faden.text));
                }
            }
            v.add_child(&weg);
        }
        b.add_child(&v);
        if sagt.is_some() {
            let post = self.post.clone();
            b.signals().gui_input().connect(move |e| {
                if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed()) {
                    post.borrow_mut().push(Wunsch::Gelesen);
                }
            });
        }
        z.add_child(&b);
        let gross = sagt.is_some();
        let mut p = self.knopf(
            vogtbild(miene),
            if gross { 104. } else { 62. },
            false,
            if gross { "Danke, Wendelin." } else { "Was jetzt, Wendelin?" },
            if gross { Wunsch::Gelesen } else { Wunsch::Rat },
        );
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&p);
        z
    }
    /// The picture, and beside it how things are.
    fn kopf(&self, t: Option<Gd<Texture2D>>, daneben: &Gd<VBoxContainer>) -> Gd<HBoxContainer> {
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
    fn streifen(&self, inhalt: &Gd<HBoxContainer>, schlimm: bool) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 5.);
        if schlimm {
            r.set_self_modulate(Color::from_rgb(1., 0.8, 0.72));
        }
        r.add_child(inhalt);
        r
    }
    /// The first step out of a shortage, as one button.
    fn hilfe(&self, r: &rat::Rat, px: f32) -> Gd<Button> {
        // Money goes out only with a second click, on the market.
        let r = &rat::Rat { tu: if let Wunsch::Tu(Befehl::Bestelle(w, n)) = r.tu { Wunsch::Vorschlag(w, n) } else { r.tu.clone() }, ..r.clone() };
        // On a sheet full of heads the dealer's would pass for one of the hands: there the stall stands for him.
        let mut b = if r.was.0 != "gesicht" {
            self.knopf(bild(r.was.0, &r.was.1), px, false, &r.text, r.tu.clone())
        } else if px < 50. {
            self.knopf(bild("knopf", "markt"), px, false, &r.text, r.tu.clone())
        } else {
            self.medaillon(bild("gesicht", &r.was.1), px, false, &r.text, r.tu.clone())
        };
        leuchte(&mut b);
        b
    }
    /// What the dealer shall bring, what it will cost and when. A second click takes it back.
    fn bestellung(&self, welt: &Welt, w: Ware, soll: u16) -> Option<Gd<HBoxContainer>> {
        let (tag, gast) = welt.bringt_wann(w)?;
        let da = welt.bestellt[w as usize];
        // The wagon is here: whoever wants some of it goes to the stall.
        if let Some(h) = welt.am_stand(w) {
            let mut z = self.zeile(8);
            let wort = format!("{} steht am Markt. Klick, und wir schauen hin.", h.gast.name());
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(h.gast)), 48., true, &wort, Wunsch::Blatt(Some(Blatt::Markt))));
            z.add_child(&self.posten(w, h.wagen[w], 30., false));
            z.add_child(&self.bild(bild("ware", "taler"), 26., ""));
            z.add_child(&self.zahl(&welt.kaufpreis(h, w).to_string(), 18, false, "Preis je Stück"));
            z.add_child(&self.bild(bild("knopf", "markt"), 24., "Liegt schon am Stand"));
            return Some(z);
        }
        let n = if da > 0 { da } else { soll.max(1) };
        let preis = (w.wert() + 1) * n as i32;
        let wann = texte::in_tagen(tag.saturating_sub(welt.tag()));
        let mut z = self.zeile(8);
        let hinweis = if da > 0 {
            format!("{} bringt {n} {}. Klick zum Abbestellen.", gast.name(), w.name())
        } else {
            format!("{n} {} bei {} bestellen. Bezahlt wird, was der Beutel hergibt.", w.name(), gast.name())
        };
        z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(gast)), 48., da > 0, &hinweis, Wunsch::Tu(Befehl::Bestelle(w, if da > 0 { 0 } else { n }))));
        z.add_child(&self.posten(w, n, 30., false));
        let mut p = self.zeile(3);
        p.add_child(&self.bild(bild("ware", "taler"), 26., ""));
        let mut l = self.text(&preis.to_string(), 18, false);
        if preis > welt.taler {
            l.add_theme_color_override("font_color", SCHLECHT);
        }
        p.add_child(&l);
        self.sag(&p.clone().upcast(), &format!("Kostet rund {preis} Taler. Im Beutel sind {}.", welt.taler));
        z.add_child(&p);
        z.add_child(&self.bild(bild("knopf", if da > 0 { "ja" } else { "markt" }), 24., if da > 0 { "Bestellt" } else { "Am Markttag" }));
        z.add_child(&self.text(&wann, 16, false));
        Some(z)
    }
    fn haendereihe(&self, welt: &Welt, id: u32, modus: Modus, px: f32) -> Gd<GridContainer> {
        let voll = welt.bau(id).map_or(0, |b| b.stellen());
        let mut z = self.raster(if voll > 6 { 8 } else { 6 }, 6);
        let da: Vec<_> = welt.leute.iter().filter(|m| m.arbeit == Some(id)).collect();
        for m in &da {
            z.add_child(&self.kopfknopf(m, px, modus == Modus::Versetzen(m.id), &m.name));
        }
        for _ in da.len()..voll {
            // An empty place: one click brings the nearest free pair of hands.
            let mut b = self.knopf(bild("lage", "keinehand"), px, false, "Hier fehlt jemand. Klick, der Nächste kommt.", Wunsch::Einstellen(id));
            b.set_modulate(Color::from_rgba(1., 1., 1., 0.85));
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
    /// Pieces that could lean on this house.
    fn anbaureihe(&self, welt: &Welt, b: &regeln::bauen::Bau, s: Stand2) -> Option<Gd<GridContainer>> {
        let an: Vec<Art> = REIHE.into_iter().filter(|a| a.anbau() && welt.erlaubt(*a) && a.plan().an.contains(&b.art)).collect();
        if an.is_empty() {
            return None;
        }
        let mut z = self.raster(3, 7);
        for a in an {
            let hell = s.modus == Modus::Bau(a);
            let mut k = self.bauknopf(welt, a, 60., hell, Wunsch::Modus(if hell { Modus::Schau } else { Modus::Bau(a) }));
            if !welt.bauten.iter().any(|x| x.art == a) {
                leuchte(&mut k);
            }
            z.add_child(&k);
        }
        Some(z)
    }
    /// A piece of the wall speaks for all of it: closed or not, how sound, what comes next.
    fn wehrtafel(&self, welt: &Welt, b: &regeln::bauen::Bau, s: Stand2) -> Gd<VBoxContainer> {
        let w = b.wehr.as_ref().unwrap();
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        let mut z = self.zeile(8);
        let (steht, alle) = welt.wehrfortschritt();
        if welt.ring.zu {
            z.add_child(&self.bild(bild("knopf", "ring"), 38., "Rundum zu. Diebe und kleine Trupps geben meistens auf."));
            z.add_child(&self.text("Rundum zu", 18, false));
        } else if steht < alle {
            z.add_child(&self.bild(bild("lage", "bau"), 32., "Stück für Stück, vom Tor aus"));
            z.add_child(&self.text(&format!("{steht}/{alle}"), 18, false));
        } else {
            z.add_child(&self.knopf(bild("grund", "unbewacht"), 42., false, "Zeig mir das Loch in der Mauer", Wunsch::Luecke));
            z.add_child(&self.text("Noch offen", 18, false));
        }
        r.add_child(&z);
        if b.fortschritt < 1. {
            let mut k = self.zeile(8);
            k.add_child(&self.balken(b.fortschritt, 150., 14., WEISS));
            k.add_child(&self.zahl(
                &format!("{:.0} %", b.fortschritt * 100.),
                16,
                false,
                if w.steht.is_some() { "So weit ist der Umbau. Das Alte steht noch dahinter." } else { "So viel steht schon" },
            ));
            r.add_child(&k);
        } else if w.schaden > 0.02 || w.bruch {
            let mut k = self.zeile(8);
            k.add_child(&self.bild(
                bild("grund", "angst"),
                30.,
                if w.bruch { "Hier kommt jeder durch, bis es geflickt ist" } else { "Angeschlagen. Die Leute flicken es von selbst." },
            ));
            k.add_child(&self.messer(
                1. - w.schaden,
                140.,
                13.,
                if w.bruch { Color::from_rgb(1.7, 0.45, 0.4) } else { Color::from_rgb(1.4, 0.9, 0.5) },
                "So heil ist dieses Stück",
            ));
            r.add_child(&k);
        }
        t.add_child(&self.kopf(wehrbild(b.art, b.steht_als()), &r));
        if b.fortschritt < 1. {
            let mut z = self.zeile(14);
            for &(w, n) in b.posten().iter() {
                let da = b.verbaut[w] + b.lager[w];
                let p = self.posten(w, format!("{da}/{n}"), 34., false);
                if da < n && welt.gezaehlt(w)[0] == 0 {
                    knapp(&p);
                }
                z.add_child(&p);
            }
            t.add_child(&z);
        }
        if steht < alle && welt.ring.zu {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("knopf", "ausbau"), 38., "Stück für Stück. Das Alte bleibt stehen, bis das Neue fertig ist."));
            z.add_child(&self.balken(steht as f32 / alle.max(1) as f32, 150., 13., WEISS));
            z.add_child(&self.zahl(&format!("{steht}/{alle}"), 17, false, "So viele Stücke sind schon fertig"));
            if welt.ausbau_haltbar() {
                z.add_child(&self.luft());
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Tu(Befehl::AusbauHalt)));
            }
            t.add_child(&z);
        } else if steht < alle && welt.ausbau_haltbar() {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("knopf", "ausbau"), 38., "Bestellt. Noch steht kein Stein."));
            z.add_child(&self.luft());
            z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Tu(Befehl::AusbauHalt)));
            t.add_child(&z);
        } else if let Some((stufe, preis, tage)) = welt.ausbau() {
            t.add_child(&self.titel(if stufe == 1 { "In Stein" } else { "Dach für die Wache" }, 20, false));
            let mut z = self.zeile(9);
            z.add_child(&self.knopf(
                bild("knopf", "ausbau"),
                56.,
                s.will == Some(Vorsatz::Mauer),
                if stufe == 1 {
                    "Aus Pfählen wird Stein, Stück für Stück. Das Alte bleibt so lang stehen."
                } else {
                    "Oben auf die Mauer ein Dach aus Brettern. Da regnet es keinem mehr in den Bogen."
                },
                Wunsch::Tu(Befehl::Ausbau),
            ));
            for (w, n) in preis.paare() {
                let p = self.posten(w, format!("{}/{n}", welt.gezaehlt(w)[0].min(n as u32)), 30., false);
                if welt.gezaehlt(w)[0] < n as u32 {
                    knapp(&p);
                }
                z.add_child(&p);
            }
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Tage, bis alles fertig ist"));
            z.add_child(&self.zahl(&format!("{:.0}", tage.ceil()), 18, false, "Tage, bis alles fertig ist"));
            t.add_child(&z);
            t.add_child(&self.wirkt(&mauerwirkung(welt, stufe)));
        }
        let mut z = self.zeile(6);
        if b.fortschritt < 1. {
            z.add_child(&self.knopf(bild("knopf", "zuerst"), 46., welt.zuerst == Some(b.id), "Dieses Stück zuerst", Wunsch::Tu(Befehl::Zuerst(b.id))));
        }
        if b.art == Art::Mauer && welt.tor_moeglich(b.ort).is_some() {
            z.add_child(&self.knopf(bild("bau", "tor"), 46., false, "Hier ein Tor", Wunsch::Tu(Befehl::Bau { art: Art::Tor, ort: b.ort, dreh: b.dreh })));
        }
        z.add_child(&self.luft());
        let baut = steht < alle && !welt.ring.zu;
        z.add_child(&self.knopf(
            bild("knopf", "mauer_weg"),
            46.,
            s.frage == Some(b.id),
            if baut { "Nur weg, was noch im Bau ist" } else { "Die ganze Mauer abreißen. Ein einzelnes Stück geht unten mit dem roten Kreuz." },
            Wunsch::MauerWeg,
        ));
        t.add_child(&z);
        t
    }
    fn bautafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let b = welt.bau(id)?;
        if b.wehr.is_some() && !b.abriss {
            return Some(self.wehrtafel(welt, b, s));
        }
        if b.kirche.is_some() && !b.abriss {
            return Some(self.kirchentafel(welt, b, s));
        }
        let lage = welt.lage(id);
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        let mut z = self.zeile(7);
        if b.abriss {
            z.add_child(&self.bild(bild("knopf", "abriss"), 30., "Was heil bleibt, tragen wir ins Lager"));
            z.add_child(&self.text("Wird abgetragen", 18, false));
        } else if let Lage::Fehlt(w) | Lage::WartetBau(w) = lage {
            z.add_child(&self.bild(bild("lage", "wartet"), 30., texte::lage(lage)));
            z.add_child(&self.bild(ware(w), 34., &texte::ware(w)));
            z.add_child(&self.text("fehlt", 18, false));
            let hilft = if b.fertig() || welt.baustoff_fehlt(b) { rat::abhilfe(welt, w, 4, 2).filter(|_| b.art != Art::Wachturm) } else { None };
            if let Some(h) = hilft {
                z.add_child(&self.luft());
                z.add_child(&self.hilfe(&h, 46.));
            }
        } else if let Some(l) = lagebild(lage) {
            let (wort, warum) = texte::brandlage(b).filter(|_| lage == Lage::Kaputt).unwrap_or((texte::lage_um(lage, welt.stunde()), texte::lage_warum(lage)));
            z.add_child(&self.bild(bild("lage", l), 30., warum));
            z.add_child(&self.text(wort, 18, false));
            let eimer = welt.dorf().filter(|m| m.guss).count();
            if b.brand > 0. && eimer > 0 {
                z.add_child(&self.luft());
                z.add_child(&self.bild(bild("knopf", "leute"), 30., "So viele laufen mit Eimern"));
                z.add_child(&self.zahl(&eimer.to_string(), 18, false, "So viele laufen mit Eimern"));
            }
        }
        if z.get_child_count() > 0 {
            r.add_child(&z);
        } else {
            z.free();
        }
        if !b.fertig() {
            let mut k = self.zeile(8);
            k.add_child(&self.balken(b.fortschritt, 170., 14., WEISS));
            k.add_child(&self.zahl(&format!("{:.0} %", b.fortschritt * 100.), 16, false, if b.abriss { "So viel steht noch" } else { "So viel steht schon" }));
            r.add_child(&k);
            t.add_child(&self.kopf(baubild(b.art), &r));
            let mut k = self.zeile(8);
            if b.abriss {
                k.add_child(&self.knopf(bild("knopf", "zurueck"), 48., false, "Doch stehen lassen", Wunsch::Abriss(id)));
                t.add_child(&k);
                return Some(t);
            }
            let mut z = self.zeile(14);
            for &(w, n) in b.posten().iter() {
                let da = b.verbaut[w] + b.lager[w];
                let p = self.posten(w, format!("{da}/{n}"), 34., false);
                if da < n && welt.gezaehlt(w)[0] == 0 {
                    knapp(&p);
                }
                z.add_child(&p);
            }
            t.add_child(&z);
            if let Some(z) = self.meisterzeile(welt, Some(id), true) {
                t.add_child(&z);
            }
            k.add_child(&self.knopf(bild("knopf", "zuerst"), 48., welt.zuerst == Some(id), "Diese Baustelle zuerst", Wunsch::Tu(Befehl::Zuerst(id))));
            k.add_child(&self.luft());
            k.add_child(&self.knopf(bild("knopf", "abriss"), 48., false, "Bau absagen und Holz retten", Wunsch::Abriss(id)));
            t.add_child(&k);
            return Some(t);
        }
        // Who lives here and how they are, or who works here, or what could lean here.
        let mut familien = welt.haushalte.iter().filter(|h| if b.art == Art::Burg { h.haus.is_none() } else { h.haus == Some(id) }).peekable();
        let mut anbau = self.anbaureihe(welt, b, s);
        if b.art == Art::Wohnhaus {
            match familien.next() {
                Some(h) => r.add_child(&self.haushalt(welt, h)),
                None => r.add_child(&self.ankommen(&warum::Ankunft::neu(welt))),
            }
        }
        if b.art.plan().haende > 0 {
            r.add_child(&self.haendereihe(welt, id, s.modus, 50.));
        }
        if b.art.lager() {
            let (n, platz) = (b.lager.summe(), b.raum());
            let mut z = self.zeile(8);
            // Without the shelf nobody knows what is counted here.
            z.add_child(&self.bild(bild("grund", "vollesregal"), 34., "Der Vorrat hier drin"));
            z.add_child(&self.messer(
                n as f32 / platz as f32,
                104.,
                13.,
                if n + 8 > platz { Color::from_rgb(1.6, 0.6, 0.45) } else { Color::from_rgb(1.1, 0.95, 0.6) },
                "So voll ist es. Ein weiteres Lager oder ein Keller schafft Platz.",
            ));
            z.add_child(&self.zahl(&format!("{n}/{platz}"), 17, false, "So viel liegt hier, so viel passt hinein"));
            r.add_child(&z);
        }
        // Whoever stacks more than the carters fetch puts the axe down.
        if let Some(w) = match b.art {
            Art::Holzfaeller => Some(Ware::Stamm),
            Art::Steinbruch => Some(Ware::Stein),
            _ => None,
        }
        .filter(|_| b.fertig())
        {
            let (n, platz) = (b.lager[w], regeln::auskunft::STAPEL);
            let wort = "So viel liegt im Hof. Ist der Stapel voll, wartet die Arbeit, bis jemand abholt.";
            let mut z = self.zeile(6);
            z.add_child(&self.bild(ware(w), 28., wort));
            z.add_child(&self.messer(
                (n as f32 / platz as f32).min(1.),
                100.,
                12.,
                if n >= platz { Color::from_rgb(1.6, 0.6, 0.45) } else { Color::from_rgb(1.1, 0.95, 0.6) },
                wort,
            ));
            z.add_child(&self.zahl(&format!("{n}/{platz}"), 17, false, wort));
            r.add_child(&z);
        }
        if r.get_child_count() == 0 {
            match anbau.take() {
                Some(a) => r.add_child(&a),
                None => r.add_child(&self.satz(texte::wozu(b.art), 17, 210.)),
            }
        }
        t.add_child(&self.kopf(baubild(b.art), &r));
        if let Some(x) = welt.bestohlen(id) {
            t.add_child(&self.tatort(welt, x));
        }
        if let Some((wer, beginn)) = b.lehre.filter(|x| welt.tag() < x.1 + 2) {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("grund", "lehrling"), 36., LEHRLING));
            if let Some(m) = welt.wer(wer) {
                z.add_child(&self.kopfknopf(m, 42., false, &m.name));
            }
            let n = welt.tag() - beginn;
            z.add_child(&self.balken((n as f32 + 0.5) / 2., 110., 12., Color::from_rgb(1.2, 1., 0.5)));
            z.add_child(&self.zahl(&format!("{}/2", n + 1), 17, false, "Tag der Lehre. Danach geht es so schnell wie früher."));
            t.add_child(&self.streifen(&z, false));
        }
        if b.art == Art::Burg {
            for x in welt.bitten.iter().filter(|x| matches!(x.stand, Stand::Offen | Stand::Versprochen)) {
                t.add_child(&self.bittsteller(welt, x));
            }
        }
        if b.art == Art::Burg && welt.rang >= regeln::wunsch::Rang::Marktflecken {
            t.add_child(&self.nachbarn(welt));
        }
        if b.art == Art::Burg {
            self.vorhaben(welt, &mut t);
        }
        if b.art == Art::Gaestehaus && b.fertig() {
            self.kammern(welt, &mut t);
        }
        if b.art == Art::Taverne {
            if let Some(g) = welt.gehoertes() {
                t.add_child(&self.klatsch(welt, g, s.modus));
            }
        }
        if b.art == Art::Burg {
            let art = Art::BURG[(b.stufe as usize).min(3)];
            if let Some(site) = welt.bauten.iter().find(|x| x.art.burgteil()) {
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(bild("bau", "burg"), 46., false, site.art.name(), Wunsch::Wahl(Wahl::Bau(site.id))));
                let neu = site.unberuehrt();
                z.add_child(&self.balken(site.fortschritt, if neu { 140. } else { 190. }, 14., WEISS));
                z.add_child(&self.zahl(&format!("{:.0} %", site.fortschritt * 100.), 16, false, "So viel steht schon"));
                if neu {
                    z.add_child(&self.luft());
                    z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Abriss(site.id)));
                }
                t.add_child(&z);
            } else if welt.burg_naechstes().is_some() {
                t.add_child(&self.titel(&format!("Ausbau: {}", art.name()), 20, false));
                let mut z = self.zeile(9);
                z.add_child(&self.bauknopf(welt, art, 52., s.will == Some(Vorsatz::Burg), Wunsch::Tu(Befehl::Burg)));
                for &(w, n) in art.plan().preis {
                    let p = self.posten(w, format!("{}/{n}", welt.gezaehlt(w)[0].min(n as u32)), 30., false);
                    if welt.gezaehlt(w)[0] < n as u32 {
                        knapp(&p);
                    }
                    z.add_child(&p);
                }
                t.add_child(&z);
                t.add_child(&self.wirkt(&burgwirkung(welt)));
            }
            if b.stufe < 4 {
                t.add_child(&self.burgweg(welt, b.stufe as usize));
            }
        }
        for h in familien {
            t.add_child(&self.haushalt(welt, h));
        }
        if let Some(a) = anbau {
            t.add_child(&a);
        }
        if b.art == Art::Wachturm {
            t.add_child(&self.wehr(welt, b, s.modus));
        }
        if b.art == Art::Marktplatz {
            let mut z = self.zeile(8);
            let heute = welt.tag() + (welt.stunde() >= 7. && welt.haendler.is_empty()) as u32;
            if let Some(tag) = (heute..heute + 5).find(|t| t % 4 == 3) {
                for g in welt.gaeste(tag) {
                    z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(g)), 50., false, g.name(), Wunsch::Blatt(Some(Blatt::Markt))));
                }
                z.add_child(&self.zahl(&texte::in_tagen(tag - welt.tag()), 19, false, "Dann ist Markttag"));
            }
            z.add_child(&self.luft());
            z.add_child(&self.knopf(bild("knopf", "markt"), 48., !welt.haendler.is_empty(), "Kaufen, verkaufen, bestellen", Wunsch::Blatt(Some(Blatt::Markt))));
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
        if let Some(z) = self.schmiedet_fuer(welt, b) {
            t.add_child(&z);
        }
        // Tools that are nearly done; nobody needs to watch good ones.
        if b.geschirr < 0.35 && b.art.plan().haende > 0 && !matches!(b.art, Art::Schmiede | Art::Wachturm) && welt.erlaubt(Art::Schmiede) {
            let mut z = self.geschirr(welt, b);
            let schmied = welt.bauten.iter().any(|x| x.art == Art::Schmiede && !x.waffen && welt.lage(x.id) == Lage::Arbeitet);
            if welt.bestand(Ware::Werkzeug) == 0 && !schmied {
                if let Some(o) = self.bestellung(welt, Ware::Werkzeug, 2) {
                    t.add_child(&z);
                    z = o;
                }
            }
            t.add_child(&z);
        }
        if matches!(b.art, Art::Acker | Art::Weide) {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(ware(if b.art == Art::Acker { Ware::Korn } else { Ware::Wolle }), 32., ""));
            z.add_child(&self.messer(
                b.wuchs,
                160.,
                15.,
                Color::from_rgb(1.2, 1., 0.5),
                if b.art == Art::Acker { "So weit ist das Korn" } else { "So lang ist die Wolle. Voll heißt: Schere holen." },
            ));
            if b.reif > 0 {
                z.add_child(&self.zahl(&b.reif.to_string(), 20, false, "Reif und wartet auf die Ernte"));
            } else if b.art == Art::Acker {
                let (wort, mehr) = match welt.saat_fuer(b) {
                    n if b.wuchs < 0.05 && n > 0 => (format!("Saat {}", texte::in_tagen(n)), "Saat bis Frühsommer und im Herbst"),
                    _ if b.wuchs >= 0.05 => {
                        (format!("{} {}", (welt.garben(b.ort)) as i32, texte::in_tagen(welt.ernte_in())), "Die nächste Ernte, wenn der Acker gut gepflegt wird")
                    }
                    _ => (format!("bis {:.0}", welt.garben(b.ort)), "So viel trägt der Boden hier im Jahr"),
                };
                z.add_child(&self.zahl(&wort, 18, false, mehr));
            }
            t.add_child(&z);
        }
        if let Some(z) = self.bullenzeile(welt, id) {
            t.add_child(&z);
        }
        if b.lager.summe() > 0 && b.art != Art::Wachturm {
            t.add_child(&self.lagerreihe(&b.lager, 5));
        }
        let mut z = self.zeile(6);
        if b.art.plan().haende > 0 && b.art != Art::Wachturm {
            for (x, n, wort) in [(Betrieb::Steht, "steht", "Steht still"), (Betrieb::Bedarf, "genug", "Arbeitet, bis genug da ist"), (Betrieb::Immer, "arbeitet", "Arbeitet immer")]
            {
                z.add_child(&self.wahlknopf(bild("lage", n), 46., b.betrieb == x, wort, Wunsch::Tu(Befehl::Betrieb(id, x))));
            }
        }
        if b.art == Art::Schmiede {
            z.add_child(&self.spalt(8.));
            z.add_child(&self.wahlknopf(ware(Ware::Werkzeug), 46., !b.waffen, "Werkzeug schmieden", Wunsch::Tu(Befehl::Waffen(id, false))));
            z.add_child(&self.wahlknopf(ware(Ware::Waffen), 46., b.waffen, "Waffen schmieden", Wunsch::Tu(Befehl::Waffen(id, true))));
        }
        if matches!(b.art, Art::Holzfaeller | Art::Foerster) {
            let an = s.modus == Modus::Revier(id);
            z.add_child(&self.spalt(8.));
            z.add_child(&self.knopf(bild("knopf", "karte"), 46., an, "Woanders im Wald arbeiten", Wunsch::Modus(if an { Modus::Schau } else { Modus::Revier(id) })));
        }
        if b.art != Art::Burg {
            z.add_child(&self.luft());
            if welt.wird_abgerissen(id) {
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, "Doch stehen lassen", Wunsch::Abriss(id)));
            } else {
                z.add_child(&self.knopf(bild("knopf", "abriss"), 46., s.frage == Some(id), "Dieses Haus abreißen", Wunsch::Abriss(id)));
            }
            // Above the buttons: the hammer stays under the mouse for the second click.
            if s.frage == Some(id) {
                t.add_child(&self.verlust(welt, id, false));
            }
            t.add_child(&z);
        } else {
            z.free();
        }
        Some(t)
    }
    /// What it will be good for, and what it costs from then on: a sign and a number each, the words under the mouse.
    fn wirkt(&self, was: &[Folge]) -> Gd<PanelContainer> {
        let mut z = self.zeile(5);
        z.add_child(&self.text("→", 22, false));
        for (i, f) in was.iter().enumerate() {
            if i > 0 {
                z.add_child(&self.spalt(3.));
            }
            z.add_child(&self.bild(bild(f.bild.0, f.bild.1), 28., &f.sagt));
            if !f.zahl.is_empty() {
                let mut l = self.zahl(&f.zahl, 17, false, &f.sagt);
                l.add_theme_color_override("font_color", if f.gut { GUT } else { SCHLECHT });
                z.add_child(&l);
            }
        }
        self.streifen(&z, false)
    }
    /// What tearing down costs and gives: heads that lose their roof, hands that lose their work, goods that come back.
    fn verlust(&self, welt: &Welt, id: u32, hell: bool) -> Gd<HBoxContainer> {
        let f = welt.abriss_folgen(id);
        let mut z = self.zeile(12);
        for (n, ordner, name, was) in [
            (f.leute, "knopf", "leute", "So viele verlieren ihr Dach"),
            (f.haende, "lage", "keinehand", "So viele verlieren ihre Arbeit"),
            (f.anbauten, "knopf", "bauen", "Das fällt mit"),
        ] {
            if n > 0 {
                let mut k = self.zeile(3);
                k.add_child(&self.bild(bild(ordner, name), 30., was));
                k.add_child(&self.zahl(&format!("−{n}"), 19, hell, was));
                z.add_child(&k);
            }
        }
        for (w, n) in f.zurueck.paare() {
            z.add_child(&self.posten_still(w, format!("+{n}"), 28., hell));
        }
        z
    }
    fn spalt(&self, px: f32) -> Gd<Control> {
        let mut l = Control::new_alloc();
        l.set_custom_minimum_size(Vector2::new(px, 0.));
        l.set_mouse_filter(MouseFilter::IGNORE);
        l
    }
    /// One of several that exclude each other: the others step back.
    fn wahlknopf(&self, t: Option<Gd<Texture2D>>, px: f32, an: bool, hinweis: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.knopf(t, px, an, hinweis, w);
        if !an {
            b.add_theme_color_override("icon_normal_color", Color::from_rgba(0.72, 0.66, 0.6, 0.85));
        }
        b
    }
    /// What was stolen last night and why it was so easy; each reason is the way to its cure.
    fn tatort(&self, welt: &Welt, x: &regeln::welt::Tat) -> Gd<PanelContainer> {
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("gesicht", "dieb"), 46., "Letzte Nacht war einer hier. Er hat nicht gefegt."));
        let p = self.posten(x.ware, format!("−{}", x.menge), 34., false);
        rot(&p);
        z.add_child(&p);
        z.add_child(&self.luft());
        let hell = |a: Art| Wunsch::Modus(Modus::Bau(if welt.erlaubt(a) { a } else { Art::Wohnhaus }));
        let wachen: Vec<u32> = welt.dorf().filter(|m| welt.ist_wache(m)).map(|m| m.id).collect();
        if x.warum.voll {
            z.add_child(&self.knopf(bild("grund", "vollesregal"), 46., false, texte::VOLL, hell(Art::Lager)));
        }
        if x.warum.dunkel {
            z.add_child(&self.knopf(bild("grund", "dunkel"), 46., false, texte::DUNKEL, hell(Art::Wachturm)));
        }
        if x.warum.unbewacht {
            let (tu, wort) = match welt.bau(x.bau).filter(|_| !wachen.is_empty()) {
                Some(b) => (Wunsch::Tu(Befehl::Wache(wachen, Some(b.tuer()))), format!("{} Klick stellt sie hierher.", texte::UNBEWACHT)),
                None => (hell(Art::Wachturm), texte::UNBEWACHT.to_string()),
            };
            z.add_child(&self.knopf(bild("grund", "unbewacht"), 46., false, &wort, tu));
        }
        self.streifen(&z, true)
    }
    /// Spears in the rack for the guards of a tower, and where the guards stand.
    fn wehr(&self, welt: &Welt, b: &regeln::bauen::Bau, modus: Modus) -> Gd<VBoxContainer> {
        let mut s = self.stapel(8);
        let mut z = self.zeile(8);
        let (da, soll) = (b.lager[Ware::Waffen].min(b.art.plan().haende as u16), b.art.plan().haende);
        let p = self.posten_still(Ware::Waffen, format!("{da}/{soll}"), 38., false);
        self.sag(&p.clone().upcast(), "Spieße für die Leute auf dem Turm. Wer keinen hat, kämpft mit dem Besen.");
        let bar = welt.unbewaffnet(b) > 0;
        if bar {
            knapp(&p);
        }
        z.add_child(&p);
        z.add_child(&self.luft());
        let ids: Vec<u32> = welt.leute.iter().filter(|m| m.arbeit == Some(b.id)).map(|m| m.id).collect();
        let alle = ids.clone();
        if welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.posten.is_some()) {
            z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, "Zurück auf die Runde", Wunsch::Tu(Befehl::Wache(ids, None))));
        }
        // Twice the weapons: a spear and a shirt of mail each.
        let ruestung = (b.lager[Ware::Waffen] as usize).saturating_sub(alle.len()).min(alle.len());
        if welt.bauten.iter().any(|x| x.art == Art::Schmiede && x.fertig()) || b.waffen {
            let text = format!("Helm und Kettenhemd für jeden. Der Schmied braucht dafür noch einmal so viel Eisen. {ruestung} von {} haben es an.", alle.len());
            if b.waffen || ruestung > 0 {
                let mut l = self.text(&format!("{ruestung}/{}", alle.len()), 18, false);
                l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                z.add_child(&l);
            }
            z.add_child(&self.knopf(bild("knopf", "helm"), 46., b.waffen, &text, Wunsch::Tu(Befehl::Waffen(b.id, !b.waffen))));
        }
        let an = modus == Modus::Posten(b.id);
        z.add_child(&self.knopf(bild("knopf", "wache"), 46., an, "Posten aufstellen: klick auf die Stelle", Wunsch::Modus(if an { Modus::Schau } else { Modus::Posten(b.id) })));
        s.add_child(&z);
        let n = rat::spiesse(welt).max(1);
        if bar || welt.bestellt[Ware::Waffen as usize] > 0 {
            if let Some(o) = self.bestellung(welt, Ware::Waffen, n) {
                s.add_child(&self.streifen(&o, bar));
            }
            if let Some(x) = welt.bauten.iter().find(|x| x.art == Art::Schmiede && x.fertig()) {
                let mut z = self.zeile(8);
                z.add_child(&self.knopf(bild("bau", "schmiede"), 46., x.waffen, "Der Schmied macht Waffen", Wunsch::Tu(Befehl::Waffen(x.id, !x.waffen))));
                for w in [Ware::Eisen, Ware::Brennholz] {
                    let p = self.posten(w, welt.gezaehlt(w)[0], 28., false);
                    if welt.gezaehlt(w)[0] == 0 {
                        knapp(&p);
                    }
                    z.add_child(&p);
                }
                s.add_child(&z);
            }
        }
        s
    }
    /// The way from the ring of poles to the castle of stone: a part for every rank, and what the next rank still asks for.
    fn burgweg(&self, welt: &Welt, stufe: usize) -> Gd<VBoxContainer> {
        use regeln::wunsch::Rang;
        let mut s = self.stapel(6);
        s.add_child(&self.titel("Der Weg zur Steinburg", 20, false));
        let mut z = self.zeile(6);
        for (i, art) in Art::BURG.into_iter().enumerate() {
            let rang = Rang::ALLE[i + 1];
            if i > 0 {
                z.add_child(&self.text("→", 18, false));
            }
            let wort = match i {
                i if i < stufe => format!("{}: steht", art.name()),
                _ if welt.rang >= rang => format!("{}: Die Steinmetze sind bereit", art.name()),
                _ => format!("{}: Sobald {} {} ist, kommen die Steinmetze", art.name(), welt.ortsname(), texte::rangwort(rang)),
            };
            let mut b = self.bild(bild("rang", &schluessel(rang.name())), if i == stufe { 58. } else { 44. }, &wort);
            b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            if i < stufe {
                let mut ja = self.bild(bild("knopf", "ja"), 22., "");
                ja.set_position(Vector2::new(24., 24.));
                b.add_child(&ja);
            } else if i > stufe {
                b.set_modulate(Color::from_rgba(1., 1., 1., 0.5));
            }
            z.add_child(&b);
        }
        s.add_child(&z);
        if (welt.rang as usize) <= stufe {
            let (art, rang) = (Art::BURG[stufe], Rang::ALLE[stufe + 1]);
            let mut k = self.zeile(8);
            k.add_child(&self.text(&format!("{} ab {}", art.name(), rang.name()), 18, false));
            k.add_child(&self.luft());
            s.add_child(&k);
            let mut k = self.zeile(12);
            for b in welt.bedingungen_fuer(rang, false).iter() {
                let (ordner, name, wort) = bedingung(b.was);
                let gut = b.ist >= b.soll;
                let zahl = if b.soll > 1. { format!("{:.0}/{:.0}", b.ist, b.soll) } else { format!("{:.0}/{:.0} %", b.ist * 100., b.soll * 100.) };
                let mut p = self.zeile(3);
                p.add_child(&self.bild(bild(ordner, name), 32., ""));
                if gut {
                    p.add_child(&self.bild(bild("knopf", "ja"), 22., ""));
                } else {
                    p.add_child(&self.text(&zahl, 17, false));
                }
                stumm(&p.clone().upcast());
                self.sag(&p.clone().upcast(), &if gut { format!("{wort}: geschafft") } else { format!("{wort}: {zahl}") });
                k.add_child(&p);
            }
            s.add_child(&k);
        }
        s
    }
    /// Somebody at the gate: who, what, how long, and yes or no.
    fn bittsteller(&self, welt: &Welt, x: &regeln::wunsch::Bitte) -> Gd<PanelContainer> {
        let mut v = self.stapel(6);
        let mut z = self.zeile(9);
        if let Some(m) = welt.wer(x.mensch) {
            z.add_child(&self.kopfknopf(m, 50., false, &x.name));
        }
        // The name beside the face: whoever moves in later is the one who asked.
        let mut wer = self.stapel(0);
        wer.set_h_size_flags(SizeFlags::EXPAND_FILL);
        wer.add_child(&self.titel(&x.name, 20, false));
        let mut satz = self.satz(&texte::bittet(welt, x), 17, 215.);
        satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
        wer.add_child(&satz);
        z.add_child(&wer);
        v.add_child(&z);
        let offen = x.stand == Stand::Offen;
        let mut z = self.zeile(8);
        let (ordner, name) = anliegen(x.was);
        z.add_child(&self.bild(bild(ordner, &name), 42., texte::bitte(x.was)));
        // How much it is, and how far it has got.
        let (da, soll) = welt.bitte_menge(x);
        if soll > 1 {
            z.add_child(&self.zahl(&if offen { format!("{soll}×") } else { format!("{da}/{soll}") }, 18, false, texte::bitte(x.was)));
        }
        z.add_child(&self.frist(welt, x));
        if x.lohn > 0 {
            z.add_child(&self.bild(bild("ware", "taler"), 24., "So viel legt die Familie zusammen, wenn du Wort hältst"));
            z.add_child(&self.zahl(&format!("+{}", x.lohn), 17, false, "So viel legt die Familie zusammen, wenn du Wort hältst"));
        }
        z.add_child(&self.luft());
        // Nobody can build a house yet: said before the promise, not after it.
        if let Some(a) = welt.fehlt_zum_haus().filter(|_| x.was == regeln::wunsch::Anliegen::Dach) {
            z.add_child(&self.bild(baubild(a), 34., &format!("Zuerst „{}“, dann können wir Häuser bauen", a.name())));
            z.add_child(&self.text("→", 20, false));
            z.add_child(&self.bild(baubild(Art::Wohnhaus), 34., "Ein Haus zu versprechen lohnt sich trotzdem: Die Zeit reicht."));
        }
        if offen {
            z.add_child(&self.knopf(
                bild("knopf", "ja"),
                46.,
                false,
                "Versprochen! Wer sein Wort bricht, hat morgen jemanden vor der Burg, der schimpft statt arbeitet.",
                Wunsch::Tu(Befehl::Versprich(x.id)),
            ));
            z.add_child(&self.knopf(bild("knopf", "nein"), 46., false, "Nein. Das gibt lange Gesichter", Wunsch::Tu(Befehl::Ablehnen(x.id))));
        } else {
            if x.besorgt {
                z.add_child(&self.bild(bild("knopf", "ja"), 30., "Liegt bereit. Dein Wort ist so gut wie gehalten"));
            }
            if let Some(r) = rat::fuer_anliegen(welt, x.was, x.haushalt) {
                z.add_child(&self.hilfe(&r, 46.));
            }
        }
        v.add_child(&z);
        let mut r = self.rahmen("sprechblase", 7.);
        r.add_child(&v);
        r
    }
    fn haushalt(&self, welt: &Welt, h: &regeln::welt::Haushalt) -> Gd<VBoxContainer> {
        let mut s = self.stapel(6);
        s.add_child(&self.familienkopf(h));
        let mut z = self.zeile(3);
        for m in welt.leute.iter().filter(|m| m.haushalt == h.id && m.tot.is_none()) {
            z.add_child(&self.kopfknopf(m, 43., false, &m.name));
        }
        if let Some(k) = &h.kind {
            z.add_child(&self.bild(bild("grund", "wiege"), 40., &format!("{}. Kann noch nichts, das aber laut.", k.name)));
        }
        s.add_child(&z);
        s.add_child(&self.gruende(h));
        s
    }
    /// Name and mood, and what weighs on the whole house.
    fn familienkopf(&self, h: &regeln::welt::Haushalt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(7);
        z.add_child(&self.titel(&h.name, 21, false));
        if h.trauer > 0.1 {
            z.add_child(&self.bild(bild("grund", "trauer"), 32., "Hier wird getrauert"));
        }
        if h.koffer {
            z.add_child(&self.bild(bild("grund", "koffer"), 30., "Packt die Koffer. Satt und warm hilft noch."));
        }
        z.add_child(&self.luft());
        let mut b = self.balken((h.laune + 1.) / 2., 74., 12., launenfarbe(h.laune));
        self.sag(&b.clone().upcast(), "Stimmung der Familie. Darunter steht, woher sie kommt.");
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&b);
        z
    }
    /// What lifts the mood and what presses it down, the strongest first.
    fn gruende(&self, h: &regeln::welt::Haushalt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let mut g = h.gruende.clone();
        g.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (was, wie) in g.into_iter().take(5) {
            let mut p = self.stapel(0);
            p.add_child(&self.bild(bild("grund", &grund(was)), 36., ""));
            let n = (wie * 50.).round() as i32;
            let mut l = self.text(&if n < 0 { format!("−{}", -n) } else { format!("+{n}") }, 16, false);
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            l.add_theme_color_override("font_color", if wie > 0. { GUT } else { SCHLECHT });
            p.add_child(&l);
            self.sag(&p.clone().upcast(), texte::grund(was));
            z.add_child(&p);
        }
        z
    }
    fn menschentafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let m = welt.wer(id)?;
        let mut t = self.stapel(11);
        let mut r = self.stapel(8);
        let mut z = self.zeile(8);
        let arbeit = m.arbeit.and_then(|a| welt.bau(a));
        let wort = match (m.rolle, arbeit) {
            (Rolle::Dorf, Some(b)) => {
                z.add_child(&self.knopf(baubild(b.art), 44., false, "Zum Arbeitsplatz", Wunsch::Wahl(Wahl::Bau(b.id))));
                b.art.name()
            }
            (Rolle::Dorf, None) if m.wer == regeln::leute::Wer::Kind => "Kind",
            (Rolle::Dorf, None) => "Baut und trägt",
            (Rolle::Haendler(h), _) => {
                if welt.haendler.iter().any(|x| x.id == h && x.gast == regeln::markt::Gast::Tuchhaendlerin) {
                    "Händlerin"
                } else {
                    "Händler"
                }
            }
            (Rolle::Raeuber(b), _) => {
                if welt.banden.iter().any(|x| x.id == b && x.dieb) {
                    "Beruflich unterwegs"
                } else {
                    "Räuber"
                }
            }
            (Rolle::Fremder, _) if m.gesicht == regeln::bulle::KOPF => "Viehhändler",
            (Rolle::Fremder, _) if welt.ist_meister(m.id) => {
                if m.wer == regeln::leute::Wer::Frau {
                    "Baumeisterin"
                } else {
                    "Baumeister"
                }
            }
            (Rolle::Fremder, _) => "Nicht von hier",
        };
        z.add_child(&self.text(wort, 18, false));
        // Mood works: whoever is content gets more done.
        let lust = ((welt.arbeitslust(m) - 1.) * 100.).round() as i32;
        if arbeit.is_some() && m.rolle == Rolle::Dorf && lust != 0 {
            let mut l = self.text(&if lust > 0 { format!("+{lust} %") } else { format!("−{} %", -lust) }, 16, false);
            l.add_theme_color_override("font_color", if lust > 0 { GUT } else { SCHLECHT });
            self.sag(
                &l.clone().upcast(),
                if lust > 0 { "Schafft mehr am Tag, weil daheim die Stimmung gut ist" } else { "Schafft weniger am Tag, weil daheim die Stimmung schlecht ist" },
            );
            z.add_child(&l);
        }
        r.add_child(&z);
        if let Some(b) = texte::beiname(m.siege, m.id).filter(|_| m.rolle == Rolle::Dorf) {
            r.add_child(&self.satz(b, 15, 230.));
        }
        let heim = welt.haushalt(m.haushalt).filter(|_| m.rolle == Rolle::Dorf);
        let mut z = self.zeile(8);
        if let Some((w, n)) = m.traegt {
            z.add_child(&self.posten(w, n, 32., false));
        }
        if m.krank {
            z.add_child(&self.bild(bild("grund", "krank"), 34., "Krank. Essen und Wärme helfen."));
        }
        if let Some(k) = heim.and_then(|h| h.kind.as_ref()).filter(|_| welt.traegt_kind(m)) {
            z.add_child(&self.bild(bild("grund", "wiege"), 34., &format!("{} schläft auf dem Rücken. Bitte leise.", k.name)));
        }
        if welt.liegt_im_sterben(m) {
            z.add_child(&self.bild(bild("grund", "trauer"), 34., "Alt und müde. Dagegen hilft nichts, und das ist in Ordnung."));
        }
        if heim.is_some_and(|h| h.trauer > 0.1) {
            z.add_child(&self.bild(bild("grund", "trauer"), 34., "Trauert. Das braucht ein paar Tage."));
        }
        if arbeit.and_then(|b| b.lehre).is_some_and(|l| l.0 == id && welt.tag() < l.1 + 2) {
            z.add_child(&self.bild(bild("grund", "lehrling"), 34., LEHRLING));
        }
        if let Some(b) = arbeit.filter(|b| b.art == Art::Wachturm) {
            let _ = b;
            let hat = welt.bewaffnet(m);
            let mut p = self.bild(ware(Ware::Waffen), 34., if hat { "Hat einen Spieß und weiß, wo vorne ist" } else { "Hat keinen Spieß. Der Turm zeigt, woher einer kommt." });
            if !hat {
                p.set_self_modulate(Color::from_rgba(1., 1., 1., 0.55));
                fehlzeichen(&p.clone().upcast(), 34.);
            }
            z.add_child(&p);
        }
        if z.get_child_count() > 0 {
            r.add_child(&z);
        } else {
            z.free();
        }
        t.add_child(&self.kopf(gesicht(m), &r));
        if let Some(z) = welt.baumeister.da.as_ref().filter(|g| g.mensch == id).and_then(|_| self.meisterzeile(welt, None, false)) {
            t.add_child(&z);
        }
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
            z.add_child(&self.bauknopf(welt, a, 66., false, rat::baue(a)));
            z.add_child(&self.text(a.name(), 20, false));
            s.add_child(&z);
            r.add_child(&s);
            t.add_child(&r);
            return Some(t);
        }
        if let Some(g) = welt.gehoertes().filter(|g| g.mensch == id) {
            t.add_child(&self.klatsch(welt, g, s.modus));
            return Some(t);
        }
        if let Rolle::Haendler(_) = m.rolle {
            if let Some(h) = welt.haendler.iter().find(|h| m.rolle == Rolle::Haendler(h.id)) {
                t.add_child(&self.satz(texte::haendler(h.gast, welt.tag()), 17, 290.));
                // What lies on his wagon, each with a word on what it is good for.
                let mut z = self.zeile(9);
                for &(w, _) in h.gast.bringt().iter().filter(|x| h.wagen[x.0] > 0) {
                    z.add_child(&self.posten(w, h.wagen[w], 32., false));
                }
                t.add_child(&z);
            }
            t.add_child(&self.wortknopf("Handeln", 260., Wunsch::Blatt(Some(Blatt::Markt))));
            return Some(t);
        }
        if let Some(z) = self.diebestafel(welt, m) {
            t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
            t.add_child(&z);
            return Some(t);
        }
        if let Rolle::Raeuber(b) = m.rolle
            && m.gegner.is_none()
            && let Some(x) = self.beutetafel(welt, b)
        {
            t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
            t.add_child(&x);
            return Some(t);
        }
        // Who fights has no time for the weather.
        if welt.alarm() && welt.ist_wache(m) || m.wund > 0 || m.gegner.is_some() {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(
                bild("grund", if m.wund > 0 { "krank" } else { "sicher" }),
                34.,
                if m.wund > 0 { "Verwundet. Ein Tag im Bett, dann geht es wieder." } else { "So viel geht noch" },
            ));
            z.add_child(&self.balken(m.leben.max(0.), 150., 15., if m.leben < 0.45 { KNAPP } else { WEISS }));
            if let Some(g) = m.gegner.or(m.ziel).and_then(|g| welt.wer(g)) {
                z.add_child(&self.bild(bild("gesicht", "raeuber"), 38., "Der Gegner"));
                z.add_child(&self.balken(g.leben.max(0.), 60., 11., KNAPP));
            }
            t.add_child(&z);
            if m.wund == 0 {
                t.add_child(&self.satz(texte::im_kampf(m.id), 17, 290.));
                return Some(t);
            }
        }
        t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
        if let Some(h) = heim {
            let mut z = self.zeile(8);
            if let Some(b) = h.haus {
                z.add_child(&self.knopf(bild("bau", "wohnhaus"), 44., false, "Nach Hause", Wunsch::Wahl(Wahl::Bau(b))));
            }
            let mut k = self.familienkopf(h);
            k.set_h_size_flags(SizeFlags::EXPAND_FILL);
            z.add_child(&k);
            t.add_child(&z);
            t.add_child(&self.gruende(h));
        }
        if m.tauglich() && m.rolle == Rolle::Dorf {
            let mut z = self.zeile(6);
            let an = s.modus == Modus::Versetzen(id);
            z.add_child(&self.knopf(
                bild("knopf", "leute"),
                48.,
                an,
                "Wo soll die Arbeit weitergehen? Klick aufs Haus. Ohne diesen Knopf geht es mit Rechtsklick.",
                Wunsch::Modus(if an { Modus::Schau } else { Modus::Versetzen(id) }),
            ));
            if m.arbeit.is_some() {
                z.add_child(&self.knopf(bild("lage", "steht"), 48., false, "Freistellen. Baut und trägt dann.", Wunsch::Tu(Befehl::Umsetzen { mensch: id, bau: None })));
            }
            if m.posten.is_some() && welt.ist_wache(m) {
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 48., false, "Zurück auf die Runde", Wunsch::Tu(Befehl::Wache(vec![id], None))));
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
                let Some(m) = welt.wer(m) else { continue };
                let mut z = self.zeile(8);
                z.add_child(&self.kopfknopf(m, 46., false, &m.name));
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
        for (k, wort) in texte::antworten(welt, v, zweiter) {
            let mut z = self.zeile(8);
            let mut b = self.wortknopf(&wort, 186., Wunsch::Tu(Befehl::Entscheide(k)));
            b.set_disabled(!welt.wahl_moeglich(k));
            z.add_child(&b);
            // Who begins earlier tomorrow, and at what.
            if v.was == Sache::Morgenplan {
                let was = format!("Fangen morgen früh über eine Stunde eher an: {}", ["alle im Wald", "alle, die Essen holen", "alle auf dem Bau"][k as usize % 3]);
                for (o, n) in [("zeit", "sonnenuhr"), [("ware", "stamm"), ("ware", "fisch"), ("knopf", "bauen")][k as usize % 3]] {
                    z.add_child(&self.bild(bild(o, n), 32., &was));
                }
            }
            // What it costs and brings, as far as anybody can know.
            for (zug, sicher) in welt.zuege(v, k) {
                let (bild, n, satz) = match zug {
                    regeln::dank::Zug::Taler(n) => (bild("ware", "taler"), n, "Taler"),
                    regeln::dank::Zug::Ware(w, n) => (ware(w), n, w.name()),
                    regeln::dank::Zug::Kopf(n) => (bild("knopf", "leute"), n, "Isst mit und packt mit an"),
                };
                z.add_child(&self.bild(bild, 28., satz));
                let zahl = format!("{}{}{}", if n > 0 { "+" } else { "−" }, n.abs(), if sicher { "" } else { "?" });
                let mut l = self.text(&zahl, 18, false);
                l.add_theme_color_override("font_color", if n > 0 { GUT } else { SCHLECHT });
                z.add_child(&l);
            }
            z.add_child(&self.luft());
            self.nachhall(welt, v, k, &mut z);
            t.add_child(&z);
        }
        r.add_child(&t);
        Some(r)
    }
    /// Four chambers and who sleeps there, what the nights have brought, and what is in the pot.
    fn kammern(&self, welt: &Welt, t: &mut Gd<VBoxContainer>) {
        let mut z = self.zeile(9);
        for k in 0..4 {
            let gast = welt.herberge.zimmer.iter().find(|x| x.kammer == k).and_then(|x| welt.wer(x.mensch));
            match gast {
                Some(m) => {
                    let mut v = self.stapel(2);
                    v.add_child(&self.medaillon(gesicht(m), 52., false, &m.name, Wunsch::Wahl(Wahl::Mensch(m.id))));
                    let mut l = self.zeile(2);
                    // A master has his bed for nothing, that was the bargain.
                    if welt.ist_meister(m.id) {
                        z.add_child(&v);
                        l.free();
                        continue;
                    }
                    l.add_child(&self.bild(bild("ware", "taler"), 18., "So viel zahlt der Gast in der Früh"));
                    l.add_child(&self.zahl(&welt.zeche(m).to_string(), 16, false, "So viel zahlt der Gast in der Früh"));
                    v.add_child(&l);
                    z.add_child(&v);
                }
                None => {
                    let mut p = self.bild(bild("bau", "gaestekammer"), 46., "Eine Kammer ist frei");
                    p.set_modulate(Color::from_rgba(0.4, 0.38, 0.36, 0.4));
                    z.add_child(&p);
                }
            }
        }
        t.add_child(&z);
        let h = &welt.herberge;
        let mut z = self.zeile(9);
        z.add_child(&self.bild(bild("ware", "taler"), 28., "Das hat das Haus bisher eingebracht"));
        z.add_child(&self.zahl(&format!("+{}", h.verdient), 21, false, "Das hat das Haus bisher eingebracht"));
        z.add_child(&self.zahl(&format!("{} {}", h.naechte, if h.naechte == 1 { "Nacht" } else { "Nächte" }), 17, false, "So oft hat hier jemand geschlafen"));
        t.add_child(&z);
        if let Some(b) = welt.bauten.iter().find(|b| b.art == Art::Gaestehaus) {
            t.add_child(&self.wirtstisch(welt, b));
        }
    }
    /// Where the thalers can go: what is being built, and at most two offers with price and effect as signs.
    fn vorhaben(&self, welt: &Welt, t: &mut Gd<VBoxContainer>) {
        use regeln::vorhaben::Vorhaben as V;
        for b in welt.bauten.iter().filter(|b| b.art.vorhaben() && !b.fertig()) {
            if b.kirche.is_some() && b.stufe > 0 {
                // One line for all of it; the rest is asked at the church.
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
                z.add_child(&self.kirchenteile(b, 26.));
                t.add_child(&z);
                continue;
            }
            let mut z = self.zeile(9);
            z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
            let fehlt = b.posten().iter().map(|p| p.0).find(|&w| b.fehlt(w) > 0).filter(|_| welt.baustoff_fehlt(b));
            z.add_child(&self.balken(b.fortschritt, if fehlt.is_some() { 150. } else { 190. }, 14., WEISS));
            z.add_child(&self.zahl(&format!("{:.0} %", b.fortschritt * 100.), 16, false, "So viel steht schon"));
            if let Some(w) = fehlt {
                let p = self.posten_still(w, b.fehlt(w), 28., false);
                knapp(&p);
                z.add_child(&p);
            }
            t.add_child(&z);
        }
        if let Some(z) = self.meisterzeile(welt, None, true) {
            t.add_child(&z);
        }
        for v in welt.vorhaben() {
            let preis = welt.vorhaben_preis(v);
            let reich = welt.taler >= preis;
            let mut z = self.zeile(9);
            let (mut b, wirkt): (_, &[(&str, &str, &str)]) = match v {
                V::Bau(a) => (
                    self.bauknopf(
                        welt,
                        a,
                        58.,
                        false,
                        if reich { Wunsch::Modus(Modus::Bau(a)) } else { Wunsch::Sag(format!("{}: {} von {preis} Talern sind da.", a.name(), welt.taler)) },
                    ),
                    match a {
                        Art::Brunnenhaus => &[("ware", "brot", "Brot schneller fertig"), ("ware", "bier", "Bier schneller fertig"), ("grund", "krank", "Seltener krank")],
                        Art::Stadtkirche => &[
                            ("grund", "dank", "Hebt die Laune im Dorf"),
                            ("gesicht", "fremd_pilger", "Pilger kommen und lassen etwas da"),
                            ("grund", "sicher", "Zuflucht für die Kinder"),
                            ("rang", "reichsstadt", "Ohne Kirche keine Reichsstadt"),
                        ],
                        Art::Glockenturm => &[("knopf", "markt", "Händler nehmen 2 Fuhren mehr, ehe der Preis fällt"), ("ware", "taler", "Am Markttag bleibt mehr hängen")],
                        Art::Gaestehaus => &[
                            ("ware", "taler", "Jeder Gast zahlt sein Bett, mit Abendbrot mehr"),
                            ("knopf", "markt", "Händler handeln einen zweiten Tag"),
                            ("knopf", "klatsch", "Gäste bringen Neuigkeiten"),
                        ],
                        _ => &[("knopf", "markt", "Ein zweiter Jahrmarkt im Frühling"), ("grund", "fest", "Mit Fest am Abend")],
                    },
                ),
                V::Kirchweih => {
                    let kurz = "Kirchweih: Spielleute, Tanz und Gäste von überall. Wer uns am wenigsten mag, sitzt vorn.";
                    let tu = if reich { Wunsch::Tu(Befehl::Kirchweih) } else { Wunsch::Sag(format!("Die Spielleute wollen {preis} Taler. Da sind {}.", welt.taler)) };
                    let mut alle: &[(&str, &str, &str)] = &[("grund", "fest", "Drei Tage gute Laune"), ("grund", "wort", "Ein Nachbar denkt besser von uns")];
                    if welt.rang < regeln::wunsch::Rang::Marktflecken {
                        alle = &alle[..1];
                    }
                    (self.knopf(bild("knopf", "fest"), 58., false, kurz, tu), alle)
                }
                V::Zuchtbulle => {
                    let kurz = "Zuchtbulle: steht auf der Weide, Launen inklusive. Ein Hirte hält ihn bei Laune.";
                    let tu = if reich { Wunsch::Tu(Befehl::Zuchtbulle) } else { Wunsch::Sag(format!("Viehhändler Zupf will {preis} Taler. Da sind {}.", welt.taler)) };
                    (
                        self.medaillon(bild("gesicht", "bulle"), 58., false, kurz, tu),
                        &[
                            ("gesicht", "kalb", "Die Kühe der Bauernhöfe kalben. Am Markttag kauft ein Händler die großen Kälber."),
                            ("ware", "taler", "20 Taler für jedes Kalb"),
                            ("ware", "wolle", "Sein Mist macht das Gras fett: zwei Bündel Wolle mehr im Jahr"),
                        ],
                    )
                }
            };
            if !reich {
                self.matt(&mut b);
            }
            z.add_child(&b);
            z.add_child(&self.bild(bild("ware", "taler"), 28., "Kostet Taler"));
            let mut l = self.zahl(&if reich { preis.to_string() } else { format!("{}/{preis}", welt.taler.max(0)) }, 21, false, "So viele Taler will der Meister dafür");
            if !reich {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            z.add_child(&l);
            z.add_child(&self.text("→", 24, false));
            for (o, n, sagt) in wirkt {
                z.add_child(&self.bild(bild(o, n), 34., sagt));
            }
            t.add_child(&self.streifen(&z, false));
        }
    }
    /// The bull of this pasture: his mood, his calves and what they have brought.
    fn bullenzeile(&self, welt: &Welt, id: u32) -> Option<Gd<PanelContainer>> {
        use regeln::bulle::{Lage, NAMEN, REIF};
        let b = welt.vieh.bulle.as_ref().filter(|b| b.weide == id)?;
        let mut z = self.zeile(9);
        let name = NAMEN[b.name as usize % NAMEN.len()];
        let [x, y] = b.gang.ort;
        z.add_child(&self.medaillon(bild("gesicht", "bulle"), 56., false, &format!("{name}. Antippen: hinschauen"), Wunsch::Zeig([x, y])));
        let allein = welt.haende(id) == 0;
        let los = b.lage == Lage::Los;
        let sagt = if los {
            "Unterwegs. Er kommt wieder, wenn er alles gesehen hat."
        } else if allein {
            "Ohne Hirten wird ihm fünfmal so schnell langweilig"
        } else {
            "Ist der Balken leer, büxt er aus."
        };
        let laune = if los { 0. } else { 1. - b.unruhe.clamp(0., 1.) };
        z.add_child(&self.messer(laune.max(0.03), 96., 13., if laune < 0.3 { Color::from_rgb(1.7, 0.45, 0.4) } else { Color::from_rgb(1.2, 1., 0.5) }, sagt));
        if allein {
            z.add_child(&self.bild(bild("lage", "keinehand"), 30., sagt));
            let mut l = self.zahl(&format!("×{}", regeln::bulle::ALLEIN), 18, false, sagt);
            l.add_theme_color_override("font_color", SCHLECHT);
            z.add_child(&l);
        }
        let gross = welt.vieh.kaelber.iter().filter(|k| welt.tag() >= k.tag + REIF).count();
        z.add_child(&self.bild(bild("gesicht", "kalb"), 40., "Kälber, höchstens drei. Jeder Bauernhof hat Kühe für ihn."));
        z.add_child(&self.zahl(&format!("{}/3", welt.vieh.kaelber.len()), 19, false, &format!("Groß genug für den Händler: {gross}")));
        z.add_child(&self.bild(bild("ware", "taler"), 26., "Für Kälber bekommen"));
        z.add_child(&self.zahl(&format!("+{}", welt.vieh.verdient), 19, false, "Für Kälber bekommen"));
        Some(self.streifen(&z, los))
    }
    /// The travelling master: what he costs and does, or that he is here. With `bau` only if it is about this site,
    /// without `kopf` where his face is already to be seen.
    fn meisterzeile(&self, welt: &Welt, bau: Option<u32>, kopf: bool) -> Option<Gd<PanelContainer>> {
        use regeln::meister::{HANDGELD, MEISTER, Phase, TAGELOHN};
        let da = welt.baumeister.da.as_ref();
        let angebot = welt.meister_angebot().filter(|(_, id)| bau.is_none_or(|b| b == *id));
        // Nothing to say: then no row either, for nobody would ever free it.
        if da.map_or(angebot.is_none(), |g| welt.wer(g.mensch).is_none() || bau.is_some_and(|b| b != g.bau)) {
            return None;
        }
        let mut z = self.zeile(9);
        let taler = |s: &Self| s.bild(bild("ware", "taler"), 28., "Kostet Taler");
        let wirkt = |s: &Self, z: &mut Gd<HBoxContainer>, wer: u8| {
            z.add_child(&s.bild(bild("knopf", "tempo2"), 34., "Wo er danebensteht, geht es doppelt so schnell"));
            z.add_child(&s.bild(
                bild("bau", &format!("zierde{wer}")),
                38.,
                &format!("Zum Abschied: {}. Hübsche Dächer locken Reisende und heben die Laune.", texte::schmuckname(wer)),
            ));
        };
        if let Some(g) = da {
            let m = welt.wer(g.mensch)?;
            if kopf {
                z.add_child(&self.kopfknopf(m, 52., false, &m.name));
            }
            if g.phase == Phase::Baut {
                z.add_child(&taler(self));
                let mut l = self.zahl(&format!("−{TAGELOHN}"), 19, false, "Jeden Morgen, solange der Bau dauert. Ohne Lohn geht er.");
                if welt.taler < TAGELOHN {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
            }
            if let Some(b) = welt.bau(g.bau).filter(|_| bau.is_none()) {
                z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
            }
            wirkt(self, &mut z, g.wer);
            return Some(self.streifen(&z, false));
        }
        let (wer, id) = angebot?;
        let (name, reich) = (MEISTER[wer as usize].0, welt.taler >= HANDGELD);
        let tu = if reich { Wunsch::Tu(Befehl::Baumeister) } else { Wunsch::Sag(format!("{name} will {HANDGELD} Taler Handgeld. Da sind {}.", welt.taler)) };
        let mut kopf = self.medaillon(bild("gesicht", &texte::meisterbild(wer)), 58., false, &format!("{name} kommt mit Karren und treibt den Bau an. Ein Bett ist frei."), tu);
        if !reich {
            self.matt(&mut kopf);
        }
        z.add_child(&kopf);
        z.add_child(&taler(self));
        let mut l = self.zahl(&if reich { HANDGELD.to_string() } else { format!("{}/{HANDGELD}", welt.taler.max(0)) }, 21, false, "Handgeld, sofort");
        if !reich {
            l.add_theme_color_override("font_color", SCHLECHT);
        }
        z.add_child(&l);
        z.add_child(&self.zahl(&format!("+{TAGELOHN}"), 17, false, "Jeden Morgen dazu, solange der Bau dauert"));
        z.add_child(&self.text("→", 24, false));
        if let Some(b) = welt.bau(id).filter(|_| bau.is_none()) {
            z.add_child(&self.knopf(baubild(b.art), 40., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
        }
        wirkt(self, &mut z, wer);
        Some(self.streifen(&z, false))
    }
    /// The six parts of the church in their order: what stands, what is being built, what is still to come.
    fn kirchenteile(&self, b: &regeln::bauen::Bau, px: f32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(4);
        let Some(k) = &b.kirche else { return z };
        for (i, a) in k.folge().into_iter().enumerate() {
            let (da, dran) = (i < b.stufe as usize, i == b.stufe as usize);
            let mut v = self.stapel(3);
            let mut p = self.bild(bild("bau", kirchenbild(a)), px, texte::kirchenteil(a).0);
            if !da {
                p.set_modulate(if dran { Color::from_rgba(1., 1., 1., 0.75) } else { Color::from_rgba(0.4, 0.38, 0.36, 0.4) });
            }
            v.add_child(&p);
            v.add_child(&self.balken(
                if da {
                    1.
                } else if dran {
                    b.fortschritt
                } else {
                    0.
                },
                px,
                7.,
                if da { GUT } else { WEISS },
            ));
            z.add_child(&v);
        }
        z
    }
    /// The church: how far it is, what the master wants to know, who is at work, and what it already does for us.
    fn kirchentafel(&self, welt: &Welt, b: &regeln::bauen::Bau, s: Stand2) -> Gd<VBoxContainer> {
        use regeln::kirche::Abschnitt as A;
        let k = b.kirche.as_ref().unwrap();
        let mut t = self.stapel(11);
        let mut r = self.stapel(7);
        let baut = b.kirche_baut();
        if let Some(a) = b.abschnitt() {
            let mut z = self.zeile(8);
            // Before the third part he has not decided himself which it will be.
            z.add_child(&self.titel(if baut || b.stufe != 3 { texte::kirchenteil(a).0 } else { "Turm oder Dach?" }, 21, false));
            z.add_child(&self.luft());
            if baut {
                z.add_child(&self.zahl(&format!("{:.0} %", b.fortschritt * 100.), 17, false, "So viel steht schon"));
            }
            r.add_child(&z);
        } else {
            r.add_child(&self.zahl(
                &format!("{} Tage, {} Taler", k.fertig.saturating_sub(k.beginn).max(1), k.gekostet),
                18,
                false,
                "So lange hat es gedauert, so viel hat es gekostet",
            ));
        }
        r.add_child(&self.kirchenteile(b, 33.));
        t.add_child(&self.kopf(baubild(b.art), &r));
        let angebot = welt.kirchenangebot();
        if !angebot.is_empty() {
            let mut rahmen = self.rahmen("sprechblase", 10.);
            let mut v = self.stapel(8);
            let mut z = self.zeile(9);
            if let Some(m) = k.wer.and_then(|w| welt.wer(w)) {
                z.add_child(&self.kopfknopf(m, 54., false, &m.name));
            }
            let mut satz = self.satz(texte::baumeister(b), 17, 222.);
            satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
            z.add_child(&satz);
            v.add_child(&z);
            if k.kasten > 0 {
                let mut z = self.zeile(7);
                let was = "Von den Leuten gesammelt. Ist schon abgezogen";
                z.add_child(&self.bild(bild("knopf", "leute"), 27., was));
                z.add_child(&self.bild(bild("ware", "taler"), 25., was));
                z.add_child(&self.zahl(&format!("−{}", k.kasten), 18, false, was));
                v.add_child(&z);
            }
            for (wahl, preis) in angebot {
                let reich = welt.taler >= preis;
                let (wort, folgen) = texte::kirchenwahl(wahl);
                let mut z = self.zeile(7);
                let mut knopf = self.schalter(wort, 158., s.will == Some(Vorsatz::Kirche(wahl)), "", Wunsch::Tu(Befehl::Kirche(wahl)));
                knopf.set_disabled(!reich);
                z.add_child(&knopf);
                z.add_child(&self.bild(bild("ware", "taler"), 25., "Die Rate für diesen Teil"));
                let mut l = self.zahl(&if reich { preis.to_string() } else { format!("{}/{preis}", welt.taler.max(0)) }, 18, false, "Die Rate für diesen Teil");
                if !reich {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
                for (o, n, sagt) in folgen {
                    z.add_child(&self.bild(bild(o, n), 27., sagt));
                }
                v.add_child(&z);
            }
            rahmen.add_child(&v);
            t.add_child(&rahmen);
        }
        if baut {
            let mut z = self.raster(3, 12);
            for &(w, n) in b.posten().iter() {
                let da = b.verbaut[w] + b.lager[w];
                let p = self.posten(w, format!("{da}/{n}"), 32., false);
                if da < n && welt.gezaehlt(w)[0] == 0 {
                    knapp(&p);
                }
                z.add_child(&p);
            }
            t.add_child(&z);
            if let Lage::WartetBau(w) = welt.lage(b.id)
                && let Some(h) = rat::abhilfe(welt, w, 4, 2).filter(|_| welt.baustoff_fehlt(b))
            {
                let mut z = self.zeile(8);
                z.add_child(&self.bild(ware(w), 34., &texte::ware(w)));
                z.add_child(&self.text("fehlt", 18, false));
                z.add_child(&self.luft());
                z.add_child(&self.hilfe(&h, 46.));
                t.add_child(&z);
            }
            t.add_child(&self.haendereihe(welt, b.id, s.modus, 33.));
        }
        if b.nutzt() {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(bild("grund", "dank"), 30., "Wer hier vorbeigeht, geht gerader. Alle sind besser gelaunt"));
            if b.nutzbar() {
                z.add_child(&self.bild(bild("grund", "sicher"), 30., "Dicke Mauern: Wenn Räuber kommen, laufen die Kinder hierher"));
            }
            if b.steht(A::Glocken) {
                z.add_child(&self.bild(bild("bau", "glockenturm"), 30., "Läutet um sechs, um zwölf und um sechs. Und wenn Räuber kommen"));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("gesicht", "fremd_pilger"), 30., "So viele Pilger waren schon da"));
            z.add_child(&self.zahl(&k.kamen.to_string(), 18, false, "So viele Pilger waren schon da"));
            z.add_child(&self.bild(bild("ware", "taler"), 26., "So viel lag im Kasten an der Tür"));
            z.add_child(&self.zahl(&format!("+{}", k.opfer), 18, false, "So viel lag im Kasten an der Tür"));
            t.add_child(&z);
        }
        if !b.fertig() {
            let mut z = self.zeile(8);
            if baut {
                z.add_child(&self.knopf(bild("knopf", "zuerst"), 46., welt.zuerst == Some(b.id), "Diese Baustelle zuerst", Wunsch::Tu(Befehl::Zuerst(b.id))));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("ware", "taler"), 24., "So viel hat sie bisher gekostet"));
            z.add_child(&self.zahl(&k.gekostet.to_string(), 17, false, "So viel hat sie bisher gekostet"));
            if b.stufe == 0 {
                z.add_child(&self.knopf(bild("knopf", "abriss"), 46., false, "Doch nicht. Taler und Holz kommen zurück", Wunsch::Abriss(b.id)));
            }
            t.add_child(&z);
        }
        t
    }
    /// The three lords and what they think of us, and what we have promised one of them.
    fn nachbarn(&self, welt: &Welt) -> Gd<VBoxContainer> {
        use regeln::herren::{Herr, SCHICKT, SCHUETZT, Ziel};
        let mut t = self.stapel(8);
        let mut z = self.zeile(12);
        for h in Herr::ALLE {
            let g = welt.herren.gunst[h as usize];
            let mut s = self.stapel(3);
            s.set_custom_minimum_size(Vector2::new(104. * SCHRIFT.get(), 0.));
            let mut k = self.zeile(5);
            k.add_child(&self.bild(bild("grund", WAPPEN[h as usize]), 26., ""));
            k.add_child(&self.text(h.name(), 16, false));
            s.add_child(&k);
            s.add_child(&self.balken(g.max(0) as f32 / 5., 92., 10., if g < 0 { SCHLECHT } else { WEISS }));
            let was = match g {
                ..0 => "Beleidigt. Hilf beim nächsten Mal.",
                0 => "Kennt uns kaum",
                _ if g >= SCHUETZT => "Schickt Familien und hält seine Räuber daheim",
                _ if g >= SCHICKT => "Schickt uns Familien",
                _ => "Grüßt schon",
            };
            self.sag(&s.clone().upcast(), &format!("{}: {g} von 5. {was}", h.name()));
            z.add_child(&s);
        }
        t.add_child(&z);
        if let Some(a) = &welt.herren.auftrag {
            let mut z = self.zeile(8);
            let (ordner, name) = match a.ziel {
                Ziel::Waren(w, _) => ("ware", schluessel(w.name())),
                Ziel::Fest => ("knopf", "fest".into()),
                Ziel::Lager(_) => ("knopf", "wache".into()),
                Ziel::Burg(_) => ("bau", "burg".into()),
            };
            z.add_child(&self.bild(bild(ordner, &name), 38., &texte::herrenwunsch(welt, a)));
            if let Ziel::Waren(_, n) = a.ziel {
                z.add_child(&self.balken(a.gebracht as f32 / n as f32, 90., 12., WEISS));
                z.add_child(&self.zahl(&format!("{}/{n}", a.gebracht), 17, false, "So viel liegt schon vor der Burg"));
            } else {
                z.add_child(&self.text(a.herr.name(), 17, false));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("lage", "wartet"), 26., "So lange haben wir Zeit"));
            z.add_child(&self.zahl(&texte::in_tagen(a.bis.saturating_sub(welt.tag())), 17, false, "So lange haben wir Zeit"));
            z.add_child(&self.bild(bild("ware", "taler"), 26., "Taler"));
            z.add_child(&self.text(&format!("+{}", a.taler), 17, false));
            t.add_child(&self.streifen(&z, false));
        }
        t
    }
    /// All guards to where the next click goes; a tick once they stand or walk there.
    fn wache_hin(&self, welt: &Welt, modus: Modus) -> Gd<Button> {
        let wachen: Vec<_> = welt.dorf().filter(|m| welt.ist_wache(m)).collect();
        let an = modus == Modus::Wache;
        let steht = wachen.iter().any(|m| m.posten.is_some());
        let text = if wachen.is_empty() {
            "Dafür braucht es Wachen. Die wohnen im Wachturm."
        } else if an {
            "Jetzt auf die Stelle klicken"
        } else if steht {
            "Sie sind auf dem Posten. Noch einmal, um sie woanders hinzustellen."
        } else {
            "Wache schicken: klick auf die Stelle"
        };
        let mut b = self.knopf(bild("knopf", "wache"), 46., an, text, Wunsch::Modus(if an { Modus::Schau } else { Modus::Wache }));
        b.set_disabled(wachen.is_empty());
        if steht {
            wehrtafel::hakt(self, &b);
        }
        b
    }
    /// What was whispered, and what one can do about it at once.
    fn klatsch(&self, welt: &Welt, g: &regeln::nacht::Geruecht, modus: Modus) -> Gd<PanelContainer> {
        use regeln::nacht::{Klatsch as K, Urteil};
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(9);
        let mut z = self.zeile(9);
        if let Some(m) = welt.wer(g.mensch) {
            z.add_child(&self.kopfknopf(m, 50., false, &g.name));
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
                z.add_child(&self.knopf(bild("knopf", "karte"), 46., false, "Von dort kommen sie", Wunsch::Zeig(*ort)));
                z.add_child(&self.wache_hin(welt, modus));
                if welt.vorsorge_moeglich() || welt.vorsorge.is_some() {
                    use regeln::truppe::Vorsorge as V;
                    let mut v = self.zeile(8);
                    let fort = welt.vorhaben.as_ref().map_or(0, |v| v.koepfe) - welt.nach_dem_laerm();
                    let laerm = ["Der Lärm vertreibt keinen von denen", "Der Lärm vertreibt einen von denen", "Der Lärm vertreibt zwei von denen"][fort.min(2) as usize];
                    let schont = welt.schont();
                    let feige = welt.vorhaben.as_ref().is_some_and(|v| welt.feige(v.koepfe));
                    for (was, b, text) in [
                        (
                            V::Mistgabeln,
                            bild("knopf", "leute"),
                            if feige {
                                "Bis zu vier Leute greifen zur Mistgabel. Das dürfte die Räuber vertreiben. Morgen schlafen die Helfer aus.".into()
                            } else {
                                "Mistgabeln! Vier Leute kämpfen heute Nacht mit. Morgen verschlafen sie.".into()
                            },
                        ),
                        (
                            V::Burg,
                            bild("bau", "burg"),
                            format!("Das Teuerste in die Burg tragen, sechs Leute.{}", if welt.truhe_lockt() { " An die Truhe kommt dann auch keiner." } else { "" }),
                        ),
                        (
                            V::Topfdeckel,
                            bild("knopf", "ton"),
                            format!("Topfdeckel! {laerm}{}. Schlafen kann auch keiner.", if schont { "" } else { ", und keiner traut sich mit der Fackel" }),
                        ),
                    ] {
                        let mut k = self.knopf(b, 54., false, &text, Wunsch::Tu(Befehl::Vorsorge(was)));
                        let offen = welt.vorsorge_moeglich();
                        if welt.vorsorge == Some(was) {
                            self.bestellt(&mut k);
                            v.add_child(&k);
                        } else {
                            v.add_child(&self.wagnis(k, welt.aussicht_heute(was).filter(|_| offen && was != V::Burg), offen));
                        }
                    }
                    t.add_child(&z);
                    t.add_child(&v);
                    r.add_child(&t);
                    return r;
                }
            }
            K::Dieb => {
                z.add_child(&self.bild(bild("knopf", "dieb"), 46., "Wenn der Hund bellt: Wachen hinschicken. Ganz leise."));
                z.add_child(&self.wache_hin(welt, modus));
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
                if a.auftrag { "Der Schürfer ist unterwegs. Noch ein Klick, und er bleibt zu Hause." } else { "Schürfer schicken. Der gräbt und weiß es dann." },
                Wunsch::Tu(Befehl::Schuerfen(i as u32)),
            ));
        }
        let hier = welt.land.gebiet(a.ort);
        if !welt.land.gebiete[hier].eigen {
            z.add_child(&self.knopf(
                bild("knopf", "karte"),
                54.,
                false,
                &format!("Liegt im Gebiet {}. Das gehört noch nicht uns.", welt.land.gebiete[hier].name),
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
    fn ertrag(&self, welt: &Welt, i: usize, px: f32) -> Gd<HBoxContainer> {
        let g = &welt.land.gebiete[i];
        let mut z = self.zeile(8);
        for (wort, w, sagt) in [
            ("Wald", Ware::Stamm, "Viel Wald"),
            ("Fels", Ware::Stein, "Guter Fels"),
            ("Fisch", Ware::Fisch, "Fischreiches Wasser"),
            ("cker", Ware::Korn, "Der beste Ackerboden im Tal"),
        ] {
            if g.schatz.contains(wort) {
                z.add_child(&self.bild(ware(w), px, sagt));
            }
        }
        for a in welt.adern.iter().filter(|a| a.menge > 0 && welt.land.gebiet(a.ort) == i) {
            let wie = a.wissen as usize;
            let mut b = self.bild(ware(a.was), px, &format!("{}, {}", a.was.name(), ["vielleicht", "wahrscheinlich", "ganz sicher"][wie]));
            b.set_modulate(Color::from_rgba(1., 1., 1., [0.5, 0.75, 1.][wie]));
            z.add_child(&b);
        }
        z
    }
    /// How it becomes ours: buy it, settle it, or drive the robbers out.
    fn erwerb(&self, welt: &Welt, i: usize) -> Gd<HBoxContainer> {
        let g = &welt.land.gebiete[i];
        let mut z = self.zeile(9);
        if g.eigen {
            z.add_child(&self.bild(bild("knopf", "ja"), 34., ""));
            z.add_child(&self.text("Gehört uns", 18, false));
        } else if welt.zieht_aus(i) {
            let steht = g.marken.iter().filter(|m| m.steht).count();
            let hin = g.marken.iter().find(|m| !m.steht).map_or(g.mitte, |m| m.ort);
            z.add_child(&self.knopf(bild("knopf", "karte"), 44., true, "Bezahlt. Unsere Leute stecken das Land mit Fähnlein ab. Klick zeigt, wo.", Wunsch::Hin(hin)));
            z.add_child(&self.balken(steht as f32 / g.marken.len().max(1) as f32, 110., 14., WEISS));
            z.add_child(&self.zahl(&format!("{steht}/{}", g.marken.len()), 20, false, "So viele Fähnlein stehen. Beim letzten gehört das Land uns."));
        } else if g.lager.is_some() {
            let n = welt.banden.iter().find(|b| b.lager == Some(i)).map_or(5, |b| b.koepfe);
            let wir = welt.dorf().filter(|m| welt.ist_wache(m)).count();
            let ohne: u16 = welt.bauten.iter().filter(|b| b.art == Art::Wachturm).map(|b| welt.unbewaffnet(b)).sum();
            z.add_child(&self.bild(bild("gesicht", "raeuber"), 42., "Räuber haben hier ihr Lager. Verkaufen wollen sie nicht."));
            z.add_child(&self.zahl(&n.to_string(), 22, false, "So viele Räuber sitzen dort"));
            z.add_child(&self.text("gegen", 17, false));
            z.add_child(&self.bild(bild("gesicht", "wache"), 42., "Unsere Wachen"));
            let mut l =
                self.zahl(&wir.to_string(), 22, false, &if ohne > 0 { format!("So viele Wachen haben wir. {ohne} davon ohne Spieß.") } else { "So viele Wachen haben wir".into() });
            l.add_theme_color_override("font_color", if wir as u16 > n + ohne { GUT } else { SCHLECHT });
            z.add_child(&l);
            z.add_child(&self.luft());
            let mut b = self.knopf(
                bild("knopf", "wache"),
                48.,
                false,
                "Alle Wachen gegen das Lager",
                if wir > 0 { Wunsch::Erobern(i) } else { Wunsch::Sag("Dafür brauchen wir erst Wachen. Ein Wachturm hilft.".into()) },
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
                format!("{} kaufen. Drei Leute ziehen dann hin und stecken es ab.", g.name)
            } else {
                format!("Kaufen. Im Beutel sind {} von {} Talern.", welt.taler, g.preis)
            }));
            z.add_child(&b);
            if reich {
                let mut frage = self.zeile(7);
                let mut l = self.zahl(&format!("−{}", g.preis), 23, false, "So viel geht aus dem Beutel");
                l.add_theme_color_override("font_color", SCHLECHT);
                frage.add_child(&l);
                frage.add_child(&self.bild(bild("ware", "taler"), 28., ""));
                frage.add_child(&self.knopf(bild("knopf", "ja"), 46., false, &format!("Abgemacht. {} wird unser.", g.name), Wunsch::Tu(Befehl::Gebiet(i))));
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
                z.add_child(&self.bild(baubild(Art::Vorposten), 48., "Der Vorposten wird schon gebaut. Steht er, gehört das Land uns."));
            } else if welt.erlaubt(Art::Vorposten) {
                z.add_child(&self.bauknopf(welt, Art::Vorposten, 50., false, Wunsch::Besiedeln(i)));
            } else {
                let wort = "Besiedeln mit einem Vorposten. Den lernen wir erst noch.";
                let mut b = self.knopf(baubild(Art::Vorposten), 50., false, wort, Wunsch::Sag(wort.into()));
                self.matt(&mut b);
                z.add_child(&b);
            }
        }
        z
    }
    fn gebietstafel(&self, welt: &Welt, i: usize) -> Gd<VBoxContainer> {
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        r.add_child(&self.ertrag(welt, i, 36.));
        t.add_child(&self.kopf(bild("knopf", "karte"), &r));
        // As long as neither coins nor an outpost could win it, it is simply somebody else's.
        if welt.taler < welt.land.gebiete[i].preis && !welt.erlaubt(Art::Vorposten) && !welt.land.gebiete[i].eigen {
            t.add_child(&self.satz("Gehört noch nicht uns. Daheim ist erst mal genug zu tun.", 17, 230.));
        } else {
            t.add_child(&self.erwerb(welt, i));
        }
        t
    }
    fn warenplatz(&self, welt: &Welt, w: Ware) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 9.);
        let mut s = self.stapel(5);
        let mut z = self.zeile(5);
        let mut wo = self.zeile(8);
        let [n, haus] = welt.gezaehlt(w);
        let mut mehr = vec![];
        if let (Some(n), Some(t)) = (pfeilname(welt.richtung(Fach::Ware(w))), pfeilwort(welt, Fach::Ware(w))) {
            mehr.push(Zusatz::neu("grund", n, t));
        }
        mehr.push(Zusatz::neu("knopf", "karte", "Klick zeigt, wo es liegt"));
        wo.zettel(w.name(), self.warenzettel(welt, w, mehr));
        let b = self.bild(ware(w), 46., "");
        pfeil(&b.clone().upcast(), 46., welt.richtung(Fach::Ware(w)));
        wo.add_child(&b);
        let mut v = self.stapel(1);
        v.add_child(&self.text(&(n + haus).to_string(), 26, false));
        v.add_child(&self.balken(
            (n + haus) as f32 / welt.ziel(w).max(1) as f32,
            if welt.bestellt[w as usize] > 0 { 40. } else { 60. },
            10.,
            if (n + haus) * 4 < welt.ziel(w) { Color::from_rgb(1.6, 0.6, 0.45) } else { WEISS },
        ));
        wo.add_child(&v);
        self.fuehrt(&mut wo, w);
        z.add_child(&wo);
        z.add_child(&self.luft());
        // Who brings it, and whether he shall.
        if let Some(h) = welt.am_stand(w) {
            let wort = format!("{} steht am Markt und hat {} {} dabei. Klick, und wir schauen hin.", h.gast.name(), h.wagen[w], w.name());
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(h.gast)), 44., true, &wort, Wunsch::Blatt(Some(Blatt::Markt))));
        } else if let Some((tag, gast)) = welt.bringt_wann(w) {
            let da = welt.bestellt[w as usize];
            let wann = texte::in_tagen(tag.saturating_sub(welt.tag()));
            let k = if da > 0 {
                format!("{} bringt {wann} {da} {}. Klick zum Abbestellen.", gast.name(), w.name())
            } else {
                format!("4 {} bei {} bestellen, rund {} Taler. Kommt {wann}.", w.name(), gast.name(), (w.wert() + 1) * 4)
            };
            if da > 0 {
                z.add_child(&self.zahl(&format!("+{da}"), 18, false, "Bestellt"));
            }
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(gast)), 44., da > 0, &k, Wunsch::Tu(Befehl::Bestelle(w, if da > 0 { 0 } else { 4 }))));
        }
        s.add_child(&z);
        // The notch: what lies above it goes to market.
        let k = welt.kerben[w as usize];
        let mut z = self.zeile(5);
        let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
        let mut stand = self.knopf(
            bild("knopf", "markt"),
            34.,
            k.is_some(),
            if k.is_some() { "Nicht mehr verkaufen" } else { "Verkaufen, was übrig ist" },
            setze(if k.is_some() { None } else { Some((welt.ziel(w) as u16).max(4)) }),
        );
        // A dark stall: none of it goes to market.
        if k.is_none() {
            stand.set_modulate(Color::from_rgb(0.62, 0.6, 0.58));
        }
        z.add_child(&stand);
        match k {
            Some(k) => {
                z.add_child(&self.klein("−", setze(Some(k.saturating_sub(5)))));
                let mut l = self.zahl(&k.to_string(), 19, false, "So viel bleibt für uns. Da darf kein Händler ran.");
                l.set_custom_minimum_size(Vector2::new(30., 0.));
                l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                z.add_child(&l);
                z.add_child(&self.klein("+", setze(Some(k + 5))));
            }
            None => {}
        }
        z.add_child(&self.luft());
        z.add_child(&self.buchknopf(34., crate::hausbuchtexte::Seite::Ware(w)));
        s.add_child(&z);
        r.add_child(&s);
        r.set_h_size_flags(SizeFlags::EXPAND_FILL);
        r.set_custom_minimum_size(Vector2::new(215., 0.));
        r
    }
    fn klein(&self, t: &str, w: Wunsch) -> Gd<Button> {
        let mut b = self.wortknopf(t, 34., w);
        for (art, rahmen) in [("normal", "knopf"), ("hover", "knopf_hell"), ("pressed", "knopf_gedrueckt"), ("disabled", "knopf_matt")] {
            b.add_theme_stylebox_override(art, &rahmenkasten(rahmen, 5.));
        }
        b.add_theme_font_size_override("font_size", gross(18));
        b.set_custom_minimum_size(Vector2::new(36., 34.));
        b
    }
    /// A dealer who is here: his face and his purse.
    fn haendlerkopf(&self, welt: &Welt, h: &regeln::markt::Haendler) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        let wer = welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(h.id));
        z.add_child(&self.medaillon(
            bild("gesicht", texte::gastbild(h.gast)),
            56.,
            false,
            texte::haendler(h.gast, welt.tag()),
            wer.map_or(Wunsch::Sag(h.gast.name().into()), |m| Wunsch::Wahl(Wahl::Mensch(m.id))),
        ));
        z.add_child(&self.titel(h.gast.name(), 24, false));
        z.add_child(&self.bild(bild("ware", "taler"), 28., "So viel ist im fremden Beutel. Ist er leer, werden wir nichts mehr los."));
        z.add_child(&self.zahl(&h.taler.to_string(), 20, false, "So viel ist im fremden Beutel. Ist er leer, werden wir nichts mehr los."));
        if !h.da {
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Noch unterwegs, aber gleich hier."));
        }
        z
    }
    /// The one tile for every trade: above the good, how much there is and its price, below what one can do about it.
    fn handelskachel(&self, je_reihe: i32, oben: &Gd<HBoxContainer>, unten: &mut Gd<HBoxContainer>, geht: bool) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 8.);
        r.set_custom_minimum_size(Vector2::new(kachelbreite(je_reihe), 0.));
        let mut v = self.stapel(4);
        v.add_child(oben);
        unten.set_alignment(box_container::AlignmentMode::CENTER);
        unten.set_custom_minimum_size(Vector2::new(0., 36.));
        v.add_child(&*unten);
        r.add_child(&v);
        if !geht {
            r.set_modulate(Color::from_rgba(1., 1., 1., 0.55));
        }
        r
    }
    fn kaufkachel(&self, welt: &Welt, h: &regeln::markt::Haendler, w: Ware) -> Gd<PanelContainer> {
        let n = h.wagen[w];
        let mut k = self.zeile(4);
        for menge in [1, 5] {
            let mut b = self.klein(&format!("+{menge}"), Wunsch::Tu(Befehl::Kaufe { haendler: h.id, ware: w, menge }));
            b.hinweis(&format!("{menge} {} für {} Taler", w.name(), welt.gesamtpreis(h, w, menge)));
            b.set_disabled(!h.da || n < menge || welt.taler < welt.gesamtpreis(h, w, menge));
            k.add_child(&b);
        }
        let (preis, gruende) = (welt.kaufpreis(h, w), welt.preisgruende(h, w, true));
        let mut o = self.angebot(w, n, preis, &gruende, true);
        o.zettel(w.name(), self.warenzettel(welt, w, Zusatz::preis(preis, &gruende, true)));
        self.handelskachel(5, &o, &mut k, n > 0)
    }
    fn leihzeile(&self, welt: &Welt, h: &regeln::markt::Haendler) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        if welt.leiht(h) {
            let (n, dann) = welt.leihe(h);
            let mut b = self.wortknopf(&format!("{n} Kohl leihen"), 0., Wunsch::Tu(Befehl::Leihen(h.id)));
            b.hinweis("Einmal je Winter, wenn das Essen knapp wird");
            z.add_child(&b);
            z.add_child(&self.text(&format!("Am Jahrmarkt will er {dann} zurück."), 18, false));
        } else {
            z.add_child(&self.posten(welt.schuldware, welt.schuld, 34., false));
            z.add_child(&self.text("bekommt er noch am Jahrmarkt.", 18, false));
        }
        z
    }
    /// What he takes off our hands; the notch decides how much stays. Before he is here the usual price stands there.
    fn verkaufkachel(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<PanelContainer> {
        let da = welt.gezaehlt(w)[0];
        let kerbe = welt.kerben[w as usize];
        let zahlt = h.map_or(welt.marktpreis(w), |h| welt.erloes(h, w));
        let gruende = h.map_or(vec![], |h| welt.preisgruende(h, w, false));
        let gilt = welt.kerbe_gilt(w).unwrap_or(0);
        let geht = da.saturating_sub(gilt);
        let billig = welt.billig[w as usize];
        let mager = zahlt < welt.mindestens(w);
        // He buys from the store only, what lies in the homes is not for sale.
        let mut o = self.angebot(w, da as u16, zahlt, &gruende, false);
        let mut mehr = Zusatz::preis(zahlt, &gruende, false);
        if let Some((b, x)) = self.saettigung(welt, w) {
            mehr.push(x);
            warum::preisbalken(&mut o, &b);
        }
        let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
        let mut k = self.zeile(4);
        if let Some(n) = kerbe {
            // One by one below ten, then in fives.
            let ab = if n <= 10 { n.checked_sub(1) } else { Some(n - 5) };
            k.add_child(&self.klein("−", setze(ab)));
            let mut z = self.zeile(3);
            z.add_child(&self.bild(bild("grund", "vollesregal"), 26., ""));
            z.add_child(&self.text(&n.to_string(), 19, false));
            if w.wert() <= 1 || !(mager || billig) {
                z.add_child(&self.text("bleiben", 16, false));
            }
            self.sag(&z.clone().upcast(), &format!("Mindestens {n} bleiben hier. Nur was darüber liegt, geht zum Händler, auch an jedem weiteren Markttag."));
            k.add_child(&z);
            k.add_child(&self.klein("+", setze(Some(if n < 10 { n + 1 } else { n + 5 }))));
            if let Some((warum, menge)) = welt.bleibt_hier(w).filter(|b| b.1 > n as u32) {
                use regeln::markt::Bleibt;
                let (ordner, name, satz) = match warum {
                    Bleibt::Bau => ("knopf", "bauen", format!("Halt! Die Baustellen brauchen noch {menge}. So viel bleibt hier.")),
                    Bleibt::Hunger => ("grund", "hunger", "Halt! Hier knurren Mägen. Essen bleibt da, bis alle satt sind.".into()),
                    Bleibt::Frost => ("grund", "kalt", "Halt! Hier klappern Zähne. Brennholz bleibt da, bis alle warm sind.".into()),
                };
                halt_oben(&mut o, &self.bild(bild(ordner, name), 24., &satz));
            } else if mager {
                mehr.push(Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "markt", "unter Wert, bleibt da") });
            } else {
                mehr.push(Zusatz::neu("knopf", "markt", if geht > 0 { format!("{geht} dürfen auf den Wagen") } else { "nichts übrig für den Wagen".into() }));
            }
        } else {
            // How many go is said before the click, and how many stay.
            let bleibt = (welt.ziel(w) as u16).min((da / 2) as u16);
            let weg = da.saturating_sub(bleibt as u32);
            let mut b = self.wortknopf(&if weg > 0 { format!("{weg} verkaufen") } else { "Verkaufen".into() }, 0., setze(Some(bleibt)));
            b.hinweis(&umbrich(&format!("{weg} gehen zum Händler, {bleibt} bleiben hier. Wie viele bleiben, stellst du danach mit − und + ein.")));
            b.set_custom_minimum_size(Vector2::new(96., 34.));
            b.add_theme_font_size_override("font_size", gross(16));
            b.set_disabled(zahlt == 0 || da == 0);
            k.add_child(&b);
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        // Cheap or not at all: only worth a switch while he pays too little.
        if kerbe.is_some() && w.wert() > 1 && (mager || billig) {
            let halb = (w.wert() + 1) / 2;
            let satz = if billig {
                format!("Geht weg bis hinunter zu {halb} Talern. Klick: nicht mehr unter Wert ({}).", w.wert())
            } else {
                format!("Nichts geht unter Wert ({}) weg. Klick: auch billig, bis {halb}.", w.wert())
            };
            let mut b = self.klein("½", Wunsch::Tu(Befehl::Billig(w, !billig)));
            b.hinweis(&umbrich(&satz));
            if billig {
                b.add_theme_stylebox_override("normal", &rahmenkasten("knopf_an", 5.));
            } else {
                b.set_modulate(Color::from_rgba(1., 1., 1., 0.65));
            }
            k.add_child(&b);
        }
        let mut r = self.handelskachel(if SCHRIFT.get() > 1.1 { 3 } else { 4 }, &o, &mut k, h.is_none() || !mager);
        if kerbe.is_some() && geht > 0 && !mager {
            r.add_theme_stylebox_override("panel", &kasten("knopf_hell", 16.));
        }
        r
    }
    /// Tiles beside each other, as many as fit, under the word for them.
    fn kachelreihe(&self, wort: &str) -> (Gd<VBoxContainer>, Gd<HFlowContainer>) {
        let mut v = self.stapel(2);
        v.add_child(&self.text(wort, 18, false));
        let mut k = HFlowContainer::new_alloc();
        k.add_theme_constant_override("h_separation", KACHELLUFT);
        k.add_theme_constant_override("v_separation", KACHELLUFT);
        k.set_mouse_filter(MouseFilter::IGNORE);
        v.add_child(&k);
        (v, k)
    }
    /// A dealer who is still on his way: face, day, and what he likes to buy.
    fn gastkopf(&self, welt: &Welt, g: regeln::markt::Gast, tage: u32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("gesicht", texte::gastbild(g)), 56., texte::haendler(g, welt.tag() + tage)));
        z.add_child(&self.titel(g.name(), 24, false));
        z.add_child(&self.bild(bild("lage", "wartet"), 26., "Noch unterwegs"));
        z.add_child(&self.text(&texte::in_tagen(tage), 19, false));
        z.add_child(&self.luft());
        // What the order will cost, red when the purse does not reach.
        let summe = welt.bestellsumme(g);
        if summe > 0 {
            let reicht = summe <= welt.taler;
            let satz = if reicht {
                "So viel kostet die Bestellung ungefähr. Bezahlt wird, wenn er da ist."
            } else {
                "Dafür ist der Beutel zu dünn. Er lädt nur ab, was wir zahlen können."
            };
            let mut k = self.zeile(4);
            k.add_child(&self.bild(bild("knopf", "wunsch"), 26., ""));
            let mut l = self.text(&format!("−{summe}"), 22, false);
            if !reicht {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            k.add_child(&l);
            k.add_child(&self.bild(bild("ware", "taler"), 26., ""));
            self.sag(&k.clone().upcast(), satz);
            z.add_child(&k);
        }
        z
    }
    /// One of his goods, to order from.
    fn bestellkachel(&self, welt: &Welt, w: Ware) -> Gd<PanelContainer> {
        let da = welt.bestellt[w as usize];
        // Our own stock, said to be ours.
        let hier = welt.gezaehlt(w)[0];
        let preis = welt.bestellpreis(w);
        let mut o = self.angebot(w, hier as u16, preis, &[], true);
        self.im_lager(&mut o);
        o.zettel(w.name(), self.warenzettel(welt, w, vec![Zusatz::neu("ware", "taler", format!("ungefähr {preis} je Stück"))]));
        let mut k = self.zeile(4);
        if let Some(n) = bogen::vorschlag(w).filter(|_| da == 0) {
            return self.vorschlagskachel(welt, w, n, &o, &mut k);
        }
        let setze = |n: u16| Wunsch::Tu(Befehl::Bestelle(w, n));
        let mut weniger = self.klein("−", setze(da.saturating_sub(1)));
        weniger.set_disabled(da == 0);
        k.add_child(&weniger);
        let mut l = self.zahl(&da.to_string(), 21, false, "So viele kommen auf den Wagen. Bezahlt wird, was der Beutel hergibt.");
        l.set_custom_minimum_size(Vector2::new(34., 0.));
        l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        if da > 0 {
            l.add_theme_color_override("font_color", GUT);
        }
        k.add_child(&l);
        k.add_child(&self.klein("+", setze(da + 1)));
        self.handelskachel(5, &o, &mut k, true)
    }
    /// The bar above counts the homes as well, the market does not.
    fn im_lager(&self, o: &mut Gd<HBoxContainer>) {
        let b = self.bild(bild("grund", "vollesregal"), 20., "In unseren Lagern, ohne das in den Häusern");
        o.add_child(&b);
        o.move_child(&b, 1);
    }
    /// How much there is of a good and what one load costs. The rest stands on the slip.
    fn angebot(&self, w: Ware, n: u16, preis: i32, gruende: &[(regeln::markt::Preisgrund, i32)], kauf: bool) -> Gd<HBoxContainer> {
        let mut z = self.posten_still(w, n, 38., false);
        z.set_mouse_filter(MouseFilter::STOP);
        z.add_child(&self.luft());
        if preis > 0 {
            // Green is good for us, red is not.
            z.add_child(&self.bild(bild("ware", "taler"), 24., ""));
            let mut l = self.text(&preis.to_string(), 19, false);
            let summe: i32 = gruende.iter().map(|x| x.1).sum::<i32>() * if kauf { -1 } else { 1 };
            if summe != 0 {
                l.add_theme_color_override("font_color", if summe > 0 { GUT } else { SCHLECHT });
            }
            z.add_child(&l);
        } else {
            z.add_child(&self.text("hat genug", 16, false));
        }
        z
    }
    /// The painted sheet comes at once, names and offers follow one territory in each picture.
    fn karte(&self, welt: &Welt, px: f32) -> (Gd<HBoxContainer>, Gd<ScrollContainer>, Nachzug) {
        let mut z = self.zeile(18);
        let mut r = self.bild(Some(landkarte(welt)), px, "");
        r.set_mouse_filter(MouseFilter::STOP);
        r.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        let zu = move |p: [f32; 2]| Vector2::new((p[0] / 256. + 0.5) * px, (p[1] / 256. + 0.5) * px);
        let adern: Vec<_> = welt.adern.iter().enumerate().filter(|(_, a)| a.menge > 0).collect();
        for (i, a) in adern {
            let wie = a.wissen as usize;
            let sicher = a.wissen == regeln::gebiet::Wissen::Sicher;
            let tut = if sicher {
                "Klick führt hin."
            } else if a.auftrag {
                "Der Schürfer ist unterwegs. Noch ein Klick, und er bleibt zu Hause."
            } else {
                "Klick schickt den Schürfer. Der gräbt und weiß es dann."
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
                    let p = e.get_position() / px - Vector2::new(0.5, 0.5);
                    post.borrow_mut().push(Wunsch::Hin([p.x * 256., p.y * 256.]));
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
        (z, l, Nachzug { px, karte: r, liste: s, naechstes: 0, offen: 0 })
    }
    /// Name, camp and offer of one territory.
    fn landzeile(&self, welt: &Welt, n: &mut Nachzug, i: usize) {
        let g = &welt.land.gebiete[i];
        let (px, r) = (n.px, &mut n.karte);
        let zu = move |p: [f32; 2]| Vector2::new((p[0] / 256. + 0.5) * px, (p[1] / 256. + 0.5) * px);
        let orte: Vec<Rect2> = welt.adern.iter().filter(|a| a.menge > 0).map(|a| Rect2::new(zu(a.ort) - Vector2::new(18., 18.), Vector2::new(36., 36.))).collect();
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
        // Never on top of a vein, never beyond the edge.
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
    /// What came in and what went out, per day, and what the next pay day takes.
    fn beutel(&self, welt: &Welt) -> Gd<VBoxContainer> {
        use regeln::kasse::Posten as P;
        let mut t = self.stapel(10);
        t.set_custom_minimum_size(Vector2::new(330., 0.));
        let (w, tage) = (welt.woche(), welt.kassentage());
        let amtag = |n: i32| (n as f32 / tage as f32).round() as i32;
        let farbe = |mut l: Gd<Label>, n: i32| {
            l.add_theme_color_override("font_color", if n < 0 { SCHLECHT } else { GUT });
            l
        };
        let zeichen = |n: i32| if n < 0 { format!("−{}", -n) } else { format!("+{n}") };
        for p in P::ALLE {
            let (o, n, was) = match p {
                P::Verkauf => ("knopf", "markt", "Verkauft, dazu Standgeld und Zeche"),
                P::Herren => ("rang", "burg", "Lohn der Nachbarn"),
                P::Dank => ("grund", "dank", "Dank und Funde"),
                P::Einkauf => ("knopf", "karre", "Eingekauft"),
                P::Bauen => ("knopf", "karte", "Land und Meister"),
                P::Sold => ("knopf", "wache", "Sold der Wache"),
                P::Burg => ("bau", "burg", "Ziegel und Mörtel für die Burg"),
            };
            let n_ = w[p as usize];
            if n_ == 0 {
                continue;
            }
            let mut z = self.zeile(10);
            let b = if p == P::Herren { bild("knopf", "helm") } else { bild(o, n) };
            z.add_child(&self.bild(b, 38., was));
            // As long as the sum is large against the largest.
            let groesste = w.iter().map(|n| n.abs()).max().unwrap_or(1).max(1);
            z.add_child(&self.balken(n_.abs() as f32 / groesste as f32, 150., 12., if n_ < 0 { SCHLECHT } else { WEISS }));
            z.add_child(&self.luft());
            z.add_child(&farbe(self.zahl(&zeichen(amtag(n_)), 20, false, was), n_));
            t.add_child(&z);
        }
        let summe: i32 = w.iter().sum();
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("ware", "taler"), 38., "Taler"));
        z.add_child(&self.text("am Tag", 18, false));
        z.add_child(&self.luft());
        z.add_child(&farbe(self.titel(&zeichen(amtag(summe)), 28, false), summe));
        t.add_child(&self.streifen(&z, summe < 0));
        if welt.zahlt_sold() {
            let (sold, burg) = (welt.sold_gesamt(), welt.unterhalt());
            let fehlt = welt.sold_fehlt() > 0;
            let mut z = self.zeile(7);
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Zahltag"));
            z.add_child(&self.zahl(&texte::in_tagen(welt.zahltag_in()), 18, false, "Zahltag"));
            z.add_child(&self.luft());
            for (o, n, preis, was) in [("knopf", "wache", sold, "Sold der Wache"), ("bau", "burg", burg, "Ziegel und Mörtel für die Burg")] {
                z.add_child(&self.bild(bild(o, n), 30., was));
                let mut l = self.zahl(&preis.to_string(), 18, false, was);
                if fehlt {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
            }
            if fehlt && welt.unterhalt_ruf() {
                z.add_child(&self.ansehen(1, false, "Zum zweiten Mal kein Mörtel: Alle drei Nachbarn sehen es von ihren Fenstern"));
            }
            t.add_child(&self.streifen(&z, fehlt));
        }
        t
    }
    /// The heading of a sheet, with the purse where it is needed.
    fn blattkopf(&self, blatt: Blatt, geborgen: bool) -> (Gd<PanelContainer>, Option<Gd<Label>>) {
        let titel = match blatt {
            Blatt::Regal => "Vorräte",
            Blatt::Markt => "Markt",
            Blatt::Karte => "Ländereien",
            Blatt::Leute => "Leute",
            Blatt::Beutel => "Beutel",
            Blatt::Menue => "Pause",
            Blatt::Einstellungen => "Einstellungen",
            Blatt::Hausbuch => "Wendelins Hausbuch",
            Blatt::Laden => "Laden",
            Blatt::Tal => "Wohin?",
            Blatt::Messung => "Leistung",
            Blatt::Namen => "Mitwirkende",
            Blatt::Titel => "",
            Blatt::Ende if !geborgen => "Still ist es geworden",
            Blatt::Ende => "Gut aufgehoben",
            Blatt::Jahr => "Das alte Jahr",
        };
        self.kopfbrett(titel, matches!(blatt, Blatt::Markt | Blatt::Karte | Blatt::Regal | Blatt::Beutel), (blatt != Blatt::Ende).then_some(Wunsch::Blatt(None)))
    }
    /// The blue board on top of every panel: the name in the middle, at the right the purse where one pays, and the way out.
    fn kopfbrett(&self, titel: &str, beutel: bool, zu: Option<Wunsch>) -> (Gd<PanelContainer>, Option<Gd<Label>>) {
        let mut r = self.rahmen("schild", 7.);
        let mut z = self.zeile(8);
        let mut t = self.titel(titel, 28, true);
        t.set_h_size_flags(SizeFlags::EXPAND_FILL);
        t.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        let mut taler = None;
        let zahl = 64. * SCHRIFT.get();
        // As much air at the left as stands at the right: on a sheet the name stays in the middle.
        if matches!(zu, Some(Wunsch::Blatt(_))) {
            let mut luft = self.luft();
            luft.set_h_size_flags(SizeFlags::FILL);
            luft.set_custom_minimum_size(Vector2::new(if beutel { 34. + 8. + zahl + 8. + 34. } else { 34. }, 0.));
            z.add_child(&luft);
        }
        z.add_child(&t);
        if beutel {
            z.add_child(&self.bild(bild("ware", "taler"), 34., "Unser Beutel"));
            let mut l = self.zahl("", 23, true, "Unser Beutel");
            l.set_custom_minimum_size(Vector2::new(zahl, 0.));
            z.add_child(&l);
            taler = Some(l);
        }
        if let Some(w) = zu {
            z.add_child(&self.knopf(bild("knopf", "schliessen"), 34., false, "Zu", w));
        }
        r.add_child(&z);
        (r, taler)
    }
    /// A panel under its board. The board overlaps the frame: the frame is drawn first.
    fn mit_kopf(&self, kopf: &Gd<PanelContainer>, innen: &Gd<Control>, rand: f32, breit: f32) -> Gd<VBoxContainer> {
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
    /// A face with its name in the list of people.
    fn kopfplatz(&self, m: &regeln::leute::Mensch) -> Gd<VBoxContainer> {
        let mut k = self.stapel(0);
        // The name stands below; the slip only tells what does not fit there.
        let vorname = m.name.split(' ').next().unwrap_or("");
        let mut b = self.kopfknopf(m, 64., false, if m.name == vorname { "" } else { &m.name });
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        k.add_child(&b);
        // The first name is enough under a face.
        let breit = kopfbreite();
        let mut n = self.passend(self.text(vorname, 16, false), breit);
        n.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        n.set_custom_minimum_size(Vector2::new(breit, 0.));
        // The name belongs to the face and answers like it.
        n.set_mouse_filter(MouseFilter::STOP);
        n.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        let (post, id) = (self.post.clone(), m.id);
        n.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(id)));
            }
        });
        k.add_child(&n);
        k
    }
    /// The place, how it goes there, and at the right who works there.
    fn betriebszeile(&self, welt: &Welt, b: &regeln::bauen::Bau) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 9.);
        let breit = (BLATTBREITE - ROLLBALKEN - BOGENLUFT as f32) / 2.;
        r.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut z = self.zeile(10);
        z.add_child(&self.knopf(baubild(b.art), 58., false, "Zum Haus", Wunsch::Wahl(Wahl::Bau(b.id))));
        let haende = b.art.plan().haende as f32;
        let platz = breit - 36. - 58. - 30. - haende * 52. + 6.;
        let mut n = self.stapel(2);
        n.set_custom_minimum_size(Vector2::new(platz, 0.));
        n.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        n.add_child(&self.passend(self.titel(b.art.name(), 20, false), platz));
        let lage = welt.lage(b.id);
        let mut k = self.zeile(5);
        // What grows by itself has no bench: there the sheaf says how far it is.
        let (zeichen, wort) = match lage {
            Lage::KeineHand => (bild("lage", "keinehand"), "Niemand da"),
            Lage::Waechst if b.art == Art::Weide => (ware(Ware::Wolle), "Weidet"),
            Lage::Waechst | Lage::Ruht | Lage::Bewohnt => (ware(Ware::Korn), if b.wuchs > 0.05 { "Wächst" } else { "Ruht" }),
            l => (lagebild(l).and_then(|n| bild("lage", n)), texte::lage_um(l, welt.stunde())),
        };
        let (wort, warum) = texte::brandlage(b).filter(|_| lage == Lage::Kaputt).unwrap_or((wort, texte::lage_warum(lage)));
        k.add_child(&self.bild(zeichen, 24., if warum.is_empty() { wort } else { warum }));
        k.add_child(&self.passend(self.text(wort, 16, false), platz - 29.));
        n.add_child(&k);
        z.add_child(&n);
        z.add_child(&self.luft());
        z.add_child(&self.haendereihe(welt, b.id, Modus::Schau, 46.));
        r.add_child(&z);
        r
    }
    /// Left what belongs to this village, right what belongs to this machine.
    fn menue(&self, welt: &Welt, s: Stand2) -> Gd<HBoxContainer> {
        // As wide as every other sheet, in any size of letters.
        let breit = (BLATTBREITE - 28.) / 2.;
        let mut beide = self.zeile(24);
        let mut v = self.stapel(12);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        // What the place is called: typed, or thrown with a die.
        let mut z = self.zeile(8);
        let mut feld = LineEdit::new_alloc();
        feld.set_text(welt.ortsname());
        feld.set_max_length(24);
        feld.set_h_size_flags(SizeFlags::EXPAND_FILL);
        feld.hinweis("So heißt unser Ort. Schreib etwas anderes hin, wenn du willst.");
        feld.add_theme_font_override("font", &self.fett);
        feld.add_theme_font_size_override("font_size", gross(23));
        for c in ["font_color", "caret_color"] {
            feld.add_theme_color_override(c, TINTE);
        }
        for art in ["normal", "focus"] {
            feld.add_theme_stylebox_override(art, &kasten("sprechblase", 9.));
        }
        let post = self.post.clone();
        feld.signals().text_changed().connect(move |t| post.borrow_mut().push(Wunsch::Name(t.to_string())));
        z.add_child(&feld);
        let w = self.knopf(bild("knopf", "wuerfel"), 50., false, "Einen Namen würfeln", Wunsch::Sag(String::new()));
        let (post, mut f, mut n) = (self.post.clone(), feld.clone(), welt.saat as usize + welt.tag() as usize);
        w.signals().pressed().connect(move || {
            n += 7;
            let t = texte::ORTE[n % texte::ORTE.len()];
            f.set_text(t);
            post.borrow_mut().push(Wunsch::Name(t.into()));
        });
        z.add_child(&w);
        v.add_child(&z);
        let mut plaetze = self.stapel(5);
        for i in 1..=3 {
            plaetze.add_child(&self.speicherplatz(i, breit, s.sicher == Some(i)));
        }
        v.add_child(&plaetze);
        v.add_child(&self.wortknopf("Laden", breit, Wunsch::Blatt(Some(Blatt::Laden))));
        v.add_child(&self.wortknopf("Mitwirkende", breit, Wunsch::Blatt(Some(Blatt::Namen))));
        v.add_child(&self.wortknopf("Zum Anfang", breit, Wunsch::Blatt(Some(Blatt::Titel))));
        let mut b = self.wortknopf("Beenden", breit, Wunsch::Ende);
        b.hinweis("Das Dorf wird vorher gesichert");
        v.add_child(&b);
        beide.add_child(&v);
        beide.add_child(&self.einstellungen(s));
        beide
    }
    /// Less wood at both ends, for a word that has little room.
    fn schmal(&self, b: &mut Gd<Button>, an: bool) {
        for (art, r) in ["normal", "hover", "pressed"].into_iter().zip(if an { ["knopf_an", "knopf_an", "knopf_gedrueckt"] } else { ["knopf", "knopf_hell", "knopf_gedrueckt"] }) {
            b.add_theme_stylebox_override(art, &rahmenkasten(r, 6.));
        }
    }
    fn einstellungen(&self, s: Stand2) -> Gd<VBoxContainer> {
        let breit = (BLATTBREITE - 28.) / 2.;
        let halb = (breit - 8.) / 2.;
        let mut v = self.stapel(12);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        for (n, sinn, wert, was) in [
            ("ton", "Klänge", s.ton, Wunsch::Ton as fn(f32) -> Wunsch),
            ("plausch", "Stimmen: wer redet, ruft und jubelt", s.stimmen, Wunsch::Stimmen),
            ("musik", "Musik", s.musik, Wunsch::Musik),
        ] {
            let mut z = self.zeile(12);
            z.set_custom_minimum_size(Vector2::new(0., 42.));
            z.add_child(&self.bild(bild("knopf", n), 38., sinn));
            z.add_child(&self.regler(wert, was));
            v.add_child(&z);
        }
        let viertel = (breit - 24.) / 4.;
        let mut z = self.zeile(8);
        for (i, (t, was)) in [
            ("Vollbild", "Das Dorf und sonst nichts"),
            ("Groß", "Ein Fenster, so groß es geht"),
            ("Mittel", "Ein Fenster, vier Fünftel vom Schirm"),
            ("Klein", "Ein kleines Fenster. Daneben passt noch Arbeit"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut b = self.schalter(t, viertel, s.fenster == i, was, Wunsch::Fenster(i));
            b.add_theme_font_size_override("font_size", gross(17).min(20));
            self.schmal(&mut b, s.fenster == i);
            z.add_child(&b);
        }
        v.add_child(&z);
        let mut g = self.raster(2, 8);
        g.add_child(&self.schalter("Lichtschein", halb, s.schein, "Feuer und Laternen leuchten weicher", Wunsch::Schein));
        g.add_child(&self.schalter("Wendelin redet", halb, s.vogt, "Von selbst, oder nur auf Zuruf", Wunsch::Vogt));
        g.add_child(&self.schalter("Blut", halb, s.blut, "Im Kampf", Wunsch::Blut));
        g.add_child(&self.schalter("Fortgeschritten", halb, s.fortgeschritten, "Was die wenigsten brauchen", Wunsch::Fortgeschritten));
        v.add_child(&g);
        let drittel = (breit - 16.) / 3.;
        let mut z = self.zeile(8);
        for (i, px) in [18, 23, 29].into_iter().enumerate() {
            let mut b = self.schalter("Aa", drittel, s.schrift == i, "Schrift", Wunsch::Schrift(i));
            b.add_theme_font_size_override("font_size", px);
            z.add_child(&b);
        }
        v.add_child(&z);
        let mut z = self.zeile(8);
        for (i, (t, was)) in [
            ("Schlicht", "Harte Schatten, rauere Kanten. Für kleine Rechner"),
            ("Schön", "Weiche Schatten, glatte Kanten"),
            ("Prächtig", "Feinste Schatten, dunkle Winkel, glatteste Kanten"),
        ]
        .into_iter()
        .enumerate()
        {
            z.add_child(&self.schalter(t, drittel, s.grafik == i, was, Wunsch::Grafik(i)));
        }
        v.add_child(&z);
        if s.fortgeschritten {
            let mut z = self.zeile(8);
            let sichert = if s.tempo < 0. { "" } else { " Dein Dorf wird vorher gesichert." };
            let mut b = self.wortknopf("Leistung messen", halb, Wunsch::Messen);
            b.hinweis(&umbrich(&format!(
                "Dauert {}. Erst ein Flug über eine große Stadt, dann verschwinden kurz einzelne Teile vom Bild: So zeigt sich, was sie kosten.{sichert} Version {}.",
                crate::messung::dauert(),
                env!("CARGO_PKG_VERSION")
            )));
            z.add_child(&b);
            if crate::zeichenfaden::moeglich() {
                z.add_child(&self.schalter(
                    "Mehr Kerne",
                    halb,
                    s.zeichenfaden,
                    "Das Bild wird auf einem eigenen Kern vorbereitet. Gilt ab dem nächsten Start, noch in der Erprobung",
                    Wunsch::Zeichenfaden,
                ));
            }
            v.add_child(&z);
            // Only there do two fingers arrive as two fingers, elsewhere they are a wheel already.
            let wischt = Os::singleton().has_feature("macos") || DisplayServer::singleton().get_name() == "Wayland" || Os::singleton().has_environment("WISCHT");
            let mut z = self.zeile(8);
            z.add_child(&self.schalter("Kamera bebt mit", if wischt { halb } else { breit }, s.beben, "Die Ramme am Tor, ein Baum, der fällt", Wunsch::Beben));
            if wischt {
                z.add_child(&self.schalter(
                    "Wischen zoomt",
                    halb,
                    s.wischt_nah,
                    "Aus: Wischen schiebt das Tal. An: Es holt heran, wie ein Mausrad. Gut für die Magic Mouse",
                    Wunsch::Wischen,
                ));
            }
            v.add_child(&z);
        }
        v
    }
    /// A place to save to, written like the rows one loads from.
    fn speicherplatz(&self, i: u32, breit: f32, gefragt: bool) -> Gd<Button> {
        let k = crate::kurz(i);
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
                z.add_child(&self.text(&k.datum(), 17, true));
                format!("Platz {i} überschreiben? Da wohnen schon {} Leute, gesichert am {}.", k.leute, k.wann)
            }
            None if crate::gibt_es(i) => {
                z.add_child(&self.text("Diese Seite ist zerrissen", 18, true));
                format!("Platz {i}. Ein Klick sichert dieses Dorf hier.")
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
    fn staende(&self) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        for i in [0, 1, 2, 3, crate::VORIGES] {
            let Some(k) = crate::kurz(i) else {
                // Half a file is still a file: better a torn page than a village that is suddenly gone.
                if crate::gibt_es(i) {
                    let mut z = self.zeile(12);
                    z.add_child(&self.bild(bild("grund", "trauer"), 54., ""));
                    z.add_child(&self.titel("Diese Seite ist zerrissen", 23, true));
                    z.add_child(&self.luft());
                    z.add_child(&self.text(
                        &if i == 0 {
                            "Zuletzt gespielt".into()
                        } else if i == crate::VORIGES {
                            "Das Dorf davor".into()
                        } else {
                            format!("Gesichert unter {i}")
                        },
                        16,
                        true,
                    ));
                    v.add_child(&z);
                }
                continue;
            };
            let mut z = self.zeile(12);
            z.add_child(&self.bild(bild("rang", &k.rang), 54., ""));
            let mut n = self.stapel(0);
            n.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            n.set_custom_minimum_size(Vector2::new(230., 0.));
            n.add_child(&self.titel(&k.name, 23, true));
            let platz = match i {
                0 => "Zuletzt gespielt".to_string(),
                crate::VORIGES => "Das Dorf davor".into(),
                i => format!("Gesichert unter {i}"),
            };
            n.add_child(&self.text(&platz, 16, true));
            z.add_child(&n);
            z.add_child(&self.bild(bild("knopf", "leute"), 28., ""));
            let mut l = self.text(&k.leute.to_string(), 20, true);
            l.set_custom_minimum_size(Vector2::new(36., 0.));
            z.add_child(&l);
            z.add_child(&self.text(&k.datum(), 19, true));
            z.add_child(&self.luft());
            z.add_child(&self.text(&k.wann, 17, true));
            stumm(&z.clone().upcast());
            v.add_child(&self.zeilenknopf(&mut z, BLATTBREITE, Wunsch::Laden(i)));
        }
        v
    }
    /// The first line large, then the flight, and beside each other what the single parts of a picture cost.
    fn messblatt(&self, t: &str) -> Gd<VBoxContainer> {
        let mut v = self.stapel(10);
        let mut teile = t.split("\n\n");
        let mut oben = self.stapel(2);
        for (i, z) in teile.next().unwrap_or("").lines().enumerate() {
            oben.add_child(&if i == 0 { self.titel(z, 34, false) } else { self.text(z, 18, false) });
        }
        v.add_child(&oben);
        let mut z = self.zeile(34);
        // How long the loading took only stands in the text to send.
        for t in teile.take(2) {
            let mut s = self.stapel(4);
            let mut g = self.raster(2, 2);
            g.add_theme_constant_override("h_separation", 22);
            for (i, t) in t.lines().enumerate() {
                if i == 0 {
                    s.add_child(&self.text(t, 17, false));
                } else if let Some((was, zahl)) = t.rsplit_once(' ') {
                    let mut l = self.text(was, 15, false);
                    l.set_h_size_flags(SizeFlags::EXPAND_FILL);
                    g.add_child(&l);
                    let mut l = self.text(zahl, 15, false);
                    l.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
                    g.add_child(&l);
                }
            }
            s.add_child(&g);
            z.add_child(&s);
        }
        v.add_child(&z);
        let mut z = self.zeile(14);
        z.add_child(&self.wortknopf("Datei zeigen", 200., Wunsch::Messdatei));
        let mut l = self.satz("Zum Verschicken. Derselbe Text liegt auch in der Zwischenablage.", 17, 330.);
        l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&l);
        v.add_child(&z);
        v
    }
    /// The last page of a village.
    /// Four numbers, how many we are now, and what one laughed about most.
    fn jahresblatt(&self, welt: &Welt, an: bool) -> Option<Gd<VBoxContainer>> {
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
    fn ende(&self, welt: &Welt) -> Gd<VBoxContainer> {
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
    fn taeler(&self, saat: u64, kenner: bool) -> Gd<VBoxContainer> {
        let mut v = self.stapel(16);
        let mut z = self.zeile(18);
        for saat in regeln::tal::Talart::angebot(saat) {
            let mut r = self.rahmen("sprechblase", 12.);
            let mut s = self.stapel(10);
            // Still being painted: an hourglass on the parchment.
            let (karte, name, gaben) = fernes_tal(saat)
                .map_or((None, "…".into(), [Ware::Korn, Ware::Stamm, Ware::Eisen, Ware::Fisch].map(|w| (w, 0.))), |t| (Some(als_bild(&t.karte)), t.name, t.gaben));
            let mut k = self.knopf(karte.or_else(|| bild("lage", "wartet")), 290., false, "Hier anfangen", Wunsch::Neu(saat));
            k.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            s.add_child(&k);
            s.add_child(&self.wortknopf(&name, 290., Wunsch::Neu(saat)));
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
    fn namen(&self) -> (Gd<ScrollContainer>, Gd<Control>) {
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
    fn titelblatt(&self, gross: Vector2) -> Gd<Control> {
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
        if (0..=crate::VORIGES).any(crate::gibt_es) {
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
const ABBLASEN: &str = "Doch nicht. Noch steht kein Stein, alles kommt zurück";
/// One thing that changes with the next stage.
struct Folge {
    bild: (&'static str, &'static str),
    zahl: String,
    gut: bool,
    sagt: String,
}
fn folge(ordner: &'static str, name: &'static str, zahl: String, gut: bool, sagt: String) -> Folge {
    Folge { bild: (ordner, name), zahl, gut, sagt }
}
fn mehrkosten(welt: &Welt, n: i32) -> Folge {
    let wann = if welt.zahlt_sold() { "an jedem Zahltag" } else { "am Zahltag, sobald es einen gibt" };
    folge("ware", "taler", format!("−{n}"), false, format!("Will gepflegt sein: {n} Taler mehr {wann}"))
}
/// What a rank asks for: its picture and its name.
fn bedingung(was: &str) -> (&'static str, &'static str, &'static str) {
    match was {
        "leute" => ("knopf", "leute", "Einwohner"),
        "satt" => ("grund", "satt", "Alle satt"),
        "warm" => ("grund", "warm", "Alle warm"),
        "dach" => ("grund", "dach", "Alle unter eigenem Dach"),
        "winter" => ("zeit", "winter", "Ein Winter ohne Not"),
        "strasse" => ("bau", "hauptstrasse", "Feste Hauptstraße vom Burgtor über den Markt"),
        "burg" => ("bau", "burg", "Ausbau der Burg"),
        "land" => ("knopf", "karte", "Gebiete im Tal"),
        "ansehen" => ("grund", "wort", "Ansehen bei den Nachbarn"),
        "gewerke" => ("knopf", "bauen", "Verschiedene Gewerke, die arbeiten"),
        "vorhaben" => ("bau", "glockenturm", "Ein großes Vorhaben. In der Burg steht, welche es gibt"),
        "ring" => ("knopf", "ring", "Eine Mauer rundum, mit Tor"),
        "kirche" => ("bau", "stadtkirche", "Teile der Stadtkirche, die stehen"),
        _ => ("grund", "dank", "Zufriedene Haushalte"),
    }
}
fn burgwirkung(welt: &Welt) -> Vec<Folge> {
    use regeln::truppe::truhengriff;
    let stufe = welt.bauten[0].stufe;
    let [alt, neu] = [stufe, stufe + 1].map(|s| (truhengriff(s) * 100.).round() as i32);
    let (n, alle) = (stufe + 1, Art::BURG.len());
    vec![
        folge("bau", "lager", format!("+{}", regeln::bauen::BURGKELLER), true, format!("Tiefere Keller: {} Ladungen mehr passen in die Burg", regeln::bauen::BURGKELLER)),
        folge("knopf", "dieb", format!("{neu} %"), true, format!("Kommt ein Räuber an die Truhe, erwischt er {neu} von 100 Talern. Jetzt wären es {alt}.")),
        folge("rang", "reichsstadt", format!("{n}/{alle}"), true, format!("Teil {n} von {alle}. Für die Reichsstadt müssen alle stehen.")),
        mehrkosten(welt, welt.unterhalt_mehr(1, 0)),
    ]
}
fn mauerwirkung(welt: &Welt, stufe: u8) -> Vec<Folge> {
    use regeln::streife::SCHRECKT;
    let von = (stufe - 1).min(2) as usize;
    let bis = stufe.min(2) as usize;
    let prozent = |x: f32| (x * 100.).round() as i32;
    let wenn = if welt.ring.zu { "" } else { " Aber erst, wenn der Ring zu ist." };
    let rest = |dieb: usize| [von, bis].map(|s| prozent(SCHRECKT[dieb][s]));
    let ([ra, rn], [da, dn]) = (rest(0), rest(1));
    let mut v = vec![
        folge("gesicht", "raeuber", format!("{rn} %"), true, format!("Von 100 Banden trauen sich noch {rn} her, vorher {ra}.{wenn}")),
        folge("knopf", "dieb", format!("{dn} %"), true, format!("Von 100 Dieben versuchen es noch {dn}, vorher {da}.{wenn}")),
    ];
    if stufe == 1 {
        let [alt, neu] = regeln::leute::TORHAELT;
        let mehr = prozent(neu / alt - 1.);
        v.push(folge("bau", "tor", format!("+{mehr} %"), true, format!("So viel länger hält das Tor den Baumstamm aus. Und durch Stein hackt sich keiner.")));
    }
    let stuecke = welt.bauten.iter().filter(|b| b.wehr.is_some() && b.stufe < stufe.min(regeln::ring::hoechste(b.art))).count() as i32;
    v.push(mehrkosten(welt, welt.unterhalt_mehr(0, stuecke)));
    v
}
/// Everything the sheets about territories show.
fn landstempel(welt: &Welt) -> u64 {
    stempel(|h| {
        (welt.taler, welt.bauten.len(), welt.erlaubt(Art::Vorposten)).hash(h);
        welt.land.gebiete.iter().for_each(|g| (g.eigen, g.lager.is_some(), g.kauf.is_some(), g.marken.iter().filter(|m| m.steht).count()).hash(h));
        welt.adern.iter().for_each(|a| (a.menge > 0, a.auftrag, a.wissen as u8, a.was as u8).hash(h));
        welt.banden.iter().for_each(|b| (b.lager, b.koepfe).hash(h));
        welt.dorf().filter(|m| welt.ist_wache(m)).count().hash(h);
    })
}
fn klatschstempel(welt: &Welt, h: &mut impl std::hash::Hasher) {
    if let Some(v) = &welt.vorfall {
        (v.id, v.stand as u8, v.punkte, (0..3).map(|k| welt.wahl_moeglich(k)).collect::<Vec<_>>()).hash(h);
    }
    welt.meister_wartet().for_each(|x| (x.mensch, x.art as u8).hash(h));
    let Some(g) = welt.gehoertes() else { return };
    (g.mensch, g.tag, welt.runde_moeglich()).hash(h);
    let wachen = || welt.dorf().filter(|m| welt.ist_wache(m));
    (welt.vorsorge.map(|v| v as u8), welt.vorsorge_moeglich(), welt.vorhaben.is_some(), wachen().count(), wachen().any(|m| m.posten.is_some())).hash(h);
    match g.was {
        regeln::nacht::Klatsch::Ader(i) => welt.adern[i as usize].auftrag.hash(h),
        regeln::nacht::Klatsch::Markt(_, w, _) => welt.kerben[w as usize].hash(h),
        _ => {}
    }
}
/// The arms of the three lords, by werkzeug/wappen.py.
pub const WAPPEN: [&str; 3] = ["wappen0", "wappen1", "wappen2"];
/// A face for each figure.
pub fn gesicht(m: &regeln::leute::Mensch) -> Option<Gd<Texture2D>> {
    let art = match m.wer {
        regeln::leute::Wer::Mann => "mann",
        regeln::leute::Wer::Frau => "frau",
        regeln::leute::Wer::Kind => "kind",
    };
    match (m.rolle, art) {
        // A thief has a name, a robber only a grudge.
        (Rolle::Raeuber(_), _) => {
            return bild(
                "gesicht",
                if m.name == "Räuber" {
                    "raeuber"
                } else if m.name.contains(" von ") {
                    "fremd_soldat"
                } else {
                    "dieb"
                },
            );
        }
        (Rolle::Haendler(_), _) => {
            let n = [("Krämer", "kraemer"), ("Salz", "salz"), ("Tuch", "tuch"), ("Korn", "korn")].into_iter().find(|n| m.name.starts_with(n.0));
            return bild("gesicht", &format!("haendler_{}", n.map_or("kraemer", |n| n.1)));
        }
        (Rolle::Fremder, _) if regeln::meister::kopf(m.gesicht).is_some() => {}
        (Rolle::Fremder, _) if m.gesicht == regeln::bulle::KOPF => {}
        (Rolle::Fremder, _) if m.gesicht == regeln::kirche::MEISTERKOPF => return bild("gesicht", "mann3"),
        (Rolle::Fremder, _) if m.name.contains(" von ") || m.name.starts_with("Haupt") && !m.name.contains("a. D.") => {
            return bild("gesicht", if art == "frau" { "frau4" } else { "fremd_soldat" });
        }
        (Rolle::Fremder, _) if m.name == "Bruder Ingbert" => return bild("gesicht", "mann5"),
        (Rolle::Fremder, _) if m.name == "Graf Kuno" => return bild("gesicht", "mann7"),
        (Rolle::Fremder, _) if m.name == "Frau Walburga" => return bild("gesicht", "frau2"),
        (Rolle::Fremder, _) if m.name == "Abt Ambros" => return bild("gesicht", "mann5_1"),
        // An aunt looks like everybody's aunt.
        (Rolle::Fremder, _) if m.gesicht >= regeln::beistand::MUHME => return bild("gesicht", "frau3_2"),
        (Rolle::Fremder, _) => {
            let n = ["spielmann", "bader", "soldat", "pilger", "gauner"].get((m.gesicht.max(40) as usize - 40) / 7);
            return bild("gesicht", &format!("fremd_{}", n.unwrap_or(&"bote")));
        }
        _ => {}
    }
    bildnis(m.wer, m.gesicht)
}
/// The portrait of somebody from the village, even of one who has left.
fn bildnis(wer: regeln::leute::Wer, gesicht: u8) -> Option<Gd<Texture2D>> {
    let art = match wer {
        regeln::leute::Wer::Mann => "mann",
        regeln::leute::Wer::Frau => "frau",
        regeln::leute::Wer::Kind => "kind",
    };
    let n = regeln::leute::koepfe(wer);
    // Painted once, and three times as a cousin of it by werkzeug/bildnisse.py.
    let vetter = [String::new(), "_1".into(), "_2".into(), "_3".into()][(gesicht / n % 4) as usize].clone();
    bild("gesicht", &format!("{art}{}{vetter}", gesicht % n)).or_else(|| bild("knopf", "leute"))
}
/// The valley from above, painted from the rules.
fn landkarte(welt: &Welt) -> Gd<Texture2D> {
    let st = stempel(|h| {
        (welt.stunde() as i32 / 3, welt.tag()).hash(h);
        welt.bauten.iter().for_each(|b| b.id.hash(h));
        welt.land.gebiete.iter().for_each(|g| g.eigen.hash(h));
    });
    let haeuser = |w: &Welt| w.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>();
    // A new sheet is painted beside the game, the old one hangs until it is dry.
    let mut maler = MALER.lock().unwrap_or_else(|e| e.into_inner());
    let neu = maler.0.take().filter(|x| x.0 == welt.saat);
    KARTE_HIER.with_borrow_mut(|k| {
        if let Some((saat, st, d)) = neu {
            *k = Some((saat, st, als_bild(&d)));
        }
        // The very first one is bare green for a few pictures.
        let x = match k {
            Some(x) if x.0 == welt.saat => x,
            _ => k.insert((welt.saat, !st, einfarbig())),
        };
        if x.1 != st && !maler.1 {
            maler.1 = true;
            let (saat, land, haeuser, zeit) = (welt.saat, welt.land.clone(), haeuser(welt), welt.jahreszeit());
            std::thread::spawn(move || {
                let d = im_jahr(male_karte(&land, &haeuser), zeit);
                *MALER.lock().unwrap_or_else(|e| e.into_inner()) = (Some((saat, st, d)), false);
                KARTENSTAND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
        x.2.clone()
    })
}
/// The map of a village that is about to be built, for the curtain before it.
pub fn karte_von(welt: &Welt) -> Vec<u8> {
    im_jahr(male_karte(&welt.land, &welt.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>()), welt.jahreszeit())
}
/// The map wears the season like the valley: gold in the woods in autumn, white over everything in winter.
fn im_jahr(mut d: Vec<u8>, zeit: u32) -> Vec<u8> {
    for p in d.as_chunks_mut::<4>().0 {
        let [r, g, b, _] = p.map(|x| x as f32);
        let hell = (r * 0.3 + g * 0.55 + b * 0.15) / 255.;
        // How green it is: meadow and wood, not roofs, paths, rock or water.
        let gruen = ((g - r.max(b)) / 14.).clamp(0., 1.);
        let (ziel, wieviel) = match zeit {
            2 => ([255. * (0.55 + 0.55 * hell), 255. * (0.18 + 0.78 * hell), 255. * (0.03 + 0.42 * hell)], gruen * (0.85 - 0.75 * hell).max(0.15)),
            3 if b > r + 20. && b > g => ([190., 212., 226.], 0.6),
            3 => ([255. * (0.30 + 0.72 * hell), 255. * (0.33 + 0.72 * hell), 255. * (0.40 + 0.70 * hell)], 0.3 + 0.62 * gruen),
            _ => return d,
        };
        for (x, z) in p.iter_mut().zip(ziel) {
            *x = (*x as f32 + (z - *x as f32) * wieviel).clamp(0., 255.) as u8;
        }
    }
    d
}
/// The finished sheet with its valley and its state, and whether somebody is painting.
static MALER: std::sync::Mutex<(Option<(u64, u64, Vec<u8>)>, bool)> = std::sync::Mutex::new((None, false));
static KARTENSTAND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn kartenstand() -> u32 {
    KARTENSTAND.load(std::sync::atomic::Ordering::Relaxed)
}
/// Side of the painted map in points, three for each field.
const KARTENSEITE: i32 = regeln::land::N as i32 * 3;
fn einfarbig() -> Gd<Texture2D> {
    let mut b = Image::create_empty(4, 4, false, image::Format::RGBA8).unwrap();
    b.fill(Color::from_rgba8(146, 157, 97, 255));
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
pub fn als_bild(d: &[u8]) -> Gd<Texture2D> {
    let b = Image::create_from_data(KARTENSEITE, KARTENSEITE, true, image::Format::RGBA8, &PackedByteArray::from(d)).unwrap();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
/// Maps of valleys nobody lives in yet, painted beside the game.
static FERNE: std::sync::Mutex<Vec<(u64, Option<FernesTal>)>> = std::sync::Mutex::new(Vec::new());
#[derive(Clone)]
struct FernesTal {
    karte: Vec<u8>,
    name: String,
    /// Bread, wood, ore and fish, as they really lie there.
    gaben: [(Ware, f32); 4],
}
/// Has the three valleys painted; how many of them are ready.
pub fn taeler_malen(saat: u64) -> usize {
    let mut f = FERNE.lock().unwrap_or_else(|e| e.into_inner());
    let drei = regeln::tal::Talart::angebot(saat);
    for s in drei {
        if !f.iter().any(|x| x.0 == s) {
            f.push((s, None));
            std::thread::spawn(move || {
                let w = Welt::neu(s);
                let karte = male_karte(&w.land, &w.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>());
                let d = FernesTal { karte, name: w.land.gebiete[0].name.clone(), gaben: w.gaben() };
                if let Some(x) = FERNE.lock().unwrap_or_else(|e| e.into_inner()).iter_mut().find(|x| x.0 == s) {
                    x.1 = Some(d);
                }
            });
        }
    }
    if f.len() > 12 {
        f.retain(|x| drei.contains(&x.0) || x.1.is_none());
    }
    f.iter().filter(|x| drei.contains(&x.0) && x.1.is_some()).count()
}
fn fernes_tal(saat: u64) -> Option<FernesTal> {
    FERNE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|x| x.0 == saat).and_then(|x| x.1.clone())
}
fn male_karte(l: &regeln::Land, haeuser: &[(Ort, Art)]) -> Vec<u8> {
    let n = regeln::land::N;
    let mut d = vec![[0u8; 3]; n * n];
    use regeln::tal::Talart::*;
    let (wiese, wasser) = match l.talart() {
        Moor => ([160., 149., 92.], [98., 122., 126.]),
        Steingrund => ([152., 168., 112.], [92., 140., 156.]),
        Weiherfeld => ([180., 182., 108.], [92., 140., 156.]),
        _ => ([166., 178., 110.], [92., 140., 156.]),
    };
    for (i, p) in d.iter_mut().enumerate() {
        let o = regeln::Land::ort(i);
        let (y, r) = (l.y(o), l.y([o[0] + 1.5, o[1] + 1.5]));
        let licht = 1. + (y - r) * 0.28;
        let c = if l.furt(o) {
            [196., 182., 140.]
        } else if y < 0. || l.im_bach(o) {
            wasser
        } else if l.fels[i] {
            [158., 150., 138.]
        } else if l.belag[i] == 2 {
            [226., 206., 164.]
        } else if l.belag[i] > 0 || l.pfad[i] > 0.4 {
            [205., 172., 120.]
        } else {
            wiese
        };
        let g = l.gebiet(o);
        let rand = y >= 0. && [[1., 0.], [0., 1.]].iter().any(|d| l.gebiet([o[0] + d[0], o[1] + d[1]]) != g);
        let f = if rand {
            0.55
        } else if l.gebiete[g].eigen {
            1.06
        } else {
            0.8
        } * licht.clamp(0.7, 1.3);
        *p = c.map(|x: f32| (x * f).clamp(0., 255.) as u8);
    }
    // The ground is drawn soft, trees and roofs on top of it round and sharp.
    const G: usize = 3;
    let seite = KARTENSEITE;
    let feld = |i: i32, j: i32| d[(j.clamp(0, n as i32 - 1) as usize) * n + i.clamp(0, n as i32 - 1) as usize];
    let mut weich = vec![0u8; (seite * seite * 3) as usize];
    for (k, p) in weich.chunks_exact_mut(3).enumerate() {
        let (x, y) = (((k as i32 % seite) as f32 + 0.5) / G as f32 - 0.5, ((k as i32 / seite) as f32 + 0.5) / G as f32 - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let e = [feld(i as i32, j as i32), feld(i as i32 + 1, j as i32), feld(i as i32, j as i32 + 1), feld(i as i32 + 1, j as i32 + 1)];
        for q in 0..3 {
            let w = |k: usize| e[k][q] as f32;
            p[q] = ((w(0) * (1. - u) + w(1) * u) * (1. - v) + (w(2) * (1. - u) + w(3) * u) * v) as u8;
        }
    }
    let mut d = weich;
    let mut punkt = |o: Ort, c: [f32; 3], r: f32| {
        let (x, y) = ((o[0] + n as f32 / 2.) * G as f32, (o[1] + n as f32 / 2.) * G as f32);
        let w = r.ceil() as i32 + 1;
        for j in (y as i32 - w).max(0)..(y as i32 + w + 1).min(seite) {
            for i in (x as i32 - w).max(0)..(x as i32 + w + 1).min(seite) {
                let (dx, dy) = (i as f32 + 0.5 - x, j as f32 + 0.5 - y);
                let a = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.);
                if a > 0. {
                    // Lit from the upper left, like everything else.
                    let l = 1. - 0.22 * (dx + dy) / r;
                    let k = ((j * seite + i) * 3) as usize;
                    for q in 0..3 {
                        d[k + q] = (d[k + q] as f32 * (1. - a) + (c[q] * l).clamp(0., 255.) * a) as u8;
                    }
                }
            }
        }
    };
    for b in l.baeume.iter().filter(|b| b.reif()) {
        punkt(b.ort, if b.form > 2 { [62., 94., 60.] } else { [98., 128., 62.] }, 4.6);
    }
    for &(ort, art) in haeuser {
        let burg = art == Art::Burg;
        let r = if burg {
            21.
        } else if art.reihe() {
            3.
        } else {
            7.5
        };
        punkt(ort, [70., 38., 24.], r + 1.6);
        punkt(
            ort,
            if burg {
                [138., 128., 118.]
            } else if art.reihe() {
                [150., 140., 128.]
            } else {
                [190., 88., 56.]
            },
            r,
        );
    }
    mit_stufen(&d, seite as usize)
}
/// The picture as the graphics card wants it, with all its smaller sizes, so that nothing is left to do in the game.
fn mit_stufen(d: &[u8], seite: usize) -> Vec<u8> {
    let mut aus = Vec::with_capacity(seite * seite * 16 / 3 + 16);
    d.as_chunks::<3>().0.iter().for_each(|p| aus.extend([p[0], p[1], p[2], 255]));
    let (mut von, mut s) = (0, seite);
    while s > 1 {
        let (klein, ende) = (s / 2, aus.len());
        for y in 0..klein {
            for x in 0..klein {
                for q in 0..4 {
                    let p = |i: usize, j: usize| aus[von + ((2 * y + j) * s + 2 * x + i) * 4 + q] as u32;
                    let m = (p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1) + 2) / 4;
                    aus.push(m as u8);
                }
            }
        }
        (von, s) = (ende, klein);
    }
    aus
}
