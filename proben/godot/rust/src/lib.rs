//! Probe scene in Godot with its rules in Rust: the same village as the
//! Bevy probe, the same light, the same measurement.
//!
//! godot --path proben/godot                                    window with a menu
//! godot --path proben/godot -- --bild OUT dorf 17.5            pictures
//! godot --path proben/godot -- --messen OUT                    short measurement
mod messen;

use godot::classes::base_material_3d as bm;
use godot::classes::environment as env;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::rendering_server::ViewportMsaa;
use godot::classes::window::Mode;
use godot::classes::*;
use godot::prelude::*;
use messen::{Abschnitt, Lauf};
use serde::Deserialize;
use std::collections::HashMap;
use std::f32::consts::PI;

struct ProbeErweiterung;
#[gdextension]
unsafe impl ExtensionLibrary for ProbeErweiterung {}

#[derive(Deserialize)]
struct Haus {
    name: String,
}
#[derive(Deserialize)]
struct Pflanzung {
    form: String,
    fern: bool,
    wiese: bool,
    orte: Vec<[f32; 10]>,
}
#[derive(Deserialize)]
struct Clip {
    tempo: f32,
}
#[derive(Deserialize)]
struct Leute {
    clips: HashMap<String, Clip>,
}
#[derive(Deserialize)]
struct Szene {
    haeuser: Vec<Haus>,
    lichter: Vec<[f32; 3]>,
    pflanzen: Vec<Pflanzung>,
    leute: Leute,
    wege: Vec<Vec<[f32; 3]>>,
    steher: Vec<[f32; 5]>,
}
#[derive(Deserialize, Default)]
struct Hoehen {
    x0: f32,
    z0: f32,
    schritt: f32,
    w: usize,
    y: Vec<f32>,
}
impl Hoehen {
    fn y(&self, x: f32, z: f32) -> f32 {
        let h = self.y.len() / self.w;
        let u = ((x - self.x0) / self.schritt).clamp(0., self.w as f32 - 1.01);
        let v = ((z - self.z0) / self.schritt).clamp(0., h as f32 - 1.01);
        let (i, j, a, b) = (u as usize, v as usize, u.fract(), v.fract());
        let p = |i: usize, j: usize| self.y[j * self.w + i];
        (p(i, j) * (1. - a) + p(i + 1, j) * a) * (1. - b) + (p(i, j + 1) * (1. - a) + p(i + 1, j + 1) * a) * b
    }
}
#[derive(Clone, Copy, Default)]
pub struct Blick {
    pub x: f32,
    pub z: f32,
    pub weit: f32,
    pub dreh: f32,
    pub neig: f32,
}
const fn blick(x: f32, z: f32, weit: f32, dreh: f32, neig: f32) -> Blick {
    Blick { x, z, weit, dreh, neig }
}
pub const MOTIVE: [(&str, Blick, f32); 7] = [
    ("weit", blick(-6., -6., 75., 0.3, 0.62), 10.),
    ("dorf", blick(-6.3, -4.4, 39., -0.307, 0.55), 10.),
    ("gasse", blick(-6., 3., 13., 0.5, 0.42), 10.),
    ("leute", blick(-7.4, -5.6, 6., 0.3, 0.42), 10.),
    ("burg", blick(-7.5, -10.9, 22., -0.5, 0.42), 17.3),
    ("see", blick(4., -15., 26., 2.2, 0.36), 18.),
    ("nacht", blick(-6.3, -4.4, 30., -0.307, 0.5), 23.),
];

struct Geher {
    wer: Gd<Node3D>,
    punkte: Vec<Vector3>,
    laenge: Vec<f32>,
    strecke: f32,
    tempo: f32,
    dreh: f32,
}
#[derive(PartialEq, Clone, Copy)]
enum Knopf {
    Umsehen,
    Zeit,
    Kurz,
    Lang,
    Ende,
}

