//! Tells how well this machine draws and works: a big village by day, by night and in the rain, thirty against thirty,
//! whatever could make a picture stumble, how quickly a click shows, and what the single parts of the picture cost.
//! The other choice only flies, for twenty minutes, and watches whether anything gets slower or grows.
use crate::kamera::Blick;
use crate::tafel::schluessel;
use godot::classes::rendering_server::RenderingInfo;
use godot::classes::*;
use godot::prelude::*;
use landschaft::profil;
use regeln::leute::Rolle;
use regeln::{Art, Ort, Welt};
use std::fmt::Write;
use std::sync::Mutex;
use std::time::Instant;

pub const DORF: &str = "res://mess/dorf.json";
/// The numbers once more, to send them to somebody.
const DATEI: &str = "user://leistung.txt";
/// One piece of the way: how long it lasts, what happens before it, and how many seconds of it do not count, because shaders
/// are being built or because somebody has just put the clock forward.
struct Etappe {
    name: &'static str,
    dauer: f32,
    anlauf: f32,
    befehle: &'static [&'static str],
    auge: Auge,
}
#[derive(Clone, Copy, PartialEq)]
enum Auge {
    /// Near, over the roofs, from afar, once around.
    Flug,
    Steht,
    /// Over the robbers, wherever they are.
    Kampf,
    /// Steady, while a house appears now and then.
    Bauen,
    /// Steady, while one house after the other is chosen.
    Klick,
}
const fn etappe(name: &'static str, dauer: f32, anlauf: f32, auge: Auge, befehle: &'static [&'static str]) -> Etappe {
    Etappe { name, dauer, anlauf, befehle, auge }
}
const KURZ: [Etappe; 8] = [
    etappe("Mittag", 40., 6., Auge::Flug, &["uhr 1 11 1"]),
    etappe("Nacht", 14., 4., Auge::Flug, &["uhr 1 22 1"]),
    etappe("Regen", 14., 4., Auge::Flug, &["regen"]),
    etappe("30 gegen 30", 26., 2., Auge::Kampf, &["uhr 1 11 1", "raub 0 24 30"]),
    etappe("Winteranfang", 12., 4., Auge::Steht, &["uhr 2 23.88 5"]),
    etappe("Festaufbau", 12., 3., Auge::Steht, &["uhr 1 16 1", "fest rang"]),
    etappe("Häuser bauen", 10., 3., Auge::Bauen, &["uhr 1 11 1"]),
    etappe("Klicks", 9., 2., Auge::Klick, &[]),
];
/// From eight in the morning to the same light a day later.
const LANG: [Etappe; 1] = [etappe("Dauerlauf", 1230., 30., Auge::Flug, &["uhr 1 8 1"])];
/// Over whatever village is there. Only a trace asks for that.
const FLUG: [Etappe; 1] = [etappe("Flug", 40., 4., Auge::Flug, &[])];
/// Seconds of one flight around.
const RUNDE: f32 = 40.;
/// So often the long run writes a line, and so much of it is compared, first against last.
const MINUTE: f32 = 60.;
const VERGLEICH: usize = 3;
/// What is taken away for a moment to see what it costs, and what brings it back. One word a picture, as in a trace.
/// Those called „Godots Weg“ are how Godot would do it by itself: they tell what our own ways save on this chip.
const TEILE: [(&str, &[&str], &[&str]); 25] = [
    ("Kontaktschatten", &["wert x_ssao 0"], &["wert x_ssao 1"]),
    ("Kantenlicht", &["wert x_kanten 0"], &["wert x_kanten 1"]),
    ("Glühen", &["wert x_glow 0"], &["wert x_glow 1"]),
    ("Sonnenschatten", &["wert x_schatten 0"], &["wert x_schatten 1"]),
    ("Glättung 2x statt 4x", &["msaa 1"], &["msaa 2"]),
    ("Glättung ganz", &["msaa 0"], &["msaa 2"]),
    ("Aus mehreren Bildern statt Glättung 4x", &["zeitlich 1"], &["msaa 2"]),
    ("Halme", &["fort halm"], &["zurueck halm"]),
    ("Kraut und Ranken", &["fort kraut", "fort ranke"], &["zurueck kraut", "zurueck ranke"]),
    ("Bäume", &["fort pflanze"], &["zurueck pflanze"]),
    ("Häuser", &["fort haus"], &["zurueck haus"]),
    ("Dinge", &["fort ding"], &["zurueck ding"]),
    ("Leute", &["fort kleid"], &["zurueck kleid"]),
    ("Tiere", &["fort fell"], &["zurueck fell"]),
    ("Fenster", &["leer glas"], &["voll glas"]),
    ("Boden", &["fort boden"], &["zurueck boden"]),
    ("Wasser", &["fort wasser"], &["zurueck wasser"]),
    ("Alles in einer Farbe", &["einfarbig 1"], &["einfarbig 0"]),
    ("Alles in einer Farbe ohne Glättung", &["einfarbig 1", "msaa 0"], &["einfarbig 0", "msaa 2"]),
    ("Nichts im Bild", &["fort"], &["zurueck"]),
    ("Godots Weg: Tiefe zweimal", &["msaa 2 1"], &["msaa 2"]),
    ("Godots Weg: Glühen groß", &["wert x_gross 1", "msaa 1", "msaa 2"], &["wert x_gross 0", "msaa 1", "msaa 2"]),
    ("Godots Weg: Dunst im eigenen Durchgang", &["wert x_kuppel 1"], &["wert x_kuppel 0"]),
    ("Eigenes Godot: Festes und Laub getrennt", &["durchgang 1 0"], &["durchgang 1 1"]),
    ("Eigenes Godot: wie von der Stange", &["durchgang 0 0"], &["durchgang 1 1"]),
];
/// Orders that give the shaders another text or ask for a kind of them that is not baked. Then this machine translates more than a hundred of them,
/// with every core busy and the picture standing still for minutes. Only for whoever sets MESSEN_ALLES.
fn uebersetzt(befehl: &str) -> bool {
    ["einfarbig 1", "zeitlich 1", "msaa 0", "msaa 2 1"].contains(&befehl)
}
/// Only what this machine and this Godot can do. „Eigenes Godot“ needs the changes from spiel/eigenes-godot.
fn teile() -> &'static [(&'static str, &'static [&'static str], &'static [&'static str])] {
    static DA: std::sync::OnceLock<Vec<(&str, &[&str], &[&str])>> = std::sync::OnceLock::new();
    DA.get_or_init(|| {
        let alles = std::env::var_os("MESSEN_ALLES").is_some();
        let geht = |n: &str| (landschaft::vorab::eigenes() || !n.starts_with("Eigenes")) && (landschaft::vorab::zeitlich_moeglich() || !n.starts_with("Aus mehreren"));
        TEILE.into_iter().filter(|t| geht(t.0) && (alles || !t.1.iter().any(|b| uebersetzt(b)))).collect()
    })
}
/// Seconds: every part once in passing, so that its shaders are there, then to come to rest and to count.
const PROBE: f32 = 0.5;
const RUHE: f32 = 0.6;
const ZAEHLT: f32 = 1.1;
const STAND: Blick = Blick { x: 0., z: 10., weit: 45., dreh: 0.35, neig: 0.6 };
/// The slowest pictures are told one by one, with what took long in them.
const SCHLIMMSTE: usize = 12;

