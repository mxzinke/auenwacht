//! A march on somebody: the same for us and for them. How a raid goes on from there is in raubzug.rs.
use super::Seite;
use crate::{Ort, Vorrat};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Zugart {
    /// After goods, cattle or thalers, and home again.
    Raub,
    /// Whoever holds the field in the evening has won.
    Feldschlacht,
    Belagerung,
    /// Comes to help, or to keep what has been taken.
    Hilfe,
    Besatzung,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tageszeit {
    Morgen,
    Mittag,
    Abend,
    Nacht,
}
/// What shall come along. For the first two hands or a cart are needed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Beutewunsch {
    Vieh,
    Vorraete,
    Taler,
    Alles,
}
/// One after the other. A siege stands at `Lagert`, and storms from there as often as it likes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Zugstand {
    /// For everybody to see: they sharpen, count, load. At least one day before anything hostile.
    Ruestet,
    /// The first decision: this one, at this hour, for that?
    Aufbruch,
    Marsch,
    /// The second one: on, only the cattle, or back? With the odds beside it.
    InSicht,
    Lagert,
    Kampf,
    Beute,
    /// The third one: drop the load and run, or stand?
    Rueckweg,
    Daheim,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ausgang {
    Offen,
    Gelungen,
    Umgekehrt,
    Geschlagen,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zug {
    pub id: u32,
    pub von: Seite,
    pub gegen: Seite,
    pub art: Zugart,
    pub stand: Zugstand,
    /// Since when it is at that, in seconds of the world.
    pub seit: f64,
    pub rotten: Vec<u32>,
    pub tageszeit: Tageszeit,
    pub wunsch: Beutewunsch,
    /// The house it is about.
    pub ziel: Option<u32>,
    pub ort: Ort,
    /// From 0 to 1, as whoever leads it sees it.
    pub aussicht: f32,
    /// They know of it over there.
    pub bemerkt: bool,
    pub beute: Vorrat,
    pub taler: i32,
    pub ausgang: Ausgang,
    /// When they set out, in seconds of the world, and how many seconds of walking it is.
    #[serde(default)]
    pub ab: f64,
    #[serde(default)]
    pub weg: f32,
    /// Where they stop and look before they go in.
    #[serde(default)]
    pub sicht: Ort,
    /// What the lord has said to the question that is open now.
    #[serde(default)]
    pub wort: Option<Zugwort>,
    /// How many set out, and how many of the beasts of the valley go with them on a rope.
    #[serde(default)]
    pub koepfe: u16,
    #[serde(default)]
    pub tiere: Vec<u32>,
    /// Whether it shall burn afterwards: not yet, or already.
    #[serde(default)]
    pub brand: Option<bool>,
    /// Who carries the purse.
    #[serde(default)]
    pub truhe: Option<u32>,
    /// Somebody on the way will see them here. Gone once they have been there.
    #[serde(default)]
    pub hirte: Option<Ort>,
    /// He looks at them, since then; and he has run ahead of them.
    #[serde(default)]
    pub gesehen: Option<f64>,
    #[serde(default)]
    pub gewarnt: bool,
    /// Seconds with somebody at their heels.
    #[serde(default)]
    pub verfolgt: f32,
    /// An army of somebody else: the road it takes, how many metres of it lie behind it, and where that is. Near us these are people.
    #[serde(default)]
    pub strecke: Vec<Ort>,
    #[serde(default)]
    pub gelaufen: f32,
    #[serde(default)]
    pub wo: Ort,
    /// The band they are here, and how many of it are on their way home again.
    #[serde(default)]
    pub bande: Option<u32>,
    #[serde(default)]
    pub heim: u16,
    /// It is about this free hamlet. Then `gegen` is nobody but himself.
    #[serde(default)]
    pub weiler: Option<u8>,
}
impl Zug {
    pub(super) fn neu(id: u32, von: Seite, gegen: Seite, art: Zugart, seit: f64, tageszeit: Tageszeit, wunsch: Beutewunsch) -> Self {
        Self {
            id,
            von,
            gegen,
            art,
            stand: Zugstand::Ruestet,
            seit,
            rotten: vec![],
            tageszeit,
            wunsch,
            ziel: None,
            ort: [0.; 2],
            aussicht: 0.,
            bemerkt: false,
            beute: Vorrat::default(),
            taler: 0,
            ausgang: Ausgang::Offen,
            ab: seit,
            weg: 0.,
            sicht: [0.; 2],
            wort: None,
            koepfe: 0,
            tiere: vec![],
            brand: None,
            truhe: None,
            hirte: None,
            gesehen: None,
            gewarnt: false,
            verfolgt: 0.,
            strecke: vec![],
            gelaufen: 0.,
            wo: [0.; 2],
            bande: None,
            heim: 0,
            weiler: None,
        }
    }
    pub fn im_gang(&self) -> bool {
        self.stand != Zugstand::Daheim
    }
}
/// The answers on the way. Without one the eldest of them decides, and he is no hero.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Zugwort {
    /// A herdsman on the way: a few thalers for his silence, or into the bushes until he is gone. `Weiter` is quickest, but he may run.
    Schweigegeld,
    Verstecken,
    /// In sight: on, only the cattle, or home with empty hands.
    Weiter,
    NurVieh,
    Umkehren,
    /// On the way back: drop everything and run, or hold on to it.
    Fallenlassen,
    Festhalten,
}
/// What the lord has in mind. `ziel` is one of their houses.
#[derive(Clone, PartialEq, Debug)]
pub struct Raubplan {
    pub rotten: Vec<u32>,
    pub ziel: u32,
    pub tageszeit: Tageszeit,
    pub wunsch: Beutewunsch,
    /// A torch to the roof when the sacks are full.
    pub brand: bool,
}
/// What can be said about it beforehand.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rat {
    /// The hour they would set out, seconds until then, and seconds there and back again with a load.
    pub ab: f32,
    pub wartet: f32,
    pub hin: f32,
    pub heim: f32,
    /// Whether they would win if it came to blows, and whether they would be noticed before they are at the door.
    pub aussicht: f32,
    pub bemerkt: f32,
    pub beute: Vorrat,
    pub taler: i32,
    pub tiere: u16,
    /// All of it in thalers, and what the same people earn in a day at home.
    pub wert: i32,
    pub tagwerk: i32,
}
