//! What a kept word earns and a broken one costs, and what an answer to a story will bring: numbers one can see beforehand.
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::vorfall::{EINSATZ, Fremd, Sache, Vorfall};
use crate::welt::Was;
use crate::wunsch::{Anliegen, Bitte, Stand};
use crate::{Art::Wohnhaus, TAG, Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;

/// Loads of firewood that get a cold house through the night.
const HOLZ: u16 = 4;
/// How long somebody shouts at the castle because a word was broken.
const TROTZ: f64 = 0.22 * TAG as f64;
impl Anliegen {
    /// Thalers the family scrapes together when the word was kept.
    pub fn lohn(self) -> i32 {
        match self {
            Anliegen::Dach | Anliegen::Wache => 6,
            Anliegen::Fest | Anliegen::Tuch | Anliegen::Werkzeug => 4,
            Anliegen::Weg => 3,
            _ => 2,
        }
    }
}
/// One sign beside an answer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zug {
    Taler(i32),
    Ware(Ware, i32),
    /// Somebody likes us better for it, or worse.
    Herz(Wen, bool),
}
/// Whose heart it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wen {
    Mensch(u32),
    /// Whoever comes to help; nobody knows yet who that will be.
    Helfer,
    /// The three houses next to it.
    Nachbarn,
    /// Who sits around the fire.
    Gaeste,
    /// Who works in the same place.
    Kollegen,
    Dorf,
}
/// Less than this nobody notices.
const SPUERBAR: f32 = 0.05;
impl Welt {
    /// How much of what was asked for is there, and how much it has to be.
    pub fn bitte_menge(&self, b: &Bitte) -> (u16, u16) {
        let ganz = self.erfuellt(b);
        let daheim = |essen: bool| self.haushalt(b.haushalt).and_then(|h| self.bau(h.haus?)).map_or(0, |h| if essen { h.lager.essen() } else { h.lager[Brennholz] });
        let (da, soll) = match b.was {
            Anliegen::Holz => (daheim(false), HOLZ),
            Anliegen::Essen => (daheim(true), self.koepfe(b.haushalt)),
            _ => (0, 1),
        };
        (if ganz { soll } else { da.min(soll) }, soll)
    }
    /// Enough on the own shelf counts at once, not only the next evening.
    pub(crate) fn genug_daheim(&self, b: &Bitte) -> bool {
        let Some(h) = self.haushalt(b.haushalt).and_then(|h| self.bau(h.haus?)) else { return false };
        match b.was {
            Anliegen::Holz => h.lager[Brennholz] >= HOLZ,
            Anliegen::Essen => h.lager.essen() >= self.koepfe(b.haushalt),
            Anliegen::Speise(w) => h.lager[w] > 0,
            _ => false,
        }
    }
    fn koepfe(&self, haushalt: u32) -> u16 {
        self.leute.iter().filter(|m| m.haushalt == haushalt && m.tot.is_none()).count().max(1) as u16
    }
    /// The word is given and the good is there: somebody of the family goes for it at once, however full the shelf is with other things.
    pub(crate) fn wort_holen(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(was) = self.bitten.iter().find(|b| b.haushalt == m.haushalt && b.stand == Stand::Versprochen).map(|b| b.was) else { return false };
        let id = self.heim(m.haushalt);
        let Some(b) = self.bau(id).filter(|b| b.art == Wohnhaus) else { return false };
        let da = |w: Ware| b.lager[w] + self.kommt(id, w);
        let (waren, soll) = match was {
            Anliegen::Speise(w) => (vec![w], 1),
            Anliegen::Tuch => (vec![Tuch], 1),
            Anliegen::Holz => (vec![Brennholz], HOLZ),
            // Whoever is making this plan is not in the list right now.
            Anliegen::Essen => (Ware::ESSEN.to_vec(), self.koepfe(m.haushalt) + 1),
            _ => return false,
        };
        let fehlt = soll.saturating_sub(waren.iter().map(|&w| da(w)).sum());
        if fehlt == 0 {
            return false;
        }
        for w in waren {
            if let Some((s, ort, liegt)) = self.quelle(b.tuer(), w, 1, Some(id)) {
                let n = liegt.min(w.last()).min(fehlt);
                self.hole(p, s, ort, w, n);
                self.bringe(p, id, w, n);
                return true;
            }
        }
        false
    }
    /// The word was broken: from the next working hour on somebody makes a scene of it.
    pub(crate) fn trotz_bis(&self) -> f64 {
        let h = self.stunde();
        let ab = if h < 7. { 7. - h } else if h > 15. { 31. - h } else { 0. };
        self.zeit + (ab / 24. * TAG) as f64 + TROTZ
    }
    pub fn trotzt(&self, mensch: u32) -> bool {
        (7. ..20.).contains(&self.stunde()) && self.bitten.iter().any(|b| b.mensch == mensch && b.stand == Stand::Gebrochen && self.zeit < b.trotz)
    }
    /// With the thalers to the castle, or with a raised voice.
    pub(crate) fn dank_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !(6.8..20.).contains(&self.stunde()) || !m.tauglich() || self.ist_wache(m) || self.alarm() {
            return false;
        }
        let dankt = self.bitten.iter().find(|b| b.mensch == m.id && b.dank).map(|b| b.id);
        if dankt.is_none() && !self.trotzt(m.id) {
            return false;
        }
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let (ort, tor) = (b.welt([if dankt.is_some() { 1.2 } else { -4.6 }, l + if dankt.is_some() { 1.7 } else { 4.4 }]), b.welt([0., l]));
        if abstand(m.ort, ort) > 0.6 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(tor));
        if let Some(id) = dankt {
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Lohn(id)));
            p.push_back(Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts));
        } else {
            let (was, wie) = [(Haltung::Rufen, 1.6), (Haltung::Zeigen, 3.26), (Haltung::Stehen, 5.)][self.zufall.unter(3)];
            p.push_back(Tun::Tu(was, wie, Wirkung::Nichts));
        }
        true
    }
    pub(crate) fn lohn(&mut self, id: u32) {
        let Some(b) = self.bitten.iter_mut().find(|b| b.id == id && b.dank) else { return };
        b.dank = false;
        let (name, n) = (b.name.clone(), b.lohn);
        self.bucht(crate::kasse::Posten::Dank, n);
        let ort = self.bauten[0].tuer();
        self.melde(Was::Lohn(name, n), ort);
    }
    /// What this answer costs and brings as far as anybody can know. The second value says whether it is certain.
    pub fn zuege(&self, v: &Vorfall, k: u8) -> Vec<(Zug, bool)> {
        use Zug::{Herz, Taler, Ware as Last};
        let sicher = |z: &[Zug]| z.iter().map(|&z| (z, true)).collect::<Vec<_>>();
        let (w, n) = v.ware.unwrap_or((Bier, 3));
        let er = Wen::Mensch(v.mensch);
        let sie = v.zweiter.map_or(Wen::Helfer, Wen::Mensch);
        match (v.was, k) {
            (Sache::Verlaufen | Sache::Schlafwandler | Sache::Nachtsuche, 0) | (Sache::Verlaufen, 2) => sicher(&[Herz(er, true)]),
            (Sache::Verlaufen | Sache::Schlafwandler | Sache::Nachtsuche, 1) => sicher(&[Herz(er, false)]),
            (Sache::Fremder(f), 0) => {
                let essen = Ware::ESSEN.into_iter().find(|&w| self.bestand(w) > 0).unwrap_or(Brot);
                let mut z = sicher(&[Last(essen, -1)]);
                // The barber goes to whoever lies ill.
                if f == Fremd::Bader && let Some(k) = self.dorf().find(|m| m.krank && m.tot.is_none()) {
                    z.push((Herz(Wen::Mensch(k.id), true), false));
                }
                z
            }
            (Sache::Nachbar, 0) => sicher(&[Last(w, -(n as i32)), Taler(crate::vorfall::gegenwert(w, n))]),
            // They marry either way.
            (Sache::Hochzeit, 0) => sicher(&[Last(w, -(n as i32)), Herz(er, true), Herz(sie, true)]),
            (Sache::Hochzeit, _) => sicher(&[Herz(er, true), Herz(sie, true)]),
            (Sache::Herold, 0 | 2) => {
                let t = self.herren.angebot.as_ref().map_or(0, |a| a.taler);
                vec![(Taler(if k == 2 { t * 3 / 2 } else { t }), k == 0)]
            }
            (Sache::Fund, 0) => sicher(&[Taler(v.zahl as i32), Herz(er, false)]),
            (Sache::Fund, 1) => sicher(&[Taler(v.zahl as i32 / 2), Herz(er, true)]),
            (Sache::Fund, _) => sicher(&[Herz(er, true)]),
            (Sache::Wette, 0 | 1) => vec![(Taler(-EINSATZ), true), (Taler(2 * EINSATZ), false), (Herz(if k == 0 { er } else { sie }, true), false)],
            // The bucket: one is wet, the rest of the village laughs.
            (Sache::Nickerchen, 2) => sicher(&[Herz(er, false), Herz(Wen::Dorf, true)]),
            (Sache::Nickerchen, k) => sicher(&[Herz(er, k == 1)]),
            (Sache::Lagerfeuer, 0) => sicher(&[Last(Brennholz, -2), Herz(Wen::Gaeste, true)]),
            (Sache::Zecher, 1) => sicher(&[Herz(er, true), Herz(Wen::Nachbarn, false)]),
            (Sache::Zecher, 2) => sicher(&[Herz(er, false), Herz(Wen::Nachbarn, true)]),
            (Sache::Raschelt, 0) | (Sache::Fruehauf, 1) => sicher(&[Herz(er, true)]),
            (Sache::Fruehauf, 2) => {
                let bau = self.wer(v.mensch).and_then(|m| m.arbeit);
                let andere = self.dorf().any(|m| m.id != v.mensch && m.arbeit == bau && m.tauglich());
                sicher(if andere { &[Herz(Wen::Kollegen, false)] } else { &[] })
            }
            (Sache::Hahn, 0) => sicher(&[Herz(er, true), Herz(sie, false)]),
            (Sache::Hahn, 1) => sicher(&[Herz(er, false), Herz(sie, true)]),
            (Sache::Hahn, _) => sicher(&[Taler(-EINSATZ), Herz(er, true), Herz(sie, true)]),
            (Sache::Einkauf, k) => self.zettel().get(k as usize).map_or(vec![], |&(w, n)| sicher(&[Last(w, n as i32), Taler(-(n as i32) * self.bestellpreis(w))])),
            (Sache::Klein(n), k) => {
                let Some(a) = crate::klein::KLEIN[n as usize].antworten.get(k as usize) else { return vec![] };
                let mut z = vec![];
                if a.taler > 0 {
                    z.push((Taler(-a.taler), true));
                }
                if let Some((w, n)) = a.ware {
                    z.push((Last(w, -(n as i32)), true));
                }
                if let Some(t) = a.aus.iter().map(|f| f.taler).filter(|t| *t != 0).max() {
                    z.push((Taler(t), a.aus.iter().all(|f| f.taler == t)));
                }
                if let Some((w, n)) = a.aus.iter().find_map(|f| f.ware) {
                    z.push((Last(w, n), a.aus.iter().all(|f| f.ware == Some((w, n)))));
                }
                let mut herz = |wen: Wen, wie: &dyn Fn(&crate::klein::Folge) -> f32| {
                    for gut in [true, false] {
                        let trifft = |f: &crate::klein::Folge| if gut { wie(f) > SPUERBAR } else { wie(f) < -SPUERBAR };
                        if a.aus.iter().any(trifft) {
                            z.push((Herz(wen, gut), a.aus.iter().all(trifft)));
                        }
                    }
                };
                herz(Wen::Dorf, &|f| f.dorf);
                // Where the whole village feels alike, one heart says it all.
                let auch = |f: &crate::klein::Folge, x: f32| if f.dorf.abs() > SPUERBAR && x * f.dorf >= 0. { 0. } else { x + f.dorf };
                let haus = |id: u32| self.wer(id).map(|m| m.haushalt);
                if v.zweiter.is_some_and(|x| haus(x) == haus(v.mensch)) {
                    // Under one roof they share it.
                    herz(er, &|f| auch(f, f.er + f.sie));
                } else {
                    herz(er, &|f| auch(f, f.er));
                    // Without anybody else in it there is nobody to be glad.
                    if v.zweiter.is_some() || !a.b.is_empty() {
                        herz(sie, &|f| auch(f, f.sie));
                    }
                }
                z
            }
            _ => vec![],
        }
    }
}
