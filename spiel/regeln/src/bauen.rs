//! What can be built: sizes, prices, places for hands and what they make.
use crate::land::{Land, N};
use crate::leute::{Tun, Wirkung};
use crate::strasse::{Decke, naechster};
use crate::welt::Stelle;
use crate::{Ort, Vorrat, Ware, Ware::*, Welt, abstand};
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
}
use Art::*;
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
    /// Seconds of work of one builder.
    pub muehe: f32,
    pub haende: u8,
    pub weise: Weise,
    /// The houses it leans on; none for a house of its own.
    pub an: &'static [Art],
    /// How far from that house it may stand.
    pub weit: f32,
}
impl Art {
    pub const ALLE: [Art; 42] = [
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
    ];
    /// What the castle gains with each rank.
    pub const BURG: [Art; 4] = [Bergfried, Palas, Rundtuerme, Stadtburg];
    pub fn plan(self) -> Plan {
        let p = |name, mass, preis, muehe, haende, weise, an: &'static [Art], weit| Plan { name, mass, preis, muehe, haende, weise, an, weit };
        use Weise as W;
        match self {
            Burg => p("Burg", [26., 26.], &[], 0., 0, W::Keine, &[], 0.),
            Lager => p("Lager", [8., 10.], &[(Stamm, 5), (Bretter, 6)], 300., 0, W::Keine, &[], 0.),
            Wohnhaus => p("Wohnhaus", [7., 9.], &[(Stamm, 4), (Bretter, 6)], 360., 0, W::Keine, &[], 0.),
            Forsthuette => p("Forsthütte", [7., 8.], &[(Stamm, 4)], 160., 0, W::Keine, &[], 0.),
            Uferhaus => p("Uferhaus", [7., 8.], &[(Stamm, 3), (Bretter, 3)], 220., 0, W::Keine, &[], 0.),
            Bauernhof => p("Bauernhof", [9., 13.], &[(Stamm, 6), (Bretter, 8)], 460., 0, W::Keine, &[], 0.),
            Berghuette => p("Berghütte", [7., 8.], &[(Stamm, 4), (Bretter, 3)], 240., 0, W::Keine, &[], 0.),
            Muehle => p("Mühle", [8., 8.], &[(Stein, 6), (Stamm, 4), (Bretter, 8)], 520., 1, W::Werk(40., &[(Korn, 1)], &[(Mehl, 1)]), &[], 0.),
            Handwerkerhaus => p("Handwerkerhaus", [8., 10.], &[(Stein, 5), (Stamm, 4), (Bretter, 6)], 440., 0, W::Keine, &[], 0.),
            Marktplatz => p("Marktplatz", [18., 18.], &[(Stein, 10), (Stamm, 4), (Bretter, 6)], 420., 0, W::Keine, &[], 0.),
            Taverne => p("Taverne", [10., 12.], &[(Stein, 8), (Stamm, 6), (Bretter, 10)], 620., 1, W::Ausschank, &[], 0.),
            Wachturm => p("Wachturm", [5., 5.], &[(Stein, 12), (Stamm, 4), (Bretter, 4)], 480., 4, W::Wache, &[], 0.),
            Holzfaeller => p("Holzfäller", [4., 4.], &[(Stamm, 2)], 70., 2, W::Wald, &[Forsthuette], 9.),
            Saege => p("Säge", [4., 5.], &[(Stamm, 3)], 100., 1, W::Werk(46., &[(Stamm, 1)], &[(Bretter, 3)]), &[Forsthuette], 9.),
            Foerster => p("Förster", [4., 4.], &[(Stamm, 1), (Bretter, 2)], 80., 1, W::Pflanzen, &[Forsthuette], 9.),
            Fischer => p("Fischer", [3., 8.], &[(Stamm, 2), (Bretter, 2)], 100., 2, W::Angeln, &[Uferhaus], 12.),
            Salzerei => p("Salzerei", [4., 5.], &[(Stamm, 2), (Bretter, 4)], 140., 1, W::Werk(60., &[(Fisch, 3), (Salz, 1)], &[(Salzfisch, 3)]), &[Uferhaus], 9.),
            Acker => p("Acker", [12., 16.], &[(Stamm, 1)], 120., 1, W::Acker, &[Bauernhof], 34.),
            Weide => p("Weide", [14., 14.], &[(Stamm, 4)], 140., 1, W::Weide, &[Bauernhof], 34.),
            Ochsenstall => p("Ochsenstall", [5., 7.], &[(Stamm, 4), (Bretter, 4)], 200., 1, W::Fuhre, &[Bauernhof], 12.),
            Steinbruch => p("Steinbruch", [9., 9.], &[(Stamm, 3)], 120., 2, W::Bruch, &[Berghuette], 40.),
            Stollen => p("Stollen", [7., 8.], &[(Stamm, 6), (Bretter, 6)], 320., 2, W::Stollen, &[Berghuette], 40.),
            Backstube => p("Backstube", [5., 5.], &[(Stein, 4), (Stamm, 2), (Bretter, 2)], 180., 1, W::Werk(52., &[(Mehl, 1)], &[(Brot, 2)]), &[Muehle, Handwerkerhaus], 11.),
            Schmiede => {
                p("Schmiede", [5., 6.], &[(Stein, 6), (Stamm, 3), (Bretter, 2)], 220., 1, W::Werk(110., &[(Eisen, 1), (Brennholz, 1)], &[(Werkzeug, 2)]), &[Handwerkerhaus], 11.)
            }
            Braukeller => {
                p("Braukeller", [5., 6.], &[(Stein, 6), (Bretter, 4)], 220., 1, W::Werk(80., &[(Korn, 1), (Brennholz, 1)], &[(Bier, 2)]), &[Handwerkerhaus, Taverne], 12.)
            }
            Karrenschuppen => p("Karrenschuppen", [6., 6.], &[(Stamm, 3), (Bretter, 6)], 180., 2, W::Fuhre, &[Lager, Burg], 26.),
            Keller => p("Keller", [5., 5.], &[(Stein, 8), (Bretter, 2)], 200., 0, W::Keine, &[Lager, Taverne], 12.),
            Gaestekammer => p("Gästekammer", [5., 6.], &[(Stein, 3), (Stamm, 3), (Bretter, 6)], 240., 0, W::Keine, &[Taverne], 12.),
            Vorposten => p("Vorposten", [5., 5.], &[(Stamm, 5), (Bretter, 8)], 300., 0, W::Keine, &[], 0.),
            Mauer => p("Mauer", [5., 1.2], &[(Stamm, 1)], 26., 0, W::Keine, &[], 0.),
            Tor => p("Tor", [4.4, 2.4], &[(Stamm, 2), (Bretter, 2)], 90., 0, W::Keine, &[], 0.),
            Weg => p("Weg", [4., 2.6], &[(Stein, 1)], 26., 0, W::Keine, &[], 0.),
            Eckturm => p("Eckturm", [3.4, 3.4], &[(Stamm, 2), (Bretter, 1)], 70., 0, W::Keine, &[], 0.),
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
            Braukeller => [0.56, 0.56, 0.64, 1.27],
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
            _ => return None,
        })
    }
    pub fn anbau(self) -> bool {
        !self.plan().an.is_empty()
    }
    /// Shelters one can walk under; the others are walls.
    pub fn offen(self) -> bool {
        matches!(self, Holzfaeller | Saege | Foerster | Fischer | Acker | Weide | Steinbruch | Marktplatz | Tor | Weg) || self.burgteil()
    }
    pub fn burgteil(self) -> bool {
        Self::BURG.contains(&self)
    }
    /// Work goes on inside, on the stage or in the pit: whoever is there steps onto closed ground.
    pub(crate) fn begehbar(self) -> bool {
        matches!(self, Fischer | Schmiede | Backstube | Salzerei | Braukeller | Steinbruch | Stollen | Muehle)
    }
    /// Built in rows with the mouse held down.
    pub fn reihe(self) -> bool {
        matches!(self, Mauer | Tor | Weg | Eckturm)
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
            Wohnhaus => 24,
            Taverne => 24,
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
#[derive(Clone, Serialize, Deserialize)]
pub struct Bau {
    pub id: u32,
    pub art: Art,
    pub ort: Ort,
    pub dreh: f32,
    pub saat: u64,
    /// The house it leans on.
    pub an: Option<u32>,
    /// 0 staked out, 1 done.
    pub fortschritt: f32,
    pub lager: Vorrat,
    /// What of the price is already in its walls.
    pub verbaut: Vorrat,
    pub betrieb: Betrieb,
    /// Where the woodcutter goes to, moved with the mouse.
    pub revier: Ort,
    /// Tools wear down; below zero the work goes slowly.
    pub geschirr: f32,
    /// Growth on field, garden and pasture; ore left in the mountain.
    pub wuchs: f32,
    /// Loads that stand ripe.
    pub reif: u16,
    /// How many it bore when it got ripe. Zero again as soon as the stubble is dug over.
    #[serde(default)]
    pub garben: u16,
    /// How many things of its yard stand already, the garden last. ALLES once nothing is missing.
    #[serde(default = "alles")]
    pub hof_steht: u8,
    /// The basket behind the anglers: 0 none, 1 empty, then one more for each fish in it.
    #[serde(default)]
    pub korb: u8,
    /// Fish and bread that already lay here at midnight.
    #[serde(default)]
    pub(crate) gestern: [u16; 2],
    pub schatz: Option<Ware>,
    /// The smith makes weapons instead of tools.
    pub waffen: bool,
    /// The guard has empty hands: weapons first, whatever the switch says.
    #[serde(default)]
    pub eilig: bool,
    pub abriss: bool,
    #[serde(default)]
    pub dach: Option<Dach>,
    #[serde(default)]
    pub schmuck: Option<crate::meister::Schmuck>,
    /// Seconds since somebody last worked here.
    pub ruhe: f32,
    #[serde(default)]
    pub kalt_bis: u32,
    /// Successor and first working day.
    #[serde(default)]
    pub lehre: Option<(u32, u32)>,
    /// How far the castle has grown, 0 to 4.
    #[serde(default)]
    pub stufe: u8,
    /// The middle line of a road, what it is made of, and whether it crosses a brook.
    #[serde(default)]
    pub zug: Vec<Ort>,
    #[serde(default)]
    pub decke: Decke,
    #[serde(default)]
    pub bruecke: bool,
    #[serde(default)]
    pub wehr: Option<crate::ring::Wehr>,
    /// The day, counted from one, on which each angler last chopped his hole.
    #[serde(default)]
    pub loch: [u32; 2],
    /// How high the flames are, how much the fire has eaten, and boards that lie ready to mend it.
    #[serde(default)]
    pub brand: f32,
    #[serde(default)]
    pub schaden: f32,
    #[serde(default)]
    pub(crate) bretter: u16,
    /// What tree each trunk of the pile comes from, see Ding.
    #[serde(default)]
    pub hoelzer: Vec<u8>,
    #[serde(default)]
    pub tenne: Option<crate::tenne::Tenne>,
    #[serde(default)]
    pub stube: Option<crate::stube::Stube>,
    /// The wash hangs on the line.
    #[serde(default)]
    pub waesche: bool,
    /// Where ox and wagon stood when they were last unhitched, and the day the axles were last greased.
    #[serde(default)]
    pub gespann: Option<[crate::Ort; 2]>,
    #[serde(default)]
    pub pflege: u32,
    #[serde(default)]
    pub kirche: Option<crate::kirche::Kirchenbau>,
}
/// From here on the yard of an open workshop has its dry stone wall.
pub(crate) const HOFMAUER: f32 = 0.07;
impl Bau {
    /// Whether this good leaves the house as its work.
    pub fn macht(&self, w: Ware) -> bool {
        if let Some((_, _, aus)) = self.rezept() {
            return aus.iter().any(|x| x.0 == w);
        }
        match self.art.weise() {
            Weise::Wald => matches!(w, Stamm | Brennholz),
            Weise::Angeln => w == Fisch,
            Weise::Acker => w == Korn,
            Weise::Weide => w == Wolle,
            Weise::Bruch => w == Stein,
            Weise::Stollen => self.schatz == Some(w),
            _ => false,
        }
    }
    /// Another trunk on top of the pile.
    pub(crate) fn stapelt(&mut self, holz: u8) {
        self.hoelzer.resize((self.lager[Stamm] as usize).saturating_sub(1), 0);
        self.hoelzer.push(holz);
    }
    /// The one just taken off the pile.
    pub(crate) fn oberster(&mut self) -> u8 {
        self.hoelzer.resize(self.lager[Stamm] as usize + 1, 0);
        self.hoelzer.pop().unwrap()
    }
    pub(crate) fn hofmauer(&self) -> bool {
        matches!(self.art, Holzfaeller | Saege | Foerster | Steinbruch) && self.fortschritt > HOFMAUER
    }
    pub fn fertig(&self) -> bool {
        self.fortschritt >= 1. && !self.abriss
    }
    /// From the frame of the house to the valley.
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    pub fn tuer(&self) -> Ort {
        let m = self.mass();
        self.welt(match self.art {
            // Loads for a wall are laid down on our side of it.
            Mauer | Tor | Eckturm if self.wehr.is_some() => [0., -m[1] / 2. - 0.9],
            Marktplatz => [0., 2.8],
            Acker | Weide | Weg => [0., 0.],
            Fischer => [0., -m[1] / 2. - 0.6],
            // Where the carpenters have hung the door, and at the foot of its steps.
            Wohnhaus => match (self.saat % 8 * 7919 + self.art as u64) % 8 {
                1 => [-1.25, m[1] / 2. + 1.7],
                2 => [1.25, m[1] / 2. + 0.9],
                _ => [-1.25, m[1] / 2. + 0.9],
            },
            Handwerkerhaus => [1.93, m[1] / 2. + 1.1],
            Gaestehaus => [crate::gasthaus::KAMMERN[1], m[1] / 2. + 0.9],
            Bauernhof => [2.49, m[1] / 2. + 1.1],
            Berghuette => [1.68, m[1] / 2. + 2.2],
            // The west door, or the one in the boards that close the nave as long as there is no tower.
            Stadtkirche if !self.im_turm() => [0., 6.3],
            Stadtkirche => [0., m[1] / 2. + 1.],
            _ => [0., m[1] / 2. + 0.9],
        })
    }
    /// Up the steps, an arm's length from the leaf, and where to look from there.
    pub(crate) fn klopfplatz(&self) -> [Ort; 2] {
        // How far out the leaf hangs, and the fist from the shoulder.
        const BLATT: [f32; 8] = [3.95, 4.11, 4.37, 4.04, 4.29, 3.97, 4.22, 4.29];
        let k = ((self.saat % 8 * 7919 + self.art as u64) % 8) as usize;
        let x = if k == 2 { 1.29 } else { -1.21 } - 0.19;
        [BLATT[k] + 0.58, 0.].map(|z| self.welt([x, z]))
    }
    /// On the square every good has its own spot along two edges, and the way it lies there. It stays free if there is none.
    /// Before a dwelling each has its own place in the row beside the door, so nothing jumps when something is added.
    fn stapel(&self, w: Ware) -> Option<(Ort, f32)> {
        if self.art == Wohnhaus && self.fertig() {
            // Two rows of baskets along the wall. Cloth, tools and whatever else would suffer stands in the parlour.
            const DRAUSSEN: [Ware; 6] = [Kohl, Fisch, Brot, Salzfisch, Bier, Korn];
            let k = DRAUSSEN.into_iter().position(|x| x == w)?;
            let m = self.mass();
            // Beside a bench there is room for two abreast.
            let (n, weit, tief) = if self.hausbank() { (2, 0.95, 0.85) } else { (3, 1.25, 0.9) };
            let p = [(m[0] / 2. - 0.8 - weit * (k % n) as f32) * self.reihe(), m[1] / 2. + 0.75 + tief * (k / n) as f32];
            return Some((self.welt(p), self.dreh + std::f32::consts::PI));
        }
        if self.art != Marktplatz || !self.fertig() {
            return None;
        }
        // The long goods lie at the ends.
        const REIHE: [Ware; crate::WAREN] =
            [Korn, Bier, Tuch, Bretter, Brot, Kohl, Fisch, Stamm, Werkzeug, Salzfisch, Stein, Mehl, Wolle, Eisen, Salz, Wein, Brennholz, Kohle, Waffen, Glas];
        let k = REIHE.iter().position(|x| *x == w)?;
        let (entlang, aussen) = (8.1 - 1.7 * (k % 4) as f32, 9.75 + 1.7 * (k / 8) as f32);
        let (p, w) = if k / 4 % 2 == 0 { ([entlang, aussen], 0.) } else { ([aussen, entlang], std::f32::consts::FRAC_PI_2) };
        Some((self.welt(p), self.dreh + w))
    }
    pub fn drin(&self, p: Ort, rand: f32) -> bool {
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        // Half the diagonal of the largest building, plus the rotated margin.
        if d[0].abs().max(d[1].abs()) > 19. + 1.5 * rand.max(0.) {
            return false;
        }
        if !self.zug.is_empty() {
            return naechster(&self.zug, p).0 <= self.decke.breite() / 2. + rand;
        }
        let (s, c) = self.dreh.sin_cos();
        let m = self.mass();
        (d[0] * c - d[1] * s).abs() <= m[0] / 2. + rand && (d[0] * s + d[1] * c).abs() <= m[1] / 2. + rand
    }
    /// A line that runs between two houses without touching their walls: its direction from this one to the other,
    /// the room between the walls, and how far either roof reaches into it. The line with the most room for the roofs.
    fn zwischenraum(&self, b: &Bau) -> Option<(Ort, f32, [f32; 2])> {
        let (u, v) = (self.art.traufe()?, b.art.traufe()?);
        let achsen = |b: &Bau| {
            let (s, c) = b.dreh.sin_cos();
            [[c, -s], [s, c]]
        };
        let reicht = |b: &Bau, d: Ort, u: [f32; 4]| {
            let (m, a) = (b.mass(), achsen(b));
            [0, 1].iter().fold((0., 0.), |(w, t), &k| {
                let x = a[k][0] * d[0] + a[k][1] * d[1];
                (w + x.abs() * m[k] / 2., t + x.abs() * u[2 * k + (x > 0.) as usize])
            })
        };
        let weg = [b.ort[0] - self.ort[0], b.ort[1] - self.ort[1]];
        achsen(self)
            .into_iter()
            .chain(achsen(b))
            .map(|a| {
                let l = a[0] * weg[0] + a[1] * weg[1];
                let d = if l < 0. { [-a[0], -a[1]] } else { a };
                let ((w1, t1), (w2, t2)) = (reicht(self, d, u), reicht(b, [-d[0], -d[1]], v));
                (d, l.abs() - w1 - w2, [t1, t2])
            })
            .filter(|x| x.1 > 0.)
            .max_by(|a, b| (a.1 - a.2[0] - a.2[1]).total_cmp(&(b.1 - b.2[0] - b.2[1])))
    }
    /// Does the roof of one run into the roof of the other?
    pub fn dach_stoesst_an(&self, b: &Bau) -> bool {
        self.art.traufe().is_some() && b.art.traufe().is_some() && self.zwischenraum(b).is_none_or(|(_, frei, [a, b])| a + b > frei)
    }
    /// Too close even for shortened eaves? Neighbours may saw off half of what they reach out, see `enge_dachraender`;
    /// the castle and the walk along the wall do not give way. More room than that would cost the village its square.
    pub(crate) fn dach_zu_nah(&self, b: &Bau) -> bool {
        if self.art.traufe().is_none() || b.art.traufe().is_none() {
            return false;
        }
        let starr = [self, b].iter().any(|h| h.art.wehr() || h.art == Burg);
        self.zwischenraum(b).is_none_or(|(_, frei, [u, v])| (u + v) * if starr { 1. } else { 0.5 } > frei)
    }
    /// Where the goods stand in rows that found no room inside.
    pub(crate) fn vor_der_wand(&self, p: Ort) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let (d, m) = ([p[0] - self.ort[0], p[1] - self.ort[1]], self.mass());
        let (x, z) = ((d[0] * c - d[1] * s) * self.reihe(), d[0] * s + d[1] * c);
        self.fertig() && !self.art.reihe() && (-5. ..0.2).contains(&(x - m[0] / 2.)) && (0. ..2.2).contains(&(z - m[1] / 2.))
    }
    /// Where the sails of a mill sweep.
    pub fn im_fluegel(&self, p: Ort, rand: f32) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let (x, z) = (p[0] - self.ort[0], p[1] - self.ort[1]);
        self.art == Muehle && (x * c - z * s).abs() < RUTE + 0.15 + rand && (3.4 - rand..5.2 + rand).contains(&(x * s + z * c))
    }
    /// What grows here has to go for the house, and before a gate for the road as well.
    pub fn im_weg_steht(&self, p: Ort) -> bool {
        if self.art == Tor {
            let (s, c) = self.dreh.sin_cos();
            let (x, z) = (p[0] - self.ort[0], p[1] - self.ort[1]);
            if (x * c - z * s).abs() < 2.8 && (x * s + z * c).abs() < 9. {
                return true;
            }
        }
        // The crown is wider than the trunk.
        self.im_fluegel(p, 2.) || self.drin(p, if self.art == Weg { 0.2 } else { 1.2 })
    }
    /// The same for a tree with all its branches: none of them hangs through the battlements or over the walk.
    /// Nor once it has grown: what is cleared must not depend on when somebody looks.
    pub fn baum_stoert(&self, t: &crate::Baum) -> bool {
        self.im_weg_steht(t.ort) || self.wehr.is_some() && self.drin(t.ort, crate::land::KRONE)
    }
    /// A piece of wall is as long as it was drawn.
    pub fn mass(&self) -> [f32; 2] {
        let m = self.art.plan().mass;
        match &self.wehr {
            Some(w) if self.art != Eckturm => [abstand(w.a, w.b), m[1]],
            _ => m,
        }
    }
    pub fn preis(&self) -> Vorrat {
        Vorrat::von(&self.posten())
    }
    /// How far the walls could rise with what lies here.
    pub fn deckel(&self) -> f32 {
        let (mut da, mut ganz) = (0, 0);
        let mut luecke = false;
        for &(w, n) in self.posten().iter() {
            ganz += n;
            let hier = (self.verbaut[w] + self.lager[w]).min(n);
            if !luecke {
                da += hier;
            }
            luecke |= hier < n;
        }
        if ganz == 0 { 1. } else { da as f32 / ganz as f32 }
    }
    pub fn fehlt(&self, w: Ware) -> u16 {
        self.preis()[w].saturating_sub(self.verbaut[w] + self.lager[w])
    }
    /// Puts into the walls what the progress has reached.
    pub(crate) fn verbauen(&mut self) -> Vorrat {
        let plan = self.posten();
        let ganz: u16 = plan.iter().map(|p| p.1).sum();
        let mut soll = (self.fortschritt * ganz as f32 - 1e-3).ceil().max(0.) as u16;
        let mut weg = Vorrat::default();
        for &(w, n) in plan.iter() {
            let t = n.min(soll);
            soll -= t;
            if t > self.verbaut[w] {
                let k = self.lager.nimm(w, t - self.verbaut[w]);
                self.verbaut[w] += k;
                weg[w] += k;
            }
        }
        weg
    }
    /// Not one stone of it is set.
    pub fn unberuehrt(&self) -> bool {
        self.fortschritt <= 0. && self.verbaut.summe() == 0
    }
    /// Loads that fit in; a grown castle has deeper cellars.
    pub fn raum(&self) -> u16 {
        self.art.platz() + BURGKELLER * self.stufe as u16
    }
    /// The stubble goes under with the first spade, bed by bed.
    pub(crate) fn umgraben(&mut self) {
        if self.wuchs >= 0.2 {
            self.garben = 0;
        }
    }
    /// The reapers' way through the field, in metres from the first stalk: up one swath and down the next.
    pub fn mahd(&self, s: f32) -> (Ort, f32) {
        let s = s.clamp(0.3, MAHD - 0.3);
        let k = (s / BAHN).floor();
        let (rest, hin) = (s - k * BAHN, if k as i32 % 2 == 0 { 1. } else { -1. });
        (self.welt([(k + 0.5) * SCHWAD - FELD[0], hin * (rest - BAHN / 2.)]), self.dreh + if hin > 0. { 0. } else { std::f32::consts::PI })
    }
    /// The sheaves of this year. Older saves do not know them, but how low the field is.
    pub fn ernte(&self) -> u16 {
        if self.garben > 0 || self.reif == 0 { self.garben } else { self.reif + (30. * (0.97 - self.wuchs)).max(0.) as u16 }
    }
    /// Where on that way a place is.
    pub fn mahd_bei(&self, ort: Ort) -> f32 {
        let (s, c) = self.dreh.sin_cos();
        let d = [ort[0] - self.ort[0], ort[1] - self.ort[1]];
        let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
        let k = ((x + FELD[0]) / SCHWAD).floor().clamp(0., 4.);
        k * BAHN + BAHN / 2. + if k as i32 % 2 == 0 { z } else { -z }
    }
    /// How far along that way the corn has been cut, and how far it will be with the next sheaf.
    pub fn schnitt(&self) -> (f32, f32) {
        let ganz = self.ernte().max(1) as f32;
        let ab = ganz - self.reif as f32;
        (ab / ganz * MAHD, (ab + 1.).min(ganz) / ganz * MAHD)
    }
    pub fn frei(&self) -> u16 {
        self.raum().saturating_sub(self.lager.summe())
    }
}
/// A yard that is complete, as in every older save.
pub const ALLES: u8 = u8::MAX;
fn alles() -> u8 {
    ALLES
}
/// Half of what is sown of a field, the breadth of one swath, its length, and all of them.
pub const FELD: [f32; 2] = [5.5, 7.5];
pub const SCHWAD: f32 = 2.2;
pub const BAHN: f32 = 2. * FELD[1];
pub const MAHD: f32 = 5. * BAHN;
/// Why a house cannot stand here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nein {
    Fremd,
    Wasser,
    Hang,
    Belegt,
    Fels,
    /// Across the water or behind the cliff: nobody gets there.
    KeinWeg,
    KeinWasser,
    KeinFels,
    ZuWeit,
    Voll,
    Gesperrt,
    Taler,
    Ausverkauft,
    /// Built, but not all of the line.
    Luecke,
    /// A road meets a wall where there is no gate.
    Mauer,
}
impl Land {
    /// The floor of a house: high enough that no grass grows through it.
    pub fn boden_unter(&self, art: Art, ort: Ort, dreh: f32) -> f32 {
        if art == Fischer {
            return 0.5;
        }
        let m = art.plan().mass;
        let (s, c) = dreh.sin_cos();
        let (mut tief, mut hoch) = (f32::MAX, f32::MIN);
        for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0., 0.)] {
            let (x, z) = (x * m[0], z * m[1]);
            let y = self.y([ort[0] + x * c + z * s, ort[1] - x * s + z * c]);
            (tief, hoch) = (tief.min(y), hoch.max(y));
        }
        hoch.min(tief + 0.75).max((tief + hoch) / 2.) + 0.04
    }
}
impl Welt {
    /// Houses that stand closer than their roofs are wide share the room between them: how far each may still reach over its walls,
    /// left, right, behind and at the front. Whoever has room all around is not in the list.
    pub fn enge_dachraender(&self) -> std::collections::HashMap<u32, [f32; 4]> {
        let mut eng = std::collections::HashMap::new();
        let haeuser: Vec<&Bau> = self.bauten.iter().filter(|b| b.art.traufe().is_some()).collect();
        for (i, a) in haeuser.iter().enumerate() {
            for b in &haeuser[i + 1..] {
                let weite = |b: &Bau| crate::laenge(b.mass()[0], b.mass()[1]) / 2. + 1.9;
                if a.art.wehr() && b.art.wehr() || abstand(a.ort, b.ort) > weite(a) + weite(b) || !a.dach_stoesst_an(b) {
                    continue;
                }
                let Some((d, frei, u)) = a.zwischenraum(b) else { continue };
                let frei = (frei - 0.05).max(0.);
                // Walls and the castle do not give way.
                let starr = |b: &Bau| b.art.wehr() || b.art == Burg;
                let (fa, fb) = match (starr(a), starr(b)) {
                    (true, _) => (1., (frei - u[0]).max(0.) / u[1].max(0.01)),
                    (_, true) => ((frei - u[1]).max(0.) / u[0].max(0.01), 1.),
                    _ => (frei / (u[0] + u[1]).max(0.01), frei / (u[0] + u[1]).max(0.01)),
                };
                for (h, d, f) in [(a, d, fa), (b, [-d[0], -d[1]], fb)] {
                    if starr(h) || f >= 1. {
                        continue;
                    }
                    let voll = h.art.traufe().unwrap();
                    let (s, c) = h.dreh.sin_cos();
                    let e = eng.entry(h.id).or_insert(voll);
                    for (k, x) in [d[0] * c - d[1] * s, d[0] * s + d[1] * c].into_iter().enumerate() {
                        if x.abs() > 0.05 {
                            let k = 2 * k + (x > 0.) as usize;
                            e[k] = e[k].min(voll[k] * f);
                        }
                    }
                }
            }
        }
        eng
    }
    /// Where two fields touch, one fence is enough: the stretches each of them leaves out, one bit for each,
    /// front, back, left, right, in the order the carpenter puts them up. A meadow keeps its own, for the sheep's sake.
    pub fn doppelte_zaeune(&self) -> std::collections::HashMap<u32, u32> {
        // Middle of each stretch and where it looks out. The gate is in the middle of the front.
        let felder = |b: &Bau| {
            let [m, t] = b.mass();
            let mut alle: Vec<(Ort, Ort, bool)> = vec![];
            for (l, d, u) in [(m, t, [1f32, 0f32]), (m, t, [-1., 0.]), (t, m, [0., 1.]), (t, m, [0., -1.])] {
                let (n, aus) = ((l / 2.) as i32, [-u[1], u[0]]);
                for i in 0..n {
                    let a = (l - 0.156) / n as f32 * (i as f32 + 0.5 - n as f32 / 2.);
                    let ort = [aus[0] * (d / 2. - 0.078) + u[0] * a, aus[1] * (d / 2. - 0.078) + u[1] * a];
                    alle.push((ort, aus, u[0] == 1. && (i == n / 2 || i == n / 2 - 1)));
                }
            }
            alle
        };
        let zaun: Vec<&Bau> = self.bauten.iter().filter(|b| matches!(b.art, Acker | Weide)).collect();
        let mut ohne = std::collections::HashMap::new();
        for a in &zaun {
            // Only a finished fence can stand in for another.
            let nachbarn: Vec<&&Bau> = zaun.iter().filter(|b| b.fertig() && (b.art == Weide, a.id) > (a.art == Weide, b.id) && abstand(a.ort, b.ort) < 24.).collect();
            let mut weg = 0;
            for (k, (p, aus, tor)) in felder(a).into_iter().enumerate() {
                let (s, c) = a.dreh.sin_cos();
                let welt = |v: Ort| [v[0] * c + v[1] * s, v[1] * c - v[0] * s];
                let (q, blick) = (welt(p), welt(aus));
                let q = [a.ort[0] + q[0], a.ort[1] + q[1]];
                let steht = nachbarn.iter().any(|b| {
                    let (s, c) = b.dreh.sin_cos();
                    let hin = |v: Ort| [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
                    let (r, blick) = (hin([q[0] - b.ort[0], q[1] - b.ort[1]]), hin(blick));
                    felder(b).into_iter().any(|(f, aus, tor)| {
                        let (x, z) = (r[0] - f[0], r[1] - f[1]);
                        let (quer, laengs) = (x * aus[0] + z * aus[1], x * aus[1] - z * aus[0]);
                        !tor && aus[0] * blick[0] + aus[1] * blick[1] < -0.95 && (-0.3..1.1).contains(&quer) && laengs.abs() < 1.05
                    })
                });
                weg |= u32::from(!tor && steht) << k;
            }
            if weg != 0 {
                ohne.insert(a.id, weg);
            }
        }
        ohne
    }
    /// Where a good lies on the square: beside the stall that sells it, or in its own spot.
    /// Before a dwelling nothing stands on the road, in somebody's cabbage or in the wet: then it goes inside.
    pub fn stapel(&self, b: &Bau, w: Ware) -> Option<(Ort, f32)> {
        let platz = b.stapel(w)?;
        let p = platz.0;
        let im_weg = |h: &Bau| h.id != b.id && !matches!(h.art, Weg | Marktplatz) && (h.drin(p, 0.4) || h.im_garten(p, 0.4));
        // Nor where one would have to stand in a wall or in the neighbour's house to reach them.
        let zugestellt = || !self.karte.frei(davor(platz));
        if b.art == Wohnhaus && (self.land.fest(p) > 0 || self.land.nass(p) || self.land.am_bach(p, 0.4) || self.bauten.iter().any(im_weg) || zugestellt()) {
            return None;
        }
        let Some(s) = self.staende.iter().find(|s| s.ware == w && b.art == Marktplatz) else { return Some(platz) };
        let v = (s.blick[0] - s.platz[0]).atan2(s.blick[1] - s.platz[1]);
        let (x, z) = v.sin_cos();
        Some(([s.platz[0] + 0.7 * x + 1.95 * z, s.platz[1] + 0.7 * z - 1.95 * x], v))
    }
    /// Where one stands to put a good down or to pick it up, and where it lies.
    pub(crate) fn griff(&self, b: &Bau, w: Ware) -> (Ort, Ort) {
        match self.stapel(b, w) {
            Some(s) => (davor(s), s.0),
            // A wall is served from our side of it, unless only the other one can be reached.
            None if b.wehr.is_some() => {
                let [innen, aussen] = [b.tuer(), [2. * b.ort[0] - b.tuer()[0], 2. * b.ort[1] - b.tuer()[1]]];
                (if !self.karte.frei(innen) && self.karte.frei(aussen) { aussen } else { innen }, b.ort)
            }
            None => b.eingabe(w).filter(|_| b.fertig()).unwrap_or((b.tuer(), b.ort)),
        }
    }
    pub fn bau(&self, id: u32) -> Option<&Bau> {
        self.bauten.binary_search_by_key(&id, |b| b.id).ok().map(|i| &self.bauten[i])
    }
    pub fn bau_mut(&mut self, id: u32) -> Option<&mut Bau> {
        self.bauten.binary_search_by_key(&id, |b| b.id).ok().map(|i| &mut self.bauten[i])
    }
    /// Does any path lead there? The map only knows ground that hangs together.
    pub(crate) fn erreichbar(&self, b: &Bau) -> bool {
        self.karte.nah(b.tuer()).is_some()
    }
    /// Checks a place. For what leans on a house, the house comes back.
    pub fn pruefe(&self, art: Art, ort: Ort, dreh: f32) -> Result<Option<u32>, Nein> {
        if !self.erlaubt(art) {
            return Err(Nein::Gesperrt);
        }
        self.grund_passt(art, ort, dreh)
    }
    /// The ground alone, whether somebody knows how to build it yet or not.
    pub(crate) fn grund_passt(&self, art: Art, ort: Ort, dreh: f32) -> Result<Option<u32>, Nein> {
        self.grund_passt_mit(art, ort, dreh, None)
    }
    /// The same, as if one more house already stood there.
    fn grund_passt_mit(&self, art: Art, ort: Ort, dreh: f32, dazu: Option<&Bau>) -> Result<Option<u32>, Nein> {
        let plan = art.plan();
        let probe = Bau { ort, dreh, ..self.leer(art) };
        let (w, t) = (plan.mass[0] / 2., plan.mass[1] / 2.);
        let weite = |m: [f32; 2]| crate::laenge(m[0], m[1]) / 2.;
        // Only what stands near can be in the way; its garden reaches a little further.
        let nahe: Vec<&Bau> = self.bauten.iter().chain(dazu).filter(|b| abstand(b.ort, ort) < weite(plan.mass) + weite(b.mass()) + 10.).collect();
        let zusatz = if art.anbau() || art.reihe() { 0.1 } else { 1.2 };
        // Nothing with a roof stands where sails turn. The new one reaches a hand further than its walls.
        let flach = |a: Art| matches!(a, Acker | Weide | Weg | Marktplatz);
        if art == Muehle && (-6..=6).any(|k| nahe.iter().any(|b| !flach(b.art) && b.drin(probe.welt([k as f32, 4.3]), 1.4))) {
            return Err(Nein::Belegt);
        }
        // Between the lowest sail and the ground a man with a sack on his shoulders walks upright.
        if art == Muehle {
            let hof = self.land.boden_unter(art, ort, dreh);
            if (-8..=8).map(|k| k as f32 * 0.5).any(|x| self.land.y(probe.welt([x, 4.4])) - hof > crate::bauen::fluegel_tief(x) - 2.2) {
                return Err(Nein::Hang);
            }
        }
        // Roofs keep clear of each other, and of the walk along the wall.
        if !art.reihe() && nahe.iter().any(|b| b.dach_zu_nah(&probe)) {
            return Err(Nein::Belegt);
        }
        // Carts turn before the castle gate.
        let vor_dem_tor = |p: Ort| {
            let b = &self.bauten[0];
            let (s, c) = b.dreh.sin_cos();
            let (x, z) = (p[0] - b.ort[0], p[1] - b.ort[1]);
            (x * c - z * s).abs() < 3.2 && (0. ..b.mass()[1] / 2. + 8.).contains(&(x * s + z * c))
        };
        let fuss = |p: Ort| -> Result<f32, Nein> {
            if Land::feld(p).is_none() {
                return Err(Nein::Fremd);
            }
            if nahe.iter().any(|b| b.drin(p, zusatz) && !(art.reihe() && b.art.reihe())) || self.im_weg(art, p, &nahe) || !flach(art) && nahe.iter().any(|b| b.im_fluegel(p, 0.5)) {
                return Err(Nein::Belegt);
            }
            if (self.land.fest(p) > 0 || vor_dem_tor(p)) && !art.reihe() {
                return Err(Nein::Belegt);
            }
            let g = &self.land.gebiete[self.land.gebiet(p)];
            if g.eigen == (art == Vorposten) || art == Vorposten && g.lager.is_some() {
                return Err(Nein::Fremd);
            }
            Ok(self.land.y(p))
        };
        // The corners tell most of it.
        for p in [[0., 0.], [-w, -t], [w, -t], [-w, t], [w, t]] {
            fuss(probe.welt(p))?;
        }
        let (mut tief, mut hoch, mut nass, mut fels, mut n) = (f32::MAX, f32::MIN, 0, 0, 0);
        let (a, b) = ((w * 2.).ceil() as i32, (t * 2.).ceil() as i32);
        for j in 0..=b {
            for i in 0..=a {
                let p = probe.welt([-w + 2. * w * i as f32 / a as f32, -t + 2. * t * j as f32 / b as f32]);
                let y = fuss(p)?;
                (tief, hoch) = (tief.min(y), hoch.max(y));
                nass += (y < 0.2 || self.land.im_bach(p)) as i32;
                fels += self.land.ist_fels(p) as i32;
                n += 1;
            }
        }
        // The doorstep and the first steps from it stay dry, and so do the corners.
        if art.traufe().is_some() && !matches!(art, Mauer | Tor | Eckturm | Stollen) {
            let d = {
                let (s, c) = dreh.sin_cos();
                let d = [probe.tuer()[0] - ort[0], probe.tuer()[1] - ort[1]];
                [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
            };
            // Which side a dwelling has its door on shows only when it stands.
            let (seiten, weit) = if art == Wohnhaus { ([-1.25, 1.25], t + 2.3) } else { ([d[0]; 2], d[1] + 0.6) };
            let schwelle = seiten.iter().flat_map(|x| [-0.8, 0.8].map(|q| x + q)).flat_map(|x| [t + 0.4, (t + weit) / 2., weit].map(|z| [x, z]));
            let ecken = [[-w, -t], [w, -t], [-w, t], [w, t], [-w, 0.], [w, 0.], [0., -t]];
            if schwelle.chain(ecken).map(|p| probe.welt(p)).any(|p| self.land.y(p) < 0.2 || self.land.am_bach(p, 0.35)) {
                return Err(Nein::Wasser);
            }
        }
        // A house comes with its garden, on one side or the other.
        if art == Wohnhaus && !(0..2).any(|k| self.garten_passt(&Bau { saat: k, ..probe.clone() })) {
            return Err(Nein::Belegt);
        }
        match art {
            Fischer => {
                // Two side by side look like one gone wrong, and the lines tangle.
                if self.bauten.iter().chain(dazu).any(|b| b.art == Fischer && abstand(b.ort, ort) < STEGE) {
                    return Err(Nein::Belegt);
                }
                // Bank at one end, deep enough water under most of the stage and past its head.
                let nass = [[-1.2, t], [1.2, t], [0., t + 1.5], [0., t * 0.5], [0., 0.]].iter().all(|p| self.land.nass(probe.welt(*p)));
                if !nass || self.land.nass(probe.welt([0., -t])) {
                    return Err(Nein::KeinWasser);
                }
            }
            Steinbruch if fels * 6 < n => return Err(Nein::KeinFels),
            // The hill begins behind the yard and does not swell through it, and the way in stays open.
            Steinbruch
                if {
                    let boden = self.land.boden_unter(art, ort, dreh) + 0.1;
                    (0..54).any(|k| self.land.y(probe.welt([(k % 9) as f32 - 4., (k / 9) as f32 * 0.95 - 0.95])) > boden)
                } =>
            {
                return Err(Nein::Hang);
            }
            Steinbruch
                if (-2..=2)
                    .filter(|k| {
                        let p = probe.welt([*k as f32 * 1.5, t + 1.6]);
                        !self.land.nass(p) && !nahe.iter().any(|b| b.drin(p, 0.6) && !flach(b.art))
                    })
                    .count()
                    < 4 =>
            {
                return Err(Nein::Belegt);
            }
            Stollen if self.ader_bei(ort).is_none() => return Err(Nein::KeinFels),
            // The rails and the heap need dry ground before the mouth.
            Stollen
                if (0..15).any(|k| {
                    let p = probe.welt([(k % 3) as f32 * 1.6 - 1.6, t + 0.4 + (k / 3) as f32]);
                    self.land.nass(p) || self.land.im_bach(p) || self.land.am_bach(p, 0.5)
                }) =>
            {
                return Err(Nein::Wasser);
            }
            _ if nass > 0 || art == Uferhaus && tief < 0.45 => return Err(Nein::Wasser),
            Steinbruch | Stollen => {}
            // A boulder under a corner goes into the foundation.
            Stadtkirche if fels * 2 <= n => {}
            _ if fels * 12 > n => return Err(Nein::Fels),
            _ => {}
        }
        if art == Uferhaus && !(0..16).any(|k| self.land.nass([ort[0] + 13. * (k as f32 * 0.393).sin(), ort[1] + 13. * (k as f32 * 0.393).cos()])) {
            return Err(Nein::KeinWasser);
        }
        // A mountain hut without rock or ore helps nobody.
        if art == Berghuette && !self.fels_nah(ort, 26.) && !self.adern.iter().any(|a| abstand(a.ort, ort) < 26.) {
            return Err(Nein::KeinFels);
        }
        let zuviel = match art {
            Acker | Weide => 4.2,
            Steinbruch | Stollen | Fischer => 9.,
            Marktplatz => 2.8,
            // Dug level before the first stone is laid.
            Stadtkirche => 4.,
            Mauer | Tor | Weg | Eckturm => 5.,
            _ => 1.9,
        };
        if hoch - tief > zuviel {
            return Err(Nein::Hang);
        }
        if !self.erreichbar(&probe) {
            return Err(Nein::KeinWeg);
        }
        if !art.anbau() {
            return Ok(None);
        }
        let mut nein = Nein::ZuWeit;
        let mut eltern: Vec<_> = self.bauten.iter().filter(|b| plan.an.contains(&b.art) && b.fertig() && !b.abriss).map(|b| (abstand(b.ort, ort), b.id)).collect();
        eltern.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, id) in eltern {
            if d > plan.weit + 3. {
                break;
            }
            if self.bauten.iter().filter(|b| b.an == Some(id)).count() < ANBAUTEN {
                return Ok(Some(id));
            }
            nein = Nein::Voll;
        }
        Err(nein)
    }
    fn fels_nah(&self, ort: Ort, weit: f32) -> bool {
        (0..160).any(|k| {
            let (r, a) = (weit * ((k + 1) as f32 / 160.).sqrt(), k as f32 * 2.399);
            let p = [ort[0] + r * a.sin(), ort[1] + r * a.cos()];
            Land::feld(p).is_some() && self.land.ist_fels(p) && self.land.gebiete[self.land.gebiet(p)].eigen
        })
    }
    /// Would this find a place beside a house put up here? The same search as `ringsum`, with the house already standing.
    pub fn taugt(&self, haus: Art, ort: Ort, dreh: f32, art: Art) -> bool {
        let steht = Bau { ort, dreh, ..self.leer(haus) };
        (0..700).any(|k| {
            let (o, hang) = self.rundum(art, ort, k);
            // The house itself is not there yet, so nothing is near enough.
            [hang, hang + 0.6].iter().any(|&d| matches!(self.grund_passt_mit(art, o, d, Some(&steht)), Ok(_) | Err(Nein::ZuWeit | Nein::Voll)))
        })
    }
    /// Would all of these find room beside it, one after the other? What is still to be learned counts as well.
    pub fn traegt_alle(&self, haus: Art, ort: Ort, dreh: f32, an: &[Art]) -> bool {
        let mut w = self.clone();
        (w.offen, w.rang) = (crate::wunsch::REIHE.len() - 1, crate::wunsch::Rang::Stadt);
        w.bauten.push(Bau { id: u32::MAX, ort, dreh, fortschritt: 1., ..self.leer(haus) });
        an.iter().enumerate().all(|(k, &a)| {
            let Some((ort, dreh)) = w.anbauplaetze(a).into_iter().find(|p| w.grund_passt(a, p.0, p.1) == Ok(Some(u32::MAX))) else { return false };
            w.bauten.push(Bau { id: u32::MAX - 1 - k as u32, ort, dreh, an: Some(u32::MAX), fortschritt: 1., ..self.leer(a) });
            true
        })
    }
    /// The places tried around a house, and which way each slopes.
    fn rundum(&self, art: Art, um: Ort, k: usize) -> (Ort, f32) {
        let (r, a) = (6. + (k as f32 / 700.).sqrt() * (art.plan().weit - 4.), k as f32 * 2.399);
        let o = [um[0] + r * a.sin(), um[1] + r * a.cos()];
        let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
        (o, (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.)))
    }
    /// A vein on our own land is worth nothing where no mine can stand: it moves on until there is room for one.
    /// Is there room for a mine at a vein here?
    pub(crate) fn stollenplatz(&self, a: Ort) -> bool {
        (0..160).any(|k| {
            let (r, v) = ((k as f32).sqrt() * 0.62, k as f32 * 2.399);
            let o = [a[0] + r * v.sin(), a[1] + r * v.cos()];
            let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
            let hang = (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
            matches!(self.grund_passt(Stollen, o, hang), Ok(_) | Err(Nein::ZuWeit | Nein::Voll))
        })
    }
    pub(crate) fn adern_erreichbar(&mut self) {
        for i in 0..self.adern.len() {
            let a = self.adern[i].ort;
            let g = self.land.gebiet(a);
            if !self.land.gebiete[g].eigen || self.stollenplatz(a) {
                continue;
            }
            for k in 1..120 {
                let (r, v) = (0.45 * k as f32, k as f32 * 2.4);
                let o = [a[0] + r * v.sin(), a[1] + r * v.cos()];
                if self.land.nass(o) || self.land.gebiet(o) != g || abstand(o, self.bauten[0].ort) < 24. {
                    continue;
                }
                self.adern[i].ort = o;
                if self.stollenplatz(o) {
                    break;
                }
            }
        }
    }
    /// The nearest places in a growing circle, never two on one spot.
    fn ringsum(&self, art: Art, b: &Bau, anzahl: usize, aus: &mut Vec<(Ort, f32)>) {
        let abst = art.plan().mass[0].max(art.plan().mass[1]) + 1.;
        let vorher = aus.len();
        // What leans on a neighbour in the end is a place all the same, but only where there is no other.
        for fremd in [false, true] {
            for k in 0..700 {
                // Quarry and mine open downhill, fields lie along the slope.
                let (o, hang) = self.rundum(art, b.ort, k);
                if aus.iter().any(|p| abstand(p.0, o) < abst) {
                    continue;
                }
                for d in if matches!(art, Steinbruch | Stollen) { [hang, hang + 0.6] } else { [b.dreh, hang] } {
                    if self.pruefe(art, o, d).is_ok_and(|x| x == Some(b.id) || fremd && x.is_some()) {
                        aus.push((o, d));
                        break;
                    }
                }
                if aus.len() >= anzahl {
                    return;
                }
            }
            if aus.len() > vorher {
                return;
            }
        }
    }
    /// How many fields find room at this farm, done or not, looked for up to `n`.
    pub(crate) fn feldplaetze(&self, hof: &Bau, n: usize) -> usize {
        let mut aus = vec![];
        self.ringsum(Acker, hof, n, &mut aus);
        aus.len()
    }
    /// Places around a house where this could lean: the picture lights them up.
    pub fn anbauplaetze(&self, art: Art) -> Vec<(Ort, f32)> {
        let plan = art.plan();
        let mut aus = Vec::new();
        for b in self.bauten.iter().filter(|b| plan.an.contains(&b.art) && b.fertig()) {
            let m = b.mass();
            let [w, t] = plan.mass;
            let viertel = std::f32::consts::FRAC_PI_2;
            if art == Fischer {
                // The stage leads from the bank straight out over the water.
                let gut = (0..14 * 24).find_map(|k| {
                    let (r, a) = (3. + (k / 24) as f32 * 0.8, k as f32 * viertel / 6.);
                    let o = [b.ort[0] + r * a.sin(), b.ort[1] + r * a.cos()];
                    let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
                    let dreh = (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
                    (self.pruefe(art, o, dreh) == Ok(Some(b.id))).then_some((o, dreh))
                });
                aus.extend(gut);
                continue;
            }
            if matches!(art, Steinbruch | Stollen | Acker | Weide) {
                let n = aus.len() + 3;
                self.ringsum(art, b, n, &mut aus);
                continue;
            }
            for k in 0..4 {
                let dreh = b.dreh + k as f32 * viertel;
                let nach = if k % 2 == 0 { m[1] } else { m[0] } / 2.;
                // The door side stays free; what leans there stands beside the door.
                let (u, v) = (b.art.traufe().unwrap_or_default(), art.traufe().unwrap_or_default());
                // Roof to roof with a hand between them, never one in the other.
                let raum = |u: f32, v: f32| (u + v + 0.1).max(0.6);
                let hinten = [u[3], u[1], u[2], u[0]][k];
                let versuche: [Ort; 7] = if k == 0 {
                    let x = m[0] / 2. + w / 2. + raum(u[1], v[0]);
                    let y = m[0] / 2. + w / 2. + raum(u[0], v[1]);
                    [[x, 0.6], [-y, 0.6], [x, -1.2], [-y, -1.2], [x, 2.], [-y, 2.], [x, -3.]]
                } else {
                    let r = raum(hinten, v[2]);
                    [[0., r], [1.6, r], [-1.6, r], [3.2, r], [-3.2, r], [0., r + 1.2], [1.6, r + 1.2]]
                };
                let (s, c) = dreh.sin_cos();
                // Its own door looks away from the house it leans on.
                let gut = versuche.into_iter().map(|[seite, raum]| (seite, nach + t / 2. + raum)).find_map(|(seite, weit)| {
                    let ort = [b.ort[0] + s * weit + c * seite, b.ort[1] + c * weit - s * seite];
                    (self.pruefe(art, ort, dreh) == Ok(Some(b.id))).then_some((ort, dreh))
                });
                aus.extend(gut);
            }
        }
        aus
    }
    pub(crate) fn leer(&self, art: Art) -> Bau {
        Bau {
            id: 0,
            art,
            ort: [0.; 2],
            dreh: 0.,
            saat: 0,
            an: None,
            fortschritt: 0.,
            lager: Vorrat::default(),
            verbaut: Vorrat::default(),
            betrieb: Betrieb::Bedarf,
            revier: [0.; 2],
            geschirr: 1.,
            wuchs: 0.,
            reif: 0,
            garben: 0,
            hof_steht: 0,
            korb: 0,
            gestern: [0; 2],
            schatz: None,
            waffen: false,
            eilig: false,
            abriss: false,
            dach: None,
            schmuck: None,
            ruhe: 999.,
            brand: 0.,
            schaden: 0.,
            bretter: 0,
            kalt_bis: 0,
            lehre: None,
            stufe: 0,
            zug: vec![],
            decke: Decke::Kies,
            bruecke: false,
            wehr: None,
            loch: [0; 2],
            hoelzer: vec![],
            tenne: Some(Default::default()),
            stube: None,
            waesche: false,
            gespann: None,
            pflege: 0,
            kirche: None,
        }
    }
    /// The next part of the castle, if the rank allows it and nobody builds one.
    pub fn burg_naechstes(&self) -> Option<Art> {
        let stufe = self.bauten[0].stufe as usize;
        let art = *Art::BURG.get(stufe)?;
        (self.rang as usize > stufe && !self.bauten.iter().any(|b| b.art.burgteil())).then_some(art)
    }
    /// Opens the masons' yard beside the gate.
    pub(crate) fn burg_ausbauen(&mut self) -> Result<(), Nein> {
        let art = self.burg_naechstes().ok_or(Nein::Gesperrt)?;
        let ort = self.burg_platz().ok_or(Nein::Belegt)?;
        let (id, dreh) = (self.bauten[0].id, self.bauten[0].dreh);
        self.setze(art, ort, dreh, Some(id), false);
        Ok(())
    }
    /// Beside the gate, else wherever around the hill the village has left a corner.
    pub(crate) fn burg_platz(&self) -> Option<Ort> {
        let b = &self.bauten[0];
        let nah = [[-9.5, 14.5], [10., 14.5], [-16.5, 6.], [16.5, 6.], [-16.5, -4.], [16.5, -4.], [0., 22.]].into_iter();
        let weit = (0..96).map(|i| (17. + (i / 16) as f32 * 3., i as f32 * 0.3927)).map(|(r, w)| [r * w.sin(), r * w.cos()]);
        let frei = |o: &Ort| self.land.y(*o) > 0.3 && !self.land.ist_fels(*o) && !self.bauten.iter().any(|h| h.id != b.id && (h.drin(*o, 3.6) || h.im_garten(*o, 3.)));
        nah.chain(weit).map(|p| b.welt(p)).find(frei)
    }
    /// A finished house at once, for tests only: nobody in the game can do this.
    #[doc(hidden)]
    pub fn stelle_hin(&mut self, art: Art, ort: Ort, dreh: f32) -> u32 {
        let an = self.pruefe(art, ort, dreh).ok().flatten();
        self.setze(art, ort, dreh, an, true)
    }
    /// A family in this house at once, for tests only as well.
    #[doc(hidden)]
    pub fn familie_hin(&mut self, koepfe: usize, haus: u32) {
        self.familie(koepfe, Some(haus), None);
    }
    pub(crate) fn setze(&mut self, art: Art, ort: Ort, dreh: f32, an: Option<u32>, fertig: bool) -> u32 {
        self.naechste += 1;
        let id = self.naechste;
        let saat = (self.zufall.zahl() * 1e6) as u64;
        let schatz = (art == Stollen).then(|| self.ader_bei(ort).map(|a| self.adern[a].was)).flatten();
        let mut b = Bau { id, ort, dreh, an, saat, schatz, revier: ort, ..self.leer(art) };
        if art == Stadtkirche {
            b.kirche = Some(crate::kirche::Kirchenbau::neu(self.tag() + 1, fertig));
            b.stufe = if fertig { crate::kirche::TEILE } else { 0 };
        }
        if art == Weg {
            // One piece by hand; whole roads bring their own line.
            (b.zug, b.decke) = (vec![b.welt([-2., 0.]), b.welt([2., 0.])], self.beste_decke());
        } else if art.wehr() {
            let l = if art == Eckturm { 0. } else { art.plan().mass[0] / 2. };
            b.wehr = Some(crate::ring::Wehr { a: b.welt([-l, 0.]), b: b.welt([l, 0.]), ..crate::ring::Wehr::neu() });
        }
        if fertig {
            b.fortschritt = 1.;
            b.verbaut = b.preis();
            // Whoever lives here already has a fence.
            b.hof_steht = ALLES;
        }
        let eben = fertig && matches!(art, Marktplatz | Stadtkirche);
        if matches!(art, Holzfaeller | Foerster) {
            b.revier = self.waldrand(ort).unwrap_or(ort);
        }
        if art == Wohnhaus && !self.garten_passt(&b) {
            b.saat ^= 1;
        }
        self.bauten.push(b);
        if eben {
            self.ebne(id, 1.);
        }
        self.gelaende_neu = true;
        self.hof_geaendert();
        id
    }
    /// Spades level the ground of a square: what is too high goes where it is too low.
    pub(crate) fn ebne(&mut self, id: u32, teil: f32) {
        use crate::land::N;
        let Some(b) = self.bau(id) else { return };
        let (mitte, m) = (b.ort, b.mass());
        let halb = N as f32 / 2.;
        let ecke = |k: usize| [(k % (N + 1)) as f32 - halb, (k / (N + 1)) as f32 - halb];
        let platz: Vec<usize> = (0..self.land.hoehe.len()).filter(|&k| b.drin(ecke(k), 0.6)).collect();
        let h = platz.iter().map(|&k| self.land.hoehe[k]);
        let (tief, hoch, summe) = h.fold((f32::MAX, f32::MIN, 0.), |(t, o, s), y| (t.min(y), o.max(y), s + y));
        if platz.is_empty() || hoch - tief < 0.05 {
            return;
        }
        let soll = (summe / platz.len() as f32).max(0.6);
        // A bank of four metres around it, but never under a neighbour's house.
        let rand: Vec<(usize, f32)> = (0..self.land.hoehe.len())
            .filter(|&k| b.drin(ecke(k), 4.6) && !b.drin(ecke(k), 0.6))
            // The brook beside it keeps its bed.
            .filter(|&k| !self.land.am_bach(ecke(k), 1.2))
            .filter(|&k| !self.bauten.iter().any(|x| x.id != id && !matches!(x.art, Acker | Weide | Weg) && x.drin(ecke(k), 0.8)))
            .map(|k| {
                let weg = (0..5).position(|i| b.drin(ecke(k), 0.6 + (i + 1) as f32 * 0.8)).unwrap_or(5) as f32;
                (k, 1. - (weg + 0.5) / 5.5)
            })
            .collect();
        let mut ufer = false;
        for (k, g) in platz.into_iter().map(|k| (k, 1.)).chain(rand) {
            let y = &mut self.land.hoehe[k];
            // A corner on dry land has a say in the wet field beside it.
            ufer |= *y < 0.6;
            *y += (soll - *y) * g * teil;
        }
        self.land.gestalt += 1;
        if ufer {
            self.land.eis_neu();
        }
        // To the corner of the bank, and as far again as a field asks for its slope.
        self.karte.umgegraben(&self.land, mitte, (m[0] / 2. + 4.6).hypot(m[1] / 2. + 4.6) + 3.);
        self.hof_geaendert();
    }
    /// The middle of the thickest wood nearby.
    pub(crate) fn waldrand(&self, ort: Ort) -> Option<Ort> {
        let reif: Vec<Ort> = self.land.baeume.iter().filter(|b| b.reif() && self.land.gebiete[self.land.gebiet(b.ort)].eigen && self.faellbar(b.ort)).map(|b| b.ort).collect();
        (0..120)
            .map(|k| {
                let (r, a) = (6. + (k / 12) as f32 * 8., k as f32 * 0.5236);
                let o = [ort[0] + r * a.sin(), ort[1] + r * a.cos()];
                (reif.iter().filter(|b| abstand(**b, o) < REVIER).count().min(60) as f32 - r * 0.55, o)
            })
            .filter(|x| reif.iter().any(|b| abstand(*b, x.1) < REVIER))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Fields that walls take away.
    pub(crate) fn waende(&self) -> Vec<bool> {
        let mut w = vec![false; N * N];
        self.waende_haeuser(&mut w);
        self.wehr_waende(&mut w);
        w
    }
    pub(crate) fn waende_haeuser(&self, w: &mut [bool]) {
        for b in self.bauten.iter().filter(|b| !b.art.offen() && !b.art.wehr()) {
            for (ort, dreh, mass) in b.kaesten() {
                wand(w, ort, dreh, mass, 0.15);
            }
        }
        // On a slope the yard of an open workshop ends in a dry stone wall. The way in at the front stays level.
        for b in self.bauten.iter().filter(|b| b.hofmauer()) {
            let [x, z] = b.art.plan().mass.map(|l| l / 2.);
            let ecken = [[-x, -z], [x, -z], [-x, z], [x, z], [0., 0.]].map(|p| self.land.y(b.welt(p)));
            let (tief, hoch) = ecken.iter().fold((f32::MAX, f32::MIN), |(t, h), &y| (t.min(y), h.max(y)));
            let hof = hoch.min(tief + 0.75).max((tief + hoch) / 2.);
            let n = ((x + z) * 8.) as i32;
            for k in 0..n {
                let t = k as f32 / n as f32 * 4.;
                let u = t.fract() * 2. - 1.;
                let p = match t as u32 {
                    0 => [u * x, -z - 0.1],
                    1 => [u * x, z + 0.1],
                    2 => [-x - 0.1, u * z],
                    _ => [x + 0.1, u * z],
                };
                let o = b.welt(p);
                if (p[1] < z || p[0].abs() > 1.6)
                    && self.land.y(o) < hof - 0.32
                    && let Some(f) = Land::feld(o)
                {
                    w[f] = true;
                }
            }
        }
        // The well in the middle of the square.
        for b in self.bauten.iter().filter(|b| b.art == Marktplatz && b.fertig()) {
            for k in 0..25 {
                let p = [b.ort[0].floor() + (k % 5) as f32 - 1.5, b.ort[1].floor() + (k / 5) as f32 - 1.5];
                if let Some(f) = Land::feld(p).filter(|&f| abstand(Land::ort(f), b.ort) < 2.05) {
                    w[f] = true;
                }
            }
        }
        for &(ort, dreh, mass) in &self.gestelle {
            wand(w, ort, dreh, mass, 0.4);
        }
        self.hofwaende(w);
    }
    /// Hands that belong to a workplace.
    pub fn haende(&self, id: u32) -> usize {
        self.leute.iter().filter(|m| m.arbeit == Some(id)).count()
    }
    /// Guards of a tower for whom no spear stands in the rack.
    pub fn unbewaffnet(&self, turm: &Bau) -> u16 {
        (self.haende(turm.id) as u16).saturating_sub(turm.lager[Waffen])
    }
    /// The tools of a workplace are worn out.
    pub fn stumpf(&self, b: &Bau) -> bool {
        b.geschirr <= 0. && b.fertig() && b.art.plan().haende > 0 && !matches!(b.art, Schmiede | Wachturm)
    }
    /// So many times as long everything takes there. Before the first tool was ever forged here nobody knows better.
    pub fn bremst(&self, b: &Bau) -> f32 {
        if self.stumpf(b) && self.geschichte.gemacht[Werkzeug as usize] > 0 { crate::leute::STUMPF } else { 1. }
    }
    /// Workplaces with worn tools, and nothing in store to replace them.
    pub fn werkzeugnot(&self) -> usize {
        let n = self.bauten.iter().filter(|b| self.stumpf(b)).count();
        n.saturating_sub(self.bestand(Werkzeug) as usize)
    }
    /// All loads of a good that lie in stores and workshops.
    pub fn bestand(&self, w: Ware) -> u32 {
        self.bauten.iter().filter(|b| b.fertig() && !matches!(b.art, Wohnhaus | Marktplatz)).map(|b| b.lager[w] as u32).sum()
    }
    /// What the families have carried home already.
    pub fn daheim(&self, w: Ware) -> u32 {
        self.bauten.iter().filter(|b| b.fertig() && b.art == Wohnhaus).map(|b| b.lager[w] as u32).sum()
    }
    /// The same for whoever reads it: in our stores and in the homes, each with what is on its way there in somebody's hands.
    /// A board between saw and store lies nowhere, but it is not gone.
    pub fn gezaehlt(&self, w: Ware) -> [u32; 2] {
        let mut n = [self.bestand(w), self.daheim(w)];
        for m in &self.leute {
            let Some((_, k)) = m.traegt.filter(|t| t.0 == w) else { continue };
            let Some(id) = m.plan.iter().find_map(|t| if let Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), x, _)) = t { (*x == w).then_some(*id) } else { None }) else { continue };
            match self.bau(id).filter(|b| b.fertig()).map(|b| b.art) {
                Some(Wohnhaus) => n[1] += k as u32,
                None | Some(Marktplatz) => {}
                Some(_) => n[0] += k as u32,
            }
        }
        n
    }
    /// How much of a good the village wants to have in store.
    pub fn ziel(&self, w: Ware) -> u32 {
        let h = self.haushalte.len() as u32;
        let winterlich = matches!(self.jahreszeit(), 2 | 3);
        self.kerben[w as usize].unwrap_or(0) as u32
            + match w {
                // Once a wall is spoken of, the first palings are put by before anybody draws the line.
                Stamm => 8 + h / 2 + self.wehr_bedarf(Stamm) + if !self.ring.gibt_es && self.eingefuehrt(Mauer) { 24 } else { 0 },
                Brennholz => h * if winterlich { 8 } else { 4 },
                Bretter => 12 + h,
                Stein => 14 + h / 2 + self.wehr_bedarf(Stein),
                Korn => h * 12,
                Mehl => 4 + h / 2,
                Brot => 4 + h * 5 / 4,
                Kohl => h * 8,
                Fisch => 4 + h * 3 / 2,
                Salzfisch => h * 4,
                Bier => 4 + h,
                Werkzeug => 4 + h / 3,
                Waffen => self.dorf().filter(|m| self.ist_wache(m)).count().max(4) as u32,
                Eisen | Kohle => 20,
                _ => 30,
            }
    }
    /// Trees that still stand on this plot.
    pub(crate) fn zu_roden(&self, b: &Bau) -> impl Iterator<Item = usize> {
        self.land.baeume.iter().enumerate().filter(|(_, t)| (t.gefaellt.is_none() || t.liegt()) && b.baum_stoert(t)).map(|x| x.0)
    }
    /// No load is on its way, on the ground or available in a store.
    pub fn baustoff_fehlt(&self, b: &Bau) -> bool {
        matches!(self.lage(b.id), Lage::WartetBau(x) if self.kommt(b.id, x) == 0 && self.quelle(b.ort, x, 1, Some(b.id)).is_none())
    }
    /// Pieces of this good that building sites still wait for, with nothing on its way.
    pub fn am_bau_fehlt(&self, w: Ware) -> u16 {
        self.bauten.iter().filter(|b| !b.fertig() && !b.abriss && b.wehr.is_none()).map(|b| b.fehlt(w).saturating_sub(self.kommt(b.id, w))).sum()
    }
    /// Sites come before the saw: no trunk for boards nobody waits for while a house waits for the trunk.
    pub(crate) fn saege_wartet(&self, b: &Bau) -> bool {
        b.art == Saege && self.am_bau_fehlt(Stamm) > 0 && self.bestand(Bretter) >= self.am_bau_fehlt(Bretter) as u32
    }
    pub fn lage(&self, id: u32) -> Lage {
        let Some(b) = self.bau(id) else { return Lage::Ruht };
        if !b.fertig() {
            if b.abriss {
                return Lage::Bau;
            }
            // The master waits for his thalers.
            if b.kirche.is_some() && !b.kirche_baut() {
                return Lage::Ruht;
            }
            if self.zu_roden(b).next().is_some() {
                return Lage::Roden;
            }
            // Only the lodge has people of its own; a wall is built by whoever is free.
            if b.stufe > 0 && b.stellen() > 0 && self.haende(id) == 0 {
                return Lage::KeineHand;
            }
            if b.fortschritt < b.deckel() - 1e-3 {
                return Lage::Bau;
            }
            return b.posten().iter().find(|p| b.fehlt(p.0) > 0).map_or(Lage::Bau, |p| Lage::WartetBau(p.0));
        }
        if !b.heil() {
            return Lage::Kaputt;
        }
        let plan = b.art.plan();
        if plan.haende == 0 {
            return if b.art == Wohnhaus && self.haushalte.iter().any(|h| h.haus == Some(id)) { Lage::Bewohnt } else { Lage::Ruht };
        }
        if b.betrieb == Betrieb::Steht {
            // Not everything that stands still was told to.
            return if b.art == Stollen && self.ader_bei(b.ort).is_none() { Lage::Leer } else { Lage::Steht };
        }
        if self.tag() < b.kalt_bis || self.haende(id) == 0 {
            return Lage::KeineHand;
        }
        if b.stapel_voll() {
            return Lage::Voll;
        }
        // Guards who hold nothing but their breath.
        if b.art == Wachturm {
            let holt = self.kommt(id, Waffen) > 0 || self.quelle(b.ort, Waffen, 1, Some(id)).is_some();
            return if self.unbewaffnet(b) > 0 && !holt { Lage::Fehlt(Waffen) } else { Lage::Arbeitet };
        }
        if b.ruhe < 25. {
            return Lage::Arbeitet;
        }
        if let Some(nein) = self.hindernis(b) {
            return nein;
        }
        if self.nacht() { Lage::Feierabend } else { Lage::Arbeitet }
    }
    /// What keeps a workplace from its work.
    pub(crate) fn hindernis(&self, b: &Bau) -> Option<Lage> {
        if b.stapel_voll() {
            return Some(Lage::Voll);
        }
        let genug = |aus: Ware| b.betrieb == Betrieb::Bedarf && self.bestand(aus) >= self.ziel(aus);
        match b.art.weise() {
            Weise::Werk(..) => {
                let (_, ein, aus) = b.rezept().unwrap();
                if genug(aus[0].0) {
                    return Some(Lage::Genug);
                }
                // What goes in makes room for what comes out.
                if b.frei() + ein.iter().map(|p| p.1.min(b.lager[p.0])).sum::<u16>() < aus[0].1 {
                    return Some(Lage::Voll);
                }
                ein.iter().find(|(w, n)| b.lager[*w] < *n && self.quelle(b.ort, *w, 1, Some(b.id)).is_none()).map(|p| Lage::Fehlt(p.0))
            }
            Weise::Wald if genug(Stamm) && genug(Brennholz) => Some(Lage::Genug),
            Weise::Wald if !genug(Brennholz) && (b.lager[Stamm] > 0 || self.quelle(b.ort, Stamm, 1, Some(b.id)).is_some()) => None,
            Weise::Wald => self.naechster_baum(b.revier, b.ort).is_none().then_some(Lage::KeinBaum),
            Weise::Angeln if genug(Fisch) => Some(Lage::Genug),
            Weise::Acker if !self.acker_ruft(b) => Some(if b.wuchs < 0.05 { Lage::Winterruhe } else { Lage::Waechst }),
            Weise::Bruch if genug(Stein) => Some(Lage::Genug),
            // Nobody digs where nothing is left.
            Weise::Stollen if self.ader_bei(b.ort).is_none() => Some(Lage::Leer),
            Weise::Stollen if genug(b.schatz.unwrap_or(Kohle)) => Some(Lage::Genug),
            _ => None,
        }
    }
}
pub type Rezept = (f32, &'static [(Ware, u16)], &'static [(Ware, u16)]);
/// What the smith makes when the guards need it.
pub const WAFFENREZEPT: Rezept = (140., &[(Eisen, 1), (Brennholz, 1)], &[(Waffen, 1)]);
impl Bau {
    pub fn rezept(&self) -> Option<Rezept> {
        if self.art == Schmiede && (self.waffen || self.eilig) {
            return Some(WAFFENREZEPT);
        }
        match self.art.weise() {
            Weise::Werk(d, e, a) => Some((d, e, a)),
            _ => None,
        }
    }
}
/// Where one stands to lift what is stacked at this spot, seen in this direction.
fn davor((p, v): (Ort, f32)) -> Ort {
    [p[0] - 0.95 * v.sin(), p[1] - 0.95 * v.cos()]
}

