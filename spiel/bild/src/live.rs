//! A game that stays open for whoever builds it. Only in the quick build (cfg werkzeug), only with --live SOCKET.
//! The socket is a file of this user, no port. One connection brings one batch of orders, a line each: those of
//! spur.rs and lib.rs, and these:
//!   stand FILE         another village, without a new start; the same one again is there at once
//!   kampfumrisse aus|an   hide or restore the outlines of fighters for a picture, until the next stand
//!   foto FILE          waits until nothing is built or drawn beside the game any more, then the picture
//!   ruhe [PICTURES]    the same without the picture
//!   sicht X Z TURN DISTANCE TILT [HIGH]   like blick, but the camera has come to rest at once. HIGH: looks at a point this many
//!                      metres up, from exactly there, even if something stands in the way
//!   am HOUSE|KIND X Z TURN DISTANCE TILT [HIGH]   the same, X and Z in metres as the house is drawn, turned from its front; says the sicht
//!   burg STAGE [SHARE]   the castle as large as that (0-4); with SHARE (0-1) the masons are that far with the next part
//!   kirche STAGE [SHARE] [hoch] [krumm] [vogt|meister] [geruest]   the church with that many parts done (0-6); with SHARE (0-1) the
//!                      masons are that far with the next one. The words are what was decided on the way; geruest: the scaffold of
//!                      the part before still stands. Needs a village with a church
//!   lagerplatz TENTS [LOAD] [CASTLE]   the camp of the first days before the gate, the castle only as far as that (0-1); without a number
//!                      the castle stands and the camp is taken away piece by piece
//!   acker FIELD|alle GROWTH [LEFT] [SHEAVES]   how high the corn stands (0-1), how many sheaves are still uncut and how many the field has
//!                      borne: acker alle 1 25 25 ripe, .4 10 25 half cut, .02 0 25 stubble, 0 fallow. With a dwelling its garden: GROWTH, LEFT
//!   leg NAME,NAME… X Z TURN [GAP] [HIGH]   lays out shapes of geraete.glb and waren.glb by name, side by side on the ground, their
//!                      fronts towards TURN as in sicht. HIGH: on a table of this height, 0.9 is what sicht looks at; from 2 without
//!                      the table, to see them from below. Without a name they are gone
//!   tor ID OPEN [DAMAGE]   how far a gate stands open (0-1) and what the ram has done to it (1: broken), for one picture:
//!                      tempo 0 before it, or the rules move it on
//!   brand ID|KIND FIRE [DAMAGE]   sets a roof on fire (0-1), or puts it out; DAMAGE (0-1): what has burnt already
//!   rohbau ID|KIND SHARE [weg|leer]   the house is built so far (0-1), the rest of what it needs lies before it, and whoever is idle goes on.
//!                      weg: it is being torn down. leer: nothing lies there, so it stays as it is
//!   mensch WHO, bau ID|KIND, lager, zeit       what the rules know, as JSON
//!   wahl haus ID|KIND, wahl mensch WHO, wahl platz X Z, wahl ader N, wahl gebiet X Z, wahl nichts     chosen without a click
//!   modus schau|wache|abriss|mauer|karte, modus bau|reihe KIND, modus revier HOUSE, modus versetzen WHO, modus ware NAME   what the
//!                      hand is about; ware shows who makes and who needs it, karte what the land yields
//!   ueber X Z          the mouse over this spot of the valley, no click. After sicht
//!   posten WHO X Z     this guard is told to stand there: his pennant
//!   tiergang SECONDS [fuchs] [spur]   three pictures per step of the rules, with optional fox and individual contacts
//!   wann SECONDS       which postures come up out of doors in that time: after how long, how often, who, where, with what
//!   wind STRENGTH [TOWARDS]   0.6 a breeze, 2.2 a storm; towards 0 is +z, 90 is +x. Without a number the clock decides again,
//!   nebel 0-1, schnee LIES [FALLS]   the same for both. Only the picture: the rules, and so the people, know nothing of it.
//!   licht HOUR         sun and sky of that hour, while the village goes on in its own: a night raid seen by daylight
//!   trocken            the same day and hour of the next year in which it is dry then, also for the rules
//!   gewitter, schneefall, regenbogen   forward to the next one by day, as regen does
//!   auftritt SECONDS [WIND WET SNOW NIGHT]   the painted town and the board at this moment of the long opening, held still, until the
//!                      next stand; the four numbers (0-1, wind up to 2.2) are the weather the board hangs in. Without a number it goes
//!   merke FILE         village, camera and speed, to go on after a new start
//!   nachladen PATH     a changed picture or shape, takes effect with neu
//!   frisch             changed shaders (happens before every batch as well)
//!   raeder             turns sails and wheels back to where they began, for pictures that are compared
//!   neu                builds the picture anew, with changed pictures and shapes
//!   suche SECONDS      looks for faults while time passes: bodies in walls, carts and fences, jumps, sliding feet;
//!                      suche SECONDS alle: everybody in the valley, not only those before the camera;
//!                      suche SECONDS regeln: without the picture, a day in seconds
//! Between two batches the world stands still and costs nothing. Whatever is not looked at is not drawn.
use crate::beobachten::zeichnen;
use crate::merk::Merken as _;
use crate::*;
#[path = "../../regeln/pruefer.rs"]
mod pruefer;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::{Duration, Instant, SystemTime};

/// Pictures drawn before one is kept: the sky lights the shade over several of them.
const VORLAUF: i32 = 10;
/// Whoever is forgotten goes home after a while.
const FEIERABEND: Duration = Duration::from_secs(40 * 60);

