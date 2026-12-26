//! Drawing beside the game instead of in it. Godot decides that before the first line of ours runs, so the choice is written
//! down for the next start: project.godot names this file as its override. Only on Linux, for nobody has tried it on a Mac.
use godot::classes::{DirAccess, FileAccess, file_access::ModeFlags};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const ZETTEL: &str = "user://zeichenfaden.cfg";
/// Godot cannot save its built shaders at the end when it draws beside the game, only on the way: so it does that in small steps.
const TEXT: &str = "[rendering]\ndriver/threads/thread_model.linux=2\nrendering_device/pipeline_cache/save_chunk_size_mb=0.25\n";
/// So many pictures without a hitch, and the choice holds for the next start as well.
const BEWAEHRT: u32 = 600;

pub fn moeglich() -> bool {
    cfg!(target_os = "linux")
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
/// A game that hangs while it starts must not hang for ever: the note is gone until it has proved itself. As early as possible, for
/// the town behind the title is built before the first picture of the game.
pub fn auf_probe(gewaehlt: bool) {
    if gewaehlt && landschaft::vorab::nebenher() {
        setze(false);
    }
}
/// Counts the pictures of the game until it has.
pub fn anlauf(gewaehlt: bool) {
    static BILD: AtomicU32 = AtomicU32::new(0);
    let bild = BILD.load(Relaxed);
    if bild > BEWAEHRT {
        return;
    }
    BILD.store(bild + 1, Relaxed);
    if gewaehlt && bild == BEWAEHRT && landschaft::vorab::nebenher() {
        setze(true);
    }
}
/// Whoever gets as far as leaving did not hang either.
pub fn abschied(gewaehlt: bool) {
    if gewaehlt != self::gewaehlt() {
        setze(gewaehlt);
    }
}
