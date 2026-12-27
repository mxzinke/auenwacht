//! What the player has set, on the disk and on the running picture.
use crate::merkblatt::Merkblatt;
use crate::*;
use std::sync::Mutex;
use std::time::Instant;

static BLATT: Mutex<Option<Merkblatt>> = Mutex::new(None);
fn einstellungsdatei() -> std::path::PathBuf {
    ProjectSettings::singleton().globalize_path("user://einstellungen.cfg").to_string().into()
}
/// Read once, for every picture asks for some of it.
fn blatt<R>(tu: impl FnOnce(&mut Merkblatt) -> R) -> R {
    let mut b = BLATT.lock().unwrap_or_else(|e| e.into_inner());
    tu(b.get_or_insert_with(|| Merkblatt::lies(&std::fs::read_to_string(einstellungsdatei()).unwrap_or_default())))
}
/// A switch about the picture. All of them are on until somebody turns them off.
pub(crate) fn will(was: &str) -> bool {
    einstellung("bild", was).unwrap_or(1.) > 0.5
}
/// Whether every point is painted and its edges are smoothed as finely as it goes, no matter what that costs.
pub(crate) fn volle_kanten() -> bool {
    einstellung("bild", "volle_kanten").is_some_and(|w| w > 0.5)
}
/// Whether the chip puts the picture together from several smaller ones.
pub(crate) fn zeitlich() -> bool {
    landschaft::vorab::zeitlich_moeglich() && !volle_kanten()
}
/// Two fingers zoom like a wheel instead of moving the map.
pub(crate) fn wischt_nah() -> bool {
    einstellung("bild", "wischt_nah").unwrap_or(0.) > 0.5
}
pub(crate) fn einstellung(teil: &str, name: &str) -> Option<f32> {
    blatt(|b| b.wert(teil, name))
}
pub(crate) fn merke(teil: &str, name: &str, wert: f32) {
    blatt(|b| b.setze(teil, name, wert, Instant::now()));
}
/// Writes down what has changed, once nobody pulls at it any more. A played trace leaves the player's own settings alone.
pub(crate) fn einstellungen_sichern(eilt: bool) {
    if let Some(text) = blatt(|b| b.faellig(Instant::now(), eilt))
        && !nachgespielt(std::env::args())
        && let Err(e) = ablage::schreibe(&einstellungsdatei(), text.as_bytes())
    {
        godot_warn!("Einstellungen: {e}");
    }
}
/// Whether the full screen has to be asked for again, at most every two seconds. None: long enough after the start, from here the player decides.
fn nochmal(uhr: f32, mal: u32, voll: bool, vorn: bool) -> Option<bool> {
    (uhr <= 14.).then_some(!voll && vorn && uhr > 2. * (mal + 1) as f32)
}
impl Spiel {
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
    pub(crate) fn feinheit(&self) {
        if let (Some(f), Some(mut v)) = (self.base().get_window(), self.base().get_viewport()) {
            v.set_mesh_lod_threshold(if self.grafik >= 2 { 1. } else { f.get_content_scale_factor().clamp(1., 2.) });
        }
    }
    /// How richly the picture is painted. No step takes points away, only `zeitlich` does, and that is for the player to say.
    pub(crate) fn malweise(&mut self) {
        use godot::classes::rendering_server::ShadowQuality as Q;
        let g = self.grafik.min(2);
        let mut r = RenderingServer::singleton();
        r.directional_shadow_atlas_set_size([2048, 3072, 4096][g], true);
        r.directional_soft_shadow_filter_set_quality([Q::HARD, Q::SOFT_VERY_LOW, Q::SOFT_LOW][g]);
        self.feinheit();
        let Some(mut v) = self.base().get_viewport() else { return };
        let fein = match (volle_kanten(), zeitlich()) {
            (true, _) => 2,
            (_, true) => 0,
            // Twice is hard to tell from four times, and an old chip gets six to eight percent of its time back.
            _ => g.min(1),
        };
        landschaft::vorab::zeitlich(&mut v, zeitlich());
        landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][fein], false);
        // From here Godot takes what it prepares ahead of time.
        ProjectSettings::singleton().set_setting("rendering/anti_aliasing/quality/msaa_3d", &(fein as i64).to_variant());
        v.set_screen_space_aa(if fein == 0 && !zeitlich() { ScreenSpaceAa::FXAA } else { ScreenSpaceAa::DISABLED });
        landschaft::fugen::schalte(g == 2);
    }
    /// Everything back in its place, wherever it was broken off.
    /// 0 the full screen, 1 the largest window, 2 four fifths of the screen, 3 three fifths.
    pub(crate) fn stelle_fenster(&mut self, i: usize) {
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
    /// A Mac takes the full screen back if something else stood in front of the game at that moment, and leaves a small window behind.
    /// So it is asked for again as soon as the game is in front. Later it is the player who leaves it.
    pub(crate) fn halte_vollbild(&mut self, dt: f32) {
        let Some((uhr, mal)) = self.vollbild else { return };
        let uhr = uhr + dt;
        let vorn = self.base().get_window().is_some_and(|f| f.has_focus());
        self.vollbild = match nochmal(uhr, mal, self.fenster() == 0, vorn) {
            None => None,
            Some(false) => Some((uhr, mal)),
            Some(true) => {
                self.stelle_fenster(0);
                Some((uhr, (uhr / 2.) as u32))
            }
        };
    }
    pub(crate) fn fenster(&self) -> usize {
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
}
#[test]
fn ein_verlorenes_vollbild_kommt_wieder_wenn_das_spiel_vorn_ist() {
    let (mut uhr, mut mal, mut rufe) = (0., 0, vec![]);
    // Lost at the start, something else is in front for five seconds, and the second call is lost as well.
    while let Some(ruf) = nochmal(uhr, mal, rufe.len() > 1, uhr > 5.) {
        if ruf {
            mal = (uhr / 2.) as u32;
            rufe.push(uhr as i32);
        }
        uhr += 0.1;
    }
    assert_eq!(rufe, [5, 6]);
    assert_eq!(nochmal(3., 0, true, true), Some(false), "das volle Bild bleibt in Ruhe");
}
