//! Auenwacht in Godot: shows the rules, takes the mouse, changes nothing itself.
//!
//! godot --path godot                                 the game
//! godot --path godot -- --bild OUT [--ort x,z] ...   one picture, for checking
mod aufbau;
mod auftritt;
mod beobachten;
mod blickfeld;
mod brand;
mod buch;
mod eisloch;
mod fenster;
mod festplatz;
mod folgsam;
mod formen;
#[cfg(target_os = "linux")]
mod fruehbild;
mod geraetschaft;
mod geschichten;
mod gewerk;
mod gewicht;
mod gewitter;
#[cfg(werkzeug)]
mod gliedmass;
mod guss;
mod haeuser;
mod hausbuchtexte;
mod hausrat;
mod heil;
mod hof;
#[cfg(test)]
mod jahreslauf;
mod kamera;
mod kirche;
mod klickprobe;
#[cfg(test)]
mod langzeit;
#[cfg(test)]
mod leerlauf;
mod leute;
#[cfg(werkzeug)]
mod live;
mod messung;
mod naht;
mod nebenan;
mod platzsuche;
mod rat;
mod raubzeug;
mod reif;
mod requisiten;
mod schau;
mod schein;
mod spur;
mod spuren;
mod standfuss;
mod strecke;
mod tafel;
mod texte;
mod tiere;
mod ton;
mod truppe;
mod tuer;
mod umzug;
mod vorhang;
mod wehr;
mod wendelin;
mod winterzeichen;
mod wirkung;
mod zeichen;
mod zeichenfaden;
mod zettel;
mod zug;

use godot::classes::notify::Node3DNotification;
use godot::classes::viewport::{Msaa, ScreenSpaceAa};
use godot::classes::window::Mode;
use godot::classes::*;
use godot::global::{MouseButton, MouseButtonMask};
use godot::prelude::*;
use hausbuchtexte::{Kapitel, Seite};
use landschaft::profil;
use landschaft::{Belag, Flaeche, Landschaft};
use platzsuche::Frage;
use regeln::bauen::REVIER;
use regeln::leute::Rolle;
use regeln::tal::ARTEN;
use regeln::welt::Was;
use regeln::wunsch::Stand as Bittstand;
use regeln::{Art, Befehl, Ort, SCHRITT, Ware, Welt, abstand};
use tafel::{Blatt, Modus, Post, Tafel, Wahl, Wunsch};
use wendelin::Spruch;

struct Erweiterung;
#[gdextension]
unsafe impl ExtensionLibrary for Erweiterung {
    #[cfg(target_os = "linux")]
    fn min_level() -> InitLevel {
        InitLevel::Servers
    }
    #[cfg(target_os = "linux")]
    fn on_stage_init(wann: InitStage) {
        if wann == InitStage::Servers {
            fruehbild::zeige();
        }
    }
}

const GRUEN: Color = Color::from_rgba(0.62, 0.95, 0.42, 0.85);
const ROT: Color = Color::from_rgba(0.95, 0.32, 0.2, 0.85);
/// Gold vanishes on sand.
const BERNSTEIN: Color = Color::from_rgba(1., 0.5, 0.03, 0.95);
/// Deeper than gold, so that it still glows on a sunlit meadow.
const GLUT: Color = Color::from_rgba(1., 0.56, 0.07, 1.);
/// Where two would change over.
const TAUSCH: Color = Color::from_rgba(0.95, 0.55, 0.3, 0.55);
const GOLD: Color = Color::from_rgba(1., 0.8, 0.36, 0.9);

