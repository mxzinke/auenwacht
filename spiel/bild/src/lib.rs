//! Auenwacht in Godot: shows the rules, takes the mouse, changes nothing itself.
//!
//! godot --path godot                                 the game
//! godot --path godot -- --bild OUT [--ort x,z] ...   one picture, for checking
mod abdruck;
mod ablage;
mod akku;
mod anbauumriss;
mod aufbau;
mod auftritt;
mod benennen;
mod beobachten;
mod blickfeld;
mod boote;
mod brand;
mod bruchkran;
mod brunnen;
mod buch;
mod dunkel;
mod einfarbig;
mod eisloch;
mod faehrte;
mod fenster;
mod festplatz;
mod feuer;
mod fleck;
mod folgsam;
mod formen;
mod geraetschaft;
mod geschichten;
mod gewerk;
mod gewicht;
mod gewitter;
#[cfg(werkzeug)]
mod gliedmass;
mod glockenturm;
mod grab;
mod greifen;
mod grube;
mod guss;
mod haeuser;
mod hausbuchtexte;
mod hausrat;
mod heil;
mod herberge;
mod hof;
#[cfg(test)]
mod jahreslauf;
mod kamera;
mod karren;
mod kirche;
mod klickprobe;
mod kopfzeichen;
mod lagerplatz;
mod lampen;
#[cfg(test)]
mod langzeit;
#[cfg(test)]
mod leerlauf;
mod leute;
#[cfg(werkzeug)]
mod live;
#[cfg(target_os = "macos")]
mod mac;
mod maibaum;
mod merk;
mod merkblatt;
mod messung;
mod naht;
mod nebenan;
mod pfeile;
mod platzsuche;
mod rat;
mod raubzeug;
mod reif;
mod requisiten;
mod schau;
mod schein;
mod schirm;
mod sehne;
mod spaene;
mod spiel;
mod spur;
mod spuren;
mod standfuss;
mod steuerbeutel;
mod strecke;
mod tafel;
mod tauben;
mod texte;
mod tiere;
mod ton;
mod truppe;
mod tuer;
mod umzug;
mod vorgriff;
mod vorhang;
mod wappen;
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
use regeln::bauen::REVIER as WEITE;
use regeln::leute::Rolle;
use regeln::tal::ARTEN;
use regeln::welt::Was;
use regeln::{Art, Befehl, Ort, SCHRITT, Ware, Welt, abstand};
use spiel::{bauen::*, einstellungen::*, plaetze::*, speichern::*, zeichnen::*};
use tafel::{Blatt, Modus, Post, Tafel, Wahl, Wunsch};
use wendelin::Spruch;

struct Erweiterung;
#[gdextension]
unsafe impl ExtensionLibrary for Erweiterung {
    /// The first thing Godot asks, long before there is a window. The level itself is the usual one.
    fn min_level() -> godot::init::InitLevel {
        schirm::vor_dem_fenster();
        godot::init::InitLevel::Scene
    }
    fn on_stage_init(stufe: godot::init::InitStage) {
        if stufe == godot::init::InitStage::Scene {
            schirm::nach_dem_fenster();
        }
    }
}

