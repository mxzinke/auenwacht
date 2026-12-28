//! The arms of the other lords, painted by code: eight figures, four ways to divide a field, six cloths. The same drawing hangs as
//! a flag on their keep, flies over a troop and is a shield on the sheets. Beside them the signs of a troop, in the same hand.
//!
//! Everything is an outline in a square from -50 to 50, y downwards. How far a point lies from it gives edge, dark rim and carved light.

/// Counted as in the rules: figure Hirsch to Turm, division Ganz to Schraeg, cloth rot to weiss.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Wappen {
    pub figur: u8,
    pub teilung: u8,
    pub tuch: [u8; 2],
}
pub const FIGUREN: usize = 8;
pub const TEILUNGEN: usize = 4;
/// Red, green, yellow, violet, black, white, as they are seen. Blue is ours.
pub const TUECHER: [[u8; 3]; 6] = [[178, 40, 28], [44, 116, 48], [232, 176, 48], [118, 58, 148], [44, 38, 38], [238, 229, 208]];
pub const BLAU: [u8; 3] = [38, 92, 150];
const GOLD: [u8; 3] = [240, 186, 66];
const SILBER: [u8; 3] = [244, 238, 222];
const SCHWARZ: [u8; 3] = [40, 28, 22];
const KONTUR: [u8; 3] = [44, 20, 8];
const STAHL: [u8; 3] = [186, 196, 206];
const HOLZ: [u8; 3] = [158, 98, 48];
const LEDER: [u8; 3] = [170, 104, 52];
const ROT: [u8; 3] = [206, 52, 34];

/// The colour of a coat, linear, as the cloth of a figure takes it.
pub fn rock(tuch: u8) -> [f32; 3] {
    // A white coat is unbleached wool and a black one has been in the sun, or both would lose their folds.
    [[0.36, 0.028, 0.017], [0.035, 0.15, 0.032], [0.58, 0.34, 0.035], [0.15, 0.032, 0.26], [0.03, 0.026, 0.028], [0.6, 0.53, 0.4]][tuch as usize % 6]
}

type P = [f32; 2];
enum Form {
    /// A closed outline. Several in one lie beside or over each other as one piece.
    Flaeche(&'static str),
    /// A line, so thick at its beginning and at its end.
    Strich(&'static str, f32, f32),
}
use Form::*;
#[derive(Clone, Copy)]
enum Farbe {
    /// Whatever the arms ask for.
    Haupt,
    /// The same in the shade, for whatever is cut into it.
    Tief,
    Dunkel,
    Fest([u8; 3]),
}
use Farbe::*;
/// A shape, its colour, and whether it stands on both sides.
struct Teil(Form, Farbe, bool);

/// Moves to, lines, curves of the third degree and the end of a line, all in whole coordinates. Nothing else is needed here.
fn linien(pfad: &str) -> Vec<Vec<P>> {
    let mut aus: Vec<Vec<P>> = vec![];
    let mut zahlen = pfad.split_whitespace().peekable();
    let mut art = 'M';
    while let Some(wort) = zahlen.peek() {
        if let Some(c) = wort.chars().next().filter(|c| c.is_alphabetic()) {
            art = c;
            zahlen.next();
            if art == 'Z' {
                continue;
            }
        }
        let mut punkt = || [0, 1].map(|_| zahlen.next().and_then(|z| z.parse().ok()).unwrap_or(0f32));
        match art {
            'M' => {
                aus.push(vec![punkt()]);
                art = 'L';
            }
            'C' => {
                let (b, c, d) = (punkt(), punkt(), punkt());
                let Some(v) = aus.last_mut() else { return aus };
                let a = v[v.len() - 1];
                const N: usize = 9;
                v.extend((1..=N).map(|i| {
                    let (t, s) = (i as f32 / N as f32, 1. - i as f32 / N as f32);
                    [0, 1].map(|k| s * s * s * a[k] + 3. * s * s * t * b[k] + 3. * s * t * t * c[k] + t * t * t * d[k])
                }));
            }
            _ => {
                let p = punkt();
                if let Some(v) = aus.last_mut() {
                    v.push(p);
                }
            }
        }
    }
    aus
}
/// A shape made ready for being asked how far away it is.
struct Umriss {
    linien: Vec<Vec<P>>,
    dick: Option<[f32; 2]>,
    spiegel: bool,
    um: [f32; 4],
    farbe: Farbe,
}
impl Umriss {
    fn neu(t: &Teil, mass: f32, hin: P) -> Self {
        let (pfad, dick) = match t.0 {
            Flaeche(p) => (p, None),
            Strich(p, a, b) => (p, Some([a * mass / 2., b * mass / 2.])),
        };
        let mut linien = linien(pfad);
        linien.iter_mut().flatten().for_each(|p| *p = [p[0] * mass, p[1] * mass]);
        let rand = dick.map_or(0., |d| d[0].max(d[1]));
        let grenze = |k: usize| linien.iter().flatten().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[k] + hin[k]), b.max(p[k] + hin[k])));
        let ((x0, x1), (y0, y1)) = (grenze(0), grenze(1));
        // Mirrored about its own middle, before it is moved.
        let um = [x0 - rand, x1 + rand, y0 - rand, y1 + rand];
        linien.iter_mut().flatten().for_each(|p| *p = [p[0] + hin[0], p[1] + hin[1]]);
        Self { linien, dick, spiegel: t.2, um: if t.2 { [um[0].min(2. * hin[0] - um[1]), um[1].max(2. * hin[0] - um[0]), um[2], um[3]] } else { um }, farbe: t.1 }
    }
    /// Below zero inside. Farther away than `bis` nobody measures.
    fn abstand(&self, p: P, bis: f32, mitte: f32) -> f32 {
        let vor = (self.um[0] - p[0]).max(p[0] - self.um[1]).max(self.um[2] - p[1]).max(p[1] - self.um[3]);
        if vor > bis {
            return vor;
        }
        let d = self.einseitig(p);
        if self.spiegel { d.min(self.einseitig([2. * mitte - p[0], p[1]])) } else { d }
    }
    fn einseitig(&self, p: P) -> f32 {
        let mut nah = f32::MAX;
        for l in &self.linien {
            let n = l.len();
            let (mut d, mut drin) = (f32::MAX, false);
            let strecken = if self.dick.is_some() { n - 1 } else { n };
            for i in 0..strecken {
                let (a, b) = (l[i], l[(i + 1) % n]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
                let t = ((u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-9)).clamp(0., 1.);
                let mut w = (v[0] - u[0] * t).hypot(v[1] - u[1] * t);
                if let Some([von, bis]) = self.dick {
                    w -= von + (bis - von) * (i as f32 + t) / strecken as f32;
                } else if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + u[0] * (p[1] - a[1]) / u[1] {
                    drin = !drin;
                }
                d = d.min(w);
            }
            nah = nah.min(if drin { -d } else { d });
        }
        nah
    }
}

