//! A camera that walks along with somebody and lays what it sees out on sheets, and a ruler for feet and hands.
use crate::leute::Leute;
use godot::classes::image::{Format, Interpolation};
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::Haltung;
use regeln::{Ort, Welt};
use std::collections::HashMap;

const SPALTEN: i32 = 6;
const ZEILEN: i32 = 5;
const FELD: Vector2i = Vector2i::new(320, 300);

/// Every picture is drawn, not only those that are kept: else sparks, dust and blood hang in the air, for the chip moves them only
/// when it draws.
pub static IMMER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether the valley is drawn. With the loop alone switched off Godot draws on as long as a picture or mesh waits for the chip, and
/// without a graphics chip that takes twenty seconds each time.
pub fn zeichnen(an: bool) {
    let an = an || IMMER.load(std::sync::atomic::Ordering::Relaxed);
    use godot::classes::rendering_server::ViewportUpdateMode as Wann;
    let mut rs = RenderingServer::singleton();
    rs.set_render_loop_enabled(an);
    if let Some(w) = godot::classes::Engine::singleton().get_main_loop().and_then(|m| m.try_cast::<SceneTree>().ok()).and_then(|b| b.get_root()) {
        rs.viewport_set_update_mode(w.get_viewport_rid(), if an { Wann::WHEN_VISIBLE } else { Wann::DISABLED });
    }
}
/// Feet and hands of one figure in one picture.
pub struct Glieder {
    pub zehen: [Vector3; 2],
    /// Seen from the body.
    pub haende: [Vector3; 2],
    pub ort: Vector3,
    pub clip: String,
    /// Close enough for an eye to follow the feet.
    pub nah: bool,
}
#[derive(Default)]
struct Mess {
    alt: Option<Glieder>,
    /// Where the toes came down, and for how many pictures they have been there.
    steht: [Option<(Vector3, u32)>; 2],
    /// Turn and speed when the foot came down, and how much they strayed since.
    gang: [(f32, f32, f32); 2],
    /// Heights and places of the toe while it is down.
    tritt: [Vec<(Vector3, Vector3)>; 2],
    tief: [f32; 2],
    clip_seit: f32,
}
#[derive(Default)]
pub struct Beobachter {
    pub id: u32,
    pub noch: f32,
    /// The camera keeps to its side.
    pub bleibt: bool,
    /// The camera stands still until one of the things is carried off, and nobody's feet are measured.
    pub steht: bool,
    /// A whole workplace from one spot, in larger fields.
    pub werkstatt: bool,
    /// The camera goes with the nearest of this kind instead.
    pub tier: String,
    alle: f32,
    rest: f32,
    zeit: f32,
    aus: String,
    bogen: Option<Gd<Image>>,
    n: i32,
    blatt: i32,
    gezeichnet: bool,
    mess: HashMap<u32, Mess>,
    rutscht: Vec<(f32, String)>,
    /// The worst steps: who, where, and what the body did meanwhile.
    schlimm: Vec<(f32, String)>,
    /// Straight ahead: how far the foot went with the body, and how far the body.
    mit: HashMap<String, [f32; 2]>,
    ruckt: Vec<String>,
    /// The wheels of the barrows, as seen and as the rules have them: where they were, sideways and ahead in metres, and the worst speed sideways.
    raeder: HashMap<u32, [Ort; 2]>,
    rad: [[f32; 3]; 2],
    haltung: String,
}
impl Beobachter {
    pub fn neu(id: u32, noch: f32, alle: f32, aus: String) -> Self {
        Self { id, noch, alle: alle.max(0.05), aus, ..Default::default() }
    }
    /// Before anything moves: the figures stand as they were drawn.
    pub fn messen(&mut self, welt: &Welt, leute: &Leute, dt: f32) {
        if self.steht {
            return;
        }
        for m in welt.leute.iter().filter(|m| m.fuhre == regeln::leute::Fuhre::Karre) {
            let (Some(p), Some(b)) = (leute.ort(m.id), leute.blick(m.id)) else { continue };
            let rad = [([p.x, p.z], b), (m.ort, m.blick)].map(|(o, b)| [o[0] + 1.91 * b.sin(), o[1] + 1.91 * b.cos()]);
            let Some(alt) = self.raeder.insert(m.id, rad) else { continue };
            for (k, b) in [b, m.blick].into_iter().enumerate() {
                let d = [rad[k][0] - alt[k][0], rad[k][1] - alt[k][1]];
                let (quer, vor) = ((d[0] * b.cos() - d[1] * b.sin()).abs(), (d[0] * b.sin() + d[1] * b.cos()).abs());
                let r = &mut self.rad[k];
                *r = [r[0] + quer, r[1] + vor, r[2].max(quer / dt.max(0.001))];
            }
        }
        for m in &welt.leute {
            let e = self.mess.entry(m.id).or_insert(Mess { tief: [0.06; 2], clip_seit: 9., ..Default::default() });
            let Some(g) = leute.glieder(m.id).filter(|_| m.tot().is_none()) else {
                (e.alt, e.steht) = (None, [None; 2]);
                continue;
            };
            let geht = g.nah && (matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && m.tempo > 0.2 || m.gegner.is_some() && m.hoch <= 0.);
            for k in 0..2 {
                let hoch = g.zehen[k].y - g.ort.y;
                if geht {
                    e.tief[k] = hoch.clamp(-0.05, e.tief[k] + 0.01 * dt);
                }
                let am_boden = geht && hoch < e.tief[k] + 0.014;
                e.steht[k] = match (e.steht[k], am_boden) {
                    (None, true) => {
                        e.gang[k] = (m.blick, m.tempo, 0.);
                        e.tritt[k] = vec![(g.zehen[k], g.ort)];
                        Some((g.zehen[k], 1))
                    }
                    (Some((von, n)), true) => {
                        let (b, t, x) = e.gang[k];
                        e.gang[k].2 = x.max((m.blick - b).abs() / 0.04).max((m.tempo / t.max(0.1) - 1.).abs() / 0.04);
                        e.tritt[k].push((g.zehen[k], g.ort));
                        Some((von, n + 1))
                    }
                    (Some(_), false) if e.tritt[k].len() > 6 && geht => {
                        // Setting down and rolling off are no slipping: a thirtieth of a second at either end.
                        let v = &e.tritt[k][2..e.tritt[k].len() - 2];
                        let ((von, da), (alt, leib)) = (v[0], v[v.len() - 1]);
                        let wie = if e.gang[k].2 < 1. { " geradeaus" } else { "" };
                        if e.gang[k].2 < 1. {
                            let (s, c) = m.blick.sin_cos();
                            let vor = |a: Vector3, b: Vector3| (a.x - b.x) * s + (a.z - b.z) * c;
                            let x = self.mit.entry(g.clip.clone()).or_default();
                            *x = [x[0] + vor(alt, von), x[1] + vor(leib, da)];
                        }
                        let weit = (alt.x - von.x).hypot(alt.z - von.z);
                        if weit > 0.05 {
                            let (b, t, _) = e.gang[k];
                            self.schlimm.push((
                                weit,
                                format!(
                                    "{:.0} cm in {:.2} s, {} {} {} {:.1?}, gedreht {:.0}°, Tempo {t:.2} -> {:.2}, Leib {:.2} m",
                                    weit * 100.,
                                    v.len() as f32 * dt,
                                    m.id,
                                    m.name,
                                    g.clip,
                                    m.ort,
                                    (m.blick - b).to_degrees(),
                                    m.tempo,
                                    (leib - da).length()
                                ),
                            ));
                        }
                        self.rutscht.push((weit, format!("{}{wie}", g.clip)));
                        None
                    }
                    _ => None,
                };
            }
            // Far from the camera the picture follows only now and then, that is no jump.
            if let Some(a) = e.alt.as_ref().filter(|a| a.nah && g.nah) {
                let weit = (g.ort - a.ort).length();
                if weit > 4.2 * dt + 0.1 {
                    let d = g.ort - a.ort;
                    self.ruckt.push(format!("Ort {weit:.2} m, davon {:+.2} m hoch, {} {} {:.2?}", d.y, m.name, g.clip, m.ort));
                }
                e.clip_seit = if g.clip == a.clip { e.clip_seit + dt } else { 0. };
                let hand = (0..2).map(|k| (g.haende[k] - a.haende[k]).length()).fold(0., f32::max) / dt;
                if hand > 9. && e.clip_seit < 0.6 {
                    self.ruckt.push(format!("Hand {hand:.0} m/s, {} -> {}, {} {:?}", a.clip, g.clip, m.name, m.ort));
                }
            }
            e.alt = Some(g);
        }
    }
    /// After the picture. True if it is over.
    pub fn knipsen(&mut self, welt: &Welt, sicht: &Gd<Viewport>, dt: f32) -> bool {
        self.zeit += dt;
        self.rest -= dt;
        self.noch -= dt;
        let Some(m) = welt.wer(self.id).filter(|_| self.noch > 0.) else {
            zeichnen(true);
            self.ablegen();
            self.bericht();
            return true;
        };
        let jetzt = format!("{:?} {:?} {:?}", m.haltung, m.traegt(), m.plan().front());
        if self.haltung != jetzt {
            godot_print!("SPUR seh {:5.1} s, Bogen {} Feld {}: {jetzt}", self.zeit, self.blatt, self.n + 1);
            self.haltung = jetzt;
        }
        // Only the picture that is kept gets drawn: the one after this step, taken before the next.
        if !self.gezeichnet {
            self.gezeichnet = self.rest <= dt;
            zeichnen(self.gezeichnet);
            return false;
        }
        self.gezeichnet = false;
        zeichnen(false);
        self.rest += self.alle;
        let Some(mut b) = sicht.get_texture().and_then(|t| t.get_image()) else { return false };
        b.convert(Format::RGB8);
        // As high as five metres at a distance of eight.
        let (w, h) = (b.get_width(), b.get_height());
        let hoch = if self.werkstatt { h * 9 / 10 } else { h * 7 / 12 };
        let (feld, spalten, zeilen) = self.raster();
        let breit = hoch * feld.x / feld.y;
        let Some(mut b) = b.get_region(Rect2i::new(Vector2i::new((w - breit) / 2, (h - hoch) / 2 - h / 40), Vector2i::new(breit, hoch))) else { return false };
        b.resize_ex(feld.x, feld.y).interpolation(Interpolation::LANCZOS).done();
        let bogen = self.bogen.get_or_insert_with(|| Image::create_empty(spalten * (feld.x + 2), zeilen * (feld.y + 2), false, Format::RGB8).unwrap());
        let platz = Vector2i::new(self.n % spalten * (feld.x + 2), self.n / spalten * (feld.y + 2));
        bogen.blit_rect(&b, Rect2i::new(Vector2i::ZERO, feld), platz);
        self.n += 1;
        if self.n == spalten * zeilen {
            self.ablegen();
        }
        false
    }
    /// Size of a field, columns, rows.
    fn raster(&self) -> (Vector2i, i32, i32) {
        if self.werkstatt { (Vector2i::new(480, 400), 4, 3) } else { (FELD, SPALTEN, ZEILEN) }
    }
    fn ablegen(&mut self) {
        let (feld, spalten, _) = self.raster();
        if let Some(b) = self.bogen.take() {
            let hoch = (self.n + spalten - 1) / spalten * (feld.y + 2);
            if let Some(b) = b.get_region(Rect2i::new(Vector2i::ZERO, Vector2i::new(b.get_width(), hoch))) {
                b.save_png(&format!("{}-{}.png", self.aus, self.blatt));
            }
        }
        (self.n, self.blatt) = (0, self.blatt + 1);
    }
    pub fn bericht(&mut self) {
        let mut je: HashMap<&str, Vec<f32>> = HashMap::new();
        for (w, c) in &self.rutscht {
            je.entry(c).or_default().push(*w * 100.);
        }
        let mut je: Vec<_> = je.into_iter().collect();
        je.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
        for (c, mut v) in je {
            v.sort_by(f32::total_cmp);
            godot_print!("SPUR rutscht {c}: {} Tritte, Mitte {:.1} cm, 95 von 100 unter {:.1} cm", v.len(), v[v.len() / 2], v[v.len() * 95 / 100]);
        }
        let mut alle: Vec<f32> = self.rutscht.iter().map(|r| r.0 * 100.).collect();
        alle.sort_by(f32::total_cmp);
        if !alle.is_empty() {
            godot_print!("SPUR alle Tritte: {}, 95 von 100 unter {:.1} cm, über 5 cm {}", alle.len(), alle[alle.len() * 95 / 100], alle.iter().filter(|w| **w > 5.).count());
        }
        self.schlimm.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, z) in self.schlimm.iter().take(12) {
            godot_print!("SPUR   {z}");
        }
        for (c, [fuss, leib]) in &self.mit {
            godot_print!("SPUR mit dem Leib {c}: Fuß {fuss:.2} m auf {leib:.2} m, {:+.1} %", fuss / leib * 100.);
        }
        for (wer, [quer, vor, schnell]) in ["im Bild", "nach den Regeln"].iter().zip(self.rad).filter(|r| r.1[1] > 0.) {
            godot_print!("SPUR Karrenrad {wer}: {quer:.1} m quer auf {vor:.1} m, höchstens {schnell:.1} m/s quer");
        }
        godot_print!("SPUR ruckt {} Mal", self.ruckt.len());
        for r in self.ruckt.iter().take(40) {
            godot_print!("SPUR   {r}");
        }
    }
}
/// How much stands between a camera that looks from there and this spot.
pub fn stoert(welt: &Welt, dach: impl Fn(Ort) -> f32, o: Ort, dreh: f32, weit: f32, neig: f32) -> f32 {
    let mut wert = 0.;
    for k in 1..=(weit * 2.) as i32 {
        let l = k as f32 * 0.5;
        let p = [o[0] + dreh.sin() * neig.cos() * l, o[1] + dreh.cos() * neig.cos() * l];
        let hoch = 1. + neig.sin() * l;
        let eigen = welt.bauten.iter().any(|h| h.drin(p, 0.4) && h.drin(o, 0.));
        let mauer = welt.bauten.iter().any(|h| h.art.reihe() && h.drin(p, 0.5) && hoch < 3.2);
        if mauer || dach(p) > welt.land.y(o) + hoch - 0.5 {
            wert += if eigen && !mauer { 20. } else { 50. };
        }
        // Under an awning one looks from the front or the back.
        wert += welt.staende.iter().filter(|x| x.da && hoch < 3.4 && regeln::abstand(x.platz, p) < 1.7 && (l > 1.8 || regeln::abstand(x.platz, o) > 1.7)).count() as f32 * 12.;
        wert += welt.land.baeume.iter().filter(|x| x.gefaellt.is_none() && regeln::abstand(x.ort, p) < if hoch > 1.8 { 2.6 } else { 0.8 }).count() as f32 * 8.;
    }
    wert
}
/// The turn of the camera with the clearest sight, as close to the wanted one as can be.
pub fn freie_seite(welt: &Welt, dach: impl Fn(Ort) -> f32, o: Ort, dreh: f32, weit: f32, neig: f32) -> f32 {
    let wege = (0..=18).flat_map(|k| [k as f32 * 0.17, k as f32 * -0.17]);
    dreh + wege.map(|w| (stoert(welt, &dach, o, dreh + w, weit, neig) + w.abs() * 2., w)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(0., |w| w.1)
}
