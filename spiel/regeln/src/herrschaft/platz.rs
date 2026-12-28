//! Where another lordship may sit. The great land hands these over, the rules ask for nothing else.
use crate::{Ort, Ware, abstand};
use serde::{Deserialize, Serialize};

pub use crate::orte::Landstrich;

impl Landstrich {
    /// How well corn grows and how near the wood is, 1 as with us.
    pub fn boden(self) -> [f32; 2] {
        match self {
            Landstrich::Auwald => [1., 1.1],
            Landstrich::Heide => [0.85, 0.8],
            Landstrich::Moor => [0.8, 0.9],
            Landstrich::Nadelwald => [0.85, 1.4],
            Landstrich::Wacholder => [1., 1.],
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
            Landstrich::Wacholder => [Eisen, Bretter],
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
    /// The square of the village, where it does not lie round the castle but below it.
    #[serde(default)]
    pub dorf: Option<Ort>,
}
impl Platz {
    /// From the frame of the place to the land; +z is before the gate.
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    pub fn lokal(&self, o: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        let d = [o[0] - self.ort[0], o[1] - self.ort[1]];
        [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
    }
    /// Where people live: whoever comes, comes here.
    pub fn mitte(&self) -> Ort {
        self.dorf.unwrap_or(self.ort)
    }
    /// Metres to the castle or the village, whichever is nearer.
    pub fn fern(&self, o: Ort) -> f32 {
        abstand(o, self.ort).min(abstand(o, self.mitte()))
    }
    /// Before the gate, or at the upper end of the square; so far to the side, and so far on towards the village.
    pub fn wachplatz(&self, quer: f32, vor: f32) -> Ort {
        let l = self.dorf.map_or(17., |d| abstand(d, self.ort) - 13.);
        self.welt([quer, l + vor])
    }
}
