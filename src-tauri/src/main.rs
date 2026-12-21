//! The native build drives the same Rust engine as the WASM client. The
//! private LAN listener exists only while a host explicitly has a room open.
use auenwacht_engine::{Game, Landscape, Mode, apply, catalog, configured, landscape};
use auenwacht_lan::Host;
use std::sync::Mutex;
use tauri::State;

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
) -> Result<String, String> {
    let game = configured(&mode, &land, save.as_deref())?;
    let data = game.snapshot();
    *state.local.lock().map_err(|_| "Spiel blockiert")? = game;
    Ok(data)
}
#[tauri::command]
fn game_catalog(land: String) -> Result<String, String> {
    Ok(catalog(landscape(&land)?))
}
#[tauri::command]
fn game_frame(state: State<Desktop>, ticks: u32, input: Option<String>) -> Result<String, String> {
    let mut game = state.local.lock().map_err(|_| "Spiel blockiert")?;
    if let Some(cmd) = input {
        apply(&mut game, 0, &cmd)?;
    }
    game.step(ticks.min(500));
    Ok(game.snapshot())
}
#[tauri::command]
fn host_start(state: State<Desktop>, land: String, seconds: u32) -> Result<String, String> {
    let mut current = state.room.lock().map_err(|_| "Partie blockiert")?;
    let host = Host::open(landscape(&land)?, seconds)?;
    if !host.has_website() {
        return Err("Die LAN-Webseite fehlt. Erst npm run build ausführen.".into());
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
        .map_err(|_| "Partie blockiert")?
        .as_ref()
        .ok_or("Keine Partie geöffnet")?
        .frame(&request)
}
#[tauri::command]
fn host_close(state: State<Desktop>) -> Result<(), String> {
    *state.room.lock().map_err(|_| "Partie blockiert")? = None;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(Desktop {
            local: Mutex::new(Game::new(Mode::Campaign, Landscape::Aue)),
            room: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            new_game,
            game_catalog,
            game_frame,
            host_start,
            host_frame,
            host_close
        ])
        .run(tauri::generate_context!())
        .expect("Auenwacht konnte nicht gestartet werden");
}
