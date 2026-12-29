//! The kinds, their young, their coats and their pace.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sorte {
    Huhn,
    Hund,
    Katze,
    Schaf,
    Schwein,
    Ochse,
    Reh,
    Kraehe,
    /// Only ever comes for a story.
    Fuchs,
}
/// From the hand on the rope to the middle of the ox. Its nose is 1.7 m ahead of that.
pub(super) const STRICK: f32 = regeln::STRICK;
/// Seconds until an ox has all four legs under it again.
pub(super) const AUFSTEHEN: f32 = 1.7;
impl Sorte {
    pub(super) const ALLE: [Sorte; 9] = [Sorte::Huhn, Sorte::Hund, Sorte::Katze, Sorte::Schaf, Sorte::Schwein, Sorte::Ochse, Sorte::Reh, Sorte::Kraehe, Sorte::Fuchs];
    pub(super) fn name(self) -> &'static str {
        ["huhn", "hund", "katze", "schaf", "schwein", "ochse", "reh", "kraehe", "fuchs"][self as usize]
    }
    /// Metres from the ground to the back of the head, for a crow from wing to wing.
    pub(super) fn hoch(self) -> f32 {
        [0.45, 0.65, 0.4, 0.85, 0.8, 1.5, 1.1, 0.7, 0.5][self as usize]
    }
    /// What its feet leave in the snow, and how large against the one in abdruck.rs.
    pub(super) fn sohle(self) -> (crate::abdruck::Sohle, f32) {
        use crate::abdruck::Sohle::*;
        [(Kralle, 1.), (Pfote, 1.), (Pfote, 0.65), (Klaue, 0.5), (Klaue, 0.55), (Klaue, 1.), (Klaue, 0.5), (Kralle, 1.1), (Pfote, 0.8)][self as usize]
    }
    /// Seconds from one movement into the next: a dog lets itself down on its haunches, a deer lifts its head from the grass.
    pub(super) fn uebergang(self, von: &str, zu: &str) -> f32 {
        let gang = |c: &str| matches!(c, "gehen" | "ziehen" | "traben" | "rennen");
        let unten = |c: &str| matches!(c, "sitzen" | "liegen");
        match self {
            _ if matches!(zu, "fliehen" | "geschoren_werden") => 0.25,
            Sorte::Huhn => 0.22,
            Sorte::Kraehe if kraehe::luft(zu) || von == "huepfen" || zu == "huepfen" => 0.075,
            Sorte::Kraehe => 0.16,
            // The first step has to take hold quickly. When slowing down the longer stride can finish.
            Sorte::Hund if matches!((von, zu), ("stehen", "gehen") | ("gehen", "traben" | "rennen") | ("traben", "rennen")) => 0.18,
            _ if gang(von) && gang(zu) => 0.3,
            // So much weight goes down on its knees first, and gets up from behind.
            Sorte::Ochse if (von == "liegen") != (zu == "liegen") => AUFSTEHEN,
            Sorte::Hund | Sorte::Katze | Sorte::Fuchs if unten(von) != unten(zu) => 0.75 - 0.3 * gang(zu) as u8 as f32,
            Sorte::Hund | Sorte::Katze | Sorte::Fuchs => 0.4 + 0.4 * (unten(von) && unten(zu)) as u8 as f32,
            _ if gang(zu) || gang(von) => 0.45,
            _ => 0.7,
        }
    }
    /// Metres a second of the two ways to move, as the feet are drawn.
    pub(super) fn tempo(self) -> (f32, f32) {
        [(0.49452, 1.45), (0.75257, 3.26424), (0.37596, 1.6), (0.76192, 1.5), (0.63977, 1.4), (0.93719, 0.93719), (1.28578, 6.14), (0.53846, 4.42105), (0.60067, 2.53643)]
            [self as usize]
    }
}
/// What sets one apart from its kind: the cock among the hens, the young, the buck.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Wuchs {
    Gross,
    Mann,
    Jung,
    /// The other breeds, for now only among the dogs.
    Rasse(u8),
}
/// Dogs beside the shaggy herder: name of the body in tiere.glb and how large it is against him. Another one is a line here, a body in
/// tierwesen.py and a dye in `faerbung`.
const RASSEN: [(&str, f32); 4] = [("laufhund", 1.06), ("hofhund", 1.24), ("dachshund", 0.66), ("spitz", 0.64)];
impl Wuchs {
    pub(super) const ALLE: [Wuchs; 7] = [Wuchs::Gross, Wuchs::Mann, Wuchs::Jung, Wuchs::Rasse(0), Wuchs::Rasse(1), Wuchs::Rasse(2), Wuchs::Rasse(3)];
    pub(super) fn von(sorte: Sorte, hof: Option<Art>, nr: u32) -> Self {
        match (sorte, hof) {
            (Sorte::Huhn, Some(Art::Bauernhof)) if nr == 0 => Wuchs::Mann,
            (Sorte::Reh, _) if nr % 3 == 0 => Wuchs::Mann,
            (Sorte::Huhn, _) if nr >= KUEKEN => Wuchs::Jung,
            (Sorte::Schaf, _) if nr >= LAMM => Wuchs::Jung,
            (Sorte::Schwein, _) if nr >= FERKEL => Wuchs::Jung,
            _ => Wuchs::Gross,
        }
    }
    /// Every house keeps the breed it once took in; the herder is a little commoner than the others.
    pub(super) fn hund(heim: u32, nr: u32) -> Self {
        match (heim.wrapping_mul(2_654_435_761) >> 11).wrapping_add(nr) % 6 {
            n @ 0..4 => Wuchs::Rasse(n as u8),
            _ => Wuchs::Gross,
        }
    }
    /// Name of its meshes in tiere.glb; empty for the plain ones.
    pub(super) fn name(self, sorte: Sorte) -> &'static str {
        match (self, sorte) {
            (Wuchs::Mann, Sorte::Huhn) => "hahn",
            (Wuchs::Mann, Sorte::Reh) => "bock",
            (Wuchs::Mann, Sorte::Ochse) => "stier",
            (Wuchs::Jung, Sorte::Ochse) => "kalb",
            (Wuchs::Jung, Sorte::Huhn) => "kueken",
            (Wuchs::Jung, Sorte::Schaf) => "lamm",
            (Wuchs::Jung, Sorte::Schwein) => "ferkel",
            (Wuchs::Rasse(n), Sorte::Hund) => RASSEN[n as usize].0,
            _ => "",
        }
    }
    pub(super) fn mass(self, sorte: Sorte) -> f32 {
        match (self, sorte) {
            (Wuchs::Jung, Sorte::Huhn) => 0.40,
            (Wuchs::Jung, Sorte::Schwein) => 0.44,
            (Wuchs::Jung, Sorte::Ochse) => 0.52,
            (Wuchs::Jung, _) => 0.58,
            (Wuchs::Mann, Sorte::Ochse) => 1.14,
            (Wuchs::Mann, Sorte::Huhn) => 1.12,
            (Wuchs::Rasse(n), Sorte::Hund) => RASSEN[n as usize].1,
            _ => 1.,
        }
    }
}
// From this number on they are the young of the house.
pub(super) const KUEKEN: u32 = 6;
pub(super) const LAMM: u32 = 6;
pub(super) const FERKEL: u32 = 2;
/// Coats of the cattle: a new one is a line here and a number in `scheck`.
const RINDER_FELL: &[[[f32; 3]; 2]] = &[
    [[0.36, 0.115, 0.045], [1., 0.95, 0.87]],
    [[0.105, 0.066, 0.05], [1., 0.95, 0.87]],
    [[0.62, 0.35, 0.145], [1., 0.96, 0.88]],
    [[0.27, 0.12, 0.06], [1., 0.95, 0.87]],
    [[0.50, 0.39, 0.29], [1., 0.97, 0.92]],
];
/// How much of the hide is white: 0.02 a blaze, 0.25 socks and belly too, 0.5 half of it. 0: this kind has no patches to choose.
pub(super) fn scheck(sorte: Sorte, wuchs: Wuchs, los: u32) -> f32 {
    match (sorte, wuchs) {
        (Sorte::Ochse, Wuchs::Mann) => 0.02,
        (Sorte::Ochse, _) => [0.26, 0.05, 0.40, 0.02, 0.17, 0.52, 0.10][(los / 5) as usize % 7],
        _ => 0.,
    }
}
/// Dye of the coat and of the markings, as factors on the paint. The first is the commonest.
pub(super) fn faerbung(sorte: Sorte, wuchs: Wuchs, los: u32) -> [[f32; 3]; 2] {
    const HELL: [f32; 3] = [1., 0.95, 0.87];
    let v: &[[[f32; 3]; 2]] = match (sorte, wuchs) {
        (Sorte::Huhn, Wuchs::Jung) => &[[[1.; 3]; 2], [[1.; 3], [0.72, 0.58, 0.44]]],
        (Sorte::Huhn, Wuchs::Mann) => &[[[0.55, 0.15, 0.05], [1.; 3]]],
        (Sorte::Huhn, _) => {
            &[[[0.62, 0.21, 0.06], [1.; 3]], [[1.05, 0.98, 0.84], [1.; 3]], [[0.34, 0.12, 0.045], [1.; 3]], [[0.085, 0.082, 0.085], [1.; 3]], [[0.78, 0.44, 0.15], [1.; 3]]]
        }
        (Sorte::Hund, Wuchs::Rasse(0)) => &[[[0.40, 0.165, 0.072], [1., 0.90, 0.82]], [[0.34, 0.135, 0.062], [1., 0.90, 0.82]]],
        (Sorte::Hund, Wuchs::Rasse(1)) => &[[[0.70, 0.44, 0.22], HELL], [[0.30, 0.215, 0.15], HELL], [[0.52, 0.24, 0.10], HELL]],
        (Sorte::Hund, Wuchs::Rasse(2)) => &[[[0.085, 0.07, 0.062], HELL], [[0.36, 0.13, 0.055], [1., 0.88, 0.76]]],
        (Sorte::Hund, Wuchs::Rasse(_)) => &[[[0.95, 0.88, 0.76], [1.; 3]], [[0.10, 0.09, 0.085], [1.; 3]], [[0.80, 0.42, 0.16], [1.; 3]]],
        (Sorte::Hund, _) => {
            &[[[0.62, 0.33, 0.14], HELL], [[0.12, 0.10, 0.09], HELL], [[0.86, 0.62, 0.34], HELL], [[0.40, 0.36, 0.33], HELL], [[0.36, 0.15, 0.06], [0.95, 0.72, 0.46]]]
        }
        (Sorte::Katze, _) => &[[[0.46, 0.36, 0.27], HELL], [[0.86, 0.40, 0.12], HELL], [[0.40, 0.42, 0.45], [1.; 3]], [[0.10, 0.09, 0.09], [1.; 3]], [[0.95, 0.80, 0.60], HELL]],
        (Sorte::Schaf, _) => &[
            [[1.; 3], [1.; 3]],
            [[1., 0.97, 0.90], [0.20, 0.155, 0.13]],
            [[0.98, 0.93, 0.82], [0.92, 0.80, 0.66]],
            [[1.; 3], [0.13, 0.11, 0.105]],
            [[0.46, 0.33, 0.23], [0.26, 0.17, 0.12]],
        ],
        (Sorte::Schwein, Wuchs::Jung) => &[[[0.50, 0.27, 0.13], [1., 0.86, 0.66]], [[0.40, 0.21, 0.10], [1., 0.82, 0.60]], [[0.64, 0.38, 0.20], [1., 0.90, 0.74]]],
        (Sorte::Schwein, _) => &[[[0.27, 0.14, 0.075], [1., 0.9, 0.82]], [[0.10, 0.088, 0.085], [1., 0.88, 0.80]], [[0.52, 0.26, 0.11], [1., 0.92, 0.82]]],
        // The bull is nearly black with a grey muzzle.
        (Sorte::Ochse, Wuchs::Mann) => &[[[0.115, 0.055, 0.036], [0.62, 0.44, 0.31]]],
        (Sorte::Ochse, _) => RINDER_FELL,
        (Sorte::Reh, _) => &[[[0.44, 0.215, 0.098], HELL], [[0.36, 0.19, 0.10], HELL]],
        (Sorte::Fuchs, _) => &[[[0.66, 0.225, 0.055], [1., 0.97, 0.92]]],
        (Sorte::Kraehe, _) => &[[[0.055, 0.058, 0.075], [1.; 3]], [[0.055, 0.058, 0.075], [1.; 3]], [[0.40, 0.41, 0.44], [1.; 3]]],
    };
    v[los as usize % v.len()]
}

#[test]
fn im_dorf_leben_verschiedene_hunde() {
    let v: std::collections::HashSet<_> = (1..60).map(|h| Wuchs::hund(h, 0)).collect();
    assert_eq!(v.len(), RASSEN.len() + 1);
    assert!(v.iter().all(|w| w.mass(Sorte::Hund) > 0.5));
}
