//! Small stories for quiet minutes: somebody wants something, the player decides, the village bears it.
use crate::bauen::{Art::*, Weise};
use crate::kampf::Bande;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::requisit::{Akt, besetzung};
use crate::welt::{Haushalt, Was};
use crate::wunsch::Rang;
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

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
            Sache::Herold | Sache::Hahn | Sache::Klein(_) => 1,
        }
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
    pub(crate) fn danke(&mut self, haushalt: u32, wie: f32) {
        if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt) {
            h.dank = (h.dank + wie).clamp(-1., 1.);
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
        self.verwerfen(&mut m);
        (m.eimer, m.guss, m.schlaf) = (false, false, false);
        m.plan = plan.into();
        self.merke(&m.plan, 1);
        self.leute[i] = m;
        true
    }
    /// Asks something of their own, stands at the gate for it and will not come along.
    pub(crate) fn am_tor(&self, m: &Mensch) -> bool {
        self.bitten.iter().any(|b| b.stand == crate::wunsch::Stand::Offen && b.mensch == m.id) || self.meister_wartet().any(|x| x.mensch == m.id)
    }
    pub(crate) fn rufbar(m: &Mensch) -> bool {
        m.tot.is_none() && !m.fort && m.traegt.is_none() && m.festlast.is_none() && !m.eimer && m.gegner.is_none() && m.hand.is_none() && m.fuhre == Fuhre::Hand && !Welt::oben(m)
    }
    /// On an errand for a story, a feud, a cradle or at the poles of a stretcher, and not free for the next one before that is done.
    /// Without this the dead and a captured banner once called the same woman back and forth all day.
    /// Who is on the way to a bucket counts too: the sleeper was never wetted because somebody's hat lay about.
    pub(crate) fn beauftragt(m: &Mensch) -> bool {
        m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Tat(_) | Wirkung::Fehde(_) | Wirkung::Wiege(_) | Wirkung::Bahre(_) | Wirkung::Eimer(true))))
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
    pub(crate) fn vor_der_burg(&self, x: f32) -> (Ort, Ort) {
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
        let da = |id: u32| self.wer(id).is_some_and(|m| m.tot.is_none() && !m.fort && !m.krank);
        let gefahr = self.banden.iter().any(|b| !b.dieb && b.lager.is_none());
        if !da(v.mensch) || v.zweiter.is_some_and(|z| !da(z)) || gefahr {
            self.ende();
            return;
        }
        if v.stand == Stand::Offen && self.liest.is_some_and(|m| m == v.mensch || v.zweiter == Some(m)) {
            // Whoever is being listened to waits.
            if let Some(v) = &mut self.vorfall {
                v.bis += 1.;
            }
            return;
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
            (Sache::Fremder(_) | Sache::Nachbar | Sache::Herold, Stand::Kommt) => {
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
                if [Some(v.mensch), v.zweiter].iter().flatten().all(|&id| self.wer(id).is_some_and(|m| m.pfad.is_empty() && abstand(m.ort, v.ort) < 1.7)) {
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
        let (was, name, ort) = (v.was, self.namen(&v, None), v.ort);
        let ort = if was == Sache::Verlaufen { self.wer(self.vorfall.as_ref().unwrap().mensch).map_or(ort, |m| m.ort) } else { ort };
        self.melde(Was::Vorfall(was, name), ort);
    }
    /// The story is over; whoever stood around goes on with the day.
    pub(crate) fn ende(&mut self) {
        let Some(v) = self.vorfall.take() else { return };
        if v.was == Sache::Lagerfeuer {
            self.feuer = None;
        }
        for m in self.leute.iter_mut().filter(|m| m.id == v.mensch || Some(m.id) == v.zweiter) {
            m.schlaf = false;
            if m.pfad.is_empty() && m.plan.iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_))) {
                m.plan.clear();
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
        let nacht = !(7.2..19.6).contains(&self.stunde());
        // Even the first day has its moment, once the hut is staked out and everybody waits for it.
        if self.zeit <= 0.8 * TAG as f64 && !(self.zeit > crate::welt::BEGINN + 90. && self.zu_still()) {
            return Some("erster Tag");
        }
        if self.zeit - self.letzter_anlass <= ruhe {
            return Some("Ruhezeit");
        }
        if self.banden.iter().any(|b| b.lager.is_none()) {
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
        self.tag() < 8 && self.zeit - self.letzter_anlass > 48.
    }
    /// Later on one may look around in peace, but not half a day. Every day a little longer, for there is more to see to.
    pub(crate) fn lange_still(&self) -> bool {
        self.tag().checked_sub(8).is_some_and(|t| self.zeit - self.letzter_anlass > 120. + 3. * t as f64)
    }
    /// So quiet that whoever is on the way is heard through the whole valley.
    pub(crate) fn totenstill(&self) -> bool {
        self.tag() < 8 && self.zeit - self.letzter_anlass > 95.
    }
    fn geschichten(&self, wiederholen: bool) -> Vec<Sache> {
        // Nobody comes to children alone with a bet or a letter.
        if self.nur_kinder_da() {
            return vec![];
        }
        let tag = self.tag();
        let h = self.stunde();
        // When the valley has had nothing for minutes, last night but one will do again.
        let eng = tag < 8 && self.zeit - self.letzter_anlass > 150.;
        let mut arten = vec![];
        let mut wenn = |ja: bool, s: Sache| {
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
            wenn(self.leute.iter().any(|m| m.krank), Sache::Fremder(Fremd::Bader));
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
    fn besetze(&mut self, was: Sache) -> Option<Vorfall> {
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
                let kinder: Vec<_> = self.dorf().filter(|m| m.wer == Wer::Kind && Self::rufbar(m) && m.drin.is_none() && !m.krank).collect();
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
                    .filter(|m| frei(m) && m.drin.is_none() && m.pfad.is_empty())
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
                    .filter(|m| frei(m) && m.drin.is_none() && m.arbeit.is_some() && m.pfad.is_empty())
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
                    .filter(|m| m.tauglich() && Self::rufbar(m) && !self.ist_wache(m) && self.haushalt(m.haushalt).is_some_and(|h| h.trauer <= 0. && !h.koffer && h.hunger <= 0.))
                    .filter(|m| self.dorf().filter(|x| x.haushalt == m.haushalt && x.tauglich()).count() >= 3)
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
                let ware = [Brennholz, Bretter, Fisch, Brot, Kohl, Korn].into_iter().max_by_key(|&w| self.bestand(w) as i32 - self.ziel(w) as i32 / 2)?;
                if self.bestand(ware) < 16 {
                    return None;
                }
                let mut v = self.fremder(was, "Bote von nebenan", 200)?;
                v.ware = Some((ware, 6));
                Some(v)
            }
            Sache::Herold => {
                let a = self.herren.angebot.clone()?;
                let mut v = self.fremder(was, a.herr.name(), 200)?;
                if let crate::herren::Ziel::Waren(w, n) = a.ziel {
                    v.ware = Some((w, n));
                }
                Some(v)
            }
            Sache::Fremder(f) => self.fremder(was, FREMDE[f as usize], 40 + f as u8 * 7),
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
    fn fremder(&mut self, was: Sache, name: &str, gesicht: u8) -> Option<Vorfall> {
        let (platz, _) = self.vor_der_burg(0.8);
        let start = self.eingang();
        self.karte.suche(start, platz)?;
        let mensch = self.mensch(name, Wer::Mann, 0, Rolle::Fremder, start, gesicht);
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
    // What the player answers

    /// Whether an answer is possible right now.
    pub fn wahl_moeglich(&self, k: u8) -> bool {
        let Some(v) = &self.vorfall else { return false };
        match (v.was, k) {
            // The child itself can be sent home as soon as it is found.
            (Sache::Verlaufen, 2) => v.stand != Stand::Heim,
            _ if v.stand != Stand::Offen => false,
            (Sache::Klein(_), k) => {
                self.klein_antwort(v, k).is_some_and(|a| self.taler >= a.taler && a.ware.is_none_or(|(w, n)| self.bestand(w) >= n as u32))
                    && Welt::winterfrage(v.was).is_none_or(|f| self.frage_geht(f, k))
            }
            (Sache::Verlaufen | Sache::Schlafwandler | Sache::Nachtsuche, 0) | (Sache::Zecher, 0 | 2) => !self.helfer(v.ort, &[v.mensch, v.zweiter.unwrap_or(0)]).is_empty(),
            (Sache::Fremder(_), 0) => Ware::ESSEN.iter().any(|&w| self.bestand(w) > 0),
            (Sache::Wette, 0 | 1) => self.taler >= EINSATZ,
            (Sache::Nachbar | Sache::Hochzeit, 0) => v.ware.is_some_and(|(w, n)| self.bestand(w) >= n as u32),
            (Sache::Fund | Sache::Nickerchen | Sache::Wette | Sache::Morgenplan | Sache::Nachtwache | Sache::Fruehauf | Sache::Herold, 2) => true,
            (Sache::Hahn, 2) => self.taler >= EINSATZ,
            (Sache::Einkauf, k) => k == 2 || (k as usize) < self.zettel().len(),
            (_, 0 | 1) => true,
            _ => false,
        }
    }
    pub(crate) fn entscheide(&mut self, k: u8) -> bool {
        if !self.wahl_moeglich(k) {
            return false;
        }
        let v = self.vorfall.clone().unwrap();
        self.anlass();
        self.gewaehlt(v.was, k);
        let laeuft = |w: &mut Welt, stunden: f32| {
            let bis = w.zeit + (stunden / 24. * TAG) as f64;
            if let Some(v) = &mut w.vorfall {
                (v.stand, v.wahl, v.bis) = (Stand::Laeuft, Some(k), bis);
            }
        };
        match (v.was, k) {
            (Sache::Verlaufen, 0) => {
                laeuft(self, 5.);
                let kind = v.zweiter.unwrap_or(0);
                let tuer = self.vor_der_tuer(self.wer(v.mensch).map_or(0, |m| m.haushalt));
                for (i, id) in self.helfer(v.ort, &[v.mensch]).into_iter().take(5).enumerate() {
                    let mut plan = vec![];
                    for r in [26., 13.] {
                        let w = self.zufall.zwischen(0., 6.28);
                        let o = [v.ort[0] + r * w.sin(), v.ort[1] + r * w.cos()];
                        if let Some(o) = self.karte.nah(o).map(crate::Land::ort) {
                            plan.extend([Tun::Geh(o), Tun::Tu(Haltung::Suchen, 4.5, Wirkung::Nichts)]);
                        }
                    }
                    if i == 0 {
                        // The first one finds the child and leads it home by the hand.
                        plan.extend([Tun::Geh([v.ort[0] + 1.1, v.ort[1] + 0.3]), Tun::Schau(v.ort), Tun::Tu(Haltung::Stehen, 0.8, Wirkung::AnHand(kind))]);
                        plan.extend([Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Tat(v.id))]);
                    }
                    self.rufe(id, plan);
                }
            }
            (Sache::Verlaufen, 1) => {
                laeuft(self, 3.);
                self.danke_mensch(v.mensch, -0.4);
            }
            (Sache::Verlaufen, _) => self.kind_heim(true),
            (Sache::Fremder(f), 0) => {
                if let Some((i, w)) = Ware::ESSEN.iter().find_map(|&w| self.bauten.iter().position(|b| b.fertig() && b.art.lager() && self.uebrig(b, w) > 0).map(|i| (i, w))) {
                    self.bauten[i].lager[w] -= 1;
                    self.verbrauche(w, 1);
                }
                self.aufnehmen(&v, f);
            }
            (Sache::Klein(_), _) => self.klein_entscheide(&v, k),
            (Sache::Fremder(f), _) => {
                self.ausgang(v.was, v.name, if f == Fremd::Gauner { 2 } else { 0 }, v.ort);
                let spielt = if f == Fremd::Spielmann {
                    vec![Tun::Tu(Haltung::Musizieren, 4., Wirkung::Alle(Haltung::Winken, 2.45)), Tun::Tu(Haltung::Musizieren, 4., Wirkung::Nichts)]
                } else {
                    vec![]
                };
                self.rufe(v.mensch, [spielt, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts), Tun::Tu(Haltung::Winken, 2.45, Wirkung::Nichts)]].concat());
            }
            (Sache::Fund, _) => {
                let (taler, dank) = [(v.zahl as i32, -0.5), (v.zahl as i32 / 2, 0.4), (0, 1.)][k as usize];
                self.bucht(crate::kasse::Posten::Dank, taler);
                self.danke_mensch(v.mensch, dank);
                self.ausgang(v.was, v.name, taler, v.ort);
                // The pot comes out of the ground, whoever gets it.
                let danach = if k == 0 { Haltung::Verbeugen } else { Haltung::Jubeln };
                let mut plan = vec![Tun::Tu(Haltung::Heben, 1.2, Wirkung::Requisit(v.id, 1, Akt::Nimm)), Tun::Tu(danach, 2.4, Wirkung::Nichts)];
                if k == 0 {
                    let burg = &self.bauten[0];
                    plan.extend([
                        Tun::Geh(burg.tuer()),
                        Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(burg.id)),
                        Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Requisit(v.id, 1, Akt::Fort)),
                    ]);
                }
                self.rufe(v.mensch, plan);
            }
            (Sache::Wette, 2) => {
                self.ausgang(v.was, v.name, -1, v.ort);
                for id in [Some(v.mensch), v.zweiter].into_iter().flatten() {
                    self.rufe(id, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
                }
            }
            (Sache::Wette, _) => {
                self.bucht(crate::kasse::Posten::Dank, -EINSATZ);
                laeuft(self, (18.2 - self.stunde()).clamp(1., 2.6));
            }
            (Sache::Nachbar, 0) => laeuft(self, 8.),
            (Sache::Hochzeit, 0) => {
                self.hochzeitsfest(&v);
                self.in_die_arme(v.zweiter.unwrap_or(0), v.mensch);
            }
            (Sache::Herold, _) => {
                let wie = self.herold_antwort(k);
                self.ausgang(v.was, v.name, wie, v.ort);
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
            }
            (Sache::Nachbar, _) => {
                self.ausgang(v.was, v.name, 0, v.ort);
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
            }
            (Sache::Hochzeit, _) => {
                self.trauung(v.mensch, v.zweiter.unwrap_or(0));
                self.ausgang(v.was, v.name, 0, v.ort);
                self.in_die_arme(v.zweiter.unwrap_or(0), v.mensch);
            }
            (Sache::Nickerchen, 1) => {
                laeuft(self, 2.);
                self.danke_mensch(v.mensch, 0.4);
            }
            (Sache::Nickerchen, _) => {
                laeuft(self, 2.);
                // Somebody goes there: with a loud voice, or with a bucket.
                use crate::klein::{S, Wo};
                let steps: &[S] = if k == 0 {
                    &[S::Geh(Wo::Ihm), S::Tu(Haltung::Rufen, 1.6), S::Aus, S::Tu(Haltung::Zeigen, 3.26)]
                } else {
                    &[S::Eimer, S::Geh(Wo::Ihm), S::Guss, S::Aus, S::Tu(Haltung::Lachen, 1.84)]
                };
                let wer = self.helfer(v.ort, &[v.mensch]);
                let geht = wer.into_iter().take(8).find(|&id| {
                    let (plan, _) = self.schritte(id, Some(v.mensch), v.ort, steps, v.id);
                    self.rufe(id, plan)
                });
                if let Some(m) = self.leute.iter_mut().find(|m| Some(m.id) == geht) {
                    m.guss = k == 2;
                }
            }
            (Sache::Schlafwandler | Sache::Nachtsuche, 0) => {
                laeuft(self, 3.);
                let Some(ort) = self.wer(v.mensch).map(|m| m.ort) else { return true };
                if v.was == Sache::Schlafwandler {
                    // There stands a sleeper, waiting to be fetched.
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Stehen, 200., Wirkung::Nichts)]);
                    if let Some(m) = self.leute.iter_mut().find(|m| m.id == v.mensch) {
                        m.schlaf = true;
                    }
                }
                let familie = self.wer(v.mensch).map(|m| m.haushalt);
                let helfer = self.helfer(ort, &[v.mensch]);
                let wer = helfer.iter().copied().find(|&id| self.wer(id).map(|m| m.haushalt) == familie).or(helfer.first().copied());
                let neben = self.daneben_stehen(ort);
                let mut plan = vec![];
                if v.was == Sache::Nachtsuche {
                    // One holds the light, the other looks where it does not shine.
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Suchen, 200., Wirkung::Nichts)]);
                    let dort = [ort[0] + (neben[0] - ort[0]) * 2.6, ort[1] + (neben[1] - ort[1]) * 2.6];
                    let dort = if self.karte.frei(dort) { dort } else { neben };
                    let findet = if besetzung(v.was, v.fassung).is_empty() { Wirkung::Nichts } else { Wirkung::Requisit(v.id, 0, Akt::Kommt) };
                    plan.extend([
                        Tun::Geh(dort),
                        Tun::Tu(Haltung::Suchen, 9., findet),
                        Tun::Tu(Haltung::Staunen, if findet == Wirkung::Nichts { 2.5 } else { 7. }, Wirkung::Nichts),
                    ]);
                }
                plan.extend([Tun::Geh(neben), Tun::Schau(ort), Tun::Tu(Haltung::Winken, 1.6, Wirkung::Tat(v.id))]);
                if let Some(id) = wer {
                    self.rufe(id, plan);
                }
            }
            (Sache::Schlafwandler, _) => laeuft(self, 2.),
            (Sache::Nachtsuche, _) => {
                self.danke_mensch(v.mensch, -0.25);
                self.ausgang(v.was, v.name, 0, v.ort);
                self.zu_bett(v.mensch, Haltung::Strecken);
            }
            _ => self.nachtleben_entscheide(&v, k, laeuft),
        }
        true
    }
    /// A sigh, and home.
    pub(crate) fn zu_bett(&mut self, id: u32, erst: Haltung) {
        if let Some(t) = self.wer(id).map(|m| self.vor_der_tuer(m.haushalt)) {
            self.rufe(id, vec![Tun::Tu(erst, 3.7, Wirkung::Nichts), Tun::Geh(t)]);
        }
    }
    /// The nearest spot with room around it, away from walls and eaves.
    pub(crate) fn im_freien(&self, um: Ort, luft: f32) -> Ort {
        let ort = |k: i32| [um[0] + (k as f32).sqrt() * 0.9 * (k as f32 * 2.4).sin(), um[1] + (k as f32).sqrt() * 0.9 * (k as f32 * 2.4).cos()];
        (0..160).map(ort).find(|&p| self.karte.gut(p) && self.bauten.iter().all(|b| !b.drin(p, luft)) && self.land.baeume.iter().all(|b| abstand(b.ort, p) > 2.3)).unwrap_or(um)
    }
    /// The free spot to talk to somebody at this place, on the side one comes from.
    pub(crate) fn gegenueber(&self, ort: Ort, von: Ort) -> Ort {
        let w = (von[0] - ort[0]).atan2(von[1] - ort[1]);
        [0., 0.6, -0.6, 1.2, -1.2, 2., -2., 3.1]
            .map(|d: f32| [ort[0] + 1.15 * (w + d).sin(), ort[1] + 1.15 * (w + d).cos()])
            .into_iter()
            .find(|&p| self.karte.frei(p))
            .unwrap_or([ort[0] + 1.15 * w.sin(), ort[1] + 1.15 * w.cos()])
    }
    pub(crate) fn daneben_stehen(&self, ort: Ort) -> Ort {
        (0..8)
            .map(|k| [ort[0] + 1.2 * (k as f32 * 0.785).sin(), ort[1] + 1.2 * (k as f32 * 0.785).cos()])
            .find(|&p| self.karte.gut(p) && self.leute.iter().all(|m| m.drin.is_some() || abstand(m.ort, p) > 0.6))
            .unwrap_or([ort[0] + 1., ort[1]])
    }
    /// A helper has reached the one it is about.
    pub(crate) fn tat(&mut self, id: u32, m: Option<&Mensch>) {
        let Some(v) = self.vorfall.clone().filter(|v| v.id == id) else { return };
        match v.was {
            Sache::Verlaufen => self.kind_heim(true),
            Sache::Nickerchen => {
                let nass = v.wahl == Some(2);
                self.danke_mensch(v.mensch, if nass { -0.45 } else { -0.2 });
                // The whole village laughs, all but one.
                for h in self.haushalte.iter().map(|h| h.id).filter(|_| nass).collect::<Vec<_>>() {
                    self.danke(h, 0.2);
                }
                self.ausgang(v.was, v.name, if nass { 0 } else { 1 }, v.ort);
                // The water itself has already brought the sleeper to their feet.
                if !nass {
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts), Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts)]);
                }
            }
            Sache::Schlafwandler | Sache::Nachtsuche => {
                self.danke_mensch(v.mensch, 0.5);
                let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
                let wie = 1;
                self.ausgang(v.was, v.name, wie, ort);
                let erst = if v.was == Sache::Schlafwandler {
                    Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts)
                } else {
                    Tun::Tu(Haltung::Jubeln, 3., Wirkung::Requisit(v.id, 0, Akt::Folgt))
                };
                self.rufe(v.mensch, vec![erst]);
            }
            _ => self.nachtleben_tat(&v, m),
        }
    }
    fn kind_heim(&mut self, gut: bool) {
        // The second helper comes too late: found is found.
        let Some(v) = self.vorfall.clone().filter(|v| v.stand != Stand::Heim) else { return };
        let (mutter, kind) = (v.mensch, v.zweiter.unwrap_or(0));
        let haus = self.wer(mutter).map_or(0, |m| m.haushalt);
        self.danke(haus, if gut { 1. } else { -0.2 });
        let ort = self.wer(kind).map_or(v.ort, |k| k.ort);
        self.melde(Was::Ausgang(v.was, v.name, gut as i32), ort);
        let bis = self.zeit + 0.12 * TAG as f64;
        if let Some(v) = &mut self.vorfall {
            (v.stand, v.bis) = (Stand::Heim, bis);
        }
        // The hand of the helper lets go first.
        for m in self.leute.iter_mut().filter(|m| m.id == kind || m.hand == Some(kind)) {
            (m.hand, m.gefasst) = (None, false);
        }
        self.rufe(mutter, vec![]);
        self.rufe(kind, vec![]);
    }
    /// Both arms around the other, in the same moment.
    pub(crate) fn umarme(&mut self, m: &mut Mensch, id: u32) {
        let Some(i) = self.leute.iter().position(|x| x.id == id && Self::rufbar(x) && x.drin.is_none() && abstand(x.ort, m.ort) < 2.) else { return };
        let z = self.leute[i].ort;
        let d = abstand(z, m.ort).max(0.01);
        let (rx, rz) = ((z[0] - m.ort[0]) / d, (z[1] - m.ort[1]) / d);
        // Next in the plan, before the way home.
        let gleich = 1.min(m.plan.len());
        if d > NAH + 0.15 {
            // Somebody in passing has pushed the two apart: one more step, as long as the other stands and waits.
            if !matches!(self.leute[i].haltung, Haltung::Gehen | Haltung::Rennen) {
                m.plan.insert(gleich, Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(id)));
                m.plan.insert(gleich, Tun::Geh([z[0] - rx * NAH, z[1] - rz * NAH]));
            }
            return;
        }
        m.ort = [z[0] - rx * NAH, z[1] - rz * NAH];
        m.blick = rx.atan2(rz);
        m.plan.insert(gleich, Tun::Tu(Haltung::Umarmen, 3., Wirkung::Nichts));
        let mut x = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut x);
        x.blick = (-rx).atan2(-rz);
        x.plan.push_back(Tun::Tu(Haltung::Umarmen, 3., Wirkung::Nichts));
        self.leute[i] = x;
        self.vorfall = self.vorfall.take().filter(|v| v.was != Sache::Verlaufen);
    }
    fn erwacht(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
        self.danke_mensch(v.mensch, -0.15);
        // Now and then somebody lost a coin where nobody walks by day.
        let taler = if self.zufall.zahl() < 0.4 { 2 } else { 0 };
        self.bucht(crate::kasse::Posten::Dank, taler);
        self.ausgang(v.was, v.name, -taler, ort);
        self.rufe(v.mensch, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts)]);
    }
    /// A tree, a stone, a fish: it counts for the bet.
    pub(crate) fn vorfall_zaehlt(&mut self, id: u32) {
        if let Some(v) = self.vorfall.as_mut().filter(|v| v.was == Sache::Wette && v.stand == Stand::Laeuft) {
            if v.mensch == id {
                v.punkte[0] += 1;
            } else if v.zweiter == Some(id) {
                v.punkte[1] += 1;
            }
        }
    }
    fn wette_aus(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let sieger = match v.punkte[0].cmp(&v.punkte[1]) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            _ => None,
        };
        let id = if sieger == Some(1) { v.zweiter.unwrap_or(v.mensch) } else { v.mensch };
        let (name, ort) = self.wer(id).map_or((v.name.clone(), v.ort), |m| (m.name.clone(), m.ort));
        let gewinn = match sieger {
            None => EINSATZ,
            Some(s) if v.wahl == Some(s) => EINSATZ * 2,
            _ => 0,
        };
        self.bucht(crate::kasse::Posten::Dank, gewinn);
        // The one the lord believed in does not forget it.
        if sieger.is_some_and(|s| v.wahl == Some(s)) {
            self.danke_mensch(id, 0.4);
        }
        self.ausgang(v.was, if sieger.is_some() { name } else { String::new() }, gewinn, ort);
        self.rufe(id, vec![Tun::Tu(Haltung::Jubeln, 5., Wirkung::Nichts)]);
    }
    pub(crate) fn trauung(&mut self, a: u32, z: u32) {
        let Some(alt) = self.wer(a).and_then(|m| self.haushalt(m.haushalt)).cloned() else { return };
        self.naechste += 1;
        let id = self.naechste;
        // Two begin with nothing but a wish for a house.
        let neu = Haushalt { id, haus: None, seit: self.tag(), zank: 0., versprechen: 0., abgewiesen: 0., koffer: false, trauer: 0., dank: 0.6, tuch: 0., bier: 0., ..alt };
        self.haushalte.push(neu);
        for m in self.leute.iter_mut().filter(|m| m.id == a || m.id == z) {
            m.haushalt = id;
        }
    }
    /// One steps up to the other, and both arms go round.
    pub(crate) fn in_die_arme(&mut self, wer: u32, wen: u32) {
        let (Some(a), Some(b)) = (self.wer(wer).map(|m| m.ort), self.wer(wen).map(|m| m.ort)) else { return };
        let d = abstand(a, b).max(0.01);
        if d < 4. && self.rufe(wen, vec![Tun::Schau(a), Tun::Tu(Haltung::Winken, 5., Wirkung::Nichts)]) {
            let z = [b[0] + (a[0] - b[0]) / d * NAH, b[1] + (a[1] - b[1]) / d * NAH];
            self.rufe(wer, vec![Tun::Schau(b), Tun::Tu(Haltung::Lachen, 0.8, Wirkung::Nichts), Tun::Geh(z), Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(wen))]);
        }
    }
    fn geliefert(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let (w, n) = v.ware.unwrap_or((Brennholz, 0));
        // He pays back more than it was worth, but not at once.
        let taler = gegenwert(w, n);
        self.gegengabe = Some((self.tag() + 3, taler));
        self.ausgang(v.was, v.name, 1, v.ort);
    }
    /// The whole village shall see it: this evening on the square, or the next.
    fn hochzeitsfest(&mut self, v: &Vorfall) {
        let paar = v.zweiter.map(|z| (v.mensch, z));
        let heute = self.feier_fuer(crate::fest::Anlass::Hochzeit, paar, v.ware);
        let ort = self.festplatz();
        self.ausgang(v.was, v.name.clone(), if heute { 2 } else { 3 }, ort);
    }
    /// Free hands carry what the story asks for.
    pub(crate) fn vorfall_traegt(&mut self, p: &mut VecDeque<Tun>) -> bool {
        let Some(v) = self.vorfall.as_ref().filter(|v| v.stand == Stand::Laeuft) else { return false };
        let Some((w, n)) = v.ware else { return false };
        let (id, ort) = (v.id, v.ort);
        let gehen: u16 = self.leute.iter().flat_map(|m| &m.plan).map(|t| if let Tun::Tu(_, _, Wirkung::Uebergabe(i, k)) = t { if *i == id { *k } else { 0 } } else { 0 }).sum();
        let fehlt = n.saturating_sub(v.gebracht + gehen);
        if fehlt == 0 {
            return false;
        }
        let Some((s, von, da)) = self.quelle(ort, w, 1, None) else { return false };
        let k = da.min(w.last()).min(fehlt);
        self.hole(p, s, von, w, k);
        let w = self.zufall.zwischen(0., 6.28);
        p.push_back(Tun::Geh([ort[0] + 1.3 * w.sin(), ort[1] + 1.3 * w.cos()]));
        p.push_back(Tun::Schau(ort));
        p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(id, k)));
        true
    }
    pub(crate) fn uebergabe(&mut self, m: &mut Mensch, id: u32) {
        let Some((w, n)) = m.traegt else { return };
        if let Some(a) = self.herren.auftrag.as_mut().filter(|a| a.id == id && matches!(a.ziel, crate::herren::Ziel::Waren(x, _) if x == w)) {
            a.gebracht += n;
            m.traegt = None;
            return self.verbrauche(w, n);
        }
        if let Some(f) = self.feier.as_mut().filter(|f| f.id == id && f.ware.is_some_and(|x| x.0 == w)) {
            f.gebracht += n;
            m.traegt = None;
            return self.verbrauche(w, n);
        }
        if let Some(v) = self.vorfall.as_mut().filter(|v| v.id == id && v.ware.is_some_and(|x| x.0 == w)) {
            v.gebracht += n;
            m.traegt = None;
            self.verbrauche(w, n);
        }
    }
    // What those in the story do

    /// True if the story decides what this one does next.
    pub(crate) fn vorfall_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        m.schlaf = false;
        if self.meister_plan(m, p) {
            return true;
        }
        let Some(v) = self.vorfall.as_ref().filter(|v| v.mensch == m.id || v.zweiter == Some(m.id)).cloned() else { return false };
        let erster = v.mensch == m.id;
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        match (v.was, v.stand) {
            (Sache::Verlaufen, Stand::Heim) => {
                let tuer = self.vor_der_tuer(m.haushalt);
                let Some(x) = self.wer(if erster { v.zweiter.unwrap_or(0) } else { v.mensch }) else { return false };
                let (d, wartet) = (abstand(m.ort, x.ort), x.drin.is_none() && x.pfad.is_empty() && abstand(x.ort, tuer) < 1.7);
                let z = x.ort;
                if erster {
                    // Arms wide, eyes on the child, and no step more.
                    if abstand(m.ort, tuer) > 1.4 {
                        p.push_back(Tun::Geh(tuer));
                    }
                    p.extend([Tun::Schau(z), tu(Haltung::Winken, if d < 3. { 0.6 } else { 1.5 })]);
                } else if wartet && d < NAH + 0.05 {
                    p.extend([Tun::Schau(z), Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(v.mensch))]);
                } else if wartet {
                    let u = [(m.ort[0] - z[0]) / d.max(0.01), (m.ort[1] - z[1]) / d.max(0.01)];
                    let z = [z[0] + u[0] * NAH, z[1] + u[1] * NAH];
                    p.push_back(if d > 1.6 { Tun::Renn(z) } else { Tun::Geh(z) });
                    p.push_back(Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(v.mensch)));
                } else if abstand(m.ort, tuer) > 2.6 {
                    p.push_back(Tun::Renn([tuer[0] + (m.ort[0] - tuer[0]).signum() * 1.5, tuer[1]]));
                } else {
                    p.extend([Tun::Schau(z), tu(Haltung::Winken, 1.)]);
                }
            }
            (Sache::Verlaufen, _) if !erster => {
                if abstand(m.ort, v.ort) > 1. {
                    p.push_back(Tun::Geh(v.ort));
                }
                p.push_back(tu(Haltung::Weinen, 24.));
            }
            (Sache::Verlaufen, Stand::Offen | Stand::Laeuft) => {
                let tuer = self.vor_der_tuer(m.haushalt);
                if abstand(m.ort, tuer) > 5. {
                    p.push_back(Tun::Geh(tuer));
                } else {
                    let w = self.zufall.zwischen(0., 6.28);
                    p.push_back(Tun::Geh([tuer[0] + 2. * w.sin(), tuer[1] + 2. * w.cos()]));
                }
                p.push_back(tu(Haltung::Suchen, 8.));
            }
            (Sache::Fund, Stand::Kommt | Stand::Offen) => p.extend([tu(Haltung::Staunen, 2.5), tu(Haltung::Stehen, 4.)]),
            (Sache::Nickerchen, _) => {
                if abstand(m.ort, v.ort) > 0.9 {
                    p.push_back(Tun::Geh(v.ort));
                }
                p.push_back(tu(Haltung::Nickerchen, 30.));
            }
            (Sache::Wette, Stand::Kommt | Stand::Offen) => {
                let Some(z) = (if erster { v.zweiter } else { Some(v.mensch) }).and_then(|id| self.wer(id)).map(|x| x.ort) else { return false };
                // Two who boast stand face to face.
                let platz = if erster { v.ort } else { self.gegenueber(v.ort, m.ort) };
                if abstand(m.ort, platz) > 0.3 {
                    p.push_back(Tun::Geh(platz));
                }
                p.push_back(Tun::Schau(if erster { z } else { v.ort }));
                p.push_back(if abstand(z, v.ort) > 1.7 {
                    tu(Haltung::Winken, 2.)
                } else {
                    [tu(Haltung::Reden, 5.), tu(Haltung::Zeigen, 3.26), tu(Haltung::Lachen, 1.84)][self.zufall.unter(3)].clone()
                });
            }
            (Sache::Hochzeit, _) => {
                let (ort, hin) = self.vor_der_burg(if erster { -0.56 } else { 0.56 });
                // The spot may have been built up since: both meet where there is room now.
                if v.stand == Stand::Kommt {
                    let hier = self.vor_der_burg(-0.56).0;
                    self.vorfall.as_mut().unwrap().ort = hier;
                }
                if abstand(m.ort, ort) > 0.4 {
                    p.push_back(Tun::Geh(ort));
                }
                p.push_back(Tun::Schau(hin));
                // Eyes for the village, and more often for each other.
                let k = self.zufall.unter(5);
                match (self.wer(if erster { v.zweiter.unwrap_or(0) } else { v.mensch }), k) {
                    (Some(x), k) if k > 1 && x.pfad.is_empty() && abstand(x.ort, m.ort) < 1.6 => {
                        p.extend([Tun::Schau(x.ort), [tu(Haltung::Reden, 4.), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 3.)][k - 2].clone()])
                    }
                    (_, 0) => p.push_back(tu(Haltung::Winken, 2.45)),
                    _ => p.push_back(tu(Haltung::Stehen, 4.)),
                }
            }
            (Sache::Schlafwandler, _) => {
                m.schlaf = true;
                let w = self.zufall.zwischen(0., 6.28);
                let mitte = if abstand(m.ort, v.ort) > 6. { v.ort } else { [v.ort[0] + 5. * w.sin(), v.ort[1] + 5. * w.cos()] };
                p.push_back(Tun::Geh(self.karte.nah(mitte).map_or(mitte, crate::Land::ort)));
                p.push_back(tu(Haltung::Stehen, 3.));
            }
            (Sache::Nachtsuche, _) => {
                let w = self.zufall.zwischen(0., 6.28);
                let o = [v.ort[0] + 3. * w.sin(), v.ort[1] + 3. * w.cos()];
                p.push_back(Tun::Geh(self.karte.nah(o).map_or(o, crate::Land::ort)));
                p.push_back(tu([Haltung::Suchen, Haltung::Staunen][self.zufall.unter(2)], 4.5));
            }
            (Sache::Klein(_), _) => return self.klein_plan(&v, m, p),
            _ if v.was.nachtleben() => return self.nachtleben_plan(&v, m, p),
            _ => return false,
        }
        true
    }
    fn aufnehmen(&mut self, v: &Vorfall, f: Fremd) {
        let tag = self.tag();
        let mut wie = 1;
        match f {
            Fremd::Soldat => {
                // He moves in where there is most room at the table.
                let wo = self.haushalte.iter().filter(|h| !h.koffer).min_by_key(|h| (h.haus.is_none(), self.dorf().filter(|m| m.haushalt == h.id).count())).map(|h| h.id);
                if let (Some(h), Some(m)) = (wo, self.leute.iter_mut().find(|m| m.id == v.mensch)) {
                    (m.rolle, m.haushalt, m.name) = (Rolle::Dorf, h, "Humpel".into());
                    // Without the helmet he is one of the grey ones.
                    m.gesicht = 4;
                }
            }
            Fremd::Pilger => {
                if let Some(a) = self.adern.iter_mut().find(|a| a.wissen == crate::gebiet::Wissen::Vielleicht && a.menge > 0) {
                    a.wissen = crate::gebiet::Wissen::Wahrscheinlich;
                    wie = 2;
                }
            }
            _ => {}
        }
        if f != Fremd::Soldat {
            self.nachtgast = Some(Gastbett { mensch: v.mensch, wer: f, tag });
        }
        self.ausgang(v.was, v.name.clone(), wie, v.ort);
        self.rufe(v.mensch, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
    }
    /// Up the road, a bow, a bed perhaps, and on.
    pub(crate) fn fremder_plan(&mut self, m: &mut Mensch) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if let Some(v) = self.vorfall.as_ref().filter(|v| v.mensch == m.id) {
            let burg = self.bauten[0].tuer();
            if abstand(m.ort, v.ort) > 0.8 {
                p.extend([Tun::Geh(v.ort), Tun::Schau(burg), tu(Haltung::Verbeugen, 2.4)]);
            } else {
                p.push_back(tu([Haltung::Stehen, Haltung::Stehen, Haltung::Winken][self.zufall.unter(3)], 6.));
            }
            return p;
        }
        if let Some(p) = self.fehde_plan(m) {
            return p;
        }
        if self.herrengast_plan(m, &mut p) {
            return p;
        }
        if let Some(p) = self.viehhaendler_plan(m) {
            return p;
        }
        if let Some(p) = self.fuhrmann_plan(m) {
            return p;
        }
        if let Some(p) = self.baumeister_plan(m) {
            return p;
        }
        if let Some(p) = self.beistand_plan(m) {
            return p;
        }
        let fort = |w: &Welt| VecDeque::from([Tun::Geh(w.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        if let Some(p) = self.kirchengast_plan(m) {
            return p;
        }
        let Some(g) = self.nachtgast.filter(|g| g.mensch == m.id) else {
            return self.herbergsgast_plan(m).unwrap_or_else(|| fort(self));
        };
        let h = self.stunde();
        let abend = g.tag == self.tag() && h > 6.;
        if g.wer == Fremd::Bader && abend {
            // From door to door while somebody lies ill.
            if let Some(k) = self.leute.iter().find(|k| k.krank && k.tot.is_none()).map(|k| (k.id, k.haushalt)) {
                let haus = self.heim(k.1);
                let [tuer, mitte] = self.bau(haus).map_or([m.ort; 2], |b| b.klopfplatz());
                p.extend([
                    Tun::Geh(tuer),
                    Tun::Schau(mitte),
                    tu(Haltung::Klopfen, 2.5),
                    Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(haus)),
                    Tun::Tu(Haltung::Kneten, 14., Wirkung::Heile(k.0)),
                ]);
                return p;
            }
        }
        if abend && h < 22.4 {
            let platz = match g.wer {
                Fremd::Spielmann => self.festplatz(),
                _ => self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).map_or(crate::hof::PLATZ, |b| b.tuer()),
            };
            if g.wer == Fremd::Spielmann && h > 16. {
                if !self.fest_steht_an() && h < 19. {
                    self.feste_feiern(crate::fest::Anlass::Spielmann);
                }
                // Where the others dance, between flute and juggler.
                self.auftritt(m, 0., &mut p);
                p.push_back(tu(Haltung::Musizieren, 30.));
                return p;
            }
            let w = self.zufall.zwischen(0., 6.28);
            let o = [platz[0] + 3.4 * w.sin(), platz[1] + 3.4 * w.cos()];
            p.extend([Tun::Geh(self.karte.nah(o).map_or(o, crate::Land::ort)), tu([Haltung::Stehen, Haltung::Reden][self.zufall.unter(2)], 14.)]);
            return p;
        }
        if m.drin.is_none() && (h > 20. || h < 1.) {
            // The one with the long fingers leaves before the bill.
            if let Some(p) = self.nachtquartier(m, (g.wer == Fremd::Gauner).then_some(1.)) {
                return p;
            }
            let b = self.bauten.iter().find(|b| b.fertig() && matches!(b.art, Gaestekammer | Taverne)).unwrap_or(&self.bauten[0]);
            p.extend([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id))]);
            p.push_back(Tun::Bis(Haltung::Liegen, if g.wer == Fremd::Gauner { 1. } else { 6.4 }));
            return p;
        }
        self.nachtgast = None;
        if g.wer == Fremd::Gauner && h < 5. {
            // The bed is still warm, and so are his fingers.
            self.naechste += 1;
            let (id, start) = (self.naechste, self.eingang());
            self.banden.push(Bande { id, start, koepfe: 1, lager: None, flieht: false, dieb: true, gehoert: false, ..Bande::default() });
            m.rolle = Rolle::Raeuber(id);
            self.geschichte.letzter_dieb = self.tag();
            p.push_back(tu(Haltung::Stehen, 0.5));
            return p;
        }
        p.push_back(tu(Haltung::Winken, 2.));
        p.extend(fort(self));
        p
    }
    pub(crate) fn heile(&mut self, id: u32) {
        let Some(k) = self.leute.iter_mut().find(|m| m.id == id) else { return };
        k.krank = false;
        let (h, name, ort) = (k.haushalt, k.name.clone(), k.ort);
        self.danke(h, 0.6);
        self.melde(Was::Gesund(name), ort);
    }
}

