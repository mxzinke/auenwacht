//! The village chronicle: what the lord has decided that somebody will remember, and what became of it. Only the last ones.
use crate::Welt;
use crate::gelegenheit::{Fall, Folge, Gelegenheit};
use crate::leute::Wer;
use crate::nachspiel::{Ausweg, Wo};
use crate::vergehen::{Kunde, RAEUBER, URTEIL};
use serde::{Deserialize, Serialize};

/// So many lines, the oldest go first.
pub const ZEILEN: usize = 48;
/// A house that was moved less than this will have forgotten it by tomorrow.
const WICHTIG: f32 = 0.18;
/// So many thalers are worth a line.
const TEUER: i32 = 6;

/// What became of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Danach {
    Wieder(Wo, String, bool),
    Vergessen(String, Ausweg),
    Kunde(Kunde, String),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eintrag {
    pub tag: u32,
    pub was: Fall,
    pub weg: u8,
    pub namen: String,
    /// The faces of those it was about, even if they are long gone.
    pub koepfe: Vec<(Wer, u8)>,
    pub danach: Vec<Danach>,
}
fn zaehlt(g: &Gelegenheit, weg: u8) -> bool {
    let Some(w) = g.wege.get(weg as usize) else { return false };
    match g.was {
        // Looking into it is no verdict yet.
        Fall::Vergehen(k) => (URTEIL..RAEUBER).contains(&k) || k == RAEUBER && weg < 3,
        // The first word between us and a neighbour.
        crate::stunde::GRUSS => true,
        _ => w.taler.abs() >= TEUER || w.folgen.iter().any(|f| matches!(f, Folge::Dank(_, x) if x.abs() >= WICHTIG) || matches!(f, Folge::Spaeter(..))),
    }
}
impl Welt {
    pub(crate) fn chronik_schreibt(&mut self, g: &Gelegenheit, weg: Option<u8>) {
        let Some(weg) = weg.filter(|&k| zaehlt(g, k)) else { return };
        let koepfe = [Some(g.mensch), g.zweiter].into_iter().flatten().filter_map(|i| self.wer(i)).map(|m| (m.wer, m.gesicht)).collect();
        self.dorfchronik.push(Eintrag { tag: self.tag(), was: g.was, weg, namen: g.namen.clone(), koepfe, danach: vec![] });
        let zuviel = self.dorfchronik.len().saturating_sub(ZEILEN);
        self.dorfchronik.drain(..zuviel);
    }
    /// It has come up again: under the same line, not as another one.
    pub(crate) fn chronik_danach(&mut self, passt: impl Fn(&Eintrag) -> bool, wie: Danach) {
        if let Some(e) = self.dorfchronik.iter_mut().rev().find(|e| passt(e) && e.danach.len() < 3) {
            e.danach.push(wie);
        }
    }
}
