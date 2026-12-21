//! Die Hirschmark. A single landscape with roads that are passable by the
//! very same route solver the companies and wagons use during a game.
use crate::{
    navigation::{Grid, Travel},
    terrain::*,
};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceKind {
    Abbey,
    Ruin,
    Hamlet,
    Camp,
    Port,
    Quarry,
    Shrine,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Place {
    pub kind: PlaceKind,
    pub name: &'static str,
    pub at: Point,
    pub house: usize,
    pub tale: &'static str,
}

impl Place {
    pub fn door(self) -> Point {
        [
            self.at[0],
            self.at[1]
                + if self.kind == PlaceKind::Ruin {
                    5.5
                } else {
                    3.8
                },
        ]
    }
    pub fn radius(self) -> f32 {
        if self.kind == PlaceKind::Ruin {
            5.
        } else {
            3.05
        }
    }
}

const fn place(
    kind: PlaceKind,
    name: &'static str,
    x: i16,
    z: i16,
    house: usize,
    tale: &'static str,
) -> Place {
    Place {
        kind,
        name,
        at: [x as f32, z as f32],
        house,
        tale,
    }
}

use PlaceKind::*;
pub const PLACES: [Place; 28] = [
    place(
        Hamlet,
        "Erlenheim",
        22,
        2,
        0,
        "Unter drei Erlen schworen die ersten Siedler, einander bei Feuer und Fehde beizustehen.",
    ),
    place(
        Ruin,
        "Hohenrain",
        -39,
        -36,
        0,
        "Über den Weiden steht der leere Turm der alten Vögte. Sein Brunnen führt noch Wasser.",
    ),
    place(
        Abbey,
        "Sankt Anselm",
        -43,
        15,
        0,
        "Ein kleines Spital an der Pilgerstraße. Im Winter teilen die Brüder ihren letzten Laib.",
    ),
    place(
        Camp,
        "Wolfsschlucht",
        32,
        -32,
        0,
        "Die Wölfe führen schwarze Wimpel und kennen jeden Schleichweg nach Erlenheim.",
    ),
    place(
        Shrine,
        "Kreuzbuche",
        -5,
        -48,
        3,
        "Der alte Buchenstamm trägt die Kerben der Reisenden, die den Nordpass überlebten.",
    ),
    place(
        Quarry,
        "Silberhang",
        5,
        38,
        2,
        "Wo früher Silber gesucht wurde, bauen Steinmetze hellen Kalkstein für die Kirchen der Mark ab.",
    ),
    place(
        Hamlet,
        "Rabenau",
        -70,
        -55,
        1,
        "Die Schafhirten treiben ihre Tiere im Herbst über den alten Karrenweg zum See.",
    ),
    place(
        Ruin,
        "Falkenstein",
        -97,
        -28,
        1,
        "Ein Blitz fuhr einst in den hohen Saal. Von hier überblickt man beide Ufer.",
    ),
    place(
        Camp,
        "Krähenholz",
        -120,
        -74,
        1,
        "Im schwarzen Tann warten Wegelagerer auf die Tuchhändler von Rabenau.",
    ),
    place(
        Shrine,
        "Adlersattel",
        -90,
        -96,
        1,
        "Noch heute legen Kaufleute einen Kiesel an den Fuß der steinernen Säule.",
    ),
    place(
        Port,
        "Blauwasser",
        -105,
        9,
        1,
        "Die Fischer kennen die tiefen Stellen im See. Bei Windstille setzen sie die Pilger über.",
    ),
    place(
        Hamlet,
        "Grünau",
        -61,
        69,
        2,
        "In guten Jahren reicht das Korn der Grünauer bis weit über den See hinaus.",
    ),
    place(
        Ruin,
        "Birkeneck",
        -112,
        74,
        2,
        "Birken sprengen das Tor der einstigen Zollburg. Der Schlüssel ruht noch beim Fährmann.",
    ),
    place(
        Port,
        "Abendsee",
        -93,
        42,
        2,
        "Mit dem Abendwind kommen die Lastkähne vom Nordufer. Sie bringen Salz und grobes Tuch.",
    ),
    place(
        Abbey,
        "Sankt Veit",
        -23,
        87,
        2,
        "Eine Äbtissin ließ hier die ersten Obstgärten der Mark anlegen. Die alten Sorten tragen noch.",
    ),
    place(
        Camp,
        "Dornhag",
        -129,
        30,
        2,
        "Hinter dem Dornwall teilen die Strandräuber ihre Beute aus den Überfällen am See.",
    ),
    place(
        Hamlet,
        "Nordhalde",
        17,
        -88,
        3,
        "Selbst im Hochsommer liegt Schnee auf den Gipfeln über den Köhlerhütten.",
    ),
    place(
        Quarry,
        "Schiefergrat",
        59,
        -77,
        3,
        "Schwarze Platten für die Dächer der Burgen und schweres Erz aus dem Innern des Berges.",
    ),
    place(
        Ruin,
        "Grimmenfels",
        98,
        -87,
        3,
        "Die letzte Feuerwache des Passes ist seit einem Menschenalter erloschen.",
    ),
    place(
        Camp,
        "Eisenklamm",
        107,
        -45,
        3,
        "Vom Pass herab ziehen die eisernen Reiter und fordern Zoll, wo ihnen keiner zusteht.",
    ),
    place(
        Abbey,
        "Sankt Jost",
        62,
        -12,
        4,
        "Die Schreiber des Stifts halten die alten Marktbriefe der Oststraße unter Verschluss.",
    ),
    place(
        Hamlet,
        "Auenfels",
        92,
        22,
        4,
        "Auf der alten Heerstraße tauschen die Töpfer ihre rot glasierten Krüge gegen Korn.",
    ),
    place(
        Shrine,
        "Dreibuchen",
        128,
        4,
        4,
        "An der östlichen Grenze brennt jede Nacht eine Lampe für die, die noch unterwegs sind.",
    ),
    place(
        Port,
        "Grafenhafen",
        113,
        78,
        4,
        "Am Ufer des großen Sees wird jedes Fass gewogen. Ein Anteil geht an die Waisen der Schiffer.",
    ),
    place(
        Ruin,
        "Riedburg",
        50,
        53,
        4,
        "Aus den Gräben der verfallenen Wasserburg rufen die Frösche. Ihre Mauern hüten die Oststraße.",
    ),
    place(
        Camp,
        "Fuchswald",
        34,
        95,
        4,
        "In der Dämmerung steigen die Füchse zu den Salzkarren am Südufer hinab.",
    ),
    place(
        Shrine,
        "Pilgerstein",
        6,
        94,
        2,
        "Der Wegweiser ist älter als die Burgen. Wer ihn liest, findet selbst bei Nebel nach Sankt Veit.",
    ),
    place(
        Quarry,
        "Roter Bruch",
        132,
        -28,
        4,
        "Der rote Sandstein bricht in geraden Blöcken. Die Steinmetze schneiden daraus ihre schönsten Bögen.",
    ),
];

const WIDE: usize = 305;
const HIGH: usize = 245;

/// Open strips belonging to the five villages. Their long edges follow
/// the contours and old lanes. Angles are measured in the x,z plane.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Croft {
    pub place: usize,
    pub at: Point,
    pub angle: f32,
    pub crop: &'static str,
}

