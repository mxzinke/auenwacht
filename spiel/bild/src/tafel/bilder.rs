//! The pictures of the panels, each read once, and what belongs to which thing.
use super::*;
use crate::merk::{Merk, Merken as _};

thread_local! {
    /// Every sign stays in memory, or each opened sheet would read its pictures from the disk again.
    static BILDER: Merk<std::collections::HashMap<String, Option<Gd<Texture2D>>>> = Merk::default();
    /// The valley from above, as long as nothing on it has changed.
    static KAESTEN: Merk<std::collections::HashMap<(String, u32), Gd<StyleBoxTexture>>> = Merk::default();
    pub(super) static KARTE_HIER: Merk<Option<(u64, u64, Gd<Texture2D>)>> = Merk::default();
}
pub fn vergiss() {
    super::leiste::GRAU.take();
    BILDER.take();
    KARTE_HIER.take();
    KAESTEN.take();
}
pub fn bild(ordner: &str, name: &str) -> Option<Gd<Texture2D>> {
    let name = match (ordner, name) {
        ("bau", "weinberg") => "hopfengarten",
        ("bau", "kelter") => "brauhaus",
        _ => name,
    };
    gemerkt(format!("res://tafel/{ordner}/{name}.png"))
}
pub(super) fn vogtbild(name: &str) -> Option<Gd<Texture2D>> {
    gemerkt(format!("res://bilder/{}.webp", wendelin::bildname(name)))
}
fn gemerkt(pfad: String) -> Option<Gd<Texture2D>> {
    if let Some(da) = BILDER.with_borrow(|b| b.get(&pfad).cloned()) {
        return da;
    }
    // While it is on its way the menu may ask for others.
    let neu = if pfad == "res://tafel/grund/anbau_fehlt.png" { anbauten::fehlstrich() } else { crate::formen::hole(&pfad) };
    BILDER.with_borrow_mut(|b| b.insert(pfad, neu.clone()));
    neu
}
/// Reads all signs at the start, so that no click has to wait for them.
pub fn vorrat_an_bildern() {
    for name in wendelin::MIENEN {
        landschaft::atem::atme();
        vogtbild(name);
    }
    for ordner in ["ware", "knopf", "bau", "grund", "lage", "gesicht", "rahmen", "rang", "zeit"] {
        for n in ResourceLoader::singleton().list_directory(&format!("res://tafel/{ordner}")).as_slice() {
            if let Some(n) = n.to_string().strip_suffix(".png") {
                landschaft::atem::atme();
                bild(ordner, n);
            }
        }
    }
}
pub fn baubild(a: Art) -> Option<Gd<Texture2D>> {
    bild("bau", &if a.burgteil() { "burg".to_string() } else { schluessel(a.name()) })
}
/// A wall shows the stage it has reached.
pub(super) fn wehrbild(a: Art, stufe: u8) -> Option<Gd<Texture2D>> {
    if a == Art::Mauer && stufe == 0 { bild("bau", "palisade") } else { baubild(a) }
}
pub(super) fn ware(w: Ware) -> Option<Gd<Texture2D>> {
    bild("ware", &schluessel(w.name()))
}
pub fn grund(g: regeln::welt::Grund) -> String {
    use regeln::welt::Grund as G;
    match g {
        G::Erlass => "wort".into(),
        G::Fuehrung => "stolz".into(),
        G::Abgewiesen => "wortbruch".into(),
        G::Schoen => "schoen".into(),
        G::Allein => "groll".into(),
        _ => schluessel(&format!("{g:?}")),
    }
}
/// The church as it looks when this part has just been finished.
pub fn kirchenbild(a: regeln::kirche::Abschnitt) -> &'static str {
    use regeln::kirche::Abschnitt::*;
    match a {
        Grundstein => "kirche_stein",
        Chor => "kirche_chor",
        Langhaus => "kirche_langhaus",
        Turm => "kirche_turm",
        Dach => "kirche_dach",
        Glocken => "kirche_glocken",
    }
}
/// The same percentage on every slip and under the mouse. The last percent
/// belongs to the last stroke of the hammer.
pub fn bauprozent(fortschritt: f32) -> u8 {
    if fortschritt >= 1. { 100 } else { ((fortschritt * 100.).round() as u8).min(99) }
}
/// How many steps the ring round a building site has.
const RINGSTUFEN: f32 = 20.;
pub fn baustufe(fortschritt: f32) -> u32 {
    (fortschritt.clamp(0., 1.) * RINGSTUFEN) as u32
}
/// The sign of a building site in a ring that fills up from the top, clockwise. Painted once for every step.
pub fn bauring(stufe: &str) -> Option<Gd<Texture2D>> {
    const N: i32 = 160;
    const INNEN: i32 = 124;
    let mut mitte = bild("lage", "bau")?.get_image()?;
    if mitte.is_compressed() {
        mitte.decompress();
    }
    mitte.convert(godot::classes::image::Format::RGBA8);
    mitte.resize_ex(INNEN, INNEN).interpolation(godot::classes::image::Interpolation::LANCZOS).done();
    let innen = mitte.get_data();
    let voll = stufe.parse::<f32>().unwrap_or(0.) / RINGSTUFEN;
    let mut aus = vec![0u8; (N * N * 4) as usize];
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (x as f32 + 0.5 - N as f32 / 2., y as f32 + 0.5 - N as f32 / 2.);
            let r = dx.hypot(dy);
            // Clockwise from the top, 0 to 1.
            let um = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
            let kante = |r0: f32| (r0 - r + 0.5).clamp(0., 1.);
            let grund = [46., 26., 16.];
            let farbe = if um < voll { [142., 205., 58.] } else { [104., 78., 54.] };
            // The coloured band lies between two dark edges.
            let band = kante(76.) * (1. - kante(62.));
            let mut c = [0, 1, 2].map(|i| grund[i] * (1. - band) + farbe[i] * band);
            let mut a = kante(79.);
            let (ix, iy) = (x - (N - INNEN) / 2, y - (N - INNEN) / 2);
            if (0..INNEN).contains(&ix) && (0..INNEN).contains(&iy) {
                let i = ((iy * INNEN + ix) * 4) as usize;
                let da = innen[i + 3] as f32 / 255.;
                c = [0, 1, 2].map(|k| c[k] * (1. - da) + innen[i + k] as f32 * da);
                a = a.max(da);
            }
            let o = ((y * N + x) * 4) as usize;
            aus[o..o + 4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, (a * 255.) as u8]);
        }
    }
    let mut ganz = godot::classes::Image::create_from_data(N, N, false, godot::classes::image::Format::RGBA8, &PackedByteArray::from(aus.as_slice()))?;
    ganz.generate_mipmaps();
    godot::classes::ImageTexture::create_from_image(&ganz).map(|t| t.upcast())
}
pub fn lagebild(l: Lage) -> Option<&'static str> {
    Some(match l {
        Lage::Bau => "bau",
        Lage::WartetBau(_) | Lage::Fehlt(_) => "wartet",
        Lage::Arbeitet => "arbeitet",
        Lage::Feierabend => "feierabend",
        Lage::Steht | Lage::Leer => "steht",
        Lage::KeineHand => "keinehand",
        Lage::Voll => "voll",
        Lage::Genug => "genug",
        Lage::KeinBaum => "keinbaum",
        Lage::Roden | Lage::Kaputt => "bau",
        Lage::Winterruhe => "feierabend",
        Lage::Waechst | Lage::Ruht | Lage::Bewohnt => return None,
    })
}
pub fn anliegen(a: Anliegen) -> (&'static str, String) {
    match a {
        Anliegen::Dach => ("grund", "dach".into()),
        Anliegen::Holz => ("ware", "brennholz".into()),
        Anliegen::Essen => ("grund", "hunger".into()),
        Anliegen::Speise(w) => ("ware", schluessel(w.name())),
        Anliegen::Bier => ("ware", "bier".into()),
        Anliegen::Tuch => ("ware", "tuch".into()),
        Anliegen::Werkzeug => ("ware", "werkzeug".into()),
        Anliegen::Wache => ("knopf", "wache".into()),
        Anliegen::Weg => ("grund", "matsch".into()),
        Anliegen::Fest => ("knopf", "fest".into()),
    }
}
/// What is marked on the little map, the last on top.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Punkt {
    Ziel,
    Feuer,
    Wache,
    Feind,
}
/// The small sign beside the mouse.
pub(super) fn schildchen() -> Gd<StyleBoxTexture> {
    let mut k = kasten("schild", 9.);
    k.set_content_margin(Side::LEFT, 16.);
    k.set_content_margin(Side::RIGHT, 16.);
    k
}
/// The same frame for everybody; nobody may change it.
pub(super) fn rahmenkasten(name: &str, luft: f32) -> Gd<StyleBoxTexture> {
    KAESTEN.with_borrow_mut(|k| k.entry((name.into(), luft.to_bits())).or_insert_with(|| kasten(name, luft)).clone())
}
pub fn kasten(name: &str, luft: f32) -> Gd<StyleBoxTexture> {
    let mut s = StyleBoxTexture::new_gd();
    if let Some(t) = bild("rahmen", name) {
        s.set_texture(&t);
    }
    let rand = match name {
        "tafel" => 23.,
        "leiste" => 19.,
        "schild" => 18.,
        "sprechblase" => 15.,
        "balken_leer" | "balken_voll" => 6.,
        _ => 17.,
    };
    for seite in [Side::LEFT, Side::TOP, Side::RIGHT, Side::BOTTOM] {
        s.set_texture_margin(seite, rand);
        // Never closer than the painted edge of parchment.
        s.set_content_margin(seite, if name == "sprechblase" { luft.max(8.) + 9. } else { luft });
    }
    s
}
/// The arms of the three lords, by werkzeug/wappen.py.
pub const WAPPEN: [&str; 3] = ["wappen0", "wappen1", "wappen2"];
/// A face for each figure.
pub fn gesicht(m: &regeln::leute::Mensch) -> Option<Gd<Texture2D>> {
    let art = match m.wer {
        regeln::leute::Wer::Mann => "mann",
        regeln::leute::Wer::Frau => "frau",
        regeln::leute::Wer::Kind => "kind",
    };
    match (m.rolle, art) {
        // A thief has a name, a robber only a grudge.
        (Rolle::Raeuber(_), _) => {
            return bild(
                "gesicht",
                if m.name == "Räuber" {
                    "raeuber"
                } else if m.name.contains(" von ") {
                    "fremd_soldat"
                } else {
                    "dieb"
                },
            );
        }
        (Rolle::Haendler(_), _) => {
            let n = [("Krämer", "kraemer"), ("Salz", "salz"), ("Tuch", "tuch"), ("Korn", "korn")].into_iter().find(|n| m.name.starts_with(n.0));
            return bild("gesicht", &format!("haendler_{}", n.map_or("kraemer", |n| n.1)));
        }
        (Rolle::Fremder, _) => {
            let f = crate::leute::fremde::fremd(m);
            if !f.bild.is_empty() {
                return bild("gesicht", f.bild);
            }
        }
        _ => {}
    }
    bildnis(m.wer, m.gesicht)
}
/// The portrait of somebody from the village, even of one who has left.
pub(super) fn bildnis(wer: regeln::leute::Wer, gesicht: u8) -> Option<Gd<Texture2D>> {
    let art = match wer {
        regeln::leute::Wer::Mann => "mann",
        regeln::leute::Wer::Frau => "frau",
        regeln::leute::Wer::Kind => "kind",
    };
    let n = regeln::leute::koepfe(wer);
    // Painted once, and three times as a cousin of it by werkzeug/bildnisse.py.
    let vetter = [String::new(), "_1".into(), "_2".into(), "_3".into()][(gesicht / n % 4) as usize].clone();
    bild("gesicht", &format!("{art}{}{vetter}", gesicht % n)).or_else(|| bild("knopf", "leute"))
}
