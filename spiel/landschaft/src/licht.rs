use godot::classes::{
    ArrayMesh, Camera3D, DirectionalLight3D, Environment, MeshInstance3D, RenderingServer, ShaderMaterial, WorldEnvironment,
    directional_light_3d::{ShadowMode, SkyMode},
    environment as env,
    geometry_instance_3d::ShadowCastingSetting,
    light_3d::Param,
    mesh,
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
    /// Godot lays its haze over everything behind the valley in a pass of its own, to compare.
    immer: bool,
    pub wetter: Wetter,
    pub niederschlag: f32,
    /// How far the shadows reach.
    weit: f32,
    hoehe: f32,
    pub streulicht: Vector3,
    pub strahl: Vector3,
    pub richtung: Vector3,
    zeit: Option<f64>,
    /// The weather of this moment stays, whatever the sun does: the clock, its hour and its year.
    haelt: Option<(f64, f32, f32)>,
    licht: Gd<DirectionalLight3D>,
    /// The bright sky and the ground across from the sun, so that no wall drowns in its own shade.
    gegen: Gd<DirectionalLight3D>,
    luft: Gd<Environment>,
    kuppel: Gd<MeshInstance3D>,
    /// The curve every picture goes through, and the daylight it was drawn for.
    ton: Gd<godot::classes::Gradient>,
    getont: f32,
}

fn stand(welt: &Welt) -> (f64, f32, f32) {
    (welt.zeit, welt.tag() as f32 * 24. + welt.stunde(), welt.jahresgang())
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
            // Rain is grey, falling snow is bright: the air between stays far clearer.
            nebel: nebel * if t < 24. { 0.2 } else { 0.42 } + regen * (0.22 - 0.14 * winter),
            wind: [kraft * x, kraft * z],
            nass: nass * (1. - winter),
        },
        regen * winter,
    )
}

fn scheinstufen(luft: &mut Gd<Environment>, ab: usize) {
    (0..7).for_each(|i| luft.set_glow_level(i as i32, [0.8, 0.4, 0.1].get(usize::wrapping_sub(i, ab)).copied().unwrap_or(0.)));
}

/// Nothing behind everything, not even haze. A plain colour or Godot's own sky would be painted in a pass of its own after everything solid.
/// Nobody ever starts a camera feed, so there is none to show.
const LEER: env::BgMode = env::BgMode::CAMERA_FEED;

/// One triangle over the whole picture at the far end of everything, see himmel.gdshader.
fn himmel_flaeche() -> Gd<MeshInstance3D> {
    let mut felder = VarArray::new();
    felder.resize(mesh::ArrayType::MAX.ord() as usize, &Variant::nil());
    let ecken = PackedVector3Array::from([Vector3::new(-1., -1., 0.), Vector3::new(3., -1., 0.), Vector3::new(-1., 3., 0.)]);
    felder.set(mesh::ArrayType::VERTEX.ord() as usize, &ecken.to_variant());
    let mut netz = ArrayMesh::new_gd();
    netz.add_surface_from_arrays(mesh::PrimitiveType::TRIANGLES, &felder);
    let mut k = MeshInstance3D::new_alloc();
    k.set_mesh(&netz);
    k.set_material_override(&crate::stoff("himmel", &["windbild", "feld"]));
    k.set_custom_aabb(Aabb::new(Vector3::ONE * -5000., Vector3::ONE * 10000.));
    k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    k
}

