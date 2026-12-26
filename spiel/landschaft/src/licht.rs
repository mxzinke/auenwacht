use godot::classes::{
    DirectionalLight3D, Environment, MeshInstance3D, QuadMesh, RenderingServer, ShaderMaterial, WorldEnvironment, directional_light_3d::{ShadowMode, SkyMode}, environment as env, light_3d::Param,
    rendering_server::GlobalShaderParameterType as Typ,
};
use godot::prelude::*;
use regeln::{Welt, wetter};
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
    /// How far the shadows reach.
    weit: f32,
    hoehe: f32,
    pub streulicht: Vector3,
    pub strahl: Vector3,
    pub richtung: Vector3,
    zeit: Option<f64>,
    licht: Gd<DirectionalLight3D>,
    /// The bright sky and the ground across from the sun, so that no wall drowns in its own shade.
    gegen: Gd<DirectionalLight3D>,
    luft: Gd<Environment>,
    himmel: Gd<ShaderMaterial>,
    /// The curve every picture goes through, and the daylight it was drawn for.
    ton: Gd<godot::classes::Gradient>,
    getont: f32,
    kanten: Gd<ShaderMaterial>,
    linien: Gd<MeshInstance3D>,
}

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn wetter(t: f32, jahr: f32, hoch: f32, morgen: bool) -> (Wetter, f32) {
    // The rules know the weather too: mud slows people down.
    let (regen, nass, winter) = (wetter::front(t), wetter::feucht(t), wetter::winter(jahr));
    let nebel = if morgen { stufe(-0.4, 0.01, hoch) * stufe(0.56, 0.02, hoch) } else { 0. };
    let kraft = 0.6 + 0.24 * (t * 0.63).sin() + 1.4 * regen;
    let (z, x) = (t * 0.069).sin_cos();
    (
        Wetter {
            regen: regen * (1. - winter),
            schnee: winter,
            nebel: nebel * if t < 24. { 0.2 } else { 0.42 } + regen * 0.22,
            wind: [kraft * x, kraft * z],
            nass: nass * (1. - winter),
        },
        regen * winter,
    )
}

