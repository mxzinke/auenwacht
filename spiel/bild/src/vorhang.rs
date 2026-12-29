//! What one looks at while a village is being built: behind the title a picture of the town that is about to stand there,
//! before any other village its map, which draws itself by lantern light while our cart rolls in. A village from the shelf lies in its book, see buch.rs.
//! At the end the eye falls through the map and the clouds into the valley.
use crate::auftritt::Morgen;
use crate::buch::Buch;
use crate::formen::{hole, lade};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::texture_rect::ExpandMode;
use godot::classes::*;
use godot::prelude::*;

/// Seconds until the curtain is gone. Over the title people come out of the picture, that may take its time.
const HEBEN: f32 = 1.35;
const HEBEN_TITEL: f32 = 1.8;
/// So many pictures of the finished valley come to nothing behind it. It opens only when all of it stands: nothing may turn up while somebody looks.
/// If something should never be finished, nobody is locked in for longer than this.
const VORLAUF: u32 = 4;
const GEDULD: f32 = 20.;
/// The map is drawn to its end and the cart arrives, however fast the machine: seconds for the map, and for the book, which is seen more often.
const SCHAUZEIT: [f32; 2] = [3.6, 2.6];
/// Half of the wheel in the picture of the cart, as part of the picture.
const RAD: f32 = 0.23;
/// The town behind the title and the hours of its morning. Large as they are, each takes a core a tenth of a second and more.
const GEMAELDE: [&str; 8] = ["titel", "titel_waechter", "titel_nacht", "titel_licht", "titel_karte", "rauschen", "titel_blau", "titel_gold"];
/// Has them read on the other cores. Whoever orders has to fetch, see `Vorhang::male`.
pub fn bestelle() {
    GEMAELDE.iter().for_each(|n| crate::formen::bestelle_still(&format!("res://bilder/{n}.webp")));
}

