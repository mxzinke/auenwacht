//! The years go by: a cradle before the door, first steps, new clothes on New Year's morning, and an old one who lies down for good.
//! None of it before the place holds a market. Together it about keeps the number of people there are.
use crate::ereignis::Ereignis;
use crate::festbau::Festlast;
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::welt::{NAMEN_F, NAMEN_M, Tod, Was};
use crate::wunsch::Rang;
use crate::{Art::*, Ort, Welt, abstand, kalender::JAHR};
use serde::{Deserialize, Serialize};

mod bildnis;
pub(crate) use bildnis::{ausgewachsen, bildnis, kindskoepfe};

const KLEIN: &str = "Klein-";
/// Two years in the village make a child a grown-up, give or take the days before a New Year.
const KINDHEIT: u32 = 2 * JAHR - 3;
/// Beds in a house.
pub const BETTEN: usize = 5;
/// Heads for each child that is born in a year, besides the first.
const JE_KIND: u32 = 45;
/// Days between the word that somebody is tired and the night.
const ABSCHIED: u32 = 2;

/// Still in the cradle, or in a cloth on somebody's back.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Saeugling {
    pub name: String,
    /// Born on that day, counted from one.
    pub tag: u32,
    pub mutter: u32,
}
/// A cradle that is being made before the door.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Wiege {
    pub haushalt: u32,
    vater: u32,
    mutter: u32,
    pub ort: Ort,
    pub dreh: f32,
    /// 0 a few boards, 1 it rocks.
    pub stand: f32,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Leben {
    #[serde(default)]
    pub wiege: Option<Wiege>,
    /// Day of the last cradle, counted from one.
    #[serde(default)]
    letzte: u32,
    /// Whoever has lain down, and the day after whose night they do not get up.
    #[serde(default)]
    pub geht: Option<(u32, u32)>,
    /// The last year in which somebody was called, counted from one.
    #[serde(default)]
    jahr: u32,
}
impl Mensch {
    /// White hair, by the painted heads.
    pub fn alt(&self) -> bool {
        match self.wer {
            Wer::Mann => matches!(self.gesicht % 8, 3 | 7),
            Wer::Frau => matches!(self.gesicht % 8, 4 | 7),
            Wer::Kind => false,
        }
    }
    /// Grown up here and looking for a trade: until they have had one for a few days.
    pub(crate) fn neuling(&self, tag: u32) -> bool {
        self.gross > 0 && tag < self.gross + 7
    }
}
/// Grown up it is the same head: brown stays brown, and red curls turn to straw.
fn erwachsen(kind: u8, wer: Wer) -> [u8; 2] {
    match (wer, kind % 6) {
        (Wer::Mann, 0 | 2) => [1, 6],
        (Wer::Mann, 4) => [6, 2],
        (Wer::Mann, _) => [2, 1],
        (_, 0 | 1 | 3) => [1, 6],
        (_, 4) => [3, 1],
        _ => [6, 3],
    }
}
impl Welt {
    pub(crate) fn geschichte_hoert(&mut self, e: &Ereignis) {
        match e {
            Ereignis::Gestorben { mensch: m, woran, .. } if m.rolle == crate::leute::Rolle::Dorf => {
                self.geschichte.tote += 1;
                if *woran == Tod::Kampf {
                    self.geschichte.gefallene.push(m.name.clone());
                }
                self.melde(Was::Tot(m.name.clone(), *woran), m.ort);
            }
            Ereignis::Ausgetragen { alle, .. } if self.muhme.is_some() => {
                self.geschichte.abgeholt.extend(alle.iter().filter(|m| m.rolle == crate::leute::Rolle::Dorf && m.tot().is_none()).map(|m| m.name.clone()));
            }
            _ => {}
        }
    }
    /// Whoever has the baby on the back.
    pub fn traegt_kind(&self, m: &Mensch) -> bool {
        self.haushalt(m.haushalt).and_then(|h| h.kind.as_ref()).is_some_and(|k| {
            // Without her it is whoever is left.
            let sie = self.wer(k.mutter).filter(|s| s.tot().is_none() && !s.fort).map(|s| s.id);
            sie.or_else(|| self.dorf().filter(|x| x.haushalt == m.haushalt && x.wer != Wer::Kind && x.tot().is_none()).map(|x| x.id).min()) == Some(m.id)
        })
    }
    pub fn liegt_im_sterben(&self, m: &Mensch) -> bool {
        self.leben.geht.is_some_and(|g| g.0 == m.id)
    }
    /// Once an hour.
    pub(crate) fn leben_stunde(&mut self, h: u32) {
        if self.rang < Rang::Marktflecken {
            return;
        }
        match h {
            4 => self.letzte_nacht(),
            5 => {
                self.zur_welt();
                if self.im_jahr() == 0 {
                    self.gross_werden();
                }
            }
            6 => self.vor_die_tuer(false),
            8 => {
                self.laufen_lernen();
                self.vor_die_tuer(true);
            }
            9 => self.muede(),
            10 => self.herzeigen(),
            14 => self.kinderwunsch(),
            18..=22 => self.wiege_hinein(),
            _ => {}
        }
    }
    fn vor_haus(&self, haushalt: u32, x: f32, z: f32) -> Ort {
        let b = self.bau(self.heim(haushalt)).unwrap_or(&self.bauten[0]);
        b.welt([x, b.art.plan().mass[1] / 2. + z])
    }
    fn paar(&self, h: u32) -> Option<(&Mensch, &Mensch)> {
        // The first two of a family are its parents. Whoever grew up in it is not asked.
        let eltern = |w: Wer| self.dorf().filter(|m| m.haushalt == h && m.wer == w && m.gross == 0 && m.tot().is_none()).min_by_key(|m| m.id);
        Some((eltern(Wer::Mann)?, eltern(Wer::Frau)?))
    }
    /// The two parents are not themselves looking for a spouse.
    pub(crate) fn erwachsenes_kind(&self, m: &Mensch) -> bool {
        m.tauglich() && self.paar(m.haushalt).is_some_and(|(v, a)| !v.fort && !a.fort && v.id != m.id && a.id != m.id)
    }
    /// How far beside the door of this house there is room for the trestle.
    fn wiegenplatz(&self, h: u32) -> Option<f32> {
        let breit = self.bau(self.heim(h))?.art.plan().mass[0] / 2.;
        [2.3, -2.3, breit, -breit].into_iter().find(|&x| self.karte_frei(self.vor_haus(h, x, 2.1)))
    }
    /// A glad pair with a bed to spare: he looks for his hammer.
    fn kinderwunsch(&mut self) {
        let tag = self.tag();
        let je_jahr = 1 + self.einwohner() as u32 / JE_KIND;
        // New Year has news enough of its own.
        if self.leben.wiege.is_some()
            || self.leben.geht.is_some()
            || self.im_jahr() == 0
            || tag + 1 < self.leben.letzte + (JAHR / je_jahr).max(2)
            || self.alarm()
            || self.feiert().is_some()
        {
            return;
        }
        let kandidaten: Vec<_> = self
            .haushalte
            .iter()
            .filter(|h| {
                h.haus.is_some_and(|b| self.bau(b).is_some_and(|b| b.art == Wohnhaus && b.fertig() && !b.abriss()))
                    && !h.koffer()
                    && h.kind.is_none()
                    && h.trauer <= 0.1
                    && h.hunger() <= 0.
                    && h.kalt() <= 0.
                    && h.laune > 0.25
            })
            .filter(|h| tag + 1 >= h.geburt + JAHR && self.dorf().filter(|m| m.haushalt == h.id && m.tot().is_none()).count() < BETTEN)
            .filter_map(|h| {
                let (er, sie) = self.paar(h.id)?;
                self.wiegenplatz(h.id)?;
                (er.tauglich() && sie.tauglich() && !sie.alt() && !self.ist_wache(er) && Self::rufbar(er) && !self.am_tor(er)).then_some((h.id, h.name.clone(), er.id, sie.id))
            })
            .collect();
        if kandidaten.is_empty() {
            return;
        }
        let (h, name, vater, mutter) = kandidaten[self.zufall.unter(kandidaten.len())].clone();
        let dreh = self.bau(self.heim(h)).unwrap().dreh;
        let Some(x) = self.wiegenplatz(h) else { return };
        let (ort, davor, tuer) = (self.vor_haus(h, x, 2.1), self.vor_haus(h, x, 2.95), self.vor_haus(h, 0., 0.7));
        // The boards are cut to size on the trestle, the rest is done on the knees.
        let schlag = |wie, k: f32| Tun::Tu(wie, 13., Wirkung::Wiege(k));
        let plan = vec![
            Tun::Geh(tuer),
            Tun::Tu(Haltung::Heben, 1.4, Wirkung::Festlast(Festlast::Bretter)),
            Tun::Geh(davor),
            Tun::Schau(ort),
            Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg),
            schlag(Haltung::Haemmern, 0.35),
            Tun::Tu(Haltung::Suchen, 3., Wirkung::Nichts),
            schlag(Haltung::Pflastern, 0.7),
            Tun::Tu(Haltung::Staunen, 3., Wirkung::Nichts),
            schlag(Haltung::Pflastern, 1.),
            Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts),
        ];
        if !self.rufe(vater, plan) {
            return;
        }
        self.leben.letzte = tag + 1;
        self.leben.wiege = Some(Wiege { haushalt: h, vater, mutter, ort, dreh, stand: 0. });
        self.melde(Was::Wiege(name), ort);
    }
    /// In the evening it is carried in.
    fn wiege_hinein(&mut self) {
        let Some(w) = self.leben.wiege.clone().filter(|w| w.stand > 0.) else { return };
        let haus = self.heim(w.haushalt);
        let davor = self.vor_haus(w.haushalt, 0., 0.7);
        let hin = [w.ort[0] + 0.85 * w.dreh.sin(), w.ort[1] + 0.85 * w.dreh.cos()];
        if self.leute.iter().any(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Wiege(_))))) {
            return;
        }
        let plan = vec![
            Tun::Geh(hin),
            Tun::Schau(w.ort),
            Tun::Tu(Haltung::Heben, 1.4, Wirkung::Wiege(0.)),
            Tun::Geh(davor),
            Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(haus)),
            Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg),
        ];
        let _ = self.rufe(w.vater, plan.clone()) || self.rufe(w.mutter, plan);
    }
    pub(crate) fn wiege_steht(&mut self, m: &mut Mensch, stand: f32) {
        if let Some(w) = &mut self.leben.wiege {
            w.stand = stand;
            if stand <= 0. {
                m.festlast_nehmen(Some(Festlast::Wiege));
            }
        }
    }
    /// Before the cock crows there is one more.
    fn zur_welt(&mut self) {
        let Some(w) = self.leben.wiege.take() else { return };
        let tag = self.tag() + 1;
        let lebt = |id: u32| self.wer(id).is_some_and(|m| m.tot().is_none() && !m.fort && m.haushalt == w.haushalt);
        if !lebt(w.mutter) || self.haushalt(w.haushalt).is_none_or(|h| h.koffer()) {
            return;
        }
        let liste = if self.zufall.zahl() < 0.5 { &NAMEN_M } else { &NAMEN_F };
        let von = self.zufall.unter(40);
        let frei = |n: &str| !self.leute.iter().any(|m| m.name == n) && !self.haushalte.iter().any(|h| h.kind.as_ref().is_some_and(|k| k.name == n));
        // In a town every name is taken. Then there is a second one, and he will be called that at sixty too.
        let namen = |vor: &str| (0..40).map(|i| format!("{vor}{}", liste[(von + i) % 40])).find(|n| frei(n));
        let name = namen("").or_else(|| namen(KLEIN)).unwrap_or(liste[von].to_string());
        let ort = self.vor_haus(w.haushalt, 0., 1.);
        let Some(h) = self.haushalte.iter_mut().find(|h| h.id == w.haushalt) else { return };
        h.kind = Some(Saeugling { name: name.clone(), tag, mutter: w.mutter });
        h.geburt = tag;
        h.dank = h.dank.max(0.) + 0.8;
        let familie = h.name.clone();
        self.melde(Was::Geboren(name, familie), ort);
    }
    /// Two neighbours have to see it at once.
    fn herzeigen(&mut self) {
        let heute = self.tag() + 1;
        let kind = self.haushalte.iter().find_map(|h| h.kind.as_ref().filter(|k| k.tag == heute).map(|k| (h.id, k.mutter)));
        let Some((h, mutter)) = kind else { return };
        let (platz, hin) = (self.vor_haus(h, 0.3, 1.9), self.vor_haus(h, 0.3, 6.));
        let (tuer, wort) = (self.vor_haus(h, 0.3, 0.), |x| Tun::Tu(x, 5., Wirkung::Nichts));
        // It hangs on her back: whoever wants to see it sees hers for a while.
        let da = vec![
            Tun::Geh(platz),
            Tun::Schau(hin),
            wort(Haltung::Stehen),
            wort(Haltung::Lachen),
            Tun::Schau(tuer),
            wort(Haltung::Stehen),
            wort(Haltung::Stehen),
            Tun::Schau(hin),
            wort(Haltung::Reden),
            wort(Haltung::Stehen),
        ];
        if !self.rufe(mutter, da) {
            return;
        }
        let gaffer: Vec<u32> = self.helfer(platz, &[mutter]).into_iter().filter(|&i| self.wer(i).is_some_and(|m| m.haushalt != h && abstand(m.ort, platz) < 60.)).take(2).collect();
        for (k, id) in gaffer.into_iter().enumerate() {
            let vor = self.vor_haus(h, 0.3 + [-0.7, 0.75][k], 3.);
            self.rufe(
                id,
                vec![
                    Tun::Geh(vor),
                    Tun::Schau(platz),
                    Tun::Tu(Haltung::Staunen, 5., Wirkung::Nichts),
                    Tun::Tu([Haltung::Lachen, Haltung::Zeigen][k], 3.26, Wirkung::Nichts),
                    Tun::Tu(Haltung::Winken, 2.5, Wirkung::Nichts),
                ],
            );
        }
    }
    /// A year in the cloth is enough.
    fn laufen_lernen(&mut self) {
        let heute = self.tag() + 1;
        let Some(i) = self.haushalte.iter().position(|h| h.kind.as_ref().is_some_and(|k| heute >= k.tag + JAHR)) else { return };
        let (h, haus) = (self.haushalte[i].id, self.heim(self.haushalte[i].id));
        let Some(k) = self.haushalte[i].kind.take() else { return };
        let gesicht = self.seltenes_gesicht(Wer::Kind, kindskoepfe(&k.name));
        let ort = self.vor_haus(h, 0., 1.);
        let id = self.mensch(&k.name, Wer::Kind, h, crate::leute::Rolle::Dorf, ort, gesicht);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            (m.drin, m.laeuft) = (Some(haus), heute);
        }
        self.melde(Was::Laeuft(k.name), ort);
    }
    pub(crate) fn seltenes_gesicht(&mut self, wer: Wer, koepfe: &[u8]) -> u8 {
        let n = crate::leute::koepfe(wer);
        let start = self.zufall.unter(4) as u8;
        let hat = |f: u8| self.leute.iter().filter(|m| m.wer == wer && m.gesicht % n == f % n).map(|m| 1 + 64 * (m.gesicht / n % 4 == f / n % 4) as u32).sum::<u32>();
        (0..4).flat_map(|v| koepfe.iter().map(move |&k| k + n * ((start + v) % 4))).min_by_key(|&f| hat(f)).unwrap_or(koepfe[0])
    }
    /// New Year's morning, while everybody is still in bed: a few of the oldest children are none any more.
    fn gross_werden(&mut self) {
        let tag = self.tag();
        let da = |m: &Mensch| if m.da > 0 { m.da - 1 } else { self.haushalt(m.haushalt).map_or(tag, |h| h.seit) };
        let alle = self.dorf().filter(|m| m.wer == Wer::Kind && m.tot().is_none()).count();
        let mut v: Vec<(u32, u32)> = self
            .dorf()
            .filter(|m| m.wer == Wer::Kind && m.tot().is_none() && !m.krank() && !m.buendel && m.drin.is_some() && tag >= da(m) + KINDHEIT)
            .map(|m| (da(m), m.id))
            .collect();
        v.sort();
        // Not a whole row of beds at once: children who follow each other through the years are part of a village.
        v.truncate((alle / 7).clamp(1, 6));
        for (_, id) in v {
            let Some(i) = self.leute.iter().position(|m| m.id == id) else { continue };
            let wer = ausgewachsen(&self.leute[i].name);
            let gesicht = self.seltenes_gesicht(wer, &erwachsen(self.leute[i].gesicht, wer));
            for m in self.leute.iter_mut().filter(|m| m.hand == Some(id)) {
                (m.hand, m.gefasst) = (None, false);
            }
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            (m.wer, m.gesicht, m.gross, m.hand, m.gefasst) = (wer, gesicht, tag + 1, None, false);
            self.leute[i] = m;
        }
    }
    /// Out into the new day: those who are grown up since this morning, and those who have only just found their feet.
    fn vor_die_tuer(&mut self, kind: bool) {
        let heute = self.tag() + 1;
        let wer: Vec<(u32, u32, String)> =
            self.dorf().filter(|m| (if kind { m.laeuft } else { m.gross }) == heute && m.tot().is_none()).map(|m| (m.id, m.haushalt, m.name.clone())).collect();
        if let Some((_, h, name)) = wer.first().filter(|_| !kind) {
            let ort = self.vor_haus(*h, 0., 1.6);
            self.melde(Was::Erwachsen(name.clone(), wer.len() as u8 - 1), ort);
        }
        for (id, h, _) in wer {
            let (platz, strasse) = (self.vor_haus(h, 0.2, 2.2), self.vor_haus(h, 0.2, 8.));
            let wort = |x, t| Tun::Tu(x, t, Wirkung::Nichts);
            let mut p = vec![Tun::Geh(platz), Tun::Schau(strasse)];
            if kind {
                // Three steps, and there it sits.
                p.extend([wort(Haltung::Hinfallen, 2.2), wort(Haltung::Aufrappeln, 1.8), wort(Haltung::Jubeln, 3.), wort(Haltung::Spielen, 6.)]);
            } else {
                // New sleeves have to be looked at.
                p.extend([wort(Haltung::Strecken, 3.7), wort(Haltung::Staunen, 3.), wort(Haltung::Stehen, 5.), wort(Haltung::Verbeugen, 2.4)]);
            }
            self.rufe(id, p);
            let zusehen: Vec<u32> = self.dorf().filter(|m| m.haushalt == h && m.id != id && m.tauglich() && m.gross != heute && !self.ist_wache(m)).map(|m| m.id).take(2).collect();
            for (k, z) in zusehen.into_iter().enumerate() {
                let daneben = self.vor_haus(h, 0.2 + [1.15, -1.1][k], 1.7);
                self.rufe(
                    z,
                    vec![
                        Tun::Geh(daneben),
                        Tun::Schau(platz),
                        wort(Haltung::Staunen, 4.),
                        wort(if kind { Haltung::Lachen } else { Haltung::Jubeln }, 3.),
                        wort([Haltung::Reden, Haltung::Winken][k], 3.),
                    ],
                );
            }
        }
    }
    /// At most one a year, and never without a word before.
    fn muede(&mut self) {
        let (tag, im, jahr) = (self.tag(), self.im_jahr(), self.jahr() + 1);
        if let Some((id, _)) = self.leben.geht {
            // Took the train of the family, or fell on the wall: nobody waits for that night any more.
            if self.wer(id).is_none_or(|m| m.tot().is_some() || m.fort) {
                self.leben.geht = None;
            }
            return;
        }
        // Another day in every year, and none of the first.
        let wann = JAHR / 4 + (self.saat as u32 ^ jahr.wrapping_mul(2654435761)) % (JAHR / 2);
        if self.leben.jahr >= jahr || im < wann || im > JAHR * 5 / 6 || self.leben.wiege.is_some() || self.alarm() || self.feiert().is_some() {
            return;
        }
        let gross = |h: u32| self.dorf().filter(|m| m.haushalt == h && m.tot().is_none() && m.wer != Wer::Kind).count();
        let kinder = |h: u32| self.dorf().any(|m| m.haushalt == h && m.tot().is_none() && m.wer == Wer::Kind);
        let v: Vec<(u32, String, Ort)> = self
            .dorf()
            .filter(|m| m.id != 0 && m.alt() && m.tauglich() && m.hoch <= 0. && !m.buendel && !self.ist_wache(m) && !self.am_tor(m) && Self::rufbar(m))
            // Nobody is left alone with the children, and nobody who has just buried someone.
            .filter(|m| {
                gross(m.haushalt) >= if kinder(m.haushalt) { 2 } else { 1 }
                    && self.haushalt(m.haushalt).is_some_and(|h| h.trauer <= 0. && h.kind.is_none() && !h.koffer() && h.hunger() <= 0.)
            })
            .map(|m| (m.id, m.name.clone(), m.ort))
            .collect();
        self.leben.jahr = jahr;
        // Among a handful of old ones not every year takes somebody.
        if v.is_empty() || v.len() < 4 && self.zufall.zahl() < 0.5 {
            return;
        }
        let (id, name, ort) = v[self.zufall.unter(v.len())].clone();
        self.leben.geht = Some((id, tag + ABSCHIED));
        // Once more across the village, then home.
        let (platz, hin) = self.vor_der_burg(1.2);
        self.rufe(
            id,
            vec![
                Tun::Geh(platz),
                Tun::Schau(self.bauten[0].ort),
                Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts),
                Tun::Schau(hin),
                Tun::Tu(Haltung::Winken, 3., Wirkung::Nichts),
                Tun::Tu(Haltung::Stehen, 4., Wirkung::Nichts),
            ],
        );
        self.melde(Was::Muede(name), ort);
    }
    /// Asleep, in their own bed.
    fn letzte_nacht(&mut self) {
        let Some((id, tag)) = self.leben.geht.filter(|g| self.tag() >= g.1) else { return };
        let Some(m) = self.wer(id).filter(|m| m.tot().is_none() && !m.fort) else {
            self.leben.geht = None;
            return;
        };
        // Nobody dies in the street. Then one night later.
        if m.drin.is_none() || self.alarm() {
            self.leben.geht = Some((id, tag + 1));
            return;
        }
        self.leben.geht = None;
        self.sterben(id, Tod::Alter);
    }
}
