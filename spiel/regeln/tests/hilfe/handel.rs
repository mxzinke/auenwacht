//! What a careful player does who lives by trade: buys corn, iron and salt, sells beer, tools, boards and salted fish.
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
/// Less to eat than two days need, bread and what becomes bread: no taler for salt, iron or cloth.
pub fn mager(w: &Welt) -> bool {
    let da = |v: &[Ware]| v.iter().map(|&x| w.bestand(x)).sum::<u32>();
    2 * da(&[Ware::Korn, Ware::Mehl]) + da(&Ware::ESSEN) < 2 * w.haushalte.len() as u32
}
/// Only the first of the big things is missing for the next rank: corn for four days instead of five, no iron, salt or cloth, and the rest is saved.
pub fn spart(w: &Welt) -> bool {
    w.rang == wunsch::Rang::Marktflecken && w.einwohner() >= 100 && w.vorhaben_fertig() == 0 && !w.bauten.iter().any(|b| b.art.vorhaben())
}
/// Orders, notches, and which workshop runs on for the next market.
pub fn treibe(w: &mut Welt) {
    let h = w.haushalte.len() as u32;
    let zahl = |a: Art| w.bauten.iter().filter(|b| b.art == a && b.fertig()).count() as u32;
    let backt = zahl(Art::Muehle) > 0 && zahl(Art::Backstube) > 0;
    // Corn until he comes again, a load makes two of bread. Before there is an oven cabbage has to do.
    let da = |w: &Welt, v: &[Ware]| v.iter().map(|&x| w.bestand(x)).sum::<u32>();
    let brau = zahl(Art::Braukeller) * 10;
    let spart = spart(w);
    let vorrat = if spart { 4 } else { 5 };
    let korn = if backt { (vorrat * h + brau).saturating_sub(da(w, &[Ware::Korn, Ware::Mehl]) + w.bestand(Ware::Brot) / 2) } else { 0 };
    let kohl = if backt { 0 } else { (5 * h).saturating_sub(da(w, &Ware::ESSEN)) };
    let eisen = (zahl(Art::Schmiede) * 5).saturating_sub(w.bestand(Ware::Eisen));
    let salz = (zahl(Art::Salzerei) * 6).saturating_sub(w.bestand(Ware::Salz));
    let (eisen, salz) = if mager(w) || spart { (0, 0) } else { (eisen, salz) };
    for (x, will) in [(Ware::Korn, korn), (Ware::Kohl, kohl), (Ware::Eisen, eisen), (Ware::Salz, salz)] {
        if w.bestellt[x as usize] != will as u16 && w.bringt_wann(x).is_some() {
            let _ = w.befehl(Befehl::Bestelle(x, will as u16));
        }
    }
    // With bread on every shelf the fish goes to market.
    let satt = w.bestand(Ware::Brot) > h;
    for (x, n) in [(Ware::Werkzeug, 4), (Ware::Kohle, 6), (Ware::Salzfisch, 0), (Ware::Fisch, if satt { 0 } else { 3 * h as u16 }), (Ware::Brot, 2 * h as u16)] {
        if w.kerben[x as usize] != Some(n) {
            w.befehl(Befehl::Kerbe(x, Some(n))).unwrap();
        }
    }
    // Who lives by it gets rid of more than the best price allows.
    for x in [Ware::Bier, Ware::Bretter, Ware::Werkzeug, Ware::Kohle, Ware::Salzfisch, Ware::Fisch, Ware::Brot] {
        if !w.billig[x as usize] {
            w.befehl(Befehl::Billig(x, true)).unwrap();
        }
    }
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
