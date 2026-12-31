//! Their raids on us. They sharpen their spears for a day and more, everybody on the road talks of it, one of them comes to look, and
//! then they walk here. Far away they are a point on the road; near us they are people, a band like any other (`kampf::Bande`).
use super::heerweg::{laenge, punkt};
use super::sinn::Erwaegung;
use super::wesen::{Kriegsart, Trachten};
use super::zug::{Ausgang, Tageszeit, Zug, Zugart, Zugstand};
use super::{Kunde, Seite, Tat};
use crate::leute::{Haltung, Rolle, Tun, Wer, Wirkung};
use crate::welt::{NAMEN_M, Was, stunde_um, verschoben};
use crate::{SCHRITT, TAG, Vorrat, Ware, Welt, abstand};

/// Metres a second on the road.
const TEMPO: f32 = 2.4;
/// From here on they are people.
const NAH: f32 = 110.;
/// So long they look for something to carry, in seconds.
const GEDULD: f64 = 240.;
/// How many days a lord sits still afterwards: with sacks full, and with a bloody nose.
const SATT: u32 = 6;
const LECKT_WUNDEN: u32 = 12;
/// Days for which a raid gives us a claim on their land.
const ANSPRUCH: u32 = 64;
/// If it looks that much worse than when they made up their minds they stay at home.
const ABGESAGT: f32 = -6.;