#[derive(GodotClass)]
#[class(base=Node3D)]
struct Probe {
    base: Base<Node3D>,
    blick: Blick,
    ziel: Blick,
    stunde: f32,
    tempo: f32,
    hoehen: Hoehen,
    kamera: Option<Gd<Camera3D>>,
    sonne: Option<Gd<DirectionalLight3D>>,
    umwelt: Option<Gd<Environment>>,
    glas: Option<Gd<StandardMaterial3D>>,
    laternen: Vec<Gd<OmniLight3D>>,
    geher: Vec<Geher>,
    zeile: Option<Gd<Label>>,
    knoepfe: Vec<(Gd<Button>, Knopf)>,
    zeit: f64,
    abend: f32,
    bild: Option<(String, Vec<(String, f32)>, u32)>,
    pub lauf: Option<Lauf>,
    danach_ende: bool,
    fertig: Option<String>,
    zahlen: [usize; 3],
}
fn lese<T: for<'a> Deserialize<'a>>(name: &str) -> T {
    let t = FileAccess::get_file_as_string(&format!("res://gut/{name}"));
    serde_json::from_str(&t.to_string()).unwrap_or_else(|e| panic!("{name}: {e}"))
}
/// 64 cells of smooth noise with eight points each, seamless.
fn rauschbild() -> Gd<godot::classes::ImageTexture> {
    let wert = |x: usize, y: usize| {
        let n = ((x % 64) as u32).wrapping_mul(374761393).wrapping_add(((y % 64) as u32).wrapping_mul(668265263));
        let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        ((n ^ (n >> 16)) & 255) as f32
    };
    let weich = |t: f32| t * t * (3. - 2. * t);
    let mut daten = PackedByteArray::new();
    daten.resize(512 * 512);
    for (i, b) in daten.as_mut_slice().iter_mut().enumerate() {
        let (x, y) = (i % 512, i / 512);
        let (cx, cy) = (x / 8, y / 8);
        let (u, v) = (weich((x % 8) as f32 / 8.), weich((y % 8) as f32 / 8.));
        let oben = wert(cx, cy) * (1. - u) + wert(cx + 1, cy) * u;
        let unten = wert(cx, cy + 1) * (1. - u) + wert(cx + 1, cy + 1) * u;
        *b = (oben * (1. - v) + unten * v) as u8;
    }
    let mut bild = godot::classes::Image::create_from_data(512, 512, false, godot::classes::image::Format::R8, &daten).unwrap();
    bild.generate_mipmaps();
    godot::classes::ImageTexture::create_from_image(&bild).unwrap()
}
fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mische(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// Godot wants its colours as the screen shows them.
fn farbe(c: [f32; 3]) -> Color {
    Color::from_rgb(c[0], c[1], c[2]).linear_to_srgb()
}
pub fn args() -> Vec<String> {
    Os::singleton().get_cmdline_user_args().as_slice().iter().map(|s| s.to_string()).collect()
}
/// A single part switched on or off, to see what it costs.
pub fn mit(was: &str) -> bool {
    schalter("--mit", was)
}
pub fn ohne(was: &str) -> bool {
    schalter("--ohne", was)
}
fn schalter(art: &str, was: &str) -> bool {
    let a = args();
    a.iter().position(|x| x == art).and_then(|i| a.get(i + 1)).is_some_and(|w| w.split(',').any(|x| x == was))
}

#[godot_api]
impl INode3D for Probe {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            blick: MOTIVE[1].1,
            ziel: MOTIVE[1].1,
            stunde: 10.,
            tempo: 0.,
            hoehen: Hoehen::default(),
            kamera: None,
            sonne: None,
            umwelt: None,
            glas: None,
            laternen: Vec::new(),
            geher: Vec::new(),
            zeile: None,
            knoepfe: Vec::new(),
            zeit: 0.,
            abend: -1.,
            bild: None,
            lauf: None,
            danach_ende: false,
            fertig: None,
            zahlen: [0; 3],
        }
    }
    fn ready(&mut self) {
        let szene: Szene = lese("szene.json");
        self.hoehen = lese("hoehen.json");
        self.licht();
        self.haeuser(&szene);
        self.pflanzen(&szene);
        self.leute(&szene);
        self.laternen(&szene);
        godot_print!("Dorf steht: {:?} Häuser, Bäume, Leute, {} Lichter", self.zahlen, self.laternen.len());
        let a = args();
        let wert = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1).cloned());
        if let Some(ziel) = wert("--bild") {
            let i = a.iter().position(|x| x == "--bild").unwrap() + 2;
            let mut motive = Vec::new();
            let mut rest = a[i..].iter().take_while(|x| !x.starts_with("--")).peekable();
            while let Some(m) = rest.next() {
                let stunde = rest.next_if(|s| s.parse::<f32>().is_ok()).map(|s| s.parse().unwrap());
                motive.push((m.clone(), stunde.unwrap_or_else(|| MOTIVE.iter().find(|k| k.0 == m).unwrap().2)));
            }
            if motive.is_empty() {
                motive = MOTIVE.iter().map(|m| (m.0.into(), m.2)).collect();
            }
            self.bild = Some((ziel, motive, 0));
        } else if let Some(ziel) = wert("--messen") {
            self.lauf = Some(Lauf::kurz(Some(ziel)));
            self.danach_ende = true;
        } else {
            self.menue();
            let mut f = self.base().get_window().unwrap();
            f.set_mode(Mode::EXCLUSIVE_FULLSCREEN);
        }
        let sicht = self.base().get_viewport().unwrap().get_viewport_rid();
        let mut rs = RenderingServer::singleton();
        rs.viewport_set_measure_render_time(sicht, true);
        if ohne("msaa") {
            rs.viewport_set_msaa_3d(sicht, ViewportMsaa::DISABLED);
        }
    }
    fn process(&mut self, dt: f64) {
        self.zeit += dt;
        self.knoepfe_pruefen();
        self.messung();
        self.malen();
        let d = dt as f32;
        if self.lauf.is_none() && self.bild.is_none() {
            let t = 1. - (-12. * d).exp();
            let m = |a: f32, b: f32| a + (b - a) * t;
            let (b, z) = (self.blick, self.ziel);
            self.blick = blick(m(b.x, z.x), m(b.z, z.z), m(b.weit, z.weit), m(b.dreh, z.dreh), m(b.neig, z.neig));
        }
        self.stunde = (self.stunde + self.tempo * d) % 24.;
        self.himmel();
        self.auge();
        for g in &mut self.geher {
            let ganz = *g.laenge.last().unwrap();
            g.strecke = (g.strecke + g.tempo * d) % ganz;
            let k = g.laenge.partition_point(|&l| l <= g.strecke).clamp(1, g.punkte.len()) - 1;
            let (a, b) = (g.punkte[k], g.punkte[(k + 1) % g.punkte.len()]);
            let p = a.lerp(b, (g.strecke - g.laenge[k]) / (g.laenge[k + 1] - g.laenge[k]).max(1e-4));
            let ziel = (b.x - a.x).atan2(b.z - a.z);
            let mut diff = ziel - g.dreh;
            diff -= (diff / (2. * PI)).round() * 2. * PI;
            g.dreh += diff * (1. - (-6. * d).exp());
            g.wer.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, g.dreh), p));
        }
        self.anzeigen();
    }
    fn unhandled_input(&mut self, e: Gd<InputEvent>) {
        if self.lauf.is_some() {
            return;
        }
        if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
            let w = m.get_relative();
            let maske = m.get_button_mask();
            let z = &mut self.ziel;
            if maske.is_set(godot::global::MouseButtonMask::RIGHT) || maske.is_set(godot::global::MouseButtonMask::MIDDLE) {
                z.dreh -= w.x * 0.005;
                z.neig = (z.neig + w.y * 0.004).clamp(0.2, 1.35);
            } else if maske.is_set(godot::global::MouseButtonMask::LEFT) {
                let k = z.weit * 0.0011;
                let (s, c) = z.dreh.sin_cos();
                z.x -= (w.x * c + w.y * s) * k;
                z.z -= (-w.x * s + w.y * c) * k;
            }
        } else if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() {
            let f = b.get_factor().max(0.1) * 0.12;
            let z = &mut self.ziel;
            match b.get_button_index() {
                godot::global::MouseButton::WHEEL_UP => z.weit = (z.weit * (-f).exp()).max(3.),
                godot::global::MouseButton::WHEEL_DOWN => z.weit = (z.weit * f.exp()).min(90.),
                _ => {}
            }
        } else if let Ok(g) = e.try_cast::<InputEventPanGesture>() {
            let z = &mut self.ziel;
            z.weit = (z.weit * (g.get_delta().y * 0.05).exp()).clamp(3., 90.);
        }
    }
}

