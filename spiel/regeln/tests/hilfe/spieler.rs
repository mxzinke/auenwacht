//! A stand-in for the player, for tests and long runs.
mod bitte;
mod handel;
mod tuechtig;
mod wehrbau;
use regeln::*;

// Only this player builds. Until a house is added, finished or removed, and
// as long as the borders stay put, the same spiral gives the same answer.
#[derive(Clone)]
pub struct Suche {
    /// 0 leaves the village open, 1 stops at the palisade.
    pub mauern: u8,
    /// Builds where hands are free and food is short, looks for places further out and deals with the neighbours.
    pub tuechtig: bool,
    /// Lives by trade: one field for show, boards, beer and tools for sale, bread and cabbage from the wagon.
    pub handel: bool,
    /// No more woodcutters than this by himself, and he listens to Wendelin's warning or does not.
    pub hacker: Option<(usize, bool)>,
    /// Hears Wendelin name one of the big things and keeps his thalers for it.
    pub hoert: bool,
    /// Seconds from the moment a question is asked until he answers.
    pub bedenkt: f64,
    /// Lets everybody wave: no answer to a story, a request or a letter.
    pub uebergeht: bool,
    fragen: Vec<(u32, f64)>,
    stand: (Vec<(u32, bool)>, Vec<bool>),
    vergebens: [Vec<Art>; 4],
}
impl Default for Suche {
    fn default() -> Self {
        Self {
            mauern: 2,
            tuechtig: false,
            handel: false,
            hacker: None,
            hoert: false,
            bedenkt: 0.,
            uebergeht: false,
            fragen: vec![],
            stand: Default::default(),
            vergebens: Default::default(),
        }
    }
}
impl Suche {
    /// Whether he has thought about this one long enough.
    fn bedacht(&mut self, id: u32, jetzt: f64) -> bool {
        if self.uebergeht {
            return false;
        }
        if self.bedenkt <= 0. {
            return true;
        }
        match self.fragen.iter().find(|f| f.0 == id) {
            Some(f) => jetzt - f.1 >= self.bedenkt,
            None => {
                self.fragen.push((id, jetzt));
                false
            }
        }
    }
}
/// A player without much cleverness, to see whether the numbers hold.
fn spiele(w: &mut Welt, suche: &mut Suche) {
    let offen = w.bauten.iter().filter(|b| !b.fertig() && b.art != Art::Weg && !b.art.wehr()).count();
    // Looks for a place once every half minute; that takes long.
    let dringend = suche.hacker.is_some_and(|h| h.1) && w.vorsorge() == Some(not::Vorsorge::Huette);
    if offen >= 2 && !dringend || (w.zeit / 10.).round() as u64 % 3 != 0 {
        return;
    }
    let zahl = |a: Art| w.bauten.iter().filter(|b| b.art == a).count();
    let leute = w.dorf().count();
    use Art::*;
    let mut wunsch: Vec<Art> = vec![];
    let h = w.haushalte.len();
    let essen: usize = w.bauten.iter().map(|b| b.lager.essen() as usize).sum();
    let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
    // Idle hands and thin stores: another boat, field, oven.
    let mehr = (suche.tuechtig && leute > 40 && frei >= 6 && essen < h * 6) as usize;
    let gross = |ab: usize| (suche.tuechtig && leute > ab) as usize;
    let mut holz = 1 + (w.tag() > 1) as usize + (leute > 45) as usize + (leute > 90) as usize + gross(130) + if suche.tuechtig { leute.saturating_sub(130) / 40 } else { 0 };
    // Once it is a village, idle hands are put to something that feeds or sells.
    let muessig = if suche.tuechtig && !suche.handel && w.rang >= wunsch::Rang::Dorf { frei / 8 } else { 0 };
    holz += muessig.min(1);
    if let Some((n, _)) = suche.hacker {
        holz = if dringend { zahl(Holzfaeller) + 1 } else { holz.min(n) };
    }
    for (art, soll) in [
        (Forsthuette, 1 + (leute > 70) as usize + gross(200) + gross(300)),
        (Holzfaeller, holz),
        (Saege, 1 + (leute > 70 || muessig > 0) as usize),
        (Uferhaus, 1 + (leute > 60) as usize + gross(110)),
        (Fischer, 1 + (leute > 36) as usize + (leute > 80) as usize + mehr + gross(120) + (muessig > 2) as usize),
        (Bauernhof, 1 + (leute > 60) as usize + gross(90) + gross(130)),
        (Acker, (leute / 11 + mehr + muessig).min(if suche.tuechtig { 14 } else { 8 })),
        (Berghuette, 1),
        (Steinbruch, 1 + gross(35) + gross(90) + w.kirche().is_some_and(|b| !b.fertig()) as usize),
        (Muehle, 1 + gross(110)),
        (Backstube, 1 + (leute > 70) as usize + gross(110)),
        (Handwerkerhaus, (zahl(Muehle) > 0 && (leute >= 40 || zahl(Backstube) == 0 && w.erlaubt(Backstube) && w.anbauplaetze(Backstube).is_empty())) as usize),
        (Schmiede, 1 + gross(120)),
        (Foerster, 1),
        (Marktplatz, 1),
        (Lager, 1 + leute / 45),
        (Taverne, 1),
        (Karrenschuppen, 1),
        (Braukeller, 1 + (muessig > 2) as usize),
        (Wachturm, 1 + gross(75)),
        (Salzerei, 1),
        (Keller, 1 + gross(80)),
        (Weide, 1),
        (Ochsenstall, 1),
        (Stollen, 1),
    ] {
        let soll = if suche.handel { handel::soll(art, soll, leute) } else { soll };
        if zahl(art) < soll && w.erlaubt(art) {
            wunsch.push(art);
        }
    }
    // The game shows a place for another hut when the others have none left for their quarry. So he builds one, and does not stop at the second.
    let (ohne_bruch, ohne_muehle) = (zahl(Steinbruch) == 0, zahl(Muehle) == 0);
    let kein_bruch = ohne_bruch && w.erlaubt(Steinbruch) && w.anbauplaetze(Steinbruch).is_empty();
    if (1..4).contains(&zahl(Berghuette)) && kein_bruch && w.bauten.iter().all(|b| b.art != Berghuette || b.fertig()) {
        wunsch.insert(0, Berghuette);
    }
    // The same with a forest hut that has no room for the saw.
    if zahl(Saege) == 0 && zahl(Forsthuette) == 1 && w.erlaubt(Saege) && w.anbauplaetze(Saege).is_empty() && w.bauten.iter().all(|b| b.art != Forsthuette || b.fertig()) {
        wunsch.insert(0, Forsthuette);
    }
    // The same with a farm that has no room for a single field.
    if zahl(Acker) == 0 && zahl(Bauernhof) == 1 && w.erlaubt(Acker) && w.anbauplaetze(Acker).is_empty() && w.bauten.iter().all(|b| b.art != Bauernhof || b.fertig()) {
        wunsch.insert(0, Bauernhof);
    }
    // What Wendelin calls urgent comes first.
    if dringend {
        wunsch = vec![if w.anbauplaetze(Holzfaeller).is_empty() { Forsthuette } else { Holzfaeller }];
    }
    // What the rank has just opened comes before one more of the same: a market finds no room later.
    if suche.tuechtig {
        wunsch.sort_by_key(|&a| zahl(a) > 0);
    } else {
        wunsch.sort_by_key(|&a| a != Marktplatz);
    }
    // Boards are what every dealer takes: a second saw before one more of anything.
    let wald_fertig = w.bauten.iter().all(|b| !matches!(b.art, Holzfaeller | Forsthuette | Saege) || b.fertig());
    let bretter = muessig > 0 && zahl(Saege) == 1 && wald_fertig;
    if bretter {
        wunsch.retain(|&a| a != Saege && a != Forsthuette);
        wunsch.insert(0, if w.anbauplaetze(Saege).is_empty() { Forsthuette } else { Saege });
    }
    // Everything waits for trunks and half the village stands about: another hut before anything that needs wood.
    let kahl = muessig > 0 && w.bestand(Ware::Stamm) < 12 && zahl(Holzfaeller) < holz && wald_fertig && !bretter;
    if kahl {
        wunsch.retain(|&a| a != Holzfaeller && a != Forsthuette);
        wunsch.insert(0, if w.anbauplaetze(Holzfaeller).is_empty() { Forsthuette } else { Holzfaeller });
    }
    // Bought cabbage costs what the boats bring for nothing, as long as somebody has time to row.
    let boot = muessig > 0 && tuechtig::knapp(w) && zahl(Fischer) < 1 + leute / 18 && w.bauten.iter().all(|b| !matches!(b.art, Fischer | Uferhaus) || b.fertig());
    if boot {
        wunsch.retain(|&a| a != Fischer && a != Uferhaus);
        wunsch.insert(bretter as usize + kahl as usize, if w.anbauplaetze(Fischer).is_empty() { Uferhaus } else { Fischer });
    }
    // Saving for something big: from the day before market the saw works for the dealers, only another hut is worth its wood.
    if suche.tuechtig && !suche.handel && tuechtig::haelt_inne(w) {
        wunsch.truncate(bretter as usize + kahl as usize + boot as usize);
    }
    // Bought corn is worth nothing without an oven.
    if let Some(i) = wunsch.iter().position(|&a| suche.handel && a == Backstube) {
        wunsch[..=i].rotate_right(1);
    }
    // With enough families for the market, keep a season in store before inviting more.
    let holz = if suche.tuechtig && w.jahreszeit() < 2 { 3 } else { 2 * JAHRESZEIT as usize };
    let winter = w.bauten.iter().map(|b| b.lager.essen() as usize).sum::<usize>() >= h * JAHRESZEIT as usize
        && w.bauten.iter().map(|b| b.lager.waerme() as usize).sum::<usize>() >= h * holz;
    let not = w.haushalte.iter().filter(|h| h.kalt >= 0.3 || h.hunger > 0.).count();
    let zuzug = leute < 60 || winter && not <= if suche.tuechtig { h / 12 } else { 0 };
    if w.erlaubt(Wohnhaus)
        && (zuzug || zahl(Wohnhaus) < h)
        && !(suche.tuechtig && !suche.handel && tuechtig::haelt_inne(w))
        // Many families come by now. One empty house is enough until there is a mill.
        && zahl(Wohnhaus) <= h + if leute > 35 && zahl(Muehle) == 0 && w.erlaubt(Berghuette) { 0 } else { 2 }
        && (zahl(Wohnhaus) < 5 || zahl(Bauernhof) > 0 || !w.bauten.iter().any(|b| b.art == Wohnhaus && !b.fertig()))
    {
        let vorne = zahl(Acker) > 0 && zahl(Muehle) > 0 && zahl(Wohnhaus) < 10 && zahl(Backstube) == 0 && !w.erlaubt(Backstube);
        wunsch.insert(if vorne { 0 } else { wunsch.len().min(1) }, Wohnhaus);
    }
    // What the bread still lacks comes before one more house: Wendelin says so all day. An oven without a wall to lean on wants the craftsmen first.
    let ohne_wand = w.erlaubt(Backstube) && zahl(Handwerkerhaus) == 0 && w.anbauplaetze(Backstube).is_empty();
    if let Some(i) = [Acker, Berghuette, Steinbruch, Muehle, Backstube]
        .into_iter()
        .find(|&a| zahl(a) == 0)
        .map(|a| if a == Backstube && ohne_wand { Handwerkerhaus } else { a })
        .and_then(|a| wunsch.iter().position(|&x| x == a))
    {
        wunsch[..=i].rotate_right(1);
    }
    // The church comes next: nothing else takes the ground that is being cleared for it.
    if suche.tuechtig && w.taler >= Stadtkirche.taler() + tuechtig::ruecklage(w) && w.vorhaben_fertig() > 1 && w.vorhaben().contains(&vorhaben::Vorhaben::Bau(Stadtkirche)) {
        wunsch.retain(|a| a.wehr());
    }
    // When the valley is full, new land.
    let eng = [Wohnhaus, Holzfaeller, Acker].iter().any(|a| suche.vergebens.iter().all(|v| v.contains(a))) && w.bauten.iter().all(|b| b.art != Vorposten || b.fertig());
    let land = suche.tuechtig && leute > 50 && w.bauten.iter().all(|b| b.art != Vorposten || b.fertig());
    if w.erlaubt(Vorposten) && w.tag() > 14 && (zahl(Vorposten) == 0 || eng || land) {
        wunsch.push(Vorposten);
    }
    if let Some(b) = bitte::hauptstrasse(w) {
        if w.befehl(b).is_ok() {
            return;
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
        // The first farm goes where the game lights up a place: good soil around, and room for two fields.
        if art == Bauernhof && !w.bauten.iter().any(|b| b.art == Bauernhof) {
            let mut gut: Vec<(f32, Ort, f32)> = vec![];
            for r in 0..1500 {
                let (a, l) = (r as f32 * 2.399, 6. + (r as f32).sqrt() * 1.9);
                let ort = [mitte[0] + l * a.sin(), mitte[1] + l * a.cos()];
                let dreh = (-ort[0]).atan2(-6. - ort[1]);
                if gut.len() < 12 && gut.iter().all(|g| abstand(g.1, ort) > 11.) && w.pruefe(art, ort, dreh).is_ok() && w.traegt_alle(art, ort, dreh, &[Acker; 2]) {
                    let boden = (0..8).map(|k| k as f32 * 0.785).map(|v| w.garben([ort[0] + 17. * v.sin(), ort[1] + 17. * v.cos()])).sum::<f32>() / 8.;
                    gut.push((boden - l * 0.08, ort, dreh));
                }
            }
            gut.sort_by(|a, b| b.0.total_cmp(&a.0));
            if gut.into_iter().any(|(_, ort, dreh)| w.befehl(Befehl::Bau { art, ort, dreh }).is_ok()) {
                return;
            }
        }
        // By the field first, else anywhere in the village.
        if art == Muehle && runde % 4 < 2 {
            if let Some(b) = w.bauten.iter().find(|b| b.art == Acker) {
                mitte = b.ausgabe(Ware::Korn).unwrap().0;
            }
        }
        if art == Berghuette {
            mitte = w.land.wesen.klippen[0];
        }
        // He looks where the game lights up a place that has room for the quarry too, or for the oven, else wherever the house stands.
        let dazu = if art == Berghuette { Steinbruch } else { Backstube };
        let bruch = art == Berghuette && ohne_bruch || art == Muehle && ohne_muehle || art == Handwerkerhaus && ohne_wand;
        let weit = if suche.tuechtig { 5500 } else { 1500 };
        for r in if bruch { 0..2 * weit } else { runde % 4..weit }.step_by(4) {
            let (streng, r) = (bruch && r < weit, if bruch { r % weit + runde % 4 } else { r });
            let (a, l) = (r as f32 * 2.399, 6. + (r as f32).sqrt() * 1.9);
            let ort = [mitte[0] + l * a.sin(), mitte[1] + l * a.cos()];
            let dreh = if art == Fischer { continue } else { (-ort[0]).atan2(-6. - ort[1]) };
            if bruch
                && (streng || art == Berghuette && kein_bruch)
                && !(w.pruefe(art, ort, dreh).is_ok() && w.taugt(art, ort, dreh, dazu) && (art == Berghuette || w.traegt_alle(art, ort, dreh, &[dazu])))
            {
                continue;
            }
            // The square is large and the sails reach far: whoever turns them in the hand finds room.
            let drehungen = if matches!(art, Marktplatz | Muehle) { 4 } else { 1 };
            if (0..drehungen).any(|k| w.befehl(Befehl::Bau { art, ort, dreh: dreh + k as f32 * 0.3927 }).is_ok()) {
                return;
            }
        }
    }
}
/// Everything a player does besides building.
pub fn regiere(w: &mut Welt, suche: &mut Suche) {
    // Stone goes into the street first, then into walls and castle.
    let strasse = suche.tuechtig && w.rang < wunsch::Rang::Marktflecken && w.hauptstrasse_fest() < 0.8;
    if let Some(b) = bitte::einloesen(w) {
        let _ = w.befehl(b);
    } else if let Some(b) = wehrbau::naechster(w, suche.mauern).filter(|b| !matches!(b, Befehl::Ausbau) || !strasse) {
        let _ = w.befehl(b);
    } else if let Some(b) = tuechtig::naechster(w, if suche.handel { 7 * w.haushalte.len() as i32 } else { 0 }).filter(|_| suche.tuechtig) {
        let _ = w.befehl(b);
    } else {
        spiele(w, suche);
    }
    if !strasse
        && !(suche.tuechtig && tuechtig::haelt_inne(w))
        && w.bauten.iter().any(|b| b.art == Art::Backstube && b.fertig())
        && w.burg_naechstes().is_some_and(|a| a.plan().preis.iter().all(|&(x, n)| w.bestand(x) >= n as u32 / 2))
    {
        let _ = w.befehl(Befehl::Burg);
    }
    // A friend first, then the spears, and the purse only if there are too few of them.
    if !suche.uebergeht && w.fehde().is_some_and(|f| f.pfahl && f.antwort.is_none()) {
        use fehde::Antwort::*;
        let wachen = w.dorf().filter(|m| w.ist_wache(m)).count();
        let wie = if wachen >= 6 { [Hilfe, Standhalten, Suehne] } else { [Hilfe, Suehne, Standhalten] };
        let _ = wie.into_iter().any(|a| w.befehl(Befehl::Fehde(a)).is_ok());
    }
    let (jetzt, frage) = (w.takt as f64 * SCHRITT as f64, w.vorfall_offen().map(|v| v.id));
    if frage.is_some_and(|id| suche.bedacht(id, jetzt)) {
        let k = if suche.tuechtig && tuechtig::herold(w) { 0 } else { [0, 1, 2][w.tag() as usize % 3] };
        let _ = [k, 0, 1].into_iter().any(|k| w.befehl(Befehl::Entscheide(k)).is_ok());
    }
    // Promises only what is likely to come true.
    for b in w.bitten.clone().iter().filter(|b| b.stand == wunsch::Stand::Offen && suche.bedacht(b.id, jetzt)) {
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
    let knapp = essen < w.haushalte.len() as u32 * if suche.handel { 1 } else { 3 };
    let mager = suche.handel && (handel::mager(w) || handel::spart(w));
    let spart = if suche.tuechtig { tuechtig::ruecklage(w) } else { 0 };
    // Who keeps house well buys bread for the week, not for the shelf, and iron, salt and cloth in small lots while he saves for something.
    let haelt_haus = suche.tuechtig && !suche.handel;
    let (knapp, wenig) = if haelt_haus { (tuechtig::knapp(w), 4) } else { (knapp, u32::MAX) };
    let spart_auf = if haelt_haus || suche.hoert && !w.plaene.gesagt.is_empty() { tuechtig::spart_auf(w) } else { 0 };
    // No iron without a smith, no salt without somebody to salt.
    let wozu = |w: &Welt, x: Ware| {
        !haelt_haus
            || match x {
                Ware::Eisen => w.hat(Art::Schmiede) && w.bestand(Ware::Werkzeug) < 10,
                Ware::Salz => w.hat(Art::Salzerei),
                _ => true,
            }
    };
    for h in w.haendler.clone() {
        for x in [Ware::Kohl, Ware::Mehl, Ware::Korn, Ware::Werkzeug, Ware::Eisen, Ware::Salz, Ware::Tuch] {
            let not = matches!(x, Ware::Kohl | Ware::Mehl | Ware::Korn) && knapp || x == Ware::Werkzeug && w.bestand(x) == 0;
            if not
                || w.taler > 25 + spart + if x == Ware::Tuch || x == Ware::Salz || x == Ware::Eisen && w.bestand(Ware::Werkzeug) > 3 { spart_auf } else { 0 }
                    && !mager
                    && wozu(w, x)
                    && w.bestand(x) < w.ziel(x).min(wenig)
                    && !matches!(x, Ware::Kohl | Ware::Mehl | Ware::Werkzeug)
            {
                let _ = w.befehl(Befehl::Kaufe { haendler: h.id, ware: x, menge: 1 });
            }
        }
    }
    // Before the first market there is no reason to stock a whole wagon for sale.
    if w.tag() < 4 {
        return;
    }
    if suche.handel {
        handel::treibe(w);
    } else if suche.tuechtig {
        tuechtig::verkaufe(w);
    }
    if !haelt_haus && w.bestand(Ware::Stamm) > 2 * w.ziel(Ware::Stamm) && w.kerben[Ware::Stamm as usize].is_none() {
        w.befehl(Befehl::Kerbe(Ware::Stamm, Some(w.ziel(Ware::Stamm) as u16))).unwrap();
    }
    // A woodcutter without a tree is shown another wood.
    if suche.tuechtig {
        for b in w.bauten.iter().filter(|b| b.art == Art::Holzfaeller && b.fertig()).map(|b| b.id).collect::<Vec<_>>() {
            if let Some(o) = w.anderer_wald(b) {
                let _ = w.befehl(Befehl::Revier(b, o));
            }
        }
    }
    // The hut he has warned about goes to the front of the row.
    if let Some(not::Vorsorge::Zuerst(b)) = w.vorsorge().filter(|_| suche.hacker.is_some_and(|h| h.1)) {
        w.befehl(Befehl::Zuerst(b)).unwrap();
    }
    let warnt = suche.hacker.is_some_and(|h| h.1) && w.jahresgang() > 0.375;
    if let Some(not::Vorsorge::Hand(b)) = w.vorsorge().filter(|_| warnt) {
        let frei = w
            .dorf()
            .find(|m| m.tauglich() && m.arbeit.is_none())
            .or_else(|| w.dorf().find(|m| m.tauglich() && w.bauten.iter().any(|b| Some(b.id) == m.arbeit && b.art == Art::Saege)));
        if let Some(m) = frei.map(|m| m.id) {
            let _ = w.befehl(Befehl::Umsetzen { mensch: m, bau: Some(b) });
        }
    }
    for (x, n) in [
        (Ware::Bretter, 12),
        (
            Ware::Brennholz,
            if suche.handel {
                6
            } else if suche.tuechtig {
                1
            } else {
                2
            } * w.haushalte.len() as u16,
        ),
        (Ware::Wolle, 0),
        (
            Ware::Bier,
            if suche.handel {
                6
            } else if haelt_haus {
                8
            } else {
                20
            },
        ),
    ] {
        if !(warnt && x == Ware::Brennholz) && w.kerben[x as usize] != Some(n) {
            w.befehl(Befehl::Kerbe(x, Some(n))).unwrap();
        }
    }
}
