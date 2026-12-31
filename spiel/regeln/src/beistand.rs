//! Who comes when a house cannot help itself: neighbours with wood and soup, two brothers for the dead, an aunt for children left alone.
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{Haushalt, Was};
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Somebody of the family next door fetches the children.
#[derive(Clone, Serialize, Deserialize)]
pub struct Muhme {
    pub mensch: u32,
    /// All are there, off they go.
    pub gehen: bool,
    pub seit: f64,
}
const MUHMEN: [&str; 3] = ["Muhme Grete", "Muhme Lene", "Muhme Walburg"];
const BRUEDER: [&str; 2] = ["Bruder Anselm", "Bruder Beda"];
/// What each of them has on his back, the first time in a winter. The monastery has to get through it as well.
const GABEN: [(Ware, u16); 2] = [(Brot, 6), (Brennholz, 14)];
/// The faces of pilgrims, and of women from the valley next door.
const KUTTE: u8 = 61;
pub const MUHME: u8 = 75;

impl Welt {
    /// All the grown-ups of this house are in bed, and nobody fetches anything.
    pub fn liegt_danieder(&self, h: u32) -> bool {
        let mut gross = self.dorf().filter(|m| m.haushalt == h && m.tot().is_none() && !m.fort && m.wer != Wer::Kind).peekable();
        gross.peek().is_some() && gross.all(|m| m.krank() || m.wund() > 0)
    }
    /// Nothing to eat lies in the house and nothing is on its way there.
    fn topf_leer(&self, h: u32) -> bool {
        let id = self.heim(h);
        self.bau(id).is_some_and(|b| b.lager().essen() + Ware::ESSEN.iter().map(|&w| self.kommt(id, w)).sum::<u16>() < self.portion(h))
    }
    fn holz_im_haus(&self, h: u32) -> u16 {
        let id = self.heim(h);
        self.bau(id).map_or(0, |b| b.lager().waerme() + self.kommt(id, Brennholz) + 3 * self.kommt(id, Kohle))
    }
    /// A store has it to give away.
    pub(crate) fn gibt_es(&self, h: u32, waren: &[Ware]) -> bool {
        let heim = self.heim(h);
        let von = self.bau(heim).map_or([0.; 2], |b| b.tuer());
        waren.iter().any(|&w| self.quelle(von, w, 1, Some(heim)).is_some())
    }
    /// Nobody starves or freezes to death beside a store that has what is missing, or next door to a full shelf.
    pub(crate) fn ohne_essen(&self, h: u32) -> bool {
        self.topf_leer(h) && !self.gibt_es(h, &Ware::ESSEN) && self.nachbar_gibt(h).is_none()
    }
    pub(crate) fn ohne_feuer(&self, h: &Haushalt) -> bool {
        h.glut() <= 0. && self.holz_im_haus(h.id) == 0 && !self.gibt_es(h.id, &[Kohle, Brennholz])
    }
    /// A house where it freezes or where nobody can get up, and what lies in store for it: somebody will go there.
    pub fn zu_helfen(&self) -> Option<u32> {
        let mut v: Vec<&Haushalt> = self.haushalte.iter().filter(|h| (h.kalt() > 0.3 || h.hunger() >= 1. || self.liegt_danieder(h.id)) && !self.mangel(h).is_empty()).collect();
        v.sort_by(|a, b| b.hunger().max(b.kalt()).total_cmp(&a.hunger().max(a.kalt())));
        v.into_iter().find(|h| self.mangel(h).iter().any(|w| self.gibt_es(h.id, w)) && self.dorf().any(|m| m.id != 0 && m.tauglich() && m.wer != Wer::Kind)).map(|h| h.id)
    }
    /// Something is missing in this house, a store has it, and somebody could go.
    pub(crate) fn hilfe_liegt_bereit(&self, h: &Haushalt) -> bool {
        let von = self.bau(self.heim(h.id)).map_or([0.; 2], |b| b.tuer());
        self.mangel(h).iter().any(|w| self.gibt_es(h.id, w)) && self.wer_hilft(h.id, von).is_some()
    }
    /// What has to be carried into this house, the more urgent first.
    fn mangel(&self, h: &Haushalt) -> Vec<&'static [Ware]> {
        const FEUER: &[Ware] = &[Brennholz, Kohle];
        const TOPF: &[Ware] = &[Kohl, Brot, Fisch, Salzfisch];
        let viele = self.wohnen_hier(self.heim(h.id));
        // Enough for half a day, or the fire is out again before anybody comes back.
        let halb = (self.heizbedarf() / 2.).ceil().max(2.) as u16;
        let ofen = self.heizbedarf() > 0.1 && self.holz_im_haus(h.id) < halb * viele;
        let topf = h.haus.is_some() && self.topf_leer(h.id) && (h.hunger() > 0. || self.stunde() >= 13.);
        let mut v = vec![];
        if ofen {
            v.push(FEUER);
        }
        if topf {
            v.insert(if h.glut() <= 0. { v.len() } else { 0 }, TOPF);
        }
        v
    }
    /// Sees to houses that cannot see to themselves.
    pub(crate) fn pflegen(&mut self) {
        if self.alarm() {
            return;
        }
        let nachts = !(5.5..22.).contains(&self.stunde());
        let mut faelle: Vec<(f32, u32)> = self
            .haushalte
            .iter()
            .filter(|h| {
                // By night only where it is a matter of life and death.
                if nachts { h.kalt() >= 3. && h.glut() <= 0. } else { h.kalt() > 0.3 || h.hunger() >= 1. || self.liegt_danieder(h.id) }
            })
            .map(|h| (h.hunger().max(h.kalt()), h.id))
            .collect();
        faelle.sort_by(|a, b| b.0.total_cmp(&a.0));
        // A few at a time: searching all stores for everybody costs more than one look.
        let mut wege = 0;
        for (_, h) in faelle {
            wege += self.hilf(h) as u32;
            if wege >= 2 {
                break;
            }
        }
    }
    /// Sends somebody to this house with what is missing there.
    pub(crate) fn hilf(&mut self, h: u32) -> bool {
        let Some(hh) = self.haushalt(h) else { return false };
        let fehlt = self.mangel(hh);
        let heim = self.heim(h);
        let Some(b) = self.bau(heim) else { return false };
        let (tuer, [platz, mitte]) = (b.tuer(), b.klopfplatz());
        let mut geht = false;
        for waren in fehlt {
            let Some((w, (s, ort, da))) = waren.iter().find_map(|&w| Some((w, self.quelle(tuer, w, 1, Some(heim))?))) else { continue };
            let Some((wer, krank)) = self.wer_hilft(h, ort) else { continue };
            // Whoever is ill himself drags home one log.
            let n = da.min(if krank {
                1
            } else if w.essbar() {
                self.portion(h).max(2)
            } else {
                w.last().max(3)
            });
            let mut p = VecDeque::new();
            self.hole(&mut p, s, ort, w, n);
            self.bringe(&mut p, heim, w, n);
            if self.wer(wer).is_some_and(|m| m.haushalt != h) {
                p.extend([
                    Tun::Geh(platz),
                    Tun::Schau(mitte),
                    Tun::Tu(Haltung::Klopfen, 2.5, Wirkung::Nichts),
                    Tun::Geh(tuer),
                    Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(heim)),
                    Tun::Tu(Haltung::Stehen, 9., Wirkung::Nichts),
                ]);
            }
            geht |= self.rufe(wer, p.into());
        }
        geht
    }
    /// One of the family who can stand, a neighbour, and if there is nobody else whoever lies there ill.
    fn wer_hilft(&self, h: u32, ort: Ort) -> Option<(u32, bool)> {
        self.dorf()
            .filter(|m| {
                m.id != 0
                    && m.wer != Wer::Kind
                    && Self::rufbar(m)
                    && !m.buendel
                    && !m.schlaf
                    && !self.ist_wache(m)
                    && (m.haushalt == h || self.haushalt(m.haushalt).is_none_or(|x| !x.koffer()))
            })
            .filter(|m| m.tauglich() || m.haushalt == h)
            .filter(|m| !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_) | Wirkung::Ducken(..) | Wirkung::Nimm(..) | Wirkung::Gib(..) | Wirkung::Tat(_)))))
            .filter(|m| self.vorfall.as_ref().is_none_or(|v| v.mensch != m.id && v.zweiter != Some(m.id)))
            .map(|m| {
                (
                    if !m.tauglich() {
                        3
                    } else if m.haushalt == h {
                        0
                    } else {
                        1 + m.arbeit.is_some() as u8
                    },
                    abstand(m.ort, ort),
                    m.id,
                )
            })
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|m| (m.2, m.0 == 3))
    }

    /// How badly this one's house is off.
    pub fn not_daheim(&self, m: &Mensch) -> f32 {
        self.haushalt(m.haushalt).filter(|_| m.rolle == Rolle::Dorf).map_or(0., |h| h.hunger().max(h.kalt()))
    }
    /// Cold and hungry one does not play, dance or laugh: a few steps with a hanging head, hands rubbed, a look at the store.
    pub(crate) fn matt(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.not_daheim(m) < 1. {
            return false;
        }
        let kalt = self.haushalt(m.haushalt).is_some_and(|h| h.kalt() >= 1.);
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        let heim = self.bau(self.heim(m.haushalt)).map_or(m.ort, |b| b.tuer());
        let ziele = [heim, crate::hof::PLATZ, self.bauten[0].tuer(), self.bauten.iter().find(|b| b.art == crate::Art::Lager && b.fertig()).map_or(heim, |b| b.tuer())];
        let mitte = ziele[self.zufall.unter(4) as usize];
        if self.zufall.zahl() < 0.4 {
            let platz = self.sitzplatz(m.id, m.ort, 20.);
            if self.setze_hin(platz, 16., p) {
                return true;
            }
        }
        let (w, l) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(2.4, 5.));
        let o = [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()];
        if !self.karte.frei(o) {
            p.push_back(tu(if kalt { Haltung::Frieren } else { Haltung::Stehen }, 6.));
            return true;
        }
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(mitte));
        let t = self.zufall.zwischen(5., 11.);
        p.push_back(tu(if kalt { Haltung::Frieren } else { Haltung::Stehen }, t));
        if self.zufall.zahl() < 0.5 {
            p.push_back(tu(Haltung::Stehen, t * 0.6));
        }
        true
    }

    // From outside
    pub fn nur_kinder_da(&self) -> bool {
        let mut da = self.dorf().filter(|m| m.id != 0 && m.tot().is_none() && !m.fort).peekable();
        da.peek().is_some() && da.all(|m| m.wer == Wer::Kind)
    }
    /// The monastery has still something to give this winter.
    fn kloster_gibt(&self) -> bool {
        self.geschichte.gaben == 0 || self.tag() + 1 >= self.geschichte.gaben + crate::kalender::JAHR / 2
    }
    /// Everybody lies in bed and in one house it is getting serious: somebody has to be sent for.
    fn elend(&self) -> bool {
        self.kloster_gibt() && self.haushalte.iter().any(|h| h.hunger().max(h.kalt()) >= crate::not::FOLGEN[0] && self.liegt_danieder(h.id))
    }
    /// Nobody left to carry: the day on which two come from the monastery, at seven in the morning. For the dead they come at once.
    /// For the living the word needs a day to get there: whoever was looked after so badly that it takes longer dies before.
    pub fn brueder_kommen(&self) -> Option<u32> {
        let frueh = |t: f64| (t / TAG as f64 - 7. / 24. - 0.01).ceil().max(0.) as u32;
        if !self.beistand.is_empty() || self.dorf().filter(|m| m.tauglich() && m.wer != Wer::Kind).count() >= 2 {
            return None;
        }
        if self.dorf().any(|m| m.tot().is_some_and(|t| t > TAG / 6.)) {
            return Some(frueh(self.zeit));
        }
        self.elend().then(|| frueh(self.geschichte.bote.unwrap_or(self.zeit) + TAG as f64))
    }
    /// In the morning, along the road.
    pub(crate) fn beistand_stunde(&mut self, h: u32) {
        let kommen = self.brueder_kommen();
        self.geschichte.bote = kommen.and(self.geschichte.bote.or(Some(self.zeit)));
        if h != 7 || self.einwohner() == 0 {
            return;
        }
        let von = self.eingang();
        if kommen.is_some_and(|t| t <= self.tag()) {
            let gibt = self.kloster_gibt();
            for (n, (w, menge)) in BRUEDER.into_iter().zip(GABEN) {
                let id = self.mensch(n, Wer::Mann, 0, Rolle::Fremder, von, KUTTE);
                self.beistand.push(id);
                if gibt {
                    self.leute.last_mut().unwrap().aufnehmen(w, menge);
                    self.buch.rein[w as usize] += menge as i64;
                }
            }
            if gibt {
                self.geschichte.gaben = self.tag() + 1;
            }
            self.melde(if gibt { Was::Brueder } else { Was::BruederLeer }, von);
        }
        if self.muhme.is_none() && self.nur_kinder_da() {
            let name = MUHMEN[self.saat as usize % MUHMEN.len()];
            let mensch = self.mensch(name, Wer::Frau, 0, Rolle::Fremder, von, MUHME);
            self.muhme = Some(Muhme { mensch, gehen: false, seit: self.zeit });
            let n = self.einwohner() as u32;
            self.melde(Was::Muhme(name.into(), n), von);
        }
    }
    fn treff(&self) -> Ort {
        self.vor_der_burg(0.8).0
    }
    /// What the brothers and the aunt do here. Nothing more to do: they go home.
    pub(crate) fn beistand_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if self.beistand.contains(&m.id) {
            // First what they have brought, to whoever wants for it most.
            if let Some((w, n)) = m.traegt() {
                let arg = |h: &&Haushalt| if w.essbar() { h.hunger() } else { h.kalt() };
                let heim = self.haushalte.iter().max_by(|a, b| arg(a).total_cmp(&arg(b))).map_or(self.bauten[0].id, |h| self.heim(h.id));
                let mut p = VecDeque::new();
                self.bringe(&mut p, heim, w, n);
                return Some(p);
            }
            let naechster = self.liegt_da(m.ort, true).or_else(|| self.tragen.iter().find_map(|t| t.wen));
            let Some(o) = naechster.and_then(|id| self.wer(id)).map(|t| t.ort) else {
                self.beistand.retain(|&id| id != m.id);
                return None;
            };
            let w = m.id as f32 * 2.4;
            let platz = [o[0] + 2.4 * w.sin(), o[1] + 2.4 * w.cos()];
            let platz = self.karte.nah_ort(platz).unwrap_or(platz);
            let weit = abstand(m.ort, platz) > 1.2;
            return Some(weit.then_some(Tun::Geh(platz)).into_iter().chain([Tun::Schau(o), tu(Haltung::Trauern, 4.5)]).collect());
        }
        let a = self.muhme.clone().filter(|a| a.mensch == m.id)?;
        // Who leaves in this very step still counts: without her the last child would not be told as fetched.
        let kinder: Vec<(u32, Ort)> = self.dorf().filter(|k| k.id != 0 && k.tot().is_none()).map(|k| (k.id, k.ort)).collect();
        if kinder.is_empty() || self.dorf().any(|m| m.id != 0 && m.tot().is_none() && !m.fort && m.wer != Wer::Kind) {
            self.muhme = None;
            return None;
        }
        if a.gehen && m.hand.is_none() && abstand(m.ort, self.treff()) < 3. {
            // One hand for the nearest, and off.
            let k = kinder.iter().min_by(|x, y| abstand(x.1, m.ort).total_cmp(&abstand(y.1, m.ort)))?;
            return Some([Tun::Schau(k.1), Tun::Tu(Haltung::Stehen, 0.8, Wirkung::AnHand(k.0)), Tun::Geh(self.eingang()), tu(Haltung::Stehen, 0.5)].into());
        }
        let ziel = if a.gehen { self.eingang() } else { self.treff() };
        if abstand(m.ort, ziel) > 1.2 {
            return Some([Tun::Geh(ziel), tu(if a.gehen { Haltung::Stehen } else { Haltung::Rufen }, 2.5)].into());
        }
        let nah = kinder.iter().filter(|k| abstand(k.1, m.ort) < 4.).count();
        let &(erstes, o) = kinder.iter().min_by(|x, y| abstand(x.1, m.ort).total_cmp(&abstand(y.1, m.ort)))?;
        if a.gehen {
            return Some([Tun::Schau(o), tu(Haltung::Winken, 2.45)].into());
        }
        if nah < kinder.len() && (nah == 0 || self.zeit - a.seit < TAG as f64 / 6.) {
            return Some([Tun::Schau(o), tu(if nah == 0 { Haltung::Rufen } else { Haltung::Winken }, 2.45)].into());
        }
        self.muhme.as_mut()?.gehen = true;
        for k in self.leute.iter_mut().filter(|k| kinder.iter().any(|x| x.0 == k.id)) {
            // Wrapped in her shawl, with something hot inside, even the small ones can walk again.
            k.buendel = true;
            k.genesen();
        }
        // The nearest one runs right into her arms.
        let d = abstand(o, m.ort).max(0.01);
        let arme = [m.ort[0] + (o[0] - m.ort[0]) / d * 0.58, m.ort[1] + (o[1] - m.ort[1]) / d * 0.58];
        let lauf = (d - 0.58).max(0.) / 1.2;
        self.rufe(erstes, vec![Tun::Geh(arme), Tun::Schau(m.ort), tu(Haltung::Stehen, 5.)]);
        Some([Tun::Schau(o), Tun::Tu(Haltung::Stehen, lauf + 0.5, Wirkung::Umarme(erstes))].into())
    }
    /// The children run to her, and then along the road beside her.
    pub(crate) fn zur_muhme(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(a) = self.muhme.clone().filter(|_| m.wer == Wer::Kind) else { return false };
        let Some(sie) = self.wer(a.mensch).map(|x| x.ort) else { return false };
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if a.gehen && abstand(sie, self.eingang()) < 3. && abstand(m.ort, sie) < 4. {
            p.push_back(tu(Haltung::Winken, 1. + (m.id % 5) as f32 * 0.6));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort));
            return true;
        }
        if !a.gehen && abstand(sie, self.treff()) > 14. {
            return false;
        }
        let w = m.id as f32 * 2.4;
        let platz = [sie[0] + 1.5 * w.sin(), sie[1] + 1.5 * w.cos()];
        let platz = self.karte.nah_ort(platz).unwrap_or(platz);
        let weit = abstand(m.ort, platz);
        if weit > 1.2 {
            p.push_back(if weit > 5. && !m.krank() { Tun::Renn(platz) } else { Tun::Geh(platz) });
        }
        p.push_back(Tun::Schau(sie));
        p.push_back(tu(Haltung::Stehen, if a.gehen { 0.4 } else { 2. }));
        true
    }
}
