//! The next step of the rules on a core of its own, while Godot draws the picture. Now and then a step is dear, for instance when
//! a new wall changes every way through the village. Whoever asks for the village waits until the step is through, so nobody
//! ever sees half of one.
use regeln::Welt;
use std::cell::{Cell, UnsafeCell};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};

struct Zeiger(*mut Welt);
// The village itself may change threads, and only one of them touches it at a time: see `warte`.
unsafe impl Send for Zeiger where Welt: Send {}

pub struct Nebenan {
    welt: Box<UnsafeCell<Welt>>,
    helfer: Option<(Sender<Zeiger>, Receiver<bool>)>,
    laeuft: Cell<bool>,
    voraus: Cell<bool>,
}
impl Nebenan {
    pub fn neu(welt: Welt) -> Self {
        Self { welt: Box::new(UnsafeCell::new(welt)), helfer: None, laeuft: Cell::new(false), voraus: Cell::new(false) }
    }
    /// Begins the next step. Needs the village for itself, so nobody can still be looking at it.
    pub fn voran(&mut self) {
        self.warte();
        let (hin, _) = self.helfer.get_or_insert_with(|| {
            let (hin, auftrag) = channel::<Zeiger>();
            let (fertig, her) = channel();
            std::thread::spawn(move || {
                for welt in auftrag {
                    // SAFETY: the owner touches it only after the answer has come.
                    let gut = catch_unwind(AssertUnwindSafe(|| unsafe { &mut *welt.0 }.schritt())).is_ok();
                    if fertig.send(gut).is_err() {
                        break;
                    }
                }
            });
            (hin, her)
        });
        if hin.send(Zeiger(self.welt.get())).is_ok() {
            self.laeuft.set(true);
            self.voraus.set(true);
        }
    }
    /// Has the step that is due been done already? Asking takes it.
    pub fn voraus(&self) -> bool {
        self.warte();
        self.voraus.take()
    }
    fn warte(&self) {
        if self.laeuft.replace(false)
            && let Some((_, her)) = &self.helfer
            && her.recv() != Ok(true)
        {
            crate::heil::abgebrochen("Regeln");
        }
    }
}
impl Deref for Nebenan {
    type Target = Welt;
    fn deref(&self) -> &Welt {
        self.warte();
        // SAFETY: nobody else has it now, and `voran` needs `&mut self`.
        unsafe { &*self.welt.get() }
    }
}
impl DerefMut for Nebenan {
    fn deref_mut(&mut self) -> &mut Welt {
        self.warte();
        self.welt.get_mut()
    }
}
impl Drop for Nebenan {
    fn drop(&mut self) {
        self.warte();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nebenan_rechnet_dasselbe() {
        let mut hier = Welt::neu(3);
        let mut dort = Nebenan::neu(Welt::neu(3));
        for _ in 0..600 {
            hier.schritt();
            dort.voran();
            assert!(dort.voraus() && !dort.voraus());
        }
        assert_eq!(hier.speichern(), dort.speichern());
        // A new village while the old one is still busy.
        dort.voran();
        *dort = Welt::neu(4);
        assert_eq!(dort.zeit, Welt::neu(4).zeit);
    }
}
