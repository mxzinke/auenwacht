//! A stand-in for the player, for tests and long runs.
use regeln::*;

/// A player without much cleverness, to see whether the numbers hold.
pub fn spiele(w: &mut Welt) {
    let offen = w.bauten.iter().filter(|b| !b.fertig()).count();
    if offen >= 2 {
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
        (Acker, (leute / 14).min(6)),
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
    for art in wunsch {
        if art.anbau() {
            if let Some(&(ort, dreh)) = w.anbauplaetze(art).first() {
                if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                    return;
                }
            }
        }
        let von = if art.anbau() { w.bauten.iter().find(|b| art.plan().an.contains(&b.art)).map(|b| b.ort) } else { Some([0., -6.]) };
        let Some(mitte) = von else { continue };
        for r in 0..900 {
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
pub fn regiere(w: &mut Welt) {
    spiele(w);
    for b in w.bitten.clone().iter().filter(|b| b.stand == wunsch::Stand::Offen) {
        let _ = w.befehl(Befehl::Versprich(b.id));
    }
    if w.taler > 20 {
        for h in w.haendler.clone() {
            for x in [Ware::Eisen, Ware::Tuch, Ware::Salz, Ware::Korn] {
                let _ = w.befehl(Befehl::Kaufe { haendler: h.id, ware: x, menge: 1 });
            }
        }
    }
    w.kerben[Ware::Bretter as usize] = Some(24);
    w.kerben[Ware::Wolle as usize] = Some(0);
    w.kerben[Ware::Bier as usize] = Some(20);
}