struct Teile {
    natur: Landschaft,
    haeuser: haeuser::Haeuser,
    leute: leute::Leute,
    tiere: tiere::Tiere,
    requisiten: requisiten::Requisiten,
    hoefe: hof::Hoefe,
    eisloecher: eisloch::Eisloecher,
    geraetschaft: geraetschaft::Geraetschaft,
    gewerke: gewerk::Gewerke,
    aufbau: aufbau::Aufbauten,
    braende: brand::Braende,
    fest: festplatz::Festplatz,
    winter: winterzeichen::Winterzeichen,
    wirkung: wirkung::Wirkung,
    gewitter: gewitter::Gewitter,
    belagerung: wehr::Belagerung,
    truppe: truppe::Truppe,
    kamera: kamera::Kamera,
    tafel: Tafel,
    ton: ton::Ton,
    zeichen: zeichen::Zeichen,
    schau: schau::Schau,
    hinweise: std::collections::HashMap<String, Option<Gd<Texture2D>>>,
}
impl Teile {
    /// Nothing is being built or painted any more.
    fn ruht(&self) -> bool {
        self.natur.ruht() && self.haeuser.ruht(self.natur.wetter().schnee > 0.)
    }
}
#[derive(GodotClass)]
#[class(base=Node3D)]
struct Spiel {
    base: Base<Node3D>,
    welt: nebenan::Nebenan,
    teile: Option<Teile>,
    /// The village that is being built, what hangs before it, and whether somebody is watching at all.
    umzug: Option<umzug::Umzug>,
    vorhang: Option<vorhang::Vorhang>,
    auftritt: Option<auftritt::Auftritt>,
    /// Back at the title evening falls over the village one comes from.
    abend: bool,
    sanft: bool,
    /// What another thread is reading for the next village, and what it has read.
    vorgelesen: Option<std::thread::JoinHandle<umzug::Vorgelesen>>,
    /// Where the camera stood in the village that is just being built, if somebody closes the window before it stands again.
    merkzettel: String,
    /// The window is closing. Godot still asks for one more picture, and in that nobody shall begin a new village and put the old one aside.
    feierabend: bool,
    /// Since when every sound has been told to stop.
    verstummt: Option<std::time::Instant>,
    /// The first time on this machine: most of the wait is for the driver of the chip, see `Umzug`.
    kalt: bool,
    /// Seconds since everything stands and only that is missing.
    farbzeit: f32,
    gelesen: umzug::Vorgelesen,
    /// Since when one sees the town behind the title.
    titel_seit: f32,
    /// The gate the ram is working on.
    gerammt: Option<u32>,
    fundbuero: heil::Fundbuero<Teile>,
    post: Post,
    tempo: f32,
    /// Up to when the figures know what happened.
    leute_zeit: f64,
    /// Fraction of the next step of the rules.
    rest: f32,
    wahl: Wahl,
    modus: Modus,
    blatt: Option<Blatt>,
    bodenschau: bool,
    /// The first of the three valleys on offer, always divisible by three.
    saat: u64,
    schein: bool,
    /// The steward speaks up by himself.
    vogt: bool,
    /// Whether the next start is to draw beside the game.
    zeichenfaden: bool,
    /// He reads out the year by himself, and there is one to read.
    jahresblatt: bool,
    kenner: bool,
    neues_jahr: bool,
    /// Whose makers and users shine in the village, and for how many seconds more.
    kette: Option<(regeln::Ware, f32)>,
    messung: Option<messung::Messung>,
    stufen: Option<messung::Stufen>,
    /// What the last flight of measurement found.
    gemessen: String,
    zaehlt: Option<(String, Vec<f32>)>,
    /// Seconds since the mouse last did anything.
    still: f32,
    /// Where the camera was in the last picture.
    stand: Transform3D,
    hoechstens: i32,
    gruppe: Option<usize>,
    maus: Vector2,
    /// Where it was when it last looked what lies under it.
    zuletzt: Vector2,
    /// The signs over people: where the tip is, how big, whose.
    blasen: Vec<(Vector2, f32, u32)>,
    /// Where the red shield hangs on the screen.
    /// The red shields: which band, where in the picture, where in the valley, how many heads.
    schild: Vec<(u32, Vector2, Ort, usize)>,
    unter: Option<Vector3>,
    /// The house under the mouse while the hand is empty; it says how it goes.
    ueber: Option<u32>,
    /// The point of the house in the hand while the button is down.
    gedrueckt: Option<Ort>,
    dreh: Option<f32>,
    linie: Vec<Ort>,
    /// The road one is thinking about, and the line of a hand just drawing.
    strecke: Option<strecke::Strecke>,
    pinsel: Vec<Ort>,
    /// The net of ways, worked out beside the game: the stamp it was last asked for, the net, the answer still out.
    netz: (u32, regeln::strasse::Wegenetz),
    netzbote: Option<std::sync::mpsc::Receiver<regeln::strasse::Wegenetz>>,
    netz_uhr: f32,
    /// The way from the first click to the mouse, looked up again only when the mouse has moved.
    trasse: (Ort, Vec<Ort>),
    /// The wall that is being drawn.
    entwurf: zug::Entwurf,
    /// Where the last order pointed, and when.
    ziel: Option<(Ort, f32)>,
    plaetze: Vec<(Ort, f32)>,
    plaetze_fuer: (Option<Art>, u64),
    gemeldet: u64,
    sicherung: u32,
    /// The last page has been shown.
    vorbei: bool,
    /// The valley with the new wall staked out, once it is there.
    vermesser: Option<std::sync::mpsc::Receiver<(Welt, Result<(), regeln::bauen::Nein>)>>,
    handmerk: std::cell::Cell<Option<Handmerk>>,
    /// The save that is being written right now.
    schreibt: Option<std::thread::JoinHandle<bool>>,
    bilder: Option<Bild>,
    uhr: f32,
    bildzahl: u32,
    los_ms: u64,
    spur: Option<spur::Spur>,
    /// A slow move of the camera for a film: from, to, how far, how long.
    fahrt: Option<spur::Flug>,
    /// Whom the camera of a film goes along with, and where it is by now.
    begleitet: Option<(u32, Option<Vector2>)>,
    filmzeiger: Option<Gd<Sprite2D>>,
    /// Who is being followed for the sheets.
    beobachter: Option<beobachten::Beobachter>,
    zeiger: &'static str,
    /// What Wendelin last spoke up about by himself.
    gemahnt: String,
    /// How fast it went before the steward pushed the clock.
    vor_der_nacht: Option<f32>,
    /// The evening on which he last spoke of the night.
    nachtwort: Option<(u32, bool)>,
    /// The night runs fast until somebody asks something: the question that was open already.
    nachtfrage: Option<u32>,
    /// Seconds left of a moment one should see: the village gets a new name, the first corn is ripe.
    moment: f32,
    /// The house that waits for the second click of the axe, and since when.
    frage: Option<(u32, f32)>,
    /// The same for something large that is to begin.
    will: Option<(tafel::Vorsatz, f32)>,
    /// The game says goodbye, and at what time it closes.
    abschied: Option<f32>,
    fortgeschritten: bool,
    /// The house the axe pointed at last, and when: a double click is one click.
    axt: (u32, f32),
    /// The village as it came from a save of its own: how old it was and how much stood there.
    geladen: Option<(f64, usize)>,
    schrift: usize,
    grafik: usize,
    mahnuhr: f32,
    /// A save that would be lost: the second click means it.
    sicher: Option<(u32, f32)>,
    /// When the last sheet opened: the second half of a double click must not choose on it.
    blatt_seit: f32,
    /// The pages turned in the house book, the open one last, and what lay there before it was opened.
    buch: Vec<Seite>,
    vor_dem_buch: Option<(Option<Blatt>, Wahl)>,
    /// The town behind the title is not the player's.
    schaustadt: bool,
    /// When the last click of a recorded game came in, to tell how long the answer took.
    klick_um: Option<(std::time::Instant, f64)>,
    /// The last touch of two fingers, and whether the swipe belongs to the valley.
    wischt: Option<(std::time::Instant, bool)>,
    probe: Option<klickprobe::Klickprobe>,
    /// The wood thins out while something is planned: 0 to 1.
    planung: f32,
    /// How much of it the panels took.
    tafel_ms: f32,
    /// Something slow, for how many pictures more the sign before it is shown.
    gleich: Option<(Wunsch, u8)>,
    beiwagen: Option<umzug::Beiwagen>,
    /// The left button went down over the world, not over a panel.
    links: bool,
    rechts: bool,
    /// Closing a sheet already answered this press. Its release may still select something.
    blatt_geschlossen: bool,
    /// What the steward is asking for right now.
    auftrag: Option<Art>,
    /// Whom the last recorded close-up showed.
    nah: Option<u32>,
    #[cfg(werkzeug)]
    live: Option<live::Live>,
}
struct Bild {
    aus: String,
    noch: i32,
    zeiten: Vec<f64>,
    cpu: Vec<f64>,
}
/// Over the roofs up to the castle, in the last sun.
const TITELBLICK: kamera::Blick = kamera::Blick { x: -4., z: 0., weit: 60., dreh: 0.52, neig: 0.3 };
fn stand_pfad(i: u32) -> String {
    format!("user://dorf-{i}.json")
}
/// Where the running village goes when another one begins.
const VORIGES: u32 = 4;
pub(crate) fn gibt_es(i: u32) -> bool {
    FileAccess::file_exists(&stand_pfad(i))
}
fn lies_stand(i: u32) -> Option<Welt> {
    gibt_es(i).then(|| Welt::laden(&FileAccess::get_file_as_string(&stand_pfad(i)).to_string()).map_err(|e| godot_warn!("{e}")).ok()).flatten()
}
fn kurz_pfad(i: u32) -> String {
    format!("user://dorf-{i}.kurz")
}
/// What the list of saves shows, without reading the whole village.
pub(crate) struct Kurz {
    pub name: String,
    pub rang: String,
    pub leute: usize,
    pub jahr: u32,
    pub wann: String,
    /// Which valley. Two villages may bear the same name.
    pub saat: Option<u64>,
    pub tag: Option<u32>,
    pub kennung: u64,
}
impl Kurz {
    /// "Sommer, Jahr 2", as on the sundial.
    pub fn datum(&self) -> String {
        match self.tag {
            Some(t) => format!("{} {}, Jahr {}", texte::JAHRESZEIT[(t / 4 % 4) as usize], t % 4 + 1, self.jahr),
            None => format!("Jahr {}", self.jahr),
        }
    }
}
/// Where a house in the hand would stand, and for which question that is the answer.
type Handmerk = ((u32, Art, Ort, Option<f32>, usize), (Ort, f32, bool));
fn kurzfassung(w: &Welt, blick: &str) -> String {
    format!("{}\n{}\n{}\n{}\n{blick}\n{}", w.ortsname(), tafel::schluessel(w.rang.name()), w.einwohner(), w.jahr() + 1, w.saat) + &format!("\n{}\n{}", w.tag(), w.kennung)
}
pub(crate) fn kurz(i: u32) -> Option<Kurz> {
    if !gibt_es(i) {
        return None;
    }
    let zeit = FileAccess::get_modified_time(&stand_pfad(i));
    // A save from before the lists had notes gets its note now.
    if !FileAccess::file_exists(&kurz_pfad(i)) || FileAccess::get_modified_time(&kurz_pfad(i)) + 5 < zeit {
        let text = kurzfassung(&lies_stand(i)?, "");
        FileAccess::open(&kurz_pfad(i), file_access::ModeFlags::WRITE)?.store_string(&text);
    }
    let text = FileAccess::get_file_as_string(&kurz_pfad(i)).to_string();
    let mut z = text.lines();
    let d = Time::singleton().get_datetime_dict_from_unix_time(zeit as i64 + Time::singleton().get_time_zone_from_system().get("bias").map_or(0, |b| b.to::<i64>()) * 60);
    let k = |k: &str| d.get(k).map_or(0, |v| v.to::<i64>());
    Some(Kurz {
        name: z.next()?.into(),
        rang: z.next()?.into(),
        leute: z.next()?.parse().ok()?,
        jahr: z.next()?.parse().ok()?,
        wann: format!("{}.{}. {:02}:{:02}", k("day"), k("month"), k("hour"), k("minute")),
        saat: z.nth(1).and_then(|s| s.parse().ok()),
        tag: z.next().and_then(|s| s.parse().ok()),
        kennung: z.next().and_then(|s| s.parse().ok()).unwrap_or(0),
    })
}
pub(crate) fn staende_stempel() -> u64 {
    (0..=VORIGES).map(|i| FileAccess::get_modified_time(&stand_pfad(i)) as u64 * (i as u64 + 1)).sum()
}
/// Turns the door of a new house towards the nearest trodden path, else to the castle.
fn blickrichtung(welt: &Welt, ort: Ort) -> f32 {
    zur_strasse(welt, ort).0
}
/// Which way the nearest road lies and how far, up to fifteen metres.
fn zur_strasse(welt: &Welt, ort: Ort) -> (f32, f32) {
    let mut gut = (0., f32::MAX);
    for k in 0..24 {
        let w = k as f32 * std::f32::consts::TAU / 24.;
        for r in 0..6 {
            let r = 5. + r as f32 * 2.;
            let p = [ort[0] + r * w.sin(), ort[1] + r * w.cos()];
            if regeln::Land::feld(p).is_some_and(|f| welt.land.pfad[f] > 0.35 || welt.land.belag[f] > 0) && r < gut.1 {
                gut = (w, r);
            }
        }
    }
    if gut.1 < 90. {
        return gut;
    }
    let z = welt.bauten.get(1).map_or([0.; 2], |b| b.ort);
    ((z[0] - ort[0]).atan2(z[1] - ort[1]), f32::MAX)
}
/// The best place for a house near a point: a free slot of a house it leans on,
/// else turned and shifted a little until it fits.
pub(crate) fn setze_hin(welt: &Welt, art: Art, o: Ort) -> (Ort, f32, bool) {
    if art.anbau() {
        let nah = platzsuche::orte(welt, Frage::An(art)).into_iter().flat_map(|l| l.to_vec()).min_by(|a, b| abstand(a.0, o).total_cmp(&abstand(b.0, o)));
        if let Some((p, d)) = nah.filter(|p| abstand(p.0, o) < 9.) {
            return (p, d, true);
        }
    }
    let d = blickrichtung(welt, o);
    for v in [0., 1.4, 2.8] {
        for k in 0..if v == 0. { 1 } else { 8 } {
            let w = k as f32 * 0.785;
            let p = [o[0] + v * w.sin(), o[1] + v * w.cos()];
            for q in [0., 0.4, -0.4, 1.57, -1.57, 3.14] {
                if welt.pruefe(art, p, d + q).is_ok() {
                    return (p, d + q, true);
                }
            }
        }
    }
    (o, d, false)
}
/// Neither at the edge nor behind a sheet or the steward's words.
fn frei_im_bild(t: &Teile, welt: &Welt, o: Ort) -> bool {
    let g = t.tafel.wurzel.get_size();
    let p = Vector3::new(o[0], welt.land.y(o), o[1]);
    let q = t.kamera.knoten.unproject_position(p);
    !t.kamera.knoten.is_position_behind(p) && q.x > g.x * 0.14 && q.x < g.x * 0.8 && q.y > g.y * 0.2 && q.y < g.y * 0.78 && !(q.x > g.x - 450. && q.y < 400.)
}
/// The first hut of its kind gets shown where it would do well: near the castle, in reach of wood, water or rock, and without a tree to fell first.
/// Another one too, if what is wanted next finds no place beside the old one.
fn empfohlen(welt: &Welt, a: Art) -> Vec<(Ort, f32)> {
    gute_plaetze(welt, a, false)
}
/// Three places where this house stands well: by the road, without a tree to fell, and not in the way of a workshop that wants to lean on its neighbour.
fn passend(welt: &Welt, a: Art) -> Vec<(Ort, f32)> {
    // A second hut needs wood, water or rock as much as the first.
    if matches!(a, Art::Forsthuette | Art::Uferhaus | Art::Berghuette) {
        return gute_plaetze(welt, a, true);
    }
    let kreis = |m: Ort, n: usize| (0..n).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.3)).map(move |(w, l)| [m[0] + l * w.sin(), m[1] + l * w.cos()]);
    let orte: Vec<Ort> = kreis(welt.bauten[0].tuer(), 3000).chain(welt.land.gebiete.iter().filter(|g| g.eigen).flat_map(|g| kreis(g.mitte, 900))).collect();
    let anbau: Vec<Ort> = Art::ALLE.into_iter().filter(|x| x.anbau() && !matches!(x, Art::Acker | Art::Weide)).flat_map(|x| welt.anbauplaetze(x)).map(|x| x.0).collect();
    let [breit, tief] = a.plan().mass;
    let halb = breit.max(tief) / 2.;
    let mut gut: Vec<(Ort, f32)> = vec![];
    for streng in [2, 1, 0] {
        for &p in &orte {
            if gut.iter().any(|g| abstand(g.0, p) < 9. + halb) {
                continue;
            }
            if streng > 0 && (anbau.iter().any(|&x| abstand(x, p) < 2.5 + halb) || welt.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p) < 1.6 + halb)) {
                continue;
            }
            let (d, weit) = zur_strasse(welt, p);
            if (streng < 2 || weit < 6. + halb) && welt.pruefe(a, p, d).is_ok() {
                gut.push((p, d));
                if gut.len() == 3 {
                    return gut;
                }
            }
        }
        if !gut.is_empty() {
            break;
        }
    }
    gut
}
/// `immer`: also where nothing asks for another one.
fn gute_plaetze(welt: &Welt, a: Art, immer: bool) -> Vec<(Ort, f32)> {
    // A store belongs beside whoever drowns in goods.
    if let (Art::Lager, Some(b)) = (a, rat::ueberlauf(welt)) {
        let mut gut: Vec<(Ort, f32)> = vec![];
        for k in 0..500 {
            let (w, l) = (k as f32 * 2.399, 7. + (k as f32).sqrt() * 1.1);
            let p = [b.ort[0] + l * w.sin(), b.ort[1] + l * w.cos()];
            let d = blickrichtung(welt, p);
            if gut.len() < 3 && gut.iter().all(|g| abstand(g.0, p) > 9.) && welt.pruefe(a, p, d).is_ok() {
                gut.push((p, d));
            }
        }
        return gut;
    }
    let da = |a: Art| welt.bauten.iter().any(|b| b.art == a);
    // The quarry needs its face of rock, a seam of coal does not give it one.
    let folgt = match a {
        Art::Berghuette => Art::Steinbruch,
        Art::Uferhaus => Art::Fischer,
        Art::Forsthuette => Art::Saege,
        Art::Muehle if !da(a) => Art::Backstube,
        // Wanted for its wall, because the mill has none left.
        Art::Handwerkerhaus if !da(Art::Backstube) && welt.anbauplaetze(Art::Backstube).is_empty() => Art::Backstube,
        // The first farm feeds the village, a second one is only there for the sheep.
        Art::Bauernhof if da(a) => Art::Weide,
        Art::Bauernhof => Art::Acker,
        _ => return vec![],
    };
    // A first hut has room for the axe, the saw and the forester. A second one need only take what the first could not.
    let mut alle: Vec<Art> = match a {
        Art::Forsthuette => vec![Art::Holzfaeller, Art::Saege, Art::Foerster],
        // A second hut is as often wanted for the gallery as for the quarry.
        Art::Berghuette => vec![Art::Steinbruch, Art::Stollen],
        // One field does not feed anybody.
        Art::Bauernhof if folgt == Art::Acker => vec![Art::Acker; 2],
        _ => vec![folgt],
    };
    if da(a) {
        let ganz = alle.clone();
        alle.retain(|&x| !da(x) && welt.erlaubt(x) && welt.anbauplaetze(x).is_empty());
        if alle.is_empty() {
            if !immer {
                return vec![];
            }
            alle = ganz;
        }
    }
    let mut versuche = 0;
    let um = welt.bauten[0].tuer();
    let mut gut: Vec<(Ort, f32)> = vec![];
    let fels = folgt == Art::Steinbruch;
    let bis = if fels || a == Art::Bauernhof { 9000 } else { 3600 };
    // Where wood grows right up to the rock a tree has to go: better that than no stone for ever.
    for k in 0..if fels { 2 * bis } else { bis } {
        let (k, roden) = (k % bis, k >= bis);
        if roden && !gut.is_empty() {
            break;
        }
        let (w, l) = (k as f32 * 2.399, (k as f32).sqrt() * 1.15);
        let p = [um[0] + l * w.sin(), um[1] + l * w.cos()];
        let nah = |r: f32| welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, p) < r).count();
        if gut.iter().any(|g| abstand(g.0, p) < 11.) || !roden && nah(4.6) > 0 || a == Art::Forsthuette && nah(15.) < 9 {
            continue;
        }
        let d = blickrichtung(welt, p);
        if welt.pruefe(a, p, d).is_ok() && (!fels || if da(a) { alle.iter().any(|&x| welt.taugt(a, p, d, x)) } else { welt.taugt(a, p, d, folgt) }) {
            // Rather a hut with room for two than none at all.
            versuche += 1;
            if (matches!(a, Art::Forsthuette | Art::Muehle | Art::Handwerkerhaus) && versuche < 80 || a == Art::Bauernhof) && !welt.traegt_alle(a, p, d, &alle) {
                continue;
            }
            gut.push((p, d));
            if gut.len() == if folgt == Art::Acker { 12 } else { 3 } {
                break;
            }
        }
    }
    if folgt == Art::Acker {
        // The good soil first, as long as the way there does not eat it up.
        let wert = |p: Ort| (0..8).map(|k| k as f32 * 0.785).map(|w| welt.garben([p[0] + 17. * w.sin(), p[1] + 17. * w.cos()])).sum::<f32>() / 8. - abstand(p, um) * 0.08;
        gut.sort_by(|a, b| wert(b.0).total_cmp(&wert(a.0)));
        gut.truncate(3);
    }
    gut
}
/// The three fields around a farm where most would grow.
fn felder(welt: &Welt) -> Vec<(Ort, f32)> {
    let mut alle: Vec<(f32, Ort, f32)> = vec![];
    for b in welt.bauten.iter().filter(|b| b.art == Art::Bauernhof && b.fertig()) {
        for k in 0..240 {
            let (r, w) = (8. + (k as f32 / 240.).sqrt() * 28., k as f32 * 2.399);
            let o = [b.ort[0] + r * w.sin(), b.ort[1] + r * w.cos()];
            if welt.pruefe(Art::Acker, o, b.dreh).is_ok() {
                // A long way costs a few sheaves too.
                alle.push((welt.garben(o) - r * 0.08, o, b.dreh));
            }
        }
    }
    alle.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut gut: Vec<(Ort, f32)> = vec![];
    for (_, o, d) in alle {
        if gut.len() < 3 && gut.iter().all(|g| abstand(g.0, o) > 17.) {
            gut.push((o, d));
        }
    }
    if gut.is_empty() { welt.anbauplaetze(Art::Acker) } else { gut }
}
#[godot_api]
impl INode3D for Spiel {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            welt: nebenan::Nebenan::neu(Welt::neu(1)),
            teile: None,
            umzug: None,
            vorhang: None,
            auftritt: None,
            abend: false,
            sanft: false,
            vorgelesen: None,
            merkzettel: String::new(),
            feierabend: false,
            verstummt: None,
            kalt: false,
            farbzeit: 0.,
            gelesen: Default::default(),
            titel_seit: 0.,
            gerammt: None,
            fundbuero: Default::default(),
            post: Post::default(),
            tempo: 1.,
            rest: 0.,
            leute_zeit: 0.,
            wahl: Wahl::Nichts,
            modus: Modus::Schau,
            blatt: Some(Blatt::Titel),
            bodenschau: false,
            kette: None,
            messung: None,
            gemessen: String::new(),
            stufen: std::env::var_os("PASSE").map(|_| Default::default()),
            zaehlt: None,
            saat: Time::singleton().get_unix_time_from_system() as u64 / ARTEN * ARTEN,
            still: 0.,
            stand: Transform3D::IDENTITY,
            hoechstens: 0,
            schein: einstellung("bild", "schein").unwrap_or(1.) > 0.5,
            vogt: einstellung("spiel", "vogt").unwrap_or(1.) > 0.5,
            zeichenfaden: zeichenfaden::gewaehlt(),
            jahresblatt: einstellung("spiel", "jahresblatt").unwrap_or(1.) > 0.5,
            kenner: false,
            neues_jahr: false,
            gruppe: None,
            maus: Vector2::new(-1., -1.),
            zuletzt: Vector2::ZERO,
            blasen: vec![],
            schild: vec![],
            unter: None,
            ueber: None,
            gedrueckt: None,
            dreh: None,
            linie: vec![],
            strecke: None,
            pinsel: vec![],
            netz: Default::default(),
            netzbote: None,
            netz_uhr: 0.,
            trasse: Default::default(),
            entwurf: Default::default(),
            ziel: None,
            plaetze: vec![],
            plaetze_fuer: (None, 0),
            gemeldet: 0,
            sicherung: 0,
            vorbei: false,
            vermesser: None,
            handmerk: Default::default(),
            schreibt: None,
            bilder: None,
            uhr: 0.,
            bildzahl: 0,
            los_ms: 0,
            spur: None,
            fahrt: None,
            beobachter: None,
            begleitet: None,
            filmzeiger: None,
            zeiger: "",
            gemahnt: String::new(),
            vor_der_nacht: None,
            nachtwort: None,
            nachtfrage: None,
            moment: 0.,
            frage: None,
            will: None,
            abschied: None,
            fortgeschritten: false,
            axt: (0, -9.),
            geladen: None,
            schrift: einstellung("bild", "schrift").unwrap_or(0.) as usize,
            grafik: einstellung("bild", "grafik").unwrap_or(2.) as usize,
            mahnuhr: 0.,
            sicher: None,
            blatt_seit: -9.,
            buch: vec![],
            vor_dem_buch: None,
            schaustadt: false,
            klick_um: None,
            wischt: None,
            probe: None,
            tafel_ms: 0.,
            planung: 0.,
            gleich: None,
            beiwagen: None,
            links: false,
            rechts: false,
            blatt_geschlossen: false,
            auftrag: None,
            nah: None,
            #[cfg(werkzeug)]
            live: None,
        }
    }
    fn ready(&mut self) {
        profil::lademarke("Spiel bereit");
        #[cfg(target_os = "linux")]
        fruehbild::weg();
        let _p = profil::lade("Start");
        heil::melder();
        let args: Vec<String> = Os::singleton().get_cmdline_user_args().as_slice().iter().map(|a| a.to_string()).collect();
        let nach = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
        // See godot/vorrat.sh.
        if let Some(o) = nach("--vorrat") {
            zimmerei::vorrat::oeffne(&[], Some(o.clone().into()));
            haeuser::vorrat_anlegen(&FileAccess::get_file_as_string("res://titel.json").to_string());
            let gut = std::fs::write(format!("{o}/haeuser.sicht"), zimmerei::vorrat::packe(o.as_ref()));
            return self.base().get_tree().quit_ex().exit_code(gut.is_err() as i32).done();
        }
        let ordner = ProjectSettings::singleton().globalize_path("user://sicht").to_string();
        zimmerei::vorrat::oeffne(FileAccess::get_file_as_bytes("res://haeuser.sicht").as_slice(), Some(ordner.into()));
        let zahl = |k: &str| nach(k).and_then(|v| v.parse::<f32>().ok());
        if let Some(s) = zahl("--saat") {
            *self.welt = Welt::neu(s as u64);
            // The three valleys to choose from are then the same every time as well.
            self.saat = if (s as u64) < regeln::tal::GRUNDTAELER { s as u64 / 3 * 3 } else { s as u64 / ARTEN * ARTEN };
        }
        if let Some(p) = nach("--stand") {
            if let Ok(w) = std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Welt::laden(&t)) {
                *self.welt = w;
            }
        }
        // Behind the title lies a town that has grown for two years.
        self.sanft = nach("--saat").or(nach("--stand")).or(nach("--spur")).or(nach("--bild")).is_none() || args.iter().any(|a| a == "--titel");
        formen::bestelle();
        if let Some(t) = zahl("--tag") {
            self.welt.zeit = t as f64 * regeln::TAG as f64 + self.welt.zeit % regeln::TAG as f64;
        }
        if let Some(h) = zahl("--stunde") {
            self.welt.zeit = (self.welt.tag() as f64 + h as f64 / 24.) * regeln::TAG as f64;
            for _ in 0..(zahl("--lauf").unwrap_or(40.) / SCHRITT) as i32 {
                self.welt.schritt();
            }
        }
        // Signs and letters keep their size on every screen.
        if let Some(mut f) = self.base().get_window() {
            if nach("--bild").is_none() && nach("--spur").is_none() {
                // Narrower than this the bars lie on top of each other.
                f.set_min_size(Vector2i::new(1024, 640));
                let alt = if einstellung("bild", "vollbild").unwrap_or(1.) > 0.5 { 0. } else { 1. };
                self.stelle_fenster(einstellung("bild", "fenster").unwrap_or(alt) as usize);
            }
        }
        if self.sanft {
            self.kalt = formen::neue_farben();
            self.titelstadt();
        } else {
            self.buehne();
        }
        if self.blatt == Some(Blatt::Titel) && !self.sanft {
            let t = self.teile.as_mut().unwrap();
            t.kamera.soll = TITELBLICK;
            t.kamera.ist = t.kamera.soll;
        }
        self.los_ms = Time::singleton().get_ticks_msec();
        self.spur = nach("--spur").and_then(|p| spur::Spur::neu(&p));
        if self.spur.is_some() && nach("--stand").is_some() {
            self.blatt = None;
        }
        #[cfg(werkzeug)]
        if let Some(wo) = nach("--live") {
            self.live = live::Live::neu(&wo);
        }
        if let Some(aus) = nach("--bild") {
            self.blatt = None;
            let t = self.teile.as_mut().unwrap();
            let mut b = t.kamera.soll;
            if let Some(o) = nach("--ort") {
                let v: Vec<f32> = o.split(',').filter_map(|x| x.parse().ok()).collect();
                (b.x, b.z) = (v[0], v[1]);
            }
            b.weit = zahl("--weit").unwrap_or(b.weit);
            b.dreh = zahl("--dreh").unwrap_or(b.dreh);
            b.neig = zahl("--neig").unwrap_or(b.neig);
            (t.kamera.soll, t.kamera.ist) = (b, b);
            if nach("--nackt").is_some() {
                t.tafel.wurzel.set_visible(false);
            }
            if let Some(a) = nach("--baue").and_then(|n| Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == n)) {
                self.modus = Modus::Bau(a);
            }
            self.wahl = match (zahl("--bau"), zahl("--mensch")) {
                (Some(i), _) => self.welt.bauten.get(i as usize).map_or(Wahl::Nichts, |b| Wahl::Bau(b.id)),
                (_, Some(i)) => self.welt.leute.get(i as usize).map_or(Wahl::Nichts, |m| Wahl::Mensch(m.id)),
                _ => Wahl::Nichts,
            };
            self.gruppe = zahl("--gruppe").map(|g| g as usize);
            self.blatt = nach("--blatt").and_then(|b| {
                Some(match b.as_str() {
                    "regal" => Blatt::Regal,
                    "karte" => Blatt::Karte,
                    "markt" => Blatt::Markt,
                    "leute" => Blatt::Leute,
                    "beutel" => Blatt::Beutel,
                    "jahr" => Blatt::Jahr,
                    "menue" => Blatt::Menue,
                    "titel" => Blatt::Titel,
                    "namen" => Blatt::Namen,
                    "hausbuch" => Blatt::Hausbuch,
                    _ => return None,
                })
            });
            self.bilder = Some(Bild { aus, noch: zahl("--bilder").unwrap_or(90.) as i32, zeiten: vec![], cpu: vec![] });
        }
    }
    fn process(&mut self, dt: f64) {
        if self.feierabend {
            return;
        }
        #[cfg(werkzeug)]
        self.live_weiter();
        profil::bild();
        profil::ladebild(|| self.laderuhe());
        let ganz = profil::teil("Eigenes");
        let start = (self.bilder.is_some() || self.messung.is_some()).then(std::time::Instant::now);
        let dt = (dt as f32).min(0.1);
        self.fundbuero.heim(&mut self.teile);
        if let Some(mut f) = self.base().get_window() {
            let g = f.get_size();
            let k = (g.x as f32 / 1440.).min(g.y as f32 / 900.).clamp(0.7, 4.);
            if (f.get_content_scale_factor() - k).abs() > 0.005 {
                f.set_content_scale_factor(k);
                self.feinheit();
            }
        }
        let g = self.base().get_viewport().map_or(Vector2::new(1440., 900.), |v| v.get_visible_rect().size);
        let titel = self.blatt == Some(Blatt::Titel) && self.vorhang.as_ref().is_none_or(|v| v.titel);
        if let Some(a) = &mut self.auftritt {
            if a.verabschiedet() {
                if a.geht(g, dt) {
                    self.mach_feierabend();
                    self.base().get_tree().quit();
                }
                return;
            }
            a.redselig = self.vogt;
            a.weiter(g, titel, dt);
        }
        if self.unterwegs(dt) {
            return;
        }
        self.uhr += dt;
        let zu = self.hinter_vorhang() && self.vorhang.as_ref().is_some_and(|v| !v.titel);
        let anfang = std::time::Instant::now();
        heil::teil("Wünsche", || self.wuensche());
        self.tafel_ms = anfang.elapsed().as_secs_f32() * 1000.;
        let titel = self.blatt == Some(Blatt::Titel) || self.blatt.is_some_and(Blatt::vorn) && self.tempo < 0.;
        let steht = self.blatt.is_some_and(|b| matches!(b, Blatt::Menue | Blatt::Ende | Blatt::Jahr | Blatt::Hausbuch) || b.vorn()) && !titel;
        let tempo = if titel {
            1.
        } else if steht || zu {
            0.
        } else {
            self.tempo.max(0.).min(if self.moment > 0. { 0.5 } else { 9. })
        };
        self.moment = (self.moment - dt).max(0.);
        // Where nothing moves the machine may rest; the first touch of the mouse wakes it.
        self.still += dt;
        self.kette = self.kette.map(|(w, noch)| (w, noch - dt)).filter(|k| k.1 > 0.);
        let da = self.base().get_window().is_none_or(|w| w.has_focus());
        let da = self.spur.as_ref().map_or(da, |s| s.rast < 2);
        let hoechstens = if self.spur.as_ref().is_some_and(|s| s.rast == 0) || self.bilder.is_some() || self.messung.is_some() {
            0
        } else if tempo == 0. && self.still > 30. {
            // Whoever has not touched the mouse for so long is not at the table.
            12
        } else if !da || tempo == 0. && self.still > 1.5 {
            20
        } else {
            0
        };
        if hoechstens != self.hoechstens {
            self.hoechstens = hoechstens;
            Engine::singleton().set_max_fps(hoechstens);
        }
        // Should this picture break off, the parts find their way back by themselves.
        let Some(mut leihe) = self.leihe() else { return };
        let t = &mut *leihe;
        heil::stolpere("Bild");
        if let Some(b) = &mut self.beobachter {
            b.messen(&self.welt, &t.leute, dt * tempo);
        }
        if self.abend {
            // The sun goes down in two breaths, then one window after the other. The village itself lies on the shelf already.
            let h = self.welt.stunde();
            self.abend = titel && (5. ..23.).contains(&h);
            let je = if h < 20.4 { 7.5 * ((20.9 - h) / 1.8).clamp(0.3, 1.) } else { 0.42 };
            self.welt.zeit += (dt * je) as f64 * regeln::TAG as f64 / 24.;
            self.leute_zeit = self.welt.zeit;
        }
        self.rest += dt * tempo / SCHRITT;
        let mut n = 0;
        // Whoever is being read to waits with the end of the story.
        self.welt.liest = if let Wahl::Mensch(id) = self.wahl { Some(id) } else { None };
        // The step that ran beside the last picture counts even if that picture was a little shorter than expected.
        let mut voraus = self.welt.voraus();
        while (self.rest >= 1. || voraus) && self.vermesser.is_none() {
            self.rest -= 1.;
            n += 1;
            if n <= 4 {
                if !std::mem::take(&mut voraus) {
                    heil::teil("Regeln", || self.welt.schritt());
                }
                heil::teil("Leute Schritt", || {
                    t.leute.schritt(&self.welt, &t.haeuser);
                    t.requisiten.schritt(&self.welt);
                });
                self.leute_zeit = self.welt.zeit;
            }
        }
        // The clock was put forward by hand: the figures follow at once.
        if (self.welt.zeit - self.leute_zeit).abs() > 0.05 {
            self.leute_zeit = self.welt.zeit;
            t.leute.nachholen(&self.welt, &t.haeuser);
            t.requisiten.schritt(&self.welt);
        }
        heil::teil("Kamera", || {
            self.neuigkeiten(t);
            if titel {
                if self.schaustadt {
                    // Before the finest view the eye only sways a little.
                    let u = (self.uhr - self.titel_seit) * 0.06;
                    t.kamera.soll = kamera::Blick {
                        x: TITELBLICK.x + 4. * u.sin(),
                        dreh: TITELBLICK.dreh + 0.10 * u.sin(),
                        weit: TITELBLICK.weit - 5. * (u * 0.7).sin().powi(2),
                        ..TITELBLICK
                    };
                } else {
                    t.kamera.soll.dreh += dt * 0.025;
                    t.kamera.soll.weit = 42.;
                }
            }
            if let Some(f) = &mut self.fahrt {
                t.kamera.soll = f.weiter(dt);
                t.kamera.ist = t.kamera.soll;
                if f.um >= 1. {
                    self.fahrt = None;
                }
            }
            if let Some((id, da)) = &mut self.begleitet {
                if let Some(p) = t.leute.ort(*id) {
                    let p = Vector2::new(p.x, p.z);
                    let o = da.map_or(p, |d| d.lerp(p, 1. - (-3. * dt).exp()));
                    *da = Some(o);
                    t.kamera.springe(o.x, o.y);
                    (t.kamera.ist.x, t.kamera.ist.z) = (o.x, o.y);
                }
            }
            if let Some(s) = self.spur.as_ref().filter(|s| s.film) {
                let bild = formen::lade::<Texture2D>(&format!("res://tafel/zeiger/{}_64.png", if self.zeiger.is_empty() { "hand" } else { self.zeiger }));
                // A new village builds its sheets anew, and the hand goes with the old ones.
                if !self.filmzeiger.as_ref().is_some_and(|z| z.is_instance_valid()) {
                    let mut schicht = CanvasLayer::new_alloc();
                    schicht.set_layer(100);
                    let mut z = Sprite2D::new_alloc();
                    z.set_centered(false);
                    z.set_scale(Vector2::splat(0.62));
                    schicht.add_child(&z);
                    t.tafel.wurzel.add_child(&schicht);
                    self.filmzeiger = Some(z);
                }
                if let Some(z) = &mut self.filmzeiger {
                    z.set_position(s.maus);
                    if let Some(b) = bild {
                        z.set_texture(&b);
                    }
                }
            }
            let frei = self.bilder.is_none() && !titel && self.blatt.is_none();
            let maus = frei.then_some(self.maus);
            t.kamera.zeige(
                &self.welt,
                dt,
                maus.filter(|_| self.base().get_window().is_some_and(|w| w.has_focus())),
                |p| t.haeuser.dach(&self.welt, p),
                |p| t.haeuser.hindernis(&self.welt, p),
            );
            self.unter = t.kamera.boden(&self.welt, self.maus);
            let plant = !matches!(self.modus, Modus::Schau | Modus::Abriss | Modus::Versetzen(_));
            let soll = if plant || self.bodenschau { 1. } else { 0. };
            self.planung += (soll - self.planung) * (1. - (-9. * dt).exp());
            if (soll - self.planung).abs() < 0.01 {
                self.planung = soll;
            }
            RenderingServer::singleton().global_shader_parameter_set("planung", &self.planung.to_variant());
        });
        // While time stands still and nobody stirs, only wind, water and the sheets move. Everybody else is looked after now and then.
        let lage = t.kamera.knoten.get_global_transform();
        let gleich = std::mem::replace(&mut self.stand, lage) == lage;
        let ruht = hoechstens > 0 && tempo == 0. && self.still > 1.5 && gleich && !self.bildzahl.is_multiple_of(5) && self.vermesser.is_none() && t.ruht();
        if ruht {
            t.leute.schlaege.clear();
        }
        heil::teil("Landschaft Flächen", || {
            self.flaechen(t);
            t.schau.zeige(&self.welt, self.bodenschau, dt);
        });
        heil::teil("Landschaft", || {
            t.natur.zeige(&self.welt, &t.kamera.knoten, dt * tempo.max(0.25));
        });
        let abend = abend(&self.welt);
        heil::regt(ruht, "Häuser", || {
            t.haeuser.rammstoss = self.welt.ramme().filter(|r| r.1 > 1).map(|r| (r.0, wehr::seit_stoss(t.leute.rammtakt)));
            t.haeuser.zeige(&self.welt, abend, tempo, dt);
            t.haeuser.daecher(&mut self.welt);
        });
        self.bildzahl = self.bildzahl.wrapping_add(1);
        zeichenfaden::anlauf(self.zeichenfaden);
        if self.bildzahl == 5 {
            let _p = profil::lade("Speicher holen");
            formen::speicher_holen();
        }
        #[allow(unused_mut)]
        let mut feld = blickfeld::Blickfeld::neu(&t.kamera.knoten, t.natur.sonne(), self.bildzahl, dt);
        #[cfg(werkzeug)]
        self.live.iter().for_each(|l| feld.alle = l.sucht_alle());
        heil::regt(ruht, "Leute", || {
            t.leute.nass = t.natur.wetter().regen > 0.3;
            t.leute.staemme.clear();
            for m in &self.welt.leute {
                if let Some(regeln::leute::Tun::Tu(regeln::Haltung::Faellen, _, regeln::leute::Wirkung::Baum(i))) = m.plan.front()
                    && m.haltung == regeln::Haltung::Faellen
                    && let Some(b) = self.welt.land.baeume.get(*i as usize)
                {
                    t.leute.staemme.insert(m.id, t.natur.stamm(&self.welt.land, b, leute::HIEBHOCH));
                }
            }
            t.leute.zeige(&self.welt, &t.haeuser, self.rest.clamp(0., 1.), abend, tempo, dt, t.wirkung.blut, &feld);
            t.geraetschaft.zeige(&self.welt, &t.haeuser, &mut t.leute);
            t.gewerke.zeige(&self.welt, &t.haeuser, &mut t.leute, t.kamera.knoten.get_position(), abend, tempo, dt);
            t.haeuser.tueren(&t.leute.tueren(&self.welt), dt * tempo);
            t.leute.schauen(&self.welt, t.kamera.knoten.get_position(), dt * tempo);
            t.leute.umreisse(&self.welt, if let Wahl::Mensch(id) = self.wahl { Some(id) } else { None });
        });
        heil::regt(ruht, "Tiere", || {
            t.tiere.zeige(&self.welt, &t.haeuser, &feld, tempo, dt, &mut t.leute.schlaege);
        });
        heil::regt(ruht, "Requisiten", || {
            t.requisiten.zeige(&self.welt, &t.haeuser, &mut t.leute, &mut t.tiere, &feld, self.rest.clamp(0., 1.), abend, tempo, dt);
        });
        heil::regt(ruht, "Wirkung", || {
            // A tree that has just hit the ground.
            for b in self.welt.land.baeume.iter().filter(|b| b.gefaellt.is_some_and(|g| (1.9..1.9 + SCHRITT * n as f32).contains(&g))) {
                t.leute.schlaege.push(leute::Schlag { was: "baum", ort: Vector3::new(b.ort[0], self.welt.land.y(b.ort), b.ort[1]), blick: b.sturz });
            }
            for m in self.welt.leute.iter().filter(|m| m.tot.is_some_and(|x| (1.2..1.2 + SCHRITT * n as f32).contains(&x)) && m.leben <= 0.) {
                // Under the chest: one falls on his back, and not always where the rules have him.
                let (r, w) = (-1.05, t.leute.blick(m.id).unwrap_or(m.blick));
                let o = t.leute.ort(m.id).map_or(m.ort, |p| [p.x, p.z]);
                t.wirkung.klecks([o[0] + r * w.sin(), o[1] + r * w.cos()], 1.3, &self.welt);
            }
            // Arrows that miss go into the turf.
            for p in self.welt.pfeile.iter().filter(|p| !p.sitzt && (p.flug..p.flug + SCHRITT * n as f32).contains(&p.seit)) {
                let blick = (p.nach[0] - p.von[0]).atan2(p.nach[1] - p.von[1]);
                t.leute.schlaege.push(leute::Schlag { was: "boden", ort: Vector3::new(p.nach[0], self.welt.land.y(p.nach), p.nach[1]), blick });
            }
            let rammt = self.welt.ramme().filter(|r| r.1 > 1 && wehr::seit_stoss(t.leute.rammtakt) < dt * tempo && t.leute.rammtakt > 0.);
            if let Some((ort, blick)) = rammt.and_then(|r| wehr::trefferstelle(&self.welt, r.0)) {
                t.leute.schlaege.push(leute::Schlag { was: "torstoss", ort, blick });
            }
            // The gate that was rammed a moment ago gives way.
            if let Some((ort, blick)) = self.gerammt.filter(|id| self.welt.bau(*id).is_some_and(|b| !b.haelt())).and_then(|id| wehr::trefferstelle(&self.welt, id)) {
                t.leute.schlaege.push(leute::Schlag { was: "torbruch", ort, blick });
            }
            self.gerammt = self.welt.ramme().filter(|r| r.1 > 0 && self.welt.bau(r.0).is_some_and(|b| b.haelt())).map(|r| r.0);
            for s in &t.leute.schlaege {
                let kraft = match s.was {
                    "torbruch" => 2.,
                    "torstoss" => 1.,
                    "baum" => 0.7,
                    "sturz" => 0.12,
                    _ => continue,
                };
                t.kamera.trifft(s.ort, kraft);
            }
            t.leute.gaenger(t.kamera.knoten.get_position());
            t.wirkung.umfeld(&self.welt, &t.leute, &t.haeuser, &t.kamera.knoten, t.natur.wetter(), dt * tempo);
            t.wirkung.zeige(&self.welt, &t.leute.schlaege, self.rest.clamp(0., 1.), tempo, dt);
        });
        heil::teil("Gewitter", || {
            if t.gewitter.zeige(t.natur.wetterzeit(&self.welt), &mut t.kamera, tempo, dt) {
                let b = t.kamera.ist;
                t.leute.schlaege.push(leute::Schlag { was: "hund", ort: Vector3::new(b.x + 9., self.welt.land.y([b.x + 9., b.z]) + 0.5, b.z - 6.), blick: 0. });
            }
        });
        heil::regt(ruht, "Aufbau", || {
            let bande = t.truppe.feuer(&self.welt);
            t.leute.lagern(&self.welt, bande, t.kamera.knoten.get_position());
            t.aufbau.zeige(&self.welt, &t.haeuser, bande, abend, tempo, dt);
            t.braende.zeige(&self.welt, &mut t.haeuser, dt * tempo);
            t.fest.zeige(&self.welt);
            if let Some(ort) = t.winter.zeige(&self.welt, self.rest.max(0.) * SCHRITT, dt * tempo) {
                t.leute.schlaege.push(leute::Schlag { was: "gaense", ort, blick: 0. });
            }
            t.belagerung.zeige(&self.welt, &t.haeuser, t.leute.traeger(), t.leute.rammtakt, dt * tempo);
            t.truppe.zeige(&self.welt, &t.leute, t.kamera.knoten.get_position(), abend, dt * tempo);
            let befiehlt = self.welt.gefecht() || matches!(self.modus, Modus::Wache | Modus::Posten(_));
            let wahl = self.wahl;
            t.truppe.faehnchen(&self.welt, |m| befiehlt || wahl == Wahl::Mensch(m.id) || m.arbeit.is_some_and(|b| wahl == Wahl::Bau(b)), dt);
        });
        heil::teil("Höfe", || {
            t.eisloecher.zeige(&self.welt);
            t.hoefe.zeige(&self.welt, &mut t.haeuser, &t.tiere, &t.leute, abend, dt);
            t.haeuser.schein.zeige();
        });
        heil::teil("Zeichen", || {
            if !matches!(self.wahl, Wahl::Platz(_)) && self.pinsel.is_empty() {
                self.strecke = None;
            }
            if let Some(s) = &mut self.strecke {
                s.frisch(&self.welt, self.uhr);
            }
            self.zeichne(t);
        });
        // A panel at the left and the open row would lie on top of each other.
        if self.modus == Modus::Schau && matches!(self.wahl, Wahl::Bau(_) | Wahl::Mensch(_) | Wahl::Ader(_) | Wahl::Gebiet(_)) {
            self.gruppe = None;
        }
        let stand = self.stand2(Some(t));
        heil::teil("Tafel", || {
            let anfang = std::time::Instant::now();
            t.tafel.maus = self.maus;
            t.tafel.zeige(&self.welt, stand, &self.gemessen, dt);
            self.tafel_ms += anfang.elapsed().as_secs_f32() * 1000.;
            t.tafel.blick(t.kamera.ist);
            t.tafel.streiter(&self.welt);
            let wo = match self.wahl {
                Wahl::Platz(o) => Some(t.kamera.knoten.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1]))),
                _ => None,
            };
            self.vorschlag_noch(t, wo);
            t.tafel.platzmenue(&self.welt, self.wahl, self.strecke.as_ref().map(|s| &s.angebot), wo);
        });
        heil::regt(ruht, "Schweben", || {
            self.schweben(t);
        });
        heil::teil("Mahnen", || {
            self.mahnen(t, dt);
        });
        heil::teil("Zeigen", || {
            self.zeigen(t);
        });
        heil::teil("Ton", || {
            if self.bilder.is_none() {
                let w = t.natur.wetter();
                t.ton.zeige(&self.welt, &t.haeuser, w, &t.kamera, &t.leute.schlaege, tempo, dt);
            }
        });
        let p = profil::teil("Sichern");
        self.teile = leihe.zurueck();
        if !titel && !self.vorbei && self.welt.zeit > 60. && self.welt.einwohner() == 0 {
            self.vorbei = true;
            (self.blatt, self.wahl, self.modus) = (Some(Blatt::Ende), Wahl::Nichts, Modus::Schau);
            self.klick("bell");
        }
        // He waits with the book until nobody holds a tool and nobody blows a horn, but not for ever.
        if self.neues_jahr && self.blatt.is_none() && self.modus == Modus::Schau && !self.welt.alarm() && self.bilder.is_none() && !titel {
            self.neues_jahr = false;
            if self.jahresblatt && self.welt.stunde() < 20. {
                (self.blatt, self.wahl) = (Some(Blatt::Jahr), Wahl::Nichts);
                self.klick("jahresblatt");
            }
        }
        // The last page stays, whatever was opened from it. And nobody keeps an empty village over a living one.
        if self.vorbei && !titel && self.blatt.is_none() && self.bilder.is_none() {
            self.blatt = Some(Blatt::Ende);
        }
        if !titel && !self.vorbei && self.welt.tag() != self.sicherung && self.bilder.is_none() && self.messung.is_none() {
            self.sicherung = self.welt.tag();
            self.sichere_nebenbei();
        }
        drop(p);
        drop(ganz);
        let sicht = self.base().get_viewport().filter(|_| self.zaehlt.is_some());
        if let (Some((name, v)), Some(sicht)) = (&mut self.zaehlt, sicht) {
            let (mut rs, rid) = (RenderingServer::singleton(), sicht.get_viewport_rid());
            rs.viewport_set_measure_render_time(rid, true);
            v.push(rs.viewport_get_measured_render_time_gpu(rid) as f32);
            if v.len() >= 30 {
                let mut w = v.split_off(8);
                w.sort_by(f32::total_cmp);
                godot_print!("ZEIT {name}: {:.1} ms", w[w.len() / 2]);
                self.zaehlt = None;
            }
        }
        if let Some(s) = &mut self.stufen {
            s.bild();
        }
        if let Some(start) = start {
            let cpu = start.elapsed().as_secs_f64() * 1000.;
            self.knipsen(cpu);
            let sicht = self.base().get_viewport();
            if let Some(b) = self.messung.as_mut().and_then(|m| m.naechster()) {
                if b == "leer" {
                    self.wahl = Wahl::Nichts;
                } else {
                    self.befehl(&b.split(' ').map(String::from).collect::<Vec<_>>());
                }
            }
            if let (Some(m), Some(v)) = (&mut self.messung, sicht) {
                if let Some(t) = m.bild(&v, &mut self.welt) {
                    DisplayServer::singleton().clipboard_set(&t);
                    godot_print!("{t}");
                    self.messung_aus();
                    if self.spur.is_some() {
                        return self.base().get_tree().quit();
                    }
                    self.gemessen = t;
                    (self.blatt, self.tempo) = (Some(Blatt::Messung), -1.);
                } else if let Some(t) = &mut self.teile {
                    t.kamera.soll = m.blick(&self.welt);
                    t.tafel.messzeit(Some(m.rest()));
                }
            }
        }
        if let Some(k) = self.klick_um.take() {
            let faden = profil::faden() - k.1;
            godot_print!("SPUR Klick {:.1} ms, Prozessor {faden:.1}, davon Tafel {:.1}", k.0.elapsed().as_secs_f32() * 1000., self.tafel_ms);
            // On whichever thread draws.
            let fertig = Callable::from_sync_fn("klick_zu_sehen", move |_| godot_print!("SPUR Klick gezeichnet nach {:.1} ms", k.0.elapsed().as_secs_f32() * 1000.));
            RenderingServer::singleton().request_frame_drawn_callback(&fertig);
        }
        self.begleiten(dt * tempo);
        // A trace counts the pictures somebody sees.
        if !self.hinter_vorhang() {
            self.spielen(dt);
        }
        // Is the next step due with the next picture? Then it runs while this one is drawn.
        if self.rest + dt * tempo / SCHRITT >= 1. && tempo > 0. && self.vermesser.is_none() && self.bilder.is_none() {
            self.welt.voran();
        }
        profil::weiter();
    }
    fn on_notification(&mut self, was: Node3DNotification) {
        // Outside the window the mouse no longer pushes the picture.
        if was == Node3DNotification::WM_MOUSE_EXIT {
            self.maus = Vector2::new(-1., -1.);
        }
        // Closing the window is no reason to lose an evening.
        if was == Node3DNotification::WM_CLOSE_REQUEST {
            if self.spielt() {
                let gut = self.speichern(0);
                godot_print!("Fenster zu, gesichert: {gut}");
            }
            self.mach_feierabend();
        }
    }
    fn exit_tree(&mut self) {
        self.mach_feierabend();
        zeichenfaden::abschied(self.zeichenfaden);
        self.warte_auf_sicherung();
        platzsuche::ruhe();
        self.fundbuero.heim(&mut self.teile);
        (self.umzug, self.beiwagen, self.vorhang, self.teile) = (None, None, None, None);
        formen::speicher_lassen();
        formen::vergiss();
        haeuser::vergiss();
        leute::vergiss();
        tiere::vergiss();
        tafel::vergiss();
        formen::FERTIG.take();
        // The mixer lets go of a sound only in its next round, and Godot does not wait for it.
        let rest = std::time::Duration::from_millis(60).saturating_sub(self.verstummt.map_or(Default::default(), |v| v.elapsed()));
        std::thread::sleep(rest);
    }
    fn unhandled_input(&mut self, e: Gd<InputEvent>) {
        self.eingabe(e);
    }
    fn input(&mut self, e: Gd<InputEvent>) {
        self.still = 0.;
        self.probe.iter_mut().for_each(|p| p.kommt(&e));
        let drueckt = |e: &Gd<InputEvent>| {
            e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed())
                || e.clone().try_cast::<godot::classes::InputEventKey>().is_ok_and(|k| k.is_pressed() && !k.is_echo())
        };
        if self.auftritt.as_ref().is_some_and(|a| a.verabschiedet()) {
            // Whoever is in a hurry may go at once.
            if drueckt(&e) {
                self.base().get_tree().quit();
            }
            return;
        }
        // Wendelin falls silent, and the click still does what it was meant for.
        if let Some(a) = self.auftritt.as_mut().filter(|a| !a.laeuft() && drueckt(&e)) {
            a.still();
        }
        // The second half of a double click belongs to what was there before, not to the sheet that has just come.
        if self.uhr - self.blatt_seit < 0.6 && e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed() && b.is_double_click()) {
            if let Some(mut v) = self.base().get_viewport() {
                v.set_input_as_handled();
            }
            return;
        }
        // Any button of the mouse, any key: enough of the opening.
        if self.auftritt.as_ref().is_some_and(|a| a.laeuft()) {
            if drueckt(&e) {
                if let Some(a) = &mut self.auftritt {
                    a.ueberspringe();
                }
                self.blatt_seit = self.uhr;
                if let Some(mut v) = self.base().get_viewport() {
                    v.set_input_as_handled();
                }
            }
            return;
        }
        // Behind the curtain there is nothing to click on.
        if self.hinter_vorhang() && self.vorhang.as_ref().is_some_and(|v| !v.titel) {
            if let Some(mut v) = self.base().get_viewport().filter(|_| e.clone().try_cast::<InputEventMouseMotion>().is_err()) {
                v.set_input_as_handled();
            }
            return;
        }
        if self.spur.is_some() && e.clone().try_cast::<InputEventMouseButton>().is_ok() {
            self.klick_um = Some((std::time::Instant::now(), profil::faden()));
        }
        if let Ok(m) = e.clone().try_cast::<InputEventMouse>() {
            self.maus = m.get_position();
        }
        if e.clone().try_cast::<InputEventGesture>().is_ok() {
            return self.geste(e);
        }
        if let Some(t) = self.teile.as_mut().filter(|_| e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed())) {
            t.tafel.hinweis_weg();
        }
        // Nobody needs the keyboard, but everybody tries this key: back, and from an empty table into the pause.
        if e.clone().try_cast::<godot::classes::InputEventKey>().is_ok_and(|k| k.is_pressed() && !k.is_echo() && k.get_keycode() == godot::global::Key::ESCAPE)
            && self.bilder.is_none()
        {
            let leer = self.blatt.is_none() && self.modus == Modus::Schau && self.wahl == Wahl::Nichts && self.gruppe.is_none() && self.messung.is_none();
            if leer {
                self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Menue)));
            } else {
                self.zurueck();
            }
            if let Some(mut v) = self.base().get_viewport() {
                v.set_input_as_handled();
            }
            return;
        }
        // The right button closes what lies on top, wherever the mouse is.
        if e.try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed() && b.get_button_index() == MouseButton::RIGHT) && self.bilder.is_none() {
            let Some(mut v) = self.base().get_viewport() else { return };
            if self.blatt.is_some() || self.messung.is_some() || v.gui_get_hovered_control().is_some() {
                v.set_input_as_handled();
                self.zurueck();
            }
        }
    }
}
impl Spiel {
    /// Nothing is being built beside the game any more.
    pub(crate) fn laderuhe(&self) -> bool {
        self.teile.as_ref().is_none_or(Teile::ruht)
    }
    /// What the sheets need to know. Without a village the menu makes do with less.
    fn stand2(&self, t: Option<&Teile>) -> tafel::Stand2 {
        tafel::Stand2 {
            wahl: self.wahl,
            modus: self.modus,
            blatt: self.blatt,
            buch: (self.buch.last().copied().unwrap_or(Seite::Kapitel(Kapitel::Alles)), self.buch.len() > 1),
            tempo: self.tempo,
            bodenschau: self.bodenschau,
            gruppe: self.gruppe,
            ton: t.map_or_else(|| ton::lautstaerken()[0], |t| t.ton.laut),
            musik: t.map_or_else(|| ton::lautstaerken()[1], |t| t.ton.musik_laut),
            blut: t.map_or_else(|| will("blut"), |t| t.wirkung.blut),
            beben: t.map_or_else(|| will("beben"), |t| t.kamera.bebt),
            wischt_nah: t.map_or_else(wischt_nah, |t| t.kamera.wischt_nah),
            schein: self.schein,
            vogt: self.vogt,
            zeichenfaden: self.zeichenfaden,
            jahr: self.jahresblatt,
            kenner: self.kenner,
            regen: t.is_some_and(|t| t.natur.wetter().regen > 0.3),
            saat: self.saat,
            frage: self.frage.map(|f| f.0),
            will: self.will.map(|f| f.0),
            stimmen: t.map_or_else(|| ton::lautstaerken()[2], |t| t.ton.stimmen_laut),
            // To ask the system for it takes a while, and only these two sheets show it.
            fenster: if matches!(self.blatt, Some(Blatt::Menue | Blatt::Einstellungen)) { self.fenster() } else { 0 },
            fortgeschritten: self.fortgeschritten,
            sicher: self.sicher.filter(|s| self.uhr - s.1 < 7.).map(|s| s.0),
            schrift: self.schrift,
            grafik: self.grafik,
        }
    }
    /// What the player has set, for the village that is there. The menu works before there is one.
    pub(crate) fn einrichten(&mut self) {
        let Some(t) = &mut self.teile else { return };
        [t.ton.laut, t.ton.musik_laut, t.ton.stimmen_laut] = ton::lautstaerken();
        t.ton.regeln();
        t.wirkung.blut = will("blut");
        t.kamera.bebt = will("beben");
        t.kamera.wischt_nah = wischt_nah();
        t.natur.gluehen(self.schein);
    }
    /// How many points of the screen a coarser shape may be off. Below the best step it is as much of the picture as in a small window:
    /// on a sharp screen the roofs further off then lose the shade under their tiles.
    fn feinheit(&self) {
        if let (Some(f), Some(mut v)) = (self.base().get_window(), self.base().get_viewport()) {
            v.set_mesh_lod_threshold(if self.grafik >= 2 { 1. } else { f.get_content_scale_factor().clamp(1., 2.) });
        }
    }
    /// How richly the picture is painted. Every step keeps the full number of points.
    fn malweise(&mut self) {
        use godot::classes::rendering_server::ShadowQuality as Q;
        let g = self.grafik.min(2);
        let mut r = RenderingServer::singleton();
        r.directional_shadow_atlas_set_size([2048, 3072, 4096][g], true);
        r.directional_soft_shadow_filter_set_quality([Q::HARD, Q::SOFT_VERY_LOW, Q::SOFT_LOW][g]);
        self.feinheit();
        let Some(mut v) = self.base().get_viewport() else { return };
        landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][g], false);
        // From here Godot takes what it prepares ahead of time.
        ProjectSettings::singleton().set_setting("rendering/anti_aliasing/quality/msaa_3d", &(g as i64).to_variant());
        v.set_screen_space_aa(if g == 0 { ScreenSpaceAa::FXAA } else { ScreenSpaceAa::DISABLED });
        landschaft::fugen::schalte(g == 2);
    }
    /// With a word: each piece whose shader is called so.
    fn ecken(&self, wort: &str) {
        let Some(k) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let (auge, rand) = (k.get_global_position(), k.get_frustum());
        let mut summe: std::collections::BTreeMap<String, [i64; 3]> = Default::default();
        for n in self.base().find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared() {
            let g = n.cast::<GeometryInstance3D>();
            let kasten = g.get_global_transform() * g.get_aabb();
            let weit = kasten.center().distance_to(auge);
            let (von, bis) = (g.get_visibility_range_begin(), g.get_visibility_range_end());
            if !g.is_visible_in_tree() || g.get_cast_shadows_setting() == geometry_instance_3d::ShadowCastingSetting::SHADOWS_ONLY || weit < von || bis > 0. && weit > bis {
                continue;
            }
            if rand.iter_shared().any(|e| (0..8).all(|i| e.distance_to(kasten.get_corner(i)) > 0.)) {
                continue;
            }
            let (netz, zahl) = if let Ok(m) = g.clone().try_cast::<MeshInstance3D>() {
                (m.get_mesh(), 1)
            } else if let Some(m) = g.clone().try_cast::<MultiMeshInstance3D>().ok().and_then(|m| m.get_multimesh()) {
                (m.get_mesh(), if m.get_visible_instance_count() < 0 { m.get_instance_count() } else { m.get_visible_instance_count() })
            } else {
                continue;
            };
            let Some(netz) = netz.and_then(|n| n.try_cast::<ArrayMesh>().ok()) else { continue };
            for i in 0..netz.get_surface_count() {
                let stoff = g
                    .get_material_override()
                    .or_else(|| netz.surface_get_material(i))
                    .and_then(|m| m.try_cast::<ShaderMaterial>().ok())
                    .and_then(|m| m.get_shader())
                    .map(|s| s.get_path().get_file().to_string())
                    .unwrap_or_default();
                let laenge = match netz.surface_get_array_index_len(i) {
                    0 => netz.surface_get_array_len(i),
                    n => n,
                };
                if !stoff.contains(wort) {
                    continue;
                }
                let name = if wort.is_empty() {
                    String::new()
                } else {
                    format!(
                        "{} {}x{zahl} {:.1} m, {weit:.0} m weg",
                        g.get_path().to_string().chars().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect::<String>(),
                        laenge / 3,
                        kasten.size.length()
                    )
                };
                let e = summe.entry(format!("{stoff:20} {}{name}", if von > 0. { "fern" } else { "" })).or_default();
                *e = [e[0] + laenge as i64 / 3 * zahl as i64, e[1] + netz.surface_get_array_len(i) as i64 * zahl as i64, e[2] + 1];
            }
        }
        let mut v: Vec<_> = summe.into_iter().collect();
        v.sort_by_key(|e| -e.1[0]);
        v.iter().for_each(|(n, [d, e, z])| godot_print!("SPUR ecken {n:26} {d:9} Dreiecke {e:9} Ecken {z:5} Aufrufe"));
    }
    /// A village of one's own is on the table, not the town behind the title.
    fn spielt(&self) -> bool {
        !self.schaustadt && !self.blatt.is_some_and(|b| b == Blatt::Titel || b.vorn() && self.tempo < 0.) && self.bilder.is_none() && self.messung.is_none()
    }
    /// `danach`: what is left to do once the village stands.
    fn beginne(&mut self, welt: Welt, danach: impl FnOnce(&mut Self) + 'static) {
        *self.welt = welt;
        self.geladen = None;
        self.merkzettel.clear();
        (self.netz, self.netzbote) = (Default::default(), None);
        self.schaustadt = false;
        self.blatt = None;
        self.tempo = 1.;
        (self.vor_der_nacht, self.nachtwort) = (None, None);
        self.ziehe_um(move |s| {
            if let Some(t) = &mut s.teile {
                t.kamera.fliege_ein();
            }
            if s.vogt {
                s.raten();
            }
            danach(s);
        });
    }
    fn raten(&mut self) {
        let r = rat::rat(&self.welt);
        // Only the first of its kind is news; the third house is not.
        self.auftrag = r.art.filter(|a| self.welt.bauten.iter().all(|b| b.art != *a));
        if let Some(t) = &mut self.teile {
            t.tafel.vogt_sagt = Some((Spruch::Rat, 45.));
            t.tafel.aushang.zu();
            t.tafel.sofort();
        }
    }
    /// What cannot wait he says once by himself, not only when asked.
    fn mahnen(&mut self, t: &mut Teile, dt: f32) {
        // The cock crows, or somebody asks something new: as fast as before.
        let fragt = self.welt.vorfall_offen().map(|v| v.id);
        if self.vor_der_nacht.is_some() && (self.welt.arbeitszeit() || fragt.is_some() && fragt != self.nachtfrage) {
            self.tempo = if self.tempo == 2. { self.vor_der_nacht.unwrap() } else { self.tempo };
            self.vor_der_nacht = None;
        }
        self.mahnuhr -= dt;
        if self.mahnuhr > 0. || !self.vogt || self.blatt.is_some() || self.bilder.is_some() {
            return;
        }
        self.mahnuhr = 1.;
        let r = rat::rat(&self.welt);
        // For robbers he interrupts himself, for nothing else.
        if t.tafel.vogt_sagt.is_some() && (r.warum.1 != "raeuber" || self.gemahnt == "raeuber") {
            return;
        }
        // One evening, one word about the place and one about the clock. That he only offers to whoever waits.
        let abend = self.welt.tag() + (self.welt.stunde() > 12.) as u32;
        let wartet = r.art.is_some() || matches!(r.tu, Wunsch::Nachttempo) && self.tempo < 2.;
        if !r.eilt && rat::nachts(&self.welt) && wartet && self.nachtwort.is_none_or(|n| n < (abend, r.art.is_none())) && self.welt.vorfall_offen().is_none() {
            self.nachtwort = Some((abend, r.art.is_none()));
            t.tafel.vogt_sagt = Some((Spruch::Rat, 30.));
        }
        let anlass = if r.eilt { r.warum.1.clone() } else { String::new() };
        if r.eilt && anlass != self.gemahnt {
            t.tafel.vogt_sagt = Some((Spruch::Rat, 30.));
            t.ton.klick("knock", 0.4);
        }
        self.gemahnt = anlass;
    }
    /// The save of every new day is written beside the game, so that midnight does not jerk.
    fn sichere_nebenbei(&mut self) {
        self.warte_auf_sicherung();
        let echt = |p: &str| ProjectSettings::singleton().globalize_path(p).to_string();
        let (ziel, kurz, welt) = (echt(&stand_pfad(0)), echt(&kurz_pfad(0)), self.welt.clone());
        let blick = self.teile.as_ref().map_or(String::new(), |t| t.kamera.merkzettel());
        self.schreibt = Some(std::thread::spawn(move || {
            let neben = format!("{ziel}.neu");
            let gut = std::fs::write(&neben, welt.speichern()).and_then(|_| std::fs::rename(&neben, &ziel));
            if gut.is_ok() {
                let _ = std::fs::write(kurz, kurzfassung(&welt, &blick));
            }
            gut.is_ok()
        }));
    }
    /// Nobody touches the saves while one is being written.
    fn warte_auf_sicherung(&mut self) {
        if let Some(s) = self.schreibt.take()
            && !s.join().unwrap_or(false)
        {
            self.rufe("Das Dorf ließ sich nicht sichern. Ist die Platte voll?");
        }
    }
    fn speichern(&mut self, i: u32) -> bool {
        self.vermessen(true);
        self.warte_auf_sicherung();
        // First beside, then in place: a crash never eats the old save.
        let (ziel, neben) = (stand_pfad(i), format!("{}.neu", stand_pfad(i)));
        let Some(mut f) = FileAccess::open(&neben, file_access::ModeFlags::WRITE) else { return false };
        let gut = f.store_string(&self.welt.speichern());
        f.close();
        let gut = gut && DirAccess::rename_absolute(&neben, &ziel) == godot::global::Error::OK;
        // Noted once, for the saves are written over.
        if gut && self.welt.tag() + 1 >= KENNERTAG && einstellung("spiel", "kenner").is_none() {
            merke("spiel", "kenner", 1.);
        }
        if let Some(mut f) = FileAccess::open(&kurz_pfad(i), file_access::ModeFlags::WRITE).filter(|_| gut) {
            let blick = self.teile.as_ref().map_or(self.merkzettel.clone(), |t| t.kamera.merkzettel());
            f.store_string(&kurzfassung(&self.welt, &blick));
        }
        gut
    }
    fn laden(&mut self, i: u32) {
        self.warte_auf_sicherung();
        let p = profil::lade("Stand lesen");
        let gelesen = self.hole_stand(i);
        drop(p);
        if gelesen.is_none() {
            self.doch_nicht();
            self.rufe("Den Spielstand kann ich nicht lesen. Nimm einen anderen.");
        }
        if let Some(w) = gelesen {
            let zettel = FileAccess::get_file_as_string(&kurz_pfad(i)).to_string();
            // Out of the middle of a game: that one goes onto the shelf as it stands now, not as it stood at midnight.
            // Only looked at and not played on: it still lies where it came from, and the shelf keeps the one before.
            let nur_geschaut = self.spielt() && self.geladen.is_some_and(|g| self.welt.zeit - g.0 < 60. && self.welt.bauten.len() == g.1);
            let lief = !nur_geschaut && self.spielt() && !self.vorbei && self.angefangen() && self.speichern(VORIGES);
            if !lief && !nur_geschaut && i > 0 && self.laufender().is_some_and(|alt| alt.0 != w.saat) {
                self.beiseite();
            }
            let blick = zettel.lines().nth(4).unwrap_or_default().to_string();
            self.beginne(w, move |s| {
                s.geladen = (1..VORIGES).contains(&i).then_some((s.welt.zeit, s.welt.bauten.len()));
                if let (Some(t), Some(zeile)) = (&mut s.teile, zettel.lines().nth(4)) {
                    t.kamera.erinnere(zeile);
                    t.kamera.fliege_ein();
                }
                // Back from the shelf: it is the running village again.
                if i != VORIGES {
                    s.sichere_nebenbei();
                } else if s.speichern(0) && !lief && lies_stand(VORIGES).is_some_and(|w| w.saat == s.welt.saat) {
                    DirAccess::remove_absolute(&stand_pfad(VORIGES));
                }
            });
            self.merkzettel = blick;
        }
    }
    /// All places with a village in them, the latest first.
    fn zuletzt_gespielt(&self) -> Vec<u32> {
        let mut da: Vec<u32> = (0..=VORIGES).filter(|&i| gibt_es(i)).collect();
        da.sort_by_key(|&i| std::cmp::Reverse(FileAccess::get_modified_time(&stand_pfad(i))));
        da
    }
    fn angefangen(&self) -> bool {
        self.welt.tag() > 0 || self.welt.bauten.len() > anfangsbauten()
    }
    /// The running village steps aside for another one, nothing is lost.
    fn beiseite(&mut self) {
        self.warte_auf_sicherung();
        // One where nobody ever built anything is not worth keeping.
        if self.laufender().is_some_and(|w| w.1 > 0 || w.2 > anfangsbauten()) {
            DirAccess::rename_absolute(&stand_pfad(0), &stand_pfad(VORIGES));
            DirAccess::rename_absolute(&kurz_pfad(0), &kurz_pfad(VORIGES));
        }
    }
    /// Everything back in its place, wherever it was broken off.
    /// 0 the full screen, 1 the largest window, 2 four fifths of the screen, 3 three fifths.
    fn stelle_fenster(&mut self, i: usize) {
        let Some(mut f) = self.base().get_window() else { return };
        f.set_mode([Mode::FULLSCREEN, Mode::MAXIMIZED][i.min(1)]);
        if i < 2 {
            return;
        }
        f.set_mode(Mode::WINDOWED);
        let ds = DisplayServer::singleton();
        let platz = ds.screen_get_usable_rect_ex().screen(f.get_current_screen()).done();
        let teil = if i == 2 { 0.8 } else { 0.6 };
        let g = |n: i32, min: i32| ((n as f32 * teil) as i32).max(min).min(n);
        let g = Vector2i::new(g(platz.size.x, 1024), g(platz.size.y, 640));
        f.set_size(g);
        f.set_position(platz.position + (platz.size - g) / 2);
    }
    fn fenster(&self) -> usize {
        let Some(f) = self.base().get_window() else { return 0 };
        match f.get_mode() {
            Mode::FULLSCREEN | Mode::EXCLUSIVE_FULLSCREEN => 0,
            Mode::MAXIMIZED => 1,
            _ => {
                let platz = DisplayServer::singleton().screen_get_usable_rect_ex().screen(f.get_current_screen()).done().size;
                2 + (f.get_size().x as f32 <= platz.x as f32 * 0.7) as usize
            }
        }
    }
    fn messung_aus(&mut self) {
        self.messung = None;
        if let Some(t) = &mut self.teile {
            t.tafel.messzeit(None);
        }
        for b in messung::zurueck() {
            self.befehl(&b.split(' ').map(String::from).collect::<Vec<_>>());
        }
        self.malweise();
    }
    /// One step back: a sheet, then the tool, then the choice, then the open row of houses.
    fn zurueck(&mut self) {
        // Whatever the left hand still holds is dropped as well.
        (self.links, self.gedrueckt) = (false, None);
        if let Some(t) = &mut self.teile {
            t.kamera.zieht = false;
        }
        if self.messung.is_some() {
            self.messung_aus();
            return self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Titel)));
        }
        if self.blatt == Some(Blatt::Titel) {
            return;
        }
        if self.blatt.is_some() {
            self.post.borrow_mut().push(Wunsch::Blatt(None));
            return;
        }
        if self.modus == Modus::Schau && self.wahl == Wahl::Nichts {
            if self.gruppe.take().is_none() {
                return;
            }
        }
        if self.modus == Modus::Zug && self.entwurf.zurueck() {
            return self.klick("swipe");
        }
        self.klick("swipe");
        (self.modus, self.wahl) = (Modus::Schau, Wahl::Nichts);
        self.linie.clear();
        self.pinsel.clear();
        self.dreh = None;
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    /// The last picture has been drawn: nothing moves any more, and nothing sounds.
    fn mach_feierabend(&mut self) {
        self.feierabend = true;
        if self.verstummt.is_some() {
            return;
        }
        self.verstummt = Some(std::time::Instant::now());
        for art in ["AudioStreamPlayer", "AudioStreamPlayer3D"] {
            for mut k in self.base().find_children_ex("*").type_(art).owned(false).done().iter_shared() {
                k.call("stop", &[]);
            }
        }
    }
    /// Wendelin has the last word, if somebody is there to hear it.
    fn gute_nacht(&mut self, gesichert: bool) -> bool {
        let sanft = self.sanft && (self.spur.is_none() || Os::singleton().has_feature("movie"));
        let vogt = self.vogt;
        let Some(a) = self.auftritt.as_mut().filter(|_| sanft && vogt) else { return false };
        a.abschied(gesichert);
        true
    }
    fn klick(&mut self, was: &str) {
        if was.is_empty() {
            return;
        }
        if let Some(t) = &mut self.teile {
            t.ton.klick(was, 0.5);
        } else if let Some(a) = &mut self.auftritt {
            a.klick(was, 0.5);
        }
    }
    fn wuensche(&mut self) {
        if self.schreibt.as_ref().is_some_and(|s| s.is_finished()) {
            self.warte_auf_sicherung();
        }
        self.vermessen(false);
        self.netz_pflegen();
        if self.vermesser.is_some() {
            return;
        }
        if let Some(um) = self.abschied {
            // The words stay long enough to be read, and nobody clicks any more.
            self.post.borrow_mut().clear();
            if self.uhr >= um {
                self.base().get_tree().quit();
            }
            return;
        }
        // Whoever thinks that long has thought better of it.
        self.frage.take_if(|f| self.uhr - f.1 > 7.);
        self.will.take_if(|f| self.uhr - f.1 > 7.);
        let mut alle: Vec<Wunsch> = self.post.borrow_mut().drain(..).collect();
        if self.uhr - self.blatt_seit < 0.4 {
            alle.retain(|w| !matches!(w, Wunsch::Laden(_) | Wunsch::Neu(_)));
        }
        let schon_gehoert = self.gleich.is_some();
        if let Some((w, noch)) = self.gleich.take() {
            if noch > 0 || !self.ist_vorgelesen() {
                self.gleich = Some((w, noch.saturating_sub(1)));
                return;
            }
            alle = vec![w];
        } else if let Some(w) = alle.iter().find(|w| matches!(w, Wunsch::Laden(_) | Wunsch::Weiter | Wunsch::Neu(_) | Wunsch::Messen(_) | Wunsch::Grafik(_))).cloned() {
            let mit_vorhang = self.sanft && !matches!(w, Wunsch::Grafik(_));
            if mit_vorhang {
                // Nobody waits for the town behind the title any more.
                self.umzug = None;
                self.vorhang_zu(matches!(w, Wunsch::Laden(_) | Wunsch::Weiter));
                self.lies_vor(&w);
            } else if let Some(t) = &mut self.teile {
                t.tafel.moment(
                    match w {
                        Wunsch::Neu(_) => "Wir packen den Wagen",
                        Wunsch::Messen(_) => "Messen",
                        // Every surface is made anew for it, on a small machine that takes a while.
                        Wunsch::Grafik(_) => "Wir mischen neue Farben",
                        _ => "Wir fegen kurz durch",
                    },
                    ("lage", "wartet"),
                );
            }
            profil::lademarke(&format!("KLICK {w:?}"));
            self.gleich = Some((w, 1));
            if !mit_vorhang {
                self.klick("knopf");
            }
            return;
        }
        // What needs a village waits for it.
        if self.teile.is_none() {
            use Wunsch::*;
            let (jetzt, dann) = alle.into_iter().partition(|w| {
                matches!(
                    w,
                    Laden(_)
                        | Neu(_)
                        | Weiter
                        | Messen(_)
                        | Blatt(_)
                        | Buch(_)
                        | BuchZurueck
                        | Wuerfeln
                        | Ende
                        | Fenster(_)
                        | Fortgeschritten
                        | Jahresblatt
                        | Vogt
                        | Zeichenfaden
                        | Kenner
                        | Ton(_)
                        | Musik(_)
                        | Stimmen(_)
                        | Schein
                        | Blut
                        | Beben
                        | Wischen
                        | Schrift(_)
                )
            });
            alle = jetzt;
            self.post.borrow_mut().extend::<Vec<_>>(dann);
        }
        if alle.is_empty() {
            return;
        }
        for w in alle {
            let mut laut = "knopf";
            match w {
                Wunsch::Tu(ref b) if self.fragt_nach(b) => laut = "tafelAuf",
                Wunsch::Tu(b) => {
                    let handel = matches!(b, Befehl::Kaufe { .. } | Befehl::Gebiet(_));
                    // At the market the order stands beside the button. Anywhere else it needs a word.
                    let bestellt = if let Befehl::Bestelle(x, n @ 1..) = b {
                        self.welt.bringt_wann(x).filter(|_| self.blatt != Some(Blatt::Markt)).map(|(tag, _)| texte::bestellt(x, n, tag.saturating_sub(self.welt.tag())))
                    } else {
                        None
                    };
                    let handel = handel || matches!(b, Befehl::Fuhre(_));
                    if matches!(b, Befehl::Bestelle(..)) {
                        tafel::bogen::schlage_vor(None);
                    }
                    // What was bought need not have a place of its own in the bar: say where it went.
                    let bestellt = bestellt.or(if let Befehl::Kaufe { ware, menge, .. } = b { Some(format!("+{menge} {}, ins Lager", ware.name())) } else { None });
                    let fuhre = matches!(b, Befehl::Fuhre(_)) && self.blatt != Some(Blatt::Markt);
                    let geht = self.welt.befehl(b);
                    let bestellt = bestellt
                        .or_else(|| self.welt.nachbarfuhre.da.as_ref().filter(|_| fuhre).map(|f| texte::fuhre_kommt(f.ware, f.menge, f.kommt.saturating_sub(self.welt.tag()))));
                    if let (Ok(()), Some(s), Some(t)) = (&geht, bestellt, &mut self.teile) {
                        t.tafel.rufe(&s, self.maus);
                    }
                    if let (Err(n), Some(t)) = (geht, &mut self.teile) {
                        t.tafel.rufe(texte::nein(n), self.maus);
                    }
                    laut = if geht.is_err() {
                        "fehler"
                    } else if handel {
                        "taler"
                    } else {
                        "knopf"
                    };
                }
                Wunsch::Abriss(id) => laut = self.abreissen(id),
                Wunsch::Modus(m) => {
                    self.modus = m;
                    // He has said his piece, and the good places may lie behind it.
                    if let (Modus::Bau(_), Some(t)) = (m, &mut self.teile) {
                        t.tafel.vogt_sagt = None;
                    }
                    self.gruppe = self.gruppe.filter(|&g| tafel::passt_ins_fach(m, g));
                    self.blatt = None;
                    self.dreh = None;
                    self.linie.clear();
                    self.entwurf = if m == Modus::Zug { zug::Entwurf::neu(&self.welt) } else { Default::default() };
                    // Whoever told of the danger stays, and shows that the order stands.
                    let bleibt = m == Modus::Wache && matches!(self.wahl, Wahl::Mensch(_));
                    if !bleibt && !matches!(m, Modus::Revier(_) | Modus::Versetzen(_) | Modus::Posten(_)) {
                        self.wahl = Wahl::Nichts;
                    }
                    if m == Modus::Zug && self.welt.ring_fehlt() {
                        continue; // The drawing announces itself when it arrives.
                    }
                }
                // The trail is already there, it only wants stones.
                Wunsch::BauHier(Art::Weg, o) => {
                    self.blatt = None;
                    let ziele: Vec<Ort> = self.welt.hauptstrasse().iter().flatten().copied().collect();
                    if self.pfad_bei(o, 6.) {
                        self.zeig_strecke(o);
                    } else if let Some(z) = self.welt.trasse(o, &ziele) {
                        self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
                        self.zeig_strecke(o);
                    } else {
                        (self.modus, self.wahl) = (Modus::Reihe(Art::Weg), Wahl::Nichts);
                        self.linie = vec![o];
                    }
                }
                Wunsch::Hauptstrasse => {
                    self.blatt = None;
                    let zuege = self.welt.hauptstrasse().to_vec();
                    let punkte: Vec<Ort> = zuege.iter().flatten().copied().collect();
                    if !punkte.is_empty() {
                        let mitte = [0, 1].map(|k| punkte.iter().map(|p| p[k]).sum::<f32>() / punkte.len() as f32);
                        let o = punkte.iter().copied().min_by(|a, b| abstand(*a, mitte).total_cmp(&abstand(*b, mitte))).unwrap();
                        self.strecke = Some(strecke::Strecke::neu(&self.welt, zuege, true));
                        self.zeig_strecke(o);
                    }
                }
                Wunsch::Strasse(d) => laut = self.lege_strasse(Some(d)),
                Wunsch::Rueckbau => {
                    let mut gut = false;
                    for z in self.strecke.take().map_or(vec![], |s| s.zuege) {
                        gut |= self.welt.befehl(Befehl::Rueckbau(z)).is_ok();
                    }
                    self.wahl = Wahl::Nichts;
                    laut = if gut { "stone" } else { "fehler" };
                }
                Wunsch::BauHier(Art::Mauer, o) => {
                    (self.modus, self.wahl) = (Modus::Zug, Wahl::Nichts);
                    self.entwurf = zug::Entwurf::neu(&self.welt);
                    self.entwurf.klick(&self.welt, o);
                }
                Wunsch::RingVorschlag => {
                    if self.entwurf.schlage_vor() {
                        laut = "entrollen";
                        self.blick_auf_ring();
                    } else {
                        laut = "fehler";
                    }
                }
                Wunsch::ZugZurueck => {
                    laut = "swipe";
                    if !self.entwurf.zurueck() {
                        self.modus = Modus::Schau;
                    }
                }
                Wunsch::ZugFertig => {
                    self.ziehe_mauer();
                    continue;
                }
                Wunsch::MauerWeg => laut = self.mauer_weg(),
                Wunsch::BauHier(a, o) if a.reihe() => {
                    (self.modus, self.wahl) = (Modus::Reihe(a), Wahl::Nichts);
                    self.linie = vec![o];
                }
                Wunsch::BauHier(a, o) => {
                    let (o, d, gut) = setze_hin(&self.welt, a, o);
                    if gut && self.welt.befehl(Befehl::Bau { art: a, ort: o, dreh: d }).is_ok() {
                        laut = "bauplatz";
                    } else {
                        laut = "fehler";
                    }
                    self.wahl = Wahl::Nichts;
                }
                Wunsch::Wahl(x) => {
                    self.zuhoeren(x);
                    self.wahl = x;
                    self.weglegen();
                    if x != Wahl::Nichts {
                        self.blatt = None;
                        self.zeig_hin(x);
                    }
                }
                Wunsch::Buch(s) => {
                    laut = if self.blatt == Some(Blatt::Hausbuch) { "seite" } else { "buchAuf" };
                    if self.blatt != Some(Blatt::Hausbuch) {
                        self.vor_dem_buch = Some((self.blatt, self.wahl));
                        self.buch.clear();
                    }
                    if self.buch.last() != Some(&s) {
                        self.buch.push(s);
                    }
                    (self.blatt, self.wahl, self.modus, self.gruppe) = (Some(Blatt::Hausbuch), Wahl::Nichts, Modus::Schau, None);
                    self.blatt_seit = self.uhr;
                }
                Wunsch::BuchZurueck => {
                    if self.buch.len() > 1 {
                        self.buch.pop();
                    }
                    laut = "seite";
                }
                // Whoever looked something up goes on where they were.
                Wunsch::Blatt(None) if self.blatt == Some(Blatt::Hausbuch) && self.vor_dem_buch.is_some() => {
                    (self.blatt, self.wahl) = self.vor_dem_buch.take().unwrap_or_default();
                    self.blatt_seit = self.uhr;
                    laut = "buchZu";
                }
                // The second click of a double click: the sheet is there already.
                Wunsch::Blatt(Some(b)) if self.blatt == Some(b) && b.vorn() => continue,
                Wunsch::Blatt(b) => {
                    laut = if self.blatt == Some(Blatt::Hausbuch) {
                        "buchZu"
                    } else if b.is_none() || b == self.blatt {
                        "tafelZu"
                    } else if b == Some(Blatt::Hausbuch) {
                        "buchAuf"
                    } else if matches!(b, Some(Blatt::Karte | Blatt::Tal)) {
                        "entrollen"
                    } else if self.blatt.is_some() && b.is_some_and(Blatt::vorn) {
                        "knopf"
                    } else {
                        "tafelAuf"
                    };
                    tafel::bogen::schlage_vor(None);
                    self.blatt_seit = self.uhr;
                    self.vor_dem_buch = None;
                    let spielt = self.spielt();
                    if let Some(t) = &mut self.teile {
                        t.tafel.ruf_weg();
                    }
                    if matches!(self.blatt, Some(Blatt::Titel | Blatt::Ende)) && b.is_some_and(Blatt::vorn) {
                        self.tempo = -1.;
                    }
                    // What opened from the pause goes back there.
                    let b = if b.is_none() && self.tempo >= 0. && self.blatt.is_some_and(Blatt::vorn) { Some(Blatt::Menue) } else { b };
                    self.blatt = if self.blatt == b { None } else { b };
                    if self.blatt == Some(Blatt::Tal) {
                        // Whoever has seen a village through a week knows the trade, unless he says otherwise.
                        let schon = || (0..=VORIGES).filter_map(kurz).any(|k| k.tag.is_some_and(|t| t + 1 >= KENNERTAG));
                        self.kenner = einstellung("spiel", "kenner").map_or_else(schon, |k| k > 0.5);
                    }
                    self.gruppe = self.gruppe.filter(|_| b.is_none());
                    if b == Some(Blatt::Titel) && spielt {
                        self.speichern(0);
                        self.abend = self.sanft;
                        // The evening comes down on the village as it is, and brings no weather of its own.
                        if let Some(t) = self.teile.as_mut().filter(|_| self.abend) {
                            t.natur.halte_wetter(Some(&self.welt));
                        }
                    }
                    if self.blatt.is_none() && self.tempo < 0. {
                        self.blatt = Some(Blatt::Titel);
                        self.tempo = 1.;
                    }
                    self.wahl = Wahl::Nichts;
                    self.modus = Modus::Schau;
                }
                Wunsch::Tempo(v) => (self.tempo, self.vor_der_nacht) = (v, None),
                Wunsch::Nachttempo => {
                    self.vor_der_nacht = Some(self.tempo).filter(|v| (1. ..2.).contains(v)).or(Some(1.));
                    self.tempo = 2.;
                    self.nachtfrage = self.welt.vorfall_offen().map(|v| v.id);
                    if let Some(t) = &mut self.teile {
                        t.tafel.vogt_sagt = None;
                    }
                }
                Wunsch::Luecke => {
                    if let (Some(o), Some(t)) = (self.welt.luecke(), &mut self.teile) {
                        t.kamera.springe(o[0], o[1]);
                        t.kamera.soll.weit = t.kamera.soll.weit.clamp(26., 44.);
                        t.kamera.soll.neig = t.kamera.soll.neig.max(0.85);
                    }
                    self.post.borrow_mut().push(Wunsch::Modus(Modus::Zug));
                    continue;
                }
                Wunsch::Schwenk(o) => {
                    if let Some(t) = &mut self.teile {
                        t.kamera.springe(o[0], o[1]);
                    }
                    continue;
                }
                // Close enough to tell the faces.
                Wunsch::Nah(o) => {
                    self.blatt = None;
                    if let Some(t) = &mut self.teile {
                        t.kamera.soll.weit = t.kamera.soll.weit.clamp(17., 27.);
                    }
                    self.suche(o);
                }
                Wunsch::Hin(o) => {
                    (self.blatt, self.wahl) = (None, Wahl::Nichts);
                    self.weglegen();
                    if let Some(t) = &mut self.teile {
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                // The panel stays open, there is still something to decide on it.
                Wunsch::Zeig(o) => {
                    if let Some(t) = &mut self.teile {
                        let o = t.truppe.feuer(&self.welt).map(|f| f.0).filter(|f| abstand(*f, o) < 20.).unwrap_or(o);
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                Wunsch::Speichern(i) => {
                    // Only the second click writes over another village.
                    let fremd = kurz(i).filter(|k| {
                        k.saat.map_or(k.name != self.welt.ortsname(), |s| s != self.welt.saat)
                            || k.kennung != self.welt.kennung
                            || k.jahr > self.welt.jahr() + 1
                            || k.tag.is_some_and(|t| t > self.welt.tag())
                    });
                    let gewarnt = self.sicher.take().is_some_and(|s| s.0 == i && self.uhr - s.1 < 7.);
                    if let Some(k) = fremd.filter(|_| !gewarnt) {
                        self.sicher = Some((i, self.uhr));
                        self.rufe(&format!("{}, {}, {} Leute. Noch ein Klick überschreibt das Dorf.", k.name, k.datum(), k.leute));
                        laut = "fehler";
                    } else if self.speichern(i) {
                        self.blatt = None;
                        self.rufe(&format!("{} liegt sicher auf Platz {i}.", self.welt.ortsname().to_string()));
                        laut = "seal";
                    } else {
                        self.rufe("Das ging nicht. Ist die Platte voll?");
                        laut = "fehler";
                    }
                }
                Wunsch::Laden(i) => self.laden(i),
                Wunsch::Weiter => {
                    // The latest that can still be read.
                    let da = self.zuletzt_gespielt();
                    let gut = self.gelesen.stand.as_ref().map(|s| s.0);
                    if let Some(i) = gut.or_else(|| da.iter().copied().find(|&i| lies_stand(i).is_some())).or(da.first().copied()) {
                        self.laden(i);
                    } else {
                        self.doch_nicht();
                    }
                }
                Wunsch::Neu(saat) => {
                    if self.spielt() && !self.vorbei {
                        self.speichern(0);
                    }
                    self.beiseite();
                    let p = profil::lade("Tal würfeln");
                    let mut welt = self.hole_neues(saat);
                    drop(p);
                    welt.kenner = self.kenner;
                    welt.kennung = (Time::singleton().get_unix_time_from_system() * 1000.) as u64;
                    // Every valley brings a name of its own; the menu changes it.
                    welt.name = texte::ORTE[((saat / 3 * 7 + saat % 3 * 5) % texte::ORTE.len() as u64) as usize].into();
                    self.beginne(welt, |_| ());
                }
                Wunsch::Kenner => {
                    self.kenner = !self.kenner;
                    merke("spiel", "kenner", self.kenner as u8 as f32);
                }
                Wunsch::Wuerfeln => {
                    // Seven steps on, still divisible: the gentle valley stays the first.
                    self.saat = (self.saat + 7 * ARTEN) % 3_000_000_000;
                    laut = "entrollen";
                }
                Wunsch::Ton(v) | Wunsch::Musik(v) | Wunsch::Stimmen(v) => {
                    let mut laut = ton::lautstaerken();
                    laut[match w {
                        Wunsch::Ton(_) => 0,
                        Wunsch::Musik(_) => 1,
                        _ => 2,
                    }] = v;
                    ["klang", "musik", "stimmen"].iter().zip(laut).for_each(|(n, l)| merke("ton", n, l));
                    self.einrichten();
                    if self.teile.is_none() {
                        // The opening is heard long before the town stands.
                        ton::pulte();
                    }
                    continue;
                }
                Wunsch::Schein => {
                    self.schein = !self.schein;
                    merke("bild", "schein", self.schein as u8 as f32);
                    if let Some(t) = &mut self.teile {
                        t.natur.gluehen(self.schein);
                    }
                }
                Wunsch::Messen(lang) => {
                    // The big town takes the place of the running one.
                    if self.spielt() && !self.speichern(0) {
                        self.rufe("Das Dorf ließ sich nicht sichern. Ist die Platte voll?");
                        continue;
                    }
                    let da = self.gelesen.neu.take().map(|n| n.1);
                    if let Some(w) = da.or_else(|| Welt::laden(&FileAccess::get_file_as_string(messung::DORF).to_string()).ok()) {
                        self.beginne(w, move |s| {
                            s.schaustadt = false;
                            s.messung = Some(messung::Messung::neu(lang));
                            if let Some(t) = &mut s.teile {
                                t.kamera.flug = 0.;
                                t.tafel.vogt_sagt = None;
                            }
                        });
                        // Until it is measured nobody plays in it either: whoever closes the window meanwhile keeps their own village.
                        self.schaustadt = self.messung.is_none();
                    } else {
                        self.doch_nicht();
                    }
                }
                Wunsch::Messdatei => messung::zeige_datei(),
                Wunsch::Jahresblatt => {
                    self.jahresblatt = !self.jahresblatt;
                    merke("spiel", "jahresblatt", self.jahresblatt as u8 as f32);
                }
                Wunsch::Zeichenfaden => {
                    self.zeichenfaden = !self.zeichenfaden;
                    zeichenfaden::setze(self.zeichenfaden);
                }
                Wunsch::Vogt => {
                    self.vogt = !self.vogt;
                    merke("spiel", "vogt", self.vogt as u8 as f32);
                }
                Wunsch::Burg => {
                    let b = &self.welt.bauten[0];
                    (self.blatt, self.wahl, self.modus) = (None, Wahl::Bau(b.id), Modus::Schau);
                    if let Some(t) = &mut self.teile {
                        t.kamera.heim(b.ort, b.dreh);
                    }
                }
                Wunsch::Wo(w) => {
                    self.kette = Some((w, 14.));
                    let mut orte: Vec<_> = self.welt.bauten.iter().filter(|b| b.lager[w] > 0).map(|b| (b.lager[w], b.id)).collect();
                    orte.sort_by(|a, b| b.cmp(a));
                    let jetzt = orte.iter().position(|o| self.wahl == Wahl::Bau(o.1)).map_or(0, |i| i + 1);
                    let Some(&(_, id)) = orte.get(jetzt % orte.len().max(1)) else {
                        self.klick("fehler");
                        continue;
                    };
                    self.blatt = None;
                    (self.wahl, self.modus) = (Wahl::Bau(id), Modus::Schau);
                    self.zeig_hin(self.wahl);
                }
                Wunsch::Blut => {
                    merke("bild", "blut", !will("blut") as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Beben => {
                    merke("bild", "beben", !will("beben") as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Wischen => {
                    merke("bild", "wischt_nah", !wischt_nah() as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Schrift(i) => {
                    self.schrift = i;
                    merke("bild", "schrift", i as f32);
                    self.auf_dem_tisch(|t| t.schrift(i));
                }
                Wunsch::Grafik(i) => {
                    self.grafik = i;
                    merke("bild", "grafik", i as f32);
                    self.malweise();
                }
                Wunsch::Fenster(i) => {
                    self.stelle_fenster(i);
                    merke("bild", "fenster", i as f32);
                }
                Wunsch::Fortgeschritten => self.fortgeschritten = !self.fortgeschritten,
                Wunsch::Ende => {
                    // From the title there is nothing left to save.
                    if !self.spielt() {
                        if !self.gute_nacht(false) {
                            self.mach_feierabend();
                            self.base().get_tree().quit();
                        }
                        return;
                    }
                    if self.speichern(0) || self.sicher.take().is_some_and(|s| s.0 == 0 && self.uhr - s.1 < 7.) {
                        if self.gute_nacht(true) {
                            return;
                        }
                        self.abschied = Some(self.uhr + 1.4);
                        if let Some(t) = &mut self.teile {
                            t.tafel.moment("Dein Dorf ist gesichert", ("knopf", "speichern"));
                        }
                        self.klick("seal");
                        return;
                    }
                    self.sicher = Some((0, self.uhr));
                    self.rufe("Ich konnte das Dorf nicht sichern. Noch ein Klick beendet das Spiel ohne Sicherung.");
                    laut = "fehler";
                }
                Wunsch::Gruppe(g) => {
                    self.gruppe = g;
                    if g.is_some() {
                        self.wahl = Wahl::Nichts;
                    }
                    if let Some(m) = g.and_then(|g| tafel::vorwahl(&self.welt, g)) {
                        self.post.borrow_mut().push(Wunsch::Modus(m));
                        continue;
                    }
                    self.weglegen();
                }
                Wunsch::Nachlesen(leute) => {
                    laut = "seite";
                    if let Some(t) = &mut self.teile {
                        t.tafel.aushang.blaettern(leute);
                    }
                }
                Wunsch::Vorschlag(x, n) => {
                    tafel::bogen::schlage_vor(Some((x, tafel::bogen::reicht(&self.welt, x, n))));
                    if self.blatt != Some(Blatt::Markt) {
                        (self.blatt, self.blatt_seit, self.vor_dem_buch) = (Some(Blatt::Markt), self.uhr, None);
                        (self.wahl, self.modus, self.gruppe) = (Wahl::Nichts, Modus::Schau, None);
                        laut = "tafelAuf";
                    }
                }
                Wunsch::Nachlese => {
                    // Under an open sheet nobody would see it.
                    self.blatt = None;
                    if let Some(t) = &mut self.teile {
                        t.tafel.aushang.nachlesen();
                    }
                }
                Wunsch::Bodenschau => {
                    // The ground lies behind the open sheet.
                    self.bodenschau = !self.bodenschau || self.blatt.is_some();
                    self.blatt = None;
                }
                Wunsch::Rat => self.raten(),
                Wunsch::Sag(t) if t.is_empty() => {}
                Wunsch::Sag(t) => self.rufe(&t),
                Wunsch::Name(n) => {
                    let _ = self.welt.befehl(Befehl::Name(n));
                    continue;
                }
                Wunsch::Einstellen(id) => {
                    self.einstellen(id);
                    continue;
                }
                Wunsch::Besiedeln(g) => {
                    (self.modus, self.wahl, self.blatt) = (Modus::Bau(Art::Vorposten), Wahl::Nichts, None);
                    if let Some(t) = &mut self.teile {
                        let m = self.welt.land.gebiete[g].mitte;
                        // Where a post can really stand, near the middle.
                        let o = (0..400)
                            .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 2.))
                            .map(|(a, l)| [m[0] + l * a.sin(), m[1] + l * a.cos()])
                            .find(|&o| self.welt.pruefe(Art::Vorposten, o, 0.).is_ok())
                            .unwrap_or(m);
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                Wunsch::Erobern(g) => {
                    let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
                    if let Some(o) = self.welt.land.gebiete[g].lager {
                        let _ = self.welt.befehl(Befehl::Wache(ids, Some(o)));
                        (self.wahl, self.blatt, self.ziel) = (Wahl::Nichts, None, Some((o, self.uhr)));
                        self.rufe("Die Wachen ziehen los. Zu Fuß, das dauert.");
                        if let Some(t) = &mut self.teile {
                            t.kamera.springe(o[0], o[1]);
                        }
                        laut = "command";
                    }
                }
                Wunsch::Gelesen => {
                    if let Some(t) = &mut self.teile {
                        t.tafel.vogt_sagt = None;
                    }
                }
            }
            if !schon_gehoert {
                self.klick(laut);
            }
        }
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    fn zeig_hin(&mut self, w: Wahl) {
        let nah = self.teile.as_ref().is_some_and(|t| t.kamera.soll.weit < 24.);
        let ort = match w {
            // Close by one wants to see the door and who works there, not the roof.
            Wahl::Bau(id) => self.welt.bau(id).map(|b| if nah && b.art != Art::Fischer { [(b.tuer()[0] + b.ort[0]) / 2., (b.tuer()[1] + b.ort[1]) / 2.] } else { b.ort }),
            Wahl::Mensch(id) => self.welt.wer(id).map(|m| m.ort),
            Wahl::Gebiet(i) => Some(self.welt.land.gebiete[i].mitte),
            Wahl::Ader(i) => Some(self.welt.adern[i].ort),
            _ => None,
        };
        if let (Wahl::Mensch(_), Some(o)) = (w, ort) {
            // Not out of the beams of the gate.
            if let Some(t) = self.teile.as_mut().filter(|_| abstand(o, self.welt.bauten[0].tuer()) < 7.) {
                t.kamera.soll.weit = t.kamera.soll.weit.max(15.);
            }
            return self.suche(o);
        }
        if let (Some(o), Some(t)) = (ort, &mut self.teile) {
            if abstand(o, [t.kamera.soll.x, t.kamera.soll.z]) > t.kamera.soll.weit * 0.45 {
                t.kamera.springe(o[0], o[1]);
                // Coming from a close look at a face, the eye would stand inside the walls of a big house.
                if let Wahl::Bau(id) = w {
                    let m = self.welt.bau(id).map_or([0.; 2], |b| b.mass());
                    t.kamera.soll.weit = t.kamera.soll.weit.max(1.5 * m[0].max(m[1]));
                }
            }
        }
    }
    /// Sounds and words for what just happened.
    fn neuigkeiten(&mut self, t: &mut Teile) {
        let n = (self.welt.gemeldet - self.gemeldet).min(self.welt.meldungen.len() as u64) as usize;
        self.gemeldet = self.welt.gemeldet;
        // Once the thing stands there as a site he talks of the site.
        if let Some(a) = self.auftrag.filter(|a| self.welt.bauten.iter().any(|b| b.art == *a)) {
            self.auftrag = None;
            t.tafel.vogt_sagt = texte::baustelle(&self.welt, Some(a)).filter(|_| self.vogt).map(|t| (Spruch::Baustelle(a, t), 14.));
            if let Some(b) = self.welt.bauten.iter().rev().find(|b| b.art == a).filter(|b| t.tafel.vogt_sagt.is_some() && !frei_im_bild(t, &self.welt, b.ort)) {
                t.kamera.springe(b.ort[0], b.ort[1]);
            }
            t.tafel.sofort();
        }
        for m in self.welt.meldungen.iter().skip(self.welt.meldungen.len() - n) {
            let p = Vector3::new(m.ort[0], 3., m.ort[1]);
            match &m.was {
                // What the thalers are enough for now he says once, like a new trade.
                Was::Neu(a) | Was::Bezahlbar(a) => {
                    t.ton.klick("tafelAuf", 0.37);
                    let a = texte::grundlage(&self.welt, *a);
                    self.auftrag = Some(a);
                    if self.vogt {
                        t.tafel.vogt_sagt = Some((Spruch::Neu(a), 45.));
                    }
                }
                Was::Vorfall(was, _) => {
                    use regeln::vorfall::Sache as S;
                    let (was, laut) = match was {
                        S::Fremder(_) | S::Nachbar => ("dog", 0.4),
                        S::Herold => ("rider", 0.5),
                        S::Fund => ("taler", 0.45),
                        S::Hochzeit | S::Wette | S::Lagerfeuer => ("hurray", 0.4),
                        _ => ("tafelAuf", 0.4),
                    };
                    t.ton.klick(was, laut);
                }
                Was::Szene(..) => t.ton.klick("seite", 0.27),
                Was::Bitte(_) => t.ton.klick("knock", 0.32),
                Was::Zuzug(..) => t.ton.bei("wheel", p, 0.33),
                Was::Fertig(a) => {
                    t.ton.bei("hammer", p, 0.36);
                    // What he said about the site is over with it.
                    t.tafel.vogt_sagt.take_if(|(s, _)| matches!(s, Spruch::Baustelle(art, _) if art == a));
                }
                Was::Rang(_) | Was::Frei | Was::Ernte(Ware::Korn, _) => {
                    let ernte = matches!(m.was, Was::Ernte(..));
                    // Only the first corn is a moment. Later it is just harvest.
                    if ernte && self.welt.geschichte.gemacht[Ware::Korn as usize] > 0 {
                        continue;
                    }
                    t.ton.klick("cheer", 0.5);
                    if let Some(s) = texte::moment(&m.was).filter(|_| self.vogt) {
                        t.tafel.vogt_sagt = Some((Spruch::Freude(s), 14.));
                    }
                    // Whoever is just building or reading is not carried away.
                    if self.modus == Modus::Schau && self.wahl == Wahl::Nichts && self.blatt.is_none() && self.bilder.is_none() {
                        self.moment = 6.;
                        t.kamera.springe(m.ort[0], m.ort[1]);
                    }
                }
                Was::Kirche(_) | Was::Meister(_, 1) => t.ton.bei("hurray", p, 0.5),
                Was::Vieh(_, 0..=3) => t.ton.bei("cow", p, 0.6),
                Was::Meister(_, 0) => t.ton.bei("wheel", p, 0.6),
                Was::Reichstag => t.ton.klick("cheer", 0.5),
                Was::Raeuber(_) => {
                    t.ton.klick("horn", 0.8);
                    t.ton.sturmglocke();
                }
                Was::Fehde(_, k) => {
                    use regeln::fehde::Kunde as K;
                    match k {
                        K::Brief => t.ton.bei("seal", p, 0.45),
                        K::Lager(_) | K::Sturm => t.ton.klick("horn", 0.8),
                        K::Helfer => t.ton.klick("rider", 0.4),
                        K::Sieg | K::Friede => t.ton.klick("cheer", 0.5),
                        K::Besiegt => t.ton.klick("bell", 0.5),
                        K::Loesegeld(_) | K::Suehne(_) => t.ton.bei("coins", p, 0.7),
                        K::Hungrig => {}
                    }
                }
                Was::Jahr(_) => self.neues_jahr = true,
                Was::Haendler(_) => t.ton.bei("rider", p, 0.38),
                Was::Auftrag(_, 1) => t.ton.klick("seal", 0.35),
                Was::Verkauf(..) | Was::Standgeld(_) => t.ton.bei("taler", p, 0.33),
                Was::Tot(..) => t.ton.klick("bell", 0.6),
                Was::Ring(_) => t.ton.klick("cheer", 0.6),
                Was::Bruch(_) => t.ton.bei("thud", p, 1.),
                Was::Abgezogen(_) | Was::Umgekehrt(..) => t.ton.klick("hurray", 0.5),
                Was::Erwischt(..) => t.ton.bei("alarmdog", p, 1.),
                _ => {}
            }
        }
    }
    fn flaechen(&mut self, t: &mut Teile) {
        t.natur.flaechen(&flaechen(&self.welt));
    }
    /// The parts for one piece of work. Give them back; if the work breaks off they come back by themselves.
    fn leihe(&mut self) -> Option<heil::Leihe<Teile>> {
        self.fundbuero.leihe(&mut self.teile)
    }
    /// Over to somebody, so that nothing stands before them.
    fn suche(&mut self, o: Ort) {
        let Some(mut t) = self.leihe() else { return };
        let von = Vector3::new(o[0], self.welt.boden_hoehe(o).max(0.) + 1.1, o[1]);
        let weit = t.kamera.soll.weit;
        let neig = t.kamera.freier_blick(|r| self.durch(&t, von, r, false).0 > weit);
        t.kamera.hin_zu(o, neig);
        self.teile = t.zurueck();
    }
    /// The first house on a line. The block of each sorts out most, then the walls and roofs themselves count.
    fn durch(&self, t: &Teile, a: Vector3, r: Vector3, felder: bool) -> (f32, Option<u32>) {
        let mut haus = (f32::MAX, None);
        let mut reihe = vec![];
        for b in &self.welt.bauten {
            let form = t.haeuser.alle.get(&b.id);
            // Corn hides nobody.
            if !felder && (form.is_none() || matches!(b.art, Art::Acker | Art::Weide)) {
                continue;
            }
            let m = b.art.plan().mass;
            let h = form.map_or(1., |h| h.plan.bau.hoehe) + 1.;
            let u = Vector3::new(b.ort[0], self.welt.land.y(b.ort) - 0.4, b.ort[1]);
            let (s, c) = b.dreh.sin_cos();
            let lok = |v: Vector3| Vector3::new(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
            let (o, d) = (lok(a - u), lok(r));
            let (mut t0, mut t1) = (0f32, 500f32);
            let rand = if form.is_some() { 1.5 } else { 0. };
            for (o, d, lo, hi) in [(o.x, d.x, -m[0] / 2. - rand, m[0] / 2. + rand), (o.y, d.y, 0., h), (o.z, d.z, -m[1] / 2. - rand, m[1] / 2. + rand)] {
                let (p, q) = ((lo - o) / d, (hi - o) / d);
                (t0, t1) = (t0.max(p.min(q)), t1.min(p.max(q)));
            }
            if t0 < t1 {
                reihe.push((t0, b, form));
            }
        }
        // The nearest block first: behind a wall that was hit nothing needs to be looked at.
        reihe.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t0, b, form) in reihe {
            if t0 >= haus.0 {
                break;
            }
            let wo = match form {
                Some(h) => h.trifft(a, r, if b.stufe > 0 { b.fortschritt.max(0.001) } else { b.fortschritt }),
                None => Some(t0),
            };
            if let Some(w) = wo.filter(|w| *w < haus.0) {
                haus = (w, Some(b.id));
            }
        }
        haus
    }
    /// Which person or house is under the mouse.
    fn treffer(&self, t: &Teile) -> Wahl {
        let blase = |b: &&(Vector2, f32, u32)| (self.maus.x - b.0.x).abs() < b.1 * 0.5 && (0. ..b.1).contains(&(b.0.y - self.maus.y));
        if let Some(b) = self.blasen.iter().filter(blase).min_by(|a, b| (a.0.x - self.maus.x).abs().total_cmp(&(b.0.x - self.maus.x).abs())) {
            return Wahl::Mensch(b.2);
        }
        let k = &t.kamera.knoten;
        let auge = k.get_position();
        let durch = |a, r, felder| self.durch(t, a, r, felder);
        // While the horn blows, both sides are outlined through the roofs, and what one sees one can point at.
        let horn = self.welt.gefecht();
        let kampf = |m: &regeln::Mensch| self.welt.gehoerter_dieb(m) || horn && m.drin.is_none() && (matches!(m.rolle, Rolle::Raeuber(_)) || self.welt.ist_wache(m));
        let nah = self
            .welt
            .leute
            .iter()
            .filter_map(|m| {
                let p = t.leute.ort(m.id)? + Vector3::new(0., 0.95, 0.);
                // Beside the eye the projection blows up, such a person is not on the screen.
                if !k.is_position_in_frustum(p) || p.distance_to(auge) > 95. {
                    return None;
                }
                let halb = (k.unproject_position(p + Vector3::new(0., 0.85, 0.)) - k.unproject_position(p)).length().max(11.);
                let d = (k.unproject_position(p) - self.maus) / Vector2::new(halb * 0.62, halb * 1.1);
                // Whoever stands behind a roof is not what one points at.
                let frei = || {
                    let r = p - auge;
                    durch(auge, formen::richtung(r, Vector3::UP), false).0 > r.length()
                };
                // In the corn half of somebody is hidden, there a near miss counts too.
                let feld = || self.welt.bauten.iter().any(|b| matches!(b.art, Art::Acker | Art::Weide) && b.drin(m.ort, 0.));
                let d = d.length();
                (d < 1.6 && (d < 1. || feld() || matches!(m.rolle, Rolle::Raeuber(_)) && kampf(m)) && (kampf(m) || frei())).then_some((d, m.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = nah {
            return Wahl::Mensch(id);
        }
        // Ox and covered wagon belong to the dealer who drives them.
        let wagen = self
            .welt
            .leute
            .iter()
            .filter(|m| matches!(m.rolle, Rolle::Haendler(_)))
            .filter_map(|m| m.zug.map(|z| (m.id, z)))
            .flat_map(|(id, z)| z.into_iter().zip([1.1f32, 1.7]).map(move |(o, r)| (id, o, r)));
        let getroffen = wagen
            .filter_map(|(id, o, r)| {
                let p = Vector3::new(o[0], self.welt.land.y(o) + 1., o[1]);
                if !k.is_position_in_frustum(p) || p.distance_to(auge) > 140. {
                    return None;
                }
                let halb = (k.unproject_position(p + Vector3::new(0., r, 0.)) - k.unproject_position(p)).length().max(12.);
                let d = (k.unproject_position(p) - self.maus).length();
                let s = p - auge;
                (d < halb && durch(auge, formen::richtung(s, Vector3::UP), false).0 > s.length() - r).then_some((d, id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = getroffen {
            return Wahl::Mensch(id);
        }
        let haus = durch(k.project_ray_origin(self.maus), k.project_ray_normal(self.maus), true);
        let boden = self.unter.map_or(f32::MAX, |u| u.distance_to(auge));
        if let Some(id) = haus.1.filter(|_| haus.0 < boden + 1.) {
            return Wahl::Bau(id);
        }
        let Some(u) = self.unter else { return Wahl::Nichts };
        let o = [u.x, u.z];
        // The yard belongs to the house, and so does a site where nothing stands yet.
        let hof = self.welt.bauten.iter().find(|b| {
            let (m, (s, c)) = (b.art.plan().mass, b.dreh.sin_cos());
            let (x, z) = (o[0] - b.ort[0], o[1] - b.ort[1]);
            (x * c - z * s).abs() < m[0] / 2. && (x * s + z * c).abs() < m[1] / 2.
        });
        if let Some(b) = hof {
            return Wahl::Bau(b.id);
        }
        if let Some(i) = self.welt.ader_bei(o).filter(|&i| abstand(self.welt.adern[i].ort, o) < 3.5) {
            return Wahl::Ader(i);
        }
        let g = self.welt.land.gebiet(o);
        if !self.welt.land.gebiete[g].eigen {
            return Wahl::Gebiet(g);
        }
        Wahl::Platz(o)
    }
    /// The mouse says what a click would do.
    fn zeigen(&mut self, t: &mut Teile) {
        let zieht = t.kamera.zieht && Input::singleton().is_mouse_button_pressed(MouseButton::LEFT);
        // Over a panel the hand holds nothing.
        let frei =
            self.blatt.is_none() && self.bilder.is_none() && self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none()) && !t.tafel.auf_leiste(self.maus);
        let (name, x, y) = match self.modus {
            _ if zieht => ("greifen", 16., 16.),
            _ if !frei && self.gedrueckt.is_none() => ("hand", 3., 3.),
            Modus::Bau(a) => match self.gedrueckt.or(self.unter.map(|u| [u.x, u.z])) {
                Some(o) if !self.hand(a, o).2 => ("nein", 16., 16.),
                _ => ("bauen", 6., 11.),
            },
            Modus::Zug if self.unter.is_some_and(|u| self.entwurf.greifbar([u.x, u.z])) => ("greifen", 16., 16.),
            Modus::Reihe(_) | Modus::Zug => ("bauen", 6., 11.),
            Modus::Schau if self.auf_strecke() => ("bauen", 6., 11.),
            Modus::Abriss => ("axt", 5., 6.),
            Modus::Schau | Modus::Wache | Modus::Posten(_) if t.truppe.faehnchen_bei(&t.kamera.knoten, self.maus).is_some() => ("greifen", 16., 16.),
            Modus::Wache | Modus::Posten(_) => ("schwert", 3., 3.),
            Modus::Schau if self.schild.iter().any(|s| (s.1 - self.maus).length() < 40.) => ("schwert", 3., 3.),
            // A robber under the mouse is somebody to go for.
            Modus::Schau if self.welt.gefecht() && matches!(self.treffer(t), Wahl::Mensch(id) if self.welt.wer(id).is_some_and(|m| matches!(m.rolle, Rolle::Raeuber(_)))) => {
                ("schwert", 3., 3.)
            }
            _ => ("hand", 3., 3.),
        };
        // What the mouse passes over shows a sign, a click looks for itself. While the mouse rests a few times a second is enough.
        let maus = std::mem::replace(&mut self.zuletzt, self.maus);
        if name != "hand" || self.blatt.is_some() {
            self.ueber = None;
        } else if maus != self.maus || self.bildzahl % 6 == 0 {
            self.ueber = if let Wahl::Bau(b) = self.treffer(t) { Some(b) } else { None };
        }
        let hand = match self.modus {
            _ if !frei || zieht => tafel::Hand::Leer,
            Modus::Bau(a) => {
                let ort = self.gedrueckt.or(self.unter.map(|u| [u.x, u.z]));
                let nein = ort.map(|o| self.hand(a, o)).filter(|h| !h.2).map(|(o, d, _)| {
                    if a.anbau() && self.plaetze.is_empty() && self.plaetze_fuer.1 != 0 {
                        texte::kein_platz(&self.welt, a)
                    } else {
                        self.welt
                            .pruefe(a, o, d)
                            .err()
                            .map_or("Hier passt es nicht".into(), |n| texte::zu_weit(a).filter(|_| n == regeln::bauen::Nein::ZuWeit).unwrap_or_else(|| texte::nein(n).into()))
                    }
                });
                let ernte = ort.filter(|_| a == Art::Acker && nein.is_none()).map(|o| self.welt.garben(self.hand(a, o).0).round() as u16);
                tafel::Hand::Preis(self.preis(a, 1), nein, ernte)
            }
            _ if self.pinsel.len() > 1 => strecke::hand(&self.welt, &self.welt.freihand(&self.pinsel)),
            Modus::Reihe(Art::Weg) => match self.vorschau() {
                Some(z) => strecke::hand(&self.welt, &z),
                None => tafel::Hand::Leer,
            },
            Modus::Schau if self.auf_strecke() && matches!(self.treffer(t), Wahl::Platz(_) | Wahl::Mensch(_)) => {
                self.strecke.as_ref().map_or(tafel::Hand::Leer, |s| match s.angebot.hand() {
                    // The card beside the stretch says already what is in the way.
                    tafel::Hand::Strasse(m, preis, wie, _) if m > 0 => tafel::Hand::Strasse(m, preis, wie, None),
                    h => h,
                })
            }
            Modus::Reihe(a) => {
                let (mut n, mut nein) = (1, None);
                if let (Some(&l), Some(u)) = (self.linie.last(), self.unter) {
                    n = 0;
                    for p in self.welt.reihe(a, &[l, [u.x, u.z]]) {
                        match self.welt.pruefe(a, p.0, p.1) {
                            Ok(_) => n += 1,
                            Err(e) => nein = Some(texte::nein(e).to_string()),
                        }
                    }
                }
                tafel::Hand::Preis(self.preis(a, n), nein, None)
            }
            Modus::Zug if !self.entwurf.bereit || self.entwurf.greift.is_some() || self.entwurf.zug.as_ref().is_some_and(|z| z.nein.is_some()) => {
                let s = self.entwurf.stand(&self.welt);
                if s.meter > 0 { tafel::Hand::Zug(s) } else { tafel::Hand::Leer }
            }
            Modus::Versetzen(m) => tafel::Hand::Kopf(m),
            Modus::Abriss => match self.treffer(t) {
                Wahl::Bau(id) if self.welt.reissbar(id) => tafel::Hand::Abriss(id, self.frage.is_some_and(|f| f.0 == id)),
                _ => tafel::Hand::Leer,
            },
            Modus::Schau => self.umsetzbar().map_or(tafel::Hand::Leer, |(m, b, voll)| tafel::Hand::Umsetzen(m, b, voll)),
            _ => tafel::Hand::Leer,
        };
        t.tafel.halte(&self.welt, &hand, self.maus);
        if self.modus == Modus::Zug && self.entwurf.entrollt() {
            t.ton.klick("entrollen", 0.5);
            self.ring_ins_bild(&mut t.kamera);
        }
        let leiste = (self.modus == Modus::Zug && self.blatt.is_none()).then(|| self.entwurf.stand(&self.welt));
        t.tafel.zugleiste(leiste.as_ref());
        if name == self.zeiger {
            return;
        }
        self.zeiger = name;
        if let Some(b) = formen::lade::<Texture2D>(&format!("res://tafel/zeiger/{name}_32.png")) {
            Input::singleton().set_custom_mouse_cursor_ex(&b).hotspot(Vector2::new(x, y)).done();
            // Over buttons it stays the same painted hand.
            if let Some(h) = formen::lade::<Texture2D>("res://tafel/zeiger/hand_32.png") {
                Input::singleton().set_custom_mouse_cursor_ex(&h).shape(input::CursorShape::POINTING_HAND).hotspot(Vector2::new(3., 3.)).done();
            }
        }
    }
    /// What so many pieces cost, and what of it is not there.
    fn preis(&self, a: Art, n: u16) -> Vec<(u8, u16, bool)> {
        if n == 0 {
            return vec![];
        }
        let preis = regeln::ring::kosten(a, self.welt.neue_stufe()).map_or(a.plan().preis, |k| k.0);
        let taler = (a.taler() > 0).then_some((u8::MAX, a.taler() as u16, false));
        preis.iter().map(|&(w, k)| (w as u8, k * n, self.welt.gezaehlt(w)[0] < (k * n) as u32)).chain(taler).collect()
    }
    /// Two fingers on a trackpad. A swipe belongs to where it began, and so does what still rolls on when the fingers are off:
    /// a list that closes does not push the valley along, and the valley does not turn pages.
    fn geste(&mut self, e: Gd<InputEvent>) {
        let hier = self.blatt.is_none() && self.bilder.is_none() && !self.ueber_tafel();
        let welt = self.wischt.filter(|w| w.0.elapsed().as_millis() < 200).map_or(hier, |w| w.1);
        self.wischt = Some((std::time::Instant::now(), welt));
        if welt
            && self.blatt.is_none()
            && let Some(t) = &mut self.teile
        {
            t.kamera.ereignis(&e, self.unter, false);
        }
        if (welt || hier)
            && let Some(mut v) = self.base().get_viewport()
        {
            v.set_input_as_handled();
        }
    }
    fn eingabe(&mut self, e: Gd<InputEvent>) {
        // Whoever rolls a list means the list: Godot hands on every turn of the wheel the list had no use for.
        let rad = e
            .clone()
            .try_cast::<InputEventMouseButton>()
            .is_ok_and(|b| matches!(b.get_button_index(), MouseButton::WHEEL_UP | MouseButton::WHEEL_DOWN | MouseButton::WHEEL_LEFT | MouseButton::WHEEL_RIGHT));
        if e.clone().try_cast::<InputEventGesture>().is_ok() || rad && (self.blatt.is_some() || self.ueber_tafel()) {
            return;
        }
        // A click belongs to where it went down; letting go over the world does not count.
        if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() {
            self.vermessen(true);
            // A tap on a trackpad arrives together with the way there: the spot is the one under the mouse now, not the one of the last picture.
            if let Some(t) = &self.teile {
                self.unter = t.kamera.boden(&self.welt, self.maus);
            }
            if b.is_pressed() && b.get_button_index() == MouseButton::LEFT {
                self.blatt_geschlossen = self.blatt.is_some();
            }
            // Beside an open sheet the click closes it and counts, only the title stays in front.
            let vorn = self.blatt.is_some_and(|b| matches!(b, Blatt::Titel | Blatt::Ende) || b.vorn());
            if self.blatt.is_some() && !vorn && self.bilder.is_none() && b.is_pressed() && matches!(b.get_button_index(), MouseButton::LEFT | MouseButton::RIGHT) {
                // Out of the pause it only goes back to the game: whoever closes it did not mean what stands behind.
                let pause = self.blatt == Some(Blatt::Menue);
                let buch = self.blatt == Some(Blatt::Hausbuch);
                (self.blatt, self.wahl) = (None, Wahl::Nichts);
                self.klick(if buch { "buchZu" } else { "tafelZu" });
                if pause {
                    (self.links, self.rechts) = (false, false);
                    return;
                }
            }
            let welt = self.bilder.is_none() && self.blatt.is_none();
            match (b.get_button_index(), b.is_pressed()) {
                (MouseButton::LEFT, true) => self.links = welt,
                (MouseButton::RIGHT, true) => self.rechts = welt,
                (MouseButton::LEFT, false) if !std::mem::take(&mut self.links) => {
                    self.gedrueckt = None;
                    if let Some(t) = &mut self.teile {
                        t.kamera.zieht = false;
                    }
                    return;
                }
                (MouseButton::RIGHT, false) if !std::mem::take(&mut self.rechts) => return,
                _ => {}
            }
        }
        if self.bilder.is_some() || self.blatt.is_some_and(|b| b == Blatt::Titel || b.vorn()) {
            return;
        }
        let malt = matches!(self.modus, Modus::Bau(_) | Modus::Reihe(_) | Modus::Revier(_)) && self.gedrueckt.is_some() || !self.pinsel.is_empty() || self.entwurf.greift.is_some();
        let unter = self.unter;
        let Some(t) = &mut self.teile else { return };
        t.kamera.ereignis(&e, unter, malt);
        let zieht = t.kamera.zieht;
        if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
            // Holding the button and moving turns the house towards the mouse.
            if let (Some(p), Some(u), true) = (self.gedrueckt, unter, m.get_button_mask().is_set(MouseButtonMask::LEFT)) {
                if matches!(self.modus, Modus::Bau(_)) && abstand(p, [u.x, u.z]) > 2.2 {
                    self.dreh = Some((u.x - p[0]).atan2(u.z - p[1]));
                }
            }
            if let (Some(l), Some(u)) = (self.pinsel.last(), unter) {
                if abstand(*l, [u.x, u.z]) > 0.8 {
                    self.pinsel.push([u.x, u.z]);
                }
            }
            return;
        }
        let Ok(b) = e.try_cast::<InputEventMouseButton>() else { return };
        let ort = unter.map(|u| [u.x, u.z]);
        match (b.get_button_index(), b.is_pressed()) {
            (MouseButton::LEFT, true) => {
                if matches!(self.modus, Modus::Bau(_) | Modus::Reihe(_) | Modus::Revier(_)) {
                    self.gedrueckt = ort;
                }
                if let (Modus::Zug, Some(o)) = (self.modus, ort) {
                    self.entwurf.fasse(o);
                }
                let strasse = self.modus == Modus::Reihe(Art::Weg) || self.modus == Modus::Schau && self.auf_strecke();
                if let Some(o) = ort.filter(|_| strasse) {
                    self.pinsel = vec![o];
                }
                if let (Modus::Reihe(_), Some(o)) = (self.modus, ort.filter(|_| !strasse)) {
                    if self.linie.is_empty() {
                        self.linie.push(o);
                    }
                }
            }
            (MouseButton::LEFT, false) => {
                let gedrueckt = self.gedrueckt.take();
                self.los(gedrueckt, ort, zieht);
            }
            (MouseButton::RIGHT, false) if !zieht && !self.befiehl(ort) => self.zurueck(),
            _ => {}
        }
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    /// Whether the mouse is on a panel. The slips above the houses belong to the world.
    fn ueber_tafel(&self) -> bool {
        let Some(k) = self.base().get_viewport().and_then(|v| v.gui_get_hovered_control()) else { return false };
        self.teile.as_ref().is_none_or(|t| !t.tafel.schwebe.is_ancestor_of(&k) && !t.tafel.platz.is_ancestor_of(&k))
    }
    /// Right click with somebody chosen: a guard goes there, everybody else works there.
    fn befiehl(&mut self, ort: Option<Ort>) -> bool {
        // Pointed at a robber it is an attack, not a walk.
        if matches!(self.modus, Modus::Schau | Modus::Wache)
            && let Some(z) = self.feind_unter_maus()
        {
            return self.angreifen(z);
        }
        // A tower in the choice sends its own guards.
        if let (Modus::Schau, Wahl::Bau(id), Some(o)) = (self.modus, self.wahl, ort) {
            if self.welt.bau(id).is_some_and(|b| b.art == Art::Wachturm && b.fertig()) && self.welt.haende(id) > 0 {
                self.stelle_auf(id, o);
                return true;
            }
        }
        let (Modus::Schau, Wahl::Mensch(id), Some(o)) = (self.modus, self.wahl, ort) else { return false };
        let Some(m) = self.welt.wer(id).filter(|m| m.rolle == Rolle::Dorf && m.tauglich()) else { return false };
        if self.welt.ist_wache(m) {
            self.schicke(vec![id], o);
            return true;
        }
        let Some(t) = self.leihe() else { return false };
        let wahl = self.treffer(&t);
        self.teile = t.zurueck();
        let Wahl::Bau(b) = wahl else { return false };
        if self.welt.bau(b).is_none_or(|b| b.stellen() == 0) {
            return false;
        }
        self.setze_um(id, b);
        true
    }
    /// The robber the mouse points at, or the one a step beside it: they do not stand still.
    fn feind_unter_maus(&mut self) -> Option<u32> {
        let t = self.leihe()?;
        let wahl = self.treffer(&t);
        let feind = |m: &&regeln::Mensch| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot.is_none();
        let nah = || {
            let k = &t.kamera.knoten;
            let weit = |m: &regeln::Mensch| {
                let p = t.leute.ort(m.id).filter(|p| !k.is_position_behind(*p))? + Vector3::UP * 0.9;
                let handbreit = (k.unproject_position(p) - k.unproject_position(p + k.get_global_basis().col_a() * 1.3)).length();
                Some((k.unproject_position(p) - self.maus).length()).filter(|d| *d < handbreit.max(16.))
            };
            self.welt.leute.iter().filter(feind).filter_map(|m| Some((weit(m)?, m.id))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
        };
        let id = match wahl {
            Wahl::Mensch(id) if self.welt.wer(id).as_ref().is_some_and(feind) => Some(id),
            _ => nah(),
        };
        self.teile = t.zurueck();
        id
    }
    /// Those who are chosen go for him, otherwise everybody with a spear.
    fn angreifen(&mut self, z: u32) -> bool {
        let Some((ort, rolle)) = self.welt.wer(z).map(|m| (m.ort, m.rolle)) else { return false };
        let mut wer: Vec<u32> = match self.wahl {
            _ if self.modus == Modus::Wache => vec![],
            Wahl::Bau(b) => self.welt.leute.iter().filter(|m| m.arbeit == Some(b) && self.welt.ist_wache(m)).map(|m| m.id).collect(),
            Wahl::Mensch(id) => self.welt.wer(id).filter(|m| self.welt.ist_wache(m)).map(|m| m.id).into_iter().collect(),
            _ => vec![],
        };
        // With robbers in the street nobody walks off to a camp in the hills because of one click.
        if wer.is_empty() && self.welt.alarm() && matches!(rolle, Rolle::Raeuber(b) if self.welt.banden.iter().any(|x| x.id == b && x.lager.is_some())) {
            self.rufe("Erst die Räuber im Dorf!");
            self.klick("fehler");
            return true;
        }
        if wer.is_empty() {
            wer = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
        }
        if wer.is_empty() {
            self.rufe("Es ist keiner da, der einen Spieß hat.");
            self.klick("fehler");
            return true;
        }
        let bande = |f: fn(&regeln::kampf::Bande) -> bool| matches!(rolle, Rolle::Raeuber(b) if self.welt.banden.iter().any(|x| x.id == b && f(x)));
        let befehl = if bande(|b| b.dieb) {
            Befehl::Stellen(z)
        } else if bande(|b| b.rast && !b.verfolgt) {
            let Rolle::Raeuber(b) = rolle else { return false };
            Befehl::Nachsetzen(b, false)
        } else {
            Befehl::Greif(wer, z)
        };
        let gut = self.welt.befehl(befehl).is_ok();
        if gut {
            self.ziel = Some((ort, self.uhr));
            self.modus = Modus::Schau;
        }
        self.klick(if gut { "command" } else { "fehler" });
        true
    }
    fn faehnchen_unter_maus(&self) -> Option<Vec<u32>> {
        self.teile.as_ref().and_then(|t| t.truppe.faehnchen_bei(&t.kamera.knoten, self.maus)).map(<[u32]>::to_vec)
    }
    /// The red shield: everybody with a spear goes there.
    fn schild_getroffen(&mut self) -> bool {
        let Some(o) = self.schild.iter().find(|s| (s.1 - self.maus).length() < 40.).map(|s| s.2) else { return false };
        let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
        if ids.is_empty() {
            self.rufe("Es ist keiner da, der einen Spieß hat.");
        } else {
            self.schicke(ids, o);
        }
        if let Some(t) = &mut self.teile {
            t.kamera.springe(o[0], o[1]);
        }
        true
    }
    /// Off to this place, or to the nearest dry one. Says so when nobody gets there.
    fn schicke(&mut self, ids: Vec<u32>, o: Ort) -> bool {
        match self.welt.postenplatz(o).and_then(|p| self.welt.befehl(Befehl::Wache(ids, Some(o))).map(|_| p)) {
            Ok(p) => {
                self.klick("command");
                self.ziel = Some((p, self.uhr));
                true
            }
            Err(n) => {
                self.klick("fehler");
                self.rufe(texte::nein(n));
                false
            }
        }
    }
    /// The guards of one tower take their stand here.
    fn stelle_auf(&mut self, turm: u32, o: Ort) {
        let ids: Vec<u32> = self.welt.leute.iter().filter(|m| m.arbeit == Some(turm)).map(|m| m.id).collect();
        self.schicke(ids, o);
    }
    /// The nearest free pair of hands comes to this place.
    fn einstellen(&mut self, id: u32) {
        let Some(ort) = self.welt.bau(id).map(|b| b.ort) else { return self.klick("fehler") };
        let frei = self.welt.dorf().filter(|m| m.arbeit.is_none() && m.tauglich() && !m.krank);
        let Some(m) = frei.min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort))).map(|m| m.id) else {
            self.rufe("Alle Hände sind vergeben. Nimm jemanden von woanders.");
            self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Leute)));
            return;
        };
        self.setze_um(m, id);
    }
    /// With somebody chosen and the mouse on a house: who, where to, and whether one there would have to go.
    fn umsetzbar(&self) -> Option<(u32, u32, bool)> {
        let (Modus::Schau, Wahl::Mensch(id), Some(b)) = (self.modus, self.wahl, self.ueber) else { return None };
        let m = self.welt.wer(id).filter(|m| m.rolle == Rolle::Dorf && m.tauglich() && m.arbeit != Some(b) && !self.welt.ist_wache(m))?;
        let haende = self.welt.bau(b)?.stellen();
        (haende > 0).then(|| (m.id, b, self.welt.haende(b) >= haende))
    }
    fn setze_um(&mut self, mensch: u32, id: u32) -> bool {
        let Some(b) = self.welt.bau(id) else { return false };
        let (steht, ort) = (b.fertig(), b.ort);
        if b.stellen() == 0 {
            self.rufe("Hier gibt es nichts zu tun");
            self.klick("fehler");
            return false;
        }
        let da: Vec<u32> = self.welt.dorf().filter(|m| m.arbeit == Some(id) && m.id != mensch).map(|m| m.id).collect();
        let gut = self.welt.befehl(Befehl::Umsetzen { mensch, bau: Some(id) });
        // Where it was full two have changed over, and one says so.
        let geht = da.into_iter().filter_map(|w| self.welt.wer(w)).find(|m| m.arbeit != Some(id));
        let tausch = geht.zip(self.welt.wer(mensch)).map(|(a, b)| format!("{} kommt, {} geht", b.name, a.name));
        match gut {
            Err(n) => self.rufe(texte::nein(n)),
            Ok(()) if tausch.is_some() => {
                self.ziel = Some((ort, self.uhr));
                self.rufe(&tausch.unwrap_or_default());
            }
            Ok(()) if !steht => self.rufe("Fängt an, sobald es steht"),
            Ok(()) => self.ziel = Some((ort, self.uhr)),
        }
        self.klick(if gut.is_ok() { "knopf" } else { "fehler" });
        gut.is_ok()
    }
    /// Whoever turns to something else has no tool in the hand any more.
    fn weglegen(&mut self) {
        (self.modus, self.dreh, self.gedrueckt) = (Modus::Schau, None, None);
        self.linie.clear();
    }
    /// The proposal for a spot of ground goes once one has moved on.
    fn vorschlag_noch(&mut self, t: &Teile, wo: Option<Vector2>) {
        let (Wahl::Platz(o), Some(p)) = (self.wahl, wo) else { return };
        let b = t.kamera.soll;
        let g = t.tafel.wurzel.get_size();
        let weit = self.strecke.is_none() && abstand(o, [b.x, b.z]) > b.weit * 0.75;
        if weit || p.x < 0. || p.y < 0. || p.x > g.x || p.y > g.y {
            self.wahl = Wahl::Nichts;
            self.strecke = None;
        }
    }
    /// The button came up over the world.
    fn los(&mut self, gedrueckt: Option<Ort>, ort: Option<Ort>, zieht: bool) {
        let gemalt = std::mem::take(&mut self.pinsel);
        if !zieht && self.modus == Modus::Schau && self.schild_getroffen() {
            return;
        }
        if !zieht
            && matches!(self.modus, Modus::Schau | Modus::Wache | Modus::Posten(_))
            && let Some(ids) = self.faehnchen_unter_maus()
        {
            // Back to the rounds.
            let _ = self.welt.befehl(Befehl::Wache(ids, None));
            return self.klick("command");
        }
        // A line drawn by hand: a new road, or the glowing one goes on.
        if regeln::strasse::laenge(&gemalt) > 3. {
            match (&mut self.strecke, self.modus) {
                (Some(s), Modus::Schau) => s.weiter(&self.welt, &gemalt),
                _ => self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![self.welt.freihand(&gemalt)], false)),
            }
            self.zeig_strecke(gemalt[gemalt.len() - 1]);
            return self.klick("knopf");
        }
        match self.modus {
            Modus::Reihe(Art::Weg) => {
                let Some(o) = ort else { return };
                if let Some(z) = self.vorschau() {
                    self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
                    self.zeig_strecke(o);
                } else {
                    self.linie = vec![o];
                }
                self.klick("knopf");
            }
            Modus::Bau(art) => {
                let Some(p) = gedrueckt else { return };
                let (o, d, gut) = self.hand(art, p);
                let gedreht = self.dreh.take().is_some();
                if !gut || self.welt.befehl(Befehl::Bau { art, ort: o, dreh: d }).is_err() {
                    // A click on somebody, or on a house, wants them and not the tool.
                    let Some(t) = self.leihe() else { return };
                    let wen = self.treffer(&t);
                    self.teile = t.zurueck();
                    if !gut && !gedreht && matches!(wen, Wahl::Mensch(_) | Wahl::Bau(_)) {
                        self.weglegen();
                        self.wahl = wen;
                        return self.klick("knopf");
                    }
                    // Why not stands beside the mouse already.
                    texte::vergeblich();
                    return self.klick("fehler");
                }
                self.klick("bauplatz");
                // Of fields and houses one wants several: they stay in the hand until the right button.
                if !matches!(art, Art::Acker | Art::Wohnhaus) {
                    self.modus = Modus::Schau;
                }
                // The open row would lie over the new site.
                self.gruppe = None;
            }
            Modus::Reihe(art) => {
                let Some(o) = ort else { return };
                let n = self.linie.len();
                if n > 0 && abstand(self.linie[n - 1], o) > 1.5 {
                    self.linie.push(o);
                    let p = self.linie[n - 1..].to_vec();
                    let gut = self.welt.befehl(Befehl::Reihe { art, punkte: p });
                    self.klick(if matches!(gut, Ok(()) | Err(regeln::bauen::Nein::Luecke)) { "stone" } else { "fehler" });
                    // Nothing at all: the reason hangs at the mouse. A gap is worth a word of its own.
                    if gut == Err(regeln::bauen::Nein::Luecke) {
                        self.rufe(texte::nein(regeln::bauen::Nein::Luecke));
                    }
                    if art == Art::Tor {
                        self.modus = Modus::Schau;
                        self.linie.clear();
                    }
                }
            }
            Modus::Revier(id) => {
                if let Some(o) = ort {
                    let gut = self.welt.befehl(Befehl::Revier(id, o)).is_ok();
                    self.klick(if gut { "knopf" } else { "fehler" });
                    if gut {
                        self.modus = Modus::Schau;
                    }
                }
            }
            Modus::Zug if self.entwurf.lass_los() => self.klick("knopf"),
            _ if zieht => {}
            Modus::Zug => {
                let Some(o) = ort else { return };
                let laut = if self.entwurf.klick(&self.welt, o) { "knopf" } else { "fehler" };
                self.klick(laut);
            }
            Modus::Posten(id) => {
                if let Some(o) = ort {
                    self.stelle_auf(id, o);
                    self.modus = Modus::Schau;
                }
            }
            Modus::Wache => {
                if let Some(z) = self.feind_unter_maus() {
                    self.angreifen(z);
                } else if let Some(o) = ort {
                    let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
                    if self.schicke(ids, o) {
                        self.modus = Modus::Schau;
                    }
                }
            }
            modus => {
                let Some(t) = self.leihe() else { return };
                let wahl = self.treffer(&t);
                self.teile = t.zurueck();
                // Whoever happens to walk along the glowing road does not catch the click meant for it.
                if modus == Modus::Schau && matches!(wahl, Wahl::Platz(_) | Wahl::Mensch(_)) && self.auf_strecke() {
                    let laut = self.lege_strasse(None);
                    return self.klick(laut);
                }
                let auswahl = if self.blatt_geschlossen { "" } else { "knopf" };
                if let (Modus::Schau, Wahl::Platz(o)) = (modus, wahl) {
                    if self.welt.erlaubt(Art::Weg) && self.pfad_bei(o, 1.7) {
                        self.zeig_strecke(o);
                        return self.klick(auswahl);
                    }
                    if self.strecke.take().is_some() {
                        self.wahl = Wahl::Nichts;
                        return self.klick(auswahl);
                    }
                }
                match (modus, wahl) {
                    (Modus::Abriss, Wahl::Bau(id)) => {
                        let laut = self.abreissen(id);
                        self.klick(laut);
                    }
                    (Modus::Versetzen(m), Wahl::Bau(id)) => {
                        if self.setze_um(m, id) {
                            self.modus = Modus::Schau;
                        }
                    }
                    // A road: which stretch, and what comes back, stands on its own card.
                    (Modus::Abriss, Wahl::Platz(o)) if self.pfad_bei(o, 1.7) && self.strecke.as_ref().is_some_and(|s| s.angebot.fest > 0) => {
                        self.zeig_strecke(o);
                        self.klick("knopf");
                    }
                    (Modus::Abriss, w) => {
                        self.strecke = None;
                        self.rufe(if matches!(w, Wahl::Mensch(_)) { "Leute reißen wir nicht ab" } else { "Da steht nichts. Also fertig" });
                        self.klick("fehler");
                    }
                    (Modus::Versetzen(_), _) => self.klick("fehler"),
                    (_, w) => {
                        self.zuhoeren(w);
                        self.wahl = if matches!((w, self.wahl), (Wahl::Platz(_), Wahl::Bau(_) | Wahl::Mensch(_) | Wahl::Platz(_) | Wahl::Ader(_) | Wahl::Gebiet(_))) {
                            Wahl::Nichts
                        } else {
                            w
                        };
                        self.klick(auswahl);
                    }
                }
            }
        }
    }
    /// Whoever is asked whispers it on.
    fn zuhoeren(&mut self, w: Wahl) {
        let hier = |g: &regeln::nacht::Geruecht| match w {
            Wahl::Mensch(id) => g.mensch == id,
            Wahl::Bau(id) => self.welt.bau(id).is_some_and(|b| b.art == Art::Taverne),
            _ => false,
        };
        if self.welt.getuschel().is_some_and(hier) {
            let _ = self.welt.befehl(Befehl::Zuhoeren);
        }
    }
    /// Is the mouse on the road that glows?
    fn auf_strecke(&self) -> bool {
        self.strecke.as_ref().zip(self.unter).is_some_and(|(s, u)| s.weit([u.x, u.z]) < 2.)
    }
    /// Keeps the net at hand, so that a click on a trail need not wait for it. A trail is trodden slowly: every few seconds will do.
    fn netz_pflegen(&mut self) {
        if let Some(n) = self.netzbote.as_ref().and_then(|b| b.try_recv().ok()) {
            (self.netz.1, self.netzbote) = (n, None);
        }
        let stand = self.welt.land.stand + 1;
        if self.netzbote.is_some() || self.netz.0 == stand || self.netz.0 != 0 && (self.uhr - self.netz_uhr).abs() < 3. || !self.welt.erlaubt(Art::Weg) {
            return;
        }
        let grund = self.welt.wegegrund();
        let (hin, her) = std::sync::mpsc::channel();
        std::thread::spawn(move || hin.send(grund.netz()));
        (self.netz.0, self.netz_uhr, self.netzbote) = (stand, self.uhr, Some(her));
    }
    fn netz(&mut self) {
        if self.netz.0 == 0 {
            self.netz_pflegen();
        }
        if self.netz.1.kanten.is_empty()
            && let Some(n) = self.netzbote.take().and_then(|b| b.recv().ok())
        {
            self.netz.1 = n;
        }
    }
    /// Picks the stretch of trail or road that runs past here.
    fn pfad_bei(&mut self, o: Ort, weit: f32) -> bool {
        self.netz();
        let z = self.welt.wegstueck(&self.netz.1, o).filter(|z| regeln::strasse::naechster(z, o).0 < weit);
        let da = z.is_some();
        if let Some(z) = z {
            self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
        }
        da
    }
    fn zeig_strecke(&mut self, o: Ort) {
        (self.modus, self.wahl) = (Modus::Schau, Wahl::Platz(o));
        self.linie.clear();
        self.zeig_hin(self.wahl);
    }
    /// With the road tool in hand: the way from the first click to here, or the trail under the mouse.
    fn vorschau(&mut self) -> Option<Vec<Ort>> {
        let u = self.unter.map(|u| [u.x, u.z])?;
        match self.linie.first() {
            Some(&l) => {
                if abstand(self.trasse.0, u) > 0.7 || self.trasse.1.is_empty() {
                    self.trasse = (u, self.welt.trasse(l, &[u]).unwrap_or_default());
                }
                Some(self.trasse.1.clone()).filter(|z| regeln::strasse::laenge(z) > 1.5)
            }
            None => {
                self.trasse.1.clear();
                self.netz();
                self.welt.wegstueck(&self.netz.1, u).filter(|z| regeln::strasse::naechster(z, u).0 < 1.7)
            }
        }
    }
    /// The glowing stretch is staked out. Returns the sound.
    fn lege_strasse(&mut self, decke: Option<regeln::Decke>) -> &'static str {
        let Some(s) = self.strecke.take() else { return "fehler" };
        self.wahl = Wahl::Nichts;
        let decke = decke.or(s.angebot.erste().map(|p| p.decke)).unwrap_or_default();
        match self.welt.befehl(Befehl::Strasse { zuege: s.zuege, decke }) {
            Ok(()) | Err(regeln::bauen::Nein::Luecke) => "stone",
            Err(n) => {
                self.rufe(texte::nein(n));
                "fehler"
            }
        }
    }
    /// The drawn line becomes a row of sites.
    /// Staking out a whole ring takes the rules several pictures: they do it on a copy, and time stands still meanwhile.
    fn ziehe_mauer(&mut self) {
        let e = &self.entwurf;
        if e.punkte.len() < 2 {
            return self.klick("fehler");
        }
        let befehl = Befehl::Zug { punkte: e.punkte.clone(), zu: e.zu };
        let mut welt = self.welt.clone();
        let (hin, her) = std::sync::mpsc::channel();
        self.vermesser = Some(her);
        std::thread::spawn(move || {
            let wie = welt.befehl(befehl);
            hin.send((welt, wie))
        });
    }
    /// Takes over what the rules have worked out beside the game.
    fn vermessen(&mut self, warten: bool) {
        let Some(her) = &self.vermesser else { return };
        let Some((welt, wie)) = (if warten { her.recv().ok() } else { her.try_recv().ok() }) else { return };
        self.vermesser = None;
        if let Err(n) = wie {
            // The bar says why already.
            if n == regeln::bauen::Nein::Luecke || self.entwurf.zug.as_ref().is_none_or(|z| z.nein.is_none()) {
                self.rufe(texte::nein(n));
            }
            if n != regeln::bauen::Nein::Luecke {
                return self.klick("fehler");
            }
        }
        self.klick("stone");
        let alt = std::mem::replace(&mut *self.welt, welt);
        std::thread::spawn(move || drop(alt));
        (self.modus, self.entwurf) = (Modus::Schau, Default::default());
    }
    /// All of it comes into the picture, seen from where one stands.
    fn blick_auf_ring(&mut self) {
        if let Some(mut t) = self.leihe() {
            self.ring_ins_bild(&mut t.kamera);
            self.teile = t.zurueck();
        }
    }
    fn ring_ins_bild(&self, k: &mut kamera::Kamera) {
        let p = &self.entwurf.punkte;
        let n = p.len().max(1) as f32;
        let m = p.iter().fold([0f32; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
        let weit = p.iter().map(|p| abstand(*p, m)).fold(0f32, f32::max);
        k.springe(m[0], m[1]);
        k.soll.weit = k.soll.weit.max(weit * 2.7).min(kamera::WEIT);
        k.soll.neig = k.soll.neig.max(0.85);
    }
    /// What is only staked out goes at once; a wall that stands wants a second click.
    fn mauer_weg(&mut self) -> &'static str {
        let id = match self.wahl {
            Wahl::Bau(id) => id,
            _ => return "fehler",
        };
        if self.doppelt(id) {
            return "";
        }
        let gefragt = self.frage.take().is_some_and(|f| f.0 == id);
        let baut = self.welt.bauten.iter().any(|b| b.wehr.as_ref().is_some_and(|w| w.steht.is_none()) && b.fortschritt < 1. && !b.abriss);
        if !baut && !gefragt {
            self.frage = Some((id, self.uhr));
            self.fragt("Die ganze Mauer? Mitsamt den Türmen? Klickt noch mal. Ich schau so lang weg.".into());
            return "tafelAuf";
        }
        let _ = self.welt.befehl(Befehl::MauerWeg);
        self.wahl = Wahl::Nichts;
        "groan"
    }
    /// The second half of a double click is no answer to a question nobody has read yet.
    fn doppelt(&mut self, id: u32) -> bool {
        let alt = std::mem::replace(&mut self.axt, (id, self.uhr));
        alt.0 == id && self.uhr - alt.1 < 0.45
    }
    /// What is lived in or full wants a second click on the same house. Returns the sound.
    fn abreissen(&mut self, id: u32) -> &'static str {
        if self.doppelt(id) {
            return "";
        }
        if !self.welt.reissbar(id) {
            self.rufe(if self.welt.bau(id).is_some_and(|b| b.art == Art::Burg) { "Die Burg? Da wohnst du" } else { "Die bleibt. Da schaut einer von oben zu" });
            return "fehler";
        }
        let gefragt = self.frage.take().is_some_and(|f| f.0 == id);
        let steht = self.welt.bau(id).is_some_and(|b| !b.abriss) && !self.welt.wird_abgerissen(id);
        if steht && !gefragt && self.welt.will_frage(id) {
            self.frage = Some((id, self.uhr));
            self.fragt(texte::abriss_frage(&self.welt, id));
            return "tafelAuf";
        }
        let gut = self.welt.befehl(Befehl::Abriss(id));
        if let Err(n) = gut {
            self.rufe(texte::nein(n));
            return "fehler";
        }
        if self.welt.bau(id).is_some_and(|b| b.fertig()) {
            self.sagt(texte::abriss(&self.welt, id, !steht), 9.);
        }
        if steht { "groan" } else { "knopf" }
    }
    /// Something large asks once when a ware is missing or when it takes more than half of what lies there.
    fn fragt_nach(&mut self, b: &Befehl) -> bool {
        let w = &self.welt;
        let (was, preis) = match b {
            Befehl::Burg => (tafel::Vorsatz::Burg, w.burg_naechstes().map_or(vec![], |a| a.plan().preis.to_vec())),
            Befehl::Ausbau => (tafel::Vorsatz::Mauer, w.ausbau().map_or(vec![], |a| a.1.paare().collect())),
            Befehl::Kirche(k) => (tafel::Vorsatz::Kirche(*k), vec![]),
            _ => return false,
        };
        if self.will.take().is_some_and(|f| f.0 == was) {
            self.teile.iter_mut().for_each(|t| t.tafel.ruf_weg());
            return false;
        }
        let taler = w.kirchenangebot().into_iter().find(|a| matches!(b, Befehl::Kirche(k) if *k == a.0)).map_or(0, |a| a.1);
        let da = |x: Ware| w.gezaehlt(x)[0];
        let fehlt: Vec<String> = preis.iter().filter(|p| da(p.0) < p.1 as u32).map(|p| format!("{} {}", p.1 as u32 - da(p.0), p.0.name())).collect();
        let viel: Vec<&str> = preis.iter().filter(|p| da(p.0) < 2 * p.1 as u32).map(|p| p.0.name()).chain((taler * 2 > w.taler).then_some("Taler")).collect();
        let wort = if !fehlt.is_empty() {
            format!("Es fehlen noch {}. Trotzdem anfangen? Noch ein Klick.", texte::und(&fehlt.iter().map(String::as_str).collect::<Vec<_>>()))
        } else if !viel.is_empty() {
            format!("Das frisst mehr als die Hälfte: {}. Noch ein Klick, und es geht los.", texte::und(&viel))
        } else {
            return false;
        };
        self.will = Some((was, self.uhr));
        self.rufe(&wort);
        true
    }
    /// Before the second click. When Wendelin is told to be quiet the question stands beside the mouse.
    fn fragt(&mut self, was: String) {
        if let Some(t) = &mut self.teile {
            t.tafel.aushang.zu();
        }
        if self.vogt { self.sagt(was, 9.) } else { self.rufe("Noch ein Klick, und es kommt weg") }
    }
    /// Wendelin says something in passing, unless he was told to be quiet.
    fn sagt(&mut self, was: String, dauer: f32) {
        if let Some(t) = self.teile.as_mut().filter(|_| self.vogt) {
            t.tafel.vogt_sagt = Some((Spruch::Abriss(was), dauer));
            t.tafel.sofort();
        }
    }
    /// Where the house in the hand would stand.
    fn hand(&self, art: Art, o: Ort) -> (Ort, f32, bool) {
        // Ground, pointer and price all ask in the same picture.
        let frage = (self.bildzahl, art, o, self.dreh, self.welt.bauten.len());
        if let Some(m) = self.handmerk.get().filter(|m| m.0 == frage) {
            return m.1;
        }
        let h = self.hand_neu(art, o);
        self.handmerk.set(Some((frage, h)));
        h
    }
    fn hand_neu(&self, art: Art, o: Ort) -> (Ort, f32, bool) {
        if let Some(d) = self.dreh {
            return (o, d, self.welt.pruefe(art, o, d).is_ok());
        }
        if art == Art::Tor {
            return match self.welt.tor_moeglich(o) {
                Some((_, a, b, d, _)) => ([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], d, true),
                None => (o, 0., false),
            };
        }
        let nah = self.plaetze.iter().min_by(|a, b| abstand(a.0, o).total_cmp(&abstand(b.0, o)));
        if let Some(&(p, d)) = nah.filter(|p| abstand(p.0, o) < 7.) {
            return (p, d, true);
        }
        setze_hin(&self.welt, art, o)
    }
    fn zeichne(&mut self, t: &mut Teile) {
        let puls = 0.75 + 0.25 * (self.uhr * 3.4).sin();
        let hell = |c: Color| Color::from_rgba(c.r, c.g, c.b, c.a * puls);
        let gemalt = match self.modus {
            _ if self.pinsel.len() > 1 => Some(self.welt.freihand(&self.pinsel)),
            Modus::Reihe(Art::Weg) => self.vorschau(),
            _ => None,
        };
        let welt = &self.welt;
        let breit = welt.beste_decke().breite();
        if let Some(s) = &self.strecke {
            strecke::leuchte(&mut t.zeichen, welt, &s.zuege, breit, hell(BERNSTEIN), ROT);
        }
        if let Some(z) = gemalt {
            strecke::leuchte(&mut t.zeichen, welt, &[z], breit, GRUEN, ROT);
        }
        let unter = self.unter.map(|u| [u.x, u.z]);
        if let Some((o, k)) = self.ziel.map(|(o, t)| (o, 1. - (self.uhr - t) / 0.8)).filter(|z| z.1 > 0.) {
            t.zeichen.ring(welt, o, 0.5 + 1.1 * k, 0.22, Color::from_rgba(1., 0.86, 0.45, k));
        }
        let art = match self.modus {
            Modus::Bau(a) => Some(a),
            _ => None,
        };
        // The house is in the hand at once; the places light up as soon as they are found.
        if self.plaetze_fuer.0 != art {
            (self.plaetze_fuer, self.plaetze) = ((art, 0), vec![]);
        }
        if let Some((neu, stand)) = art.and_then(|a| platzsuche::leuchtet(welt, a)).filter(|x| x.1 != self.plaetze_fuer.1) {
            let erst = std::mem::replace(&mut self.plaetze_fuer.1, stand) == 0;
            self.plaetze = neu.to_vec();
            // None of the good places well in the picture: over to the nearest, instead of glowing at the edge or behind a sheet.
            let sieht = |o: Ort| frei_im_bild(t, welt, o);
            let b = t.kamera.soll;
            // After the first house of several the view stays: the next one shall stand beside it.
            if erst
                && !self.plaetze.iter().any(|p| sieht(p.0))
                && let Some(&(o, _)) = self.plaetze.iter().min_by(|x, y| abstand(x.0, [b.x, b.z]).total_cmp(&abstand(y.0, [b.x, b.z])))
            {
                // Two that lie close together share the view.
                let zwei = self.plaetze.iter().map(|p| p.0).filter(|&p| p != o && abstand(p, o) < 32.).min_by(|x, y| abstand(*x, o).total_cmp(&abstand(*y, o)));
                let m = zwei.map_or(o, |p| [(o[0] + p[0]) / 2., (o[1] + p[1]) / 2.]);
                t.kamera.springe(m[0], m[1]);
            }
        }
        t.zeichen.vermessen(welt);
        if self.modus != Modus::Schau || matches!(self.wahl, Wahl::Gebiet(_)) || self.bodenschau {
            let _p = profil::teil("Zeichen Grenze");
            t.zeichen.grenze(welt, Color::from_rgba(1., 0.86, 0.5, 0.55));
        }
        let mut halten = None;
        match self.modus {
            Modus::Bau(a) => {
                let mass = a.plan().mass;
                for (o, d) in &self.plaetze {
                    t.zeichen.platz(welt, *o, *d, mass, hell(GLUT), if a.anbau() { 0.8 } else { 2.6 });
                }
                // Over a panel the hand holds nothing, and where nothing can stand only the red ground says so: no roof before people's faces.
                let frei = self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none());
                if let Some(o) = self.gedrueckt.or(unter.filter(|_| frei)) {
                    let p = profil::teil("Zeichen Hand");
                    let (o, d, gut) = self.hand(a, o);
                    drop(p);
                    if gut {
                        t.zeichen.viereck(welt, o, d, mass, GRUEN);
                    } else {
                        t.zeichen.platz(welt, o, d, mass, Color::from_rgba(0.95, 0.1, 0.04, 0.95), 0.5);
                    }
                    if matches!(a, Art::Holzfaeller | Art::Foerster) {
                        t.zeichen.ring(welt, o, REVIER, 0.25, Color::from_rgba(0.8, 0.95, 0.5, 0.35));
                    }
                    halten = gut.then_some((a, o, d, true));
                }
            }
            Modus::Reihe(a) => {
                if let Some(o) = unter.filter(|_| self.pinsel.len() < 2 && (a != Art::Weg || self.linie.is_empty())) {
                    match self.linie.last() {
                        Some(&l) => {
                            for (p, d) in welt.reihe(a, &[l, o]) {
                                t.zeichen.viereck(welt, p, d, a.plan().mass, if welt.pruefe(a, p, d).is_ok() { GRUEN } else { ROT });
                            }
                        }
                        None => t.zeichen.ring(welt, o, 0.8, 0.2, GRUEN),
                    }
                }
            }
            Modus::Zug => {
                let frei = self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none());
                let maus = unter.filter(|_| frei);
                if let Some(o) = maus {
                    self.entwurf.ziehe(&self.welt, o);
                }
                let p = profil::teil("Zug rechnen");
                self.entwurf.rechne(&self.welt, maus);
                drop(p);
                self.entwurf.zeichne(&self.welt, &mut t.zeichen, maus, self.uhr);
            }
            Modus::Revier(_) => {
                if let Some(o) = unter {
                    t.zeichen.ring(welt, o, REVIER, 0.35, hell(GRUEN));
                }
            }
            Modus::Wache | Modus::Posten(_) => {
                if let Some(o) = unter {
                    t.zeichen.ring(welt, o, 2.5, 0.3, hell(GOLD));
                }
            }
            Modus::Schau => {
                if let Some((b, voll)) = self.umsetzbar().and_then(|u| Some((welt.bau(u.1)?, u.2))) {
                    t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.), if voll { TAUSCH } else { hell(GOLD) });
                }
            }
            Modus::Versetzen(_) => {
                for b in welt.bauten.iter().filter(|b| b.stellen() > 0) {
                    let frei = welt.haende(b.id) < b.stellen();
                    // A full house takes one in too, for one who leaves.
                    let farbe = if !frei {
                        TAUSCH
                    } else if b.fertig() {
                        hell(GOLD)
                    } else {
                        Color::from_rgba(1., 1., 1., 0.4)
                    };
                    t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.), farbe);
                }
            }
            _ => {}
        }
        // A staked road is nothing but stakes: until the stones lie, a quiet line says it is coming.
        for b in welt.bauten.iter().filter(|b| b.art == Art::Weg && !b.abriss && b.fortschritt < 1.) {
            let l = regeln::strasse::laenge(&b.zug);
            let rest = regeln::strasse::teil(&b.zug, (l * b.fortschritt + 5. * (b.fortschritt > 0.) as u8 as f32).min(l), l);
            let kante = Color::from_rgba(1., 0.92, 0.7, 0.4);
            if regeln::strasse::laenge(&rest) > 0.5 {
                for s in [-0.5, 0.5] {
                    t.zeichen.neben(welt, &rest, b.decke.breite() * s, 0.10, kante);
                }
            }
        }
        let p = profil::teil("Zeichen Halten");
        t.haeuser.halte(welt, halten);
        drop(p);
        // Here they strike: send the guard here.
        for o in welt
            .brennpunkte()
            .into_iter()
            .map(|b| b.1)
            .filter(|&o| t.tafel.wurzel.get_modulate().a > 0.5 && welt.bauten.iter().any(|b| b.art == Art::Tor && abstand(b.ort, o) < 0.1))
        {
            for (r, breit, a) in [(4.4 + 0.5 * puls, 0.16, 0.8), (5.4 + 0.9 * puls, 0.08, 0.4)] {
                t.zeichen.ring(welt, o, r, breit, Color::from_rgba(0.8, 0.04, 0.02, a));
            }
        }
        if let Some((w, noch)) = self.kette {
            let matt = noch.min(1.);
            for b in welt.bauten.iter().filter(|b| b.fertig()) {
                let (braucht, macht) = rat::kette(b, w);
                if braucht || macht {
                    let f = if macht { GOLD } else { Color::from_rgb(0.4, 0.72, 1.) };
                    t.zeichen.platz(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.2), Color { a: matt, ..f }, 1.2);
                }
            }
        }
        for (id, a) in self.frage.map(|f| (f.0, puls)).into_iter().chain(welt.widerruf().map(|w| (w.0, 0.5))) {
            if let Some(b) = welt.bau(id) {
                t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.4), Color { a, ..ROT });
            }
        }
        match self.wahl {
            Wahl::Bau(id) => {
                if let Some(b) = welt.bau(id) {
                    t.zeichen.umriss(welt, b, 0.9, GOLD);
                    if matches!(b.art, Art::Holzfaeller | Art::Foerster) && b.fertig() {
                        t.zeichen.ring(welt, b.revier, REVIER, 0.3, Color::from_rgba(0.8, 0.95, 0.5, 0.6));
                    }
                }
            }
            Wahl::Mensch(id) => {
                if let Some(p) = t.leute.ort(id) {
                    t.zeichen.ring(welt, [p.x, p.z], 0.55, 0.09, GOLD);
                    if let Some(b) = welt.wer(id).and_then(|m| m.arbeit).and_then(|a| welt.bau(a)) {
                        t.zeichen.umriss(welt, b, 0.9, Color::from_rgba(1., 0.8, 0.36, 0.4));
                    }
                }
            }
            Wahl::Platz(o) if self.strecke.is_none() => t.zeichen.ring(welt, o, 0.9, 0.14, hell(GOLD)),
            Wahl::Ader(i) => t.zeichen.ring(welt, welt.adern[i].ort, 3., 0.25, hell(GOLD)),
            _ => {}
        }
        let _p = profil::teil("Zeichen Netz");
        t.zeichen.fertig();
    }
    /// The suitcase, the empty bowl, ice at the eaves, the flask of the sick, and at last the ribbon of mourning.
    fn not_im_haus(&self, b: &regeln::bauen::Bau) -> Vec<(&'static str, f32)> {
        let w = &self.welt;
        let halle = b.id == w.bauten[0].id;
        let hier: Vec<_> = w.haushalte.iter().filter(|h| if halle { h.haus.is_none() } else { h.haus == Some(b.id) }).collect();
        let da = |f: &dyn Fn(&regeln::Haushalt) -> bool| hier.iter().any(|h| f(h));
        let mut v = vec![];
        if da(&|h| h.koffer) {
            v.push(("koffer", 46.));
        }
        if da(&|h| h.hunger > 0.) {
            v.push(("hunger", 36.));
        }
        if da(&|h| h.glut <= 0. && h.kalt > 0.15) {
            v.push(("eiszapfen", 36.));
        }
        if w.leute.iter().any(|m| m.krank && m.tot.is_none() && m.drin == Some(b.id) && hier.iter().any(|h| h.id == m.haushalt)) {
            v.push(("krank", 32.));
        }
        if v.is_empty() && da(&|h| h.trauer > 0.1) {
            v.push(("trauer", 32.));
        }
        v
    }
    /// Signs over houses that need something, wishes at the gate, veins of ore.
    fn schweben(&mut self, t: &mut Teile) {
        let k = t.kamera.knoten.clone();
        let gross = k.get_viewport().map_or(Vector2::ZERO, |v| v.get_visible_rect().size);
        let mut aus: Vec<(f32, (Vector2, Option<Gd<Texture2D>>, f32))> = vec![];
        let auge = k.get_position();
        let mut blasen = vec![];
        // Whoever looks for what the land yields looks from high above.
        let weit = if self.bodenschau { 260. } else { 130. };
        let mut setze = |p: Vector3, ordner: &str, name: &str, px: f32| {
            if k.is_position_behind(p) {
                return None;
            }
            let d = p.distance_to(auge);
            let q = k.unproject_position(p);
            if d < weit && q.x > -40. && q.y > 0. && q.x < gross.x + 40. && q.y < gross.y + 40. {
                let bild = t.hinweise.entry(format!("{ordner}/{name}")).or_insert_with(|| tafel::bild(ordner, name));
                let px = px * (42. / d).clamp(0.62, 1.25);
                aus.push((d, (q, bild.clone(), px)));
                return Some((q, px));
            }
            None
        };
        for b in &self.welt.bauten {
            let l = self.welt.lage(b.id);
            use regeln::bauen::Lage as L;
            let zeigt = matches!(l, L::WartetBau(_) | L::KeineHand | L::Fehlt(_) | L::Voll | L::KeinBaum | L::Steht);
            let h = t.haeuser.alle.get(&b.id).map_or(2., |h| h.plan.bau.hoehe * b.fortschritt.max(0.3));
            let p = Vector3::new(b.ort[0], self.welt.land.y(b.ort) + h + 0.6, b.ort[1]);
            if self.frage.is_some_and(|f| f.0 == b.id) || self.welt.wird_abgerissen(b.id) {
                setze(p + Vector3::new(0., 0.4, 0.), "knopf", "abriss", 92.);
                continue;
            }
            // The one site everybody goes to first.
            if self.welt.zuerst == Some(b.id) && b.fortschritt < 1. {
                setze(p + Vector3::new(0., if zeigt { 2.4 } else { 0. }, 0.), "knopf", "zuerst", 40.);
            }
            // No sign means that it runs. That enough lies in store, or who works there, one sees under the mouse.
            if !zeigt
                && self.ueber == Some(b.id)
                && let Some(n) = tafel::lagebild(l)
            {
                setze(p, "lage", n, 44.);
            }
            if zeigt && !b.art.reihe() {
                if let L::Fehlt(w) | L::WartetBau(w) = l {
                    setze(p, "ware", &tafel::schluessel(w.name()), 44.);
                } else if let Some(n) = tafel::lagebild(l) {
                    setze(p, "lage", n, 44.);
                }
            }
            if let Some((w, _)) = self.kette.filter(|k| b.fertig() && rat::kette(b, k.0) != (false, false)) {
                setze(p + Vector3::new(0., 0.8, 0.), "ware", &tafel::schluessel(w.name()), 50.);
            }
            if b.art == Art::Taverne && self.welt.getuschel().and_then(|g| self.welt.wer(g.mensch)).is_some_and(|m| m.drin == Some(b.id)) {
                setze(p, "knopf", "klatsch", 44.);
            }
            // Blunt axes: it goes on, but slowly.
            if !zeigt && self.welt.bremst(b) > 1. {
                let rechts = k.get_global_basis().col_a();
                // Beside the sign for how it goes, if that is there.
                let p = if self.ueber == Some(b.id) { p + rechts * 1.9 } else { p };
                setze(p, "ware", "werkzeug", 32.);
                setze(p + rechts * 0.55 + Vector3::new(0., 0.45, 0.), "grund", "fehlt", 17.);
            }
            // Guests upstairs, and nothing in the innkeeper's pots.
            if !zeigt && b.art == Art::Gaestehaus && !self.welt.herberge.zimmer.is_empty() && self.welt.kueche(b).1.is_some() {
                setze(p, "grund", "hunger", 36.);
            }
            // What is wrong under this roof hangs there side by side, before anybody has to count it.
            let not = self.not_im_haus(b);
            let rechts = k.get_global_basis().col_a();
            for (i, &(n, px)) in not.iter().enumerate() {
                let q = p + rechts * ((i as f32 - (not.len() as f32 - 1.) / 2.) * 1.5);
                setze(q, "grund", n, if self.ueber == Some(b.id) { px.max(44.) } else { px });
            }
            // Stolen from: the thief, and under the mouse the reasons in a row.
            if let Some(x) = self.welt.bestohlen(b.id) {
                let gruende = [(x.warum.voll, "vollesregal"), (x.warum.dunkel, "dunkel"), (x.warum.unbewacht, "unbewacht")];
                let da: Vec<_> = gruende.into_iter().filter(|g| g.0).map(|g| g.1).collect();
                let hoch = if zeigt { 2.6 } else { 0.6 };
                setze(p + Vector3::new(0., hoch, 0.), "knopf", "dieb", 42.);
                let rechts = k.get_global_basis().col_a();
                for (i, n) in da.iter().enumerate() {
                    let q = p + rechts * ((i as f32 - (da.len() as f32 - 1.) / 2.) * 1.7) + Vector3::new(0., hoch + 1.9, 0.);
                    setze(q, "grund", n, if self.ueber == Some(b.id) || self.wahl == Wahl::Bau(b.id) { 40. } else { 30. });
                }
            } else if b.lehre.is_some_and(|l| self.welt.tag() < l.1 + 2) && !zeigt && self.ueber != Some(b.id) {
                setze(p, "grund", "lehrling", 30.);
            }
        }
        // Nobody looks after him, and he gets ideas.
        if let Some(b) = self.welt.vieh.bulle.as_ref().filter(|b| b.lage != regeln::bulle::Lage::Los && self.welt.haende(b.weide) == 0) {
            let o = b.gang.ort;
            let p = Vector3::new(o[0], self.welt.land.y(o) + 2.4, o[1]);
            let rechts = k.get_global_basis().col_a();
            setze(p, "gesicht", "bulle", 40.);
            setze(p + rechts * 0.8 + Vector3::new(0., 0.6, 0.), "lage", "keinehand", 24.);
        }
        let abend = self.welt.stunde() > 18.;
        let gezeigt = self.welt.gezeigt();
        for m in &self.welt.leute {
            let meister = self.welt.meister_wartet().find(|x| x.mensch == m.id);
            let gewerk = meister.map(|x| tafel::schluessel(x.art.name()));
            let zeichen = if let Some(g) = &gewerk {
                ("bau", g.as_str(), 46.)
            } else if abend && self.welt.bitten.iter().any(|b| b.mensch == m.id && b.stand == Bittstand::Offen) {
                ("knopf", "wunsch", 42.)
            } else if let Some(v) = self.welt.vorfall_offen().filter(|v| v.mensch == m.id) {
                ("knopf", tafel::antwort::blase(v.was), 44.)
            } else if self.welt.getuschel().is_some_and(|g| g.mensch == m.id) {
                ("knopf", "klatsch", 40.)
            } else if self.welt.trotzt(m.id) {
                ("grund", "wortbruch", 42.)
            } else if self.welt.bitten.iter().any(|b| b.mensch == m.id && b.dank) {
                ("ware", "taler", 32.)
            } else if m.krank && m.tot.is_none() {
                ("grund", "krank", 30.)
            } else if matches!(m.rolle, Rolle::Haendler(_)) {
                ("knopf", "markt", 36.)
            } else if self.welt.gehoerter_dieb(m) {
                // The dogs know where he is, so does the lord. Pointed at he is plain to see.
                ("knopf", "dieb", if gezeigt { 44. } else { 34. })
            } else if self.wahl == Wahl::Mensch(m.id) || self.unter.is_some_and(|u| abstand([u.x, u.z], m.ort) < 1.6) {
                // Under the mouse one sees what weighs on somebody.
                let lernt = m.arbeit.and_then(|a| self.welt.bau(a)).and_then(|b| b.lehre).is_some_and(|l| l.0 == m.id && self.welt.tag() < l.1 + 2);
                if self.welt.haushalt(m.haushalt).is_some_and(|h| h.trauer > 0.1) && m.rolle == Rolle::Dorf {
                    ("grund", "trauer", 34.)
                } else if lernt {
                    ("grund", "lehrling", 34.)
                } else {
                    continue;
                }
            } else {
                continue;
            };
            let Some(mut p) = t.leute.ort(m.id) else { continue };
            p.y += if m.wer == regeln::leute::Wer::Kind { 1.5 } else { 2. };
            // The sign over somebody belongs to them, whatever house stands behind it.
            blasen.extend(setze(p, zeichen.0, zeichen.1, zeichen.2).map(|(q, px)| (q, px, m.id)));
        }
        if self.modus == Modus::Zug {
            for o in self.entwurf.tore() {
                setze(Vector3::new(o[0], self.welt.land.y(o) + 6.2, o[1]), "bau", "tor", 46.);
            }
        }
        for a in self.welt.adern.iter().filter(|a| a.menge > 0 && (self.bodenschau || a.auftrag)) {
            let p = Vector3::new(a.ort[0], self.welt.land.y(a.ort) + 1.2, a.ort[1]);
            setze(p, "ware", &tafel::schluessel(a.was.name()), 48.);
        }
        if self.bodenschau {
            for (o, w) in &t.schau.zeichen {
                setze(Vector3::new(o[0], self.welt.land.y(*o) + 1.2, o[1]), "ware", &tafel::schluessel(w.name()), 58.);
            }
        }
        // How it stands with those who fight. What the shield must keep clear of: these signs, and the faces below.
        let mut belegt = vec![];
        if self.welt.gefecht() {
            let ruht = |b: u32| self.welt.banden.iter().any(|x| x.id == b && x.ruht() && !x.verfolgt);
            for m in &self.welt.leute {
                let kaempft = m.gegner.is_some() || matches!(m.rolle, Rolle::Raeuber(b) if !ruht(b)) || self.welt.ist_wache(m);
                let Some(p) = t.leute.ort(m.id).filter(|p| kaempft && !k.is_position_behind(*p)) else { continue };
                let kopf = k.unproject_position(p + Vector3::UP * 1.75);
                let hoch = (k.unproject_position(p) - kopf).length();
                let px = (hoch * 0.42).clamp(30., 46.);
                let bild = truppe::leben(&self.welt, m, &mut t.hinweise);
                let oben = if bild.is_some() { px * 0.5 + 8. } else { 0. };
                // Bow, spear and helmet reach above the head.
                let q = kopf - Vector2::new(0., hoch * 0.07 + 3.);
                if let Some(b) = bild {
                    aus.push((p.distance_to(auge), (q, Some(b), px)));
                }
                let breit = (hoch * 0.34).max(18.);
                belegt.push(Rect2::new(q - Vector2::new(breit, oben), Vector2::new(2. * breit, oben + hoch * 0.7)));
            }
        }
        // Where the wall is threatened stands a shield. Out of sight, it waits at the edge of the picture on that side.
        let mut alarm: Vec<(u32, Vector2, Ort, usize)> = vec![];
        belegt.extend(t.tafel.verstellt());
        for (id, o, koepfe) in self.welt.brennpunkte() {
            // Over a gate it has to clear the roof, over people a good metre of air.
            let tor = self.welt.bauten.iter().any(|b| b.art == Art::Tor && abstand(b.ort, o) < 0.1);
            let p = Vector3::new(o[0], self.welt.land.y(o) + if tor { 7. } else { 3.3 }, o[1]);
            let mitte = gross / 2.;
            let mut q = k.unproject_position(p);
            if k.is_position_behind(p) {
                q = mitte - (q - mitte).normalized_or_zero() * gross.x;
            }
            // Room for the bars above and below and the messages on the right.
            let (oben, unten) = (Vector2::new(60., 210.), gross - Vector2::new(390., 130.));
            let m = (oben + unten) / 2.;
            let d = q - m;
            let halb = (unten - oben) / 2.;
            let zu = (d.x.abs() / halb.x).max(d.y.abs() / halb.y).max(1.);
            let an = m + d / zu;
            let an = if zu > 1. { an } else { an - Vector2::new(0., 42.) };
            // The bar in the middle is flat, there it may go higher.
            let platz = truppe::freier_platz(an, 50., &belegt, |p| {
                let y = if p.x > 380. && p.x < gross.x - 440. { if self.tempo == 0. { 165. } else { 120. } } else { oben.y };
                p.x > oben.x && p.x < unten.x && p.y > y && p.y < unten.y
            });
            // It glides, or it would jump with every step they take.
            let wo = self.schild.iter().find(|s| s.0 == id && (s.1 - platz).length() < 260.).map_or(platz, |s| s.1.lerp(platz, 0.14));
            // Two lots at two gates, two shields.
            belegt.push(Rect2::new(wo - Vector2::new(42., 42.), Vector2::new(84., 84.)));
            alarm.push((id, wo, o, koepfe));
        }
        aus.sort_by(|a, b| b.0.total_cmp(&a.0));
        let aus: Vec<_> = aus.into_iter().map(|a| a.1).collect();
        t.tafel.schweben(&aus);
        self.blasen = blasen;
        t.tafel.warnen(&alarm.iter().map(|a| (a.1, a.3)).collect::<Vec<_>>());
        self.schild = alarm;
    }
    /// erzaehler, zweiter, nochmal, a number, a posture, a cart, a trade, a role, or whoever carries this ware.
    fn wen(&self, wort: &str) -> Option<u32> {
        let v = self.welt.vorfall.as_ref();
        match wort {
            "erzaehler" => v.map(|v| v.mensch).or(self.welt.szene.as_ref().map(|s| s.mensch)).or(self.nah),
            "zweiter" => v.and_then(|v| v.zweiter),
            "nochmal" => self.nah,
            "neuling" => self.welt.leute.iter().find(|m| m.buendel && m.drin.is_none()).map(|m| m.id),
            n if n.parse::<u32>().is_ok() => n.parse().ok(),
            n => {
                let passt = |m: &&regeln::leute::Mensch| {
                    let art = m.arbeit.and_then(|a| self.welt.bau(a)).map_or(String::new(), |b| tafel::schluessel(b.art.name()));
                    let rolle = format!("{:?}", m.rolle).chars().take_while(|c| c.is_alphabetic()).collect::<String>();
                    let traegt = m.traegt.map_or(String::new(), |t| format!("{:?}", t.0));
                    m.drin.is_none() && [format!("{:?}", m.haltung), format!("{:?}", m.fuhre), format!("{:?}", m.wer), rolle, traegt, art].iter().any(|x| x.eq_ignore_ascii_case(n))
                };
                self.welt.leute.iter().find(passt).map(|m| m.id)
            }
        }
    }
    /// The camera at the side of whoever is followed.
    fn begleiten(&mut self, dt: f32) {
        let Some(mut b) = self.beobachter.take() else { return };
        // Behind a closed door there is nothing to see.
        for _ in 0..600 {
            if b.werkstatt || self.welt.wer(b.id).is_none_or(|m| m.drin.is_none()) {
                break;
            }
            self.welt.schritt();
        }
        let sicht = self.base().get_viewport();
        if let (Some(t), Some(m), Some(sicht)) = (&mut self.teile, self.welt.wer(b.id), sicht) {
            let p = t.leute.ort(m.id);
            let o = p.map_or(m.ort, |p| [p.x, p.z]);
            t.kamera.fuesse = p.map(|p| p.y);
            let k = t.kamera.soll;
            let dach = |p| t.haeuser.dach(&self.welt, p);
            if !b.bleibt && !b.steht && beobachten::stoert(&self.welt, dach, o, k.dreh, k.weit, k.neig) > 49. {
                let ziel = beobachten::freie_seite(&self.welt, dach, o, k.dreh, k.weit, k.neig);
                t.kamera.soll.dreh += (ziel - k.dreh).clamp(-1.6 * dt, 1.6 * dt);
            }
            if b.werkstatt {
                // The workshop stays in view, whoever comes and goes.
            } else if !b.steht {
                (t.kamera.soll.x, t.kamera.soll.z) = (o[0], o[1]);
            } else if let Some(r) = self.welt.requisiten.iter().rev().find(|r| r.tempo > 0. || r.flug.is_some() || matches!(r.bei, regeln::requisit::Bei::Hand(_)))
                && abstand(r.ort, [k.x, k.z]) > 1.1
            {
                // It stands until something is carried off.
                t.kamera.springe(r.ort[0], r.ort[1]);
                t.kamera.soll = kamera::Blick { x: r.ort[0], z: r.ort[1], dreh: beobachten::freie_seite(&self.welt, dach, r.ort, k.dreh, k.weit, k.neig), ..k };
                t.kamera.ist = t.kamera.soll;
            }
            if b.knipsen(&self.welt, &sicht, dt) {
                return;
            }
        } else {
            return;
        }
        self.beobachter = Some(b);
    }
    /// The next order of a recorded game.
    fn spielen(&mut self, dt: f32) {
        if self.beobachter.is_some() {
            return;
        }
        #[cfg(werkzeug)]
        if self.live_foto() || self.live_suche(dt * self.tempo.max(0.)) {
            return;
        }
        let mass = self.base().get_window().map_or(1., |f| f.get_content_scale_factor());
        if let Some(s) = &mut self.spur {
            s.mass = mass;
        }
        let sicht = self.base().get_viewport().filter(|_| self.probe.is_some());
        if let (Some(p), Some(sicht)) = (&mut self.probe, sicht) {
            let leer = self.spur.as_ref().is_none_or(|s| s.ereignisse.is_empty());
            if p.bild(&sicht, leer) {
                return;
            }
            if p.fertig() {
                godot_print!("{}", p.zeile());
                self.probe = None;
            }
        }
        // A film counts in pictures of a thirtieth, also when a trial run shows only every third.
        let takt = if Os::singleton().has_feature("movie") { (dt * 30.).round().clamp(1., 6.) as i32 } else { 1 };
        let Some(l) = self.spur.as_mut().and_then(|s| (0..takt).find_map(|_| s.naechste())) else { return };
        #[cfg(werkzeug)]
        if self.live_befehl(&l) {
            return;
        }
        self.befehl(&l);
    }
    /// One line of a trace.
    fn befehl(&mut self, l: &[String]) {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let rest = l[1..].join(" ");
        if let ("blick", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.kamera.soll = kamera::Blick { x: z(1), z: z(2), dreh: z(3).to_radians(), weit: z(4), neig: z(5) };
            t.kamera.ist = t.kamera.soll;
            return;
        }
        // fahrt SECONDS X Z TURN DISTANCE TILT …: glides from where the camera is through these views.
        if let ("fahrt", Some(t)) = (l[0].as_str(), &self.teile) {
            let mut punkte = vec![t.kamera.ist];
            punkte.extend((2..l.len()).step_by(5).map(|i| kamera::Blick { x: z(i), z: z(i + 1), dreh: z(i + 2).to_radians(), weit: z(i + 3), neig: z(i + 4) }));
            self.fahrt = (punkte.len() > 1).then(|| spur::Flug { punkte, um: 0., dauer: z(1).max(0.1) });
            return;
        }
        if l[0] == "tempo" {
            self.tempo = z(1);
            return;
        }
        // bis WORD [@ X Z RADIUS]: time passes unseen until somebody out of doors does or carries this there.
        // vor SECONDS WORD [@ X Z RADIUS]: the same, but stops that long before it happens.
        if l[0] == "vor" || l[0] == "bis" && (l.len() == 2 || l.contains(&"@".to_string())) {
            let frueher = if l[0] == "vor" { z(1) as f64 } else { 0. };
            let was = if l[0] == "vor" { l[2..].join(" ") } else { rest.clone() };
            let (wort, wo) = was.split_once(" @ ").unwrap_or((&was, ""));
            let v: Vec<f32> = wo.split(' ').filter_map(|x| x.parse().ok()).collect();
            let da = |w: &Welt| w.leute.iter().any(|m| m.drin.is_none() && tat(w, m).contains(wort) && (v.len() < 3 || abstand(m.ort, [v[0], v[1]]) < v[2]));
            let von = self.welt.zeit;
            let ende = von + 2. * regeln::TAG as f64;
            if frueher > 0. {
                let mut w = self.welt.clone();
                while !da(&w) && w.zeit < ende {
                    w.schritt();
                }
                while self.welt.zeit < w.zeit - frueher {
                    self.welt.schritt();
                }
            } else {
                while !da(&self.welt) && self.welt.zeit < ende {
                    self.welt.schritt();
                }
            }
            godot_print!("SPUR {rest} nach {:.0} s um {:.1}", self.welt.zeit - von, self.welt.stunde());
            return;
        }
        // fenster WIDTH HEIGHT: as if somebody pulled at its corner.
        if let ("fenster", Some(mut f)) = (l[0].as_str(), self.base().get_window()) {
            f.set_size(Vector2i::new(z(1) as i32, z(2) as i32));
            return;
        }
        // messen [lang]: what tells how fast this machine draws, as from the menu.
        if l[0] == "messen" {
            return self.post.borrow_mut().push(Wunsch::Messen(rest == "lang"));
        }
        // flug [lang]: the flight of "Leistung messen" over the village that is there, ends the game with its numbers.
        if l[0] == "flug" {
            self.messung = Some(if rest == "lang" { messung::Messung::neu(true) } else { messung::Messung::flug() });
            return self.teile.iter_mut().for_each(|t| t.kamera.flug = 0.);
        }
        // stand sichern|laden|neu N: saves, loads or begins a village, as the menu does.
        if l[0] == "stand" {
            let i = z(2);
            let w = match l.get(1).map(String::as_str) {
                Some("sichern") => Wunsch::Speichern(i as u32),
                Some("laden") => Wunsch::Laden(i as u32),
                Some("neu") => Wunsch::Neu(i as u64),
                _ => return godot_print!("SPUR kennt nicht: {}", l.join(" ")),
            };
            self.post.borrow_mut().push(w);
            return;
        }
        // stolpern PART PICTURES: this part of the picture breaks off that often, "Bild" the picture as a whole. The game has to go on.
        if l[0] == "stolpern" {
            heil::stolpern(&l[1..l.len() - 1].join(" "), z(l.len() - 1) as u32);
            return;
        }
        // wo: where the camera is and what time it is there.
        if let ("wo", Some(t)) = (l[0].as_str(), &self.teile) {
            let b = t.kamera.ist;
            godot_print!("SPUR wo blick {} {} {} {} {}, Zeit {} um {:.3}", b.x, b.z, b.dreh.to_degrees(), b.weit, b.neig, self.welt.zeit, self.welt.stunde());
            return;
        }
        // los: the film begins here, whatever came before is cut off.
        if l[0] == "los" {
            godot_print!("SPUR los {:.3}", self.uhr);
            return;
        }
        // fort WORD: hides whatever is drawn with a shader of that name, zurueck shows it again. For measuring what it costs.
        if l[0] == "fort" || l[0] == "zurueck" {
            if let Some(s) = &mut self.stufen {
                s.sag();
            }
            let wort = l.get(1).cloned().unwrap_or_default();
            let (mut n, mut reihe) = (0, vec![self.base().get_tree().get_root().unwrap().upcast::<Node>()]);
            while let Some(k) = reihe.pop() {
                reihe.extend(k.get_children().iter_shared());
                let stoff = |m: Option<Gd<Material>>| {
                    m.and_then(|m| m.try_cast::<ShaderMaterial>().ok()).and_then(|m| m.get_shader()).map(|s| s.get_path().to_string()).unwrap_or_default()
                };
                let netz = |m: Option<Gd<Mesh>>| m.map(|m| (0..m.get_surface_count()).any(|i| stoff(m.surface_get_material(i)).contains(&wort))).unwrap_or(false);
                let Ok(mut g) = k.try_cast::<GeometryInstance3D>() else { continue };
                let hat = stoff(g.get_material_override()).contains(&wort)
                    || match g.clone().try_cast::<MeshInstance3D>() {
                        Ok(m) => netz(m.get_mesh()) || (0..m.get_surface_override_material_count()).any(|i| stoff(m.get_surface_override_material(i)).contains(&wort)),
                        _ => {
                            g.clone().try_cast::<MultiMeshInstance3D>().ok().and_then(|m| m.get_multimesh()).is_some_and(|m| netz(m.get_mesh()))
                                || g.clone().try_cast::<GpuParticles3D>().is_ok_and(|p| netz(p.get_draw_pass_mesh(0)))
                        }
                    };
                if hat {
                    n += 1;
                    let alt = (g.get_layer_mask(), g.get_cast_shadows_setting());
                    if l[0] == "fort" {
                        g.set_meta("fort", &varray![alt.0 as i64, alt.1.ord() as i64].to_variant());
                        g.set_layer_mask(1 << 19);
                        g.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
                    } else if g.has_meta("fort") {
                        let alt: VarArray = g.get_meta("fort").to();
                        g.set_layer_mask(alt.at(0).to::<i64>() as u32);
                        g.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::from_ord(alt.at(1).to::<i64>() as i32));
                        g.remove_meta("fort");
                    }
                }
            }
            if l[0] == "fort" {
                t_kamera_ohne(&mut self.teile);
            }
            godot_print!("SPUR {} {wort}: {n}", l[0]);
            return;
        }
        // guete schatten QUALITY | blende QUALITY SHAPE | gluehen BICUBIC [LEVEL STRENGTH …] | ssao QUALITY HALF BLUR | linse 0|1: what a finer or coarser finish costs.
        if l[0] == "guete" {
            use rendering_server::*;
            let mut r = RenderingServer::singleton();
            let luft = self.base().get_viewport().and_then(|v| v.find_world_3d()).and_then(|w| w.get_environment());
            match l.get(1).map_or("", |s| s) {
                "blende" => {
                    r.camera_attributes_set_dof_blur_quality(DofBlurQuality::from_ord(z(2) as i32), false);
                    r.camera_attributes_set_dof_blur_bokeh_shape(DofBokehShape::from_ord(z(3) as i32));
                }
                "gluehen" => {
                    r.environment_glow_set_use_bicubic_upscale(z(2) > 0.);
                    if let Some(mut u) = luft {
                        (3..l.len()).step_by(2).for_each(|i| u.set_glow_level(z(i) as i32, z(i + 1)));
                        godot_print!("SPUR gluehen {:?} {}", (0..7).map(|i| u.get_glow_level(i)).collect::<Vec<_>>(), u.is_glow_normalized());
                    }
                }
                "ssao" => r.environment_set_ssao_quality(EnvironmentSsaoQuality::from_ord(z(2) as i32), z(3) > 0., 0.5, z(4) as i32, 50., 300.),
                // linse 1: Godot's own, as far as the view needs one.
                "linse" => {
                    if let Some(mut k) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) {
                        k.set_attributes(landschaft::linse::godots().filter(|_| z(2) > 0.).as_ref());
                    }
                }
                "schatten" => r.directional_soft_shadow_filter_set_quality(ShadowQuality::from_ord(z(2) as i32)),
                // How many points a coarser shape may be off. 0: always the finest.
                "stufen" => drop(self.base().get_viewport().map(|mut v| v.set_mesh_lod_threshold(z(2)))),
                _ => {}
            }
            return;
        }
        // lampen SPECULAR: how much the lamps gleam, below 0 they are out.
        if l[0] == "lampen" {
            for o in self.base().find_children_ex("*").type_("OmniLight3D").owned(false).done().iter_shared() {
                let mut o = o.cast::<godot::classes::OmniLight3D>();
                o.set_param(light_3d::Param::SPECULAR, z(1).max(0.));
                if z(1) < 0. {
                    o.set_cull_mask(0);
                    o.set_layer_mask(0);
                    o.set_param(light_3d::Param::RANGE, 0.001);
                }
            }
            return;
        }
        // tiefe 0|1: how far away everything is instead of the picture, three bytes a point. Says where the camera stands and where it smokes, see werkzeug/auftritt.
        if l[0] == "tiefe" {
            let mut ich = self.base_mut();
            if let Some(mut k) = ich.get_node_or_null("Tiefenblatt") {
                k.queue_free();
                k.set_name("weg");
            }
            if z(1) > 0. {
                let mut s = Shader::new_gd();
                s.set_code("shader_type canvas_item; global uniform sampler2D vorabtiefe : filter_nearest; void fragment() { float d = clamp(textureLod(vorabtiefe, SCREEN_UV, 0.0).r, 0.0, 0.9999999); vec3 b = fract(d * vec3(1.0, 256.0, 65536.0)); COLOR = vec4(floor(b * 256.0) / 255.0, 1.0); }");
                let mut m = ShaderMaterial::new_gd();
                m.set_shader(&s);
                let mut f = ColorRect::new_alloc();
                f.set_material(&m);
                let mut c = CanvasLayer::new_alloc();
                c.set_name("Tiefenblatt");
                c.set_layer(120);
                c.add_child(&f);
                ich.add_child(&c);
                f.set_anchors_and_offsets_preset(control::LayoutPreset::FULL_RECT);
            }
            drop(ich);
            if let Some(t) = &self.teile {
                let k = &t.kamera.knoten;
                let g = k.get_global_transform();
                godot_print!("SPUR Auge {:?} {:?} {:?} {:?} {} {}", g.origin, g.basis.col_a(), g.basis.col_b(), g.basis.col_c(), k.get_fov(), k.get_near());
                for r in self.base().find_children_ex("*").type_("GPUParticles3D").owned(false).done().iter_shared() {
                    let r = r.cast::<GpuParticles3D>();
                    let p = r.get_global_position();
                    if r.is_visible_in_tree() && !k.is_position_behind(p) {
                        godot_print!("SPUR Kamin {:?} {:?} {}", p, k.unproject_position(p), r.is_emitting());
                    }
                }
            }
            return;
        }
        // shader natur/boden FILE: paints with the text of this file from now on. Two versions in one run, from the same spot.
        if l[0] == "shader" {
            let gut = std::fs::read_to_string(l.get(2).map_or("", |s| s)).map(|t| load::<Shader>(&format!("res://{}.gdshader", l[1])).set_code(&t));
            godot_print!("SPUR {rest} {}", gut.is_ok());
            return;
        }
        // grenze 88 60: whatever changes its form 88 metres away does so at 60.
        if l[0] == "grenze" {
            for g in self.base().find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared() {
                let mut g = g.cast::<GeometryInstance3D>();
                if g.get_visibility_range_begin() == z(1) && z(1) > 0. {
                    g.set_visibility_range_begin(z(2));
                }
                if g.get_visibility_range_end() == z(1) {
                    g.set_visibility_range_end(z(2));
                }
            }
            return;
        }
        // ecken: how many triangles the camera sees, by shader and mesh. What costs most stands first.
        if l[0] == "ecken" {
            self.ecken(&rest);
            return;
        }
        // still: no music, a film gets its own.
        if let ("still", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.ton.musik_laut = 0.;
            t.ton.regeln();
            return;
        }
        // begleite WORD N: stays with the nth one out of doors who does or carries this. Without a word it lets go.
        if l[0] == "begleite" {
            let wer = l.get(1).map(|w| w.replace('_', " ")).and_then(|w| self.welt.leute.iter().filter(|m| m.drin.is_none() && tat(&self.welt, m).contains(&w)).nth(z(2) as usize));
            godot_print!("SPUR begleitet {:?}", wer.map(|m| (&m.name, tat(&self.welt, m), m.ort)));
            self.begleitet = wer.map(|m| (m.id, None));
            return;
        }
        // uhr SEASON(0-3) HOUR [DAY 0-3]: forward to that moment without living through it.
        if l[0] == "uhr" {
            let tag = regeln::TAG as f64;
            // uhr heute HOUR: the same day, and the same weather front.
            if l.get(1).is_some_and(|w| w == "heute") {
                self.welt.zeit = tag * (self.welt.tag() as f64 + z(2) as f64 / 24.);
                return;
            }
            let jahr = tag * regeln::JAHRESZEIT as f64 * 4.;
            let ziel = tag * (z(1) as f64 * regeln::JAHRESZEIT as f64 + z(3) as f64 + z(2) as f64 / 24.);
            self.welt.zeit = (self.welt.zeit / jahr).floor() * jahr + jahr + ziel;
            self.welt.eis = self.welt.eis_um(self.welt.zeit);
            if let Some(t) = &mut self.teile {
                t.leute.neu_ankleiden();
            }
            return;
        }
        // blitz FAR [SEC]: lightning, so many metres away; it stands still for SEC.
        if l[0] == "blitz" {
            let weit = l.get(1).and_then(|w| w.parse().ok()).unwrap_or(120.);
            if let Some(t) = &mut self.teile {
                t.gewitter.haelt = z(2);
                t.gewitter.schlag(&t.kamera, weit);
            }
            return;
        }
        // regen: forward to the next hour with heavy rain.
        if l[0] == "regen" {
            let h = regeln::TAG as f64 / 24.;
            let jahr = regeln::TAG as f64 * regeln::JAHRESZEIT as f64 * 4.;
            let k = (1..4000).map(|k| self.welt.zeit + k as f64 * h * 0.5).find(|z| {
                let stunde = (z / h) % 24.;
                // regen abend: it lasts until after supper.
                let abend = rest == "abend";
                regeln::wetter::front((z / h) as f32 + if abend { 3. } else { 0. }) > 0.9
                    && regeln::wetter::winter((z / jahr).fract() as f32) == 0.
                    && if abend { 15.5..16.5 } else { 9. ..16. }.contains(&stunde)
            });
            self.welt.zeit = k.unwrap_or(self.welt.zeit);
            godot_print!("SPUR Regen {k:?}");
            return;
        }
        // hand KIND [NAME]: this house hangs at the mouse, over the nearest spot where it may stand. drueck: click where the mouse is.
        // mauer: the wall tool, ring: its proposal lies there. ecke DX DZ: pull its nearest corner this far. fertig: it gets built.
        // strich X Z X2 Z2: draw on the ground with the road tool.
        if let ("hand" | "nimm" | "drueck" | "mauer" | "ring" | "ecke" | "fertig" | "strich", Some(t)) = (l[0].as_str(), &self.teile) {
            let k = &t.kamera.knoten;
            let auf = |o: Ort| k.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1])) / self.spur.as_ref().map_or(1., |s| s.mass);
            let mitte = [t.kamera.ist.x, t.kamera.ist.z];
            let mut post = self.post.borrow_mut();
            match l[0].as_str() {
                "hand" => {
                    let Some(a) = Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == l[1]) else { return };
                    let orte = (0..3000).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.2)).map(|(w, l)| [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()]);
                    let o = orte.map(|o| setze_hin(&self.welt, a, o)).find(|h| h.2);
                    godot_print!("SPUR Hand {rest} {o:?}");
                    let p = o.map_or(self.maus, |o| auf(o.0));
                    let s = &mut self.spur.as_mut().unwrap().zeilen;
                    s.push_front(vec!["zeiger".into(), p.x.to_string(), p.y.to_string()]);
                    s.push_front(vec!["nimm".into(), l[1].clone()]);
                    l.get(2).iter().for_each(|n| s.push_front(vec!["profil".into(), n.to_string()]));
                }
                "nimm" => {
                    let a = Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == rest);
                    a.iter().for_each(|a| post.push(Wunsch::Modus(Modus::Bau(*a))));
                }
                "drueck" => {
                    let p = self.spur.as_ref().unwrap().maus;
                    self.spur.as_mut().unwrap().klick(p, MouseButton::LEFT);
                }
                "mauer" => post.push(Wunsch::Modus(Modus::Zug)),
                "ring" => post.push(Wunsch::RingVorschlag),
                "fertig" => post.push(Wunsch::ZugFertig),
                "ecke" | "strich" => {
                    let (a, b) = if l[0] == "ecke" {
                        let Some(a) = self.entwurf.punkte.iter().copied().min_by(|a, b| abstand(*a, mitte).total_cmp(&abstand(*b, mitte))) else { return };
                        (a, [a[0] + z(1), a[1] + z(2)])
                    } else {
                        post.push(Wunsch::Modus(Modus::Reihe(Art::Weg)));
                        ([z(1), z(2)], [z(3), z(4)])
                    };
                    let (a, b) = (auf(a), auf(b));
                    self.spur.as_mut().unwrap().zeilen.push_front(["zieh".into()].into_iter().chain([a.x, a.y, b.x, b.y].map(|x| x.to_string())).collect());
                }
                _ => {}
            }
            return;
        }
        // wert NAME X …: other values of the light, see landschaft::licht.
        if let ("wert", Some(t)) = (l[0].as_str(), &mut self.teile) {
            for p in l[1..].chunks(2) {
                t.natur.stelle(&p[0], p[1].parse().unwrap_or(0.));
            }
            return;
        }
        // mess NAME: in which picture the next order shows, see klickprobe.rs.
        if l[0] == "mess" {
            self.probe = Some(klickprobe::Klickprobe::neu(rest));
            return;
        }
        // masse [WORDS BUTTONS]: what is smaller than that, in points of the window.
        if let ("masse", Some(t)) = (l[0].as_str(), &self.teile) {
            let k = self.spur.as_ref().map_or(1., |s| s.mass);
            let bis = |i: usize, sonst: f32| if z(i) > 0. { z(i) } else { sonst };
            godot_print!("SPUR Maße {:?}: {}", self.blatt, klickprobe::masse(&t.tafel.wurzel, k, bis(1, 16.), bis(2, 28.)));
            return;
        }
        // zaehle LABEL: the graphics time of the next thirty pictures. msaa N, teil NODE 0|1 to try what costs what.
        if l[0] == "zaehle" {
            self.zaehlt = Some((rest, vec![]));
            return;
        }
        // rast 0|1|2: a trace lets the machine rest as in the game, with 2 as if another window were in front.
        if l[0] == "rast" {
            self.spur.iter_mut().for_each(|s| s.rast = z(1) as u8);
            return;
        }
        // profil NAME [PICTURES]: what they cost on the processor. klein SCALE: fewer points, only to measure faster.
        if l[0] == "profil" {
            profil::beginne(&l[1], z(2).max(30.) as usize);
            return;
        }
        // teil NODE 0|1: a part of the picture away or back, to see what it costs. halt NODE 0|1: only its movement.
        if let ("teil" | "halt", Some(n)) = (l[0].as_str(), l.get(1).and_then(|n| self.base().find_child_ex(n).owned(false).done())) {
            let mut n = n.cast::<Node3D>();
            if l[0] == "teil" {
                n.set_visible(z(2) > 0.);
            } else {
                n.set_process_mode(if z(2) > 0. { node::ProcessMode::INHERIT } else { node::ProcessMode::DISABLED });
            }
            return;
        }
        // knoten: which kinds of nodes there are, how many are seen, and who among them works in every picture.
        if l[0] == "knoten" {
            let mut arten: std::collections::BTreeMap<String, [usize; 4]> = Default::default();
            let mut reihe = vec![self.base().get_tree().get_root().unwrap().upcast::<Node>()];
            while let Some(k) = reihe.pop() {
                reihe.extend(k.get_children_ex().include_internal(true).done().iter_shared());
                let n = arten.entry(k.get_class().to_string()).or_default();
                n[0] += 1;
                if n[0] == 1 {
                    godot_print!("KNOTEN {:<28} etwa {}", k.get_class(), k.get_path());
                }
                let sieht = k.clone().try_cast::<Node3D>().map(|n| n.is_visible_in_tree()).or_else(|k| k.try_cast::<CanvasItem>().map(|n| n.is_visible_in_tree())).unwrap_or(false);
                n[1] += sieht as usize;
                n[2] += (k.is_processing() || k.is_processing_internal()) as usize;
                n[3] += (k.is_physics_processing() || k.is_physics_processing_internal()) as usize;
            }
            for (a, [n, da, tut, takt]) in arten {
                godot_print!("KNOTEN {a:<28}{n:>6} da, {da:>5} zu sehen, {tut:>5} je Bild, {takt:>5} je Takt");
            }
            return;
        }
        if let ("klein", Some(mut v)) = (l[0].as_str(), self.base().get_viewport()) {
            v.set_scaling_3d_scale(z(1));
            return;
        }
        if let ("msaa", Some(mut v)) = (l[0].as_str(), self.base().get_viewport()) {
            landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][z(1) as usize % 3], z(2) > 0.);
            return;
        }
        // ohne: the picture alone.
        if let ("ohne", Some(t)) = (l[0].as_str(), &mut self.teile) {
            t.tafel.wurzel.set_modulate(Color::from_rgba(1., 1., 1., 0.));
            self.wahl = Wahl::Nichts;
            return;
        }
        // tier KIND DISTANCE TURN TILT: the nearest of its kind, best one that eats. hunger: all of them go and eat.
        if let ("tier" | "hunger", Some(t)) = (l[0].as_str(), &mut self.teile) {
            if l[0] == "hunger" {
                t.tiere.hungrig();
            } else if let Some((o, blick)) = t.tiere.finde(&l[1], [t.kamera.ist.x, t.kamera.ist.z]) {
                godot_print!("SPUR {} {o:?}", l[1]);
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), o, blick + z(3).to_radians(), z(2), z(4));
                t.kamera.soll = kamera::Blick { x: o[0], z: o[1], dreh, weit: z(2), neig: z(4) };
                t.kamera.ist = t.kamera.soll;
            }
            return;
        }
        // nah WER DISTANCE TURN TILT: WER is erzaehler, zweiter, nochmal, a number, a posture, a cart or a trade.
        // The turn counts from the face of that person: 0 looks into it.
        if l[0] == "nah" {
            let id = self.wen(&l[1]);
            let m = id.and_then(|i| self.welt.wer(i));
            godot_print!("SPUR nah {:?}", m.map(|m| (m.id, &m.name, m.ort, m.haltung, m.seit, m.drin, m.plan.front())));
            if let (Some(m), Some(t)) = (m, &mut self.teile) {
                if l.len() > 2 {
                    t.kamera.soll = kamera::Blick { x: 0., z: 0., dreh: m.blick + z(3).to_radians(), weit: z(2), neig: z(4) };
                }
                // The side with the fewest walls and trees between; only an open shed around the person may be in the way.
                let (o, b) = (m.ort, t.kamera.soll);
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), o, b.dreh, b.weit, b.neig);
                t.kamera.unterdach = true;
                t.kamera.springe(o[0], o[1]);
                t.kamera.soll.dreh = dreh;
                t.kamera.ist = t.kamera.soll;
                self.nah = id;
            }
            return;
        }
        // ding: on until somebody has fetched what the story needs.
        if l[0] == "ding" {
            let (n, ab) = (self.welt.requisiten.len(), self.welt.zeit);
            while self.welt.requisiten.len() <= n && self.welt.vorfall.is_some() && self.welt.zeit < ab + 260. {
                self.welt.schritt();
            }
            godot_print!("SPUR ding nach {:.0} s: {:?}, offen {}", self.welt.zeit - ab, self.welt.requisiten.last().map(|r| (r.was, r.bei)), self.welt.vorfall.is_some());
            return;
        }
        // buehne DISTANCE TURN TILT [SECONDS EVERY PREFIX]: the story with all that belongs to it, seen from the front of who tells it.
        if l[0] == "buehne" {
            let nr = self.welt.vorfall.as_ref().map(|v| (v.mensch, v.id)).or(self.welt.szene.as_ref().map(|s| (s.mensch, s.requisiten)));
            let Some((id, nr)) = nr else { return };
            let Some((o, blick)) = self.welt.wer(id).map(|m| (m.ort, m.blick)) else { return };
            for r in self.welt.requisiten.iter() {
                godot_print!("SPUR da {:?} {} {:.1?} hoch {:.2} {:?} {:?} {:.2}", r.was, r.i, r.ort, r.hoch, r.bei, r.regung, r.gross);
            }
            let nah = self.welt.requisiten_von(nr).filter(|r| abstand(r.ort, o) < 7. && r.bei == regeln::requisit::Bei::Boden).map(|r| r.ort);
            let alle: Vec<_> = nah.chain([o]).collect();
            let mitte = [0, 1].map(|k| alle.iter().map(|p| p[k]).sum::<f32>() / alle.len() as f32);
            if let Some(t) = &mut self.teile {
                let dreh = beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), mitte, blick + z(2).to_radians(), z(1), z(3));
                t.kamera.unterdach = true;
                t.kamera.springe(mitte[0], mitte[1]);
                t.kamera.soll = kamera::Blick { x: mitte[0], z: mitte[1], dreh, weit: z(1), neig: z(3) };
                t.kamera.ist = t.kamera.soll;
            }
            self.nah = Some(id);
            if l.len() > 6 {
                let mut b = beobachten::Beobachter::neu(id, z(4), z(5), l[6].clone());
                b.steht = true;
                self.beobachter = Some(b);
            }
            return;
        }
        // beobachte WER SECONDS EVERY DISTANCE TILT PREFIX [TURN]: the camera walks along, sheets of pictures as PREFIX-0.png …
        // With a turn, counted from the face like in nah, it keeps to that side whatever stands there.
        if l[0] == "beobachte" {
            let id = self.wen(&l[1]);
            let Some(m) = id.and_then(|i| self.welt.wer(i)).filter(|_| l.len() > 6) else {
                godot_print!("SPUR beobachte: niemand für {}", l[1]);
                return;
            };
            godot_print!("SPUR beobachte {} {} {:?}", m.id, m.name, m.ort);
            if let Some(t) = &mut self.teile {
                let dreh = if l.len() > 7 {
                    m.blick + z(7).to_radians()
                } else {
                    beobachten::freie_seite(&self.welt, |p| t.haeuser.dach(&self.welt, p), m.ort, m.blick + 0.9, z(4), z(5))
                };
                t.kamera.soll = kamera::Blick { x: m.ort[0], z: m.ort[1], dreh, weit: z(4), neig: z(5) };
                (t.kamera.ist, t.kamera.unterdach) = (t.kamera.soll, true);
            }
            let mut b = beobachten::Beobachter::neu(m.id, z(2), z(3), l[6].clone());
            b.bleibt = l.len() > 7;
            self.beobachter = Some(b);
            self.nah = id;
            return;
        }
        // werkstatt HOUSE SECONDS EVERY DISTANCE TILT PREFIX [TURN [X Z]]: waits for work there, then looks on from one spot.
        // The turn counts from the front of the house, X Z are metres in its own frame.
        if l[0] == "werkstatt" {
            let Some((id, dreh, o)) =
                l[1].parse().ok().and_then(|i| self.welt.bau(i)).map(|b| (b.id, b.dreh, b.welt(if l.len() > 9 { [z(8), z(9)] } else { [0., b.art.plan().mass[1] * 0.3] })))
            else {
                godot_print!("SPUR werkstatt: kein Haus {}", l[1]);
                return;
            };
            // For the picture it wants for nothing.
            if let Some(b) = self.welt.bauten.iter_mut().find(|b| b.id == id) {
                b.betrieb = regeln::bauen::Betrieb::Immer;
                let (ein, aus) = b.rezept().map_or((&[][..], &[][..]), |r| (r.1, r.2));
                let mal = if b.art == regeln::Art::Salzerei { 1 } else { 2 };
                ein.iter().for_each(|&(w, n)| b.lager[w] = b.lager[w].max(mal * n));
                aus.iter().for_each(|&(w, _)| b.lager[w] = b.lager[w].min(if mal == 1 { 0 } else { 4 }));
            }
            // Where nobody stands at a bench there is nothing to wait for.
            let geduld = if self.welt.bau(id).is_some_and(|b| matches!(b.art.weise(), regeln::bauen::Weise::Keine | regeln::bauen::Weise::Fuhre | regeln::bauen::Weise::Herberge))
                || self.welt.stunde() < 17. && self.welt.bau(id).is_some_and(|b| b.art == regeln::Art::Taverne)
            {
                3.
            } else {
                700.
            };
            // A grip of the trade itself, not of an errand, and at the mine where one sees it.
            let tief = self.welt.bau(id).is_some_and(|b| b.art == regeln::Art::Stollen);
            let arbeitet = |m: &regeln::leute::Mensch| {
                use regeln::leute::{Tun, Wirkung::*};
                matches!(m.plan.front(), Some(Tun::Tu(h, _, w)) if *h == m.haltung && !matches!(w, Nimm(..) | Gib(..)) && (*h != regeln::Haltung::Stehen || m.drin.is_none() && matches!(w, Werkt(_))))
                    && !(tief && m.haltung == regeln::Haltung::Graben)
            };
            let ab = self.welt.zeit;
            let wer = loop {
                let tut = |m: &&regeln::leute::Mensch| {
                    use regeln::Haltung::*;
                    m.arbeit == Some(id)
                        && m.seit < 0.3
                        && arbeitet(m)
                        && matches!(
                            m.haltung,
                            Faellen
                                | Hacken
                                | Saegen
                                | Graben
                                | Angeln
                                | Scheren
                                | Kneten
                                | Schmieden
                                | Gluehen
                                | Einmaischen
                                | Abfuellen
                                | Abschrecken
                                | Brechen
                                | Heben
                                | Jaeten
                                | Setzen
                                | Saeen
                                | Sicheln
                                | Fegen
                                | Stehen
                        )
                };
                if let Some(m) = self.welt.leute.iter().find(tut).or_else(|| self.welt.leute.iter().find(|m| m.arbeit == Some(id)).filter(|_| self.welt.zeit > ab + geduld)) {
                    break m.id;
                }
                if self.welt.zeit > ab + geduld + 1. {
                    godot_print!("SPUR werkstatt: niemand arbeitet in {id}");
                    match self.welt.leute.first() {
                        Some(m) => break m.id,
                        None => return,
                    }
                }
                self.welt.schritt();
            };
            godot_print!("SPUR werkstatt {id}, {} {:?} nach {:.0} s", self.welt.wer(wer).unwrap().name, self.welt.wer(wer).unwrap().haltung, self.welt.zeit - ab);
            // werkstatt … bei: the camera goes to where the worker is, and looks from before them.
            let (o, dreh) = self.welt.wer(wer).filter(|_| l.get(8).is_some_and(|x| x == "bei")).map_or((o, dreh), |m| (m.ort, m.blick));
            if let Some(t) = &mut self.teile {
                t.kamera.unterdach = true;
                t.kamera.springe(o[0], o[1]);
                t.kamera.soll = kamera::Blick { x: o[0], z: o[1], dreh: dreh + z(7).to_radians(), weit: z(4), neig: z(5) };
                t.kamera.ist = t.kamera.soll;
            }
            let mut b = beobachten::Beobachter::neu(wer, z(2), z(3), l[6].clone());
            (b.steht, b.werkstatt) = (true, true);
            self.beobachter = Some(b);
            self.nah = Some(wer);
            return;
        }
        if l[0] == "tafelweg" {
            if let Some(t) = &mut self.teile {
                t.tafel.wurzel.set_visible(false);
            }
            return;
        }
        // bis WER POSTURE|hand [SECONDS]: time runs unseen until somebody does this. WER can be jemand, or paar for two side by side.
        if l[0] == "bis" {
            let mut n = 0;
            let v = self.welt.vorfall.as_ref();
            let (erster, zweiter) = (v.map(|v| v.mensch), v.and_then(|v| v.zweiter));
            while (n as f32) * SCHRITT < if z(3) > 0. { z(3) } else { 400. } {
                let id = match l[1].as_str() {
                    "erzaehler" => erster,
                    "zweiter" => zweiter,
                    "nochmal" => self.nah,
                    n => n.parse().ok(),
                };
                let tut = |m: &regeln::leute::Mensch| match l[2].as_str() {
                    "hand" => m.gefasst,
                    h => format!("{:?}", m.haltung).eq_ignore_ascii_case(h) && m.seit < 0.3 && m.drin.is_none(),
                };
                // A stretcher in this stage, seen from the one in front.
                if l[1] == "trage"
                    && let Some(h) = self.welt.tragen.iter().filter(|t| format!("{:?}", t.stufe).starts_with(&l[2])).find_map(|t| t.helfer.filter(|_| t.seit > 0.1))
                {
                    self.nah = Some(h[0]);
                    break;
                }
                let zu_zweit = |m: &regeln::leute::Mensch| self.welt.leute.iter().any(|n| n.id != m.id && n.haltung == m.haltung && abstand(n.ort, m.ort) < 1.07);
                if let Some(m) = self.welt.leute.iter().find(|m| (Some(m.id) == id || l[1] == "jemand" || l[1] == "paar" && zu_zweit(m)) && tut(m)) {
                    self.nah = Some(m.id);
                    break;
                }
                self.welt.schritt();
                n += 1;
            }
            godot_print!("SPUR bis {} nach {:.1} s", l[2], n as f32 * SCHRITT);
            return;
        }
        // tu WER POSTURE SECONDS [X Z FACE]: somebody poses, where one can see it.
        if l[0] == "tu" {
            let h = serde_json::from_value::<regeln::leute::Haltung>(serde_json::Value::String(l[2].clone()));
            let id = if l[1] == "nochmal" { self.nah } else { l[1].parse().ok() };
            if let (Ok(h), Some(m)) = (h, self.welt.leute.iter_mut().find(|m| Some(m.id) == id)) {
                m.plan = [regeln::leute::Tun::Tu(h, z(3), regeln::leute::Wirkung::Nichts)].into();
                m.pfad.clear();
                m.drin = None;
                m.traegt = None;
                if l.len() > 5 {
                    (m.ort, m.blick) = ([z(4), z(5)], z(6).to_radians());
                }
            }
            return;
        }
        // The answer to a story without its panel.
        if l[0] == "antwort" {
            godot_print!("SPUR antwort {:?}", self.welt.befehl(Befehl::Entscheide(z(1) as u8)));
            return;
        }
        // Everybody within reach of the camera, for the record.
        if l[0] == "wer" {
            let Some(t) = &self.teile else { return };
            for m in self.welt.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, [t.kamera.ist.x, t.kamera.ist.z]) < z(1).max(5.)) {
                godot_print!("SPUR wer {} {} {:.2?} {:.2} {:?} {:.1} {:?} {:?}", m.id, m.name, m.ort, m.blick, m.haltung, m.seit, m.traegt, m.plan.front());
            }
            return;
        }
        let Some(t) = &self.teile else { return };
        if l[0] == "malt" {
            let punkte: Vec<Vector2> =
                (0..l.len() / 2).map(|i| [z(2 * i + 1), z(2 * i + 2)]).map(|o| t.kamera.knoten.unproject_position(Vector3::new(o[0], self.welt.land.y(o), o[1]))).collect();
            self.spur.as_mut().unwrap().male(&punkte);
            return;
        }
        let ort = match l[0].as_str() {
            "welt" => Some(t.kamera.knoten.unproject_position(Vector3::new(z(1), self.welt.land.y([z(1), z(2)]), z(2)))),
            "platz" => self.plaetze.first().map(|p| t.kamera.knoten.unproject_position(Vector3::new(p.0[0], self.welt.land.y(p.0), p.0[1]))),
            "haus" => self
                .welt
                .bauten
                .iter()
                .find(|b| tafel::schluessel(b.art.name()) == rest)
                .map(|b| t.kamera.knoten.unproject_position(Vector3::new(b.ort[0], self.welt.land.y(b.ort) + 1.5, b.ort[1]))),
            // The thief of the night: over to him, or a click on him.
            // auftrag [N]: to the heap that lies ready for a lord, for the picture with N loads more in it.
            "auftrag" => {
                if let Some(a) = &mut self.welt.herren.auftrag {
                    a.gebracht += z(1) as u16;
                    godot_print!("SPUR Auftrag {:?} {} von {}, {:?}", a.ziel, a.gebracht, a.menge(), a.ort);
                    self.post.borrow_mut().push(Wunsch::Hin(a.ort));
                }
                return;
            }
            // szene NR [WORDING]: one of the scenes of the night, and over to it.
            "szene" => {
                self.welt.szene = None;
                let geht = self.welt.szene_beginnt(z(1) as u8, z(2) as u8, None);
                godot_print!("SPUR Szene {geht} {:?}", self.welt.szene);
                if let Some(s) = &self.welt.szene {
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(s.mensch)));
                }
                return;
            }
            // geschichte NAME [CASE]: lets one of the small stories begin and goes to who tells it.
            "geschichte" => {
                use regeln::vorfall::{Fremd as F, Sache as S};
                let was = match l[1].as_str() {
                    "kind" => S::Verlaufen,
                    "fund" => S::Fund,
                    "wette" => S::Wette,
                    "nachbar" => S::Nachbar,
                    "hochzeit" => S::Hochzeit,
                    "nickerchen" => S::Nickerchen,
                    "schlafwandler" => S::Schlafwandler,
                    "nachtsuche" => S::Nachtsuche,
                    "feuer" => S::Lagerfeuer,
                    "plan" => S::Morgenplan,
                    "wache" => S::Nachtwache,
                    "saenger" => S::Zecher,
                    "raschelt" => S::Raschelt,
                    "frueh" => S::Fruehauf,
                    "hahn" => S::Hahn,
                    "zettel" => S::Einkauf,
                    "herold" => S::Herold,
                    "bader" => S::Fremder(F::Bader),
                    "soldat" => S::Fremder(F::Soldat),
                    "pilger" => S::Fremder(F::Pilger),
                    "gauner" => S::Fremder(F::Gauner),
                    n if n.parse::<u8>().is_ok_and(|n| (n as usize) < regeln::klein::KLEIN.len()) => S::Klein(n.parse().unwrap()),
                    _ => S::Fremder(F::Spielmann),
                };
                if let S::Klein(k) = was {
                    self.welt.vorgeschichte(k);
                }
                self.welt.vorfall = None;
                // A second word is the wording or the case, for those that have several.
                let geht = match l.get(2).and_then(|x| x.parse().ok()) {
                    Some(f) if !matches!(was, S::Klein(_)) => self.welt.beginne_als(was, f),
                    _ if was == S::Herold => self.welt.herold(),
                    _ => self.welt.beginne(was),
                };
                godot_print!("SPUR Geschichte {was:?} {geht}");
                for _ in 0..4000 {
                    if self.welt.vorfall_offen().is_some() || self.welt.vorfall.is_none() {
                        break;
                    }
                    // However far the way is: here one wants to see it.
                    let bis = self.welt.zeit + 60.;
                    if let Some(v) = &mut self.welt.vorfall {
                        v.bis = v.bis.max(bis);
                    }
                    self.welt.schritt();
                }
                return;
            }
            "erzaehler" | "zweiter" => {
                let wer = self
                    .welt
                    .vorfall
                    .as_ref()
                    .and_then(|v| if l[0] == "zweiter" { v.zweiter } else { Some(v.mensch) })
                    .or(self.welt.meister_wartet().next().map(|x| x.mensch))
                    .and_then(|id| self.welt.wer(id));
                godot_print!("SPUR Erzähler {:?}", wer.map(|m| (&m.name, m.ort, m.haltung, m.drin)));
                if let Some(m) = wer {
                    let mut post = self.post.borrow_mut();
                    post.push(Wunsch::Hin(m.ort));
                    post.push(Wunsch::Wahl(Wahl::Mensch(m.id)));
                }
                return;
            }
            "dieb" | "hindieb" => {
                let d = self.welt.leute.iter().find(|m| self.welt.ist_dieb(m));
                godot_print!("SPUR Dieb {:?}", d.map(|d| (d.ort, d.haltung, d.traegt)));
                if l[0] == "hindieb" {
                    d.iter().for_each(|d| self.post.borrow_mut().push(Wunsch::Hin(d.ort)));
                    return;
                }
                d.and_then(|d| t.leute.ort(d.id)).map(|p| t.kamera.knoten.unproject_position(p + Vector3::new(0., 0.9, 0.)))
            }
            // anreden: a click on who has a story to tell, without moving the camera.
            "anreden" => {
                let wer = self.welt.vorfall.as_ref().map(|v| v.mensch);
                wer.and_then(|id| t.leute.ort(id)).map(|p| t.kamera.knoten.unproject_position(p + Vector3::new(0., 0.9, 0.)))
            }
            // Over to the nth cart on its way.
            "hinkarre" => {
                let o = self.welt.leute.iter().filter(|m| m.fuhre != regeln::leute::Fuhre::Hand).nth(z(1) as usize).map(|m| (m.ort, m.fuhre, m.traegt));
                godot_print!("SPUR Karre {o:?}");
                o.iter().for_each(|o| self.post.borrow_mut().push(Wunsch::Hin(o.0)));
                return;
            }
            // Over to the nth one out of doors who does or carries this.
            "hintat" => {
                let was = |m: &regeln::Mensch| format!("{:?} {:?}", m.haltung, m.traegt);
                let o = self.welt.leute.iter().filter(|m| m.drin.is_none() && was(m).contains(&l[1])).nth(z(2) as usize).map(|m| (m.ort, was(m)));
                godot_print!("SPUR Tat {o:?}");
                o.iter().for_each(|o| self.post.borrow_mut().push(Wunsch::Hin(o.0)));
                return;
            }
            "knopf" => spur::finde(&t.tafel.wurzel, &rest),
            "hin" => {
                let b = self.welt.bauten.iter().find(|b| tafel::schluessel(b.art.name()) == rest);
                self.post.borrow_mut().push(b.map_or(Wunsch::Hin([z(1), z(2)]), |b| Wunsch::Wahl(Wahl::Bau(b.id))));
                return;
            }
            "bild" => {
                if let Some(b) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()) {
                    b.save_png(&rest);
                }
                for m in self.welt.leute.iter().filter(|m| Welt::oben(m)) {
                    godot_print!("SPUR oben {} {:?} {:.0} s, {:?}", m.name, m.haltung, m.seit, t.leute.ort(m.id));
                }
                for b in self.welt.bauten.iter().filter(|b| !b.fertig()) {
                    godot_print!("SPUR baut {} {:.2} da {:.2}, Dach {:?}", b.art.name(), b.fortschritt, b.deckel(), b.dach.as_ref().map(|d| (d.von, d.bis)));
                }
                return;
            }
            // sturm X Z N: robbers at this spot, and nobody but the guards there are.
            "sturm" => {
                self.welt.ueberfall([z(1), z(2)], z(3) as u16);
                return;
            }
            // Everybody idle becomes a guard, and robbers come to meet them.
            "raub" => {
                // The nearest open ground, so that no roof hides it.
                let frei = |p: &Ort| {
                    self.welt.karte_frei(*p) && self.welt.bauten.iter().all(|b| abstand(b.ort, *p) > 8.5) && self.welt.land.baeume.iter().all(|b| abstand(b.ort, *p) > 4.)
                };
                let o = (0..900).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [z(1) + l * a.sin(), z(2) + l * a.cos()]).find(frei).unwrap_or([z(1), z(2)]);
                self.post.borrow_mut().push(Wunsch::Hin(o));
                godot_print!("SPUR Raub {o:?}");
                let turm = self.welt.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig()).map(|b| b.id);
                let turm = turm.or_else(|| {
                    let mut k = (0..4000).map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt())).map(|(a, l)| [o[0] + l * a.sin(), o[1] + l * a.cos()]);
                    k.find(|&p| self.welt.pruefe(Art::Wachturm, p, 0.).is_ok()).map(|p| self.welt.stelle_hin(Art::Wachturm, p, 0.))
                });
                if let Some(b) = self.welt.bauten.iter_mut().find(|b| Some(b.id) == turm) {
                    b.lager[Ware::Waffen] = 4;
                }
                self.welt.ueberfall([o[0], o[1] - z(4)], z(3) as u16);
                // Whoever has had enough goes home, and does not vanish on the square.
                let fern = self.welt.eingang();
                self.welt.banden.last_mut().unwrap().start = fern;
                let mut k = 0;
                for m in self.welt.leute.iter_mut().filter(|m| m.wer == regeln::Wer::Mann && m.rolle == Rolle::Dorf).take(z(3) as usize) {
                    k += 1;
                    m.arbeit = turm;
                    m.drin = None;
                    let f = (k - 1) as f32;
                    // Each beside his robber, close enough to begin at once.
                    m.ort = [o[0] + (1. + f * 0.35) * (f * 2.4).sin() + 0.2, o[1] + (1. + f * 0.35) * (f * 2.4).cos() + 1.5];
                    m.plan.clear();
                    m.pfad.clear();
                    m.posten = Some(o);
                }
                return;
            }
            // ueberfall X Z N: a raid from there, and nobody is put anywhere.
            "ueberfall" => {
                self.welt.ueberfall([z(1), z(2)], z(3) as u16);
                return;
            }
            // vergeht HOURS: that much time passes unseen.
            "vergeht" => {
                for _ in 0..(z(1) * 45. / SCHRITT) as usize {
                    self.welt.schritt();
                }
                return;
            }
            // fehde NR [neid]: a letter from the first, second or third lord. fehde suehne|hilfe|nein: the answer. fehde: how it stands.
            "fehde" => {
                use regeln::fehde::Antwort as A;
                let a = match l.get(1).map(|x| x.as_ref()) {
                    Some("suehne") => Some(A::Suehne),
                    Some("hilfe") => Some(A::Hilfe),
                    Some("nein") => Some(A::Standhalten),
                    _ => None,
                };
                match a {
                    Some(a) => godot_print!("SPUR Fehde {a:?} {:?}", self.welt.befehl(Befehl::Fehde(a))),
                    None if l.len() > 1 => self.welt.fehde_sofort(regeln::herren::Herr::ALLE[z(1) as usize % 3], l.get(2).is_some()),
                    None => {}
                }
                let f = self.welt.fehde();
                godot_print!(
                    "SPUR Fehde {:?} Pfahl {:?} Feld {:?} Feuer {:?}",
                    f.map(|f| (f.stand, f.seit, f.bis)),
                    self.welt.pfahlplatz(),
                    f.map(|f| f.feld),
                    self.welt.freundesfeuer()
                );
                return;
            }
            "zuzug" => {
                self.welt.familie_kommt(4);
                return;
            }
            // Time passes unseen, as if one had waited.
            // zumfest WEIT: as a click on the slip does it.
            "zumfest" => {
                if let (Some(f), Some(t)) = (self.welt.feiert(), &mut self.teile) {
                    t.kamera.soll.weit = z(1).max(8.);
                    t.kamera.springe(f.ort[0], f.ort[1]);
                }
                return;
            }
            "fest" => {
                self.welt.feste(if rest == "rang" { regeln::fest::Anlass::Rang } else { regeln::fest::Anlass::Wein });
                return;
            }
            // zeig trauer|lehrling|ader|baustelle|fremde: the rarer sheets.
            "zeig" => {
                let wahl = match rest.as_str() {
                    "trauer" => self.welt.haushalte.iter_mut().find(|h| h.haus.is_some()).and_then(|h| {
                        h.trauer = 1.;
                        h.haus.map(Wahl::Bau)
                    }),
                    "lehrling" => {
                        let wer = self.welt.dorf().find_map(|m| m.arbeit.map(|a| (m.id, a)));
                        let tag = self.welt.tag();
                        if let Some(b) = wer.and_then(|w| self.welt.bauten.iter_mut().find(|b| b.id == w.1)) {
                            b.lehre = wer.map(|w| (w.0, tag));
                        }
                        let bau = wer.map(|w| w.1);
                        bau.map(Wahl::Bau)
                    }
                    "pfad" => {
                        let ort = (0..6000).map(|k| (k as f32 * 2.399, 12. + (k as f32).sqrt() * 0.6)).map(|(w, l)| [l * w.sin(), l * w.cos()]);
                        let o = ort.into_iter().find(|&o| self.welt.land.trampelpfad(o) && self.welt.bauten.iter().all(|b| abstand(b.ort, o) > 13.));
                        self.post.borrow_mut().extend(o.map(Wunsch::Hin));
                        o.map(Wahl::Platz)
                    }
                    "ader" => Some(Wahl::Ader(z(2) as usize)),
                    "baustelle" => self.welt.bauten.iter().rev().find(|b| !b.fertig()).map(|b| Wahl::Bau(b.id)),
                    "bitte" => {
                        for _ in 0..60_000 {
                            if self.welt.bitten.iter().any(|b| b.stand == regeln::wunsch::Stand::Offen) {
                                break;
                            }
                            self.welt.schritt();
                        }
                        Some(Wahl::Bau(self.welt.bauten[0].id))
                    }
                    "lernt" => self.welt.bauten.iter().find_map(|b| b.lehre).map(|l| Wahl::Mensch(l.0)),
                    _ => self.welt.leute.iter().find(|m| m.rolle != Rolle::Dorf).map(|m| Wahl::Mensch(m.id)),
                };
                if let Some(w) = wahl {
                    self.post.borrow_mut().push(Wunsch::Wahl(w));
                }
                return;
            }
            "schreib" => {
                if let Some(mut f) = FileAccess::open(&rest, file_access::ModeFlags::WRITE) {
                    f.store_string(&self.welt.speichern());
                }
                return;
            }
            // folge DAYS: does nothing but what Wendelin points at, to see how far that leads.
            "folge" => {
                let bis = self.welt.tag() + z(1) as u32;
                folgsam::folge(&mut self.welt, bis, z(2) > 0., &mut |z| godot_print!("SPUR {z}"));
                return;
            }
            "bestohlen" => {
                for _ in 0..80_000 {
                    if self.welt.taten.last().is_some_and(|x| x.weg) {
                        break;
                    }
                    self.welt.schritt();
                }
                let b = self.welt.taten.last().map(|x| (x.bau, x.ware, x.menge, x.warum));
                godot_print!("SPUR Tat {b:?}");
                if let Some(b) = b {
                    self.post.borrow_mut().push(Wunsch::Wahl(Wahl::Bau(b.0)));
                }
                return;
            }
            "lauf" => {
                for _ in 0..(z(1) / SCHRITT) as usize {
                    self.welt.schritt();
                }
                return;
            }
            "ende" => {
                if let Some(s) = &mut self.stufen {
                    s.sag();
                }
                self.base().get_tree().quit();
                return;
            }
            _ => None,
        };
        match ort {
            Some(p) => self.spur.as_mut().unwrap().klick(p, MouseButton::LEFT),
            None => godot_print!("SPUR nicht gefunden: {}", l.join(" ")),
        }
        let b: Vec<String> = self.welt.bauten.iter().skip(6).map(|b| format!("{} {:.2}", b.art.name(), b.fortschritt)).collect();
        godot_print!("SPUR {} -> {:?} {:?} {:?} {} | {}", l.join(" "), self.modus, self.wahl, self.blatt, self.welt.offen, b.join(", "));
    }
    fn knipsen(&mut self, cpu_ms: f64) {
        let Some(sicht) = self.base().get_viewport() else { return };
        let Some(b) = &mut self.bilder else { return };
        b.noch -= 1;
        let mut rs = RenderingServer::singleton();
        let v = sicht.clone();
        rs.viewport_set_measure_render_time(v.get_viewport_rid(), true);
        b.cpu.push(cpu_ms);
        b.zeiten.push(rs.viewport_get_measured_render_time_gpu(v.get_viewport_rid()));
        if b.noch > 0 {
            return;
        }
        let bild = v.get_texture().and_then(|t| t.get_image());
        if let Some(bild) = bild {
            bild.save_png(&b.aus);
        }
        let mut z = b.zeiten.split_off(b.zeiten.len() / 2);
        z.sort_by(f64::total_cmp);
        let mut cpu = b.cpu.split_off(b.cpu.len() / 2);
        cpu.sort_by(f64::total_cmp);
        let n = cpu.len();
        godot_print!("Regeln und Bildvorbereitung über {n} Bilder, CPU Median {:.2} ms, P95 {:.2} ms", cpu[n / 2], cpu[n * 95 / 100]);
        let zeichnungen = rs.get_rendering_info(rendering_server::RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME);
        let ecken = rs.get_rendering_info(rendering_server::RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME);
        godot_print!("Start {} ms, {} Bilder je Sekunde", self.los_ms, Engine::singleton().get_frames_per_second());
        godot_print!("{} GPU {:.1} ms, {zeichnungen} Aufrufe, {ecken} Dreiecke", b.aus, z[z.len() / 2]);
        self.base().get_tree().quit();
    }
}
/// What somebody is, does and carries, as words to look for.
fn tat(w: &Welt, m: &regeln::Mensch) -> String {
    format!("{:?} {:?} {:?} {:?} {}", m.haltung, m.traegt, m.fuhre, m.rolle, if w.ist_wache(m) { "Wache" } else { "" })
}
/// Who has brought a village to its eighth day may build ahead in the next one.
const KENNERTAG: u32 = 8;
const EINSTELLUNGEN: &str = "user://einstellungen.cfg";
/// A switch about the picture. All of them are on until somebody turns them off.
pub(crate) fn will(was: &str) -> bool {
    einstellung("bild", was).unwrap_or(1.) > 0.5
}
/// Two fingers zoom like a wheel instead of moving the map.
pub(crate) fn wischt_nah() -> bool {
    einstellung("bild", "wischt_nah").unwrap_or(0.) > 0.5
}
fn einstellung(teil: &str, name: &str) -> Option<f32> {
    let mut c = ConfigFile::new_gd();
    if c.load(EINSTELLUNGEN) != godot::global::Error::OK || !c.has_section_key(teil, name) {
        return None;
    }
    c.get_value(teil, name).try_to::<f32>().ok()
}
fn merke(teil: &str, name: &str, wert: f32) {
    // A played trace leaves the player's own settings alone.
    if std::env::args().any(|a| a == "--spur") {
        return;
    }
    let mut c = ConfigFile::new_gd();
    c.load(EINSTELLUNGEN);
    c.set_value(teil, name, &wert.to_variant());
    c.save(EINSTELLUNGEN);
}

