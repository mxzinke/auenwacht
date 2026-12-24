//! What things are made of.
use crate::bilder::laden;
use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use std::path::Path;

#[derive(Clone, Copy, ShaderType, Debug, Default)]
pub struct Wind {
    staerke: f32,
    hoehe: f32,
    a: f32,
    b: f32,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct Windig {
    #[uniform(100)]
    wind: Wind,
}
impl MaterialExtension for Windig {
    fn vertex_shader() -> ShaderRef {
        "embedded://probe_bevy/wind.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://probe_bevy/wind.wesl".into()
    }
}
#[derive(Clone, Copy, ShaderType, Debug, Default)]
pub struct Art {
    wasser: f32,
    a: f32,
    b: f32,
    c: f32,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct Grund {
    #[uniform(100)]
    art: Art,
}
impl MaterialExtension for Grund {
    fn fragment_shader() -> ShaderRef {
        "embedded://probe_bevy/boden.wesl".into()
    }
}
pub type Pflanze = ExtendedMaterial<StandardMaterial, Windig>;
pub type Boden = ExtendedMaterial<StandardMaterial, Grund>;

#[derive(Resource)]
pub struct Stoffe {
    pub haus: Handle<StandardMaterial>,
    pub glas: Handle<StandardMaterial>,
    pub leute: [Handle<StandardMaterial>; 2],
    pub boden: Handle<Boden>,
    pub wasser: Handle<Boden>,
    laub: StandardMaterial,
    holz: StandardMaterial,
}
impl Stoffe {
    pub fn pflanze(&self, name: &str, ton: [f32; 3], hoehe: f32) -> Pflanze {
        let mut base = match name {
            "laub" => self.laub.clone(),
            "holz" => self.holz.clone(),
            _ => StandardMaterial {
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                double_sided: false,
                cull_mode: None,
                diffuse_transmission: 0.0,
                ..default()
            },
        };
        // The plants carry 60 % of their brightness, so that no tint is cut off.
        let k = if name == "wiese" { 1. } else { 1. / 0.6 };
        base.base_color = Color::linear_rgb(ton[0] * k, ton[1] * k, ton[2] * k);
        let wiese = name == "wiese";
        ExtendedMaterial {
            base,
            extension: Windig {
                wind: Wind {
                    staerke: if wiese { 0.09 } else { 0.035 * hoehe.min(4.) },
                    hoehe: hoehe.max(0.1),
                    ..default()
                },
            },
        }
    }
}

pub struct StoffePlugin;
impl Plugin for StoffePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "wind.wesl");
        embedded_asset!(app, "boden.wesl");
        app.add_plugins((MaterialPlugin::<Pflanze>::default(), MaterialPlugin::<Boden>::default()));
    }
}

pub fn anlegen(ordner: &Path, welt: &mut World) {
    let namen = [
        ("haus.png", true),
        ("haus_n.png", false),
        ("haus_orm.png", false),
        ("mann.png", true),
        ("mann_n.png", false),
        ("frau.png", true),
        ("frau_n.png", false),
        ("laub.png", true),
        ("holz.png", true),
        ("boden.png", true),
    ];
    let bilder: Vec<Image> = std::thread::scope(|s| {
        let laufend: Vec<_> = namen.iter().map(|&(n, f)| s.spawn(move || laden(ordner, n, f))).collect();
        laufend.into_iter().map(|l| l.join().unwrap()).collect()
    });
    let mut ablage = welt.resource_mut::<Assets<Image>>();
    let b: Vec<Handle<Image>> = bilder.into_iter().map(|b| ablage.add(b)).collect();
    let mut stoffe = welt.resource_mut::<Assets<StandardMaterial>>();
    let haus = stoffe.add(StandardMaterial {
        base_color_texture: Some(b[0].clone()),
        normal_map_texture: (!crate::ohne("relief")).then(|| b[1].clone()),
        metallic_roughness_texture: Some(b[2].clone()),
        occlusion_texture: Some(b[2].clone()),
        perceptual_roughness: 1.,
        metallic: 0.,
        reflectance: 0.35,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let glas = stoffe.add(StandardMaterial {
        base_color: Color::linear_rgb(0.05, 0.07, 0.08),
        perceptual_roughness: 0.12,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let mut leute = |farbe: usize| {
        stoffe.add(StandardMaterial {
            base_color_texture: Some(b[farbe].clone()),
            normal_map_texture: Some(b[farbe + 1].clone()),
            perceptual_roughness: 0.8,
            reflectance: 0.25,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    };
    let leute = [leute(3), leute(5)];
    let mut gruende = welt.resource_mut::<Assets<Boden>>();
    let boden = gruende.add(Boden {
        base: StandardMaterial {
            base_color_texture: Some(b[9].clone()),
            perceptual_roughness: 0.95,
            reflectance: 0.15,
            ..default()
        },
        extension: Grund::default(),
    });
    let wasser = gruende.add(Boden {
        base: StandardMaterial {
            base_color: Color::linear_rgb(0.012, 0.06, 0.07),
            perceptual_roughness: 0.09,
            reflectance: 0.35,
            ..default()
        },
        extension: Grund { art: Art { wasser: 1., ..default() } },
    });
    let laub = StandardMaterial {
        base_color_texture: Some(b[7].clone()),
        alpha_mode: AlphaMode::Mask(0.43),
        perceptual_roughness: 0.75,
        reflectance: 0.25,
        // The normals of the leaves belong to the whole crown, not to the leaf.
        double_sided: false,
        cull_mode: None,
        ..default()
    };
    let holz = StandardMaterial {
        base_color_texture: Some(b[8].clone()),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    welt.insert_resource(Stoffe { haus, glas, leute, boden, wasser, laub, holz });
}