impl Croft {
    const fn new(place: usize, x: f32, z: f32, degrees: f32, crop: &'static str) -> Self {
        Self {
            place,
            at: [x, z],
            angle: degrees.to_radians(),
            crop,
        }
    }

    pub fn gap(&self, p: Point) -> f32 {
        let (s, c) = self.angle.sin_cos();
        let [x, z] = [p[0] - self.at[0], p[1] - self.at[1]];
        let a = ((c * x + s * z).abs() - 3.).max(0.);
        let b = ((c * z - s * x).abs() - 1.9).max(0.);
        a.hypot(b)
    }
}

pub const CROFTS: [Croft; 15] = [
    Croft::new(0, 16.5, -2.5, 45., "spelt"),
    Croft::new(0, 14., 5.5, 45., "cabbage"),
    Croft::new(0, 28., 10.5, 45., "flax"),
    Croft::new(6, -64., -48.5, 105., "oats"),
    Croft::new(6, -75.5, -57., 105., "spelt"),
    Croft::new(6, -77., -49.5, 105., "apple"),
    Croft::new(11, -60., 63., 0., "flax"),
    Croft::new(11, -53.5, 72., 0., "cabbage"),
    Croft::new(11, -67., 63., 0., "spelt"),
    Croft::new(16, 17., -94., 165., "oats"),
    Croft::new(16, 10.5, -91.5, 165., "cabbage"),
    Croft::new(16, 23.5, -90.5, 165., "oats"),
    Croft::new(21, 92., 16., 15., "apple"),
    Croft::new(21, 85., 25.5, 75., "spelt"),
    Croft::new(21, 101., 21.5, 75., "apple"),
];

