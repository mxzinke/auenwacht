//! The rules of Auenwacht without any picture. The world moves in steps of a
//! tenth of a second. Nothing appears or vanishes without somebody's work.
pub mod abbruch;
mod alarm;
pub mod anlass;
mod ausguck;
pub mod auskunft;
pub mod auszug;
pub mod bauen;
pub mod bedarf;
pub mod befehl;
pub mod beistand;
pub mod beliebt;
pub mod bestand;
pub mod brunnen;
pub mod bulle;
pub mod chronik;
pub mod dank;
pub mod dickicht;
mod dorfwort;
pub mod einleitung;
pub mod eis;
mod ereignis;
pub mod erlass;
pub mod faelle;
pub mod fehde;
pub mod fest;
pub mod festbau;
pub mod festzeit;
mod flucht;
pub mod folgt;
pub mod freischalten;
mod fuhre;
pub mod gasthaus;
pub mod gebiet;
pub mod gefecht;
mod gelaende;
pub mod gelaeut;
pub mod gelegenheit;
pub mod gespann;
pub mod grab;
pub mod gross;
pub mod gruendung;
pub mod handelsfrage;
pub mod handgriff;
mod haushalt;
pub mod herren;
pub mod herrschaft;
pub mod hof;
mod jagd;
pub mod jahr;
pub mod johanni;
pub mod kalender;
pub mod kampf;
mod kapelle;
pub mod karren;
pub mod kasse;
pub mod kirche;
pub mod klein;
mod knapp;
pub mod lagerstapel;
pub mod land;
pub mod leben;
pub mod leute;
pub mod markt;
pub mod meister;
mod musse;
pub mod nachbarfragen;
pub mod nachbarfuhre;
pub mod nachspiel;
pub mod nacht;
pub mod nachtleben;
pub mod natur;
pub mod not;
pub mod orte;
pub mod pegel;
mod platz;
pub mod rammzug;
pub mod raster;
pub mod raten;
pub mod raub;
pub mod regisseur;
pub mod reigen;
pub mod requisit;
pub mod ring;
pub mod schritte;
pub mod sitz;
pub mod steuer;
pub mod strasse;
pub mod streife;
pub mod stube;
pub mod stunde;
pub mod sturmleiter;
pub mod szene;
pub mod tal;
pub mod tauglich;
mod teile;
pub mod tenne;
pub mod termine;
pub mod trage;
pub mod truppe;
pub mod vergehen;
pub mod vollzug;
pub mod vorfall;
pub mod vorhaben;
pub mod weg;
pub mod wein;
pub mod welt;
pub mod werk;
pub mod wetter;
pub mod winter;
pub mod winterfrage;
pub mod winterlage;
pub mod wirkt;
pub mod wrack;
pub mod wunsch;
mod zierde;
mod zufahrt;
pub mod zuschauer;
pub mod zuzug;
pub mod zweck;

pub use bauen::{Art, Bau, Lage};
pub use befehl::Befehl;
pub use land::{Baum, Land, N};
pub use leute::{Haltung, Mensch, Wer};
pub use platz::STRICK;
pub use raster::Raster;
pub use strasse::Decke;
pub use welt::{Ding, Haushalt, Meldung, Welt};
pub use zierde::{AmWeg, Zierde};

use serde::{Deserialize, Serialize};

pub type Ort = [f32; 2];
/// Seconds of a day. How many of them make a season, `kalender` knows.
pub const TAG: f32 = 1080.;
pub use kalender::JAHRESZEIT;
pub const SCHRITT: f32 = 0.1;