/// What all shaders share has to be there before the first of them is read.
pub fn angaben() {
    let mut rs = RenderingServer::singleton();
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        for name in [
            "regen",
            "schnee",
            "nebel",
            "nass",
            "wind",
            "jahresgang",
            "tageslicht",
            "sonnenlicht",
            "flocken",
            "gluehen",
            "kantenlicht",
            "talton",
            "himmel_r",
            "himmel_g",
            "himmel_b",
            "dunst",
            "dunstfarbe",
            "dunstsonne",
            "vorabtiefe",
            "vorabnormalen",
            "vorabbild",
            "vorabschatten",
        ] {
            if !godot::classes::ProjectSettings::singleton().has_setting(&format!("shader_globals/{name}")) {
                let (typ, wert) = match name {
                    "gluehen" | "kantenlicht" => (Typ::FLOAT, 1f32.to_variant()),
                    "talton" => (Typ::VEC4, Vector4::new(1., 1., 1., 0.).to_variant()),
                    "wind" => (Typ::VEC2, Vector2::ZERO.to_variant()),
                    "sonnenlicht" => (Typ::VEC3, Vector3::UP.to_variant()),
                    "himmel_r" | "himmel_g" | "himmel_b" => (Typ::MAT4, Projection::IDENTITY.to_variant()),
                    "dunst" => (Typ::VEC4, Vector4::new(1e6, 2e6, 1., 0.).to_variant()),
                    "vorabtiefe" | "vorabnormalen" | "vorabbild" | "vorabschatten" => (Typ::SAMPLER2D, Variant::nil()),
                    "dunstfarbe" | "dunstsonne" => (Typ::VEC3, Vector3::ZERO.to_variant()),
                    _ => (Typ::FLOAT, 0f32.to_variant()),
                };
                rs.global_shader_parameter_add(name, typ, &wert);
            }
        }
    });
}
impl Licht {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let mut rs = RenderingServer::singleton();
        angaben();
        let mut luft = Environment::new_gd();
        luft.set_background(LEER);
        // Our shaders reckon what the sky sends into the shade, see luftlicht.gdshaderinc. Only Godot's own materials get this one colour.
        luft.set_ambient_source(env::AmbientSource::COLOR);
        luft.set_reflection_source(env::ReflectionSource::DISABLED);
        luft.set_tonemapper(env::ToneMapper::AGX);
        luft.set_adjustment_enabled(true);
        // Contact shade under eaves, bushes and people, a soft bloom around everything the sun hits.
        crate::fugen::schalte(true);
        crate::fugen::kraft(&mut luft, 2.4);
        luft.set_glow_enabled(true);
        // Nobody sees the finer enlargement of something that blurred, and it costs a third of the last step.
        rs.environment_glow_set_use_bicubic_upscale(false);
        // Godot's own strengths, one step up: vorab.rs lays the pictures out one step smaller.
        scheinstufen(&mut luft, 0);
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
        let mut haken = godot::classes::Compositor::new_gd();
        let mut alle = crate::vorab::haken();
        alle.push(&crate::linse::haken());
        haken.set_compositor_effects(&alle);
        himmel.set_compositor(&haken);
        eltern.add_child(&himmel);
        let kuppel = himmel_flaeche();
        eltern.add_child(&kuppel);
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
        gegen.set_visible(false);
        eltern.add_child(&gegen);
        let mut s = Self {
            immer: false,
            ton,
            getont: 1.,
            kuppel,
            zeit: None,
            haelt: None,
            streulicht: Vector3::ZERO,
            strahl: Vector3::ZERO,
            richtung: Vector3::UP,
            niederschlag: 0.,
            weit: 78.,
            hoehe: 0.,
            wetter: Wetter::default(),
            licht,
            gegen,
            luft,
        };
        s.zeige(welt, 0.);
        s
    }
    /// Switches a part of the light, to see what it is worth and what it costs.
    pub fn schalte(&mut self, name: &str, an: bool) {
        match name {
            "x_ssao" => crate::fugen::schalte(an),
            "x_glow" => self.luft.set_glow_enabled(an),
            "x_kuppel" => self.immer = an,
            // As Godot lays it out; seen as soon as the smoothing changes.
            "x_gross" => {
                crate::vorab::GROSS.store(an, std::sync::atomic::Ordering::Relaxed);
                scheinstufen(&mut self.luft, an as usize);
            }
            "x_schatten" => self.licht.set_shadow(an),
            // As a light of its own, to compare: »wert gf 0 x_gegen 1«.
            "x_gegen" => self.gegen.set_visible(an),
            "x_kanten" => RenderingServer::singleton().global_shader_parameter_set("kantenlicht", &(an as u8 as f32).to_variant()),
            _ => (),
        }
    }
    pub fn nochmal(&mut self) {
        self.zeit = None;
    }
    /// From above the hills around the valley fill the whole picture: as long as the two upper corners hit the ground on this side of
    /// their far rim there is no sky to paint.
    pub fn himmel(&mut self, kamera: &Gd<Camera3D>) {
        let (o, b) = (kamera.get_global_position(), kamera.get_global_basis());
        let groesse = kamera.get_viewport().map_or(Vector2::ONE, |v| v.get_visible_rect().size);
        let hoch = (kamera.get_fov() * 0.5).to_radians().tan();
        let breit = hoch * groesse.x / groesse.y.max(1.);
        let land = [-1., 1.].iter().all(|s| {
            let v = b.col_b() * hoch + b.col_a() * (breit * s) - b.col_c();
            let weit = (o.y + 5.) / -v.y;
            v.y < -0.01 && weit < 540. && (o.x + v.x * weit).abs().max((o.z + v.z * weit).abs()) < 435.
        });
        if self.kuppel.is_visible() == land {
            self.kuppel.set_visible(!land);
        }
        let wie = if self.immer { env::BgMode::COLOR } else { LEER };
        if self.luft.get_background() != wie {
            self.luft.set_background(wie);
        }
    }
    pub fn gluehen(&mut self, an: bool) {
        RenderingServer::singleton().global_shader_parameter_set("gluehen", &f32::from(an).to_variant());
    }
    pub fn halte(&mut self, welt: Option<&Welt>) {
        self.haelt = welt.map(stand);
    }
    /// The clock the weather goes by.
    pub fn wetterzeit(&self, welt: &Welt) -> f64 {
        self.haelt.map_or(welt.zeit, |h| h.0)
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
        let (_, t, jahr) = self.haelt.unwrap_or_else(|| stand(welt));
        let (w, flocken) = wetter(t, jahr, hoch, h < 12.);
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
            // Fresh snow covers again what the thaw had bared.
            ("schnee", w.schnee + (1. - w.schnee) * 0.75 * flocken),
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
        let energie = (staerke * stufe(-0.14, 0.78, rand) + 1.23 * westen + (0.73 + 0.12 * nachglut) * mond) * (1. - (0.75 - 0.28 * warm - 0.38 * winter * (1. - warm)) * wolken);
        // Under clouds the light comes from everywhere: shadows go pale and lose their edge.
        let truebe = wolken.clamp(0., 1.);
        self.licht.set_param(Param::SHADOW_BLUR, 1. + 0.32 * mond + 1.7 * truebe);
        self.licht.set_param(Param::SHADOW_OPACITY, 1. - 0.82 * truebe);
        self.strahl = ton * energie;
        self.licht.set_color(farbe(ton));
        self.licht.set_param(Param::ENERGY, energie);
        let flach = Vector3::new(-richtung.x, 0., -richtung.z).normalized_or_zero();
        let gegenrichtung = (flach + Vector3::UP * probe("gh", 0.42)).normalized();
        self.gegen.look_at_from_position(gegenrichtung * 10., Vector3::ZERO);
        let gt = v(probe("gr", 0.55), probe("gg", 0.7), probe("gb", 1.));
        let gegenton = gt.lerp(v(0.72, 0.50, 0.62), warm * tag);
        let gegenkraft = (probe("ge", 0.85) * tag + probe("gm", 0.2) * mond) * (1. - 0.4 * wolken);
        self.gegen.set_color(farbe(gegenton));
        self.gegen.set_param(Param::ENERGY, gegenkraft);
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
        let himmel = Himmel { oben: licht * probe("ho", 1.8), rand: licht * probe("hr", 1.), unten: erde * probe("hu", 0.36), schein: strahlt * probe("hs", 1.2), sonne: richtung };
        // Godot's own picture of the sky loses some light at night, under clouds and, most of all blue, under a low sun.
        // The valley was painted that way: measured from the same spot, hour by hour.
        let tief = v(1., 0.95, 0.86).lerp(v(0.95, 0.85, 0.76), morgen);
        let eigen = Vector3::ONE.lerp(tief, warm * tag) * (1. - 0.17 * (1. - tag).powi(3)) * (1. - 0.07 * wolken.clamp(0., 1.));
        for (name, m) in ["himmel_r", "himmel_g", "himmel_b"].into_iter().zip(himmel.auf_flaechen(eigen, (gegenton * gegenkraft * probe("gf", 1.), gegenrichtung))) {
            rs.global_shader_parameter_set(name, &Projection { cols: m }.to_variant());
        }
        self.streulicht = licht;
        luft.set_ambient_light_energy(1.);
        luft.set_tonemap_exposure(probe("bel", 1.06).lerp(1.05, 1. - tag) + probe("belt", 0.05) * tag);
        crate::fugen::kraft(luft, probe("ssao", 2.2));
        luft.set_glow_intensity(probe("gi", 0.5));
        luft.set_glow_bloom(probe("gl", 0.18));
        if (self.getont - tag).abs() > 0.02 || (self.getont != tag && (tag == 0. || tag == 1.)) {
            self.getont = tag;
            tonung(&mut self.ton, tag);
        }
        let blau = v(0.034, 0.055, 0.130).lerp(v(0.50, 0.65, 0.78).lerp(v(0.98, 0.52, 0.27), warm * (0.77 - 0.35 * morgen)), tag);
        // Only where the picture is not yet painted while it is mirrored: leaves come after the water. Black as `LEER` leaves it.
        luft.set_bg_color(Color::BLACK);
        let abend = warm * (1. - morgen) * tag * (1. - winter);
        let dunstfarbe = blau.lerp(v(0.45, 0.511, 0.55), abend);
        let streut = 0.13 * tag + 0.11 * abend;
        luft.set_fog_light_color(farbe(dunstfarbe));
        luft.set_fog_sun_scatter(streut);
        let dunst = morgen * stufe(-0.65, 0.05, rand) * stufe(2.85, 0., rand);
        // Mist lies in the valley: whoever looks from above sees through it.
        let drueber = hoehe.clamp(0., 90.) * (w.nebel * 1.5 + dunst * 0.5);
        // From above the picture nothing but valley lies in it: the haze begins behind what is looked at.
        let fern = (hoehe - 70.).max(0.);
        let von = 96. + 13. * abend - 72. * w.nebel - 12. * dunst + drueber * 0.53 + fern * 1.15;
        let bis = 560. - 40. * abend - 270. * w.nebel - 30. * dunst + drueber * 1.6 + fern * 1.6;
        let (bogen, dicht) = (1.05 - w.nebel * 0.30, 0.88);
        luft.set_fog_depth_begin(von);
        luft.set_fog_depth_end(bis);
        luft.set_fog_depth_curve(bogen);
        luft.set_fog_density(dicht);
        // The same haze for the shaders that reckon it themselves, see luftlicht.gdshaderinc.
        rs.global_shader_parameter_set("dunst", &Vector4::new(von, bis, bogen, dicht).to_variant());
        for (name, wert) in [("dunstfarbe", dunstfarbe), ("dunstsonne", ton * energie * PI * streut)] {
            rs.global_shader_parameter_set(name, &wert.to_variant());
        }
        if let Some(mut m) = self.kuppel.get_material_override().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            m.set_shader_parameter("dunst", &(0.12 + 0.8 * w.nebel).to_variant());
        }
    }
}

