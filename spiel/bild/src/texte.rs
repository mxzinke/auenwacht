//! All words of the game. Few, and with a wink where a person speaks.
use crate::geschichten;
use regeln::bauen::Lage;
use regeln::bauen::Nein;
use regeln::festzeit::{Festzeit, festzeit};
use regeln::kirche::Abschnitt;
use regeln::leute::{Haltung, Mensch, Wer};
use regeln::nacht::Klatsch;
use regeln::nachtleben::Schwung;
use regeln::vorfall::{Fremd, Sache, Vorfall};
use regeln::welt::{Grund, Tod, Was};
use regeln::wunsch::Anliegen;
use regeln::{Art, Ware, Welt};

pub mod bote;
mod chronik;
mod denkt;
mod faelle;
mod gelegenheit;
mod handel;
mod handgriff;
mod haus;
mod kirche;
mod meldung;
mod nachspiel;
mod tut;
mod vergehen;
mod vollzug;
mod vorfall;
mod winter;
pub use self::{
    chronik::*, denkt::*, gelegenheit::*, handel::*, handgriff::*, haus::*, kirche::*, meldung::*, nachspiel::*, tut::*, vergehen::kunde, vollzug::spruch, vorfall::*, winter::*,
};

pub const JAHRESZEIT: [&str; 4] = ["Frühling", "Sommer", "Herbst", "Winter"];

