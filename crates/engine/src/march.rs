//! Die Hirschmark. A single landscape with roads that are passable by the
//! very same route solver the companies and wagons use during a game.
use crate::{
    navigation::{Grid, Travel},
    terrain::*,
    wilds::{self, Character},
};
use serde::Serialize;
use std::sync::Mutex;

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

/// Who lives in the march. Kinds, houses, names and tales are the same in
/// every game, so their indices may be used without knowing the land.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub kind: PlaceKind,
    pub name: &'static str,
    pub house: usize,
    pub tale: &'static str,
}

impl Entry {
    pub fn settle(&self, at: Point) -> Place {
        Place {
            kind: self.kind,
            name: self.name,
            at,
            house: self.house,
            tale: self.tale,
        }
    }
}

/// An entry of the roster on the ground of one particular land.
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

const fn entry(kind: PlaceKind, name: &'static str, house: usize, tale: &'static str) -> Entry {
    Entry {
        kind,
        name,
        house,
        tale,
    }
}

use PlaceKind::*;
pub const PLACES: [Entry; 28] = [
    entry(
        Hamlet,
        "Erlenheim",
        0,
        "Unter drei Erlen schworen die ersten Siedler, einander bei Feuer und Fehde beizustehen.",
    ),
    entry(
        Ruin,
        "Hohenrain",
        0,
        "Über den Weiden steht der leere Turm der alten Vögte. Sein Brunnen führt noch Wasser.",
    ),
    entry(
        Abbey,
        "Sankt Anselm",
        0,
        "Ein kleines Spital an der Pilgerstraße. Im Winter teilen die Brüder ihren letzten Laib.",
    ),
    entry(
        Camp,
        "Wolfsschlucht",
        0,
        "Die Wölfe führen schwarze Wimpel und kennen jeden Schleichweg nach Erlenheim.",
    ),
    entry(
        Shrine,
        "Kreuzbuche",
        3,
        "Der alte Buchenstamm trägt die Kerben der Reisenden, die den Nordpass überlebten.",
    ),
    entry(
        Quarry,
        "Silberhang",
        2,
        "Wo früher Silber gesucht wurde, bauen Steinmetze hellen Kalkstein für die Kirchen der Mark ab.",
    ),
    entry(
        Hamlet,
        "Rabenau",
        1,
        "Die Schafhirten treiben ihre Tiere im Herbst über den alten Karrenweg zum See.",
    ),
    entry(
        Ruin,
        "Falkenstein",
        1,
        "Ein Blitz fuhr einst in den hohen Saal. Von hier überblickt man beide Ufer.",
    ),
    entry(
        Camp,
        "Krähenholz",
        1,
        "Im schwarzen Tann warten Wegelagerer auf die Tuchhändler von Rabenau.",
    ),
    entry(
        Shrine,
        "Adlersattel",
        1,
        "Noch heute legen Kaufleute einen Kiesel an den Fuß der steinernen Säule.",
    ),
    entry(
        Port,
        "Blauwasser",
        1,
        "Die Fischer kennen die tiefen Stellen im See. Bei Windstille setzen sie die Pilger über.",
    ),
    entry(
        Hamlet,
        "Grünau",
        2,
        "In guten Jahren reicht das Korn der Grünauer bis weit über den See hinaus.",
    ),
    entry(
        Ruin,
        "Birkeneck",
        2,
        "Birken sprengen das Tor der einstigen Zollburg. Der Schlüssel ruht noch beim Fährmann.",
    ),
    entry(
        Port,
        "Abendsee",
        2,
        "Mit dem Abendwind kommen die Lastkähne vom Nordufer. Sie bringen Salz und grobes Tuch.",
    ),
    entry(
        Abbey,
        "Sankt Veit",
        2,
        "Eine Äbtissin ließ hier die ersten Obstgärten der Mark anlegen. Die alten Sorten tragen noch.",
    ),
    entry(
        Camp,
        "Dornhag",
        2,
        "Hinter dem Dornwall teilen die Strandräuber ihre Beute aus den Überfällen am See.",
    ),
    entry(
        Hamlet,
        "Nordhalde",
        3,
        "Selbst im Hochsommer liegt Schnee auf den Gipfeln über den Köhlerhütten.",
    ),
    entry(
        Quarry,
        "Schiefergrat",
        3,
        "Schwarze Platten für die Dächer der Burgen und schweres Erz aus dem Innern des Berges.",
    ),
    entry(
        Ruin,
        "Grimmenfels",
        3,
        "Die letzte Feuerwache des Passes ist seit einem Menschenalter erloschen.",
    ),
    entry(
        Camp,
        "Eisenklamm",
        3,
        "Vom Pass herab ziehen die eisernen Reiter und fordern Zoll, wo ihnen keiner zusteht.",
    ),
    entry(
        Abbey,
        "Sankt Jost",
        4,
        "Die Schreiber des Stifts halten die alten Marktbriefe der Oststraße unter Verschluss.",
    ),
    entry(
        Hamlet,
        "Auenfels",
        4,
        "Auf der alten Heerstraße tauschen die Töpfer ihre rot glasierten Krüge gegen Korn.",
    ),
    entry(
        Shrine,
        "Dreibuchen",
        4,
        "An der östlichen Grenze brennt jede Nacht eine Lampe für die, die noch unterwegs sind.",
    ),
    entry(
        Port,
        "Grafenhafen",
        4,
        "Am Ufer des großen Sees wird jedes Fass gewogen. Ein Anteil geht an die Waisen der Schiffer.",
    ),
    entry(
        Ruin,
        "Riedburg",
        4,
        "Aus den Gräben der verfallenen Wasserburg rufen die Frösche. Ihre Mauern hüten die Oststraße.",
    ),
    entry(
        Camp,
        "Fuchswald",
        4,
        "In der Dämmerung steigen die Füchse zu den Salzkarren am Südufer hinab.",
    ),
    entry(
        Shrine,
        "Pilgerstein",
        2,
        "Der Wegweiser ist älter als die Burgen. Wer ihn liest, findet selbst bei Nebel nach Sankt Veit.",
    ),
    entry(
        Quarry,
        "Roter Bruch",
        4,
        "Der rote Sandstein bricht in geraden Blöcken. Die Steinmetze schneiden daraus ihre schönsten Bögen.",
    ),
];

