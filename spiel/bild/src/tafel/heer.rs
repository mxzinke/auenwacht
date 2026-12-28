//! Troops and other lords on the sheets.
use super::*;
use crate::wappen;
use zimmerei::heraldik::{Rottenzeichen, Wappen};

/// All shields and signs on one sheet, in the sizes in which the game shows them.
pub fn musterbogen(w: &Werk, ab: u8) -> Gd<PanelContainer> {
    let mut bogen = w.stapel(6);
    let wappen = |f: u8, k: u8| Wappen { figur: f, teilung: k, tuch: [(ab + f + 2 * k) % 6, (ab + f + 2 * k + 1 + (f + k) % 5) % 6] };
    let mut gross = w.raster(8, 4);
    (0..4).flat_map(|k| (0..8).map(move |f| (f, k))).for_each(|(f, k)| gross.add_child(&w.bild(wappen::schild(wappen(f, k), 72.), 72., "")));
    bogen.add_child(&gross);
    for px in [24., 34.] {
        let mut z = w.zeile(4);
        (0..16).for_each(|i| z.add_child(&w.bild(wappen::schild(wappen(i % 8, (i / 8 + i) % 4), px), px, "")));
        bogen.add_child(&z);
    }
    for px in [48., 24.] {
        let mut z = w.zeile(4);
        Rottenzeichen::ALLE.iter().for_each(|(_, r)| z.add_child(&w.bild(wappen::zeichen(*r, px), px, "")));
        bogen.add_child(&z);
    }
    let mut r = w.rahmen("tafel", 26.);
    r.add_child(&bogen);
    r.set_position(Vector2::new(260., 60.));
    r
}
