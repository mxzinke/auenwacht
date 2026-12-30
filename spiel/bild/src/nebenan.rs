//! The next step of the rules on a core of its own, while Godot draws the picture. Now and then a step is dear, for instance when
//! a new wall changes every way through the village. Whoever asks for the village waits until the step is through, so nobody
//! ever sees half of one. A step that breaks off leaves the village half done: it stands still from then on, until another one is loaded.
use regeln::bauen::{Nein, anbauten::Platz};
use regeln::zuschauer::Zuschauer;
use regeln::{Befehl, Welt};
use std::cell::{Cell, UnsafeCell};
use std::ops::Deref;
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
/// Everything the picture may do to the village. Looking is free, see `deref`; there is no `DerefMut`, so whatever else changes it does not compile.
impl Nebenan {
    /// Nobody may touch it while a step runs.
    fn allein(&mut self) -> &mut Welt {
        self.warte();
        self.welt.get_mut()
    }
    pub fn befehl(&mut self, b: Befehl) -> Result<(), Nein> {
        self.allein().befehl(b)
    }
    pub fn sieht_zu(&mut self, z: Zuschauer) {
        self.allein().sieht_zu(z);
    }
    /// Another village, or this one as the rules have worked it out on a copy. The old one comes back.
    pub fn uebernimm(&mut self, welt: Welt) -> Welt {
        std::mem::replace(self.allein(), welt)
    }
    pub fn anbau_klick(&mut self, p: Platz, weg: bool) -> bool {
        self.allein().anbau_klick(p, weg)
    }
    pub fn mahne_fels(&mut self) -> bool {
        self.allein().mahne_fels()
    }
    pub fn tempo_gewaehlt(&mut self, tempo: f32) {
        self.allein().tempo_gewaehlt(tempo);
    }
    pub fn anhalten(&mut self, steht: bool) {
        self.allein().anhalten(steht);
    }
    pub fn vorruecken(&mut self, stunden: f32) {
        self.allein().vorruecken(stunden);
    }
    pub fn alles_baubar(&mut self) {
        self.allein().alles_baubar();
    }
    /// The hand of the tools: traces, measurements and the live game set fires and fill stores with it. Never the game itself, see the test below.
    pub fn probenhand(&mut self) -> &mut Welt {
        self.allein()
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
impl Drop for Nebenan {
    fn drop(&mut self) {
        self.warte();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Only what a player never sees may reach past the orders.
    #[test]
    fn nur_die_werkzeuge_haben_die_probenhand() {
        const WERKZEUG: [&str; 6] = ["nebenan.rs", "live.rs", "lib.rs", "spiel/pruefbefehle.rs", "spiel/heerbefehle.rs", "spiel/messbefehle.rs"];
        fn suche(wurzel: &std::path::Path, ordner: &std::path::Path, falsch: &mut Vec<String>) {
            for d in std::fs::read_dir(ordner).unwrap().map(|d| d.unwrap().path()) {
                let name = d.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/");
                if d.is_dir() {
                    suche(wurzel, &d, falsch);
                } else if name.ends_with(".rs") && !WERKZEUG.contains(&name.as_str()) && std::fs::read_to_string(&d).unwrap().contains("probenhand") {
                    falsch.push(name);
                }
            }
        }
        let (wurzel, mut falsch) = (std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), vec![]);
        suche(&wurzel, &wurzel, &mut falsch);
        assert!(falsch.is_empty(), "das Spiel ändert das Dorf an den Befehlen vorbei: {falsch:#?}");
    }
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
        dort.uebernimm(Welt::neu(4));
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
        dorf.uebernimm(Welt::laden(&stand).unwrap());
        assert!(!dorf.zerbrochen(), "the same village from before");
        dorf.weiter();
        assert!(dorf.zeit == zeit && !dorf.zerbrochen(), "it passes the moment where the other one broke off");
        dorf.voran();
        assert!(dorf.voraus() && dorf.zeit > zeit && !dorf.zerbrochen() && !dorf.leute.is_empty());
    }
}
