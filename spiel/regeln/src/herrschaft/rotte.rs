//! Four to ten people under one sign. One picks a Rotte and clicks: what is clicked decides what they do.
use super::Seite;
use crate::gefecht::Kampfart;
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};

/// How much faster they get on when the way is long and everybody keeps in step.
pub(crate) const MARSCH: f32 = 1.9;
pub(crate) const BELADEN: f32 = 1.35;
/// Fewer than that is no Rotte, more do not hear each other.
pub const KLEINSTE: usize = 4;
pub const GROESSTE: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Truppenart {
    /// The guards of the towers. They are always there and keep doing what guards do.
    #[default]
    Wache,
    /// Called up, with a spear or a bow out of the store.
    Spiess,
    Bogen,
    /// Called up with what hangs in the barn.
    Landsturm,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Formation {
    #[default]
    Reihe,
    Block,
    Locker,
}
impl Formation {
    /// The pointer and the people use the very same places. Centre an incomplete last rank as well.
    pub fn platz(self, mitte: Ort, blick: f32, k: usize, n: usize) -> Ort {
        let vorn = match self {
            Self::Block => {
                if n <= 4 {
                    2
                } else {
                    3
                }
            }
            _ => n.div_ceil(2).max(1),
        };
        let (glied, i) = (k / vorn, k % vorn);
        let breit = vorn.min(n.saturating_sub(glied * vorn));
        let (quer, z) = match self {
            Self::Reihe => (1.35, if glied == 0 { 0.6 } else { -0.9 }),
            Self::Block => (1., (n.div_ceil(vorn) as f32 - 1.) * 0.5 - glied as f32),
            Self::Locker => (2.65, if glied == 0 { 1.55 } else { -1.55 }),
        };
        let x = (i as f32 - (breit as f32 - 1.) / 2.) * quer;
        let (s, c) = blick.sin_cos();
        [mitte[0] + x * c + z * s, mitte[1] - x * s + z * c]
    }
    pub(super) fn nahkampf(self) -> f32 {
        match self {
            Self::Reihe => 1.,
            Self::Block => 0.92,
            Self::Locker => 1.08,
        }
    }
    pub(super) fn pfeil(self) -> f32 {
        match self {
            Self::Reihe => 0.,
            Self::Block => 0.06,
            Self::Locker => -0.06,
        }
    }
}
/// What the lord has told them. The number is that of a person or of a house.
#[derive(Clone, Copy, PartialEq, Default, Debug, Serialize, Deserialize)]
pub enum Auftrag {
    /// Together at their place by day, at home by night.
    #[default]
    Bereit,
    Halten(Ort),
    Angreifen(u32),
    /// Before a gate or a castle, out of reach, and nobody comes out.
    Belagern(u32),
    Pluendern(u32),
    Zurueck,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Stand {
    #[default]
    Bereit,
    /// Fetching weapons, coming together.
    Sammelt,
    Marschiert,
    /// In line before the attack, until the others are there as well.
    Stellung,
    Haelt,
    Kaempft,
    Flieht,
    /// The order is done, they wait for the next.
    Fertig,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Rotte {
    pub id: u32,
    pub seite: Seite,
    pub art: Truppenart,
    pub leute: Vec<u32>,
    #[serde(default)]
    pub haltung: Kampfart,
    #[serde(default)]
    pub formation: Formation,
    /// Where the person was when pointed at. A moving target cannot pull them across the country.
    #[serde(default)]
    pub angriffsort: Option<Ort>,
    /// A target they picked themselves. The post remains their way back.
    #[serde(default)]
    pub verfolgt: Option<u32>,
    /// Patrol in walking order, next waypoint first. The post stays at first contact during pursuit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runde: Vec<Ort>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wehr: Option<Wehrposten>,
    pub auftrag: Auftrag,
    pub stand: Stand,
    /// Courage, 0 to 1. Below `BRICHT` they run.
    pub herz: f32,
    /// Who came under duress, and who only came to defend the village.
    #[serde(default)]
    pub gezwungen: Vec<u32>,
    #[serde(default)]
    pub nothelfer: Vec<u32>,
    #[serde(default)]
    pub zwang: f32,
    pub sammelplatz: Ort,
    /// Where the middle of the line is meant to be, and the way it looks.
    pub platz: Ort,
    pub blick: f32,
    /// How many they were when the order came.
    pub start: u16,
    /// Seconds in this state.
    #[serde(default)]
    pub seit: f32,
    /// They have been told where they come from: from this side they go in.
    #[serde(default)]
    pub anlauf: Option<Ort>,
    /// A long way they all walk along.
    #[serde(default)]
    pub weg: Vec<Ort>,
    /// Of another lord: they belong to the gate of his castle and never go far from it.
    #[serde(default)]
    pub torwache: bool,
}
pub const BRICHT: f32 = 0.33;
pub const FASST_SICH: f32 = 0.5;
/// With worse odds than that a village calls up its forks, and never more than so many.
pub const RUFT: f32 = 0.6;
pub const LANDSTURM: usize = 8;
/// What a fork at home counts beside a spear. Most of them run as soon as the spears do, see examples/eroberer.rs.
const GABEL: f32 = 0.3;

impl Rotte {
    /// Has something to do that guards and carriers have not.
    pub fn im_dienst(&self) -> bool {
        self.auftrag != Auftrag::Bereit
    }
    pub(super) fn stand(&mut self, s: Stand) {
        if self.stand != s {
            (self.stand, self.seit) = (s, 0.);
        }
    }
    pub fn breite(&self) -> f32 {
        let n = self.leute.len().div_ceil(2) as f32;
        match self.formation {
            Formation::Reihe => n * 1.35,
            Formation::Block => 3.,
            Formation::Locker => n * 2.65,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Linienplatz {
    pub id: u32,
    pub ort: Ort,
    pub blick: f32,
}
impl Welt {
    /// The drag runs along the front. Reversing it turns everybody round, without crossing paths.
    pub fn rottenlinie(&self, ids: &[u32], a: Ort, b: Ort) -> Vec<Linienplatz> {
        let d = abstand(a, b);
        if d < 0.5 || !d.is_finite() || ids.is_empty() {
            return vec![];
        }
        let [x, z] = [0, 1].map(|i| (b[i] - a[i]) / d);
        let blick = z.atan2(-x);
        let mut reihe: Vec<_> = self
            .unsere_rotten()
            .filter(|r| ids.contains(&r.id))
            .map(|r| {
                let o = self.rottenmitte(r);
                (o[0] * x + o[1] * z, r.id, r.breite())
            })
            .collect();
        if reihe.len() != ids.len() {
            return vec![];
        }
        reihe.sort_by(|l, r| l.0.total_cmp(&r.0));
        let n = reihe.len() as f32;
        let breit = reihe.iter().map(|r| r.2).sum::<f32>();
        let luft = ((d - breit) / (n - 1.).max(1.)).max(1.);
        let mut ab = (d - breit - (n - 1.) * luft) * 0.5;
        reihe
            .into_iter()
            .map(|(_, id, w)| {
                let s = ab + w * 0.5;
                ab += w + luft;
                Linienplatz { id, ort: [a[0] + x * s, a[1] + z * s], blick }
            })
            .collect()
    }
}
/// A place belongs to one soldier even while the others are still coming up the ladder.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Wehrposten {
    pub bau: u32,
    pub mauer: u32,
    pub oben: Vec<(u32, Ort)>,
    pub unten: Vec<(u32, Ort)>,
}
/// What was clicked on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Klick {
    Mensch(u32),
    Bau(u32),
    Boden(Ort),
}
/// Everything one can tell them.
#[derive(Clone, PartialEq, Debug)]
pub enum Rottenbefehl {
    /// Calls up so many. Spears and bows are fetched from the store, one by one.
    Aufstellen {
        art: Truppenart,
        zahl: u8,
        /// At most as many as the player was warned about.
        zwang: u8,
    },
    /// Only the missing volunteers take money. Never spend more than was shown.
    Anwerben {
        art: Truppenart,
        zahl: u8,
        bis: i32,
    },
    /// Weapons back to the store, people back to work.
    Aufloesen(u32),
    /// These join, or leave whatever Rotte they are in.
    Dazu(u32, Vec<u32>, u8),
    Weg(Vec<u32>),
    Ziel(u32, Klick),
    Besetzen(Vec<u32>, u32),
    Linie(Vec<u32>, Ort, Ort),
    Patrouille(Vec<u32>, Vec<Ort>),
    Haltung(u32, Kampfart),
    Formation(u32, Formation),
    Zurueck(u32),
}
/// One side as it is reckoned with: heads, how hard each hits, and what the place does for them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Macht {
    pub koepfe: f32,
    pub kraft: f32,
    /// 1 on open ground; a hill, a gate, the night in one's own streets.
    pub lage: f32,
}
impl Macht {
    pub fn zusammen(v: impl Iterator<Item = Macht>) -> Self {
        let (n, k) = v.fold((0., 0.), |(n, k), m| (n + m.koepfe, k + m.koepfe * m.kraft));
        Self { koepfe: n, kraft: k / f32::max(n, 1.), lage: 1. }
    }
}
/// How it would probably end, from 0 to 1. Twice as many are four times as strong, for they can take turns, and a small lead soon
/// becomes a big one. Measured with examples/schlachten.rs.
pub fn aussicht(wir: Macht, sie: Macht) -> f32 {
    let w = |m: Macht| m.koepfe * m.koepfe * m.kraft * m.lage;
    let (a, b) = (w(wir).powi(3), w(sie).powi(3));
    if a + b <= 0. { 0. } else { a / (a + b) }
}
impl Welt {
    pub fn rotte(&self, id: u32) -> Option<&Rotte> {
        self.herrschaften.rotten.iter().find(|r| r.id == id)
    }
    pub(super) fn rotte_mut(&mut self, id: u32) -> Option<&mut Rotte> {
        self.herrschaften.rotten.iter_mut().find(|r| r.id == id)
    }
    /// Ours, in the order in which they were called up.
    pub fn unsere_rotten(&self) -> impl Iterator<Item = &Rotte> {
        self.herrschaften.rotten.iter().filter(|r| r.seite == Seite::Wir)
    }
    /// Those of them who can stand up to somebody right now.
    pub fn rottenleute<'a>(&'a self, r: &'a Rotte) -> impl Iterator<Item = &'a crate::leute::Mensch> {
        self.leute.iter().filter(move |m| m.rotte == Some(r.id) && m.tauglich())
    }
    pub fn rottenmitte(&self, r: &Rotte) -> Ort {
        let da: Vec<Ort> = self.rottenleute(r).filter(|m| m.drin.is_none()).map(|m| m.ort).collect();
        if da.is_empty() { r.sammelplatz } else { da.iter().fold([0.; 2], |s, o| [s[0] + o[0] / da.len() as f32, s[1] + o[1] / da.len() as f32]) }
    }
    /// Forks are the first to run, and an arrow asks for no answer.
    fn zaehlt(art: Truppenart) -> (f32, f32) {
        match art {
            Truppenart::Landsturm => (0.5, 1.),
            Truppenart::Bogen => (1., 1.5),
            _ => (1., 1.),
        }
    }
    pub fn rottenmacht(&self, r: &Rotte) -> Macht {
        let (n, k) = self.rottenleute(r).fold((0., 0.), |(n, k), m| (n + 1., k + self.staerke(m) * m.leben() * self.treffsicher(m) / self.treffsicher(&Default::default())));
        let (koepfe, kraft) = Self::zaehlt(r.art);
        Macht { koepfe: n * koepfe, kraft: k / f32::max(n, 1.) * kraft, lage: 1. }
    }
    /// Theirs at home: forks count for less than they would in the open.
    fn daheim_wert(&self, r: &Rotte) -> Macht {
        let m = self.rottenmacht(r);
        if r.art == Truppenart::Landsturm { Macht { koepfe: m.koepfe * GABEL / Self::zaehlt(r.art).0, ..m } } else { m }
    }
    /// How a fight of these of ours against the soldiers of a lordship would end, as far as one can count them.
    pub fn aussicht_gegen(&self, rotten: &[u32], nr: u8) -> f32 {
        self.aussicht_mit(rotten, nr, false, false, true)
    }
    /// The same when most of them are asleep, or have not seen us coming.
    pub(super) fn aussicht_bei(&self, rotten: &[u32], nr: u8, schlafen: bool, ahnungslos: bool) -> f32 {
        self.aussicht_mit(rotten, nr, schlafen, ahnungslos, false)
    }
    /// `sturm`: through the gate, under the arrows from the wall, and against those too who never leave it.
    fn aussicht_mit(&self, rotten: &[u32], nr: u8, schlafen: bool, ahnungslos: bool, sturm: bool) -> f32 {
        let wir = Macht::zusammen(rotten.iter().filter_map(|&id| self.rotte(id)).map(|r| self.rottenmacht(r)));
        let Some(h) = self.herrschaft(nr) else { return 0. };
        // At home, and behind stakes: that is worth something.
        let lage = (1.15 + 0.35 * h.buch.mauer as f32) * if schlafen { 0.6 } else { 1. } * if ahnungslos { 0.8 } else { 1. };
        let ihre = || self.herrschaften.rotten.iter().filter(|r| r.seite == Seite::Herr(nr) && (sturm || !r.torwache));
        let heer = if h.dorf.da {
            Macht::zusammen(ihre().map(|r| self.daheim_wert(r)))
        } else {
            Macht { koepfe: (h.buch.heer() + if sturm { self.torwache(nr) } else { 0 }) as f32, kraft: 1.05, lage: 1. }
        };
        let wir = if sturm { self.unter_dem_wall(wir, rotten, nr) } else { wir };
        // If it looks bad for them, the forks come out as well.
        let gabeln = ((h.buch.erwachsene() - heer.koepfe) / 2.).clamp(0., LANDSTURM as f32).floor();
        let ruft = !schlafen && aussicht(wir, heer) > 1. - RUFT && !ihre().any(|r| r.art == Truppenart::Landsturm);
        let sie = Macht::zusammen([heer, Macht { koepfe: if ruft { gabeln * GABEL } else { 0. }, kraft: 0.45, lage: 1. }].into_iter());
        aussicht(wir, Macht { lage, ..sie })
    }
}
