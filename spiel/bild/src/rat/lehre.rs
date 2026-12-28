//! The first evening, morning and roof: what he says to somebody who has just arrived. One short sentence each.
use super::*;
use regeln::einleitung::Lehre;

/// What he is teaching right now. It goes before advice, but not before a robber or a fire.
pub(super) fn lehre(welt: &Welt) -> Option<Rat> {
    let r = |text: &str, warum: Zeichen, was: Zeichen, tu: Wunsch| Some(Rat { text: text.into(), warum, was, art: None, tu, eilt: false });
    let gestellt = |a: Art| welt.bauten.iter().any(|b| b.art == a);
    match welt.lehre()? {
        Lehre::Feuer => r("Willkommen, Herrschaft! Zündet uns ein Feuer an.", warenbild(Ware::Brennholz), ("grund", "warm".into()), Wunsch::Tu(Befehl::Anzuenden)),
        Lehre::Forst if !gestellt(Art::Forsthuette) => Some(Rat { text: "Wir brauchen Holz. Stellt die Forsthütte hin.".into(), ..neubau(Art::Forsthuette, false) }),
        Lehre::Forst => r("Schaut, sie tragen das Holz vom Karren.", warenbild(Ware::Stamm), hausbild(Art::Forsthuette), Wunsch::Rat),
        Lehre::Posten => r("Einer nimmt die Axt. Ganz von allein.", hausbild(Art::Holzfaeller), ("knopf", "leute".into()), Wunsch::Rat),
        Lehre::Haus => Some(Rat { text: "Jetzt ein Haus: vier Stämme, sechs Bretter.".into(), ..neubau(Art::Wohnhaus, false) }),
        Lehre::Abend => r("Feierabend. Nachts baut bei uns keiner.", ("zeit", "sonnenuhr".into()), ("lage", "feierabend".into()), Wunsch::Rat),
        Lehre::Vorrat => r("Abendessen! Der Vorrat wird kleiner.", ("grund", "satt".into()), warenbild(Ware::Kohl), Wunsch::Blatt(Some(Blatt::Regal))),
        Lehre::Winter => {
            let n = 3 * regeln::JAHRESZEIT - (welt.tag() % (4 * regeln::JAHRESZEIT)).min(3 * regeln::JAHRESZEIT);
            r(&format!("In {n} Tagen schneit es. Bis dahin: Vorräte!"), ("zeit", "winter".into()), ("grund", "vollesregal".into()), Wunsch::Rat)
        }
        Lehre::Einzug => r("Rauch aus dem Kamin! Ab jetzt rate ich nur.", hausbild(Art::Wohnhaus), ("grund", "dach".into()), Wunsch::Rat),
    }
}
/// The first great building: as soon as there is enough stone to begin, and again when nothing else keeps us from being a village.
pub(super) fn burg(welt: &Welt) -> Option<Rat> {
    if welt.burg_naechstes() != Some(Art::Burg) {
        return None;
    }
    let preis = Art::Burg.plan().preis;
    preis.iter().all(|&(w, n)| 2 * welt.bestand(w) >= n as u32).then(|| Rat {
        text: heute(welt, &["Der Stein reicht für den Anfang. Jetzt bauen wir die Burg!", "Zeit für eine Burg, Herrschaft. In mein Zelt regnet es."]),
        warum: ("rang", schluessel(regeln::wunsch::Rang::Dorf.name())),
        was: hausbild(Art::Burg),
        art: None,
        tu: Wunsch::Tu(Befehl::Burg),
        eilt: false,
    })
}
