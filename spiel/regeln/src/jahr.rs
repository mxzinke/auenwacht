//! The steward keeps a book, one page a year. On the first morning of spring he reads it to us.
use crate::bauen::Art;
use crate::herren::Herr;
use crate::leute::Wer;
use crate::vorfall::Sache;
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{JAHRESZEIT, Welt};
use serde::{Deserialize, Serialize};

/// He reads at this hour: after the grown children have shown their new clothes.
pub const LIEST: u32 = 10;
/// A page with less than half a year on it is not worth turning.
const HALB: u32 = 2 * JAHRESZEIT;

/// What one laughed about most.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Komisch {
    pub was: Was,
    /// Which wording it had.
    pub nr: u8,
    pub tag: u32,
    /// Whom it happened to: head and face, for even who has moved away gets his picture.
    pub wer: Option<(Wer, u8)>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Seite {
    /// Counted from one, and the day on which the page begins.
    pub jahr: u32,
    pub seit: u32,
    pub geboren: Vec<String>,
    pub gross: u16,
    pub zugezogen: u16,
    pub gestorben: Vec<String>,
    pub weggezogen: u16,
    pub gebaut: Vec<Art>,
    pub ein: i32,
    pub aus: i32,
    /// Heads on the first and on the last day.
    pub koepfe: [u16; 2],
    pub streng: bool,
    pub fehde: Option<(Herr, bool)>,
    pub komisch: Option<Komisch>,
    komik: u8,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Jahrbuch {
    pub seite: Seite,
    /// The last full page.
    pub gelesen: Option<Seite>,
    /// Every year in one line: heads and thalers.
    pub reihe: Vec<(u16, i32)>,
}
/// How long one still talks about it.
fn komik(was: &Was) -> u8 {
    match was {
        Was::Ausgang(s, _, k) => match s {
            Sache::Klein(_) => 60 + (k.unsigned_abs() % 7) as u8,
            Sache::Schlafwandler => 90,
            Sache::Wette | Sache::Zecher => 75,
            Sache::Hahn | Sache::Raschelt | Sache::Fremder(_) => 65,
            Sache::Hochzeit | Sache::Fund => 40,
            _ => 25,
        },
        // A captain with a broom.
        Was::Fehde(_, crate::fehde::Kunde::Sieg) => 95,
        _ => 0,
    }
}
impl Welt {
    /// Everything that is said in the village goes past him.
    pub(crate) fn notiere(&mut self, was: &Was, nr: u8) {
        let (tag, lustig) = (self.tag(), komik(was));
        // Of two that are equally good the later one, but not always.
        let besser = lustig > 0 && (lustig, (tag * 7 + nr as u32) % 5) > (self.jahrbuch.seite.komik, 2);
        let wer = match was {
            Was::Ausgang(_, n, _) if besser => self.leute.iter().find(|m| m.name == *n || n.starts_with(&format!("{}|", m.name))).map(|m| (m.wer, m.gesicht)),
            _ => None,
        };
        let s = &mut self.jahrbuch.seite;
        match was {
            Was::Geboren(kind, _) => s.geboren.push(kind.clone()),
            Was::Erwachsen(..) => s.gross += 1,
            Was::Zuzug(_, n) => s.zugezogen += *n as u16,
            Was::Tot(n, _) => s.gestorben.push(n.clone()),
            Was::Fertig(a) if *a != Art::Weg && !a.wehr() => s.gebaut.push(*a),
            Was::Fehde(h, crate::fehde::Kunde::Sieg) => s.fehde = Some((*h, true)),
            Was::Fehde(h, crate::fehde::Kunde::Besiegt) => s.fehde = Some((*h, false)),
            _ => {}
        }
        if besser {
            s.komik = lustig;
            s.komisch = Some(Komisch { was: was.clone(), nr, tag, wer });
        }
    }
    pub(crate) fn jahr_stunde(&mut self, h: u32) {
        let (tag, koepfe) = (self.tag(), self.einwohner() as u16);
        if self.jahrbuch.seite.jahr == 0 {
            self.jahrbuch.seite = Seite { jahr: self.jahr() + 1, seit: tag, koepfe: [koepfe; 2], ..Default::default() };
        }
        self.jahrbuch.seite.koepfe[1] = koepfe;
        self.jahrbuch.seite.streng |= self.jahreszeit() == 3 && self.strenger_winter();
        if h != LIEST || tag % (4 * JAHRESZEIT) != 0 || tag == 0 {
            return;
        }
        let neu = Seite { jahr: self.jahr() + 1, seit: tag, koepfe: [koepfe; 2], ..Default::default() };
        let alt = std::mem::replace(&mut self.jahrbuch.seite, neu);
        self.jahrbuch.reihe.push((koepfe, self.taler));
        let lang = tag - alt.seit >= HALB;
        self.jahrbuch.gelesen = Some(alt);
        // A small village knows by heart what has happened.
        if lang && self.rang >= Rang::Marktflecken {
            let ort = self.bauten[0].tuer();
            self.melde(Was::Jahr(self.jahr()), ort);
        }
    }
    pub(crate) fn jahr_bucht(&mut self, n: i32) {
        let s = &mut self.jahrbuch.seite;
        if n > 0 { s.ein += n } else { s.aus -= n }
    }
}
