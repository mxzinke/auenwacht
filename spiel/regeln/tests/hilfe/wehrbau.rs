//! How the stand-ins fence their village: take the suggested ring, later the better stage.
use regeln::*;

pub fn naechster(w: &Welt, bis: u8) -> Option<Befehl> {
    // Once every two minutes, and never while a wall is still going up.
    if bis == 0 || !w.erlaubt(Art::Mauer) || (w.zeit / 10.).round() as u64 % 12 > 1 || w.bauten.iter().any(|b| b.art.wehr() && !b.fertig()) {
        return None;
    }
    if !w.bauten.iter().any(|b| b.art.wehr()) {
        // Trees first for roofs, then for points.
        let genug = w.bestand(Ware::Stamm) >= 12 && w.dorf().count() >= 24;
        return genug.then(|| w.ring_vorschlag()).flatten().map(|punkte| Befehl::Zug { punkte, zu: true });
    }
    w.ausbau().filter(|a| a.0 < bis && w.bestand(Ware::Stein) >= 16 && w.dorf().count() >= 60).map(|_| Befehl::Ausbau)
}
