//! What a feast is about at this time of the year. Every feast asks here what is put up for it, whatever it is held for.
use crate::fest::Festding;
use crate::kalender::{Datum, JAHRMARKT, MAIMARKT, am, im_jahr};
use serde::{Deserialize, Serialize};

/// The great fair on the last day of autumn, and the one in spring for whoever has the right to it.
pub fn jahrmarkt_am(tag: u32, fruehling: bool) -> bool {
    let im = im_jahr(tag);
    im == JAHRMARKT || fruehling && im == MAIMARKT
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Festzeit {
    /// The first leaves are out: the tree with its wreath and ribbons.
    Mai,
    /// Midsummer: a great fire, flowers and green boughs.
    Johanni,
    /// The corn is in.
    Ernte,
    /// From the end of November until Christmas Eve.
    Weihnacht,
    /// Deep winter and mud: a fire, lanterns, and whoever comes.
    Schlicht,
}
/// `tag` counts from nought, like `Welt::tag`.
pub fn festzeit(tag: u32) -> Festzeit {
    const HEILIGABEND: u32 = am(12, 24);
    match (Datum::von(tag).monat, im_jahr(tag)) {
        (_, JAHRMARKT..=HEILIGABEND) => Festzeit::Weihnacht,
        (5, _) => Festzeit::Mai,
        (6 | 7, _) => Festzeit::Johanni,
        (8..=10, _) => Festzeit::Ernte,
        // Saint Martin goes with lanterns.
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
    for tag in 0..4 * crate::kalender::JAHR {
        let (d, z) = (Datum::von(tag), festzeit(tag));
        let soll = match (d.monat, d.tag) {
            (5, _) => Mai,
            (6 | 7, _) => Johanni,
            (8..=10, _) => Ernte,
            (11, 25..) | (12, ..=24) => Weihnacht,
            _ => Schlicht,
        };
        assert_eq!(z, soll, "{d}");
        assert_eq!(z.mitte() == Festding::Maibaum, d.monat == 5, "ein Maibaum gehört in den Mai, nicht auf den {d}");
    }
}
