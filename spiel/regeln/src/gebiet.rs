//! What lies in the ground, and how new land becomes ours.
use crate::land::{BURG, rauschen};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::welt::Was;
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug, Serialize, Deserialize)]
pub enum Wissen {
    Vielleicht,
    Wahrscheinlich,
    Sicher,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Ader {
    pub ort: Ort,
    pub was: Ware,
    pub menge: u16,
    pub wissen: Wissen,
    /// The prospector is to go there.
    pub auftrag: bool,
    /// What really lies there, if the colour of the ground deceives.
    #[serde(default)]
    pub wahr: Option<Ware>,
}
impl Welt {
    pub(crate) fn adern_verteilen(&mut self, wunsch: &[(Ort, Ware, u16)]) {
        // The first veins lie within reach, the others behind the border.
        for &(p, was, menge) in wunsch {
            let mut o = p;
            for r in 0..60 {
                let w = r as f32 * 2.4;
                o = [p[0] + r as f32 * 0.45 * w.sin(), p[1] + r as f32 * 0.45 * w.cos()];
                let s = self.land.steil(o);
                if !self.land.nass(o) && s > 0.1 && s < 0.62 && self.land.gebiet(o) == self.land.gebiet(p) && abstand(o, BURG) > 24. && !self.land.am_bach(o, 9.) {
                    break;
                }
            }
            let wissen = if self.zufall.zahl() < 0.4 { Wissen::Wahrscheinlich } else { Wissen::Vielleicht };
            // Settled for good when the valley is made. On our own ground people know better.
            let irrtum = !self.land.gebiete[self.land.gebiet(o)].eigen && self.zufall.zahl() < if wissen == Wissen::Vielleicht { 0.3 } else { 0.08 };
            let wahr = irrtum.then_some(if was == Eisen { Kohle } else { Eisen });
            let menge = (menge as f32 * self.zufall.zwischen(0.7, 1.4)) as u16;
            self.adern.push(Ader { ort: o, was, menge, wissen, auftrag: false, wahr });
        }
    }
    pub fn ader_bei(&self, ort: Ort) -> Option<usize> {
        (0..self.adern.len())
            .filter(|&i| self.adern[i].menge > 0 && abstand(self.adern[i].ort, ort) < 9.)
            .min_by(|&a, &b| abstand(self.adern[a].ort, ort).total_cmp(&abstand(self.adern[b].ort, ort)))
    }
    /// Two miners can finish together. Claim the load before crediting the mine.
    pub(crate) fn brocken(&mut self, bau: u32) -> Option<Ware> {
        let b = self.bau(bau)?;
        if b.art == crate::Art::Steinbruch {
            return Some(Stein);
        }
        let ort = b.ort;
        // The first basket tells what it is.
        if let Some(i) = self.ader_bei(ort).filter(|&i| self.adern[i].wissen != Wissen::Sicher) {
            self.schuerfen(i as u32);
        }
        let ader = self.ader_bei(ort).map(|i| &mut self.adern[i]);
        let ware = ader.map(|a| {
            a.menge -= 1;
            (a.was, a.menge)
        });
        let b = self.bau_mut(bau)?;
        if ware.is_none_or(|(_, rest)| rest == 0) {
            b.betrieb = crate::bauen::Betrieb::Steht;
        }
        let (was, rest) = ware?;
        if rest == 0 {
            self.melde(crate::welt::Was::Versiegt(was), ort);
        }
        let b = self.bau_mut(bau)?;
        b.schatz = Some(was);
        Some(was)
    }
    /// How good the earth is: 0.8 is common, beyond 1 is a blessing.
    pub fn boden(&self, p: Ort) -> f32 {
        if self.land.nass(p) || self.land.ist_fels(p) {
            return 0.;
        }
        let tal = &self.land.wesen;
        let gut = if self.land.gebiet(p) == tal.kornkammer { tal.boden.max(1.) * 1.3 } else { tal.boden };
        gut * (1.1 - self.land.steil(p) * 3.) * (0.45 + 0.55 * rauschen(p[0] / 28., p[1] / 28., self.saat as u32 + 41))
    }
    pub(crate) fn schuerfer_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(i) = self.adern.iter().position(|a| a.auftrag) else { return false };
        if self.leute.iter().any(|x| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Schuerfen(_))))) {
            return false;
        }
        let o = self.adern[i].ort;
        p.push_back(Tun::Geh([o[0] + 0.8, o[1]]));
        p.push_back(Tun::Schau(o));
        for _ in 0..2 {
            p.push_back(Tun::Tu(Haltung::Graben, 50., Wirkung::Nichts));
            p.push_back(Tun::Tu(Haltung::Jaeten, 14., Wirkung::Nichts));
        }
        p.push_back(Tun::Tu(Haltung::Graben, 40., Wirkung::Schuerfen(i as u32)));
        true
    }
    pub(crate) fn schuerfen(&mut self, i: u32) {
        let a = &mut self.adern[i as usize];
        let irrtum = a.wahr.is_some();
        a.was = a.wahr.take().unwrap_or(a.was);
        (a.wissen, a.auftrag) = (Wissen::Sicher, false);
        let (was, ort) = (a.was, a.ort);
        self.melde(Was::Schuerfer(was.name().into(), !irrtum), ort);
    }
    pub(crate) fn erwerben(&mut self, g: usize) {
        if self.land.gebiete[g].eigen {
            return;
        }
        // Whoever was driven out has friends, and left the box with the takings behind.
        if let Some(o) = self.land.gebiete[g].lager {
            self.geschichte.rache = (self.zeit / crate::TAG as f64) as u32 + 1;
            self.naechste += 1;
            self.beutel.push(crate::truppe::Beutel { id: self.naechste, ort: [o[0] + 1.2, o[1] + 1.2], taler: 24 });
            // So here it is, our beer.
            let gut = std::mem::take(&mut self.geschichte.raubgut);
            let mut n = 0;
            for (k, (w, m)) in gut.into_iter().enumerate() {
                let (a, r) = (k as f32 * 2.399, 1.8 + 0.25 * k as f32);
                let ort = [o[0] + r * a.sin(), o[1] + r * a.cos()];
                if self.karte.frei(ort) {
                    self.buch.rein[w as usize] += m as i64;
                    self.lege_hin(ort, w, m);
                    n += m;
                }
            }
            if n > 0 {
                self.melde(Was::Hehlerware(n), o);
            }
        }
        let vorher = self.land.eigene();
        let x = &mut self.land.gebiete[g];
        (x.eigen, x.lager) = (true, None);
        let (name, mitte) = (x.name.clone(), x.mitte);
        self.land.preise_folgen(vorher);
        self.melde(Was::Gebiet(name), mitte);
    }
    pub(crate) fn gebiet_kaufen(&mut self, g: usize) -> bool {
        let Some(x) = self.land.gebiete.get(g).filter(|x| !x.eigen && x.kauf.is_none() && x.lager.is_none() && x.preis > 0 && x.preis <= self.taler) else { return false };
        let preis = x.preis;
        self.bucht(crate::kasse::Posten::Bauen, -preis);
        self.auszug_beginnen(g);
        true
    }
    pub fn gebiet_name(&self, p: Ort) -> &str {
        &self.land.gebiete[self.land.gebiet(p)].name
    }
}