/// Never two that look alike from afar: antlers, a beak, a fin, a crown of leaves, spokes, points, horns, a roof.
fn figur(nr: u8) -> Vec<Teil> {
    match nr % FIGUREN as u8 {
        // Hirsch, he looks at whoever comes.
        0 => vec![
            Teil(Strich("M -7 -2 C -10 -14 -28 -14 -34 -26 C -38 -34 -36 -42 -31 -48", 9., 4.), Haupt, true),
            Teil(Strich("M -20 -12 C -22 -22 -20 -32 -15 -40", 7., 3.5), Haupt, true),
            Teil(Strich("M -33 -23 C -41 -23 -46 -28 -48 -36", 7., 3.5), Haupt, true),
            Teil(Flaeche("M -12 4 C -24 -4 -36 -2 -42 6 C -34 15 -22 16 -11 12 Z"), Haupt, true),
            Teil(Flaeche("M 0 49 C -9 49 -12 42 -12 32 C -13 22 -19 14 -17 4 C -14 -6 14 -6 17 4 C 19 14 13 22 12 32 C 12 42 9 49 0 49 Z"), Haupt, false),
            Teil(Flaeche("M -14 9 C -23 4 -30 5 -35 7 C -29 11 -22 12 -14 11 Z"), Tief, true),
            Teil(Flaeche("M -13 12 C -8 9 -5 13 -5 18 C -9 19 -13 17 -13 12 Z"), Dunkel, true),
            Teil(Flaeche("M -7 38 C -4 34 4 34 7 38 C 6 45 -6 45 -7 38 Z"), Dunkel, false),
        ],
        // Rabe.
        1 => vec![
            Teil(Strich("M 0 24 L -4 45", 5., 5.), Haupt, false),
            Teil(Strich("M 13 24 L 13 45", 5., 5.), Haupt, false),
            Teil(Strich("M -16 47 L 2 47 M 3 47 L 22 47", 5., 3.5), Haupt, false),
            Teil(
                Flaeche(
                    "M -50 -17 C -43 -30 -35 -36 -27 -37 C -20 -47 -5 -46 2 -35 C 9 -25 22 -16 32 -5 C 41 6 47 22 50 40 L 40 34 L 36 44 L 25 29 C 12 33 -6 30 -15 18 C -22 8 -23 -4 -20 -15 C -30 -14 -40 -14 -50 -17 Z",
                ),
                Haupt,
                false,
            ),
            Teil(Strich("M -8 -12 C -14 4 -4 20 14 21 C 24 21 30 24 36 28", 4., 3.), Tief, false),
            Teil(Strich("M 2 -8 C 2 4 12 12 26 15", 3.5, 2.5), Tief, false),
            Teil(Strich("M -46 -20 C -38 -23 -31 -24 -23 -24", 2., 2.5), Dunkel, false),
            Teil(Flaeche("M -15 -35 C -11 -38 -6 -35 -8 -31 C -11 -28 -17 -30 -15 -35 Z"), Dunkel, false),
        ],
        // Fisch, on his way upstream.
        2 => vec![
            Teil(Flaeche("M -18 -16 C -10 -34 10 -36 22 -30 C 18 -24 18 -18 20 -10 Z"), Haupt, false),
            Teil(Flaeche("M -12 14 C -8 28 2 34 12 34 C 10 26 12 20 14 12 Z"), Haupt, false),
            Teil(
                Flaeche(
                    "M -50 2 C -44 -14 -26 -22 -6 -20 C 10 -18 22 -10 30 -3 C 36 -12 42 -22 50 -27 C 47 -14 45 -6 45 2 C 45 10 47 18 50 30 C 42 24 36 16 30 8 C 18 18 4 22 -10 22 C -28 22 -44 14 -50 2 Z",
                ),
                Haupt,
                false,
            ),
            Teil(Strich("M -22 -17 C -14 -8 -14 10 -22 18", 4., 4.), Tief, false),
            Teil(Strich("M -5 -13 C 1 -6 1 6 -5 14 M 9 -9 C 14 -3 14 5 9 11", 3.5, 3.5), Tief, false),
            Teil(Strich("M -48 6 C -42 8 -38 8 -34 6", 2.5, 2.), Dunkel, false),
            Teil(Flaeche("M -36 -7 C -31 -10 -26 -6 -28 -1 C -32 2 -38 -1 -36 -7 Z"), Dunkel, false),
        ],
        // Eiche.
        3 => vec![
            Teil(Flaeche("M -7 0 L 7 0 C 6 20 8 34 20 46 L 8 43 L 2 49 L -4 43 L -20 47 C -8 34 -6 20 -7 0 Z"), Haupt, false),
            Teil(Strich("M 0 22 C 8 18 14 14 18 8", 6., 5.), Haupt, true),
            Teil(
                Flaeche(
                    "M -14 -48 C 0 -52 12 -48 16 -40 C 30 -44 40 -34 36 -24 C 50 -20 50 0 36 4 C 34 16 16 18 10 10 C 4 16 -6 16 -11 10 C -18 18 -34 16 -36 4 C -50 0 -50 -20 -36 -24 C -40 -36 -28 -44 -14 -48 Z",
                ),
                Haupt,
                false,
            ),
            Teil(
                Strich(
                    "M -28 -20 C -24 -26 -17 -26 -14 -21 M 10 -30 C 14 -36 21 -36 24 -31 M -6 -6 C -2 -12 5 -12 8 -7 M 20 -8 C 24 -13 30 -13 33 -8 M -32 -2 C -28 -7 -22 -7 -19 -2 M -10 -36 C -7 -40 -2 -40 1 -36",
                    3.5,
                    3.5,
                ),
                Tief,
                false,
            ),
        ],
        // Rad.
        4 => vec![
            Teil(Strich(RADKRANZ, 11., 11.), Haupt, false),
            Teil(Strich("M 0 -36 L 0 36 M -31 -18 L 31 18 M -31 18 L 31 -18", 7., 7.), Haupt, false),
            Teil(Flaeche("M 0 -13 C 17 -13 17 13 0 13 C -17 13 -17 -13 0 -13 Z"), Haupt, false),
            Teil(Flaeche("M 0 -5 C 6 -5 6 5 0 5 C -6 5 -6 -5 0 -5 Z"), Dunkel, false),
        ],
        // Stern, cut like a stone.
        5 => vec![
            Teil(Flaeche("M 0 -50 L 11 -19 L 43 -25 L 22 0 L 43 25 L 11 19 L 0 50 L -11 19 L -43 25 L -22 0 L -43 -25 L -11 -19 Z"), Haupt, false),
            Teil(
                Flaeche("M 0 -46 L 0 0 L 9 -17 Z M 39 -23 L 0 0 L 20 0 Z M 39 23 L 0 0 L 9 17 Z M 0 46 L 0 0 L -9 17 Z M -39 23 L 0 0 L -20 0 Z M -39 -23 L 0 0 L -9 -17 Z"),
                Tief,
                false,
            ),
        ],
        // Widder.
        6 => vec![
            Teil(Strich("M -8 -24 C -30 -44 -52 -20 -44 4 C -38 22 -18 20 -19 5 C -20 -4 -29 -5 -31 2", 17., 6.), Haupt, true),
            Teil(Flaeche("M 0 46 C -8 46 -13 40 -13 30 C -14 18 -19 6 -18 -8 C -16 -28 16 -28 18 -8 C 19 6 14 18 13 30 C 13 40 8 46 0 46 Z"), Haupt, false),
            Teil(Strich("M -22 -36 L -18 -23 M -37 -31 L -28 -20 M -48 -14 L -35 -9 M -47 6 L -36 3 M -34 18 L -30 8", 3., 3.), Tief, true),
            Teil(Flaeche("M -14 0 C -9 -4 -5 0 -5 6 C -9 7 -14 5 -14 0 Z"), Dunkel, true),
            Teil(Strich("M -8 33 C -4 37 -2 38 0 38", 3.5, 3.), Dunkel, true),
            Teil(Strich("M -9 -18 C -5 -14 -3 -14 0 -17", 3.5, 3.5), Tief, true),
        ],
        // Turm, slim and with a roof: the broad one with merlons is ours.
        _ => vec![
            Teil(Flaeche("M -46 48 C -32 34 -20 32 0 32 C 20 32 32 34 46 48 Z"), Haupt, false),
            Teil(Flaeche("M -14 36 L -14 -6 L -20 -10 L -20 -20 L 20 -20 L 20 -10 L 14 -6 L 14 36 Z"), Haupt, false),
            Teil(Flaeche("M 0 -50 L 25 -20 L -25 -20 Z"), Haupt, false),
            Teil(Strich("M -23 -20 L 23 -20", 4., 4.), Tief, false),
            Teil(Flaeche("M -6 34 L -6 20 C -6 12 6 12 6 20 L 6 34 Z"), Dunkel, false),
            Teil(Flaeche("M -3 4 L -3 -5 C -3 -9 3 -9 3 -5 L 3 4 Z"), Dunkel, false),
            Teil(Strich("M -13 9 L -5 9 M 4 -14 L 12 -14 M 6 12 L 13 12", 2.5, 2.5), Tief, false),
        ],
    }
}
const RADKRANZ: &str = "M 0 -42 C 23 -42 42 -23 42 0 C 42 23 23 42 0 42 C -23 42 -42 23 -42 0 C -42 -23 -23 -42 0 -42 Z";

