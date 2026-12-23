//! A click in the chronicles may copy a validated single-player game to
//! Downloads. No filesystem path crosses the WebView boundary.

use auenwacht_engine::Game;
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};
use tauri::Manager;

fn write_book(dir: &Path, book: &str) -> Result<(), String> {
    let game = Game::restore(book)?;
    let name = game.towns[0].home_name().replace(' ', "-");
    for i in 1..=999 {
        let suffix = if i == 1 {
            String::new()
        } else {
            format!("-{i}")
        };
        let path = dir.join(format!("Auenwacht-{name}{suffix}.auen"));
        match OpenOptions::new().create_new(true).write(true).open(&path) {
            Ok(mut file) => {
                if file
                    .write_all(book.as_bytes())
                    .and_then(|_| file.sync_all())
                    .is_err()
                {
                    drop(file);
                    let _ = std::fs::remove_file(path);
                    break;
                }
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => break,
        }
    }
    Err("Der Schreiber konnte keine Abschrift ablegen.".to_owned())
}

#[tauri::command]
pub fn save_chronicle(app: tauri::AppHandle, book: String) -> Result<(), String> {
    let dir = app
        .path()
        .download_dir()
        .map_err(|_| "Der Schreiber findet den Ordner nicht.")?;
    write_book(&dir, &book)
}

/// The page only ever names a volume, never a path.
fn shelf(app: &tauri::AppHandle, volume: &str) -> Result<PathBuf, String> {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if volume.is_empty() || volume.len() > 48 || !volume.chars().all(plain) {
        return Err("Dieses Buch hat keinen Namen.".into());
    }
    Ok(room(app)?.join(format!("{volume}.auen")))
}
fn room(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| "Der Schreiber findet den Ordner nicht.")?
        .join("Chroniken");
    std::fs::create_dir_all(&dir).map_err(|_| "Der Schreiber findet den Ordner nicht.")?;
    Ok(dir)
}
/// Either the whole new book or the whole old one, never half of each.
fn replace(path: &Path, book: &str) -> std::io::Result<()> {
    let draft = path.with_extension("neu");
    let mut file = std::fs::File::create(&draft)?;
    file.write_all(book.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(draft, path)
}
/// Newest first, without anything a rule of the game would refuse.
fn collect(dir: &Path) -> Vec<String> {
    let mut found: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "auen"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found
        .into_iter()
        .take(13)
        .filter_map(|f| std::fs::read_to_string(f.1).ok())
        .filter(|book| Game::restore(book).is_ok())
        .collect()
}

#[tauri::command(async)]
pub fn keep_chronicle(app: tauri::AppHandle, volume: String, book: String) -> Result<(), String> {
    Game::restore(&book)?;
    replace(&shelf(&app, &volume)?, &book).map_err(|_| "Der Schreiber hat keinen Platz.".into())
}
#[tauri::command(async)]
pub fn kept_chronicles(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    Ok(collect(&room(&app)?))
}
#[tauri::command(async)]
pub fn forget_chronicle(app: tauri::AppHandle, volume: String) -> Result<(), String> {
    let _ = std::fs::remove_file(shelf(&app, &volume)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_valid_book_can_be_copied_and_old_files_are_preserved() {
        let dir = std::env::temp_dir().join(format!(
            "auenwacht-chronicle-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let data = auenwacht_engine::configured("realm", "march", None)
            .unwrap()
            .snapshot();
        let bad = data.replace("Hirschfels", "../Tor");
        assert!(write_book(&dir, &bad).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::write(dir.join("Auenwacht-Hirschfels.auen"), "bleibt").unwrap();
        write_book(&dir, &data).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("Auenwacht-Hirschfels.auen")).unwrap(),
            "bleibt"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("Auenwacht-Hirschfels-2.auen")).unwrap(),
            data
        );
        // The silent copy is replaced as a whole, and spoilt pages stay out.
        let quiet = dir.join("still");
        std::fs::create_dir(&quiet).unwrap();
        let book = quiet.join("a-1.auen");
        replace(&book, "alt").unwrap();
        assert!(collect(&quiet).is_empty());
        replace(&book, &data).unwrap();
        assert_eq!(collect(&quiet), [data]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
