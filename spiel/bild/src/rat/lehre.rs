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
        Lehre::Tempo => r(("knopf", "tempo1".into()), ("knopf", "tempo15".into()), Wunsch::Tempo(2.)),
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
        Lehre::Feuer => "Seid willkommen, Herrschaft! Das Holz ist schon geschichtet, nun warten alle nur noch aufs Feuer.".into(),
        Lehre::Holz => "Am Waldrand steht gar prächtiges Holz, gerade wie die Kerzen. Eine Forsthütte täte dort gut.".into(),
        Lehre::Essen if gibt(Art::Uferhaus) && gibt(Art::Bauernhof) => "Die einen reden vom Fischen, die andern vom Säen. Satt würden wir wohl von beidem.".into(),
        Lehre::Essen => "Der Kohl auf dem Karren reicht noch ein paar Tage. Danach müssen wir uns selbst ernähren.".into(),
        Lehre::Haus => "Die Balken für unser erstes Haus haben wir schon zugeschnitten. Wo sollen wir sie hintragen?".into(),
        Lehre::Tempo => "Wenn Euch das Zuschauen zu lang wird, könnt Ihr oben rechts die Zeit schneller laufen lassen.".into(),
        Lehre::Vergabe => match (name(0), name(1)) {
            (Some(a), Some(b)) => format!("{a} und {b} haben mich beide schon nach dem neuen Haus gefragt. Aber so viele Bretter gibt es nicht …"),
            _ => "Zwei Familien haben mich nach dem neuen Haus gefragt. Dabei ist nur Platz für eine.".into(),
        },
        Lehre::Dach => match name(0) {
            Some(n) => format!("{n} wartet noch am Feuer auf Euch und hätt so gern ein eigenes Dach überm Kopf."),
            None => "Am Feuer sitzt jemand und schaut immerzu zu Euch herüber. Hat der einen Dachschaden?".into(),
        },
        Lehre::Burgplatz => "Der schönste Fleck im ganzen Tal liegt gleich hinter dem Lager. Dort könnt einmal Eure Burg stehen.".into(),
        Lehre::Dieb => "Am Karren raschelt es, und von den Unsern ist es keiner.".into(),
        Lehre::Stein => "Holz haben wir, doch für die Burg fehlt uns der Stein. Schaut, am Hang drüben schaut der blanke Fels heraus.".into(),
        Lehre::Zweites if gibt(Art::Uferhaus) => "Am Ufer springen die Fische, dass es eine Freude ist. Nur fangen tut sie keiner.".into(),
        Lehre::Zweites => "Seht nur die gute Erde vorm Lager! Da wär der rechte Platz für einen Bauernhof.".into(),
        Lehre::Saat => "Der Hof steht, doch ringsum wächst nur Gras. Noch steht der Mond gut zum Säen.".into(),
        Lehre::Tausch => "Der fremde Händler steht noch immer bei uns am Feuer. Nur zum Wärmen ist der gewiss nicht gekommen.".into(),
        Lehre::Turm => "Vom neuen Turm sieht man weit übers Tal. Fern hinter den Hügeln steigt Rauch auf. Schauen wir es uns doch mal von Nahem an.".into(),
        Lehre::Bote => "Ein Bote wartet noch auf Eure Antwort!".into(),
        Lehre::Steuer => "Auf dem Markt wird nun gehandelt. Wie viel davon in Eure Truhe kommt, bestimmt Ihr.".into(),
        Lehre::Winter => {
            let n = regeln::kalender::naechster(welt.tag(), regeln::kalender::WINTER) - welt.tag();
            format!("In {n} Tagen fällt der erste Schnee. Dann braucht jeder Ofen sein Holz, und auf den Äckern wächst nichts mehr.")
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
        text: heute(welt, &["Der Stein reicht für den Anfang. Wollen wir den Grundstein zur Burg legen?", "Bauen wir endlich die Burg, Herrschaft? Mir regnet’s ins Zelt."]),
        warum: ("rang", schluessel(regeln::wunsch::Rang::Dorf.name())),
        was: hausbild(Art::Burg),
        art: None,
        tu: Wunsch::Tu(Befehl::Burg),
        eilt: false,
    })
}
