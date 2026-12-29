//! One stroke from the studio mark to the watchman's lantern. The town itself hangs just below, in Vorhang.
//! Geometry and beats belong together with werkzeug/studio, titelstudio.gdshader and klangwerk/auftritt.py.
use crate::auftritt::{malerei, stoff};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::*;
use godot::prelude::*;

const HEBEN: f32 = 0.75;
const RUHIG: u32 = 8;
const STUDIO: f32 = 4.95;
const STIMMEN: [&str; 25] = [
    "Wer hat denn dem Hahn gesagt, dass es schon Zeit ist?",
    "Meinen zweiten Schuh hab ich nun. Wo war gleich der erste?",
    "Mutter, muss ich mich auch hinter den Ohren waschen, wenn ich die Haube aufhab?",
    "Der Bäcker hat mir ein Brot mit zwei Enden versprochen. Beide für mich!",
    "Hörst du den Hund auch? Dann hab ich wohl doch nicht geträumt.",
    "Wir haben jetzt ein Schloss an der Speisekammer. Die Maus kommt noch rein.",
    "Wenn du schon am Herd stehst, rühr doch einmal für mich um.",
    "Ich hab den Kohl so fein geschnitten, dass ihn die Kinder nicht mehr finden.",
    "Wollt Ihr ein Stück Käse? Dann haltet mir mal die Laterne.",
    "Geht nur leise über die Diele, sonst will der Kleine wieder mit.",
    "Hat einer von euch mein Hemd vom Zaun genommen?",
    "Großmutter, erzähl noch mal, wie der Fuchs in den Backofen kam.",
    "Ich soll die Gänse zählen. Kann die mal einer anhalten?",
    "Der Hund darf mit ins Bett, wenn er mir die Füße wärmt.",
    "Vater, wie weit muss ich denn ins Dorf, bis ich allein gehen darf?",
    "Die Suppe ist noch heiß. Pustet lieber erst einmal.",
    "Wer von euch hat denn schon wieder den Löffel im Honig stehen lassen?",
    "Komm, wir tauschen. Du bekommst die Kruste und ich die Mitte.",
    "Ich hab dem Esel den Weg dreimal gezeigt. Nun geh ich ihm hinterher.",
    "Mach die Tür nicht ganz zu, sonst kratzt die Katze wieder.",
    "Ich wollt nur eben Salz holen und nun weiß ich, wer im Herbst heiratet.",
    "Auf der Bank ist noch Platz, wenn der Hund ein wenig rückt.",
    "An deinem Ärmel hängt noch ein Stück von meinem Kuchen.",
    "Gib mir mal die Kerze, ich glaub, mir ist eine Masche gefallen.",
    "Den besten Apfel hab ich für dich aufgehoben. Den mit dem roten Backen.",
];

