//! What lords can offer each other, how somebody makes up his mind about it, and what holds afterwards.
use super::rotte::{Macht, aussicht};
use super::wesen::Trachten;
use super::{Herrschaft, Herrschaften, Kunde, Seite, Tat};
use crate::kasse::Posten;
use crate::{JAHRESZEIT, Ware, Welt};
use serde::{Deserialize, Serialize};

/// Days a peace holds, and a year of tribute.
pub const FRIEDEN: u32 = 2 * JAHRESZEIT;
pub const JAHR: u32 = 4 * JAHRESZEIT;
/// Old enough to marry.
pub const HEIRATSALTER: u8 = 16;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Vertragsart {
    Frieden,
    Bund,
    /// `a` pays `b` so many thalers each season.
    Tribut(i32),
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Vertrag {
    pub a: Seite,
    pub b: Seite,
    pub was: Vertragsart,
    /// The last day it holds.
    pub bis: u32,
}
/// What a messenger has to say, seen from whoever has sent him.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Angebot {
    /// So many thalers, for nothing.
    Geschenk(i32),
    Weingabe,
    /// So much of this for so many thalers. He has it with him.
    Handel(Ware, u16, i32),
    /// Peace for two seasons, and so many thalers with it.
    Frieden(i32),
    Bund,
    /// So many thalers each season for a year, or else.
    Tribut(i32),
    /// The eldest unmarried child of a lord, with so many thalers.
    Heirat(i32),
    /// What a village of ours sends us, on a cart and in a purse. Nobody is asked.
    Abgabe(Ware, u16, i32),
}
impl Angebot {
    /// What comes with him on his cart.
    pub fn ladung(self) -> Option<(Ware, u16)> {
        match self {
            Angebot::Handel(w, n, _) | Angebot::Abgabe(w, n, _) if n > 0 => Some((w, n)),
            _ => None,
        }
    }
}
impl Herrschaften {
    /// 0 to 1: what a treaty between these two is worth, apart from the word of whoever gave it.
    pub fn bindung(&self, a: Seite, b: Seite) -> f32 {
        let zwischen = |v: &&Vertrag| (v.a, v.b) == (a, b) || (v.a, v.b) == (b, a);
        self.vertraege.iter().filter(zwischen).map(|v| if matches!(v.was, Vertragsart::Tribut(_)) { 0.8 } else { 1. }).fold(0., f32::max)
    }
    pub fn verbuendet(&self, a: Seite, b: Seite) -> bool {
        self.vertraege.iter().any(|v| v.was == Vertragsart::Bund && ((v.a, v.b) == (a, b) || (v.a, v.b) == (b, a)))
    }
}
impl Herrschaft {
    /// Who could marry: the eldest first.
    pub fn heiratsfaehig(&self) -> Option<usize> {
        let frei = |k: &(usize, &super::wesen::Person)| k.1.vergeben.is_none() && k.1.alter >= HEIRATSALTER;
        self.haus.kinder.iter().enumerate().filter(frei).max_by_key(|k| k.1.alter).map(|k| k.0)
    }
}
impl Welt {
    fn schreiben(&mut self, a: Seite, b: Seite, was: Vertragsart, tage: u32) {
        let bis = self.tag() + tage;
        self.herrschaften.vertraege.retain(|v| !((v.a, v.b) == (a, b) || (v.a, v.b) == (b, a)) || std::mem::discriminant(&v.was) != std::mem::discriminant(&was));
        self.herrschaften.vertraege.push(Vertrag { a, b, was, bis });
        self.zinspflicht();
    }
    pub(super) fn zinspflicht(&mut self) {
        let h = &mut self.herrschaften;
        h.zahlt_an = h.vertraege.iter().find_map(|v| match (v.was, v.a, v.b) {
            (Vertragsart::Tribut(_), Seite::Wir, Seite::Herr(n)) => Some(n),
            _ => None,
        });
    }
    /// Whoever goes for somebody he has a treaty with breaks his word. That is remembered over there, and by everybody else.
    pub(super) fn wort_brechen(&mut self, wer: Seite, gegen: Seite) {
        let vorher = self.herrschaften.vertraege.len();
        self.herrschaften.vertraege.retain(|v| !((v.a, v.b) == (wer, gegen) || (v.a, v.b) == (gegen, wer)));
        if self.herrschaften.vertraege.len() == vorher {
            return;
        }
        for nr in 0..self.herrschaften.liste.len() as u8 {
            let mass = if Seite::Herr(nr) == gegen { 1. } else { 0.4 };
            if Seite::Herr(nr) != wer {
                self.tat_merken(nr, wer, Tat::Wortbruch, mass);
            }
        }
        if let (Seite::Herr(nr), Seite::Wir) = (wer, gegen) {
            let bis = self.tag() + JAHR;
            self.herrschaften.ansprueche.push((nr, bis));
        }
        self.zinspflicht();
    }
    #[doc(hidden)]
    pub fn wort_probe(&mut self, wer: Seite, gegen: Seite) {
        self.wort_brechen(wer, gegen);
    }
    /// What somebody can put into the field.
    pub(super) fn macht_von(&self, s: Seite) -> Macht {
        match s {
            Seite::Wir => {
                let (n, lage) = self.unsere_wehr();
                Macht { koepfe: n, kraft: 1., lage }
            }
            Seite::Herr(n) => {
                let Some(h) = self.herrschaft(n) else { return Macht { koepfe: 0., kraft: 1., lage: 1. } };
                Macht { koepfe: h.buch.heer() as f32 + (h.buch.erwachsene() * 0.25).min(4.) * 0.45, kraft: 1.05, lage: 1.15 + 0.35 * h.buch.mauer as f32 }
            }
        }
    }
    fn blosse_macht(&self, s: Seite) -> Macht {
        Macht { lage: 1., ..self.macht_von(s) }
    }
    /// What a lord makes of such an offer, in thalers. Above nought he says yes.
    pub fn bedenkt(&self, nr: u8, von: Seite, was: Angebot) -> f32 {
        let Some(h) = self.herrschaft(nr) else { return -1. };
        let gunst = self.gunst_von(nr, von);
        let ruhe = (h.wesen.ziel == Trachten::Ruhe) as u8 as f32;
        match was {
            Angebot::Geschenk(_) | Angebot::Weingabe | Angebot::Abgabe(..) => 1.,
            Angebot::Handel(w, n, t) => {
                let braucht = if w == h.wesen.mangel { 1.6 } else { 0.9 };
                if h.buch.taler < t as f32 { -1. } else { w.wert() as f32 * n as f32 * braucht - t as f32 + gunst }
            }
            Angebot::Frieden(t) => {
                let will = match von {
                    Seite::Wir => self.erwaegt(nr),
                    Seite::Herr(n) => self.erwaegt_gegen(nr, n),
                }
                .map_or(0., |e| e.wert.max(0.));
                let schaden = h.gedaechtnis.0.iter().filter(|e| e.von == von && e.was == Tat::Tote).map(|e| e.mass).sum::<f32>();
                t as f32 + 3. * gunst + 10. * ruhe + 12. * schaden + 8. - will
            }
            Angebot::Bund => {
                let feinde = (0..self.herrschaften.liste.len() as u8).filter(|&o| o != nr && Seite::Herr(o) != von && self.gunst_von(nr, Seite::Herr(o)) < -2.).count() as f32;
                let schwach = 1. - (self.blosse_macht(Seite::Herr(nr)).koepfe / self.blosse_macht(von).koepfe.max(1.)).min(1.);
                6. * gunst - 16. + 8. * feinde + 12. * schwach + 4. * ruhe
            }
            Angebot::Tribut(t) => {
                // Pays as long as that is cheaper than what would happen otherwise.
                let p = aussicht(self.blosse_macht(von), self.macht_von(Seite::Herr(nr)));
                if h.buch.taler < t as f32 { -1. } else { p * (h.buch.taler * 0.4 + h.buch.heer() as f32 * 14.) - 4. * t as f32 - 40. * h.wesen.wagemut * (1. - p) - 6. }
            }
            Angebot::Heirat(t) => {
                if h.heiratsfaehig().is_none() {
                    -1.
                } else {
                    7. * gunst + 0.3 * t as f32 - 24. + 6. * self.anteil(von) * 10. * (h.wesen.ziel == Trachten::Ansehen) as u8 as f32
                }
            }
        }
    }
    /// Also used for letters which were already on their way when an older game was saved.
    pub fn angebot_gesperrt(&self, nr: u8, was: Angebot) -> Option<&'static str> {
        match was {
            Angebot::Handel(..) if self.bindung_an_uns(nr).gesperrt => Some("Du hast den Handel mit diesem Haus gesperrt."),
            Angebot::Bund if self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(nr)) => Some("Ihr seid schon verbündet."),
            Angebot::Heirat(_) if self.herrschaften.ehen.contains(&nr) => Some("Eure Häuser sind schon verwandt."),
            Angebot::Heirat(_) if self.hochzeiten_frei() == 0 => Some("Du hast keine Hochzeit mehr frei."),
            Angebot::Heirat(_) | Angebot::Handel(..) if self.herrschaft(nr).is_none_or(|h| h.vogtei.is_some()) => Some("Dieses Haus ist nicht mehr frei."),
            _ => None,
        }
    }
    /// What comes of it as soon as somebody has said yes or no.
    pub(super) fn gilt(&mut self, von: Seite, an: Seite, was: Angebot, ja: bool) {
        let merkt = |w: &mut Welt, wer: Seite, ueber: Seite, t: Tat, mass: f32| {
            if let Seite::Herr(n) = wer {
                w.tat_merken(n, ueber, t, mass);
            }
        };
        if !ja {
            // Whoever has threatened does not like to hear no; whoever has asked nicely shrugs.
            if let Angebot::Tribut(_) = was {
                merkt(self, von, an, Tat::Drohung, 1.);
            }
            return;
        }
        let zahlt = |w: &mut Welt, wer: Seite, wem: Seite, t: i32| {
            w.kasse_von(wer, -t);
            w.kasse_von(wem, t);
        };
        match was {
            Angebot::Weingabe => {
                merkt(self, an, von, Tat::Geschenk, 1.);
            }
            Angebot::Geschenk(t) => {
                zahlt(self, von, an, t);
                merkt(self, an, von, Tat::Geschenk, (t as f32 / 25.).min(2.));
            }
            Angebot::Handel(w, n, t) => {
                if von == Seite::Wir {
                    self.kasse_von(an, -t);
                    self.bucht(Posten::Herren, t);
                } else {
                    zahlt(self, an, von, t);
                }
                for (s, k) in [(von, -1.), (an, 1.)] {
                    if let Seite::Herr(h) = s {
                        let h = &mut self.herrschaften.liste[h as usize];
                        if k > 0. {
                            h.buch.einlagern(&crate::Vorrat::von(&[(w, n)]));
                        } else if w == h.wesen.ueberfluss {
                            h.buch.waren = (h.buch.waren - n as f32).max(0.);
                        }
                    }
                }
                if let (Seite::Wir, Seite::Herr(nr)) = (von, an) {
                    self.nachbar_beliefert(nr, w, n);
                }
                merkt(self, an, von, Tat::Handel, 1.);
                merkt(self, von, an, Tat::Handel, 1.);
            }
            Angebot::Frieden(t) => {
                zahlt(self, von, an, t);
                self.schreiben(von, an, Vertragsart::Frieden, FRIEDEN);
                if let (Seite::Wir, Seite::Herr(nr)) | (Seite::Herr(nr), Seite::Wir) = (von, an) {
                    self.waffenruhe(nr);
                }
            }
            Angebot::Bund => {
                self.schreiben(von, an, Vertragsart::Bund, JAHR);
                merkt(self, an, von, Tat::Wort, 1.);
                merkt(self, von, an, Tat::Wort, 1.);
            }
            Angebot::Tribut(t) => {
                self.schreiben(an, von, Vertragsart::Tribut(t), JAHR);
                merkt(self, an, von, Tat::Drohung, 1.5);
                if von == Seite::Wir {
                    self.kasse_von(an, -t);
                    self.bucht(Posten::Herren, t);
                } else {
                    zahlt(self, an, von, t);
                }
            }
            Angebot::Heirat(t) => self.heiraten(von, an, t),
            Angebot::Abgabe(_, _, t) => self.kasse_von(an, t),
        }
    }
    /// Into the chest of somebody, or out of it.
    pub(super) fn kasse_von(&mut self, s: Seite, t: i32) {
        match s {
            Seite::Wir => self.bucht(if t > 0 { Posten::Dank } else { Posten::Einkauf }, t),
            Seite::Herr(n) => {
                let b = &mut self.herrschaften.liste[n as usize].buch;
                b.taler = (b.taler + t as f32).max(0.);
            }
        }
    }
    /// A child of theirs moves in with the other house. From then on both are family, and if nobody else is left they inherit.
    pub(super) fn heiraten(&mut self, von: Seite, an: Seite, mitgift: i32) {
        // Whose child it is: that of the lord who offers it, or of the one we have asked.
        let (kind, wohin) = if let Seite::Herr(n) = von {
            (n, an)
        } else if let Seite::Herr(n) = an {
            (n, von)
        } else {
            return;
        };
        if wohin == Seite::Wir && self.angebot_gesperrt(kind, Angebot::Heirat(mitgift)).is_some() {
            return;
        }
        if let Some(k) = self.herrschaft(kind).and_then(|h| h.heiratsfaehig()) {
            self.herrschaften.liste[kind as usize].haus.kinder[k].vergeben = Some(wohin);
        } else if wohin != Seite::Wir {
            return;
        }
        self.kasse_von(von, -mitgift);
        self.kasse_von(an, mitgift);
        if wohin == Seite::Wir {
            self.feste_feiern(crate::fest::Anlass::Hochzeit);
            self.herrschaften.ehen.push(kind);
        }
        self.tat_merken(kind, wohin, Tat::Heirat, 1.);
        if let Seite::Herr(n) = wohin {
            self.tat_merken(n, Seite::Herr(kind), Tat::Heirat, 1.);
        }
        self.schreiben(von, an, Vertragsart::Bund, 4 * JAHR);
    }
    /// At the beginning of a day: treaties run out, and on the first of a season whoever has to pays.
    pub(super) fn vertraege_tag(&mut self) {
        let tag = self.tag();
        self.herrschaften.vertraege.retain(|v| v.bis >= tag);
        self.herrschaften.ansprueche.retain(|a| a.1 >= tag);
        self.zinspflicht();
        if tag % JAHRESZEIT != 0 {
            return;
        }
        let faellig: Vec<(Seite, Seite, i32)> =
            self.herrschaften.vertraege.iter().filter_map(|v| if let Vertragsart::Tribut(t) = v.was { Some((v.a, v.b, t)) } else { None }).collect();
        for (a, b, t) in faellig {
            let hat = match a {
                Seite::Wir => self.taler,
                Seite::Herr(n) => self.herrschaften.liste[n as usize].buch.taler as i32,
            };
            if hat < t {
                self.wort_brechen(a, b);
                if let (Seite::Wir, Seite::Herr(n)) = (a, b) {
                    let name = self.herrschaften.liste[n as usize].name.clone();
                    self.melde(crate::welt::Was::Herrschaft(n, name, Kunde::Zahlungslos), self.bauten[0].tuer());
                }
                continue;
            }
            self.kasse_von(a, -t);
            self.kasse_von(b, t);
            if let (Seite::Wir, Seite::Herr(n)) | (Seite::Herr(n), Seite::Wir) = (a, b) {
                let name = self.herrschaften.liste[n as usize].name.clone();
                self.melde(crate::welt::Was::Herrschaft(n, name, Kunde::Tribut(if a == Seite::Wir { -t } else { t })), self.bauten[0].tuer());
            }
        }
    }
}