/// Which machine it is, as far as the system tells.
fn rechner() -> String {
    let os = Os::singleton();
    let teile = [os.get_model_name(), os.get_processor_name()].map(|t| t.to_string()).into_iter().filter(|t| !t.is_empty() && t != "GenericDevice");
    teile.chain([format!("{} Kerne", os.get_processor_count()), format!("{} {}", os.get_name(), os.get_version())]).collect::<Vec<_>>().join(", ")
}
/// Opens the folder with the file marked in it: from there it goes into any letter.
pub fn zeige_datei() {
    let wo = ProjectSettings::singleton().globalize_path(DATEI);
    let _ = Os::singleton().shell_show_in_file_manager(&wo);
}
fn teildauer() -> f32 {
    let n = 2 * teile().len();
    n as f32 * PROBE + (n + 1) as f32 * (RUHE + ZAEHLT)
}
/// How long the whole of it takes at least, for the button.
pub fn dauert(lang: bool) -> String {
    let s: f32 = if lang { LANG[0].dauer } else { KURZ.iter().map(|e| e.dauer).sum::<f32>() + teildauer() };
    format!("{:.0} Minuten", (s / 60.).ceil())
}
/// Brings back whatever may still be gone, and the pace of the screen with it.
pub fn zurueck() -> impl Iterator<Item = &'static str> {
    profil::mitschreiben(false);
    landschaft::vorab::stoppe(false);
    DisplayServer::singleton().window_set_vsync_mode(display_server::VSyncMode::ENABLED);
    teile().iter().flat_map(|t| t.2).copied()
}
/// Megabytes this game holds, as the task manager of the system counts them.
#[cfg(target_os = "macos")]
fn speicher() -> f32 {
    // The kernel fills in rusage_info_v0: sixteen bytes of name, then ten numbers, the eighth is the footprint.
    unsafe extern "C" {
        fn proc_pid_rusage(wer: i32, wie: i32, aus: *mut u64) -> i32;
    }
    let mut a = [0u64; 12];
    let gut = unsafe { proc_pid_rusage(std::process::id() as i32, 0, a.as_mut_ptr()) };
    if gut == 0 { a[9] as f32 / 1048576. } else { 0. }
}
#[cfg(not(target_os = "macos"))]
fn speicher() -> f32 {
    let t = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |n: &str| t.lines().find_map(|z| z.strip_prefix(n)?.trim().strip_suffix("kB")?.trim().parse::<f32>().ok()).unwrap_or(0.);
    // What only maps a file does not count, the driver throws it out and in as it likes.
    (kb("RssAnon:") + kb("VmSwap:")) / 1024.
}
/// What must not grow: megabytes, megabytes on the chip, objects, nodes, resources.
fn bestand() -> [f32; 5] {
    use performance::Monitor as M;
    let p = Performance::singleton();
    let n = |m| p.get_monitor(m) as f32;
    [speicher(), n(M::RENDER_VIDEO_MEM_USED) / 1048576., n(M::OBJECT_COUNT), n(M::OBJECT_NODE_COUNT), n(M::OBJECT_RESOURCE_COUNT)]
}
/// As one writes it here.
fn komma(v: f32, stellen: usize) -> String {
    format!("{v:.stellen$}").replace('.', ",")
}
fn stelle(v: &mut [f32], teil: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len() as f32 * teil) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0.)
}
fn mittel(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len().max(1) as f32
}
/// Milliseconds of every picture in some stretch.
#[derive(Default, Clone)]
struct Werte {
    uhr: Vec<f32>,
    faden: Vec<f32>,
    eigen: Vec<f32>,
    chip: Vec<f32>,
}
impl Werte {
    fn dazu(&mut self, b: &profil::Bild, chip: f32) {
        self.uhr.push(b.uhr);
        self.faden.push(b.faden);
        self.eigen.push(b.eigen);
        self.chip.push(chip);
    }
    fn je_sekunde(&self) -> f32 {
        1000. / mittel(&self.uhr).max(0.01)
    }
    /// Of a hundred pictures so many come within 20 ms.
    fn fluessig(&self) -> f32 {
        self.uhr.iter().filter(|u| **u < 20.).count() as f32 * 100. / self.uhr.len().max(1) as f32
    }
    fn zeile(&mut self) -> String {
        let v = [
            self.je_sekunde(),
            stelle(&mut self.uhr, 0.95),
            stelle(&mut self.uhr, 0.99),
            self.uhr.last().copied().unwrap_or(0.),
            self.fluessig(),
            stelle(&mut self.faden, 0.5),
            stelle(&mut self.faden, 0.95),
            stelle(&mut self.eigen, 0.5),
            stelle(&mut self.eigen, 0.95),
            stelle(&mut self.chip, 0.5),
            stelle(&mut self.chip, 0.95),
        ];
        v.iter().map(|x| format!("{:>8}", komma(*x, 1))).collect()
    }
}
const SPALTEN: &str = "  Bilder     95%     99%   längst  <20ms%  Faden~ Faden95  Eigen~ Eigen95   Chip~  Chip95";
/// One line of the long run, or ten seconds of the short one.
struct Abschnitt {
    ab: f32,
    werte: Werte,
    bestand: [f32; 5],
}
struct Schlimm {
    etappe: &'static str,
    um: f32,
    bild: profil::Bild,
}
/// When a click was made, and what became of the others: ms until their picture was handed to the chip.
static KLICKS: Mutex<Vec<f32>> = Mutex::new(Vec::new());