pub struct Vorhang {
    schicht: Gd<CanvasLayer>,
    flaeche: Gd<Control>,
    stoff: Gd<ShaderMaterial>,
    /// The table, the bare sheet and its numbers, painted once: reckoning them in every picture took a weak chip as long as half a village.
    vorlage: Option<Vorlage>,
    /// While everything falls nobody looks them up any more, but the leaf in the lid still shows them.
    alt: Option<Vorlage>,
    karre: Option<Gd<TextureRect>>,
    morgen: Option<Morgen>,
    buch: Option<Buch>,
    /// The quill and the cart, and what else is heard over them.
    klang: Option<[Gd<AudioStreamPlayer>; 2]>,
    /// How light it is in the valley below.
    pub tag: f32,
    pub titel: bool,
    uhr: f32,
    /// How far the drawing has come. It never stands still and never jumps.
    weit: f32,
    da: f32,
    karte: bool,
    /// Seconds and pictures since the village behind it is finished, and since it lifts.
    wartet: (f32, u32),
    zuletzt: u64,
    hebt: Option<f32>,
    /// Seconds it is shown at the least. A click says that somebody has seen enough, but not the one that has brought it here.
    schauzeit: f32,
    losgelassen: bool,
}
fn stoff(name: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    if let Some(s) = lade::<Shader>(&format!("res://shader/{name}.gdshader")) {
        m.set_shader(&s);
    }
    m
}
/// For a window of this size.
struct Vorlage {
    mass: Vector2i,
    fenster: [Gd<SubViewport>; 2],
}
impl Vorlage {
    fn neu(schicht: &mut Gd<CanvasLayer>, stoff: &mut Gd<ShaderMaterial>, mass: Vector2i) -> Self {
        let fenster = [(1, "tisch"), (2, "zahlen")].map(|(nr, wohin)| {
            let mut f = SubViewport::new_alloc();
            f.set_size(mass);
            f.set_disable_3d(true);
            // Plain numbers, not rounded to the steps of a screen.
            f.set_use_hdr_2d(true);
            f.set_update_mode(UpdateMode::ONCE);
            let mut b = ColorRect::new_alloc();
            let mut s = ShaderMaterial::new_gd();
            s.set_shader(&stoff.get_shader().expect("the curtain has its shader"));
            for n in ["mass", "seite", "mitte", "buch", "holz", "feder", "taler"] {
                s.set_shader_parameter(n, &stoff.get_shader_parameter(n));
            }
            s.set_shader_parameter("vorlage", &nr.to_variant());
            b.set_material(&s);
            b.set_size(mass.to_vector2());
            f.add_child(&b);
            schicht.add_child(&f);
            stoff.set_shader_parameter(wohin, &f.get_texture().to_variant());
            f
        });
        stoff.set_shader_parameter("vorlage", &3.to_variant());
        Self { mass, fenster }
    }
}
impl Drop for Vorlage {
    fn drop(&mut self) {
        self.fenster.iter_mut().filter(|f| f.is_instance_valid()).for_each(|f| f.queue_free());
    }
}
impl Vorhang {
    fn neu(titel: bool, lage: i32, mut flaeche: Gd<Control>, stoff: Gd<ShaderMaterial>) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(lage);
        flaeche.set_material(&stoff);
        schicht.add_child(&flaeche);
        flaeche.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        Self {
            schicht,
            flaeche,
            stoff,
            vorlage: None,
            alt: None,
            karre: None,
            morgen: None,
            buch: None,
            klang: None,
            tag: 1.,
            titel,
            uhr: 0.,
            weit: 0.,
            da: 0.,
            karte: false,
            wartet: (0., 0),
            zuletzt: 0,
            hebt: None,
            // Whoever measures how long loading takes does not want to wait for a picture.
            schauzeit: if titel || std::env::var_os("AUENWACHT_LADEZEIT").is_some() { 0. } else { SCHAUZEIT[0] },
            losgelassen: false,
        }
    }
    /// Beneath the sheets, so that the menu can already be used.
    ///
    /// `verdeckt`: it is dark in front of it, and the pictures are still being read. `male` puts them up.
    pub fn titel(verdeckt: bool) -> Self {
        let mut b = TextureRect::new_alloc();
        b.set_expand_mode(ExpandMode::IGNORE_SIZE);
        b.set_mouse_filter(MouseFilter::IGNORE);
        let mut s = Self::neu(true, 0, b.upcast(), stoff("titelbild"));
        if !verdeckt {
            s.male();
        }
        s
    }
    /// Reading a painting must never hold up the flight over the pond.
    pub fn bereit(&mut self) -> bool {
        if self.morgen.is_none() {
            if GEMAELDE.iter().any(|n| ResourceLoader::singleton().call("load_threaded_get_status", &[format!("res://bilder/{n}.webp").to_variant()]).to::<i64>() == 1) {
                return false;
            }
            self.male();
        }
        if self.schicht.get_layer() != 94 {
            self.schicht.set_layer(94);
            self.schau(true);
        }
        true
    }
    pub fn nacht(&mut self, seit: f32, anteil: f32) -> Vector2 {
        self.morgen.as_mut().map_or(Vector2::ZERO, |m| m.nacht(seit, anteil))
    }
    pub fn morgen(&mut self) {
        self.schicht.set_layer(0);
        if let Some(m) = &mut self.morgen {
            m.morgen();
        }
    }
    pub fn male(&mut self) {
        if !self.titel || self.morgen.is_some() {
            return;
        }
        let gelesen: Vec<_> = GEMAELDE.iter().filter_map(|n| hole::<Texture2D>(&format!("res://bilder/{n}.webp"))).collect();
        if let (Ok(mut b), Some(t)) = (self.flaeche.clone().try_cast::<TextureRect>(), gelesen.first()) {
            b.set_texture(t);
        }
        if let Some((m, s)) = Morgen::neu(&mut self.flaeche) {
            self.flaeche.set_material(&s);
            (self.morgen, self.stoff) = (Some(m), s);
        }
        self.stelle();
    }
    /// Over everything, and no click gets through.
    pub fn karte(buch: bool) -> Self {
        let mut f = ColorRect::new_alloc();
        f.set_mouse_filter(MouseFilter::STOP);
        let mut s = Self::neu(false, 60, f.upcast(), stoff("vorhang"));
        for (name, pfad) in [("holz", "stoffe/brett.png"), ("taler", "tafel/ware/taler.png"), ("feder", "bilder/feder.webp")] {
            s.stoff.set_shader_parameter(name, &lade::<Texture2D>(&format!("res://{pfad}")).to_variant());
        }
        let mut k = TextureRect::new_alloc();
        if let Some(t) = crate::tafel::bild("knopf", "karre") {
            k.set_texture(&t);
        }
        k.set_expand_mode(ExpandMode::IGNORE_SIZE);
        k.set_mouse_filter(MouseFilter::IGNORE);
        k.set_material(&stoff("karre"));
        s.flaeche.add_child(&k);
        s.karre = Some(k);
        let klang = [("karte", 0.7), ("buchauf", 1.)].map(|(n, laut)| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus("Klang");
            k.set_volume_db(crate::ton::db(laut));
            if let Some(mut t) = lade::<AudioStreamMp3>(&format!("res://klang/{n}.mp3")) {
                // The quill writes for as long as it takes.
                t.set_loop(n == "karte");
                k.set_stream(&t);
            }
            k.set_autoplay((n == "buchauf") == buch);
            s.schicht.add_child(&k);
            k
        });
        s.klang = Some(klang);
        if buch {
            s.stoff.set_shader_parameter("buch", &1f32.to_variant());
            s.schauzeit = s.schauzeit.min(SCHAUZEIT[1]);
            s.buch = Some(Buch::neu(&mut s.flaeche));
        }
        s
    }
    /// The valley on the sheet, as soon as it is known.
    pub fn zeichne(&mut self, karte: &Gd<Texture2D>) {
        if !self.karte {
            self.karte = true;
            self.stoff.set_shader_parameter("karte", &karte.to_variant());
        }
    }
    /// Has to hang in the tree for anybody to see it.
    pub fn schicht(&self) -> Gd<Node> {
        self.schicht.clone().upcast()
    }
    /// Behind the dark there is no need to paint it.
    pub fn schau(&mut self, da: bool) {
        self.schicht.set_visible(da);
    }
    /// Closed: nobody sees the village behind it yet, and its clock stands still.
    pub fn zu(&self) -> bool {
        self.hebt.is_none()
    }
    pub fn weiter(&mut self, anteil: f32, dt: f32) {
        let dt = dt.min(0.1);
        self.uhr += dt;
        let drueckt = Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::LEFT);
        if drueckt && self.losgelassen {
            self.schauzeit = 0.;
        }
        self.losgelassen |= !drueckt;
        // The cart sets off only once the lid has landed.
        if self.buch.is_some() && self.hebt.is_none() && self.uhr >= 1.4 && self.uhr - dt < 1.4 {
            if let Some([k, _]) = &mut self.klang {
                k.play();
            }
        }
        if self.karte {
            self.da = (self.da + dt * 4.).min(1.);
        }
        // Without a map the cart rolls all the same. Standing still it would look as if the game had died.
        if self.karte || anteil > 0. {
            let ziel = anteil.clamp(0., 1.);
            // Slows down towards what is really done, but even when nothing is it creeps on a little.
            let v = ((ziel - self.weit) * 4.).clamp(
                if self.wartet.1 > 0 {
                    2.
                } else if self.weit < 0.93 {
                    0.035
                } else {
                    0.
                },
                2.,
            );
            // A fast machine draws no faster than one can follow.
            let hoechstens = zug(self.uhr, self.schauzeit);
            self.weit = (self.weit + v * dt).min(hoechstens.max(self.weit));
        }
        self.stelle();
    }
    pub fn stelle(&mut self) {
        // Outside the window nothing has a size.
        if !self.flaeche.is_inside_tree() {
            return;
        }
        if let Some(m) = &mut self.morgen {
            return m.stelle(self.flaeche.get_size().coord_max(self.flaeche.get_viewport_rect().size));
        }
        self.stoff.set_shader_parameter("uhr", &self.uhr.to_variant());
        let Some(k) = &mut self.karre else { return };
        let g = self.flaeche.get_size().coord_max(self.flaeche.get_viewport_rect().size);
        let seite = g.y * 0.80;
        let mitte = g * 0.5;
        let s = &mut self.stoff;
        s.set_shader_parameter("mass", &g.to_variant());
        s.set_shader_parameter("seite", &seite.to_variant());
        s.set_shader_parameter("mitte", &mitte.to_variant());
        s.set_shader_parameter("da", &self.da.to_variant());
        s.set_shader_parameter("weit", &self.weit.to_variant());
        if let Some(mass) =
            self.flaeche.get_window().map(|f| f.get_size()).filter(|m| self.hebt.is_none() && m.x > 0 && m.y > 0 && self.vorlage.as_ref().is_none_or(|v| v.mass != *m))
        {
            let v = Vorlage::neu(&mut self.schicht, s, mass);
            if let (Some(b), Some(t)) = (&mut self.buch, v.fenster[0].get_texture()) {
                b.bemale(&t.upcast(), mitte / g * mass.to_vector2(), seite / g.y * mass.y as f32);
            }
            self.vorlage = Some(v);
        }
        // The same way as in the shader.
        let (a, b, c) = (Vector2::new(0.05, 0.86), Vector2::new(0.52, 0.98), Vector2::new(0.5, 0.5));
        let weg = |t: f32| a.lerp(b, t).lerp(b.lerp(c, t), t);
        let t = self.weit * 0.96;
        let gross = seite * 0.135;
        let holpern = (self.uhr * 11.).sin().abs() * if self.weit < 0.99 { 1. } else { 0. };
        let p = mitte + (weg(t) - Vector2::splat(0.5)) * seite;
        k.set_size(Vector2::splat(gross));
        k.set_pivot_offset(Vector2::new(gross * 0.38, gross * 0.8));
        k.set_position(p - Vector2::new(gross * 0.38, gross * (0.80 + 0.045 * holpern)));
        // Uphill it leans back, and the wheel has turned as far as the track is long.
        let (davor, danach) = (weg(t - 0.03), weg(t + 0.03));
        let steigt = (danach.y - davor.y).atan2((danach.x - davor.x).max(0.02)).clamp(-0.55, 0.3);
        k.set_rotation(steigt + (self.uhr * 5.5).sin() * 0.05);
        let strecke: f32 = (1..=24).map(|i| weg(t * i as f32 / 24.).distance_to(weg(t * (i - 1) as f32 / 24.))).sum();
        if let Some(mut m) = k.get_material().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            m.set_shader_parameter("rollt", &(strecke * seite / (gross * RAD)).to_variant());
        }
        if let Some(b) = &mut self.buch {
            b.stelle(self.uhr, mitte, seite);
        }
    }
    /// Down through the paper: 0 still lies the map there, 1 the valley is seen.
    fn stuerze(&mut self, u: f32) {
        self.stoff.set_shader_parameter("sturz", &u.to_variant());
        if let Some(v) = self.vorlage.take() {
            self.alt = Some(v);
            self.stoff.set_shader_parameter("vorlage", &0.to_variant());
            ["tisch", "zahlen"].iter().for_each(|n| self.stoff.set_shader_parameter(*n, &Variant::nil()));
        }
        self.stoff.set_shader_parameter("tag", &self.tag.to_variant());
        // Cart, lid and splinters fall towards the eye with the table they lie on.
        let g = self.flaeche.get_size();
        let nah = 1. + 1.5 * u + 7. * u * u * u;
        let da = (1. - u * 2.6).clamp(0., 1.);
        for k in self.flaeche.get_children().iter_shared() {
            if let Ok(mut k) = k.clone().try_cast::<Node2D>() {
                k.set_position(g * 0.5);
                k.set_scale(Vector2::splat(nah * g.y * 0.80 * 1.045 / 760.));
                k.set_modulate(Color::from_rgba(1., 1., 1., da));
            } else if let Ok(mut k) = k.try_cast::<Control>() {
                let p = k.get_position() + k.get_pivot_offset();
                let mitte = k.get_pivot_offset();
                k.set_position(g * 0.5 + (p - g * 0.5) * nah - mitte);
                k.set_scale(Vector2::splat(nah));
                k.set_modulate(Color::from_rgba(1., 1., 1., da));
            }
        }
        if let Some([k, _]) = &mut self.klang {
            k.set_volume_db(crate::ton::db(0.7 * (1. - u * 2.).max(0.)));
        }
    }
    /// At once, as far as it had come.
    pub fn auf(&mut self) {
        self.hebt.get_or_insert(0.);
    }
    /// The village behind it is finished: still a few pictures, then it lifts. True as long as there is something of it.
    pub fn hebe(&mut self, ruht: bool, dt: f32) -> bool {
        self.weiter(1., dt);
        let stand = crate::formen::ausgerechnet();
        self.wartet = (self.wartet.0 + dt, if self.zuletzt == stand && ruht { self.wartet.1 + 1 } else { 0 });
        self.zuletzt = stand;
        if self.hebt.is_none() && self.wartet.1 >= VORLAUF && oeffnet(ruht, self.titel || self.uhr >= self.schauzeit && self.weit > 0.97, self.wartet.0) {
            self.hebt = Some(0.);
            if let (Some([_, k]), Some(t)) = (&mut self.klang, lade::<AudioStream>("res://klang/sturz.mp3")) {
                k.set_stream(&t);
                k.set_volume_db(crate::ton::db(0.9));
                k.play();
            }
        }
        if let Some(h) = &mut self.hebt {
            *h += dt.min(0.05);
            let lang = if self.titel { HEBEN_TITEL } else { HEBEN };
            let u = (*h / lang).min(1.);
            let h = *h;
            if !self.titel {
                self.flaeche.set_mouse_filter(MouseFilter::IGNORE);
                self.stuerze(u);
                return h < lang;
            }
            let a = 1. - u;
            let a = a * a * (3. - 2. * a);
            self.flaeche.set_modulate(Color::from_rgba(1., 1., 1., a));
            self.flaeche.set_mouse_filter(MouseFilter::IGNORE);
            return h < lang;
        }
        true
    }
}
/// How far the map may be drawn after so many seconds, a quarter of a second before the end all of it.
fn zug(uhr: f32, schauzeit: f32) -> f32 {
    if schauzeit <= 0. { 1. } else { (uhr / (schauzeit - 0.25)).min(1.) }
}
/// Whether the curtain lifts: all of the village stands and the picture has had its time.
fn oeffnet(ruht: bool, gesehen: bool, wartet: f32) -> bool {
    ruht && gesehen || wartet > GEDULD
}
#[test]
fn der_vorhang_hebt_sich_erst_wenn_alles_steht() {
    assert!(!oeffnet(false, true, 5.), "es wird noch gebaut");
    assert!(!oeffnet(true, false, 0.5), "die Karte ist noch nicht fertig gezeichnet");
    assert!(oeffnet(true, true, 0.5));
    assert!(oeffnet(false, false, GEDULD + 0.1), "niemand bleibt eingesperrt");
    for z in SCHAUZEIT {
        assert!(zug(z * 0.5, z) < 0.6 && zug(z, z) >= 1.);
    }
    assert_eq!(zug(0., 0.), 1., "nach einem Klick");
}
impl Drop for Vorhang {
    fn drop(&mut self) {
        if self.schicht.is_instance_valid() {
            self.schicht.queue_free();
        }
    }
}
