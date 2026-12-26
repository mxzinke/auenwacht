//! Long work in short breaths: whoever builds a village stops for a picture every few milliseconds, wherever in the work they are,
//! and goes on from there in the next one. Outside of such work `atme` does nothing, and `warte` waits as anybody would.
//! The work runs on the thread that draws, on a stack of its own, so it may touch everything in Godot.
use corosensei::{Coroutine, CoroutineResult, Yielder, stack::DefaultStack};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Zug {
    gib: Geber,
    seit: Instant,
    /// Milliseconds of this thread at the start, and how many it may work.
    faden: f64,
    ms: f64,
}
impl Zug {
    /// On a busy machine the clock on the wall runs away: then a picture gets some more of it, or it would all be pictures and no work.
    fn genug(&self) -> bool {
        let wand = self.seit.elapsed().as_secs_f64() * 1e3;
        wand >= self.ms && (wand >= self.ms * 2.5 || crate::profil::faden() - self.faden >= self.ms * 0.85)
    }
}
thread_local! {
    static ZUG: Cell<Option<Zug>> = const { Cell::new(None) };
    static WEIT: Cell<f32> = const { Cell::new(0.) };
    static ZEICHNET: Cell<bool> = const { Cell::new(false) };
}
/// To be called once from the thread that draws.
pub fn hier_wird_gezeichnet() {
    ZEICHNET.set(true);
}
/// Whoever builds shapes or reads files on another core sometimes asks the renderer something, and only this thread answers.
/// Between two pictures that takes a picture each time, and at the end of the game, when none comes any more, for ever.
fn antworte() {
    if ZEICHNET.get() {
        use godot::obj::Singleton;
        godot::classes::RenderingServer::singleton().force_sync();
    }
}
/// Milliseconds the work stood still so that a picture could be drawn, and those it waited for something beside the game.
static STAND: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
fn gestanden(was: usize, seit: Instant) {
    STAND[was].fetch_add(seit.elapsed().as_micros() as u64, Relaxed);
}
/// Both since the last time somebody asked.
pub fn stillstand() -> [f64; 2] {
    [0, 1].map(|i| STAND[i].swap(0, Relaxed) as f64 / 1e3)
}
fn pause(z: Zug) {
    let seit = Instant::now();
    // The work runs, so its yielder lies on the stack beneath us.
    unsafe { (*z.gib).suspend(()) };
    gestanden(0, seit);
    crate::profil::atempause();
}
/// Whether what runs just now is such work.
pub fn arbeitet() -> bool {
    ZUG.get().is_some()
}
/// A good place to stop, if this picture has had its share.
#[track_caller]
pub fn atme() {
    crate::profil::atemzug(std::panic::Location::caller());
    if let Some(z) = ZUG.get().filter(|z| z.genug()) {
        pause(z);
    }
}
/// Lets one picture be drawn, whatever time is left.
pub fn bild_malen() {
    if let Some(z) = ZUG.get() {
        pause(z);
    }
}
/// Until something beside the game is done.
#[track_caller]
pub fn warte(mut fertig: impl FnMut() -> bool) {
    crate::profil::atemzug(std::panic::Location::caller());
    while !fertig() {
        match ZUG.get() {
            Some(z) if z.seit.elapsed().as_secs_f64() * 1e3 >= z.ms => pause(z),
            _ => {
                let seit = Instant::now();
                antworte();
                std::thread::sleep(Duration::from_millis(1));
                gestanden(1, seit);
            }
        }
    }
}
/// How much of the work is done, 0 to 1, for whoever watches.
pub fn weit(anteil: f32) {
    WEIT.set(anteil);
}
/// The thread that draws goes first. Only where every thread has a rank of its own; a Mac would send this one to the slow cores.
fn bescheiden() {
    #[cfg(target_os = "linux")]
    {
        unsafe extern "C" {
            fn setpriority(was: i32, wer: u32, rang: i32) -> i32;
        }
        unsafe { setpriority(0, 0, 5) };
    }
}
/// All of `was` on the other cores, the results in the same order. The pictures go on meanwhile.
pub fn viele<A: Sync, B: Send>(was: &[A], tu: impl Fn(&A) -> B + Sync) -> Vec<B> {
    let kerne = std::thread::available_parallelism().map_or(2, |n| n.get()).min(was.len());
    let naechster = std::sync::atomic::AtomicUsize::new(0);
    let hole = || {
        let i = naechster.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        was.get(i).map(|a| (i, tu(a)))
    };
    let arbeite = || {
        bescheiden();
        std::iter::from_fn(hole).collect::<Vec<_>>()
    };
    let mut aus: Vec<_> = std::thread::scope(|s| {
        // Whoever drops the work waits here for the threads: then nobody begins another piece.
        struct Schluss<'a>(&'a std::sync::atomic::AtomicUsize, usize);
        impl Drop for Schluss<'_> {
            fn drop(&mut self) {
                self.0.fetch_max(self.1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let faeden: Vec<_> = (0..kerne).map(|_| s.spawn(arbeite)).collect();
        let _schluss = Schluss(&naechster, was.len());
        warte(|| faeden.iter().all(|f| f.is_finished()));
        faeden.into_iter().flat_map(|f| f.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    aus.sort_by_key(|x| x.0);
    aus.into_iter().map(|x| x.1).collect()
}
type Geber = *const Yielder<(), ()>;
/// Work that is under way. Dropped halfway it is cleared off its stack like after a break.
pub struct Arbeit<T> {
    lauf: Coroutine<(), (), Box<T>>,
    /// Lies on the stack of the work for as long as it lasts, known from its first breath on.
    gib: Rc<Cell<Geber>>,
    weit: f32,
    tiefe: usize,
}
impl<T: 'static> Arbeit<T> {
    pub fn neu(tu: impl FnOnce() -> T + 'static) -> Self {
        // From stack to stack go only small things.
        let tu: Box<dyn FnOnce() -> T> = Box::new(tu);
        // Godot is called from in there, and it is used to eight megabytes.
        let stapel = DefaultStack::new(8 << 20).expect("room for a second stack");
        let gib = Rc::new(Cell::new(std::ptr::null()));
        let merke = gib.clone();
        let lauf = Coroutine::with_stack(stapel, move |g: &Yielder<(), ()>, ()| {
            merke.set(g as Geber);
            ZUG.set(ZUG.get().map(|z| Zug { gib: g, ..z }));
            Box::new(tu())
        });
        Self { lauf, gib, weit: 0., tiefe: 0 }
    }
    /// Goes on for about so many milliseconds. Something once it is finished; then never call it again.
    pub fn weiter(&mut self, ms: f64) -> Option<T> {
        // Also if the work breaks off.
        struct Ende(Option<Zug>, usize);
        impl Drop for Ende {
            fn drop(&mut self) {
                ZUG.set(self.0);
                crate::profil::tiefe(self.1);
            }
        }
        let _ende = Ende(ZUG.get(), crate::profil::tiefe(self.tiefe));
        ZUG.set(Some(Zug { gib: self.gib.get(), seit: Instant::now(), faden: crate::profil::faden(), ms }));
        WEIT.set(self.weit);
        let r = self.lauf.resume(());
        self.weit = WEIT.get();
        self.tiefe = crate::profil::tiefe(0);
        match r {
            CoroutineResult::Yield(()) => None,
            CoroutineResult::Return(t) => Some(*t),
        }
    }
    pub fn anteil(&self) -> f32 {
        self.weit
    }
}
impl<T> Drop for Arbeit<T> {
    fn drop(&mut self) {
        if self.lauf.started() && !self.lauf.done() {
            // Its pieces are still open and close at their own depth.
            let tief = crate::profil::tiefe(self.tiefe);
            self.lauf.force_unwind();
            crate::profil::tiefe(tief);
        }
    }
}
#[cfg(test)]
mod proben {
    use super::*;

    #[test]
    fn die_arbeit_haelt_an_und_kommt_an() {
        let gross = [7u8; 40_000];
        let mut a = Arbeit::neu(move || {
            let mut summe = gross[9] as i32 - 7;
            for i in 0..5 {
                std::thread::sleep(Duration::from_millis(3));
                summe += i;
                weit(i as f32 / 4.);
                atme();
            }
            (summe + viele(&[1, 2, 3], |x| x * 10).into_iter().sum::<i32>(), gross)
        });
        let (mut n, mut war) = (0, 0.);
        let r = loop {
            n += 1;
            if let Some(r) = a.weiter(2.) {
                break r;
            }
            assert!(a.anteil() >= war);
            war = a.anteil();
            assert!(ZUG.get().is_none(), "between two breaths nobody is at work");
        };
        assert_eq!((r.0, r.1[39_999], war), (70, 7, 1.));
        // The clock on the wall alone counts only from two and a half times that on.
        assert!(n >= 3, "{n} breaths");
        // Without such work nothing stops.
        atme();
    }
    #[test]
    fn halb_getan_wird_alles_weggeraeumt() {
        struct Laut(Rc<Cell<bool>>);
        impl Drop for Laut {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        let weg = Rc::new(Cell::new(false));
        let l = Laut(weg.clone());
        let mut a: Arbeit<()> = Arbeit::neu(move || {
            let _l = l;
            loop {
                std::thread::sleep(Duration::from_millis(1));
                atme();
            }
        });
        (0..3).for_each(|_| assert!(a.weiter(0.5).is_none()));
        assert!(!weg.get());
        drop(a);
        assert!(weg.get());
    }
    #[test]
    fn wer_mitten_drin_abbricht_wartet_nicht_auf_den_rest() {
        let mut a = Arbeit::neu(|| viele(&[(); 4000], |_| std::thread::sleep(Duration::from_millis(5))).len());
        assert!(a.weiter(2.).is_none());
        let seit = Instant::now();
        drop(a);
        assert!(seit.elapsed() < Duration::from_millis(300), "{:?}", seit.elapsed());
    }
    #[test]
    fn bricht_sie_ab_merkt_es_wer_sie_ruft() {
        let mut a = Arbeit::<()>::neu(|| {
            warte(|| false);
        });
        assert!(a.weiter(1.).is_none());
        let mut a = Arbeit::<()>::neu(|| panic!("broken off on purpose"));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.weiter(1.))).is_err());
        assert!(ZUG.get().is_none());
    }
}
