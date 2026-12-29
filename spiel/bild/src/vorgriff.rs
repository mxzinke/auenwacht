//! Work beside the game that already touches Godot: shapes are packed and figures are put together there before the village asks for them.
//! Godot allows that for whatever does not hang in the tree yet. When the game ends nobody may still be at it.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Carries things of Godot from one thread to another. Whoever sends them keeps nothing of them.
pub struct Hinueber<T>(pub T);
// Godot counts who holds a resource across threads, and a node belongs to nobody until it hangs in the tree.
unsafe impl<T> Send for Hinueber<T> {}

trait Rest: Send {
    fn fertig(&self) -> bool;
    fn hole(self: Box<Self>);
}
impl<T> Rest for JoinHandle<Hinueber<T>> {
    fn fertig(&self) -> bool {
        self.is_finished()
    }
    fn hole(self: Box<Self>) {
        landschaft::atem::warte(|| self.is_finished());
        drop(self.join());
    }
}
static REST: Mutex<Vec<Box<dyn Rest>>> = Mutex::new(vec![]);

pub struct Vorgriff<T: 'static> {
    faden: Option<JoinHandle<Hinueber<T>>>,
    /// Nobody waits for it any more.
    ab: Arc<AtomicBool>,
}
impl<T> Vorgriff<T> {
    /// `tu` asks now and then whether it can stop.
    pub fn neu(tu: impl FnOnce(&AtomicBool) -> T + Send + 'static) -> Self {
        let ab = Arc::new(AtomicBool::new(false));
        let hoert = ab.clone();
        Self { faden: Some(std::thread::spawn(move || Hinueber(tu(&hoert)))), ab }
    }
    /// It may stop where it is and hand over what it has.
    pub fn genug(self) -> Self {
        self.ab.store(true, Relaxed);
        self
    }
    /// What it has made, as soon as it is there. Nothing: it broke off.
    pub fn hole(mut self) -> Option<T> {
        let f = self.faden.take()?;
        landschaft::atem::warte(|| f.is_finished());
        f.join().ok().map(|t| t.0)
    }
}
impl<T> Drop for Vorgriff<T> {
    fn drop(&mut self) {
        self.ab.store(true, Relaxed);
        let Some(f) = self.faden.take() else { return };
        if let Ok(mut r) = REST.lock() {
            r.push(Box::new(f));
        }
    }
}
/// An abandoned builder can still be carrying an entire village. Drop its result on the main
/// thread, outside the lock. Only on shutdown do we also wait for builders still at work.
pub fn aufraeumen(alle: bool) {
    let Ok(mut rest) = REST.lock() else { return };
    let fertig: Vec<_> = rest.extract_if(.., |r| alle || r.fertig()).collect();
    drop(rest);
    for f in fertig {
        f.hole();
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn wer_aufgegeben_wird_hoert_auf() {
        let ergebnis = Arc::new(());
        let kopie = ergebnis.clone();
        let v = Vorgriff::neu(move |_| kopie);
        while !v.faden.as_ref().unwrap().is_finished() {
            std::thread::yield_now();
        }
        drop(v);
        aufraeumen(false);
        assert_eq!(Arc::strong_count(&ergebnis), 1);
        assert_eq!(Vorgriff::neu(|_| 7).hole(), Some(7));
        assert_eq!(Vorgriff::<i32>::neu(|_| panic!("broken off on purpose")).hole(), None);
        let (hin, her) = std::sync::mpsc::channel();
        drop(Vorgriff::neu(move |ab| {
            while !ab.load(Relaxed) {
                std::thread::yield_now();
            }
            let _ = hin.send(());
        }));
        aufraeumen(true);
        assert!(her.try_recv().is_ok(), "after that nobody is at work");
    }
}
