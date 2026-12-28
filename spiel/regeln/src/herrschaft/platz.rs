//! Where another lordship may sit. The great land hands these over, the rules ask for nothing else.
use crate::{Ort, Ware};
use serde::{Deserialize, Serialize};

/// What the country round a place is like: it decides what they have too much of, and what they lack.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Landstrich {
    #[default]
    Auwald,
    Heide,
    Moor,
    Nadelwald,
    Huegel,
    Flussaue,
    Hochalm,
    Eichenhain,
    Karst,
    Rodung,
}
impl Landstrich {
    pub const ALLE: [Landstrich; 10] = [
        Landstrich::Auwald,
        Landstrich::Heide,
        Landstrich::Moor,
        Landstrich::Nadelwald,
        Landstrich::Huegel,
        Landstrich::Flussaue,
        Landstrich::Hochalm,
        Landstrich::Eichenhain,
        Landstrich::Karst,
        Landstrich::Rodung,
    ];
    /// How well corn grows and how near the wood is, 1 as with us.
    pub fn boden(self) -> [f32; 2] {
        match self {
            Landstrich::Auwald => [1., 1.1],
            Landstrich::Heide => [0.85, 0.8],
            Landstrich::Moor => [0.8, 0.9],
            Landstrich::Nadelwald => [0.85, 1.4],
            Landstrich::Huegel => [1., 1.],
            Landstrich::Flussaue => [1.25, 0.8],
            Landstrich::Hochalm => [0.8, 0.9],
            Landstrich::Eichenhain => [0.95, 1.3],
            Landstrich::Karst => [0.75, 0.75],
            Landstrich::Rodung => [1.15, 1.],
        }
    }
    /// What they have too much of, and what they never have enough of.
    pub fn waren(self) -> [Ware; 2] {
        use Ware::*;
        match self {
            Landstrich::Auwald => [Fisch, Eisen],
            Landstrich::Heide => [Wolle, Korn],
            Landstrich::Moor => [Fisch, Stein],
            Landstrich::Nadelwald => [Bretter, Korn],
            Landstrich::Huegel => [Eisen, Bretter],
            Landstrich::Flussaue => [Korn, Stein],
            Landstrich::Hochalm => [Wolle, Brot],
            Landstrich::Eichenhain => [Stamm, Salz],
            Landstrich::Karst => [Stein, Korn],
            Landstrich::Rodung => [Kohl, Werkzeug],
        }
    }
}
/// A place for a lordship: the middle of its castle, the way its gate looks, the country there and the territories it begins with.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Platz {
    pub ort: Ort,
    pub dreh: f32,
    pub strich: Landstrich,
    pub gebiete: Vec<usize>,
}
impl Platz {
    /// From the frame of the place to the land; +z is before the gate.
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
}
