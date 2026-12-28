use godot::classes::{
    ArrayMesh, Camera3D, DirectionalLight3D, Environment, MeshInstance3D, RenderingServer, ShaderMaterial, WorldEnvironment, directional_light_3d::ShadowMode, environment as env,
    geometry_instance_3d::ShadowCastingSetting, light_3d::Param, mesh, rendering_server::GlobalShaderParameterType as Typ,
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
/// Weather set by hand for a picture. What is None the clock decides.
#[derive(Debug, Default, Copy, Clone)]
pub struct Zwang {
    pub wind: Option<[f32; 2]>,
    pub nebel: Option<f32>,
    /// What lies, and what falls.
    pub schnee: Option<(f32, f32)>,
    /// The hour the sky shows, while the village lives on in its own.
    pub stunde: Option<f32>,
}
pub struct Licht {
    pub zwang: Zwang,
    /// Godot lays its haze over everything behind the valley in a pass of its own, to compare.
    immer: bool,
    /// How much of the clear distance of a fine day there is, 0 only to measure what it costs.
    luftig: f32,
    pub wetter: Wetter,
    pub niederschlag: f32,
    pub(crate) tag: f32,
    /// How far the shadows reach.
    weit: f32,
    hoehe: f32,
    blick: f32,
    pub streulicht: Vector3,
    pub strahl: Vector3,
    pub richtung: Vector3,
    zeit: Option<f64>,
    /// The moment sun, moon and stars were last put in their places for.
    lauf: Option<f64>,
    raster: Raster,
    /// Only to measure: so many seconds later for the sky than for everything else.
    pub(crate) voraus: f64,
    /// How soft the edge of a shadow is in clear air, in points of its map.
    pub(crate) weich: f32,
    /// The weather of this moment stays, whatever the sun does: the clock, its hour and its year.
    haelt: Option<(f64, f64, f32)>,
    licht: Gd<DirectionalLight3D>,
    luft: Gd<Environment>,
    kuppel: Gd<MeshInstance3D>,
    bogen: Gd<MeshInstance3D>,
    /// The curve every picture goes through, and the daylight it was drawn for.
    ton: Gd<godot::classes::Gradient>,
    getont: f32,
    himmel: Flaechenlicht,
    blitzt: bool,
}

/// The points of the shadow maps, as a grid that turns with the sun about the middle of the valley. Fifty metres from there it runs over
/// the ground ten times as fast as the shadow of a man moves, and every edge crawls. So the light is turned about its own axis and
/// leans by a hair, just so much that the grid moves on by whole points where one looks: there nothing can be seen of it.
#[derive(Default)]
struct Raster {
    /// Holds here until the eye has gone well away. Then everything on the screen moves anyway.
    ort: Vector3,
    /// Where that spot lay in the first map when it was chosen, so the light stands true at first.
    lage: Option<Vector2>,
    /// The step of the far map, twice that of the near one.
    masche: f32,
    /// Only to compare: lets it run.
    los: bool,
    fuer: (f32, f32, i32),
}
/// How many points the map of the shadows has each way. The settings change it.
pub static KARTE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(4096);
impl Raster {
    /// `schraeg`: how far the corner of the picture lies off its middle, one metre ahead. Where the near map has to end, if that changed.
    fn ankere(&mut self, mitte: Vector3, weit: f32, schraeg: f32, nah: f32, fern: f32) -> Option<f32> {
        if self.ort.distance_to(mitte) > weit * 0.4 {
            (self.ort, self.lage) = (mitte, None);
        }
        let punkte = KARTE.load(std::sync::atomic::Ordering::Relaxed);
        if self.fuer == (schraeg, fern, punkte) {
            return None;
        }
        self.fuer = (schraeg, fern, punkte);
        // As Godot does it: a ball around a piece of what the camera sees, and a grid of two points of its map.
        let kugel = |von: f32, bis: f32| (bis * schraeg).hypot((bis - von) * 0.5);
        let (mut a, mut b) = (0.1, 0.9);
        for _ in 0..24 {
            let m = (a + b) * 0.5;
            let grenze = nah + m * (fern - nah);
            if kugel(grenze, fern) > 2. * kugel(nah, grenze) { a = m } else { b = m }
        }
        self.masche = kugel(nah + a * (fern - nah), fern) * 4. / (punkte - 2) as f32;
        self.lage = None;
        Some(a)
    }
    /// The way the light stands. It shines along -Z.
    fn halte(&mut self, richtung: Vector3) -> Basis {
        let quer = Vector3::UP.cross(richtung).normalized();
        let b = Basis::from_cols(quer, richtung.cross(quer), richtung);
        let q = b.transposed() * self.ort;
        let flach = Vector2::new(q.x, q.y);
        let lage = *self.lage.get_or_insert(flach);
        let weg = flach - lage;
        // Near the middle of the valley the grid hardly moves, and leaning would have to reach too far.
        let zu = (((weg / self.masche.max(1e-3)).round() * self.masche) - weg) * stufe(5., 15., q.length());
        let n = flach.length();
        let hin = if n > 1e-3 { flach / n } else { Vector2::RIGHT };
        let (laengs, seit) = (zu.dot(hin), zu.dot(Vector2::new(-hin.y, hin.x)));
        // Sideways the least turn does, most of it about its own axis when the sun stands across. Outwards it has to lean; across from the
        // sun that would be too much, but there the grid stands nearly still.
        let teiler = q.length_squared().max(1.);
        let neigt = hin * (laengs * stufe(4., 10., q.z.abs()) / if q.z.abs() > 1. { q.z } else { 1. }) + Vector2::new(-hin.y, hin.x) * (seit * q.z / teiler);
        let w = Vector3::new(neigt.y, -neigt.x, -seit * n / teiler);
        let l = w.length();
        if l > 1e-9 && !self.los { b * Basis::from_axis_angle(w / l, l) } else { b }
    }
}

#[test]
fn raster_rueckt_um_ganze_maschen() {
    let ort = Vector3::new(-80., 0., 40.);
    let mut r = Raster { ort, masche: 0.05, ..Default::default() };
    let mut vorher: Option<Vector2> = None;
    for i in 0..4000 {
        let d = Gestirne::um(regeln::TAG as f64 * 0.32 + i as f64 / 60., 0.).richtung;
        let b = r.halte(d);
        assert!(b.col_c().angle_to(d) < 0.006, "leans {}", b.col_c().angle_to(d));
        let q = b.transposed() * ort;
        let q = Vector2::new(q.x, q.y);
        if let Some(v) = vorher.filter(|_| (b.transposed() * ort).z.abs() > 10.) {
            let s = (q - v) / 0.05;
            assert!((s - s.round()).length() < 0.02, "{i}: {s}");
        }
        vorher = Some(q);
    }
}

fn stand(welt: &Welt) -> (f64, f64, f32) {
    (welt.uhr(), welt.uhr() / regeln::TAG as f64 * 24., welt.jahresgang())
}
fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn wetter(himmel: wetter::Himmel, t: f64, jahr: f32, hoch: f32, morgen: bool) -> (Wetter, f32) {
    // The rules know the weather too: mud slows people down.
    let (regen, nass, winter) = (himmel.front(t), himmel.feucht(t), wetter::winter(jahr));
    let nebel = if morgen { stufe(-0.4, 0.01, hoch) * stufe(0.56, 0.02, hoch) } else { 0. };
    let wind = crate::wind::weht(himmel, t);
    // Mist needs still air. What a front brings along is haze of another kind.
    let nebel = nebel * stufe(1.3, 0.8, wind[0].hypot(wind[1]));
    (
        Wetter {
            regen: regen * (1. - winter),
            schnee: winter,
            // Rain is grey, falling snow is bright: the air between stays far clearer.
            nebel: nebel * (0.5 * himmel.nebel(t)).min(if t < 24. { 0.2 } else { 1. }) + regen * (0.22 - 0.14 * winter),
            wind,
            nass: nass * (1. - winter),
        },
        regen * winter,
    )
}

/// Where moon and stars are. `nacht` runs from sunset to sunrise, `kurz` from -1 on the longest day to 1 on the shortest.
/// Some days before it is full the moon stands in the south as soon as it gets dark, and in the west before dawn;
/// in winter it climbs higher than in summer.
fn mondbahn(nacht: f32, kurz: f32) -> Vector3 {
    let (hoch, ost) = (PI * 0.46.lerp(0.96, nacht)).sin_cos();
    Vector3::new(ost, 0.42 + 0.20 * hoch + 0.10 * kurz, 0.16 + 0.55 * hoch).normalized()
}
/// Where sun and moon stand at a time, and what the light takes from that.
struct Gestirne {
    h: f32,
    /// How high the sun is on its arc, below nought at night.
    hoch: f32,
    /// Hours since sunrise or until sunset, whichever is less. Twilight goes by it, so it lasts as long in every season.
    rand: f32,
    warm: f32,
    morgen: f32,
    /// 0 the light comes from the moon, 1 from the sun.
    wechsel: f32,
    sonnenort: Vector3,
    mondbahn: Vector3,
    /// Where the light comes from.
    richtung: Vector3,
}
impl Gestirne {
    fn um(zeit: f64, winter: f32) -> Self {
        let (auf, ab) = regeln::welt::sonne_am(regeln::welt::jahresgang_um(zeit));
        let h = regeln::welt::stunde_um(zeit);
        let winkel = if h < auf || h > ab { PI * (1. + (h - ab).rem_euclid(24.) / (24. + auf - ab)) } else { PI * (h - auf) / (ab - auf) };
        let (hoch, ost) = winkel.sin_cos();
        let rand = (h - auf).min(ab - h);
        let warm = stufe(0.68, 0.09, hoch);
        let morgen = stufe(0.24, 0.75, ost);
        let kurz = (19.8 - ab).clamp(-1., 1.);
        // The summer sun sets north of due west. In the morning it stays south of east, on the fronts one looks at.
        let nord = 0.85 * warm * (1. - morgen) * (1. - winter);
        let bahn = |hoch: f32| Vector3::new(ost, hoch * (0.80 - 0.21 * winter), 0.58 + 0.24 * winter - nord).normalized();
        // The light never comes quite as flat as the sun itself: shadows would run over the whole valley.
        let (sonnenbahn, sonnenort) = (bahn(hoch.max(0.145)), bahn(hoch));
        let nacht = if h < auf {
            (h + 24. - ab) / (24. + auf - ab)
        } else if h > ab {
            (h - ab) / (24. + auf - ab)
        } else {
            f32::from(h < 12.)
        };
        let mondbahn = mondbahn(nacht, kurz);
        let wechsel = stufe(-0.79, -0.5, rand);
        Self { h, hoch, rand, warm, morgen, wechsel, sonnenort, mondbahn, richtung: mondbahn.slerp(sonnenbahn, wechsel) }
    }
}
/// How much of the sky is covered: heaps of cloud on a fine day, more on some days than on others. They gather before a front and break up behind it.
fn bewoelkt(himmel: wetter::Himmel, t: f64) -> f32 {
    let front = himmel.front(t).max(0.65 * himmel.front(t + 1.5)).max(0.7 * himmel.front(t - 0.8));
    let t = (t + himmel.versatz()) as f32;
    let schoen = 0.36 + 0.15 * (t * 0.211).sin() + 0.11 * (t * 0.083 + 2.).sin();
    schoen + (1. - schoen) * front
}

fn scheinstufen(luft: &mut Gd<Environment>, ab: usize) {
    (0..7).for_each(|i| luft.set_glow_level(i as i32, [0.8, 0.4, 0.1].get(usize::wrapping_sub(i, ab)).copied().unwrap_or(0.)));
}

/// Nothing behind everything, not even haze. A plain colour or Godot's own sky would be painted in a pass of its own after everything solid.
/// Nobody ever starts a camera feed, so there is none to show.
const LEER: env::BgMode = env::BgMode::CAMERA_FEED;
/// As far as one could draw back over the first valleys. Up to here the haze goes by the height alone.
const HOCH: f32 = 195.;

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

/// Two rims of a ring, regenbogen.gdshader puts it across from the sun.
fn regenbogen() -> Gd<MeshInstance3D> {
    const TEILE: i32 = 96;
    let ecken: Vec<_> = (0..=TEILE).flat_map(|i| [0., 1.].map(|y| Vector3::new(i as f32 / TEILE as f32 * 2. * PI, y, 0.))).collect();
    let mut felder = VarArray::new();
    felder.resize(mesh::ArrayType::MAX.ord() as usize, &Variant::nil());
    felder.set(mesh::ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(ecken).to_variant());
    let mut netz = ArrayMesh::new_gd();
    netz.add_surface_from_arrays(mesh::PrimitiveType::TRIANGLE_STRIP, &felder);
    let mut k = MeshInstance3D::new_alloc();
    k.set_mesh(&netz);
    k.set_material_override(&crate::stoff("regenbogen", &[]));
    k.set_custom_aabb(Aabb::new(Vector3::ONE * -5000., Vector3::ONE * 10000.));
    k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    k.set_visible(false);
    k
}

/// How clearly the bow stands: the shower has just moved on, everything drips, and the sun is out but not high.
fn bogenkraft(w: &Wetter, tag: f32, sonne: f32) -> f32 {
    stufe(0.5, 0.08, w.regen) * stufe(0.35, 0.7, w.nass - w.regen) * stufe(0.6, 1., tag) * stufe(0.03, 0.12, sonne) * stufe(0.64, 0.5, sonne)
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
            "windweg",
            "jahresgang",
            "tageslicht",
            "sonnenlicht",
            "flocken",
            "gluehen",
            "kantenlicht",
            "talton",
            "wiesenlicht",
            "himmel_r",
            "himmel_g",
            "himmel_b",
            "dunst",
            "dunstfarbe",
            "dunstsonne",
            "lampen",
            "lampenkarte",
            "lampenzahl",
            "vorabtiefe",
            "vorabnormalen",
            "vorabbild",
            "vorabschatten",
            "vorabkanten",
            "landweite",
            "landecke",
            "seitentafel",
            "strichton",
            "strichart",
            "seitenmass",
        ] {
            if !godot::classes::ProjectSettings::singleton().has_setting(&format!("shader_globals/{name}")) {
                let (typ, wert) = match name {
                    "landweite" => (Typ::FLOAT, 256f32.to_variant()),
                    "landecke" => (Typ::VEC2, Vector2::new(-128., -128.).to_variant()),
                    "gluehen" | "kantenlicht" | "wiesenlicht" => (Typ::FLOAT, 1f32.to_variant()),
                    "talton" => (Typ::VEC4, Vector4::new(1., 1., 1., 0.).to_variant()),
                    "wind" | "windweg" | "seitenmass" => (Typ::VEC2, Vector2::ZERO.to_variant()),
                    "sonnenlicht" => (Typ::VEC3, Vector3::UP.to_variant()),
                    "himmel_r" | "himmel_g" | "himmel_b" => (Typ::MAT4, Projection::IDENTITY.to_variant()),
                    "dunst" => (Typ::VEC4, Vector4::new(1e6, 2e6, 1., 0.).to_variant()),
                    "lampen" | "lampenkarte" | "vorabtiefe" | "vorabnormalen" | "vorabbild" | "vorabschatten" | "vorabkanten" | "seitentafel" | "strichton" | "strichart" => {
                        (Typ::SAMPLER2D, Variant::nil())
                    }
                    "dunstfarbe" | "dunstsonne" => (Typ::VEC3, Vector3::ZERO.to_variant()),
                    _ => (Typ::FLOAT, 0f32.to_variant()),
                };
                rs.global_shader_parameter_add(name, typ, &wert);
            }
        }
    });
}
impl Licht {
    /// How much the ground has to be ready for. 0: everything, 1: neither snow nor rain, and what fell has dried off, 2: broad day as well, when no lamp shows on it.
    pub fn schnitt(&self) -> usize {
        match self.niederschlag.max(self.wetter.schnee) < 0.002 && self.wetter.nass < 0.01 {
            false => 0,
            true => 1 + (self.tag > 0.999) as usize,
        }
    }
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
        crate::fugen::kraft(&mut luft, 2.2);
        luft.set_glow_enabled(true);
        // Nobody sees the finer enlargement of something that blurred, and it costs a third of the last step.
        rs.environment_glow_set_use_bicubic_upscale(false);
        // Godot's own strengths, one step up: vorab.rs lays the pictures out one step smaller.
        scheinstufen(&mut luft, 0);
        luft.set_glow_blend_mode(env::GlowBlendMode::SOFTLIGHT);
        luft.set_glow_intensity(0.5);
        luft.set_glow_bloom(0.18);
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
        if let Some(r) = crate::ruhe::haken() {
            alle.push(&r);
        }
        haken.set_compositor_effects(&alle);
        himmel.set_compositor(&haken);
        eltern.add_child(&himmel);
        let kuppel = himmel_flaeche();
        eltern.add_child(&kuppel);
        let bogen = regenbogen();
        eltern.add_child(&bogen);
        let mut licht = DirectionalLight3D::new_alloc();
        licht.set_shadow(true);
        licht.set_shadow_mode(ShadowMode::PARALLEL_2_SPLITS);
        licht.set_param(Param::SHADOW_MAX_DISTANCE, 78.);
        // No blending between the two maps: Godot then looks up both at every point of the picture, not only along the seam.
        licht.set_param(Param::SHADOW_NORMAL_BIAS, 1.3);
        licht.set_param(Param::SHADOW_SPLIT_1_OFFSET, 0.39);
        eltern.add_child(&licht);
        let mut s = Self {
            zwang: Zwang::default(),
            immer: false,
            luftig: 1.,
            ton,
            getont: 1.,
            kuppel,
            bogen,
            zeit: None,
            lauf: None,
            raster: Default::default(),
            voraus: 0.,
            weich: 1.6,
            haelt: None,
            streulicht: Vector3::ZERO,
            strahl: Vector3::ZERO,
            richtung: Vector3::UP,
            niederschlag: 0.,
            tag: 0.,
            weit: 78.,
            hoehe: 0.,
            blick: 0.,
            wetter: Wetter::default(),
            licht,
            luft,
            himmel: Default::default(),
            blitzt: false,
        };
        s.zeige(welt, welt.uhr(), 0., 0.);
        s
    }
    /// Switches a part of the light, to see what it is worth and what it costs.
    pub fn schalte(&mut self, name: &str, an: bool) {
        match name {
            "x_ssao" => crate::fugen::schalte(an),
            "x_glow" => self.luft.set_glow_enabled(an),
            "x_kuppel" => self.immer = an,
            "x_luftig" => self.luftig = an as u8 as f32,
            // As Godot lays it out; seen as soon as the smoothing changes.
            "x_gross" => {
                crate::vorab::GROSS.store(an, std::sync::atomic::Ordering::Relaxed);
                scheinstufen(&mut self.luft, an as usize);
            }
            "x_schatten" => self.licht.set_shadow(an),
            "x_kanten" => RenderingServer::singleton().global_shader_parameter_set("kantenlicht", &(an as u8 as f32).to_variant()),
            _ => (),
        }
    }
    /// Lightning from there, as bright as this: it reaches every face that looks towards it.
    pub fn blitz(&mut self, woher: Vector3, hell: Vector3) {
        if hell != Vector3::ZERO || self.blitzt {
            self.am_himmel("blitz", hell);
            self.am_himmel("blitz_woher", woher);
            let mut m = self.himmel;
            // A little more on all sides: it is so bright that the dip of the curve beside it would eat up all other light.
            dazu(&mut m, woher, hell, [0.134, 1. / 4., 15. / 32.]);
            gib(&m);
            self.blitzt = hell != Vector3::ZERO;
        }
    }
    pub(crate) fn raster(&mut self, an: bool) {
        self.raster.los = !an;
    }
    pub(crate) fn abstand(&mut self, wert: f32) {
        self.licht.set_param(Param::SHADOW_NORMAL_BIAS, wert);
    }
    pub fn nochmal(&mut self) {
        (self.zeit, self.lauf) = (None, None);
    }
    /// From above the hills around the valley fill the whole picture: as long as the two upper corners hit the ground on this side of
    /// their far rim there is no sky to paint.
    pub fn himmel(&mut self, kamera: &Gd<Camera3D>, land: crate::karte::Gegend) {
        let (o, b) = (kamera.get_global_position(), kamera.get_global_basis());
        let groesse = kamera.get_viewport().map_or(Vector2::ONE, |v| v.get_visible_rect().size);
        let hoch = (kamera.get_fov() * 0.5).to_radians().tan();
        let breit = hoch * groesse.x / groesse.y.max(1.);
        let nur_land = [-1., 1.].iter().all(|s| {
            let v = b.col_b() * hoch + b.col_a() * (breit * s) - b.col_c();
            let weit = (o.y + 5.) / -v.y;
            v.y < -0.01 && weit < kamera.get_far() - 20. && land.jenseits([o.x + v.x * weit, o.z + v.z * weit]) < 307.
        });
        if self.kuppel.is_visible() == nur_land {
            self.kuppel.set_visible(!nur_land);
        }
        let wie = if self.immer { env::BgMode::COLOR } else { LEER };
        if self.luft.get_background() != wie {
            self.luft.set_background(wie);
        }
    }
    fn am_himmel(&mut self, name: &str, wert: impl ToGodot) {
        if let Some(mut m) = self.kuppel.get_material_override().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            m.set_shader_parameter(name, &wert.to_variant());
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
        self.haelt.map_or(welt.uhr(), |h| h.0)
    }
    /// The same day at the hour that is wanted, if one is.
    fn himmelszeit(&self, zeit: f64) -> f64 {
        const TAG: f64 = regeln::TAG as f64;
        self.zwang.stunde.map_or(zeit, |h| ((zeit / TAG).floor() + h as f64 / 24.) * TAG)
    }
    /// `zeit` is where this picture stands between two steps of the rules. Sun, moon and stars go by it in every picture: the grid of the
    /// shadows turns with them, and ten jumps a second can be seen along every edge. Colours and haze change too slowly for that.
    /// `blick`: how far off lies what is looked at.
    pub fn zeige(&mut self, welt: &Welt, zeit: f64, hoehe: f32, blick: f32) {
        self.wetter_und_farben(welt, hoehe, blick);
        let zeit = self.himmelszeit(zeit + self.voraus);
        if self.lauf == Some(zeit) {
            return;
        }
        self.lauf = Some(zeit);
        let g = Gestirne::um(zeit, self.wetter.schnee);
        self.richtung = g.richtung;
        self.licht.set_basis(self.raster.halte(g.richtung));
        RenderingServer::singleton().global_shader_parameter_set("sonnenlicht", &g.richtung.to_variant());
        self.am_himmel("sonne", g.sonnenort);
        self.am_himmel("mond", g.mondbahn);
        // The stars turn about the pole, once in a day.
        self.am_himmel("sternzelt", Basis::from_axis_angle(Vector3::new(0., 0.77, -0.64).normalized(), g.h * PI / 12.));
    }
    /// Tells the grid of the shadows where one looks and how large its points are.
    pub fn ankere(&mut self, kamera: &Gd<Camera3D>, boden: f32) {
        let groesse = kamera.get_viewport().map_or(Vector2::ONE, |v| v.get_visible_rect().size);
        let schraeg = (kamera.get_fov() * 0.5).to_radians().tan() * Vector2::new(groesse.x / groesse.y.max(1.), 1.).length();
        let (o, vor) = (kamera.get_global_position(), -kamera.get_global_basis().col_c());
        let weit = ((o.y - boden).max(1.) / (-vor.y).max(0.02)).min(self.weit * 0.6);
        if let Some(teilung) = self.raster.ankere(o + vor * weit, weit, schraeg, kamera.get_near(), self.weit) {
            self.licht.set_param(Param::SHADOW_SPLIT_1_OFFSET, teilung);
            self.lauf = None;
        }
    }
    fn wetter_und_farben(&mut self, welt: &Welt, hoehe: f32, blick: f32) {
        // From high up everything in sight still throws its shadow, close by they stay sharp.
        let weit = (78. + ((hoehe - 14.) * 3.4).clamp(0., 170.)).max(hoehe * 1.55);
        if (weit - self.weit).abs() > 0.5 {
            self.weit = weit;
            self.licht.set_param(Param::SHADOW_MAX_DISTANCE, weit);
        }
        // In a pause the haze still follows whoever rises.
        if self.zeit == Some(welt.uhr()) && (hoehe - self.hoehe).abs() < 0.5 && (blick - self.blick).abs() < 0.5 {
            return;
        }
        self.hoehe = hoehe;
        self.blick = blick;
        self.zeit = Some(welt.uhr());
        let uhr = self.himmelszeit(welt.uhr());
        let g = Gestirne::um(uhr, self.wetter.schnee);
        let (h, hoch) = (g.h, g.hoch);
        let (_, t, jahr) = self.haelt.unwrap_or_else(|| stand(welt));
        let (mut w, mut flocken) = wetter(welt.himmel(), t, jahr, hoch, h < 12.);
        w.wind = self.zwang.wind.unwrap_or(w.wind);
        w.nebel = self.zwang.nebel.unwrap_or(w.nebel);
        (w.schnee, flocken) = self.zwang.schnee.unwrap_or((w.schnee, flocken));
        self.wetter = w;
        self.niederschlag = w.regen + flocken;
        let g = Gestirne::um(uhr, w.schnee);
        let Gestirne { rand, warm, morgen, wechsel, richtung, .. } = g;
        let tag = stufe(-1.03, 0.76, rand);
        self.tag = tag;
        let mond = stufe(-0.65, -1.05, rand);
        let westen = stufe(-0.64, -0.34, rand) * stufe(0.76, 0.02, rand);
        let winter = w.schnee;
        let nachglut = ((rand + 7.25) / 6.7).clamp(0., 1.);
        let wolken = w.regen + flocken;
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

        let farbe = |v: Vector3| Color::from_rgb(v.x, v.y, v.z).linear_to_srgb();
        let v = Vector3::new;
        let gold = v(1., 0.45, 0.13).lerp(v(1., 0.68, 0.36), morgen);
        let sonne = v(1., 0.83, 0.60).lerp(v(1., 0.915, 0.840), winter).lerp(gold, warm);
        // What comes through the clouds has lost its gold.
        let truebe = wolken.clamp(0., 1.);
        let ton = v(0.50, 0.66, 1.).lerp(sonne.lerp(v(0.80, 0.88, 0.95), 0.75 * truebe), wechsel);
        let staerke = 3.1 + (1.18 + 0.66 * morgen) * warm - 0.80 * winter * (1. - warm);
        let energie = (staerke * stufe(-0.14, 0.78, rand) + 1.23 * westen + (0.73 + 0.12 * nachglut) * mond) * (1. - (0.75 - 0.28 * warm - 0.12 * winter * (1. - warm)) * wolken);
        // Under clouds the light comes from everywhere: shadows go pale and lose their edge.
        self.licht.set_param(Param::SHADOW_BLUR, self.weich + 0.32 * mond + 1.1 * truebe);
        self.licht.set_param(Param::SHADOW_OPACITY, 1. - 0.82 * truebe);
        self.strahl = ton * energie;
        self.licht.set_color(farbe(ton));
        self.licht.set_param(Param::ENERGY, energie);
        // The bright sky and the ground across from the sun, so that no wall drowns in its own shade: it throws none itself and goes into
        // the skylight below.
        let flach = Vector3::new(-richtung.x, 0., -richtung.z).normalized_or_zero();
        let gegenrichtung = (flach + Vector3::UP * 0.42).normalized();
        let gegenton = v(0.55, 0.7, 1.).lerp(v(0.72, 0.50, 0.62), warm * tag);
        let gegenkraft = (0.78 * tag + 0.2 * mond) * (1. - 0.4 * wolken);
        // Keep skylight between the two direct light sources.
        let nacht = v(0.076, 0.101, 0.198) * (1. + 0.20 * nachglut + 0.32 * w.nass + 0.24 * wolken);
        let blau = v(0.300, 0.350, 0.500).lerp(v(0.330, 0.440, 0.620), morgen) * (1.09 + 0.31 * stufe(-0.38, 0.66, rand)) * (1. + (0.38 + 0.22 * tag) * w.nass);
        let mittag = v(0.295, 0.355, 0.475).lerp(v(0.350, 0.390, 0.490), winter) * (1. + 0.75 * w.regen + 0.42 * flocken);
        let ausklang = stufe(-1.15, -0.21, rand);
        // A low sun takes the blue out of the whole sky.
        let gelb = v(1., 0.95, 0.86).lerp(v(0.95, 0.85, 0.76), morgen);
        let licht = nacht.lerp(blau, ausklang).lerp(mittag, stufe(-0.02, 2.02, rand)) * Vector3::ONE.lerp(gelb, warm * tag);
        let luft = &mut self.luft;
        luft.set_adjustment_saturation((0.96 - 0.26 * w.regen - 0.17 * flocken).lerp(1., 1. - tag));
        luft.set_adjustment_contrast(1.12.lerp(1.02, 1. - tag));
        luft.set_ambient_light_color(farbe(licht));
        // Cool from above, warm back from the ground.
        let grau = licht.dot(v(0.3, 0.55, 0.15));
        let erde = v(1.12, 0.95, 0.66).lerp(v(0.95, 1., 1.1), winter).lerp(v(0.7, 0.9, 1.3), 1. - tag) * grau;
        let strahlt = ton * energie * 0.3 * (1. - 0.55 * wolken);
        let himmel = Himmel { oben: licht * 1.7, rand: licht, unten: erde * 0.40, schein: strahlt * 0.8, sonne: richtung };
        self.himmel = himmel.auf_flaechen();
        gerichtet(&mut self.himmel, gegenrichtung, gegenton * gegenkraft);
        gib(&self.himmel);
        self.streulicht = licht;
        let bogen = bogenkraft(&w, tag, richtung.y);
        self.bogen.set_visible(bogen > 0.01);
        if bogen > 0.01
            && let Some(mut m) = self.bogen.get_material_override().and_then(|m| m.try_cast::<ShaderMaterial>().ok())
        {
            m.set_shader_parameter("kraft", &bogen.to_variant());
        }
        luft.set_tonemap_exposure(1.05 + 0.06 * tag);
        if (self.getont - tag).abs() > 0.02 || (self.getont != tag && (tag == 0. || tag == 1.)) {
            self.getont = tag;
            tonung(&mut self.ton, tag);
        }
        let blau = v(0.034, 0.055, 0.130).lerp(v(0.50, 0.65, 0.78).lerp(v(0.98, 0.52, 0.27), warm * (0.77 - 0.35 * morgen)), tag);
        // Only where the picture is not yet painted while it is mirrored: leaves come after the water. Black as `LEER` leaves it.
        luft.set_bg_color(Color::BLACK);
        let abend = warm * (1. - morgen) * tag * (1. - winter);
        // In the rain the far side of the village goes under in grey.
        let dunstfarbe =
            blau.lerp(v(0.45, 0.511, 0.55), abend).lerp(v(0.36, 0.42, 0.46) * (0.08 + 0.92 * tag), 0.8 * w.regen).lerp(v(0.52, 0.57, 0.63) * (0.07 + 0.93 * tag), 0.85 * flocken);
        let streut = 0.13 * tag + 0.11 * abend;
        luft.set_fog_light_color(farbe(dunstfarbe));
        luft.set_fog_sun_scatter(streut);
        let dunst = morgen * stufe(-0.65, 0.05, rand) * stufe(2.85, 0., rand);
        // Mist and the grey of the rain lie in the valley: whoever looks from above sees through them.
        let drueber = hoehe.clamp(0., 90.) * (w.nebel * 1.5 + dunst * 0.5 + w.regen * 0.7);
        // From above the picture nothing but valley lies in it: the haze begins behind what is looked at.
        // Beyond the height of a whole town it moves away with the look itself, however flat that falls.
        let darueber = (blick - HOCH).max(0.);
        let fern = (hoehe * (HOCH / blick.max(HOCH)) - 70.).max(0.) + darueber * 0.85;
        // By day wood, lake and rock behind the village step back a little for whoever looks from high up. It sets in so softly that the
        // roofs stay clear.
        let luftig = self.luftig * tag * stufe(28., 50., hoehe) * (1. - w.regen) * (1. - w.nebel);
        rs.global_shader_parameter_set("wiesenlicht", &(1. + 0.18 * luftig).to_variant());
        let von = 96. + 13. * abend - 72. * w.nebel - 12. * dunst - 62. * w.regen - 25. * luftig + drueber * 0.53 + fern * 1.15;
        let bis = 560. - 40. * abend - 270. * w.nebel - 30. * dunst - 370. * w.regen + drueber * 1.6 + fern * 1.6;
        let (bogen, dicht) = (1.05 - w.nebel * 0.30 + luftig * 0.20, 0.88);
        luft.set_fog_depth_begin(von);
        luft.set_fog_depth_end(bis);
        luft.set_fog_depth_curve(bogen);
        luft.set_fog_density(dicht);
        // The same haze for the shaders that reckon it themselves, see luftlicht.gdshaderinc.
        rs.global_shader_parameter_set("dunst", &Vector4::new(von, bis, bogen, dicht).to_variant());
        for (name, wert) in [("dunstfarbe", dunstfarbe), ("dunstsonne", ton * energie * PI * streut)] {
            rs.global_shader_parameter_set(name, &wert.to_variant());
        }
        self.am_himmel("dunst", 0.12 + 0.5 * w.nebel);
        self.am_himmel("wolken", bewoelkt(welt.himmel(), t).max(truebe));
        self.am_himmel("truebe", truebe);
    }
}

