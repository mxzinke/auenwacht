//! A click in the chronicles may copy a validated single-player game to
//! Downloads. No filesystem path crosses the WebView boundary.

use auenwacht_engine::Game;
use std::{fs::OpenOptions, io::Write, path::Path};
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
        std::fs::remove_dir_all(dir).unwrap();
    }
}