/// The colours of the sky that lights the shade.
struct Himmel {
    oben: Vector3,
    rand: Vector3,
    unten: Vector3,
    schein: Vector3,
    sonne: Vector3,
}
impl Himmel {
    fn farbe(&self, d: Vector3) -> Vector3 {
        let l = self.rand.lerp(self.oben, stufe(0.02, 0.75, d.y)).lerp(self.unten, stufe(0.02, -0.35, d.y));
        let l = l + self.schein * (d.dot(self.sonne) * 0.5 + 0.5).clamp(0., 1.).powi(5) * stufe(-0.25, 0.1, d.y);
        // The banks of cloud, evened out along the horizon.
        if d.y < 0. { l } else { l * (1. + 0.35 * stufe(0.55, 0.05, d.y)) }
    }
    /// How much of it reaches a face that looks towards `n`: with v = (n, 1) it is v·M·v, one matrix each for red, green and blue.
    fn auf_flaechen(&self, eigen: Vector3, gegen: (Vector3, Vector3)) -> [[Vector4; 4]; 3] {
        const N: i32 = 400;
        // Even, linear and square share in spherical harmonics. A matt face gathers 1, 2/3 and 1/4.
        // Godot blurs its picture of the sky more than that, and the valley was painted under Godot's: fitted to what it gives at noon.
        const ANTEIL: [f32; 3] = [1.095, 0.527, 0.169];
        let anteile = [ANTEIL[0] - 2.5 * ANTEIL[2], 1.5 * ANTEIL[1], 7.5 * ANTEIL[2]];
        let mut m = [[Vector4::ZERO; 4]; 3];
        let mut dazu = |d: Vector3, l: Vector3, [gleich, gerade, hohl]: [f32; 3]| {
            for (m, l) in m.iter_mut().zip([l.x, l.y, l.z]) {
                for (spalte, k) in m.iter_mut().zip([d.x, d.y, d.z]) {
                    *spalte += Vector4::new(d.x * hohl * k, d.y * hohl * k, d.z * hohl * k, gerade * k) * l;
                }
                m[3] += Vector4::new(d.x * gerade, d.y * gerade, d.z * gerade, gleich) * l;
            }
        };
        // The weak light against the sun throws no shadow: it goes in here and costs nothing for each point.
        dazu(gegen.1, gegen.0, [3. / 32., 1. / 4., 15. / 32.]);
        for i in 0..N {
            let y = 1. - (2 * i + 1) as f32 / N as f32;
            let (s, c) = (i as f32 * 2.399963).sin_cos();
            let r = (1. - y * y).sqrt();
            let d = Vector3::new(r * c, y, r * s);
            dazu(d, self.farbe(d) * eigen / N as f32, anteile);
        }
        m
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

    /// Against what Godot's own picture of the sky gave: noon on a clear day, and the middle of a night.
    #[test]
    fn himmelslicht_stimmt() {
        let v = Vector3::new;
        let mittag = Himmel { oben: v(0.54, 0.639, 0.828), rand: v(0.3, 0.355, 0.46), unten: v(0.143, 0.121, 0.084), schein: v(1.116, 0.954, 0.67), sonne: v(0.049, 0.859, 0.509) };
        let nacht =
            Himmel { oben: v(0.175, 0.232, 0.452), rand: v(0.097, 0.129, 0.251), unten: v(0.035, 0.045, 0.064), schein: v(0.137, 0.181, 0.275), sonne: v(-0.702, 0.59, -0.398) };
        let richtung = [
            [-0.007, 0.989, -0.147],
            [0.033, 0.741, 0.671],
            [0.048, 0.243, 0.969],
            [-0.998, -0.049, 0.049],
            [0.998, -0.049, -0.049],
            [0.039, -0.596, 0.802],
            [-0.226, -0.942, 0.25],
        ];
        let bei_tag =
            [[0.882, 0.932, 0.997], [0.901, 0.936, 0.974], [0.73, 0.761, 0.79], [0.472, 0.524, 0.587], [0.494, 0.543, 0.601], [0.388, 0.418, 0.441], [0.266, 0.293, 0.31]];
        let bei_nacht =
            [[0.193, 0.255, 0.469], [0.165, 0.217, 0.405], [0.125, 0.166, 0.31], [0.129, 0.17, 0.307], [0.104, 0.138, 0.257], [0.07, 0.093, 0.169], [0.051, 0.069, 0.12]];
        for (himmel, tag, soll) in [(mittag, 1., bei_tag), (nacht, 0., bei_nacht)] {
            let m = himmel.auf_flaechen(Vector3::ONE * 0.92.lerp(1., tag), (Vector3::ZERO, Vector3::UP));
            for (n, soll) in richtung.iter().zip(soll) {
                let w = Vector4::new(n[0], n[1], n[2], 1.);
                let e = m.map(|m| (m[0] * w.x + m[1] * w.y + m[2] * w.z + m[3]).dot(w));
                // The brightest face is the measure, in the dark below nobody sees a tenth.
                for (k, (e, s)) in e.into_iter().zip(soll).enumerate() {
                    assert!((e - s).abs() < 0.08 * soll[k].max(if tag > 0. { 0.9 } else { 0.4 }), "{n:?} {e} {s}");
                }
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
