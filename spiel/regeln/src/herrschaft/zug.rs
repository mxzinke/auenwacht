//! A march on somebody: the same for us and for them. Nothing moves by itself yet; the picture can already rely on the words.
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
}
