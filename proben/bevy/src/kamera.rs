//! One eye over the valley, moved by the mouse alone.
use bevy::camera::{Exposure, Hdr, ShadowLodOrigin};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::pbr::DistanceFog;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, ColorGradingGlobal};

#[derive(Resource, Clone, Copy, PartialEq)]
pub struct Blick {
    pub x: f32,
    pub z: f32,
    pub weit: f32,
    pub dreh: f32,
    pub neig: f32,
}
/// The views of the old studio, so that both games can be laid side by side.
pub const MOTIVE: [(&str, Blick, f32); 7] = [
    ("weit", Blick { x: -6., z: -6., weit: 75., dreh: 0.3, neig: 0.62 }, 10.),
    ("dorf", Blick { x: -6.3, z: -4.4, weit: 39., dreh: -0.307, neig: 0.55 }, 10.),
    ("gasse", Blick { x: -6., z: 3., weit: 13., dreh: 0.5, neig: 0.42 }, 10.),
    ("leute", Blick { x: -7.4, z: -5.6, weit: 6., dreh: 0.3, neig: 0.42 }, 10.),
    ("burg", Blick { x: -7.5, z: -10.9, weit: 22., dreh: -0.5, neig: 0.42 }, 17.3),
    ("see", Blick { x: 4., z: -15., weit: 26., dreh: 2.2, neig: 0.36 }, 18.0),
    ("nacht", Blick { x: -6.3, z: -4.4, weit: 30., dreh: -0.307, neig: 0.5 }, 23.),
];
#[derive(Resource, Default)]
pub struct Hoehen {
    x0: f32,
    z0: f32,
    schritt: f32,
    w: usize,
    y: Vec<f32>,
}
impl Hoehen {
    pub fn lesen(ordner: &std::path::Path) -> Self {
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(ordner.join("hoehen.json")).unwrap()).unwrap();
        let n = |k: &str| j[k].as_f64().unwrap() as f32;
        Self {
            x0: n("x0"),
            z0: n("z0"),
            schritt: n("schritt"),
            w: n("w") as usize,
            y: j["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect(),
        }
    }
    pub fn y(&self, x: f32, z: f32) -> f32 {
        let h = self.y.len() / self.w;
        let (u, v) = (((x - self.x0) / self.schritt).clamp(0., self.w as f32 - 1.01), ((z - self.z0) / self.schritt).clamp(0., h as f32 - 1.01));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u.fract(), v.fract());
        let p = |i: usize, j: usize| self.y[j * self.w + i];
        (p(i, j) * (1. - a) + p(i + 1, j) * a) * (1. - b) + (p(i, j + 1) * (1. - a) + p(i + 1, j + 1) * a) * b
    }
}
pub fn auge(b: &Blick, h: &Hoehen) -> Transform {
    let ziel = vec3(b.x, h.y(b.x, b.z).max(0.) + 0.45, b.z);
    let richtung = vec3(b.dreh.sin() * b.neig.cos(), b.neig.sin(), b.dreh.cos() * b.neig.cos());
    let mut ort = ziel + richtung * b.weit;
    ort.y = ort.y.max(h.y(ort.x, ort.z) + 0.5);
    Transform::from_translation(ort).looking_at(ziel, Vec3::Y)
}
pub fn kamera() -> impl Bundle {
    (
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 36f32.to_radians(), near: 0.2, far: 420., ..default() }),
        Hdr,
        Exposure { ev100: 9.7 },
        Tonemapping::AgX,
        // Plain AgX is pale.
        ColorGrading {
            global: ColorGradingGlobal { post_saturation: 1.15, ..default() },
            ..default()
        },
        Bloom { intensity: if crate::ohne("schein") { 0. } else { 0.06 }, ..Bloom::NATURAL },
        DistanceFog::default(),
        AmbientLight::default(),
        ShadowLodOrigin,
        if crate::ohne("msaa") { Msaa::Off } else { Msaa::Sample4 },
    )
}
pub struct KameraPlugin;
impl Plugin for KameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MOTIVE[1].1).add_systems(Update, (maus, stellen).chain());
    }
}
#[derive(Resource)]
pub struct Frei;
fn maus(
    frei: Option<Res<Frei>>,
    tasten: Option<Res<ButtonInput<MouseButton>>>,
    weg: Option<Res<AccumulatedMouseMotion>>,
    rad: Option<Res<AccumulatedMouseScroll>>,
    mut ziel: Local<Option<Blick>>,
    mut blick: ResMut<Blick>,
    zeit: Res<Time>,
) {
    let (Some(_), Some(tasten), Some(weg), Some(rad)) = (frei, tasten, weg, rad) else {
        *ziel = None;
        return;
    };
    let z = ziel.get_or_insert(*blick);
    if rad.delta.y != 0. {
        let k = if rad.unit == MouseScrollUnit::Line { 0.12 } else { 0.006 };
        z.weit = (z.weit * (-rad.delta.y * k).exp()).clamp(3., 90.);
    }
    if tasten.pressed(MouseButton::Right) || tasten.pressed(MouseButton::Middle) {
        z.dreh -= weg.delta.x * 0.005;
        z.neig = (z.neig + weg.delta.y * 0.004).clamp(0.2, 1.35);
    } else if tasten.pressed(MouseButton::Left) {
        let k = z.weit * 0.0011;
        let (s, c) = z.dreh.sin_cos();
        z.x -= (weg.delta.x * c + weg.delta.y * s) * k;
        z.z -= (-weg.delta.x * s + weg.delta.y * c) * k;
    }
    let t = 1. - (-12. * zeit.delta_secs()).exp();
    let m = |a: f32, b: f32| a + (b - a) * t;
    *blick = Blick { x: m(blick.x, z.x), z: m(blick.z, z.z), weit: m(blick.weit, z.weit), dreh: m(blick.dreh, z.dreh), neig: m(blick.neig, z.neig) };
}
fn stellen(blick: Res<Blick>, h: Res<Hoehen>, mut k: Query<&mut Transform, With<Camera3d>>) {
    for mut t in &mut k {
        *t = auge(&blick, &h);
    }
}
