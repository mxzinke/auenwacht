//! Small stories for quiet minutes: somebody wants something, the player decides, the village bears it.
mod auftritt;
mod ausgang;
mod besetzung;
#[cfg(test)]
mod tests;
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Ort, TAG, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Fremd {
    Spielmann,
    /// Pulls teeth and drives out fevers.
    Bader,
    Soldat,
    Pilger,
    /// Asks a little too much about the store.
    Gauner,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sache {
    /// A child sits in the wood and does not find home.
    Verlaufen,
    /// Somebody at the gate asks for a bed.
    Fremder(Fremd),
    /// A pot of coins in the ground.
    Fund,
    /// Two of the same trade, and each is the faster one.
    Wette,
    /// The lord next door has run out of something.
    Nachbar,
    /// A stranger with a cart halts at the fire: our goods against one of two of his.
    Tausch,
    Hochzeit,
    /// Asleep at work.
    Nickerchen,
    Schlafwandler,
    /// A light goes round in the dark: somebody looks for something.
    Nachtsuche,
    /// A lord sends word and wants something big.
    Herold,
    /// Stories at a fire on the green.
    Lagerfeuer,
    /// What comes first tomorrow?
    Morgenplan,
    /// Where shall the guards stand tonight?
    Nachtwache,
    /// Sings where others sleep.
    Zecher,
    /// Something rustles in the store.
    Raschelt,
    /// Awake long before the birds, and wants to begin.
    Fruehauf,
    /// The neighbour's cock crows since three.
    Hahn,
    /// Tomorrow a dealer comes: what shall he load?
    Einkauf,
    /// One of the many that are told only once, see klein.rs.
    Klein(u8),
}
impl Sache {
    /// In how many wordings it can be told.
    pub fn fassungen(self) -> u8 {
        match self {
            Sache::Nachtsuche | Sache::Raschelt => 5,
            Sache::Verlaufen | Sache::Nickerchen | Sache::Schlafwandler | Sache::Lagerfeuer | Sache::Zecher | Sache::Fruehauf | Sache::Einkauf => 4,
            Sache::Morgenplan => 6,
            Sache::Fund | Sache::Wette | Sache::Nachbar | Sache::Nachtwache | Sache::Fremder(Fremd::Spielmann) => 3,
            Sache::Fremder(_) | Sache::Hochzeit => 2,
            Sache::Herold | Sache::Hahn | Sache::Tausch | Sache::Klein(_) => 1,
        }
    }
    /// Nothing to weigh: it plays by itself, and whoever happens to look has something to smile at.
    pub fn von_allein(self) -> bool {
        match self {
            Sache::Klein(k) => crate::klein::gewicht(k) != [true; 3],
            Sache::Verlaufen
            | Sache::Nickerchen
            | Sache::Schlafwandler
            | Sache::Nachtsuche
            | Sache::Raschelt
            | Sache::Zecher
            | Sache::Fremder(_)
            | Sache::Morgenplan
            | Sache::Nachtwache
            | Sache::Einkauf
            | Sache::Lagerfeuer
            | Sache::Fruehauf
            | Sache::Hahn => true,
            Sache::Fund | Sache::Wette | Sache::Nachbar | Sache::Hochzeit | Sache::Herold | Sache::Tausch => false,
        }
    }
    /// Something the lord ought to know all the same: a child was lost.
    pub fn nennenswert(self) -> bool {
        !self.von_allein() || self == Sache::Verlaufen
    }
    pub fn nummer(self) -> u8 {
        match self {
            Sache::Klein(k) => crate::klein::AB + k,
            Sache::Verlaufen => 0,
            Sache::Fund => 1,
            Sache::Wette => 2,
            Sache::Nachbar => 3,
            Sache::Hochzeit => 4,
            Sache::Nickerchen => 5,
            Sache::Schlafwandler => 6,
            Sache::Nachtsuche => 7,
            Sache::Fremder(f) => 10 + f as u8,
            Sache::Herold => 28,
            Sache::Einkauf => 29,
            Sache::Lagerfeuer => 30,
            Sache::Morgenplan => 31,
            Sache::Nachtwache => 32,
            Sache::Zecher => 33,
            Sache::Raschelt => 34,
            Sache::Fruehauf => 35,
            Sache::Hahn => 36,
            // Among the strangers.
            Sache::Tausch => 20,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stand {
    /// It has begun, but nobody has noticed yet.
    Kommt,
    Offen,
    Laeuft,
    /// The lost child is on its way into two arms.
    Heim,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vorfall {
    pub id: u32,
    pub was: Sache,
    pub stand: Stand,
    /// Who speaks, and who else it is about.
    pub mensch: u32,
    pub zweiter: Option<u32>,
    pub name: String,
    pub ort: Ort,
    pub bis: f64,
    /// What is asked for, and how much of it has come.
    pub ware: Option<(Ware, u16)>,
    pub gebracht: u16,
    /// Coins in the pot, or which story is told.
    pub zahl: u16,
    /// How far each of the two has come.
    pub punkte: [u16; 2],
    pub wahl: Option<u8>,
    /// In which words it is told.
    #[serde(default)]
    pub fassung: u8,
    /// So often it has been told before.
    #[serde(default)]
    pub mal: u8,
}
impl Vorfall {
    /// Wording and count, see geschichten.rs.
    pub fn worte(&self) -> u8 {
        self.fassung + crate::schritte::MAL * self.mal
    }
}
/// A stranger who may stay the night.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Gastbett {
    pub mensch: u32,
    pub wer: Fremd,
    pub tag: u32,
}
/// Real seconds they talk about it before they see to it themselves.
const BERATEN: f64 = 9.;
/// Real seconds without anything to decide before a story may begin.
const RUHE: f64 = 140.;
pub const EINSATZ: i32 = 2;
/// What a lord gives in return for goods he was short of.
pub(crate) fn gegenwert(w: Ware, n: u16) -> i32 {
    (w.wert() * n as i32 * 3 / 2).clamp(8, 24)
}
/// Between two who hug.
const NAH: f32 = 0.53;
const FREMDE: [&str; 5] = ["Fiedel-Frieder", "Bader Beiß", "Hauptmann a. D. Humpel", "Bruder Blasius", "Hans. Einfach Hans"];
impl Welt {
    /// Nobody is bored: this remembers when there was last something to decide.
    pub(crate) fn anlass(&mut self) {
        self.letzter_anlass = self.zeit;
    }
    /// Who looks after a story when it has a person in it.
    pub fn vorfall_offen(&self) -> Option<&Vorfall> {
        self.vorfall.as_ref().filter(|v| v.stand == Stand::Offen)
    }
    /// The story that waits for a word of the lord. The others go on without him.
    pub fn vorfall_fragt(&self) -> Option<&Vorfall> {
        self.vorfall_offen().filter(|v| !v.was.von_allein())
    }
    /// The lord himself has helped this time: what was before is forgotten, and the thanks count from there.
    pub(crate) fn geholfen(&mut self, haushalt: u32, wie: f32) {
        if wie >= crate::wirkt::MERKT {
            self.nachspiel_vergessen(haushalt, crate::nachspiel::Ausweg::Geholfen);
        }
        self.danke(haushalt, wie);
    }
    /// Pleased or cross, also about things that happen in the village without him.
    pub(crate) fn danke(&mut self, haushalt: u32, wie: f32) {
        if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt) {
            h.entscheidung(|h| h.dank_oder_groll(wie));
        }
    }
    pub(crate) fn danke_mensch(&mut self, id: u32, wie: f32) {
        if let Some(h) = self.wer(id).map(|m| m.haushalt) {
            self.danke(h, wie);
        }
    }
    /// The same while `m`, who just does something, is taken out of the village.
    pub(crate) fn danke_auch(&mut self, m: Option<&Mensch>, id: u32, wie: f32) {
        match m.filter(|m| m.id == id).map(|m| m.haushalt) {
            Some(h) => self.danke(h, wie),
            None => self.danke_mensch(id, wie),
        }
    }
    /// For probes: nobody owes anything any more.
    pub fn nichts_offen(&mut self) {
        self.gegengabe = None;
    }
    /// Somebody drops what they do and does this. Not with a load, on a ladder or in a fight.
    pub(crate) fn rufe(&mut self, id: u32, plan: Vec<Tun>) -> bool {
        let Some(i) = self.leute.iter().position(|m| m.id == id && Self::rufbar(m)) else { return false };
        let mut m = std::mem::take(&mut self.leute[i]);
        // Called away from the bench one gets up first. Else he walks off sitting in the air.
        let sass = m.drin.is_none() && crate::sitz::sitzend(&m) && !matches!(m.haltung, Haltung::Hinsetzen | Haltung::Aufstehen);
        self.verwerfen(&mut m);
        m.eimer_abstellen();
        m.schlaf = false;
        m.neuer_plan(plan.into());
        if sass && !matches!(m.plan().front(), Some(Tun::Renn(_) | Tun::Tu(Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen, ..)) | None) {
            m.vorziehen(Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
        }
        self.merke(m.plan(), 1);
        self.leute[i] = m;
        true
    }
    /// Asks something of their own, stands at the gate for it and will not come along.
    pub(crate) fn am_tor(&self, m: &Mensch) -> bool {
        self.bitten.iter().any(|b| b.stand == crate::wunsch::Stand::Offen && b.mensch == m.id) || self.meister_wartet().any(|x| x.mensch == m.id)
    }
    pub(crate) fn rufbar(m: &Mensch) -> bool {
        m.tot().is_none()
            && !m.fort
            && m.traegt().is_none()
            && m.festlast().is_none()
            && !m.eimer()
            && m.gegner.is_none()
            && m.hand.is_none()
            && m.fuhre == Fuhre::Hand
            && !Welt::oben(m)
    }
    /// On an errand for a story, a feud, a cradle or at the poles of a stretcher, and not free for the next one before that is done.
    /// Without this the dead and a captured banner once called the same woman back and forth all day.
    /// Who is on the way to a bucket counts too: the sleeper was never wetted because somebody's hat lay about.
    /// On pay day the mason and the table must not call the same helper back every second.
    pub(crate) fn beauftragt(m: &Mensch) -> bool {
        m.plan().iter().any(|t| {
            matches!(
                t,
                Tun::Tu(
                    _,
                    _,
                    Wirkung::Tat(_)
                        | Wirkung::Winter(_)
                        | Wirkung::Fehde(_)
                        | Wirkung::Wiege(_)
                        | Wirkung::Bahre(_)
                        | Wirkung::Gelaeut(_)
                        | Wirkung::Eimer(true)
                        | Wirkung::Unterhalt
                        | Wirkung::Zahltisch
                        | Wirkung::Zahltruhe(_)
                        | Wirkung::Steuerbeutel
                )
            )
        })
    }
    /// Adults with nothing better to do, the nearest first.
    pub(crate) fn helfer(&self, ort: Ort, ausser: &[u32]) -> Vec<u32> {
        let szene = |id: u32| self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id));
        // Whoever still has something of the last story in the hand takes that home first.
        let voll = |id: u32| self.requisiten.iter().any(|r| r.bei == crate::requisit::Bei::Hand(id));
        let mut v: Vec<(f32, u32)> = self
            .dorf()
            .filter(|m| {
                m.tauglich()
                    && !self.liegt_im_sterben(m)
                    && !szene(m.id)
                    && !voll(m.id)
                    && !Self::beauftragt(m)
                    && Self::rufbar(m)
                    && !self.ist_wache(m)
                    && !self.am_tor(m)
                    && !self.hat_urteil(m.id)
                    && !ausser.contains(&m.id)
            })
            .map(|m| (abstand(m.ort, ort) + if m.arbeit.is_some() { 40. } else { 0. }, m.id))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().map(|x| x.1).collect()
    }
    pub(crate) fn vor_der_tuer(&self, haushalt: u32) -> Ort {
        let b = self.bau(self.heim(haushalt)).unwrap_or(&self.bauten[0]);
        let (t, o) = (b.tuer(), b.ort);
        let l = abstand(t, o).max(0.1);
        // In a narrow lane the neighbour's back wall is that near: then right at the door.
        let platz = |d: f32| [t[0] + (t[0] - o[0]) / l * d, t[1] + (t[1] - o[1]) / l * d];
        [1.4, 0.9, 0.4].map(platz).into_iter().find(|&p| self.karte.frei(p) && self.karte.sieht(t, p)).unwrap_or(t)
    }
    /// A spot before the castle and the way one looks there, not under somebody's eaves.
    /// While there is no castle it is a spot at the fire.
    pub(crate) fn vor_der_burg(&self, x: f32) -> (Ort, Ort) {
        if let Some(p) = self.wartet_am_feuer((x > 0.) as usize) {
            return p;
        }
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let (mitte, hin) = (b.welt([0., l + 4.4]), b.welt([0., l + 14.]));
        let frei = self.im_freien(mitte, 1.6);
        let v = [frei[0] - mitte[0] + b.welt([x, l + 4.4])[0] - mitte[0], frei[1] - mitte[1] + b.welt([x, l + 4.4])[1] - mitte[1]];
        ([mitte[0] + v[0], mitte[1] + v[1]], [hin[0] + v[0], hin[1] + v[1]])
    }
    /// Every second: does a story begin, go on or end?
    pub(crate) fn vorfall_sekunde(&mut self) {
        if let Some((tag, taler)) = self.gegengabe.filter(|g| self.tag() >= g.0 && self.stunde() > 10.) {
            let _ = tag;
            self.gegengabe = None;
            self.bucht(crate::kasse::Posten::Dank, taler);
            let ort = self.bauten[0].tuer();
            self.melde(Was::Gegengabe(taler), ort);
        }
        self.anliegen_bei_tag();
        let Some(v) = self.vorfall.clone() else {
            self.vielleicht();
            return;
        };
        let da = |id: u32| self.wer(id).is_some_and(|m| m.tot().is_none() && !m.fort && !m.krank());
        let gefahr = self.banden.iter().any(|b| !b.dieb && b.lager.is_none() && !b.haust());
        if !da(v.mensch) || v.zweiter.is_some_and(|z| !da(z)) || gefahr {
            self.ende();
            return;
        }
        // A fire may have broken out on the way. A herald or a returning dealer can also arrive between two questions.
        if v.stand == Stand::Kommt && !v.was.von_allein() && (self.regie_ruht() || !self.frage_hat_luft() || self.offene_fragen() > 0) {
            if self.zeit > v.bis {
                self.ende();
            }
            return;
        }
        if v.stand == Stand::Offen && self.liest.is_some_and(|m| m == v.mensch || v.zweiter == Some(m)) {
            // Whoever is being listened to waits.
            let gang = self.uhrgang();
            if let Some(v) = &mut self.vorfall {
                v.bis += gang;
            }
            return;
        }
        if v.stand == Stand::Offen && v.was.von_allein() {
            if self.zeit > v.bis {
                return self.selbst(&v);
            }
            // The night hurries, the evening does not: told at the edge of the two, nobody waits four times as long.
            let laengstens = self.zeit + BERATEN * self.uhrgang();
            self.vorfall.iter_mut().for_each(|v| v.bis = v.bis.min(laengstens));
        }
        if matches!(v.was, Sache::Klein(_)) {
            return self.klein_sekunde(&v);
        }
        if v.was.nachtleben() {
            return self.nachtleben_sekunde(&v);
        }
        let vorbei = self.zeit > v.bis;
        if v.stand == Stand::Kommt && !vorbei && !self.requisiten_da(&v) {
            return;
        }
        match (v.was, v.stand) {
            (Sache::Fremder(_) | Sache::Nachbar | Sache::Tausch | Sache::Herold, Stand::Kommt) => {
                // In the young village they call from afar: there is no crowd yet to call over.
                let weit = if self.totenstill() {
                    90.
                } else if self.tag() < 8 {
                    14.
                } else {
                    1.
                };
                if self.wer(v.mensch).is_some_and(|m| abstand(m.ort, v.ort) < weit) {
                    self.oeffentlich();
                } else if vorbei {
                    self.ende();
                }
            }
            // Nobody notices a sleeper before he is out of the door.
            (Sache::Schlafwandler | Sache::Nachtsuche, Stand::Kommt)
                if !vorbei
                    && self
                        .wer(v.mensch)
                        .is_some_and(|m| m.drin.is_some() || v.was == Sache::Nachtsuche && abstand(m.ort, v.ort) > 5. || m.haltung == Haltung::Gehen && m.seit < 4.) => {}
            // Asleep first, then somebody notices.
            (Sache::Nickerchen, Stand::Kommt) if !vorbei && self.wer(v.mensch).is_some_and(|m| m.haltung != Haltung::Nickerchen || m.seit < 6.) => {}
            (Sache::Verlaufen, Stand::Kommt) => {
                // First she sits there for a while, then it is noticed.
                if self.wer(v.zweiter.unwrap_or(0)).is_some_and(|k| k.haltung == Haltung::Weinen && k.seit > 14.) {
                    self.oeffentlich();
                } else if vorbei {
                    self.ende();
                }
            }
            (Sache::Hochzeit | Sache::Wette, Stand::Kommt) => {
                // Both have to stand there, else one talks to the air.
                let da: Vec<_> = [Some(v.mensch), v.zweiter]
                    .iter()
                    .flatten()
                    .filter_map(|&id| self.wer(id))
                    .filter(|m| m.pfad().is_empty() && abstand(m.ort, v.ort) < 1.7)
                    .map(|m| m.ort)
                    .collect();
                if da.len() == 2 && abstand(da[0], da[1]) < 1.7 {
                    self.oeffentlich();
                } else if vorbei {
                    self.ende();
                }
            }
            (_, Stand::Kommt) => self.oeffentlich(),
            (_, Stand::Offen) if vorbei => {
                // No answer is an answer too.
                match v.was {
                    Sache::Verlaufen => {
                        self.gewaehlt(v.was, crate::klein::STUMM);
                        self.kind_heim(false)
                    }
                    Sache::Schlafwandler => self.erwacht(),
                    // Silence is a no as well: then another lord may ask.
                    Sache::Herold => {
                        self.herold_antwort(1);
                        self.ende()
                    }
                    _ => self.stumm(&v),
                }
            }
            (Sache::Verlaufen, Stand::Laeuft) if vorbei => self.kind_heim(v.wahl == Some(0)),
            (Sache::Wette, Stand::Laeuft) if vorbei => self.wette_aus(),
            (Sache::Schlafwandler, Stand::Laeuft) if vorbei => self.erwacht(),
            // Saves from before the wedding moved to the square.
            (Sache::Hochzeit, Stand::Laeuft) => self.hochzeitsfest(&v),
            (Sache::Nachbar, Stand::Laeuft) => {
                if v.ware.is_none_or(|(_, n)| v.gebracht >= n) {
                    self.geliefert();
                } else if vorbei {
                    self.ende();
                }
            }
            (Sache::Tausch, Stand::Laeuft) => {
                if vorbei || v.ware.is_none_or(|(_, n)| v.gebracht >= n) {
                    self.getauscht();
                }
            }
            // Whoever was sent did not get there: it still has an end.
            (Sache::Nickerchen, Stand::Laeuft) if vorbei => {
                self.ausgang(v.was, v.name.clone(), 2, v.ort);
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts)]);
            }
            (_, Stand::Laeuft | Stand::Heim) if vorbei => self.ende(),
            _ => {}
        }
    }
    pub(crate) fn oeffentlich(&mut self) {
        let Some(v) = self.vorfall.as_mut() else { return };
        v.stand = Stand::Offen;
        let stunden = match v.was {
            Sache::Verlaufen => 4.,
            Sache::Nickerchen => 2.5,
            Sache::Schlafwandler | Sache::Nachtsuche => 2.5,
            s if s.nachts() => 3.,
            _ => 3.5,
        };
        v.bis = self.zeit + stunden / 24. * TAG as f64;
        let v = v.clone();
        self.verzeichne(&v);
        if v.was.von_allein() {
            let bis = self.zeit + BERATEN * self.uhrgang();
            self.vorfall.iter_mut().for_each(|v| v.bis = bis);
        }
        let (was, name, ort) = (v.was, self.namen(&v, None), v.ort);
        let ort = if was == Sache::Verlaufen { self.wer(self.vorfall.as_ref().unwrap().mensch).map_or(ort, |m| m.ort) } else { ort };
        self.melde(Was::Vorfall(was, name), ort);
    }
    /// They do what costs the lord nothing, and he only hears how it went.
    fn selbst(&mut self, v: &Vorfall) {
        let wege: Vec<u8> = match v.was {
            Sache::Klein(k) => {
                let frei = |a: &crate::klein::Antwort| a.taler == 0 && a.ware.is_none();
                let n = crate::klein::KLEIN[k as usize].antworten;
                let mut wege: Vec<u8> = (0..n.len() as u8).filter(|&k| frei(&n[k as usize])).collect();
                let i = self.zufall.unter(wege.len().max(1));
                wege.rotate_left(i);
                wege
            }
            // The sleeper may sleep on, and nobody trusts the one who asks for the store.
            Sache::Nickerchen | Sache::Fremder(Fremd::Gauner) => vec![1],
            _ => vec![0],
        };
        if wege.into_iter().any(|k| self.entscheide(k)) {
            return;
        }
        match v.was {
            Sache::Verlaufen => {
                self.gewaehlt(v.was, crate::klein::STUMM);
                self.kind_heim(false)
            }
            Sache::Schlafwandler => self.erwacht(),
            _ => self.stumm(v),
        }
    }
    /// The story is over; whoever stood around goes on with the day.
    pub(crate) fn ende(&mut self) {
        let Some(v) = self.vorfall.take() else { return };
        if v.was == Sache::Lagerfeuer {
            self.feuer = None;
        }
        for m in self.leute.iter_mut().filter(|m| m.id == v.mensch || Some(m.id) == v.zweiter) {
            m.schlaf = false;
            if m.pfad().is_empty() && m.plan().iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_))) {
                m.plan_abbrechen();
            }
        }
        self.launen();
    }
    pub(crate) fn ausgang(&mut self, was: Sache, name: String, wie: i32, ort: Ort) {
        self.ende();
        self.melde(Was::Ausgang(was, name, wie), ort);
    }
    // How a story begins
    /// What keeps the next story away. By night other rules hold: more of them, and even after a feast.
    fn vorfall_sperre(&self) -> Option<&'static str> {
        // By night there are scenes in between.
        let nacht = crate::schritte::zwischen(self.stunde(), (20.5, 5.5));
        self.sperre(if nacht {
            70.
        } else if self.lange_still() {
            0.
        } else {
            [40., 45., RUHE][(self.tag() > 3) as usize + (self.tag() > 7) as usize]
        })
    }
    fn sperre(&self, ruhe: f64) -> Option<&'static str> {
        if self.ohne_vorfaelle {
            return Some("ausgeschaltet");
        }
        if self.vorfall.is_some() {
            return Some("laufende Geschichte");
        }
        if self.vor_dem_ersten_haus() {
            return Some("erstes Haus");
        }
        if self.wird_gelehrt() && self.offene_fragen() > 0 {
            return Some("offene Frage");
        }
        let nacht = !(7.2..19.6).contains(&self.stunde());
        // Even the first day has its moment, once the hut is staked out and everybody waits for it.
        if self.zeit <= 0.8 * TAG as f64 && !(self.zeit > crate::welt::BEGINN + 90. && self.zu_still()) {
            return Some("erster Tag");
        }
        if self.her(self.letzter_anlass) <= ruhe {
            return Some("Ruhezeit");
        }
        if self.banden.iter().any(|b| b.lager.is_none() && !b.haust()) {
            return Some("Gefahr");
        }
        let tag = self.tag();
        let finster = |n: u8| match n.checked_sub(crate::klein::AB) {
            Some(k) => crate::klein::KLEIN.get(k as usize).is_some_and(|k| k.zeit.0 > 18. || k.zeit.0 < 7.),
            _ => (6..10).contains(&n) || n >= 30,
        };
        let heute = self.vorfaelle.iter().filter(|v| v.1 == tag && finster(v.0) == nacht).count();
        let hoechstens = match (nacht, tag < 8) {
            (true, true) => 6,
            (true, _) => 4,
            (_, true) => 2 + (tag < 4) as usize,
            _ => 1,
        };
        // However quiet it is: they have to get some work done as well, on the first day most of all.
        let genug = if nacht {
            9
        } else if tag == 0 {
            2
        } else {
            7
        };
        if heute >= hoechstens && !self.zu_still() && !(self.lange_still() && !nacht && heute < 3) || heute >= genug {
            return Some("Tagesgrenze");
        }
        None
    }
    /// While the village is young nobody is left waiting with idle hands.
    pub(crate) fn zu_still(&self) -> bool {
        self.tag() < 8 && self.her(self.letzter_anlass) > 48.
    }
    /// Later on one may look around in peace, but not half a day. Every day a little longer, for there is more to see to.
    pub(crate) fn lange_still(&self) -> bool {
        self.tag().checked_sub(8).is_some_and(|t| self.her(self.letzter_anlass) > 120. + 3. * t as f64)
    }
    /// So quiet that whoever is on the way is heard through the whole valley.
    pub(crate) fn totenstill(&self) -> bool {
        self.tag() < 8 && self.her(self.letzter_anlass) > 95.
    }
    fn geschichten(&self, wiederholen: bool) -> Vec<Sache> {
        // Nobody comes to children alone with a bet or a letter.
        if self.nur_kinder_da() {
            return vec![];
        }
        let tag = self.tag();
        let h = self.stunde();
        // When the valley has had nothing for minutes, last night but one will do again.
        let eng = tag < 8 && self.her(self.letzter_anlass) > 150.;
        // With enough on the table only what asks for nothing. Nobody interrupts a lord who is building.
        let voll = self.regie_ruht() || !self.frage_passt(true) || !self.herr_hat_ruhe() || self.schonfrist();
        let mut arten = vec![];
        let mut wenn = |ja: bool, s: Sache| {
            if voll && !s.von_allein() {
                return;
            }
            // Rather a quiet hour than the same thing again. The plan for tomorrow comes every other evening at most.
            let ruht = |n: u8| match s {
                Sache::Morgenplan => 2,
                // Another stranger may come the next day.
                _ if n != s.nummer() => 1,
                // Three nights in between, on whichever side of midnight.
                _ if s.nachts() => 3 - eng as u32 + (h < 12.) as u32,
                _ => 4,
            };
            let fremd = |n: u8| (10..28).contains(&n);
            let gleich = |n: u8| n == s.nummer() || fremd(n) && fremd(s.nummer());
            // Once the village has grown, the same thing only comes back after eight others had their turn, or twelve days.
            // Counted in what was told, not in what began and nobody noticed.
            let wieder = || {
                let Some(i) = self.chronik.iter().rposition(|a| a.nr == s.nummer()) else { return true };
                let mut andere: Vec<u8> = self.chronik[i + 1..].iter().map(|a| a.nr).collect();
                andere.sort_unstable();
                andere.dedup();
                tag < 8 || andere.len() >= 8 || self.chronik[i].tag + 12 <= tag
            };
            if ja && (wiederholen || !self.vorfaelle.iter().any(|v| gleich(v.0) && v.1 + ruht(v.0) > tag) && wieder() && !self.fassungen(s).is_empty()) {
                arten.push(s);
            }
        };
        let arbeit = self.arbeitszeit();
        wenn((if self.zu_still() { 10. } else { 13. }..16.5).contains(&h) && self.jahreszeit() != 3, Sache::Verlaufen);
        wenn(arbeit && (8. ..15.).contains(&h), Sache::Fund);
        wenn(arbeit && (7.5..12.5).contains(&h) && self.taler >= EINSATZ, Sache::Wette);
        wenn(arbeit && (9. ..14.).contains(&h) && self.rang >= Rang::Hofdorf, Sache::Nachbar);
        wenn((13.5..18.).contains(&h) && self.rang >= Rang::Hofdorf, Sache::Hochzeit);
        wenn(arbeit && (8.6..17.5).contains(&h) && self.jahreszeit() != 3, Sache::Nickerchen);
        wenn(!(3. ..22.6).contains(&h), Sache::Schlafwandler);
        wenn(!(2. ..21.8).contains(&h), Sache::Nachtsuche);
        self.nachtleben_arten(h).into_iter().for_each(|s| wenn(true, s));
        // One guest at a time.
        // On a morning without anything else some have walked through the night.
        let ab = if self.tag() < 8 { 3.6 } else { 13. };
        if (ab..17.5).contains(&h) && self.nachtgast.is_none() {
            wenn(true, Sache::Fremder(Fremd::Spielmann));
            wenn(self.leute.iter().any(|m| m.krank()), Sache::Fremder(Fremd::Bader));
            wenn(self.rang >= Rang::Hofdorf && self.dorf().all(|m| m.name != "Humpel"), Sache::Fremder(Fremd::Soldat));
            wenn(self.adern.iter().any(|a| a.wissen == crate::gebiet::Wissen::Vielleicht && a.menge > 0), Sache::Fremder(Fremd::Pilger));
            wenn(self.rang >= Rang::Hofdorf && self.verlockung() > 50., Sache::Fremder(Fremd::Gauner));
        }
        (0..crate::klein::KLEIN.len() as u8).filter(|&k| self.klein_moeglich(k)).for_each(|k| wenn(true, Sache::Klein(k)));
        arten
    }
    pub fn vorfall_wartet(&self) -> &'static str {
        if let Some(s) = self.vorfall_sperre() {
            return s;
        }
        if self.geschichten(true).is_empty() {
            return "Tageszeit oder Rang";
        }
        if self.geschichten(false).is_empty() {
            return "Wiederholungssperre";
        }
        "Besetzung oder nächster Versuch"
    }
    fn vielleicht(&mut self) {
        if self.zeit.round() as u64 % 10 != 0 {
            return;
        }
        let mut arten = self.geschichten(false);
        arten.retain(|s| self.passt_in_die_stunde(*s));
        let kommt = |s: &Sache| matches!(s, Sache::Fremder(_) | Sache::Nachbar);
        if self.vorfall_sperre().is_some() {
            // Two minutes it takes from the edge of the map to the gate. With nothing to tell in the
            // young village somebody sets out right away.
            if self.tag() > 7 || self.sperre(10.).is_some() || !arten.iter().all(kommt) {
                return;
            }
        }
        while !arten.is_empty() {
            // What follows from something comes first, then chance, half of it for the great old ones.
            let i = self.zufall.unter(arten.len());
            arten.rotate_left(i);
            let klein = self.zufall.zahl() < 0.5;
            let rang = |s: &Sache| match s {
                Sache::Klein(k) if crate::klein::KLEIN[*k as usize].nach.is_some() || Welt::winterfrage(*s).is_some() => 0,
                // Rather something new than the goat again.
                Sache::Klein(_) if self.akte(s.nummer()).is_some() => 3,
                Sache::Klein(_) => 1 + !klein as u32,
                _ => 1 + klein as u32,
            };
            // Who has waited too long already does not wait for somebody's walk as well.
            let k = (0..arten.len()).min_by_key(|&k| (self.zu_still() && (kommt(&arten[k]) || matches!(arten[k], Sache::Hochzeit | Sache::Verlaufen)), rang(&arten[k]))).unwrap();
            let was = arten.swap_remove(k);
            if self.beginne(was) {
                self.zufall_erzaehlt();
                return;
            }
        }
    }
    /// Lets a story begin at once if there is somebody for it.
    pub fn beginne(&mut self, was: Sache) -> bool {
        if self.vorfall.is_some() {
            return false;
        }
        // Asked for by name it may be told again.
        let frei = self.fassungen(was);
        let fassung = if frei.is_empty() { self.akte(was.nummer()).map_or(0, |a| (a.fassung + 1) % was.fassungen()) } else { frei[self.zufall.unter(frei.len())] };
        self.beginne_als(was, fassung)
    }
    /// The same in these words.
    pub fn beginne_als(&mut self, was: Sache, fassung: u8) -> bool {
        if self.vorfall.is_some() {
            return false;
        }
        let Some(mut v) = self.besetze(was) else { return false };
        v.fassung = fassung;
        v.mal = self.schon_mal(&v);
        if was == Sache::Raschelt {
            // Marten, hedgehog, wind.
            v.zahl = [0, 1, 2, 0, 1][fassung as usize % 5];
        }
        if was == Sache::Zecher && fassung == 3 {
            // This one has fallen in love with the well.
            v.ort = self.wohin(v.mensch, None, v.ort, crate::klein::Wo::Brunnen).map_or(v.ort, |x| x.0);
        }
        self.naechste += 1;
        v.id = self.naechste;
        self.vorfaelle.push((was.nummer(), self.tag()));
        if self.vorfaelle.len() > 40 {
            self.vorfaelle.remove(0);
        }
        self.requisiten_kommen(&v);
        self.vorfall = Some(v);
        true
    }
}
