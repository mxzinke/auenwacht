//! Sun, moon, sky and the light in the windows over one day.
use crate::dorf::Laterne;
use crate::stoffe::Stoffe;
use bevy::camera::Exposure;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Uhr {
    /// Hour of the day, 0 to 24.
    pub stunde: f32,
    /// Hours per second.
    pub tempo: f32,
}
#[derive(Component)]
struct Sonne;
pub struct HimmelPlugin;
impl Plugin for HimmelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, anlegen).add_systems(Update, ziehen);
    }
}
fn zahl(n: &str, sonst: f32) -> f32 {
    crate::wert(n).map_or(sonst, |w| w.parse().unwrap())
}
fn anlegen(mut c: Commands) {
    let schatten = !crate::ohne("schatten");
    c.spawn((
        DirectionalLight { shadow_maps_enabled: schatten, shadow_depth_bias: zahl("--tiefe", 0.1), shadow_normal_bias: zahl("--normal", 0.3), ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, minimum_distance: 0.3, first_cascade_far_bound: 16., maximum_distance: 110., overlap_proportion: 0.15 }.build(),
        Transform::default(),
        Sonne,
    ));
}
fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mische(a: [f32; 3], b: [f32; 3], t: f32) -> Vec3 {
    Vec3::from(a).lerp(b.into(), t)
}
#[allow(clippy::type_complexity)]
fn ziehen(
    zeit: Res<Time>,
    mut uhr: ResMut<Uhr>,
    mut sonne: Query<(&mut DirectionalLight, &mut Transform), With<Sonne>>,
    mut kamera: Query<(&mut Exposure, &mut DistanceFog, &mut AmbientLight, &mut Camera)>,
    mut laternen: Query<&mut PointLight, With<Laterne>>,
    stoffe: Option<Res<Stoffe>>,
    mut alle: ResMut<Assets<StandardMaterial>>,
    mut zuletzt: Local<f32>,
) {
    uhr.stunde = (uhr.stunde + uhr.tempo * zeit.delta_secs()) % 24.;
    let bogen = (uhr.stunde - 6.) / 12. * std::f32::consts::PI;
    let hoch = bogen.sin();
    let tag = stufe(-0.06, 0.12, hoch);
    // How low and warm the sun stands.
    let warm = 1. - stufe(0.05, 0.55, hoch);
    let (mut licht, mut lage) = sonne.single_mut().unwrap();
    let richtung = if hoch > -0.06 {
        vec3(bogen.cos() * 0.9, hoch.max(0.06) * 1.05, 0.42)
    } else {
        // The moon stands still in the south-west: moving shadows at night look odd.
        vec3(-0.55, 0.8, 0.5)
    };
    lage.look_to(-richtung.normalize(), Vec3::Y);
    let sonnenlicht = mische([1., 0.93, 0.8], [1., 0.52, 0.22], warm);
    let mond = Vec3::new(0.42, 0.56, 0.95);
    let f = mond.lerp(sonnenlicht, tag);
    licht.color = Color::linear_rgb(f.x, f.y, f.z);
    let tages = 9500. * stufe(-0.02, 0.35, hoch);
    let naechtlich = 900. * stufe(0.06, 0.2, -hoch);
    licht.illuminance = tages + naechtlich;
    let himmel = mische([0.02, 0.035, 0.085], [0.42, 0.62, 0.86], tag).lerp(Vec3::new(0.86, 0.5, 0.32), warm * tag * 0.6);
    for (mut belichtung, mut dunst, mut umgebung, mut k) in &mut kamera {
        belichtung.ev100 = 9.7;
        umgebung.color = Color::linear_rgb(himmel.x * 0.9 + 0.1, himmel.y * 0.9 + 0.1, himmel.z * 0.9 + 0.1);
        umgebung.brightness = 380. + 1150. * tag;
        let d = himmel * (0.25 + 0.75 * tag);
        dunst.color = Color::linear_rgb(d.x, d.y, d.z);
        dunst.directional_light_color = Color::linear_rgba(f.x, f.y, f.z, 0.2 * tag);
        dunst.falloff = FogFalloff::ExponentialSquared { density: 0.0034 };
        k.clear_color = ClearColorConfig::Custom(Color::linear_rgb(d.x, d.y, d.z));
    }
    let abend = 1. - stufe(-0.02, 0.22, hoch);
    if (abend - *zuletzt).abs() > 0.02 || (abend == 0.) != (*zuletzt == 0.) {
        *zuletzt = abend;
        for mut l in &mut laternen {
            l.intensity = 45000. * abend;
        }
        if let Some(mut g) = stoffe.and_then(|s| alle.get_mut(&s.glas)) {
            g.emissive = LinearRgba::rgb(3.3, 1.42, 0.35) * (abend * 26.);
        }
    }
}
