//! Everything drawn over the village: shelf, sundial, build bar, panels.
//! Buttons only leave wishes; the game picks them up in the same picture.
use crate::formen::lade;
use crate::rat;
use crate::strecke::Arbeit;
use crate::texte;
use crate::wappen;
use crate::wendelin::{self, Spruch};
use crate::zettel::{self, Hinweis, Zettel};
use crate::zug::Zugstand;
use godot::builtin::Side;
use godot::classes::control::{GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::*;
use godot::prelude::*;
use landschaft::karte::Gegend;
use regeln::bauen::{Betrieb, Lage};
use regeln::leute::Rolle;
use regeln::pegel::Fach;
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, REIHE, Stand};
use regeln::{Art, Befehl, Ort, Ware, Welt, strasse::Decke};
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

mod anbauten;
mod aufstieg;
mod beliebt;
mod bilder;
mod botentafel;
mod bruecken;
mod burg;
mod doerfer;
mod einstellungen;
mod haus;
mod heer;
mod jahresband;
mod karte;
mod kirche;
mod land;
mod landbild;
mod landtafel;
mod leiste;
mod markt;
mod mensch;
mod nachbartafel;
mod raubtafel;
mod rottenleiste;
mod schweben;
mod seite;
mod titel;
mod urkunde;
mod vorratszettel;
mod werk;
pub use werk::vermiss;
mod chronik;
mod erlasse;
mod spruch;
mod winter;
pub use self::hausbuch::seite_zu;
pub use self::heer::musterbogen;
pub use self::titel::{aufbruch, taufname};
pub use self::{
    bilder::*,
    karte::*,
    raubtafel::{Raubentwurf, Raubwunsch},
    rottenleiste::*,
    schweben::*,
    werk::*,
};
use self::{burg::*, land::*, leiste::*, mensch::*};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Wahl {
    #[default]
    Nichts,
    Bau(u32),
    Zelt(u32),
    Mensch(u32),
    Ader(usize),
    Gebiet(usize),
    /// The little build menu at a spot of free ground.
    Platz(Ort),
    /// A house of another lord.
    Nachbar(u32),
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
    /// Troops are led: the left button chooses, the right one sends.
    Heer,
}
impl Modus {
    /// Something is being put on the ground: what lies above it makes room.
    pub fn baut(self) -> bool {
        !matches!(self, Modus::Schau | Modus::Wache | Modus::Posten(_) | Modus::Versetzen(_) | Modus::Heer)
    }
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
    Erlasse,
    Regal,
    Karte,
    Markt,
    /// The tax, and where the money comes from and goes.
    Truhe,
    Leute,
    Menue,
    Laden(Option<u32>),
    /// Village and selected earlier save.
    Frueher(u32, u32),
    Loeschen(u32, (u64, u64)),
    Namen,
    /// Three valleys to choose from before a new village.
    Tal(usize, Option<u32>),
    /// How well this machine draws the village.
    Messung,
    /// Sound, letters and light, before there is a village.
    Einstellungen,
    /// Wendelin's house book.
    Hausbuch,
    Titel,
    /// The village could not be saved: stay, once more, or go without.
    Ungesichert,
    /// Nobody lives here any more.
    Ende,
    /// On the first morning of spring: what the last year was like.
    Jahr,
    /// The deed with which the place gets another name.
    Urkunde,
    /// How far things reach, what is ordered and what stands open in the cold.
    Winter,
    /// What was decided, and what became of it.
    Chronik,
}
impl Blatt {
    /// The sheet of that name, for the tools that look at one after the other.
    pub fn nach(name: &str) -> Option<Blatt> {
        Some(match name {
            "erlasse" => Blatt::Erlasse,
            "regal" => Blatt::Regal,
            "karte" => Blatt::Karte,
            "markt" => Blatt::Markt,
            "truhe" | "beutel" => Blatt::Truhe,
            "leute" => Blatt::Leute,
            "winter" => Blatt::Winter,
            "chronik" => Blatt::Chronik,
            "jahr" => Blatt::Jahr,
            "menue" => Blatt::Menue,
            "titel" => Blatt::Titel,
            "namen" => Blatt::Namen,
            "einstellungen" => Blatt::Einstellungen,
            "tal" => Blatt::Tal(0, None),
            "laden" => Blatt::Laden(None),
            "urkunde" => Blatt::Urkunde,
            "hausbuch" => Blatt::Hausbuch,
            _ => return None,
        })
    }
    /// Sheets that open from the title as well.
    pub fn vorn(self) -> bool {
        matches!(self, Blatt::Laden(_) | Blatt::Frueher(..) | Blatt::Loeschen(..) | Blatt::Namen | Blatt::Tal(..) | Blatt::Messung | Blatt::Einstellungen | Blatt::Ungesichert)
    }
}
#[derive(Clone, Debug)]
pub enum Wunsch {
    /// A slip leads somewhere: first remember what one is at.
    Ruf(Box<Wunsch>),
    /// Back to it.
    Rueckweg,
    Tu(Befehl),
    Modus(Modus),
    Rotte(Rottenwunsch),
    Raub(Raubwunsch),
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
    /// Open the household list, least healthy first when true.
    Familien(bool),
    /// Opens the house book at this page, or turns to it.
    Buch(crate::hausbuchtexte::Seite),
    BuchZurueck,
    Tempo(f32),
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
    Loeschen((u64, u64)),
    Ton(f32),
    Musik(f32),
    /// Those who talk, shout and cheer.
    Stimmen(f32),
    /// 0 the full screen, 1 the largest window, 2 and 3 smaller ones.
    Fenster(usize),
    /// Turns to this page of the settings.
    Reiter(usize),
    Blut,
    Beben,
    Wischen,
    /// When fewer pictures are painted: 0 never, 1 while the cable is out, 2 always.
    Strom(usize),
    Schein,
    /// Size of the letters and richness of the picture, three steps each, only ever chosen by hand.
    Schrift(usize),
    Grafik(usize),
    /// True: as fine as it goes. False: what looks nearly the same and runs better, see `Spiel::malweise`.
    Kanten(bool),
    /// Wendelin speaks up by himself, or only when asked.
    Vogt,
    Zeichenfaden,
    /// He reads out the year on the first morning of spring, or keeps it to himself.
    Jahresblatt,
    /// Leads to where most of this good lies, the next click to the next place.
    Wo(Ware),
    /// Back to the castle.
    Burg,
    /// Up the first tower, from here and out to there.
    Ausblick(Ort, Ort),
    /// Flies over a known village and counts the pictures.
    /// The short one with everything in it, or the long run.
    Messen(bool),
    /// Opens the folder with its numbers.
    Messdatei,
    Ende,
    /// Tries again to save, and then does what was asked for.
    Nochmal,
    /// Does it without saving.
    Ohne,
    Bodenschau,
    /// The older news.
    Nachlese,
    /// Only what the people were up to, or only what became of the village.
    Nachlesen(bool),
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
    /// Only a sound.
    Klang(&'static str),
    Belag(Decke),
    Weg(Arbeit),
    WegZurueck,
    WegFertig,
    Hauptstrasse,
    /// Explains what was touched, in few words beside the mouse.
    Sag(String),
}
pub type Post = Rc<RefCell<Vec<Wunsch>>>;

pub fn schluessel(name: &str) -> String {
    name.to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss")
}
/// The tool behind a button of the build bar.
pub fn werkzeug(a: Art) -> Modus {
    match a {
        Art::Mauer => Modus::Zug,
        Art::Weg => Modus::Reihe(a),
        _ => Modus::Bau(a),
    }
}

/// Does the open row of houses belong to what the hand holds? Only one thing lights up at a time.
pub fn passt_ins_fach(m: Modus, g: usize) -> bool {
    match m {
        Modus::Bau(a) | Modus::Reihe(a) => GRUPPEN[g].contains(&a),
        Modus::Zug | Modus::Wache => GRUPPEN[g].contains(&Art::Mauer),
        Modus::Schau => true,
        _ => false,
    }
}
/// The themes of the build bar and what belongs to each. A workshop stands behind the house it leans on.
pub const GRUPPEN: [&[Art]; 8] = [
    &[Art::Weg],
    &[Art::Wohnhaus, Art::Brunnenhaus, Art::Gaestehaus],
    &[Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Foerster, Art::Berghuette, Art::Steinbruch, Art::Stollen],
    &[Art::Uferhaus, Art::Fischer, Art::Salzerei, Art::Bauernhof, Art::Acker, Art::Weide, Art::Ochsenstall, Art::Muehle, Art::Backstube],
    &[Art::Handwerkerhaus, Art::Schmiede],
    &[Art::Lager, Art::Karrenschuppen, Art::Keller, Art::Marktplatz, Art::Marktkreuz],
    &[
        Art::Taverne,
        Art::Braukeller,
        Art::Hopfengarten,
        Art::Weinberg,
        Art::Kelter,
        Art::Gaestekammer,
        Art::Festplatz,
        Art::Garten,
        Art::Kapelle,
        Art::Pranger,
        Art::Glockenturm,
        Art::Stadtkirche,
    ],
    &[Art::Burg, Art::Wachturm, Art::Mauer, Art::Tor, Art::Vorposten],
];
const GRUPPENNAMEN: [&str; 8] = ["Wege", "Wohnen", "Rohstoffe", "Nahrung", "Handwerk", "Handel", "Dorfleben", "Burg"];
/// What a theme is about, not its first house: at this size one little roof looks like the next.
const GRUPPENBILD: [(&str, &str); 8] =
    [("bau", "kiesweg"), ("bau", "wohnhaus"), ("ware", "stamm"), ("ware", "brot"), ("ware", "werkzeug"), ("ware", "taler"), ("bau", "festplatz"), ("bau", "burg")];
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
        Art::Weinberg | Art::Kelter => ("ware", "wein"),
        Art::Hopfengarten => ("ware", "hopfen"),
        Art::Marktplatz => ("ware", "taler"),
        Art::Taverne => ("grund", "dank"),
        Art::Vorposten => ("knopf", "karte"),
        Art::Wachturm => ("knopf", "wache"),
        // The four huts others lean on.
        Art::Forsthuette | Art::Uferhaus | Art::Bauernhof | Art::Berghuette | Art::Handwerkerhaus => ("knopf", "anbau"),
        _ => return None,
    })
}
pub mod antwort;
mod aushang;
pub mod bogen;
mod hausbuch;
mod warum;
mod wehrtafel;
/// So many seconds an idle mouse keeps what lies under it.
const RUHT: f32 = 3.;
const KARTE: f32 = 226.;
/// Between a sheet and what hangs around it.
const LUFT: f32 = 8.;
/// All sheets with lists are as wide as this inside, with the scroll bar.
const BLATTBREITE: f32 = 920.;
const ROLLBALKEN: f32 = 22.;
/// Between the slips on a sheet.
const BOGENLUFT: i32 = 12;
/// Room for a face with its name, and how many of them stand side by side.
fn kopfbreite() -> f32 {
    ((BLATTBREITE - ROLLBALKEN + 6.) / kopfspalten() as f32 - 6.).floor()
}
fn kopfspalten() -> i32 {
    ((BLATTBREITE - ROLLBALKEN + 6.) / (94. * SCHRIFT.get() + 6.)) as i32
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
    /// There is a battery in this machine.
    pub akku: bool,
    /// When it saves power, see `Wunsch::Strom`.
    pub strom: usize,
    pub schein: bool,
    pub vogt: bool,
    pub zeichenfaden: bool,
    pub jahr: bool,
    pub regen: bool,
    pub saat: u64,
    pub schrift: usize,
    pub grafik: usize,
    pub volle_kanten: bool,
    /// What the way back leads to: the tool that was in the hand, or what was chosen.
    pub rueckweg: Option<(Modus, Wahl)>,
    pub frage: Option<u32>,
    /// What was asked for and waits for a second click.
    pub will: Option<Vorsatz>,
    pub stimmen: f32,
    /// Fullscreen, or how large the window is, see `Wunsch::Fenster`.
    pub fenster: usize,
    pub reiter: usize,
    /// The place where another village lies that one more click would write over.
    pub sicher: Option<u32>,
    pub ungesichert: Option<crate::ablage::Fehler>,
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
    /// What stood here before stays in sight until the new one has found its size, and for how many pictures more.
    vorher: Option<(Gd<Control>, u8)>,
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
        Self { knoten: k.upcast(), stempel: 0, vorher: None }
    }
    /// Builds anew only when something it shows has changed.
    fn setze(&mut self, stempel: u64, baue: impl FnOnce() -> Option<Gd<Control>>) {
        if self.stempel == stempel {
            return;
        }
        self.stempel = stempel;
        self.vorher = None;
        leeren(&self.knoten);
        if let Some(k) = baue() {
            self.knoten.add_child(&k);
        }
    }
    /// The same thing with something changed on it. A line that wraps knows its height only after a few pictures, so until then
    /// the old one is what one sees. And nobody pulls a button away from under a finger that is just pressing it.
    fn erneuere(&mut self, stempel: u64, baue: impl FnOnce() -> Option<Gd<Control>>) {
        if self.stempel == stempel {
            return;
        }
        self.reife(true);
        self.stempel = stempel;
        let alt = self.knoten.get_children().iter_shared().next().and_then(|k| k.try_cast::<Control>().ok());
        let Some(mut neu) = baue() else { return leeren(&self.knoten) };
        self.knoten.add_child(&neu);
        if let Some(alt) = alt {
            neu.set_modulate(Color::from_rgba(1., 1., 1., 0.));
            self.vorher = Some((alt, 3));
        }
    }
    /// Once in every picture: the new one takes the place of the old one when its time has come.
    fn reife(&mut self, sofort: bool) {
        let Some((_, n)) = &mut self.vorher else { return };
        *n = n.saturating_sub(1);
        if *n > 0 && !sofort {
            return;
        }
        let Some((mut alt, _)) = self.vorher.take() else { return };
        if alt.is_instance_valid() && alt.get_parent().is_some_and(|p| p.instance_id() == self.knoten.instance_id()) {
            self.knoten.remove_child(&alt);
            alt.queue_free();
        }
        for k in self.knoten.get_children().iter_shared() {
            if let Ok(mut k) = k.try_cast::<Control>() {
                k.set_modulate(Color::WHITE);
            }
        }
    }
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
    /// Raids on their way, and the bars that run out with a question.
    zuege: Ecke,
    zuguhren: Vec<(u32, Gd<ProgressBar>)>,
    /// The raid one is planning beside the house it is meant for.
    pub raub: Option<Raubentwurf>,
    /// Our troops, while one leads them, and the frame that catches several.
    trupp: Ecke,
    zieht: Option<Gd<Panel>>,
    karte: Ecke,
    kampf: Ecke,
    rahmen: Option<Gd<Panel>>,
    /// The land the little map shows.
    gegend: Gegend,
    /// The dots of those who fight.
    streiter: Option<Gd<Control>>,
    pub platz: Gd<Control>,
    platz_stempel: u64,
    passend: Passend,
    schleier: Gd<ColorRect>,
    zeiger: Option<Gd<TextureRect>>,
    /// Points at today on the ribbon of the year, and the day that stood there last.
    nadel: Option<Gd<Control>>,
    datum: u32,
    takt: f32,
    /// The part that had to wait last time: it does not wait twice, or a slow machine never sees it.
    dran: usize,
    pub schwebe: Gd<Control>,
    schwebend: Vec<Gd<TextureRect>>,
    /// What is said over their heads: who, what, and the slip.
    sprueche: Vec<(u32, String, Gd<PanelContainer>)>,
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
    hinweis: (String, f32, Option<Gd<Control>>, Option<InstanceId>),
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
    /// For so many pictures nothing has been under a mouse that rests on the side panel.
    verdutzt: u8,
    /// The way back to what one was at.
    rueck: Ecke,
    /// A new rank that nobody has seen yet, and the board that shows it.
    steigt: Option<regeln::wunsch::Rang>,
    aufstieg: Option<aufstieg::Aufstieg>,
    /// Something is being placed: small news wait, questions make themselves small.
    baut: bool,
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
        let zuege = Ecke::neu(&mut wurzel, L::TOP_LEFT, 12., 146.);
        let zug = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -184.);
        let trupp = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -112.);
        let rueck = Ecke::neu(&mut wurzel, L::CENTER_BOTTOM, 0., -112.);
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
            zuege,
            zuguhren: vec![],
            raub: None,
            trupp,
            zieht: None,
            karte,
            kampf,
            rahmen: None,
            gegend: Gegend::TAL,
            streiter: None,
            platz,
            platz_stempel: 0,
            passend: Passend::default(),
            schleier,
            zeiger: None,
            nadel: None,
            datum: u32::MAX - 1,
            takt: 0.,
            dran: 0,
            schwebe,
            schwebend: vec![],
            sprueche: vec![],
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
            rueck,
            steigt: None,
            aufstieg: None,
            baut: false,
            verdutzt: 0,
        };
        tafel.boegen_neu();
        tafel
    }
    /// Whether this spot is on the bar with the houses. Right after a click the buttons are new, and Godot does not know yet that the mouse is on one.
    pub fn auf_leiste(&self, wo: Vector2) -> bool {
        let k = &self.leiste.knoten;
        k.get_child_count() > 0 && k.get_global_rect().contains_point(wo)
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
        self.neu_schreiben();
    }
    /// Every panel is made again at the next look.
    pub fn neu_schreiben(&mut self) {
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
            &mut self.zuege,
            &mut self.trupp,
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
        let reihe = (gross(&self.leiste).y - LEISTE).max(0.);
        let zug = if self.zug.knoten.get_child_count() > 0 { gross(&self.zug).y + 8. } else { 0. };
        // The panel at the side only where the window is so narrow that they would meet.
        let eng = (bild.x - KARTE - 82. - gross(&self.leiste).x) / 2. < gross(&self.seite).x + 24.;
        let weg = if self.widerruf.knoten.get_child_count() > 0 { 92. } else { 0. };
        for (e, y) in [
            (&mut self.seite, -112. - if eng { reihe } else { 0. }),
            (&mut self.widerruf, -112. - reihe - zug),
            (&mut self.trupp, -112. - reihe),
            (&mut self.rueck, -112. - reihe - weg),
            (&mut self.zug, -104. - reihe),
        ] {
            if e.knoten.get_offset(Side::BOTTOM) != y {
                e.knoten.set_offset(Side::TOP, y);
                e.knoten.set_offset(Side::BOTTOM, y);
            }
        }
        if self.rang.knoten.is_visible() {
            let unten = |e: &Ecke| e.knoten.get_position().y + e.knoten.get_combined_minimum_size().y;
            self.oben = unten(&self.rang).max(unten(&self.uhr)).max(unten(&self.vorrat)) + LUFT;
            // What hangs in the middle hangs right below the stores.
            let y = unten(&self.vorrat) + LUFT;
            for e in [&mut self.halt, &mut self.kampf] {
                if e.knoten.get_offset(Side::BOTTOM) != y {
                    e.knoten.set_offset(Side::TOP, y);
                    e.knoten.set_offset(Side::BOTTOM, y);
                }
            }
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
        // The raids hang below the feud, and the panel at the side leaves them room while there is any.
        let hoch = |e: &Ecke| if e.knoten.get_child_count() > 0 && e.knoten.is_visible() { e.knoten.get_combined_minimum_size().y + LUFT } else { 0. };
        let (z, karten) = (y + hoch(&self.fehde), hoch(&self.zuege));
        self.zuege.knoten.set_offset(Side::TOP, z);
        self.zuege.knoten.set_offset(Side::BOTTOM, z);
        // Larger letters make the plate above taller too.
        if let Some(r) = &mut self.rolle {
            // From the bar at the bottom up to the plate of the village, whatever hangs around the list.
            let schild = self.rang.knoten.get_position().y + self.rang.knoten.get_combined_minimum_size().y + LUFT;
            // The last one is the new one, while the old one still stands before it.
            let ganz = self.seite.knoten.get_children().iter_shared().last().and_then(|k| k.try_cast::<Control>().ok()).map_or(0., |k| k.get_combined_minimum_size().y);
            let rest = ganz - r.0.get_combined_minimum_size().y;
            let frei = bild.y - 112. - reihe - schild - rest;
            strecke(r, (frei - karten).max(frei.min(220.)), false);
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
        self.aufsteigen(welt, s.blatt.is_some(), dt);
        // Whoever takes up a tool has heard him: the sign beside him is enough. Asked again he speaks again.
        if s.modus.baut() && !self.baut {
            self.vogt_sagt.take_if(|v| matches!(v.0, Spruch::Rat | Spruch::Freude(_)));
        }
        self.baut = s.modus.baut();
        let platz = self.baut || self.aufstieg.is_some();
        self.aushang.takt(dt, self.maus, s.blatt.is_some(), platz);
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
        self.seite.reife(false);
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
        if let Some(n) = &mut self.nadel {
            jahresband::stecke(n, welt);
        }
        if s.blatt.is_none() {
            self.boegen_fuellen(welt);
        }
        if let Some(n) = &mut self.nachzug {
            if !n.liste.is_instance_valid() || s.blatt != Some(Blatt::Karte) || n.naechstes >= n.schritte {
                self.nachzug = None;
            } else {
                n.naechstes += 1;
                if karte::weit(&welt.land) {
                    self.werk.landschritt(welt, n, n.naechstes - 1);
                } else {
                    self.werk.landzeile(welt, n, n.naechstes - 1);
                }
            }
        }
        if self.takt > 0. {
            return;
        }
        self.takt = 0.2;
        if s.blatt == Some(Blatt::Titel) {
            taeler_malen(s.saat);
        }
        let titel =
            matches!(s.blatt, Some(Blatt::Titel | Blatt::Tal(..) | Blatt::Laden(_) | Blatt::Frueher(..) | Blatt::Loeschen(..))) || s.blatt.is_some_and(Blatt::vorn) && s.tempo < 0.;
        for e in [
            &mut self.rang,
            &mut self.vorrat,
            &mut self.uhr,
            &mut self.halt,
            &mut self.leiste,
            &mut self.seite,
            &mut self.vogt,
            &mut self.fehde,
            &mut self.zuege,
            &mut self.widerruf,
            &mut self.karte,
        ] {
            e.knoten.set_visible(!titel);
        }
        self.rueck.knoten.set_visible(!titel && s.blatt.is_none());
        self.aushang.zeigen(!titel, s.blatt.is_some(), platz);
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
                    self.rueckweg(welt, s);
                    self.fehde(welt, s.blatt.is_some());
                    self.zuege(welt);
                }
                6 => self.vorrat(welt, s),
                7 => self.uhr(welt, s),
                8 => {
                    let alt = self.rang.stempel;
                    self.rang(welt);
                    if self.rang.stempel != alt {
                        self.werk.name_oeffnet_urkunde(&self.rang.knoten.clone().upcast(), welt.ortsname());
                    }
                }
                // Behind the title nobody sees it.
                _ if titel => {}
                _ => self.eckkarte(welt, s),
            }
        }
        self.rolle_anpassen();
    }
    /// Moves the frame on the little map with the eye.
    pub fn blick(&mut self, b: crate::kamera::Blick) {
        if let Some(r) = &mut self.rahmen {
            let g = ((b.weit * 0.95).max(14.) / self.gegend.n as f32 * KARTE).max(9.);
            let q = Vector2::from_array(self.gegend.auf_der_karte([b.x, b.z])) * KARTE;
            r.set_size(Vector2::new(g * 1.35, g));
            r.set_pivot_offset(Vector2::new(g * 0.675, g * 0.5));
            r.set_rotation(-b.dreh);
            r.set_position(q - Vector2::new(g * 0.675, g * 0.5));
        }
    }
    fn mitte(&mut self, welt: &Welt, s: Stand2, gemessen: &str) {
        let w = self.werk.clone();
        let buchhoehe = hausbuch::hoehe(self.wurzel.get_size(), self.oben);
        let st = stempel(|h| {
            format!("{:?}", s.blatt).hash(h);
            match s.blatt {
                Some(Blatt::Karte) => (landstempel(welt), kartenstand(), if karte::weit(&welt.land) { 0 } else { welt.stunde() as i32 }).hash(h),
                Some(Blatt::Jahr) => (welt.jahrbuch.gelesen.as_ref().map(|j| j.jahr), s.jahr).hash(h),
                Some(Blatt::Erlasse) => erlasse::stempeln(welt, h),
                Some(Blatt::Winter) => winter::stempeln(welt, h),
                Some(Blatt::Chronik) => chronik::stempeln(welt, h),
                Some(Blatt::Laden(_) | Blatt::Frueher(..) | Blatt::Loeschen(..)) => crate::ablage().stempel().hash(h),
                Some(Blatt::Menue | Blatt::Einstellungen) => (
                    (s.blut, s.wischt_nah, s.akku, s.strom),
                    s.beben,
                    s.schein,
                    s.vogt,
                    s.zeichenfaden,
                    (s.fenster, s.reiter, s.sicher, s.tempo < 0.),
                    s.schrift,
                    (s.grafik, s.volle_kanten),
                    crate::ablage().stempel(),
                )
                    .hash(h),
                Some(Blatt::Tal(..)) => (s.saat, taeler_malen(s.saat), titel::kisten().map(|k| k as u8), titel::aufbruch(0).friedlich).hash(h),
                // Written once when it is opened, for the new name and the thalers go while the seal still dries on it.
                Some(Blatt::Urkunde) => {}
                Some(Blatt::Hausbuch) => (s.buch, buchhoehe as i32, welt.tag(), welt.rang, welt.offen).hash(h),
                Some(Blatt::Titel) => ([self.wurzel.get_size().x as i32, self.wurzel.get_size().y as i32], crate::ablage().stempel()).hash(h),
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
                    let (k, l, n) = if karte::weit(&welt.land) { w.landtafel(welt, kartenbreite) } else { w.karte(welt, kartenbreite) };
                    *rolle = Some((l, n.liste.clone().upcast()));
                    *nachzug = Some(n);
                    k.upcast()
                }
                Blatt::Regal | Blatt::Leute | Blatt::Markt | Blatt::Truhe => return None,
                Blatt::Erlasse => w.erlasse(welt).upcast(),
                Blatt::Winter => w.winterblatt(welt).upcast(),
                Blatt::Chronik => {
                    let (l, v) = w.chronikblatt(welt);
                    *rolle = Some((l.clone(), v));
                    l.upcast()
                }
                Blatt::Jahr => w.jahresblatt(welt, s.jahr)?.upcast(),
                Blatt::Menue => w.menue(welt, s).upcast(),
                Blatt::Einstellungen => w.einstellungen(s).upcast(),
                Blatt::Hausbuch => w.hausbuch(welt, s.buch.0, s.buch.1, buchhoehe).upcast(),
                Blatt::Laden(_) | Blatt::Frueher(..) => w.staende(blatt, s.tempo < 0.).upcast(),
                Blatt::Loeschen(i, dorf) => w.loeschfrage(i, dorf).upcast(),
                Blatt::Tal(nr, zurueck) => w.taeler(s.saat, nr, zurueck).upcast(),
                Blatt::Urkunde => w.urkunde(welt).upcast(),
                Blatt::Messung => w.messblatt(gemessen).upcast(),
                Blatt::Namen => {
                    let (l, v) = w.namen();
                    *rolle = Some((l.clone(), v));
                    l.upcast()
                }
                Blatt::Titel => return Some(w.titelblatt(gross).upcast()),
                Blatt::Ungesichert => w.ungesichert(welt, s.ungesichert?).upcast(),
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
impl Werk {
    /// The heading of a sheet, with the purse where it is needed.
    fn blattkopf(&self, blatt: Blatt, geborgen: bool) -> (Gd<PanelContainer>, Option<Gd<Label>>) {
        let titel = match blatt {
            Blatt::Erlasse => "Erlasse",
            Blatt::Regal => "Vorräte",
            Blatt::Markt => "Markt",
            Blatt::Truhe => "Steuern und Truhe",
            Blatt::Karte => "Ländereien",
            Blatt::Leute => "Leute",
            Blatt::Winter => "Winter",
            Blatt::Chronik => "Dorfchronik",
            Blatt::Menue => "Pause",
            Blatt::Einstellungen => "Einstellungen",
            Blatt::Hausbuch => "Wendelins Hausbuch",
            Blatt::Laden(_) => "Meine Dörfer",
            Blatt::Frueher(..) => "Frühere Stände",
            Blatt::Loeschen(..) => "Dorf löschen",
            Blatt::Tal(..) => "Neues Dorf",
            Blatt::Urkunde => "Urkunde",
            Blatt::Messung => "Leistung",
            Blatt::Namen => "Mitwirkende",
            Blatt::Titel => "",
            Blatt::Ungesichert => "Nicht gesichert",
            Blatt::Ende if !geborgen => "Still ist es geworden",
            Blatt::Ende => "Gut aufgehoben",
            Blatt::Jahr => "Das alte Jahr",
        };
        self.kopfbrett(titel, matches!(blatt, Blatt::Markt | Blatt::Truhe | Blatt::Karte | Blatt::Regal), (blatt != Blatt::Ende).then_some(Wunsch::Blatt(None)))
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
}
