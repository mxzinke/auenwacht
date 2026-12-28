//! What a whole land holds besides its ground: whose is what, the seats of the lords, hamlets, narrows, roads and finds.
//! The small valleys of older games have none of this, there all the lists are empty.
use crate::land::rauschen;
use crate::strasse::{Bruecke, Decke};
use crate::{Land, Ort, Ware, abstand};
use serde::{Deserialize, Serialize};

/// Who a territory belongs to: nobody, the player, or from 2 on the lord of `Orte::sitze[besitzer - 1]`.
pub type Besitzer = u8;
pub const NIEMAND: Besitzer = 0;
pub const SPIELER: Besitzer = 1;
/// Metres a side of the cells that territories and countrysides are drawn with.
pub const ZELLE: usize = 4;

/// The face of the country around a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Landstrich {
    /// Wet wood along the water: alder, willow, birch.
    #[default]
    Auwald,
    Heide,
    Moor,
    /// Firs at the foot of the rock.
    Nadelwald,
    /// Dry hills with juniper.
    Wacholder,
    /// Meadows on the river.
    Flussaue,
    /// Grass above the trees.
    Hochalm,
    Eichenhain,
    /// Bare limestone with caves.
    Karst,
    /// Cleared long ago: fields, hedges, single trees.
    Rodung,
}
impl Landstrich {
    pub const ALLE: [Self; 10] = {
        use Landstrich::*;
        [Auwald, Heide, Moor, Nadelwald, Wacholder, Flussaue, Hochalm, Eichenhain, Karst, Rodung]
    };
    pub fn name(self) -> &'static str {
        ["Auwald", "Heide", "Moor", "Nadelwald", "Wacholderhügel", "Flussaue", "Hochalm", "Eichenhain", "Karst", "Rodungsland"][self as usize]
    }
}
/// Why one would want a territory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reiz {
    Erz,
    Salz,
    Acker,
    Furt,
    Aussicht,
    Altwald,
    Fischwasser,
}
impl Reiz {
    pub fn name(self) -> &'static str {
        ["Erz", "Salz", "guter Acker", "Übergang", "weite Aussicht", "alter Wald", "Fischwasser"][self as usize]
    }
}
/// What the player knows of a territory. Lands of older games are known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kenntnis {
    /// Sketched on the map, without names, owners or treasures.
    Unbekannt,
    /// Seen from afar: shape and owner.
    Gesehen,
    /// Somebody was there.
    #[default]
    Erkundet,
}
impl Kenntnis {
    pub(crate) fn alles(&self) -> bool {
        *self == Self::Erkundet
    }
}
/// Ground somebody can build on: its middle, where its front looks, and how many metres around it are good.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bauplatz {
    pub ort: Ort,
    pub dreh: f32,
    pub weit: f32,
}
/// Where a lord sits. The first one is the player's own.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sitz {
    pub besitzer: Besitzer,
    pub name: String,
    pub gebiet: usize,
    /// The castle, on the height.
    pub burg: Bauplatz,
    /// The square of the village below it.
    pub dorf: Bauplatz,
    pub boden: Landstrich,
    /// The one staple his land lacks. Another lord has plenty of it.
    pub mangel: Ware,
    pub ueberfluss: Ware,
}
/// A few free farms.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Weiler {
    pub name: String,
    pub gebiet: usize,
    pub platz: Bauplatz,
    /// The single houses around it, doors towards the middle.
    pub hoefe: Vec<Bauplatz>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Engenart {
    Pass,
    Furt,
    Bruecke,
}
/// The only ways for an army from one lord to the next.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enge {
    pub art: Engenart,
    pub name: String,
    pub ort: Ort,
    /// The way through it, as an angle like that of a building: `[sin, cos]`.
    pub dreh: f32,
    /// Metres across and along.
    pub breite: f32,
    pub lang: f32,
    /// How high one walks on the bridge. On the ground for the others.
    pub hoehe: f32,
    /// The first one lies behind, the second one ahead.
    pub gebiete: [usize; 2],
}
impl Enge {
    /// Metres along and across, from its middle.
    pub fn lage(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [d[0] * s + d[1] * c, d[0] * c - d[1] * s]
    }
    pub fn drin(&self, p: Ort) -> bool {
        let [l, q] = self.lage(p);
        l.abs() <= self.lang / 2. && q.abs() <= self.breite / 2.
    }
    /// A bridge from before our time as one sees it and walks on it. The other ways through have none.
    pub fn bruecke(&self, land: &Land) -> Option<Bruecke> {
        let [von, nach] = self.enden();
        let decke = if self.name.starts_with("Knüppel") { Decke::Kies } else { Decke::Pflaster };
        (self.art == Engenart::Bruecke).then(|| Bruecke { von, nach, decke: Some(decke), hoch: [land.y(von), land.y(nach)], quer: [0.; 2] })
    }
    /// Both ends of the way through.
    pub fn enden(&self) -> [Ort; 2] {
        let (s, c) = self.dreh.sin_cos();
        [-0.5, 0.5].map(|k| [self.ort[0] + s * k * self.lang, self.ort[1] + c * k * self.lang])
    }
}
/// A road that was there before us.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Landstrasse {
    pub punkte: Vec<Ort>,
    pub breite: f32,
    /// From lord to lord. The others lead to hamlets.
    pub heerweg: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fundart {
    Ruine,
    Einsiedler,
    Stollen,
    Huegelgrab,
    Kapelle,
    AlteBruecke,
    Baerenhoehle,
}
impl Fundart {
    pub const ALLE: [Self; 7] = [Self::Ruine, Self::Einsiedler, Self::Stollen, Self::Huegelgrab, Self::Kapelle, Self::AlteBruecke, Self::Baerenhoehle];
    pub fn name(self) -> &'static str {
        ["Ruine", "Einsiedler", "Verlassener Stollen", "Hügelgrab", "Alte Kapelle", "Alte Brücke", "Bärenhöhle"][self as usize]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fundstand {
    #[default]
    Verborgen,
    Entdeckt,
    /// Somebody decided, and this was the choice.
    Erledigt(u8),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fundort {
    pub art: Fundart,
    pub ort: Ort,
    pub dreh: f32,
    pub gebiet: usize,
    #[serde(default)]
    pub stand: Fundstand,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Flurart {
    Berg,
    See,
    Fluss,
    Moor,
    Wald,
}
/// A name on the map that is no territory's.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flur {
    pub art: Flurart,
    pub name: String,
    pub ort: Ort,
    /// Along which angle it is written, and how many metres long it is.
    pub dreh: f32,
    pub weit: f32,
}
/// One number for every cell of the land, written as runs.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(from = "Vec<(u8, u32)>", into = "Vec<(u8, u32)>")]
pub struct Zellen(pub Vec<u8>);
impl From<Vec<(u8, u32)>> for Zellen {
    fn from(v: Vec<(u8, u32)>) -> Self {
        // No land has more cells, whatever a broken save says.
        Self(v.into_iter().flat_map(|(k, n)| std::iter::repeat_n(k, n.min(1 << 16) as usize)).take(1 << 16).collect())
    }
}
impl From<Zellen> for Vec<(u8, u32)> {
    fn from(z: Zellen) -> Self {
        z.0.chunk_by(|a, b| a == b).map(|c| (c[0], c.len() as u32)).collect()
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Orte {
    pub sitze: Vec<Sitz>,
    pub weiler: Vec<Weiler>,
    pub engen: Vec<Enge>,
    pub strassen: Vec<Landstrasse>,
    pub fundorte: Vec<Fundort>,
    pub fluren: Vec<Flur>,
    /// Which territory and which countryside each cell belongs to. Ask `Land::gebiet` and `Land::landstrich`.
    pub gebiete: Zellen,
    pub striche: Zellen,
}
impl Orte {
    pub(crate) fn leer(&self) -> bool {
        self.gebiete.0.is_empty()
    }
}
/// The borders waver a little, so that nobody sees the cells.
fn schwanken(p: Ort) -> Ort {
    [0, 1].map(|k| p[k] + 7. * (rauschen(p[0] / 11., p[1] / 11., 77 + k as u32) - 0.5))
}
impl Land {
    /// Cells a side.
    pub fn zellen(&self) -> usize {
        self.n() / ZELLE
    }
    /// The cell a place lies in, the nearest one beyond the rim.
    pub fn zelle(&self, p: Ort) -> usize {
        let m = self.zellen();
        let [i, j] = self.raster.ab_ecke(p).map(|k| (k.max(0.) as usize / ZELLE).min(m - 1));
        j * m + i
    }
    /// The middle of a cell.
    pub fn zellort(&self, z: usize) -> Ort {
        let (m, ecke) = (self.zellen(), self.raster.ecke());
        [(z % m * ZELLE + ZELLE / 2) as f32 + ecke[0], (z / m * ZELLE + ZELLE / 2) as f32 + ecke[1]]
    }
    pub(crate) fn zellgebiet(&self, p: Ort) -> usize {
        self.orte.gebiete.0[self.zelle(schwanken(p))] as usize
    }
    /// Metres into (above zero) or out of the cells that `gilt`, four at most.
    pub(crate) fn hinein(&self, p: Ort, gilt: impl Fn(usize) -> bool) -> f32 {
        let m = self.zellen();
        let [u, v] = self.raster.ab_ecke(schwanken(p)).map(|k| (k / ZELLE as f32 - 0.5).clamp(0., m as f32 - 1.001));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f32, v - j as f32);
        let w = |i: usize, j: usize| if gilt(self.orte.gebiete.0[j * m + i] as usize) { 4. } else { -4. };
        (w(i, j) * (1. - a) + w(i + 1, j) * a) * (1. - b) + (w(i, j + 1) * (1. - a) + w(i + 1, j + 1) * a) * b
    }
    /// The countryside at a place. The small valleys only know wood, fields and moor.
    pub fn landstrich(&self, p: Ort) -> Landstrich {
        if let Some(&s) = self.orte.striche.0.get(self.zelle(schwanken(p))) {
            return Landstrich::ALLE[s as usize % Landstrich::ALLE.len()];
        }
        match self.talart() {
            crate::tal::Talart::Moor => Landstrich::Moor,
            crate::tal::Talart::Steingrund => Landstrich::Nadelwald,
            crate::tal::Talart::Flusstal => Landstrich::Flussaue,
            crate::tal::Talart::Weiherfeld => Landstrich::Rodung,
            crate::tal::Talart::Auental => Landstrich::Eichenhain,
        }
    }
    /// Who a territory belongs to.
    pub fn besitzer(&self, g: usize) -> Besitzer {
        self.gebiete.get(g).map_or(NIEMAND, |x| if x.eigen { SPIELER } else { x.herr })
    }
    /// Hands a territory over, whoever had it before.
    pub fn uebergeben(&mut self, g: usize, an: Besitzer) {
        let vorher = self.eigene();
        if let Some(x) = self.gebiete.get_mut(g) {
            (x.eigen, x.herr) = (an == SPIELER, if an == SPIELER { NIEMAND } else { an });
        }
        self.preise_folgen(vorher);
    }
    pub(crate) fn eigene(&self) -> usize {
        self.gebiete.iter().filter(|g| g.eigen).count()
    }
    /// In a wide land each territory we have makes the next one dearer by a quarter of what the first one cost.
    pub(crate) fn preise_folgen(&mut self, vorher: usize) {
        let (alt, neu) = (vorher.max(1) as f32, self.eigene().max(1) as f32);
        if self.orte.leer() || alt == neu {
            return;
        }
        self.gebiete.iter_mut().filter(|g| !g.eigen && g.preis > 0).for_each(|g| g.preis = (g.preis as f32 * (3. + neu) / (3. + alt)).round() as i32);
    }
    /// The roads from before our time are trodden every day by people nobody sees. In the village our own feet decide.
    pub(crate) fn strassen_eintreten(&mut self) {
        self.zufahrt_eintreten();
        let Self { orte, pfad, raster, .. } = self;
        for p in orte.strassen.iter().flat_map(|s| &s.punkte).filter(|p| abstand(**p, crate::hof::PLATZ) > 60.) {
            for d in [[0., 0.], [0.9, 0.], [-0.9, 0.], [0., 0.9], [0., -0.9]] {
                if let Some(f) = raster.feld([p[0] + d[0], p[1] + d[1]]) {
                    if pfad[f] < 0.7 {
                        pfad[f] = 0.7;
                    }
                }
            }
        }
    }
    /// The narrow a place lies in.
    pub fn enge(&self, p: Ort) -> Option<&Enge> {
        self.orte.engen.iter().find(|e| e.drin(p))
    }
    /// How high one walks here if a bridge from before our time leads over it.
    pub fn alte_bruecke(&self, p: Ort) -> Option<f32> {
        self.orte.engen.iter().find(|e| e.art == Engenart::Bruecke && e.drin(p)).map(|e| e.hoehe)
    }
    /// Which territory each cell belongs to, for the small valleys as well.
    fn zellkarte(&self) -> Vec<u8> {
        if self.orte.leer() { (0..self.zellen().pow(2)).map(|z| self.gebiet(self.zellort(z)) as u8).collect() } else { self.orte.gebiete.0.clone() }
    }
    /// The territories that share a border with this one.
    pub fn angrenzend(&self, g: usize) -> Vec<usize> {
        let (m, karte) = (self.zellen(), self.zellkarte());
        let mut aus = vec![];
        for z in (0..m * m).filter(|&z| karte[z] as usize == g) {
            let (i, j) = (z % m, z / m);
            let rings = [(i > 0).then(|| z - 1), (i + 1 < m).then_some(z + 1), (j > 0).then(|| z.wrapping_sub(m)), (j + 1 < m).then_some(z + m)];
            aus.extend(rings.into_iter().flatten().map(|z| karte[z] as usize).filter(|&h| h != g));
        }
        aus.sort_unstable();
        aus.dedup();
        aus
    }
    /// The border of a territory as closed lines, the last point next to the first. The ground lies to the left when x points right and z up.
    pub fn umriss(&self, g: usize) -> Vec<Vec<Ort>> {
        let (m, karte) = (self.zellen() as isize, self.zellkarte());
        let drin = |i: isize, j: isize| (0..m).contains(&i) && (0..m).contains(&j) && karte[(j * m + i) as usize] as usize == g;
        // Every side of a cell towards somebody else, from corner to corner.
        let mut seiten: std::collections::BTreeMap<(isize, isize), Vec<(isize, isize)>> = Default::default();
        for (i, j) in (0..m * m).map(|z| (z % m, z / m)).filter(|&(i, j)| drin(i, j)) {
            for (da, a, b) in [
                (drin(i, j - 1), (i, j), (i + 1, j)),
                (drin(i + 1, j), (i + 1, j), (i + 1, j + 1)),
                (drin(i, j + 1), (i + 1, j + 1), (i, j + 1)),
                (drin(i - 1, j), (i, j + 1), (i, j)),
            ] {
                if !da {
                    seiten.entry(a).or_default().push(b);
                }
            }
        }
        let ecke = self.raster.ecke();
        let mut aus = vec![];
        while let Some((&von, _)) = seiten.first_key_value() {
            let (mut hier, mut zug) = (von, vec![]);
            while let Some(v) = seiten.get_mut(&hier) {
                let nach = v.pop().unwrap();
                if v.is_empty() {
                    seiten.remove(&hier);
                }
                zug.push([hier, nach].map(|k| [k.0 as f32, k.1 as f32]));
                hier = nach;
            }
            // The middles of the sides, then the corners off once more.
            let mut linie: Vec<Ort> = zug.iter().map(|[a, b]| [0, 1].map(|k| (a[k] + b[k]) / 2. * ZELLE as f32 + ecke[k])).collect();
            for _ in 0..2 {
                let n = linie.len();
                linie = (0..n).flat_map(|k| [0.25, 0.75].map(|t| [0, 1].map(|a| linie[k][a] + (linie[(k + 1) % n][a] - linie[k][a]) * t))).collect();
            }
            aus.push(linie);
        }
        aus.sort_by_key(|l: &Vec<Ort>| std::cmp::Reverse(l.len()));
        aus
    }
    /// The lord whose seat is nearest.
    pub fn naechster_sitz(&self, p: Ort) -> Option<&Sitz> {
        self.orte.sitze.iter().min_by(|a, b| abstand(a.dorf.ort, p).total_cmp(&abstand(b.dorf.ort, p)))
    }
}