pub fn croft_at(at: Point, r: f32) -> Option<&'static str> {
    CROFTS
        .iter()
        .find(|f| distance(f.at, at) <= r + 3.6 && f.gap(at) <= r)
        .map(|f| PLACES[f.place].name)
}

pub fn make() -> Ground {
    let n = WIDE * HIGH;
    let mut g = Ground {
        w: WIDE,
        h: HIGH,
        x0: -152,
        z0: -122,
        cm: Vec::with_capacity(n),
        biome: Vec::with_capacity(n),
        roads: vec![false; n],
        ways: vec![],
    };
    for i in 0..n {
        let (y, k) = land(g.point(i));
        g.cm.push(y);
        g.biome.push(k);
    }
    // Reserve the foundations, including the final size of each keep.
    // Wagons stop by the door, never in the middle of a building.
    let mut reserved = vec![];
    for (p, r) in std::iter::once((castle(0), 5.)).chain(PLACES.iter().map(|p| (p.at, p.radius())))
    {
        for i in g.area(p, r - 0.1) {
            reserved.push(i)
        }
    }
    for &i in &reserved {
        g.biome[i] = CLIFF;
    }
    // Keep old roads in use. There are also isolated shrines and outlaw
    // enclaves with no road, where a patrol must find its own way.
    let lines = &[
        &[28, 0, 20, 21, 23, 24, 5, 2, 1, 6, 7, 10, 13, 11, 14, 26][..],
        &[2, 11, 12, 13],
        &[21, 22, 27],
        &[1, 4, 16, 17, 18],
        &[20, 17],
        &[20, 24],
    ];
    for line in lines {
        for e in line.windows(2) {
            let at = |i: usize| PLACES.get(i).map_or_else(|| gate(0), |p| p.door());
            if let Some(path) = Grid::new(&g, &[], 0, Travel::Supply).route(at(e[0]), at(e[1])) {
                for part in path.windows(2) {
                    let cells: Vec<_> = g.strip(part[0], part[1], 0.8).collect();
                    for i in cells {
                        g.roads[i] = true;
                        g.biome[i] = 0;
                    }
                }
                g.ways.push(path);
            }
        }
    }
    for i in reserved {
        g.biome[i] = 0;
    }
    for f in CROFTS {
        for i in g.area(f.at, 3.8).collect::<Vec<_>>() {
            if f.gap(g.point(i)) < 0.21 {
                g.biome[i] = FIELD;
            }
        }
    }
    g
}

