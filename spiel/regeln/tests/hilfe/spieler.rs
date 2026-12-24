//! A stand-in for the player, for tests and long runs.
mod bitte;
use regeln::*;

// Only this player builds. Until a house is added, finished or removed, and
// as long as the borders stay put, the same spiral gives the same answer.
#[derive(Default)]
pub struct Suche {
    stand: (Vec<(u32, bool)>, Vec<bool>),
    vergebens: [Vec<Art>; 4],
}
/// A player without much cleverness, to see whether the numbers hold.
fn spiele(w: &mut Welt, suche: &mut Suche) {
    let offen = w.bauten.iter().filter(|b| !b.fertig()).count();
    // Looks for a place once a minute; that takes long.
    if offen >= 2 || (w.zeit / 20.).round() as u64 % 3 != 0 {
        return;
    }
    let zahl = |a: Art| w.bauten.iter().filter(|b| b.art == a).count();
    let leute = w.dorf().count();
    use Art::*;
    let mut wunsch: Vec<Art> = vec![];
    let h = w.haushalte.len();
    for (art, soll) in [
        (Forsthuette, 1 + (leute > 70) as usize),
        (Holzfaeller, 1 + (w.tag() > 1) as usize + (leute > 45) as usize + (leute > 90) as usize),
        (Saege, 1 + (leute > 70) as usize),
        (Uferhaus, 1 + (leute > 60) as usize),
        (Fischer, 1 + (leute > 36) as usize + (leute > 80) as usize),
        (Berghuette, 1),
        (Steinbruch, 1),
        (Bauernhof, 1 + (leute > 60) as usize),
        (Acker, (leute / 11).min(8)),
        (Muehle, 1),
        (Handwerkerhaus, 1),
        (Backstube, 1 + (leute > 70) as usize),
        (Schmiede, 1),
        (Foerster, 1),
        (Marktplatz, 1),
        (Lager, 1 + leute / 45),
        (Taverne, 1),
        (Karrenschuppen, 1),
        (Braukeller, 1),
        (Wachturm, 1),
        (Salzerei, 1),
        (Keller, 1),
        (Weide, 1),
        (Ochsenstall, 1),
        (Stollen, 1),
    ] {
        if zahl(art) < soll && w.erlaubt(art) {
            wunsch.push(art);
        }
    }
    if w.erlaubt(Wohnhaus) && zahl(Wohnhaus) <= h + 1 {
        wunsch.insert(wunsch.len().min(1), Wohnhaus);
    }
    // When the valley is full, new land.
    if w.erlaubt(Vorposten) && w.tag() > 14 && zahl(Vorposten) == 0 {
        wunsch.push(Vorposten);
    }
    let runde = (w.zeit / 60.) as usize;
    let stand = (w.bauten.iter().map(|b| (b.id, b.fertig())).collect(), w.land.gebiete.iter().map(|g| g.eigen).collect());
    if stand != suche.stand {
        suche.stand = stand;
        suche.vergebens.iter_mut().for_each(Vec::clear);
    }
    let vergebens = &mut suche.vergebens[runde % 4];
    for art in wunsch {
        if vergebens.contains(&art) {
            continue;
        }
        vergebens.push(art);
        if art.anbau() {
            if let Some(&(ort, dreh)) = w.anbauplaetze(art).first() {
                if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                    return;
                }
            }
        }
        let von = if art.anbau() { w.bauten.iter().find(|b| art.plan().an.contains(&b.art)).map(|b| b.ort) } else { Some([0., -6.]) };
        let Some(mitte) = von else { continue };
        for r in (runde % 4..1500).step_by(4) {
            let (a, l) = (r as f32 * 2.399, 6. + (r as f32).sqrt() * 1.9);
            let ort = [mitte[0] + l * a.sin(), mitte[1] + l * a.cos()];
            let dreh = if art == Fischer { continue } else { (-ort[0]).atan2(-6. - ort[1]) };
            if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                return;
            }
        }
    }
}
/// Everything a player does besides building.
pub fn regiere(w: &mut Welt, suche: &mut Suche) {
    if let Some(b) = bitte::einloesen(w) {
        let _ = w.befehl(b);
    } else {
        spiele(w, suche);
    }
    if w.burg_naechstes().is_some_and(|a| a.plan().preis.iter().all(|&(x, n)| w.bestand(x) >= n as u32 / 2)) {
        let _ = w.befehl(Befehl::Burg);
    }
    // Promises only what is likely to come true.
    for b in w.bitten.clone().iter().filter(|b| b.stand == wunsch::Stand::Offen) {
        use wunsch::Anliegen::*;
        let reicht = |x: Ware| w.bestand(x) as usize > w.haushalte.len();
        let kann = match b.was {
            Dach => !w.erlaubt(Art::Wohnhaus) || w.bauten.iter().any(|b| b.art == Art::Wohnhaus && !w.haushalte.iter().any(|h| h.haus == Some(b.id))),
            Holz => reicht(Ware::Brennholz),
            Essen => reicht(Ware::Fisch) || reicht(Ware::Brot),
            Speise(x) => reicht(x),
            Bier => w.bauten.iter().any(|b| b.art == Art::Taverne && b.lager[Ware::Bier] > 0),
            Tuch => w.bestand(Ware::Tuch) > 0,
            Werkzeug => true,
            Wache => w.bauten.iter().any(|b| b.art == Art::Wachturm),
            Weg | Fest => bitte::moeglich(w, b),
        };
        let _ = w.befehl(if kann { Befehl::Versprich(b.id) } else { Befehl::Ablehnen(b.id) });
    }
    // Food first when it is short, then what we cannot make.
    let essen: u32 = Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum();
    let knapp = essen < w.haushalte.len() as u32 * 3;
    for h in w.haendler.clone() {
        for x in [Ware::Kohl, Ware::Mehl, Ware::Korn, Ware::Werkzeug, Ware::Eisen, Ware::Salz, Ware::Tuch] {
            let not = matches!(x, Ware::Kohl | Ware::Mehl | Ware::Korn) && knapp || x == Ware::Werkzeug && w.bestand(x) == 0;
            if not || w.taler > 25 && !matches!(x, Ware::Kohl | Ware::Mehl | Ware::Werkzeug) {
                let _ = w.befehl(Befehl::Kaufe { haendler: h.id, ware: x, menge: 1 });
            }
        }
    }
    w.kerben[Ware::Bretter as usize] = Some(24);
    w.kerben[Ware::Brennholz as usize] = Some(8 * w.haushalte.len() as u16);
    w.kerben[Ware::Wolle as usize] = Some(0);
    w.kerben[Ware::Bier as usize] = Some(20);
}
