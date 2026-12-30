//! Who takes part.
use super::{FREMDE, Sache, Stand, Vorfall};
use crate::bauen::{Art::*, Weise};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::{Ort, TAG, Ware::*, Welt, abstand};

impl Welt {
    pub(super) fn besetze(&mut self, was: Sache) -> Option<Vorfall> {
        let bis = self.zeit + 0.25 * TAG as f64;
        let los = self.zufall.unter(1000);
        let leer = |m: &Mensch, ort: Ort| Vorfall {
            id: 0,
            was,
            stand: Stand::Kommt,
            mensch: m.id,
            zweiter: None,
            name: m.name.clone(),
            ort,
            bis,
            ware: None,
            gebracht: 0,
            zahl: 0,
            punkte: [0; 2],
            wahl: None,
            fassung: 0,
            mal: 0,
        };
        let szene = self.szene.as_ref().map(|s| (s.mensch, s.zweiter));
        let frei = |m: &&Mensch| m.tauglich() && Self::rufbar(m) && !self.ist_wache(m) && !self.am_tor(m) && szene.is_none_or(|s| s.0 != m.id && s.1 != Some(m.id));
        match was {
            Sache::Klein(k) => self.klein_besetze(k, los, leer),
            _ if was.nachtleben() => {
                let v: Vec<u32> = self.dorf().filter(frei).map(|m| m.id).collect();
                let v = self.nachtleben_besetze(was, los, v, leer)?;
                self.rufe(v.mensch, vec![]).then_some(v)
            }
            Sache::Verlaufen => {
                let kinder: Vec<_> = self.dorf().filter(|m| m.wer == Wer::Kind && Self::rufbar(m) && m.drin.is_none() && !m.krank()).collect();
                let kind = kinder.get(los % kinder.len().max(1))?;
                let mutter = self.dorf().find(|m| m.haushalt == kind.haushalt && frei(m))?;
                let (mut v, kind, heim) = (leer(mutter, kind.ort), kind.id, kind.ort);
                v.name = self.wer(kind)?.name.clone();
                v.zweiter = Some(kind);
                // Far enough to be lost, near enough to be found.
                let ort = (0..160).find_map(|_| {
                    let (w, r) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(34., 62.));
                    let o = [heim[0] + r * w.sin(), heim[1] + r * w.cos()];
                    let wald = self.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 13.).count();
                    // A small clearing: one shall see the child once one is there.
                    let licht = self.land.baeume.iter().all(|b| abstand(b.ort, o) > 2.6);
                    let leer = self.bauten.iter().all(|b| abstand(b.ort, o) > 16.);
                    let innen = o[0].abs() < 105. && o[1].abs() < 105. && self.karte.frei(o) && !self.land.nass(o);
                    (innen && leer && licht && wald > 2 && self.karte.suche(heim, o).is_some()).then_some(o)
                })?;
                v.ort = ort;
                self.rufe(kind, vec![Tun::Geh(ort)]).then_some(v)
            }
            Sache::Fund => {
                let grabend: Vec<_> = self
                    .dorf()
                    .filter(|m| frei(m) && m.drin.is_none() && m.pfad().is_empty())
                    .filter(|m| matches!(m.haltung, Haltung::Graben | Haltung::Jaeten | Haltung::Saeen | Haltung::Haemmern) && self.land.gebiete[self.land.gebiet(m.ort)].eigen)
                    .collect();
                let m = grabend.get(los % grabend.len().max(1))?;
                let mut v = leer(m, m.ort);
                v.zahl = 4 + (los % 5) as u16;
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Staunen, 2.5, Wirkung::Nichts)]).then_some(v)
            }
            Sache::Wette => {
                let paare: Vec<_> = self
                    .bauten
                    .iter()
                    .filter(|b| b.fertig() && matches!(b.art.weise(), Weise::Wald | Weise::Bruch | Weise::Angeln) && self.hindernis(b).is_none())
                    .filter_map(|b| {
                        let mut w = self.dorf().filter(|m| m.arbeit == Some(b.id) && m.tauglich() && m.drin.is_none() && Self::rufbar(m));
                        Some((w.next()?, w.next()?, b))
                    })
                    .collect();
                let (a, b, haus) = paare.get(los % paare.len().max(1))?;
                // In the open, where both have room for big words.
                let mut v = leer(a, self.im_freien(haus.tuer(), 2.));
                v.zweiter = Some(b.id);
                let (a, b) = (v.mensch, b.id);
                (self.rufe(a, vec![]) && self.rufe(b, vec![])).then_some(v)
            }
            Sache::Nickerchen => {
                let v: Vec<_> = self
                    .dorf()
                    .filter(|m| frei(m) && m.drin.is_none() && m.arbeit.is_some() && m.pfad().is_empty())
                    .filter(|m| matches!(m.haltung, Haltung::Faellen | Haltung::Hacken | Haltung::Angeln | Haltung::Saegen | Haltung::Graben | Haltung::Jaeten | Haltung::Kneten))
                    .collect();
                let m = v.get(los % v.len().max(1))?;
                // Beside the work, not with the legs in the chopping block.
                let v = leer(m, self.im_freien(m.ort, 0.7));
                self.rufe(v.mensch, vec![]).then_some(v)
            }
            Sache::Hochzeit if self.feier.as_ref().is_some_and(|f| f.paar.is_some()) => None,
            Sache::Hochzeit => {
                // Grown-up children who live with their parents, both with a free hand: nobody waits for a bride with a stone on her back.
                let ledig: Vec<_> = self
                    .dorf()
                    .filter(|m| {
                        m.tauglich() && Self::rufbar(m) && !self.ist_wache(m) && self.haushalt(m.haushalt).is_some_and(|h| h.trauer() <= 0. && !h.koffer() && h.hunger() <= 0.)
                    })
                    .filter(|m| self.erwachsenes_kind(m))
                    .collect();
                let (a, b) = ledig.iter().enumerate().find_map(|(i, a)| ledig[i + 1..].iter().find(|b| b.haushalt != a.haushalt && b.wer != a.wer).map(|b| (*a, *b)))?;
                let ware = [(Bier, 3), (Wein, 1), (Brot, 4), (Fisch, 4)].into_iter().find(|&(w, n)| self.bestand(w) >= n as u32 + if w.essbar() { 6 } else { 0 })?;
                let mut v = leer(a, self.vor_der_burg(-0.56).0);
                v.name = format!("{} und {}", a.name, b.name);
                (v.zweiter, v.ware) = (Some(b.id), Some(ware));
                // Whoever has a hand free comes at once.
                for id in [v.mensch, b.id] {
                    self.rufe(id, vec![]);
                }
                Some(v)
            }
            Sache::Nachbar => {
                // Of a small camp he asks less, but never half of what there is.
                let klein = self.erste_stunde() || self.lagerplatz();
                let n = if klein { 4 } else { 6 };
                let ware = [Brennholz, Bretter, Fisch, Brot, Kohl, Korn]
                    .into_iter()
                    .filter(|&w| self.bestand(w) >= if klein { 8 } else { 16 })
                    .max_by_key(|&w| self.bestand(w) as i32 - self.ziel(w) as i32 / 2)?;
                let mut v = self.fremder(was, "Bote von nebenan", Wer::Mann, 200)?;
                v.ware = Some((ware, n));
                Some(v)
            }
            Sache::Tausch => {
                let (ware, k) = self.tauschangebot()?;
                let mut v = self.fremder(was, "Krämer Knut", Wer::Mann, 210)?;
                (v.ware, v.zahl) = (Some(ware), k);
                // He halts where it is warm, a few steps from those who sit there.
                if let Some(f) = self.feuerstelle() {
                    v.ort = self.im_freien(f.ort, 4.6);
                }
                if let Some(m) = self.leute.iter_mut().find(|m| m.id == v.mensch) {
                    m.fuhre = Fuhre::Karre;
                }
                Some(v)
            }
            Sache::Herold => {
                let a = self.herren.angebot.clone()?;
                let mut v = self.fremder(was, &self.herr_name(a.herr), self.herr_wer(a.herr), self.herr_gesicht(a.herr))?;
                if let crate::herren::Ziel::Waren(w, n) = a.ziel {
                    v.ware = Some((w, n));
                }
                Some(v)
            }
            Sache::Fremder(f) => self.fremder(was, FREMDE[f as usize], Wer::Mann, 40 + f as u8 * 7),
            Sache::Schlafwandler => {
                let v: Vec<_> = self.dorf().filter(|m| frei(m) && m.drin.is_some() && m.haltung == Haltung::Liegen).collect();
                let m = v.get(los % v.len().max(1))?;
                let ziel = [crate::hof::PLATZ[0] + 2.6, crate::hof::PLATZ[1] + 1.4];
                let v = leer(m, ziel);
                self.rufe(v.mensch, vec![]).then_some(v)
            }
            Sache::Nachtsuche => {
                let v: Vec<_> = self.dorf().filter(|m| frei(m) && m.drin.is_some() && m.haltung == Haltung::Liegen).collect();
                let m = v.get(los % v.len().max(1))?;
                let haeuser: Vec<_> = self.bauten.iter().filter(|b| b.fertig() && !b.art.reihe() && !matches!(b.art, Burg | Wohnhaus) && abstand(b.ort, m.ort) < 70.).collect();
                let b = haeuser.get(los / 7 % haeuser.len().max(1))?;
                let mut v = leer(m, b.tuer());
                v.zahl = (los % 3) as u16;
                self.rufe(v.mensch, vec![]).then_some(v)
            }
            _ => None,
        }
    }
    /// Somebody comes up the road and asks at the castle.
    fn fremder(&mut self, was: Sache, name: &str, wer: Wer, gesicht: u8) -> Option<Vorfall> {
        let (platz, _) = self.vor_der_burg(0.8);
        let start = self.eingang();
        self.karte.suche(start, platz)?;
        let mensch = self.mensch(name, wer, 0, Rolle::Fremder, start, gesicht);
        let bis = self.zeit + 0.3 * TAG as f64;
        Some(Vorfall {
            id: 0,
            was,
            stand: Stand::Kommt,
            mensch,
            zweiter: None,
            name: name.into(),
            ort: platz,
            bis,
            ware: None,
            gebracht: 0,
            zahl: 0,
            punkte: [0; 2],
            wahl: None,
            fassung: 0,
            mal: 0,
        })
    }
}
