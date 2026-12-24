//! The same measurement as in the Bevy probe, with the same numbers.
use crate::{Blick, MOTIVE};
use godot::classes::display_server::VSyncMode;
use godot::classes::performance::Monitor;
use godot::classes::{DisplayServer, Os, Performance, RenderingServer};
use godot::prelude::*;
use std::time::Instant;

pub struct Abschnitt {
    pub name: String,
    pub blick: Blick,
    pub stunde: f32,
    pub tempo: f32,
    sekunden: f32,
    takt: bool,
    pub ohne: &'static str,
}
pub struct Lauf {
    abschnitte: Vec<Abschnitt>,
    nummer: usize,
    seit: Option<Instant>,
    zuletzt: Option<Instant>,
    bilder: Vec<[f32; 4]>,
    ergebnis: Vec<serde_json::Value>,
    art: &'static str,
    ziel: Option<String>,
}
pub enum Folge {
    Weiter { neu: bool, seit: f32 },
    Fertig(String),
}
impl Lauf {
    fn neu(art: &'static str, ziel: Option<String>, abschnitte: Vec<Abschnitt>) -> Self {
        Self { abschnitte, nummer: 0, seit: None, zuletzt: None, bilder: vec![], ergebnis: vec![], art, ziel }
    }
    pub fn kurz(ziel: Option<String>) -> Self {
        let mut a: Vec<Abschnitt> = MOTIVE
            .iter()
            .map(|m| Abschnitt { name: m.0.into(), blick: m.1, stunde: m.2, tempo: 0., sekunden: 8., takt: false, ohne: "" })
            .collect();
        for m in [1, 2, 6] {
            let m = &MOTIVE[m];
            a.push(Abschnitt { name: format!("{} im Takt", m.0), blick: m.1, stunde: m.2, tempo: 0., sekunden: 12., takt: true, ohne: "" });
        }
        // What the dearest parts cost, seen in the same view.
        for (ohne, name) in [("schatten", "dorf ohne Schatten"), ("msaa", "dorf ohne Glättung")] {
            let m = &MOTIVE[1];
            a.push(Abschnitt { name: name.into(), blick: m.1, stunde: m.2, tempo: 0., sekunden: 8., takt: false, ohne });
        }
        let args = crate::args();
        if let Some(nur) = args.iter().position(|x| x == "--nur").and_then(|i| args.get(i + 1)) {
            a.retain(|a| nur.split(',').any(|n| n == a.name));
        }
        Self::neu("kurz", ziel, a)
    }
    pub fn lang() -> Self {
        let a = (0..20).map(|i| {
            let m = &MOTIVE[[1, 2, 0, 4, 5][i % 5]];
            Abschnitt { name: format!("Minute {}", i + 1), blick: m.1, stunde: ((8 + 6 * i) % 24) as f32, tempo: 0.1, sekunden: 60., takt: i % 5 != 4, ohne: "" }
        });
        Self::neu("lang", None, a.collect())
    }
    pub fn jetzt(&self) -> &Abschnitt {
        &self.abschnitte[self.nummer.min(self.abschnitte.len() - 1)]
    }
    pub fn fortschritt(&self) -> String {
        format!("{} von {}: {}", self.nummer + 1, self.abschnitte.len(), self.jetzt().name)
    }
    pub fn schritt(&mut self, sicht: Rid, zahlen: [usize; 3]) -> Folge {
        let jetzt = Instant::now();
        let dt = self.zuletzt.replace(jetzt).map_or(0., |z| jetzt.duration_since(z).as_secs_f32() * 1000.);
        let mut ds = DisplayServer::singleton();
        let Some(seit) = self.seit else {
            ds.window_set_vsync_mode(if self.jetzt().takt { VSyncMode::ENABLED } else { VSyncMode::DISABLED });
            self.seit = Some(jetzt);
            return Folge::Weiter { neu: true, seit: 0. };
        };
        let vorlauf = if self.nummer == 0 { 6. } else { 1.5 };
        let t = seit.elapsed().as_secs_f32();
        if t > vorlauf {
            let rs = RenderingServer::singleton();
            self.bilder.push([
                dt,
                Performance::singleton().get_monitor(Monitor::TIME_PROCESS) as f32 * 1000.,
                rs.viewport_get_measured_render_time_cpu(sicht) as f32 + rs.get_frame_setup_time_cpu() as f32,
                rs.viewport_get_measured_render_time_gpu(sicht) as f32,
            ]);
        }
        if t < vorlauf + self.jetzt().sekunden {
            return Folge::Weiter { neu: false, seit: t };
        }
        let mut bilder = std::mem::take(&mut self.bilder);
        // The first picture still carries the change of the settings.
        if bilder.len() > 3 {
            bilder.remove(0);
        }
        let teil = |k: usize| {
            let mut v: Vec<f32> = bilder.iter().map(|b| b[k]).collect();
            v.sort_by(f32::total_cmp);
            move |q: f32| (v[((v.len() - 1) as f32 * q) as usize] as f64 * 100.).round() / 100.
        };
        let (bild, haupt, malen, chip) = (teil(0), teil(1), teil(2), teil(3));
        let summe: f32 = bilder.iter().map(|b| b[0]).sum();
        let a = self.jetzt();
        let wert = serde_json::json!({
            "name": a.name, "stunde": a.stunde, "takt": a.takt, "bilder": bilder.len(),
            "fps": (bilder.len() as f64 / summe as f64 * 10000.).round() / 10.,
            "bild_ms": { "p50": bild(0.5), "p95": bild(0.95), "p99": bild(0.99), "max": bild(1.) },
            "regeln_ms": haupt(0.5), "malen_ms": malen(0.5), "chip_ms": chip(0.5),
            "aufrufe": RenderingServer::singleton().get_rendering_info(godot::classes::rendering_server::RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME),
            "dreiecke": RenderingServer::singleton().get_rendering_info(godot::classes::rendering_server::RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME),
        });
        godot_print!("{wert}");
        self.ergebnis.push(wert);
        self.nummer += 1;
        self.seit = None;
        if self.nummer < self.abschnitte.len() {
            return Folge::Weiter { neu: false, seit: 0. };
        }
        ds.window_set_vsync_mode(VSyncMode::ENABLED);
        let g = ds.window_get_size();
        let ganz = serde_json::json!({
            "maschine": "Godot 4.8", "art": self.art,
            "chip": RenderingServer::singleton().get_video_adapter_name().to_string(),
            "treiber": RenderingServer::singleton().get_current_rendering_driver_name().to_string(),
            "system": Os::singleton().get_name().to_string(), "kerne": Os::singleton().get_processor_count(),
            "groesse": [g.x as f32, g.y as f32, ds.screen_get_scale()],
            "haeuser": zahlen[0], "baeume": zahlen[1], "leute": zahlen[2], "abschnitte": self.ergebnis,
        });
        let ziel = self.ziel.clone().unwrap_or_else(|| {
            format!("{}/Auenwacht-Messung-Godot-{}.json", std::env::var("HOME").unwrap_or(".".into()), self.art)
        });
        let _ = std::fs::write(&ziel, serde_json::to_string_pretty(&ganz).unwrap());
        let mut t = String::from("Fertig. Bilder je Sekunde:\n");
        for a in &self.ergebnis {
            t += &format!("{}  {}   (99 von 100 unter {} ms)\n", a["name"].as_str().unwrap(), a["fps"], a["bild_ms"]["p99"]);
        }
        Folge::Fertig(t + &format!("Bericht: {ziel}"))
    }
}