pub const WAREN: usize = 21;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Ware {
    Stamm,
    Brennholz,
    Bretter,
    Stein,
    Korn,
    Mehl,
    Brot,
    Kohl,
    Fisch,
    Salzfisch,
    Bier,
    Wolle,
    Eisen,
    Werkzeug,
    Waffen,
    Salz,
    Tuch,
    Wein,
    Kohle,
    /// For church windows only. No stranger without an order brings it.
    Glas,
    Hopfen,
}
use Ware::*;
impl Ware {
    pub const ALLE: [Ware; WAREN] =
        [Stamm, Brennholz, Bretter, Stein, Korn, Mehl, Brot, Kohl, Fisch, Salzfisch, Bier, Wolle, Eisen, Werkzeug, Waffen, Salz, Tuch, Wein, Kohle, Glas, Hopfen];
    /// What goes on the table first: what spoils first.
    pub const ESSEN: [Ware; 4] = [Fisch, Brot, Kohl, Salzfisch];
    pub fn name(self) -> &'static str {
        [
            "Stamm",
            "Brennholz",
            "Bretter",
            "Stein",
            "Korn",
            "Mehl",
            "Brot",
            "Kohl",
            "Fisch",
            "Salzfisch",
            "Bier",
            "Wolle",
            "Eisen",
            "Werkzeug",
            "Waffen",
            "Salz",
            "Tuch",
            "Wein",
            "Kohle",
            "Glas",
            "Hopfen",
        ][self as usize]
    }
    pub fn essbar(self) -> bool {
        Self::ESSEN.contains(&self)
    }
    /// How many a person carries at once.
    pub const fn last(self) -> u16 {
        match self {
            Stamm | Stein | Bier | Wein => 1,
            Brot | Kohl | Fisch | Werkzeug => 4,
            Hopfen => 6,
            _ => 2,
        }
    }
    /// Bundled timber and dressed stones for a building site only.
    pub(crate) fn baulast(self) -> u16 {
        match self {
            Stamm | Stein | Bretter => self.last() * 3,
            _ => self.last(),
        }
    }
    /// Days until it is spoilt, if it spoils at all.
    pub fn haltbar(self) -> Option<u32> {
        match self {
            Fisch | Brot => Some(2),
            _ => None,
        }
    }
    /// Its usual price in thalers.
    pub fn wert(self) -> i32 {
        [2, 1, 3, 3, 3, 4, 3, 2, 2, 5, 5, 6, 6, 6, 9, 4, 8, 9, 3, 7, 4][self as usize]
    }
}
/// How much of each good lies somewhere.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Vorrat(#[serde(deserialize_with = "reihe")] pub [u16; WAREN]);
/// One place for each good. Older saves knew fewer of them: what they do not name is nothing.
pub(crate) fn reihe<'de, D: serde::Deserializer<'de>, T: Deserialize<'de> + Default + Copy>(d: D) -> Result<[T; WAREN], D::Error> {
    let mut r = [T::default(); WAREN];
    r.iter_mut().zip(Vec::<T>::deserialize(d)?).for_each(|(a, b)| *a = b);
    Ok(r)
}
impl std::ops::Index<Ware> for Vorrat {
    type Output = u16;
    fn index(&self, w: Ware) -> &u16 {
        &self.0[w as usize]
    }
}
impl std::ops::IndexMut<Ware> for Vorrat {
    fn index_mut(&mut self, w: Ware) -> &mut u16 {
        &mut self.0[w as usize]
    }
}
impl Vorrat {
    pub fn von(teile: &[(Ware, u16)]) -> Self {
        let mut v = Self::default();
        for &(w, n) in teile {
            v[w] += n;
        }
        v
    }
    pub fn essen(&self) -> u16 {
        Ware::ESSEN.iter().map(|&w| self[w]).sum()
    }
    /// Firewood, and coal which burns three times as long.
    pub fn waerme(&self) -> u16 {
        self[Brennholz] + 3 * self[Kohle]
    }
    pub fn summe(&self) -> u16 {
        self.0.iter().sum()
    }
    pub fn nimm(&mut self, w: Ware, n: u16) -> u16 {
        let n = n.min(self[w]);
        self[w] -= n;
        n
    }
    pub fn paare(&self) -> impl Iterator<Item = (Ware, u16)> + '_ {
        Ware::ALLE.into_iter().map(|w| (w, self[w])).filter(|p| p.1 > 0)
    }
}
pub fn abstand(a: Ort, b: Ort) -> f32 {
    laenge(a[0] - b[0], a[1] - b[1])
}
/// What `hypot` gives for the lengths in a valley, to the last bit, without a call into the system.
#[inline]
pub(crate) fn laenge(x: f32, y: f32) -> f32 {
    (x as f64 * x as f64 + y as f64 * y as f64).sqrt() as f32
}
/// `rem_euclid`, quick where nothing is to be done.
#[inline]
pub(crate) fn rest(x: f32, ganz: f32) -> f32 {
    if x >= 0. && x < ganz { x } else { x.rem_euclid(ganz) }
}
/// The same numbers on every machine.
#[derive(Clone, Serialize, Deserialize)]
pub struct Zufall(pub u64);
impl Zufall {
    pub fn zahl(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn zwischen(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.zahl()
    }
    pub fn unter(&mut self, n: usize) -> usize {
        ((self.zahl() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

#[cfg(test)]
mod wort;
