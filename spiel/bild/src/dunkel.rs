//! One stroke from the studio mark to the watchman's lantern. The town itself hangs just below, in Vorhang.
//! Geometry and beats belong together with werkzeug/studio, titelstudio.gdshader and klangwerk/auftritt.py.
use crate::auftritt::{malerei, stoff};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::*;
use godot::prelude::*;

const HEBEN: f32 = 0.75;
const RUHIG: u32 = 8;
const STUDIO: f32 = 6.85;
/// Seconds without a single new translation, and still something does not come to rest. Then the morning comes all the same.
const NACHZUEGLER: f32 = 40.;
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
pub struct Dunkel {
    schicht: Gd<CanvasLayer>,
    flaeche: Gd<ColorRect>,
    studio: Gd<ShaderMaterial>,
    name: Gd<Label>,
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
    steht: f32,
    hebt: Option<f32>,
}
impl Dunkel {
    pub fn neu(kalt: bool, starts: usize) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(95);
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_mouse_filter(MouseFilter::STOP);
        let mut studio = stoff("titelstudio");
        studio.set_shader_parameter("wald", &malerei("titelwald").to_variant());
        studio.set_shader_parameter("rausch", &malerei("rauschen").to_variant());
        flaeche.set_material(&studio);
        schicht.add_child(&flaeche);
        flaeche.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut name = crate::tafel::zettel("U N C L U T T E R");
        name.add_theme_font_override("font", &crate::tafel::schrift("Alegreya", 560.));
        name.add_theme_font_size_override("font_size", 32);
        name.add_theme_color_override("font_color", Color::WHITE);
        name.set_visible(false);
        flaeche.add_child(&name);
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
            name,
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
            steht: 0.,
            hebt: None,
        }
    }
    pub fn schicht(&self) -> Gd<Node> {
        self.schicht.clone().upcast()
    }
    pub fn intro(&self) -> bool {
        !self.eilig && self.uhr < if self.bogen { STUDIO + 4. } else { STUDIO }
    }
    /// The town can take its place while the mark rests on the green.
    pub fn stadt(&self) -> bool {
        self.eilig || self.uhr >= 4.05
    }
    /// Leave the workers to the pictures and the reader of the town while the camera rises.
    pub fn steigt(&self) -> bool {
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
            if self.uhr < 4.95 && self.klang.is_playing() && !Os::singleton().has_feature("movie") {
                self.uhr = self.uhr.max(self.klang.get_playback_position() + AudioServer::singleton().get_time_since_last_mix() as f32);
            }
        }
        if self.eilig {
            self.uhr = self.uhr.max(STUDIO);
            self.klang.stop();
        }
        if !bereit {
            self.uhr = self.uhr.min(5.10);
        }
        let t = self.uhr;
        let k = g.y / 900.;
        let schrift = weich(3.74, 4.18, t) * weich(5.66, 5.13, t);
        self.name.set_visible(schrift > 0.);
        if schrift > 0. {
            self.name.set_modulate(Color::from_rgba(1., 1., 1., schrift));
            self.name.set_scale(Vector2::splat(k));
            self.name.set_size(Vector2::new(g.x / k, 60.));
            self.name.set_position(Vector2::new(0., g.y * 0.5 + 74. * k));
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
        if t < 5.5 {
            return;
        }
        if !self.musik.is_playing() {
            self.musik.play();
        }
        self.musik.set_volume_db(crate::ton::db(weich(5.5, 7.6, t)));
        let nr = (seit / 7.) as usize;
        let satz = if self.kalt && nr == 0 {
            "Nur beim ersten Start dieser Fassung dauert es etwas länger."
        } else if nr - self.kalt as usize >= STIMMEN.len() {
            ""
        } else {
            STIMMEN[(self.erste + (nr - self.kalt as usize) * 7) % STIMMEN.len()]
        };
        self.zeilen[1].set_text(satz);
        let da = weich(6.28, STUDIO, t);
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
    /// Whether everything around has come to rest, `rest` being all that is not a translation.
    pub fn ruhig(&mut self, stand: u64, rest: bool, dt: f32) -> bool {
        self.stand = if stand == self.stand.0 { (stand, self.stand.1 + 1) } else { (stand, 0) };
        // One long picture may be a machine at work. It counts as half a second at most.
        self.steht = if self.stand.1 == 0 { 0. } else { self.steht + dt.min(0.5) };
        self.stand.1 >= RUHIG && rest || self.steht > NACHZUEGLER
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
    fn in_einer_nacht_spricht_jeder_nur_einmal() {
        let n = STIMMEN.len();
        assert_eq!((0..n).map(|i| STIMMEN[(i * 7) % n]).collect::<std::collections::BTreeSet<_>>().len(), n);
    }
}