pub struct Messung {
    /// What the game shall do before the next picture, and when it was thought of.
    befehle: std::collections::VecDeque<String>,
    weg: &'static [Etappe],
    lang: bool,
    /// The stretch we are in, or past the last one, and the seconds since it began.
    nr: usize,
    um: f32,
    /// Seconds of all that is behind us.
    zeit: f32,
    alt: Instant,
    alle: Werte,
    je: Vec<(Werte, [f32; 3])>,
    verlauf: Vec<Abschnitt>,
    schlimm: Vec<Schlimm>,
    kampf: Option<Blick>,
    getan: usize,
    /// Where houses can go, and how many spots have been looked at.
    plaetze: Vec<Ort>,
    gesucht: usize,
    kopf: String,
    schritt: usize,
    werte: Vec<Vec<f32>>,
    stufen: Vec<(String, Vec<f32>)>,
}
impl Messung {
    fn mit(weg: &'static [Etappe], lang: bool) -> Self {
        KLICKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
        profil::mitschreiben(true);
        let mut m = Self {
            befehle: Default::default(),
            weg,
            lang,
            nr: 0,
            um: 0.,
            zeit: 0.,
            alt: Instant::now(),
            alle: Werte::default(),
            je: vec![],
            verlauf: vec![],
            schlimm: vec![],
            kampf: None,
            getan: 0,
            plaetze: vec![],
            gesucht: 0,
            kopf: String::new(),
            schritt: 0,
            werte: vec![],
            stufen: vec![],
        };
        m.beginne();
        m
    }
    pub fn neu(lang: bool) -> Self {
        if lang { Self::mit(&LANG, true) } else { Self::mit(&KURZ, false) }
    }
    pub fn flug() -> Self {
        Self::mit(&FLUG, false)
    }
    fn beginne(&mut self) {
        (self.um, self.getan) = (0., 0);
        self.je.push(Default::default());
        self.befehle.extend(self.weg[self.nr].befehle.iter().map(|b| b.to_string()));
    }
    /// The next order. A click counts from here on.
    pub fn naechster(&mut self) -> Option<String> {
        let b = self.befehle.pop_front()?;
        if b.starts_with("hin ") {
            let seit = Instant::now();
            // The picture that is just being made does not know of it yet, the next one shows it.
            let danach = Callable::from_sync_fn("klick_kommt", move |_| {
                let da = Callable::from_sync_fn("klick_da", move |_| KLICKS.lock().unwrap_or_else(|e| e.into_inner()).push(seit.elapsed().as_secs_f32() * 1000.));
                RenderingServer::singleton().request_frame_drawn_callback(&da);
            });
            RenderingServer::singleton().request_frame_drawn_callback(&danach);
        }
        Some(b)
    }
    /// Seconds until it is through, on a machine that keeps up.
    pub fn rest(&self) -> f32 {
        if self.nr < self.weg.len() {
            let teile = if self.lang { 0. } else { teildauer() };
            return self.weg[self.nr..].iter().map(|e| e.dauer).sum::<f32>() - self.um + teile;
        }
        let (n, s) = (2 * teile().len(), self.schritt);
        (n.saturating_sub(s) as f32 * PROBE + (2 * n + 1 - s.max(n).min(2 * n + 1)) as f32 * (RUHE + ZAEHLT) - self.um).max(0.)
    }
    /// Where the eye is now.
    pub fn blick(&mut self, welt: &Welt) -> Blick {
        match self.weg.get(self.nr).map(|e| e.auge) {
            Some(Auge::Flug) => {
                let t = self.um / RUNDE;
                let weit = 14. + 62. * (0.5 - 0.5 * (t * std::f32::consts::TAU * 2.).cos());
                Blick { x: 9. * (t * 9.).sin(), z: -14. + 16. * (t * 6.).cos(), weit, dreh: 0.35 + t * std::f32::consts::TAU, neig: 0.42 + weit * 0.005 }
            }
            Some(Auge::Kampf) => *self.kampf.get_or_insert_with(|| {
                let sie: Vec<Ort> = welt.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).map(|m| m.ort).collect();
                let n = sie.len().max(1) as f32;
                Blick { x: sie.iter().map(|o| o[0]).sum::<f32>() / n, z: sie.iter().map(|o| o[1]).sum::<f32>() / n, weit: 26., ..STAND }
            }),
            _ => STAND,
        }
    }
    /// Things that happen in the middle of a stretch.
    fn tu(&mut self, welt: &mut Welt) {
        // Looking for places is not what is measured here: a few with every picture that does not count.
        if self.plaetze.len() < 12 && self.gesucht < 6000 && self.um < self.weg[self.nr].anlauf {
            for k in self.gesucht..self.gesucht + 40 {
                let (a, l) = (k as f32 * 2.399, 6. + (k as f32).sqrt() * 0.7);
                let o = [l * a.sin(), 6. + l * a.cos()];
                if self.plaetze.iter().all(|&p| regeln::abstand(p, o) > 14.) && welt.pruefe(Art::Backstube, o, 0.3).is_ok() {
                    self.plaetze.push(o);
                }
            }
            self.gesucht += 40;
        }
        let auge = self.weg[self.nr].auge;
        let takt = if auge == Auge::Klick { 0.5 } else { 2. };
        if !matches!(auge, Auge::Bauen | Auge::Klick) || self.um < self.weg[self.nr].anlauf + takt * self.getan as f32 {
            return;
        }
        self.getan += 1;
        if auge == Auge::Klick {
            let haeuser = [Art::Wohnhaus, Art::Taverne, Art::Schmiede, Art::Backstube, Art::Burg];
            return self.befehle.push_back(format!("hin {}", schluessel(haeuser[self.getan % haeuser.len()].name())));
        }
        let art = [Art::Wohnhaus, Art::Backstube, Art::Wohnhaus][self.getan % 3];
        if let Some(k) = self.plaetze.iter().position(|&o| welt.pruefe(art, o, 0.3).is_ok()) {
            welt.stelle_hin(art, self.plaetze.swap_remove(k), 0.3);
        }
    }
    /// One picture more. At the end the words for the sheet.
    pub fn bild(&mut self, sicht: &Gd<Viewport>, welt: &mut Welt) -> Option<String> {
        let ms = self.alt.elapsed().as_secs_f32() * 1000.;
        self.alt = Instant::now();
        let mut rs = RenderingServer::singleton();
        let rid = sicht.get_viewport_rid();
        let chip = rs.viewport_get_measured_render_time_gpu(rid) as f32;
        if self.nr >= self.weg.len() {
            return self.teil(ms, chip, sicht);
        }
        rs.viewport_set_measure_render_time(rid, true);
        // A machine that stands still for a moment must not lose the rest of the way.
        let dt = (ms / 1000.).min(0.5);
        (self.um, self.zeit) = (self.um + dt, self.zeit + dt);
        self.tu(welt);
        let e = &self.weg[self.nr];
        if let Some(b) = profil::letztes().filter(|_| self.um > e.anlauf) {
            let (w, n) = &mut self.je[self.nr];
            w.dazu(&b, chip);
            let info = |i| rs.get_rendering_info(i) as f32;
            for (n, v) in n.iter_mut().zip([info(RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME), info(RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME), 1.]) {
                *n += v;
            }
            // The two choices have each their own idea of how it goes on the whole.
            if e.auge == Auge::Flug {
                self.alle.dazu(&b, chip);
            }
            let je = if self.lang { MINUTE } else { 10. };
            if self.verlauf.last().is_none_or(|a| self.zeit - a.ab >= je) {
                self.verlauf.push(Abschnitt { ab: self.zeit, werte: Werte::default(), bestand: bestand() });
            }
            self.verlauf.last_mut().unwrap().werte.dazu(&b, chip);
            if b.uhr > self.schlimm.last().filter(|_| self.schlimm.len() == SCHLIMMSTE).map_or(0., |s| s.bild.uhr) {
                self.schlimm.push(Schlimm { etappe: e.name, um: self.um, bild: b });
                self.schlimm.sort_by(|a, b| b.bild.uhr.total_cmp(&a.bild.uhr));
                self.schlimm.truncate(SCHLIMMSTE);
            }
        }
        if self.um < e.dauer {
            return None;
        }
        if e.auge == Auge::Klick {
            self.befehle.push_back("leer".into());
        }
        self.nr += 1;
        if self.nr < self.weg.len() {
            self.beginne();
            return None;
        }
        self.um = 0.;
        profil::mitschreiben(false);
        self.kopf = self.oben();
        if self.lang {
            rs.viewport_set_measure_render_time(rid, false);
            let (dauer, anhang) = (self.dauerlauf(), self.anhang());
            let t = format!("{}\n\n{dauer}\n\n{anhang}", self.kopf);
            schreibe(&t);
            return Some(t);
        }
        // A chip that waits for the screen slows its clock down, and then every number is too high.
        DisplayServer::singleton().window_set_vsync_mode(display_server::VSyncMode::DISABLED);
        // What a lower step leaves out could not be taken away.
        self.befehle.extend(["msaa 2".into(), "wert x_ssao 1".into()]);
        None
    }
    /// What one reads first.
    fn oben(&mut self) -> String {
        let g = DisplayServer::singleton().window_get_size();
        let hz = Some(DisplayServer::singleton().screen_get_refresh_rate()).filter(|h| h.is_finite() && *h > 0.).map_or(String::new(), |h| format!(", Bildschirm {h:.0} Hz"));
        let a = &mut self.alle;
        let zeit = |v: &mut [f32]| (stelle(v, 0.5), stelle(v, 0.95));
        let (gpu, cpu, eigen) = (zeit(&mut a.chip), zeit(&mut a.faden), zeit(&mut a.eigen));
        // Not every driver tells how long the chip took.
        let chip = if gpu.0 > 0. { format!("{} ms, langsam {} ms", komma(gpu.0, 1), komma(gpu.1, 1)) } else { "sagt keine Zeiten".into() };
        format!(
            "{:.0} Bilder je Sekunde\n95 von 100 Bildern unter {} ms, 99 unter {} ms\nGrafikchip {chip}\nProzessor {} ms, langsam {} ms, davon Regeln und Bildvorbereitung {} und {}\n{} × {} Punkte{hz}{}\n{}\n{}\nAuenwacht {}",
            a.je_sekunde(),
            komma(stelle(&mut a.uhr, 0.95), 0),
            komma(stelle(&mut a.uhr, 0.99), 0),
            komma(cpu.0, 1),
            komma(cpu.1, 1),
            komma(eigen.0, 1),
            komma(eigen.1, 1),
            g.x,
            g.y,
            if landschaft::vorab::nebenher() { ", mehr Kerne" } else { "" },
            RenderingServer::singleton().get_video_adapter_name(),
            rechner(),
            env!("CARGO_PKG_VERSION"),
        )
    }
    /// First against last, the same light and the same way.
    fn dauerlauf(&mut self) -> String {
        let n = self.verlauf.len();
        let k = VERGLEICH.min(n / 2).max(1);
        let mut v = [0, n.saturating_sub(k)].map(|ab| {
            let mut w = Werte::default();
            let mut m = [0.; 5];
            for a in self.verlauf.iter().skip(ab).take(k) {
                w.uhr.extend(&a.werte.uhr);
                w.faden.extend(&a.werte.faden);
                w.chip.extend(&a.werte.chip);
                m.iter_mut().zip(a.bestand).for_each(|(m, b)| *m += b / k as f32);
            }
            (w, m)
        });
        let mut t = format!("Vom Anfang zum Ende, je {k} Minuten:");
        let [a, b] = &mut v;
        let mut zeile = |was: &str, a: f32, b: f32, stellen: usize| {
            let _ = write!(t, "\n{was} {}→{}", komma(a, stellen), komma(b, stellen));
        };
        zeile("Bilder je Sekunde", a.0.je_sekunde(), b.0.je_sekunde(), 1);
        zeile("99 von 100 unter, ms", stelle(&mut a.0.uhr, 0.99), stelle(&mut b.0.uhr, 0.99), 1);
        zeile("Grafikchip, ms", stelle(&mut a.0.chip, 0.5), stelle(&mut b.0.chip, 0.5), 1);
        zeile("Prozessor, ms", stelle(&mut a.0.faden, 0.5), stelle(&mut b.0.faden, 0.5), 1);
        for (i, was) in ["Speicher, MB", "Speicher des Chips, MB", "Objekte", "Knoten", "Dateien im Speicher"].into_iter().enumerate() {
            zeile(was, a.1[i], b.1[i], 0);
        }
        t
    }
    /// What only stands in the file: for whoever has to find out why.
    fn anhang(&mut self) -> String {
        let mut t = format!("{:<14}{SPALTEN}   Aufrufe  Dreiecke", "Strecke, ms");
        for (e, (w, n)) in self.weg.iter().zip(&mut self.je) {
            let _ = write!(t, "\n{:<14}{}{:>10.0}{:>10.0}", e.name, w.zeile(), n[0] / n[2].max(1.), n[1] / n[2].max(1.));
        }
        t += &format!("\n\n{:<14}{SPALTEN}  Speicher   Chip-MB  Objekte   Knoten  Dateien", "Verlauf ab s");
        for a in &mut self.verlauf {
            let _ = write!(t, "\n{:<14.0}{}{}", a.ab, a.werte.zeile(), a.bestand.iter().map(|b| format!("{b:>9.0}")).collect::<String>());
        }
        t += "\n\nLängste Bilder: Uhr, Hauptfaden, was darin dauerte";
        for s in &self.schlimm {
            let teile: Vec<_> = s.bild.teile.iter().take(5).map(|(n, ms)| format!("{n} {}", komma(*ms, 1))).collect();
            let _ = write!(t, "\n{} nach {} s: {} ms, {} ms. {}", s.etappe, komma(s.um, 1), komma(s.bild.uhr, 0), komma(s.bild.faden, 1), teile.join(", "));
        }
        t += &format!("\n\nLaden, Sekunden seit dem Start:\n{}\n", profil::marken());
        t
    }
    /// The second half: the camera stands still, and one part after the other goes and comes back.
    fn teil(&mut self, ms: f32, gpu: f32, sicht: &Gd<Viewport>) -> Option<String> {
        self.um += ms / 1000.;
        let n = teile().len();
        // First everything in passing, then the single steps of the picture, then in turns with and without.
        let dauer = if self.schritt < 2 * n { PROBE } else { RUHE + ZAEHLT };
        if self.schritt >= 2 * n && self.um > RUHE {
            let w = self.schritt - 2 * n;
            self.werte.resize_with(self.werte.len().max(w + 1), Vec::new);
            // Where the chip tells no time the pace of the pictures has to do.
            self.werte[w].push(if gpu > 0. { gpu } else { ms });
            if w == 0 {
                self.lies();
            }
        }
        if self.um < dauer {
            return None;
        }
        self.um = 0.;
        self.schritt += 1;
        landschaft::vorab::stoppe(self.schritt == 2 * n);
        let (s, warm) = (self.schritt, self.schritt <= 2 * n);
        let i = if warm { s - 1 } else { s - 2 * n - 1 };
        if i < 2 * n {
            let t = &teile()[i / 2];
            self.befehle.extend(if i % 2 == 0 { t.1 } else { t.2 }.iter().map(|b| b.to_string()));
            return None;
        }
        RenderingServer::singleton().viewport_set_measure_render_time(sicht.get_viewport_rid(), false);
        let mitte: Vec<f32> = self.werte.iter_mut().map(|w| stelle(w, 0.5)).collect();
        let mut t = format!("{}\n\n99 von 100 Bildern unter, ms:", std::mem::take(&mut self.kopf));
        for (e, (w, _)) in self.weg.iter().zip(&mut self.je) {
            let _ = write!(t, "\n{} {}", e.name, komma(stelle(&mut w.uhr, 0.99), 0));
        }
        // What the chip still has to do once the picture is handed over comes on top.
        let mut k = std::mem::take(&mut *KLICKS.lock().unwrap_or_else(|e| e.into_inner()));
        if !k.is_empty() {
            let _ = write!(t, "\nKlick bis Bild {}", komma(stelle(&mut k, 0.99) + mitte[0], 0));
        }
        t += "\n\nOhne das wäre es anders um, ms:";
        for (i, (name, ..)) in teile().iter().enumerate() {
            // Against the mean of before and after: a chip gets warm.
            let um = mitte[2 * i + 1] - 0.5 * (mitte[2 * i] + mitte[2 * i + 2]);
            let _ = write!(t, "\n{name} {}{}", if um < 0. { "−" } else { "+" }, komma(um.abs(), 2));
        }
        let _ = write!(t, "\n\nIm Stehen auf höchster Stufe {} ms{}", komma(mitte[0], 2), if self.stufen.is_empty() { "" } else { ", davon:" });
        for (name, w) in &mut self.stufen {
            let _ = write!(t, "\n{name} {}", komma(stelle(w, 0.5), 2));
        }
        let _ = write!(t, "\n\nKlicks, ms bis das Bild an den Chip geht: {}", k.iter().map(|k| komma(*k, 1)).collect::<Vec<_>>().join(" "));
        t += "\n\n";
        t += &self.anhang();
        schreibe(&t);
        Some(t)
    }
    /// How long the steps of one picture took on the chip.
    fn lies(&mut self) {
        let Some(chip) = RenderingServer::singleton().get_rendering_device() else { return };
        let zeiten: Vec<_> =
            (0..chip.get_captured_timestamps_count()).map(|i| (chip.get_captured_timestamp_name(i).to_string(), chip.get_captured_timestamp_gpu_time(i))).collect();
        let stufen = landschaft::vorab::STUFEN;
        // Godot notes a time of its own right before every hook: a step begins where the one before it ended, the first with the picture.
        let Some(erste) = zeiten.iter().position(|z| z.0 == stufen[0]) else { return };
        // The long name only exists while Godot keeps its own record, at a player's there is just the other one.
        let Some(anfang) = zeiten[..erste].iter().rposition(|z| z.0.starts_with("> Render Viewport") || z.0.starts_with("vp_begin")) else { return };
        let mut vorher = zeiten[anfang].1;
        for (name, um) in &zeiten[erste..] {
            if !stufen.contains(&name.as_str()) {
                continue;
            }
            let ms = um.saturating_sub(vorher) as f32 / 1e6;
            vorher = *um;
            match self.stufen.iter_mut().find(|s| s.0 == *name) {
                Some(s) => s.1.push(ms),
                None => self.stufen.push((name.clone(), vec![ms])),
            }
        }
    }
}
fn schreibe(t: &str) {
    if let Some(mut f) = FileAccess::open(DATEI, file_access::ModeFlags::WRITE) {
        f.store_string(t);
    }
}
/// Godot prints one picture a second with --gpu-profile. With PASSE set in the environment this keeps every picture and tells the undisturbed ones: other games on the same chip
/// only ever make a step slower.
#[derive(Default)]
pub struct Stufen(std::collections::BTreeMap<String, Vec<f32>>, u64, Vec<[f64; 2]>);
/// Milliseconds this game alone has kept the chip busy since its start, whatever others do there. Only Linux counts that.
fn chipzeit() -> Option<f64> {
    let dateien = std::fs::read_dir("/proc/self/fdinfo").ok()?;
    let ns = |t: String| t.lines().find_map(|z| z.strip_prefix("drm-engine-render:")?.trim().strip_suffix(" ns")?.parse::<f64>().ok());
    dateien.flatten().filter_map(|d| ns(std::fs::read_to_string(d.path()).ok()?)).reduce(f64::max).map(|z| z / 1e6)
}
impl Stufen {
    pub fn bild(&mut self) {
        let Some(chip) = RenderingServer::singleton().get_rendering_device() else { return };
        let nr = chip.get_captured_timestamps_frame();
        if nr == self.1 {
            return;
        }
        self.1 = nr;
        if let Some(z) = chipzeit() {
            self.2.push([nr as f64, z]);
        }
        let z: Vec<_> = (0..chip.get_captured_timestamps_count()).map(|i| (chip.get_captured_timestamp_name(i).to_string(), chip.get_captured_timestamp_gpu_time(i))).collect();
        // Small pictures inside the picture take the same steps under the same names: what counts is all of them together.
        let mut summe = std::collections::BTreeMap::<&str, f32>::new();
        for w in z.windows(2) {
            if !w[0].0.starts_with(['<', '>']) && w[1].1 > w[0].1 {
                *summe.entry(&w[0].0).or_default() += (w[1].1 - w[0].1) as f32 / 1e6;
            }
        }
        for (name, ms) in summe {
            self.0.entry(name.to_string()).or_default().push(ms);
        }
    }
    pub fn sag(&mut self) {
        for (name, mut v) in std::mem::take(&mut self.0) {
            godot_print!("\t\t-{name}: {:.2}ms", stelle(&mut v, 0.04));
        }
        // The slope over all pictures: the chip lags behind by one or two of them.
        let v = std::mem::take(&mut self.2);
        let n = v.len() as f64;
        let [mx, my] = [0, 1].map(|i| v.iter().map(|p| p[i]).sum::<f64>() / n);
        let steigung = v.iter().map(|p| (p[0] - mx) * (p[1] - my)).sum::<f64>() / v.iter().map(|p| (p[0] - mx).powi(2)).sum::<f64>();
        if steigung.is_finite() {
            godot_print!("CHIP {steigung:.1} {n}");
        }
    }
}