/// "Uta, Till und Klaus".
pub fn und(namen: &[&str]) -> String {
    match namen {
        [] => String::new(),
        [a] => a.to_string(),
        [v @ .., z] => format!("{} und {z}", v.join(", ")),
    }
}
/// Wendelin's last entry.
pub fn ende(welt: &regeln::Welt) -> String {
    let kinder: Vec<&str> = welt.geschichte.abgeholt.iter().map(|n| n.as_str()).collect();
    if !kinder.is_empty() {
        let (wer, wohnt) = match kinder.len() {
            1 => (kinder[0].to_string(), "wohnt"),
            2..=4 => (und(&kinder), "wohnen"),
            n => (format!("Alle {n} Kinder"), "wohnen"),
        };
        return format!("{wer} {wohnt} nun bei der Tante. In {} lebt niemand mehr.", welt.ortsname());
    }
    format!("In {} lebt niemand mehr.", welt.ortsname())
}
/// When the next family arrives, as short as a label.
pub fn ankunft(welt: &Welt) -> String {
    match welt.naechster_zuzug() {
        (0, h) => format!("Heute, {h} Uhr"),
        (_, h) => format!("Morgen, {h} Uhr"),
    }
}
fn vorne_gross(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str())
}
pub fn in_tagen(n: u32) -> String {
    match n {
        0 => "heute".into(),
        1 => "morgen".into(),
        n => format!("in {n} Tagen"),
    }
}
/// The next version whenever there is something new to say, so that nothing comes twice before all had their turn.
fn reihum<'a>(fach: usize, anlass: u64, worte: &[&'a str]) -> &'a str {
    thread_local! {
        static DRAN: std::cell::Cell<[(u64, usize); 8]> = const { std::cell::Cell::new([(u64::MAX, usize::MAX); 8]) };
    }
    let mut d = DRAN.get();
    if d[fach].0 != anlass {
        // Not every village starts with the same one.
        let nr = if d[fach].1 == usize::MAX { (anlass >> 32) as usize } else { d[fach].1 + 1 };
        d[fach] = (anlass, nr);
        DRAN.set(d);
    }
    worte[d[fach].1 % worte.len()]
}
/// One of several ways to put it. The same number always picks the same one.
pub fn fassung<'a>(nr: u64, worte: &[&'a str]) -> &'a str {
    worte[(nr % worte.len() as u64) as usize]
}
thread_local! {
    static VERSUCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
/// After every try in vain the next word is another one.
pub fn vergeblich() {
    VERSUCH.set(VERSUCH.get() + 1);
}
/// Why it does not go.
pub fn nein(n: Nein) -> &'static str {
    let w: &[&'static str] = match n {
        Nein::Fremd => &["Dieses Gebiet gehört dir noch nicht.", "Wähle einen Platz auf deinem Land.", "Du kannst nur auf eigenem Land bauen."],
        Nein::Wasser => &["Hier steht Wasser. Such einen trockenen Platz.", "Hier ist zu viel Wasser.", "Such einen Platz auf trockenem Boden."],
        Nein::Hang => &["Dieser Hang ist zu steil.", "Hier ist es zu steil zum Bauen.", "Such einen flacheren Platz."],
        Nein::Belegt => &["Hier ist kein Platz frei.", "Diese Stelle ist schon belegt.", "Hier ist es zu eng."],
        Nein::Fels => &["Hier ist Fels im Weg.", "Auf diesem Fels kannst du nicht bauen.", "Such einen Platz ohne Felsen."],
        Nein::KeinWeg => &["Hier führt kein Weg hin.", "Diese Stelle ist zu Fuß unerreichbar."],
        Nein::KeinWasser => &["Bau näher am Wasser.", "Hier fehlt der Zugang zum Wasser.", "Wähle einen Platz am Ufer."],
        Nein::KeinFels => &["Hier fehlt ein Fels zum Abbau.", "Such einen Platz am Fels.", "Bau näher am Fels."],
        Nein::ZuWeit => &["Dieser Platz ist zu weit entfernt.", "Wähle eine Stelle näher am Ziel."],
        Nein::Voll => &["Hier ist alles besetzt.", "Hier ist kein Platz mehr frei."],
        Nein::Gesperrt => &["Das ist noch gesperrt.", "Das steht dir noch nicht zur Verfügung."],
        Nein::Taler => &["Dafür hast du zu wenig Taler.", "Dafür reicht dein Geld nicht.", "Dir fehlen Taler."],
        Nein::Mauer => &["Hier brauchst du ein Tor.", "Setz zuerst ein Tor in die Mauer.", "Durch die Mauer kommst du nur am Tor."],
        Nein::MehrZwang => &["Jetzt kommen weniger Freiwillige. Prüfe die Zahl, bevor du mehr Leute zum Dienst zwingst."],
        Nein::Waffen => &["Dafür liegen zu wenig Waffen im Lager.", "Dir fehlen Waffen.", "Lass erst mehr Waffen schmieden."],
        Nein::Leute => &["So viele Leute hast du nicht frei.", "Dafür fehlen dir Leute."],
        Nein::Luecke => &["Hier bleibt eine Lücke.", "An dieser Stelle lässt sich der Ring nicht schließen."],
        n => return kurz(n),
    };
    fassung(VERSUCH.get(), w)
}
/// The same in two or three words, beside a sign: what is wrong with the spot under the mouse.
pub fn kurz(n: Nein) -> &'static str {
    match n {
        Nein::Fremd => "nicht dein Land",
        Nein::Wasser => "steht im Wasser",
        Nein::Hang => "zu steil",
        Nein::Haus => "Haus im Weg",
        Nein::Dach => "Dach stößt an",
        Nein::Garten => "Garten im Weg",
        Nein::Fluegel => "Flügel im Weg",
        Nein::Strasse => "auf der Straße",
        Nein::Burgtor => "vor dem Burgtor",
        Nein::Brunnen => "am Brunnen",
        Nein::Kapelle => "an der Kapelle",
        Nein::Lager => "hier stehen die Zelte",
        Nein::Tuer => "Tür versperrt",
        Nein::Steg => "Steg zu nah",
        Nein::Fels => "auf Fels",
        Nein::KeinWeg => "kein Weg hin",
        Nein::KeinWasser => "zu weit vom Wasser",
        Nein::KeinFels => "zu weit vom Fels",
        Nein::KeineAder => "braucht eine Ader",
        Nein::OhneHaus => "Haupthaus fehlt",
        Nein::Waffen => "zu wenig Waffen",
        Nein::MehrZwang => "weniger Freiwillige als angekündigt",
        Nein::Leute => "zu wenig Leute",
        Nein::Voll => "Haupthaus voll",
        Nein::ZuWeit => "zu weit",
        Nein::Gesperrt => "noch nicht",
        Nein::Taler => "zu teuer",
        Nein::Luecke => "mit Lücke",
        Nein::Mauer => "nur durchs Tor",
        Nein::Belegt => "kein Platz",
    }
}
/// The same, and a workshop says by name which house has to come first.
pub fn einwand(welt: &Welt, n: Nein, a: Art) -> String {
    let Some(h) = a.plan().an.first().filter(|_| matches!(n, Nein::OhneHaus | Nein::Voll)) else { return kurz(n).into() };
    let baut = welt.bauten.iter().any(|b| a.plan().an.contains(&b.art) && !b.fertig() && !b.abriss);
    match n {
        _ if baut => format!("{} noch im Bau", h.name()),
        Nein::OhneHaus => format!("erst {} bauen", h.name()),
        _ => format!("{} hat keinen Platz mehr", h.name()),
    }
}
/// The sign to it. A house that is in the way shows itself.
pub fn grundzeichen(n: Nein, a: Art, schuld: Option<Art>) -> crate::rat::Zeichen {
    use crate::rat::hausbild;
    match n {
        Nein::Fremd => ("knopf", "karte".into()),
        Nein::Wasser => ("grund", "matsch".into()),
        Nein::Hang => ("platz", "hang".into()),
        Nein::Dach => ("grund", "dach".into()),
        Nein::Garten => ("ware", "kohl".into()),
        Nein::Fluegel => hausbild(Art::Muehle),
        Nein::Haus | Nein::Tuer | Nein::Steg => schuld.map_or(("knopf", "nein".into()), hausbild),
        Nein::Strasse => hausbild(Art::Weg),
        Nein::Burgtor => hausbild(Art::Burg),
        Nein::Brunnen => hausbild(Art::Brunnenhaus),
        Nein::Kapelle => hausbild(Art::Stadtkirche),
        Nein::Lager => ("grund", "warm".into()),
        Nein::Fels => ("ware", "stein".into()),
        Nein::KeinWeg => ("knopf", "weg".into()),
        Nein::KeinWasser => ("ware", "fisch".into()),
        Nein::KeinFels => hausbild(Art::Steinbruch),
        Nein::KeineAder => ("knopf", "schuerfer".into()),
        Nein::OhneHaus | Nein::Voll => a.plan().an.first().map_or(("knopf", "nein".into()), |h| hausbild(*h)),
        Nein::Taler => ("ware", "taler".into()),
        _ => ("knopf", "nein".into()),
    }
}
/// What the place has become.
pub fn rangwort(r: regeln::wunsch::Rang) -> &'static str {
    use regeln::wunsch::Rang::*;
    match r {
        Reichsstadt => "eine Reichsstadt",
        Stadt => "eine Stadt",
        Marktflecken => "ein Marktflecken",
        Dorf => "ein Dorf",
        Hofdorf => "ein Hofdorf",
        Weiler => "ein Weiler",
    }
}
/// Every valley brings a name of its own.
pub fn ortsname(saat: u64) -> &'static str {
    ORTE[((saat / 3 * 7 + saat % 3 * 5) % ORTE.len() as u64) as usize]
}
/// Names for whoever cannot decide.
pub const ORTE: [&str; 24] = [
    "Hinterpfütz",
    "Oberlurch",
    "Klein Matsch",
    "Bad Gurgel",
    "Rübenau",
    "Krähwinkel",
    "Dreckenfurt",
    "Unterholz",
    "Schnarchbach",
    "Hühnerwalde",
    "Moosbüttel",
    "Kaltfuß",
    "Bröseln am Bach",
    "Zankhausen",
    "Ochsenrülps",
    "Groß Schweigen",
    "Pfannenstiel",
    "Wackelstein",
    "Ziegenruh",
    "Humpeln",
    "Suppengrün",
    "Birkenknie",
    "Nasenbach",
    "Letztes Bier",
];
pub const KIES: &str = "Für einen Kiesweg brauchst du wenig Stein. Er macht den Weg bei Regen leichter passierbar.";
pub const PFLASTER: &str = "Auf Pflaster kommen die Karren auch bei Regen gut voran.";
pub const HAUPTSTRASSE: &str = "Die Hauptstraße verbindet das Burgtor über den Markt mit dem Lager. Händler verlangen dann weniger.";
/// Why just this shelf was robbed, and what helps against it.
pub const VOLL: &str = "Volle Lager locken Diebe an. Bau ein weiteres Lager, um die Vorräte zu verteilen.";
pub const DUNKEL: &str = "Hier ist es nachts stockfinster. Ein Wachturm oder ein bewohntes Haus macht Licht.";
pub const UNBEWACHT: &str = "Hier fehlt eine Wache. Stell einen Wachturm in der Nähe auf und besetze ihn.";
/// What Wendelin says about a year as a whole: the most important first.
pub fn jahresspruch(j: &regeln::jahr::Seite) -> (&'static str, &'static str) {
    let (tot, neu, rest) = (j.gestorben.len(), j.geboren.len(), j.ein - j.aus);
    let aus = |miene, x: &[&'static str]| (miene, x[j.jahr as usize % x.len()]);
    match () {
        _ if tot >= 5 => aus("still", &["In diesem Jahr sind viele Menschen aus unserem Dorf gestorben.", "Wir haben dieses Jahr viele Menschen verloren."]),
        _ if j.fehde.is_some_and(|f| f.1) => aus("froh", &["Zum Glück haben wir die Fehde gewonnen.", "Wir haben die Fehde gewonnen, Herrschaft."]),
        _ if j.fehde.is_some() => aus("ernst", &["Leider haben wir die Fehde verloren.", "Die Fehde haben wir verloren, Herrschaft."]),
        _ if j.streng => aus("besorgt", &["So kalt wie in diesem Winter war mir schon lange nicht mehr.", "Wir haben einen harten Winter hinter uns."]),
        _ if rest < -80 => {
            aus("besorgt", &["In diesem Jahr haben wir mehr ausgegeben als eingenommen.", "Dieses Jahr sind mehr Taler aus der Truhe gewandert, als hineingekommen sind."])
        }
        _ if neu >= 4 => aus(
            "froh",
            &[
                "So viele Kinder sind dieses Jahr zur Welt gekommen, dass ich kaum mit dem Eintragen nachkam.",
                "Für all die Kinder, die heuer zur Welt kamen, brauchten wir wenigstens vier neue Wiegen.",
            ],
        ),
        _ if j.gebaut.len() >= 12 => aus(
            "froh",
            &["Bei all den neuen Häusern hätt ich mich im eigenen Dorf beinahe verlaufen.", "Ein Dutzend Bauten haben wir dieses Jahr vollendet, wenn nicht noch mehr!"],
        ),
        _ => aus(
            "vogt",
            &[
                "Ich hab Euch aufgeschrieben, was in diesem Jahr bei uns im Dorf los war.",
                "Hier könnt Ihr in Ruhe nachlesen, wie es uns dieses Jahr ergangen ist.",
                "Wollt Ihr mal sehen, was ich dieses Jahr alles ins Buch eingetragen hab?",
            ],
        ),
    }
}
/// The one thing everybody still talks about.
pub fn komisch(k: &regeln::jahr::Komisch) -> Option<String> {
    meldung(&regeln::welt::Meldung { zeit: 0., was: k.was.clone(), ort: [0.; 2], nr: k.nr }, "").map(|m| if m.2.ends_with(['.', '!', '?']) { m.2 } else { m.2 + "." })
}
/// Everybody by name, however many: only for hints, which break their lines.
pub fn aufzaehlung(n: &[String]) -> String {
    und(&n.iter().map(String::as_str).collect::<Vec<_>>())
}
/// The same for a line that has to stay short: beyond three only the first two by name.
pub fn namen_kurz(n: &[String]) -> String {
    match n {
        [a, b, rest @ ..] if rest.len() > 1 => format!("{a}, {b} und {} andere", rest.len()),
        _ => aufzaehlung(n),
    }
}

pub fn talspruch(tal: regeln::tal::Talart) -> &'static str {
    use regeln::tal::Talart::*;
    match tal {
        Auental => "Hier findest du von allem etwas. Das Tal eignet sich gut für dein erstes Dorf.",
        Weiherfeld => "Hier gibt es guten Ackerboden. Achte bei der Platzwahl auf genug Bauholz.",
        Steingrund => "Hier findest du Erz in der Nähe. Plane früh, wie du die Leute mit Essen versorgst.",
        Flusstal => "Am Fluss liegen fruchtbare Böden. Achte auf die Wege zum anderen Ufer.",
        Moor => "Im Moor gibt es viel Fisch. Such nach festem Boden zum Bauen.",
    }
}
/// The day every village begins, on the deed and before setting out. The calendar has it from here.
pub const GRUENDUNGSTAG: &str = "1. April 1404";
/// „April 1404“, as in the bar at the top.
pub fn datum(tag: u32) -> String {
    regeln::kalender::Datum::von(tag).im_kalender()
}