/// What a troop is and what it is doing. The first four in the order of the rules, then its states.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Rottenzeichen {
    Wache,
    Spiess,
    Bogen,
    Landsturm,
    Bereit,
    Sammelt,
    Marschiert,
    Stellung,
    Haelt,
    Kaempft,
    Flieht,
    Fertig,
    /// When something shall happen.
    Morgen,
    Mittag,
    Abend,
    Nacht,
    Alle,
    Linie,
    Reihe,
    Block,
    Locker,
    Rueckzug,
    Ziel,
    Patrouille,
}
impl Rottenzeichen {
    pub const ALLE: [(&'static str, Self); 24] = [
        ("wache", Self::Wache),
        ("spiess", Self::Spiess),
        ("bogen", Self::Bogen),
        ("landsturm", Self::Landsturm),
        ("bereit", Self::Bereit),
        ("sammelt", Self::Sammelt),
        ("marschiert", Self::Marschiert),
        ("stellung", Self::Stellung),
        ("haelt", Self::Haelt),
        ("kaempft", Self::Kaempft),
        ("flieht", Self::Flieht),
        ("fertig", Self::Fertig),
        ("morgen", Self::Morgen),
        ("mittag", Self::Mittag),
        ("abend", Self::Abend),
        ("nacht", Self::Nacht),
        ("alle", Self::Alle),
        ("linie", Self::Linie),
        ("reihe", Self::Reihe),
        ("block", Self::Block),
        ("locker", Self::Locker),
        ("rueckzug", Self::Rueckzug),
        ("ziel", Self::Ziel),
        ("patrouille", Self::Patrouille),
    ];
    /// A state is a round badge in the colour of its mood, a kind of troop is the thing itself.
    fn scheibe(self) -> Option<[u8; 3]> {
        Some(match self {
            Self::Wache | Self::Spiess | Self::Bogen | Self::Landsturm => return None,
            Self::Bereit | Self::Fertig => [70, 128, 52],
            Self::Sammelt | Self::Marschiert => [206, 128, 42],
            Self::Stellung | Self::Haelt | Self::Reihe | Self::Block | Self::Locker => BLAU,
            Self::Alle | Self::Ziel | Self::Linie | Self::Patrouille => [58, 112, 82],
            Self::Rueckzug => [142, 64, 28],
            Self::Kaempft => [172, 40, 26],
            Self::Flieht => [92, 74, 68],
            Self::Morgen => [112, 124, 156],
            Self::Mittag => [58, 126, 184],
            Self::Abend => [156, 62, 40],
            Self::Nacht => [30, 34, 74],
        })
    }
    fn teile(self) -> Vec<Teil> {
        match self {
            // Who stands on the wall at night has a lantern.
            Self::Wache => vec![
                Teil(Strich("M 0 -36 C -9 -36 -9 -49 0 -49 C 9 -49 9 -36 0 -36", 5., 5.), Fest(GOLD), false),
                Teil(Flaeche("M -8 -36 L 8 -36 L 27 -20 L 27 -14 L -27 -14 L -27 -20 Z"), Fest(STAHL), false),
                Teil(Flaeche("M -21 -14 L 21 -14 L 24 34 L -24 34 Z"), Fest([255, 196, 84]), false),
                Teil(Flaeche("M 0 -8 C 12 6 11 26 0 28 C -11 26 -12 6 0 -8 Z"), Fest([255, 240, 176]), false),
                Teil(Strich("M -22 -14 L -25 36", 6., 6.), Fest(STAHL), true),
                Teil(Flaeche("M -31 32 L 31 32 L 31 46 L -31 46 Z"), Fest(STAHL), false),
            ],
            Self::Spiess => vec![
                Teil(Strich("M 44 46 L -18 -20", 8., 8.), Fest(HOLZ), false),
                Teil(Flaeche("M -48 -50 C -28 -44 -14 -32 -8 -16 C -12 -10 -16 -8 -22 -8 C -36 -16 -46 -30 -48 -50 Z"), Fest(STAHL), false),
                Teil(Strich("M -44 -46 L -17 -17", 2.5, 3.), Tief, false),
                Teil(Strich("M -14 -4 L -4 -14", 9., 9.), Fest(GOLD), false),
                Teil(Flaeche("M -12 0 C -20 8 -22 18 -18 28 C -12 22 -6 20 -2 12 L 2 4 Z M 0 -10 C 8 -18 20 -20 28 -14 C 22 -10 18 -4 10 -2 L 2 0 Z"), Fest(ROT), false),
            ],
            Self::Bogen => vec![
                Teil(Strich("M -36 -44 L -36 44", 3., 3.), Fest(SILBER), false),
                Teil(Strich("M -38 -48 C -22 -42 14 -34 14 0 C 14 34 -22 42 -38 48", 9., 9.), Fest(HOLZ), false),
                Teil(Strich("M 13 -9 L 13 9", 13., 13.), Fest(LEDER), false),
                Teil(Strich("M -40 0 L 34 0", 6., 6.), Fest([214, 168, 96]), false),
                Teil(Flaeche("M 50 0 L 28 -11 L 33 0 L 28 11 Z"), Fest(STAHL), false),
                Teil(Flaeche("M -50 -11 L -34 -11 L -22 0 L -34 11 L -50 11 L -40 0 Z"), Fest(ROT), false),
            ],
            // A fork from the barn.
            Self::Landsturm => vec![
                Teil(Strich("M 42 48 L 0 -2", 8., 8.), Fest(HOLZ), false),
                Teil(Strich("M 0 -2 L -36 -46", 7., 4.), Fest(STAHL), false),
                Teil(Strich("M -46 -16 C -38 6 -20 18 -2 0 C 16 -18 8 -36 -12 -46", 4., 4.), Fest(STAHL), false),
                Teil(Strich("M -46 -16 C -44 -10 -41 -4 -37 1 M -12 -46 C -4 -42 2 -38 6 -32", 5., 5.), Fest(STAHL), false),
                Teil(Strich("M 2 6 L 10 -1", 9., 9.), Fest(LEDER), false),
            ],
            // Badges: gold on their colour.
            Self::Bereit => vec![Teil(Strich("M -20 38 L -20 -38", 7., 7.), Haupt, false), Teil(Flaeche("M -17 -38 L 34 -22 L -17 -2 Z"), Haupt, false)],
            Self::Sammelt => vec![
                Teil(Flaeche("M -7 -7 L 7 -7 L 7 7 L -7 7 Z"), Haupt, false),
                Teil(Flaeche("M -12 0 L -26 -14 L -26 -5 L -41 -5 L -41 5 L -26 5 L -26 14 Z"), Haupt, true),
                Teil(Flaeche("M 0 -12 L -14 -26 L -5 -26 L -5 -41 L 5 -41 L 5 -26 L 14 -26 Z M 0 12 L -14 26 L -5 26 L -5 41 L 5 41 L 5 26 L 14 26 Z"), Haupt, false),
            ],
            Self::Alle => vec![
                Teil(Strich("M -29 30 L -29 -16 M 0 30 L 0 -35 M 26 30 L 26 -6", 6., 6.), Haupt, false),
                Teil(Flaeche("M -26 -18 L -8 -9 L -26 0 Z M 2 -36 L 27 -26 L 2 -15 Z M 28 -7 L 44 2 L 28 11 Z"), Haupt, false),
            ],
            Self::Patrouille => vec![
                Teil(Strich("M -31 -2 C -31 -33 -1 -39 20 -23 M 31 2 C 31 33 1 39 -20 23", 9., 9.), Haupt, false),
                Teil(Flaeche("M 21 -40 L 34 -11 L 2 -16 Z M -21 40 L -34 11 L -2 16 Z"), Haupt, false),
            ],
            Self::Linie => vec![
                Teil(Strich("M -37 18 L 37 18 M -37 7 L -37 29 M 37 7 L 37 29 M 0 14 L 0 -24", 8., 8.), Haupt, false),
                Teil(Flaeche("M -18 -14 L 0 -38 L 18 -14 Z"), Haupt, false),
            ],
            Self::Ziel => vec![Teil(Strich("M -29 30 L 17 -16", 12., 12.), Haupt, false), Teil(Flaeche("M -7 -28 L 31 -32 L 26 7 Z"), Haupt, false)],
            Self::Rueckzug => {
                vec![Teil(Strich("M -23 -12 L 14 -12 C 40 -12 40 25 14 25 L -8 25", 10., 10.), Haupt, false), Teil(Flaeche("M -13 -33 L -41 -12 L -13 9 Z"), Haupt, false)]
            }
            Self::Reihe => vec![Teil(
                Flaeche("M -38 -18 L -26 -18 L -26 -6 L -38 -6 Z M -38 6 L -26 6 L -26 18 L -38 18 Z M -17 -18 L -5 -18 L -5 -6 L -17 -6 Z M -17 6 L -5 6 L -5 18 L -17 18 Z"),
                Haupt,
                true,
            )],
            Self::Block => vec![
                Teil(Flaeche("M -29 -29 L -17 -29 L -17 -17 L -29 -17 Z M -29 -6 L -17 -6 L -17 6 L -29 6 Z M -29 17 L -17 17 L -17 29 L -29 29 Z"), Haupt, true),
                Teil(Flaeche("M -6 -29 L 6 -29 L 6 -17 L -6 -17 Z M -6 -6 L 6 -6 L 6 6 L -6 6 Z M -6 17 L 6 17 L 6 29 L -6 29 Z"), Haupt, false),
            ],
            Self::Locker => vec![
                Teil(Flaeche("M -38 -16 L -26 -16 L -26 -4 L -38 -4 Z M -24 17 L -12 17 L -12 29 L -24 29 Z"), Haupt, true),
                Teil(Flaeche("M -6 -34 L 6 -34 L 6 -22 L -6 -22 Z"), Haupt, false),
            ],
            // Two soles.
            Self::Marschiert => vec![
                Teil(Flaeche("M -20 2 C -32 -4 -32 -34 -18 -36 C -4 -36 -4 -10 -9 2 Z M -20 8 L -9 8 C -7 20 -22 22 -20 8 Z"), Haupt, false),
                Teil(Flaeche("M 9 18 C 2 6 4 -20 18 -20 C 32 -18 32 12 20 18 Z M 9 24 L 20 24 C 22 38 7 38 9 24 Z"), Haupt, false),
            ],
            // Spears side by side behind a line.
            Self::Stellung => vec![
                Teil(Strich("M 0 32 L 0 -20", 6., 6.), Haupt, false),
                Teil(Strich("M -22 32 L -22 -12", 6., 6.), Haupt, true),
                Teil(Flaeche("M 0 -42 L 8 -24 L 0 -16 L -8 -24 Z"), Haupt, false),
                Teil(Flaeche("M -22 -34 L -14 -16 L -22 -8 L -30 -16 Z"), Haupt, true),
                Teil(Strich("M -36 22 L 36 22", 8., 8.), Haupt, false),
            ],
            Self::Haelt => vec![
                Teil(Flaeche("M -29 -32 C -14 -29 -4 -32 0 -37 C 4 -32 14 -29 29 -32 C 31 0 26 24 0 40 C -26 24 -31 0 -29 -32 Z"), Haupt, false),
                Teil(Strich("M 0 -30 L 0 32 M -25 -6 L 25 -6", 5., 5.), Tief, false),
            ],
            Self::Kaempft => vec![
                Teil(Flaeche("M 38 -40 L 34 -22 L -14 26 L -22 18 L 26 -30 Z"), Haupt, true),
                Teil(Strich("M -31 12 L -9 34", 7., 7.), Haupt, true),
                Teil(Strich("M -20 23 L -36 39", 8., 8.), Haupt, true),
            ],
            // Courage breaks first.
            Self::Flieht => vec![
                Teil(Flaeche("M -8 -24 C -24 -42 -46 -22 -36 0 C -30 14 -14 26 -4 38 L 4 18 L -10 4 L 2 -8 Z"), Haupt, false),
                Teil(Flaeche("M 2 -26 C 20 -42 46 -22 36 0 C 30 13 16 24 8 34 L 14 14 L 0 2 L 12 -10 Z"), Haupt, false),
            ],
            Self::Fertig => vec![Teil(Strich("M -30 2 L -9 25 L 32 -26", 13., 13.), Haupt, false)],
            // The sun comes up over the hill with its rays, stands high, goes down without them.
            Self::Morgen => vec![
                Teil(Flaeche("M -19 10 C -19 -15 19 -15 19 10 Z"), Haupt, false),
                Teil(Strich("M 0 -18 L 0 -36 M -18 -11 L -29 -24 M 18 -11 L 29 -24", 6., 6.), Haupt, false),
                Teil(Strich("M -36 14 L 36 14", 6., 6.), Haupt, false),
                Teil(Flaeche("M 0 21 L 12 36 L -12 36 Z"), Haupt, false),
            ],
            Self::Mittag => vec![
                Teil(Flaeche("M 0 -17 C 22 -17 22 17 0 17 C -22 17 -22 -17 0 -17 Z"), Haupt, false),
                Teil(Strich("M 0 -24 L 0 -39 M 0 24 L 0 39 M -24 0 L -39 0 M 24 0 L 39 0", 7., 7.), Haupt, false),
                Teil(Strich("M -17 -17 L -28 -28 M 17 -17 L 28 -28 M -17 17 L -28 28 M 17 17 L 28 28", 7., 7.), Haupt, false),
            ],
            Self::Abend => vec![
                Teil(Flaeche("M -24 10 C -24 -22 24 -22 24 10 Z"), Haupt, false),
                Teil(Strich("M -36 14 L 36 14", 6., 6.), Haupt, false),
                Teil(Flaeche("M -12 21 L 12 21 L 0 36 Z"), Haupt, false),
            ],
            Self::Nacht => vec![
                Teil(Flaeche("M 4 -34 C -38 -32 -38 32 4 34 C 12 34 20 30 26 24 C -6 24 -12 -14 12 -33 C 9 -34 6 -34 4 -34 Z"), Haupt, false),
                Teil(Flaeche("M 22 -18 L 27 -7 L 22 4 L 17 -7 Z"), Haupt, false),
            ],
        }
    }
}

/// How bright it is seen, 0 to 1.
fn helle(c: [u8; 3]) -> f32 {
    let l = c.map(|x| (x as f32 / 255.).powf(2.2));
    0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
}
fn kontrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (a, b) = (helle(a) + 0.05, helle(b) + 0.05);
    a.max(b) / a.min(b)
}
impl Wappen {
    fn felder(&self) -> [[u8; 3]; 2] {
        self.tuch.map(|t| TUECHER[t as usize % 6])
    }
    /// The colour of the figure over each of the two fields: gold if it can be seen on both, else whatever can, else each half in the colour of the other.
    fn tinktur(&self) -> [[u8; 3]; 2] {
        let [a, b] = self.felder();
        let b = if self.teilung == 0 { a } else { b };
        let gut = |c: [u8; 3]| kontrast(c, a).min(kontrast(c, b));
        for c in [GOLD, SILBER, SCHWARZ] {
            if gut(c) > 2.9 {
                return [c; 2];
            }
        }
        [b, a]
    }
    /// How far a point lies in the second field, below zero in the first. The middle is where the figure stands.
    fn drueben(&self, [x, y]: P) -> f32 {
        match self.teilung % 4 {
            0 => f32::MIN,
            1 => x,
            2 => y,
            _ => (y - x) * 0.7071,
        }
    }
}

