//! What the board tells: raids, births, finds, and what the neighbours whisper.
use super::*;

/// What the steward says when something happens for the first time that one should not miss.
pub fn moment(w: &regeln::welt::Was) -> Option<&'static str> {
    use regeln::{welt::Was, wunsch::Rang::*};
    Some(match w {
        Was::Rang(Hofdorf) => "Nun sind wir ein Hofdorf! Den ersten Brief, auf dem das steht, schreib ich gleich heut Abend.",
        Was::Rang(Dorf) => "Aus uns ist tatsächlich ein richtiges Dorf geworden! Das muss ich gleich meiner Mutter erzählen.",
        Was::Rang(_) => "Wir sind im Rang gestiegen! Darf ich mich wohl bald Obervogt nennen?",
        Was::Ernte(..) => "Kommt und seht, unser erstes Korn ist reif!",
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
        Mauer => &["Die Mauer hat sie aufgehalten.", "Die Mauer war ihnen zu hoch.", "An der Mauer kamen sie nicht weiter.", "Unsere Mauer hat standgehalten."],
        Wache => &["Die Wache hat sie abgeschreckt.", "Die Wache hat sie vertrieben.", "Als sie unsere Wache sahen, haben sie kehrtgemacht."],
        Gabeln => &["Unsere Mistgabeln haben sie abgeschreckt.", "Kaum haben sie die Mistgabeln gesehen, da sind sie umgekehrt."],
        Hell => &["Bei so viel Licht haben sie sich nicht hergetraut.", "Es war ihnen zu hell.", "Bei Tageslicht haben sie sich nicht weitergetraut."],
    };
    let wort = if n == 1 { "Ein Räuber kehrt um".into() } else { format!("{n} Räuber kehren um") };
    format!("{wort}. {wer}: „{}“", fassung((zeit / 60.) as u64, saetze))
}
pub fn grund(g: Grund) -> &'static str {
    match g {
        Grund::Satt => "Satt",
        Grund::Hunger => "Hunger",
        Grund::Warm => "Warme Stube",
        Grund::Kalt => "Friert",
        Grund::Dach => "Eigenes Dach",
        Grund::KeinDach => "Kein eigenes Dach",
        Grund::Abwechslung => "Immer etwas anderes im Topf",
        Grund::Eintoenig => "Schon wieder dasselbe",
        Grund::Bier => "Bier",
        Grund::KeinBier => "Kein Bier",
        Grund::KeinSold => "Wartet auf den Sold",
        Grund::Tuch => "Neues Gewand",
        Grund::KeinTuch => "Löcher im Rock",
        Grund::Wort => "Du hast Wort gehalten",
        Grund::Wortbruch => "Du hast dein Wort gebrochen",
        Grund::Abgewiesen => "Mit einer Bitte weggeschickt",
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
        Grund::Steuer => "Die Steuer ist zu hoch",
        Grund::Erlass => "Erlasse im Dorf",
        Grund::Fuehrung => "So führst du das Dorf",
        Grund::Milde => "Die Steuer ist niedrig",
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
            [format!("Bei {ort} hat jemand {was} gefunden. Wollt Ihr Euch die Stelle ansehen?"), format!("Bei {ort} soll’s {was} geben. Habt Ihr auch davon gehört?")][nr % 2]
                .clone()
        }
        Klatsch::Markt(g, w, tag) => {
            let wann = match tag.saturating_sub(welt.tag()) {
                0 => "heute".to_string(),
                1 => "morgen".to_string(),
                n => format!("in {n} Tagen"),
            };
            let w = w.name();
            [format!("{} kommt {wann} eigens zu uns, um {w} zu kaufen.", g.name()), format!("{} kommt {wann} zum Markt und würde uns gern {w} abkaufen.", g.name())][nr % 2].clone()
        }
        Klatsch::Raeuber(..) => {
            ["Im Wald hat man Räuber gesehen. Womöglich kommen sie noch diese Nacht.", "Im Wald sollen Räuber umgehen. Seht Euch vor, heut Nacht."][nr % 2].into()
        }
        Klatsch::Dieb => ["Ich fürchte, ein Dieb hat unser Lager ausgekundschaftet.", "Bei uns im Dorf soll ein Dieb herumschleichen."][nr % 2].into(),
        Klatsch::Zank(a, b, was) => {
            let (a, b) = (familie(*a), familie(*b));
            let (as_, bs) = (geschichten::wessen(&a), geschichten::wessen(&b));
            match was {
                0 => format!("{as_} Ziege hat an {bs} Hose geknabbert, und die Beine steckten noch drin!"),
                1 => format!("{b} wollte {as_} Kelle bis Ostern zurückbringen, und seither war schon dreimal Ostern."),
                2 => format!("{a} behauptet, {bs} Gockel kräht nur so früh, um die Leute zu ärgern."),
                3 => format!("{b} meint, mit {as_} Suppe könnt man die Ritzen im Dach zuschmieren."),
                4 => format!("{a} und {b} streiten sich um einen Zaun, der auf keinem ihrer Grundstücke steht."),
                6 => format!("Kaum begegnen sich {a} und {b}, da geht der alte Streit wieder los."),
                _ => format!("{as_} Kind hat {bs} Hund blau angemalt, und der hat sich das auch noch gefallen lassen!"),
            }
        }
    }
}
/// What hangs before the castle, in his own words. Spelling mistakes have been put right.
pub fn fehdebrief(f: &regeln::fehde::Fehde) -> &'static str {
    match (f.herr as u8, f.neid) {
        (0, false) => "„Zahlt, oder ich greife an! Ihr habt mich dreimal nicht gegrüßt.“",
        (0, true) => "„Zahlt, oder ich greife an! Eure Straße ist gerader als meine.“",
        (1, false) => "„So redet man nicht mit mir! Zahlt, sonst schick ich Euch Hilde auf den Hals!“",
        (1, true) => "„Zahlt, oder Hilde greift an! Meine Gäste reden nur noch von Eurem Markt.“",
        (_, false) => "„Zahlt uns die Sühne, sonst greifen wir an.“",
        (_, true) => "„Wie soll man bei all Eurem Reichtum nicht neidisch werden? Zahlt, sonst greifen wir an!“",
    }
}
/// How it went, and what is not in our store: only with nothing at their fire is nothing missing.
fn raubbilanz(tot: u16, fort: u16, am_tag: bool, (stueck, taler): (u16, i32)) -> String {
    let was = if am_tag { "Der Überfall ist vorbei" } else { "Die Nacht ist vorbei" };
    let teile: Vec<String> = [(stueck as i32, "Stück"), (taler, "Taler")].into_iter().filter(|x| x.0 > 0).map(|(n, w)| format!("{n} {w}")).collect();
    if !teile.is_empty() {
        return format!("{was}. {} {} noch als Beute im Wald.", teile.join(" und "), if stueck as i32 + taler == 1 { "liegt" } else { "liegen" });
    }
    match (tot, fort) {
        (0, 1) => format!("{was}. Ein Angreifer ist umgekehrt und uns fehlt nichts."),
        (0, f) => format!("{was}. Alle {f} Angreifer sind ohne Beute umgekehrt."),
        (1, 0) => format!("{was}. Ein Angreifer ist gefallen und uns fehlt nichts."),
        (n, 0) => format!("{was}. Alle {n} Angreifer sind gefallen und uns fehlt nichts."),
        (n, f) => format!("{was}. Wir haben {n} tote und {f} geflohene Angreifer gezählt, uns fehlt nichts."),
    }
}
/// The same where it happens: as long as there is no castle there is no gate either, and whoever wants something waits at the fire.
pub fn meldung_hier(m: &regeln::welt::Meldung, welt: &regeln::Welt) -> Option<(&'static str, String, String, bool)> {
    let mut x = meldung(m, welt.ortsname())?;
    if welt.lagerplatz() {
        x.2 = x.2.replace("am Burgtor", "am Feuer").replace("wartet vor der Burg.", "wartet bei den Zelten.");
    }
    if matches!(m.was, Was::Fest) {
        let tag = (m.zeit / regeln::TAG as f64) as u32;
        if tag < welt.tag() {
            x.2 = format!("Am {} war {}.", regeln::kalender::Datum::von(tag), festzeit(tag).name());
        }
    }
    // Who has no house yet does not move in: a tent goes up at the fire.
    if let Was::Zuzug(n, k) = &m.was
        && welt.lagerplatz()
        && welt.haushalte.iter().rev().find(|h| h.name == *n).is_some_and(|h| h.haus.is_none())
    {
        x.2 = if welt.vom_dorf_gehoert(m.zeit) {
            format!("Familie {n} hat von dir gehört und schlägt am Feuer ihr Zelt auf. Das Dorf wächst um {k}.")
        } else {
            format!("Familie {n} ist da und schlägt am Feuer ihr Zelt auf. Das Dorf wächst um {k}.")
        };
    }
    Some(x)
}
/// Picture, words, and whether it is bad news.
pub fn meldung(m: &regeln::welt::Meldung, ort: &str) -> Option<(&'static str, String, String, bool)> {
    let s = crate::tafel::schluessel;
    // All parts of the castle share one picture.
    let hausbild = |a: Art| if a.burgteil() { "burg".to_string() } else { s(a.name()) };
    let gut = |o, b: &str, t: String| Some((o, b.to_string(), t, false));
    let schlecht = |o, b: &str, t: String| Some((o, b.to_string(), t, true));
    match &m.was {
        Was::Fertig(a) => gut("bau", &hausbild(*a), format!("Der Bau „{}“ ist fertig.", a.name())),
        Was::Zuzug(n, k) => gut("grund", "dach", format!("Familie {n} zieht ein. Das Dorf wächst um {k}.")),
        Was::Umzug(n) => gut("grund", "dach", format!("Familie {n} zieht ins eigene Haus.")),
        Was::Wegzug(n) => schlecht("grund", "koffer", format!("Familie {n} ist weggezogen.")),
        Was::Koffer(n) => schlecht("grund", "koffer", format!("Familie {n} will wegziehen. Schau nach, was ihr fehlt.")),
        Was::Krank(n) => schlecht("grund", "krank", format!("{n} ist krank.")),
        Was::Tot(n, Tod::Alter) => gut("grund", "trauer", format!("{n} ist im hohen Alter gestorben.")),
        Was::Wiege(n) => gut("grund", "wiege", format!("Familie {n} erwartet ein Kind.")),
        Was::Geboren(k, n) => gut("grund", "wiege", format!("In Familie {n} ist {k} geboren.")),
        Was::Laeuft(k) => gut("grund", "wiege", format!("{k} macht die ersten Schritte.")),
        Was::Erwachsen(n, 0) => gut("knopf", "leute", format!("{n} ist jetzt erwachsen und hilft im Dorf mit.")),
        Was::Erwachsen(n, k) => gut("knopf", "leute", format!("{n} ist jetzt erwachsen. Gleichzeitig sind {k} weitere aus dem Dorf erwachsen geworden.")),
        Was::Gaense => schlecht("grund", "eiszapfen", "Ein strenger Winter steht bevor. Leg Brennholz zurück.".into()),
        Was::Woelfe => schlecht("grund", "eiszapfen", "Im Schnee sind Wolfsspuren zu sehen.".into()),
        Was::Winterlage(l) => {
            let (kopf, (o, b)) = super::winterkopf(*l);
            schlecht(o, b, format!("{kopf}. Klick zeigt, was du tun kannst."))
        }
        Was::Winter(l, wahl) => {
            let (_, (o, b)) = super::winterkopf(*l);
            match wahl {
                Some(k) => gut(o, b, super::winterweg(*l, *k).1.into()),
                None => schlecht(o, b, super::winterstill(*l)?.into()),
            }
        }
        Was::Dachbruch => schlecht("grund", "keindach", "Unter dem Schnee ist ein Stück vom Dach eingebrochen. Dort bleibt es kalt, bis es geflickt ist.".into()),
        Was::Nachtwetter(false) => schlecht("grund", "eiszapfen", "Heute Nacht wird es sehr kalt. Die Öfen brauchen mehr Brennholz.".into()),
        Was::Nachtwetter(true) => schlecht("zeit", "winter", "Heute Nacht kommt viel Schnee. Morgen sind die Wege schwer zu gehen.".into()),
        Was::Muede(n) => gut("grund", "trauer", format!("{n} ist alt und macht einen letzten Gang durchs Dorf.")),
        Was::Tot(n, t) => schlecht(
            "grund",
            "trauer",
            format!(
                "{n} ist {}.",
                match t {
                    Tod::Hunger => "verhungert",
                    Tod::Kaelte => "erfroren",
                    Tod::Kampf => "gefallen",
                    Tod::Alter => "gestorben",
                }
            ),
        ),
        Was::Mangel(Ware::Brennholz, n) => schlecht(
            "grund",
            "eiszapfen",
            if *n == 1 { "In einem Haus ist der Ofen kalt. Schau nach dem Brennholz.".into() } else { format!("In {n} Häusern sind die Öfen kalt. Schau nach dem Brennholz.") },
        ),
        Was::Mangel(_, n) => schlecht(
            "grund",
            "hunger",
            if *n == 1 { "Eine Familie hat kein Essen. Prüfe die Vorräte.".into() } else { format!("{n} Familien haben kein Essen. Prüfe die Vorräte.") },
        ),
        Was::Bleibt(n) => gut("grund", "dach", format!("Familie {n} bleibt im Dorf.")),
        Was::BruederLeer => gut("grund", "trauer", "Zwei Brüder vom Kloster kommen diesmal ohne Vorräte zu Hilfe.".into()),
        Was::Brueder => gut("grund", "trauer", "Zwei Brüder vom Kloster bringen Brot und Brennholz.".into()),
        Was::Muhme(n, 1) => gut("knopf", "leute", format!("{n} kommt, um das Kind abzuholen.")),
        Was::Muhme(n, k) => gut("knopf", "leute", format!("{n} kommt, um die {k} Kinder abzuholen.")),
        Was::Bitte(n) => gut("knopf", "wunsch", format!("{n} hat {}eine Bitte. Schau am Burgtor nach.", if m.nr > 0 { "wieder " } else { "" })),
        Was::Gehalten(n) => gut("grund", "wort", format!("Du hast dein Versprechen gehalten. {n} dankt dir.")),
        Was::Gebrochen(n) => schlecht("grund", "wortbruch", format!("Du hast dein Versprechen gegenüber {n} gebrochen.")),
        Was::Rang(r) => gut("rang", &s(r.name()), format!("{ort} ist jetzt {}!", rangwort(*r))),
        Was::Haendler(n) => gut("knopf", "markt", format!("{n} kommt zum Handel ins Dorf.")),
        Was::HaendlerWeg(_) => None,
        Was::Lohn(n, t) => gut("ware", "taler", format!("{n} zahlt dir {t} Taler.")),
        Was::Verkauf(x, n, t) => gut("ware", &s(x.name()), format!("Das Dorf hat {} für {t} Taler verkauft.", stueck(*n as u32, *x))),
        Was::Ernte(x, n) => gut("ware", &s(x.name()), format!("Auf den Feldern kannst du {} ernten.", stueck(*n as u32, *x))),
        Was::Raeuber(n) => schlecht("knopf", "wache", if *n == 1 { "Ein Räuber greift an!".into() } else { format!("{n} Räuber greifen an!") }),
        Was::Leiter(n) => schlecht("knopf", "wache", format!("Eine Gruppe greift mit einer Leiter an. Sie ist {n} Mann stark.")),
        Was::Ueberstanden(n, fort) => gut("knopf", "wache", raubbilanz(*n, *fort, false, (0, 0))),
        Was::Bilanz { tot, fort, am_tag, im_wald } => Some(("knopf", "wache".into(), raubbilanz(*tot, *fort, *am_tag, *im_wald), *im_wald != (0, 0))),
        Was::Schleicher => schlecht("knopf", "dieb", "Ein Dieb schleicht durchs Dorf.".into()),
        Was::Diebstahl(x, n) => schlecht("ware", &s(x.name()), format!("Jemand hat {} gestohlen.", stueck(*n as u32, *x))),
        Was::Erwischt(n, t) => gut("knopf", "dieb", format!("{n} wurde gefasst. Du erhältst {t} Taler.")),
        Was::Entwischt(n) => gut("knopf", "dieb", format!("{n} flieht ohne Beute.")),
        // He reads it himself.
        Was::Jahr(_) => return None,
        Was::Fehde(h, k) => {
            use regeln::fehde::Kunde as K;
            let wappen = crate::tafel::WAPPEN[*h as usize];
            let haupt = regeln::fehde::HAUPTLEUTE[*h as usize];
            match k {
                K::Brief => schlecht("grund", wappen, format!("{} droht mit einer Fehde. Beantworte den Brief an der Burg.", h.name())),
                K::Helfer => gut("grund", wappen, format!("Fünf Leute von {} sind zur Verstärkung eingetroffen.", h.name())),
                K::Hungrig => schlecht("grund", "hunger", format!("Die Helfer von {} haben nichts zu essen. Prüfe die Vorräte.", h.name())),
                K::Lager(n) => schlecht("grund", wappen, format!("{haupt} lagert vor dem Tor. Die gemeldete Truppenstärke beträgt {n}.")),
                K::Sturm => schlecht("grund", wappen, format!("{haupt} befiehlt den Angriff auf dein Dorf.")),
                K::Sieg => gut("grund", wappen, format!("Du hast gewonnen. {haupt} hat sich ergeben.")),
                K::Besiegt => schlecht("grund", wappen, format!("Du hast die Fehde verloren. {haupt} stellt sein Banner vor die Burg.")),
                K::Loesegeld(n) => gut("ware", "taler", format!("Du erhältst {n} Taler Lösegeld für {haupt}.")),
                K::Suehne(n) => gut("ware", "taler", format!("Du zahlst {n} Taler Sühne.")),
                K::Friede => gut("knopf", "fest", format!("Du hast Frieden mit {} geschlossen. Heute Abend wird gefeiert.", h.name())),
            }
        }
        Was::Herrschaft(_, name, k) => {
            use regeln::herrschaft::Kunde as K;
            match k {
                K::Feindlich => schlecht("knopf", "wache", format!("Vor {name} wird gekämpft.")),
                K::Geschlagen => gut("knopf", "wache", format!("Die Leute von {name} fliehen in ihre Burg.")),
                K::Gewichen => schlecht("knopf", "wache", "Eine deiner Rotten flieht.".into()),
                K::Hirte => schlecht("knopf", "wache", "Ein Hirte hat deine Leute unterwegs gesehen.".into()),
                K::InSicht => gut("knopf", "wache", format!("Deine Leute liegen vor {name} im Gras.")),
                K::Bemerkt => schlecht("knopf", "wache", format!("{name} hat deine Leute gesehen.")),
                K::Verfolgt => schlecht("knopf", "wache", format!("Die Leute von {name} setzen deinen nach.")),
                K::Heimgekehrt(0) => schlecht("knopf", "wache", format!("Deine Leute sind ohne Beute aus {name} zurück.")),
                K::Heimgekehrt(n) => gut("knopf", "taler", format!("Deine Leute sind aus {name} zurück. Die Beute ist {n} Taler wert.")),
                K::Ruestet(h) => schlecht("knopf", "wache", format!("{name} rüstet gegen dich. Sie kommen morgen, etwa um {h} Uhr.")),
                K::Abgesagt => gut("knopf", "wache", format!("Die Leute von {name} bleiben doch zu Hause.")),
                K::Angriff(n) => schlecht("knopf", "wache", format!("{n} Leute aus {name} greifen an!")),
                K::Beraubt(n) => schlecht("ware", "taler", format!("Die Leute von {name} sind weg. Ihre Beute ist {n} Taler wert.")),
                K::Abgewehrt(_) => gut("knopf", "wache", format!("Die Leute von {name} ziehen ohne Beute ab.")),
                K::Bote(_) => gut("knopf", "klatsch", format!("Ein Bote aus {name} wartet vor der Burg.")),
                K::Antwort(_, true) => gut("knopf", "klatsch", format!("{name} hat zugesagt.")),
                K::Antwort(_, false) => schlecht("knopf", "klatsch", format!("{name} hat abgelehnt.")),
                K::Tribut(n) if *n < 0 => schlecht("ware", "taler", format!("Du zahlst {} Taler an {name}.", -n)),
                K::Tribut(n) => gut("ware", "taler", format!("Du bekommst {n} Taler von {name}.")),
                K::Zahlungslos => schlecht("ware", "taler", format!("Du kannst {name} nicht bezahlen. Dein Wort gilt dort nichts mehr.")),
                K::Fluechtlinge(n) => gut("grund", "trauer", format!("{n} Leute aus {name} haben ihr Haus verloren und wollen bei dir bleiben.")),
                K::Besiegt => gut("knopf", "wache", format!("{name} gibt auf. Sag deinen Leuten, was du verlangst.")),
                K::Eingenommen => gut("knopf", "fest", format!("{name} gehört jetzt dir. Lass eine Rotte dort, sonst gibt es Unruhe.")),
                K::Gaert => schlecht("knopf", "klatsch", format!("In {name} sind die Leute unzufrieden. Schick eine Rotte hin.")),
                K::Aufstand => schlecht("knopf", "wache", format!("{name} hat deinen Vogt vertrieben. Der alte Herr ist zurück.")),
                K::Abgabe(n) => gut("ware", "taler", format!("Ein Karren aus {name} bringt die Abgaben, dazu {n} Taler.")),
                K::Forderung(n) => schlecht("knopf", "wache", format!("{name} hat gewonnen und will {n} Taler oder Land.")),
                K::Helfer(n) => gut("knopf", "wache", format!("{n} Leute aus {name} sind da und helfen dir.")),
                K::Auftrag(true) => gut("grund", "wort", format!("Du hast den Auftrag für {name} erfüllt.")),
                K::Auftrag(false) => schlecht("grund", "wortbruch", format!("Du hast den Auftrag für {name} verfehlt.")),
                K::Hilferuf => schlecht("knopf", "wache", format!("{name} wird morgen angegriffen und bittet dich um Hilfe.")),
                K::Ziel(z) => gut("knopf", "fest", format!("Du hast ein großes Ziel erreicht: {}.", z.name())),
            }
        }
        Was::Herrenzug(wer, wen) => schlecht("knopf", "wache", format!("{wer} zieht gegen {wen}.")),
        Was::Herrenkrieg(wer, wen, true) => schlecht("knopf", "wache", format!("{wer} hat {wen} überfallen und Beute gemacht.")),
        Was::Herrenkrieg(wer, wen, false) => schlecht("knopf", "wache", format!("{wen} hat die Leute aus {wer} zurückgeschlagen.")),
        Was::Weilerruf(wo, wer) => schlecht("knopf", "wache", format!("{wer} will morgen {wo} ausrauben. Schick Truppen hin, wenn du helfen willst.")),
        Was::Weilerraub(wo, n) => schlecht("ware", "taler", format!("{wo} wurde ausgeraubt. {n} Taler sind weg.")),
        Was::Weiler(wo, true) => gut("knopf", "fest", format!("{wo} schließt sich dir an.")),
        Was::Weiler(wo, false) => gut("knopf", "wache", format!("Deine Leute haben {wo} gerettet.")),
        Was::Herrenland(wer, was) => schlecht("knopf", "klatsch", format!("{wer} hat {was} gekauft.")),
        Was::NeuerHerr(haus, alt, neu) => schlecht("grund", "trauer", format!("{alt} aus {haus} ist gestorben. Jetzt hat {neu} dort das Sagen.")),
        Was::Erbschaft(haus, alt) => gut("knopf", "fest", format!("{alt} aus {haus} ist ohne Erben gestorben. Du darfst Anspruch auf das Land erheben.")),
        Was::Sieg(_) => gut("knopf", "wache", "Der Angriff der Räuber ist vorbei.".into()),
        Was::Verwundet(n) => schlecht("grund", "krank", format!("{n} ist verwundet.")),
        Was::Truhe(n) => schlecht("ware", "taler", format!("Aus der Truhe wurden {n} Taler geraubt.")),
        Was::Geraubt(n, t) => schlecht("knopf", "dieb", format!("Die Räuber lagern mit ihrer Beute im Wald. Sie haben {} mitgenommen.", beute(*n, *t))),
        Was::Abgeblasen => schlecht("knopf", "dieb", "Die Verfolger sind umgekehrt. Die Räuber lagern noch im Wald.".into()),
        Was::Zurueck(n, t) => gut("bau", "lager", format!("Du hast {} zurückbekommen.", beute(*n, *t))),
        Was::Verloren(n, t) => schlecht("knopf", "dieb", format!("Die Räuber sind mit der Beute entkommen. Du hast {} verloren.", beute(*n, *t))),
        Was::Brand(a) => schlecht("bau", &s(a.name()), format!("Das Gebäude „{}“ brennt!", a.name())),
        Was::Heil(a) => gut("bau", &s(a.name()), format!("Die Reparatur von „{}“ ist abgeschlossen.", a.name())),
        Was::Beute(n) => gut("ware", "taler", format!("Im Gras lagen {n} Taler. Sie gehören jetzt dir.")),
        Was::Feuerschein(n) => schlecht("knopf", "klatsch", format!("{n} hat im Wald ein Feuer entdeckt. Hör dir den Bericht an.")),
        Was::Abschied(namen) => schlecht("grund", "trauer", format!("Wir nehmen Abschied von den Gefallenen. Wir trauern um {}.", namen_kurz(namen))),
        Was::Hehlerware(n) => gut("bau", "lager", format!("Im Räuberlager hast du {n} {} Waren gefunden.", if *n == 1 { "Last" } else { "Lasten" })),
        Was::Meister(i, was) => {
            let n = regeln::meister::MEISTER[*i as usize % 3].0;
            let kopf = meisterbild(*i);
            match was {
                0 => gut("gesicht", &kopf, format!("{n} ist an der Baustelle angekommen.")),
                1 => gut("gesicht", &kopf, format!("{n} hat das Dach geschmückt. Jetzt siehst du dort {}.", schmuckname(*i))),
                2 => gut("gesicht", &kopf, format!("{n} zieht weiter.")),
                _ => schlecht("gesicht", &kopf, format!("{n} zieht ohne Lohn weiter. Das Dach bleibt ungeschmückt.")),
            }
        }
        Was::Vieh(n, 4) => {
            gut("gesicht", "kalb", format!("Du hast {} für {} Taler verkauft.", if *n == 1 { "ein Kalb".into() } else { format!("{n} Kälber") }, *n as i32 * regeln::bulle::KALB))
        }
        Was::Vieh(i, was) => {
            let n = regeln::bulle::NAMEN[*i as usize % regeln::bulle::NAMEN.len()];
            match was {
                0 => gut("gesicht", "bulle", format!("Der Bulle {n} ist eingetroffen.")),
                1 => schlecht("gesicht", "bulle", format!("Der Bulle {n} ist ausgebrochen. Lass ihn wieder einfangen.")),
                2 => gut("gesicht", "bulle", format!("Der Bulle {n} ist wieder zurück.")),
                _ => gut("gesicht", "kalb", format!("Ein Kalb ist geboren. Der Vater ist {n}.")),
            }
        }
        Was::Abgabe(t) => gut("ware", "taler", format!("Die Steuer ist eingesammelt. In deiner Truhe {} {t} Taler mehr.", if *t == 1 { "ist" } else { "sind" })),
        Was::Beutelraub(n, t) => schlecht("knopf", "dieb", format!("Räuber haben {n} beim Einsammeln überfallen und {t} Taler Steuer mitgenommen.")),
        Was::Standgeld(t) => gut("knopf", "markt", format!("Der Markt bringt dir {t} Taler Standgeld ein.")),
        Was::Zeche(n, t) => gut("bau", "gaestehaus", format!("{n} zahlt {t} Taler für die Übernachtung.")),
        Was::Vorhaben(a) => gut("bau", &s(a.name()), haus(&format!("{{Der}} kostet {} Taler. Mindestens die Hälfte hast du schon.", a.taler()), *a)),
        Was::Bezahlbar(a) => gut("bau", &s(a.name()), haus("Du hast genug Taler für {den}.", *a)),
        Was::Soldbeginn(n) => gut(
            "ware",
            "taler",
            if *n < regeln::kasse::SOLD { format!("Die Wache bekommt alle vier Tage {n} Taler pro Kopf.") } else { format!("Der Sold steigt bald auf {n} Taler pro Wache.") },
        ),
        Was::Soldlos(n, 0..2) => schlecht("grund", "keinsold", format!("Das Geld für den Sold von {n} reicht nicht.")),
        Was::Soldlos(n, _) => schlecht("grund", "keinsold", format!("{n} geht morgen, wenn der Sold ausbleibt.")),
        Was::Abgedankt(n) => schlecht("knopf", "wache", format!("{n} hat den Wachdienst aufgegeben.")),
        Was::Broeckelt(0..2) => schlecht("bau", "burg", "Für den Unterhalt der Burg fehlt Geld. Die Burg verfällt.".into()),
        Was::Broeckelt(_) => schlecht("bau", "burg", "Die Burg verfällt weiter. Sorge für Geld zum Unterhalt.".into()),
        Was::Auszug(n) => gut("knopf", "karte", format!("Deine Leute ziehen los, um das Gebiet „{n}“ abzustecken.")),
        Was::Gebiet(n) => gut("knopf", "karte", format!("Das Gebiet „{n}“ gehört jetzt dir.")),
        Was::Aufgenommen(f, k) => gut("knopf", "leute", format!("{k} lebt jetzt bei Familie {f}.")),
        Was::Schuerfer(n, true) => gut("knopf", "schuerfer", format!("Der Schürfer hat ein Vorkommen entdeckt. Dort gibt es {n}.")),
        Was::Versiegt(w) => schlecht("ware", &s(w.name()), format!("Die Ader für die Ware „{}“ ist erschöpft.", w.name())),
        Was::Schuerfer(n, _) => gut("knopf", "schuerfer", format!("Der Schürfer hat etwas anderes gefunden als erwartet. Es ist {n}.")),
        Was::Turm => gut("bau", "burg", "Der erste Turm unserer Burg steht. Heute Abend wird gefeiert!".into()),
        Was::Fest => {
            let tag = (m.zeit / regeln::TAG as f64) as u32;
            let text = match festzeit(tag) {
                Festzeit::Schlicht => "Heute Abend wird am Feuer gefeiert.".into(),
                // The stalls stay where they are and open again the next evening.
                Festzeit::Weihnacht if festzeit(tag + 1) == Festzeit::Weihnacht => format!("Der Weihnachtsmarkt öffnet ab heute jeden Abend um {:.0} Uhr.", regeln::fest::BEGINN),
                z => format!("Heute Abend ist {}.", z.name()),
            };
            gut("knopf", "fest", text)
        }
        Was::Neu(a) => gut("bau", &hausbild(*a), format!("Du kannst jetzt „{}“ bauen.", a.name())),
        Was::Vorfall(s, n) => gut("knopf", crate::tafel::antwort::blase(*s), anlass(*s, m.nr, n)),
        Was::Ausgang(s, n, k) => ausgang(*s, m.nr, n, *k),
        Was::Frage(f, n) => gut("knopf", "frage", frage(*f, n)),
        Was::Beschluss(f, n, weg) => gut("knopf", if weg.is_some() { "ja" } else { "plausch" }, beschluss(*f, n, *weg)),
        Was::Nachspiel(f, wo, n, froh) => Some(("grund", if *froh { "dank" } else { "groll" }.into(), nachspiel(*f, *wo, n, *froh), !froh)),
        Was::Vergessen(f, n, wie) => gut("grund", "wort", vergessen(*f, n, *wie)),
        Was::Vergehen(k, n) => {
            use regeln::vergehen::Kunde;
            let (ordner, bild) = match k {
                Kunde::Wahrheit => ("grund", "groll"),
                Kunde::Bande | Kunde::Wiedersehen => ("gesicht", "raeuber"),
                Kunde::Kundschafter => ("knopf", "ja"),
            };
            Some((ordner, bild.into(), kunde(*k, n), *k != Kunde::Kundschafter))
        }
        Was::Szene(nr, n) => gut("knopf", "plausch", geschichten::szene(*nr, m.nr, n)),
        Was::Geschafft(s, n) => match s {
            Schwung::Holz => gut("ware", "stamm", format!("Bis Mittag haben die Leute {} geschlagen.", stueck(*n as u32, Ware::Stamm))),
            Schwung::Essen => gut("ware", "fisch", format!("Bis Mittag haben die Leute {n} {} Essen hergestellt.", if *n == 1 { "Portion" } else { "Portionen" })),
            Schwung::Bauen => {
                gut("ware", "bretter", if *n == 1 { "Bis Mittag hat eine Person am Bau mitgeholfen.".into() } else { format!("Bis Mittag haben {n} Leute am Bau mitgeholfen.") })
            }
        },
        Was::Gegengabe(t) => gut("ware", "taler", format!("Der Nachbar bedankt sich und zahlt dir {t} Taler.")),
        Was::Gesund(n) => gut("grund", "wort", format!("{n} ist wieder gesund.")),
        Was::Auftrag(h, 1) => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("Du hast den Auftrag für {} erfüllt.", h.name())),
        Was::Auftrag(h, _) => schlecht("grund", "wortbruch", format!("Du hast den Auftrag für {} verfehlt.", h.name())),
        Was::Frei => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("{ort} ist frei! Für den Rang „Reichsstadt“ brauchst du eine fertige Stadtkirche.")),
        Was::Verdorben(x, n) => schlecht("ware", &s(x.name()), format!("Vom Vorrat ist etwas verdorben. Du verlierst {}.", stueck(*n as u32, *x))),
        Was::Ring(0) => gut("bau", "mauer", "Die Mauer um dein Dorf ist geschlossen.".into()),
        Was::Ring(1) => gut("bau", "mauer", "Die ganze Mauer ist jetzt aus Stein.".into()),
        Was::Ring(_) => gut("bau", "mauer", "Der Wehrgang ist fertig.".into()),
        Was::Hofoffen => gut("bau", "tor", "Das Burgtor ist offen, unsere Leute laufen in den Hof!".into()),
        Was::Bruch(Art::Tor) => schlecht("bau", "tor", "Das Tor ist durchbrochen!".into()),
        Was::Bruch(_) => schlecht("bau", "mauer", "Die Mauer hat eine Bresche!".into()),
        Was::Umgekehrt(n, warum, wer) => gut("knopf", "wache", umgekehrt(*n, *warum, wer, m.zeit)),
        Was::Abgezogen(n) => gut("knopf", "wache", if *n == 1 { "Ein Räuber gibt auf.".into() } else { format!("{n} Räuber geben auf.") }),
        Was::Kirche(a) => gut("bau", "stadtkirche", kirchenteil(*a).1.into()),
        Was::Pilger(t) => gut("bau", "stadtkirche", format!("Pilger haben {t} Taler gespendet.")),
        Was::Reichstag => gut("rang", "reichsstadt", "Der Reichstag findet statt. Nach den Beratungen wird gefeiert.".into()),
        Was::Fuhre(x, n, false) => gut("knopf", "karre", format!("Der Wagen aus dem Nachbargebiet ist mit einer Lieferung im Tal. Er bringt {}.", stueck(*n as u32, *x))),
        Was::Fuhre(x, n, true) => gut("ware", &s(x.name()), format!("Der Fuhrmann hat {} abgeladen.", stueck(*n as u32, *x))),
        Was::Geliefert(x, n, t) => gut("ware", &s(x.name()), format!("Du hast {} für {t} Taler erhalten.", stueck(*n as u32, *x))),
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
        Was::Krank(_) => format!("{} sind krank.", wer("Leute")),
        Was::Gesund(_) => format!("{} sind wieder gesund.", wer("Leute")),
        Was::Verwundet(_) => format!("{} sind verwundet.", wer("Leute")),
        Was::Koffer(_) => format!("{} wollen wegziehen.", wer("Familien")),
        Was::Bleibt(_) => format!("{} bleiben im Dorf.", wer("Familien")),
        Was::Wegzug(_) => format!("{} sind weggezogen.", wer("Familien")),
        Was::Zuzug(..) => format!("{} sind angekommen.", wer("Familien")),
        Was::Tot(_, t) => format!(
            "{} sind {}.",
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
    /// In the camp there is neither gate nor cellar, and whoever wants something waits at the fire. The first picture of all once said otherwise.
    #[test]
    fn im_lager_redet_keiner_vom_burgtor() {
        let mut w = regeln::Welt::gegruendet(3, &regeln::gruendung::Aufbruch::vorschlag(3));
        let fremd = |t: &str| ["Burg", "am Tor", "Am Tor", "vom Tor", "Keller", "Palas"].into_iter().find(|f| t.contains(f));
        let bitte = meldung_hier(&regeln::welt::Meldung { zeit: 0., was: Was::Bitte("Wolfram".into()), ort: [0.; 2], nr: 0 }, &w).unwrap().2;
        assert!(bitte.contains("am Feuer") && fremd(&bitte).is_none(), "{bitte}");
        let was = Was::Herrschaft(0, "Geiersthal".into(), regeln::herrschaft::Kunde::Bote(regeln::herrschaft::vertrag::Angebot::Bund));
        let bote = meldung_hier(&regeln::welt::Meldung { zeit: 0., was, ort: [0.; 2], nr: 0 }, &w).unwrap().2;
        assert!(bote.contains("bei den Zelten") && fremd(&bote).is_none(), "{bote}");
        // Nobody moves in where there is no house.
        w.familie_kommt(4);
        let kommt = meldung_hier(w.meldungen.iter().rev().find(|m| matches!(m.was, Was::Zuzug(..))).unwrap(), &w).unwrap().2;
        assert!(kommt.contains("Zelt") && !kommt.contains("zieht ein"), "{kommt}");
        let mut alle = std::collections::BTreeMap::new();
        for h in 0..24 * 16 {
            w.zeit = (h as f64 + 0.5) * regeln::TAG as f64 / 24.;
            for (s, f) in w.jetzt_erzaehlbar() {
                if !matches!(s, regeln::vorfall::Sache::Klein(k) if regeln::klein::KLEIN[k as usize].stadt) {
                    alle.insert((s.nummer(), f), s);
                }
            }
        }
        assert!(alle.len() > 60, "{}", alle.len());
        for ((_, f), s) in alle {
            let t = [
                geschichten::zettel(s, f, "Gerda|Hannes"),
                geschichten::sagt(s, f, "Gerda|Hannes", false),
                geschichten::sagt(s, f, "Gerda|Hannes", true),
                (0..3).map(|k| geschichten::antwort(s, f, "Gerda|Hannes", k)).collect(),
                (-1..4).filter_map(|k| geschichten::ausgang(s, f, "Gerda|Hannes", k)).collect(),
            ]
            .join(" ");
            assert_eq!(fremd(&t), None, "{s:?} {f}: {t}");
        }
    }
    #[test]
    fn der_maitanz_von_gestern_ist_nicht_heute_abend() {
        let mut w = regeln::Welt::neu(2);
        let tag = (0..60).find(|&t| festzeit(t) == Festzeit::Mai).unwrap();
        w.zeit = (tag as f64 + 0.8) * regeln::TAG as f64;
        let m = regeln::welt::Meldung { zeit: w.zeit, was: Was::Fest, ort: [0.; 2], nr: 0 };
        assert_eq!(meldung_hier(&m, &w).unwrap().2, "Heute Abend ist Maitanz.");
        w.zeit += regeln::TAG as f64;
        let gestern = meldung_hier(&m, &w).unwrap().2;
        assert!(gestern.contains("war Maitanz") && !gestern.contains("Heute"), "{gestern}");
    }
    /// After a big battle the line once ran across the whole screen.
    #[test]
    fn viele_gefallene_bleiben_eine_kurze_zeile() {
        assert_eq!(zeile(grab(2)), "Wir nehmen Abschied von den Gefallenen. Wir trauern um Kunigunde0 und Kunigunde1.");
        assert!(meldung_ganz(&[&grab(3)]).is_none());
        assert_eq!(zeile(grab(60)), "Wir nehmen Abschied von den Gefallenen. Wir trauern um Kunigunde0, Kunigunde1 und 58 andere.");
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
        assert_eq!(zeile(Was::Verwundet("Uta".into())), "Uta ist verwundet.");
        let zwei = [Was::Verwundet("Uta".into()), Was::Verwundet("Till".into()), Was::Verwundet("Uta".into())];
        assert_eq!(meldung_viele(&zwei.iter().collect::<Vec<_>>()).unwrap(), "Uta und Till sind verwundet.");
    }
}
