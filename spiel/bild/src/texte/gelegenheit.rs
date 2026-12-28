//! The words for everything the director shows. Every module writes its own under its own number.
use super::faelle::{FAELLE, Wort};
use crate::geschichten::setze;
use regeln::gelegenheit::{Fall, Gelegenheit, Ruf};

/// Cases that do not come from the village: number and words, as in faelle.rs. Put yours here.
const ANDERE: &[(Fall, Wort)] = &[];

fn worte(was: Fall) -> Option<&'static Wort> {
    match was {
        Fall::Dorf(k) => FAELLE.get(k as usize),
        _ => ANDERE.iter().find(|x| x.0 == was).map(|x| &x.1),
    }
}
/// The slip at the edge.
pub fn frage(was: Fall, namen: &str) -> String {
    setze(worte(was).map_or("{n} möchte dich etwas fragen", |w| w.0), namen, 0)
}
/// What the one or the other one says. The other one says nothing if it is not their matter.
pub fn frage_sagt(g: &Gelegenheit, zweiter: bool) -> String {
    setze(worte(g.was).map_or("", |w| if zweiter { w.2 } else { w.1 }), &g.namen, 0)
}
pub fn wegwort(g: &Gelegenheit, k: usize) -> String {
    setze(worte(g.was).and_then(|w| w.3.get(k)).map_or("", |w| w.0), &g.namen, 0)
}
/// How it went, also if nobody answered.
pub fn beschluss(was: Fall, namen: &str, weg: Option<u8>) -> String {
    setze(worte(was).map_or("", |w| weg.map_or(w.4, |k| w.3.get(k as usize).map_or("", |w| w.1))), namen, 0)
}
/// What people say of the lord.
pub fn ruf(r: Ruf) -> &'static str {
    match r {
        Ruf::Streng => "streng",
        Ruf::Mild => "mild",
        Ruf::Geizig => "geizig",
        Ruf::Freigebig => "großzügig",
        Ruf::Gerecht => "gerecht",
        Ruf::Parteiisch => "parteiisch",
    }
}
