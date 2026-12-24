//! Probe scene in Bevy: the village of Auenwacht 0.6 with day and night,
//! for looking at and for measuring on the machine it is meant for.
//!
//! probe-bevy                          window with a small menu
//! probe-bevy --bild OUT dorf 17.5     one picture without a window
//! probe-bevy --messen OUT             the short measurement without a window
//! --groesse 1920x1080, --ohne schatten,msaa,schein,wiese,leute leave things out
mod bilder;
mod dorf;
mod himmel;
mod kamera;
mod menue;
mod messen;
mod stoffe;

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{ExitCondition, PresentMode, WindowMode};
use bevy::winit::WinitPlugin;
use std::path::PathBuf;
use std::sync::OnceLock;

static OHNE: OnceLock<String> = OnceLock::new();
pub fn ohne(was: &str) -> bool {
    OHNE.get_or_init(|| wert("--ohne").unwrap_or_default()).split(',').any(|w| w == was)
}
pub fn wert(name: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != name).nth(1)
}
fn gut() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let neben = exe.parent().unwrap();
    [neben.join("../Resources/gut"), neben.join("gut"), PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../gut"))]
        .into_iter()
        .find(|p| p.join("szene.json").exists())
        .expect("Ordner mit den Bildern und Formen fehlt")
        .canonicalize()
        .unwrap()
}
#[derive(Resource, Clone)]
struct Leinwand(Handle<Image>);
#[derive(Resource)]
struct Auftrag {
    ziel: String,
    motive: Vec<(String, f32)>,
    warte: u32,
}

/// A program started by a click has no window for its last words.
fn fehler_merken() {
    let sonst = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if let Ok(heim) = std::env::var("HOME") {
            let _ = std::fs::write(PathBuf::from(heim).join("Auenwacht-Fehler-Bevy.txt"), p.to_string());
        }
        sonst(p);
    }));
}

fn main() -> AppExit {
    fehler_merken();
    let ordner = gut();
    let (w, h) = wert("--groesse")
        .and_then(|g| g.split_once('x').map(|(a, b)| (a.parse::<u32>().unwrap(), b.parse::<u32>().unwrap())))
        .unwrap_or((1280, 800));
    let args: Vec<String> = std::env::args().collect();
    let blind = args.iter().any(|a| a == "--bild" || a == "--messen") && !args.iter().any(|a| a == "--fenster");
    let mut app = App::new();
    let mut grund = DefaultPlugins
        .set(AssetPlugin { file_path: ordner.to_string_lossy().into(), ..default() })
        .set(WindowPlugin {
            primary_window: (!blind).then(|| Window {
                title: "Auenwacht: Probe mit Bevy".into(),
                present_mode: PresentMode::AutoVsync,
                mode: if wert("--groesse").is_some() { WindowMode::Windowed } else { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) },
                resolution: (w, h).into(),
                ..default()
            }),
            exit_condition: if blind { ExitCondition::DontExit } else { ExitCondition::OnPrimaryClosed },
            ..default()
        });
    if blind {
        grund = grund.disable::<WinitPlugin>();
        app.add_plugins(ScheduleRunnerPlugin::run_loop(std::time::Duration::ZERO));
    }
    app.add_plugins(grund)
        .insert_resource(kamera::Hoehen::lesen(&ordner))
        .insert_resource(dorf::Ordner(ordner))
        .insert_resource(himmel::Uhr { stunde: 10., tempo: 0. })
        .add_plugins((stoffe::StoffePlugin, dorf::DorfPlugin, himmel::HimmelPlugin, kamera::KameraPlugin, messen::MessenPlugin));
    if args.iter().any(|a| a == "--zeiten") {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.add_systems(PostStartup, |mut c: Commands, k: Query<Entity, With<Camera3d>>| {
        if !ohne("vorpass") {
            c.entity(k.single().unwrap()).insert(bevy::core_pipeline::prepass::DepthPrepass);
        }
    });
    if blind {
        let mut bild = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
        bild.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
        let griff = app.world_mut().resource_mut::<Assets<Image>>().add(bild);
        app.world_mut().spawn((kamera::kamera(), RenderTarget::Image(griff.clone().into())));
        app.insert_resource(Leinwand(griff));
    } else {
        app.world_mut().spawn(kamera::kamera());
        app.add_plugins(menue::MenuePlugin);
    }
    if let Some(ziel) = wert("--bild") {
        let i = args.iter().position(|a| a == "--bild").unwrap() + 2;
        let mut motive = Vec::new();
        let mut rest = args[i..].iter().take_while(|a| !a.starts_with("--")).peekable();
        while let Some(m) = rest.next() {
            let stunde = rest.next_if(|s| s.parse::<f32>().is_ok()).map(|s| s.parse().unwrap());
            let stunde = stunde.unwrap_or_else(|| kamera::MOTIVE.iter().find(|k| k.0 == m).unwrap().2);
            motive.push((m.clone(), stunde));
        }
        if motive.is_empty() {
            motive = kamera::MOTIVE.iter().map(|m| (m.0.into(), m.2)).collect();
        }
        app.insert_resource(Auftrag { ziel, motive, warte: 0 }).add_systems(Update, malen);
    }
    if let Some(ziel) = wert("--messen") {
        app.insert_resource(messen::Bericht { ziel: ziel.into(), danach_ende: true });
        app.insert_resource(messen::Lauf::kurz());
    }
    app.run()
}

fn malen(
    mut c: Commands,
    stand: Res<dorf::Stand>,
    leinwand: Res<Leinwand>,
    mut auftrag: ResMut<Auftrag>,
    mut blick: ResMut<kamera::Blick>,
    mut uhr: ResMut<himmel::Uhr>,
    mut ende: MessageWriter<AppExit>,
) {
    if *stand != dorf::Stand::Steht {
        return;
    }
    let Some((motiv, stunde)) = auftrag.motive.first().cloned() else {
        auftrag.warte += 1;
        if auftrag.warte > 60 {
            ende.write(AppExit::Success);
        }
        return;
    };
    *blick = kamera::MOTIVE.iter().find(|m| m.0 == motiv).expect("Motiv unbekannt").1;
    uhr.stunde = stunde;
    auftrag.warte += 1;
    // The first pictures wait for shaders to be built.
    if auftrag.warte == 160 {
        let pfad = format!("{}{motiv}.png", auftrag.ziel);
        c.spawn(Screenshot::image(leinwand.0.clone())).observe(move |b: On<ScreenshotCaptured>| {
            b.image.clone().try_into_dynamic().unwrap().to_rgb8().save(&pfad).unwrap();
            println!("{pfad}");
        });
    }
    if auftrag.warte > 162 {
        auftrag.motive.remove(0);
        auftrag.warte = if auftrag.motive.is_empty() { 0 } else { 130 };
    }
}
