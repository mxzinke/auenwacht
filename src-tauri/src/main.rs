//! The native build drives the same Rust engine as the WASM client. The
//! private LAN listener exists only while a host explicitly has a room open.
mod chronicle;
mod updates;
mod window;

use auenwacht_engine::{
    Command, Game, Kind, Landscape, Mode, apply, catalog, configured_with, forecast, founded,
    landscape, survey,
};
use auenwacht_lan::Host;
use std::{borrow::Cow, sync::Mutex};
use tauri::{
    State,
    utils::assets::{AssetKey, AssetsIter, CspHash},
};

struct Desktop {
    local: Mutex<Game>,
    room: Mutex<Option<Host>>,
}

#[tauri::command]
fn new_game(
    state: State<Desktop>,
    mode: String,
    land: String,
    save: Option<String>,
    seed: Option<u32>,
    calm: Option<bool>,
) -> Result<String, String> {
    let seed = seed.unwrap_or_default();
    let game = if mode == "realm" && save.is_none() {
        founded(seed, calm.unwrap_or_default())
    } else {
        configured_with(&mode, &land, seed, save.as_deref())?
    };
    let data = game.snapshot();
    *state
        .local
        .lock()
        .map_err(|_| "Der Burgvogt ist beschäftigt.")? = game;
    Ok(data)
}
#[tauri::command]
fn game_catalog(land: String, seed: Option<u32>) -> Result<String, String> {
    Ok(catalog(landscape(&land)?, seed.unwrap_or_default()))
}
#[tauri::command]
fn game_preview(snapshot: Game, side: usize, command: Command) -> Result<String, String> {
    forecast(snapshot, side, command)
}
#[tauri::command]
fn game_places(snapshot: Game, side: usize, kind: Kind, facing: Option<u8>) -> String {
    survey(&snapshot, side, kind, facing)
}
#[tauri::command]
fn game_frame(state: State<Desktop>, ticks: u32, input: Option<String>) -> Result<String, String> {
    let mut game = state
        .local
        .lock()
        .map_err(|_| "Der Burgvogt ist beschäftigt.")?;
    if let Some(cmd) = input {
        apply(&mut game, 0, &cmd)?;
    }
    game.step(ticks.min(500));
    Ok(game.snapshot())
}
#[tauri::command]
fn host_start(
    state: State<Desktop>,
    land: String,
    seconds: u32,
    banners: bool,
) -> Result<String, String> {
    let mut current = state
        .room
        .lock()
        .map_err(|_| "Der Herold ist beschäftigt.")?;
    let host = Host::with_rules(landscape(&land)?, seconds, banners)?;
    if !host.has_website() {
        return Err("Der Einladungsbrief fehlt. Holt Euch eine vollständige Ausgabe.".into());
    }
    let info = host.info();
    *current = Some(host);
    Ok(info)
}
#[tauri::command]
fn host_frame(state: State<Desktop>, request: String) -> Result<String, String> {
    state
        .room
        .lock()
        .map_err(|_| "Der Herold ist beschäftigt.")?
        .as_ref()
        .ok_or("Es liegt keine Einladung vor.")?
        .frame(&request)
}
#[tauri::command]
fn host_close(state: State<Desktop>) -> Result<(), String> {
    *state
        .room
        .lock()
        .map_err(|_| "Der Herold ist beschäftigt.")? = None;
    Ok(())
}

/// The window shows the same embedded pages that the host serves to a guest,
/// so voices and music travel in the package only once.
struct Pages;

impl<R: tauri::Runtime> tauri::Assets<R> for Pages {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        auenwacht_lan::website_file(key.as_ref().trim_start_matches('/'))
    }
    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(auenwacht_lan::website_paths().filter_map(|path| {
            let data = auenwacht_lan::website_file(&path)?;
            Some((path, data))
        }))
    }
    // The page holds no script of its own, and the policy allows its styles.
    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending::default())
        .manage(Desktop {
            local: Mutex::new(Game::new(Mode::Campaign, Landscape::Aue)),
            room: Mutex::new(None),
        })
        .setup(|_app| {
            #[cfg(target_os = "macos")]
            if let Some(window) = tauri::Manager::get_webview_window(_app, "main") {
                window::unhurried(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            chronicle::save_chronicle,
            chronicle::keep_chronicle,
            chronicle::kept_chronicles,
            chronicle::forget_chronicle,
            new_game,
            game_catalog,
            game_frame,
            game_preview,
            game_places,
            host_start,
            host_frame,
            host_close,
            updates::check_edition,
            updates::adopt_edition,
            window::leave,
            window::whole_screen
        ])
        .run(tauri::generate_context!(assets = Pages))
        .expect("Auenwacht konnte nicht gestartet werden");
}
