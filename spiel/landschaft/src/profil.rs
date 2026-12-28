//! What a picture costs on the processor: time of this thread, not of the clock on the wall,
//! so that other work on the machine does not count.
//! Orders in a trace: profil NAME [PICTURES] prints the median, the 95th of 100 and the worst picture.
use godot::classes::rendering_server::RenderingInfo;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

#[repr(C)]
struct Zeit {
    s: i64,
    ns: i64,
}
unsafe extern "C" {
    fn clock_gettime(uhr: i32, zeit: *mut Zeit) -> i32;
}
#[cfg(target_os = "macos")]
const UHREN: [i32; 2] = [16, 12];
#[cfg(not(target_os = "macos"))]
const UHREN: [i32; 2] = [3, 2];
fn uhr(welche: usize) -> f64 {
    let mut z = Zeit { s: 0, ns: 0 };
    unsafe { clock_gettime(UHREN[welche], &mut z) };
    z.s as f64 * 1e3 + z.ns as f64 / 1e6
}
/// Milliseconds this thread has worked.
pub fn faden() -> f64 {
    uhr(0)
}
thread_local! {
    /// When this picture began, how many pictures in a row put work off, and whether this one did.
    static BILD: std::cell::Cell<(f64, u32, bool)> = const { std::cell::Cell::new((0., 0, false)) };
}
/// So much of our own work, and the rest of what can wait does wait: milliseconds of a picture.
const GENUG: f64 = 7.;
/// Has this picture worked enough? Whatever could as well come in the next one asks here first. It never waits for long,
/// but when the wait is over only the first that asks may go on, or everything that has piled up would come in one picture.
#[track_caller]
pub fn genug() -> bool {
    // While a village is being built everything has its turn, only not all in one picture.
    if crate::atem::arbeitet() {
        crate::atem::atme();
        return false;
    }
    let (seit, reihe, _) = BILD.get();
    if faden() - seit < GENUG {
        return false;
    }
    let ja = reihe < 8;
    BILD.set((seit, if ja { reihe } else { 0 }, true));
    ja
}
#[derive(Default)]
struct Lauf {
    name: String,
    noch: usize,
    /// One row a picture, the parts in the order in which they first came up.
    teile: Vec<&'static str>,
    zeilen: Vec<Vec<f64>>,
    jetzt: Vec<f64>,
    alt: [f64; 2],
    /// When the last piece of Godot's own work began.
    seit: f64,
    /// What every thread had worked when it began, and when that was.
    faeden: Faeden,
    anfang: Option<std::time::Instant>,
    /// Keeps only the last picture, for whoever asks after every one.
    laufend: bool,
    /// When this picture began on the wall.
    wand: Option<std::time::Instant>,
}
/// One picture from its beginning to that of the next, in ms.
#[derive(Clone, Default)]
pub struct Bild {
    /// On the wall, and what the main thread worked in it.
    pub uhr: f32,
    pub faden: f32,
    /// Rules and preparation of the picture alone.
    pub eigen: f32,
    /// The parts that took longest, the longest first. They lie in each other in places.
    pub teile: Vec<(&'static str, f32)>,
}
/// Threads by number: their name and the milliseconds they have worked.
type Faeden = std::collections::BTreeMap<u32, (String, f64)>;
/// Only Linux tells about the others.
fn faeden() -> Faeden {
    let lies = |o: &std::path::Path| {
        let ns: f64 = std::fs::read_to_string(o.join("schedstat")).ok()?.split(' ').next()?.parse().ok()?;
        Some((o.file_name()?.to_str()?.parse().ok()?, (std::fs::read_to_string(o.join("comm")).ok()?.trim().to_string(), ns / 1e6)))
    };
    std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten().filter_map(|t| lies(&t.path())).collect()
}
impl Lauf {
    fn dazu(&mut self, teil: &'static str, ms: f64) {
        let i = self.teile.iter().position(|t| *t == teil).unwrap_or_else(|| {
            self.teile.push(teil);
            self.teile.len() - 1
        });
        self.jetzt.resize(self.teile.len().max(self.jetzt.len()), 0.);
        self.jetzt[i] += ms;
    }
    fn stueck(&mut self, teil: &'static str) {
        let jetzt = faden();
        if self.seit > 0. {
            self.dazu(teil, jetzt - self.seit);
        }
        self.seit = jetzt;
    }
}
thread_local!(static LAUF: RefCell<Option<Lauf>> = const { RefCell::new(None) });

/// Measures until it is dropped, if anybody asked.
pub struct Teil(&'static str, f64, #[allow(dead_code, reason = "tells its part when it is dropped")] Option<Lade>);
pub fn teil(name: &'static str) -> Option<Teil> {
    (misst_laden() || LAUF.with_borrow(|l| l.is_some())).then(|| Teil(name, faden(), misst_laden().then(|| Lade::neu(name, 8.))))
}
/// A stopwatch along a piece of work that comes round for everybody: `bis` books the time since the last mark. Asking the clock so often
/// costs more than most of the parts, so it only runs in a measurement whose name ends with +, and the sums of that one count for nothing.
pub struct Strecke(Option<f64>);
pub fn strecke() -> Strecke {
    Strecke(LAUF.with_borrow(|l| l.as_ref().is_some_and(|l| l.name.ends_with('+'))).then(faden))
}
impl Strecke {
    pub fn bis(&mut self, teil: &'static str) {
        if let Some(seit) = self.0 {
            let jetzt = faden();
            LAUF.with_borrow_mut(|l| l.iter_mut().for_each(|l| l.dazu(teil, jetzt - seit)));
            self.0 = Some(faden());
        }
    }
}
impl Drop for Teil {
    fn drop(&mut self) {
        let ms = faden() - self.1;
        LAUF.with_borrow_mut(|l| l.iter_mut().for_each(|l| l.dazu(self.0, ms)));
    }
}
/// With AUENWACHT_LADEZEIT=1 every long piece of work tells what it took, for werkzeug/ladezeit.
static LADEZEIT: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("AUENWACHT_LADEZEIT").is_some());
thread_local!(static TIEFE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
/// Only the thread that draws may write into the log.
pub fn misst_laden() -> bool {
    static HAUPT: std::sync::OnceLock<std::thread::ThreadId> = std::sync::OnceLock::new();
    *LADEZEIT && *HAUPT.get_or_init(|| std::thread::current().id()) == std::thread::current().id()
}
/// How deep the pieces lie in each other. Work in short breaths takes its own depth along.
pub fn tiefe(neu: usize) -> usize {
    TIEFE.replace(neu)
}
// What all pieces of one name took together since the last mark, and how many there were: a hundred houses are never long one by one.
thread_local!(static SUMMEN: RefCell<std::collections::BTreeMap<&'static str, (f64, u32)>> = const { RefCell::new(std::collections::BTreeMap::new()) });
/// One piece of loading: on the wall clock, of this thread, of all threads. Told only from so many milliseconds on.
pub struct Lade(&'static str, std::time::Instant, [f64; 2], f64);
impl Lade {
    fn neu(name: &'static str, ab: f64) -> Self {
        TIEFE.set(TIEFE.get() + 1);
        Self(name, std::time::Instant::now(), [uhr(0), uhr(1)], ab)
    }
}
impl Drop for Lade {
    fn drop(&mut self) {
        let tief = TIEFE.get().saturating_sub(1);
        TIEFE.set(tief);
        let ms = self.1.elapsed().as_secs_f64() * 1e3;
        SUMMEN.with_borrow_mut(|s| {
            let s = s.entry(self.0).or_default();
            *s = (s.0 + uhr(0) - self.2[0], s.1 + 1);
        });
        if ms >= self.3 {
            sage(&format!("{}{}", "  ".repeat(tief), self.0), ms, self.2);
        }
    }
}
type Stelle = &'static std::panic::Location<'static>;
thread_local!(static VOR: std::cell::Cell<Option<(f64, Stelle)>> = const { std::cell::Cell::new(None) });
/// The pictures in between do not count.
pub(crate) fn atempause() {
    VOR.set(VOR.get().map(|v| (faden(), v.1)));
}
/// Tells where work goes on for long without a place to stop.
pub(crate) fn atemzug(hier: Stelle) {
    if !crate::atem::arbeitet() || !misst_laden() {
        return;
    }
    let jetzt = faden();
    if let Some((seit, da)) = VOR.replace(Some((jetzt, hier))).filter(|v| jetzt - v.0 > 25.) {
        let kurz = |s: Stelle| format!("{}:{}", s.file().rsplit('/').next().unwrap_or(""), s.line());
        godot_print!("LANG {:>5.0} ms von {} bis {}", jetzt - seit, kurz(da), kurz(hier));
    }
}
/// What the threads beside the game have to tell, until the one that may write comes by.
static NEBENHER: std::sync::Mutex<Vec<(&'static str, f64, f64)>> = std::sync::Mutex::new(Vec::new());
/// A long piece of work on a thread of its own.
pub fn nebenher<T>(name: &'static str, tu: impl FnOnce() -> T) -> T {
    if !*LADEZEIT {
        return tu();
    }
    let (seit, vor) = (std::time::Instant::now(), uhr(0));
    let t = tu();
    NEBENHER.lock().unwrap().push((name, seit.elapsed().as_secs_f64() * 1e3, uhr(0) - vor));
    t
}
fn sage(was: &str, ms: f64, seit: [f64; 2]) {
    let jetzt = Time::singleton().get_ticks_msec();
    godot_print!("LADE {jetzt:>6} {was:<44} Uhr {ms:>7.0}  Faden {:>7.0}  alle {:>7.0}", uhr(0) - seit[0], uhr(1) - seit[1]);
}
pub fn lade(name: &'static str) -> Option<Lade> {
    misst_laden().then(|| Lade::neu(name, 1.))
}
/// Once a picture: tells those that took long, and when the valley around has come to rest.
pub fn ladebild(ruht: impl FnOnce() -> bool) {
    thread_local!(static VOR: std::cell::Cell<Option<(std::time::Instant, [f64; 2], u32, bool)>> = const { std::cell::Cell::new(None) });
    if !*LADEZEIT {
        return;
    }
    for (name, ms, faden) in NEBENHER.lock().unwrap().drain(..) {
        godot_print!("NEBENHER {name:<44} Uhr {ms:>7.0}  Faden {faden:>7.0}");
    }
    let jetzt = [uhr(0), uhr(1)];
    let (nr, war) = VOR.get().map_or((0, false), |v| (v.2 + 1, v.3));
    if let Some((seit, alt, ..)) = VOR.get() {
        let ms = seit.elapsed().as_secs_f64() * 1e3;
        if ms > 60. {
            sage(&format!("Bild {nr}"), ms, alt);
        }
    }
    static IM_BILD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let gewartet = Performance::singleton().get_monitor(performance::Monitor::PIPELINE_COMPILATIONS_DRAW) as u32;
    let da = IM_BILD.swap(gewartet, std::sync::atomic::Ordering::Relaxed);
    if gewartet > da {
        godot_print!("FARBEN Bild {nr} hat auf {} gewartet", gewartet - da);
    }
    let ruht = ruht();
    if ruht != war {
        sage(&format!("Bild {nr} {}", if ruht { "RUHT" } else { "RUHT NICHT" }), 0., jetzt);
    }
    VOR.set(Some((std::time::Instant::now(), jetzt, nr, ruht)));
}
/// What moments of loading there were, in seconds since the start. Whoever measures sends them along.
static MARKEN: std::sync::Mutex<Vec<(String, f64)>> = std::sync::Mutex::new(Vec::new());
pub fn marken() -> String {
    let m = MARKEN.lock().unwrap();
    m.iter().map(|(was, s)| format!("{was} {s:.1}").replace('.', ",")).collect::<Vec<_>>().join("\n")
}
/// Marks a moment.
pub fn lademarke(was: &str) {
    if let Ok(mut m) = MARKEN.lock() {
        if m.len() >= 40 {
            m.remove(0);
        }
        m.push((was.into(), Time::singleton().get_ticks_msec() as f64 / 1e3));
    }
    if misst_laden() {
        let [bilder, gewartet] = crate::atem::stillstand();
        godot_print!("STAND Bilder {bilder:.0} gewartet {gewartet:.0}");
        let mut s: Vec<_> = SUMMEN.take().into_iter().filter(|s| s.1.0 >= 4.).collect();
        s.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        for (name, (ms, mal)) in s {
            godot_print!("SUMME {name:<30} Faden {ms:>6.0} in {mal}");
        }
        // From here to the next mark is the difference between the two.
        sage(was, 0., [0.; 2]);
        // Ways to draw that Godot has worked out so far: ahead of time beside the game, and those a picture had to wait for.
        use godot::classes::performance::Monitor as M;
        let n = |m| Performance::singleton().get_monitor(m) as u32;
        godot_print!(
            "FARBEN voraus {} + {}, im Bild {}, nachgebessert {}",
            n(M::PIPELINE_COMPILATIONS_MESH),
            n(M::PIPELINE_COMPILATIONS_SURFACE),
            n(M::PIPELINE_COMPILATIONS_DRAW),
            n(M::PIPELINE_COMPILATIONS_SPECIALIZATION)
        );
    }
}
/// Godot tells when it begins to draw and when it is through.
fn hoere() {
    let (mut vor, mut nach) = (RenderingServer::singleton(), RenderingServer::singleton());
    thread_local!(static HOERT: RefCell<bool> = const { RefCell::new(false) });
    if !HOERT.replace(true) {
        vor.connect("frame_pre_draw", &Callable::from_fn("profil_vor", |_| LAUF.with_borrow_mut(|l| l.iter_mut().for_each(|l| l.stueck("Godot: Szene danach")))));
        nach.connect("frame_post_draw", &Callable::from_fn("profil_nach", |_| LAUF.with_borrow_mut(|l| l.iter_mut().for_each(|l| l.stueck("Godot: Zeichnen")))));
    }
}
pub fn beginne(name: &str, bilder: usize) {
    hoere();
    LAUF.set(Some(Lauf { name: name.into(), noch: bilder, faeden: faeden(), anfang: Some(std::time::Instant::now()), ..Default::default() }));
}
/// Notes every picture from now on, or stops with it. A measurement in a trace goes first.
pub fn mitschreiben(an: bool) {
    let frei = LAUF.with_borrow(|l| l.as_ref().is_none_or(|l| l.laufend));
    if frei {
        hoere();
        LAUF.set(an.then(|| Lauf { noch: usize::MAX, laufend: true, ..Default::default() }));
    }
}
/// The last whole picture, once.
pub fn letztes() -> Option<Bild> {
    LAUF.with_borrow_mut(|l| {
        let l = l.as_mut().filter(|l| l.laufend)?;
        let z = l.zeilen.pop()?;
        let wie = |n: &str| l.teile.iter().position(|t| *t == n).and_then(|i| z.get(i)).copied().unwrap_or(0.) as f32;
        let mut teile: Vec<_> =
            l.teile.iter().zip(&z).map(|(t, ms)| (*t, *ms as f32)).filter(|t| t.1 > 0.5 && !["Hauptfaden", "alle Fäden", "Uhr", "Eigenes"].contains(&t.0)).collect();
        teile.sort_by(|a, b| b.1.total_cmp(&a.1));
        Some(Bild { uhr: wie("Uhr"), faden: wie("Hauptfaden"), eigen: wie("Eigenes"), teile })
    })
}
/// At the start of every picture: closes the one before.
pub fn bild() {
    let (_, reihe, wartet) = BILD.get();
    BILD.set((faden(), if wartet { reihe + 1 } else { 0 }, false));
    let fertig = LAUF.with_borrow_mut(|lauf| {
        let Some(l) = lauf else { return None };
        l.stueck("Godot: Szene davor");
        let jetzt = [uhr(0), uhr(1)];
        if l.alt[0] > 0. {
            l.dazu("Hauptfaden", jetzt[0] - l.alt[0]);
            l.dazu("alle Fäden", jetzt[1] - l.alt[1]);
            let wand = l.wand.map_or(0., |w| w.elapsed().as_secs_f64() * 1e3);
            l.dazu("Uhr", wand);
            let zeile = std::mem::take(&mut l.jetzt);
            if l.laufend {
                l.zeilen.clear();
            }
            l.zeilen.push(zeile);
            l.noch -= 1;
        } else {
            l.jetzt.clear();
        }
        l.alt = jetzt;
        l.wand = Some(std::time::Instant::now());
        (l.noch == 0).then(|| lauf.take()).flatten()
    });
    if let Some(l) = fertig {
        drucke(l);
    }
}
/// Our own work is done, the rest of the picture is Godot's.
pub fn weiter() {
    LAUF.with_borrow_mut(|l| l.iter_mut().for_each(|l| l.seit = faden()));
}
fn drucke(mut l: Lauf) {
    let n = l.teile.len();
    l.zeilen.iter_mut().for_each(|z| z.resize(n, 0.));
    let spalte = |i: usize| {
        let mut v: Vec<f64> = l.zeilen.iter().map(|z| z[i]).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let haupt = l.teile.iter().position(|t| *t == "Hauptfaden").unwrap_or(0);
    let schlimm = l.zeilen.iter().max_by(|a, b| a[haupt].total_cmp(&b[haupt])).cloned().unwrap_or_default();
    godot_print!("PROFIL {} {:<26}{:>8}{:>8}{:>8}{:>8}{:>10}", l.name, "", "Mitte", "Schnitt", "P95", "max", "schlimm");
    for (i, t) in l.teile.iter().enumerate() {
        let v = spalte(i);
        let m = v.len();
        if v[m - 1] < 0.3 {
            continue;
        }
        godot_print!("PROFIL {} {t:<26}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>10.2}", l.name, v[m / 2], v.iter().sum::<f64>() / m as f64, v[m * 95 / 100], v[m - 1], schlimm[i]);
    }
    // Those of one name together, for a picture and as a part of one core. The first thread is the main one.
    let (mut je, haupt): (std::collections::BTreeMap<String, (usize, f64)>, _) = (Default::default(), std::process::id());
    for (nr, (name, ms)) in faeden() {
        let e = je.entry(if nr == haupt { "(Hauptfaden)".into() } else { name }).or_default();
        *e = (e.0 + 1, e.1 + ms - l.faeden.get(&nr).map_or(0., |v| v.1));
    }
    let (n, uhr) = (l.zeilen.len() as f64, l.anfang.map_or(1., |a| a.elapsed().as_secs_f64()));
    godot_print!("PROFIL {} {:.1} Bilder je Sekunde, {:.0} % eines Kerns", l.name, n / uhr, je.values().map(|f| f.1).sum::<f64>() / uhr / 10.);
    for (name, (wieviele, ms)) in je {
        if ms / n > 0.05 {
            godot_print!("PROFIL {} Faden {name:<18} x{wieviele:<3}{:>12.2} ms{:>6.1} %", l.name, ms / n, ms / uhr / 10.);
        }
    }
    let rs = RenderingServer::singleton();
    let p = Performance::singleton();
    let mb = |was| rs.get_rendering_info(was) as f64 / 1048576.;
    godot_print!(
        "PROFIL {} Aufrufe {}, Objekte {}, Dreiecke {}, Knoten {:.0}, Bildspeicher {:.0} MB (Bilder {:.0}, Ecken und Puffer {:.0})",
        l.name,
        rs.get_rendering_info(RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME),
        rs.get_rendering_info(RenderingInfo::TOTAL_OBJECTS_IN_FRAME),
        rs.get_rendering_info(RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME),
        p.get_monitor(performance::Monitor::OBJECT_NODE_COUNT),
        mb(RenderingInfo::VIDEO_MEM_USED),
        mb(RenderingInfo::TEXTURE_MEM_USED),
        mb(RenderingInfo::BUFFER_MEM_USED),
    );
}
