use godot::classes::{
    DirectionalLight3D, Environment, RenderingServer, WorldEnvironment, directional_light_3d::ShadowMode, environment as env, light_3d::Param,
    rendering_server::GlobalShaderParameterType as Typ,
};
use godot::prelude::*;
use regeln::Welt;
use std::f32::consts::PI;

#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct Wetter {
    pub regen: f32,
    pub schnee: f32,
    pub nebel: f32,
    pub wind: [f32; 2],
    pub nass: f32,
}
pub struct Licht {
    pub wetter: Wetter,
    pub niederschlag: f32,
    pub streulicht: Vector3,
    pub strahl: Vector3,
    licht: Gd<DirectionalLight3D>,
    luft: Gd<Environment>,
}

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn wetter(t: f32, jahr: f32, hoch: f32, morgen: bool) -> (Wetter, f32) {
    // Smooth fronts, also across midnight and on reload.
    let front = |h: f32| stufe(0.53, 0.94, (0.157 * h - 1.).sin() * 0.62 + (0.37 * h + 1.).cos() * 0.31 + (h * 0.888).sin() * 0.22);
    let regen = front(t);
    let winter = stufe(0.68, 0.82, jahr) * stufe(1., 0.94, jahr);
    let nebel = if morgen { stufe(-0.4, 0.01, hoch) * stufe(0.56, 0.02, hoch) } else { 0. };
    let kraft = 0.6 + 0.24 * (t * 0.63).sin() + 1.4 * regen;
    let (z, x) = (t * 0.069).sin_cos();
    (
        Wetter {
            regen: regen * (1. - winter),
            schnee: winter,
            nebel: nebel * 0.68 + regen * 0.26,
            wind: [kraft * x, kraft * z],
            nass: regen.max(front(t - 1.6) * 0.63) * (1. - winter),
        },
        regen * winter,
    )
}

impl Licht {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let mut rs = RenderingServer::singleton();
        static EINMAL: std::sync::Once = std::sync::Once::new();
        EINMAL.call_once(|| {
            for name in ["regen", "schnee", "nebel", "nass", "wind", "jahresgang", "tageslicht", "sonnenlicht", "flocken"] {
                if !godot::classes::ProjectSettings::singleton().has_setting(&format!("shader_globals/{name}")) {
                    let (typ, wert) = match name {
                        "wind" => (Typ::VEC2, Vector2::ZERO.to_variant()),
                        "sonnenlicht" => (Typ::VEC3, Vector3::UP.to_variant()),
                        _ => (Typ::FLOAT, 0f32.to_variant()),
                    };
                    rs.global_shader_parameter_add(name, typ, &wert);
                }
            }
        });
        let mut luft = Environment::new_gd();
        let mut kuppel = godot::classes::Sky::new_gd();
        kuppel.set_radiance_size(godot::classes::sky::RadianceSize::SIZE_32);
        kuppel.set_material(&crate::stoff("himmel", &["windbild"]));
        luft.set_sky(&kuppel);
        luft.set_background(env::BgMode::SKY);
        luft.set_ambient_source(env::AmbientSource::COLOR);
        luft.set_reflection_source(env::ReflectionSource::DISABLED);
        luft.set_tonemapper(env::ToneMapper::AGX);
        luft.set_adjustment_enabled(true);

