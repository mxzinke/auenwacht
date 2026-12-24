//! A flight over a known village that tells how well this machine draws it.
use crate::kamera::Blick;
use godot::classes::*;
use godot::prelude::*;
use std::time::Instant;

pub const DORF: &str = "res://mess/dorf.json";
const DAUER: f32 = 40.;
/// The first seconds build shaders and pull textures in, they do not count.
const ANLAUF: f32 = 4.;
pub struct Messung {
    zeit: f32,
    alt: Instant,
    bilder: Vec<f32>,
    cpu: Vec<f32>,
    gpu: Vec<f32>,
}
fn stelle(v: &mut [f32], teil: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len() as f32 * teil) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0.)
}
impl Messung {
    pub fn neu() -> Self {
        Self { zeit: 0., alt: Instant::now(), bilder: vec![], cpu: vec![], gpu: vec![] }
    }
    /// Where the eye is now: near, over the roofs, from afar, once around.
    pub fn blick(&self) -> Blick {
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
        rs.viewport_set_measure_render_time(rid, true);
        if self.zeit > ANLAUF {
            self.bilder.push(ms);
            self.cpu.push(cpu_ms);
            self.gpu.push(rs.viewport_get_measured_render_time_gpu(rid) as f32);
        }
        if self.zeit < DAUER {
            return None;
        }
        rs.viewport_set_measure_render_time(rid, false);
        let mittel = self.bilder.iter().sum::<f32>() / self.bilder.len().max(1) as f32;
        let g = DisplayServer::singleton().window_get_size();
        let hz = Some(DisplayServer::singleton().screen_get_refresh_rate()).filter(|h| h.is_finite() && *h > 0.).map_or(String::new(), |h| format!(", Bildschirm {h:.0} Hz"));
        Some(format!(
            "{:.0} Bilder je Sekunde\n99 von 100 Bildern unter {:.0} ms\nGrafikchip {:.1} ms, langsam {:.1} ms\nRegeln und Bildvorbereitung {:.1} ms, langsam {:.1} ms\n{} × {} Punkte{}\n{}, {}\nAuenwacht {}",
            1000. / mittel.max(0.01),
            stelle(&mut self.bilder, 0.99),
            stelle(&mut self.gpu, 0.5),
            stelle(&mut self.gpu, 0.95),
            stelle(&mut self.cpu, 0.5),
            stelle(&mut self.cpu, 0.95),
            g.x,
            g.y,
            hz,
            rs.get_video_adapter_name(),
            Os::singleton().get_name(),
            env!("CARGO_PKG_VERSION"),
        ))
    }
}
