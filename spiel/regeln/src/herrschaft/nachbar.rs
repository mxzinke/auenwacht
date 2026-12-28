//! In a wide land the three old lords are nobody: whoever asks for boards, sends families or stands at the feast is one of those who
//! really live over there, and what they think of us is what they remember. `Herr` is then only a number, the first of them is number 0.
//! A small valley, and a save from before there were lordships, keeps Kuno, Walburga and Ambros.
use super::{Seite, Tat};
use crate::herren::{Herr, SCHUETZT};
use crate::leute::Wer;
use crate::{Vorrat, Ware, Welt};

impl Welt {
    /// Whether real neighbours live here.
    pub fn echte_nachbarn(&self) -> bool {
        !self.herrschaften.liste.is_empty()
    }
    /// Whoever can ask us for something: over there nobody who is not there, and nobody whose village is ours.
    pub fn herren_da(&self) -> Vec<Herr> {
        let da = |h: &Herr| !self.echte_nachbarn() || self.herrschaft(*h as u8).is_some_and(|x| x.vogtei.is_none());
        Herr::ALLE.into_iter().filter(da).collect()
    }
    /// As one speaks of him.
    pub fn herr_name(&self, h: Herr) -> String {
        self.herrschaft(h as u8).map_or(h.name().into(), |x| format!("{} von {}", x.haus.herr.name, x.name))
    }
    /// The same, short: for a list.
    pub fn herr_haus(&self, h: Herr) -> &str {
        self.herrschaft(h as u8).map_or(h.name(), |x| &x.name)
    }
    pub(crate) fn herr_wer(&self, h: Herr) -> Wer {
        self.herrschaft(h as u8).map_or(h.wer(), |x| x.haus.herr.wer)
    }
    pub(crate) fn herr_gesicht(&self, h: Herr) -> u8 {
        self.herrschaft(h as u8).map_or(200, |x| x.haus.herr.gesicht)
    }
    /// What he thinks of us, -3 to 5.
    pub fn herrengunst(&self, h: Herr) -> i32 {
        match self.herrschaft(h as u8) {
            Some(_) => (self.gunst_von(h as u8, Seite::Wir).round() as i32).clamp(-3, 5),
            None if self.echte_nachbarn() => 0,
            None => self.herren.gunst[h as usize],
        }
    }
    /// How far our name goes. A village of ours over there will not speak against us.
    pub fn ansehen(&self) -> i32 {
        if !self.echte_nachbarn() {
            return self.herren.gunst.iter().sum();
        }
        self.herrschaften.liste.iter().map(|h| if h.vogtei.is_some() { SCHUETZT } else { (self.gunst_von(h.nr, Seite::Wir).round() as i32).clamp(-3, 5) }).sum()
    }
    /// A favour, or a word we have not kept. They remember it like everything else.
    pub(crate) fn gunst_merken(&mut self, h: Herr, wie: i32) {
        let (was, mass) = if wie > 0 { (Tat::Hilfe, 0.5) } else { (Tat::Wortbruch, 0.35) };
        self.tat_merken(h as u8, Seite::Wir, was, mass * wie.abs() as f32);
    }
    /// What he can pay for a favour: real lords have a real chest.
    pub(crate) fn herr_kann_zahlen(&self, h: Herr, taler: i32) -> bool {
        self.herrschaft(h as u8).is_none_or(|x| !self.bindung_an_uns(h as u8).gesperrt && x.buch.taler >= taler as f32 && !self.feindlich(h as u8) && !x.besiegt)
    }
    /// It comes out of his chest, and what we have brought lies in his store.
    pub(crate) fn herr_zahlt(&mut self, h: Herr, taler: i32, ware: Option<(Ware, u16)>) {
        if let Some(x) = self.herrschaften.liste.get_mut(h as usize) {
            x.buch.taler = (x.buch.taler - taler as f32).max(0.);
            x.buch.einlagern(&Vorrat::von(ware.as_slice()));
            if let Some((w, n)) = ware {
                self.handelsgut_geliefert(h as u8, w, n);
            }
        }
    }
}
