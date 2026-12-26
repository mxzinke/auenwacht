//! The next step of the rules on a core of its own, while Godot draws the picture. Now and then a step is dear, for instance when
//! a new wall changes every way through the village. Whoever asks for the village waits until the step is through, so nobody
//! ever sees half of one. A step that breaks off leaves the village half done: it stands still from then on, until another one is loaded.
use regeln::Welt;
use std::cell::{Cell, UnsafeCell};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};

struct Zeiger(*mut Welt, Schritt);
type Schritt = fn(&mut Welt);
/// Which village and which moment of it.
type Augenblick = (u64, u64, u64);
fn augenblick(w: &Welt) -> Augenblick {
    (w.saat, w.kennung, w.zeit.to_bits())
}
// The village itself may change threads, and only one of them touches it at a time: see `warte`.
unsafe impl Send for Zeiger where Welt: Send {}

pub struct Nebenan {
    welt: Box<UnsafeCell<Welt>>,
    helfer: Option<(Sender<Zeiger>, Receiver<bool>)>,
    laeuft: Cell<bool>,
    voraus: Cell<bool>,
    /// The village whose last step broke off. Forgotten as soon as another one stands here: a loaded one comes from an earlier moment,
    /// and later on it passes through this very moment again.
    bruch: Cell<Option<Augenblick>>,
}
impl Nebenan {
    pub fn neu(welt: Welt) -> Self {
        Self { welt: Box::new(UnsafeCell::new(welt)), helfer: None, laeuft: Cell::new(false), voraus: Cell::new(false), bruch: Cell::new(None) }
    }
    /// The last step of this village broke off: nobody may reckon on with it, and nobody may save it over a whole one.
    pub fn zerbrochen(&self) -> bool {
        self.warte();
        // SAFETY: as in `deref`.
        let noch_da = self.bruch.get().filter(|b| *b == augenblick(unsafe { &*self.welt.get() }));
        self.bruch.set(noch_da);
        noch_da.is_some()
    }
    /// One step here and now.
    pub fn weiter(&mut self) {
        if !self.zerbrochen() {
            let welt = self.welt.get_mut();
            if crate::heil::teil("Regeln", || welt.schritt()).is_none() {
                self.brich();
            }
        }
    }
    fn brich(&self) {
        // SAFETY: only called when no step runs.
        self.bruch.set(Some(augenblick(unsafe { &*self.welt.get() })));
    }
    /// Begins the next step. Needs the village for itself, so nobody can still be looking at it.
    pub fn voran(&mut self) {
        self.voran_mit(if crate::heil::faellt("Regeln") { |_| panic!("Regeln stolpert, weil eine Spur es so will") } else { Welt::schritt });
    }
    fn voran_mit(&mut self, schritt: Schritt) {
        if self.zerbrochen() {
            return;
        }
        let (hin, _) = self.helfer.get_or_insert_with(|| {
            let (hin, auftrag) = channel::<Zeiger>();
            let (fertig, her) = channel();
            std::thread::spawn(move || {
                for welt in auftrag {
                    // SAFETY: the owner touches it only after the answer has come.
                    let gut = catch_unwind(AssertUnwindSafe(|| welt.1(unsafe { &mut *welt.0 }))).is_ok();
                    if fertig.send(gut).is_err() {
                        break;
                    }
                }
            });
            (hin, her)
        });
        if hin.send(Zeiger(self.welt.get(), schritt)).is_ok() {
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
            self.brich();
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
    #[test]
    fn nach_einem_abbruch_steht_das_dorf_bis_ein_anderes_kommt() {
        let mut dorf = Nebenan::neu(Welt::neu(3));
        dorf.voran();
        assert!(!dorf.zerbrochen());
        let stand = dorf.speichern();
        dorf.voran_mit(|w| {
            w.schritt();
            w.leute.clear();
            panic!("mitten im Schritt");
        });
        assert!(dorf.zerbrochen());
        dorf.voraus();
        let zeit = dorf.zeit;
        dorf.voran();
        dorf.weiter();
        assert!(dorf.zerbrochen() && !dorf.voraus() && dorf.zeit == zeit, "it stands still");
        *dorf = Welt::laden(&stand).unwrap();
        assert!(!dorf.zerbrochen(), "the same village from before");
        dorf.weiter();
        assert!(dorf.zeit == zeit && !dorf.zerbrochen(), "it passes the moment where the other one broke off");
        dorf.voran();
        assert!(dorf.voraus() && dorf.zeit > zeit && !dorf.zerbrochen() && !dorf.leute.is_empty());
    }
}