struct Teile {
    natur: Landschaft,
    haeuser: haeuser::Haeuser,
    leute: leute::Leute,
    tiere: tiere::Tiere,
    requisiten: requisiten::Requisiten,
    hoefe: hof::Hoefe,
    brunnen: brunnen::Brunnenwerk,
    eisloecher: eisloch::Eisloecher,
    boote: boote::Boote,
    gruben: grube::Gruben,
    geraetschaft: geraetschaft::Geraetschaft,
    gewerke: gewerk::Gewerke,
    aufbau: aufbau::Aufbauten,
    lager: lagerplatz::Lagerplatz,
    braende: brand::Braende,
    fest: festplatz::Festplatz,
    winter: winterzeichen::Winterzeichen,
    wirkung: wirkung::Wirkung,
    gewitter: gewitter::Gewitter,
    lampen: lampen::Lampen,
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
/// What a new game begins with: the first camp in a whole wide land, with the neighbours in their castles.
fn neues_land(saat: u64, wie: &regeln::gruendung::Aufbruch) -> Welt {
    let mut w = Welt::gross_gegruendet(saat, wie);
    w.sitze_beziehen(wie.friedlich);
    w
}
/// A land nobody has played yet, with a village on it or only with the first camp, and either the valley of old or a whole wide land.
fn frisches_land(saat: u64, gruendung: bool, gross: bool) -> Welt {
    let wie = regeln::gruendung::Aufbruch::vorschlag(saat);
    let mut w = match (gruendung, gross) {
        (true, true) => return neues_land(saat, &wie),
        (true, false) => Welt::gegruendet(saat, &wie),
        (false, true) => Welt::gross(saat),
        (false, false) => Welt::neu(saat),
    };
    if gross {
        w.sitze_beziehen(false);
    }
    w
}
#[derive(GodotClass)]
#[class(base=Node3D)]
struct Spiel {
    base: Base<Node3D>,
    welt: nebenan::Nebenan,
    teile: Option<Teile>,
    /// The village that is being built, what hangs before it, and whether somebody is watching at all.
    umzug: Option<umzug::Umzug>,
    /// Full screen was asked for at the start: seconds since, and how often it was asked for again.
    vollbild: Option<spiel::einstellungen::Vollbild>,
    vorhang: Option<vorhang::Vorhang>,
    auftritt: Option<auftritt::Auftritt>,
    dunkel: Option<dunkel::Dunkel>,
    /// Back at the title the night runs out over the village one comes from. From then on it stays day.
    tagt: bool,
    sanft: bool,
    /// What one was at when a slip led away from it.
    rueckweg: Option<spiel::rueckweg::Rueckweg>,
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
    /// Whether the chip works out every other picture right now.
    zwischen: bool,
    gruppe: Option<usize>,
    fuehrung: spiel::rotten::Fuehrung,
    maus: Vector2,
    /// It has left the window.
    maus_fort: bool,
    /// Where it was when it last looked what lies under it.
    zuletzt: Vector2,
    /// The signs over people and building sites: where the tip is, how big, whose.
    blasen: Vec<(Vector2, f32, Wahl)>,
    /// The signs on the ground of the first hour, and what a click on one does.
    anbauten: anbauumriss::Umrisse,
    gluehen: Vec<(Vector2, f32, tafel::Wunsch)>,
    /// Where the red shield hangs on the screen.
    /// The red shields: which band, where in the picture, where in the valley, how many heads.
    schild: Vec<(u32, Vector2, Ort, usize)>,
    unter: Option<Vector3>,
    /// The house under the mouse while the hand is empty; it says how it goes.
    ueber: Option<u32>,
    /// The same for a person: what they do stands beside the mouse, their way on the ground.
    hinweis: benennen::Hinweis,
    ueber_wem: Option<u32>,
    /// The point of the house in the hand while the button is down.
    gedrueckt: Option<Ort>,
    dreh: Option<f32>,
    linie: Vec<Ort>,
    /// The road one is thinking about, and the line of a hand just drawing.
    weg: strecke::Werkzeug,
    pinsel: Vec<Ort>,
    /// The net of ways, worked out beside the game: the stamp it was last asked for, the net, the answer still out.
    netz: (u32, strecke::Netz),
    netzbote: Option<std::sync::mpsc::Receiver<strecke::Netz>>,
    netz_uhr: f32,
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
    /// When it was last said that the rules broke off and the village stands still.
    bruch_gesagt: f32,
    /// The valley with the new wall staked out, once it is there.
    vermesser: Option<std::sync::mpsc::Receiver<(Welt, Result<(), regeln::bauen::Nein>)>>,
    handmerk: std::cell::Cell<Option<Handmerk>>,
    /// The site just staked out, as long as the mouse has not left it.
    eben: Option<u32>,
    #[allow(clippy::type_complexity)]
    auskunft: std::cell::RefCell<Option<((Art, [u32; 2], u32, bool, usize, u32), std::rc::Rc<Auskunft>)>>,
    /// The save that is being written right now.
    schreibt: Option<std::thread::JoinHandle<Result<(), ablage::Fehler>>>,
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
    /// Which lesson he has begun already.
    gelehrt: Option<regeln::einleitung::Lehre>,
    /// The evening on which he last spoke of the night.
    nachtwort: Option<u32>,
    /// Seconds left of a moment one should see: the village gets a new name, the first corn is ripe.
    moment: f32,
    /// The house that waits for the second click of the axe, and since when.
    frage: Option<(u32, f32)>,
    /// The same for something large that is to begin.
    will: Option<(tafel::Vorsatz, f32)>,
    /// The game says goodbye, and at what time it closes.
    abschied: Option<f32>,
    /// The page of the settings that was open last.
    reiter: usize,
    /// The house the axe pointed at last, and when: a double click is one click.
    axt: (u32, f32),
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
    /// Whose village is on the table. Whether and where it is saved hangs on this alone, see `ablage`.
    partie: ablage::Partie,
    /// What was asked for when the village could not be saved, as long as the sheet about it is open.
    ungesichert: Option<Ungesichert>,
    /// The answer to it: go on without saving.
    verzichtet: bool,
    /// When the last click of a recorded game came in, to tell how long the answer took.
    klick_um: Option<(std::time::Instant, f64)>,
    /// The last touch of two fingers, and whether the swipe belongs to the valley.
    wischt: Option<(std::time::Instant, bool)>,
    probe: Option<klickprobe::Klickprobe>,
    /// The wood thins out while something is planned: 0 to 1.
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
#[godot_api]
impl INode3D for Spiel {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            welt: nebenan::Nebenan::neu(Welt::neu(1)),
            teile: None,
            umzug: None,
            vollbild: None,
            vorhang: None,
            auftritt: None,
            dunkel: None,
            tagt: false,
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
            zwischen: false,
            schein: einstellung("bild", "schein").unwrap_or(1.) > 0.5,
            vogt: einstellung("spiel", "vogt").unwrap_or(1.) > 0.5,
            zeichenfaden: zeichenfaden::gewaehlt(),
            jahresblatt: einstellung("spiel", "jahresblatt").unwrap_or(1.) > 0.5,
            neues_jahr: false,
            gruppe: None,
            fuehrung: Default::default(),
            maus: Vector2::new(-1., -1.),
            maus_fort: false,
            zuletzt: Vector2::ZERO,
            blasen: vec![],
            anbauten: Default::default(),
            gluehen: vec![],
            schild: vec![],
            unter: None,
            ueber: None,
            hinweis: Default::default(),
            ueber_wem: None,
            gedrueckt: None,
            dreh: None,
            linie: vec![],
            weg: Default::default(),
            pinsel: vec![],
            netz: Default::default(),
            netzbote: None,
            netz_uhr: 0.,
            entwurf: Default::default(),
            ziel: None,
            plaetze: vec![],
            plaetze_fuer: (None, 0),
            gemeldet: 0,
            sicherung: 0,
            vorbei: false,
            bruch_gesagt: -99.,
            vermesser: None,
            handmerk: Default::default(),
            eben: None,
            auskunft: Default::default(),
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
            gelehrt: None,
            nachtwort: None,
            moment: 0.,
            frage: None,
            will: None,
            abschied: None,
            reiter: 0,
            axt: (0, -9.),
            schrift: einstellung("bild", "schrift").unwrap_or(0.) as usize,
            grafik: einstellung("bild", "grafik").unwrap_or(2.) as usize,
            mahnuhr: 0.,
            sicher: None,
            blatt_seit: -9.,
            buch: vec![],
            vor_dem_buch: None,
            partie: Default::default(),
            ungesichert: None,
            verzichtet: false,
            klick_um: None,
            wischt: None,
            probe: None,
            rueckweg: None,
            tafel_ms: 0.,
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
        let _p = profil::lade("Start");
        heil::melder();
        landschaft::atem::hier_wird_gezeichnet();
        // Whether the window may close is for us to say: the village has to be saved first.
        self.base().get_tree().set_auto_accept_quit(false);
        zeichenfaden::auf_probe(self.zeichenfaden);
        let args: Vec<String> = Os::singleton().get_cmdline_user_args().as_slice().iter().map(|a| a.to_string()).collect();
        let nach = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
        // See godot/vorrat.sh.
        if let Some(o) = nach("--vorrat") {
            zimmerei::vorrat::oeffne(&[], Some(o.clone().into()));
            haeuser::vorrat_anlegen(&FileAccess::get_file_as_string("res://titel.json").to_string());
            let gut = std::fs::write(format!("{o}/haeuser.sicht"), zimmerei::vorrat::packe(o.as_ref()));
            return self.base().get_tree().quit_ex().exit_code(gut.is_err() as i32).done();
        }
        let _p2 = profil::lade("Ablage und Sicht");
        // Whatever a crash left half done is finished before anybody looks at the shelf.
        if let Err(f) = ablage().raeume_auf() {
            godot_warn!("Ablage: {}", f.wort());
        }
        let ordner = ProjectSettings::singleton().globalize_path("user://sicht").to_string();
        zimmerei::vorrat::oeffne(FileAccess::get_file_as_bytes("res://haeuser.sicht").as_slice(), Some(ordner.into()));
        drop(_p2);
        let zahl = |k: &str| nach(k).and_then(|v| v.parse::<f32>().ok());
        if let Some(s) = nach("--saat").and_then(|s| saatzahl(&s)) {
            // --gruendung: begins as a new game does, with the camp. --gross: on a whole wide land.
            let mit = |was: &str| args.iter().any(|a| a == was);
            self.welt.uebernimm(frisches_land(s, mit("--gruendung"), mit("--gross")));
            // The three valleys to choose from are then the same every time as well.
            self.saat = if s < regeln::tal::GRUNDTAELER { s / 3 * 3 } else { s / ARTEN * ARTEN };
        }
        if let Some(p) = nach("--stand") {
            if let Ok(w) = std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Welt::laden(&t)) {
                self.welt.uebernimm(w);
            }
        }
        // Behind the title lies a town that has grown for two years.
        self.sanft = nach("--saat").or(nach("--stand")).or(nach("--spur")).or(nach("--bild")).is_none() || args.iter().any(|a| a == "--titel");
        {
            let _p = profil::lade("Bestellen");
            formen::bestelle();
            if self.sanft {
                leute::vorarbeit();
                if !Os::singleton().has_feature("movie") {
                    vorhang::bestelle();
                }
            }
        }
        if let Some(t) = zahl("--tag") {
            self.welt.probenhand().zeit = t as f64 * regeln::TAG as f64 + self.welt.zeit % regeln::TAG as f64;
        }
        if let Some(h) = zahl("--stunde") {
            self.welt.probenhand().zeit = (self.welt.tag() as f64 + h as f64 / 24.) * regeln::TAG as f64;
            for _ in 0..(zahl("--lauf").unwrap_or(40.) / SCHRITT) as i32 {
                self.welt.probenhand().schritt();
            }
        }
        let _p2 = profil::lade("Fenster stellen");
        // Signs and letters keep their size on every screen.
        if let Some(mut f) = self.base().get_window() {
            if nach("--bild").is_none() && nach("--spur").is_none() {
                // Narrower than this the bars lie on top of each other.
                f.set_min_size(Vector2i::new(1024, 640));
                let alt = if einstellung("bild", "vollbild").unwrap_or(1.) > 0.5 { 0. } else { 1. };
                let wie = einstellung("bild", "fenster").unwrap_or(alt) as usize;
                self.stelle_fenster(wie);
                self.vollbild = (wie == 0).then(Default::default);
            }
        }
        drop(_p2);
        if self.sanft {
            self.kalt = formen::neue_farben();
            self.titelstadt();
        } else {
            // Any village at all may stand behind the title then, and none of them is saved.
            self.partie = ablage::Partie::Abgelegt;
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
            (self.blatt, self.partie) = (None, ablage::Partie::Eigene);
        }
        #[cfg(werkzeug)]
        if let Some(wo) = nach("--live") {
            self.live = live::Live::neu(&wo);
            // Nobody looks before the first order: without a graphics chip every picture takes half a minute.
            beobachten::zeichnen(self.live.is_none());
            self.spur.iter_mut().for_each(|s| s.warte = 0);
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
            self.blatt = nach("--blatt").and_then(|b| Blatt::nach(&b));
            self.bilder = Some(Bild { aus, noch: zahl("--bilder").unwrap_or(90.) as i32, zeiten: vec![], cpu: vec![] });
        }
    }
    fn process(&mut self, dt: f64) {
        if Engine::singleton().get_process_frames().is_multiple_of(60) {
            vorgriff::aufraeumen(false);
        }
        leute::vorarbeit_los();
        self.naechstes_bild(dt);
        messung::spitzen();
    }
    fn on_notification(&mut self, was: Node3DNotification) {
        // Outside the window the mouse no longer pushes the picture.
        if was == Node3DNotification::WM_MOUSE_EXIT {
            self.maus_fort = true;
            self.maus = Vector2::new(-1., -1.);
        }
        if was == Node3DNotification::WM_CLOSE_REQUEST {
            // Already on the way out, or free to go.
            if self.feierabend || self.abschied.is_some() || self.auftritt.as_ref().is_some_and(|a| a.verabschiedet()) || self.fenster_zu() {
                self.mach_feierabend();
                self.base().get_tree().quit();
            }
        }
    }
    fn exit_tree(&mut self) {
        self.mach_feierabend();
        zeichenfaden::abschied(self.zeichenfaden);
        self.warte_auf_sicherung();
        einstellungen_sichern(true);
        self.anbauten.ruhe();
        platzsuche::ruhe();
        self.fundbuero.heim(&mut self.teile);
        (self.umzug, self.beiwagen, self.vorhang, self.dunkel, self.teile) = (None, None, None, None, None);
        vorgriff::aufraeumen(true);
        formen::speicher_lassen();
        formen::vergiss();
        wappen::vergiss();
        haeuser::vergiss();
        leute::vergiss();
        tiere::vergiss();
        tafel::vergiss();
        merk::alles_zurueck();
        // The mixer lets go of a sound only in its next round, and Godot does not wait for it.
        let rest = std::time::Duration::from_millis(60).saturating_sub(self.verstummt.map_or(Default::default(), |v| v.elapsed()));
        std::thread::sleep(rest);
    }
    fn unhandled_input(&mut self, e: Gd<InputEvent>) {
        self.eingabe(e);
    }
    fn input(&mut self, e: Gd<InputEvent>) {
        self.anfassen(e);
    }
}
impl Spiel {
    /// Nothing is being built beside the game any more.
    pub(crate) fn laderuhe(&self) -> bool {
        self.teile.as_ref().is_none_or(Teile::ruht)
    }
    /// The parts for one piece of work. Give them back; if the work breaks off they come back by themselves.
    fn leihe(&mut self) -> Option<heil::Leihe<Teile>> {
        self.fundbuero.leihe(&mut self.teile)
    }
}

/// The number of a valley, to the last digit: it goes into the thousands of millions, and the next one is another valley.
fn saatzahl(s: &str) -> Option<u64> {
    s.parse().ok()
}
#[test]
fn eine_grosse_saat_bleibt_dieselbe() {
    use regeln::tal::Talart;
    let saat = saatzahl("1800000003").unwrap();
    assert_eq!((saat, Talart::aus_saat(saat)), (1_800_000_003, Talart::Flusstal));
    assert_ne!(Talart::aus_saat(1_800_000_003_f32 as u64), Talart::Flusstal, "so las es sich vorher");
}

/// How far it is into the evening, 1 at night.
fn abend(welt: &Welt) -> f32 {
    let ((auf, ab), h) = (welt.sonne(), welt.stunde());
    ((auf + 0.6 - h).max(h - ab + 0.9) / 0.9).clamp(0., 1.)
}
