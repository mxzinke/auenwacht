//! Buildings in metres. +Y up, +Z faces the street.
mod baustelle;
pub mod blick;
mod blumen;
mod brauhaus;
mod bruch;
mod bruecke;
mod brunnen;
mod burg;
mod dach;
mod dachdecker;
mod dorf;
mod dorfplatz;
mod ecke;
mod fachwerk;
mod fahne;
mod fest;
mod festzeit;
pub mod fischerei;
pub mod fremdburg;
pub mod gasthof;
mod gewerbe;
pub mod glockenturm;
mod grab;
mod haus;
pub mod heraldik;
mod heu;
mod hof;
mod innenhof;
mod keller;
mod kirche;
mod lager;
pub mod lagerplatz;
mod land;
mod markt;
mod mauer;
mod muehle;
pub mod mundart;
mod platz;
mod reet;
mod scheite;
mod scheuche;
pub mod schmuck;
pub mod schnee;
mod spuren;
pub mod stollen;
mod turm;
mod vorhaben;
pub mod vorrat;
mod waesche;
pub mod wald;
mod wappen;
mod weberei;
pub mod wein;
mod werk;
mod wetterhahn;
mod zier;
mod zunft;
use Art::*;
use Stoff::*;
pub use brauhaus::{hopfenhaufen, hopfenstangen, hopfenwand, schaum};
pub use bruch::{SCHLINGE, bruchhaken, schlinge};
pub use bruecke::{Uebergang, uebergang};
pub use brunnen::{
    ACHSE, ARM, BURG as BURGBRUNNEN, DORF as DORFBRUNNEN, HAUS as BRUNNENHAUS, LOCH as WASSERLOCH, MARKT as MARKTBRUNNEN, Masse as Brunnenmasse, ROHR, TROMMEL,
    seil as brunnenseil, winde,
};
pub use burg::tuerme as burgtuerme;
pub use dachdecker::{Dachdecker, Dachplatz, leiter};
pub use fachwerk::tuerfluegel;
pub use fest::{MAIGRUEN, MAIKRANZ, MAIRUND, SEIDE, maibuehne, maistrauss, maststueck};
pub use festzeit::{KRONENHUB, KRONENROLLE, KRONENSCHLAUFE, TANNENBREIT, TANNENHOCH, korbasche};
pub use fremdburg::{Burgplan, Fremdburg, Gemuet};
pub use gewerbe::{BUCHT, DIELE, EINGESTELLT, auffahrt};
pub use grab::{aushub, grabgabe, grabhuegel, grabspaten, grube};
pub use heu::DAMPF as MISTDAMPF;
pub use hof::{STEINBODEN, STUFE};
pub use keller::kellertor;
pub use kirche::MASS as KIRCHENMASS;
pub use kirche::{Abschnitt, FERTIG, Kirche, TRETRAD, TRITT, ausleger, glaskiste, kirche, kirche_geruest, kirche_notwand, kirchentor, kranlast, kranseil, tretrad, werkstein};
pub use markt::stand;
pub use mauer::{Auslauf, Fremdwehr, RIEGELWEG, TORMASS, TURMTUER, Tormass, Wehrbau, hiebe, ramme, torbruch, truemmer};
pub use muehle::{KAPPE_AB, VOR as FLUEGEL_VOR};
pub use platz::{VORPLATZ, markttritt, werkstufe, zuberplaetze};
pub use spuren::{Spur, spur};
pub use weberei::{BAHNEN, BAND, MUSTER, SICHTBAR, litzenstab, webbahn, webrolle, webstueck};
use werk::*;
pub use zier::{LATERNENARM, PLANENARTEN, Zier, ziere};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Stoff {
    Balken,
    Brett,
    Putz,
    Bruchstein,
    Ziegel,
    Schindel,
    Stroh,
    Glas,
    Eisen,
    Tuch,
    Erde,
    Pflanze,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Art {
    Gaestehaus,
    Glockenturm,
    Brunnenhaus,
    Marktkreuz,
    Eckturm,
    Tor,
    Mauer,
    Vorposten,
    Gaestekammer,
    Keller,
    Karrenschuppen,
    Braukeller,
    Schmiede,
    Backstube,
    Stollen,
    Steinbruch,
    Ochsenstall,
    Weide,
    Acker,
    Salzerei,
    Foerster,
    Wachturm,
    Taverne,
    Marktplatz,
    Handwerkerhaus,
    Muehle,
    Berghuette,
    Bauernhof,
    Wohnhaus,
    Lager,
    Forsthuette,
    Holzfaeller,
    Saege,
    Uferhaus,
    Fischer,
    Burg,
    Pranger,
    Garten,
    Festplatz,
    Kapelle,
    Hopfengarten,
}
impl Art {
    pub const ALLE: [Art; 41] = [
        Pranger,
        Garten,
        Festplatz,
        Kapelle,
        Gaestehaus,
        Glockenturm,
        Brunnenhaus,
        Marktkreuz,
        Eckturm,
        Tor,
        Mauer,
        Vorposten,
        Gaestekammer,
        Keller,
        Karrenschuppen,
        Braukeller,
        Schmiede,
        Backstube,
        Stollen,
        Steinbruch,
        Ochsenstall,
        Weide,
        Acker,
        Salzerei,
        Foerster,
        Wachturm,
        Taverne,
        Marktplatz,
        Handwerkerhaus,
        Muehle,
        Berghuette,
        Bauernhof,
        Wohnhaus,
        Lager,
        Forsthuette,
        Holzfaeller,
        Saege,
        Uferhaus,
        Fischer,
        Burg,
        Hopfengarten,
    ];
}
#[derive(Clone, Debug, PartialEq)]
pub struct Netz {
    pub stoff: Stoff,
    pub ort: Vec<[f32; 3]>,
    pub normale: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    /// Linear multipliers (may exceed 1), alpha is ambient occlusion.
    pub farbe: Vec<[f32; 4]>,
    pub folge: Vec<f32>,
    /// Counterclockwise. Swap the last two indices for Godot ArrayMesh.
    pub index: Vec<u32>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Platz {
    pub name: &'static str,
    pub ort: [f32; 3],
    pub blick: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Dreh {
    pub netz: Vec<Netz>,
    pub ort: [f32; 3],
    pub achse: [f32; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bau {
    pub dachdecker: Option<Dachdecker>,
    /// The big roof, for whoever wants to put something on it later.
    pub form: Option<schmuck::Form>,
    pub dreht: Vec<Dreh>,
    pub nah: Vec<Netz>,
    pub fern: Vec<Netz>,
    pub mass: [f32; 2],
    pub hoehe: f32,
    pub tuer: [f32; 2],
    /// The leaf of the front door: middle of the sill, width, height.
    pub blatt: Option<([f32; 3], f32, f32)>,
    /// The steps before it: middle, front of the wall, how many, how high altogether.
    pub treppe: Option<[f32; 4]>,
    /// From the foot of the steps to the gate, where a yard with a floor of its own lies between door and street.
    pub hof: Vec<[f32; 3]>,
    pub plaetze: Vec<Platz>,
    pub lichter: Vec<[f32; 3]>,
    pub rauch: Vec<[f32; 3]>,
    /// Where steam leaves the roof.
    pub dampf: Vec<[f32; 3]>,
    pub stufen: Vec<(f32, &'static str)>,
    /// Stretches of fence left out, see `baue_ohne`.
    pub ohne: u32,
    /// The painted board, near and far: which corners of which mesh. It keeps its shape whatever is sawn short.
    schild: [Vec<(usize, std::ops::Range<usize>)>; 2],
    /// What stands before the wall on its own feet, near and far.
    steht: [Vec<(usize, std::ops::Range<usize>)>; 2],
}

/// Stages above four use the city castle.
pub fn burg_stufe(stufe: u8, saat: u64) -> Bau {
    modell([26., 26.], Los(saat), |w, bau| burg::burg(w, bau, stufe.min(4)))
}

/// The lookout of the first castle alone, on the ground of the whole castle.
pub fn burg_ausguck(saat: u64) -> Bau {
    modell([26., 26.], Los(saat), burg::ausguck)
}

/// A mast of its own with the arms of another lord, and the same as a long cloth on a board: `fahne` and `behang` are layers of the painted cloths.
pub fn fahnenmast(hoch: f32, fahne: u8, behang: u8) -> Bau {
    modell([1., 1.], Los(5), |w, _| {
        fahne::mast(w, hoch, fahne);
        w.brett(0.5, HOLZ, V(-0.6, 0., 0.09), V(-0.6, 2.9, 0.09), 0.1);
        w.brett(0.5, HOLZ, V(0.6, 0., 0.09), V(0.6, 2.9, 0.09), 0.1);
        fahne::langbanner_von(w, V(0., 2.8, 0.12), 0.8, 1.9, behang);
    })
}

/// The scaffolds round the towers that grow towards this stage, on their own.
pub fn burg_geruest(stufe: u8) -> Bau {
    modell([26., 26.], Los(77), |w, _| burg::geruest(w, stufe.min(4)))
}

pub fn baue(art: Art, saat: u64) -> Bau {
    baue_ohne(art, saat, 0)
}
/// The bit in `ohne` for a field without a scarecrow, far above those of the fence.
pub const OHNE_SCHEUCHE: u32 = 1 << 31;
/// A field or a meadow without the stretches of fence that are set in `ohne`, counted front, back, left, right.
/// Where two of them touch one fence is enough.
pub fn baue_ohne(art: Art, saat: u64, ohne: u32) -> Bau {
    baue_so(art, saat, ohne, None)
}
/// A house as they build it in another landscape, by its number in the rules.
pub fn baue_dort(art: Art, saat: u64, strich: u8) -> Bau {
    baue_so(art, saat, 0, Some(strich))
}
fn baue_so(art: Art, saat: u64, ohne: u32, strich: Option<u8>) -> Bau {
    let mut zufall = Los(saat);
    let (b, t) = mass(art, &mut zufall);
    modell([b, t], zufall, |w, bau| {
        bau.ohne = ohne;
        w.sprich(strich);
        if matches!(art, Muehle | Steinbruch | Saege | Holzfaeller | Schmiede | Wachturm | Vorposten | Braukeller | Salzerei | Karrenschuppen | Backstube | Ochsenstall | Foerster)
        {
            platz::sockel(w, art, b, t);
        } else if abgesteckt(art) {
            // The chapel’s footprint includes the eaves. Stake out the stone foot inside it.
            let (b, t) = if art == Kapelle { (2.9, 4.15) } else { (b, t) };
            // Under the flags of the store too, that lie lower than the floor of a house.
            schnur(w, b, tiefe(art, t), if art == Lager { 0.13 } else { 0.27 });
        }
        match art {
            Wohnhaus | Forsthuette | Uferhaus | Gaestekammer => haus::haus(w, bau, art, (saat % 8) as u8),
            Burg => burg::burg(w, bau, 2),
            Lager | Holzfaeller | Saege | Fischer => hof::hof(w, bau, art),
            Wachturm | Foerster | Salzerei | Acker | Weide | Ochsenstall => land::baue(w, bau, art),
            Steinbruch => bruch::bruch(w, bau),
            Stollen | Backstube | Schmiede | Braukeller | Karrenschuppen => gewerbe::baue(w, bau, art),
            Hopfengarten => brauhaus::garten(w, bau),
            Kapelle => zier::kapelle(w, bau),
            Pranger | Garten | Festplatz => dorfplatz::baue(w, bau, art),
            Gaestehaus => gasthof::gasthof(w, bau),
            Glockenturm | Brunnenhaus | Marktkreuz => vorhaben::baue(w, bau, art),
            Keller => keller::keller(w, bau),
            Vorposten => land::turm(w, bau, false),
            Eckturm | Mauer | Tor => mauer::baue(w, bau, art, saat),
            _ => dorf::baue(w, bau, art),
        }
        bau.schild[0] = zunft::anbringen(w, art);
    })
}
/// Width and depth. No two houses are quite the same.
fn mass(art: Art, zufall: &mut Los) -> (f32, f32) {
    match art {
        Pranger => (3.2, 2.8),
        Garten => (6., 5.),
        Hopfengarten => (6., 6.),
        Festplatz => (7., 7.),
        Kapelle => (3.5, 4.9),
        Gaestehaus => gasthof::MASS.into(),
        Glockenturm => (4.6f32, 4.6f32),
        Brunnenhaus => (5.2f32, 5.2f32),
        Marktkreuz => (3.4f32, 3.4f32),
        Tor => (5f32, 2.4f32),
        Mauer => (5f32, 1.2f32),
        Eckturm => (3.4f32, 3.4f32),
        Vorposten => (5f32, 5f32),
        Gaestekammer => (5f32, 6f32),
        Keller => (5f32, 5f32),
        Karrenschuppen => (6f32, 6f32),
        Braukeller => (5f32, 6f32),
        Schmiede => (5f32, 6f32),
        Backstube => (5f32, 5f32),
        Stollen => (7f32, 8f32),
        Steinbruch => (9f32, 9f32),
        Ochsenstall => (5f32, 7f32),
        Weide => (14f32, 14f32),
        Acker => (12f32, 16f32),
        Salzerei => (4f32, 5f32),
        Foerster => (4f32, 4f32),
        Wachturm => (5f32, 5f32),
        Taverne => (10f32, 12f32),
        Marktplatz => (18f32, 18f32),
        Handwerkerhaus => (8f32, 10f32),
        Muehle => (8f32, 8f32),
        Berghuette => (7f32, 8f32),
        Bauernhof => (9f32, 13f32),
        Wohnhaus => (zufall.zw(6.1, 6.9), zufall.zw(8.1, 8.9)),
        Lager => (8., 9.),
        Forsthuette => (zufall.zw(5.9, 6.3), zufall.zw(5.95, 6.35)),
        Holzfaeller => (zufall.zw(3.92, 4.05), 4.),
        Saege => (zufall.zw(3.89, 4.05), 5.),
        Uferhaus => (zufall.zw(4.9, 5.25), zufall.zw(5.86, 6.22)),
        Fischer => (3., 7.),
        Burg => (26., 26.),
    }
}
/// Whether its walls are marked with a line and get a trench for their footing.
pub fn abgesteckt(art: Art) -> bool {
    matches!(art, Wohnhaus | Handwerkerhaus | Taverne | Bauernhof | Forsthuette | Uferhaus | Gaestehaus | Gaestekammer | Berghuette | Lager | Kapelle)
}
fn tiefe(art: Art, t: f32) -> [f32; 2] {
    [-t / 2., if art == Gaestehaus { gasthof::WAND - 0.12 } else { t / 2. }]
}
/// The trench of this house, as `baue` marks it out.
pub fn baugrube(art: Art, saat: u64) -> Bau {
    let mut zufall = Los(saat);
    let (b, t) = mass(art, &mut zufall);
    modell([b, t], zufall, |w, _| baustelle::grube(w, b, tiefe(art, t)))
}
/// The hole the fire has left in a roof, and the boards that close it.
pub fn brandloch(saat: u64) -> [Bau; 2] {
    [baustelle::brandloch as fn(&mut Werk), baustelle::flicken].map(|f| modell([2.4, 2.], Los(saat), |w, _| f(w)))
}
/// What lies on the ground plan when this house comes down.
pub fn schutt(art: Art, saat: u64) -> Bau {
    let mut zufall = Los(saat);
    let (b, t) = mass(art, &mut zufall);
    let boden = if matches!(art, Wohnhaus | Forsthuette | Uferhaus | Gaestekammer) { haus::boden(art, (saat % 8) as u8) } else { 0.45 };
    modell([b, t], zufall, |w, _| baustelle::schutt(w, b, t, boden))
}
/// Stakes and a line where the walls will stand. The earth under them is that of the valley, whatever its slope,
/// and the floor covers them later.
fn schnur(w: &mut Werk, b: f32, [hinten, vorn]: [f32; 2], hoch: f32) {
    let (b, h, v) = (b / 2. - 0.16, hinten + 0.16, vorn - 0.16);
    let m = (h + v) / 2.;
    let rund = [V(-b, 0., h), V(b, 0., h), V(b, 0., m), V(b, 0., v), V(-b, 0., v), V(-b, 0., m)];
    for (k, &p) in rund.iter().enumerate() {
        let q = rund[(k + 1) % 6];
        w.balken(0.02, Balken, HOLZ, p - Y * 0.7, p + Y * (hoch + if hoch > 0.2 { 0.06 } else { 0.03 }), 0.07, 0.07);
        w.balken(0.02, Balken, V(1.5, 1.25, 0.8), p + Y * hoch, q + Y * hoch, 0.02, 0.02);
    }
}
fn modell([b, t]: [f32; 2], zufall: Los, bauen: impl Fn(&mut Werk, &mut Bau)) -> Bau {
    let fertige = |nah| {
        let mut bau = Bau {
            dachdecker: None,
            form: None,
            dreht: vec![],
            nah: vec![],
            fern: vec![],
            mass: [b, t],
            hoehe: 0.,
            tuer: [0., t / 2. + 0.7],
            blatt: None,
            treppe: None,
            hof: vec![],
            plaetze: vec![],
            ohne: 0,
            schild: Default::default(),
            steht: Default::default(),
            lichter: vec![],
            rauch: vec![],
            dampf: vec![],
            stufen: vec![
                (0.02, "Grube"),
                (0.07, "Sockel"),
                (0.18, "Schwellen"),
                (0.24, "Ständer"),
                (0.34, "Riegel und Streben"),
                (0.44, "Dachstuhl"),
                (0.57, "Gefache"),
                (0.72, "Dach"),
                (0.93, "Ausbau"),
            ],
        };
        let mut w = Werk::neu(nah, zufall);
        bauen(&mut w, &mut bau);
        w.oeffnen();
        bau.blatt = w.blaetter.first().copied();
        bau.nah = w.netze;
        bau.steht[0] = w.steht;
        bau
    };
    let mut bau = fertige(true);
    let fern = fertige(false);
    bau.fern = fern.nah;
    let ([schild, _], [steht, _]) = (fern.schild, fern.steht);
    (bau.schild[1], bau.steht[1]) = (schild, steht);
    bau.hoehe = bau.nah.iter().flat_map(|n| &n.ort).map(|p| p[1]).fold(0., f32::max);
    for rad in &bau.dreht {
        for p in rad.netz.iter().flat_map(|n| &n.ort) {
            let punkt = V(p[0], p[1], p[2]);
            let achse = V(rad.achse[0], rad.achse[1], rad.achse[2]);
            let mitte = achse * punkt.punkt(achse);
            let ausschlag = (punkt - mitte).lang() * achse.kreuz(Y).lang();
            bau.hoehe = bau.hoehe.max(rad.ort[1] + mitte.1 + ausschlag);
        }
    }
    bau
}
/// Lower than any eaves of thatch, higher than any haystack.
const HEUHOCH: f32 = 1.62;
/// Which corners have something above them that keeps snow and rain off: a roof, a shelf, an awning. Tiles never do, they are the roof.
pub fn gedeckt(netze: &[Netz]) -> Vec<Vec<bool>> {
    use std::collections::HashMap;
    let ecke = |n: &Netz, i: u32| V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]);
    let feld = |x: f32| (x * 2.).floor() as i32;
    let mut decken: HashMap<(i32, i32), Vec<([V; 3], bool)>> = HashMap::new();
    for n in netze {
        // An awning may share its mesh with a flower box: cloth is wide and keeps the snow off, leaves are small or carry a mark.
        let tuch = matches!(n.stoff, Tuch | Pflanze);
        for d in n.index.as_chunks::<3>().0 {
            let p = d.map(|i| ecke(n, i));
            // Upright faces keep nothing off.
            let weit = ((p[1].0 - p[0].0) * (p[2].2 - p[0].2) - (p[1].2 - p[0].2) * (p[2].0 - p[0].0)).abs();
            if weit < if tuch { 0.02 } else { 1e-3 } || tuch && n.uv[d[0] as usize][0] >= 900. {
                continue;
            }
            let spanne = |a: [f32; 3]| (feld(a[0].min(a[1]).min(a[2])), feld(a[0].max(a[1]).max(a[2])));
            let ((x0, x1), (z0, z1)) = (spanne(p.map(|p| p.0)), spanne(p.map(|p| p.2)));
            for x in x0..=x1 {
                for z in z0..=z1 {
                    decken.entry((x, z)).or_default().push((p, n.stoff == Balken));
                }
            }
        }
    }
    let ueber = |q: V, luft: f32, latten: bool| {
        decken.get(&(feld(q.0), feld(q.2))).is_some_and(|v| {
            v.iter().filter(|d| latten || !d.1).any(|([a, b, c], _)| {
                let k = |u: &V, v: &V| (v.0 - u.0) * (q.2 - u.2) - (v.2 - u.2) * (q.0 - u.0);
                let (r, s, t) = (k(b, c), k(c, a), k(a, b));
                let summe = r + s + t;
                (r >= 0. && s >= 0. && t >= 0. || r <= 0. && s <= 0. && t <= 0.) && summe != 0. && (a.1 * r + b.1 * s + c.1 * t) / summe > q.1 + luft
            })
        })
    };
    let zu = |q: V, luft: f32| ueber(q, luft, true);
    netze
        .iter()
        .map(|n| {
            let mut aus = vec![false; n.ort.len()];
            if matches!(n.stoff, Ziegel | Schindel | Glas) {
                return aus;
            }
            // A face is a fan around its first corner and is covered as a whole or not at all.
            for f in n.index.as_chunks::<3>().0.chunk_by(|a, b| a[0] == b[0]) {
                // Thatch begins above the heads, what lies lower is hay.
                if f.iter().flatten().all(|&i| n.normale[i as usize][1] < 0.3) || n.stoff == Stroh && n.ort[f[0][0] as usize][1] > HEUHOCH {
                    continue;
                }
                // Turf that lies open, however near something stands on it: the snow would lie round it in jags.
                if n.farbe[f[0][0] as usize][3] == keller::OFFEN {
                    continue;
                }
                if n.getreten(f[0][0] as usize) {
                    // Beaten earth decides at every corner: the edge of the snow lies soft across its faces, see haus.gdshader.
                    // A single timber above keeps nothing off it.
                    f.iter().flatten().for_each(|&i| aus[i as usize] = ueber(ecke(n, i), 0.2, false));
                    continue;
                }
                let proben = f.iter().flat_map(|d| {
                    let [a, b, c] = d.map(|i| ecke(n, i));
                    let m = (a + b + c) * (1. / 3.);
                    [m, a + (m - a) * 0.25, b + (m - b) * 0.25, c + (m - c) * 0.25]
                });
                let (mut unter, mut alle) = (0, 0);
                // Rafters lie close under their boards.
                let luft = if n.stoff == Balken { 0.05 } else { 0.2 };
                for q in proben {
                    unter += zu(q, luft) as i32;
                    alle += 1;
                }
                if unter * 5 >= alle * 3 {
                    f.iter().flatten().for_each(|&i| aus[i as usize] = true);
                }
            }
            aus
        })
        .collect()
}
impl Bau {
    /// Pulls in whatever overhangs the walls at head height and above to so many metres: left, right, back and front.
    /// Where a neighbour stands close the carpenter saws his rafters short.
    pub fn schmiege(&mut self, grenzen: [Option<f32>; 4]) {
        const KOPF: f32 = 1.6;
        for (k, grenze) in grenzen.into_iter().enumerate() {
            let Some(grenze) = grenze else { continue };
            let (a, s) = (k / 2 * 2, if k % 2 == 0 { -1. } else { 1. });
            let halb = self.mass[k / 2] / 2.;
            let frei = |netze: &[Netz], steht: &[(usize, std::ops::Range<usize>)]| {
                let da = |i: usize, k: usize| steht.iter().any(|(j, r)| *j == i && r.contains(&k));
                netze
                    .iter()
                    .enumerate()
                    .flat_map(|(i, n)| n.ort.iter().enumerate().filter(move |(k, p)| p[1] > KOPF && p[a] * s > halb && !da(i, *k)).map(|(_, p)| p[a] * s))
                    .fold(halb, f32::max)
            };
            let weit = frei(&self.nah, &self.steht[0]).max(frei(&self.fern, &self.steht[1]));
            if weit <= halb + grenze {
                continue;
            }
            let von = halb - 0.15;
            let eng = (halb + grenze - von) / (weit - von);
            let rein = |p: &mut [f32; 3]| {
                let da = p[1] > KOPF && p[a] * s > von;
                if da {
                    p[a] = s * (von + (p[a] * s - von) * eng);
                }
                da
            };
            for (netze, schild, steht) in [(&mut self.nah, &self.schild[0], &self.steht[0]), (&mut self.fern, &self.schild[1], &self.steht[1])] {
                let aussen = schild.iter().flat_map(|(i, r)| &netze[*i].ort[r.clone()]).map(|p| p[a] * s).fold(von, f32::max);
                let ruck = s * (von - aussen) * (1. - eng);
                for (i, r) in schild {
                    netze[*i].ort[r.clone()].iter_mut().for_each(|p| p[a] += ruck);
                }
                for (i, n) in netze.iter_mut().enumerate() {
                    let fest = |k: usize| schild.iter().chain(steht).any(|(j, r)| *j == i && r.contains(&k));
                    for (k, (p, v)) in n.ort.iter_mut().zip(&mut n.normale).enumerate() {
                        if !fest(k) && rein(p) {
                            v[a] /= eng.max(0.25);
                            *v = V(v[0], v[1], v[2]).eins().ort();
                        }
                    }
                }
            }
            for p in self.rauch.iter_mut().chain(&mut self.dampf) {
                rein(p);
            }
        }
    }
    /// The painted board on its bracket, for haus.gdshader: where it hangs, then whole centimetres down from there and behind the
    /// point the metres to each side. Below zero if it is turned the other way, see `zunft::quer`.
    pub fn schild(&self) -> Option<[f32; 4]> {
        let orte = || self.schild[0].iter().flat_map(|(i, r)| &self.nah[*i].ort[r.clone()]);
        let rand = |a: usize| orte().fold((f32::MAX, f32::MIN), |(k, g), p| (k.min(p[a]), g.max(p[a])));
        orte().next()?;
        let [x, y, z] = [0, 1, 2].map(rand);
        let (mitte, hier) = ([(x.0 + x.1) / 2., y.1, (z.0 + z.1) / 2.], zunft::richtung(x.0));
        let quer = zunft::quer(hier);
        let breit = orte().map(|p| ((p[0] - mitte[0]) * quer.0 + (p[2] - mitte[2]) * quer.2).abs()).fold(0., f32::max);
        Some([mitte[0], mitte[1], mitte[2], hier * (((y.1 - y.0) * 100.).ceil() + (breit + 0.03).min(0.99))])
    }
    /// How high it reaches over each square metre of its plot and one row around, row by row from the back left.
    pub fn hoehen(&self) -> (usize, Vec<f32>) {
        let [n, m] = self.mass.map(|l| l.ceil() as usize + 2);
        let mut hoch = vec![0f32; n * m];
        let feld = |x: f32, halb: f32, n: usize| ((x + halb + 1.).max(0.) as usize).min(n - 1);
        for netz in &self.fern {
            for d in netz.index.chunks_exact(3) {
                let p = [0, 1, 2].map(|k| netz.ort[d[k] as usize]);
                let spanne = |a: usize| p.iter().map(|p| p[a]).fold((f32::MAX, f32::MIN), |s, x| (s.0.min(x), s.1.max(x)));
                let ((x0, x1), (tief, y), (z0, z1)) = (spanne(0), spanne(1), spanne(2));
                // Seen from afar a whole slope of the roof is two triangles: over each square it is only as high as there.
                let [u, v] = [1, 2].map(|k| [0, 1, 2].map(|a| p[k][a] - p[0][a]));
                let flach = u[2] * v[0] - u[0] * v[2];
                let steigt = [(u[1] * v[2] - u[2] * v[1]) / flach, (u[0] * v[1] - u[1] * v[0]) / flach].map(|s| -s);
                let ueber = |i: usize, j: usize| {
                    if flach.abs() < 1e-3 {
                        return y;
                    }
                    let (x, z) = (i as f32 - 1. - self.mass[0] / 2., j as f32 - 1. - self.mass[1] / 2.);
                    let ecke = |a: f32, b: f32| p[0][1] + (x + a - p[0][0]) * steigt[0] + (z + b - p[0][2]) * steigt[1];
                    [(0., 0.), (1., 0.), (0., 1.), (1., 1.)].into_iter().map(|(a, b)| ecke(a, b)).fold(tief, f32::max).min(y)
                };
                for j in feld(z0, self.mass[1] / 2., m)..=feld(z1, self.mass[1] / 2., m) {
                    for i in feld(x0, self.mass[0] / 2., n)..=feld(x1, self.mass[0] / 2., n) {
                        hoch[j * n + i] = hoch[j * n + i].max(ueber(i, j));
                    }
                }
            }
        }
        (n, hoch)
    }
    /// How high the step is on which somebody stands before the door. Further steps lead down where the ground falls away.
    pub fn stufe(&self, [x, z]: [f32; 2]) -> Option<f32> {
        let [mitte, wand, n, hoch] = self.treppe?;
        let j = n - ((z - wand - 0.05) / 0.277).floor();
        ((x - mitte).abs() < 0.8 && j > -3. && j <= n + 1.).then(|| j.min(n) * hoch / n - if j < 1. { 0.05 } else { 0. })
    }
    fn platz(&mut self, name: &'static str, ort: V, blick: f32) {
        self.plaetze.push(Platz { name, ort: ort.ort(), blick });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn punkt([x, y, z]: [f32; 3]) -> V {
        V(x, y, z)
    }
    /// It stands in place of the wall round the yard, on two sides, and does not reach into the neighbour's garden.
    #[test]
    fn der_fels_im_bruch_bleibt_auf_seinem_grund() {
        for saat in 0..4 {
            let bau = baue(Art::Steinbruch, saat);
            for n in bau.nah.iter().chain(&bau.fern) {
                let fels = n.ort.iter().zip(&n.uv).filter(|(_, u)| u[0] >= 450. && n.stoff == Stoff::Erde);
                for (p, _) in fels {
                    assert!((-5.1..4.5).contains(&p[0]) && (-5.1..4.5).contains(&p[2]), "Fels bei {p:?}, Saat {saat}");
                }
            }
        }
    }
    #[test]
    fn netze() {
        for art in Art::ALLE {
            for saat in [0, 1, 42, 99, u64::MAX] {
                let bau = baue(art, saat);
                for lod in [&bau.nah, &bau.fern] {
                    let mut ende = 0f32;
                    for n in lod {
                        for &[x, y, z] in &n.ort {
                            // From afar the leaves on the arbour are larger, so that they close.
                            // Only steps in the ground may reach further, for a slope before the door, and the ramp for the carts.
                            let vor = if y >= 0. {
                                2.1
                            } else if art == Karrenschuppen {
                                3.5
                            } else {
                                2.8
                            };
                            assert!(
                                x.abs() <= bau.mass[0] / 2. + 1.12
                                    && z.abs() <= bau.mass[1] / 2. + vor
                                    && (-2.02..=bau.hoehe + if art == Garten { 0.25 } else { 0.01 }).contains(&y),
                                "{art:?} {x} {y} {z}"
                            );
                        }
                        let len = n.ort.len();
                        assert_eq!([n.normale.len(), n.uv.len(), n.farbe.len(), n.folge.len()], [len; 4]);
                        assert!(
                            n.ort.iter().flatten().chain(n.normale.iter().flatten()).chain(n.uv.iter().flatten()).chain(n.farbe.iter().flatten()).all(|x| x.is_finite()),
                            "{art:?} {saat} {:?} {:?}",
                            n.stoff,
                            n.ort.iter().zip(&n.normale).zip(&n.folge).find(|((o, n), _)| !o.iter().chain(*n).all(|x| x.is_finite()))
                        );
                        assert!(n.farbe.iter().all(|c| (0.0..=1.0).contains(&c[3])));
                        assert_eq!(n.index.len() % 3, 0);
                        for e in n.index.as_chunks::<3>().0 {
                            let [a, b, c] = [e[0], e[1], e[2]].map(|i| punkt(n.ort[i as usize]));
                            let normal = (b - a).kreuz(c - a).eins();
                            for &i in e {
                                let j = i as usize;
                                // Round things bend their light, living rock most of all.
                                let rund = if n.uv[j][0] >= 1000. && n.stoff == Erde { 0.3 } else { 0.6 };
                                assert!(normal.punkt(punkt(n.normale[j])) > rund, "{art:?} {:?} {a:?} {b:?} {c:?}", n.stoff);
                                let f = n.folge[j];
                                assert!(f > 0. && f <= 1.);
                                assert_eq!(f, n.folge[e[0] as usize]);
                                if matches!(n.stoff, Ziegel | Schindel | Stroh) {
                                    assert!(f >= 0.72, "{art:?} {:?} {f} {a:?}", n.stoff);
                                }
                                ende = ende.max(f);
                            }
                        }
                    }
                    assert_eq!(ende, 1.);
                }
            }
        }
    }
    #[test]
    fn schmale_traufe() {
        for art in [Schmiede, Taverne, Handwerkerhaus, Wohnhaus, Karrenschuppen] {
            for saat in 0..8 {
                let mut m = baue(art, saat * 7919 + 3);
                m.schmiege([Some(0.1), None, Some(0.3), Some(0.)]);
                let vorn = |i: usize, k: usize| m.steht[i / 100].iter().any(|(j, r)| *j == i % 100 && r.contains(&k));
                for (i, n) in m.nah.iter().enumerate().chain(m.fern.iter().enumerate().map(|(i, n)| (i + 100, n))) {
                    for (_, p) in n.ort.iter().enumerate().filter(|(k, p)| p[1] > 1.6 && !vorn(i, *k)) {
                        assert!(p[0] > -m.mass[0] / 2. - 0.101 && p[2] > -m.mass[1] / 2. - 0.301 && p[2] < m.mass[1] / 2. + 0.001, "{art:?} {p:?}");
                    }
                    assert!(n.normale.iter().flatten().all(|x| x.is_finite()));
                }
                // Loom, awning and the stone storey of the tavern stand where they stood.
                let da = |b: &Bau| b.steht[0].iter().flat_map(|(i, r)| b.nah[*i].ort[r.clone()].to_vec()).collect::<Vec<_>>();
                assert!(da(&baue(art, saat * 7919 + 3)) == da(&m) && (!matches!(art, Handwerkerhaus | Taverne) || !da(&m).is_empty()));
                // The board of the guild stays flat: one layer of paint lies on the other everywhere.
                let weit = |b: &Bau| b.schild[0].iter().flat_map(|(i, r)| b.nah[*i].ort[r.clone()].to_vec()).collect::<Vec<_>>();
                let (vorher, jetzt) = (weit(&baue(art, saat * 7919 + 3)), weit(&m));
                for (p, q) in vorher.iter().zip(&jetzt) {
                    assert!((0..3).all(|k| (p[k] - q[k] - vorher[0][k] + jetzt[0][k]).abs() < 1e-4));
                }
            }
        }
    }
    /// What swings in the wind is the whole board and nothing beside it: same bounds as in haus.gdshader.
    #[test]
    fn nur_das_schild_schwingt() {
        for art in [Backstube, Schmiede, Handwerkerhaus, Gaestehaus, Taverne, Braukeller, Fischer, Saege, Muehle, Weide, Salzerei, Tor] {
            for eng in [None, Some(0.1)] {
                let mut m = baue(art, 1);
                m.schmiege([eng, eng, None, None]);
                let s = m.schild().unwrap();
                let quer = zunft::quer(s[3].signum());
                for (i, n) in m.nah.iter().enumerate() {
                    for (k, p) in n.ort.iter().enumerate() {
                        let d = [0, 1, 2].map(|a| p[a] - s[a]);
                        let (laengs, dick) = ((d[0] * quer.0 + d[2] * quer.2).abs(), (d[2] * quer.0 - d[0] * quer.2).abs());
                        let drin = d[1] < 0.01 && d[1] > -0.01 * s[3].abs().floor() - 0.02 && laengs < s[3].abs().fract() && dick < 0.1;
                        let eigen = m.schild[0].iter().any(|(j, r)| *j == i && r.contains(&k));
                        // The bracket right above the hook hardly moves.
                        assert!(eigen == drin || !eigen && d[1] > -0.12, "{art:?} {eng:?} {:?} {d:?} {s:?}", n.stoff);
                    }
                }
            }
        }
    }
    /// The table for the dough is the one place in the yard of a bakery where no snow stays.
    #[test]
    fn der_backtisch_ist_gewischt() {
        for b in [baue(Backstube, 1).nah, baue(Backstube, 1).fern] {
            let n = b.iter().find(|n| n.stoff == Brett).unwrap();
            let auf = |i: &usize| n.normale[*i][1] > 0.9 && (n.ort[*i][0] + 1.1).abs() < 0.81 && (n.ort[*i][2] - 3.083).abs() < 0.43 && (0.9..0.95).contains(&n.ort[*i][1]);
            let (ja, nein): (Vec<_>, Vec<_>) = (0..n.ort.len()).partition(|&i| n.uv[i][0] > 900.);
            assert!(ja.iter().filter(|i| auf(i)).count() >= 4 && !nein.iter().any(|i| auf(i)));
        }
    }
    /// The goods of the craftsmen lie dry under their awning.
    #[test]
    fn unter_der_markise_liegt_kein_schnee() {
        for netze in [baue(Handwerkerhaus, 1).nah, baue(Handwerkerhaus, 1).fern] {
            let zu = gedeckt(&netze);
            let auf = |p: &[f32; 3]| (p[0] + 2.8).abs() < 0.7 && (p[2] - 5.97).abs() < 0.45 && (0.9..1.3).contains(&p[1]);
            let tisch = || netze.iter().zip(&zu).flat_map(|(n, zu)| n.ort.iter().zip(&n.normale).zip(zu)).filter(|((p, v), _)| auf(p) && v[1] > 0.9);
            assert!(tisch().count() >= 4);
            let nass: Vec<_> = tisch().filter(|x| !x.1).collect();
            assert!(nass.is_empty(), "{nass:?}");
        }
    }
    /// Shelves under a roof stay dry, the roof does not.
    #[test]
    fn unter_dach_liegt_kein_schnee() {
        let m = baue(Lager, 1);
        let zu = gedeckt(&m.nah);
        let (mut trocken, mut alle) = (0, 0);
        for (n, zu) in m.nah.iter().zip(&zu) {
            for ((p, v), &t) in n.ort.iter().zip(&n.normale).zip(zu) {
                if v[1] > 0.9 && (0.3..2.).contains(&p[1]) && p[0].abs() < 3. && p[2].abs() < 4. {
                    alle += 1;
                    trocken += t as i32;
                }
                assert!(!t || !matches!(n.stoff, Ziegel | Schindel));
            }
        }
        assert!(alle > 50 && trocken * 100 > alle * 95, "{trocken} von {alle}");
        // Roof tiles count as roof, so nothing below head height may be made of them.
        for art in Art::ALLE.into_iter().filter(|&a| !matches!(a, Burg)) {
            for n in baue(art, 1).nah.iter().filter(|n| n.stoff == Ziegel) {
                assert!(n.ort.iter().all(|p| p[1] > 1.3), "{art:?}");
            }
        }
    }
    #[test]
    fn lod() {
        let zahl = |netze: &[Netz]| netze.iter().map(|n| n.index.len() / 3).sum::<usize>();
        for art in Art::ALLE {
            for saat in 0..24 {
                let bau = baue(art, saat);
                let (n, f) = (zahl(&bau.nah), zahl(&bau.fern));
                // So small a thing has little to save.
                assert!(5 * f <= n || n < 2500, "{art:?} {saat} {n} {f}");
                for achse in [X, -X, Y, -Y, Z, -Z] {
                    let rand = |lod: &[Netz]| lod.iter().flat_map(|netz| &netz.ort).map(|&p| punkt(p).punkt(achse)).fold(f32::MIN, f32::max);
                    let abweichung = (rand(&bau.nah) - rand(&bau.fern)).abs();
                    // A single flower may stick out a little further.
                    assert!(abweichung < 0.2, "{art:?} {saat} {achse:?} {abweichung}");
                }
                if art == Wohnhaus {
                    assert!(n <= 29400, "{saat} {n}");
                }
                if art == Burg {
                    assert!(n <= 110000);
                }
            }
        }
    }
    #[test]
    fn dach_folgt_dem_dachstuhl() {
        for art in Art::ALLE {
            let bau = baue(art, 42);
            for lod in [&bau.nah, &bau.fern] {
                let deckung = lod.iter().filter(|n| matches!(n.stoff, Ziegel | Schindel | Stroh)).flat_map(|n| n.folge.iter().copied()).reduce(f32::min);
                if deckung.is_none() {
                    assert!(matches!(art, Fischer | Marktplatz | Acker | Steinbruch | Stollen | Keller | Mauer | Marktkreuz | Pranger | Garten | Festplatz | Hopfengarten));
                    continue;
                }
                let tragwerk = lod.iter().filter(|n| matches!(n.stoff, Balken | Brett)).flat_map(|n| n.folge.iter().copied()).filter(|f| (0.44..0.57).contains(f)).reduce(f32::max);
                assert!(tragwerk.unwrap() < deckung.unwrap());
            }
        }
    }

    #[test]
    fn plaetze() {
        for (art, namen) in [
            (Wohnhaus, &["holz"][..]),
            (Lager, &["stamm", "brennholz", "bretter", "fisch", "kohl"]),
            (Saege, &["bock", "stamm", "bretter"]),
            (Holzfaeller, &["klotz", "stapel"]),
            (Fischer, &["angeln", "korb"]),
            (Burg, &["tor", "hof"]),
        ] {
            let bau = baue(art, 13);
            for name in namen {
                let anzahl = bau.plaetze.iter().filter(|p| p.name == *name).count();
                assert!(anzahl >= if art == Lager { 2 } else { 1 });
            }
        }
    }

    #[test]
    fn zier_und_fluegel() {
        for art in Zier::ALLE {
            for saat in 0..3 {
                let b = ziere(art, saat);
                let achsen = match art {
                    Zier::Handkarren => 2,
                    Zier::Ochsenkarren | Zier::Haendlerwagen => 4,
                    // It hangs on its hook.
                    Zier::Laterne => 1,
                    _ => 0,
                };
                assert_eq!(b.dreht.len(), achsen);
                for d in &b.dreht {
                    assert_eq!(d.achse, X.ort());
                    assert!(d.ort[0].abs() < 1., "{art:?}");
                    pruefe_teile(&d.netz);
                    if art == Zier::Laterne {
                        assert!(d.netz.iter().flat_map(|n| &n.ort).all(|p| p[1] < 0.02 && d.ort[1] + p[1] > 1.5));
                        continue;
                    }
                    let radius = d.netz.iter().flat_map(|n| &n.ort).map(|p| p[1].hypot(p[2])).fold(0., f32::max);
                    assert!((radius - d.ort[1]).abs() < 0.02);
                }
                let groesse = |netze: &[Netz]| netze.iter().map(|n| n.index.len()).sum::<usize>();
                // What is that light from afar has nothing left to save.
                assert!(groesse(&b.fern) * 5 <= groesse(&b.nah) || groesse(&b.fern) < 1200, "{art:?} {} {}", groesse(&b.nah), groesse(&b.fern));
                for lod in [&b.fern, &b.nah] {
                    pruefe_teile(lod);
                    assert!(lod.iter().flat_map(|n| &n.folge).any(|&f| f == 1.));
                }
            }
        }
        let m = baue(Muehle, 42);
        assert_eq!(m.dreht.len(), 2);
        // No corner of a wall lies where the cap begins: it would be wrung.
        for n in m.nah.iter().chain(&m.fern) {
            assert!(n.ort.iter().zip(&n.folge).all(|(p, &f)| p[1] < KAPPE_AB || f > 0.43), "{:?}", n.stoff);
        }
        let d = &m.dreht[0];
        assert_eq!(d.achse, Z.ort());
        pruefe_teile(&d.netz);
        for &[x, y, z] in d.netz.iter().flat_map(|n| &n.ort) {
            assert!(d.ort[1] > x.hypot(y));
            // All but the shaft stays clear of the gallery and of the sign below it.
            assert!(z + d.ort[2] > 4.2 || x.hypot(y) < 0.24);
        }
    }
    fn pruefe_teile(netz: &[Netz]) {
        assert!(!netz.is_empty());
        for n in netz {
            assert!(n.farbe.iter().flatten().chain(n.uv.iter().flatten()).all(|x| x.is_finite()));
            for &[a, b, c] in n.index.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| punkt(n.ort[i as usize]));
                let normal = (q - p).kreuz(r - p).eins();
                for i in [a, b, c] {
                    assert!(normal.punkt(punkt(n.normale[i as usize])) > 0.6, "{:?} {p:?} {q:?} {r:?}", n.stoff);
                    let f = n.folge[i as usize];
                    assert!(f > 0. && f <= 1. && f == n.folge[a as usize]);
                }
            }
        }
    }
    #[test]
    fn burg_waechst_am_selben_ort() {
        for saat in [0, 42, u64::MAX] {
            let alt = baue(Burg, saat);
            assert!(burg_stufe(2, saat) == alt);
            let mut vorher = 0.;
            for stufe in 0..5 {
                let b = burg_stufe(stufe, saat);
                assert_eq!((b.mass, b.hof.last(), &b.plaetze), (alt.mass, alt.hof.last(), &alt.plaetze));
                // From the gate to the steps nobody walks through a wall.
                assert!(b.blatt.is_some() && b.hof.windows(2).all(|p| p[0][2] < p[1][2]));
                assert!(b.hoehe > vorher);
                for name in ["bretter", "stein", "brennholz", "stamm"] {
                    let stellen: Vec<_> = b.plaetze.iter().filter(|p| p.name == name).collect();
                    assert_eq!(stellen.len(), 2);
                    for p in stellen {
                        let [x, _, z] = p.ort;
                        let breit = if matches!(name, "stamm" | "bretter") { 1.56 } else { 0.58 };
                        assert!(x.abs() - breit > 1.45 && (x.abs() + breit).hypot(z + 0.52) < 11.88);
                    }
                }
                vorher = b.hoehe;
                let zahl = |netze: &[Netz]| netze.iter().map(|n| n.index.len() / 3).sum::<usize>();
                // The openings behind doors and windows cost about 1500 of them, the paved yard with its herbs about 7500.
                assert!(zahl(&b.nah) <= 126000 && 5 * zahl(&b.fern) <= zahl(&b.nah), "{stufe} {} {}", zahl(&b.nah), zahl(&b.fern));
                for lod in [&b.nah, &b.fern] {
                    pruefe_teile(lod);
                    assert!(lod.iter().flat_map(|n| &n.folge).any(|&f| f == 1.));
                    for n in lod {
                        for e in n.index.as_chunks::<3>().0 {
                            let p = e.map(|i| n.ort[i as usize]);
                            assert!(
                                p.iter().all(|v| v[0] > 1.45)
                                    || p.iter().all(|v| v[0] < -1.45)
                                    || p.iter().all(|v| v[2] < 4.5)
                                    || p.iter().all(|v| v[1] <= 0.07)
                                    || p.iter().all(|v| v[1] > 2.89),
                                "{stufe}: {p:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn wagen_mit_deichsel_und_raedern() {
        for art in [Zier::Handkarren, Zier::Ochsenkarren, Zier::Haendlerwagen] {
            let bau = ziere(art, 42);
            let rand = |achse: V| {
                let statisch = bau.nah.iter().flat_map(|n| &n.ort).map(|&p| punkt(p).punkt(achse));
                let rollend = bau.dreht.iter().flat_map(|d| {
                    d.netz.iter().flat_map(|n| &n.ort).map(move |&p| {
                        let v = punkt(p);
                        // Include the tyre even when a spoke is horizontal.
                        punkt(d.ort).punkt(achse) + v.0 * achse.0 + achse.2.abs() * v.1.hypot(v.2)
                    })
                });
                statisch.chain(rollend).fold(f32::MIN, f32::max)
            };
            let (b, t) = (rand(X) + rand(-X), rand(Z) + rand(-Z));
            println!("{art:?} {b:.4} × {t:.4} m");
            assert!(t <= bau.mass[1] && b <= bau.mass[0] && t >= 1.8, "{art:?} {b} {t}");
            if art == Zier::Handkarren {
                assert!(t <= 2.2);
            } else {
                assert!(t <= 3.5);
            }
        }
    }

    #[test]
    fn marktaufbau() {
        let platz = baue(Marktplatz, 42);
        assert_eq!(platz.plaetze.iter().filter(|p| p.name == "stand").count(), 6);
        for p in platz.plaetze.iter().filter(|p| p.name != "brunnen") {
            let z = kreis(p.blick);
            let x = Y.kreuz(z);
            for &q in platz.nah.iter().flat_map(|n| &n.ort).filter(|q| q[1] > 0.36) {
                let v = punkt(q) - punkt(p.ort);
                let seite = v.punkt(x).abs();
                let tief = v.punkt(z);
                assert!(seite > 1.2 || tief.abs() > 0.9, "stand {q:?}");
                // The stage centre is 6.8 m from the well, the front has steps.
                assert!(seite > 2.34 || !(-2.87..=1.44).contains(&tief), "buehne {q:?}");
            }
        }
        for i in 0..6 {
            let b = stand(i, 42);
            assert_eq!(b.mass, [2.4, 1.8]);
            assert!(b == stand(i, 42));
            assert_ne!(b.nah, stand((i + 1) % 6, 42).nah);
            let anzahl = |netz: &[Netz]| netz.iter().map(|n| n.index.len()).sum::<usize>();
            // The goods of the near stall are laid out by the game.
            assert!(anzahl(&b.fern) * 5 <= anzahl(&b.nah) * 2);
            for lod in [&b.nah, &b.fern] {
                pruefe_teile(lod);
                assert!(lod.len() <= 3);
                let mut schritte = [false; 4];
                for n in lod {
                    for (&f, p) in n.folge.iter().zip(&n.ort) {
                        let j = b.stufen.partition_point(|(start, _)| *start <= f) - 1;
                        schritte[j] = true;
                        if j == 0 {
                            assert_eq!(n.stoff, Balken);
                        }
                        if j == 1 {
                            assert!(p[1] < 1.1);
                        }
                        if j == 2 {
                            assert_eq!(n.stoff, Tuch);
                        }
                        if j == 3 {
                            assert!(p[1] > 0.85);
                        }
                    }
                }
                assert_eq!(schritte, [true; 4]);
                assert!(lod.iter().flat_map(|n| &n.folge).any(|&f| f == 1.));
            }
        }
    }

    #[test]
    fn raeuberlager() {
        for saat in 0..3 {
            let zelt = ziere(Zier::Zelt, saat);
            assert_eq!(zelt.mass, [2.6, 3.2]);
            assert!(zelt == ziere(Zier::Zelt, saat + 3));
            assert_ne!(zelt.hoehe, ziere(Zier::Zelt, saat + 1).hoehe);
            let feuer = ziere(Zier::Lagerfeuer, saat);
            assert_eq!((feuer.lichter.len(), feuer.rauch.len()), (1, 1));
            assert!(feuer.rauch[0][1] > feuer.lichter[0][1]);
            let bank = ziere(Zier::Sitzstamm, saat);
            assert_eq!(bank.mass[0], 1.9);
            for lod in [bank.nah, bank.fern] {
                let hoehe = lod.iter().flat_map(|n| &n.ort).map(|p| p[1]).fold(0., f32::max);
                assert!((hoehe - 0.51).abs() < 0.0001);
            }
            for art in [Zier::Zelt, Zier::Sitzstamm, Zier::Beutehaufen, Zier::Lagerfeuer] {
                let b = ziere(art, saat);
                for p in b.nah.iter().chain(&b.fern).flat_map(|n| &n.ort) {
                    assert!(p[0].abs() <= b.mass[0] * 0.5 + 0.001 && p[2].abs() <= b.mass[1] * 0.5 + 0.001, "{art:?} {p:?}");
                }
            }
        }
    }

    #[test]
    fn gleiche_saat() {
        for art in Art::ALLE {
            assert!(baue(art, 42) == baue(art, 42));
        }
    }
}
