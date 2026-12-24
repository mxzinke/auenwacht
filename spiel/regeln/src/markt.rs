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
    pub fn bringt(self) -> &'static [(Ware, u16)] {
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
/// A stall of our own people on market day.
#[derive(Clone, Serialize, Deserialize)]
pub struct Stand {
    pub ware: Ware,
    pub platz: Ort,
    pub blick: Ort,
    pub wer: Option<u32>,
    pub da: bool,
}
/// Where the road comes into the valley.
pub(crate) const STRASSE: Ort = [-34., 74.];
/// What the corn dealer lends in winter and what he wants back.
pub const LEIHE: (u16, u16) = (10, 12);
/// From this hour the square is cleared.
const SCHLUSS: f32 = 16.4;
impl crate::bauen::Bau {
    /// The one of the six places on the square that is left for the stage, farthest from the road.
    pub(crate) fn buehnenseite(&self) -> usize {
        let fern = |k: &usize| {
            let (s, c) = (*k as f32 * 1.047 + 0.6).sin_cos();
            crate::abstand(self.welt([5.8 * s, 5.8 * c]), STRASSE)
        };
        (0..6).max_by(|a, b| fern(a).total_cmp(&fern(b))).unwrap_or(0)
    }
    /// A spot on the square, turned so many radians from the stage and so far from the well.
    pub fn neben_buehne(&self, w: f32, r: f32) -> Ort {
        let w = self.buehnenseite() as f32 * 1.047 + 0.6 + w;
        self.welt([r * w.sin(), r * w.cos()])
    }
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
        (w.wert() + 1 + self.saison(w) - if h.gast == Kraemer { 0 } else { h.gehandelt[w as usize].min(0) / self.stufe() }).max(1)
    }
    /// Thalers for the next load sold to him.
    pub fn erloes(&self, h: &Haendler, w: Ware) -> i32 {
        let mehr = if self.gesucht == Some((h.gast, w, self.tag())) { crate::nacht::DRINGEND } else { 0 };
        (w.wert() + mehr + self.saison(w) - if h.gast == Kraemer { 0 } else { h.gehandelt[w as usize].max(0) / self.stufe() }).max(0)
    }
    /// A good somebody here today would buy and the notch gives free.
    pub(crate) fn fuer_den_markt(&self, w: Ware) -> bool {
        if w == Korn && self.zahltag() {
            return true;
        }
        self.kerben[w as usize].is_some_and(|k| {
            let da: u32 = self.bestand(w) + self.bau(self.marktort()).filter(|b| b.art == Marktplatz).map_or(0, |b| b.lager[w] as u32);
            da > k as u32
        }) && (6. ..17.).contains(&self.stunde())
            && self.haendler.iter().any(|h| h.gast.will().contains(&w) && self.erloes(h, w) > 0)
    }
    /// Who comes on this market day, as things stand now.
    pub fn gaeste(&self, tag: u32) -> Vec<Gast> {
        if !self.bauten.iter().any(|b| b.art == Marktplatz && b.fertig()) {
            return vec![Kraemer];
        }
        if tag % 16 == 11 {
            return vec![Salzfuhrmann, Tuchhaendlerin, Kornhaendler];
        }
        let alle = [Kornhaendler, Kraemer, Salzfuhrmann, Tuchhaendlerin];
        let n = if self.rang >= crate::wunsch::Rang::Marktflecken { 3 } else { 2 };
        let mut v: Vec<Gast> = (0..n).map(|k| alle[((tag / 4) as usize + k) % 4]).collect();
        // In winter corn is what he does best business with.
        if tag / crate::JAHRESZEIT % 4 == 3 && !v.contains(&Kornhaendler) {
            v[0] = Kornhaendler;
        }
        v
    }
    pub(crate) fn markt_stunde(&mut self, h: u32) {
        if h == 7 && self.markttag() {
            let gaeste = self.gaeste(self.tag());
            for (k, g) in gaeste.into_iter().enumerate() {
                self.kommen(g, k);
            }
        }
        if h == 7 && self.markttag() {
            self.staende_vergeben();
        }
        if h == 18 {
            self.staende.clear();
        }
        if h == 16 && self.jahrmarkt() && self.haendler.len() > 1 {
            self.feste_feiern(7.);
        }
    }
    /// What we have plenty of is sold by our own people.
    fn staende_vergeben(&mut self) {
        self.staende.clear();
        let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) else { return };
        // Plenty is good, a short way and light loads are better.
        let mut gut: Vec<(i32, Ware)> = [Fisch, Brot, Kohl, Bier, Tuch, Werkzeug, Salzfisch]
            .into_iter()
            .filter(|&w| self.bestand(w) >= 6)
            .filter_map(|w| self.quelle(b.ort, w, 1, Some(b.id)).map(|q| (self.bestand(w).min(24) as i32 + 4 * w.last() as i32 - (0.6 * crate::abstand(q.1, b.ort)) as i32, w)))
            .collect();
        gut.sort_by_key(|x| std::cmp::Reverse(x.0));
        let n = 1 + (self.rang >= crate::wunsch::Rang::Marktflecken) as usize + self.jahrmarkt() as usize;
        let frei = self.budenplaetze(b).into_iter().filter(|p| self.haendler.iter().all(|h| crate::abstand(h.platz, *p) > 2.));
        let neu = gut.into_iter().take(n).zip(frei).map(|((_, ware), platz)| Stand { ware, platz, blick: b.ort, wer: None, da: false });
        self.staende = neu.collect();
    }
    /// Six places round the square, first those with room for a wagon behind and on the side one arrives from.
    fn budenplaetze(&self, b: &crate::bauen::Bau) -> Vec<Ort> {
        let von = self.eingang();
        let buehne = b.buehnenseite();
        let mut v: Vec<(bool, Ort)> = (0..6)
            .filter(|k| *k != buehne)
            .map(|k| {
                let (s, c) = (k as f32 * 1.047 + 0.6).sin_cos();
                (![5., 6.5].iter().all(|r| self.karte_frei(b.welt([(5.8 + r) * s, (5.8 + r) * c]))), b.welt([5.8 * s, 5.8 * c]))
            })
            .collect();
        v.sort_by(|x, y| x.0.cmp(&y.0).then(crate::abstand(x.1, von).total_cmp(&crate::abstand(y.1, von))));
        v.into_iter().map(|x| x.1).collect()
    }
    /// One brings the goods, puts up the stall, sells and clears it away again.
    pub(crate) fn stand_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let h = self.stunde();
        let meiner = self.staende.iter().position(|s| s.wer == Some(m.id));
        let Some(i) = meiner.or_else(|| {
            let frei = m.wer != Wer::Kind && m.arbeit.is_none() && (7. ..11.).contains(&h);
            let i = self.staende.iter().position(|s| frei && s.wer.is_none())?;
            // Whoever is far off leaves it to a neighbour, but not for ever.
            (h > 8. || crate::abstand(m.ort, self.staende[i].platz) < 30.).then_some(i)
        }) else {
            return false;
        };
        let Some(markt) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).cloned() else { return false };
        self.staende[i].wer = Some(m.id);
        let Stand { ware, platz, blick, da, .. } = self.staende[i].clone();
        let liegt = markt.lager[ware];
        let quelle = self.quelle(markt.ort, ware, 1, Some(markt.id)).filter(|_| h < SCHLUSS - 1.5 && markt.frei() > 4);
        let kommt = self.kommt(markt.id, ware);
        if h >= SCHLUSS || liegt + kommt == 0 && (quelle.is_none() || da && h > 14.) {
            if da {
                self.staende[i].da = false;
                p.push_back(Tun::Tu(Haltung::Heben, 8., Wirkung::Nichts));
                return true;
            }
            self.staende.remove(i);
            return false;
        }
        if liegt + kommt < if da { 1 } else { 4.min(2 * ware.last()) } {
            if let Some((s, q, n)) = quelle {
                let n = n.min(ware.last());
                self.hole(p, s, q, ware, n);
                p.push_back(Tun::Geh(platz));
                p.push_back(Tun::Schau(blick));
                p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Gib(crate::welt::Stelle::Bau(markt.id), ware, n)));
                return true;
            }
        }
        if crate::abstand(m.ort, platz) > 0.3 {
            p.push_back(Tun::Geh(platz));
        }
        p.push_back(Tun::Schau(blick));
        if da {
            let was = [Haltung::Verkaufen, Haltung::Verkaufen, Haltung::Rufen][self.zufall.unter(3)];
            p.push_back(Tun::Tu(was, 9., Wirkung::Nichts));
        } else if crate::abstand(m.ort, platz) < 0.5 {
            self.staende[i].da = true;
            p.push_back(Tun::Tu(Haltung::Haemmern, 9., Wirkung::Nichts));
        }
        true
    }
    // Three wagons can arrive together. Prepare one approach per tick.
    pub(crate) fn markt_vorbereiten(&mut self, takt: u64) {
        let tag = crate::TAG as u64 * 10;
        let k = (takt % tag).wrapping_sub(7 * tag / 24 - 3) as usize;
        if k >= 3 || !self.markttag() || k >= self.gaeste(self.tag()).len() {
            return;
        }
        let (platz, blick) = self.standort(k);
        let von = self.eingang();
        if let Some(Tun::Geh(ziel)) = self.anfahrt(von, platz, blick).front() {
            self.karte.vormerken(von, *ziel);
        }
    }
    fn anfahrt(&self, von: Ort, o: Ort, c: Ort) -> VecDeque<Tun> {
        // In from the rim, so that ox and wagon stand behind the stall.
        let mut p = VecDeque::new();
        let l = crate::abstand(o, c).max(0.1);
        let d = [(o[0] - c[0]) / l, (o[1] - c[1]) / l];
        if let Some(a) = [6.5, 5., 3.5].into_iter().map(|r| [o[0] + d[0] * r, o[1] + d[1] * r]).find(|a| self.karte_frei(*a)) {
            // Coming across the square he takes the bend round the side: a wagon does not turn on the spot.
            let e = [von[0] - c[0], von[1] - c[1]];
            if e[0] * d[0] + e[1] * d[1] < l {
                let seite = |v: f32| {
                    let (s, k) = v.sin_cos();
                    [c[0] + 11.2 * (d[0] * k + d[1] * s), c[1] + 11.2 * (d[1] * k - d[0] * s)]
                };
                let naeher = |a: &Ort, b: &Ort| crate::abstand(*a, von).total_cmp(&crate::abstand(*b, von));
                if let Some(s) = [0.9, -0.9].map(seite).into_iter().filter(|s| self.karte_frei(*s)).min_by(naeher) {
                    p.push_back(Tun::Geh(s));
                }
            }
            p.push_back(Tun::Geh(a));
        }
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(c));
        p
    }
    fn standort(&self, k: usize) -> (Ort, Ort) {
        let b = self.bau(self.marktort()).unwrap();
        if b.art == Marktplatz { (self.budenplaetze(b)[k], b.ort) } else { (b.welt([5.5, 19.]), b.welt([0., 17.])) }
    }
    fn kommen(&mut self, gast: Gast, k: usize) {
        self.naechste += 1;
        let id = self.naechste;
        let (platz, blick) = self.standort(k);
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
                // The stall comes down before the ox pulls.
                p.push_back(Tun::Tu(Haltung::Heben, 8., Wirkung::Nichts));
                return p;
            }
            let z = self.eingang();
            self.haendler.remove(i);
            p.push_back(Tun::Geh(z));
            return p;
        }
        if !self.haendler[i].da {
            if crate::abstand(m.ort, self.haendler[i].platz) > 2. {
                return self.anfahrt(m.ort, self.haendler[i].platz, self.haendler[i].blick);
            }
            self.haendler[i].da = true;
            p.push_back(Tun::Tu(Haltung::Haemmern, 9., Wirkung::Nichts));
            return p;
        }
        self.kaufen_lassen(i);
        let was = [Haltung::Reden, Haltung::Verkaufen, Haltung::Verkaufen, Haltung::Rufen][self.zufall.unter(4)];
        p.push_back(Tun::Tu(was, 9., Wirkung::Nichts));
        p
    }
    /// He takes what the notches give free, one load after the other.
    fn kaufen_lassen(&mut self, i: usize) {
        let ort = self.marktort();
        if self.haendler[i].gast == Kornhaendler && self.zahltag() {
            if self.bau(ort).is_some_and(|b| self.uebrig(b, Korn) > 0) {
                self.bau_mut(ort).unwrap().lager[Korn] -= 1;
                self.verbrauche(Korn, 1);
                self.haendler[i].wagen[Korn] += 1;
                self.schuld -= 1;
            }
            return;
        }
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
    /// Is the corn dealer here to fetch what he lent?
    fn zahltag(&self) -> bool {
        self.schuld > 0 && self.jahrmarkt() && self.haendler.iter().any(|h| h.gast == Kornhaendler)
    }
    /// Once a winter he lends when the stores run low.
    pub fn leiht(&self, h: &Haendler) -> bool {
        let essen: u32 = Ware::ESSEN.iter().map(|&w| self.bestand(w)).sum::<u32>() + self.bestand(Korn);
        let jahr = self.tag() / 16;
        h.gast == Kornhaendler && h.da && self.jahreszeit() == 3 && self.schuld == 0 && self.geliehen != Some(jahr) && essen < 4 * self.haushalte.len() as u32
    }
    pub(crate) fn leihen(&mut self, id: u32) -> bool {
        let Some(i) = self.haendler.iter().position(|h| h.id == id && self.leiht(h)) else { return false };
        let ort = self.marktort();
        let n = LEIHE.0.min(self.haendler[i].wagen[Korn]).min(self.bau(ort).unwrap().frei());
        if n == 0 {
            return false;
        }
        self.haendler[i].wagen[Korn] -= n;
        self.bau_mut(ort).unwrap().lager[Korn] += n;
        self.buch.rein[Korn as usize] += n as i64;
        self.schuld = n * LEIHE.1 / LEIHE.0;
        self.geliehen = Some(self.tag() / 16);
        true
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
        let ziel = self.bau(ort).unwrap();
        // Our own stalls are kept filled, so nobody has to leave theirs.
        for w in self.staende.iter().filter(|s| s.da).map(|s| s.ware) {
            if ziel.lager[w] + self.kommt(ort, w) < 4 && ziel.frei() > 4 {
                if let Some((s, q, n)) = self.quelle(ziel.ort, w, 1, Some(ort)) {
                    let n = n.min(w.last());
                    self.hole(p, s, q, w, n);
                    self.bringe(p, ort, w, n);
                    return true;
                }
            }
        }
        for w in Ware::ALLE {
            if !self.fuer_den_markt(w) || ziel.lager[w] + self.kommt(ort, w) >= 6 || ziel.frei() < 4 {
                continue;
            }
            let k = if w == Korn && self.zahltag() { 0 } else { self.kerben[w as usize].unwrap() as u32 };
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