pub struct Live {
    ohr: UnixListener,
    wer: Option<UnixStream>,
    gelesen: SystemTime,
    seit: Instant,
    foto: Option<Foto>,
    halt: Vec<Gd<Resource>>,
    /// The file the village came from.
    stand: String,
    suche: Option<Suche>,
    auftritt: Option<(vorhang::Vorhang, auftritt::Auftritt)>,
    /// What leg has laid out.
    auslage: Vec<Gd<Node3D>>,
}
/// Two pairs of eyes, one for the rules and one for feet and hands in the picture.
struct Suche {
    regeln: pruefer::Pruefer,
    bild: gliedmass::Gliedmass,
    noch: f32,
    /// Everybody in the valley, not only those before the camera.
    alle: bool,
    zeit: f64,
    sekunde: f32,
}
/// A picture on its way: where to, how many are still to be drawn, the speed of time before.
struct Foto {
    wohin: String,
    noch: i32,
    tempo: f32,
    /// Rounds of waiting for what is built beside the game.
    gewartet: u32,
}
impl Live {
    pub fn neu(wo: &str) -> Option<Self> {
        let _ = std::fs::remove_file(wo);
        let ohr = UnixListener::bind(wo).map_err(|e| godot_error!("live: {e}")).ok()?;
        ohr.set_nonblocking(true).ok()?;
        // Large things stay in memory, or every other village would read them from the disk again.
        let halt = ["leute/leute.glb", "leute/tiere.glb", "leute/geraete.glb", "leute/waren.glb"].iter().filter_map(|p| formen::lade::<Resource>(&format!("res://{p}"))).collect();
        Some(Self { ohr, wer: None, gelesen: SystemTime::now(), seit: Instant::now(), foto: None, halt, stand: String::new(), suche: None, auftritt: None, auslage: vec![] })
    }
    pub fn sucht_alle(&self) -> bool {
        self.suche.as_ref().is_some_and(|s| s.alle)
    }
    /// Waits for the next batch. The whole game sleeps meanwhile.
    fn hoere(&mut self) -> Option<String> {
        let seit = Instant::now();
        while seit.elapsed() < FEIERABEND {
            if let Ok((mut s, _)) = self.ohr.accept() {
                let mut t = String::new();
                let _ = s.set_nonblocking(false);
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                if s.read_to_string(&mut t).is_ok() {
                    (self.wer, self.seit) = (Some(s), Instant::now());
                    return Some(t);
                }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        None
    }
}
impl Spiel {
    /// A `Zier` or `Spur` by the name it has in the code, for `leg`.
    fn hofding(&self, name: &str) -> Option<Gd<Mesh>> {
        let (name, fern) = name.strip_suffix('!').map_or((name, false), |n| (n, true));
        let (name, saat) = name.split_once(':').map_or((name, 0), |(n, s)| (n, s.parse().unwrap_or(0)));
        let heisst = |d: String| d.replace(", ", "-") == name;
        let bau = zimmerei::Zier::ALLE
            .into_iter()
            .find(|z| heisst(format!("{z:?}")))
            .map(|z| zimmerei::ziere(z, saat))
            .or_else(|| zimmerei::Spur::ALLE.into_iter().find(|s| heisst(format!("{s:?}"))).map(|s| zimmerei::spur(s, saat)));
        if bau.is_none() {
            godot_print!("SPUR ERROR leg: {name} gibt es nicht");
        }
        Some(formen::netz(if fern { &bau.as_ref()?.fern } else { &bau.as_ref()?.nah }, &self.teile.as_ref()?.haeuser.stoffe).upcast())
    }
}
/// Every text file of the shaders.
fn schattierer() -> Vec<String> {
    ["shader", "natur"]
        .iter()
        .flat_map(|o| DirAccess::get_files_at(&format!("res://{o}")).as_slice().iter().map(|n| format!("res://{o}/{n}")).collect::<Vec<_>>())
        .filter(|n| n.ends_with(".gdshader") || n.ends_with(".gdshaderinc"))
        .collect()
}
impl Spiel {
    /// Before every picture: is the last batch done, is there a new one?
    pub(crate) fn live_weiter(&mut self) {
        let Some(mut l) = self.live.take() else { return };
        let offen = l.foto.is_some()
            || l.suche.is_some()
            || self.beobachter.is_some()
            || self.fahrt.is_some()
            || self.spur.as_ref().is_some_and(|s| !s.zeilen.is_empty() || !s.ereignisse.is_empty() || s.warte > 1);
        if offen {
            self.live = Some(l);
            return;
        }
        if let Some(mut s) = l.wer.take() {
            godot_print!("LIVE fertig nach {:.1} s", l.seit.elapsed().as_secs_f32());
            let _ = s.write_all(b"fertig\n");
        }
        zeichnen(false);
        match l.hoere() {
            Some(t) => {
                self.live_frisch(&mut l);
                if let Some(s) = &mut self.spur {
                    s.warte = 0;
                    s.zeilen = t.lines().map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|l| !l.is_empty() && !l[0].starts_with('#')).collect();
                }
            }
            None => self.base().get_tree().quit(),
        }
        self.live = Some(l);
    }
    /// Changed shaders take effect at once, an included file in all that use it.
    fn live_frisch(&mut self, l: &mut Live) {
        let jetzt = SystemTime::now();
        for p in schattierer() {
            let echt = ProjectSettings::singleton().globalize_path(&p).to_string();
            if std::fs::metadata(&echt).and_then(|m| m.modified()).is_ok_and(|m| m > l.gelesen) {
                let Ok(text) = std::fs::read_to_string(&echt) else { continue };
                if let Ok(mut s) = try_load::<Shader>(&p) {
                    s.set_code(&text);
                } else if let Ok(mut s) = try_load::<ShaderInclude>(&p) {
                    s.set_code(&text);
                }
                godot_print!("SPUR frisch {p}");
            }
        }
        l.gelesen = jetzt;
    }
    fn live_ruht(&self) -> bool {
        self.laderuhe()
    }
    /// The camera settles without anybody watching.
    fn live_kamera(&mut self) {
        if let Some(t) = &mut self.teile {
            (t.kamera.ist, t.kamera.flug) = (t.kamera.soll, 0.);
            for _ in 0..40 {
                t.kamera.zeige(&self.welt, 0.1, None, |p| t.haeuser.dach(&self.welt, p), |p| t.haeuser.hindernis(&self.welt, p));
            }
        }
    }
    /// One order. False if it is none of ours. Also called while a picture is on its way, with no order.
    pub(crate) fn live_befehl(&mut self, z: &[String]) -> bool {
        // A recorded film can use the same picture controls as a live photograph.
        if self.live.is_none() && !(Os::singleton().has_feature("movie") && matches!(z[0].as_str(), "kampfumrisse" | "wahl" | "licht" | "schnee" | "nebel" | "wind")) {
            return false;
        }
        let zahl = |i: usize| z.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let rest = z[1..].join(" ");
        let json = |w: Result<serde_json::Value, serde_json::Error>| godot_print!("SPUR {}", w.map_or_else(|e| e.to_string(), |w| w.to_string()));
        match z[0].as_str() {
            "kampfumrisse" => match rest.as_str() {
                "aus" | "an" => {
                    if let Some(t) = &mut self.teile {
                        t.leute.ohne_kampfumrisse = rest == "aus";
                    }
                }
                _ => godot_print!("SPUR ERROR kampfumrisse: aus oder an"),
            },
            "stand" => match std::fs::read_to_string(&rest).map_err(|e| e.to_string()).and_then(|t| Welt::laden(&t)) {
                Ok(w) => {
                    self.live.iter_mut().for_each(|l| l.auftritt = None);
                    crate::beobachten::IMMER.store(false, std::sync::atomic::Ordering::Relaxed);
                    self.teile.iter_mut().for_each(|t| t.natur.zwinge(|z| *z = Default::default()));
                    // Another season is another wardrobe.
                    let kleider = self.welt.jahreszeit() == w.jahreszeit();
                    self.welt.uebernimm(w);
                    // The same village once more: every house and tree is there already, only people and goods go back.
                    let gleich = self.live.as_ref().is_some_and(|l| l.stand == rest) && kleider;
                    if let Some(t) = self.teile.as_mut().filter(|_| gleich) {
                        t.leute.raeume_auf();
                        t.leute.ohne_kampfumrisse = false;
                        t.tafel.vergiss(&self.welt);
                        t.tafel.vogt_sagt = None;
                        t.tafel.wurzel.set_modulate(Color::WHITE);
                        t.kamera.unterdach = false;
                        (self.gemeldet, self.sicherung, self.gemahnt) = (self.welt.gemeldet, self.welt.tag(), String::new());
                        (self.wahl, self.modus, self.rest, self.gruppe) = (Wahl::Nichts, Modus::Schau, 0., None);
                    } else {
                        self.buehne();
                    }
                    self.live.iter_mut().for_each(|l| l.stand = rest.clone());
                    (self.blatt, self.tempo, self.begleitet, self.nah) = (None, 1., None, None);
                }
                Err(e) => godot_print!("SPUR ERROR stand {rest}: {e}"),
            },
            // A fresh valley by its number, as the tests know it or as a new game begins: tal 5003, gruendung 5003
            // The whole wide land begins with the fire as well, with its village: gross 5003 dorf
            "tal" | "gruendung" | "gross" => {
                if let Some(saat) = z.get(1).and_then(|s| s.parse().ok()) {
                    let gross = z[0] == "gross";
                    self.welt.uebernimm(crate::frisches_land(saat, z[0] == "gruendung" || gross && z.len() < 3, gross));
                    if gross {
                        sehenswert(&self.welt.land);
                    }
                    self.saat = saat / ARTEN * ARTEN;
                    self.buehne();
                    (self.blatt, self.tempo, self.begleitet, self.nah) = (None, 1., None, None);
                    godot_print!("SPUR {:?} {}", self.welt.land.talart(), self.welt.land.gebiete.iter().map(|g| g.name.as_str()).collect::<Vec<_>>().join(", "));
                    let w = &self.welt.land.wesen;
                    let mitte = |f: &[f32; 5]| [(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.];
                    godot_print!("SPUR Einfahrt {:.0?}, Furten {:.0?}, Felsen {:.0?}", w.einfahrt, w.furten.iter().map(mitte).collect::<Vec<_>>(), w.klippen);
                    // The deepest spot of every water, to have something to look at.
                    let mut tief: Vec<[f32; 2]> = vec![];
                    let mut orte: Vec<_> = (-30..=30).flat_map(|i| (-30..=30).map(move |j| [i as f32 * 4., j as f32 * 4.])).filter(|&p| self.welt.land.y(p) < -0.8).collect();
                    orte.sort_by(|a, b| self.welt.land.y(*a).total_cmp(&self.welt.land.y(*b)));
                    orte.into_iter().for_each(|p| {
                        if tief.iter().all(|&q| regeln::abstand(p, q) > 24.) {
                            tief.push(p)
                        }
                    });
                    godot_print!("SPUR Wasser {tief:.0?}");
                    let ende = |l: &Vec<[f32; 4]>| l.last().map(|q| [q[0], q[1]]);
                    godot_print!("SPUR Mündungen {:.0?}", self.welt.land.laeufe.iter().filter_map(ende).collect::<Vec<_>>());
                }
            }
            // Another lord has something to say to us: bote NR geschenk|handel|frieden|bund|tribut|heirat, or forderung.
            "bote" => {
                use regeln::herrschaft::vertrag::Angebot as A;
                let nr = zahl(1) as u8;
                let was = match z.get(2).map(|s| s.as_str()).unwrap_or("bund") {
                    "geschenk" => Some(A::Geschenk(12)),
                    "handel" => Some(A::Handel(Ware::Tuch, 8, 40)),
                    "frieden" => Some(A::Frieden(0)),
                    "tribut" => Some(A::Tribut(9)),
                    "heirat" => Some(A::Heirat(30)),
                    "forderung" => None,
                    _ => Some(A::Bund),
                };
                let Some(was) = was else {
                    let gebiet = self.welt.land.gebiete.iter().position(|g| g.eigen);
                    self.welt.probenhand().herrschaften.forderung = Some(regeln::herrschaft::eroberung::Forderung { nr, taler: 25, gebiet, bis: self.welt.zeit + 900. });
                    return true;
                };
                if !self.welt.probenhand().bote_kommt(nr, was) {
                    godot_print!("SPUR ERROR bote: von dort führt kein Weg her");
                }
            }
            // Somebody has been everywhere so many metres around the village: kunde 330
            "kunde" => {
                use regeln::orte::Kenntnis;
                let l = &mut self.welt.probenhand().land;
                let nah: Vec<usize> = (0..l.gebiete.len()).filter(|&g| regeln::abstand(l.gebiete[g].mitte, [0.; 2]) < zahl(1)).collect();
                let rand: Vec<usize> = nah.iter().flat_map(|&g| l.angrenzend(g)).collect();
                rand.into_iter().for_each(|g| l.gebiete[g].kenntnis = l.gebiete[g].kenntnis.max(Kenntnis::Gesehen));
                nah.into_iter().for_each(|g| l.gebiete[g].kenntnis = Kenntnis::Erkundet);
            }
            "neu" => {
                let blick = self.teile.as_ref().map(|t| t.kamera.soll);
                formen::FERTIG.take();
                leute::vergiss();
                tiere::vergiss();
                self.buehne();
                if let (Some(t), Some(b)) = (&mut self.teile, blick) {
                    t.kamera.soll = b;
                }
                self.live_kamera();
            }
            // The way it looks when somebody starts it for the first time.
            "titel" => {
                if let Ok(w) = Welt::laden(&FileAccess::get_file_as_string("res://titel.json").to_string()) {
                    self.beginne(w, ablage::Partie::Schaustadt, |_| ());
                    self.blatt = Some(tafel::Blatt::Titel);
                    // The eye begins its swaying anew, so the town lies exactly under its painting.
                    self.titel_seit = self.uhr;
                }
            }
            "auftritt" => {
                self.live.iter_mut().for_each(|l| l.auftritt = None);
                let g = self.base().get_viewport().map_or(Vector2::new(1440., 900.), |v| v.get_visible_rect().size);
                if z.len() > 1 {
                    let mut a = auftritt::Auftritt::neu(false, 1);
                    a.haelt(g, zahl(1), auftritt::Luft { tag: 1. - zahl(5), wind: zahl(2), nass: zahl(3), schnee: zahl(4) });
                    let mut v = vorhang::Vorhang::titel(false);
                    self.base_mut().add_child(&v.schicht());
                    self.base_mut().add_child(&a.schicht());
                    v.stelle();
                    if let Some(l) = &mut self.live {
                        l.auftritt = Some((v, a));
                    }
                }
            }
            // Everything a game needs to go on where it was, for a new start with a new library.
            "merke" => {
                let Some(t) = &self.teile else { return true };
                let b = t.kamera.soll;
                let ohne = if t.tafel.wurzel.get_modulate().a < 0.5 { "ohne\n" } else { "" };
                let sicht = format!("{ohne}tempo {}\nsicht {} {} {} {} {}\n", self.tempo, b.x, b.z, b.dreh.to_degrees(), b.weit, b.neig);
                let gut = std::fs::write(&rest, self.welt.speichern()).and_then(|_| std::fs::write(std::path::Path::new(&rest).with_extension("sicht"), sicht));
                gut.unwrap_or_else(|e| godot_print!("SPUR ERROR merke {rest}: {e}"));
            }
            // Some news for the slips above the map.
            "melde" => {
                use regeln::{Art, Ware, welt::Was};
                let o = self.welt.bauten[0].tuer();
                let was = match z.get(1).map_or("", |s| s) {
                    "raeuber" => vec![Was::Raeuber(6)],
                    "dieb" => vec![Was::Schleicher],
                    "familie" => vec![Was::Zuzug("Igel".into(), 4)],
                    "krank" => vec![Was::Krank("Rudolf".into())],
                    "wund" => (0..z.get(2).and_then(|n| n.parse().ok()).unwrap_or(40)).map(|i| Was::Verwundet(format!("Kunigunde{i}"))).collect(),
                    "grab" => vec![Was::Abschied(vec!["Kunigunde".into(); z.get(2).and_then(|n| n.parse().ok()).unwrap_or(40)])],
                    "neu" => vec![Was::Neu(Art::Schmiede)],
                    "rang" => vec![Was::Rang(regeln::wunsch::Rang::ALLE[z.get(2).and_then(|n| n.parse().ok()).unwrap_or(1).min(5)])],
                    "korn" => vec![Was::Ernte(Ware::Korn, 8)],
                    _ => vec![
                        Was::Fertig(Art::Saege),
                        Was::Verkauf(Ware::Bretter, 2, 6),
                        Was::Verkauf(Ware::Bretter, 2, 6),
                        Was::Ernte(Ware::Kohl, 12),
                        Was::Fertig(Art::Wohnhaus),
                        Was::Fertig(Art::Wohnhaus),
                    ],
                };
                was.into_iter().for_each(|w| self.welt.probenhand().melde(w, o));
            }
            "nachladen" => {
                let r = ResourceLoader::singleton().load_ex(&rest).cache_mode(resource_loader::CacheMode::REPLACE_DEEP).done();
                godot_print!("SPUR nachgeladen {rest} {}", if r.is_some() { "gut" } else { "ERROR" });
                // Godot keeps what nobody holds only for a moment.
                self.live.iter_mut().for_each(|l| l.halt.extend(r.clone()));
            }
            // blatt NAME: that sheet, without a name none.
            "blatt" => self.blatt = z.get(1).and_then(|b| tafel::Blatt::nach(b)),
            "hunde" => {
                if let Some(t) = &mut self.teile {
                    t.tiere.hunde_zeigen(&self.welt, [zahl(1), zahl(2)], zahl(3).to_radians());
                }
            }
            "sicht" => {
                if let Some(t) = &mut self.teile {
                    t.kamera.soll = kamera::Blick {
                        x: zahl(1),
                        z: zahl(2),
                        dreh: zahl(3).to_radians(),
                        weit: zahl(4),
                        neig: Some(zahl(5)).map_or(0.75, |n| if n > 1.6 { n.to_radians() } else { n }),
                    };
                    t.kamera.hoch = z.get(6).map(|_| zahl(6));
                    t.kamera.unterdach = t.kamera.hoch.is_some();
                }
                self.live_kamera();
            }
            "foto" | "bild" | "ruhe" => {
                let n = if z[0] == "ruhe" && zahl(1) > 0. { zahl(1) as i32 } else { std::env::var("VORLAUF").ok().and_then(|v| v.parse().ok()).unwrap_or(VORLAUF) };
                let wohin = if z[0] == "ruhe" { String::new() } else { rest };
                self.live_kamera();
                if let Some(l) = &mut self.live {
                    l.foto = Some(Foto { wohin, noch: n, tempo: self.tempo, gewartet: 0 });
                }
                self.tempo = 0.;
            }
            "tiergang" => {
                if let Some(t) = &mut self.teile {
                    let mut probe = tiere::tierprobe::Tierprobe::default();
                    let fuchs = regeln::vorfall::Sache::Klein(47);
                    let rufen = z.iter().any(|s| s == "fuchs");
                    let spur = z.iter().any(|s| s == "spur");
                    let mut da = false;
                    let dt = SCHRITT / 3.;
                    let mut feld = blickfeld::Blickfeld::neu(&t.kamera.knoten, t.natur.sonne(), 0, dt);
                    feld.alle = true;
                    for i in 0..(zahl(1) / SCHRITT) as usize {
                        if rufen && !da && i % 10 == 0 {
                            da = self.welt.probenhand().beginne_als(fuchs, 0);
                        }
                        if da && self.welt.vorfall_fragt().is_some_and(|v| v.was == fuchs) {
                            let _ = self.welt.befehl(regeln::Befehl::Entscheide(0));
                        }
                        self.welt.probenhand().schritt();
                        if self.welt.takt % 2 == 0 {
                            t.haeuser.warenprobe(&self.welt);
                        }
                        t.leute.schritt(&self.welt, &t.haeuser);
                        t.requisiten.schritt(&self.welt);
                        for k in 0..3 {
                            feld.bild += 1;
                            t.leute.zeige(&self.welt, &t.haeuser, k as f32 / 3., 0., 1., dt, t.wirkung.blut, &feld);
                            t.tiere.zeige(&self.welt, &t.haeuser, &feld, 1., dt, &mut t.leute);
                            t.requisiten.zeige(&self.welt, &t.haeuser, &mut t.leute, &mut t.tiere, &feld, k as f32 / 3., 0., 1., dt);
                            probe.bild(&t.tiere, &t.leute, &self.welt, &t.haeuser, spur);
                        }
                    }
                    probe.bericht();
                }
            }
            // With the rules alone a whole day takes seconds.
            "suche" if z.get(2).is_some_and(|w| w == "regeln") => {
                let mut p = pruefer::Pruefer::default();
                for _ in 0..(zahl(1) / SCHRITT) as usize {
                    self.welt.probenhand().schritt();
                    p.schritt(&self.welt);
                }
                p.bericht().lines().for_each(|z| godot_print!("SPUR {z}"));
                godot_print!("SPUR {} Personensekunden draußen", p.sekunden);
            }
            "suche" => {
                if let Some(l) = &mut self.live {
                    l.suche = Some(Suche {
                        regeln: Default::default(),
                        bild: Default::default(),
                        noch: zahl(1).max(1.),
                        alle: z.get(2).is_some_and(|w| w == "alle"),
                        zeit: self.welt.zeit,
                        sekunde: 0.,
                    });
                }
            }
            "wann" => {
                let mut w = self.welt.clone();
                let mut da: std::collections::BTreeMap<String, (f32, u32, String)> = Default::default();
                for k in 0..(zahl(1) / SCHRITT) as usize {
                    w.schritt();
                    for m in w.leute.iter().filter(|m| m.drin.is_none() && m.seit < SCHRITT * 0.5) {
                        let e = da
                            .entry(format!("{:?}", m.haltung))
                            .or_insert_with(|| (k as f32 * SCHRITT, 0, format!("{} {} {:.0?} {:?} {:?}", m.id, m.name, m.ort, m.traegt(), m.plan().front())));
                        e.1 += 1;
                    }
                }
                da.iter().for_each(|(h, (t, n, wer))| godot_print!("SPUR wann {h}: nach {t:.0} s, {n} Mal, {wer}"));
            }
            "am" => {
                let id = z.get(1).and_then(|i| i.parse::<u32>().ok());
                let Some(b) = self.welt.bauten.iter().find(|b| id == Some(b.id) || id.is_none() && z.get(1).is_some_and(|n| *n == tafel::schluessel(b.art.name()))) else {
                    godot_print!("SPUR ERROR am: kein Haus {rest}");
                    return true;
                };
                let (o, dreh) = (b.welt([zahl(2), zahl(3)]), b.dreh.to_degrees() + zahl(4));
                let sicht = format!("sicht {:.2} {:.2} {dreh:.0} {} {} {}", o[0], o[1], zahl(5), zahl(6), z.get(7).map_or("", |h| h));
                godot_print!("SPUR am {rest}: {sicht}");
                return self.live_befehl(&sicht.split_whitespace().map(String::from).collect::<Vec<_>>());
            }
            "burg" => {
                use regeln::{befehl::Befehl, wunsch::Rang};
                let w = self.welt.probenhand();
                w.bauten.retain(|b| !b.art.burgteil());
                w.bauten[0].stufe = zahl(1).clamp(0., 4.) as u8;
                if z.len() > 2 {
                    w.rang = Rang::ALLE[w.bauten[0].stufe as usize + 1];
                    match w.befehl(Befehl::Burg) {
                        Ok(()) => w.bauten.iter_mut().filter(|b| b.art.burgteil()).for_each(|b| b.stelle_bau(zahl(2), None)),
                        Err(_) => godot_print!("SPUR ERROR burg: hier ist kein Platz für die Steinmetze"),
                    }
                }
            }
            "kirche" => {
                let wort = |w: &str| z.iter().any(|x| x == w);
                let teil = z.get(2).and_then(|x| x.parse::<f32>().ok());
                let Some(b) = self.welt.probenhand().bauten.iter_mut().find(|b| b.kirche.is_some()) else {
                    godot_print!("SPUR ERROR kirche: hier steht keine");
                    return true;
                };
                b.stufe = zahl(1).clamp(0., 6.) as u8;
                let fertig = b.stufe >= regeln::kirche::TEILE;
                let fortschritt = if fertig { 1. } else { teil.unwrap_or(0.) };
                b.stelle_bau(fortschritt, None);
                let k = b.kirche.as_mut().unwrap();
                (k.hoch, k.krumm) = (wort("hoch"), wort("krumm"));
                k.gesicht = wort("meister") as u8 + 2 * wort("vogt") as u8;
                k.bezahlt = b.stufe + (teil.is_some() && !fertig) as u8;
                (k.oben, k.hub, k.haken) = (fortschritt, 0., None);
                k.geruest = wort("geruest") as u8 as f32;
                b.lager_raeumen();
                let mut verbaut = regeln::Vorrat::default();
                b.stelle_bau(fortschritt, Some(verbaut));
                for (w, n) in b.posten().into_owned() {
                    verbaut[w] = (n as f32 * fortschritt).ceil() as u16;
                    b.stelle_bau(fortschritt, Some(verbaut));
                    b.stelle_lager(w, n - verbaut[w]);
                }
            }
            "lagerplatz" => {
                // In a valley of `gruendung`: so much of the load left, the castle built so far, so many families gone into a house.
                use regeln::{befehl::Befehl, wunsch::Rang};
                let w = self.welt.probenhand();
                if !w.lagerplatz() {
                    godot_print!("SPUR ERROR lagerplatz: hier steht schon eine Burg");
                    return true;
                }
                let b = &mut w.bauten[0];
                Ware::ALLE.into_iter().for_each(|x| b.stelle_lager(x, (b.lager()[x] as f32 * zahl(1)).ceil() as u16));
                let burg = zahl(2);
                if burg > 0. && w.burgbaustelle().is_none() {
                    w.rang = w.rang.max(Rang::Hofdorf);
                    if w.befehl(Befehl::Burg).is_err() {
                        // Too few people yet: put it on the hill all the same.
                        let (ort, dreh) = (w.bauten[0].ort, w.bauten[0].dreh);
                        w.stelle_hin(Art::Burg, ort, dreh);
                    }
                }
                if burg >= 1. {
                    let erste = w.bauten[0].id;
                    w.bauten.retain(|b| b.art != Art::Burg || b.id == erste);
                    w.bauten[0].zeltlager = false;
                } else if let Some(b) = w.bauten.iter_mut().skip(1).find(|b| b.art == Art::Burg) {
                    b.stelle_bau(burg, None);
                }
                let burg = w.bauten[0].id;
                w.haushalte.iter_mut().filter(|h| h.haus.is_none()).take(zahl(3) as usize).for_each(|h| h.haus = Some(burg));
            }
            "acker" => {
                let id = z.get(1).and_then(|i| i.parse::<u32>().ok());
                for b in self.welt.probenhand().bauten.iter_mut().filter(|b| b.fertig() && id.map_or(b.art == Art::Acker, |i| i == b.id)) {
                    (b.wuchs, b.reif, b.garben) = (zahl(2), zahl(3) as u16, zahl(4) as u16);
                }
                self.teile.iter_mut().for_each(|t| t.natur.neu_bestellt());
            }
            // scheuche 0|1: on every field.
            "scheuche" => {
                let steht = zahl(1) > 0.;
                self.welt.probenhand().bauten.iter_mut().filter(|b| b.art == Art::Acker).for_each(|b| b.scheuche = steht);
            }
            "leg" => {
                let mut n = Node3D::new_alloc();
                self.base_mut().add_child(&n);
                let l = self.live.as_mut().unwrap();
                l.auslage.drain(..).filter(|a| a.is_instance_valid()).for_each(|mut a| a.queue_free());
                l.auslage.push(n.clone());
                let dreh = Basis::from_axis_angle(Vector3::UP, zahl(4).to_radians());
                let namen: Vec<_> = z.get(1).map_or(vec![], |n| n.split(',').collect());
                let luecke = z.get(5).map_or(0.15, |_| zahl(5));
                let mut formen: Vec<_> =
                    namen.iter().filter_map(|n| if n.starts_with(char::is_uppercase) { self.hofding(n) } else { haeuser::geraet(n) }).map(|m| (m.get_aabb(), m)).collect();
                let lang = formen.iter().map(|f| f.0.size.x + luecke).sum::<f32>() - luecke;
                let (hoch, mitte) = (zahl(6), Vector3::new(zahl(2), 0., zahl(3)));
                let y = |o: Vector3| self.welt.land.y([o.x, o.z]);
                let mut lege = |m: &Gd<Mesh>, o: Vector3| {
                    let mut k = MeshInstance3D::new_alloc();
                    k.set_mesh(m);
                    n.add_child(&k);
                    k.set_transform(Transform3D::new(dreh, o));
                    k
                };
                if hoch > 0. && hoch < 2. {
                    let mut b = BoxMesh::new_gd();
                    b.set_size(Vector3::new(lang + 0.4, 0.05, formen.iter().map(|f| f.0.size.z).fold(0.4, f32::max) + 0.3));
                    let mut s = StandardMaterial3D::new_gd();
                    s.set_albedo(Color::from_rgb(0.45, 0.42, 0.37));
                    lege(&b.upcast(), mitte + Vector3::UP * (y(mitte) + hoch - 0.025)).set_material_override(&s);
                }
                let mut x = -0.5 * lang;
                for (a, m) in &mut formen {
                    let unter = mitte + dreh * Vector3::new(x + a.size.x * 0.5, 0., 0.);
                    let o = mitte + dreh * Vector3::new(x - a.position.x, 0., -a.position.z - a.size.z * 0.5);
                    lege(m, o + Vector3::UP * (if hoch > 0. { y(mitte) } else { y(unter) } + hoch - a.position.y));
                    x += a.size.x + luecke;
                }
            }
            "tor" => match self.welt.probenhand().bauten.iter_mut().find(|b| b.id == zahl(1) as u32).and_then(|b| b.wehr.as_mut()) {
                Some(w) => (w.offen, w.schaden, w.bruch) = (zahl(2), zahl(3), zahl(3) >= 1.),
                None => godot_print!("SPUR ERROR tor: keines hat die Nummer {rest}"),
            },
            "brand" => {
                let gleich = |b: &&mut regeln::Bau| z.get(1).is_some_and(|n| n.parse() == Ok(b.id) || tafel::schluessel(b.art.name()) == *n);
                match self.welt.probenhand().bauten.iter_mut().find(gleich) {
                    Some(b) => b.stelle_brand(zahl(2), zahl(3)),
                    None => godot_print!("SPUR ERROR brand: kein Haus {rest}"),
                }
            }
            "rohbau" => {
                let gleich = |b: &&mut regeln::Bau| z.get(1).is_some_and(|n| n.parse() == Ok(b.id) || tafel::schluessel(b.art.name()) == *n);
                match self.welt.probenhand().bauten.iter_mut().find(gleich) {
                    Some(b) => {
                        let fortschritt = zahl(2).clamp(0., 1.);
                        let mut verbaut = regeln::Vorrat::default();
                        b.stelle_bau(fortschritt, Some(verbaut));
                        if z.get(3).is_some_and(|w| w == "weg") {
                            b.abriss_beginnen()
                        } else {
                            b.abriss_absagen()
                        }
                        let posten = b.posten().into_owned();
                        let mut drin = (b.fortschritt() * posten.iter().map(|p| p.1).sum::<u16>() as f32).ceil() as u16;
                        for (w, n) in posten {
                            let k = n.min(drin);
                            drin -= k;
                            verbaut[w] = k;
                            b.stelle_bau(fortschritt, Some(verbaut));
                            b.stelle_lager(w, if z.len() > 3 { 0 } else { n - k });
                        }
                    }
                    None => godot_print!("SPUR ERROR rohbau: kein Haus {rest}"),
                }
            }
            "wind" | "nebel" | "schnee" | "licht" => {
                let da = z.len() > 1;
                self.teile.iter_mut().for_each(|t| {
                    t.natur.zwinge(|w| match z[0].as_str() {
                        "wind" => w.wind = da.then(|| <[f32; 2]>::from(zahl(2).to_radians().sin_cos()).map(|r| r * zahl(1))),
                        "nebel" => w.nebel = da.then(|| zahl(1)),
                        "licht" => w.stunde = da.then(|| zahl(1)),
                        _ => w.schnee = da.then(|| (zahl(1), zahl(2))),
                    })
                });
            }
            "trocken" | "gewitter" | "schneefall" | "regenbogen" => {
                use regeln::wetter::winter;
                let himmel = self.welt.himmel();
                let (stunde, jahr) = (regeln::TAG as f64 / 24., regeln::TAG as f64 * regeln::kalender::JAHR as f64);
                let gang = regeln::kalender::gang;
                let gut = |t: &f64| match z[0].as_str() {
                    "trocken" => himmel.feucht(t / stunde) < 0.02,
                    // Half an hour after a shower, with a low sun.
                    "regenbogen" => {
                        let (h, tag) = (t / stunde, t / stunde % 24.);
                        himmel.front(h) < 0.05 && himmel.front(h - 0.5) > 0.3 && winter(gang(*t)) == 0. && ((7. ..9.).contains(&tag) || (16.5..18.5).contains(&tag))
                    }
                    _ if !(9. ..16.).contains(&(t / stunde % 24.)) => false,
                    "gewitter" => himmel.gewitter(*t) > 0.6,
                    _ => himmel.front(t / stunde) > 0.9 && winter(gang(*t)) == 1.,
                };
                let schritt = if z[0] == "trocken" { jahr } else { stunde * 0.5 };
                match (0..40_000).map(|k| self.welt.zeit + k as f64 * schritt).find(gut) {
                    Some(t) => {
                        self.welt.probenhand().zeit = t;
                        self.welt.probenhand().eis = self.welt.eis_um(t);
                        self.teile.iter_mut().for_each(|t| t.leute.neu_ankleiden());
                    }
                    None => godot_print!("SPUR ERROR {} kommt nicht", z[0]),
                }
                godot_print!("SPUR {} {}, {:.1} Uhr", z[0], self.welt.datum(), self.welt.stunde());
            }
            "raeder" => self.teile.iter_mut().for_each(|t| t.haeuser.raeder_zurueck()),
            "zeichne" => {
                crate::beobachten::IMMER.store(zahl(1) > 0., std::sync::atomic::Ordering::Relaxed);
                zeichnen(zahl(1) > 0.);
            }
            "mensch" => json(self.wen(&z[1]).and_then(|i| self.welt.wer(i)).map_or(Ok(serde_json::json!("niemand")), serde_json::to_value)),
            "bau" => {
                let gleich = |b: &&regeln::Bau| z[1].parse() == Ok(b.id) || tafel::schluessel(b.art.name()) == z[1];
                self.welt.bauten.iter().filter(gleich).for_each(|b| json(serde_json::to_value(b)));
            }
            "lager" => {
                let da = self.welt.alles();
                godot_print!("SPUR {} | Bilanz {:?}", Ware::ALLE.iter().map(|w| format!("{} {}", w.name(), da[*w as usize])).collect::<Vec<_>>().join(", "), self.welt.bilanz());
            }
            "zeit" => godot_print!(
                "SPUR Tag {}, {}, {:.2} Uhr, Jahreszeit {:.2}, {} Leute, {} Bauten",
                self.welt.tag(),
                self.welt.datum(),
                self.welt.stunde(),
                self.welt.jahresgang(),
                self.welt.dorf().count(),
                self.welt.bauten.len()
            ),
            "wahl" | "modus" => {
                let art = |n: &str| Art::ALLE.into_iter().find(|a| tafel::schluessel(a.name()) == n);
                let wort = z.get(2).cloned().unwrap_or_default();
                let haus = self.welt.bauten.iter().find(|b| wort.parse() == Ok(b.id) || tafel::schluessel(b.art.name()) == wort).map(|b| b.id);
                let was = z.get(1).map_or("", String::as_str);
                let wahl = match was {
                    _ if z[0] == "modus" => None,
                    "haus" => haus.map(Wahl::Bau),
                    "mensch" => self.wen(&wort).map(Wahl::Mensch),
                    "platz" => Some(Wahl::Platz([zahl(2), zahl(3)])),
                    "ader" => Some(Wahl::Ader(zahl(2) as usize)),
                    "nachbar" => self.welt.herrschaft(zahl(2) as u8).and_then(|h| h.dorf.bauten.first()).map(|b| Wahl::Nachbar(b.id)),
                    "gebiet" => Some(Wahl::Gebiet(self.welt.land.gebiet([zahl(2), zahl(3)]))),
                    "nichts" => Some(Wahl::Nichts),
                    _ => None,
                };
                let modus = match was {
                    _ if z[0] == "wahl" => None,
                    "schau" => Some(Modus::Schau),
                    "wache" => Some(Modus::Wache),
                    "heer" => Some(Modus::Heer),
                    "abriss" => Some(Modus::Abriss),
                    "mauer" => Some(Modus::Zug),
                    "bau" => art(&wort).map(Modus::Bau),
                    "reihe" => art(&wort).map(Modus::Reihe),
                    "revier" => haus.map(Modus::Revier),
                    "versetzen" => self.wen(&wort).map(Modus::Versetzen),
                    _ => None,
                };
                let ware = Ware::ALLE.into_iter().find(|w| was == "ware" && tafel::schluessel(w.name()) == wort);
                self.kette = ware.map(|w| (w, 1e6));
                self.bodenschau = was == "karte";
                match (wahl, modus) {
                    (Some(w), _) => self.wahl = w,
                    (_, Some(m)) => self.post.borrow_mut().push(Wunsch::Modus(m)),
                    _ if ware.is_some() || self.bodenschau => {}
                    _ => godot_print!("SPUR ERROR {}: gibt es nicht", z.join(" ")),
                }
            }
            "posten" => {
                if let Some(id) = self.wen(&z[1]) {
                    let _ = self.welt.befehl(regeln::befehl::Befehl::Wache(vec![id], Some([zahl(2), zahl(3)])));
                }
            }
            "namenprobe" => self.namenprobe(),
            "ueber" => {
                if let Some(t) = &self.teile {
                    let o = [zahl(1), zahl(2)];
                    self.maus = t.kamera.knoten.unproject_position(Vector3::new(o[0], self.welt.land.y(o).max(0.) + zahl(3), o[1]));
                }
            }
            // The same picture in a window of another shape, or in larger letters.
            // `fenster voll` is the full screen, and tells whether the mouse is held in it.
            "fenster" if z.get(1).is_some_and(|w| *w == "voll") => {
                self.stelle_fenster(0);
                self.halte_maus();
                let vorn = self.base().get_window().is_some_and(|f| f.has_focus());
                godot_print!("SPUR Fenster {}, vorn {vorn}, Maus {:?} bei {}", self.fenster(), Input::singleton().get_mouse_mode(), self.maus);
            }
            "fenster" => {
                if let Some(mut f) = self.base().get_window() {
                    f.set_size(Vector2i::new(zahl(1) as i32, zahl(2) as i32));
                }
            }
            "schrift" => {
                self.schrift = zahl(1) as usize;
                self.teile.iter_mut().for_each(|t| t.tafel.schrift(zahl(1) as usize));
            }
            // One page of the house book by its number, or how many there are.
            "buch" => {
                let alle = crate::hausbuchtexte::Seite::alle();
                match alle.get(zahl(1) as usize).filter(|_| z.len() > 1) {
                    Some(s) => {
                        (self.blatt, self.buch) = (Some(tafel::Blatt::Hausbuch), vec![*s]);
                        godot_print!("SPUR Seite {} {}", zahl(1), s.name());
                    }
                    None => godot_print!("SPUR {} Seiten", alle.len()),
                }
            }
            // Panels and messages out of the picture.
            "blut" => self.teile.iter_mut().for_each(|t| t.wirkung.blut = zahl(1) != 0.),
            "leise" => self.teile.iter_mut().for_each(|t| t.tafel.wurzel.set_visible(zahl(1) == 0.)),
            "frisch" => {}
            _ => return false,
        }
        true
    }
    /// One picture further in the search for faults. True as long as it goes on.
    pub(crate) fn live_suche(&mut self, dt: f32) -> bool {
        let Some(mut s) = self.live.as_mut().and_then(|l| l.suche.take()) else { return false };
        let Some(t) = &self.teile else { return false };
        let w = &self.welt;
        let auge = (!s.alle).then(|| t.kamera.knoten.get_global_position());
        let leiber = t.leute.leiber(w).into_iter().chain(t.tiere.leiber(auge)).collect();
        s.bild.messen(leiber, w.stunde(), dt);
        if w.zeit != s.zeit {
            s.zeit = w.zeit;
            s.regeln.schritt(w);
        }
        s.noch -= dt;
        s.sekunde += dt;
        if s.sekunde > 1. {
            s.sekunde = 0.;
            let mauer = |o: Ort, heim: u32| w.bauten.iter().find(|b| b.id != heim && b.fertig() && !b.art.offen() && !b.art.reihe() && b.drin(o, -0.15));
            for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && m.hoch == 0. && !Welt::oben(m) && m.bahre.is_none()) {
                // Bridges, stairs and work on a roof or a tree lift people for good reason: only the plain ways count.
                let geht = matches!(m.haltung, regeln::Haltung::Gehen | regeln::Haltung::Rennen | regeln::Haltung::Stehen);
                let Some(p) = t.leute.ort(m.id).filter(|_| geht) else { continue };
                let hoch = p.y - w.land.y([p.x, p.z]).max(0.);
                if !(-0.25..0.45).contains(&hoch) {
                    s.regeln.merke(if hoch > 0. { "schwebt" } else { "versinkt" }, format!("{:?}", m.haltung), format!("{hoch:+.2} m {} {} {:.1?}", m.id, m.name, m.ort));
                }
            }
            let hunde: Vec<Ort> = t.tiere.lagen().filter(|t| t.4 && t.0 == "hund").map(|t| t.2).collect();
            for (i, o) in hunde.iter().enumerate() {
                if let Some(n) = hunde[..i].iter().find(|n| abstand(**n, *o) < 0.4) {
                    s.regeln.merke("Hund im Hund", "hund".into(), format!("{o:.1?} {n:.1?}"));
                }
            }
            for (name, heim, o, y, sichtbar) in t.tiere.lagen().filter(|t| t.4) {
                let _ = sichtbar;
                if let Some(b) = mauer(o, heim) {
                    s.regeln.merke("Tier in der Wand", format!("{name} {}", b.art.name()), format!("{o:.1?}"));
                }
                let hoch = y - w.land.y(o).max(0.);
                if name != "kraehe" && !(-0.3..0.5).contains(&hoch) {
                    s.regeln.merke("Tier schwebt oder versinkt", name.into(), format!("{hoch:+.2} m {o:.1?}"));
                }
                if let Some(m) = w.leute.iter().find(|m| m.drin.is_none() && name != "huhn" && name != "kraehe" && abstand(m.ort, o) < 0.3) {
                    s.regeln.merke("Leib im Tier", format!("{name} / {:?}", m.haltung), format!("{} {} {o:.1?}", m.id, m.name));
                }
            }
        }
        if s.noch > 0. {
            if let Some(l) = &mut self.live {
                l.suche = Some(s);
            }
            return true;
        }
        for z in s.regeln.bericht().lines() {
            godot_print!("SPUR {z}");
        }
        s.bild.bericht().iter().for_each(|z| godot_print!("SPUR {z}"));
        true
    }
    /// A picture on its way. True as long as no other order may begin.
    pub(crate) fn live_foto(&mut self) -> bool {
        let ruht = self.live_ruht();
        let Some(l) = &mut self.live else { return false };
        let Some(f) = &mut l.foto else { return false };
        f.gewartet += 1;
        if f.gewartet < 3 || !ruht && f.gewartet < 4000 {
            if f.gewartet % 500 == 499
                && let Some(t) = &self.teile
            {
                godot_print!("SPUR wartet auf {}, Natur ruht {}", t.haeuser.unruhe(), t.natur.ruht());
            }
            // Threads need a moment, the loop does not.
            std::thread::sleep(Duration::from_millis(4));
            return true;
        }
        // From here on it only counts pictures, whatever else begins. The new roofs are in the way of the camera.
        if std::mem::replace(&mut f.gewartet, 4000) < 4000 {
            self.live_kamera();
            return true;
        }
        zeichnen(true);
        f.noch -= 1;
        if f.noch >= 0 {
            return true;
        }
        let (wohin, tempo) = (std::mem::take(&mut f.wohin), f.tempo);
        l.foto = None;
        self.tempo = tempo;
        zeichnen(false);
        if !wohin.is_empty() {
            let bild = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image());
            let gut = bild.is_some_and(|b| b.save_png(&wohin) == godot::global::Error::OK);
            godot_print!("SPUR foto {wohin} {}", if gut { "gut" } else { "ERROR nicht geschrieben" });
        }
        true
    }
}

