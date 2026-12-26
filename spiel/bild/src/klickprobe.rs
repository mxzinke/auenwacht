//! In which picture an answer can be seen, and what the main thread does before it. Order in a trace: mess NAME, it measures the order after it.
//! Everything that moves by itself changes the picture too, so the world should stand still: tempo 0.
use godot::classes::*;
use godot::prelude::*;

/// Pictures before the first event and after the last.
const VORHER: usize = 4;
const NACHHER: usize = 7;
struct Bild {
    /// What arrived before this picture was made.
    kam: Vec<&'static str>,
    /// Main thread from the first of it to the end of the picture, in ms of work.
    faden: f64,
    /// How the picture before it looked, in grey and half as large.
    davor: Vec<u8>,
}
pub struct Klickprobe {
    name: String,
    bilder: Vec<Bild>,
    kam: Vec<&'static str>,
    um: f64,
    zuletzt: usize,
}
impl Klickprobe {
    pub fn neu(name: String) -> Self {
        // A game that waits for orders does not draw by itself.
        RenderingServer::singleton().set_render_loop_enabled(true);
        Self { name, bilder: vec![], kam: vec![], um: 0., zuletzt: usize::MAX }
    }
    pub fn kommt(&mut self, e: &Gd<InputEvent>) {
        if self.kam.is_empty() {
            self.um = landschaft::profil::faden();
        }
        let taste = |b: Gd<InputEventMouseButton>| if b.is_pressed() { "drückt" } else { "lässt los" };
        let bewegt = |m: Gd<InputEventMouseMotion>| if m.get_button_mask().ord() == 0 { "zeigt" } else { "zieht" };
        self.kam.push(match e.clone().try_cast::<InputEventMouseButton>().map(taste) {
            Ok(t) => t,
            Err(e) => e.try_cast::<InputEventMouseMotion>().map_or("wischt", bewegt),
        });
    }
    /// The last thing in every picture. True as long as the trace has to wait.
    pub fn bild(&mut self, sicht: &Gd<Viewport>, leer: bool) -> bool {
        let faden = landschaft::profil::faden() - self.um;
        let Some(mut b) = sicht.get_texture().and_then(|t| t.get_image()) else { return false };
        b.convert(image::Format::L8);
        let (w, h) = (b.get_width() / 2, b.get_height() / 2);
        b.resize_ex(w, h).interpolation(image::Interpolation::BILINEAR).done();
        // BILDER=FOLDER keeps them, to see what it is that comes later.
        let ordner = std::env::var("BILDER").unwrap_or_default();
        if !ordner.is_empty() {
            b.save_jpg(&format!("{ordner}/{} {:02}.jpg", self.name, self.bilder.len()));
        }
        let kam = std::mem::take(&mut self.kam);
        if !kam.is_empty() {
            self.zuletzt = self.bilder.len();
        }
        self.bilder.push(Bild { kam, faden, davor: b.get_data().to_vec() });
        self.bilder.len() < VORHER || leer && self.zuletzt != usize::MAX && self.bilder.len() <= self.zuletzt + NACHHER
    }
    pub fn fertig(&self) -> bool {
        self.zuletzt != usize::MAX && self.bilder.len() > self.zuletzt + NACHHER
    }
    /// For each picture what came and how many thousandths of the picture then looked different from the one before.
    pub fn zeile(&self) -> String {
        let anders = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(a, b)| a.abs_diff(**b) > 7).count() as f32 * 1000. / a.len().max(1) as f32;
        let teile = self.bilder.windows(2).map(|w| {
            let kam = if w[0].kam.is_empty() { String::new() } else { format!("{} [{:.1} ms] ", w[0].kam.join("+"), w[0].faden) };
            format!("{kam}{:.1}", anders(&w[0].davor, &w[1].davor))
        });
        format!("SPUR MESS {} | {}", self.name, teile.collect::<Vec<_>>().join(" | "))
    }
}
/// Every word and every button that can be seen, by its size in points of the window. Order: masse [WORDS_BELOW [BUTTONS_BELOW]].
pub fn masse(wurzel: &Gd<Control>, k: f32, wort: f32, taste: f32) -> String {
    let sicht = wurzel.get_viewport_rect();
    let (mut worte, mut tasten, mut raus) = (std::collections::BTreeMap::<i32, Vec<String>>::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let mut kleinste = f32::MAX;
    for n in wurzel.find_children_ex("*").type_("Control").owned(false).done().iter_shared() {
        let c = n.cast::<Control>();
        if !c.is_visible_in_tree() || c.get_modulate().a < 0.05 {
            continue;
        }
        let r = c.get_global_rect();
        let mal = c.get_global_transform().scale().x * k;
        let text = if let Ok(l) = c.clone().try_cast::<Label>() {
            l.get_text()
        } else if let Ok(b) = c.clone().try_cast::<Button>() {
            b.get_text()
        } else {
            GString::new()
        };
        let da = r.intersects(sicht);
        let kurz: String = text.to_string().chars().take(26).collect();
        if da && !text.is_empty() {
            let pt = c.get_theme_font_size("font_size") as f32 * mal;
            kleinste = kleinste.min(pt);
            if pt < wort {
                worte.entry((pt * 10.).round() as i32).or_default().push(kurz.clone());
            }
        }
        if da && c.clone().try_cast::<BaseButton>().is_ok() && c.get_mouse_filter() != control::MouseFilter::IGNORE {
            let g = r.size * k;
            let was = if kurz.is_empty() { crate::zettel::lies(&c).lines().next().unwrap_or("").chars().take(30).collect() } else { kurz };
            if g.x.min(g.y) < taste {
                tasten.insert(format!("{:.0}×{:.0} {was}", g.x, g.y));
            }
            if !sicht.grow(1.).encloses(r) {
                raus.insert(format!("{was} {:.0},{:.0}", r.position.x, r.position.y));
            }
        }
    }
    let worte: Vec<_> = worte.iter().map(|(p, w)| format!("{:.1}: {}", *p as f32 / 10., w.join(" / "))).collect();
    format!("kleinste {kleinste:.1} pt\n  Schrift {worte:?}\n  Knöpfe {tasten:?}\n  ragt hinaus {raus:?}")
}