impl Licht {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let mut rs = RenderingServer::singleton();
        static EINMAL: std::sync::Once = std::sync::Once::new();
        EINMAL.call_once(|| {
            for name in ["regen", "schnee", "nebel", "nass", "wind", "jahresgang", "tageslicht", "sonnenlicht", "flocken", "gluehen", "talton"] {
                if !godot::classes::ProjectSettings::singleton().has_setting(&format!("shader_globals/{name}")) {
                    let (typ, wert) = match name {
                        "gluehen" => (Typ::FLOAT, 1f32.to_variant()),
                        "talton" => (Typ::VEC4, Vector4::new(1., 1., 1., 0.).to_variant()),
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
        let himmelsstoff = crate::stoff("himmel", &["windbild", "feld"]);
        kuppel.set_process_mode(godot::classes::sky::ProcessMode::INCREMENTAL);
        kuppel.set_material(&himmelsstoff);
        luft.set_sky(&kuppel);
        luft.set_background(env::BgMode::SKY);
        luft.set_ambient_source(env::AmbientSource::SKY);
        luft.set_ambient_light_sky_contribution(1.);
        luft.set_reflection_source(env::ReflectionSource::SKY);
        luft.set_tonemapper(env::ToneMapper::AGX);
        luft.set_adjustment_enabled(true);
        // Contact shade under eaves, bushes and people, a soft bloom around everything the sun hits.
        luft.set_ssao_enabled(true);
        luft.set_ssao_radius(1.6);
        luft.set_ssao_intensity(2.4);
        luft.set_ssao_power(1.35);
        luft.set_ssao_direct_light_affect(0.12);
        luft.set_glow_enabled(true);
        luft.set_glow_blend_mode(env::GlowBlendMode::SOFTLIGHT);
        luft.set_glow_intensity(0.42);
        luft.set_glow_bloom(0.16);
        let mut ton = godot::classes::Gradient::new_gd();
        tonung(&mut ton, 1.);
        let mut kurve = godot::classes::GradientTexture1D::new_gd();
        kurve.set_width(256);
        kurve.set_gradient(&ton);
        luft.set_adjustment_color_correction(&kurve);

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
        let mut gegen = DirectionalLight3D::new_alloc();
        gegen.set_shadow(false);
        gegen.set_param(Param::SPECULAR, 0.);
        gegen.set_sky_mode(SkyMode::LIGHT_ONLY);
        eltern.add_child(&gegen);
        // Drawn over the finished houses and people, before smoke and glass.
        let mut flaeche = QuadMesh::new_gd();
        flaeche.set_size(Vector2::new(2., 2.));
        let mut kanten = crate::stoff("kanten", &[]);
        kanten.set_render_priority(-128);
        flaeche.set_material(&kanten);
        let mut bild = MeshInstance3D::new_alloc();
        bild.set_mesh(&flaeche);
        bild.set_extra_cull_margin(16384.);
        eltern.add_child(&bild);
        let mut s = Self { ton, getont: 1., himmel: himmelsstoff, kanten, linien: bild, zeit: None, streulicht: Vector3::ZERO, strahl: Vector3::ZERO, richtung: Vector3::UP, niederschlag: 0., weit: 78., hoehe: 0., wetter: Wetter::default(), licht, gegen, luft };
        s.zeige(welt, 0.);
        s
    }
    /// Switches a part of the light, to see what it is worth and what it costs.
    pub fn schalte(&mut self, name: &str, an: bool) {
        match name {
            "x_ssao" => self.luft.set_ssao_enabled(an),
            "x_glow" => self.luft.set_glow_enabled(an),
            "x_schatten" => self.licht.set_shadow(an),
            "x_gegen" => self.gegen.set_visible(an),
            "x_kanten" => self.linien.set_visible(an),
            "x_himmel" => {
                self.luft.set_ambient_source(if an { env::AmbientSource::SKY } else { env::AmbientSource::COLOR });
                self.luft.set_reflection_source(if an { env::ReflectionSource::SKY } else { env::ReflectionSource::DISABLED });
            }
            _ => (),
        }
    }
    pub fn nochmal(&mut self) {
        self.zeit = None;
    }
    pub fn gluehen(&mut self, an: bool) {
        RenderingServer::singleton().global_shader_parameter_set("gluehen", &f32::from(an).to_variant());
    }
    pub fn zeige(&mut self, welt: &Welt, hoehe: f32) {
        // From high up everything in sight still throws its shadow, close by they stay sharp.
        let weit = 78. + ((hoehe - 14.) * probe("sw", 3.4)).clamp(0., 170.);
        if (weit - self.weit).abs() > 0.5 {
            self.weit = weit;
            self.licht.set_param(Param::SHADOW_MAX_DISTANCE, weit);
        }
        // In a pause the haze still follows whoever rises.
        if self.zeit == Some(welt.zeit) && (hoehe - self.hoehe).abs() < 0.5 {
            return;
        }
        self.hoehe = hoehe;
        self.zeit = Some(welt.zeit);
        let (auf, ab) = welt.sonne();
        let h = welt.stunde();
        let winkel = if h < auf || h > ab { PI * (1. + (h - ab).rem_euclid(24.) / (24. + auf - ab)) } else { PI * (h - auf) / (ab - auf) };
        let (hoch, ost) = winkel.sin_cos();
        let (w, flocken) = wetter(welt.tag() as f32 * 24. + h, welt.jahresgang(), hoch, h < 12.);
        self.wetter = w;
        self.niederschlag = w.regen + flocken;
        // Use hours for twilight so its duration is independent of the season.
        let rand = (h - auf).min(ab - h);
        let tag = stufe(-1.03, 0.76, rand);
        let mond = stufe(-0.65, -1.05, rand);
        let westen = stufe(-0.64, -0.34, rand) * stufe(0.76, 0.02, rand);
        let winter = w.schnee;
        let nachglut = ((rand + 7.25) / 6.7).clamp(0., 1.);
        let warm = stufe(0.68, 0.09, hoch);
        let morgen = stufe(0.24, 0.75, ost);
        let wolken = w.regen + flocken;
        // The summer sun sets north of due west.
        let nord = 0.85 * warm * (1. - morgen) * (1. - winter);
        let sonnenbahn = Vector3::new(ost, hoch.max(0.145) * 0.98 * (1. - 0.40 * winter), 0.58 + 0.24 * winter - nord).normalized();
        let mondbahn = Vector3::new(-0.92 - ost * 0.22, 0.72, -0.38 + ost * 0.37).normalized();
        let wechsel = stufe(-0.79, -0.5, rand);
        let richtung = mondbahn.slerp(sonnenbahn, wechsel);
        self.richtung = richtung;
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
        let gold = v(1., 0.45, 0.13).lerp(v(1., 0.68, 0.36), morgen);
        let sonne = v(1., probe("sg", 0.855), probe("sb", 0.67)).lerp(v(1., 0.915, 0.840), winter).lerp(gold, warm);
        let ton = v(0.50, 0.66, 1.).lerp(sonne, wechsel);
        let staerke = probe("se", 2.85) + (1.18 + 0.66 * morgen) * warm - 0.80 * winter * (1. - warm);
        let energie = (staerke * stufe(-0.14, 0.78, rand) + 1.23 * westen + (0.73 + 0.12 * nachglut) * mond) * (1. - (0.75 - 0.28 * warm - 0.2 * winter * (1. - warm)) * wolken);
        // Under clouds the light comes from everywhere: shadows go pale and lose their edge.
        let truebe = wolken.clamp(0., 1.);
        self.licht.set_param(Param::SHADOW_BLUR, 1. + 0.32 * mond + 1.7 * truebe);
        self.licht.set_param(Param::SHADOW_OPACITY, 1. - 0.82 * truebe);
        self.strahl = ton * energie;
        self.licht.set_color(farbe(ton));
        self.licht.set_param(Param::ENERGY, energie);
        let flach = Vector3::new(-richtung.x, 0., -richtung.z).normalized_or_zero();
        self.gegen.look_at_from_position((flach + Vector3::UP * probe("gh", 0.42)) * 10., Vector3::ZERO);
        let gt = v(probe("gr", 0.55), probe("gg", 0.7), probe("gb", 1.));
        self.gegen.set_color(farbe(gt.lerp(v(0.72, 0.50, 0.62), warm * tag)));
        self.gegen.set_param(Param::ENERGY, (probe("ge", 0.85) * tag + probe("gm", 0.2) * mond) * (1. - 0.4 * wolken));
        // Keep skylight between the two direct light sources.
        let nacht = v(0.092, 0.122, 0.238) * (1. + 0.20 * nachglut + 0.32 * w.nass + 0.24 * wolken);
        let blau = v(0.300, 0.350, 0.500).lerp(v(0.330, 0.440, 0.620), morgen) * (0.98 + 0.31 * stufe(-0.38, 0.66, rand)) * (1. + (0.38 + 0.22 * tag) * w.nass);
        let mittag = v(probe("ar", 0.30), probe("ag", 0.355), probe("ab", 0.46)).lerp(v(0.350, 0.390, 0.490), winter) * (1. + 0.36 * wolken);
        let ausklang = stufe(-1.15, -0.21, rand);
        let licht = nacht.lerp(blau, ausklang).lerp(mittag, stufe(-0.02, 2.02, rand));
        let luft = &mut self.luft;
        luft.set_adjustment_saturation((probe("sat", 0.96) - 0.08 * w.regen).lerp(1.1, 1. - tag));
        luft.set_adjustment_contrast(probe("kon", 1.12).lerp(1.02, 1. - tag));
        luft.set_ambient_light_color(farbe(licht));
        // The same amount of light as before, but it comes from somewhere: cool from above, warm back from the ground.
        let grau = licht.dot(v(0.3, 0.55, 0.15));
        let erde = v(1.12, 0.95, 0.66).lerp(v(0.95, 1., 1.1), winter).lerp(v(0.7, 0.9, 1.3), 1. - tag) * grau;
        let strahlt = ton * energie * 0.3 * (1. - 0.55 * wolken);
        for (name, wert) in [
            ("oben", licht * probe("ho", 1.8)),
            ("rand", licht * probe("hr", 1.)),
            ("unten", erde * probe("hu", 0.36)),
            ("schein", strahlt * probe("hs", 1.2)),
        ] {
            self.himmel.set_shader_parameter(name, &wert.to_variant());
        }
        for (name, sonst) in [("licht", 1.), ("fuge", 0.45), ("mondlicht", 1.9)] {
            self.kanten.set_shader_parameter(name, &probe(name, sonst).to_variant());
        }
        self.streulicht = licht;
        luft.set_ambient_light_energy(1.);
        luft.set_tonemap_exposure(probe("bel", 1.06).lerp(1.05, 1. - tag) + probe("belt", 0.05) * tag);
        luft.set_ssao_intensity(probe("ssao", 2.2));
        luft.set_glow_intensity(probe("gi", 0.5));
        luft.set_glow_bloom(probe("gl", 0.18));
        if (self.getont - tag).abs() > 0.02 || (self.getont != tag && (tag == 0. || tag == 1.)) {
            self.getont = tag;
            tonung(&mut self.ton, tag);
        }
        let blau = v(0.034, 0.055, 0.130).lerp(v(0.50, 0.65, 0.78).lerp(v(0.98, 0.52, 0.27), warm * (0.77 - 0.35 * morgen)), tag);
        luft.set_bg_color(farbe(blau));
        let abend = warm * (1. - morgen) * tag * (1. - winter);
        luft.set_fog_light_color(farbe(blau.lerp(v(0.45, 0.511, 0.55), abend)));
        luft.set_fog_sun_scatter(0.13 * tag + 0.11 * abend);
        let dunst = morgen * stufe(-0.65, 0.05, rand) * stufe(2.85, 0., rand);
        // Mist lies in the valley: whoever looks from above sees through it.
        let drueber = hoehe.clamp(0., 90.) * (w.nebel * 1.5 + dunst * 0.5);
        // From above the picture nothing but valley lies in it: the haze begins behind what is looked at.
        let fern = (hoehe - 70.).max(0.);
        luft.set_fog_depth_begin(96. + 13. * abend - 72. * w.nebel - 12. * dunst + drueber * 0.53 + fern * 1.15);
        luft.set_fog_depth_end(560. - 40. * abend - 270. * w.nebel - 30. * dunst + drueber * 1.6 + fern * 1.6);
        luft.set_fog_depth_curve(1.05 - w.nebel * 0.30);
        luft.set_fog_density(0.88);
        luft.set_fog_sky_affect(0.12 + 0.8 * w.nebel);
    }
}

thread_local!(static PROBE: std::cell::RefCell<std::collections::HashMap<String, f32>> = Default::default());
pub fn stelle(name: &str, wert: f32) {
    PROBE.with(|p| p.borrow_mut().insert(name.into(), wert));
}
fn probe(name: &str, sonst: f32) -> f32 {
    PROBE.with(|p| p.borrow().get(name).copied().unwrap_or(sonst))
}
/// Deep, slightly warm shadows by day; the night keeps its open blue ones.
fn tonung(g: &mut Gd<godot::classes::Gradient>, tag: f32) {
    let c = |hell: [f32; 3], dunkel: [f32; 3]| {
        let m = |i: usize| dunkel[i].lerp(hell[i], tag);
        Color::from_rgb(m(0), m(1), m(2))
    };
    g.set_offsets(&PackedFloat32Array::from([0., 0.2, 0.5, 0.8, 1.]));
    g.set_colors(&PackedColorArray::from([
        c([0., 0.002, 0.012], [0.03, 0.034, 0.052]),
        c([0.110, 0.124, 0.158], [0.208, 0.208, 0.222]),
        c([0.450, 0.444, 0.426], [0.525, 0.505, 0.472]),
        c([0.820, 0.794, 0.736], [0.838, 0.808, 0.738]),
        c([0.99, 0.963, 0.908], [1., 0.985, 0.94]),
    ]));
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
    fn boden_trocknet_langsam() {
        let probe = |h: f32| wetter(22. * 24. + h, 0.39, 0.6, false).0;
        assert!(probe(14.6).regen == 0. && probe(14.6).nass > 0.36);
        assert!(probe(15.6).nass < probe(14.6).nass);
        assert!(probe(18.).nass < 0.01);
    }

    #[test]
    fn schauer_und_schnee() {
        let (w, f) = wetter(5. * 24. + 16., 0.35, 0.6, false);
        assert!(w.regen > 0.95 && w.nass > 0.9 && f == 0.);
        let (w, f) = wetter(13. * 24. + 23., 0.87, -0.5, false);
        assert!(f > 0.9 && w.schnee > 0.99 && w.regen == 0.);
    }
}
