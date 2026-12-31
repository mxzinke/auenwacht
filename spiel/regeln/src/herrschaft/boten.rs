//! Messengers. Whatever two lords have to say to each other somebody carries there on foot, and the answer comes back the same way.
use super::heerweg::{laenge, punkt};
use super::vertrag::{Angebot, Vertragsart};
use super::wesen::{Kriegsart, Trachten};
use super::{Kunde, Seite};
use crate::bauen::Nein;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{NAMEN_F, NAMEN_M, Was};
use crate::{Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Metres a second on the road, as long as nobody sees them, and from where on somebody does.
const TEMPO: f32 = 2.2;
const NAH: f32 = 110.;
/// Days between two messages of one lord to us.
const PAUSE: u32 = 4;
/// Thalers a lord pays out of one hand, and a load he sends.
const LADUNG: u16 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Botenstand {
    Hin,
    /// Stands before the castle and wants an answer. By the evening of the next day he goes without one.
    Wartet,
    Zurueck,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bote {
    pub id: u32,
    pub von: Seite,
    pub an: Seite,
    pub was: Angebot,
    pub stand: Botenstand,
    pub seit: f64,
    pub antwort: Option<bool>,
    /// Who it is, as soon as he is somebody one can see. Ours is one of us all the way.
    pub mensch: Option<u32>,
    /// His road, how many metres of it lie behind him, and where that is.
    pub strecke: Vec<Ort>,
    pub gelaufen: f32,
    pub wo: Ort,
}
impl Welt {
    /// What our messenger would be told, as far as one can guess: nought is a shrug. None if nobody can go.
    pub fn botenrat(&self, nr: u8, was: Angebot) -> Result<f32, Nein> {
        self.herrschaft(nr).filter(|h| h.vogtei.is_none()).ok_or(Nein::Gesperrt)?;
        let kostet = match was {
            Angebot::Geschenk(t) | Angebot::Frieden(t) | Angebot::Heirat(t) => t,
            _ => 0,
        };
        let sinnvoll = match was {
            Angebot::Handel(..) | Angebot::Abgabe(..) => false,
            Angebot::Weingabe => self.weinfass().is_some(),
            Angebot::Geschenk(t) | Angebot::Tribut(t) => t > 0,
            Angebot::Frieden(t) => {
                t >= 0
                    && !self
                        .herrschaften
                        .vertraege
                        .iter()
                        .any(|v| v.was == Vertragsart::Frieden && (v.a == Seite::Herr(nr) || v.b == Seite::Herr(nr)) && (v.a == Seite::Wir || v.b == Seite::Wir))
            }
            Angebot::Bund => !self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(nr)),
            Angebot::Heirat(_) => false, // Only old saves still carry such a letter.
        };
        if !sinnvoll || self.herrschaften.boten.iter().any(|b| b.von == Seite::Wir && b.an == Seite::Herr(nr)) || self.bote_waehlen().is_none() {
            return Err(Nein::Gesperrt);
        }
        if self.taler < kostet {
            return Err(Nein::Taler);
        }
        Ok(self.bedenkt(nr, Seite::Wir, was))
    }
    /// Whether anybody at all could go just now.
    pub fn bote_frei(&self) -> bool {
        self.bote_waehlen().is_some()
    }
    /// Somebody with good legs who is not needed elsewhere just now.
    fn bote_waehlen(&self) -> Option<u32> {
        let frei = |m: &&Mensch| {
            m.id != 0
                && m.wer != Wer::Kind
                && m.tauglich()
                && m.rotte.is_none()
                && m.bote.is_none()
                && !self.ist_wache(m)
                && m.traegt().is_none()
                && m.gegner.is_none()
                && m.fuhre == Fuhre::Hand
                && m.miliz == 0
        };
        self.dorf().filter(frei).min_by_key(|m| (m.arbeit.is_some(), m.drin.is_some(), m.id)).map(|m| m.id)
    }
    fn weinfass(&self) -> Option<usize> {
        self.bauten.iter().position(|b| b.fertig() && b.art != crate::Art::Marktplatz && self.abgabe(b, crate::Ware::Wein) && self.uebrig(b, crate::Ware::Wein) > 0)
    }
    pub(crate) fn bote_senden(&mut self, nr: u8, was: Angebot) -> Result<(), Nein> {
        self.botenrat(nr, was)?;
        let wer = self.bote_waehlen().ok_or(Nein::Gesperrt)?;
        let strecke = self.weg_zu(nr).filter(|w| w.len() > 1).ok_or(Nein::KeinWeg)?;
        if was == Angebot::Weingabe {
            let i = self.weinfass().ok_or(Nein::Gesperrt)?;
            self.bauten[i].entnehmen(crate::Ware::Wein, 1);
            self.verbrauche(crate::Ware::Wein, 1);
        }
        let id = self.bote_neu(Seite::Wir, Seite::Herr(nr), was, strecke);
        self.herrschaften.boten.last_mut().unwrap().mensch = Some(wer);
        let i = self.leute.iter().position(|m| m.id == wer).unwrap();
        self.leute[i].bote = Some(id);
        self.neu_planen(i);
        Ok(())
    }
    fn bote_neu(&mut self, von: Seite, an: Seite, was: Angebot, strecke: Vec<Ort>) -> u32 {
        let id = self.herrschaften.nummer();
        let wo = strecke[0];
        self.herrschaften.boten.push(Bote { id, von, an, was, stand: Botenstand::Hin, seit: self.zeit, antwort: None, mensch: None, strecke, gelaufen: 0., wo });
        id
    }
    pub(crate) fn boten_antwort(&mut self, id: u32, ja: bool) -> Result<(), Nein> {
        let b = self.herrschaften.boten.iter().find(|b| b.id == id && b.an == Seite::Wir && b.stand == Botenstand::Wartet && b.antwort.is_none()).cloned().ok_or(Nein::Gesperrt)?;
        let kostet = match b.was {
            Angebot::Handel(_, _, t) | Angebot::Tribut(t) => t,
            _ => 0,
        };
        if ja
            && let Seite::Herr(nr) = b.von
            && self.angebot_gesperrt(nr, b.was).is_some()
        {
            return Err(Nein::Gesperrt);
        }
        if ja && self.taler < kostet {
            return Err(Nein::Taler);
        }
        self.gilt(b.von, b.an, b.was, ja);
        self.bote_kehrt(id, Some(ja));
        Ok(())
    }
    /// Letters still on their way no longer have an independent lord to answer them.
    pub(super) fn boten_zurueckrufen(&mut self, nr: u8) {
        let offen = |b: &&Bote| b.stand != Botenstand::Zurueck && [b.von, b.an].contains(&Seite::Herr(nr)) && !matches!(b.was, Angebot::Abgabe(..));
        let ids: Vec<_> = self.herrschaften.boten.iter().filter(offen).map(|b| b.id).collect();
        for id in ids {
            self.bote_kehrt(id, None);
        }
    }
    fn bote_kehrt(&mut self, id: u32, antwort: Option<bool>) {
        let jetzt = self.zeit;
        let mut wer = None;
        for b in self.herrschaften.boten.iter_mut().filter(|b| b.id == id) {
            (b.stand, b.seit, b.antwort) = (Botenstand::Zurueck, jetzt, antwort);
            wer = b.mensch;
        }
        if let Some(i) = self.leute.iter().position(|m| Some(m.id) == wer && m.gegner.is_none()) {
            self.neu_planen(i);
        }
    }
    fn haus_von(&self, s: Seite) -> Ort {
        match s {
            Seite::Wir => self.bauten[0].tuer(),
            Seite::Herr(n) => self.herrschaft(n).map_or([0.; 2], |h| h.platz.mitte()),
        }
    }
    /// Once a second: those far away get on, near us they turn into people, and at the door they say what they came for.
    pub(super) fn boten_sekunde(&mut self) {
        for k in (0..self.herrschaften.boten.len()).rev() {
            let b = self.herrschaften.boten[k].clone();
            let lange = self.her(b.seit);
            // One of ours, or one of theirs whom one can see: he walks by himself.
            if let Some(m) = b.mensch {
                let da = self.leute.iter().find(|x| x.id == m && x.tot().is_none() && !x.fort).map(|x| x.ort);
                match da {
                    Some(o) => self.herrschaften.boten[k].wo = o,
                    None if b.von != Seite::Wir && b.stand == Botenstand::Zurueck => {
                        // Out of our sight, and on.
                        let ganz = laenge(&b.strecke);
                        let x = &mut self.herrschaften.boten[k];
                        (x.mensch, x.gelaufen) = (None, (ganz - NAH).max(0.));
                    }
                    None => {
                        self.herrschaften.boten.remove(k);
                    }
                }
                if da.is_some() && b.stand == Botenstand::Wartet && b.an == Seite::Wir && lange > TAG as f64 {
                    self.gilt(b.von, b.an, b.was, false);
                    self.bote_kehrt(b.id, None);
                }
                continue;
            }
            let ganz = laenge(&b.strecke);
            let hin = b.stand == Botenstand::Hin;
            let x = &mut self.herrschaften.boten[k];
            x.gelaufen += if hin { TEMPO } else { -TEMPO };
            x.wo = punkt(&x.strecke, x.gelaufen.max(0.));
            if !hin {
                if x.gelaufen <= 0. {
                    self.herrschaften.boten.remove(k);
                }
                continue;
            }
            let wo = x.wo;
            if b.an == Seite::Wir {
                if (self.bauten.iter().any(|h| abstand(h.ort, wo) < NAH) || b.gelaufen >= ganz) && !self.alarm() {
                    self.bote_tritt_auf(k, wo);
                }
            } else if b.gelaufen >= ganz {
                self.herr_antwortet(k);
            }
        }
    }
    fn bote_tritt_auf(&mut self, k: usize, wo: Ort) {
        let b = self.herrschaften.boten[k].clone();
        let Seite::Herr(nr) = b.von else { return };
        let ort = self.karte.nah(wo).map_or(wo, |f| self.land.ort(f));
        let z = self.herrschaften.wuerfel();
        let wer = if z.zahl() < 0.7 { Wer::Mann } else { Wer::Frau };
        let namen: &[&str] = if wer == Wer::Mann { &NAMEN_M } else { &NAMEN_F };
        let (name, gesicht) = (namen[z.unter(namen.len())], z.unter(crate::leute::koepfe(wer) as usize) as u8);
        let id = self.mensch(name, wer, 0, Rolle::Nachbar(nr), ort, gesicht);
        let m = self.leute.iter_mut().find(|m| m.id == id).unwrap();
        (m.auswaerts, m.bote) = (true, Some(b.id));
        if let Some((w, n)) = b.was.ladung() {
            m.fuhre = Fuhre::Karre;
            m.aufnehmen(w, n);
            self.buch.rein[w as usize] += n as i64;
        }
        self.herrschaften.boten[k].mensch = Some(id);
    }
    /// A lord has heard it, thinks for a moment and says yes or no.
    fn herr_antwortet(&mut self, k: usize) {
        let b = self.herrschaften.boten[k].clone();
        let Seite::Herr(nr) = b.an else { return };
        let ja = self.bedenkt(nr, b.von, b.was) > 0.
            && (b.von != Seite::Wir || self.angebot_gesperrt(nr, b.was).is_none())
            && !(b.von == Seite::Wir && self.taler < if let Angebot::Geschenk(t) | Angebot::Frieden(t) | Angebot::Heirat(t) = b.was { t } else { 0 });
        self.gilt(b.von, b.an, b.was, ja);
        self.bote_kehrt(b.id, Some(ja));
    }
    /// What a messenger does next, ours as well as theirs. False: he is none any more.
    pub(crate) fn bote_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(id) = m.bote else { return false };
        m.marschiert = false;
        let Some(k) = self.herrschaften.boten.iter().position(|b| b.id == id) else {
            m.bote = None;
            return false;
        };
        let b = self.herrschaften.boten[k].clone();
        let zurueck = b.stand == Botenstand::Zurueck;
        let ziel = if zurueck {
            if b.von == Seite::Wir { self.bauten[0].tuer() } else { punkt(&b.strecke, (laenge(&b.strecke) - NAH).max(0.)) }
        } else if b.an == Seite::Wir {
            if b.was.ladung().is_some() {
                self.abladeplatz()
            } else if self.lagerplatz() {
                self.bauten[0].tuer()
            } else {
                self.bauten[0].welt([1.4, self.bauten[0].art.plan().mass[1] / 2. + 5.])
            }
        } else {
            self.haus_von(b.an)
        };
        let ziel = self.karte.nah_ort(ziel).unwrap_or(ziel);
        // What was sold comes off the cart first.
        if zurueck && b.antwort == Some(true) && b.was.ladung().is_some() && m.traegt().is_some() {
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Abladen));
            return true;
        }
        if abstand(m.ort, ziel) > 2.5 {
            let weg: Vec<Ort> = if zurueck { b.strecke.iter().rev().copied().collect() } else { b.strecke };
            let stueck = self.stueck_davon(&weg, m, ziel);
            m.marschiert = stueck.is_some() && m.fuhre == Fuhre::Hand;
            p.push_back(Tun::Geh(stueck.unwrap_or(ziel)));
            return true;
        }
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        match b.stand {
            Botenstand::Hin if b.an == Seite::Wir => {
                let x = &mut self.herrschaften.boten[k];
                (x.stand, x.seit) = (Botenstand::Wartet, self.zeit);
                let Seite::Herr(nr) = b.von else { return true };
                self.hoert_von(nr);
                let name = self.herrschaften.liste[nr as usize].name.clone();
                if let Angebot::Abgabe(_, _, t) = b.was {
                    self.gilt(b.von, b.an, b.was, true);
                    let x = &mut self.herrschaften.boten[k];
                    (x.stand, x.antwort) = (Botenstand::Zurueck, Some(true));
                    self.melde(Was::Herrschaft(nr, name, Kunde::Abgabe(t)), m.ort);
                    p.push_back(tu(Haltung::Verbeugen, 2.4));
                    return true;
                }
                self.melde(Was::Herrschaft(nr, name, Kunde::Bote(b.was)), m.ort);
                p.extend([Tun::Schau(self.bauten[0].ort), tu(Haltung::Verbeugen, 2.4)]);
            }
            Botenstand::Hin => {
                self.herr_antwortet(k);
                p.extend([tu(Haltung::Verbeugen, 2.4), tu(Haltung::Reden, 6.)]);
            }
            Botenstand::Wartet => p.extend([Tun::Schau(self.bauten[0].ort), tu(Haltung::Stehen, 4.)]),
            Botenstand::Zurueck => {
                if b.von == Seite::Wir {
                    m.bote = None;
                    self.herrschaften.boten.remove(k);
                    if let (Seite::Herr(nr), Some(ja)) = (b.an, b.antwort) {
                        let name = self.herrschaften.liste[nr as usize].name.clone();
                        self.melde(Was::Herrschaft(nr, name, Kunde::Antwort(b.was, ja)), m.ort);
                    }
                    p.push_back(tu(Haltung::Verbeugen, 2.));
                } else {
                    // What nobody wanted to buy goes home with him.
                    if let Some((w, n)) = m.hergeben() {
                        self.verbrauche(w, n);
                    }
                    m.fort = true;
                }
            }
        }
        true
    }
    /// Whether he has something to say to us, or to one of the others. Trade first, for it costs nothing to ask.
    pub(super) fn boten_sinnen(&mut self, nr: u8) {
        let tag = self.tag();
        let Some(h) = self.herrschaft(nr).filter(|h| h.vogtei.is_none()) else { return };
        let unterwegs = self.herrschaften.boten.iter().any(|b| b.von == Seite::Herr(nr) || b.an == Seite::Wir);
        let zieht = self.herrschaften.zuege.iter().any(|z| z.im_gang() && z.von == Seite::Herr(nr));
        if tag < h.naechster_bote.max(2) || unterwegs || zieht || h.buch.fort > 0 || self.feindlich(nr) {
            return;
        }
        let Some(was) = self.will_sagen(nr) else { return };
        let Some(mut strecke) = self.weg_zu(nr).filter(|w| w.len() > 1) else { return };
        strecke.reverse();
        self.herrschaften.liste[nr as usize].naechster_bote = tag + PAUSE + nr as u32 % 2;
        self.bote_neu(Seite::Herr(nr), Seite::Wir, was, strecke);
    }
    /// For looking at it: this lord sends us somebody right now, who has most of the way behind him.
    pub fn bote_kommt(&mut self, nr: u8, was: Angebot) -> bool {
        let Some(mut strecke) = self.weg_zu(nr).filter(|w| w.len() > 1) else { return false };
        strecke.reverse();
        let ganz = laenge(&strecke);
        self.bote_neu(Seite::Herr(nr), Seite::Wir, was, strecke);
        self.herrschaften.boten.last_mut().unwrap().gelaufen = (ganz - 60.).max(0.);
        true
    }
    /// From a village of ours to us.
    pub(super) fn karren_schicken(&mut self, nr: u8, was: Angebot) {
        if let Some(mut strecke) = self.weg_zu(nr).filter(|w| w.len() > 1) {
            strecke.reverse();
            self.bote_neu(Seite::Herr(nr), Seite::Wir, was, strecke);
        }
    }
    /// The lords talk to each other as well: one of them each day, about whatever both of them could want.
    pub(super) fn boten_unter_sich(&mut self) {
        let (n, tag) = (self.herrschaften.liste.len(), self.tag() as usize);
        if n < 2 || tag < 2 {
            return;
        }
        let (a, b) = ((tag % n) as u8, ((tag % n + 1 + tag / n % (n - 1)) % n) as u8);
        let (ich, du) = (Seite::Herr(a), Seite::Herr(b));
        let streit = self.herrschaften.zuege.iter().any(|z| z.im_gang() && [z.von, z.gegen].iter().all(|s| *s == ich || *s == du));
        if streit || [a, b].iter().any(|&n| self.herrschaften.liste[n as usize].vogtei.is_some()) || self.herrschaften.boten.iter().any(|x| x.von == ich) {
            return;
        }
        let (h, z) = (&self.herrschaften.liste[a as usize], &self.herrschaften.liste[b as usize]);
        let gunst = self.gunst_von(a, du);
        let frei = self.herrschaften.bindung(ich, du) == 0.;
        let tote = h.gedaechtnis.0.iter().filter(|e| e.von == du && e.was == super::gedaechtnis::Tat::Tote).map(|e| e.mass).sum::<f32>();
        let ware = h.wesen.ueberfluss;
        let preis = (ware.wert() as f32 * LADUNG as f32 * (1.15 - 0.05 * gunst.clamp(0., 5.))).round() as i32;
        let verwandt = h.haus.kinder.iter().any(|k| k.vergeben == Some(du)) || z.haus.kinder.iter().any(|k| k.vergeben == Some(ich));
        let was = if frei && tote > 0.6 && h.buch.taler > 20. {
            Angebot::Frieden((h.buch.taler * 0.2) as i32)
        } else if gunst > 1.6 && h.heiratsfaehig().is_some() && !verwandt {
            Angebot::Heirat((h.buch.taler * 0.3) as i32)
        } else if gunst > 1.2 && frei && self.bedenkt(a, du, Angebot::Bund) > 0. {
            Angebot::Bund
        } else if gunst > -2.5 && h.buch.waren >= LADUNG as f32 && self.bedenkt(b, ich, Angebot::Handel(ware, LADUNG, preis)) > 0. {
            Angebot::Handel(ware, LADUNG, preis)
        } else {
            return;
        };
        if let Some(strecke) = self.querweg(a, b).filter(|w| w.len() > 1) {
            self.bote_neu(ich, du, was, strecke);
        }
    }
    /// The thing that lies nearest to his heart, if there is one.
    pub fn will_sagen(&self, nr: u8) -> Option<Angebot> {
        // He who stands before our gate with a demand sends nobody with something else.
        if self.herrschaften.forderung.is_some_and(|f| f.nr == nr) {
            return None;
        }
        let (h, gunst, tag) = (self.herrschaft(nr)?, self.gunst_von(nr, Seite::Wir), self.tag());
        let bund = self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(nr));
        let bindung = self.herrschaften.bindung(Seite::Herr(nr), Seite::Wir);
        let wert = self.erwaegt(nr).map_or(-99., |e| e.wert);
        // We have bled him, and he would rather have peace.
        let tote = h.gedaechtnis.0.iter().filter(|e| e.von == Seite::Wir && e.was == super::gedaechtnis::Tat::Tote).map(|e| e.mass).sum::<f32>();
        if bindung == 0. && tote >= 0.7 && wert < 0. && h.buch.taler > 20. {
            return Some(Angebot::Frieden((h.buch.taler * 0.25).min(10. + 20. * tote) as i32));
        }
        // Whoever likes to threaten does so as long as it could be true.
        if bindung == 0. && h.wesen.kriegsart == Kriegsart::Droher && gunst < 2. && tag > 4 && wert > -12. && self.taler >= 20 && !self.herrschaften.friedlich {
            return Some(Angebot::Tribut((self.taler / 6).clamp(8, 40)));
        }
        if gunst > 2.5 && !bund && self.bedenkt(nr, Seite::Wir, Angebot::Bund) > 0. {
            return Some(Angebot::Bund);
        }
        if !self.bindung_an_uns(nr).gesperrt && h.buch.waren >= LADUNG as f32 && gunst > -2.5 {
            let w = h.wesen.ueberfluss;
            // To friends a little cheaper.
            let preis = w.wert() as f32 * LADUNG as f32 * (1.25 - 0.05 * gunst.clamp(0., 5.));
            if self.taler as f32 >= preis {
                return Some(Angebot::Handel(w, LADUNG, preis.round() as i32));
            }
        }
        let schenkt = h.wesen.ziel == Trachten::Ansehen && h.buch.taler > 90. && (-1. ..3.).contains(&gunst);
        schenkt.then_some(Angebot::Geschenk(15))
    }
}