/// Where there is something to look at in a wide land: the seats, the ways through, the finds, and the broadest spot of every countryside.
fn sehenswert(land: &regeln::Land) {
    let o = &land.orte;
    godot_print!("SPUR Ecke {:?}", land.raster.ecke());
    o.sitze.iter().for_each(|s| godot_print!("SPUR Sitz {} {:.0?}, Burg {:.0?}", s.name, s.dorf.ort, s.burg.ort));
    o.engen
        .iter()
        .for_each(|e| godot_print!("SPUR {:?} {} {:.0?} dreh {:.0} breit {:.0} lang {:.0} hoch {:.1}", e.art, e.name, e.ort, e.dreh.to_degrees(), e.breite, e.lang, e.hoehe));
    o.strassen.iter().for_each(|s| {
        let mitte = s.punkte.get(s.punkte.len() / 2);
        godot_print!("SPUR Straße {} breit, {} Punkte, mitten {mitte:.0?}", s.breite, s.punkte.len());
    });
    o.fundorte.iter().for_each(|f| godot_print!("SPUR {} {:.0?}", f.art.name(), f.ort));
    let (m, zellen) = (land.zellen(), land.zellen().pow(2));
    let strich: Vec<_> = (0..zellen).map(|z| land.landstrich(land.zellort(z))).collect();
    for s in regeln::orte::Landstrich::ALLE {
        let rein = |z: usize| (0..81).filter(|k| strich.get((z + k / 9 * m + k % 9).wrapping_sub(4 * m + 4)) == Some(&s)).count();
        if let Some(z) = (0..zellen).step_by(3).filter(|&z| land.raster.zum_rand(land.zellort(z)) > 50.).max_by_key(|&z| rein(z)) {
            godot_print!("SPUR {} {:.0?}, {} von hundert", s.name(), land.zellort(z), strich.iter().filter(|&&t| t == s).count() * 100 / zellen);
        }
    }
}
