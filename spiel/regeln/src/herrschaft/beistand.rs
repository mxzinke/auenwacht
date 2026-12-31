//! Standing by each other. Whoever has a treaty with us sends people when somebody comes for us, and expects the same. They walk like
//! everybody else, fight on our side and go home again; and where ours stand in somebody else's village they fight for it.
use super::heerweg::{laenge, punkt};
use super::rotte::{Auftrag, Rotte, Stand, Truppenart};
use super::zug::{Ausgang, Beutewunsch, Tageszeit, Zug, Zugart, Zugstand};
use super::{Kunde, Seite, Tat};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{NAMEN_M, Was, verschoben};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

const TEMPO: f32 = 2.4;
const NAH: f32 = 110.;
/// So many seconds before the others they want to be here, and how many of them come at most.
const FRUEHER: f64 = 90.;
const MEISTENS: u16 = 5;
/// How near ours must stand to a village to count for it.
const DORT: f32 = 60.;
/// Longer than that nobody keeps it up, in seconds.
const ZAEH: f64 = 240.;

impl Welt {
    /// Somebody gets ready against us and will be here at `da`: who has given us his word sets out in time.
    pub(super) fn helfer_rufen(&mut self, gegner: u8, da: f64) {
        for n in 0..self.herrschaften.liste.len() as u8 {
            let h = &self.herrschaften.liste[n as usize];
            let frei = n != gegner
                && h.vogtei.is_none()
                && h.buch.fort == 0
                && !self.herrschaften.zuege.iter().any(|z| z.im_gang() && (z.von == Seite::Herr(n) || z.gegen == Seite::Herr(n)));
            // A word is worth what he is worth, and what he thinks of us.
            let steht_dazu = h.wesen.wort + 0.1 * self.gunst_von(n, Seite::Wir) > 0.35;
            let koepfe = (h.buch.heer() / 2 + 1).min(MEISTENS).min(h.buch.heer());
            if !frei || !steht_dazu || koepfe < 2 || !self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(n)) {
                continue;
            }
            let Some(mut strecke) = self.weg_zu(n).filter(|w| w.len() > 1) else { continue };
            strecke.reverse();
            let weg = (laenge(&strecke) - NAH).max(0.) / TEMPO;
            let ab = verschoben(da, -weg as f64 - FRUEHER).max(self.zeit);
            let id = self.herrschaften.nummer();
            let wo = strecke[0];
            let neu = Zug::neu(id, Seite::Herr(n), Seite::Herr(gegner), Zugart::Hilfe, self.zeit, Tageszeit::Mittag, Beutewunsch::Alles);
            self.herrschaften.zuege.push(Zug { ab, weg, koepfe, strecke, wo, ..neu });
        }
    }
    pub(super) fn hilfszug_sekunde(&mut self, z: &mut Zug, nr: u8) {
        match z.stand {
            Zugstand::Ruestet if self.zeit >= z.ab => {
                z.koepfe = z.koepfe.min(self.herrschaften.liste[nr as usize].buch.heer());
                if z.koepfe == 0 {
                    (z.stand, z.seit) = (Zugstand::Daheim, self.zeit);
                    return;
                }
                self.herrschaften.liste[nr as usize].buch.fort = z.koepfe;
                self.heer_zieht_aus(nr, z.koepfe);
                (z.stand, z.seit) = (Zugstand::Marsch, self.zeit);
            }
            Zugstand::Marsch => {
                z.gelaufen += TEMPO;
                z.wo = punkt(&z.strecke, z.gelaufen);
                if z.gelaufen >= laenge(&z.strecke) - 20. || self.bauten.iter().any(|b| abstand(b.ort, z.wo) < NAH) {
                    self.helfer_sind_da(z, nr);
                }
            }
            Zugstand::Lagert => {
                let droht = self.alarm() || self.herrschaften.kommt_bald(z.gegen, self.zeit) || self.banden.iter().any(|b| b.land.is_some());
                if !droht && self.her(z.seit) > 60. {
                    z.heim = self.leute.iter().filter(|m| m.hilft == Some(z.id) && m.tot().is_none()).count() as u16;
                    z.ausgang = Ausgang::Gelungen;
                    (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
                    for i in 0..self.leute.len() {
                        if self.leute[i].hilft == Some(z.id) && self.leute[i].tot().is_none() {
                            self.neu_planen(i);
                        }
                    }
                }
            }
            Zugstand::Rueckweg if !self.leute.iter().any(|m| m.hilft == Some(z.id) && m.tot().is_none() && !m.fort) => {
                z.gelaufen -= TEMPO * 0.8;
                z.wo = punkt(&z.strecke, z.gelaufen.max(0.));
                if z.gelaufen <= 0. || z.heim == 0 {
                    self.wieder_daheim(z, nr);
                }
            }
            _ => {}
        }
    }
    fn helfer_sind_da(&mut self, z: &mut Zug, nr: u8) {
        z.ort = self.karte.nah(z.wo).map_or(z.wo, |f| self.land.ort(f));
        for k in 0..z.koepfe {
            let w = self.herrschaften.wuerfel();
            let (name, gesicht) = (NAMEN_M[w.unter(NAMEN_M.len())], w.unter(crate::leute::koepfe(Wer::Mann) as usize) as u8);
            let ort = [z.ort[0] + 0.9 * (k % 2) as f32, z.ort[1] + 0.8 * (k / 2) as f32];
            let id = self.mensch(name, Wer::Mann, 0, Rolle::Fremder, ort, gesicht);
            let m = self.leute.iter_mut().find(|m| m.id == id).unwrap();
            (m.hilft, m.waffe, m.geuebt) = (Some(z.id), true, 2);
            m.einplanen([Tun::Tu(Haltung::Stehen, 0.2 + 0.7 * k as f32, Wirkung::Nichts)]);
        }
        (z.stand, z.seit) = (Zugstand::Lagert, self.zeit);
        let name = self.herrschaften.liste[nr as usize].name.clone();
        self.melde(Was::Herrschaft(nr, name, Kunde::Helfer(z.koepfe)), z.ort);
    }
    /// What somebody does who has come to help us: stand ready before the castle, fight, and go home.
    pub(crate) fn helfer_plan(&mut self, m: &mut Mensch) -> Option<VecDeque<Tun>> {
        let id = m.hilft?;
        let mut p = VecDeque::new();
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        let zug = self.herrschaften.zuege.iter().find(|z| z.id == id).map(|z| (z.stand, z.ort));
        if (self.alarm() || self.bedroht(m.ort, 16.).is_some()) && self.ans_werk(m, &mut p) {
            return Some(p);
        }
        let Some((Zugstand::Lagert, _)) = zug else {
            let weg = zug.map_or(self.eingang(), |z| z.1);
            p.extend([Tun::Geh(weg), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            return Some(p);
        };
        let (b, k) = (&self.bauten[0], m.id % 6);
        let platz = b.welt([k as f32 * 1.4 - 3.5, b.mass()[1] / 2. + 6.]);
        let platz = self.karte.nah_ort(platz).unwrap_or(platz);
        if abstand(m.ort, platz) > 1. {
            p.push_back(Tun::Geh(platz));
        }
        p.extend([Tun::Schau(self.herrschaften.zuege.iter().find(|z| z.id == id).map_or(platz, |z| z.ort)), tu(Haltung::Stehen, 4.)]);
        Some(p)
    }

    // Ours in the village of somebody else

    /// Our Rotten that stand where they want to go.
    fn unsere_dort(&self, z: &Zug) -> Vec<u32> {
        let fern = |o: Ort| match (z.weiler, z.gegen) {
            (Some(k), _) => self.land.orte.weiler.get(k as usize).map_or(f32::MAX, |w| abstand(w.platz.ort, o)),
            (_, Seite::Herr(n)) => self.herrschaft(n).map_or(f32::MAX, |h| h.platz.fern(o)),
            _ => f32::MAX,
        };
        let da = |r: &&Rotte| r.im_dienst() && r.stand != Stand::Flieht && self.im_raub(r.id).is_none() && fern(self.rottenmitte(r)) < DORT && self.rottenleute(r).next().is_some();
        self.unsere_rotten().filter(da).map(|r| r.id).collect()
    }
    /// They come up the road and find us there: a real fight. False if nobody of ours is there.
    pub(super) fn trifft_auf_uns(&mut self, z: &mut Zug, nr: u8) -> bool {
        if self.unsere_dort(z).is_empty() {
            return false;
        }
        let wo = punkt(&z.strecke, laenge(&z.strecke) - 45.);
        z.ort = self.karte.nah(wo).map_or(wo, |f| self.land.ort(f));
        let id = self.herrschaften.nummer();
        let mut ids = vec![];
        for k in 0..z.koepfe {
            let w = self.herrschaften.wuerfel();
            let (name, gesicht) = (NAMEN_M[w.unter(NAMEN_M.len())], w.unter(crate::leute::koepfe(Wer::Mann) as usize) as u8);
            let mensch = self.mensch(name, Wer::Mann, 0, Rolle::Nachbar(nr), [z.ort[0] + 0.9 * (k % 3) as f32, z.ort[1] + 0.9 * (k / 3) as f32], gesicht);
            let m = self.leute.iter_mut().find(|m| m.id == mensch).unwrap();
            (m.auswaerts, m.waffe, m.geuebt, m.rotte) = (true, true, 2, Some(id));
            ids.push(mensch);
        }
        let herz = 0.6 + 0.3 * self.herrschaften.liste[nr as usize].wesen.wagemut;
        let (start, ort) = (z.koepfe, z.ort);
        self.herrschaften.rotten.push(Rotte { id, seite: Seite::Herr(nr), art: Truppenart::Spiess, leute: ids, herz, sammelplatz: ort, platz: ort, start, ..Default::default() });
        z.rotten = vec![id];
        true
    }
    /// How it goes there. Some as soon as it is over: whether they have won, and how many of them are left.
    pub(super) fn kampf_bei(&mut self, z: &Zug, nr: u8) -> Option<(bool, u16)> {
        let id = *z.rotten.first()?;
        let bis = self.spaeter(5.);
        self.herrschaften.liste[nr as usize].offen_bis = bis;
        let unsere = self.unsere_dort(z);
        let leben = self.leute.iter().filter(|m| m.rotte == Some(id) && m.tot().is_none()).count() as u16;
        let flieht = self.rotte(id).is_none_or(|r| r.stand == Stand::Flieht || self.rottenleute(r).next().is_none());
        if !flieht && !unsere.is_empty() && self.her(z.seit) < ZAEH {
            // Always at the nearest of us.
            let r = self.rotte(id).unwrap();
            let hat = matches!(r.auftrag, Auftrag::Angreifen(m) if self.wer(m).is_some_and(|m| m.tot().is_none() && m.tauglich()));
            if !hat || r.stand == Stand::Fertig {
                let mitte = self.rottenmitte(r);
                let mann = unsere
                    .iter()
                    .filter_map(|&u| self.rotte(u))
                    .flat_map(|u| self.rottenleute(u))
                    .min_by(|a, b| abstand(a.ort, mitte).total_cmp(&abstand(b.ort, mitte)))
                    .map(|m| m.id);
                if let Some(m) = mann {
                    self.beauftrage(id, Auftrag::Angreifen(m));
                }
            }
            return None;
        }
        // Off they go, with the goods or without. After a stretch of road nobody sees them any more.
        self.herrschaften.liste[nr as usize].offen_bis = 0.;
        self.herrschaften.rotten.retain(|r| r.id != id);
        for i in 0..self.leute.len() {
            if self.leute[i].rotte == Some(id) {
                self.losreissen(i);
                let m = &mut self.leute[i];
                m.rotte = None;
                if m.tot().is_none() {
                    m.neuer_plan([Tun::Renn(z.ort), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)].into());
                }
            }
        }
        Some((!flieht && unsere.is_empty(), leben))
    }
    /// We have stood by somebody, or have not though we had promised.
    pub(super) fn beistand_gewesen(&mut self, nr: u8, ziel: u8, da: bool) {
        if da {
            self.tat_merken(ziel, Seite::Wir, Tat::Hilfe, 1.);
            self.tat_merken(nr, Seite::Wir, Tat::Drohung, 1.);
        } else if self.herrschaften.verbuendet(Seite::Wir, Seite::Herr(ziel)) {
            self.tat_merken(ziel, Seite::Wir, Tat::Wortbruch, if self.herrschaften.ehen.contains(&ziel) { 1.5 } else { 0.4 });
        }
    }
}
impl super::Herrschaften {
    /// Whether this one is on his way to us or about to be.
    fn kommt_bald(&self, wer: Seite, jetzt: f64) -> bool {
        self.zuege
            .iter()
            .any(|z| z.von == wer && z.gegen == Seite::Wir && (matches!(z.stand, Zugstand::Marsch | Zugstand::Kampf) || z.stand == Zugstand::Ruestet && z.ab - jetzt < 700.))
    }
}
impl Welt {
    #[doc(hidden)]
    pub fn ruesten_probe(&mut self, nr: u8, e: super::sinn::Erwaegung) {
        match e.gegen {
            Seite::Wir => self.ruesten(nr, e),
            Seite::Herr(n) => self.ruesten_gegen(nr, n, e),
        }
    }
}