/// The first land, exactly as it was drawn before the maps could vary.
const SITES: [[i16; 2]; 28] = [
    [22, 2],
    [-39, -36],
    [-43, 15],
    [32, -32],
    [-5, -48],
    [5, 38],
    [-70, -55],
    [-97, -28],
    [-120, -74],
    [-90, -96],
    [-105, 9],
    [-61, 69],
    [-112, 74],
    [-93, 42],
    [-23, 87],
    [-129, 30],
    [17, -88],
    [59, -77],
    [98, -87],
    [107, -45],
    [62, -12],
    [92, 22],
    [128, 4],
    [113, 78],
    [50, 53],
    [34, 95],
    [6, 94],
    [132, -28],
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
    pub(crate) const fn new(
        place: usize,
        x: f32,
        z: f32,
        degrees: f32,
        crop: &'static str,
    ) -> Self {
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

pub(crate) const CROFTS: [Croft; 15] = [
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

/// Everything about one land that does not change during a game. The
/// places and strips lie on its ground, so a route search knows them too.
pub struct Atlas {
    pub ground: Ground,
    pub character: &'static Character,
}

impl Ground {
    pub fn croft_at(&self, at: Point, r: f32) -> Option<&'static str> {
        self.crofts
            .iter()
            .find(|f| distance(f.at, at) <= r + 3.6 && f.gap(at) <= r)
            .map(|f| PLACES[f.place].name)
    }
    /// Till the strips once all roads are settled.
    pub(crate) fn till(&mut self, crofts: Vec<Croft>) {
        for f in &crofts {
            for i in self.area(f.at, 3.8).collect::<Vec<_>>() {
                if f.gap(self.point(i)) < 0.21 {
                    self.biome[i] = FIELD;
                }
            }
        }
        self.crofts = crofts;
    }
}

/// Each land is drawn once and stays for the life of the process, because
/// grids and games borrow it. A session only ever visits a handful.
pub fn atlas(seed: u32) -> &'static Atlas {
    static LANDS: Mutex<Vec<(u32, &'static Atlas)>> = Mutex::new(vec![]);
    let find = |lands: &[(u32, &'static Atlas)]| lands.iter().find(|l| l.0 == seed).map(|l| l.1);
    if let Some(land) = find(&LANDS.lock().unwrap()) {
        return land;
    }
    // Draw without holding the lock. Whoever finishes first is kept.
    let mut made = (seed != 0)
        .then(|| wilds::explore(seed))
        .flatten()
        .unwrap_or_else(first);
    made.ground.prospect();
    let mut lands = LANDS.lock().unwrap();
    find(&lands).unwrap_or_else(|| {
        let land: &'static Atlas = Box::leak(Box::new(made));
        lands.push((seed, land));
        land
    })
}

/// An empty sheet with the measures all lands share.
pub(crate) fn sheet() -> Ground {
    let n = WIDE * HIGH;
    Ground {
        w: WIDE,
        h: HIGH,
        x0: -152,
        z0: -122,
        cm: vec![0; n],
        biome: vec![0; n],
        roads: vec![false; n],
        ways: vec![],
        veins: vec![],
        places: vec![],
        crofts: vec![],
        surveys: Default::default(),
    }
}

/// Let the company's own route search lay the roads. The number after the
/// last place stands for the castle gate. False if one of them is blocked.
/// The first land keeps the solver's sharp corners. Everywhere else the
/// carts have rounded them off, and a shared stretch is drawn only once.
pub(crate) fn pave(g: &mut Ground, roads: &[(usize, usize)], worn: bool) -> bool {
    let mut found = 0;
    // Reserve the foundations, including the final size of each keep.
    // Wagons stop by the door, never in the middle of a building.
    let mut reserved = vec![];
    for (p, r) in
        std::iter::once((castle(0), 5.)).chain(g.places.iter().map(|p| (p.at, p.radius())))
    {
        reserved.extend(g.area(p, r - 0.1));
    }
    for &i in &reserved {
        g.biome[i] = CLIFF;
    }
    // One survey serves all routes. A road built on the way is marked in it.
    let survey = g.clone();
    let mut grid = Grid::new(&survey, &[], 0, Travel::Supply);
    for &(a, b) in roads {
        let at = |i: usize| g.places.get(i).map_or_else(|| gate(0), |p| p.door());
        if let Some(path) = grid.route(at(a), at(b)) {
            found += 1;
            let ways = if worn { branches(g, &path) } else { vec![path] };
            for path in ways {
                for part in path.windows(2) {
                    let cells: Vec<_> = g.strip(part[0], part[1], 0.8).collect();
                    for i in cells {
                        g.roads[i] = true;
                        g.biome[i] = 0;
                        grid.tread(i);
                    }
                }
                g.ways.push(path);
            }
        }
    }
    for i in reserved {
        g.biome[i] = 0;
    }
    found == roads.len()
}

/// The stretches of a route that leave the roads built so far, softened as
/// far as rocks and water permit.
fn branches(g: &Ground, path: &[Point]) -> Vec<Vec<Point>> {
    let mut dots = vec![path[0]];
    for e in path.windows(2) {
        let n = (distance(e[0], e[1]) / 1.6).ceil().max(1.) as u32;
        dots.extend((1..=n).map(|k| lerp(e[0], e[1], k as f32 / n as f32)));
    }
    let known = |p: Point| g.index(p).is_some_and(|i| g.roads[i]);
    let mut runs: Vec<(usize, usize)> = vec![];
    for i in (0..dots.len()).filter(|&i| !known(dots[i])) {
        let (a, b) = (i.saturating_sub(1), (i + 1).min(dots.len() - 1));
        match runs.last_mut() {
            Some(last) if last.1 + 4 >= a => last.1 = b,
            _ => runs.push((a, b)),
        }
    }
    let free = |p: Point| g.area(p, 1.3).all(|i| !matches!(g.biome[i], WATER | CLIFF));
    runs.into_iter()
        .filter(|(a, b)| b - a > 2 || !known(dots[*b]))
        .map(|(a, b)| {
            let mut run = dots[a..=b].to_vec();
            for _ in 0..14 {
                let old = run.clone();
                for i in 1..run.len() - 1 {
                    let p = std::array::from_fn(|k| {
                        old[i - 1][k] * 0.25 + old[i][k] * 0.5 + old[i + 1][k] * 0.25
                    });
                    if free(p) || !free(old[i]) {
                        run[i] = p;
                    }
                }
            }
            // Every other dot is enough for a bend.
            let last = run.len() - 1;
            run.into_iter()
                .enumerate()
                .filter(|(i, _)| i % 2 == 0 || *i == last)
                .map(|(_, p)| p)
                .collect()
        })
        .collect()
}

fn first() -> Atlas {
    let mut g = sheet();
    g.places = PLACES
        .iter()
        .zip(SITES)
        .map(|(e, at)| e.settle(at.map(f32::from)))
        .collect();
    for i in 0..g.cm.len() {
        (g.cm[i], g.biome[i]) = land(g.point(i), &g.places);
    }
    // Keep old roads in use. There are also isolated shrines and outlaw
    // enclaves with no road, where a patrol must find its own way.
    let lines = [
        &[28, 0, 20, 21, 23, 24, 5, 2, 1, 6, 7, 10, 13, 11, 14, 26][..],
        &[2, 11, 12, 13],
        &[21, 22, 27],
        &[1, 4, 16, 17, 18],
        &[20, 17],
        &[20, 24],
    ];
    let roads: Vec<_> = lines
        .iter()
        .flat_map(|line| line.windows(2).map(|e| (e[0], e[1])))
        .collect();
    pave(&mut g, &roads, false);
    g.till(CROFTS.to_vec());
    Atlas {
        ground: g,
        character: &wilds::FIRST,
    }
}

fn land(p: Point, places: &[Place]) -> (i16, u8) {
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
    for site in places {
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
        let g = &atlas(0).ground;
        for (i, p) in g
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == Hamlet)
        {
            let strips: Vec<_> = g.crofts.iter().filter(|f| f.place == i).collect();
            assert_eq!(strips.len(), 3);
            assert!(strips.iter().any(|f| matches!(f.crop, "oats" | "spelt")));
            for f in strips {
                assert!(
                    f.gap(p.door()) > 4.3 && f.gap(p.at) > p.radius() + 0.75,
                    "{f:?}"
                );
                assert_eq!(g.croft_at(f.at, 0.), Some(p.name));
                for j in g.area(f.at, 4.) {
                    if f.gap(g.point(j)) <= 0.2 {
                        assert!(!g.roads[j] && g.cm[j] > 35 && g.biome[j] == FIELD, "{f:?}");
                        assert!(
                            !g.crofts
                                .iter()
                                .any(|q| q.at != f.at && q.gap(g.point(j)) <= 0.4),
                            "{f:?}"
                        );
                    }
                }
            }
        }
    }
    /// Old chronicles store paths across this very ground.
    #[test]
    fn the_first_land_stays_as_it_was_drawn() {
        let g = &atlas(0).ground;
        let mut print = 0xcbf2_9ce4_8422_2325_u64;
        let mut mix = |n: i64| print = (print ^ n as u64).wrapping_mul(0x100_0000_01b3);
        g.cm.iter().for_each(|&n| mix(n.into()));
        g.biome.iter().for_each(|&n| mix(n.into()));
        g.roads.iter().for_each(|&n| mix(n.into()));
        for p in g.ways.iter().flatten() {
            mix((p[0] * 100.) as i64);
            mix((p[1] * 100.) as i64);
        }
        assert_eq!(print, 0x7ba248270d9a1462);
    }
    #[test]
    fn roads_and_sites_can_be_reached() {
        let g = &atlas(0).ground;
        let grid = Grid::new(g, &[], 0, Travel::March);
        assert!(g.w * g.h > 6 * W * H);
        for p in &g.places {
            assert!(grid.route(gate(0), p.door()).is_some(), "{}", p.name);
            assert!(!matches!(g.zone(p.door()), CLIFF | WATER), "{}", p.name);
        }
        assert_eq!(g.ways.len(), 15 + 3 + 2 + 4 + 1 + 1);
    }
}
