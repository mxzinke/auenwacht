//! Drawing beside the game instead of in it. Godot decides that before the first line of ours runs, so the choice is written
//! down for the next start: project.godot names this file as its override. Only on Linux, for nobody has tried it on a Mac.
use godot::classes::{DirAccess, FileAccess, ProjectSettings, file_access::ModeFlags};
use godot::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const ZETTEL: &str = "user://zeichenfaden.cfg";
const TEXT: &str = "[rendering]\ndriver/threads/thread_model.linux=2\n";
/// So many pictures without a hitch, and the choice holds for the next start as well.
const BEWAEHRT: u32 = 600;

pub fn moeglich() -> bool {
    cfg!(target_os = "linux")
}
/// Whether this very game draws beside itself.
pub fn laeuft() -> bool {
    ProjectSettings::singleton().get_setting_with_override("rendering/driver/threads/thread_model").try_to::<i64>() == Ok(2)
}
/// From the next start on.
pub fn setze(an: bool) {
    if an && moeglich() {
        if let Some(mut f) = FileAccess::open(ZETTEL, ModeFlags::WRITE) {
            f.store_string(TEXT);
        }
    } else if FileAccess::file_exists(ZETTEL) {
        DirAccess::remove_absolute(ZETTEL);
    }
}
pub fn gewaehlt() -> bool {
    moeglich() && FileAccess::file_exists(ZETTEL)
}
/// A game that hangs while it starts must not hang for ever: the note is gone until it has proved itself.
pub fn anlauf(gewaehlt: bool) {
    static BILD: AtomicU32 = AtomicU32::new(0);
    let bild = BILD.load(Relaxed);
    if bild > BEWAEHRT {
        return;
    }
    BILD.store(bild + 1, Relaxed);
    if gewaehlt && (bild == 0 || bild == BEWAEHRT) && laeuft() {
        setze(bild == BEWAEHRT);
    }
}
/// Whoever gets as far as leaving did not hang either.
pub fn abschied(gewaehlt: bool) {
    if gewaehlt != self::gewaehlt() {
        setze(gewaehlt);
    }
}
