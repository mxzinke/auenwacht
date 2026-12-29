//! The lords of the neighbouring valleys. They want something big for a good reason,
//! and what they think of us shows: in banners, in families that come, in robbers that don't.
use crate::bauen::Art;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::vorfall::Sache;
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Herr {
    Kuno,
    Walburga,
    Ambros,
}
impl Herr {
    pub const ALLE: [Herr; 3] = [Herr::Kuno, Herr::Walburga, Herr::Ambros];
    pub fn name(self) -> &'static str {
        ["Graf Kuno", "Frau Walburga", "Abt Ambros"][self as usize]
    }
    /// The same for whoever leads the people.
    pub fn wer(self) -> Wer {
        if self == Herr::Walburga { Wer::Frau } else { Wer::Mann }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ziel {
    /// So many loads on the heap before the castle.
    Waren(Ware, u16),
    /// He comes to visit and expects a feast.
    Fest,
    /// The camp in this territory troubles his road.
    Lager(usize),
    /// He has wagered that we never get this far.
    Burg(Art),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Auftrag {
    pub id: u32,
    pub herr: Herr,
    pub ziel: Ziel,
    /// Which of the reasons he gives.
    pub grund: u8,
    pub taler: i32,
    /// Accepted on this day, and to be done by the end of that one.
    pub seit: u32,
    pub bis: u32,
    pub ort: Ort,
    pub gebracht: u16,
    /// The carter who fetches it, or the lord himself at the feast.
    pub gast: Option<u32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Herren {
    /// What each thinks of us, -3 to 5, and the day of the last good deed.
    pub gunst: [i32; 3],
    pub seit: [u32; 3],
    pub angebot: Option<Auftrag>,
    pub auftrag: Option<Auftrag>,
    naechster: u32,
    letzte: Option<Ware>,
    pub erfuellt: u32,
    /// Families that have heard good things and only wait for a roof.
    pub siedler: u32,
}
/// From this regard on a lord sends people, and from that on he keeps the robbers of his woods at home.
pub const SCHICKT: i32 = 2;
pub const SCHUETZT: i32 = 3;
/// All that a town can still become.
pub const LEUTE_FREI: f32 = 150.;
pub const GUNST_FREI: i32 = 9;
const FUHRE: u16 = 10;

impl Welt {
    /// How many lords keep their robbers in check.
    pub(crate) fn beschuetzt(&self) -> u16 {
        self.herren_da().into_iter().filter(|h| self.herrengunst(*h) >= SCHUETZT).count() as u16
    }
    pub(crate) fn gunst(&mut self, h: Herr, wie: i32) {
        let (i, tag) = (h as usize, self.tag());
        self.herren.seit[i] = tag;
        if self.echte_nachbarn() {
            self.gunst_merken(h, wie);
        } else {
            self.herren.gunst[i] = (self.herren.gunst[i] + wie).clamp(-3, 5);
        }
        if wie > 0 && self.herrengunst(h) >= SCHICKT {
            self.herren.siedler += 1;
        }
    }
    /// A castle that crumbles makes no friends.
    pub(crate) fn gesunken(&mut self) {
        if self.echte_nachbarn() {
            return self.herren_da().into_iter().filter(|h| self.herrengunst(*h) > 0).collect::<Vec<_>>().into_iter().for_each(|h| self.gunst_merken(h, -1));
        }
        for g in &mut self.herren.gunst {
            *g = (*g - 1).max((*g).min(0));
        }
    }
    /// They have seen the tower from their own windows.
    pub(crate) fn herren_staunen(&mut self) {
        self.herren_da().into_iter().for_each(|h| self.gunst(h, 1));
    }
    /// Whoever thinks least of us gets the best place at the parish fair.
    pub(crate) fn nachbar_einladen(&mut self) {
        if self.rang >= Rang::Marktflecken
            && let Some(h) = self.herren_da().into_iter().min_by_key(|h| self.herrengunst(*h)).filter(|h| self.herrengunst(*h) < GUNST_FREI / 3)
        {
            self.gunst(h, 1);
        }
    }
    /// What a lord asks for: something the village can do, and never twice the same in a row.
    fn wunsch_eines_herrn(&mut self) -> Option<Auftrag> {
        let los = self.zufall.unter(1000);
        let n = self.herren.erfuellt;
        // Whoever has not been heard of longest is next.
        let herr = self.herren_da().into_iter().filter(|h| self.herr_kann_zahlen(*h, 0)).min_by_key(|h| (self.herren.seit[*h as usize], (*h as u32 + 3 - n % 3) % 3))?;
        let lager = self.land.gebiete.iter().position(|g| !g.eigen && g.lager.is_some());
        // Not without spears in their hands.
        let wachen = (self.dorf().filter(|m| self.ist_wache(m)).count() as u32).min(self.bestand(Waffen));
        let burg = self.burg_naechstes();
        let wein = self.bestand(Wein) > 0 || self.bestand(Bier) >= 6;
        let ziel = match (los % 5, lager, burg) {
            (0, Some(g), _) if wachen >= 6 => Ziel::Lager(g),
            (1, _, Some(a)) if self.burg_platz().is_some() => Ziel::Burg(a),
            (2, ..) if wein => Ziel::Fest,
            _ => {
                let kann: Vec<Ware> = [Bretter, Stein, Brot, Fisch, Bier, Salzfisch, Werkzeug, Korn, Brennholz]
                    .into_iter()
                    // Only what lies there beyond our own supper: nobody waits six days for a heap that never grows.
                    .filter(|&w| self.bestand(w) as usize >= self.bleibt(w) + 6)
                    .filter(|&w| self.herren.letzte != Some(w))
                    // They ask for wood when they freeze, from late autumn on, and only where the biggest wish leaves our own fires alone.
                    .filter(|&w| w != Brennholz || self.im_jahr() >= crate::kalender::am(10, 10) && self.holz_fehlt() + 36 <= 0)
                    .collect();
                let w = *kann.get(los / 5 % kann.len().max(1))?;
                self.herren.letzte = Some(w);
                let wert = 50 + 6 * n.min(12) as i32 + if self.rang >= Rang::Stadt { 25 } else { 0 };
                Ziel::Waren(w, (wert / w.wert()).clamp(8, 36) as u16 / 2 * 2)
            }
        };
        let (taler, frist) = match ziel {
            Ziel::Waren(w, n) => (w.wert() * n as i32 * 5 / 4, 6),
            Ziel::Fest => (12, 4),
            Ziel::Lager(_) => (50, 8),
            Ziel::Burg(_) => (40, 14),
        };
        if !self.herr_kann_zahlen(herr, taler) {
            return None;
        }
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let ort = [-6., 6., -8., 8., -4.].map(|x| b.welt([x, l + 6.5])).into_iter().find(|o| self.karte_frei(*o)).unwrap_or(b.tuer());
        self.naechste += 1;
        let tag = self.tag();
        Some(Auftrag { id: self.naechste, herr, ziel, grund: (los / 50 % 3) as u8, taler, seit: tag, bis: tag + frist, ort, gebracht: 0, gast: None })
    }
    pub(crate) fn herren_stunde(&mut self, h: u32) {
        let tag = self.tag();
        // Regard wants to be kept up: after a year without a good deed it fades.
        if h == 6 && !self.echte_nachbarn() {
            for i in 0..3 {
                if self.herren.gunst[i] > 0 && tag >= self.herren.seit[i] + crate::kalender::JAHR {
                    self.herren.gunst[i] -= 1;
                    self.herren.seit[i] = tag;
                }
            }
        }
        if (8..14).contains(&h)
            && self.rang >= Rang::Marktflecken
            && !self.ohne_vorfaelle
            && self.herren.auftrag.is_none()
            && self.vorfall.is_none()
            && self.banden.iter().all(|b| b.lager.is_some())
            && self.fest <= 0.
        {
            if self.herren.naechster == 0 {
                self.herren.naechster = tag + 1;
            }
            if tag >= self.herren.naechster {
                self.herold();
            }
        }
        if h == 21
            && let Some(a) = self.herren.auftrag.clone().filter(|a| tag >= a.bis && a.gast.is_none())
        {
            // Half a heap is better than none, but nobody sings about it.
            let halb = a.taler * a.gebracht as i32 / (2 * a.menge().max(1)) as i32;
            self.bucht(crate::kasse::Posten::Herren, halb);
            self.herr_zahlt(a.herr, halb, None);
            self.auftrag_aus(a, 0);
        }
    }
    /// His messenger sets out.
    pub fn herold(&mut self) -> bool {
        let Some(a) = self.wunsch_eines_herrn() else { return false };
        self.herren.angebot = Some(a);
        self.herren.naechster = self.tag() + 2;
        self.beginne(Sache::Herold)
    }
    /// The answer at the gate: yes, no, or yes for more money.
    pub(crate) fn herold_antwort(&mut self, k: u8) -> i32 {
        let Some(mut a) = self.herren.angebot.take() else { return 0 };
        self.herren.naechster = self.tag() + 4;
        if k == 1 {
            self.herren.seit[a.herr as usize] = self.tag();
            return 0;
        }
        if k == 2 {
            if self.zufall.zahl() < 0.5 {
                self.gunst(a.herr, -1);
                return 3;
            }
            a.taler = a.taler * 3 / 2;
        }
        if matches!(a.ziel, Ziel::Waren(..)) {
            a.ort = self.legeplatz(a.ort);
        }
        self.herren.auftrag = Some(a);
        1 + (k == 2) as i32
    }
    /// It is over, well or badly.
    fn auftrag_aus(&mut self, a: Auftrag, wie: i32) {
        self.herren.auftrag = None;
        // A good name travels fast, and the next one is soon at the gate. After a failure they talk first.
        self.herren.naechster = self.tag() + if wie > 0 { 1 } else { 3 } + self.zufall.unter(3) as u32;
        let mehr = if matches!(a.ziel, Ziel::Waren(..)) { 1 } else { 2 };
        self.gunst(a.herr, if wie > 0 { mehr } else { -1 });
        if wie > 0 {
            self.bucht(crate::kasse::Posten::Herren, a.taler);
            self.herr_zahlt(a.herr, a.taler, if let Ziel::Waren(w, n) = a.ziel { Some((w, n)) } else { None });
            self.herren.erfuellt += 1;
            for h in &mut self.haushalte {
                h.dank = (h.dank + 0.15).min(1.);
            }
        }
        self.anlass();
        let was = match self.herrschaft(a.herr as u8) {
            Some(h) => Was::Herrschaft(h.nr, h.name.clone(), crate::herrschaft::Kunde::Auftrag(wie > 0)),
            None => Was::Auftrag(a.herr, wie),
        };
        self.melde(was, a.ort);
    }
    /// Once a second: is it done, and who comes for it?
    pub(crate) fn herren_sekunde(&mut self) {
        let Some(a) = self.herren.auftrag.clone() else { return };
        let gast = a.gast.and_then(|id| self.wer(id)).map(|m| (m.id, abstand(m.ort, a.ort), m.haltung, m.seit));
        match a.ziel {
            Ziel::Waren(w, n) if a.gebracht >= n => match gast {
                None if (7. ..17.).contains(&self.stunde()) => {
                    let id = self.gast_kommt("Fuhrmann", Wer::Mann, 200, Fuhre::Karre);
                    self.herren.auftrag.as_mut().unwrap().gast = Some(id);
                }
                Some((id, weit, Haltung::Heben, seit)) if weit < 3.2 && seit > 6. => {
                    // One cart takes what fits, the rest goes with those who help him push.
                    let k = n.min(FUHRE);
                    self.buch.rein[w as usize] += k as i64;
                    if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
                        m.traegt = Some((w, k));
                        m.plan.clear();
                    }
                    self.auftrag_aus(a, 1);
                }
                _ => {}
            },
            Ziel::Waren(..) => {}
            Ziel::Fest => {
                let feiert = self.fest > 0. && self.geschichte.letztes_fest >= a.seit;
                if feiert && a.gast.is_none() {
                    let id = self.gast_kommt(&self.herr_name(a.herr), self.herr_wer(a.herr), self.herr_gesicht(a.herr), Fuhre::Hand);
                    self.herren.auftrag.as_mut().unwrap().gast = Some(id);
                } else if a.gast.is_some() && !feiert {
                    self.auftrag_aus(a, 1);
                }
            }
            Ziel::Lager(g) => {
                if self.land.gebiete.get(g).is_none_or(|g| g.lager.is_none()) {
                    self.auftrag_aus(a, 1);
                }
            }
            Ziel::Burg(art) => {
                let stufe = Art::BURG.iter().position(|b| *b == art).unwrap_or(0);
                if self.bauten[0].stufe as usize > stufe {
                    self.auftrag_aus(a, 1);
                }
            }
        }
    }
    fn gast_kommt(&mut self, name: &str, wer: Wer, gesicht: u8, fuhre: Fuhre) -> u32 {
        let von = self.eingang();
        let id = self.mensch(name, wer, 0, Rolle::Fremder, von, gesicht);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            m.fuhre = fuhre;
        }
        id
    }
    /// A tower can go up beside or even over the promised heap between the herald and the last delivery.
    /// Both the bearer and the carter stand on open ground within reach of the same heap.
    pub(crate) fn am_auftrag(&self, ort: Ort, winkel: f32, radius: f32) -> Ort {
        (0..12)
            .map(|k| winkel + k as f32 * std::f32::consts::TAU / 12.)
            .map(|w| [ort[0] + radius * w.sin(), ort[1] + radius * w.cos()])
            .find(|&o| self.karte.frei(o) && !self.bauten.iter().any(|b| !b.art.offen() && b.drin(o, 0.1)))
            .or_else(|| self.karte.nah_ort(ort))
            .unwrap_or(ort)
    }

    /// What the carter does, or the lord at our feast.
    pub(crate) fn herrengast_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(a) = self.herren.auftrag.as_ref().filter(|a| a.gast == Some(m.id)).cloned() else { return false };
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if matches!(a.ziel, Ziel::Waren(..)) {
            let w = self.zufall.zwischen(0., 6.28);
            if abstand(m.ort, a.ort) > 3. {
                p.push_back(Tun::Geh(self.am_auftrag(a.ort, w, 1.9)));
            }
            p.extend([Tun::Schau(a.ort), tu(Haltung::Heben, 8.)]);
            return true;
        }
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        // Where everybody is, close to the middle.
        let (ort, hin) = self.feiert().map_or((b.welt([1.4, l + 5.]), b.welt([1.4, l + 16.])), |f| ([f.ort[0] + 1.9, f.ort[1] - 1.1], f.ort));
        if abstand(m.ort, ort) > 0.8 {
            p.extend([Tun::Geh(ort), Tun::Schau(hin), tu(Haltung::Verbeugen, 2.4)]);
        }
        p.push_back([tu(Haltung::Trinken, 7.), tu(Haltung::Lachen, 1.84), tu(Haltung::Reden, 6.), tu(Haltung::Winken, 2.)][self.zufall.unter(4)].clone());
        true
    }
    /// What we keep of a ware for ourselves, whoever asks for it.
    fn bleibt(&self, w: Ware) -> usize {
        self.haushalte.len() * if w == Brennholz { 6 } else { w.essbar() as usize } / 2
    }
    /// Free hands carry to the heap what was promised. Our own supper and firewood stay.
    pub(crate) fn auftrag_traegt(&mut self, p: &mut VecDeque<Tun>) -> bool {
        let Some(a) = self.herren.auftrag.as_ref() else { return false };
        let Ziel::Waren(w, n) = a.ziel else { return false };
        let (id, ort) = (a.id, a.ort);
        let gehen: u16 = self.leute.iter().flat_map(|m| &m.plan).map(|t| if let Tun::Tu(_, _, Wirkung::Uebergabe(i, k)) = t { if *i == id { *k } else { 0 } } else { 0 }).sum();
        let fehlt = n.saturating_sub(a.gebracht + gehen);
        if fehlt == 0 || self.bestand(w) as usize <= self.bleibt(w) {
            return false;
        }
        let Some((s, von, da)) = self.quelle(ort, w, 1, None) else { return false };
        let k = da.min(w.last()).min(fehlt);
        self.hole(p, s, von, w, k);
        let r = self.zufall.zwischen(0., 6.28);
        p.push_back(Tun::Geh(self.am_auftrag(ort, r, 1.7)));
        p.push_back(Tun::Schau(ort));
        p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(id, k)));
        true
    }
    /// The last goals: the whole castle, the whole valley, three good neighbours, a full town.
    pub(crate) fn freie_stadt(&mut self) {
        if self.rang == Rang::Stadt && self.geschichte.frei == 0 && self.bedingungen().iter().all(|b| b.ist >= b.soll) {
            self.geschichte.frei = self.tag() + 1;
            self.feste_feiern(crate::fest::Anlass::Rang);
            let ort = self.bauten[0].tuer();
            self.melde(Was::Frei, ort);
        }
    }
}
impl Auftrag {
    pub fn menge(&self) -> u16 {
        if let Ziel::Waren(_, n) = self.ziel { n } else { 0 }
    }
}

#[test]
fn dauerlauf_bier_fuer_walburga_neben_dem_wachturm() {
    let mut w = Welt::neu(1);
    let ort = [22., 24.];
    let id = w.stelle_hin(Art::Wachturm, ort, 0.5117764);
    w.nach_dem_laden();
    let turm = w.bau(id).unwrap();
    let stapel = [ort[0] + 0.932, ort[1] - 1.131];
    assert!(turm.drin(stapel, 0.));
    for r in [1.7, 1.9] {
        for k in 0..24 {
            let o = w.am_auftrag(stapel, k as f32 * 0.26, r);
            assert!(w.karte.frei(o) && !turm.drin(o, 0.) && abstand(o, stapel) < 3.2, "{o:?}");
        }
    }
}
