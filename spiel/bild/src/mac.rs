//! What only a Mac needs. Its own bar has to stay away in the full screen: at the upper edge the mouse moves the map.
//! Godot asks for that while the window is still growing, and the system puts back its own choice at the end of it. So it is said again.
use std::ffi::{CStr, c_char, c_void};

type Ding = *mut c_void;
unsafe extern "C" {
    fn dlsym(wo: Ding, name: *const c_char) -> Ding;
}
/// NSApplicationPresentation: the dock and the bar hidden for good, not only until the mouse comes near, in a full screen.
const DOCK_FORT: usize = 1 << 1;
const LEISTE_FORT: usize = 1 << 3;
const VOLL: usize = 1 << 10;

/// To be called on the main thread with the game in the full screen and in front. True if the bar had come back and was sent away.
pub fn leiste_fort() -> bool {
    // Everything that runs with a window has these loaded already.
    let hole = |name: &CStr| unsafe { dlsym(-2isize as Ding, name.as_ptr()) };
    let [klasse, wort, sende] = [c"objc_getClass", c"sel_registerName", c"objc_msgSend"].map(hole);
    if klasse.is_null() || wort.is_null() || sende.is_null() {
        return false;
    }
    // SAFETY: the signatures of the runtime and of these three methods, one integer in or out each.
    unsafe {
        let klasse: extern "C" fn(*const c_char) -> Ding = std::mem::transmute(klasse);
        let wort: extern "C" fn(*const c_char) -> Ding = std::mem::transmute(wort);
        let ding: extern "C" fn(Ding, Ding) -> Ding = std::mem::transmute(sende);
        let zahl: extern "C" fn(Ding, Ding) -> usize = std::mem::transmute(sende);
        let setze: extern "C" fn(Ding, Ding, usize) = std::mem::transmute(sende);
        let app = ding(klasse(c"NSApplication".as_ptr()), wort(c"sharedApplication".as_ptr()));
        if app.is_null() {
            return false;
        }
        let jetzt = zahl(app, wort(c"currentSystemPresentationOptions".as_ptr()));
        // Not yet there, or on the way out: then the system would refuse.
        if jetzt & VOLL == 0 || jetzt & LEISTE_FORT != 0 {
            return false;
        }
        setze(app, wort(c"setPresentationOptions:".as_ptr()), VOLL | DOCK_FORT | LEISTE_FORT);
        true
    }
}

/// NSWindowStyleMaskFullScreen.
const FENSTER_VOLL: usize = 1 << 14;

/// Whether the window really fills the screen. Godot believes it from the moment it has asked, even when the system has refused.
/// `rufen`: ask the system itself once more. None: nobody knows.
pub fn wirklich_voll(fenster: i64, rufen: bool) -> Option<bool> {
    let hole = |name: &CStr| unsafe { dlsym(-2isize as Ding, name.as_ptr()) };
    let [wort, sende] = [c"sel_registerName", c"objc_msgSend"].map(hole);
    if fenster == 0 || wort.is_null() || sende.is_null() {
        return None;
    }
    // SAFETY: the window of the running game, as Godot hands it out, on the main thread; two of its own methods.
    unsafe {
        let wort: extern "C" fn(*const c_char) -> Ding = std::mem::transmute(wort);
        let zahl: extern "C" fn(Ding, Ding) -> usize = std::mem::transmute(sende);
        let tu: extern "C" fn(Ding, Ding, Ding) = std::mem::transmute(sende);
        let fenster = fenster as Ding;
        let voll = zahl(fenster, wort(c"styleMask".as_ptr())) & FENSTER_VOLL != 0;
        if rufen && !voll {
            tu(fenster, wort(c"toggleFullScreen:".as_ptr()), std::ptr::null_mut());
        }
        Some(voll)
    }
}
