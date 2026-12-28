//! The first hour. The village teaches, not he: only when something has lain there for minutes does he say what he sees,
//! once and never as an order. Whoever asks him gets the same words at once.
use super::*;
use regeln::einleitung::Lehre;

/// What the present step is about. It goes before advice, but not before a robber or a fire.
pub(super) fn lehre(welt: &Welt) -> Option<Rat> {
    let l = welt.lehre()?;
    let r = |warum: Zeichen, was: Zeichen, tu: Wunsch| Rat { text: beobachtet(welt, l), warum, was, art: None, tu, eilt: false };
    let bau = |a: Art| Rat { text: beobachtet(welt, l), ..neubau(a, false) };
    // Whoever is meant one can look at.
    let wer = welt.gemeint().first().and_then(|g| g.mensch).map_or(Wunsch::Rat, |id| Wunsch::Wahl(Wahl::Mensch(id)));
    let hin = welt.gemeint().first().map_or(Wunsch::Rat, |g| Wunsch::Hin(g.ort));
    let gibt = |a: Art| welt.gemeint().iter().any(|g| g.art == Some(a));
    Some(match l {
        Lehre::Feuer => r(warenbild(Ware::Brennholz), ("grund", "warm".into()), Wunsch::Tu(Befehl::Anzuenden)),
        Lehre::Holz => bau(Art::Forsthuette),
        Lehre::Essen | Lehre::Zweites => bau(if gibt(Art::Uferhaus) { Art::Uferhaus } else { Art::Bauernhof }),
        Lehre::Haus => bau(Art::Wohnhaus),
        Lehre::Vergabe => r(("knopf", "frage".into()), hausbild(Art::Wohnhaus), wer),
        Lehre::Dach => r(("grund", "keindach".into()), ("grund", "wort".into()), wer),
        Lehre::Burgplatz => r(("rang", schluessel(regeln::wunsch::Rang::Dorf.name())), hausbild(Art::Burg), Wunsch::Tu(Befehl::Burg)),
        Lehre::Dieb => r(("knopf", "dieb".into()), ("knopf", "ja".into()), wer),
        Lehre::Stein => bau(Art::Berghuette),
        Lehre::Saat => bau(Art::Acker),
        Lehre::Tausch => r(("knopf", "markt".into()), ("knopf", "frage".into()), wer),
        Lehre::Turm => r(("knopf", "suche".into()), hausbild(Art::Burg), hin),
        Lehre::Bote => r(("knopf", "frage".into()), ("ware", "taler".into()), wer),
        Lehre::Steuer => r(("ware", "taler".into()), ("knopf", "markt".into()), Wunsch::Rat),
        Lehre::Winter => r(("zeit", "winter".into()), ("grund", "vollesregal".into()), Wunsch::Rat),
    })
}
/// What he sees, in at most two short sentences.
fn beobachtet(welt: &Welt, l: Lehre) -> String {
    let gibt = |a: Art| welt.gemeint().iter().any(|g| g.art == Some(a));
    let name = |k: usize| welt.gemeint().get(k).and_then(|g| g.mensch).and_then(|id| welt.wer(id)).map(|m| m.name.clone());
    match l {
        Lehre::Feuer => "Willkommen, Herrschaft! Das Holz liegt schon bereit, alle warten nur noch auf das Feuer.".into(),
        Lehre::Holz => "Am Waldrand stehen lauter gerade Stämme. Eine Forsthütte hätte dort viel zu tun.".into(),
        Lehre::Essen if gibt(Art::Uferhaus) && gibt(Art::Bauernhof) => "Die einen reden vom Fischen, die anderen vom Säen. Beides würde uns satt machen.".into(),
        Lehre::Essen => "Auf dem Karren liegt noch Kohl für ein paar Tage. Danach brauchen wir etwas Eigenes.".into(),
        Lehre::Haus => "Die Bretter auf dem Karren reichen genau für ein Haus. Heute Nacht wäre es darin schön warm.".into(),
        Lehre::Vergabe => match (name(0), name(1)) {
            (Some(a), Some(b)) => format!("{a} und {b} haben beide schon nach dem neuen Haus gefragt. Es reicht aber nur für eine Familie."),
            _ => "Zwei Familien haben schon nach dem neuen Haus gefragt. Es reicht aber nur für eine.".into(),
        },
        Lehre::Dach => match name(0) {
            Some(n) => format!("{n} wartet noch am Feuer und schaut zu Euch herüber. Es geht um ein eigenes Dach."),
            None => "Am Feuer wartet jemand und schaut zu Euch herüber. Es geht um ein eigenes Dach.".into(),
        },
        Lehre::Burgplatz => "Hinter dem Lager ist der schönste Platz im Tal noch frei. Dort könnte einmal unsere Burg stehen.".into(),
        Lehre::Dieb => "Am Karren raschelt es, und von uns ist es keiner.".into(),
        Lehre::Stein => "Holz haben wir, aber für die Burg fehlt uns der Stein. Am Hang schaut der blanke Fels heraus.".into(),
        Lehre::Zweites if gibt(Art::Uferhaus) => "Am Ufer springen die Fische. Bis jetzt fängt sie nur keiner.".into(),
        Lehre::Zweites => "Der Boden vor dem Lager ist gut. Dort könnte ein Hof stehen.".into(),
        Lehre::Saat => "Der Hof steht, aber um ihn herum wächst nur Gras. Noch ist Zeit zum Säen.".into(),
        Lehre::Tausch => "Der fremde Händler steht immer noch bei uns am Feuer. Umsonst ist er sicher nicht gekommen.".into(),
        Lehre::Turm => "Vom neuen Turm aus sieht man weit übers Tal hinaus. Am Horizont steigt Rauch auf, der nicht von uns ist.".into(),
        Lehre::Bote => "Der Bote vom Nachbarn wartet noch auf eine Antwort.".into(),
        Lehre::Steuer => "Auf dem Markt wird jetzt gehandelt. Wie viel davon in die Kasse kommt, bestimmt Ihr.".into(),
        Lehre::Winter => {
            let n = regeln::kalender::naechster(welt.tag(), regeln::kalender::WINTER) - welt.tag();
            format!("In {n} Tagen fällt der erste Schnee. Dann braucht jeder Ofen Holz, und auf den Äckern wächst nichts mehr.")
        }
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
