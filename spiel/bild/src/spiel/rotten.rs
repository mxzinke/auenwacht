//! Leading troops: which are chosen, what the right button would do there, and the order itself. Pointer and click ask the same question.
use crate::zeichen::ton::*;
use crate::*;
use regeln::bauen::Nein;
use regeln::herrschaft::Seite;
use regeln::herrschaft::rotte::{Auftrag, GROESSTE, KLEINSTE, Klick, Rotte, Rottenbefehl, Truppenart, Wehrposten};
use tafel::{Raubentwurf, Raubwunsch, Rottenhand, Rottenwunsch, Vorhaben};
use zimmerei::heraldik::Rottenzeichen;

/// So far apart several of them line up, in metres.
const ABSTAND: f32 = 8.5;
/// A line across the country is drawn at both ends only, or it would cost more than the troops themselves.
const LINIE: f32 = 140.;
/// So long the question before the first blow stands, in seconds.
const BEDENKZEIT: f32 = 5.;

/// What the right button would do right now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Ziel {
    pub klick: Klick,
    pub was: Result<Auftrag, Nein>,
    /// Whose it is, and how it would end in per cent.
    pub gegen: Option<(u8, u8)>,
}
#[derive(Default)]
pub(crate) struct Fuehrung {
    /// The numbers of the chosen ones.
    pub wahl: Vec<u32>,
    /// So many the next one is to have.
    pub zahl: u8,
    werbung: Option<Truppenart>,
    pub ziel: Option<Ziel>,
    wehr: Vec<Wehrposten>,
    /// Where on the screen the frame began.
    pub rahmen: Option<Vector2>,
    pub hand: Rottenhand,
    pub anfang: Option<Ort>,
    punkte: Vec<Ort>,
    pub doppelt: bool,
    antwort: Option<f32>,
    /// The first blow against somebody at peace wants a second click: against whom, and since when.
    pub ernst: Option<(u8, f32)>,
    /// The signs over them on the screen: where the tip is, how large, whose.
    pub marken: Vec<(Vector2, f32, u32)>,
    /// Weapons in store and people who would come, looked up now and then.
    vorrat: (u16, usize, usize, bool),
}
impl Fuehrung {
    pub fn zahl(&self) -> u8 {
        if self.zahl == 0 { 6 } else { self.zahl }
    }
}
pub(crate) fn truppenzeichen(a: Truppenart) -> Rottenzeichen {
    [Rottenzeichen::Wache, Rottenzeichen::Spiess, Rottenzeichen::Bogen, Rottenzeichen::Landsturm][a as usize]
}
/// The states of the rules, in the same order as their signs.
pub(crate) fn standzeichen(r: &Rotte) -> Rottenzeichen {
    if r.auftrag == Auftrag::Zurueck { Rottenzeichen::Rueckzug } else { Rottenzeichen::ALLE[4 + r.stand as usize].1 }
}
fn vorhaben(a: Auftrag) -> Vorhaben {
    match a {
        Auftrag::Angreifen(_) => Vorhaben::Angreifen,
        Auftrag::Belagern(_) => Vorhaben::Belagern,
        Auftrag::Pluendern(_) => Vorhaben::Pluendern,
        _ => Vorhaben::Halten,
    }
}
/// The places for `n` of them side by side, across the way they come.
fn nebeneinander(von: Ort, o: Ort, n: usize) -> Vec<Ort> {
    let (d, l) = ([o[0] - von[0], o[1] - von[1]], abstand(von, o));
    let quer = if l < 1. { [1., 0.] } else { [d[1] / l, -d[0] / l] };
    (0..n).map(|i| (i as f32 - (n as f32 - 1.) / 2.) * ABSTAND).map(|s| [o[0] + quer[0] * s, o[1] + quer[1] * s]).collect()
}
/// The part of a long line one sees from either end.
fn strecken(a: Ort, b: Ort) -> Vec<[Ort; 2]> {
    let l = abstand(a, b);
    if l < 2. * LINIE {
        return vec![[a, b]];
    }
    let bei = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    vec![[a, bei(LINIE / l)], [bei(1. - LINIE / l), b]]
}
impl Spiel {
    /// Whom an order is meant for. Towers and gates have the number of a house.
    fn gegner(&self, a: Auftrag) -> Option<u8> {
        match a {
            Auftrag::Angreifen(i) | Auftrag::Belagern(i) | Auftrag::Pluendern(i) => match self.welt.wer(i).map(|m| m.rolle) {
                Some(Rolle::Nachbar(h)) => Some(h),
                Some(_) => None,
                None => self.welt.fremder_bau(i).map(|b| b.0),
            },
            _ => None,
        }
    }
    fn zielort(&self, t: &Teile, a: Auftrag) -> Option<Ort> {
        match a {
            Auftrag::Halten(o) => Some(o),
            Auftrag::Angreifen(i) | Auftrag::Belagern(i) | Auftrag::Pluendern(i) => {
                t.leute.ort(i).map(|p| [p.x, p.z]).or_else(|| self.welt.wer(i).map(|m| m.ort)).or_else(|| self.welt.fremder_bau(i).map(|b| b.1.ort))
            }
            Auftrag::Bereit | Auftrag::Zurueck => None,
        }
    }
    /// What the right button would do for the chosen ones. Our own people, children and thieves are no target: there the ground counts.
    fn ziele(&self, t: &Teile) -> Option<Ziel> {
        let erste = *self.fuehrung.wahl.first()?;
        let boden = || self.unter.map(|u| Klick::Boden([u.x, u.z]));
        let klick = match self.treffer(t) {
            Wahl::Mensch(id) if self.welt.rottenziel(erste, Klick::Mensch(id)).is_ok() => Klick::Mensch(id),
            Wahl::Bau(id) | Wahl::Nachbar(id) => Klick::Bau(id),
            _ => boden()?,
        };
        let was = self.welt.rottenziel(erste, klick);
        let gegen = was.ok().and_then(|a| self.gegner(a)).map(|nr| (nr, (self.welt.aussicht_gegen(&self.fuehrung.wahl, nr) * 100.).round() as u8));
        Some(Ziel { klick, was, gegen })
    }
    /// Which of ours the mouse is on: the sign over it, its flag, or one of its people.
    pub(crate) fn rottenzeichen_unter_maus(&self, t: &Teile) -> Option<u32> {
        let marke = |m: &&(Vector2, f32, u32)| (self.maus.x - m.0.x).abs() < m.1 * 0.6 && (0. ..m.1 * 1.1).contains(&(m.0.y - self.maus.y));
        if let Some(m) = self.fuehrung.marken.iter().find(marke) {
            return Some(m.2);
        }
        t.truppe.feldzeichen_bei(&t.kamera.knoten, self.maus)
    }
    pub(crate) fn rotte_unter_maus(&self, t: &Teile) -> Option<u32> {
        if let Some(r) = self.rottenzeichen_unter_maus(t) {
            return Some(r);
        }
        let Wahl::Mensch(id) = self.treffer(t) else { return None };
        let r = self.welt.wer(id).filter(|m| m.tot().is_none())?.rotte.and_then(|r| self.welt.rotte(r))?;
        // While nobody leads, a guard is somebody one talks to.
        (r.seite == Seite::Wir && (self.modus == Modus::Heer || r.art != Truppenart::Wache)).then_some(r.id)
    }
    /// Both a card and a flag refer to the people actually in view, even at the edge of the picture.
    fn gleiche_art(&mut self, id: u32) {
        let Some(art) = self.welt.rotte(id).map(|r| r.art) else { return };
        let Some(t) = self.teile.as_ref() else { return };
        let k = &t.kamera.knoten;
        self.fuehrung.wahl = self
            .welt
            .unsere_rotten()
            .filter(|r| r.art == art && self.welt.rottenleute(r).filter_map(|m| t.leute.ort(m.id)).any(|p| k.is_position_in_frustum(p + Vector3::UP * 0.9)))
            .map(|r| r.id)
            .collect();
    }
    pub(crate) fn hand_weg(&mut self) -> bool {
        let f = &mut self.fuehrung;
        if f.hand == Rottenhand::Wahl {
            return false;
        }
        f.punkte.clear();
        (f.hand, f.anfang, f.rahmen, f.ernst) = (Rottenhand::Wahl, None, None, None);
        self.links = false;
        self.klick("swipe");
        true
    }
    fn antwort(&mut self) {
        self.fuehrung.antwort = Some(self.uhr);
        if let Some(t) = &mut self.teile {
            for r in self.fuehrung.wahl.iter().filter_map(|&i| self.welt.rotte(i)) {
                if let Some(m) = self.welt.rottenleute(r).find(|m| m.gegner.is_none() && t.leute.ort(m.id).is_some()) {
                    t.leute.gruss(m.id);
                }
            }
        }
    }
    /// The left button came up while one leads or only looks. True if that was all it meant.
    pub(crate) fn heerklick(&mut self) -> bool {
        let Some(von) = self.fuehrung.rahmen.take().or((self.modus == Modus::Schau).then_some(self.maus)) else { return false };
        if self.modus == Modus::Heer {
            match self.fuehrung.hand {
                Rottenhand::Wahl => {}
                Rottenhand::Ziel => return self.rottenklick(),
                Rottenhand::Patrouille => {
                    let Some(u) = self.unter else { return true };
                    match self.welt.postenplatz([u.x, u.z]) {
                        Ok(o) if self.fuehrung.punkte.len() >= 2 && abstand(self.fuehrung.punkte[0], o) < 1.4 => {
                            let ton = self.rottenwunsch(Rottenwunsch::Hand(Rottenhand::Patrouille));
                            self.klick(ton);
                        }
                        Ok(o) => {
                            if self.fuehrung.punkte.last().is_none_or(|&p| abstand(p, o) >= 1.) {
                                self.fuehrung.punkte.push(o);
                                self.klick("knopf");
                            }
                        }
                        Err(n) => {
                            self.rufe(texte::nein(n));
                            self.klick("fehler");
                        }
                    }
                    return true;
                }
                Rottenhand::Linie => {
                    let (Some(a), Some(u)) = (self.fuehrung.anfang.take(), self.unter) else {
                        return true;
                    };
                    let b = [u.x, u.z];
                    if abstand(a, b) < 0.5 {
                        return true;
                    }
                    match self.welt.befehl(Befehl::Rotte(Rottenbefehl::Linie(self.fuehrung.wahl.clone(), a, b))) {
                        Ok(()) => {
                            self.fuehrung.hand = Rottenhand::Wahl;
                            self.antwort();
                            self.klick("command");
                        }
                        Err(n) => {
                            self.rufe(texte::nein(n));
                            self.klick("fehler");
                        }
                    }
                    return true;
                }
            }
        }
        let Some(t) = self.leihe() else { return false };
        let wen = self.rotte_unter_maus(&t);
        let gerahmt = (von.distance_to(self.maus) > 8.).then(|| self.im_rahmen(&t, von));
        let sonst = if wen.is_none() && gerahmt.is_none() && self.modus == Modus::Heer { self.treffer(&t) } else { Wahl::Nichts };
        self.teile = t.zurueck();
        if let Some(v) = gerahmt.filter(|_| self.modus == Modus::Heer) {
            self.klick(if v.is_empty() { "swipe" } else { "knopf" });
            self.fuehrung.wahl = v;
        } else if let Some(r) = wen {
            (self.modus, self.wahl, self.gruppe) = (Modus::Heer, Wahl::Nichts, None);
            if self.fuehrung.doppelt {
                self.gleiche_art(r);
            } else {
                self.fuehrung.wahl = vec![r];
            }
            self.klick("knopf");
        } else if self.modus == Modus::Heer {
            // Beside them one lets go of them. Somebody else, or a house, is looked at instead.
            self.modus = Modus::Schau;
            if matches!(sonst, Wahl::Mensch(_) | Wahl::Bau(_) | Wahl::Nachbar(_)) {
                return false;
            }
            self.klick("swipe");
        } else {
            return false;
        }
        true
    }
    fn im_rahmen(&self, t: &Teile, von: Vector2) -> Vec<u32> {
        let r = Rect2::new(von, Vector2::ZERO).expand(self.maus);
        let k = &t.kamera.knoten;
        let drin = |p: Vector3| !k.is_position_behind(p) && r.contains_point(k.unproject_position(p));
        let einer = |x: &&Rotte| self.welt.rottenleute(x).filter_map(|m| t.leute.ort(m.id)).any(|p| drin(p + Vector3::UP * 0.9));
        self.welt.unsere_rotten().filter(einer).map(|r| r.id).collect()
    }
    /// The right button with troops chosen. True if it was meant for them.
    pub(crate) fn rottenklick(&mut self) -> bool {
        if self.modus != Modus::Heer || self.fuehrung.wahl.is_empty() {
            return false;
        }
        let Some(t) = self.leihe() else { return false };
        let ziel = self.ziele(&t);
        let ort = ziel.and_then(|z| z.was.ok()).and_then(|a| self.zielort(&t, a));
        self.teile = t.zurueck();
        let Some(z) = ziel else { return true };
        self.fuehrung.ziel = ziel;
        if let Err(n) = z.was {
            self.rufe(texte::nein(n));
            self.klick("fehler");
            return true;
        }
        let gefragt = |nr: u8| self.fuehrung.ernst.is_some_and(|e| e.0 == nr && self.uhr - e.1 < BEDENKZEIT);
        if let Some((nr, _)) = z.gegen.filter(|g| !self.welt.feindlich(g.0) && !gefragt(g.0)) {
            self.fuehrung.ernst = Some((nr, self.uhr));
            self.klick("tafelAuf");
            return true;
        }
        self.fuehrung.ernst = None;
        let mut wer: Vec<(u32, Ort)> = self.fuehrung.wahl.iter().filter_map(|&i| self.welt.rotte(i)).map(|r| (r.id, self.welt.rottenmitte(r))).collect();
        let mut klicks = vec![z.klick; wer.len()];
        if let Klick::Boden(o) = z.klick {
            let n = wer.len().max(1) as f32;
            let von = wer.iter().fold([0.; 2], |s, w| [s[0] + w.1[0] / n, s[1] + w.1[1] / n]);
            let plaetze = nebeneinander(von, o, wer.len());
            // Whoever comes from the left stands on the left.
            if let [a, .., b] = plaetze[..] {
                let quer = |p: Ort| p[0] * (b[0] - a[0]) + p[1] * (b[1] - a[1]);
                wer.sort_by(|x, y| quer(x.1).total_cmp(&quer(y.1)));
            }
            klicks = plaetze.into_iter().map(Klick::Boden).collect();
        }
        let mut geht = Ok(());
        if let Klick::Bau(id) = z.klick
            && self.welt.bau(id).is_some_and(|b| b.art.wehr())
        {
            geht = self.welt.befehl(Befehl::Rotte(Rottenbefehl::Besetzen(self.fuehrung.wahl.clone(), id)));
        } else {
            for (&(id, _), k) in wer.iter().zip(klicks) {
                let tu = |s: &mut Self, k| s.welt.befehl(Befehl::Rotte(Rottenbefehl::Ziel(id, k)));
                // Beside it there may be water: then all of them where one clicked.
                if tu(self, k).is_err() {
                    geht = tu(self, z.klick);
                }
            }
        }
        match geht {
            Ok(()) => {
                self.fuehrung.hand = Rottenhand::Wahl;
                self.antwort();
                self.ziel = ort.map(|o| (o, self.uhr));
                self.klick("command");
            }
            Err(n) => {
                self.rufe(texte::nein(n));
                self.klick("fehler");
            }
        }
        true
    }
    /// What the bar of the troops asks for, and how it sounds.
    pub(crate) fn rottenwunsch(&mut self, w: Rottenwunsch) -> &'static str {
        let vorher = std::mem::take(&mut self.fuehrung.hand);
        (self.fuehrung.anfang, self.fuehrung.rahmen, self.fuehrung.ernst) = (None, None, None);
        self.fuehrung.werbung = None;
        let punkte = std::mem::take(&mut self.fuehrung.punkte);
        let geht = match w {
            Rottenwunsch::Hand(Rottenhand::Patrouille) if vorher == Rottenhand::Patrouille && punkte.len() >= 2 => {
                let geht = self.welt.befehl(Befehl::Rotte(Rottenbefehl::Patrouille(self.fuehrung.wahl.clone(), punkte)));
                if geht.is_ok() {
                    self.antwort();
                    return "command";
                }
                geht
            }
            Rottenwunsch::Hand(hand) => {
                if vorher != hand {
                    self.fuehrung.hand = hand;
                }
                Ok(())
            }
            Rottenwunsch::Alle => {
                self.fuehrung.wahl = self.welt.unsere_rotten().map(|r| r.id).collect();
                Ok(())
            }
            Rottenwunsch::Haltung(h) => self.jeder(|_| true, |id| Rottenbefehl::Haltung(id, h)),
            Rottenwunsch::Formation(f) => self.jeder(|_| true, |id| Rottenbefehl::Formation(id, f)),
            Rottenwunsch::Waehle(id) => {
                self.modus = Modus::Heer;
                if self.fuehrung.doppelt {
                    self.gleiche_art(id);
                    return "knopf";
                }
                let v = &mut self.fuehrung.wahl;
                if v.contains(&id) {
                    v.retain(|i| *i != id)
                } else {
                    v.push(id)
                }
                Ok(())
            }
            Rottenwunsch::Zahl(n) => {
                self.fuehrung.zahl = self.fuehrung.zahl().saturating_add_signed(n).clamp(KLEINSTE as u8, GROESSTE as u8);
                Ok(())
            }
            Rottenwunsch::Werbe(art) => {
                self.fuehrung.werbung = Some(art);
                Ok(())
            }
            Rottenwunsch::Stell(art, zwang, geld) => {
                let zahl = self.fuehrung.zahl();
                let ruf = match geld {
                    Some(bis) => Rottenbefehl::Anwerben { art, zahl, bis },
                    None => Rottenbefehl::Aufstellen { art, zahl, zwang },
                };
                let geht = self.welt.befehl(Befehl::Rotte(ruf));
                if geht.is_ok() {
                    // The new one is the one meant next.
                    self.fuehrung.wahl = self.welt.unsere_rotten().map(|r| r.id).max().into_iter().collect();
                }
                geht
            }
            Rottenwunsch::Rueckzug => self.jeder(|_| true, Rottenbefehl::Zurueck),
            Rottenwunsch::Loese => self.jeder(|r| r.art != Truppenart::Wache, Rottenbefehl::Aufloesen),
        };
        let (da, gern) = self.welt.aufgebotszahlen();
        self.fuehrung.vorrat = (self.welt.freie_waffen(), da, gern, self.welt.alle_wehren_sich());
        match geht {
            Ok(()) if matches!(w, Rottenwunsch::Haltung(_) | Rottenwunsch::Formation(_) | Rottenwunsch::Rueckzug) => {
                self.antwort();
                "command"
            }
            Ok(()) => "knopf",
            Err(n) => {
                self.rufe(texte::nein(n));
                "fehler"
            }
        }
    }
    /// What the sheet of a raid asks for. The order itself goes to the rules only with the last click.
    pub(crate) fn raubwunsch(&mut self, w: Raubwunsch) -> &'static str {
        if let Raubwunsch::Heer = w {
            // The house stays chosen, and with it the plan.
            self.modus = Modus::Heer;
            return "knopf";
        }
        let Some(t) = &mut self.teile else { return "knopf" };
        let raub = &mut t.tafel.raub;
        match (w, raub.as_mut()) {
            (Raubwunsch::Auf(id), _) => *raub = Raubentwurf::neu(&self.welt, id),
            (Raubwunsch::Zu, _) => *raub = None,
            (Raubwunsch::Rotte(id), Some(e)) => {
                if e.anders.contains(&id) {
                    e.anders.retain(|i| *i != id)
                } else {
                    e.anders.push(id)
                }
            }
            (Raubwunsch::Zeit(x), Some(e)) => e.tageszeit = x,
            (Raubwunsch::Was(x), Some(e)) => e.wunsch = x,
            (Raubwunsch::Brand, Some(e)) => e.brand = !e.brand,
            (Raubwunsch::Los, Some(e)) => {
                let p = e.plan(&self.welt);
                return match self.welt.befehl(Befehl::Raubzug(p)) {
                    Ok(()) => {
                        t.tafel.raub = None;
                        "command"
                    }
                    Err(n) => {
                        self.rufe(texte::nein(n));
                        "fehler"
                    }
                };
            }
            _ => {}
        }
        "knopf"
    }
    fn jeder(&mut self, wer: impl Fn(&Rotte) -> bool, was: impl Fn(u32) -> Rottenbefehl) -> Result<(), Nein> {
        let ids: Vec<u32> = self.fuehrung.wahl.iter().copied().filter(|&i| self.welt.rotte(i).is_some_and(&wer)).collect();
        ids.into_iter().try_for_each(|i| self.welt.befehl(Befehl::Rotte(was(i))))
    }
    /// Once for every picture: who is still there, their flags, and what the mouse points at.
    pub(crate) fn heer_pflegen(&mut self, t: &mut Teile, dt: f32) {
        let heer = self.modus == Modus::Heer;
        if heer {
            let welt = &self.welt;
            self.fuehrung.wahl.retain(|i| welt.rotte(*i).is_some_and(|r| r.seite == Seite::Wir));
            if self.fuehrung.wahl.is_empty() {
                self.fuehrung.hand = Rottenhand::Wahl;
                self.fuehrung.punkte.clear();
                self.fuehrung.anfang = None;
            }
            if self.fuehrung.wahl.is_empty() || self.blatt.is_some() || matches!(self.fuehrung.hand, Rottenhand::Linie | Rottenhand::Patrouille) || self.ueber_tafel() {
                self.fuehrung.ziel = None;
            } else if self.bildzahl.is_multiple_of(4) || self.fuehrung.ziel.is_none() {
                // Whether one gets there is asked of the whole map: a few times a second is enough, the ring follows the mouse anyway.
                self.fuehrung.ziel = self.ziele(t);
                self.fuehrung.wehr.clear();
                if let Some(z) = &mut self.fuehrung.ziel
                    && let Klick::Bau(id) = z.klick
                    && welt.bau(id).is_some_and(|b| b.art.wehr())
                {
                    match welt.wehrplaetze(&self.fuehrung.wahl, id) {
                        Ok(plaetze) => self.fuehrung.wehr = plaetze,
                        Err(n) => z.was = Err(n),
                    }
                }
            }
            if self.bildzahl.is_multiple_of(20) || self.fuehrung.vorrat == (0, 0, 0, false) {
                let (da, gern) = self.welt.aufgebotszahlen();
                self.fuehrung.vorrat = (self.welt.freie_waffen(), da, gern, self.welt.alle_wehren_sich());
            }
        } else {
            let f = &mut self.fuehrung;
            f.wahl.clear();
            f.werbung = None;
            f.punkte.clear();
            (f.hand, f.anfang, f.antwort) = (Rottenhand::Wahl, None, None);
            (f.ziel, f.rahmen, f.ernst) = (None, None, None);
        }
        let zeigt = heer || self.welt.gefecht();
        t.truppe.feldzeichen(&self.welt, &t.leute, |r| zeigt || r.art != Truppenart::Wache, dt);
    }
    /// The bar at the lower edge, the frame, and what the pointer turns into.
    pub(crate) fn heer_zeigen(&self, t: &mut Teile) {
        let f = &self.fuehrung;
        let da = self.modus == Modus::Heer && self.blatt.is_none() && self.bilder.is_none();
        let stand = da.then(|| tafel::Heerstand {
            werbung: f.werbung,
            hand: f.hand,
            wahl: &f.wahl,
            zahl: f.zahl(),
            waffen: f.vorrat.0,
            leute: f.vorrat.1,
            freiwillig: f.vorrat.2,
            gefahr: f.vorrat.3,
        });
        t.tafel.rottenleiste(&self.welt, stand);
        t.tafel.ziehrahmen(f.rahmen.filter(|a| da && f.hand == Rottenhand::Wahl && a.distance_to(self.maus) > 8.).map(|a| Rect2::new(a, Vector2::ZERO).expand(self.maus)));
    }
    /// The picture of the mouse and the slip beside it.
    pub(crate) fn heerzeiger(&self, t: &Teile) -> (&'static str, f32, f32) {
        if self.fuehrung.hand == Rottenhand::Wahl && self.fuehrung.rahmen.is_none() && self.rotte_unter_maus(t).is_some() {
            return ("greifen", 16., 16.);
        }
        match self.fuehrung.ziel.map(|z| z.was) {
            Some(Err(_)) => ("nein", 16., 16.),
            Some(Ok(Auftrag::Angreifen(_) | Auftrag::Belagern(_) | Auftrag::Pluendern(_))) => ("schwert", 3., 3.),
            _ => ("hand", 3., 3.),
        }
    }
    pub(crate) fn heerhand(&self) -> tafel::Hand {
        let Some(z) = self.fuehrung.ziel.filter(|_| self.fuehrung.rahmen.is_none_or(|a| a.distance_to(self.maus) <= 8.)) else { return tafel::Hand::Leer };
        match z.was {
            Ok(a) => {
                let ernst = z.gegen.is_some_and(|g| self.fuehrung.ernst.is_some_and(|e| e.0 == g.0 && self.uhr - e.1 < BEDENKZEIT));
                let vor = if let Klick::Bau(id) = z.klick
                    && self.fuehrung.wehr.first().is_some_and(|p| p.bau == id)
                {
                    let oben = self.fuehrung.wehr.iter().map(|p| p.oben.len()).sum();
                    let unten = self.fuehrung.wehr.iter().map(|p| p.unten.len()).sum();
                    Vorhaben::Wehr(oben, unten)
                } else {
                    vorhaben(a)
                };
                tafel::Hand::Rotte(vor, z.gegen, ernst)
            }
            Err(n) => tafel::Hand::Verwehrt(texte::kurz(n)),
        }
    }
    /// Only while the front is being drawn and for a moment after the order.
    fn aufstellung(&self, t: &mut Teile, r: &Rotte, o: Ort, blick: f32, farbe: Color) {
        let welt = &self.welt;
        let n = welt.rottenleute(r).count();
        let (s, c) = blick.sin_cos();
        let vor = |x: f32, z: f32| [o[0] + x * c + z * s, o[1] - x * s + z * c];
        for i in 0..n {
            let p = r.formation.platz(o, blick, i, n);
            t.zeichen.platzring(welt, p, None, 0.36, 0.2, farbe);
        }
        t.zeichen.band(welt, &[vor(0., 2.), vor(0., 4.7)], 0.31, farbe, false);
        t.zeichen.band(welt, &[vor(-1.1, 3.55), vor(0., 4.7), vor(1.1, 3.55)], 0.34, farbe, false);
    }
    /// On the ground: who is chosen, where they are going, and where the next click would send them.
    pub(crate) fn heerzeichen(&self, t: &mut Teile, puls: f32) {
        if self.modus != Modus::Heer {
            return;
        }
        let welt = &self.welt;
        let hell = |c: Color| Color { a: c.a * puls, ..c };
        let mut mitten = vec![];
        let wehr = |t: &mut Teile, post: &Wehrposten, farbe: Color| {
            for &(_, o) in &post.oben {
                t.zeichen.platzring(welt, o, Some(welt.gang_y(o) + 0.06), 0.4, 0.2, farbe);
            }
            for &(_, o) in &post.unten {
                t.zeichen.platzring(welt, o, None, 0.38, 0.15, farbe);
            }
        };
        let zieht = self.fuehrung.hand == Rottenhand::Linie;
        let legt = self.fuehrung.hand == Rottenhand::Patrouille;
        let weg = |t: &mut Teile, punkte: &[Ort], fertig: bool| {
            t.zeichen.band(welt, punkte, 0.22, Color { a: 0.84, ..GOLD }, fertig && punkte.len() > 2);
            for (i, &o) in punkte.iter().enumerate() {
                t.zeichen.ring(welt, o, if i == 0 { 1.4 } else { 0.8 }, 0.22, GOLD);
            }
        };
        let frisch = self.fuehrung.antwort.is_some_and(|zeit| self.uhr - zeit < 1.6);
        for r in self.fuehrung.wahl.iter().filter_map(|&i| welt.rotte(i)) {
            for p in welt.rottenleute(r).filter_map(|m| t.leute.ort(m.id)) {
                t.zeichen.fussring(welt, p, 0.5, 0.08, GOLD);
            }
            if zieht || legt {
                continue;
            }
            let mitte = welt.rottenmitte(r);
            mitten.push(mitte);
            if let Some(post) = &r.wehr {
                if frisch && self.fuehrung.wehr.is_empty() {
                    wehr(t, post, GOLD);
                }
                continue;
            }
            if !r.runde.is_empty() {
                weg(t, &r.runde, true);
                continue;
            }
            let feind = !matches!(r.auftrag, Auftrag::Halten(_) | Auftrag::Zurueck | Auftrag::Bereit);
            let ziel = match r.auftrag {
                // They have looked for the highest spot nearby themselves.
                Auftrag::Halten(_) => Some(r.platz),
                Auftrag::Zurueck => Some(r.sammelplatz),
                a => self.zielort(t, a),
            };
            let Some(o) = ziel else { continue };
            let farbe = if feind { ROT } else { GOLD };
            if abstand(mitte, o) > 4. {
                for s in strecken(mitte, o) {
                    t.zeichen.band(welt, &s, 0.16, Color { a: 0.55, ..farbe }, false);
                }
            }
            if frisch && !feind {
                self.aufstellung(t, r, o, r.blick, farbe);
            } else if feind || abstand(mitte, o) > 4. {
                t.zeichen.ring(welt, o, 1.7, 0.18, Color { a: 0.8, ..farbe });
            }
        }
        if legt {
            let punkte = &self.fuehrung.punkte;
            weg(t, punkte, false);
            if let Some(u) = self.unter.filter(|_| !self.ueber_tafel()) {
                let o = [u.x, u.z];
                if let Some(&p) = punkte.last() {
                    t.zeichen.band(welt, &[p, o], 0.16, hell(GOLD), false);
                }
                t.zeichen.ring(welt, o, 0.8, 0.18, hell(GOLD));
            }
            return;
        }
        if zieht {
            if let (Some(a), Some(u)) = (self.fuehrung.anfang, self.unter) {
                let b = [u.x, u.z];
                if abstand(a, b) >= 0.5 {
                    for teil in strecken(a, b) {
                        t.zeichen.band(welt, &teil, 0.13, hell(GOLD), false);
                    }
                    for p in welt.rottenlinie(&self.fuehrung.wahl, a, b) {
                        if let Some(r) = welt.rotte(p.id) {
                            match welt.postenplatz(p.ort) {
                                Ok(o) => self.aufstellung(t, r, o, p.blick, GOLD),
                                Err(_) => self.aufstellung(t, r, p.ort, p.blick, ROT),
                            }
                        }
                    }
                }
            }
            return;
        }
        let Some(z) = self.fuehrung.ziel.filter(|z| z.was.is_ok() && self.fuehrung.rahmen.is_none()) else { return };
        match z.klick {
            Klick::Boden(_) => {
                let Some(o) = self.unter.map(|u| [u.x, u.z]) else { return };
                let n = mitten.len().max(1) as f32;
                let von = mitten.iter().fold([0.; 2], |s, w| [s[0] + w[0] / n, s[1] + w[1] / n]);
                for p in nebeneinander(von, o, mitten.len()) {
                    t.zeichen.ring(welt, p, 2.4, 0.2, hell(GOLD));
                }
            }
            Klick::Mensch(id) => {
                if let Some(p) = t.leute.ort(id) {
                    t.zeichen.fussring(welt, p, 0.75, 0.14, hell(ROT));
                }
            }
            Klick::Bau(id) => match welt.fremder_bau(id).filter(|_| z.gegen.is_some()) {
                Some((_, b)) if b.art == Art::Burg => t.zeichen.ring(welt, b.ort, 24.5, 0.3, hell(ROT)),
                Some((_, b)) => t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.2), hell(ROT)),
                None if welt.bau(id).is_some_and(|b| b.art.wehr()) => {
                    for post in self.fuehrung.wehr.iter().filter(|p| p.bau == id) {
                        wehr(t, post, hell(GOLD));
                    }
                }
                None => {
                    if let Ok(Auftrag::Halten(o)) = z.was {
                        t.zeichen.ring(welt, o, 2.4, 0.2, hell(GOLD));
                    }
                }
            },
        }
    }
    /// The signs over the heads: what kind, and small beside it what they do. Readable by night and in a crowd, for they push each other upwards.
    pub(crate) fn heermarken(&mut self, t: &Teile) -> Vec<(f32, (Vector2, Option<Gd<Texture2D>>, f32))> {
        self.fuehrung.marken.clear();
        let (k, mut aus) = (&t.kamera.knoten, vec![]);
        if self.modus != Modus::Heer && !self.welt.gefecht() {
            return aus;
        }
        let gross = k.get_viewport().map_or(Vector2::ZERO, |v| v.get_visible_rect().size);
        let auge = k.get_position();
        for r in self.welt.unsere_rotten() {
            let oben = t.truppe.feldzeichen_oben(r.id).or_else(|| self.welt.rottenleute(r).find_map(|m| t.leute.ort(m.id)).map(|p| p + Vector3::UP * 2.6));
            let Some(p) = oben.filter(|p| !k.is_position_behind(*p)) else { continue };
            let (weit, mut q) = (p.distance_to(auge), k.unproject_position(p));
            if !Rect2::new(Vector2::ZERO, gross).contains_point(q) {
                continue;
            }
            let px = (36. * (60. / weit).clamp(0.72, 1.15)).round();
            while let Some(m) = self.fuehrung.marken.iter().find(|m| (m.0 - q).x.abs() < px * 1.3 && (m.0 - q).y.abs() < px) {
                q.y = m.0.y - px - 2.;
            }
            self.fuehrung.marken.push((q, px, r.id));
            aus.push((weit, (q, wappen::zeichen(truppenzeichen(r.art), px), px)));
            aus.push((weit - 0.01, (q + Vector2::new(px * 0.52, 3.), wappen::zeichen(standzeichen(r), px * 0.55), px * 0.55)));
        }
        aus
    }
}
#[test]
fn nebeneinander_steht_man_quer_zum_weg() {
    let v = nebeneinander([0., 0.], [0., 50.], 3);
    assert!(v.iter().all(|p| (p[1] - 50.).abs() < 0.01), "{v:?}");
    assert!((abstand(v[0], v[1]) - ABSTAND).abs() < 0.01 && abstand(v[1], [0., 50.]) < 0.01);
    // On the spot, or alone, nothing breaks.
    assert_eq!(nebeneinander([3., 3.], [3., 3.], 1), vec![[3., 3.]]);
}
#[test]
fn eine_lange_linie_hat_zwei_enden() {
    assert_eq!(strecken([0., 0.], [100., 0.]).len(), 1);
    let v = strecken([0., 0.], [900., 0.]);
    assert!(v.len() == 2 && v[0][0] == [0., 0.] && v[1][1] == [900., 0.] && (abstand(v[0][0], v[0][1]) - LINIE).abs() < 0.1);
}
#[test]
fn jeder_stand_hat_sein_zeichen() {
    use regeln::herrschaft::rotte::Stand as S;
    let staende = [S::Bereit, S::Sammelt, S::Marschiert, S::Stellung, S::Haelt, S::Kaempft, S::Flieht, S::Fertig];
    for s in staende {
        let rotte = Rotte { stand: s, ..Default::default() };
        let z = standzeichen(&rotte);
        assert!(tafel::rottenwort(&rotte).ends_with('.'));
        assert_eq!(format!("{z:?}"), format!("{s:?}"));
    }
    for a in [Truppenart::Wache, Truppenart::Spiess, Truppenart::Bogen, Truppenart::Landsturm] {
        assert_eq!(format!("{:?}", truppenzeichen(a)), format!("{a:?}"));
        let r = Rotte { art: a, auftrag: regeln::herrschaft::rotte::Auftrag::Zurueck, ..Default::default() };
        assert!(tafel::rottenwort(&r).ends_with("zieht sich zurück."));
    }
}
/// Pointer and click both ask the whole map whether one gets there. What that costs is printed, the bound is only there against a slip.
#[test]
fn rotten_erfahren_schnell_ob_man_hinkommt() {
    let w = Welt::gross(5003);
    let o = w.bauten[0].tuer();
    let start = std::time::Instant::now();
    let da = (0..20).filter(|k| w.postenplatz([o[0] + *k as f32, o[1] + 12.]).is_ok()).count();
    let ms = start.elapsed().as_secs_f32() * 50.;
    println!("ROTTENZIEL {ms:.2} ms je Frage, {da} von 20 erreichbar");
    assert!(da > 0 && ms < 60., "{ms}");
}
