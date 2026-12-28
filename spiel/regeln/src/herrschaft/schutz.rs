//! Free hamlets. Nobody guards them, so now and then a lord helps himself there. Whoever stands by them twice is asked to stay.
use super::heerweg::{laenge, punkt};
use super::rotte::{Macht, aussicht};
use super::sinn::Erwaegung;
use super::wesen::Trachten;
use super::zug::{Ausgang, Beutewunsch, Zug, Zugart, Zugstand};
use super::{Seite, Tat};
use crate::orte::NIEMAND;
use crate::welt::Was;
use crate::{TAG, Ware, Welt};
use serde::{Deserialize, Serialize};

const TEMPO: f32 = 2.2;
/// Days a hamlet is left alone afterwards, and how often one has to have been there for it.
const RUHE: u32 = 8;
const ZWEIMAL: u8 = 2;
/// What can be carried off there, in loads of corn, and how many forks stand before it.
const KORN: u16 = 12;
const GABELN: f32 = 1.4;

/// What has happened to one of the hamlets of `land.orte.weiler`, in the same order.
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Weilerstand {
    pub gerettet: u8,
    pub ruhe_bis: u32,
}
impl Welt {
    /// Whether nobody owns it yet.
    pub fn weiler_frei(&self, k: usize) -> bool {
        self.land.orte.weiler.get(k).is_some_and(|w| self.land.besitzer(w.gebiet) == NIEMAND && self.land.gebiete[w.gebiet].kauf.is_none())
    }
    /// The hamlet that would suit him best, and what he thinks of it. A small thing for him, but there is hardly a spear in the way.
    fn erwaegt_weiler(&self, nr: u8) -> Option<(u8, Erwaegung)> {
        let h = self.herrschaft(nr)?;
        let koepfe = (h.buch.heer() / 2 + 1).clamp(2, 4).min(h.buch.heer());
        if koepfe < 2 {
            return None;
        }
        let (tag, stand) = (self.tag(), &self.herrschaften.weiler);
        let still = |k: usize| stand.get(k).is_some_and(|s| s.ruhe_bis > tag) || self.herrschaften.zuege.iter().any(|z| z.im_gang() && z.weiler == Some(k as u8));
        let nah = |k: usize| crate::abstand(self.land.orte.weiler[k].platz.ort, h.platz.mitte());
        let k = (0..self.land.orte.weiler.len()).filter(|&k| self.weiler_frei(k) && !still(k)).min_by(|&a, &b| nah(a).total_cmp(&nah(b)))?;
        let p = aussicht(Macht { koepfe: koepfe as f32, kraft: 1.05, lage: 1. }, Macht { koepfe: GABELN, kraft: 1., lage: 1. });
        let beute = KORN.min(koepfe * 4) as f32 * Ware::Korn.wert() as f32 * (0.8 + 1.4 * h.not());
        let hemmt =
            5. + match h.wesen.ziel {
                Trachten::Ruhe => 14.,
                Trachten::Ansehen => 10.,
                Trachten::Land => 0.,
                Trachten::Taler => -2.,
            } - 10. * h.wesen.wagemut;
        let e = Erwaegung { gegen: Seite::Herr(nr), koepfe, tageszeit: h.art_zu_kommen().0, wunsch: Beutewunsch::Vorraete, aussicht: p, wert: p * beute - hemmt };
        Some((k as u8, e))
    }
    /// After everything bigger has been weighed. True if somebody gets ready.
    pub(super) fn weiler_sinnen(&mut self, nr: u8) -> bool {
        let Some((k, e)) = self.erwaegt_weiler(nr).filter(|e| e.1.wert > 0.) else { return false };
        let (von, w) = (self.herrschaften.liste[nr as usize].platz.mitte(), self.land.orte.weiler[k as usize].clone());
        let Some(mut strecke) = self.karte.nah_ort(w.platz.ort).and_then(|o| self.karte.suche(von, o)) else { return false };
        strecke.insert(0, von);
        let id = self.herrschaften.nummer();
        self.herrschaften.zuege.push(Zug {
            ab: self.zeit + TAG as f64 * 1.1,
            weg: laenge(&strecke) / TEMPO,
            koepfe: e.koepfe,
            aussicht: e.aussicht,
            strecke,
            wo: von,
            weiler: Some(k),
            ..Zug::neu(id, Seite::Herr(nr), Seite::Herr(nr), Zugart::Raub, self.zeit, e.tageszeit, e.wunsch)
        });
        let name = self.herrschaften.liste[nr as usize].name.clone();
        self.melde(Was::Weilerruf(w.name, name), w.platz.ort);
        true
    }
    pub(super) fn weilerzug_sekunde(&mut self, z: &mut Zug, nr: u8, k: u8) {
        let ganz = laenge(&z.strecke);
        match z.stand {
            Zugstand::Ruestet if self.zeit >= z.ab => {
                z.koepfe = z.koepfe.min(self.herrschaften.liste[nr as usize].buch.heer());
                if z.koepfe < 2 || !self.weiler_frei(k as usize) {
                    (z.stand, z.seit, z.ausgang) = (Zugstand::Daheim, self.zeit, Ausgang::Umgekehrt);
                    return;
                }
                self.herrschaften.liste[nr as usize].buch.fort = z.koepfe;
                self.heer_zieht_aus(nr, z.koepfe);
                (z.stand, z.seit) = (Zugstand::Marsch, self.zeit);
            }
            Zugstand::Marsch => {
                z.gelaufen += TEMPO;
                z.wo = punkt(&z.strecke, z.gelaufen);
                if z.gelaufen >= ganz - 45. && z.rotten.is_empty() && self.trifft_auf_uns(z, nr) || z.gelaufen >= ganz {
                    (z.stand, z.seit) = (Zugstand::Kampf, self.zeit);
                }
            }
            Zugstand::Kampf if z.rotten.is_empty() => {
                // A few forks and a dog. They take what they can carry.
                if self.her(z.seit) > 20. {
                    z.heim = z.koepfe;
                    self.weiler_beraubt(z, k);
                }
            }
            Zugstand::Kampf => {
                if let Some((sieg, heim)) = self.kampf_bei(z, nr) {
                    z.heim = heim;
                    if sieg && heim > 0 {
                        self.weiler_beraubt(z, k)
                    } else {
                        self.weiler_gerettet(z, nr, k)
                    }
                    if heim == 0 {
                        self.wieder_daheim(z, nr);
                    }
                }
            }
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
    fn weilerstand(&mut self, k: u8) -> &mut Weilerstand {
        let v = &mut self.herrschaften.weiler;
        if v.len() <= k as usize {
            v.resize(k as usize + 1, Weilerstand::default());
        }
        &mut v[k as usize]
    }
    fn weiler_beraubt(&mut self, z: &mut Zug, k: u8) {
        z.beute[Ware::Korn] = KORN.min(z.heim * 4);
        z.ausgang = Ausgang::Gelungen;
        (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
        self.weilerstand(k).ruhe_bis = self.tag() + RUHE;
        let w = &self.land.orte.weiler[k as usize];
        let (name, ort, taler) = (w.name.clone(), w.platz.ort, super::beute::wert(&z.beute, 0, 0));
        self.melde(Was::Weilerraub(name, taler), ort);
    }
    fn weiler_gerettet(&mut self, z: &mut Zug, nr: u8, k: u8) {
        z.ausgang = Ausgang::Geschlagen;
        (z.stand, z.seit) = (Zugstand::Rueckweg, self.zeit);
        self.tat_merken(nr, Seite::Wir, Tat::Drohung, 0.6);
        let tag = self.tag();
        let s = self.weilerstand(k);
        (s.gerettet, s.ruhe_bis) = (s.gerettet + 1, tag + RUHE);
        let oft = s.gerettet;
        let w = self.land.orte.weiler[k as usize].clone();
        // Everybody has heard who stood there.
        for n in (0..self.herrschaften.liste.len() as u8).filter(|n| *n != nr) {
            self.tat_merken(n, Seite::Wir, Tat::Hilfe, 0.2);
        }
        if oft >= ZWEIMAL && self.weiler_frei(k as usize) {
            self.gebiet_geht(w.gebiet, Seite::Wir);
            self.melde(Was::Weiler(w.name, true), w.platz.ort);
        } else {
            self.melde(Was::Weiler(w.name, false), w.platz.ort);
        }
    }
}
impl Welt {
    #[doc(hidden)]
    pub fn weiler_probe(&mut self, nr: u8) -> bool {
        self.weiler_sinnen(nr)
    }
}
