//! A stand-in for the player, for tests and long runs.
mod bitte;
mod wehrbau;
use regeln::*;

// Only this player builds. Until a house is added, finished or removed, and
// as long as the borders stay put, the same spiral gives the same answer.
pub struct Suche {
    /// 0 leaves the village open, 1 stops at the palisade.
    pub mauern: u8,
    stand: (Vec<(u32, bool)>, Vec<bool>),
    vergebens: [Vec<Art>; 4],
}
impl Default for Suche {
    fn default() -> Self {
        Self { mauern: 2, stand: Default::default(), vergebens: Default::default() }
    }
}
/// A player without much cleverness, to see whether the numbers hold.
fn spiele(w: &mut Welt, suche: &mut Suche) {
    let offen = w.bauten.iter().filter(|b| !b.fertig() && !b.art.wehr()).count();
    // Looks for a place once every half minute; that takes long.
    if offen >= 2 || (w.zeit / 10.).round() as u64 % 3 != 0 {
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
        (Bauernhof, 1 + (leute > 60) as usize),
        (Acker, (leute / 11).min(8)),
        (Berghuette, 1),
        (Steinbruch, 1),
        (Muehle, 1),
        (Backstube, 1 + (leute > 70) as usize),
        (Handwerkerhaus, (zahl(Muehle) > 0 && leute >= 40) as usize),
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
    // With enough families for the market, keep a season in store before inviting more.
    let winter = w.bauten.iter().map(|b| b.lager.essen() as usize).sum::<usize>() >= h * JAHRESZEIT as usize
        && w.bauten.iter().map(|b| b.lager.waerme() as usize).sum::<usize>() >= h * 2 * JAHRESZEIT as usize;
    let zuzug = leute < 60 || winter && w.haushalte.iter().all(|h| h.kalt < 0.3 && h.hunger == 0.);
    if w.erlaubt(Wohnhaus)
        && (zuzug || zahl(Wohnhaus) < h)
        && zahl(Wohnhaus) <= h + 2
        && (zahl(Wohnhaus) < 5 || zahl(Bauernhof) > 0 || !w.bauten.iter().any(|b| b.art == Wohnhaus && !b.fertig()))
    {
        let vorne = zahl(Acker) > 0 && zahl(Muehle) > 0 && zahl(Wohnhaus) < 10 && zahl(Backstube) == 0 && !w.erlaubt(Backstube);
        wunsch.insert(if vorne { 0 } else { wunsch.len().min(1) }, Wohnhaus);
    }
    if zahl(Acker) == 0 && wunsch.contains(&Acker) {
        wunsch.retain(|&x| x != Acker);
        wunsch.insert(0, Acker);
    }
    // When the valley is full, new land.
    let eng = [Wohnhaus, Holzfaeller, Acker].iter().any(|a| suche.vergebens.iter().all(|v| v.contains(a))) && w.bauten.iter().all(|b| b.art != Vorposten || b.fertig());
    if w.erlaubt(Vorposten) && w.tag() > 14 && (zahl(Vorposten) == 0 || eng) {
        wunsch.push(Vorposten);
    }
    if w.erlaubt(Weg) && zahl(Steinbruch) > 0 && !w.land.belag.iter().any(|&p| p) && zahl(Weg) == 0 {
        // Pave a busy approach.
        let platz = w.bauten.iter().filter(|b| matches!(b.art, Lager | Burg | Wohnhaus)).find_map(|b| {
            let t = b.tuer();
            (0..60).find_map(|i| {
                let dreh = i as f32 * 2.399;
                let ort = [t[0] + 4. * dreh.sin(), t[1] + 4. * dreh.cos()];
                Land::feld(ort).filter(|&f| w.land.pfad[f] > 0.3 && w.pruefe(Weg, ort, dreh).is_ok()).map(|_| (ort, dreh))
            })
        });
        if let Some((ort, dreh)) = platz {
            if w.befehl(Befehl::Bau { art: Weg, ort, dreh }).is_ok() {
                return;
            }
        }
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
            let plaetze = w.anbauplaetze(art);
            let platz = if art == Acker { plaetze.iter().max_by(|a, b| w.boden(a.0).total_cmp(&w.boden(b.0))) } else { plaetze.first() };
            if let Some(&(ort, dreh)) = platz {
                if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                    return;
                }
            }
        }
        let von = if art.anbau() { w.bauten.iter().find(|b| art.plan().an.contains(&b.art)).map(|b| b.ort) } else { Some([0., -6.]) };
        let Some(mut mitte) = von else { continue };
        if art == Wohnhaus && !w.bauten.iter().any(|b| b.art == Fischer) {
            if let Some(b) = w.bauten.iter().find(|b| b.art == Uferhaus) {
                mitte = b.tuer();
            }
        }
        if art == Muehle {
            if let Some(b) = w.bauten.iter().find(|b| b.art == Acker) {
                mitte = b.ausgabe(Ware::Korn).unwrap().0;
            }
        }
        if art == Berghuette {
            mitte = land::TAELER[w.land.tal as usize].klippen[0];
        }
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
    } else if let Some(b) = wehrbau::naechster(w, suche.mauern) {
        let _ = w.befehl(b);
    } else {
        spiele(w, suche);
    }
    if w.bauten.iter().any(|b| b.art == Art::Backstube && b.fertig()) && w.burg_naechstes().is_some_and(|a| a.plan().preis.iter().all(|&(x, n)| w.bestand(x) >= n as u32 / 2)) {
        let _ = w.befehl(Befehl::Burg);
    }
    if w.vorfall_offen().is_some() {
        let k = [0, 1, 2][w.tag() as usize % 3];
        let _ = [k, 0, 1].into_iter().any(|k| w.befehl(Befehl::Entscheide(k)).is_ok());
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
            if not || w.taler > 25 && w.bestand(x) < w.ziel(x) && !matches!(x, Ware::Kohl | Ware::Mehl | Ware::Werkzeug) {
                let _ = w.befehl(Befehl::Kaufe { haendler: h.id, ware: x, menge: 1 });
            }
        }
    }
    // Before the first market there is no reason to stock a whole wagon for sale.
    if w.tag() < 4 {
        return;
    }
    if w.bestand(Ware::Stamm) > 2 * w.ziel(Ware::Stamm) && w.kerben[Ware::Stamm as usize].is_none() {
        w.befehl(Befehl::Kerbe(Ware::Stamm, Some(w.ziel(Ware::Stamm) as u16))).unwrap();
    }
    for (x, n) in [(Ware::Bretter, 12), (Ware::Brennholz, 2 * w.haushalte.len() as u16), (Ware::Wolle, 0), (Ware::Bier, 20)] {
        if w.kerben[x as usize] != Some(n) {
            w.befehl(Befehl::Kerbe(x, Some(n))).unwrap();
        }
    }
}
