//! The three great aims. None of them is a duty, all of them can be looked up at any time, and the game goes on after each.
use super::Seite;
use crate::Welt;
use crate::wunsch::{Bedingung, Rang};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Grossziel {
    /// Most of the land.
    Landesherr,
    /// Married into two houses, and one of them left us everything.
    Erbe,
    /// Big, respected, and nobody has a say in it.
    FreieStadt,
}
impl Grossziel {
    pub const ALLE: [Grossziel; 3] = [Grossziel::Landesherr, Grossziel::Erbe, Grossziel::FreieStadt];
    pub fn name(self) -> &'static str {
        ["Landesherr", "Erbe", "Freie Stadt"][self as usize]
    }
}
/// The share of all territories that makes a ruler of the land, the one that makes others envious, and the one that unites them.
pub const LANDESHERR: f32 = 0.6;
pub const NEID: f32 = 1. / 3.;
pub const BUND: f32 = 0.5;
/// Heads of a free town, and from which regard on a neighbour respects it.
const STADT: f32 = 150.;
pub const GEACHTET: f32 = 2.;

impl Welt {
    /// How much of the land belongs to them, 0 to 1. Land of nobody counts as well.
    pub fn anteil(&self, s: Seite) -> f32 {
        let n = match s {
            Seite::Wir => self.land.gebiete.iter().filter(|g| g.eigen).count(),
            Seite::Herr(h) => self.herrschaft(h).map_or(0, |h| h.gebiete.len()),
        };
        n as f32 / self.land.gebiete.len().max(1) as f32
    }
    /// What it takes, and how far we are. In a land without other lordships there is nobody to inherit from.
    pub fn grossziel(&self, z: Grossziel) -> Vec<Bedingung> {
        let b = |was, ist: f32, soll: f32| Bedingung { was, ist, soll };
        let h = &self.herrschaften;
        match z {
            Grossziel::Landesherr => vec![b("gebiete", (self.anteil(Seite::Wir) * 100.).round(), LANDESHERR * 100.)],
            Grossziel::Erbe => vec![b("ehen", h.ehen.len() as f32, 2.), b("erbschaft", h.geerbt.len() as f32, 1.)],
            Grossziel::FreieStadt => {
                let achten = h.liste.iter().filter(|x| self.gunst_von(x.nr, Seite::Wir) >= GEACHTET).count();
                vec![
                    b("rang", (self.rang as u8).min(Rang::Stadt as u8) as f32, Rang::Stadt as u8 as f32),
                    b("leute", self.einwohner() as f32, STADT),
                    b("geachtet", achten as f32, h.liste.len() as f32),
                    b("abhaengig", (h.zahlt_an.is_none() && self.schuld == 0) as u8 as f32, 1.),
                ]
            }
        }
    }
    /// Once reached it stays reached.
    pub(super) fn grosse_ziele_pruefen(&mut self) {
        if self.herrschaften.liste.is_empty() {
            return;
        }
        for z in Grossziel::ALLE {
            if !self.herrschaften.erreicht.contains(&z) && self.grossziel(z).iter().all(|b| b.ist >= b.soll) {
                self.herrschaften.erreicht.push(z);
                let ort = self.bauten[0].tuer();
                self.melde(crate::welt::Was::Herrschaft(u8::MAX, String::new(), super::Kunde::Ziel(z)), ort);
            }
        }
    }
}