impl Probe {
    fn licht(&mut self) {
        let mut u = Environment::new_gd();
        u.set_background(env::BgMode::COLOR);
        u.set_ambient_source(env::AmbientSource::COLOR);
        u.set_tonemapper(env::ToneMapper::AGX);
        u.set_glow_enabled(!ohne("schein"));
        u.set_glow_intensity(0.5);
        u.set_glow_bloom(0.02);
        u.set_fog_enabled(!ohne("nebel"));
        u.set_fog_mode(env::FogMode::EXPONENTIAL);
        let mut w = WorldEnvironment::new_alloc();
        w.set_environment(&u);
        self.base_mut().add_child(&w);
        self.umwelt = Some(u);
        let mut s = DirectionalLight3D::new_alloc();
        s.set_shadow(!ohne("schatten"));
        s.set_shadow_mode(if mit("zwei") {
            directional_light_3d::ShadowMode::PARALLEL_2_SPLITS
        } else {
            directional_light_3d::ShadowMode::PARALLEL_4_SPLITS
        });
        s.set_param(light_3d::Param::SHADOW_MAX_DISTANCE, 110.);
        s.set_param(light_3d::Param::SHADOW_NORMAL_BIAS, 1.2);
        s.set_blend_splits(true);
        self.base_mut().add_child(&s);
        self.sonne = Some(s);
        let mut k = Camera3D::new_alloc();
        k.set_fov(36.);
        k.set_near(0.2);
        k.set_far(420.);
        self.base_mut().add_child(&k);
        k.make_current();
        self.kamera = Some(k);
    }
    fn haeuser(&mut self, szene: &Szene) {
        let dorf = load::<PackedScene>("res://gut/dorf.glb").instantiate_as::<Node3D>();
        let mut glas = StandardMaterial3D::new_gd();
        glas.set_albedo(farbe([0.05, 0.07, 0.08]));
        glas.set_roughness(0.12);
        glas.set_cull_mode(bm::CullMode::DISABLED);
        glas.set_feature(bm::Feature::EMISSION, true);
        glas.set_emission(farbe([1., 0.43, 0.106]));
        let tex = |n: &str| load::<Texture2D>(&format!("res://gut/{n}.png"));
        let mut haus = StandardMaterial3D::new_gd();
        haus.set_texture(bm::TextureParam::ALBEDO, &tex("haus"));
        haus.set_feature(bm::Feature::NORMAL_MAPPING, true);
        haus.set_texture(bm::TextureParam::NORMAL, &tex("haus_n"));
        haus.set_texture(bm::TextureParam::ROUGHNESS, &tex("haus_orm"));
        haus.set_roughness_texture_channel(bm::TextureChannel::GREEN);
        haus.set_feature(bm::Feature::AMBIENT_OCCLUSION, true);
        haus.set_texture(bm::TextureParam::AMBIENT_OCCLUSION, &tex("haus_orm"));
        haus.set_ao_texture_channel(bm::TextureChannel::RED);
        haus.set_flag(bm::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        haus.set_specular(0.35);
        haus.set_cull_mode(bm::CullMode::DISABLED);
        haus.set_texture_filter(bm::TextureFilter::LINEAR_WITH_MIPMAPS_ANISOTROPIC);
        let mut schatten = Vec::new();
        for h in &szene.haeuser {
            for (name, von, bis) in [(h.name.clone(), 0., 46.), (format!("{}_fern", h.name), 46., 0.)] {
                let Some(mut m) = dorf.try_get_node_as::<MeshInstance3D>(&name) else {
                    godot_error!("fehlt: {name}");
                    continue;
                };
                for i in 0..m.get_surface_override_material_count() {
                    let alt = m.get_active_material(i).map(|a| a.get_name().to_string()).unwrap_or_default();
                    m.set_surface_override_material(i, if alt == "glas" { &glas } else { &haus });
                }
                entfernung(&mut m, von, bis);
                // The coarse shape alone throws the shadow, at every distance.
                m.set_cast_shadows_setting(Wurf::OFF);
                if von > 0. {
                    schatten.push(m);
                }
            }
            self.zahlen[0] += 1;
        }
        for m in schatten {
            let mut s = m.duplicate_node();
            entfernung(&mut s, 0., 0.);
            s.set_cast_shadows_setting(Wurf::SHADOWS_ONLY);
            m.get_parent().unwrap().add_child(&s);
        }
        if !ohne("haeuser") {
            self.base_mut().add_child(&dorf);
        }
        self.glas = Some(glas);
        let korn = rauschbild();
        let land = load::<PackedScene>("res://gut/land.glb").instantiate_as::<Node3D>();
        for (n, wasser) in [("boden", false), ("wasser", true)] {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&load::<Shader>("res://boden.gdshader"));
            m.set_shader_parameter("wasser", &wasser.to_variant());
            m.set_shader_parameter("bild", &tex("boden").to_variant());
            m.set_shader_parameter("korn_bild", &korn.to_variant());
            let mut k = land.get_node_as::<MeshInstance3D>(n);
            k.set_surface_override_material(0, &m);
            // 148 000 triangles, drawn again for every shadow map, and a valley hardly shades itself.
            if wasser || !mit("bodenschatten") {
                k.set_cast_shadows_setting(Wurf::OFF);
            }
        }
        if !ohne("land") {
            self.base_mut().add_child(&land);
        }
    }
    fn pflanzen(&mut self, szene: &Szene) {
        let mut quelle = load::<PackedScene>("res://gut/pflanzen.glb").instantiate_as::<Node3D>();
        let (laub, fest) = (load::<Shader>("res://laub.gdshader"), load::<Shader>("res://fest.gdshader"));
        for p in &szene.pflanzen {
            let grenze = if p.wiese { 15. } else { 34. };
            let ende = if p.wiese { 34. } else { 0. };
            // Squares of the valley, so that whole groves leave the picture at once.
            let mut felder: HashMap<(i32, i32), Vec<&[f32; 10]>> = HashMap::new();
            for o in &p.orte {
                felder.entry(((o[0] / 12.).floor() as i32, (o[2] / 12.).floor() as i32)).or_default().push(o);
            }
            for (name, von, bis) in [(p.form.clone(), 0., if p.fern { grenze } else { ende }), (format!("{}_fern", p.form), grenze, ende)] {
                let Some(form) = quelle.try_get_node_as::<MeshInstance3D>(&name) else { continue };
                let mut netz = form.get_mesh().unwrap().cast::<ArrayMesh>();
                let h = netz.get_aabb().end().y.max(0.1);
                for i in 0..netz.get_surface_count() {
                    let stoff = netz.surface_get_material(i).map(|m| m.get_name().to_string()).unwrap_or_default();
                    let mut m = ShaderMaterial::new_gd();
                    m.set_shader(if stoff == "laub" { &laub } else { &fest });
                    if stoff != "wiese" {
                        m.set_shader_parameter("bild", &load::<Texture2D>(&format!("res://gut/{stoff}.png")).to_variant());
                        m.set_shader_parameter("hell", &(1f32 / 0.6).to_variant());
                    }
                    m.set_shader_parameter("staerke", &(if p.wiese { 0.09f32 } else { 0.035 * h.min(4.) }).to_variant());
                    m.set_shader_parameter("hoehe", &h.to_variant());
                    netz.surface_set_material(i, &m);
                }
                for (feld, orte) in &felder {
                    let mitte = Vector3::new(feld.0 as f32 * 12. + 6., 0., feld.1 as f32 * 12. + 6.);
                    let mut mm = MultiMesh::new_gd();
                    mm.set_transform_format(TransformFormat::TRANSFORM_3D);
                    mm.set_use_colors(true);
                    mm.set_mesh(&netz);
                    mm.set_instance_count(orte.len() as i32);
                    for (i, o) in orte.iter().enumerate() {
                        let b = Basis::from_axis_angle(Vector3::UP, o[3]) * Basis::from_scale(Vector3::new(o[4], o[5], o[4]));
                        mm.set_instance_transform(i as i32, Transform3D::new(b, Vector3::new(o[0], o[1], o[2]) - mitte));
                        mm.set_instance_color(i as i32, Color::from_rgb(o[6], o[7], o[8]));
                    }
                    let mut k = MultiMeshInstance3D::new_alloc();
                    k.set_multimesh(&mm);
                    k.set_position(mitte);
                    entfernung(&mut k, von, bis);
                    k.set_cast_shadows_setting(Wurf::OFF);
                    if !p.wiese && (von > 0. || !p.fern) {
                        let mut s = k.duplicate_node();
                        entfernung(&mut s, 0., 0.);
                        s.set_cast_shadows_setting(Wurf::SHADOWS_ONLY);
                        self.base_mut().add_child(&s);
                    }
                    if !(p.wiese && ohne("wiese") || !p.wiese && ohne("pflanzen")) {
                        self.base_mut().add_child(&k);
                    }
                }
            }
            if !p.wiese {
                self.zahlen[1] += p.orte.len();
            }
        }
        quelle.queue_free();
    }
    fn leute(&mut self, szene: &Szene) {
        let vorlage = load::<PackedScene>("res://gut/leute.glb");
        let tex = |n: &str| load::<Texture2D>(&format!("res://gut/{n}.png"));
        let stoffe = ["mann", "frau"].map(|n| {
            let mut m = StandardMaterial3D::new_gd();
            m.set_texture(bm::TextureParam::ALBEDO, &tex(n));
            m.set_feature(bm::Feature::NORMAL_MAPPING, true);
            m.set_texture(bm::TextureParam::NORMAL, &tex(&format!("{n}_n")));
            m.set_flag(bm::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            m.set_roughness(0.8);
            m.set_specular(0.25);
            m.set_cull_mode(bm::CullMode::DISABLED);
            m
        });
        let mensch = |ich: &mut Self, i: usize, bewegung: &str| -> (Gd<Node3D>, f32) {
            let name = ["mann", "frau"][i % 2];
            let wer = vorlage.instantiate_as::<Node3D>();
            wer.get_node_as::<Node>(["frau", "mann"][i % 2]).free();
            let sorte = format!("{name}{}_", (i / 2) % 4);
            for k in wer.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                let mut k = k.cast::<MeshInstance3D>();
                let n = k.get_name().to_string();
                let Some(l) = n.strip_prefix(&sorte).and_then(|l| l.parse::<usize>().ok()) else {
                    k.free();
                    continue;
                };
                k.set_surface_override_material(0, &stoffe[i % 2]);
                let (von, bis) = [(0., 7.), (7., 24.), (24., 0.)][l];
                entfernung(&mut k, von, bis);
            }
            let clip = format!("{name}_{bewegung}");
            let tempo = 0.88 + 0.24 * ((i * 37) % 100) as f32 / 100.;
            ich.base_mut().add_child(&wer);
            let mut spieler = wer.get_node_as::<AnimationPlayer>("AnimationPlayer");
            if let Some(mut a) = spieler.get_animation(&clip) {
                a.set_loop_mode(animation::LoopMode::LINEAR);
            }
            spieler.set_speed_scale(tempo);
            spieler.play_ex().name(&clip).done();
            spieler.seek((i * 53 % 100) as f64 * 0.01);
            (wer, tempo * szene.leute.clips[&clip].tempo)
        };
        for (i, w) in szene.wege.iter().enumerate() {
            let punkte: Vec<Vector3> = w.iter().map(|p| Vector3::new(p[0], p[1], p[2])).collect();
            let mut laenge = vec![0.];
            for k in 0..punkte.len() {
                laenge.push(laenge[k] + punkte[k].distance_to(punkte[(k + 1) % punkte.len()]));
            }
            let (wer, tempo) = mensch(self, i, "gehen");
            let strecke = laenge.last().unwrap() * ((i * 71) % 100) as f32 / 100.;
            self.geher.push(Geher { wer, punkte, laenge, strecke, tempo, dreh: 0. });
        }
        for (i, s) in szene.steher.iter().enumerate() {
            let (mut wer, _) = mensch(self, i * 3 + 1, if s[4] > 0.5 { "arbeiten" } else { "stehen" });
            wer.set_position(Vector3::new(s[0], s[1], s[2]));
            wer.set_rotation(Vector3::new(0., s[3], 0.));
        }
        self.zahlen[2] = szene.wege.len() + szene.steher.len();
    }
    fn laternen(&mut self, szene: &Szene) {
        let mut gesetzt: Vec<Vector3> = Vec::new();
        for l in &szene.lichter {
            let p = Vector3::new(l[0], l[1], l[2]);
            if gesetzt.len() < 90 && gesetzt.iter().all(|q| q.distance_to(p) > 2.) {
                gesetzt.push(p);
                let mut o = OmniLight3D::new_alloc();
                o.set_color(farbe([1., 0.52, 0.18]));
                o.set_param(light_3d::Param::RANGE, 5.);
                o.set_param(light_3d::Param::ATTENUATION, 1.4);
                o.set_position(p);
                o.set_visible(false);
                self.base_mut().add_child(&o);
                self.laternen.push(o);
            }
        }
    }
    fn himmel(&mut self) {
        let bogen = (self.stunde - 6.) / 12. * PI;
        let hoch = bogen.sin();
        let tag = stufe(-0.06, 0.12, hoch);
        let warm = 1. - stufe(0.05, 0.55, hoch);
        let richtung = if hoch > -0.06 {
            Vector3::new(bogen.cos() * 0.9, hoch.max(0.06) * 1.05, 0.42)
        } else {
            Vector3::new(-0.55, 0.8, 0.5)
        };
        let f = mische([0.42, 0.56, 0.95], mische([1., 0.93, 0.8], [1., 0.52, 0.22], warm), tag);
        let s = self.sonne.as_mut().unwrap();
        s.look_at_from_position(richtung.normalized() * 10., Vector3::ZERO);
        s.set_color(farbe(f));
        s.set_param(light_3d::Param::ENERGY, 2.5 * stufe(-0.02, 0.35, hoch) + 0.24 * stufe(0.06, 0.2, -hoch));
        let h = mische(mische([0.02, 0.035, 0.085], [0.42, 0.62, 0.86], tag), [0.86, 0.5, 0.32], warm * tag * 0.6);
        let d = h.map(|x| x * (0.25 + 0.75 * tag));
        let u = self.umwelt.as_mut().unwrap();
        u.set_ambient_light_color(farbe(h.map(|x| x * 0.9 + 0.1)));
        u.set_ambient_light_energy(0.1 + 0.52 * tag);
        u.set_bg_color(farbe(d));
        u.set_fog_light_color(farbe(d));
        u.set_fog_density(0.0035);
        u.set_fog_sun_scatter(0.12 * tag);
        let abend = 1. - stufe(-0.02, 0.22, hoch);
        if (abend - self.abend).abs() > 0.02 || (abend == 0.) != (self.abend == 0.) {
            self.abend = abend;
            for l in &mut self.laternen {
                l.set_visible(abend > 0.);
                l.set_param(light_3d::Param::ENERGY, 1.5 * abend);
            }
            self.glas.as_mut().unwrap().set_emission_energy_multiplier(3. * abend);
        }
    }
    fn auge(&mut self) {
        let b = self.blick;
        let ziel = Vector3::new(b.x, self.hoehen.y(b.x, b.z).max(0.) + 0.45, b.z);
        let r = Vector3::new(b.dreh.sin() * b.neig.cos(), b.neig.sin(), b.dreh.cos() * b.neig.cos());
        let mut ort = ziel + r * b.weit;
        ort.y = ort.y.max(self.hoehen.y(ort.x, ort.z) + 0.5);
        self.kamera.as_mut().unwrap().look_at_from_position(ort, ziel);
    }
    fn malen(&mut self) {
        let Some((ziel, motive, warte)) = &mut self.bild else { return };
        *warte += 1;
        let Some((motiv, stunde)) = motive.first().cloned() else {
            self.base().get_tree().quit();
            return;
        };
        if *warte == 60 {
            let pfad = format!("{ziel}{motiv}.png");
            motive.remove(0);
            *warte = 30;
            let bild = self.base().get_viewport().unwrap().get_texture().unwrap().get_image().unwrap();
            bild.save_png(&pfad);
            godot_print!("{pfad}");
            return;
        }
        self.stunde = stunde;
        self.blick = MOTIVE.iter().find(|m| m.0 == motiv).expect("Motiv unbekannt").1;
    }
    /// Leaves out one dear part, for the comparison in the measurement.
    fn einstellen(&mut self, weg: &str) {
        self.sonne.as_mut().unwrap().set_shadow(weg != "schatten" && !ohne("schatten"));
        let sicht = self.base().get_viewport().unwrap().get_viewport_rid();
        let glatt = if weg == "msaa" || ohne("msaa") { ViewportMsaa::DISABLED } else { ViewportMsaa::MSAA_4X };
        RenderingServer::singleton().viewport_set_msaa_3d(sicht, glatt);
    }
    fn messung(&mut self) {
        let Some(mut lauf) = self.lauf.take() else { return };
        let sicht = self.base().get_viewport().unwrap().get_viewport_rid();
        match lauf.schritt(sicht, self.zahlen) {
            messen::Folge::Weiter { neu, seit } => {
                let a: &Abschnitt = lauf.jetzt();
                if neu {
                    self.stunde = a.stunde;
                    self.tempo = a.tempo;
                    let a = a.ohne;
                    self.einstellen(a);
                }
                self.blick = a.blick;
                self.blick.dreh += 0.06 * seit;
                self.lauf = Some(lauf);
            }
            messen::Folge::Fertig(text) => {
                self.tempo = 0.;
                self.einstellen("");
                self.fertig = Some(text);
                self.ziel = self.blick;
                if self.danach_ende {
                    self.base().get_tree().quit();
                }
            }
        }
    }
    fn menue(&mut self) {
        let mut lage = CanvasLayer::new_alloc();
        let skala = DisplayServer::singleton().screen_get_scale().max(1.);
        lage.set_scale(Vector2::new(skala, skala));
        let mut zeile = Label::new_alloc();
        zeile.set_position(Vector2::new(24., 24.));
        zeile.add_theme_color_override("font_outline_color", Color::from_rgb(0.05, 0.04, 0.03));
        zeile.add_theme_constant_override("outline_size", 8);
        zeile.set_text("Das Dorf wird aufgebaut ...");
        lage.add_child(&zeile);
        let mut reihe = HBoxContainer::new_alloc();
        for (k, text) in [
            (Knopf::Umsehen, "Umsehen"),
            (Knopf::Zeit, "Tageszeit"),
            (Knopf::Kurz, "Messen (2 Minuten)"),
            (Knopf::Lang, "Dauerlauf (20 Minuten)"),
            (Knopf::Ende, "Beenden"),
        ] {
            let mut b = Button::new_alloc();
            b.set_text(text);
            // A toggle keeps a short click until the next picture looks at it.
            b.set_toggle_mode(true);
            b.set_custom_minimum_size(Vector2::new(0., 44.));
            reihe.add_child(&b);
            self.knoepfe.push((b, k));
        }
        lage.add_child(&reihe);
        self.base_mut().add_child(&lage);
        self.zeile = Some(zeile);
    }
    fn knoepfe_pruefen(&mut self) {
        let Some((b, k)) = self.knoepfe.iter_mut().find(|(b, _)| b.is_pressed()) else { return };
        b.set_pressed_no_signal(false);
        let k = *k;
        match k {
            Knopf::Ende => self.base().get_tree().quit(),
            _ if self.lauf.is_some() => {}
            Knopf::Umsehen => self.fertig = None,
            Knopf::Zeit => {
                self.fertig = None;
                self.tempo = if self.tempo == 0. { 24. / 180. } else { 0. };
            }
            Knopf::Kurz => self.lauf = Some(Lauf::kurz(None)),
            Knopf::Lang => self.lauf = Some(Lauf::lang()),
        }
    }
    fn anzeigen(&mut self) {
        let Some(z) = &mut self.zeile else { return };
        let laeuft = self.lauf.is_some();
        for (b, _) in &mut self.knoepfe {
            b.set_visible(!laeuft);
        }
        if let Some((b, _)) = self.knoepfe.first() {
            let mut reihe = b.get_parent().unwrap().cast::<HBoxContainer>();
            let skala = DisplayServer::singleton().screen_get_scale().max(1.);
            let hoehe = z.get_viewport().unwrap().get_visible_rect().size.y / skala;
            reihe.set_position(Vector2::new(24., hoehe - 68.));
        }
        let text = if let Some(l) = &self.lauf {
            format!("Messung läuft, bitte nichts anfassen\n{}", l.fortschritt())
        } else if let Some(f) = &self.fertig {
            f.clone()
        } else {
            format!(
                "Probe mit Godot   {:.0} Bilder je Sekunde   {:02}:{:02} Uhr\nLinks ziehen verschiebt, rechts ziehen dreht, Rad zoomt",
                Engine::singleton().get_frames_per_second(),
                self.stunde as u32,
                (self.stunde.fract() * 60.) as u32
            )
        };
        z.set_text(&text);
    }
}
fn entfernung<T: Inherits<GeometryInstance3D>>(k: &mut Gd<T>, von: f32, bis: f32) {
    let mut k = k.clone().upcast::<GeometryInstance3D>();
    k.set_visibility_range_begin(von);
    k.set_visibility_range_end(bis);
    if von > 0. {
        k.set_visibility_range_begin_margin(1.);
    }
    if bis > 0. {
        k.set_visibility_range_end_margin(1.);
    }
}