/// The camera does not look at layer 20: there lies what a measurement has put away.
fn t_kamera_ohne(teile: &mut Option<Teile>) {
    if let Some(t) = teile {
        let m = t.kamera.knoten.get_cull_mask();
        t.kamera.knoten.set_cull_mask(m & !(1 << 19));
    }
}

/// So many buildings every village starts with.
fn anfangsbauten() -> usize {
    static ZAHL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *ZAHL.get_or_init(|| Welt::neu(1).bauten.len())
}
/// What lies on the ground: yards, fields, gardens, lanes.
fn flaechen(welt: &Welt) -> Vec<Flaeche> {
    let mut f = vec![];
    for b in &welt.bauten {
        let mass = b.art.plan().mass;
        let art = match b.art {
            Art::Acker if b.fortschritt >= 1. => Belag::Acker,
            Art::Weide if b.fortschritt >= 1. => Belag::Weide,
            Art::Marktplatz => Belag::Markt,
            Art::Steinbruch | Art::Stollen => Belag::Bruch,
            Art::Fischer | Art::Tor | Art::Weg | Art::Mauer | Art::Eckturm => continue,
            _ => Belag::Hof,
        };
        // The castle stands on its own round court.
        let mass = if b.art == Art::Burg { [17., 17.] } else { mass };
        f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass, art });
        if art == Belag::Hof && b.art != Art::Burg {
            f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass: [mass[0] + 3.2, mass[1] + 3.2], art: Belag::Saum });
            f.push(Flaeche { ort: b.tuer(), dreh: b.dreh, mass: [2.4, 2.6], art: Belag::Hof });
        }
        // Dug over by hand, see Beete; the ground follows once half of it is done.
        if b.art == Art::Wohnhaus && welt.beet(b) > 0.5 {
            f.push(Flaeche { ort: b.garten([0., 0.]), dreh: b.dreh, mass: [4., 6.4], art: Belag::Beet });
        }
    }
    // Along the inside of the wall runs a lane, trodden by the masons and later by the guard.
    for b in welt.bauten.iter() {
        let Some(w) = &b.wehr else { continue };
        let (ort, mass) = if b.art == Art::Tor {
            (b.welt([0., -0.3]), [2.8, 6.4])
        } else if b.art == Art::Mauer {
            (b.welt([0., -0.95]), [abstand(w.a, w.b) + 1.2, 2.3])
        } else {
            (b.ort, [3.6, 3.6])
        };
        f.push(Flaeche { ort, dreh: b.dreh, mass, art: Belag::Gasse });
    }
    // Boulders before an arch would dam the brook: the masons rolled them away.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Mauer) {
        let Some(w) = &b.wehr else { continue };
        let l = abstand(w.a, w.b);
        if (0..=6).any(|k| welt.land.bachspiegel(b.welt([l * (k as f32 / 6. - 0.5), 0.])).is_some()) {
            f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass: [l + 1.5, 9.], art: Belag::Grab });
        }
    }
    // Nothing blooms in the well.
    f.push(Flaeche { ort: regeln::hof::PLATZ, dreh: 0.4, mass: [1.7, 1.7], art: Belag::Hof });
    // Whoever tends the graves pulls out what grows and rolls away what lies on them.
    let (s, c) = welt.bauten[0].dreh.sin_cos();
    f.extend(welt.graeber.iter().filter(|g| !g.offen).map(|g| Flaeche {
        ort: [g.ort[0] + 0.8 * s, g.ort[1] + 0.8 * c],
        dreh: welt.bauten[0].dreh,
        mass: [1.5, 3.2],
        art: Belag::Grab,
    }));
    f
}
/// How far it is into the evening, 1 at night.
fn abend(welt: &Welt) -> f32 {
    let ((auf, ab), h) = (welt.sonne(), welt.stunde());
    ((auf + 0.6 - h).max(h - ab + 0.9) / 0.9).clamp(0., 1.)
}
