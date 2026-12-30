//! A lord who cannot stand us, or cannot stand how well we do, sends a letter. Four days later he sends his people.
//! Everything of it walks: the herald with his pole, the friends who want their supper, the ransom on a cart.
use crate::bauen::Art::*;
use crate::fest::Anlass;
use crate::festbau::Festlast;
use crate::herren::{Herr, SCHICKT};
use crate::kalender::{self, RUNDE};
use crate::kampf::Bande;
use crate::kasse::Posten;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Ort, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

type Plan = VecDeque<Tun>;
/// Days between the letter and the drums.
pub const FRIST: u32 = 4;
/// A young town is left in peace for so long.
const SCHONZEIT: u32 = 2 * RUNDE;
/// So many come when a friend is asked, and what they eat at one meal.
pub const HELFER: usize = 5;
/// They make their camp in the afternoon, for everybody to see, and come when it is dark.
const TROMMELN: u32 = 13;
pub const STURM: u32 = 20;
/// After that everybody on the road has either come or lost his way.
const VERLAUFEN: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Antwort {
    /// Thalers, and it is forgotten.
    Suehne,
    /// A lord who likes us sends people.
    Hilfe,
    Standhalten,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stand {
    /// The letter is on its way or hangs before the castle.
    Brief,
    /// The chest with our thalers waits for his cart.
    Truhe,
    /// They sit before our gate and shout.
    Lager,
    Sturm,
    /// We have won: their captain sweeps our yard until somebody pays for him.
    Pfand,
    /// We have lost: his banner stands before our castle.
    Besiegt,
    /// Tonight everybody sits at one table.
    Friede,
}
/// What one says about it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kunde {
    Brief,
    /// The friends set out, are here, are hungry, go home.
    Helfer,
    Hungrig,
    Lager(u16),
    Sturm,
    Sieg,
    Besiegt,
    Loesegeld(i32),
    Suehne(i32),
    Friede,
}
/// A step of it that is done by hands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Akt {
    Pfahl,
    PfahlWeg,
    TruheHin,
    TruheWeg,
    /// His banner before our castle: he has put it there, or we have, upside down.
    Fahne,
    Beutefahne,
    Mahl,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fehde {
    pub herr: Herr,
    /// Not out of anger, out of envy.
    pub neid: bool,
    pub stand: Stand,
    pub antwort: Option<Antwort>,
    /// Day of the letter, day of the drums, and when it came to where it stands now.
    pub seit: u32,
    pub bis: u32,
    pub ab: u32,
    pub suehne: i32,
    /// Herald, carter, or the lord himself; and the one with the feather on his hat.
    pub bote: Option<u32>,
    pub hauptmann: Option<u32>,
    pub freund: Option<Herr>,
    pub freunde: Vec<u32>,
    pub hungrig: u8,
    /// The pole with the letter.
    pub pfahl: bool,
    pub truhe: bool,
    pub bande: u32,
    pub feld: Ort,
    /// They have some of ours.
    pub beute: bool,
    /// Somebody of ours has stood up to them.
    #[serde(default)]
    pub wehr: bool,
    pub gewonnen: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Fehden {
    #[serde(default)]
    pub laeuft: Option<Fehde>,
    /// The year of the last one and the first day as a town, both counted from one.
    #[serde(default)]
    pub jahr: u32,
    #[serde(default)]
    pub stadt: u32,
    /// His banner hangs before our castle: whose, and the right way up or not.
    #[serde(default)]
    pub fahne: Option<(Herr, bool)>,
    /// How many letters there were. With the first one it is asked whether there shall be any at all.
    #[serde(default)]
    pub briefe: u16,
    #[serde(default)]
    pub siege: u16,
    #[serde(default)]
    pub niederlagen: u16,
    /// Where the letter stands and where a banner of ours: looked for once, when the herald sets out.
    #[serde(default)]
    pub plaetze: Option<[(Ort, f32); 2]>,
    /// On their way home, whatever they came for.
    #[serde(default)]
    pub gehen: Vec<u32>,
}
/// Who leads his people. None of them wanted to.
pub const HAUPTLEUTE: [&str; 3] = ["Hauptmann Zwickel", "Hauptfrau Hilde", "Bruder Ingbert"];

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
fn akt(h: Haltung, t: f32, a: Akt) -> Tun {
    Tun::Tu(h, t, Wirkung::Fehde(a))
}
impl Fehde {
    /// Where the captain has put up his colours: beside the fire, not in it.
    pub fn feld_banner(&self) -> Ort {
        [self.feld[0] + 1.4, self.feld[1] - 2.4]
    }
}
impl Welt {
    pub fn fehde(&self) -> Option<&Fehde> {
        self.fehden.laeuft.as_ref()
    }
    /// Sent by a lord who likes us, to fight on our side.
    pub fn ist_freund(&self, m: &Mensch) -> bool {
        m.rolle == Rolle::Fremder && (m.hilft.is_some() || self.fehde().is_some_and(|f| f.freunde.contains(&m.id)))
    }
    /// Whose people these are, if anybody's.
    pub fn herr_von(&self, m: &Mensch) -> Option<Herr> {
        if let Rolle::Raeuber(b) = m.rolle {
            return self.banden.iter().find(|x| x.id == b)?.herr;
        }
        let f = self.fehde().filter(|_| m.rolle == Rolle::Fremder)?;
        if f.freunde.contains(&m.id) { f.freund } else { (f.bote == Some(m.id) || f.hauptmann == Some(m.id)).then_some(f.herr) }
    }
    /// What he wants for it today: more once his people had to walk.
    pub fn suehne(&self) -> i32 {
        self.fehde().map_or(0, |f| if f.stand == Stand::Lager { f.suehne * 3 / 2 } else { f.suehne })
    }
    /// They ran, and their banner did not.
    pub fn banner_im_feld(&self) -> bool {
        self.fehde().is_some_and(|f| f.gewonnen && self.fehden.fahne != Some((f.herr, false)))
    }
    /// Who would send us people.
    pub fn fehdefreund(&self) -> Option<Herr> {
        let gegner = self.fehde()?.herr;
        Herr::ALLE.into_iter().filter(|h| *h != gegner && self.herren.gunst[*h as usize] >= SCHICKT).max_by_key(|h| self.herren.gunst[*h as usize])
    }
    /// Is this still an answer?
    pub fn fehde_geht(&self, a: Antwort) -> bool {
        let Some(f) = self.fehde() else { return false };
        match a {
            Antwort::Suehne => matches!(f.stand, Stand::Brief | Stand::Lager) && self.taler >= self.suehne(),
            // They need a day to get here.
            Antwort::Hilfe => f.stand == Stand::Brief && f.freund.is_none() && self.tag() < f.bis && self.fehdefreund().is_some(),
            Antwort::Standhalten => f.stand == Stand::Brief && f.antwort.is_none(),
        }
    }
    pub(crate) fn fehde_antwort(&mut self, a: Antwort) -> bool {
        if !self.fehde_geht(a) {
            return false;
        }
        let (n, freund, tag) = (self.suehne(), self.fehdefreund(), self.tag());
        let f = self.fehden.laeuft.as_mut().unwrap();
        f.antwort = Some(a);
        let herr = f.herr;
        match a {
            Antwort::Standhalten => {}
            Antwort::Hilfe => {
                f.freund = freund;
                // A favour is a favour: it is used up.
                if let Some(h) = freund {
                    self.herren.gunst[h as usize] -= 1;
                }
            }
            Antwort::Suehne => {
                (f.stand, f.ab) = (Stand::Truhe, tag);
                self.bucht(Posten::Herren, -n);
                let ort = self.pfahlplatz().0;
                self.melde(Was::Fehde(herr, Kunde::Suehne(n)), ort);
                self.truhe_hinaus();
            }
        }
        true
    }
    /// The pole with his letter, later with his banner: before the castle, beside the way in.
    pub fn pfahlplatz(&self) -> (Ort, f32) {
        self.fehden.plaetze.map_or_else(|| self.hofplatz(None), |p| p[0])
    }
    /// And where his banner hangs once it is ours: on the other side, so that the next letter has its place.
    pub fn fahnenplatz(&self) -> (Ort, f32) {
        self.fehden.plaetze.map_or_else(|| self.hofplatz(Some(self.pfahlplatz().0)), |p| p[1])
    }
    fn hofplatz(&self, nicht: Option<Ort>) -> (Ort, f32) {
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let am_weg = self.zierde();
        // An open shed is free to walk in, but nobody plants a pole under its roof.
        let frei = |o: &Ort| {
            self.karte_frei(*o)
                && self.bauten.iter().all(|b| !b.drin(*o, 0.8))
                && am_weg.iter().all(|z| abstand(z.ort, *o) > 1.8)
                && abstand(*o, self.zahltisch().0) > 2.2
                && nicht.is_none_or(|n| abstand(*o, n) > 4.)
        };
        let o = [3.6f32, -3.6, 5., -5., 6.4, -6.4, 8., -8.].into_iter().map(|x| b.welt([x, l + 5.6])).find(frei);
        (o.unwrap_or_else(|| self.vor_der_burg(2.4).0), b.dreh)
    }
    /// A step before it, on the side of the castle or away from it.
    fn vor_dem_pfahl(&self, r: f32) -> Ort {
        self.vor(self.pfahlplatz(), r)
    }
    fn vor(&self, (o, d): (Ort, f32), r: f32) -> Ort {
        let v = [o[0] + r * d.sin(), o[1] + r * d.cos()];
        if self.karte.gut(v) { v } else { self.karte.nah_ort(v).unwrap_or(o) }
    }
    pub fn truhenplatz(&self) -> Ort {
        let (o, d) = self.pfahlplatz();
        [o[0] + 0.9 * d.cos(), o[1] - 0.9 * d.sin()]
    }
    /// Where the friends have their fire: inside, on open ground near the castle.
    pub fn freundesfeuer(&self) -> Ort {
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let um = b.welt([-7., l + 9.]);
        let ort = |k: i32| [um[0] + (k as f32).sqrt() * 1.3 * (k as f32 * 2.4).sin(), um[1] + (k as f32).sqrt() * 1.3 * (k as f32 * 2.4).cos()];
        (0..240)
            .map(ort)
            .find(|&p| {
                self.weite(p, 2.6) && (!self.ring.zu || self.drinnen(p)) && self.bauten.iter().all(|b| !b.drin(p, 1.8)) && self.land.baeume.iter().all(|b| abstand(b.ort, p) > 3.2)
            })
            .unwrap_or(um)
    }
    fn weite(&self, p: Ort, r: f32) -> bool {
        self.karte.gut(p) && (0..10).all(|k| self.karte.gut([p[0] + r * (k as f32 * 0.628).sin(), p[1] + r * (k as f32 * 0.628).cos()]))
    }
    /// Open ground in sight of the gate and out of reach of our bows.
    fn feldlager(&self) -> Ort {
        let von = self.eingang();
        let tor = self.bauten.iter().filter(|b| b.art == Tor && b.haelt()).min_by(|a, b| abstand(a.ort, von).total_cmp(&abstand(b.ort, von)));
        let mitte = tor.map_or(self.bauten[0].ort, |t| t.ort);
        let hin = self.karte.von_hier(von);
        let w = (von[0] - mitte[0]).atan2(von[1] - mitte[1]);
        let grund = |p: Ort| {
            self.land.feld(p).is_some_and(|f| hin[f]) && !self.drinnen(p) && [6.5, 4.5, 2.5].iter().all(|r| self.weite(p, *r)) && self.land.y(p) > 0.4 && self.land.steil(p) < 0.35
        };
        // Nobody pitches a tent in the corn or against a wall. If the wood is dense, they squeeze in between the trees.
        let frei = |p: Ort, luft: f32, wald: f32| self.bauten.iter().all(|b| !b.drin(p, luft)) && self.land.baeume.iter().all(|b| b.gefaellt.is_some() || abstand(b.ort, p) > wald);
        for (luft, wald) in [(12., 7.), (9., 5.5), (7.5, 4.), (7., 2.5)] {
            for r in (0..16).map(|k| 30. + 4. * k as f32) {
                for k in 0..36 {
                    let w = w + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.16 } else { -0.16 };
                    let p = [mitte[0] + r * w.sin(), mitte[1] + r * w.cos()];
                    if grund(p) && frei(p, luft, wald) {
                        return p;
                    }
                }
            }
        }
        self.karte.nah_ort([von[0] * 0.8, von[1] * 0.8]).unwrap_or(von)
    }

    // The hours

    /// Reason enough? Whoever thinks nothing of us, else whoever looks over the hedge and counts our roofs.
    fn fehdegrund(&self) -> Option<(Herr, bool, f32)> {
        // In a wide land nobody sends a letter first, see `herrschaft`.
        if self.echte_nachbarn() {
            return None;
        }
        let frei = |h: &Herr| self.herren.auftrag.as_ref().is_none_or(|a| a.herr != *h);
        let h = Herr::ALLE.into_iter().filter(frei).min_by_key(|h| (self.herren.gunst[*h as usize], (*h as u32 + self.jahr()) % 3))?;
        let g = self.herren.gunst[h as usize];
        if g <= -2 {
            return Some((h, false, 0.5));
        }
        (g <= 1 && (self.taler > 350 || self.einwohner() > 130)).then_some((h, true, 0.14))
    }
    pub(crate) fn fehde_stunde(&mut self, h: u32) {
        if self.rang < Rang::Stadt && self.fehden.laeuft.is_none() {
            return;
        }
        if self.fehden.stadt == 0 {
            self.fehden.stadt = self.tag() + 1;
        }
        let tag = self.tag();
        let Some(f) = self.fehden.laeuft.clone() else {
            // Not in the snow, not in one of the bad years, and not while something else is on.
            let warm = self.im_jahr() + FRIST + 1 < kalender::WINTER;
            let ruhig = self.vorfall.is_none() && self.fest <= 0. && self.banden.iter().all(|b| b.lager.is_some()) && self.vorhaben.is_none();
            if (9..13).contains(&h)
                && warm
                && ruhig
                && !self.ohne_vorfaelle
                && !self.friedlich
                && !self.strenger_winter()
                && self.fehden.jahr < self.jahr() + 1
                && tag + 1 >= self.fehden.stadt + SCHONZEIT
                && let Some((herr, neid, wie)) = self.fehdegrund()
                && self.zufall.zahl() < wie / 2.
            {
                self.fehdebrief(herr, neid);
            }
            return;
        };
        match f.stand {
            Stand::Brief => {
                if !f.pfahl && tag > f.seit {
                    // Nobody ever saw his letter: then there is no feud either.
                    self.fehden.laeuft = None;
                    return;
                }
                if h == 9 && f.freund.is_some() && f.freunde.is_empty() {
                    self.freunde_kommen();
                }
                if h == TROMMELN && tag >= f.bis && !self.alarm() {
                    self.anmarsch();
                }
            }
            Stand::Truhe => {
                // His cart comes by daylight; after that he is late, but he comes.
                if (9..15).contains(&h) && f.truhe && f.bote.is_none_or(|b| self.wer(b).is_none()) {
                    self.bote("Fuhrmann", Fuhre::Hand);
                } else if h == 8 && !f.truhe && !self.unterwegs(Akt::TruheWeg) {
                    self.truhe_hinaus();
                }
                if tag > f.ab + VERLAUFEN {
                    self.friede();
                }
            }
            Stand::Lager => {
                if h == STURM {
                    self.sturm();
                }
            }
            Stand::Sturm => {}
            Stand::Pfand => {
                if h == 9 && tag > f.ab && f.bote.is_none_or(|b| self.wer(b).is_none()) && !f.truhe {
                    self.bote("Fuhrmann", Fuhre::Hand);
                }
                if tag > f.ab + VERLAUFEN {
                    self.friede();
                }
            }
            Stand::Besiegt => {
                if h == 9 && tag > f.ab + 1 {
                    self.friede();
                }
            }
            Stand::Friede => {
                if h == 14 && tag == f.ab {
                    self.bote(f.herr.name(), Fuhre::Hand);
                }
                // The morning after.
                if tag > f.ab && h == 8 {
                    self.fehde_vorbei();
                    return;
                }
            }
        }
        if h == 13 || h == 19 {
            self.freunde_essen();
        }
    }
    /// His herald sets out.
    pub(crate) fn fehdebrief(&mut self, herr: Herr, neid: bool) {
        let tag = self.tag();
        self.fehden.jahr = self.jahr() + 1;
        // Since last time somebody may have built there. A banner that hangs stays where it is.
        let pfahl = self.hofplatz(None);
        let alt = self.fehden.plaetze.filter(|p| self.fehden.fahne.is_some() && abstand(p[1].0, pfahl.0) > 2.);
        self.fehden.plaetze = Some([pfahl, alt.map_or_else(|| self.hofplatz(Some(pfahl.0)), |p| p[1])]);
        // Sums that hurt a town and do not break it.
        let suehne = (70 + self.einwohner() as i32 + if neid { self.taler / 6 } else { 0 }) / 10 * 10;
        self.fehden.briefe = self.fehden.briefe.saturating_add(1);
        self.fehden.laeuft = Some(Fehde {
            herr,
            neid,
            stand: Stand::Brief,
            antwort: None,
            seit: tag,
            bis: tag + FRIST,
            ab: tag,
            suehne,
            bote: None,
            hauptmann: None,
            freund: None,
            freunde: vec![],
            hungrig: 0,
            pfahl: false,
            truhe: false,
            bande: 0,
            feld: [0.; 2],
            beute: false,
            wehr: false,
            gewonnen: false,
        });
        self.bote("Herold", Fuhre::Hand);
    }
    /// The very first letter hangs there and is not answered yet: whoever would rather have no enemies may say so now.
    pub fn frieden_moeglich(&self) -> bool {
        self.fehden.briefe == 1 && self.fehde().is_some_and(|f| f.stand == Stand::Brief && f.pfahl && f.antwort.is_none())
    }
    /// The letter is taken down, and no other one will come.
    pub(crate) fn in_frieden(&mut self) -> bool {
        let geht = self.frieden_moeglich();
        if geht {
            (self.friedlich, self.herrschaften.friedlich, self.fehden.laeuft) = (true, true, None);
        }
        geht
    }
    /// For trials.
    pub fn fehde_sofort(&mut self, herr: Herr, neid: bool) {
        self.fehdebrief(herr, neid);
    }
    fn bote(&mut self, name: &str, fuhre: Fuhre) {
        let von = self.eingang();
        let id = self.mensch(name, Wer::Mann, 0, Rolle::Fremder, von, 200);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            m.fuhre = fuhre;
        }
        if let Some(f) = &mut self.fehden.laeuft {
            f.bote = Some(id);
        }
    }
    fn unterwegs(&self, a: Akt) -> bool {
        self.leute.iter().any(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Fehde(x)) if *x == a)))
    }
    /// Somebody of ours carries the chest out.
    fn truhe_hinaus(&mut self) {
        if self.fehde().is_none_or(|f| f.truhe) || self.unterwegs(Akt::TruheHin) {
            return;
        }
        let (tor, hof) = (self.bauten[0].tuer(), self.bauten[0].ort);
        let ort = self.truhenplatz();
        let Some(id) = self.helfer(tor, &[]).into_iter().next() else { return };
        let davor = self.am_rand(ort);
        self.rufe(
            id,
            vec![
                Tun::Geh(tor),
                Tun::Schau(hof),
                Tun::Tu(Haltung::Heben, 1.6, Wirkung::Festlast(Festlast::Truhe)),
                Tun::Geh(davor),
                Tun::Schau(ort),
                akt(Haltung::Ablegen, 1.4, Akt::TruheHin),
                tu(Haltung::Strecken, 3.7),
            ],
        );
    }
    /// And in again, with the ransom.
    fn truhe_hinein(&mut self) {
        let (tor, hof) = (self.bauten[0].tuer(), self.bauten[0].ort);
        let ort = self.truhenplatz();
        let Some(id) = self.helfer(ort, &[]).into_iter().next() else { return };
        let davor = self.am_rand(ort);
        self.rufe(
            id,
            vec![Tun::Geh(davor), Tun::Schau(ort), akt(Haltung::Heben, 1.4, Akt::TruheWeg), Tun::Geh(tor), Tun::Schau(hof), Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Festweg)],
        );
    }
    fn am_rand(&self, o: Ort) -> Ort {
        let (_, d) = self.pfahlplatz();
        [[0.9 * d.sin(), 0.9 * d.cos()], [-0.9 * d.sin(), -0.9 * d.cos()], [0.9 * d.cos(), -0.9 * d.sin()]]
            .map(|v| [o[0] + v[0], o[1] + v[1]])
            .into_iter()
            .find(|p| self.karte.gut(*p))
            .unwrap_or(o)
    }
    fn freunde_kommen(&mut self) {
        let Some(herr) = self.fehde().and_then(|f| f.freund) else { return };
        let von = self.eingang();
        for k in 0..HELFER {
            let id = self.mensch(&format!("Leute von {}", herr.name()), Wer::Mann, 0, Rolle::Fremder, [von[0] + 0.9 * (k % 2) as f32, von[1] + k as f32 * 0.8], 50 + k as u8);
            if let Some(m) = self.leute.last_mut().filter(|m| m.id == id) {
                m.plan.push_back(tu(Haltung::Stehen, 0.2 + 1.1 * k as f32));
            }
            self.fehden.laeuft.as_mut().unwrap().freunde.push(id);
        }
        self.melde(Was::Fehde(herr, Kunde::Helfer), von);
    }
    /// One of them goes to our shelves with a basket, and all of them are looking forward to it.
    fn freunde_essen(&mut self) {
        let Some(f) = self.fehden.laeuft.clone().filter(|f| !f.freunde.is_empty()) else { return };
        let feuer = self.freundesfeuer();
        let da: Vec<u32> = f.freunde.iter().copied().filter(|&i| self.wer(i).is_some_and(|m| m.tot().is_none() && m.gegner.is_none() && abstand(m.ort, feuer) < 14.)).collect();
        if da.is_empty() || self.alarm() {
            return;
        }
        let holt = Ware::ESSEN.iter().find_map(|&w| self.quelle(feuer, w, 1, None).map(|(s, o, n)| (s, o, w, n.min(da.len() as u16))));
        let Some((s, o, w, n)) = holt else {
            let herr = f.freund.unwrap_or(f.herr);
            let f = self.fehden.laeuft.as_mut().unwrap();
            f.hungrig += 1;
            if f.hungrig == 1 {
                self.melde(Was::Fehde(herr, Kunde::Hungrig), feuer);
            } else if f.hungrig > 2 {
                // Nobody dies for a lord who cannot even cook.
                let heim = std::mem::take(&mut f.freunde);
                self.fehden.gehen.extend(heim);
            }
            return;
        };
        let mut p = Plan::new();
        self.hole(&mut p, s, o, w, n);
        p.extend([Tun::Geh([feuer[0] + 1.5, feuer[1]]), Tun::Schau(feuer), akt(Haltung::Ablegen, 1.4, Akt::Mahl)]);
        self.rufe(da[0], p.into());
    }
    /// Up the road with a drum, and down with the tents in the best meadow.
    fn anmarsch(&mut self) {
        let von = self.eingang();
        let feld = self.feldlager();
        let wachen = self.dorf().filter(|m| self.ist_wache(m)).count();
        let Some(f) = &mut self.fehden.laeuft else { return };
        let (herr, tag) = (f.herr, (self.zeit / crate::TAG as f64) as u32);
        let n = (7 + wachen / 3 + f.neid as usize).clamp(7, 11) as u16;
        (f.stand, f.ab, f.feld) = (Stand::Lager, tag, feld);
        self.bande(von, n, None);
        let b = self.banden.last_mut().unwrap();
        (b.herr, b.wartet, b.start) = (Some(herr), true, feld);
        let id = b.id;
        for (k, m) in self.leute.iter_mut().filter(|m| m.rolle == Rolle::Raeuber(id)).enumerate() {
            m.name = format!("Knecht von {}", herr.name());
            m.gesicht = 50 + k as u8;
            // Two and two, behind the one with the hat.
            m.plan.clear();
            m.plan.push_back(tu(Haltung::Stehen, 1.4 + 0.9 * (k / 2) as f32 + 0.1 * (k % 2) as f32));
        }
        let h = self.mensch(HAUPTLEUTE[herr as usize], herr.wer(), 0, Rolle::Fremder, von, 200);
        let f = self.fehden.laeuft.as_mut().unwrap();
        (f.bande, f.hauptmann) = (id, Some(h));
        self.melde(Was::Fehde(herr, Kunde::Lager(n)), feld);
    }
    pub(crate) fn sturm(&mut self) {
        let tag = self.tag();
        let Some(f) = &mut self.fehden.laeuft else { return };
        (f.stand, f.ab) = (Stand::Sturm, tag);
        let (herr, id) = (f.herr, f.bande);
        if let Some(b) = self.banden.iter_mut().find(|b| b.id == id) {
            b.wartet = false;
        }
        self.geschichte.letzter_ueberfall = tag;
        for i in 0..self.leute.len() {
            if self.leute[i].rolle == Rolle::Raeuber(id) && self.leute[i].gegner.is_none() {
                self.neu_planen(i);
            }
        }
        self.alarmieren();
        let ort = self.brennpunkt().unwrap_or(self.bauten[0].ort);
        self.melde(Was::Fehde(herr, Kunde::Sturm), ort);
    }
    /// Once a second: who has something to carry, and how does it stand?
    pub(crate) fn fehde_sekunde(&mut self) {
        let Some(f) = self.fehden.laeuft.clone() else { return };
        let b = self.banden.iter().find(|b| b.id == f.bande && f.bande > 0);
        match f.stand {
            Stand::Sturm => {
                let ihres = b.map(|b| b.truhe > 0 || b.hort.summe() > 0);
                let vorbei = b.is_none_or(|b| b.flieht || b.rast) || (5. ..19.).contains(&self.stunde());
                let wehr = f.wehr || b.is_some_and(|b| b.gegenwehr);
                if let Some(x) = ihres {
                    let f = self.fehden.laeuft.as_mut().unwrap();
                    (f.beute, f.wehr) = (x, wehr);
                }
                if vorbei {
                    // An open village where nobody lifts a finger has not won, even if there was nothing to carry.
                    self.entschieden(!ihres.unwrap_or(f.beute) && (wehr || self.ring.zu));
                }
            }
            Stand::Lager => {
                // Our own people have gone out and driven them off, or the last one has gone home.
                if b.is_none_or(|b| b.flieht) {
                    self.entschieden(true);
                }
            }
            Stand::Truhe if f.truhe => {}
            Stand::Pfand if f.truhe && !self.unterwegs(Akt::TruheWeg) => self.truhe_hinein(),
            _ => {}
        }
        // What they left standing on the meadow is ours now, and we hang it the way we like.
        if self.banner_im_feld() && !self.alarm() && (6. ..20.).contains(&self.stunde()) && !self.unterwegs(Akt::Beutefahne) {
            let (feld, spitze) = (f.feld_banner(), self.fahnenplatz().0);
            let davor = self.vor(self.fahnenplatz(), 0.8);
            if let Some(id) = self.helfer(feld, &[]).into_iter().next() {
                let hin = self.karte.nah_ort([feld[0] + 0.8, feld[1]]).unwrap_or(feld);
                self.rufe(
                    id,
                    vec![
                        Tun::Geh(hin),
                        Tun::Schau(feld),
                        Tun::Tu(Haltung::Heben, 2.4, Wirkung::Festlast(Festlast::Banner)),
                        Tun::Geh(davor),
                        Tun::Schau(spitze),
                        akt(Haltung::Haemmern, 9., Akt::Beutefahne),
                        tu(Haltung::Jubeln, 2.4),
                    ],
                );
            }
        }
        // Theirs comes down when there is peace, ours is a keepsake.
        if f.stand == Stand::Friede && (f.pfahl || self.fehden.fahne == Some((f.herr, true))) && !self.unterwegs(Akt::PfahlWeg) && (9. ..16.).contains(&self.stunde()) {
            let (ort, davor) = (self.pfahlplatz().0, self.vor_dem_pfahl(0.8));
            if let Some(id) = self.helfer(ort, &[]).into_iter().next() {
                let tor = self.bauten[0].tuer();
                self.rufe(id, vec![Tun::Geh(davor), Tun::Schau(ort), akt(Haltung::Heben, 2.4, Akt::PfahlWeg), Tun::Geh(tor), Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Festweg)]);
            }
        }
    }
    fn entschieden(&mut self, sieg: bool) {
        let tag = self.tag();
        let Some(f) = &mut self.fehden.laeuft else { return };
        (f.stand, f.ab, f.gewonnen) = (if sieg { Stand::Pfand } else { Stand::Besiegt }, tag, sieg);
        let (herr, feld, haupt) = (f.herr, f.feld, f.hauptmann);
        if sieg {
            self.fehden.siege += 1;
            // Whoever is nearest with a spear fetches the captain.
            let ziel = haupt.and_then(|h| self.wer(h)).map_or(feld, |m| m.ort);
            let mut wer: Vec<(f32, u32)> =
                self.leute.iter().filter(|m| m.rolle == Rolle::Dorf && self.ist_wache(m) && Self::rufbar(m)).map(|m| (abstand(m.ort, ziel), m.id)).collect();
            wer.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut wer: Vec<u32> = wer.into_iter().map(|x| x.1).collect();
            wer.extend(self.helfer(ziel, &[]).into_iter().take(1));
            let hof = self.vor_dem_pfahl(1.6);
            if let Some(&w) = wer.first() {
                self.rufe(w, vec![Tun::Renn([ziel[0] + 1.3, ziel[1]]), Tun::Schau(ziel), tu(Haltung::Zeigen, 3.26), Tun::Geh(hof), tu(Haltung::Jubeln, 2.4)]);
            }
            self.melde(Was::Fehde(herr, Kunde::Sieg), feld);
        } else {
            self.fehden.niederlagen += 1;
            for h in &mut self.haushalte {
                h.dank = (h.dank - 0.2).max(-1.);
            }
            self.kasse.bruechig = self.kasse.bruechig.max(1);
            let ort = self.bauten[0].tuer();
            self.melde(Was::Fehde(herr, Kunde::Besiegt), ort);
        }
        if let Some(i) = haupt.and_then(|h| self.leute.iter().position(|m| m.id == h)) {
            self.neu_planen(i);
        }
    }
    /// Whoever was at each other's throat sits at one table tonight.
    fn friede(&mut self) {
        let tag = self.tag();
        // Too late for a feast today: then it is tomorrow.
        let ab = tag + (self.stunde() >= 14.) as u32;
        let Some(f) = &mut self.fehden.laeuft else { return };
        (f.stand, f.ab, f.bote) = (Stand::Friede, ab, None);
        let (herr, gewonnen) = (f.herr, f.gewonnen);
        // Whoever has lost against us respects us, and not only until tomorrow.
        (self.herren.gunst[herr as usize], self.herren.seit[herr as usize]) = (gewonnen as i32, tag);
        self.feste_feiern(Anlass::Friede);
        let ort = self.festplatz();
        self.melde(Was::Fehde(herr, Kunde::Friede), ort);
    }
    fn fehde_vorbei(&mut self) {
        let Some(f) = self.fehden.laeuft.take() else { return };
        self.fehden.gehen.extend(f.freunde);
        self.fehden.gehen.extend(f.bote);
        self.fehden.gehen.extend(f.hauptmann);
        self.fehden.gehen.retain(|&id| self.leute.iter().any(|m| m.id == id && !m.fort));
    }

    // The hands

    pub(crate) fn fehde_akt(&mut self, m: &mut Mensch, a: Akt) {
        let Some(f) = &mut self.fehden.laeuft else {
            m.festlast_abgeben();
            return;
        };
        let herr = f.herr;
        match a {
            Akt::Pfahl => {
                f.pfahl = true;
                m.festlast_abgeben();
                let ort = m.ort;
                self.melde(Was::Fehde(herr, Kunde::Brief), ort);
            }
            Akt::PfahlWeg => {
                f.pfahl = false;
                m.festlast_nehmen(Some(Festlast::Banner));
                self.fehden.fahne = self.fehden.fahne.filter(|x| !x.1);
            }
            Akt::TruheHin => {
                f.truhe = true;
                m.festlast_abgeben();
                if f.stand == Stand::Pfand {
                    let t = LOESEGELD;
                    self.bucht(Posten::Herren, t);
                    let ort = m.ort;
                    self.melde(Was::Fehde(herr, Kunde::Loesegeld(t)), ort);
                }
            }
            Akt::TruheWeg => {
                f.truhe = false;
                m.festlast_nehmen(Some(Festlast::Truhe));
                if matches!(f.stand, Stand::Truhe | Stand::Pfand) {
                    // Whoever had come for it takes it along.
                    self.friede();
                }
            }
            Akt::Fahne => {
                f.pfahl = false;
                m.festlast_abgeben();
                self.fehden.fahne = Some((herr, true));
            }
            Akt::Beutefahne => {
                m.festlast_abgeben();
                self.fehden.fahne = Some((herr, false));
            }
            Akt::Mahl => {
                f.hungrig = 0;
                let wer = f.freunde.clone();
                let Some((w, n)) = m.hergeben() else { return };
                self.verbrauche(w, n);
                m.plan.push_back(tu(Haltung::Essen, 16.));
                for (k, id) in wer.into_iter().filter(|&i| i != m.id).enumerate() {
                    self.rufe(id, vec![tu(Haltung::Stehen, 0.4 + 0.5 * k as f32), tu(Haltung::Essen, 14.)]);
                }
            }
        }
    }
    /// Herald, carter, captain, friends and the lord himself: what each does next.
    pub(crate) fn fehde_plan(&mut self, m: &mut Mensch) -> Option<Plan> {
        let mut p = Plan::new();
        let heim = |w: &Welt| Plan::from([Tun::Geh(w.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        if self.fehden.gehen.contains(&m.id) {
            p.push_back(tu(Haltung::Winken, 2.45));
            p.extend(heim(self));
            return Some(p);
        }
        let f = self.fehden.laeuft.clone()?;
        if f.freunde.contains(&m.id) {
            self.freund_plan(m, &mut p);
            return Some(p);
        }
        if f.hauptmann == Some(m.id) {
            self.hauptmann_plan(m, &f, &mut p);
            return Some(p);
        }
        if f.bote != Some(m.id) {
            return None;
        }
        let (pfahl, davor) = (self.pfahlplatz().0, self.vor_dem_pfahl(0.8));
        let truhe = self.truhenplatz();
        match f.stand {
            Stand::Brief if !f.pfahl => {
                m.festlast_nehmen(Some(Festlast::Banner));
                if abstand(m.ort, davor) > 0.6 {
                    p.extend([Tun::Geh(davor), Tun::Schau(pfahl)]);
                } else {
                    p.extend([
                        Tun::Schau(pfahl),
                        akt(Haltung::Haemmern, 9., Akt::Pfahl),
                        Tun::Schau(self.bauten[0].tuer()),
                        tu(Haltung::Rufen, 1.6),
                        tu(Haltung::Zeigen, 3.26),
                        tu(Haltung::Rufen, 1.6),
                        tu(Haltung::Verbeugen, 2.4),
                    ]);
                }
            }
            // For the ones who missed it he says it again, then he is off before somebody throws something.
            Stand::Brief if self.tag() == f.seit && self.stunde() < 15. && f.antwort.is_none() => {
                p.extend([tu([Haltung::Rufen, Haltung::Stehen, Haltung::Zeigen][self.zufall.unter(3)], 1.6), tu(Haltung::Stehen, 5.)]);
            }
            Stand::Truhe if f.truhe => {
                let o = self.am_rand(truhe);
                p.extend((abstand(m.ort, o) > 1.2).then_some(Tun::Geh(o)));
                p.extend([Tun::Schau(truhe), tu(Haltung::Suchen, 3.), akt(Haltung::Heben, 2., Akt::TruheWeg), tu(Haltung::Verbeugen, 2.4)]);
            }
            Stand::Pfand if !f.truhe && m.festlast().is_none() && !self.unterwegs(Akt::TruheWeg) => {
                m.festlast_nehmen(Some(Festlast::Truhe));
                p.push_back(Tun::Geh(self.am_rand(truhe)));
            }
            Stand::Pfand if m.festlast().is_some() => {
                let o = self.am_rand(truhe);
                p.extend((abstand(m.ort, o) > 1.2).then_some(Tun::Geh(o)));
                p.extend([Tun::Schau(truhe), akt(Haltung::Ablegen, 1.6, Akt::TruheHin), tu(Haltung::Zeigen, 3.26), tu(Haltung::Verbeugen, 2.4)]);
            }
            Stand::Friede if m.fuhre == Fuhre::Hand && self.stunde() > 12. => self.gast_am_tisch(m, &mut p),
            _ => return Some(heim(self)),
        }
        Some(p)
    }
    /// Where everybody is, close to the middle, cup in hand.
    fn gast_am_tisch(&mut self, m: &Mensch, p: &mut Plan) {
        let mitte = self.festplatz();
        let w = m.id as f32 * 2.4;
        let ort = [mitte[0] + 2.4 * w.sin(), mitte[1] + 2.4 * w.cos()];
        let ort = if self.karte.gut(ort) { ort } else { self.karte.nah_ort(ort).unwrap_or(mitte) };
        if abstand(m.ort, ort) > 1. {
            p.extend([Tun::Geh(ort), Tun::Schau(mitte), tu(Haltung::Verbeugen, 2.4)]);
        }
        if self.feiert().is_some() {
            p.push_back([tu(Haltung::Trinken, 7.), tu(Haltung::Lachen, 1.84), tu(Haltung::Reden, 6.), tu(Haltung::Anstossen, 2.4)][self.zufall.unter(4)].clone());
        } else {
            p.push_back(tu([Haltung::Stehen, Haltung::Reden][self.zufall.unter(2)], 6.));
        }
    }
    fn freund_plan(&mut self, m: &mut Mensch, p: &mut Plan) {
        if (self.alarm() || self.bedroht(m.ort, 16.).is_some()) && self.ist_wache(m) && self.ans_werk(m, p) {
            return;
        }
        if self.fehde().is_some_and(|f| f.stand == Stand::Friede) && self.feiert().is_some() {
            return self.gast_am_tisch(m, p);
        }
        let feuer = self.freundesfeuer();
        let w = m.id as f32 * std::f32::consts::TAU / HELFER as f32;
        let platz = [feuer[0] + 1.9 * w.sin(), feuer[1] + 1.9 * w.cos()];
        if abstand(m.ort, platz) > 0.6 {
            p.push_back(Tun::Geh(platz));
        }
        p.push_back(Tun::Schau(feuer));
        let h = self.stunde();
        if !(6. ..22.).contains(&h) && m.id % 3 != h as u32 % 3 {
            p.push_back(tu(Haltung::Liegen, 40.));
            return;
        }
        let was = [Haltung::Stehen, Haltung::Reden, Haltung::Lachen, Haltung::Trinken, Haltung::Stehen][self.zufall.unter(5)];
        p.push_back(tu(was, if was == Haltung::Lachen { 1.84 } else { 6. }));
    }
    fn hauptmann_plan(&mut self, m: &mut Mensch, f: &Fehde, p: &mut Plan) {
        match f.stand {
            Stand::Lager | Stand::Sturm => {
                let platz = self.karte.nah_ort([f.feld_banner()[0] + 0.8, f.feld_banner()[1]]).unwrap_or(f.feld);
                m.festlast_nehmen((abstand(m.ort, platz) > 1.2).then_some(Festlast::Banner));
                if abstand(m.ort, platz) > 1.2 {
                    p.extend([Tun::Geh(platz), Tun::Schau(f.feld_banner()), Tun::Tu(Haltung::Haemmern, 5., Wirkung::Festweg)]);
                    return;
                }
                // From here he sees everything, and nobody sees him.
                let hin = self.bauten[0].ort;
                p.push_back(Tun::Schau(hin));
                let was = if f.stand == Stand::Sturm { [Haltung::Rufen, Haltung::Zeigen, Haltung::Rufen] } else { [Haltung::Zeigen, Haltung::Trinken, Haltung::Stehen] }
                    [self.zufall.unter(3)];
                p.push_back(tu(
                    was,
                    match was {
                        Haltung::Rufen => 1.6,
                        Haltung::Zeigen => 3.26,
                        _ => 5.,
                    },
                ));
            }
            Stand::Pfand | Stand::Friede if f.gewonnen => {
                m.festlast_abgeben();
                if f.stand == Stand::Friede && self.stunde() > 15. {
                    return self.gast_am_tisch(m, p);
                }
                // He waits until somebody takes him prisoner. Then he comes along quite willingly.
                let geholt = abstand(m.ort, self.bauten[0].ort) < 25.
                    || self.leute.iter().any(|x| x.id != m.id && x.rolle == Rolle::Dorf && x.drin.is_none() && abstand(x.ort, m.ort) < 4.)
                    || self.tag() > f.ab;
                if !geholt {
                    p.push_back(tu(Haltung::Erwischt, 2.));
                    return;
                }
                if !(6. ..21.).contains(&self.stunde()) && abstand(m.ort, self.vor_dem_pfahl(2.6)) < 6. {
                    p.push_back(tu(Haltung::Nickerchen, 20.));
                    return;
                }
                // The yard has never been so clean.
                let b = &self.bauten[0];
                let l = b.art.plan().mass[1] / 2.;
                let o = b.welt([self.zufall.zwischen(-4.5, 4.5), l + self.zufall.zwischen(3., 7.5)]);
                let o = self.karte.nah_ort(o).unwrap_or(o);
                p.extend([Tun::Geh(o), tu(Haltung::Fegen, 9.)]);
                if self.zufall.zahl() < 0.3 {
                    p.push_back(tu(Haltung::Strecken, 3.7));
                }
            }
            Stand::Besiegt if self.fehden.fahne != Some((f.herr, true)) => {
                let (pfahl, davor) = (self.pfahlplatz().0, self.vor_dem_pfahl(0.8));
                m.festlast_nehmen(Some(Festlast::Banner));
                p.extend([
                    Tun::Geh(davor),
                    Tun::Schau(pfahl),
                    akt(Haltung::Haemmern, 9., Akt::Fahne),
                    Tun::Schau(self.bauten[0].tuer()),
                    tu(Haltung::Rufen, 1.6),
                    tu(Haltung::Lachen, 1.84),
                    tu(Haltung::Zeigen, 3.26),
                ]);
            }
            _ => {
                m.festlast_abgeben();
                p.extend([Tun::Geh(self.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            }
        }
    }
    /// His people before our gate, by day: soup, bad songs, and somebody always has something to say to the wall.
    pub(crate) fn feldlager_plan(&mut self, m: &mut Mensch, b: &Bande, p: &mut Plan) {
        if abstand(m.ort, b.start) > 11. && self.zufall.zahl() < 0.8 {
            let w = m.id as f32 * 2.4;
            let o = [b.start[0] + 3.4 * w.sin(), b.start[1] + 3.4 * w.cos()];
            p.extend([Tun::Geh(self.karte.nah_ort(o).unwrap_or(o)), Tun::Schau(b.start)]);
            return;
        }
        let vorn = self.leute.iter().filter(|x| x.rolle == m.rolle && x.id != m.id && abstand(x.ort, b.start) > 11.).count();
        if vorn < 2
            && self.zufall.zahl() < 0.3
            && let Some(t) = self.zieltor(b.start, b).and_then(|t| self.bau(t))
        {
            let ort = t.welt([-2.4 + 1.6 * (m.id % 4) as f32, self.aussen(t) * 11.]);
            if self.karte.gut(ort) {
                p.extend([Tun::Geh(ort), Tun::Schau(t.ort), tu(Haltung::Rufen, 1.6), tu(Haltung::Zeigen, 3.26), tu(Haltung::Rufen, 1.6), tu(Haltung::Lachen, 1.84)]);
                return;
            }
        }
        self.am_lagerfeuer(m, b, p);
    }
}
/// What a captain is worth to his lord. He had hoped for more.
pub const LOESEGELD: i32 = 60;