fn land(p: Point) -> (i16, u8) {
    let [x, z] = p;
    let soft = (x * 0.139 + z * 0.106).sin()
        + (x * 0.178 - z * 0.15).cos() * 0.66
        + (x * 0.08 - z * 0.22).sin() * 0.53;
    let rough = (x * 0.74 + z * 0.31).cos() * 0.19
        + (z * 0.62 - x * 0.43).cos() * 0.12
        + (x * 1.65 + z * 1.91).sin() * 0.045;
    let north = smooth((-z - 32.) / 58.);
    let edge = smooth(((x.abs() - 132.).max(z.abs() - 101.)) / 20.);
    let ridge = (x * 0.077 + z * 0.11).sin() * (z * 0.093 - x * 0.039).sin();
    let mut y = 1.62
        + 0.38 * soft
        + 0.55 * ridge
        + rough * 0.42
        + north * (2.1 + ridge * 1.7)
        + hill(p, [-26., -19.], 15.) * 7.7
        + hill(p, [6., -24.], 12.) * 6.95
        + hill(p, [-24., 14.], 14.) * 3.73
        + hill(p, [-9., 24.], 11.) * 3.39
        + hill(p, [31., -13.], 18.) * 5.34;
    // A long saddle runs behind the seat, a shorter spur ends at the
    // eastern lake. The ground falls away rapidly on the leeward side.
    let spur = |cx: f32, cz: f32, length: f32, breadth: f32, lean: f32| {
        let v = z - cz - lean * (x - cx) + soft * 0.84;
        let width = if v > 0. { breadth * 0.77 } else { breadth };
        smooth(1. - ((x - cx) / length).hypot(v / width))
    };
    y += (spur(-10., -31., 27., 8.8, -0.24) * 7.39
        + spur(14., -30., 16., 9.5, 0.44) * 5.48
        + spur(32., 19., 20., 7.5, -0.22) * 3.68
        + spur(-35., 7., 13., 7.2, 0.46) * 4.77)
        * (1. + 0.26 * rough + 0.08 * ridge);
    // Open passes alternate with wooded foothills. Avoid a wall of
    // impassable terrain across the breadth of the map.
    for (peak, size, r) in [
        ([-66., -16.], 10., 22.),
        ([-55., -78.], 16., 28.),
        ([-108., -99.], 11., 18.),
        ([-28., -72.], 9., 18.),
        ([28., -58.], 12., 19.),
        ([53., -37.], 14., 20.),
        ([77., -96.], 17., 16.),
        ([137., -68.], 13., 25.),
        ([80., -43.], 9., 15.),
        ([-130., -1.], 10., 18.),
        ([-60., 38.], 10., 18.),
        ([24., 29.], 8., 19.),
        ([87., 54.], 7.5, 20.),
        ([77., 94.], 7., 22.),
        ([-48., 97.], 8., 20.),
        ([-99., 94.], 9., 21.),
        ([134., 34.], 8., 13.),
    ] {
        y += hill(p, peak, r) * size * (1. + rough * 0.61 + soft * 0.084);
    }
    y += edge * (11. + 5. * ridge + rough * 6.);
    // Sedimentary ledges soften into the low meadows. They change the
    // height shared by archers, ground geometry and building surveys.
    let scree = smooth((y - 3.76) / 3.);
    y += (rough * 1.17 - 0.187 * (y * 3.88 + soft * 0.63).sin()) * scree;
    // The shores are signed distances. Ports face the open water to the south.
    let lake =
        |cx: f32, cz: f32, wx: f32, wz: f32| ((x - cx).hypot((z - cz) * wx / wz) - wx) * wz / wx;
    let shore = lake(-102., 25., 19., 12.)
        .min(lake(-115., 29., 9., 8.))
        .min(lake(-80., 24., 10., 7.))
        .min(lake(114., 97., 25., 15.))
        .min(lake(95., 88., 11., 6.))
        .min(lake(-28., -1., 8.4, 5.6))
        .min(lake(14., -16., 5.9, 8.7))
        .min(lake(2., 21., 10., 4.7))
        .min(lake(-18., 58., 15., 7.))
        .min(lake(51., 24., 7., 16.))
        .min(lake(65., 15., 11., 5.5))
        .min(lake(-82., -66., 7., 5.4))
        .min(lake(71., -62., 10., 4.7))
        .min(lake(117., -8., 12., 6.1))
        .min(lake(-88., 63., 8., 5.7))
        + soft * 0.51
        + rough * 1.8;
    if shore < 4. {
        let bank = (shore * 0.44).clamp(-1.6, 1.3);
        y = bank + (y - bank) * smooth(shore / 4.);
    }
    let forest = ((x * 0.23 + z * 0.1).cos()
        + (z * 0.27 - x * 0.041).sin() * 0.81
        + (x * 0.5 - z * 0.33).sin() * 0.51
        + rough * 2.8
        + ridge * 0.45)
        > (0.57 + z * 0.003);
    let mut zone = if forest { WOODS } else { 0 };
    if z > 22. && ((x * 0.089 + z * 0.18).cos() - (x * 0.21 - z * 0.054).sin()) > 0.63 {
        zone = FIELD
    }
    if y > 4.9 && soft + rough * 1.8 > 0.71
        || (x * 0.33 + z * 0.55).cos() + (x * 0.4 - z * 0.27).sin() + 0.95 * rough > 1.91
    {
        zone = ROCK;
    }
    if (x * 0.23 + z * 0.35).sin() + (x * 0.44 - z * 0.161).cos() + 0.71 * rough > 1.984 {
        zone = ORE;
    }
    if distance(p, castle(0)) < 22. {
        zone = 0;
        for (c, r, k) in [
            ([-18., -7.], 4.7, WOODS),
            ([-21., -15.], 5., WOODS),
            ([-13., -23.], 4.8, WOODS),
            ([6., -17.], 3.2, WOODS),
            ([9., 2.], 3.6, WOODS),
            ([-17., 8.], 4.1, WOODS),
            ([-11., 6.], 4.8, FIELD),
            ([-3., 11.], 4., FIELD),
            ([-16., -15.], 2.65, ROCK),
            ([2., -17.], 3.1, ROCK),
            ([6., -9.], 2.2, ORE),
            ([-13., -25.], 2.2, ORE),
        ] {
            if distance(p, c) < r + rough * 3.2 {
                zone = k;
            }
        }
    }
    if y > 8.5 || edge > 0.85 {
        zone = CLIFF;
    }
    if y < 0.08 {
        zone = WATER;
    }
    for site in &PLACES {
        let d = distance(p, site.at);
        if d < site.radius() + 3.8 {
            let h = match site.kind {
                Ruin => 3.7,
                Port => 0.84,
                Quarry => 3.2,
                _ => 1.77,
            } + north * 1.55;
            let w = smooth((site.radius() + 3.5 - d) / 3.35);
            y = y * (1. - w) + h * w;
            if d <= site.radius() + 0.5 || distance(p, site.door()) < 1.6 {
                zone = 0;
            } else if site.kind == Quarry && d < 6. {
                zone = if x > site.at[0] { ROCK } else { ORE };
            }
        }
    }
    let distance = distance(p, castle(0));
    let seat = smooth((9.5 - distance) / 4.3);
    y = y * (1. - seat) + seat * 3.11;
    if distance < 5.55 {
        zone = 0
    }
    ((y * 100.).round() as i16, zone)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn village_strips_keep_the_old_roads_and_wagon_turns_open() {
        let g = ground(Landscape::March);
        for (i, p) in PLACES.iter().enumerate().filter(|(_, p)| p.kind == Hamlet) {
            let strips: Vec<_> = CROFTS.iter().filter(|f| f.place == i).collect();
            assert_eq!(strips.len(), 3);
            assert!(strips.iter().any(|f| matches!(f.crop, "oats" | "spelt")));
            for f in strips {
                assert!(
                    f.gap(p.door()) > 4.3 && f.gap(p.at) > p.radius() + 0.75,
                    "{f:?}"
                );
                assert_eq!(croft_at(f.at, 0.), Some(p.name));
                for j in g.area(f.at, 4.) {
                    if f.gap(g.point(j)) <= 0.2 {
                        assert!(!g.roads[j] && g.cm[j] > 35 && g.biome[j] == FIELD, "{f:?}");
                        assert!(
                            !CROFTS
                                .iter()
                                .any(|q| q.at != f.at && q.gap(g.point(j)) <= 0.4),
                            "{f:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn roads_and_sites_can_be_reached() {
        let g = ground(Landscape::March);
        let grid = Grid::new(g, &[], 0, Travel::March);
        assert!(g.w * g.h > 6 * W * H);
        for p in PLACES {
            assert!(grid.route(gate(0), p.door()).is_some(), "{}", p.name);
            assert!(!matches!(g.zone(p.door()), CLIFF | WATER), "{}", p.name);
        }
        assert_eq!(g.ways.len(), 15 + 3 + 2 + 4 + 1 + 1);
    }
}
