//! Small deeds the rules think worth it just now: the reason, the deed, and one click does it.
use super::*;
use regeln::handgriff::{Griff, Handgriff, Weil};
use std::cell::RefCell;

thread_local! {
    /// For which second they were looked for. Signs, panels and steward all ask in the same picture.
    static GRIFFE: RefCell<((u64, u64), Vec<Handgriff>)> = const { RefCell::new(((0, u64::MAX), vec![])) };
}
/// What is worth a click right now, at most one second old.
pub fn griffe(welt: &Welt) -> Vec<Handgriff> {
    let jetzt = (welt.kennung ^ welt.saat, welt.takt / 10);
    GRIFFE.with_borrow_mut(|g| {
        if g.0 != jetzt || g.1.iter().any(|h| getan(welt, h)) {
            *g = (jetzt, welt.handgriffe());
        }
        g.1.clone()
    })
}
/// A click between two steps shows at once.
fn getan(welt: &Welt, h: &Handgriff) -> bool {
    match h.griff {
        Griff::Zuerst(b) => welt.zuerst == Some(b),
        Griff::Umsetzen(m, b) => welt.wer(m).is_none_or(|m| m.arbeit == Some(b)),
        Griff::Hilf(h) => welt.haushalt(h).is_none(),
    }
}
/// Why, and what to do: the two signs beside Wendelin, and the one over somebody's head.
pub fn griffzeichen(welt: &Welt, h: &Handgriff) -> [Zeichen; 2] {
    let art = |id: u32| welt.bau(id).map_or(Art::Wohnhaus, |b| b.art);
    let warum = match (h.weil, h.griff) {
        (Weil::Hunger, _) => ("grund", "hunger".into()),
        (Weil::Kalt, _) => ("grund", "kalt".into()),
        (Weil::Dach, _) => ("grund", "keindach".into()),
        (Weil::Baustoff(w), _) => warenbild(w),
        (_, Griff::Umsetzen(_, b) | Griff::Zuerst(b)) => hausbild(art(b)),
        _ => ("grund", "fehlt".into()),
    };
    let was = match h.griff {
        Griff::Zuerst(_) => ("knopf", "zuerst".into()),
        Griff::Umsetzen(..) => ("knopf", "leute".into()),
        Griff::Hilf(_) => warenbild(if h.weil == Weil::Kalt { Ware::Brennholz } else { Ware::Kohl }),
    };
    [warum, was]
}
/// The most useful one: a house that is cold or hungry now, or the rest, which waits behind roofs and trades.
pub(super) fn handgriff(welt: &Welt, schmerzt: bool) -> Option<Rat> {
    let h = griffe(welt).into_iter().find(|h| matches!(h.griff, Griff::Hilf(_)) == schmerzt)?;
    let [warum, was] = griffzeichen(welt, &h);
    Some(Rat { text: texte::handgriff_rat(welt, &h), warum, was, art: None, tu: Wunsch::Tu(h.befehl()), eilt: false })
}