/// What a face gets, whichever way it looks: one matrix each for red, green and blue, see [`Himmel::auf_flaechen`].
type Flaechenlicht = [[Vector4; 4]; 3];

/// The sky that lights the shade: overhead, along the rim, what the ground throws back, and the brighter half where sun or moon stands.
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
    fn auf_flaechen(&self) -> Flaechenlicht {
        const N: i32 = 400;
        // Even, linear and square share in spherical harmonics: a matt face gathers 1, 2/3 and 1/4 of them. Written out for one direction
        // that is 4 · max(cos, 0) = 3/8 + 2 cos + 15/8 cos², where the matrix holds the linear part twice.
        const ANTEILE: [f32; 3] = [3. / 8., 1., 15. / 8.];
        let mut m = Flaechenlicht::default();
        for i in 0..N {
            let y = 1. - (2 * i + 1) as f32 / N as f32;
            let (s, c) = (i as f32 * 2.399963).sin_cos();
            let r = (1. - y * y).sqrt();
            let d = Vector3::new(r * c, y, r * s);
            dazu(&mut m, d, self.farbe(d) / N as f32, ANTEILE);
        }
        m
    }
}
fn dazu(m: &mut Flaechenlicht, d: Vector3, l: Vector3, [gleich, gerade, hohl]: [f32; 3]) {
    for (m, l) in m.iter_mut().zip([l.x, l.y, l.z]) {
        for (spalte, k) in m.iter_mut().zip([d.x, d.y, d.z]) {
            *spalte += Vector4::new(d.x * hohl * k, d.y * hohl * k, d.z * hohl * k, gerade * k) * l;
        }
        m[3] += Vector4::new(d.x * gerade, d.y * gerade, d.z * gerade, gleich) * l;
    }
}
/// A light from far away that throws no shadow: in here it costs nothing for each point.
fn gerichtet(m: &mut Flaechenlicht, woher: Vector3, l: Vector3) {
    dazu(m, woher, l, [3. / 32., 1. / 4., 15. / 32.]);
}
fn gib(m: &Flaechenlicht) {
    let mut rs = RenderingServer::singleton();
    // The lower half laid over the upper one: nine products in place of twenty.
    let halb = |m: &[Vector4; 4]| {
        let z = |i: usize, k: usize| m[i].to_array()[k] * if i == k { 1. } else { 2. };
        [Vector4::new(z(0, 0), z(0, 1), z(0, 2), z(0, 3)), Vector4::new(0., z(1, 1), z(1, 2), z(1, 3)), Vector4::new(0., 0., z(2, 2), z(2, 3)), Vector4::new(0., 0., 0., z(3, 3))]
    };
    for (name, m) in ["himmel_r", "himmel_g", "himmel_b"].into_iter().zip(m) {
        rs.global_shader_parameter_set(name, &Projection { cols: halb(m) }.to_variant());
    }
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
    const H: wetter::Himmel = wetter::Himmel(1);
    #[test]
    fn wetter_bleibt_im_bereich() {
        for i in 0..9600 {
            let t = i as f64 / 10.;
            let jahr = (t / (24. * regeln::JAHRESZEIT as f64 * 4.)).fract() as f32;
            let (w, f) = wetter(H, t, jahr, 0.07, true);
            assert_eq!(wetter(H, t, jahr, 0.07, true), (w, f));
            for x in [w.nebel, w.schnee, w.nass, w.regen, w.regen + f] {
                assert!((0.0..=1.0).contains(&x));
            }
        }
    }

    /// The matrices against the sum over the whole sky: what a matt face gathers, for a day and a night.
    #[test]
    fn himmelslicht_stimmt() {
        let v = Vector3::new;
        let mittag = Himmel { oben: v(0.54, 0.639, 0.828), rand: v(0.3, 0.355, 0.46), unten: v(0.143, 0.121, 0.084), schein: v(1.116, 0.954, 0.67), sonne: v(0.049, 0.859, 0.509) };
        let nacht =
            Himmel { oben: v(0.175, 0.232, 0.452), rand: v(0.097, 0.129, 0.251), unten: v(0.035, 0.045, 0.064), schein: v(0.137, 0.181, 0.275), sonne: v(-0.702, 0.59, -0.398) };
        const N: i32 = 4000;
        let kugel = |i: i32| {
            let y = 1. - (2 * i + 1) as f32 / N as f32;
            let (s, c) = (i as f32 * 2.399963).sin_cos();
            Vector3::new((1. - y * y).sqrt() * c, y, (1. - y * y).sqrt() * s)
        };
        // The weak light against the sun and against the moon, as strong as they get.
        let gegen = v(0.55, 0.7, 1.);
        for (himmel, gegen) in [(mittag, gegen * 0.78), (nacht, gegen * 0.2)] {
            let gegen = (gegen, v(-0.3, 0.4, -0.866).normalized());
            let mut m = himmel.auf_flaechen();
            gerichtet(&mut m, gegen.1, gegen.0);
            let hellste = himmel.oben.x + himmel.schein.x;
            for n in (0..N).step_by(97).map(kugel) {
                let soll = (0..N).map(kugel).fold(gegen.0 * n.dot(gegen.1).max(0.), |s, d| s + himmel.farbe(d) * 4. * n.dot(d).max(0.) / N as f32);
                let w = Vector4::new(n.x, n.y, n.z, 1.);
                for (m, soll) in m.iter().zip([soll.x, soll.y, soll.z]) {
                    let e = (m[0] * w.x + m[1] * w.y + m[2] * w.z + m[3]).dot(w);
                    assert!((e - soll).abs() < 0.09 * hellste.max(0.5), "{n:?} {e} {soll}");
                }
            }
        }
    }

    /// It stands well over the hills all night, wanders from the south to the west, and never where the sun has just gone down.
    #[test]
    fn mond_wandert_ueber_sueden_nach_westen() {
        for kurz in [-1., 0., 1.] {
            let bahn: Vec<_> = (0..=20).map(|i| mondbahn(i as f32 / 20., kurz)).collect();
            assert!(bahn.iter().all(|m| (0.3..0.8).contains(&m.y) && m.z > 0.));
            assert!(bahn.windows(2).all(|m| m[1].x < m[0].x) && bahn[0].x > 0. && bahn[20].x < -0.6);
        }
        assert!(mondbahn(0.5, 1.).y > mondbahn(0.5, -1.).y);
    }
    /// Fine days with some cloud, a closed sky as soon as it rains, and gathering cloud before that.
    #[test]
    fn wolken_ziehen_vor_dem_regen_auf() {
        for i in 0..38400 {
            let (t, dt) = (i as f64 / 10., 0.1);
            let w = bewoelkt(H, t);
            assert!((0.05..=1.).contains(&w) && (bewoelkt(H, t + dt) - w).abs() < 0.2, "{t} {w}");
            assert!(w >= H.front(t) * 0.99);
        }
        // Even on the bluest day more than a third of what is still free closes before a front.
        let vor: Vec<_> = (0..38400).map(|i| i as f64 / 10.).filter(|&t| H.front(t) == 0. && H.front(t + 1.5) > 0.6).collect();
        assert!(vor.len() > 50 && vor.iter().all(|&t| bewoelkt(H, t) > 0.45));
    }

    /// Never in the rain itself, never on a dry day or at night, and not under a high sun; but some shower of each year leaves one.
    #[test]
    fn regenbogen_nach_dem_schauer() {
        let w = |regen: f32, nass: f32| Wetter { regen, nass, ..Default::default() };
        assert_eq!(bogenkraft(&w(1., 1.), 1., 0.3), 0.);
        assert_eq!(bogenkraft(&w(0., 0.1), 1., 0.3), 0.);
        assert_eq!(bogenkraft(&w(0., 0.9), 0., 0.3), 0.);
        assert_eq!(bogenkraft(&w(0., 0.9), 1., 0.8), 0.);
        assert!(bogenkraft(&w(0.05, 0.9), 1., 0.3) > 0.9);
    }

    /// The first hour from this day on in which it is so.
    fn stunde(tag: u32, ist: impl Fn(f64) -> bool) -> f64 {
        (0..9600).map(|i| tag as f64 * 24. + i as f64 / 10.).find(|t| ist(*t)).unwrap()
    }
    #[test]
    fn boden_trocknet_langsam() {
        // Summer rain has just stopped, and the next is hours away.
        let aus = stunde(20, |t| H.front(t - 0.6) > 0.8 && (0..50).all(|k| H.front(t + k as f64 / 10.) == 0.));
        let probe = |h: f64| wetter(H, aus + h, 0.39, 0.6, false).0;
        assert!(probe(0.).regen == 0. && probe(0.).nass > 0.36);
        assert!(probe(1.).nass < probe(0.).nass);
        assert!(probe(4.5).nass < 0.01);
    }

    #[test]
    fn schauer_und_schnee() {
        let voll = |t: f64| H.front(t) > 0.95;
        let (w, f) = wetter(H, stunde(4, voll), 0.35, 0.6, false);
        assert!(w.regen > 0.9 && w.nass > 0.9 && f == 0.);
        let (w, f) = wetter(H, stunde(13, voll), 0.87, -0.5, false);
        assert!(f > 0.9 && w.schnee > 0.99 && w.regen == 0.);
    }
}