/// Paint in one picture: `n` points wide, red green blue and how much of it is there.
struct Tafel {
    breit: usize,
    punkte: Vec<[f32; 4]>,
}
impl Tafel {
    fn neu(breit: usize, hoch: usize) -> Self {
        Self { breit, punkte: vec![[0.; 4]; breit * hoch] }
    }
    fn auf(&mut self, i: usize, c: [f32; 3], a: f32) {
        let a = a.clamp(0., 1.);
        let q = &mut self.punkte[i];
        let neu = a + q[3] * (1. - a);
        if neu > 0. {
            for k in 0..3 {
                q[k] = (c[k] * a + q[k] * q[3] * (1. - a)) / neu;
            }
        }
        q[3] = neu;
    }
    fn fertig(self) -> Vec<u8> {
        let b = self.breit;
        let mut aus = Vec::with_capacity(self.punkte.len() * 4);
        for (i, p) in self.punkte.iter().enumerate() {
            // A little grain, so that it does not look freshly printed beside the painted ones.
            let koernig = 1. + 0.05 * (los(i % b, i / b) - 0.5);
            aus.extend([0, 1, 2].map(|k| (p[k] * koernig).clamp(0., 255.) as u8));
            aus.push((p[3] * 255.) as u8);
        }
        aus
    }
}
fn los(x: usize, y: usize) -> f32 {
    let h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    ((h ^ h >> 15).wrapping_mul(0x2c1b_3c6d) >> 16) as f32 / 65535.
}
fn mal(c: [u8; 3], h: f32) -> [f32; 3] {
    c.map(|x| (x as f32 * h).min(255.))
}
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// How the carving is lit: from the upper left. `d` is measured at the point and a little to the right and below.
fn licht(d: [f32; 3], tief: f32, h: f32) -> f32 {
    if d[0] < -tief || d[0] > 0. {
        return 0.;
    }
    let n = [(d[1] - d[0]) / h, (d[2] - d[0]) / h];
    -(n[0] * 0.55 + n[1] * 0.83) * (1. + d[0] / tief)
}
/// Draws the parts one over the other, with one dark rim around all of them.
struct Zeichner {
    teile: Vec<Umriss>,
    mitte: f32,
    /// Width of the dark rim, and how deep the carving goes. Cloth is flat.
    rand: f32,
    tief: f32,
}
impl Zeichner {
    fn neu(teile: &[Teil], mass: f32, hin: P, rand: f32, tief: f32) -> Self {
        Self { teile: teile.iter().map(|t| Umriss::neu(t, mass, hin)).collect(), mitte: hin[0], rand, tief }
    }
    fn punkt(&self, t: &mut Tafel, i: usize, p: P, px: f32, haupt: &dyn Fn(P) -> [u8; 3]) {
        let weit = self.rand + px;
        let alle: Vec<f32> = self.teile.iter().map(|u| u.abstand(p, weit, self.mitte)).collect();
        let aussen = alle.iter().copied().fold(f32::MAX, f32::min);
        if aussen > weit {
            return;
        }
        t.auf(i, mal(KONTUR, 1.), 0.5 - (aussen - self.rand) / px);
        for (u, &d) in self.teile.iter().zip(&alle) {
            let da = 0.5 - d / px;
            if da <= 0. {
                continue;
            }
            let c = match u.farbe {
                Haupt => haupt(p),
                Tief => haupt(p).map(|x| (x as f32 * 0.58) as u8),
                Dunkel => SCHWARZ,
                Fest(c) => c,
            };
            let mut c = mal(c, 1.);
            if self.tief > 0. && matches!(u.farbe, Haupt | Fest(_)) {
                let h = px.max(0.4);
                let l = licht([d, u.abstand([p[0] + h, p[1]], weit, self.mitte), u.abstand([p[0], p[1] + h], weit, self.mitte)], self.tief, h);
                // Lighter above than below, as if it stood in a window.
                let hoch = 1.06 - 0.0032 * (p[1] + 50.) + 0.03 * ((p[0] + 0.3 * p[1]) * 0.9 + 3. * (p[1] * 0.07).sin()).sin();
                c = if l > 0. { mix(c.map(|x| x * hoch), [255., 250., 228.], l * 0.62) } else { c.map(|x| x * hoch * (1. + 0.62 * l)) };
            }
            t.auf(i, c, da);
        }
    }
}

