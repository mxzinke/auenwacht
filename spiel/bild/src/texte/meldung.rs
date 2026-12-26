//! What the board tells: raids, births, finds, and what the neighbours whisper.
use super::*;

/// What the steward says when something happens for the first time that one should not miss.
pub fn moment(w: &regeln::welt::Was) -> Option<&'static str> {
    use regeln::{welt::Was, wunsch::Rang::*};
    Some(match w {
        Was::Rang(Hofdorf) => "Herrschaft! Wir sind jetzt ein Hofdorf. Ich hab mir schon ein neues Schild für meine Tür gemalt.",
        Was::Rang(Dorf) => "Ein richtiges Dorf! Meine Mutter hat immer gesagt, aus mir wird nichts. Aus dem Dorf schon.",
        Was::Rang(_) => "Schon wieder größer! Bald kenn ich die Leute nicht mehr. Es hat auch Vorteile.",
        Was::Ernte(..) => "Das Korn ist reif! Unser erstes. Ich hab schon mal reingebissen. Man muss es wohl erst mahlen.",
        _ => return None,
    })
}
/// What the robbers have got: only what there is, never nought pieces.
fn beute(n: impl Into<i64>, taler: impl Into<i64>) -> String {
    match (n.into(), taler.into()) {
        (n, ..=0) => format!("{n} Stück"),
        (0, t) => format!("{t} Taler"),
        (n, t) => format!("{n} Stück und {t} Taler"),
    }
}
/// Who has seen them go, and what there is to say about it.
pub(super) fn umgekehrt(n: u16, warum: regeln::raub::Umkehr, wer: &str, zeit: f64) -> String {
    use regeln::raub::Umkehr::*;
    let saetze: &[&str] = match warum {
        Mauer => &[
            "Einer hat ans Tor geklopft. Ich hab gesagt, es ist keiner da.",
            "Sie wollten über die Mauer. Dann hat einer gefragt, wer zuerst geht.",
            "Einer hat gedrückt, wo ziehen steht. Dann sind sie heim.",
            "Der Lange hat sich dagegen gelehnt. Die Mauer hat gewonnen.",
        ],
        Wache => &["Ich hab nur geniest. Da sind sie gerannt.", "Ich hab den Spieß gehoben. Er war mir bloß im Weg.", "Ich hab Buh gesagt. Mehr war nicht geplant."],
        Gabeln => &["Mist fahr ich jeden Tag. Der hier ist selber gelaufen.", "Sie haben an der Gabel gerochen. Dann hatten sie es eilig."],
        Hell => &[
            "Ich hab gewinkt. Da haben sie gemerkt, dass man sie sieht.",
            "Räuber am hellen Tag! Einer hat sich hinter seinem Hut versteckt.",
            "Sie haben die Nacht gesucht. Ich hab gesagt, die kommt später.",
        ],
    };
    let wort = if n == 1 { "Einer kehrt um".into() } else { format!("{n} kehren um") };
    format!("{wort}. {wer}: „{}“", fassung((zeit / 60.) as u64, saetze))
}
pub fn grund(g: Grund) -> &'static str {
    match g {
        Grund::Satt => "Satt",
        Grund::Hunger => "Hunger",
        Grund::Warm => "Warme Stube",
        Grund::Kalt => "Friert",
        Grund::Dach => "Eigenes Dach",
        Grund::KeinDach => "Schläft in der Halle",
        Grund::Abwechslung => "Immer etwas anderes im Topf",
        Grund::Eintoenig => "Schon wieder dasselbe",
        Grund::Bier => "Bier",
        Grund::KeinBier => "Kein Bier",
        Grund::KeinSold => "Wartet auf den Sold",
        Grund::Tuch => "Neues Gewand",
        Grund::KeinTuch => "Löcher im Rock",
        Grund::Wort => "Du hast Wort gehalten",
        Grund::Wortbruch => "Du hast dein Wort gebrochen",
        Grund::Abgewiesen => "Am Burgtor weggeschickt",
        Grund::Fest => "Es wurde gefeiert",
        Grund::Trauer => "Trauert",
        Grund::Angst => "Angst vor Räubern",
        Grund::Stolz => "Die Räuber gingen leer aus",
        Grund::Sicher => "Kein Dieb kommt durch",
        Grund::Zank => "Streit mit den Nachbarn",
        Grund::Dank => "Du hast geholfen",
        Grund::Groll => "Nimmt dir etwas übel",
        Grund::Matsch => "Matsch vor der Tür",
        Grund::Strasse => "Trockene Füße",
        Grund::Schoen => "Unser Dorf kann sich sehen lassen",
        Grund::Allein => "Vom Herrn hört man nichts",
    }
}
/// What a guest whispers over the mug.
pub fn klatsch(welt: &Welt, k: &Klatsch) -> String {
    let familie = |id: u32| welt.haushalt(id).map_or("Irgendwer".to_string(), |h| h.name.clone());
    let nr = welt.tag() as usize;
    match k {
        Klatsch::Ader(i) => {
            let a = &welt.adern[*i as usize];
            let ort = welt.gebiet_name(a.ort);
            let was = a.was.name();
            [
                format!("Mein Schwager ist bei {ort} in ein Loch gefallen. Unten lag {was}. Er liegt auch noch da. Nein, Spaß."),
                format!("Die Ziege vom Müller leckt bei {ort} am Fels. Ziegen lecken nur an {was}. Weiß jeder."),
            ][nr % 2]
                .clone()
        }
        Klatsch::Markt(g, w, tag) => {
            let wann = match tag.saturating_sub(welt.tag()) {
                0 => "heute".to_string(),
                1 => "morgen".to_string(),
                n => format!("in {n} Tagen"),
            };
            let w = w.name();
            [
                format!("{} kommt {wann} und sucht {w}. Deswegen sind schon Tränen geflossen.", g.name()),
                format!("{w}! {} träumt davon, sagt der Ochse. Beide kommen {wann}.", g.name()),
            ][nr % 2]
                .clone()
        }
        Klatsch::Raeuber(..) => {
            ["Im Wald brennt Licht. Und es riecht nach Füßen. Nach vielen Füßen.", "Einer fragte nach dem Weg zum Lager. Den Sack hielt er schon auf."][nr % 2].into()
        }
        Klatsch::Dieb => {
            ["Einer hat heut zwei Stunden unser Lager angeschaut. So schön ist es nicht.", "Heute Nacht schleicht wer. Wer ihn sieht, schreit. Ich nicht, ich bin heiser."][nr % 2]
                .into()
        }
        Klatsch::Zank(a, b, was) => {
            let (a, b) = (familie(*a), familie(*b));
            let (as_, bs) = (geschichten::wessen(&a), geschichten::wessen(&b));
            match was {
                0 => format!("{as_} Ziege hat {bs} Hose gefressen. Es steckte noch einer drin."),
                1 => format!("{b} hat {as_} Kelle geliehen. Zu Ostern. Vor drei Jahren."),
                2 => format!("{a} sagt, {bs} Gockel kräht mit Absicht."),
                3 => format!("{b} hat gesagt, {as_} Suppe wäre ein gutes Dichtmittel."),
                4 => format!("{a} und {b} streiten um einen Zaun. Er steht auf keinem der beiden Grundstücke."),
                _ => format!("{as_} Kind hat {bs} Hund blau angemalt. Dem Hund gefällt es."),
            }
        }
    }
}
/// What hangs before the castle, in his own words. Spelling mistakes have been put right.
pub fn fehdebrief(f: &regeln::fehde::Fehde) -> &'static str {
    match (f.herr as u8, f.neid) {
        (0, false) => "„Ihr habt mich dreimal nicht gegrüßt. Ich habe mitgezählt. Zahlt, oder ich komme!“",
        (0, true) => "„Eure Straße ist gerader als meine. Das ist Absicht. Zahlt, oder ich komme!“",
        (1, false) => "„So redet man nicht mit mir. Auch nicht, wenn ich nicht da bin. Zahlt, oder ich schicke Hilde.“",
        (1, true) => "„Meine Gäste reden nur noch von eurem Markt. Bei meinem Kuchen! Zahlt, oder ich schicke Hilde.“",
        (_, false) => "„Wir vergeben euch. Das kostet aber. Sonst kommen wir und vergeben euch persönlich.“",
        (_, true) => "„Neid ist eine Sünde, und ihr seid schuld daran. Zahlt, oder wir kommen beten. Laut.“",
    }
}
/// How it went, and what is not in our store: only with nothing at their fire is nothing missing.
fn raubbilanz(tot: u16, fort: u16, am_tag: bool, (stueck, taler): (u16, i32)) -> String {
    let was = if am_tag { "Überfall überstanden" } else { "Nacht überstanden" };
    let teile: Vec<String> = [(stueck as i32, "Stück"), (taler, "Taler")].into_iter().filter(|x| x.0 > 0).map(|(n, w)| format!("{n} {w}")).collect();
    if !teile.is_empty() {
        return format!("{was}. {} {} noch im Wald", teile.join(" und "), if stueck as i32 + taler == 1 { "liegt" } else { "liegen" });
    }
    match (tot, fort) {
        (0, 1) => format!("{was}: einer umgekehrt, nichts fehlt"),
        (0, f) => format!("{was}: {f} umgekehrt, nichts fehlt"),
        (1, 0) => format!("{was}: einer erschlagen, nichts fehlt"),
        (n, 0) => format!("{was}: alle {n} erschlagen, nichts fehlt"),
        (n, f) => format!("{was}: {n} erschlagen, {f} gerannt, nichts fehlt"),
    }
}
/// Picture, words, and whether it is bad news.
pub fn meldung(m: &regeln::welt::Meldung, ort: &str) -> Option<(&'static str, String, String, bool)> {
    let s = crate::tafel::schluessel;
    // All parts of the castle share one picture.
    let hausbild = |a: Art| if a.burgteil() { "burg".to_string() } else { s(a.name()) };
    let gut = |o, b: &str, t: String| Some((o, b.to_string(), t, false));
    let schlecht = |o, b: &str, t: String| Some((o, b.to_string(), t, true));
    match &m.was {
        Was::Fertig(a) => gut("bau", &hausbild(*a), format!("{} fertig", a.name())),
        Was::Zuzug(n, k) => gut("grund", "dach", format!("Familie {n} zieht ein ({k})")),
        Was::Umzug(n) => gut("grund", "dach", format!("{n}: raus aus der Halle")),
        Was::Wegzug(n) => schlecht("grund", "koffer", format!("Familie {n} ist fort")),
        Was::Koffer(n) => schlecht("grund", "koffer", format!("Familie {n} packt")),
        Was::Krank(n) => schlecht("grund", "krank", format!("{n} ist krank")),
        Was::Tot(n, Tod::Alter) => gut("grund", "trauer", format!("{n} ist im Schlaf gestorben. Ein langes Leben")),
        Was::Wiege(n) => gut("grund", "wiege", format!("Bei {n} wird eine Wiege gebaut")),
        Was::Geboren(k, n) => gut("grund", "wiege", format!("{k} ist da! Familie {n} schläft vorerst nicht")),
        Was::Laeuft(k) => gut("grund", "wiege", format!("{k} läuft. Drei Schritte, dann der Boden")),
        Was::Erwachsen(n, 0) => gut("knopf", "leute", format!("{n} ist jetzt groß und hilft ab heute mit")),
        Was::Erwachsen(n, k) => gut("knopf", "leute", format!("{n} und {k} mehr sind jetzt groß und helfen ab heute mit")),
        Was::Gaense => schlecht("grund", "eiszapfen", "Die Gänse ziehen früh. Und die Zwiebeln haben sieben Häute".into()),
        Was::Woelfe => schlecht("grund", "eiszapfen", "Heute Nacht hat der Wald geheult. Die Spuren gehen einmal ums Haus".into()),
        Was::Muede(n) => gut("grund", "trauer", format!("{n} ist alt und müde und geht noch einmal durchs Dorf")),
        Was::Tot(n, t) => schlecht(
            "grund",
            "trauer",
            format!(
                "{n} ist {}",
                match t {
                    Tod::Hunger => "verhungert",
                    Tod::Kaelte => "erfroren",
                    Tod::Kampf => "gefallen",
                    Tod::Alter => "gestorben",
                }
            ),
        ),
        Was::Mangel(Ware::Brennholz, n) => {
            schlecht("grund", "eiszapfen", if *n == 1 { "In einem Haus ist der Ofen aus".into() } else { format!("In {n} Häusern ist der Ofen aus") })
        }
        Was::Mangel(_, n) => schlecht("grund", "hunger", if *n == 1 { "In einem Haus blieb der Topf leer".into() } else { format!("In {n} Häusern blieb der Topf leer") }),
        Was::Bleibt(n) => gut("grund", "dach", format!("Familie {n} packt wieder aus")),
        Was::BruederLeer => gut("grund", "trauer", "Zwei Brüder vom Kloster kommen helfen. Brot haben sie selbst keins mehr".into()),
        Was::Brueder => gut("grund", "trauer", "Zwei Brüder vom Kloster kommen helfen, mit Brot und Holz".into()),
        Was::Muhme(n, 1) => gut("knopf", "leute", format!("{n} kommt das Kind holen")),
        Was::Muhme(n, k) => gut("knopf", "leute", format!("{n} kommt die {k} Kinder holen")),
        Was::Bitte(n) => gut("knopf", "wunsch", format!("{n} hat {}eine Bitte", if m.nr > 0 { "wieder " } else { "" })),
        Was::Gehalten(n) => gut("grund", "wort", format!("Wort gehalten! {n} dankt dir")),
        Was::Gebrochen(n) => schlecht("grund", "wortbruch", format!("{n} ist enttäuscht")),
        Was::Rang(r) => gut("rang", &s(r.name()), format!("{ort} ist jetzt {}!", rangwort(*r))),
        Was::Haendler(n) => gut("knopf", "markt", format!("{n} kommt")),
        Was::HaendlerWeg(_) => None,
        Was::Lohn(n, t) => gut("ware", "taler", format!("{n} hält Wort und Beutel auf: +{t}")),
        Was::Verkauf(x, n, t) => gut("ware", &s(x.name()), format!("−{n}  +{t} Taler")),
        Was::Ernte(x, n) => gut("ware", &s(x.name()), format!("{n} {} reif", x.name())),
        Was::Raeuber(n) => schlecht("knopf", "wache", if *n == 1 { "Ein Räuber!".into() } else { format!("{n} Räuber!") }),
        Was::Leiter(n) => schlecht("knopf", "wache", format!("{n} davon mit einer Leiter!")),
        Was::Ueberstanden(n, fort) => gut("knopf", "wache", raubbilanz(*n, *fort, false, (0, 0))),
        Was::Bilanz { tot, fort, am_tag, im_wald } => Some(("knopf", "wache".into(), raubbilanz(*tot, *fort, *am_tag, *im_wald), *im_wald != (0, 0))),
        Was::Schleicher => schlecht("knopf", "dieb", "Der Hund knurrt. Da schleicht einer!".into()),
        Was::Diebstahl(x, n) => schlecht("ware", &s(x.name()), format!("{n} gestohlen")),
        Was::Erwischt(n, t) => gut("knopf", "dieb", format!("{n} am Kragen! +{t} Taler")),
        Was::Entwischt(n) => gut("knopf", "dieb", format!("{n} rennt mit leeren Händen")),
        // He reads it himself.
        Was::Jahr(_) => return None,
        Was::Fehde(h, k) => {
            use regeln::fehde::Kunde as K;
            let wappen = crate::tafel::WAPPEN[*h as usize];
            let haupt = regeln::fehde::HAUPTLEUTE[*h as usize];
            match k {
                K::Brief => schlecht("grund", wappen, format!("{} schreibt uns. Der Brief kommt mit Pfahl", h.name())),
                K::Helfer => gut("grund", wappen, format!("Fünf Leute von {} sind da. Sie fragen nach dem Essen", h.name())),
                K::Hungrig => schlecht("grund", "hunger", format!("Die Leute von {} haben nichts zu essen. Sie schauen schon das Schwein an", h.name())),
                K::Lager(n) => schlecht("grund", wappen, format!("{haupt} lagert mit {n} Leuten vor dem Tor")),
                K::Sturm => schlecht("grund", wappen, format!("{haupt} ruft: Drauf! Und bleibt sitzen")),
                K::Sieg => gut("grund", wappen, format!("Gewonnen! {haupt} hat sich ergeben. Dem Ersten, der kam")),
                K::Besiegt => schlecht("grund", wappen, format!("Verloren. {haupt} stellt sein Banner vor unsere Burg")),
                K::Loesegeld(n) => gut("ware", "taler", format!("{n} Taler für {haupt}. Gefegt hat er umsonst")),
                K::Suehne(n) => gut("ware", "taler", format!("{n} Taler gehen hinaus. Die Truhe wollen wir zurück")),
                K::Friede => gut("knopf", "fest", format!("Friede mit {}! Heute Abend wird angestoßen", h.name())),
            }
        }
        Was::Sieg(_) => gut("knopf", "wache", "Die Räuber sind weg".into()),
        Was::Verwundet(n) => schlecht("grund", "krank", format!("{n} hinkt heim")),
        Was::Truhe(n) => schlecht("ware", "taler", format!("An der Truhe! −{n} Taler")),
        Was::Geraubt(n, t) => schlecht("knopf", "dieb", format!("Rauch im Wald: da liegen {} von uns", beute(*n, *t))),
        Was::Abgeblasen => schlecht("knopf", "dieb", "Die Verfolger sind umgekehrt. Der Rauch steht noch im Wald".into()),
        Was::Zurueck(n, t) => gut("bau", "lager", format!("Wieder unser: {}", beute(*n, *t))),
        Was::Verloren(n, t) => schlecht("knopf", "dieb", format!("Über alle Berge: {}", beute(*n, *t))),
        Was::Brand(a) => schlecht("bau", &s(a.name()), format!("{} brennt!", a.name())),
        Was::Heil(a) => gut("bau", &s(a.name()), format!("{} wieder heil", a.name())),
        Was::Beute(n) => gut("ware", "taler", format!("Im Gras gefunden: +{n} Taler")),
        Was::Feuerschein(n) => schlecht("knopf", "klatsch", format!("{n} hat im Wald Feuer gesehen")),
        Was::Abschied(namen) => schlecht("grund", "trauer", format!("Am Grab: {}. Heute Nacht für uns gefallen", namen_kurz(namen))),
        Was::Hehlerware(n) => gut("bau", "lager", format!("Im Räubernest liegt, was uns fehlte: {n} {}", if *n == 1 { "Last" } else { "Lasten" })),
        Was::Meister(i, was) => {
            let n = regeln::meister::MEISTER[*i as usize % 3].0;
            let kopf = meisterbild(*i);
            match was {
                0 => gut("gesicht", &kopf, format!("{n} ist da und weiß alles besser")),
                1 => gut("gesicht", &kopf, format!("{n}: {}", schmuckname(*i))),
                2 => gut("gesicht", &kopf, format!("{n} zieht weiter")),
                _ => schlecht("gesicht", &kopf, format!("Kein Lohn. {n} geht, das Dach bleibt kahl")),
            }
        }
        Was::Vieh(n, 4) => {
            gut("gesicht", "kalb", format!("{} verkauft. +{} Taler", if *n == 1 { "Ein Kalb".into() } else { format!("{n} Kälber") }, *n as i32 * regeln::bulle::KALB))
        }
        Was::Vieh(i, was) => {
            let n = regeln::bulle::NAMEN[*i as usize % regeln::bulle::NAMEN.len()];
            match was {
                0 => gut("gesicht", "bulle", format!("{n} ist da. Das Gras gehört jetzt ihm")),
                1 => schlecht("gesicht", "bulle", format!("{n} geht spazieren")),
                2 => gut("gesicht", "bulle", format!("{n} ist wieder da. Er bereut nichts")),
                _ => gut("gesicht", "kalb", format!("Ein Kalb! Ganz der Vater, sagt {n}")),
            }
        }
        Was::Standgeld(t) => gut("knopf", "markt", format!("Standgeld für den Platz am Markt: +{t} Taler")),
        Was::Zeche(n, t) => gut("bau", "gaestehaus", format!("{n} hat gut geschlafen. +{t} Taler")),
        Was::Vorhaben(a) => gut("bau", &s(a.name()), haus(&format!("{{Der}} kostet {} Taler. Die Hälfte wäre da", a.taler()), *a)),
        Was::Bezahlbar(a) => gut("bau", &s(a.name()), haus("Für {den} reichen die Taler", *a)),
        Was::Soldbeginn(n) => gut(
            "ware",
            "taler",
            if *n < regeln::kasse::SOLD {
                format!("Die Wache will Sold: {n} je Kopf, alle vier Tage")
            } else {
                format!("Das erste Jahr war Freundschaftspreis. Bald will die Wache {n} je Kopf")
            },
        ),
        Was::Soldlos(n, 0..2) => schlecht("grund", "keinsold", format!("Der Beutel ist leer. {n} hat dreimal nachgesehen")),
        Was::Soldlos(n, _) => schlecht("grund", "keinsold", format!("{n} geht morgen, wenn kein Sold kommt")),
        Was::Abgedankt(n) => schlecht("knopf", "wache", format!("{n} hat den Spieß vors Tor gelegt")),
        Was::Broeckelt(0..2) => schlecht("bau", "burg", "Von der Burg fällt was ab. Der Maurer kam nicht, das Geld auch nicht".into()),
        Was::Broeckelt(_) => schlecht("bau", "burg", "Die Burg bröckelt weiter. Die Nachbarn gucken schon".into()),
        Was::Auszug(n) => gut("knopf", "karte", format!("Drei mit Fähnlein ziehen los und stecken {n} ab")),
        Was::Gebiet(n) => gut("knopf", "karte", format!("{n} gehört dir")),
        Was::Aufgenommen(f, k) => gut("knopf", "leute", format!("{k} wohnt jetzt bei {f}")),
        Was::Schuerfer(n, true) => gut("knopf", "schuerfer", format!("{n} gefunden")),
        Was::Versiegt(w) => schlecht("ware", &s(w.name()), format!("Die Ader ist leer: {}", w.name())),
        Was::Schuerfer(n, _) => gut("knopf", "schuerfer", format!("Überraschung: {n}")),
        Was::Fest => {
            let tag = (m.zeit / regeln::TAG as f64) as u32;
            let text = match festzeit(tag) {
                Festzeit::Schlicht => "Heute Abend wird am Feuer gefeiert".into(),
                // The stalls stay where they are and open again the next evening.
                Festzeit::Weihnacht if festzeit(tag + 1) == Festzeit::Weihnacht => format!("Weihnachtsmarkt! Ab heute jeden Abend ab {:.0} Uhr", regeln::fest::BEGINN),
                z => format!("Heute Abend ist {}", z.name()),
            };
            gut("knopf", "fest", text)
        }
        Was::Neu(a) => gut("bau", &hausbild(*a), format!("Neu: {}", a.name())),
        Was::Vorfall(s, n) => gut("knopf", crate::tafel::antwort::blase(*s), anlass(*s, m.nr, n)),
        Was::Ausgang(s, n, k) => ausgang(*s, m.nr, n, *k),
        Was::Szene(nr, n) => gut("knopf", "plausch", geschichten::szene(*nr, m.nr, n)),
        Was::Geschafft(s, n) => match s {
            Schwung::Holz => gut("ware", "stamm", format!("Vor dem Mittag schon {}", stueck(*n as u32, Ware::Stamm))),
            Schwung::Essen => gut("ware", "fisch", format!("Vor dem Mittag schon {n} Essen")),
            Schwung::Bauen => gut("ware", "bretter", if *n == 1 { "Einer hat bis Mittag gebaut".into() } else { format!("{n} haben bis Mittag gebaut") }),
        },
        Was::Gegengabe(t) => gut("ware", "taler", format!("Der Nachbar dankt. +{t} Taler")),
        Was::Gesund(n) => gut("grund", "wort", format!("{n} ist wieder gesund")),
        Was::Auftrag(h, 1) => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("{} ist zufrieden", h.name())),
        Was::Auftrag(h, _) => schlecht("grund", "wortbruch", format!("{} ist beleidigt", h.name())),
        Was::Frei => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("{ort} ist frei! Zur Reichsstadt fehlt noch die Kirche")),
        Was::Verdorben(x, n) => schlecht("ware", &s(x.name()), format!("{n} verdorben")),
        Was::Ring(0) => gut("bau", "mauer", "Der Ring ist zu!".into()),
        Was::Ring(1) => gut("bau", "mauer", "Ringsum Stein!".into()),
        Was::Ring(_) => gut("bau", "mauer", "Ein Dach für die Wache!".into()),
        Was::Bruch(Art::Tor) => schlecht("bau", "tor", "Das Tor ist hin!".into()),
        Was::Bruch(_) => schlecht("bau", "mauer", "Ein Loch in der Mauer!".into()),
        Was::Umgekehrt(n, warum, wer) => gut("knopf", "wache", umgekehrt(*n, *warum, wer, m.zeit)),
        Was::Abgezogen(n) => gut("knopf", "wache", if *n == 1 { "Ein Räuber gibt auf".into() } else { format!("{n} Räuber geben auf") }),
        Was::Kirche(a) => gut("bau", "stadtkirche", kirchenteil(*a).1.into()),
        Was::Pilger(t) => gut("bau", "stadtkirche", format!("Pilger waren da. +{t} Taler im Kasten")),
        Was::Reichstag => gut("rang", "reichsstadt", "Reichstag! Erst wird geredet, dann gefeiert. Ich komm zu dann.".into()),
        Was::Fuhre(x, n, false) => gut("knopf", "karre", format!("Der Wagen vom Nachbarn ist im Tal: {n} {}", x.name())),
        Was::Fuhre(x, n, true) => gut("ware", &s(x.name()), format!("{n} {} abgeladen. Der Fuhrmann hat gezählt, ich hab genickt.", x.name())),
        Was::Geliefert(x, n, t) => gut("ware", &s(x.name()), format!("+{n}  −{t} Taler")),
    }
}
/// So many names a slip takes.
const ZETTEL: usize = 40;
/// Who a line is about that says the same of several, each once.
fn betroffene<'a>(was: &[&'a Was]) -> Vec<&'a str> {
    let mut namen: Vec<&str> = vec![];
    for w in was {
        let n = match w {
            Was::Krank(n) | Was::Gesund(n) | Was::Koffer(n) | Was::Bleibt(n) | Was::Wegzug(n) | Was::Zuzug(n, _) | Was::Tot(n, _) | Was::Verwundet(n) => std::slice::from_ref(n),
            Was::Abschied(n) => n,
            _ => &[],
        };
        namen.extend(n.iter().map(String::as_str));
    }
    let mut da = std::collections::HashSet::new();
    namen.retain(|n| da.insert(*n));
    namen
}
/// The names where the line had no room for them; they stand under the mouse, as many as fit on a slip.
pub fn meldung_ganz(was: &[&Was]) -> Option<String> {
    let namen = betroffene(was);
    match namen.len() {
        0..=3 => None,
        n if n > ZETTEL + 1 => Some(format!("{} und {} andere", namen[..ZETTEL].join(", "), n - ZETTEL)),
        _ => Some(und(&namen)),
    }
}
/// The same from several houses stands on one slip.
pub fn meldung_viele(was: &[&Was]) -> Option<String> {
    // A market morning is one line, not one for every board that changed hands.
    let taler: Vec<i32> = was.iter().filter_map(|w| if let Was::Verkauf(_, _, t) = w { Some(*t) } else { None }).collect();
    if taler.len() >= 2 && taler.len() == was.len() {
        return Some(format!("{MARKT}{} Taler", taler.iter().sum::<i32>()));
    }
    // Those at the grave are one piece of news as it is.
    if matches!(was, [_]) {
        return None;
    }
    let namen = betroffene(was);
    let n = namen.len();
    if n < 2 {
        return None;
    }
    let viele = n > 3;
    let wer = |leute: &str| if viele { format!("{n} {leute}") } else { und(&namen) };
    let gleich = was.iter().all(|w| matches!((w, was[0]), (Was::Tot(_, a), Was::Tot(_, b)) if a == b));
    Some(match was[0] {
        Was::Krank(_) => format!("{} sind krank", wer("Leute")),
        Was::Gesund(_) => format!("{} sind wieder gesund", wer("Leute")),
        Was::Verwundet(_) => format!("{} hinken heim", wer("Leute")),
        Was::Koffer(_) => format!("{} packen", wer("Familien")),
        Was::Bleibt(_) => format!("{} packen wieder aus", wer("Familien")),
        Was::Wegzug(_) => format!("{} sind fort", wer("Familien")),
        Was::Zuzug(..) => format!("{} ziehen ein", wer("Familien")),
        Was::Tot(_, t) => format!(
            "{} sind {}",
            wer("Leute"),
            match t {
                Tod::Hunger if gleich => "verhungert",
                Tod::Kaelte if gleich => "erfroren",
                Tod::Kampf if gleich => "gefallen",
                _ => "gestorben",
            }
        ),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grab(n: usize) -> Was {
        Was::Abschied((0..n).map(|i| format!("Kunigunde{i}")).collect())
    }
    fn zeile(was: Was) -> String {
        meldung(&regeln::welt::Meldung { zeit: 0., was, ort: [0.; 2], nr: 0 }, "Auenwacht").unwrap().2
    }
    /// After a big battle the line once ran across the whole screen.
    #[test]
    fn viele_gefallene_bleiben_eine_kurze_zeile() {
        assert_eq!(zeile(grab(2)), "Am Grab: Kunigunde0 und Kunigunde1. Heute Nacht für uns gefallen");
        assert!(meldung_ganz(&[&grab(3)]).is_none());
        assert_eq!(zeile(grab(60)), "Am Grab: Kunigunde0, Kunigunde1 und 58 andere. Heute Nacht für uns gefallen");
        let ganz = meldung_ganz(&[&grab(40)]).unwrap();
        assert!((0..40).all(|i| ganz.contains(&format!("Kunigunde{i}"))));
        assert!(meldung_ganz(&[&grab(60)]).unwrap().ends_with("Kunigunde39 und 20 andere"));
    }
    /// Whatever befalls many at once: a number in the line, the names under the mouse.
    #[test]
    fn viele_auf_einmal_bleiben_eine_kurze_zeile() {
        let art: [fn(String) -> Was; 9] =
            [Was::Krank, Was::Gesund, Was::Koffer, Was::Bleibt, Was::Wegzug, Was::Verwundet, |n| Was::Zuzug(n, 3), |n| Was::Tot(n, Tod::Kampf), |n| Was::Tot(n, Tod::Hunger)];
        for a in art {
            let viele: Vec<Was> = (0..60).map(|i| a(format!("Kunigunde{i}"))).collect();
            let viele: Vec<&Was> = viele.iter().collect();
            for n in [2, 3, 4, 60] {
                let zeile = meldung_viele(&viele[..n]).unwrap();
                assert!(zeile.chars().count() < 60, "{zeile}");
                assert_eq!(meldung_ganz(&viele[..n]).is_some(), n > 3, "{zeile}");
            }
        }
        assert_eq!(zeile(Was::Verwundet("Uta".into())), "Uta hinkt heim");
        let zwei = [Was::Verwundet("Uta".into()), Was::Verwundet("Till".into()), Was::Verwundet("Uta".into())];
        assert_eq!(meldung_viele(&zwei.iter().collect::<Vec<_>>()).unwrap(), "Uta und Till hinken heim");
    }
}
