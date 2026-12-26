//! A flight over a known village that tells how well this machine draws it.
use crate::kamera::Blick;
use godot::classes::*;
use godot::prelude::*;
use std::time::Instant;

pub const DORF: &str = "res://mess/dorf.json";
/// The numbers once more, to send them to somebody.
const DATEI: &str = "user://leistung.txt";
const DAUER: f32 = 40.;
/// The first seconds build shaders and pull textures in, they do not count.
const ANLAUF: f32 = 4.;
/// What is taken away for a moment to see what it costs, and what brings it back. One word a picture, as in a trace.
/// The last three are how Godot would do it by itself: they tell what our own ways save on this chip.
const TEILE: [(&str, &[&str], &[&str]); 14] = [
    ("Kontaktschatten", &["wert x_ssao 0"], &["wert x_ssao 1"]),
    ("Kantenlicht", &["wert x_kanten 0"], &["wert x_kanten 1"]),
    ("Glühen", &["wert x_glow 0"], &["wert x_glow 1"]),
    ("Sonnenschatten", &["wert x_schatten 0"], &["wert x_schatten 1"]),
    ("Glättung 2x statt 4x", &["msaa 1"], &["msaa 2"]),
    ("Glättung ganz", &["msaa 0"], &["msaa 2"]),
    ("Halme", &["fort halm"], &["zurueck halm"]),
    ("Laub", &["fort pflanze"], &["zurueck pflanze"]),
    ("Häuser", &["fort haus"], &["zurueck haus"]),
    ("Boden", &["fort boden"], &["zurueck boden"]),
    ("Wasser", &["fort wasser"], &["zurueck wasser"]),
    ("Godots Weg: Tiefe zweimal", &["msaa 2 1"], &["msaa 2"]),
    ("Godots Weg: Glühen groß", &["wert x_gross 1", "msaa 1", "msaa 2"], &["wert x_gross 0", "msaa 1", "msaa 2"]),
    ("Godots Weg: Himmel immer", &["wert x_kuppel 1"], &["wert x_kuppel 0"]),
];
/// Seconds: every part once in passing, so that its shaders are there, then to come to rest and to count.
const PROBE: f32 = 0.7;
const RUHE: f32 = 0.6;
const ZAEHLT: f32 = 1.1;
const STAND: Blick = Blick { x: 0., z: 10., weit: 45., dreh: 0.35, neig: 0.6 };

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
/// How long the whole of it takes at least, in seconds.
const GANZ: f32 = DAUER + 2. * TEILE.len() as f32 * PROBE + (2 * TEILE.len() + 1) as f32 * (RUHE + ZAEHLT);
/// The same for the button, in words.
pub fn dauert() -> String {
    format!("{:.0} Minuten", (GANZ / 60.).ceil())
}
/// Brings back whatever may still be gone, and the pace of the screen with it.
pub fn zurueck() -> impl Iterator<Item = &'static str> {
    landschaft::vorab::stoppe(false);
    DisplayServer::singleton().window_set_vsync_mode(display_server::VSyncMode::ENABLED);
    TEILE.iter().flat_map(|t| t.2).copied()
}
pub struct Messung {
    /// What the game shall do before the next picture.
    pub befehle: std::collections::VecDeque<&'static str>,
    /// The words about the flight, and what came after it.
    flug: Option<String>,
    schritt: usize,
    um: f32,
    werte: Vec<Vec<f32>>,
    stufen: Vec<(String, Vec<f32>)>,
    zeit: f32,
    alt: Instant,
    bilder: Vec<f32>,
    cpu: Vec<f32>,
    gpu: Vec<f32>,
}
/// As one writes it here.
fn komma(v: f32, stellen: usize) -> String {
    format!("{v:.stellen$}").replace('.', ",")
}
fn stelle(v: &mut [f32], teil: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len() as f32 * teil) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0.)
}
impl Messung {
    pub fn neu() -> Self {
        Self { befehle: Default::default(), flug: None, schritt: 0, um: 0., werte: vec![], stufen: vec![], zeit: 0., alt: Instant::now(), bilder: vec![], cpu: vec![], gpu: vec![] }
    }
    /// Seconds until it is through, on a machine that keeps up.
    pub fn rest(&self) -> f32 {
        if self.flug.is_none() {
            return GANZ - self.zeit;
        }
        let (n, s) = (2 * TEILE.len(), self.schritt);
        (n.saturating_sub(s) as f32 * PROBE + (2 * n + 1 - s.max(n).min(2 * n + 1)) as f32 * (RUHE + ZAEHLT) - self.um).max(0.)
    }
    /// Where the eye is now: near, over the roofs, from afar, once around.
    pub fn blick(&self) -> Blick {
        if self.flug.is_some() {
            return STAND;
        }
        let t = self.zeit / DAUER;
        let weit = 14. + 62. * (0.5 - 0.5 * (t * std::f32::consts::TAU * 2.).cos());
        Blick { x: 9. * (t * 9.).sin(), z: -14. + 16. * (t * 6.).cos(), weit, dreh: 0.35 + t * std::f32::consts::TAU, neig: 0.42 + weit * 0.005 }
    }
    /// One picture more. At the end the words for the sheet.
    pub fn bild(&mut self, cpu_ms: f32, sicht: &Gd<Viewport>) -> Option<String> {
        let ms = self.alt.elapsed().as_secs_f32() * 1000.;
        self.alt = Instant::now();
        self.zeit += (ms / 1000.).min(0.5);
        let mut rs = RenderingServer::singleton();
        let rid = sicht.get_viewport_rid();
        if self.flug.is_some() {
            return self.teil(ms, rs.viewport_get_measured_render_time_gpu(rid) as f32, sicht);
        }
        rs.viewport_set_measure_render_time(rid, true);
        if self.zeit > ANLAUF {
            self.bilder.push(ms);
            self.cpu.push(cpu_ms);
            self.gpu.push(rs.viewport_get_measured_render_time_gpu(rid) as f32);
        }
        if self.zeit < DAUER {
            return None;
        }
        let mittel = self.bilder.iter().sum::<f32>() / self.bilder.len().max(1) as f32;
        let g = DisplayServer::singleton().window_get_size();
        let hz = Some(DisplayServer::singleton().screen_get_refresh_rate()).filter(|h| h.is_finite() && *h > 0.).map_or(String::new(), |h| format!(", Bildschirm {h:.0} Hz"));
        let zeit = |v: &mut [f32]| (stelle(v, 0.5), stelle(v, 0.95));
        let (gpu, cpu) = (zeit(&mut self.gpu), zeit(&mut self.cpu));
        // Not every driver tells how long the chip took.
        let chip = if gpu.0 > 0. { format!("{} ms, langsam {} ms", komma(gpu.0, 1), komma(gpu.1, 1)) } else { "sagt keine Zeiten".into() };
        self.flug = Some(format!(
            "{:.0} Bilder je Sekunde\n99 von 100 Bildern unter {:.0} ms\nGrafikchip {chip}\nRegeln und Bildvorbereitung {} ms, langsam {} ms\n{} × {} Punkte{hz}\n{}\n{}\nAuenwacht {}",
            1000. / mittel.max(0.01),
            stelle(&mut self.bilder, 0.99),
            komma(cpu.0, 1),
            komma(cpu.1, 1),
            g.x,
            g.y,
            rs.get_video_adapter_name(),
            rechner(),
            env!("CARGO_PKG_VERSION"),
        ));
        // A chip that waits for the screen slows its clock down, and then every number is too high.
        DisplayServer::singleton().window_set_vsync_mode(display_server::VSyncMode::DISABLED);
        // What a lower step leaves out could not be taken away.
        self.befehle.extend(["msaa 2", "wert x_ssao 1"]);
        None
    }
    /// The second half: the camera stands still, and one part after the other goes and comes back.
    fn teil(&mut self, ms: f32, gpu: f32, sicht: &Gd<Viewport>) -> Option<String> {
        self.um += ms / 1000.;
        let n = TEILE.len();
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
            let t = &TEILE[i / 2];
            self.befehle.extend(if i % 2 == 0 { t.1 } else { t.2 });
            return None;
        }
        RenderingServer::singleton().viewport_set_measure_render_time(sicht.get_viewport_rid(), false);
        let mitte: Vec<f32> = self.werte.iter_mut().map(|w| stelle(w, 0.5)).collect();
        let mut t = self.flug.take()?;
        t += &format!("\n\nIm Stehen auf höchster Stufe {} ms{}", komma(mitte[0], 2), if self.stufen.is_empty() { "" } else { ", davon:" });
        for (name, w) in &mut self.stufen {
            t += &format!("\n{name} {}", komma(stelle(w, 0.5), 2));
        }
        t += "\n\nOhne das wäre es anders um:";
        for (i, (name, ..)) in TEILE.iter().enumerate() {
            // Against the mean of before and after: a chip gets warm.
            let um = mitte[2 * i + 1] - 0.5 * (mitte[2 * i] + mitte[2 * i + 2]);
            t += &format!("\n{name} {}{}", if um < 0. { "−" } else { "+" }, komma(um.abs(), 2));
        }
        t += &format!("\n\nLaden, Sekunden seit dem Start:\n{}\n", crate::profil::marken());
        if let Some(mut f) = FileAccess::open(DATEI, file_access::ModeFlags::WRITE) {
            f.store_string(&t);
        }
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
