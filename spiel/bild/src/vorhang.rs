//! What one looks at while a village is being built: behind the title a picture of the town that is about to stand there,
//! before any other village its map, which draws itself by lantern light while our cart rolls in.
use crate::formen::lade;
use godot::classes::control::{LayoutPreset, MouseFilter};
use crate::auftritt::Morgen;
use godot::classes::texture_rect::ExpandMode;
use godot::classes::*;
use godot::prelude::*;

pub const TITELBILD: &str = "res://bilder/titel.webp";
/// Seconds until the curtain is gone. Over the title people come out of the picture, that may take its time.
const HEBEN: f32 = 0.7;
const HEBEN_TITEL: f32 = 1.8;
/// So many pictures of the finished valley come to nothing behind it, and it waits no longer than this for what is still missing.
const VORLAUF: u32 = 4;
const GEDULD: f32 = 2.5;

pub struct Vorhang {
    schicht: Gd<CanvasLayer>,
    flaeche: Gd<Control>,
    stoff: Gd<ShaderMaterial>,
    karre: Option<Gd<TextureRect>>,
    morgen: Option<Morgen>,
    pub titel: bool,
    uhr: f32,
    /// How far the drawing has come. It never stands still and never jumps.
    weit: f32,
    da: f32,
    karte: bool,
    /// Seconds and pictures since the village behind it is finished, and since it lifts.
    wartet: (f32, u32),
    hebt: Option<f32>,
}
fn stoff(name: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    if let Some(s) = lade::<Shader>(&format!("res://shader/{name}.gdshader")) {
        m.set_shader(&s);
    }
    m
}
impl Vorhang {
    fn neu(titel: bool, lage: i32, mut flaeche: Gd<Control>, stoff: Gd<ShaderMaterial>) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(lage);
        flaeche.set_material(&stoff);
        schicht.add_child(&flaeche);
        flaeche.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        Self { schicht, flaeche, stoff, karre: None, morgen: None, titel, uhr: 0., weit: 0., da: 0., karte: false, wartet: (0., 0), hebt: None }
    }
    /// Beneath the sheets, so that the menu can already be used.
    pub fn titel() -> Self {
        let mut b = TextureRect::new_alloc();
        if let Some(t) = lade::<Texture2D>(TITELBILD) {
            b.set_texture(&t);
        }
        b.set_expand_mode(ExpandMode::IGNORE_SIZE);
        b.set_mouse_filter(MouseFilter::IGNORE);
        let mut f = b.upcast();
        let (morgen, stoff) = Morgen::neu(&mut f).map_or_else(|| (None, stoff("titelbild")), |(m, s)| (Some(m), s));
        let mut s = Self::neu(true, 0, f, stoff);
        s.morgen = morgen;
        s.stelle();
        s
    }
    /// Over everything, and no click gets through.
    pub fn karte() -> Self {
        let mut f = ColorRect::new_alloc();
        f.set_mouse_filter(MouseFilter::STOP);
        let mut s = Self::neu(false, 60, f.upcast(), stoff("vorhang"));
        let mut k = TextureRect::new_alloc();
        if let Some(t) = crate::tafel::bild("knopf", "karre") {
            k.set_texture(&t);
        }
        k.set_expand_mode(ExpandMode::IGNORE_SIZE);
        k.set_mouse_filter(MouseFilter::IGNORE);
        s.flaeche.add_child(&k);
        s.karre = Some(k);
        s.stelle();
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
    /// Closed: nobody sees the village behind it yet, and its clock stands still.
    pub fn zu(&self) -> bool {
        self.hebt.is_none()
    }
    pub fn weiter(&mut self, anteil: f32, dt: f32) {
        let dt = dt.min(0.1);
        self.uhr += dt;
        if self.karte {
            self.da = (self.da + dt * 4.).min(1.);
            let ziel = anteil.clamp(0., 1.);
            // Slows down towards what is really done, but even when nothing is it creeps on a little.
            let v = ((ziel - self.weit) * 4.).clamp(if self.wartet.1 > 0 { 2. } else if self.weit < 0.93 { 0.035 } else { 0. }, 2.);
            self.weit = (self.weit + v * dt).min(1.);
        }
        self.stelle();
    }
    fn stelle(&mut self) {
        if let Some(m) = &mut self.morgen {
            return m.stelle(self.flaeche.get_size());
        }
        self.stoff.set_shader_parameter("uhr", &self.uhr.to_variant());
        let Some(k) = &mut self.karre else { return };
        let g = self.flaeche.get_size();
        let seite = g.y * 0.80;
        let mitte = g * 0.5;
        let s = &mut self.stoff;
        s.set_shader_parameter("mass", &g.to_variant());
        s.set_shader_parameter("seite", &seite.to_variant());
        s.set_shader_parameter("mitte", &mitte.to_variant());
        s.set_shader_parameter("da", &self.da.to_variant());
        s.set_shader_parameter("weit", &self.weit.to_variant());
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
        k.set_rotation((self.uhr * 5.5).sin() * 0.05);
    }
    /// The village behind it is finished: still a few pictures, then it lifts. True as long as there is something of it.
    pub fn hebe(&mut self, ruht: bool, dt: f32) -> bool {
        self.weiter(1., dt);
        self.wartet = (self.wartet.0 + dt, self.wartet.1 + 1);
        if self.hebt.is_none() && self.wartet.1 >= VORLAUF && (ruht && (self.titel || self.weit > 0.97) || self.wartet.0 > GEDULD) {
            self.hebt = Some(0.);
        }
        if let Some(h) = &mut self.hebt {
            *h += dt.min(0.05);
            let lang = if self.titel { HEBEN_TITEL } else { HEBEN };
            let a = 1. - (*h / lang).min(1.);
            let a = a * a * (3. - 2. * a);
            self.flaeche.set_modulate(Color::from_rgba(1., 1., 1., a));
            self.flaeche.set_mouse_filter(MouseFilter::IGNORE);
            return *h < lang;
        }
        true
    }
}
impl Drop for Vorhang {
    fn drop(&mut self) {
        if self.schicht.is_instance_valid() {
            self.schicht.queue_free();
        }
    }
}
