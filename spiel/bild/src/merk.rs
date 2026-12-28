//! What the picture keeps between two villages and what belongs to Godot: meshes, pictures, materials.
//! Rust clears its thread locals only after Godot has gone, and giving something back then ends in a crash report.
//! So these are emptied while Godot is still there, see `alles_zurueck`, and whatever comes in later is simply left.
use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::thread::LocalKey;

pub struct Merk<T> {
    was: ManuallyDrop<RefCell<T>>,
    /// Is it in the list of those to be emptied?
    bekannt: Cell<bool>,
}
impl<T> Merk<T> {
    pub const fn neu(was: T) -> Self {
        Self { was: ManuallyDrop::new(RefCell::new(was)), bekannt: Cell::new(false) }
    }
}
impl<T: Default> Default for Merk<T> {
    fn default() -> Self {
        Self::neu(T::default())
    }
}
thread_local!(static ALLE: RefCell<Vec<Box<dyn Fn()>>> = const { RefCell::new(vec![]) });

/// The same as the standard library offers for a `RefCell`.
pub trait Merken<T> {
    fn with_borrow<R>(&'static self, f: impl FnOnce(&T) -> R) -> R;
    fn with_borrow_mut<R>(&'static self, f: impl FnOnce(&mut T) -> R) -> R;
    fn set(&'static self, was: T);
    fn take(&'static self) -> T;
}
impl<T: Default + 'static> Merken<T> for LocalKey<Merk<T>> {
    fn with_borrow<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        self.with(|m| f(&m.was.borrow()))
    }
    fn with_borrow_mut<R>(&'static self, f: impl FnOnce(&mut T) -> R) -> R {
        self.with(|m| {
            if !m.bekannt.replace(true) {
                ALLE.with_borrow_mut(|a| a.push(Box::new(|| drop(self.take()))));
            }
            f(&mut m.was.borrow_mut())
        })
    }
    fn set(&'static self, was: T) {
        // The old one goes only when nobody holds the place any more.
        drop(self.with_borrow_mut(|w| std::mem::replace(w, was)));
    }
    fn take(&'static self) -> T {
        self.with(|m| m.was.take())
    }
}
/// When the game ends, as long as Godot still takes things back.
pub fn alles_zurueck() {
    ALLE.take().into_iter().for_each(|leere| leere());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

    static FORT: AtomicU32 = AtomicU32::new(0);
    struct Ding;
    impl Drop for Ding {
        fn drop(&mut self) {
            FORT.fetch_add(1, SeqCst);
        }
    }
    #[test]
    fn am_ende_kommt_alles_zurueck_und_spaeteres_bleibt_liegen() {
        thread_local!(static DING: Merk<Option<Ding>> = const { Merk::neu(None) });
        let faden = std::thread::spawn(|| {
            DING.set(Some(Ding));
            alles_zurueck();
            assert_eq!(FORT.load(SeqCst), 1);
            assert!(DING.with_borrow(Option::is_none));
            DING.set(Some(Ding));
        });
        faden.join().unwrap();
        assert_eq!(FORT.load(SeqCst), 1, "nach dem Ende von Godot darf nichts mehr zurückgehen");
    }
    /// What belongs to Godot and is kept in a plain cell crashes the game when it ends, as the string of the bows did in Build.14.
    #[test]
    fn was_godot_gehoert_liegt_in_einem_merk() {
        fn suche(ordner: &std::path::Path, falsch: &mut Vec<String>) {
            for d in std::fs::read_dir(ordner).unwrap().map(|d| d.unwrap().path()) {
                if d.is_dir() {
                    suche(&d, falsch);
                } else if d.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&d).unwrap();
                    let zeilen = text.lines().enumerate().filter(|(_, z)| z.contains("static ") && z.contains("Cell<") && z.contains("Gd<"));
                    falsch.extend(zeilen.filter(|(_, z)| !z.contains("z.contains")).map(|(n, _)| format!("{}:{}", d.display(), n + 1)));
                }
            }
        }
        let mut falsch = vec![];
        suche(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut falsch);
        assert!(falsch.is_empty(), "{falsch:#?}");
    }
}