impl Welt {
    pub(super) fn ruesten(&mut self, nr: u8, e: Erwaegung) {
        let Some(mut strecke) = self.weg_zu(nr) else { return };
        strecke.reverse();
        let sekunden = (laenge(&strecke) - NAH).max(0.) / TEMPO;
        // At least a whole day for everybody to see it.
        let tag = TAG as f64;
        let stunde = match e.tageszeit {
            Tageszeit::Nacht => 22.2,
            Tageszeit::Morgen => 6.5,
            Tageszeit::Mittag => 12.,
            Tageszeit::Abend => 19.5,
        };
        let mut an = (self.zeit / tag).floor() * tag + stunde / 24. * tag;
        while verschoben(an, -sekunden as f64) < self.zeit + tag {
            an += tag;
        }
        // Whoever wants land and is strong enough does not come for a sack of corn.
        let h = &self.herrschaften.liste[nr as usize];
        let land = (h.wesen.ziel == Trachten::Land || h.wesen.kriegsart == Kriegsart::Belagerer) && e.koepfe >= 5 && e.aussicht > 0.5;
        let art = if land { Zugart::Belagerung } else { Zugart::Raub };
        let id = self.herrschaften.nummer();
        let wo = strecke[0];
        self.herrschaften.zuege.push(Zug {
            ab: verschoben(an, -sekunden as f64),
            weg: sekunden,
            koepfe: e.koepfe,
            aussicht: e.aussicht,
            strecke,
            wo,
            ..Zug::neu(id, Seite::Herr(nr), Seite::Wir, art, self.zeit, e.tageszeit, e.wunsch)
        });
        let name = self.herrschaften.liste[nr as usize].name.clone();
        self.melde(Was::Herrschaft(nr, name, Kunde::Ruestet(stunde_um(an) as u8)), self.bauten[0].tuer());
        self.spaeher(nr);
        self.helfer_rufen(nr, an);
    }
    /// For looking at it: so many of this lord's people are on the road already, and nearly here.
    pub fn sie_kommen(&mut self, nr: u8, koepfe: u16) {
        let Some(mut strecke) = self.weg_zu(nr) else { return };
        strecke.reverse();
        let (id, gelaufen) = (self.herrschaften.nummer(), (laenge(&strecke) - NAH * 1.5).max(0.));
        let wo = punkt(&strecke, gelaufen);
        let z = Zug::neu(id, Seite::Herr(nr), Seite::Wir, Zugart::Raub, self.zeit, Tageszeit::Abend, super::zug::Beutewunsch::Alles);
        self.herrschaften.zuege.push(Zug { stand: Zugstand::Marsch, seit: self.zeit, koepfe, strecke, gelaufen, wo, ..z });
    }
    /// One of theirs stands at the edge of the fields for a while and counts.
    fn spaeher(&mut self, nr: u8) {
        let Some(weg) = self.weg_zu(nr).filter(|_| (7. ..18.).contains(&self.stunde())) else { return };
        let (ganz, burg) = (laenge(&weg), self.bauten[0].ort);
        let (von, hin) = (punkt(&weg, 120f32.min(ganz * 0.8)), punkt(&weg, 62f32.min(ganz * 0.5)));
        let z = self.herrschaften.wuerfel();
        let (name, gesicht) = (NAMEN_M[z.unter(NAMEN_M.len())], z.unter(crate::leute::koepfe(Wer::Mann) as usize) as u8);
        let id = self.mensch(name, Wer::Mann, 0, Rolle::Nachbar(nr), von, gesicht);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            (m.auswaerts, m.abgang) = (true, true);
            m.einplanen([Tun::Geh(hin), Tun::Schau(burg), Tun::Tu(Haltung::Stehen, 45., Wirkung::Nichts), Tun::Geh(von), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        }
    }
    pub(super) fn herrenzug_sekunde(&mut self, z: &mut Zug) {
        let Seite::Herr(nr) = z.von else { return };
        if z.art == Zugart::Hilfe {
            return self.hilfszug_sekunde(z, nr);
        }
        if let Some(k) = z.weiler {
            return self.weilerzug_sekunde(z, nr, k);
        }
        if let Seite::Herr(ziel) = z.gegen {
            return self.herrenkrieg_sekunde(z, nr, ziel);
        }
        match z.stand {
            Zugstand::Ruestet => {
                if self.zeit < z.ab {
                    return;
                }
                let e = self.erwaegt(nr);
                if self.herrschaften.friedlich || e.is_none_or(|e| e.wert < ABGESAGT) {
                    return self.abgesagt(z, nr);
                }
                // Somebody else is there already: another evening.
                if self.alarm() || self.fehde().is_some() || self.herrschaft(nr).is_some_and(|h| h.offen_bis > self.zeit) {
                    z.ab += TAG as f64;
                    return;
                }
                let h = &mut self.herrschaften.liste[nr as usize];
                z.koepfe = z.koepfe.min(h.buch.heer()).max(1);
                h.buch.fort = z.koepfe;
                self.wort_brechen(Seite::Herr(nr), Seite::Wir);
                self.heer_zieht_aus(nr, z.koepfe);
                (z.stand, z.seit) = (Zugstand::Marsch, self.zeit);
            }
            Zugstand::Marsch => {
                z.gelaufen += TEMPO * SCHRITT * 10.;
                z.wo = punkt(&z.strecke, z.gelaufen);
                let da = z.gelaufen >= laenge(&z.strecke) - 20.
                    || self.bauten.iter().any(|b| abstand(b.ort, z.wo) < NAH)
                    || self.unsere_rotten().any(|r| r.im_dienst() && abstand(self.rottenmitte(r), z.wo) < NAH * 0.6);
                if da {
                    self.auftritt_der_bande(z, nr);
                }
            }
            Zugstand::Kampf => self.bande_beobachten(z, nr),
            Zugstand::Rueckweg => {
                z.gelaufen -= TEMPO * 0.8 * SCHRITT * 10.;
                z.wo = punkt(&z.strecke, z.gelaufen.max(0.));
                if z.gelaufen <= 0. {
                    self.wieder_daheim(z, nr);
                }
            }
            _ => {}
        }
    }
    /// If somebody stands in their village just then, he sees them go.
    pub(super) fn heer_zieht_aus(&mut self, nr: u8, koepfe: u16) {
        if !self.herrschaften.liste[nr as usize].dorf.da {
            return;
        }
        let ort = self.herrschaften.liste[nr as usize].platz.mitte();
        let mut weg = koepfe;
        for m in self.leute.iter_mut().filter(|m| m.rolle == Rolle::Nachbar(nr) && m.waffe && m.tot().is_none()) {
            if weg > 0 {
                weg -= 1;
                m.neuer_plan([Tun::Geh(ort), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)].into());
                m.pfad_nehmen(vec![]);
                (m.rotte, m.auswaerts) = (None, true);
            }
        }
    }
    fn abgesagt(&mut self, z: &mut Zug, nr: u8) {
        (z.stand, z.seit, z.ausgang) = (Zugstand::Daheim, self.zeit, Ausgang::Umgekehrt);
        let tag = self.tag();
        let h = &mut self.herrschaften.liste[nr as usize];
        h.naechste_tat = tag + SATT;
        let name = h.name.clone();
        self.melde(Was::Herrschaft(nr, name, Kunde::Abgesagt), self.bauten[0].tuer());
    }
    fn auftritt_der_bande(&mut self, z: &mut Zug, nr: u8) {
        let start = self.karte.nah(z.wo).map_or(z.wo, |f| self.land.ort(f));
        self.bande(start, z.koepfe, None);
        let b = self.banden.last_mut().unwrap();
        b.land = Some(nr);
        let bande = b.id;
        z.bande = Some(bande);
        (z.stand, z.seit) = (Zugstand::Kampf, self.zeit);
        self.geschichte.letzter_ueberfall = self.tag();
        self.geschichte.ueberfaelle += 1;
        for i in 0..self.leute.len() {
            if self.leute[i].rolle == Rolle::Raeuber(bande) {
                let z = self.herrschaften.wuerfel();
                self.leute[i].name = NAMEN_M[z.unter(NAMEN_M.len())].into();
            }
        }
        let name = self.herrschaften.liste[nr as usize].name.clone();
        self.melde(Was::Herrschaft(nr, name, Kunde::Angriff(z.koepfe)), start);
    }
    /// They fight, carry and run like robbers do. But they do not sit down in the wood: they go home.
    fn bande_beobachten(&mut self, z: &mut Zug, nr: u8) {
        let Some(k) = self.banden.iter().position(|b| Some(b.id) == z.bande) else { return self.von_uns_fort(z, nr) };
        let lange = self.her(z.seit);
        let b = &mut self.banden[k];
        let (id, start) = (b.id, b.start);
        // One load for each, that was the plan.
        if !b.flieht && (b.beute >= b.koepfe || lange > GEDULD) {
            b.flieht = true;
        }
        if !b.flieht && !b.rast {
            return;
        }
        let am_ziel = |m: &crate::Mensch| m.rolle == Rolle::Raeuber(id) && m.tot().is_none() && !m.fort && !m.abgang && m.gegner.is_none() && abstand(m.ort, start) < 15.;
        let mut nimmt = vec![];
        for m in self.leute.iter_mut().filter(|m| am_ziel(m)) {
            nimmt.extend(m.hergeben());
            (m.fort, z.heim) = (true, z.heim + 1);
        }
        if z.heim == 0 {
            return;
        }
        let b = &mut self.banden[k];
        nimmt.extend(b.hort.paare());
        b.hort = Vorrat::default();
        // The chest has left our books when it was opened.
        if b.truhe > 0 && self.leute.iter().any(|m| m.id == b.traeger && m.fort) {
            z.taler += std::mem::replace(&mut b.truhe, -1);
        }
        b.rast = false;
        for (w, n) in nimmt {
            self.verbrauche(w, n);
            z.beute[w] += n;
        }
    }
    /// The last of them is out of our sight.
    fn von_uns_fort(&mut self, z: &mut Zug, nr: u8) {
        if z.ausgang == Ausgang::Umgekehrt {
            (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
            if z.heim == 0 {
                self.wieder_daheim(z, nr);
            }
            return;
        }
        let wert = z.beute.paare().map(|(w, n)| w.wert() * n as i32).sum::<i32>() + z.taler;
        let tote = z.koepfe.saturating_sub(z.heim);
        z.ausgang = if wert > 0 {
            Ausgang::Gelungen
        } else if tote * 2 >= z.koepfe {
            Ausgang::Geschlagen
        } else {
            Ausgang::Umgekehrt
        };
        let tag = self.tag();
        self.herrschaften.ansprueche.retain(|a| a.0 != nr);
        self.herrschaften.ansprueche.push((nr, tag + ANSPRUCH));
        let name = self.herrschaften.liste[nr as usize].name.clone();
        let was = if wert > 0 { Kunde::Beraubt(wert) } else { Kunde::Abgewehrt(tote) };
        self.melde(Was::Herrschaft(nr, name, was), self.bauten[0].tuer());
        if z.ausgang == Ausgang::Gelungen {
            self.verloren_gegen(z, nr);
        }
        (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
        if z.heim == 0 {
            self.wieder_daheim(z, nr);
        }
    }
    pub(super) fn wieder_daheim(&mut self, z: &mut Zug, nr: u8) {
        let tote = z.koepfe.saturating_sub(z.heim);
        let tag = self.tag();
        let h = &mut self.herrschaften.liste[nr as usize];
        h.buch.fort = 0;
        h.buch.waffen = h.buch.waffen.saturating_sub(tote);
        h.buch.einwohner = (h.buch.einwohner - tote as f32).max(4.);
        h.buch.einlagern(&z.beute);
        h.buch.taler += z.taler as f32;
        h.naechste_tat = tag + if z.ausgang == Ausgang::Gelungen { SATT } else { LECKT_WUNDEN } + 2 * (h.wesen.kriegsart == Kriegsart::Droher) as u32;
        if tote > 0 && z.gegen != z.von {
            self.tat_merken(nr, z.gegen, Tat::Tote, tote as f32 * 0.35);
        }
        (z.stand, z.seit) = (Zugstand::Daheim, self.zeit);
    }
    /// Whether one of the lords has done us wrong, and nobody would blame us for taking land for it.
    pub fn anspruch_auf(&self, nr: u8) -> bool {
        self.herrschaften.ansprueche.iter().any(|a| a.0 == nr && a.1 >= self.tag())
    }
    pub(crate) fn herr_kommt(&self) -> bool {
        self.herrschaften.zuege.iter().any(|z| {
            z.gegen == Seite::Wir && matches!(z.stand, Zugstand::Marsch | Zugstand::Kampf)
                || z.gegen == Seite::Wir && z.stand == Zugstand::Ruestet && z.ab - self.zeit < TAG as f64 / 3.
        })
    }
}
impl super::buch::Kontobuch {
    /// Whatever they bring home finds its place: into the barn, onto the pile of wood, on the hook, or it is sold.
    pub(super) fn einlagern(&mut self, v: &Vorrat) {
        for (w, n) in v.paare() {
            let n = n as f32;
            match w {
                Ware::Korn | Ware::Mehl | Ware::Brot | Ware::Kohl | Ware::Fisch | Ware::Salzfisch => self.essen += n,
                Ware::Stamm | Ware::Brennholz | Ware::Bretter => self.holz += n,
                Ware::Waffen => self.waffen += n as u16,
                _ => self.taler += n * w.wert() as f32 * 0.7,
            }
        }
    }
}
