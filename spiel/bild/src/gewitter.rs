//! Thunderstorms: the flash that lights the valley for a moment, the crooked line behind the hills, and the thunder that comes after it.
use crate::formen::lade;
use crate::kamera::Kamera;
use godot::classes::base_material_3d::{BlendMode, CullMode, Flags, ShadingMode, Transparency};
use godot::classes::light_3d::Param;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, AudioStream, AudioStreamPlayer, DirectionalLight3D, MeshInstance3D, StandardMaterial3D, directional_light_3d::SkyMode};
use godot::prelude::*;
use regeln::Welt;

/// Metres that sound goes in a second.
const SCHALL: f32 = 340.;
/// How long one sees anything of it.
const DAUER: f32 = 0.62;
/// Behind this one looks through the end of the picture, so the line stands at most that far away.
const BUEHNE: f32 = 470.;

struct Blitz {
    seit: f32,
    kraft: f32,
    /// When the channel lights up again, seconds after the first time. Never more than three in a second.
    schlaege: [f32; 3],
}
pub struct Gewitter {
    licht: Gd<DirectionalLight3D>,
    linie: Gd<MeshInstance3D>,
    farbe: Gd<StandardMaterial3D>,
    klang: [(f32, Option<Gd<AudioStream>>); 3],
    stimmen: [Gd<AudioStreamPlayer>; 3],
    blitz: Option<Blitz>,
    /// Thunder on its way: seconds left, and from how far.
    donner: Vec<(f32, f32)>,
    naechster: f32,
    los: u32,
    /// Seconds that the next flash stands still at its brightest, to look at it.
    pub haelt: f32,
}
/// How bright the channel is, `seit` seconds after it struck.
fn schein(schlaege: [f32; 3], seit: f32) -> f32 {
    let hell = |ab: f32, kraft: f32, aus: f32| if seit < ab { 0. } else { kraft * ((seit - ab) / 0.012).min(1.) * (-(seit - ab) / aus).exp() };
    hell(schlaege[0], 1., 0.075) + hell(schlaege[1], 0.62, 0.06) + hell(schlaege[2], 0.4, 0.1)
}
impl Gewitter {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut licht = DirectionalLight3D::new_alloc();
        licht.set_shadow(false);
        licht.set_sky_mode(SkyMode::LIGHT_ONLY);
        licht.set_param(Param::SPECULAR, 0.6);
        licht.set_color(Color::from_rgb(0.72, 0.82, 1.));
        licht.set_visible(false);
        eltern.add_child(&licht);
        let mut farbe = StandardMaterial3D::new_gd();
        farbe.set_shading_mode(ShadingMode::UNSHADED);
        farbe.set_transparency(Transparency::ALPHA);
        farbe.set_blend_mode(BlendMode::ADD);
        farbe.set_cull_mode(CullMode::DISABLED);
        farbe.set_flag(Flags::DISABLE_FOG, true);
        farbe.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        let mut linie = MeshInstance3D::new_alloc();
        linie.set_material_override(&farbe);
        linie.set_visible(false);
        eltern.add_child(&linie);
        let stimmen = [0; 3].map(|_| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus("Klang");
            eltern.add_child(&k);
            k
        });
        let klang = [(260., "nah"), (1300., "mittel"), (f32::MAX, "fern")].map(|(bis, n)| (bis, lade::<AudioStream>(&format!("res://klang/donner_{n}.mp3"))));
        let mut g = Self { licht, linie, farbe, klang, stimmen, blitz: None, donner: vec![], naechster: 4., los: 77, haelt: 0. };
        // A line from the start, though nobody sees it: so its way of drawing is translated behind the curtain and not at the first flash.
        let probe = g.zacken(Vector3::ZERO, Vector3::BACK * 300., 300.);
        g.linie.set_mesh(&probe);
        g
    }
    fn zufall(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Says whether a close clap has just been heard: the dogs answer that.
    pub fn zeige(&mut self, welt: &Welt, kamera: &mut Kamera, tempo: f32, dt: f32) -> bool {
        let stark = regeln::wetter::gewitter(welt.zeit);
        if stark > 0.3 && tempo > 0. {
            self.naechster -= dt;
            if self.naechster < 0. {
                self.naechster = (6. + 19. * self.zufall()) / stark;
                // Most of them stay behind the hills, one in five comes close.
                let z = self.zufall();
                let weit = if z < 0.2 { 70. + 700. * z } else { 350. + 3200. * (z - 0.2) };
                self.schlag(kamera, weit);
            }
        }
        if let Some(b) = &mut self.blitz {
            self.haelt -= dt;
            b.seit = if self.haelt > 0. { 0.014 } else { b.seit + dt };
            let s = schein(b.schlaege, b.seit) * b.kraft;
            self.licht.set_param(Param::ENERGY, s * 6.5);
            self.farbe.set_albedo(Color::from_rgb(5. * s, 5.6 * s, 7.5 * s));
            if b.seit > DAUER {
                self.blitz = None;
                self.licht.set_visible(false);
                self.linie.set_visible(false);
            }
        }
        for d in &mut self.donner {
            d.0 -= dt;
        }
        let mut nah = false;
        while let Some(i) = self.donner.iter().position(|d| d.0 <= 0.) {
            let (_, weit) = self.donner.swap_remove(i);
            let Some(s) = self.klang.iter().find(|k| weit < k.0).and_then(|k| k.1.clone()) else { continue };
            let hoehe = 0.9 + 0.2 * self.zufall();
            let k = (0..3).find(|&k| !self.stimmen[k].is_playing()).unwrap_or(0);
            let k = &mut self.stimmen[k];
            k.set_stream(&s);
            k.set_pitch_scale(hoehe);
            k.set_volume_db(-3. - 9. * (weit / 2600.).min(1.));
            k.play();
            // One feels it in the chest: the ground is far away, the air is not.
            let blick = kamera.knoten.get_global_transform();
            kamera.trifft(blick.origin - blick.basis.col_c() * 10. + blick.basis.col_a(), 0.55 * (1. - weit / 420.).max(0.));
            nah |= weit < 260.;
        }
        nah
    }
    /// It strikes, so many metres from the eye.
    pub fn schlag(&mut self, kamera: &Kamera, weit: f32) {
        let auge = kamera.knoten.get_global_transform();
        let vorn = -auge.basis.col_c();
        // Rather where one looks: a light from behind is only half the sight.
        let seite = (self.zufall() - 0.5) * if self.zufall() < 0.65 { 0.8 } else { 6. };
        let ab = vorn.x.atan2(vorn.z) + if self.haelt > 0. { 0.1 } else { seite };
        let hin = Vector3::new(ab.sin(), 0., ab.cos());
        self.licht.look_at_from_position(hin * 10. + Vector3::UP * 12., Vector3::ZERO);
        let zweiter = 0.09 + 0.07 * self.zufall();
        let dritter = zweiter + 0.12 + 0.1 * self.zufall();
        let kraft = 1. / (1. + (weit / 700.).powi(2)) + 0.12;
        self.licht.set_param(Param::ENERGY, 0.);
        self.licht.set_visible(true);
        self.blitz = Some(Blitz { seit: 0., kraft, schlaege: [0., zweiter, dritter] });
        let fuss = Vector3::new(auge.origin.x, 0., auge.origin.z) + hin * weit.clamp(60., BUEHNE);
        let mesh = self.zacken(fuss, auge.origin, weit);
        self.linie.set_mesh(&mesh);
        self.linie.set_visible(true);
        self.donner.push((weit / SCHALL, weit));
    }
    /// The crooked line from the cloud to the ground, with arms that end in the air. It always shows the eye its flat side.
    fn zacken(&mut self, fuss: Vector3, auge: Vector3, weit: f32) -> Gd<ArrayMesh> {
        let zu = auge - fuss;
        let quer = Vector3::new(zu.z, 0., -zu.x).normalized_or_zero();
        // What is further away than the stage is painted smaller on it.
        let mass = (BUEHNE / weit).min(1.);
        let hoch = 260. * mass.max(0.35);
        let breit = zu.length() * 0.0016 * mass.max(0.4);
        let (mut punkte, mut farben) = (PackedVector3Array::new(), PackedColorArray::new());
        let mut arme = vec![(Vector3::UP * hoch + quer * (self.zufall() - 0.5) * hoch * 0.5, Vector3::ZERO, 1f32, 34usize)];
        while let Some((von, bis, dick, teile)) = arme.pop() {
            let mut weg = 0f32;
            let mut alt = von;
            for k in 1..=teile {
                let t = k as f32 / teile as f32;
                weg += (self.zufall() - 0.5) * hoch * 0.075 * dick.sqrt();
                let neu = von.lerp(bis, t) + quer * weg * (1. - t).min(0.25) * 4. + Vector3::UP * (self.zufall() - 0.5) * hoch * 0.012;
                let duenn = |t: f32| if dick < 1. { dick * (1. - 0.8 * t) } else { 1. - 0.3 * t };
                let (a, b) = (quer * breit * duenn((k - 1) as f32 / teile as f32), quer * breit * duenn(t));
                for p in [alt - a, alt + a, neu + b, alt - a, neu + b, neu - b] {
                    punkte.push(fuss + p);
                    farben.push(Color::from_rgba(1., 1., 1., dick));
                }
                if dick == 1. && k > 3 && k < teile - 6 && self.zufall() < 0.24 {
                    let lang = hoch * (0.12 + 0.24 * self.zufall());
                    let seite = if self.zufall() < 0.5 { -1. } else { 1. };
                    arme.push((neu, neu + quer * seite * lang * 0.75 - Vector3::UP * lang, 0.42, 10));
                }
                alt = neu;
            }
        }
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        felder.set(ArrayType::VERTEX.ord() as usize, &punkte.to_variant());
        felder.set(ArrayType::COLOR.ord() as usize, &farben.to_variant());
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Bright at once, dark again before the next second, and no more than three times: more often is bad for some eyes.
    #[test]
    fn blitz_flackert_hoechstens_dreimal() {
        let s = [0., 0.12, 0.28];
        assert!(schein(s, 0.012) > 0.75 && schein(s, DAUER) < 0.03);
        let hell: Vec<f32> = (0..620).map(|k| schein(s, k as f32 / 1000.)).collect();
        let gipfel = hell.windows(3).filter(|w| w[1] > w[0] && w[1] >= w[2]).count();
        assert_eq!(gipfel, 3);
    }
}
