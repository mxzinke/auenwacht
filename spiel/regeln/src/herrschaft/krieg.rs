//! What the others do to each other. Who wins is reckoned, everything around it can be seen: the army on the road, smoke over the roofs,
//! people with bundles at our gate, and in the end another banner.
use super::heerweg::{laenge, punkt};
use super::rotte::{Macht, aussicht};
use super::sinn::Erwaegung;
use super::vertrag::{Angebot, Vertragsart};
use super::wesen::Trachten;
use super::ziele::{BUND, NEID};
use super::zug::{Ausgang, Beutewunsch, Tageszeit, Zug, Zugart, Zugstand};
use super::{Kunde, Seite, Tat};
use crate::bauen::Art::*;
use crate::welt::Was;
use crate::{JAHRESZEIT, Ort, TAG, Welt};

/// Metres a second on the road.
const TEMPO: f32 = 2.2;
/// So long they are at it before one side has had enough, in seconds.
const RINGEN: f64 = 45.;
/// Whoever only wants a cow need not beat anybody: how often it works out all the same, as measured with examples/raubzuege.rs.
const SCHNELL: f32 = 0.2;
/// What a man is worth, as in `sinn`.
const MANN: f32 = 22.;

impl Welt {
    /// The road from one of them to the other, looked for once.
    pub(super) fn querweg(&mut self, a: u8, b: u8) -> Option<Vec<Ort>> {
        let (k, n) = (a.min(b), a.max(b));
        let mut weg = match self.herrschaften.querwege.iter().find(|w| (w.0, w.1) == (k, n)) {
            Some(w) => w.2.clone(),
            None => {
                let von = self.herrschaft(k)?.platz.mitte();
                let mut w = self.karte.suche(von, self.herrschaft(n)?.platz.mitte())?;
                w.insert(0, von);
                self.herrschaften.querwege.push((k, n, w.clone()));
                w
            }
        };
        if a > b {
            weg.reverse();
        }
        Some(weg)
    }
    /// What one lord thinks of going for another one, with the same numbers as for us.
    pub fn erwaegt_gegen(&self, nr: u8, ziel: u8) -> Option<Erwaegung> {
        let (h, z) = (self.herrschaft(nr)?, self.herrschaft(ziel)?);
        let koepfe = h.buch.heer();
        if koepfe < 2 || nr == ziel || z.vogtei.is_some() {
            return None;
        }
        let (tageszeit, heimlich) = h.art_zu_kommen();
        let sie = self.macht_von(Seite::Herr(ziel));
        let feld = aussicht(Macht { koepfe: koepfe as f32, kraft: 1.05, lage: if tageszeit == Tageszeit::Nacht { 1.2 } else { 1. } }, sie);
        let p = heimlich * 0.7 + SCHNELL + (1. - heimlich * 0.7 - SCHNELL) * feld;
        let gunst = self.gunst_von(nr, Seite::Herr(ziel));
        let art = if h.buch.vorrat_tage() < 6. { Bauernhof } else { Lager };
        let (v, taler, tiere) = z.beute_fuer(art, Beutewunsch::Alles, koepfe as usize);
        let beute = super::beute::wert(&v, taler, tiere) as f32 * (1. + 0.8 * h.not());
        let hemmt = 14.
            + 7. * gunst.max(0.)
            + match h.wesen.ziel {
                Trachten::Ruhe => 14.,
                Trachten::Ansehen => 6.,
                Trachten::Land => 0.,
                Trachten::Taler => -3.,
            }
            - 8. * h.wesen.wagemut
            + 60. * h.wesen.wort * self.herrschaften.bindung(Seite::Herr(nr), Seite::Herr(ziel));
        let wert = p * beute + p * 6. * (-gunst).max(0.) - (1. - p) * koepfe as f32 * MANN * (1.4 - 0.8 * h.wesen.wagemut) - hemmt;
        Some(Erwaegung { gegen: Seite::Herr(ziel), koepfe, tageszeit, wunsch: Beutewunsch::Alles, aussicht: feld, wert })
    }
    /// Against one of the others. It takes them a day as well, and there is nobody who does not hear of it.
    pub(super) fn ruesten_gegen(&mut self, nr: u8, ziel: u8, e: Erwaegung) {
        let Some(strecke) = self.querweg(nr, ziel) else { return };
        let h = &self.herrschaften.liste[nr as usize];
        // Whoever wants land, is strong enough and has a reason comes to stay.
        let land = h.wesen.ziel == Trachten::Land && e.koepfe >= 5 && e.aussicht > 0.6 && self.gunst_von(nr, Seite::Herr(ziel)) < -1.5;
        let id = self.herrschaften.nummer();
        let wo = strecke[0];
        let art = if land { Zugart::Belagerung } else { Zugart::Raub };
        self.herrschaften.zuege.push(Zug {
            ab: self.zeit + TAG as f64 * 1.1,
            weg: laenge(&strecke) / TEMPO,
            koepfe: e.koepfe,
            aussicht: e.aussicht,
            strecke,
            wo,
            ..Zug::neu(id, Seite::Herr(nr), Seite::Herr(ziel), art, self.zeit, e.tageszeit, e.wunsch)
        });
        if self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(ziel)) {
            let name = self.herrschaften.liste[ziel as usize].name.clone();
            self.melde(Was::Herrschaft(ziel, name, Kunde::Hilferuf), self.bauten[0].tuer());
        }
    }
    pub(super) fn herrenkrieg_sekunde(&mut self, z: &mut Zug, nr: u8, ziel: u8) {
        let ganz = laenge(&z.strecke);
        let lange = self.her(z.seit);
        match z.stand {
            Zugstand::Ruestet if self.zeit >= z.ab => {
                let tag = self.tag();
                let h = &mut self.herrschaften.liste[nr as usize];
                z.koepfe = z.koepfe.min(h.buch.heer());
                if z.koepfe < 2 {
                    h.naechste_tat = tag + 3;
                    (z.stand, z.seit, z.ausgang) = (Zugstand::Daheim, self.zeit, Ausgang::Umgekehrt);
                    return;
                }
                h.buch.fort = z.koepfe;
                self.wort_brechen(Seite::Herr(nr), Seite::Herr(ziel));
                self.heer_zieht_aus(nr, z.koepfe);
                let [wer, wen] = [nr, ziel].map(|n| self.herrschaften.liste[n as usize].name.clone());
                self.melde(Was::Herrenzug(wer, wen), z.wo);
                (z.stand, z.seit) = (Zugstand::Marsch, self.zeit);
            }
            Zugstand::Marsch => {
                z.gelaufen += TEMPO;
                z.wo = punkt(&z.strecke, z.gelaufen);
                if z.gelaufen >= ganz - 45. && z.rotten.is_empty() && self.trifft_auf_uns(z, nr) || z.gelaufen >= ganz {
                    (z.stand, z.seit) = (Zugstand::Kampf, self.zeit);
                }
            }
            Zugstand::Kampf if !z.rotten.is_empty() => {
                if let Some(wie) = self.kampf_bei(z, nr) {
                    self.entschieden_drueben(z, nr, ziel, Some(wie));
                }
            }
            Zugstand::Kampf if lange > RINGEN => self.entschieden_drueben(z, nr, ziel, None),
            Zugstand::Rueckweg => {
                z.gelaufen -= TEMPO * 0.8;
                z.wo = punkt(&z.strecke, z.gelaufen.max(0.));
                if z.gelaufen <= 0. {
                    self.wieder_daheim(z, nr);
                }
            }
            _ => {}
        }
    }
    /// Who had to give way over there, and what it has cost both of them.
    fn entschieden_drueben(&mut self, z: &mut Zug, nr: u8, ziel: u8, gesehen: Option<(bool, u16)>) {
        let sie = self.macht_von(Seite::Herr(ziel));
        let heimlich = (self.herrschaften.liste[nr as usize].art_zu_kommen().1 * 0.7 + SCHNELL) * (z.art == Zugart::Raub) as u8 as f32;
        let p = heimlich + (1. - heimlich) * aussicht(Macht { koepfe: z.koepfe as f32, kraft: 1.05, lage: 1. }, sie);
        let w = self.herrschaften.wuerfel();
        let (sieg, a, b) = (gesehen.map_or(w.zahl() < p, |g| g.0), w.zwischen(0.05, 0.3), w.zwischen(0.05, 0.3));
        let ihr_heer = self.herrschaften.liste[ziel as usize].buch.heer();
        let tote = |n: u16, teil: f32| (n as f32 * teil * 1.3).round() as u16;
        let (unsere, ihre) = if sieg { (tote(z.koepfe, a * 0.5), tote(ihr_heer, b)) } else { (tote(z.koepfe, a * 1.3), tote(ihr_heer, b * 0.5)) };
        self.beistand_gewesen(nr, ziel, gesehen.is_some());
        z.heim = gesehen.map_or(z.koepfe.saturating_sub(unsere), |g| g.1);
        let koepfe = z.heim;
        let tag = self.tag();
        let mut flieht = 0;
        {
            let haus = self.herrschaften.wuerfel().zahl();
            let h = &mut self.herrschaften.liste[ziel as usize];
            h.buch.waffen = h.buch.waffen.saturating_sub(ihre);
            h.buch.einwohner = (h.buch.einwohner - ihre as f32).max(6.);
            if sieg {
                let art = if h.buch.vorrat_tage() > 12. { Bauernhof } else { Lager };
                let (v, taler, tiere) = h.beute_fuer(art, z.wunsch, koepfe as usize);
                (z.beute, z.taler) = (v, taler + tiere as i32 * crate::bulle::KALB);
                h.beraubt(&v, taler, tiere);
                // A roof burns, and some of them have had enough of the place.
                let wohnt: Vec<usize> =
                    h.dorf.bauten.iter().enumerate().filter(|b| matches!(b.1.art, Wohnhaus | Bauernhof) && b.1.fertig() && b.1.schaden <= 0.).map(|b| b.0).collect();
                if !wohnt.is_empty() {
                    let k = wohnt[(haus * wohnt.len() as f32) as usize % wohnt.len()];
                    h.dorf.bauten[k].brand = 1.;
                }
                flieht = if h.buch.einwohner > 24. { 3 } else { 0 };
                h.buch.einwohner -= flieht as f32;
            }
        }
        z.ausgang = if sieg { Ausgang::Gelungen } else { Ausgang::Geschlagen };
        self.tat_merken(ziel, Seite::Herr(nr), Tat::Ueberfall, 0.8);
        if ihre > 0 {
            self.tat_merken(ziel, Seite::Herr(nr), Tat::Tote, ihre as f32 * 0.35);
        }
        let [wer, wen] = [nr, ziel].map(|n| self.herrschaften.liste[n as usize].name.clone());
        let ort = self.herrschaften.liste[ziel as usize].platz.mitte();
        self.melde(Was::Herrenkrieg(wer, wen, sieg), ort);
        if sieg && z.art == Zugart::Belagerung {
            self.nimmt_land(nr, ziel);
        }
        if flieht > 0 && self.gunst_von(ziel, Seite::Wir) > -2. && self.leere_haeuser() > 0 {
            // Whoever has lost his roof looks for another one, and ours is not far.
            self.familie_kommt(flieht);
            let name = self.herrschaften.liste[ziel as usize].name.clone();
            self.melde(Was::Herrschaft(ziel, name, Kunde::Fluechtlinge(flieht as u16)), self.bauten[0].tuer());
        }
        self.herrschaften.liste[ziel as usize].naechste_tat = tag + 4;
        (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
        if z.heim == 0 {
            self.wieder_daheim(z, nr);
        }
    }
    /// One territory changes hands. Whoever has only the one he sits in keeps it, and pays from now on.
    fn nimmt_land(&mut self, nr: u8, von: u8) {
        let sitz = self.herrschaft(von).map(|h| self.land.gebiet(h.platz.ort));
        let angrenzt = |g: usize| self.herrschaft(nr).is_some_and(|h| h.gebiete.iter().any(|&m| self.land.angrenzend(m).contains(&g)));
        let mut geht: Vec<usize> = self.herrschaften.liste[von as usize].gebiete.iter().copied().filter(|g| Some(*g) != sitz).collect();
        geht.sort_by_key(|&g| !angrenzt(g));
        self.tat_merken(von, Seite::Herr(nr), Tat::Eroberung, 1.);
        match geht.first() {
            Some(&g) => {
                self.gebiet_geht(g, Seite::Herr(nr));
            }
            None => self.gilt(Seite::Herr(nr), Seite::Herr(von), Angebot::Tribut(8), true),
        }
    }
    /// A territory gets another master, in the land and in the books.
    pub(super) fn gebiet_geht(&mut self, g: usize, an: Seite) {
        for h in &mut self.herrschaften.liste {
            h.gebiete.retain(|x| *x != g);
        }
        let besitzer = match an {
            Seite::Wir => crate::orte::SPIELER,
            Seite::Herr(n) => {
                self.herrschaften.liste[n as usize].gebiete.push(g);
                crate::orte::SPIELER + 1 + n
            }
        };
        self.land.uebergeben(g, besitzer);
        self.hof_geaendert();
    }
    /// Free land does not wait for us. Every other season a lord with a full chest looks round what lies next to his own.
    pub(super) fn landkauf_tag(&mut self) {
        let tag = self.tag();
        let runde = 2 * JAHRESZEIT;
        let nr = (tag % runde) as usize;
        if tag < runde || nr >= self.herrschaften.liste.len() || self.herrschaften.liste[nr].vogtei.is_some() {
            return;
        }
        let h = &self.herrschaften.liste[nr];
        // The others only take what they can pay twice.
        let rest = if h.wesen.ziel == Trachten::Land { 20. } else { h.buch.taler * 0.5 };
        let mehr = 1. + 0.25 * h.gebiete.len().saturating_sub(1) as f32;
        let unser = 1. + 0.25 * self.land.eigene().saturating_sub(1) as f32;
        let preis = |g: usize| self.land.gebiete[g].preis as f32 / unser * mehr;
        let frei = |g: &usize| {
            let x = &self.land.gebiete[*g];
            self.land.besitzer(*g) == crate::orte::NIEMAND && x.preis > 0 && x.lager.is_none() && x.kauf.is_none() && !self.bebaut(*g)
        };
        let nachbarn: std::collections::BTreeSet<usize> = h.gebiete.iter().flat_map(|&g| self.land.angrenzend(g)).filter(frei).collect();
        let Some(g) = nachbarn.into_iter().filter(|&g| preis(g) + rest <= h.buch.taler).min_by(|&a, &b| preis(a).total_cmp(&preis(b))) else { return };
        let (kostet, name) = (preis(g), h.name.clone());
        self.herrschaften.liste[nr].buch.taler -= kostet;
        self.gebiet_geht(g, Seite::Herr(nr as u8));
        let x = &self.land.gebiete[g];
        self.melde(Was::Herrenland(name, x.name.clone()), x.mitte);
    }
    /// On the first of a season: whoever has too much is envied, and against half of the land the others stand together.
    pub(super) fn neid_tag(&mut self) {
        if self.tag() % JAHRESZEIT != 0 || self.herrschaften.liste.len() < 2 {
            return;
        }
        let alle: Vec<Seite> = std::iter::once(Seite::Wir).chain((0..self.herrschaften.liste.len() as u8).map(Seite::Herr)).collect();
        for &gross in &alle {
            let teil = self.anteil(gross);
            if teil < NEID {
                continue;
            }
            for nr in 0..self.herrschaften.liste.len() as u8 {
                if Seite::Herr(nr) != gross {
                    self.tat_merken(nr, gross, Tat::Neid, 1. + 6. * (teil - NEID));
                }
            }
            if teil >= BUND {
                let andere: Vec<u8> = (0..self.herrschaften.liste.len() as u8).filter(|&n| Seite::Herr(n) != gross).collect();
                for (k, &a) in andere.iter().enumerate() {
                    for &b in &andere[k + 1..] {
                        if !self.herrschaften.verbuendet(Seite::Herr(a), Seite::Herr(b)) {
                            self.gilt(Seite::Herr(a), Seite::Herr(b), Angebot::Bund, true);
                        }
                    }
                }
            }
        }
    }
    /// Who pays whom, for the map and the panel.
    pub fn zinsherr(&self, nr: u8) -> Option<Seite> {
        self.herrschaften.vertraege.iter().find(|v| v.a == Seite::Herr(nr) && matches!(v.was, Vertragsart::Tribut(_))).map(|v| v.b)
    }
    /// Many years in a moment, for measuring: the days of the lords without anybody walking about.
    #[doc(hidden)]
    pub fn herren_allein(&mut self, tage: u32) {
        for _ in 0..tage {
            self.herrschaften_tag();
            self.herrschaften.zuege.retain(|z| z.gegen != Seite::Wir);
            self.herrschaften.boten.retain(|b| b.an != Seite::Wir);
            for _ in 0..TAG as usize {
                self.zeit += 1.;
                self.zuege_sekunde();
                self.fremde_braende();
                self.boten_sekunde();
            }
        }
    }
}
impl Welt {
    #[doc(hidden)]
    pub fn tat_probe(&mut self, nr: u8, von: Seite, was: Tat) {
        self.tat_merken(nr, von, was, 1.);
    }
}
