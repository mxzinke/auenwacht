//! Automatic checks and downloads, explicit installation. No endpoint, path,
//! download URL or payload can be supplied by the web view.
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Pending(Mutex<Option<(Update, Vec<u8>)>>);

const BUSY: &str = "Der Herold ist noch unterwegs.";
const MISSED: &str = "Der Herold konnte die Werkstatt nicht erreichen.";
const REFUSED: &str = "Der Herold konnte die Ausgabe nicht sicher übernehmen.";

fn expected(version: &str) -> String {
    #[cfg(target_os = "macos")]
    let package = "Auenwacht-Mac.app.tar.gz";
    #[cfg(not(target_os = "macos"))]
    let package = "Auenwacht-Linux-amd64.deb";
    format!("https://github.com/mxzinke/auenwacht/releases/download/v{version}/{package}")
}

// Only the already verified package may be kept between sessions. A failed
// write or a cleared cache is harmless. Check the version and signature anew
// on every read, and again in Update::install before touching the application.
fn stash(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok().map(|p| p.join("edition"))
}
fn cached(dir: &Path, update: &Update) -> Option<Vec<u8>> {
    let path = dir.join("package");
    if fs::metadata(&path).ok()?.len() > 96 * 1024 * 1024 {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    update.verify(&bytes).ok()?;
    Some(bytes)
}
fn forget(dir: &Path) {
    for name in ["edition.json", "package"] {
        let _ = fs::remove_file(dir.join(name));
    }
}
fn store(dir: &Path, update: &Update, bytes: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join("package"), bytes)?;
    fs::write(dir.join("edition.json"), update.raw_json.to_string())
}

#[tauri::command]
pub async fn check_edition(app: AppHandle, state: State<'_, Pending>) -> Result<bool, String> {
    // A source checkout or differently packaged Linux binary must never
    // be replaced with a Debian installer.
    #[cfg(target_os = "linux")]
    if !matches!(
        tauri::utils::platform::bundle_type(),
        Some(tauri::utils::config::BundleType::Deb)
    ) {
        return Ok(false);
    }
    if state.0.lock().map_err(|_| BUSY)?.is_some() {
        return Ok(true);
    }
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(14))
        .build()
        .map_err(|_| MISSED)?;
    let dir = stash(&app);
    let mut update = match updater.check().await {
        Ok(Some(update)) => update,
        Ok(None) => {
            if let Some(dir) = &dir {
                forget(dir);
            }
            return Ok(false);
        }
        Err(_) => {
            let path = dir.as_ref().ok_or(MISSED)?.join("edition.json");
            if fs::metadata(&path).map_err(|_| MISSED)?.len() > 65536 {
                return Err(REFUSED.to_owned());
            }
            let raw = fs::read(path).map_err(|_| MISSED)?;
            let info = serde_json::from_slice(&raw).map_err(|_| REFUSED)?;
            let update = updater
                .restore_update(info)
                .map_err(|_| REFUSED)?
                .ok_or(MISSED)?;
            if update.download_url.as_str() != expected(&update.version) {
                return Err(REFUSED.to_owned());
            }
            let bytes = cached(dir.as_ref().ok_or(MISSED)?, &update).ok_or(REFUSED)?;
            *state.0.lock().map_err(|_| BUSY)? = Some((update, bytes));
            return Ok(true);
        }
    };
    if update.download_url.as_str() != expected(&update.version) {
        return Err(REFUSED.to_owned());
    }
    let bytes = if let Some(package) = dir.as_ref().and_then(|d| cached(d, &update)) {
        package
    } else {
        update.timeout = Some(Duration::from_secs(1200));
        let package = update
            .download(|_, _| {}, || {})
            .await
            .map_err(|_| REFUSED)?;
        if let Some(dir) = &dir {
            let _ = store(dir, &update, &package);
        }
        package
    };
    *state.0.lock().map_err(|_| BUSY)? = Some((update, bytes));
    Ok(true)
}

#[tauri::command]
pub async fn adopt_edition(
    app: AppHandle,
    state: State<'_, Pending>,
    desktop: State<'_, super::Desktop>,
) -> Result<(), String> {
    if desktop.room.lock().map_err(|_| BUSY)?.is_some() {
        return Err("Beendet zuerst den Zweikampf.".to_owned());
    }
    let (update, bytes) = state.0.lock().map_err(|_| BUSY)?.take().ok_or(MISSED)?;
    tauri::async_runtime::spawn_blocking(move || update.install(bytes))
        .await
        .map_err(|_| REFUSED)?
        .map_err(|_| "Die alte Ausgabe bleibt bestehen. Versucht es später noch einmal.")?;
    if let Some(dir) = stash(&app) {
        forget(&dir);
    }
    app.request_restart();
    Ok(())
}
