//! What the player has set, on the disk and on the running picture.
use crate::merkblatt::Merkblatt;
use crate::*;
use godot::classes::input::MouseMode;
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
/// Whether two thirds are painted and the chip enlarges them.
fn vergroessert() -> bool {
    landschaft::vorab::raeumlich_moeglich() && !volle_kanten()
}
/// Without a cable half the pictures are enough, and the battery lasts nearly twice as long.
/// When the game saves power: 0 never, 1 while the cable is out, 2 always. Never, until somebody wants it: without `zwischenbilder` it shows only half as much movement.
pub(crate) fn strom_sparen() -> usize {
    einstellung("bild", "akku").map_or(0, |w| w.clamp(0., 2.) as usize)
}
/// Whether it does so right now.
pub(crate) fn spart() -> bool {
    match strom_sparen() {
        0 => false,
        1 => crate::akku::zehrt(),
        _ => true,
    }
}
/// Whether the chip works out every other picture. That belongs to saving power and will have no switch of its own.
/// For now only with ZWISCHEN=1: it needs to know how everything moves, and for that Godot translates each shader a second time (SHADER_GROUP_ADVANCED).
/// Those are not among the baked ones, so on a Mac the title stood still for a minute with every core busy.
pub(crate) fn zwischenbilder() -> bool {
    landschaft::vorab::zwischenbilder_moeglich() && std::env::var_os("ZWISCHEN").is_some()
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
/// Watches over the full screen that was asked for at the start.
#[derive(Clone, Copy, Default)]
pub(crate) struct Vollbild {
    /// Seconds since the game stands there finished. On a new Mac it takes minutes until then, and the screen can be lost at the end of them.
    uhr: f32,
    seit: f32,
    mal: u32,
}
impl Vollbild {
    /// Whether it has to be asked for again, at most every two seconds and not forever. None: from here the player decides.
    fn nochmal(&mut self, dt: f32, laedt: bool, voll: bool, vorn: bool) -> Option<bool> {
        self.seit += dt;
        self.uhr += if laedt { 0. } else { dt };
        if self.uhr > 14. || self.mal > 6 {
            return None;
        }
        let ruf = !voll && vorn && self.seit > 2.;
        if ruf {
            (self.seit, self.mal) = (0., self.mal + 1);
        }
        Some(ruf)
    }
}
/// Whether the system agrees that the game fills the screen. `rufen`: if not, tell it again.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn voll_auf_dem_schirm(rufen: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        let fenster = DisplayServer::singleton().window_get_native_handle(godot::classes::display_server::HandleType::WINDOW_HANDLE);
        return crate::mac::wirklich_voll(fenster, rufen).unwrap_or(true);
    }
    #[cfg(not(target_os = "macos"))]
    true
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
    /// Godot counts the points of the screen. Where fewer are painted, a tile between two of them would flicker as the eye moves, so there it counts those.
    pub(crate) fn feinheit(&self) {
        if let (Some(f), Some(mut v)) = (self.base().get_window(), self.base().get_viewport()) {
            let gemalt = v.get_scaling_3d_scale().max(0.3);
            v.set_mesh_lod_threshold(if self.grafik >= 2 { 1. } else { f.get_content_scale_factor().clamp(1., 2.) } / gemalt);
        }
    }
    /// How richly the picture is painted. No step takes points away, only `vergroessert` does, and that is for the player to say.
    pub(crate) fn malweise(&mut self) {
        use godot::classes::rendering_server::ShadowQuality as Q;
        let g = self.grafik.min(2);
        let mut r = RenderingServer::singleton();
        let karte = [2048, 3072, 4096][g];
        r.directional_shadow_atlas_set_size(karte, true);
        landschaft::licht::KARTE.store(karte, std::sync::atomic::Ordering::Relaxed);
        r.directional_soft_shadow_filter_set_quality([Q::HARD, Q::SOFT_VERY_LOW, Q::SOFT_LOW][g]);
        let Some(mut v) = self.base().get_viewport() else { return };
        let fein = match (volle_kanten(), vergroessert()) {
            (true, _) => 2,
            // Half the points need their edges smoothed all the more.
            (_, true) => 1,
            // Twice is hard to tell from four times, and an old chip gets six to eight percent of its time back.
            _ => g.min(1),
        };
        if vergroessert() {
            landschaft::vorab::raeumlich(&mut v, landschaft::vorab::TEIL);
        } else {
            landschaft::vorab::zeitlich(&mut v, false);
        }
        self.feinheit();
        landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][fein], false);
        // From here Godot takes what it prepares ahead of time.
        ProjectSettings::singleton().set_setting("rendering/anti_aliasing/quality/msaa_3d", &(fein as i64).to_variant());
        v.set_screen_space_aa(if fein == 0 { ScreenSpaceAa::FXAA } else { ScreenSpaceAa::DISABLED });
        landschaft::fugen::schalte(g == 2);
    }
    /// Everything back in its place, wherever it was broken off.
    /// 0 the full screen, 1 the largest window, 2 four fifths of the screen, 3 three fifths.
    pub(crate) fn stelle_fenster(&mut self, i: usize) {
        let Some(mut f) = self.base().get_window() else { return };
        // A Mac tells at once, from inside the call, that the mouse has left the window. Meanwhile this game has to be free to hear it.
        let _frei = self.base_mut();
        // In a plain full screen a Mac pushes its own bar over ours as soon as the mouse touches the upper edge, and there the map is moved.
        // A held mouse holds the window as well, so it is let go before the window changes.
        Input::singleton().set_mouse_mode(MouseMode::VISIBLE);
        let ganz = if cfg!(target_os = "macos") { Mode::EXCLUSIVE_FULLSCREEN } else { Mode::FULLSCREEN };
        f.set_mode([ganz, Mode::MAXIMIZED][i.min(1)]);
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
        let Some(mut wache) = self.vollbild else { return };
        let vorn = self.base().get_window().is_some_and(|f| f.has_focus());
        let gemeldet = self.fenster() == 0;
        let ruf = wache.nochmal(dt, self.dunkel.is_some() || self.hinter_vorhang(), gemeldet && voll_auf_dem_schirm(false), vorn);
        self.vollbild = ruf.map(|_| wache);
        if ruf == Some(true) {
            godot_print!("Vollbild noch einmal verlangt");
            if gemeldet {
                // Godot thinks it is there already and would do nothing.
                let _frei = self.base_mut();
                voll_auf_dem_schirm(true);
            } else {
                self.stelle_fenster(0);
            }
        }
    }
    /// In the full screen the edges move the map, so the mouse stays inside the picture, but only as long as no other
    /// program is in front. A Mac has a strip of its own above the window, beside the camera, and a bar that would come down: that one is
    /// sent away, and who pushes into the strip still pushes the map.
    pub(crate) fn halte_maus(&mut self) {
        let vorn = self.base().get_window().filter(|f| self.fenster() == 0 && f.has_focus());
        self.maus_fest(vorn.is_some());
        #[cfg(target_os = "macos")]
        if vorn.is_some() && self.bildzahl.is_multiple_of(20) && crate::mac::leiste_fort() {
            godot_print!("Menüleiste ausgeblendet");
        }
        if !self.maus_fort {
            return;
        }
        let am_rand = vorn.and_then(|f| {
            let ds = DisplayServer::singleton();
            let schirm = ds.screen_get_position_ex().screen(f.get_current_screen()).done();
            am_rand(ds.mouse_get_position() - f.get_position(), f.get_size(), f.get_position().y - schirm.y).map(|teil| teil * (f.get_visible_rect().size - Vector2::ONE))
        });
        self.maus = am_rand.unwrap_or(Vector2::new(-1., -1.));
    }
    /// Held inside the window, or free.
    fn maus_fest(&mut self, fest: bool) {
        let mut eingabe = Input::singleton();
        let will = if fest { MouseMode::CONFINED } else { MouseMode::VISIBLE };
        if eingabe.get_mouse_mode() != will {
            let _frei = self.base_mut();
            eingabe.set_mouse_mode(will);
        }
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
/// Where on the edge of the picture a mouse stands that is just outside of it, both ways from 0 to 1. `streifen` is the height of the strip above.
fn am_rand(m: Vector2i, g: Vector2i, streifen: i32) -> Option<Vector2> {
    let nah = (-4..=g.x + 4).contains(&m.x) && (-streifen.max(0) - 4..=g.y + 4).contains(&m.y);
    let teil = |m: i32, g: i32| (m as f32 / (g - 1).max(1) as f32).clamp(0., 1.);
    nah.then(|| Vector2::new(teil(m.x, g.x), teil(m.y, g.y)))
}
#[test]
fn an_jedem_rand_schiebt_die_maus_weiter_aber_nicht_vom_zweiten_bildschirm_aus() {
    let g = Vector2i::new(1001, 501);
    let rand = |x, y| am_rand(Vector2i::new(x, y), g, 30).map(|v| (v.x, v.y));
    assert_eq!(rand(500, -30), Some((0.5, 0.)));
    assert_eq!(rand(1001, 250), Some((1., 0.5)));
    assert_eq!(rand(-1, 502), Some((0., 1.)));
    assert_eq!((rand(1400, 250), rand(500, -80)), (None, None));
}
#[test]
fn ein_verlorenes_vollbild_kommt_wieder_wenn_das_spiel_vorn_ist() {
    let spiel = |laden: f32| {
        let (mut wache, mut t, mut rufe) = (Vollbild::default(), 0., vec![]);
        // Lost, something else is in front for five seconds, and the second call is lost as well.
        while let Some(ruf) = wache.nochmal(0.1, t < laden, rufe.len() > 1, t > laden + 5.) {
            if ruf {
                rufe.push((t - laden) as i32);
            }
            t += 0.1;
        }
        rufe
    };
    assert_eq!(spiel(0.), [5, 7]);
    assert_eq!(spiel(180.), [5, 7], "auch nach drei Minuten Laden");
    let mut wache = Vollbild::default();
    assert_eq!(wache.nochmal(3., false, true, true), Some(false), "das volle Bild bleibt in Ruhe");
    assert!((0..200).filter(|_| wache.nochmal(1., true, false, true) == Some(true)).count() < 8, "wer es nicht will, hat irgendwann Ruhe");
}