fn weich(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
/// The first strike, two diminishing hops, then the nudge in the middle sends the pieces flying in pairs.
/// Each crossed pair has a high and a low arc. Everything is a function of time, including the rebounds.
fn lage(i: usize, t: f32) -> (Vector2, f32, f32) {
    let platz = [1, 0, 3, 2, 4, 6, 5, 8, 7][i];
    let auf = [0.90, 1.06, 0.83, 1.15, 1.29, 0.98, 1.21, 1.09, 0.88][platz];
    let schief = [-0.28, 1.54, 2.97, -0.62, 0.14, 2.65, -1.27, 0.32, -2.94][platz];
    let sprung = |u: f32| 4. * u * (1. - u).max(0.) * if u > 0. { 1. } else { 0. };
    let fall = (1. - (auf - t).max(0.) / 0.50).clamp(0., 1.);
    let fliegt = (1. - fall * fall) * 570.;
    let hopst = sprung((t - auf) / 0.195) + 0.18 * sprung((t - auf - 0.195) / 0.085);
    let links = if platz < 4 { -1. } else { 1. };
    // The middle U comes in past the circle on the right, and only the return stroke touches it.
    let seitlich = if platz == 4 { 123. * weich(1., 0.804, fall) } else { links * (52. + 13. * platz as f32) * (1. - fall) };
    let von = (platz as f32 - 4.) * 71.;
    let hit = 2.04 + 0.107 * (i as f32 - 4.).abs();
    let u = ((t - 1.61 - (i as f32 - 4.).abs() * 0.038) / (hit - 1.61 - (i as f32 - 4.).abs() * 0.038)).clamp(0., 1.);
    let ordnung = weich(0., 1., u);
    let sitzt = sprung((t - hit) / 0.102) + 0.12 * sprung((t - hit - 0.102) / 0.047);
    let wind = weich(3.32 + i as f32 * 0.048, 4.13 + i as f32 * 0.048, t);
    let bogen = if i == 4 {
        36.
    } else if platz > i {
        154.
    } else {
        50.
    };
    let x = von + seitlich - links * 8. * hopst + ((i as f32 - 4.) * 68. - von) * ordnung + wind * 144.;
    let winkel = schief * (1. - ordnung) + links * (3.9 * (1. - fall) + 0.23 * hopst - 0.045 * sitzt + wind * 0.46);
    let ecke = 8. * (winkel.sin() * 2.).abs().min(1.) * (1. - ordnung);
    let y = 19. - ecke - fliegt - 26. * hopst - bogen * sprung(u) - 5. * sitzt - wind * (55. + (i % 3) as f32 * 36.);
    (Vector2::new(x, y), winkel, wind)
}

pub struct Dunkel {
    schicht: Gd<CanvasLayer>,
    flaeche: Gd<ColorRect>,
    studio: Gd<ShaderMaterial>,
    holz: Vec<(Gd<Sprite2D>, Gd<ShaderMaterial>)>,
    zeilen: [Gd<Label>; 2],
    kalt: bool,
    bogen: bool,
    erste: usize,
    klang: Gd<AudioStreamPlayer>,
    musik: Gd<AudioStreamPlayer>,
    uhr: f32,
    beginn: std::time::Instant,
    anteil: f32,
    pub eilig: bool,
    pub bilder: u32,
    stand: (u64, u32),
    hebt: Option<f32>,
}
impl Dunkel {
    pub fn neu(kalt: bool, starts: usize) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(95);
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_mouse_filter(MouseFilter::STOP);
        let studio = stoff("titelstudio");
        flaeche.set_material(&studio);
        schicht.add_child(&flaeche);
        flaeche.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let holz = malerei("titelholz").map_or_else(Vec::new, |atlas| {
            (0..9)
                .map(|i| {
                    let mut s = Sprite2D::new_alloc();
                    s.set_texture(&atlas);
                    s.set_hframes(3);
                    s.set_vframes(3);
                    s.set_frame(i);
                    s.set_texture_filter(canvas_item::TextureFilter::LINEAR_WITH_MIPMAPS);
                    let m = stoff("titelholz");
                    s.set_material(&m);
                    s.set_visible(false);
                    flaeche.add_child(&s);
                    (s, m)
                })
                .collect()
        });
        let zeilen = [("Auenwacht", 48, 690.), ("", 23, 510.)].map(|(text, hoch, gewicht)| {
            let mut l = crate::tafel::zettel(text);
            l.add_theme_font_override("font", &crate::tafel::schrift("Alegreya", gewicht));
            l.add_theme_font_size_override("font_size", hoch);
            l.add_theme_color_override("font_color", if hoch > 30 { Color::from_rgb(1., 0.845, 0.54) } else { Color::from_rgb(1., 0.92, 0.78) });
            l.add_theme_color_override("font_shadow_color", Color::from_rgba(0., 0., 0., 0.88));
            l.add_theme_constant_override("shadow_offset_y", 2);
            l.set_visible(false);
            flaeche.add_child(&l);
            l
        });
        let mut spieler = |name: &str, bus: &str, schleife: bool| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus(bus);
            if let Some(mut s) = crate::formen::lade::<AudioStreamMp3>(&format!("res://klang/{name}.mp3")) {
                s.set_loop(schleife);
                k.set_stream(&s);
            }
            schicht.add_child(&k);
            k
        };
        let klang = spieler("studio", "Klang", false);
        let musik = spieler("warten", "Musik", true);
        let bogen = cfg!(werkzeug) && Os::singleton().has_feature("movie") && std::env::args().any(|a| a == "--ladebogen");
        Self {
            schicht,
            flaeche,
            studio,
            holz,
            zeilen,
            kalt,
            bogen,
            erste: starts % STIMMEN.len(),
            klang,
            musik,
            uhr: -3.,
            beginn: std::time::Instant::now(),
            anteil: 0.,
            eilig: false,
            bilder: 0,
            stand: (0, 0),
            hebt: None,
        }
    }
    pub fn schicht(&self) -> Gd<Node> {
        self.schicht.clone().upcast()
    }
    pub fn intro(&self) -> bool {
        !self.eilig && self.uhr < if self.bogen { STUDIO + 4. } else { STUDIO }
    }
    /// The expensive painting first appears while the pieces already rest.
    pub fn stadt(&self) -> bool {
        self.eilig || self.uhr >= 2.67
    }
    /// Leave the workers to the pictures and the reader of the town until the last clack.
    pub fn purzelt(&self) -> bool {
        self.kalt && self.uhr >= 0. && !self.stadt()
    }
    /// The first frame holds the splash. Let the recording run the clock when it plays in real time.
    pub fn weiter(&mut self, g: Vector2, anteil: f32, dt: f32, bereit: bool, v: &mut crate::vorhang::Vorhang) {
        if self.uhr < 0. {
            self.uhr += 1.;
            if self.uhr == 0. {
                self.klang.play();
            }
        } else {
            self.uhr += dt;
            if self.uhr < 3.35 && self.klang.is_playing() && !Os::singleton().has_feature("movie") {
                self.uhr = self.uhr.max(self.klang.get_playback_position() + AudioServer::singleton().get_time_since_last_mix() as f32);
            }
        }
        if self.eilig {
            self.uhr = self.uhr.max(STUDIO);
            self.klang.stop();
        }
        if !bereit {
            self.uhr = self.uhr.min(3.35);
        }
        let t = self.uhr;
        let k = g.y / 900.;
        for (i, (s, m)) in self.holz.iter_mut().enumerate() {
            let (p, a, wind) = lage(i, t);
            s.set_visible(wind < 1.);
            if wind < 1. {
                s.set_scale(Vector2::splat(k / 3.));
                s.set_position(g * 0.5 + p * k);
                s.set_rotation(a);
                m.set_shader_parameter("wind", &wind.to_variant());
            }
        }
        let seit = (t - STUDIO).max(0.);
        // Ease towards finished work only, more gently on a machine that has to translate everything.
        // The driver counts a whole batch the moment it is queued. Spread the light of that
        // batch over more frames on a slow first start. Time alone never adds a window.
        let traegheit = if self.kalt && anteil < 0.85 { (self.beginn.elapsed().as_secs_f32() * 0.16).clamp(0.75, 20.) } else { 0.52 };
        let schritt = 1. - (-dt / traegheit).exp();
        self.anteil = if anteil >= 1. { 1. } else { self.anteil + (anteil - self.anteil).max(0.) * schritt };
        // Fixed exposures for the contact sheet made with werkzeug/auftrittfilm.
        if self.bogen {
            self.anteil = [0., 0.25, 0.6, 1.][(seit as usize).min(3)];
        }
        self.studio.set_shader_parameter("zeit", &t.to_variant());
        self.studio.set_shader_parameter("mass", &g.to_variant());
        self.studio.set_shader_parameter("stand", &self.anteil.to_variant());
        if bereit {
            let ziel = v.nacht(t - STUDIO, self.anteil);
            self.studio.set_shader_parameter("ziel", &ziel.to_variant());
        }
        if t < 3.75 {
            return;
        }
        if !self.musik.is_playing() {
            self.musik.play();
        }
        self.musik.set_volume_db(crate::ton::db(weich(3.75, 5.75, t)));
        let nr = (seit / 7.) as usize;
        let satz = if self.kalt && nr == 0 {
            "Nur beim ersten Start dieser Fassung dauert es etwas länger."
        } else if nr - self.kalt as usize >= STIMMEN.len() {
            ""
        } else {
            STIMMEN[(self.erste + (nr - self.kalt as usize) * 7) % STIMMEN.len()]
        };
        self.zeilen[1].set_text(satz);
        let da = weich(4.38, 4.95, t);
        let sek = seit % 7.;
        for (l, (y, a)) in [(310., da), (393., da * weich(6.97, 6.51, sek) * if nr > 0 { weich(0., 0.46, sek) } else { 1. })].into_iter().enumerate() {
            let z = &mut self.zeilen[l];
            z.set_visible(a > 0.);
            z.set_modulate(Color::from_rgba(1., 1., 1., a));
            z.set_scale(Vector2::splat(k));
            z.set_size(Vector2::new(g.x / k, 76.));
            z.set_position(Vector2::new(0., g.y * 0.5 + (y - 38.) * k));
        }
    }
    pub fn ruhig(&mut self, stand: u64) -> bool {
        self.stand = if stand == self.stand.0 { (stand, self.stand.1 + 1) } else { (stand, 0) };
        self.stand.1 >= RUHIG
    }
    pub fn hebe(&mut self) {
        self.hebt.get_or_insert(0.);
    }
    pub fn hebt(&self) -> bool {
        self.hebt.is_some()
    }
    pub fn vergeht(&mut self, dt: f32) -> bool {
        let Some(h) = &mut self.hebt else { return true };
        *h += dt;
        let u = (*h / HEBEN).min(1.);
        self.flaeche.set_modulate(Color::from_rgba(1., 1., 1., 1. - u * u * (3. - 2. * u)));
        self.musik.set_volume_db(crate::ton::db(1. - u));
        u < 1.
    }
}
impl Drop for Dunkel {
    fn drop(&mut self) {
        if self.schicht.is_instance_valid() {
            self.schicht.queue_free();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neun_buchstaben_stehen_still_und_verwehen() {
        for i in 0..9 {
            assert_eq!(lage(i, 2.8), (Vector2::new((i as f32 - 4.) * 68., 19.), 0., 0.));
            assert_eq!(lage(i, 3.3), lage(i, 2.8));
            assert_eq!(lage(i, STUDIO).2, 1.);
        }
    }
    #[test]
    fn in_einer_nacht_spricht_jeder_nur_einmal() {
        let n = STIMMEN.len();
        assert_eq!((0..n).map(|i| STIMMEN[(i * 7) % n]).collect::<std::collections::BTreeSet<_>>().len(), n);
    }
}
