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
}
impl Welt {
    pub(crate) fn adern_verteilen(&mut self) {
        // One vein everybody can reach, the others behind the border.
        let feste = [([-38., -56.], if self.saat % 2 == 0 { Eisen } else { Kohle }, 60)];
        let weite = [([52., -92.], Eisen, 160), ([30., -104.], Kohle, 200), ([64., -76.], Kohle, 120), ([-74., -96.], Eisen, 140), ([-98., -40.], Kohle, 90)];
        for (p, was, menge) in feste.into_iter().chain(weite) {
            let mut o = p;
            for r in 0..60 {
                let w = r as f32 * 2.4;
                o = [p[0] + r as f32 * 0.45 * w.sin(), p[1] + r as f32 * 0.45 * w.cos()];
                let s = self.land.steil(o);
                if !self.land.nass(o) && s > 0.1 && s < 0.62 && self.land.gebiet(o) == self.land.gebiet(p) && abstand(o, BURG) > 24. {
                    break;
                }
            }
            let wissen = if self.zufall.zahl() < 0.4 { Wissen::Wahrscheinlich } else { Wissen::Vielleicht };
            self.adern.push(Ader { ort: o, was, menge, wissen, auftrag: false });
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
        let ader = self.ader_bei(b.ort).map(|i| &mut self.adern[i]);
        let ware = ader.map(|a| {
            a.menge -= 1;
            (a.was, a.menge)
        });
        let b = self.bau_mut(bau)?;
        if ware.is_none_or(|(_, rest)| rest == 0) {
            b.betrieb = crate::bauen::Betrieb::Steht;
        }
        let (was, _) = ware?;
        b.schatz = Some(was);
        Some(was)
    }
    /// How good the ground is for a purpose, 0..1, for the coloured map.
    pub fn boden(&self, p: Ort) -> f32 {
        if self.land.nass(p) || self.land.ist_fels(p) {
            return 0.;
        }
        (1.1 - self.land.steil(p) * 3.) * (0.45 + 0.55 * rauschen(p[0] / 28., p[1] / 28., self.saat as u32 + 41))
    }
    pub(crate) fn schuerfer_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(i) = self.adern.iter().position(|a| a.auftrag) else { return false };
        if self.leute.iter().any(|x| x.id != m.id && x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Schuerfen(_))))) {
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
        // The colour of the ground tells much, not everything.
        let irrtum = self.zufall.zahl() < if self.adern[i as usize].wissen == Wissen::Vielleicht { 0.3 } else { 0.08 };
        let reich = self.zufall.zwischen(0.7, 1.4);
        let a = &mut self.adern[i as usize];
        if a.wissen != Wissen::Sicher {
            a.menge = (a.menge as f32 * reich) as u16;
            if irrtum {
                a.was = if a.was == Eisen { Kohle } else { Eisen };
            }
        }
        (a.wissen, a.auftrag) = (Wissen::Sicher, false);
        let (was, ort) = (a.was, a.ort);
        self.melde(Was::Schuerfer(was.name().into(), !irrtum), ort);
    }
    pub(crate) fn erwerben(&mut self, g: usize) {
        let x = &mut self.land.gebiete[g];
        if x.eigen {
            return;
        }
        (x.eigen, x.lager) = (true, None);
        let (name, mitte) = (x.name.clone(), x.mitte);
        self.melde(Was::Gebiet(name), mitte);
    }
    pub(crate) fn gebiet_kaufen(&mut self, g: usize) -> bool {
        let Some(x) = self.land.gebiete.get(g).filter(|x| !x.eigen && x.lager.is_none() && x.preis > 0 && x.preis <= self.taler) else { return false };
        self.taler -= x.preis;
        self.erwerben(g);
        true
    }
    pub fn gebiet_name(&self, p: Ort) -> &str {
        &self.land.gebiete[self.land.gebiet(p)].name
    }
}