/// What waits for its date.
pub fn termin(t: regeln::termine::Termin) -> &'static str {
    use regeln::termine::Termin::*;
    match t {
        Fruehling => "Frühlingsanfang",
        Maitanz => "Maitanz",
        Maimarkt => "Maimarkt",
        Schur => "Schafschur",
        Johanni => "Johannisfeuer",
        Saat => "Letzte Saat",
        Reichstag => "Reichstag",
        Ernte => "Kornernte",
        Kohl => "Kohlernte",
        Erntedank => "Erntedank",
        Jahrmarkt => "Jahrmarkt",
        Weihnachtsmarkt => "Weihnachtsmarkt",
        Winter => "Winter",
    }
}
/// How long until winter, or how much of it is left.
pub fn winterfrist(welt: &Welt) -> String {
    use regeln::kalender::{Datum, WINTER, naechster};
    let bis = |im: u32| {
        let tag = naechster(welt.tag() + 1, im);
        (Datum::von(tag).kurz(), in_tagen(tag - welt.tag()))
    };
    if welt.jahreszeit() == 3 {
        let (am, wann) = bis(0);
        format!("Der Frühling beginnt {am}, {wann}.")
    } else {
        let (am, wann) = bis(WINTER);
        format!("Der Winter beginnt {am}, {wann}.")
    }
}
