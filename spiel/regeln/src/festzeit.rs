//! What a feast is about at this time of the year. A year has sixteen days, each a good three weeks: the first is in March,
//! the last in February. Every feast asks here what is put up for it, whatever it is held for.
use crate::fest::Festding;
use serde::{Deserialize, Serialize};

pub const JAHR: u32 = 16;
/// The great fair on the last day of autumn, and the one in spring for whoever has the right to it.
pub fn jahrmarkt_am(tag: u32, fruehling: bool) -> bool {
    let tag = tag % JAHR + 1;
    tag == 3 * crate::JAHRESZEIT || fruehling && tag == crate::JAHRESZEIT
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Festzeit {
    /// The first leaves are out: the tree with its wreath and ribbons.
    Mai,
    /// Midsummer: a great fire, flowers and green boughs.
    Johanni,
    /// The corn is in.
    Ernte,
    /// From the end of November until the darkest days are over.
    Weihnacht,
    /// Deep winter and mud: a fire, lanterns, and whoever comes.
    Schlicht,
}
/// `tag` counts from nought, like `Welt::tag`.
pub fn festzeit(tag: u32) -> Festzeit {
    match tag % JAHR {
        2..=3 => Festzeit::Mai,
        4..=7 => Festzeit::Johanni,
        8..=10 => Festzeit::Ernte,
        11..=13 => Festzeit::Weihnacht,
        _ => Festzeit::Schlicht,
    }
}
impl Festzeit {
    /// What it is danced around.
    pub fn mitte(self) -> Festding {
        match self {
            Festzeit::Mai => Festding::Maibaum,
            Festzeit::Johanni => Festding::Grossfeuer,
            Festzeit::Ernte => Festding::Krone,
            Festzeit::Weihnacht => Festding::Tanne,
            Festzeit::Schlicht => Festding::Feuer,
        }
    }
    /// What stands to the left and right of it.
    pub fn beiwerk(self) -> Option<Festding> {
        match self {
            Festzeit::Mai | Festzeit::Weihnacht => None,
            Festzeit::Johanni => Some(Festding::Kranzpfahl),
            Festzeit::Ernte => Some(Festding::Gaben),
            Festzeit::Schlicht => Some(Festding::Laterne),
        }
    }
    /// Where one stands with a mug.
    pub fn tisch(self) -> Festding {
        if self == Festzeit::Weihnacht { Festding::Bude } else { Festding::Tisch }
    }
    /// What people call it.
    pub fn name(self) -> &'static str {
        match self {
            Festzeit::Mai => "Maitanz",
            Festzeit::Johanni => "Johannisfeuer",
            Festzeit::Ernte => "Erntedank",
            Festzeit::Weihnacht => "Weihnachtsmarkt",
            Festzeit::Schlicht => "Fest am Feuer",
        }
    }
}
#[test]
fn jeder_tag_hat_seinen_schmuck() {
    use Festzeit::*;
    let jahr = [Schlicht, Schlicht, Mai, Mai, Johanni, Johanni, Johanni, Johanni, Ernte, Ernte, Ernte, Weihnacht, Weihnacht, Weihnacht, Schlicht, Schlicht];
    for (tag, soll) in jahr.into_iter().enumerate() {
        for j in [0, 1, 7] {
            assert_eq!(festzeit(tag as u32 + j * JAHR), soll, "Tag {} im Jahr {j}", tag + 1);
        }
        assert_eq!(soll.mitte() == Festding::Maibaum, (2..=3).contains(&tag), "ein Maibaum gehört in den Mai, nicht an Tag {}", tag + 1);
    }
}