/// The shield on a sheet, `n` points in a square. Small ones are simpler: less rim and a larger figure.
pub fn schild(w: &Wappen, n: usize) -> Vec<u8> {
    const SCHILD: &str = "M -39 -44 C -17 -40 0 -46 0 -49 C 0 -46 17 -40 39 -44 C 42 -5 38 26 0 49 C -38 26 -42 -5 -39 -44 Z";
    let klein = n <= 48;
    let form = Umriss::neu(&Teil(Flaeche(SCHILD), Haupt, false), 0.97, [0., 0.]);
    let (px, tinktur, felder) = (100. / n as f32, w.tinktur(), w.felder());
    let (gold, linie) = if klein { (2.4, 1.4) } else { (4.2, 1.4) };
    let hin = [0., -5.];
    let bild = Zeichner::neu(&figur(w.figur), if klein { 0.6 } else { 0.56 }, hin, if klein { 3. } else { 2.2 }, if klein { 0. } else { 3.6 });
    let mut t = Tafel::neu(n, n);
    for i in 0..n * n {
        let p = [((i % n) as f32 + 0.5) * px - 50., ((i / n) as f32 + 0.5) * px - 50.];
        let d = form.abstand(p, 4., 0.);
        if d > 1.5 {
            continue;
        }
        t.auf(i, mal(KONTUR, 1.), 0.5 - (d - 0.4) / px);
        let innen = -d - 1.6;
        let h = px.max(0.4);
        let l = licht([d + 1.6, form.abstand([p[0] + h, p[1]], 4., 0.) + 1.6, form.abstand([p[0], p[1] + h], 4., 0.) + 1.6], gold, h);
        t.auf(i, if l > 0. { mix(mal(GOLD, 0.9), [255., 246., 206.], l) } else { mal(GOLD, 0.9 * (1. + 0.75 * l)) }, 0.5 + innen / px);
        t.auf(i, mal(KONTUR, 1.), 0.5 + (innen - gold) / px);
        let tief = innen - gold - linie;
        // The light falls on it from the upper left, and it is a little hollow.
        let glanz = 1.17 - 0.0062 * ((p[0] + 16.).hypot(p[1] + 28.)) - 0.16 * (1. - tief / 7.).clamp(0., 1.);
        let q = [p[0] - hin[0], p[1] - hin[1]];
        let drueben = if w.teilung == 0 { 7. - tief } else { w.drueben(q) };
        t.auf(i, mal(felder[0], glanz), 0.5 + tief / px);
        t.auf(i, mal(felder[1], glanz), (0.5 + drueben / px).min(0.5 + tief / px));
        t.auf(i, mal(KONTUR, 1.), (0.5 + (0.45 - drueben.abs()) / px).min(0.5 + tief / px) * 0.7);
        bild.punkt(&mut t, i, p, px, &|p| tinktur[(w.drueben([p[0] - hin[0], p[1] - hin[1]]) > 0.) as usize]);
    }
    t.fertig()
}
/// What is on a cloth: the arms of a lord, or on our blue the sign of a troop.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tuchbild {
    Herr(Wappen),
    Wir(Rottenzeichen),
}
/// Painted on a cloth of `lang` by `hoch`, both in heights of the figure, in a picture of `n` points a side. The figure stands `vorn` from
/// the left and in the middle of the height, or `oben` from above. Flat: folds and weave come from the wind and the shader.
pub struct Bahn {
    pub lang: f32,
    pub hoch: f32,
    pub mitte: [f32; 2],
}
/// A flag at the mast, and a long cloth on a wall as far down as two widths.
pub const FAHNE: Bahn = Bahn { lang: 2.35, hoch: 1.21, mitte: [0.98, 0.605] };
pub const BEHANG: Bahn = Bahn { lang: 1.28, hoch: 2.56, mitte: [0.64, 1.0] };
pub fn tuch(b: &Tuchbild, bahn: &Bahn, n: usize) -> Vec<u8> {
    let (w, teile, felder, tinktur) = match b {
        Tuchbild::Herr(w) => (*w, figur(w.figur), w.felder(), w.tinktur()),
        Tuchbild::Wir(z) => (Wappen::default(), z.teile(), [BLAU, GOLD], [GOLD; 2]),
    };
    // Points are not square on it, so the finer way decides about the edges.
    let s = [bahn.lang * 100. / n as f32, bahn.hoch * 100. / n as f32];
    let px = s[0].max(s[1]) * 0.8;
    let bild = Zeichner::neu(&teile, 0.95, [0., 0.], 3., 0.);
    let mut t = Tafel::neu(n, n);
    for i in 0..n * n {
        let r = [((i % n) as f32 + 0.5) * s[0], ((i / n) as f32 + 0.5) * s[1]];
        let p = [r[0] - bahn.mitte[0] * 100., r[1] - bahn.mitte[1] * 100.];
        let saum = r[0].min(r[1]).min(bahn.lang * 100. - r[0]);
        // The long cloth goes on below its picture.
        let saum = if bahn.hoch > 2. { r[0].min(bahn.lang * 100. - r[0]) } else { saum.min(bahn.hoch * 100. - r[1]) };
        let drueben = if w.teilung == 0 { -1000. } else { w.drueben(p) };
        t.auf(i, mal(felder[0], 1.), 1.);
        t.auf(i, mal(felder[1], 1.), 0.5 + drueben / px);
        // An embroidered edge: the second colour where the field is whole, else gold or, beside yellow and white, black.
        let naht = if w.teilung == 0 { felder[1] } else { tinktur[(drueben > 0.) as usize] };
        t.auf(i, mal(naht, 1.), 0.5 + (3.6 - (saum - 6.).abs()) / px);
        bild.punkt(&mut t, i, p, px, &|p| tinktur[(w.drueben(p) > 0.) as usize]);
    }
    t.fertig()
}
/// The sign on a sheet. Kinds are things with a rim, states are round badges.
pub fn zeichen(z: Rottenzeichen, n: usize) -> Vec<u8> {
    let (px, klein) = (100. / n as f32, n <= 48);
    let scheibe = z.scheibe();
    let mass = if scheibe.is_some() { 0.72 } else { 0.92 };
    let bild = Zeichner::neu(&z.teile(), mass, [0., 0.], if klein { 4. } else { 3. }, if klein { 2.5 } else { 4. });
    let mut t = Tafel::neu(n, n);
    for i in 0..n * n {
        let p = [((i % n) as f32 + 0.5) * px - 50., ((i / n) as f32 + 0.5) * px - 50.];
        if let Some(c) = scheibe {
            let r = p[0].hypot(p[1]);
            let hier = |a: f32| 0.5 + (a - r) / px;
            t.auf(i, mal(KONTUR, 1.), hier(49.));
            let l = -(p[0] * 0.55 + p[1] * 0.83) / r.max(1.) * (1. - ((r - 44.).abs() / 5.)).max(0.);
            let kehrt = if r < 44. { -l } else { l };
            t.auf(i, if kehrt > 0. { mix(mal(GOLD, 0.88), [255., 246., 206.], kehrt) } else { mal(GOLD, 0.88 * (1. + 0.6 * kehrt)) }, hier(47.));
            t.auf(i, mal(KONTUR, 1.), hier(41.));
            t.auf(i, mal(c, 1.16 - 0.006 * (p[0] + 14.).hypot(p[1] + 22.) - 0.2 * ((r - 32.) / 8.).clamp(0., 1.)), hier(39.));
        }
        bild.punkt(&mut t, i, p, px, &|_| GOLD);
    }
    t.fertig()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn alle() -> impl Iterator<Item = Wappen> {
        (0..8u8).flat_map(|figur| (0..4u8).flat_map(move |teilung| (0..36u8).filter(|t| t / 6 != t % 6).map(move |t| Wappen { figur, teilung, tuch: [t / 6, t % 6] })))
    }
    /// Whatever the lots are, the figure stands out from the cloth under it.
    #[test]
    fn figur_ist_auf_jedem_tuch_zu_sehen() {
        for w in alle() {
            let (f, t) = (w.felder(), w.tinktur());
            for k in 0..if w.teilung == 0 { 1 } else { 2 } {
                assert!(kontrast(f[k], t[k]) > 1.7, "{w:?} {k}: {:.2}", kontrast(f[k], t[k]));
            }
        }
    }
    /// In 24 points no two figures are taken for each other: their outlines share less than four fifths.
    #[test]
    fn figuren_gleichen_sich_auch_klein_nicht() {
        const N: usize = 24;
        let masken: Vec<Vec<bool>> = (0..8)
            .map(|f| {
                let u: Vec<_> = figur(f).iter().map(|t| Umriss::neu(t, 1., [0., 0.])).collect();
                (0..N * N).map(|i| u.iter().any(|u| u.abstand([(i % N) as f32, (i / N) as f32].map(|x| (x + 0.5) * 100. / N as f32 - 50.), 1., 0.) < 0.)).collect()
            })
            .collect();
        for a in 0..8 {
            let voll = masken[a].iter().filter(|x| **x).count() as f32 / (N * N) as f32;
            assert!((0.2..0.7).contains(&voll), "Figur {a} füllt {voll:.2}");
            for b in 0..a {
                let zaehle = |f: fn(bool, bool) -> bool| masken[a].iter().zip(&masken[b]).filter(|(x, y)| f(**x, **y)).count() as f32;
                let gleich = zaehle(|x, y| x && y) / zaehle(|x, y| x || y);
                assert!(gleich < 0.8, "Figuren {a} und {b}: {gleich:.2}");
            }
        }
    }
    #[test]
    fn schild_ist_in_der_mitte_voll_und_am_rand_leer() {
        for n in [24, 128] {
            let b = schild(&Wappen { figur: 3, teilung: 1, tuch: [0, 2] }, n);
            assert_eq!(b.len(), n * n * 4);
            assert_eq!((b[3], b[(n / 2 * n + n / 2) * 4 + 3]), (0, 255));
        }
    }
}
