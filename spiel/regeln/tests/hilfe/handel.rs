//! What a careful player does who lives by trade: few fields, and benches that run on for beer, tools, boards and salted fish.
use regeln::{bauen::Betrieb, *};

/// Fewer fields and boats, more workshops.
pub fn soll(art: Art, soll: usize, leute: usize) -> usize {
    use Art::*;
    let ab = |n: usize| (leute > n) as usize;
    match art {
        Acker | Bauernhof => soll.min(1),
        // The second boat is for thin weeks and lies on the bank otherwise.
        Fischer | Uferhaus => soll.min(1 + ab(55)),
        Steinbruch => soll.min(1 + ab(80)),
        Holzfaeller => soll + ab(30) + ab(60),
        Foerster => soll + ab(50) + ab(100),
        Forsthuette => 1 + ab(30) + ab(70) + ab(120) + ab(170),
        Saege => 1 + ab(30) + ab(70) + ab(130) + ab(170),
        // One house of craftsmen holds only so many workshops.
        Handwerkerhaus => soll + ab(90) + ab(150),
        Braukeller => 1 + ab(45) + ab(90) + ab(125) + ab(160),
        Schmiede => 1 + ab(80) + ab(150),
        Salzerei => 1,
        Karrenschuppen => 1 + ab(60) + ab(100) + ab(140),
        Ochsenstall => 1 + ab(110),
        Weide => 1 + ab(60),
        Backstube => 1 + ab(45) + ab(90) + ab(140) + ab(180),
        Muehle => 1 + ab(65) + ab(115) + ab(165),
        _ => soll,
    }
}
/// Which workshop runs on for the next market.
pub fn treibe(w: &mut Welt) {
    let h = w.haushalte.len() as u32;
    let da = |w: &Welt, v: &[Ware]| v.iter().map(|&x| w.bestand(x)).sum::<u32>();
    // Bread before beer.
    let knapp = 2 * da(w, &[Ware::Korn, Ware::Mehl]) + da(w, &Ware::ESSEN) < 3 * h / 2;
    // Two markets' worth on the pile is enough.
    let laeuft = |b: &Bau| match b.art {
        Art::Braukeller => w.bestand(Ware::Bier) < 60 && !knapp,
        Art::Schmiede => w.bestand(Ware::Werkzeug) < 30,
        Art::Salzerei => true,
        Art::Saege => w.bestand(Ware::Bretter) < 70,
        Art::Muehle | Art::Backstube => w.bestand(Ware::Korn) > h && w.bestand(Ware::Brot) < 3 * h,
        _ => false,
    };
    // The boats stay on the bank while there is bread.
    let satt = w.bestand(Ware::Brot) > h && w.rang >= wunsch::Rang::Marktflecken;
    let um: Vec<_> = w
        .bauten
        .iter()
        .filter(|b| b.fertig() && matches!(b.art, Art::Braukeller | Art::Schmiede | Art::Salzerei | Art::Saege | Art::Muehle | Art::Backstube | Art::Fischer))
        .filter_map(|b| {
            let soll = if laeuft(b) {
                Betrieb::Immer
            } else if b.art == Art::Fischer && satt || b.art == Art::Braukeller && knapp {
                Betrieb::Steht
            } else {
                Betrieb::Bedarf
            };
            (b.betrieb != soll).then_some((b.id, soll))
        })
        .collect();
    for (id, was) in um {
        let _ = w.befehl(Befehl::Betrieb(id, was));
    }
}