        luft.set_fog_enabled(true);
        luft.set_fog_mode(env::FogMode::DEPTH);
        let mut himmel = WorldEnvironment::new_alloc();
        himmel.set_environment(&luft);
        eltern.add_child(&himmel);
        let mut licht = DirectionalLight3D::new_alloc();
        licht.set_shadow(true);
        licht.set_shadow_mode(ShadowMode::PARALLEL_2_SPLITS);
        licht.set_param(Param::SHADOW_MAX_DISTANCE, 78.);
        licht.set_param(Param::SHADOW_NORMAL_BIAS, 1.3);
        licht.set_param(Param::SHADOW_SPLIT_1_OFFSET, 0.39);
        eltern.add_child(&licht);
        let mut s = Self { streulicht: Vector3::ZERO, strahl: Vector3::ZERO, niederschlag: 0., wetter: Wetter::default(), licht, luft };
        s.zeige(welt);
        s
    }
    pub fn zeige(&mut self, welt: &Welt) {
        let (auf, ab) = welt.sonne();
        let h = welt.stunde();
        let winkel = if h < auf || h > ab { PI * (1. + (h - ab).rem_euclid(24.) / (24. + auf - ab)) } else { PI * (h - auf) / (ab - auf) };
        let (hoch, ost) = winkel.sin_cos();
        let (w, flocken) = wetter(welt.tag() as f32 * 24. + h, welt.jahresgang(), hoch, h < 12.);
        self.wetter = w;
        self.niederschlag = w.regen + flocken;
        let tag = stufe(-0.21, 0.16, hoch);
        let warm = stufe(0.62, 0.04, hoch);
        let wolken = w.regen + flocken;
        let richtung = if hoch > -0.07 { Vector3::new(ost, hoch.max(0.12) * 1.17, 0.5) } else { Vector3::new(-ost, -hoch.max(-1.) + 0.12, -0.52) }.normalized();
        let mut rs = RenderingServer::singleton();
        for (name, wert) in [
            ("regen", w.regen),
            ("nass", w.nass),
            ("schnee", w.schnee),
            ("nebel", w.nebel),
            ("flocken", flocken),
            ("jahresgang", welt.jahresgang()),
            ("tageslicht", tag),
        ] {
            rs.global_shader_parameter_set(name, &wert.to_variant());
        }
        rs.global_shader_parameter_set("wind", &Vector2::from_array(w.wind).to_variant());
        rs.global_shader_parameter_set("sonnenlicht", &richtung.to_variant());

        let farbe = |v: Vector3| Color::from_rgb(v.x, v.y, v.z).linear_to_srgb();
        let v = Vector3::new;
        self.licht.look_at_from_position(richtung * 10., Vector3::ZERO);
        let sonne = v(1., 0.91, 0.72).lerp(v(1., 0.43, 0.14), warm);
        let ton = v(0.25, 0.51, 0.94).lerp(sonne, tag);
        let energie = (3.25 * stufe(-0.07, 0.19, hoch) + 0.6 * stufe(-0.07, -0.29, hoch)) * (1. - 0.81 * wolken);
        self.strahl = ton * energie;
        self.licht.set_color(farbe(ton));
        self.licht.set_param(Param::ENERGY, energie);
        let licht = v(0.13, 0.21, 0.38).lerp(v(0.49, 0.64, 1.), tag);
        let luft = &mut self.luft;
        luft.set_adjustment_saturation(0.99 + tag * 0.27);
        luft.set_adjustment_contrast(1.0 + tag * 0.08);
        luft.set_ambient_light_color(farbe(licht));
        let himmel = 0.245 + tag * (0.165 + 0.17 * wolken);
        self.streulicht = licht * himmel;
        luft.set_ambient_light_energy(himmel);
        let blau = v(0.009, 0.029, 0.073).lerp(v(0.36, 0.62, 0.88).lerp(v(0.98, 0.52, 0.27), warm * 0.76), tag);
        luft.set_bg_color(farbe(blau));
        luft.set_fog_light_color(farbe(blau));
        luft.set_fog_sun_scatter(0.13 * tag);
        luft.set_fog_depth_begin(66. - 56. * w.nebel);
        luft.set_fog_depth_end(185. - 90. * w.nebel);
        luft.set_fog_depth_curve(1.53 - w.nebel * 0.52);
        luft.set_fog_density(0.88);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wetter_bleibt_im_bereich() {
        for i in 0..9600 {
            let t = i as f32 / 10.;
            let jahr = (t / (24. * regeln::JAHRESZEIT as f32 * 4.)).fract();
            let (w, f) = wetter(t, jahr, 0.07, true);
            assert_eq!(wetter(t, jahr, 0.07, true), (w, f));
            for x in [w.nebel, w.schnee, w.nass, w.regen, w.regen + f] {
                assert!((0.0..=1.0).contains(&x));
            }
        }
    }

    #[test]
    fn schauer_und_schnee() {
        let (w, f) = wetter(5. * 24. + 16., 0.35, 0.6, false);
        assert!(w.regen > 0.95 && w.nass > 0.9 && f == 0.);
        let (w, f) = wetter(13. * 24. + 23., 0.87, -0.5, false);
        assert!(f > 0.9 && w.schnee > 0.99 && w.regen == 0.);
    }
}