#[test]
fn nichts_kommt_zweimal_in_kurzer_zeit() {
    let mut w = Welt::neu(1);
    w.zeit = 2. * TAG as f64 + 14. * TAG as f64 / 24.;
    // Something has just happened; only a village that waits too long gets more.
    w.letzter_anlass = w.zeit - 45.;
    let gast = Sache::Fremder(Fremd::Spielmann);
    assert!(w.geschichten(false).contains(&gast));
    w.vorfaelle.push((gast.nummer(), 2));
    assert!(!w.geschichten(false).iter().any(|a| matches!(a, Sache::Fremder(_))));
    assert_eq!(w.vorfall_sperre(), None);
    // What happened by night does not count by day.
    w.vorfaelle.push((Sache::Nachtsuche.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), None);
    // Three in a day while the village is young, later only one.
    w.vorfaelle.push((Sache::Fund.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), None);
    w.vorfaelle.push((Sache::Wette.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), Some("Tagesgrenze"));
    w.letzter_anlass = w.zeit - 100.;
    assert_eq!(w.vorfall_sperre(), None);
    // However quiet it is: the same guest not before the fourth day, and never in the same words within a year.
    w.zeit += 3. * TAG as f64;
    assert!(!w.geschichten(false).contains(&gast));
    w.zeit += TAG as f64;
    assert!(w.geschichten(false).contains(&gast));
    for fassung in 0..gast.fassungen() {
        w.chronik.push(crate::schritte::Akte { nr: gast.nummer(), fassung, wahl: 1, tag: 6, mensch: 0, zweiter: None, mal: 0 });
    }
    assert!(!w.geschichten(false).contains(&gast));
    // The cock is in the soup; he does not crow again in any year.
    assert_eq!(w.fassungen(Sache::Hahn).len(), 1);
    w.chronik.push(crate::schritte::Akte { nr: crate::klein::HAHN, fassung: 0, wahl: 0, tag: 6, mensch: 1, zweiter: Some(2), mal: 0 });
    w.zeit += 40. * TAG as f64;
    assert!(w.fassungen(Sache::Hahn).is_empty() && !w.fassungen(gast).is_empty());
    w.vorfaelle.push((gast.nummer(), w.tag()));
    w.letzter_anlass = w.zeit - RUHE - 1.;
    assert_eq!(w.vorfall_sperre(), Some("Tagesgrenze"));
}

