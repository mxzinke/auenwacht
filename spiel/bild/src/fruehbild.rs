//! Only on Linux: the first picture, long before Godot can draw one. It opens the window and then sends its own shaders through the driver,
//! which takes many seconds the very first time, and until then the window would be black. Our library is there before the window is.
//! So a thread waits for it and gives it the same picture for its background that Godot shows afterwards: the X server paints that by itself.
//! On a Mac Godot fills the window with the colour `bg_color` from project.godot instead.
use godot::classes::{ClassDb, image::Format};
use godot::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::{AtomEnum, ChangeWindowAttributesAux, ConnectionExt, CreateGCAux, ImageFormat, Window};

/// The same as `boot_splash/image` in project.godot.
const BILD: &str = "res://bilder/anfang.png";
static FERTIG: AtomicBool = AtomicBool::new(false);

struct Vorlage {
    breit: usize,
    hoch: usize,
    rgb: Vec<u8>,
}
/// To be called before Godot opens its window.
pub fn zeige() {
    // Without a window there is nothing to paint, and the editor has a picture of its own.
    if std::env::var_os("DISPLAY").is_none()
        || std::env::args().any(|a| ["--headless", "--editor", "-e", "--import", "--export-release", "--version", "--help"].contains(&a.as_str()))
    {
        return;
    }
    let Some(v) = vorlage() else { return };
    if v.breit > 1 && v.hoch > 1 && v.rgb.len() == v.breit * v.hoch * 3 {
        // Whatever goes wrong here, the window just stays black as before.
        std::thread::spawn(move || drop(male(&v)));
    }
}
/// The binding knows `Image` and `FileAccess` only once the scene is ready, Godot itself knows them already: so by their names.
fn vorlage() -> Option<Vorlage> {
    let mut klassen = ClassDb::singleton();
    let datei = klassen.class_call_static("FileAccess", "get_file_as_bytes", &[BILD.to_variant()]);
    let b = klassen.instantiate("Image");
    if b.is_nil() || b.call("load_png_from_buffer", &[datei]).try_to::<i64>().ok()? != 0 {
        return None;
    }
    b.call("convert", &[(Format::RGB8.ord() as i64).to_variant()]);
    let mass = |wie: &str| b.call(wie, &[]).try_to::<i64>().ok().map(|z| z as usize);
    Some(Vorlage { breit: mass("get_width")?, hoch: mass("get_height")?, rgb: b.call("get_data", &[]).try_to::<PackedByteArray>().ok()?.to_vec() })
}
/// The game draws by itself now.
pub fn weg() {
    FERTIG.store(true, Relaxed);
}
fn male(v: &Vorlage) -> Result<(), Box<dyn std::error::Error>> {
    let (x, schirm) = x11rb::connect(None)?;
    let wurzel = x.setup().roots[schirm].root;
    let kennung = x.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
    let seit = Instant::now();
    let (mut fenster, mut gemalt) = (None, (0, 0));
    while !FERTIG.load(Relaxed) && seit.elapsed() < Duration::from_secs(180) {
        if fenster.is_none() {
            fenster = suche(&x, wurzel, kennung, 3);
        }
        if let Some(f) = fenster {
            let g = x.get_geometry(f)?.reply()?;
            if (g.width, g.height) != gemalt && g.width > 1 && g.height > 1 {
                gemalt = (g.width, g.height);
                if !x.setup().pixmap_formats.iter().any(|p| p.depth == g.depth && p.bits_per_pixel == 32) {
                    return Ok(());
                }
                let (stoff, pinsel) = (x.generate_id()?, x.generate_id()?);
                x.create_pixmap(g.depth, stoff, f, g.width, g.height)?;
                x.create_gc(pinsel, stoff, &CreateGCAux::new())?;
                let (breit, hoch) = (g.width as usize, g.height as usize);
                let punkte = zuschnitt(v, breit, hoch);
                // One request may only be so long.
                let zeilen = (x.maximum_request_bytes().min(1 << 22).saturating_sub(64) / (breit * 4)).max(1);
                for (i, teil) in punkte.chunks(zeilen * breit * 4).enumerate() {
                    x.put_image(ImageFormat::Z_PIXMAP, stoff, pinsel, g.width, (teil.len() / (breit * 4)) as u16, 0, (i * zeilen) as i16, 0, g.depth, teil)?;
                }
                x.change_window_attributes(f, &ChangeWindowAttributesAux::new().background_pixmap(stoff))?;
                x.clear_area(false, f, 0, 0, 0, 0)?;
                x.free_gc(pinsel)?;
                x.free_pixmap(stoff)?;
                x.flush()?;
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    // Later on it would only flash up when somebody pulls at the window.
    if let Some(f) = fenster {
        x.change_window_attributes(f, &ChangeWindowAttributesAux::new().background_pixel(0))?;
        x.flush()?;
    }
    Ok(())
}
/// The window of this very game. A window manager may have put a frame around it.
fn suche(x: &impl Connection, hier: Window, kennung: u32, tief: u8) -> Option<Window> {
    let ich = std::process::id();
    let kinder = x.query_tree(hier).ok()?.reply().ok()?.children;
    kinder.into_iter().rev().find_map(|k| {
        let wem = x.get_property(false, k, kennung, AtomEnum::CARDINAL, 0, 1).ok()?.reply().ok().and_then(|p| p.value32()?.next());
        if wem == Some(ich) && x.get_geometry(k).ok()?.reply().ok()?.width > 64 {
            return Some(k);
        }
        if tief > 0 { suche(x, k, kennung, tief - 1) } else { None }
    })
}
/// Fills the window without bending the picture, as Godot does it with `stretch_mode=4`. Four bytes a point: blue, green, red and nothing.
fn zuschnitt(v: &Vorlage, breit: usize, hoch: usize) -> Vec<u8> {
    let mass = (breit as f32 / v.breit as f32).max(hoch as f32 / v.hoch as f32);
    let ort = |i: usize, ziel: usize, quelle: usize| {
        let p = ((i as f32 + 0.5 - ziel as f32 * 0.5) / mass + quelle as f32 * 0.5 - 0.5).clamp(0., quelle as f32 - 1.001);
        (p as usize, ((p - p.floor()) * 256.) as u32)
    };
    let spalten: Vec<_> = (0..breit).map(|i| ort(i, breit, v.breit)).collect();
    let mut aus = Vec::with_capacity(breit * hoch * 4);
    for zeile in 0..hoch {
        let (y, fy) = ort(zeile, hoch, v.hoch);
        for &(x, fx) in &spalten {
            let p = |x: usize, y: usize, k: usize| v.rgb[(y * v.breit + x) * 3 + k] as u32;
            for k in [2, 1, 0] {
                let oben = p(x, y, k) * (256 - fx) + p(x + 1, y, k) * fx;
                let unten = p(x, y + 1, k) * (256 - fx) + p(x + 1, y + 1, k) * fx;
                aus.push(((oben * (256 - fy) + unten * fy) >> 16) as u8);
            }
            aus.push(255);
        }
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Never beyond the edge of the picture, never bent, and blue comes first.
    #[test]
    fn fuellt_jedes_fenster() {
        let v = Vorlage { breit: 4, hoch: 2, rgb: [[200, 100, 50]; 8].concat() };
        for (b, h) in [(8, 4), (3, 9), (30, 2), (1, 1)] {
            let p = zuschnitt(&v, b, h);
            assert_eq!(p.len(), b * h * 4);
            assert!(p.as_chunks::<4>().0.iter().all(|p| *p == [50, 100, 200, 255]));
        }
    }
}
