//! A Mac paints on a larger sheet than its panel has points and shrinks it afterwards: a MacBook Air paints 2940 across and shows 2560.
//! The game wants the points that are really there. Godot asks every screen once, while it builds its window, how many points make one
//! point of the system, and from then on reckons window, picture and mouse with that number. So for just that moment the answer is ours.

/// How much smaller the panel is than the sheet. `echt`: the widths the panel calls its own.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn anteil(blatt: usize, echt: impl Iterator<Item = usize>) -> f64 {
    match echt.max() {
        Some(e) if blatt > 0 && e < blatt && e * 2 >= blatt => e as f64 / blatt as f64,
        _ => 1.,
    }
}

/// Godot cuts off what is behind the comma, and 1470 × 1.7415 is a hair less than 2560. A tenth of a point more, and the last column is there.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn punkte_je_punkt(eigen: f64, teil: f64) -> f64 {
    if teil < 1. { eigen * teil + 5e-5 } else { eigen }
}

/// Before Godot opens its window.
pub fn vor_dem_fenster() {
    #[cfg(target_os = "macos")]
    {
        mac::tausche(true);
        kein_eigenes_archiv();
    }
}
/// Our Godot kept its finished pipelines in a file of its own, and Metal crashed while it wrote that file (Build.15, `MTLMetalScriptBuilderImpl::initFromData`).
/// macOS keeps them as well, only not beyond an update: then the first start takes longer once. ARCHIV=1 brings the file back for trying it out.
#[cfg(target_os = "macos")]
fn kein_eigenes_archiv() {
    if std::env::var_os("ARCHIV").is_none() {
        // SAFETY: Godot has only just started and asks for this later, on this same thread.
        unsafe { std::env::set_var("GODOT_MTL_ARCHIVE", "0") };
    }
}
/// The window stands: the system itself gets its own answer again.
pub fn nach_dem_fenster() {
    #[cfg(target_os = "macos")]
    {
        mac::tausche(false);
        altes_archiv_fort();
    }
}
/// What earlier versions have left of it. It grew with every build, to 167 MB on one Mac, with parts from several systems in it.
#[cfg(target_os = "macos")]
fn altes_archiv_fort() {
    use godot::classes::ProjectSettings;
    use godot::obj::Singleton;
    let ordner = ProjectSettings::singleton().globalize_path("user://metal").to_string();
    for e in std::fs::read_dir(ordner).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if std::env::var_os("ARCHIV").is_none() && name.starts_with("pipelines.") && !name.contains(".editor.") && (name.ends_with(".cache") || name.ends_with(".cache.new")) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_void};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    type Ding = *mut c_void;
    /// The mode has exactly the points of the panel.
    const ECHT: u32 = 0x0200_0000;
    static VORHER: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" {
        fn dlsym(wo: Ding, name: *const c_char) -> Ding;
    }
    /// Looked up in what Godot has loaded anyway, so nothing has to be linked. Missing: the game stays with the larger sheet.
    fn hole(name: &CStr) -> Option<Ding> {
        let p = unsafe { dlsym(-2isize as Ding, name.as_ptr()) };
        (!p.is_null()).then_some(p)
    }
    macro_rules! ruf {
        ($name:literal, fn($($t:ty),*) -> $r:ty) => {
            // SAFETY: the signatures are those of Apple's headers.
            unsafe { std::mem::transmute::<Ding, unsafe extern "C" fn($($t),*) -> $r>(hole($name)?) }
        };
    }

    fn nummer(schirm: Ding) -> Option<u32> {
        let wort = ruf!(c"sel_registerName", fn(*const c_char) -> Ding);
        let klasse = ruf!(c"objc_getClass", fn(*const c_char) -> Ding);
        let frag = ruf!(c"objc_msgSend", fn(Ding, Ding) -> Ding);
        let frag1 = ruf!(c"objc_msgSend", fn(Ding, Ding, *const c_void) -> Ding);
        let zahl = ruf!(c"objc_msgSend", fn(Ding, Ding) -> u32);
        unsafe {
            let name = frag1(klasse(c"NSString".as_ptr()), wort(c"stringWithUTF8String:".as_ptr()), c"NSScreenNumber".as_ptr().cast());
            let was = frag1(frag(schirm, wort(c"deviceDescription".as_ptr())), wort(c"objectForKey:".as_ptr()), name);
            (!was.is_null()).then(|| zahl(was, wort(c"unsignedIntValue".as_ptr())))
        }
    }
    fn anteil(schirm: Ding) -> Option<f64> {
        let jetzt = ruf!(c"CGDisplayCopyDisplayMode", fn(u32) -> Ding);
        let alle = ruf!(c"CGDisplayCopyAllDisplayModes", fn(u32, Ding) -> Ding);
        let breit = ruf!(c"CGDisplayModeGetPixelWidth", fn(Ding) -> usize);
        let art = ruf!(c"CGDisplayModeGetIOFlags", fn(Ding) -> u32);
        let anzahl = ruf!(c"CFArrayGetCount", fn(Ding) -> isize);
        let das = ruf!(c"CFArrayGetValueAtIndex", fn(Ding, isize) -> Ding);
        let weg = ruf!(c"CFRelease", fn(Ding) -> ());
        let buch = ruf!(c"CFDictionaryCreate", fn(Ding, *const Ding, *const Ding, isize, Ding, Ding) -> Ding);
        let (schluessel, wert) = (hole(c"kCGDisplayShowDuplicateLowResolutionModes")?, hole(c"kCFBooleanTrue")?);
        let (k, v) = (hole(c"kCFTypeDictionaryKeyCallBacks")?, hole(c"kCFTypeDictionaryValueCallBacks")?);
        let id = nummer(schirm)?;
        unsafe {
            let m = jetzt(id);
            if m.is_null() {
                return None;
            }
            let blatt = breit(m);
            weg(m);
            // Without this wish the list leaves out the modes with the points of the panel.
            let wunsch = buch(std::ptr::null_mut(), schluessel.cast(), wert.cast(), 1, k, v);
            let liste = alle(id, wunsch);
            if !wunsch.is_null() {
                weg(wunsch);
            }
            if liste.is_null() {
                return None;
            }
            let teil = super::anteil(blatt, (0..anzahl(liste)).map(|i| das(liste, i)).filter(|&m| art(m) & ECHT != 0).map(|m| breit(m)));
            weg(liste);
            Some(teil)
        }
    }
    unsafe extern "C" fn antwort(schirm: Ding, wort: Ding) -> f64 {
        let vorher = VORHER.load(Relaxed);
        // SAFETY: only put in place together with the old answer.
        let eigen = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(Ding, Ding) -> f64>(vorher)(schirm, wort) };
        super::punkte_je_punkt(eigen, anteil(schirm).unwrap_or(1.))
    }
    pub fn tausche(an: bool) {
        let _ = tausche_doch(an);
    }
    fn tausche_doch(an: bool) -> Option<()> {
        let klasse = ruf!(c"objc_getClass", fn(*const c_char) -> Ding);
        let wort = ruf!(c"sel_registerName", fn(*const c_char) -> Ding);
        let weg = ruf!(c"class_getInstanceMethod", fn(Ding, Ding) -> Ding);
        let lies = ruf!(c"method_getImplementation", fn(Ding) -> Ding);
        let setze = ruf!(c"method_setImplementation", fn(Ding, Ding) -> Ding);
        unsafe {
            let k = klasse(c"NSScreen".as_ptr());
            if k.is_null() {
                return None;
            }
            let m = weg(k, wort(c"backingScaleFactor".as_ptr()));
            if m.is_null() {
                return None;
            }
            match (an, VORHER.load(Relaxed)) {
                (true, 0) => {
                    VORHER.store(lies(m) as usize, Relaxed);
                    setze(m, antwort as *const () as Ding);
                }
                (false, alt) if alt != 0 => {
                    setze(m, alt as Ding);
                    VORHER.store(0, Relaxed);
                }
                _ => {}
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod probe {
    use super::{anteil, punkte_je_punkt};
    /// MacBook Air at its usual setting, the same with larger letters, a screen without such modes, one that is painted twice as fine and more.
    #[test]
    fn das_bild_hat_so_viele_punkte_wie_der_schirm() {
        let luft = anteil(2940, [1280, 2560, 2560].into_iter());
        assert_eq!((2940. * luft).round(), 2560.);
        assert_eq!(anteil(2560, [2560].into_iter()), 1.);
        assert_eq!(anteil(2048, [2560].into_iter()), 1.);
        assert_eq!(anteil(2940, [].into_iter()), 1.);
        assert_eq!(anteil(5120, [2560].into_iter()), 0.5);
        assert_eq!(anteil(0, [2560].into_iter()), 1.);
        // As Godot reckons it, with small numbers behind the comma: 2559 on the first Mac, one column short.
        for (breit, blatt, echt) in [(1470, 2940, 2560), (1710, 3420, 2880), (1512, 3024, 3024), (1800, 3600, 3456), (1280, 2560, 2560)] {
            let mal = punkte_je_punkt(2., anteil(blatt, [echt].into_iter())) as f32;
            assert_eq!((breit as f32 * mal) as usize, echt, "{breit} breit");
        }
    }
}