/// Across a narrow lane stands the neighbour's back wall. Whoever came to sing at the door stood in his parlour.
#[test]
fn vor_der_tuer_steht_man_nicht_im_nachbarhaus() {
    let mut w = Welt::neu(1);
    let h = w.haushalte.iter().find(|h| h.haus.is_some_and(|b| w.bau(b).is_some_and(|b| b.art == crate::Art::Wohnhaus))).unwrap().id;
    let b = w.bau(w.heim(h)).unwrap().clone();
    let t = b.tuer();
    assert!(abstand(w.vor_der_tuer(h), t) > 1.3);
    let l = abstand(t, b.ort);
    w.stelle_hin(crate::Art::Wohnhaus, [0, 1].map(|k| t[k] + (t[k] - b.ort[k]) / l * 5.4), b.dreh);
    w.nach_dem_laden();
    let p = w.vor_der_tuer(h);
    assert!(w.karte.frei(p) && w.bauten.iter().all(|b| !b.drin(p, 0.)), "{p:?}");
}
#[test]
fn auch_spaeter_vergeht_kein_halber_tag_ohne_frage() {
    let mut w = Welt::neu(1);
    w.zeit = 10. * TAG as f64 + 13. * TAG as f64 / 24.;
    let still = |w: &mut Welt, s: f64| {
        w.letzter_anlass = w.zeit - s;
        w.vorfall_sperre()
    };
    w.vorfaelle.push((Sache::Fund.nummer(), 10));
    assert_eq!((still(&mut w, 110.), still(&mut w, 150.)), (Some("Ruhezeit"), None));
    w.vorfaelle.extend([(Sache::Wette.nummer(), 10), (Sache::Nickerchen.nummer(), 10)]);
    assert_eq!(still(&mut w, 600.), Some("Tagesgrenze"), "drei am Tag sind genug");
    // Before anybody has a second story to tell, somebody comes to the gate with what he would ask in the evening.
    let bitten = |w: &mut Welt, s: f64| {
        still(w, s);
        w.anliegen_bei_tag();
        w.bitten.len()
    };
    w.haushalte[0].hunger = 1.;
    assert_eq!((bitten(&mut w, 110.), bitten(&mut w, 150.)), (0, 1));
}
