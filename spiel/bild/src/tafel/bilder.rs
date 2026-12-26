//! The pictures of the panels, each read once, and what belongs to which thing.
use super::*;

thread_local! {
    /// Every sign stays in memory, or each opened sheet would read its pictures from the disk again.
    static BILDER: RefCell<std::collections::HashMap<String, Option<Gd<Texture2D>>>> = RefCell::default();
    /// The valley from above, as long as nothing on it has changed.
    static KAESTEN: RefCell<std::collections::HashMap<(String, u32), Gd<StyleBoxTexture>>> = RefCell::default();
    pub(super) static KARTE_HIER: RefCell<Option<(u64, u64, Gd<Texture2D>)>> = RefCell::default();
}
pub fn vergiss() {
    BILDER.with(|b| b.borrow_mut().clear());
    KARTE_HIER.with(|b| b.borrow_mut().take());
    KAESTEN.with(|b| b.borrow_mut().clear());
}
pub fn bild(ordner: &str, name: &str) -> Option<Gd<Texture2D>> {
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
    let neu = crate::formen::hole(&pfad);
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
    KAESTEN.with(|k| k.borrow_mut().entry((name.into(), luft.to_bits())).or_insert_with(|| kasten(name, luft)).clone())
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
        (Rolle::Fremder, _) if regeln::meister::kopf(m.gesicht).is_some() => {}
        (Rolle::Fremder, _) if m.gesicht == regeln::bulle::KOPF => {}
        (Rolle::Fremder, _) if m.gesicht == regeln::kirche::MEISTERKOPF => return bild("gesicht", "mann3"),
        (Rolle::Fremder, _) if m.name.contains(" von ") || m.name.starts_with("Haupt") && !m.name.contains("a. D.") => {
            return bild("gesicht", if art == "frau" { "frau4" } else { "fremd_soldat" });
        }
        (Rolle::Fremder, _) if m.name == "Bruder Ingbert" => return bild("gesicht", "mann5"),
        (Rolle::Fremder, _) if m.name == "Graf Kuno" => return bild("gesicht", "mann7"),
        (Rolle::Fremder, _) if m.name == "Frau Walburga" => return bild("gesicht", "frau2"),
        (Rolle::Fremder, _) if m.name == "Abt Ambros" => return bild("gesicht", "mann5_1"),
        // An aunt looks like everybody's aunt.
        (Rolle::Fremder, _) if m.gesicht >= regeln::beistand::MUHME => return bild("gesicht", "frau3_2"),
        (Rolle::Fremder, _) => {
            let n = ["spielmann", "bader", "soldat", "pilger", "gauner"].get((m.gesicht.max(40) as usize - 40) / 7);
            return bild("gesicht", &format!("fremd_{}", n.unwrap_or(&"bote")));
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
