//! Somebody called while one was at something: what that was, and the way back to it.
use crate::*;

/// So long the way back is offered, in seconds at the table.
const GILT: f32 = 120.;

#[derive(Clone)]
pub(crate) struct Rueckweg {
    modus: Modus,
    wahl: Wahl,
    gruppe: Option<usize>,
    linie: Vec<Ort>,
    dreh: Option<f32>,
    blick: kamera::Blick,
    bis: f32,
}
impl Rueckweg {
    /// What to show for it.
    pub(crate) fn zeichen(&self) -> (Modus, Wahl) {
        (self.modus, self.wahl)
    }
}
impl Spiel {
    /// Before a slip leads away. Who follows one slip after the other still comes back to where the first one found them.
    pub(crate) fn merke_rueckweg(&mut self, zu: &Wunsch) {
        let fuehrt_weg = matches!(zu, Wunsch::Hin(_) | Wunsch::Nah(_) | Wunsch::Wahl(Wahl::Bau(_) | Wahl::Mensch(_)));
        let baut = !matches!(self.modus, Modus::Schau);
        if !fuehrt_weg || self.rueckweg.is_some() && !baut {
            return;
        }
        let Some(t) = &self.teile else { return };
        self.rueckweg =
            Some(Rueckweg { modus: self.modus, wahl: self.wahl, gruppe: self.gruppe, linie: self.linie.clone(), dreh: self.dreh, blick: t.kamera.soll, bis: self.uhr + GILT });
    }
    /// It is of no use any more once something new has been taken up, or one stands there again.
    pub(crate) fn rueckweg_gilt(&mut self, t: &Teile) {
        let Some(r) = &self.rueckweg else { return };
        let neues = !matches!(self.modus, Modus::Schau | Modus::Wache | Modus::Posten(_)) || self.gruppe.is_some();
        let da = r.modus == Modus::Schau && self.wahl == r.wahl && abstand([t.kamera.soll.x, t.kamera.soll.z], [r.blick.x, r.blick.z]) < 3.;
        let fort = match (r.modus, r.wahl) {
            (Modus::Versetzen(id), _) | (_, Wahl::Mensch(id)) => self.welt.wer(id).is_none(),
            (Modus::Revier(id) | Modus::Posten(id), _) | (_, Wahl::Bau(id)) => self.welt.bau(id).is_none(),
            _ => false,
        };
        if neues || da || fort || self.uhr > r.bis {
            self.rueckweg = None;
        }
    }
    /// The same tool in the hand, the same spot in the picture.
    pub(crate) fn geh_rueckweg(&mut self) {
        let Some(r) = self.rueckweg.take() else { return };
        (self.modus, self.wahl, self.gruppe, self.linie, self.dreh, self.blatt) = (r.modus, r.wahl, r.gruppe, r.linie, r.dreh, None);
        if let Some(t) = &mut self.teile {
            (t.kamera.soll, t.kamera.bei) = (r.blick, None);
            t.tafel.vogt_sagt = None;
        }
    }
}
