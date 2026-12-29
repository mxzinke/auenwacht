//! What can be built.
use crate::{Ort, Ware, Ware::*};
use Art::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Art {
    Burg,
    Lager,
    Wohnhaus,
    Forsthuette,
    Uferhaus,
    Bauernhof,
    Berghuette,
    Muehle,
    Handwerkerhaus,
    Marktplatz,
    Taverne,
    Wachturm,
    Holzfaeller,
    Saege,
    Foerster,
    Fischer,
    Salzerei,
    Acker,
    Weide,
    Ochsenstall,
    Steinbruch,
    Stollen,
    Backstube,
    Schmiede,
    Braukeller,
    Karrenschuppen,
    Keller,
    Gaestekammer,
    /// Makes a neighbouring territory ours.
    Vorposten,
    /// Pieces of wall, gate and paved way, laid in a row.
    Mauer,
    Tor,
    Weg,
    /// The castle grows part by part, from a yard of stone and lime at its gate.
    Bergfried,
    Palas,
    Rundtuerme,
    Stadtburg,
    /// Stands by itself at the corners of a wall.
    Eckturm,
    /// What only thalers bring: see `vorhaben`.
    Brunnenhaus,
    Glockenturm,
    Marktkreuz,
    /// The work of a year or two: see `kirche`.
    Stadtkirche,
    Gaestehaus,
    Pranger,
    Garten,
    Festplatz,
    Kapelle,
    Hopfengarten,
    Weinberg,
    Kelter,
}
/// Metres around the middle of a wood in which axe and spade work.
pub const REVIER: f32 = 32.;
/// Loads more in the cellars of the castle for each part that is added.
pub const BURGKELLER: u16 = 40;
/// How many workshops lean on one house.
pub const ANBAUTEN: usize = 3;
/// So far apart are two stages at least: both boats lie between them. With more, a house on the shore had room for one only.
pub const STEGE: f32 = 7.;
/// How the work of a place goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weise {
    /// Nobody works there for wages.
    Keine,
    /// Turning goods into others at the bench: seconds, in, out.
    Werk(f32, &'static [(Ware, u16)], &'static [(Ware, u16)]),
    Wald,
    Pflanzen,
    Angeln,
    Acker,
    Weide,
    Bruch,
    Stollen,
    Fuhre,
    Wache,
    Ausschank,
    /// Beds for whoever is passing through.
    Herberge,
}
pub struct Plan {
    pub name: &'static str,
    pub mass: [f32; 2],
    pub preis: &'static [(Ware, u16)],
    /// Seconds of work of one builder. A house should stand within the morning it is begun.
    pub muehe: f32,
    pub haende: u8,
    pub weise: Weise,
    /// The houses it leans on; none for a house of its own.
    pub an: &'static [Art],
    /// How far from that house it may stand.
    pub weit: f32,
}
impl Art {
    pub const ALLE: [Art; 49] = [
        Burg,
        Lager,
        Wohnhaus,
        Forsthuette,
        Uferhaus,
        Bauernhof,
        Berghuette,
        Muehle,
        Handwerkerhaus,
        Marktplatz,
        Taverne,
        Wachturm,
        Holzfaeller,
        Saege,
        Foerster,
        Fischer,
        Salzerei,
        Acker,
        Weide,
        Ochsenstall,
        Steinbruch,
        Stollen,
        Backstube,
        Schmiede,
        Braukeller,
        Karrenschuppen,
        Keller,
        Gaestekammer,
        Vorposten,
        Mauer,
        Tor,
        Weg,
        Bergfried,
        Palas,
        Rundtuerme,
        Stadtburg,
        Eckturm,
        Brunnenhaus,
        Glockenturm,
        Marktkreuz,
        Stadtkirche,
        Gaestehaus,
        Pranger,
        Garten,
        Festplatz,
        Kapelle,
        Hopfengarten,
        Weinberg,
        Kelter,
    ];
    /// What the castle gains with each rank.
    pub const BURG: [Art; 4] = [Bergfried, Palas, Rundtuerme, Stadtburg];
    pub fn plan(self) -> Plan {
        let p = |name, mass, preis, muehe, haende, weise, an: &'static [Art], weit| Plan { name, mass, preis, muehe, haende, weise, an, weit };
        use Weise as W;
        match self {
            // The wood first: with it stands the first tower, see stunde.rs. Then the stone.
            Burg => p("Burg", [26., 26.], &[(Stamm, 8), (Bretter, 6), (Stein, 14)], 1200., 0, W::Keine, &[], 0.),
            Lager => p("Lager", [8., 10.], &[(Stamm, 5), (Bretter, 6)], 150., 0, W::Keine, &[], 0.),
            Wohnhaus => p("Wohnhaus", [7., 9.], &[(Stamm, 4), (Bretter, 6)], 180., 0, W::Keine, &[], 0.),
            Forsthuette => p("Forsthütte", [7., 8.], &[(Stamm, 4)], 80., 0, W::Keine, &[], 0.),
            Uferhaus => p("Uferhaus", [7., 8.], &[(Stamm, 3), (Bretter, 3)], 110., 0, W::Keine, &[], 0.),
            Bauernhof => p("Bauernhof", [9., 13.], &[(Stamm, 6), (Bretter, 8)], 230., 0, W::Keine, &[], 0.),
            Berghuette => p("Berghütte", [7., 8.], &[(Stamm, 4), (Bretter, 3)], 120., 0, W::Keine, &[], 0.),
            Muehle => p("Mühle", [8., 8.], &[(Stein, 6), (Stamm, 4), (Bretter, 8)], 260., 1, W::Werk(40., &[(Korn, 1)], &[(Mehl, 1)]), &[], 0.),
            Handwerkerhaus => p("Handwerkerhaus", [8., 10.], &[(Stein, 5), (Stamm, 4), (Bretter, 6)], 220., 0, W::Keine, &[], 0.),
            Marktplatz => p("Marktplatz", [18., 18.], &[(Stein, 10), (Stamm, 4), (Bretter, 6)], 210., 0, W::Keine, &[], 0.),
            Taverne => p("Taverne", [10., 12.], &[(Stein, 8), (Stamm, 6), (Bretter, 10)], 310., 1, W::Ausschank, &[], 0.),
            Wachturm => p("Wachturm", [5., 5.], &[(Stein, 12), (Stamm, 4), (Bretter, 4)], 240., 4, W::Wache, &[], 0.),
            Holzfaeller => p("Holzfäller", [4., 4.], &[(Stamm, 2)], 35., 2, W::Wald, &[Forsthuette], 9.),
            Saege => p("Säge", [4., 5.], &[(Stamm, 3)], 50., 1, W::Werk(46., &[(Stamm, 1)], &[(Bretter, 3)]), &[Forsthuette], 9.),
            Foerster => p("Förster", [4., 4.], &[(Stamm, 1), (Bretter, 2)], 40., 1, W::Pflanzen, &[Forsthuette], 9.),
            Fischer => p("Fischer", [3., 8.], &[(Stamm, 2), (Bretter, 2)], 50., 2, W::Angeln, &[Uferhaus], 12.),
            Salzerei => p("Salzerei", [4., 5.], &[(Stamm, 2), (Bretter, 4)], 70., 1, W::Werk(60., &[(Fisch, 3), (Salz, 1)], &[(Salzfisch, 3)]), &[Uferhaus], 9.),
            Acker => p("Acker", [12., 16.], &[(Stamm, 1)], 60., 1, W::Acker, &[Bauernhof], 34.),
            Weide => p("Weide", [14., 14.], &[(Stamm, 4)], 70., 1, W::Weide, &[Bauernhof], 34.),
            Ochsenstall => p("Ochsenstall", [5., 7.], &[(Stamm, 4), (Bretter, 4)], 100., 1, W::Fuhre, &[Bauernhof], 12.),
            Steinbruch => p("Steinbruch", [9., 9.], &[(Stamm, 3)], 60., 2, W::Bruch, &[Berghuette], 40.),
            Stollen => p("Stollen", [7., 8.], &[(Stamm, 6), (Bretter, 6)], 160., 2, W::Stollen, &[Berghuette], 40.),
            Backstube => p("Backstube", [5., 5.], &[(Stein, 4), (Stamm, 2), (Bretter, 2)], 90., 1, W::Werk(52., &[(Mehl, 1)], &[(Brot, 2)]), &[Muehle, Handwerkerhaus], 11.),
            Schmiede => {
                p("Schmiede", [5., 6.], &[(Stein, 6), (Stamm, 3), (Bretter, 2)], 110., 1, W::Werk(110., &[(Eisen, 1), (Brennholz, 1)], &[(Werkzeug, 2)]), &[Handwerkerhaus], 11.)
            }
            Weinberg => p("Weinberg", [11., 7.5], &[(Stamm, 4), (Stein, 3)], 110., 0, W::Keine, &[], 0.),
            Kelter => p("Kelter", [5., 6.], &[(Stein, 4), (Bretter, 5)], 120., 0, W::Keine, &[Weinberg], 18.),
            Hopfengarten => p("Hopfengarten", [6., 6.], &[(Stamm, 4)], 90., 0, W::Keine, &[Braukeller, Bauernhof], 14.),
            Braukeller => p("Brauhaus", [5., 6.], &[(Stein, 6), (Bretter, 4)], 110., 1, W::Werk(80., &[(Korn, 1), (Brennholz, 1)], &[(Bier, 2)]), &[Handwerkerhaus, Taverne], 12.),
            Karrenschuppen => p("Karrenschuppen", [6., 6.], &[(Stamm, 3), (Bretter, 6)], 90., 2, W::Fuhre, &[Lager, Burg], 26.),
            Keller => p("Keller", [5., 5.], &[(Stein, 8), (Bretter, 2)], 100., 0, W::Keine, &[Lager, Taverne], 12.),
            Gaestekammer => p("Gästekammer", [5., 6.], &[(Stein, 3), (Stamm, 3), (Bretter, 6)], 120., 0, W::Keine, &[Taverne], 12.),
            Vorposten => p("Vorposten", [5., 5.], &[(Stamm, 5), (Bretter, 8)], 150., 0, W::Keine, &[], 0.),
            Mauer => p("Mauer", [5., 1.2], &[(Stamm, 1)], 26., 0, W::Keine, &[], 0.),
            Tor => p("Tor", [4.4, 2.4], &[(Stamm, 2), (Bretter, 2)], 90., 0, W::Keine, &[], 0.),
            Weg => p("Weg", [4., 2.6], &[(Stein, 1)], 26., 0, W::Keine, &[], 0.),
            Eckturm => p("Eckturm", [3.4, 3.4], &[(Stamm, 2), (Bretter, 1)], 70., 0, W::Keine, &[], 0.),
            Pranger => p("Pranger", [3.2, 2.8], &[(Stamm, 2), (Bretter, 2)], 85., 0, W::Keine, &[], 0.),
            Garten => p("Garten", [6., 5.], &[(Stamm, 2), (Bretter, 4)], 120., 0, W::Keine, &[], 0.),
            Kapelle => p("Kapelle", [3.5, 4.9], &[(Stein, 8), (Stamm, 4), (Bretter, 4)], 210., 0, W::Keine, &[], 0.),
            Festplatz => p("Festplatz", [7., 7.], &[(Stamm, 4), (Bretter, 8)], 165., 0, W::Keine, &[], 0.),
            Gaestehaus => p("Gästehaus", [11., 9.], &[(Stein, 10), (Stamm, 8), (Bretter, 16)], 900., 1, W::Herberge, &[], 0.),
            Brunnenhaus => p("Brunnenhaus", [5.2, 5.2], &[(Stein, 12), (Stamm, 4), (Bretter, 8)], 520., 0, W::Keine, &[], 0.),
            Glockenturm => p("Glockenturm", [4.6, 4.6], &[(Stein, 24), (Stamm, 4), (Bretter, 8), (Eisen, 2)], 900., 0, W::Keine, &[], 0.),
            Marktkreuz => p("Marktkreuz", [3.4, 3.4], &[(Stein, 16), (Eisen, 1), (Tuch, 1)], 480., 0, W::Keine, &[], 0.),
            // The price of the first stone; what comes after it, the master says himself.
            Stadtkirche => p("Stadtkirche", [15., 22.], &[(Stein, 20), (Stamm, 6), (Bretter, 8)], 2400., 0, W::Keine, &[], 0.),
            Bergfried => p("Bergfried", [6., 4.], &[(Stein, 14), (Stamm, 4), (Bretter, 6)], 900., 0, W::Keine, &[], 0.),
            Palas => p("Palas", [6., 4.], &[(Stein, 28), (Stamm, 8), (Bretter, 14)], 1700., 0, W::Keine, &[], 0.),
            Rundtuerme => p("Rundtürme", [6., 4.], &[(Stein, 40), (Stamm, 8), (Bretter, 12)], 2200., 0, W::Keine, &[], 0.),
            Stadtburg => p("Stadtburg", [6., 4.], &[(Stein, 60), (Stamm, 12), (Bretter, 24)], 3200., 0, W::Keine, &[], 0.),
        }
    }
    pub fn name(self) -> &'static str {
        self.plan().name
    }
    /// How far the roof reaches over the walls at most: left, right, behind and at the front. Nothing where there is none.
    pub fn traufe(self) -> Option<[f32; 4]> {
        Some(match self {
            Burg => [0.85, 0.85, 0.2, 0.4],
            Lager => [0.72, 0.72, 0.27, 0.27],
            Wohnhaus => [0.72, 0.8, 0.95, 1.61],
            Forsthuette => [0.35, 0.35, 0., 1.14],
            Uferhaus => [0., 0., 0.07, 0.29],
            Bauernhof => [0.89, 0.89, 1.03, 1.03],
            Berghuette => [0.82, 0.82, 0.89, 1.74],
            Muehle => [0., 0., 0., 0.53],
            Handwerkerhaus => [0.85, 0.85, 0.89, 1.67],
            Taverne => [0.88, 0.88, 1.16, 1.74],
            Wachturm | Vorposten => [0.62; 4],
            Holzfaeller => [0.69, 0.69, 0.77, 0.77],
            Saege => [0.66, 0.66, 0.61, 1.4],
            Foerster => [0.4, 0.4, 0.55, 0.],
            Salzerei => [0.57, 0.57, 0.44, 1.06],
            Ochsenstall => [0.71, 0.71, 0.8, 0.8],
            Stollen => [0.38, 0.43, 0.78, 0.],
            Backstube => [0.22, 0.22, 0., 1.8],
            Schmiede => [0.6, 0.6, 0.68, 1.32],
            Braukeller | Kelter => [0.56, 0.56, 0.64, 1.27],
            Karrenschuppen => [0.59, 0.59, 0.65, 0.65],
            Gaestekammer => [0.8, 0.8, 0.83, 1.74],
            Keller => [0.; 4],
            // The walk runs along the inner side.
            Mauer => [0., 0., 1.2, 0.2],
            Tor => [0., 0., 0.4, 0.],
            Eckturm => [0.8; 4],
            Brunnenhaus => [0.35; 4],
            Gaestehaus => [0.8, 0.84, 0.89, 1.42],
            Glockenturm => [0.2; 4],
            Kapelle => [0.; 4],
            _ => return None,
        })
    }
    /// What one piece of work wears off the tools of the house, of one in all. Nobody needs any to keep watch or to pull a cart.
    pub fn abnutzung(self) -> Option<f32> {
        match self {
            Muehle | Backstube | Braukeller | Saege | Salzerei => Some(0.02),
            Holzfaeller | Steinbruch | Stollen => Some(0.015),
            Foerster | Fischer => Some(0.01),
            Acker | Weide => Some(0.008),
            _ => None,
        }
    }
    pub fn anbau(self) -> bool {
        !self.plan().an.is_empty()
    }
    /// Shelters one can walk under; the others are walls.
    pub fn offen(self) -> bool {
        matches!(
            self,
            Holzfaeller | Saege | Foerster | Fischer | Acker | Weide | Weinberg | Kelter | Hopfengarten | Steinbruch | Marktplatz | Tor | Weg | Pranger | Garten | Festplatz
        ) || self.burgteil()
    }
    pub fn burgteil(self) -> bool {
        Self::BURG.contains(&self)
    }
    /// Work goes on inside, on the stage or in the pit: whoever is there steps onto closed ground.
    pub(crate) fn begehbar(self) -> bool {
        matches!(self, Fischer | Schmiede | Backstube | Salzerei | Braukeller | Steinbruch | Stollen | Muehle | Karrenschuppen)
    }
    /// Built in rows with the mouse held down.
    pub fn reihe(self) -> bool {
        matches!(self, Mauer | Tor | Weg | Eckturm)
    }
    /// Open at the sides with a floor of stone: the hill would come up through it, so its ground is dug level first.
    pub(crate) fn planiert(self) -> bool {
        matches!(self, Marktplatz | Lager)
    }
    /// Finds room on a slope, because its ground is dug level: whatever has walls and a floor.
    pub(crate) fn am_hang(self) -> bool {
        self.traufe().is_some() && !self.planiert() && !self.reihe() && !self.burgteil() && !matches!(self, Burg | Stollen | Stadtkirche)
    }
    /// Steeper than this under a house and its lowest corner would hang in the air (the plinth reaches 0.8 m down): then the ground is dug level.
    /// Where the floor lies open until the walls are up, the hill would come up through it even earlier.
    pub(crate) fn krumm(self) -> f32 {
        if matches!(self, Muehle | Schmiede | Wachturm | Vorposten | Braukeller | Kelter | Salzerei | Karrenschuppen | Backstube | Ochsenstall) { 0.8 } else { 1.2 }
    }
    pub fn lager(self) -> bool {
        matches!(self, Lager | Burg | Keller)
    }
    /// Loads that find room there.
    pub fn platz(self) -> u16 {
        match self {
            Burg => 120,
            Lager => 160,
            Keller => 90,
            Marktplatz => 80,
            Hopfengarten => crate::not::DOLDEN[1],
            Wohnhaus => 24,
            Taverne | Kelter => 24,
            _ => 14,
        }
    }
    pub fn betten(self) -> usize {
        match self {
            Wohnhaus => 5,
            _ => 0,
        }
    }
    pub fn weise(self) -> Weise {
        self.plan().weise
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Betrieb {
    Steht,
    Bedarf,
    Immer,
}
/// What one sees at a house without any text.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lage {
    Bau,
    WartetBau(Ware),
    Arbeitet,
    Feierabend,
    Steht,
    KeineHand,
    Fehlt(Ware),
    Voll,
    Genug,
    KeinBaum,
    /// The vein below is worked out.
    Leer,
    /// Trees still stand on the plot.
    Roden,
    /// Corn grows by itself.
    Waechst,
    /// Nothing to sow at this time.
    Winterruhe,
    /// Burns, or has burnt and waits for boards.
    Kaputt,
    Ruht,
    Bewohnt,
}
/// The ladder at a house and the places on its roof. The picture knows the shape and tells.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dach {
    pub fuss: Ort,
    /// Where one looks from the foot of the ladder.
    pub blick: Ort,
    /// Metres on the ladder up to the eaves.
    pub hoch: f32,
    /// Metres on the roof from the ladder to each place.
    pub wege: Vec<f32>,
    /// The roof is laid while the house grows from here to there.
    pub von: f32,
    pub bis: f32,
}
/// The hub of the sails over the floor of the mill, and how far a sail reaches from it. The carpenters build it like this.
pub const NABE: f32 = 8.28;
pub const RUTE: f32 = 5.86;
/// How deep the sails come down so far beside the axle.
pub fn fluegel_tief(x: f32) -> f32 {
    NABE - (RUTE * RUTE - x * x).max(0.).sqrt()
}
/// Metres a second on a ladder, with a load and without.
pub const STEIGT: f32 = 0.375;
pub const KLETTERT: f32 = 0.45;
impl Dach {
    pub fn offen(&self, fortschritt: f32) -> bool {
        (self.von..self.bis - 1e-3).contains(&fortschritt)
    }
    /// Which place the row that is laid now belongs to.
    pub fn stelle(&self, fortschritt: f32) -> usize {
        let n = self.wege.len().max(1);
        ((n as f32 * (fortschritt - self.von) / (self.bis - self.von)).max(0.) as usize).min(n - 1)
    }
}