/// Rasterise a rotated rectangle. Compute the axes once per wall.
pub(crate) fn wand(felder: &mut [bool], ort: Ort, dreh: f32, mass: Ort, rand: f32) {
    let (s, c) = dreh.sin_cos();
    let [x, y] = mass.map(|l| l * 0.5 + rand);
    let [u, v] = ort.map(|a| a + (N / 2) as f32 - 0.5);
    let bereich = |a: f32, r: f32| ((a - r).floor() as usize).min(N)..((a + r).ceil() as usize + 1).min(N);
    let spalten = bereich(u, x * c.abs() + y * s.abs());
    for j in bereich(v, x * s.abs() + y * c.abs()) {
        let dz = Land::ort(j * N)[1] - ort[1];
        for i in spalten.clone() {
            let dx = Land::ort(i)[0] - ort[0];
            if (dx * c - dz * s).abs() <= x && (dx * s + dz * c).abs() <= y {
                felder[j * N + i] = true;
            }
        }
    }
}

/// The town wall runs right past the front door: nobody has to stand in it for the baskets there, what does not fit goes inside.
#[test]
fn vor_dem_haus_an_der_mauer_steht_niemand_in_ihr() {
    let mut w = crate::Welt::neu(1);
    (w.ohne_vorfaelle, w.offen) = (true, 10);
    let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
    let haus = w.stelle_hin(Wohnhaus, o, 0.);
    let vorn = w.bau(haus).unwrap().mass()[1] / 2.;
    let waren = [Kohl, Fisch, Brot, Salzfisch, Bier, Korn];
    let drinnen = |w: &crate::Welt| waren.into_iter().filter(|&g| w.stapel(w.bau(haus).unwrap(), g).is_none()).count();
    assert_eq!(drinnen(&w), 0);
    w.stelle_hin(Mauer, [o[0], o[1] + vorn + 2.9], 0.);
    w.nach_dem_laden();
    for g in waren {
        let hier = w.griff(w.bau(haus).unwrap(), g).0;
        assert!(w.karte.frei(hier), "{g:?} bei {hier:?}");
    }
    assert!((1..6).contains(&drinnen(&w)), "{}", drinnen(&w));
}