thread_local!(static SPITZE: std::cell::Cell<[f32; 4]> = const { std::cell::Cell::new([0.; 4]) });
/// Only for the memory trace. Record each counter separately, including the pictures behind the curtain.
pub fn spitzen() {
    static MISST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*MISST.get_or_init(|| std::env::var_os("AUENWACHT_BEDARF").is_some()) {
        return;
    }
    use rendering_server::RenderingInfo as R;
    let r = RenderingServer::singleton();
    let [grafik, texturen, puffer] = [R::VIDEO_MEM_USED, R::TEXTURE_MEM_USED, R::BUFFER_MEM_USED].map(|i| r.get_rendering_info(i) as f32 / 1048576.);
    let jetzt = [speicher(), grafik, texturen, puffer];
    let alt = SPITZE.get();
    SPITZE.set(std::array::from_fn(|i| alt[i].max(jetzt[i])));
}
/// A mark in a trace. Textures include render targets. Driver memory also includes the transfer buffers.
pub fn bedarf(name: &str, w: &Welt) {
    use performance::Monitor as M;
    let [prozess, grafik, objekte, knoten, ressourcen] = bestand();
    let p = Performance::singleton();
    let [texturen, puffer, godot] = [M::RENDER_TEXTURE_MEM_USED, M::RENDER_BUFFER_MEM_USED, M::MEMORY_STATIC].map(|m| p.get_monitor(m) / 1048576.);
    let spitze = SPITZE.take();
    let jetzt = [prozess, grafik, texturen as f32, puffer as f32];
    let [a, b, c, d] = std::array::from_fn(|i| spitze[i].max(jetzt[i]));
    godot_print!(
        "SPUR BEDARF {name} {prozess:.1} {grafik:.1} {texturen:.1} {puffer:.1} {a:.1} {b:.1} {c:.1} {d:.1} {godot:.1} {objekte} {knoten} {ressourcen} {} {} {} {} {:.1} {} {} {}",
        p.get_monitor(M::OBJECT_ORPHAN_NODE_COUNT),
        w.saat,
        w.bauten.len(),
        w.leute.len(),
        w.zeit,
        Time::singleton().get_ticks_msec(),
        Engine::singleton().get_process_frames(),
        std::process::id()
    );
}
