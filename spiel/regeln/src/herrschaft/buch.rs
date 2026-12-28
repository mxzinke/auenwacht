//! The books of a lordship, written up once a day at the prices we pay ourselves. Houses, fields and soldiers follow from them.
use super::platz::Landstrich;
use super::wesen::{Trachten, Wesen};
use crate::Ware;
use serde::{Deserialize, Serialize};

/// What a head eats a day, what a farmer brings in a day over the year, and how that is spread over the seasons.
const ISST: f32 = 0.25;
const BAUER: f32 = 1.;
const ERNTE: [f32; 4] = [0.6, 1.2, 2., 0.2];
/// Firewood a head burns in summer and in winter, and what one brings out of the wood a day.
const HEIZT: [f32; 4] = [0.12, 0.08, 0.14, 0.35];
const HOLZER: f32 = 1.5;
/// Thalers a craftsman earns a day with what the country gives.
const HANDWERK: f32 = 1.1;
/// Heads under a roof, wood and thalers for one more.
pub const JE_HAUS: f32 = 5.;
const HAUS: [f32; 2] = [14., 12.];
/// Wood and thalers for each stage of the wall round the castle, and how high it goes.
const MAUER: [[f32; 2]; 3] = [[60., 40.], [40., 180.], [30., 320.]];
/// Grown-ups among the heads, and how many of them can be under arms.
pub const ERWACHSEN: f32 = 0.65;
pub const HEER: f32 = 0.15;
/// Days of peace after which the lord thinks of something else than bread.
const SOLD: f32 = 0.12;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Vorhaben {
    Haus,
    Mauer,
    Waffen,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Kontobuch {
    pub einwohner: f32,
    pub haeuser: u16,
    pub essen: f32,
    pub holz: f32,
    pub taler: f32,
    pub waffen: u16,
    /// 0 a fence, 1 stakes, 2 stone, 3 stone with a walk.
    pub mauer: u8,
    /// What they are at, and how far it is.
    pub vorhaben: Option<(Vorhaben, f32)>,
    /// Days in a row with too little on the table.
    pub hunger: u16,
    /// Hands at the field, in the wood, at a craft and under arms today.
    pub haende: [f32; 4],
    /// Lying wounded.
    pub wunde: f32,
    /// Young cattle that can be led away, and bundles of what they have too much of.
    #[serde(default)]
    pub vieh: f32,
    #[serde(default)]
    pub waren: f32,
    /// Under arms and somewhere else.
    #[serde(default)]
    pub fort: u16,
}
/// What a day is like out there.
#[derive(Clone, Copy, Debug)]
pub struct Tag {
    pub jahreszeit: usize,
    pub strich: Landstrich,
    /// 0 deep peace, 1 war at the door.
    pub sorge: f32,
}
impl Kontobuch {
    /// A lordship at the beginning of the game: as big as a good hamlet, with a full barn.
    pub fn beginn(koepfe: f32, wesen: &Wesen) -> Self {
        let haeuser = (koepfe / JE_HAUS).ceil() as u16;
        let waffen = (koepfe * ERWACHSEN * HEER * (0.6 + 0.6 * wesen.wagemut)).round().max(2.) as u16;
        Self {
            einwohner: koepfe,
            haeuser,
            essen: koepfe * ISST * 14.,
            holz: koepfe * 1.2,
            taler: 40. + 60. * (wesen.ziel == Trachten::Taler) as u8 as f32,
            waffen,
            vieh: koepfe / 11.,
            waren: 8.,
            ..Self::default()
        }
    }
    pub fn erwachsene(&self) -> f32 {
        self.einwohner * ERWACHSEN
    }
    /// How many they can send: as many as have a weapon, and never more than the fields can spare. It has nothing to do with us.
    pub fn heer(&self) -> u16 {
        ((self.erwachsene() * HEER - self.wunde).max(0.).round() as u16).min(self.waffen).saturating_sub(self.fort)
    }
    /// How many days the barn lasts.
    pub fn vorrat_tage(&self) -> f32 {
        self.essen / (self.einwohner * ISST).max(0.1)
    }
    /// What all of it would be worth to us, in thalers.
    pub fn wert(&self) -> f32 {
        self.taler
            + self.essen * Ware::Korn.wert() as f32
            + self.holz * Ware::Brennholz.wert() as f32
            + self.waffen as f32 * Ware::Waffen.wert() as f32
            + self.vieh * crate::bulle::KALB as f32
    }
    pub fn ein_tag(&mut self, w: &Wesen, t: Tag) {
        let [korn, wald] = t.strich.boden();
        let j = t.jahreszeit.min(3);
        self.wunde = (self.wunde - 0.5).max(0.);
        // Who carries a spear is missing at the plough; in peace only a third of them do.
        let steht = self.heer() as f32 * (0.33 + 0.67 * t.sorge);
        let hand = (self.erwachsene() * 0.9 - self.wunde - steht).max(1.);
        let isst = self.einwohner * ISST;
        // The barn shall last until the next harvest.
        let ziel_tage = 10. + 6. * (j == 2) as u8 as f32;
        let feld = ((isst / (BAUER * korn)) * (1.05 + 0.5 * (1. - self.vorrat_tage() / ziel_tage).clamp(-0.5, 1.))).min(hand * 0.75);
        let heizt = self.einwohner * HEIZT[j];
        let bau = if self.vorhaben.is_some() { 2. } else { 0.5 };
        let holzer = ((heizt + bau) / (HOLZER * wald) + if self.holz < self.einwohner * 0.8 { 1. } else { 0. }).min(hand - feld);
        let rest = (hand - feld - holzer).max(0.);
        self.haende = [feld, holzer, rest, steht];
        let lust = if self.hunger > 0 { 0.7 } else { 1. };
        self.essen += feld * BAUER * korn * ERNTE[j] * lust - isst;
        self.holz += holzer * HOLZER * wald * lust - heizt;
        self.taler += rest * HANDWERK * lust - steht * SOLD * 4.;
        if self.taler < 0. {
            self.taler = 0.;
        }
        // Too little on the table is bought first. Only then somebody goes hungry.
        if self.essen < 0. {
            let kauf = (-self.essen).min(self.taler / Ware::Korn.wert() as f32);
            self.essen += kauf;
            self.taler -= kauf * Ware::Korn.wert() as f32;
        }
        if self.holz < 0. {
            let kauf = (-self.holz).min(self.taler / Ware::Brennholz.wert() as f32);
            self.holz += kauf;
            self.taler -= kauf * Ware::Brennholz.wert() as f32;
        }
        let darbt = self.essen < -0.01 || self.holz < -0.01;
        self.hunger = if darbt { self.hunger + 1 } else { 0 };
        (self.essen, self.holz) = (self.essen.max(0.), self.holz.max(0.));
        if self.hunger > 2 {
            self.einwohner -= self.einwohner * 0.015;
        } else if self.einwohner < self.haeuser as f32 * JE_HAUS && self.vorrat_tage() > 5. {
            self.einwohner = (self.einwohner * 1.006 + 0.05).min(self.haeuser as f32 * JE_HAUS);
        }
        self.vieh += ((self.einwohner / 11. - self.vieh) * 0.04).clamp(-0.1, 0.25);
        self.waren = (self.waren + rest * 0.12).min(24.);
        self.bauen(w, t.sorge);
        // What rots and what is drunk: nobody keeps a barn for ten years.
        self.essen = self.essen.min(isst * 40.);
        self.holz = self.holz.min(self.einwohner * 6.);
    }
    fn bauen(&mut self, w: &Wesen, sorge: f32) {
        if let Some((was, wie)) = &mut self.vorhaben {
            let (holz, taler, tage) = match was {
                Vorhaben::Haus => (HAUS[0], HAUS[1], 5.),
                Vorhaben::Mauer => (MAUER[self.mauer.min(2) as usize][0], MAUER[self.mauer.min(2) as usize][1], 14.),
                Vorhaben::Waffen => (1., Ware::Waffen.wert() as f32, 1.5),
            };
            let teil = (1. / tage as f32).min(1. - *wie).min(self.holz / holz).min(self.taler / taler);
            self.holz -= teil * holz;
            self.taler -= teil * taler;
            *wie += teil;
            if *wie >= 0.999 {
                match was {
                    Vorhaben::Haus => self.haeuser += 1,
                    Vorhaben::Mauer => self.mauer += 1,
                    Vorhaben::Waffen => self.waffen += 1,
                }
                self.vorhaben = None;
            }
            return;
        }
        // One thing at a time: a roof if somebody has none, weapons as far as there are hands for them, then the wall.
        let voll = self.einwohner > self.haeuser as f32 * JE_HAUS - 1.;
        let soll = self.erwachsene() * HEER * (0.5 + 0.35 * w.wagemut + 0.5 * sorge + 0.2 * (w.ziel == Trachten::Land) as u8 as f32);
        let ruht = 40. + 60. * (w.ziel == Trachten::Taler) as u8 as f32;
        self.vorhaben = if (self.waffen as f32) < soll.round() && self.taler > ruht * 0.5 {
            Some((Vorhaben::Waffen, 0.))
        } else if voll && self.taler > ruht * 0.6 && self.vorrat_tage() > 6. {
            Some((Vorhaben::Haus, 0.))
        } else if self.mauer < 3 && self.taler > MAUER[self.mauer as usize][1] * (1.3 - 0.4 * sorge) + ruht {
            Some((Vorhaben::Mauer, 0.))
        } else {
            None
        };
    }
}
