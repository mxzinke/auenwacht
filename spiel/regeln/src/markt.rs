//! Every fourth day somebody comes with a wagon.
use crate::bauen::Art::*;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::{Ort, Vorrat, WAREN, Ware, Ware::*, Welt};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Gast {
    Kraemer,
    Salzfuhrmann,
    Tuchhaendlerin,
    Kornhaendler,
}
use Gast::*;
impl Gast {
    pub fn name(self) -> &'static str {
        ["Krämer Pfiffig", "Salzfuhrmann Gröbel", "Tuchhändlerin Seidel", "Kornhändler Jammer"][self as usize]
    }
    fn bringt(self) -> &'static [(Ware, u16)] {
        match self {
            Kraemer => &[(Eisen, 6), (Werkzeug, 4), (Kohl, 12), (Salz, 2)],
            Salzfuhrmann => &[(Salz, 12), (Eisen, 10), (Stein, 10)],
            Tuchhaendlerin => &[(Tuch, 12), (Wein, 6), (Waffen, 4)],
            Kornhaendler => &[(Korn, 24), (Mehl, 8), (Kohl, 16)],
        }
    }
    pub fn will(self) -> &'static [Ware] {
        match self {
            Kraemer => &[Bretter, Brennholz, Fisch, Stamm],
            Salzfuhrmann => &[Bretter, Bier, Brot, Kohle],
            Tuchhaendlerin => &[Wolle, Salzfisch, Bretter],
            Kornhaendler => &[Korn, Werkzeug, Bier, Fisch],
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Haendler {
    pub id: u32,
    pub gast: Gast,
    pub wagen: Vorrat,
    pub taler: i32,
    /// Loads sold to him less loads bought, for the price.
    pub gehandelt: [i32; WAREN],
    pub platz: Ort,
    pub blick: Ort,
    pub da: bool,
}
impl Welt {
    /// Where trade happens: the market, or the gate as long as there is none.
    pub fn marktort(&self) -> u32 {
        self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).unwrap_or(&self.bauten[0]).id
    }
    pub fn jahrmarkt(&self) -> bool {
        self.tag() % 16 == 11
    }
    /// What everybody has costs less, what is short costs more.
    fn saison(&self, w: Ware) -> i32 {
        match (w, self.jahreszeit()) {
            (Korn | Kohl, 2) | (Wolle, 0) | (Brennholz, 1) => -1,
            (Korn | Kohl | Fisch, 3 | 0) | (Brennholz, 3) => 1,
            _ => 0,
        }
    }
    fn stufe(&self) -> i32 {
        if self.jahrmarkt() { 8 } else { 4 }
    }
    /// Thalers for the next load bought from him.
    pub fn kaufpreis(&self, h: &Haendler, w: Ware) -> i32 {
        (w.wert() + 1 + self.saison(w) - h.gehandelt[w as usize].min(0) / self.stufe()).max(1)
    }
    /// Thalers for the next load sold to him.
    pub fn erloes(&self, h: &Haendler, w: Ware) -> i32 {
        (w.wert() + self.saison(w) - h.gehandelt[w as usize].max(0) / self.stufe()).max(0)
    }
    /// A good somebody here today would buy and the notch gives free.
    pub(crate) fn fuer_den_markt(&self, w: Ware) -> bool {
        self.kerben[w as usize].is_some_and(|k| {
            let da: u32 = self.bestand(w) + self.bau(self.marktort()).filter(|b| b.art == Marktplatz).map_or(0, |b| b.lager[w] as u32);
            da > k as u32
        }) && (6. ..17.).contains(&self.stunde())
            && self.haendler.iter().any(|h| h.gast.will().contains(&w) && self.erloes(h, w) > 0)
    }
    pub(crate) fn markt_stunde(&mut self, h: u32) {
        if h == 7 && self.markttag() {
            let markt = self.bauten.iter().any(|b| b.art == Marktplatz && b.fertig());
            let runde = self.tag() / 4;
            let gaeste: Vec<Gast> = if !markt {
                vec![Kraemer]
            } else if self.jahrmarkt() {
                vec![Salzfuhrmann, Tuchhaendlerin, Kornhaendler]
            } else {
                let alle = [Kornhaendler, Kraemer, Salzfuhrmann, Tuchhaendlerin];
                let n = if self.rang >= crate::wunsch::Rang::Marktflecken { 3 } else { 2 };
                (0..n).map(|k| alle[(runde as usize + k) % 4]).collect()
            };
            for (k, g) in gaeste.into_iter().enumerate() {
                self.kommen(g, k);
            }
        }
        if h == 16 && self.jahrmarkt() && self.haendler.len() > 1 {
            self.feste_feiern(7.);
        }
    }
    fn kommen(&mut self, gast: Gast, k: usize) {
        self.naechste += 1;
        let id = self.naechste;
        let b = self.bau(self.marktort()).unwrap();
        let (platz, blick) = if b.art == Marktplatz {
            let w = k as f32 * 2.1 + 0.6;
            (b.welt([5.6 * w.sin(), 5.6 * w.cos()]), b.ort)
        } else {
            (b.welt([5.5, 19.]), b.welt([0., 17.]))
        };
        let mut wagen = Vorrat::von(gast.bringt());
        // No two wagons are the same.
        for w in Ware::ALLE {
            wagen[w] = (wagen[w] as f32 * self.zufall.zwischen(0.6, 1.25)).round() as u16 * if self.jahrmarkt() { 2 } else { 1 };
        }
        let ort = self.eingang();
        self.haendler.push(Haendler { id, gast, wagen, taler: 60 + 20 * self.rang as i32, gehandelt: [0; WAREN], platz, blick, da: false });
        let wer = if gast == Tuchhaendlerin { Wer::Frau } else { Wer::Mann };
        let m = self.mensch(gast.name(), wer, 0, Rolle::Haendler(id), ort, 200 + gast as u8);
        if let Some(m) = self.leute.iter_mut().find(|x| x.id == m) {
            m.fuhre = crate::leute::Fuhre::Ochse;
        }
        self.melde(Was::Haendler(gast.name().into()), ort);
    }
    pub(crate) fn haendler_plan(&mut self, m: &Mensch, id: u32) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let h = self.stunde();
        let Some(i) = self.haendler.iter().position(|x| x.id == id) else {
            p.push_back(Tun::Tu(Haltung::Winken, 2., Wirkung::Fort));
            return p;
        };
        let bis = if self.jahrmarkt() { 21.5 } else { 17. };
        if h >= bis || h < 5. {
            if self.haendler[i].da {
                self.haendler[i].da = false;
                let n = self.haendler[i].gast.name().to_string();
                self.melde(Was::HaendlerWeg(n), m.ort);
            }
            let z = self.eingang();
            self.haendler.remove(i);
            p.push_back(Tun::Geh(z));
            return p;
        }
        if !self.haendler[i].da {
            if crate::abstand(m.ort, self.haendler[i].platz) > 2. {
                p.push_back(Tun::Geh(self.haendler[i].platz));
                p.push_back(Tun::Schau(self.haendler[i].blick));
                return p;
            }
            self.haendler[i].da = true;
        }
        self.kaufen_lassen(i);
        let was = [Haltung::Reden, Haltung::Verkaufen, Haltung::Verkaufen, Haltung::Rufen][self.zufall.unter(4)];
        p.push_back(Tun::Tu(was, 9., Wirkung::Nichts));
        p
    }
    /// He takes what the notches give free, one load after the other.
    fn kaufen_lassen(&mut self, i: usize) {
        let ort = self.marktort();
        for &w in self.haendler[i].gast.will() {
            let preis = self.erloes(&self.haendler[i], w);
            let b = self.bau(ort).unwrap();
            if preis <= 0 || preis > self.haendler[i].taler || self.uebrig(b, w) == 0 {
                continue;
            }
            let ueber = self.kerben[w as usize].is_some_and(|k| self.bestand(w) + if b.art == Marktplatz { b.lager[w] as u32 } else { 0 } > k as u32);
            if ueber {
                self.verkaufe(i, w);
                return;
            }
        }
    }
    fn verkaufe(&mut self, i: usize, w: Ware) {
        let ort = self.marktort();
        let preis = self.erloes(&self.haendler[i], w);
        self.bau_mut(ort).unwrap().lager[w] -= 1;
        self.verbrauche(w, 1);
        let h = &mut self.haendler[i];
        h.wagen[w] += 1;
        h.gehandelt[w as usize] += 1;
        h.taler -= preis;
        self.taler += preis;
        let platz = self.haendler[i].platz;
        self.melde(Was::Verkauf(w, 1, preis), platz);
    }
    pub(crate) fn kaufe(&mut self, id: u32, w: Ware) -> bool {
        let Some(i) = self.haendler.iter().position(|h| h.id == id && h.da) else { return false };
        let preis = self.kaufpreis(&self.haendler[i], w);
        let ort = self.marktort();
        if self.haendler[i].wagen[w] == 0 || self.taler < preis || self.bau(ort).unwrap().frei() == 0 {
            return false;
        }
        let h = &mut self.haendler[i];
        h.wagen[w] -= 1;
        h.gehandelt[w as usize] -= 1;
        h.taler += preis;
        self.taler -= preis;
        self.bau_mut(ort).unwrap().lager[w] += 1;
        self.buch.rein[w as usize] += 1;
        true
    }
    /// Carries to the stalls what may be sold.
    pub(crate) fn markt_plan(&mut self, _m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !self.markttag() || self.haendler.is_empty() || self.stunde() > 15.5 {
            return false;
        }
        let ort = self.marktort();
        let ziel = self.bau(ort).unwrap().clone();
        for w in Ware::ALLE {
            if !self.fuer_den_markt(w) || ziel.lager[w] + self.kommt(ort, w) >= 6 || ziel.frei() < 4 {
                continue;
            }
            let k = self.kerben[w as usize].unwrap() as u32;
            let andere = self.bestand(w) - if ziel.art == Marktplatz { 0 } else { ziel.lager[w] as u32 };
            let da = self.bestand(w) + if ziel.art == Marktplatz { ziel.lager[w] as u32 } else { 0 };
            if andere == 0 || da <= k {
                continue;
            }
            if let Some((s, q, n)) = self.quelle(ziel.ort, w, 1, Some(ort)) {
                let n = n.min(w.last()).min((da - k) as u16);
                self.hole(p, s, q, w, n);
                self.bringe(p, ort, w, n);
                return true;
            }
        }
        false
    }
}
