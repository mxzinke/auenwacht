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

mod denkt;
mod handel;
mod haus;
mod kirche;
mod meldung;
mod vorfall;
pub use self::{denkt::*, handel::*, haus::*, kirche::*, meldung::*, vorfall::*};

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
        return format!(
            "{wer} {wohnt} jetzt bei der Muhme, gleich hinter dem Hügel. Ich hab sie bis zum Bach gebracht. Es gibt dort einen warmen Ofen, eine dicke Katze und jeden Abend Suppe. Um die Gräber hier kümmere ich mich. {} war ein gutes Dorf.",
            welt.ortsname()
        );
    }
    format!("Herrschaft? Hier ist keiner mehr. Ich bin zweimal von Tür zu Tür. Den Schlüssel von {} hab ich noch. Ich behalt ihn, wenn es recht ist.", welt.ortsname())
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
        Nein::Fremd => &["Nicht unser Land", "Das gehört dem Nachbarn, und der zählt nach", "Fremder Boden"],
        Nein::Wasser => &["Zu nass", "Da steht Wasser", "Das schwimmt uns weg"],
        Nein::Hang => &["Zu steil", "Da rollt der Tisch zur Tür hinaus", "Such was Flacheres"],
        Nein::Belegt => &["Hier ist kein Platz", "Da steht schon was", "Zu eng"],
        Nein::Fels => &["Blanker Fels", "Da bricht der Spaten", "Fels. Der Spaten sagt nein"],
        Nein::KeinWeg => &["Da führt kein Weg hin", "Hinfliegen kann nur die Krähe"],
        Nein::KeinWasser => &["Das muss ans Wasser", "Hier ist es trocken", "Näher ans Ufer"],
        Nein::KeinFels => &["Das braucht Fels", "Hier ist nur Wiese", "Näher an die Steine"],
        Nein::ZuWeit => &["Zu weit weg", "So weit läuft keiner"],
        Nein::Voll => &["Hier ist alles besetzt", "Kein Platz mehr an der Werkbank"],
        Nein::Gesperrt => &["Das geht noch nicht", "Dafür ist es zu früh"],
        Nein::Taler => &["Dafür reichen die Taler nicht", "Der Beutel sagt nein", "Zu teuer für uns"],
        Nein::Mauer => &["Nur durchs Tor", "Setz erst ein Tor", "Erst ein Tor!"],
        Nein::Ausverkauft => &["So viel ist nicht auf dem Wagen", "Nicht genug da"],
        Nein::Luecke => &["Da bleibt eine Lücke", "An einer Stelle ging es nicht"],
    };
    fassung(VERSUCH.get(), w)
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
pub const KIES: &str = "Trockene Schuhe für wenig Stein. Knirscht, wenn der Dieb kommt.";
pub const PFLASTER: &str = "Hier rollt der Karren von allein. Fast. Der Regen läuft ab und der Vogt rutscht aus.";
pub const HAUPTSTRASSE: &str = "Die Hauptstraße: vom Burgtor über den Markt zu Lager und Hafen. Händler verlangen dann weniger.";
/// Why just this shelf was robbed, and what helps against it.
pub const VOLL: &str = "Das Regal platzt, das spricht sich herum. Ein zweites Lager verteilt die Versuchung.";
pub const DUNKEL: &str = "Hier ist es nachts stockfinster. Ein Wachturm oder ein bewohntes Haus macht Licht.";
pub const UNBEWACHT: &str = "Keine Wache weit und breit. Nur ein Igel, und der hat geschlafen.";
/// What Wendelin says about a year as a whole: the most important first.
pub fn jahresspruch(j: &regeln::jahr::Seite) -> (&'static str, &'static str) {
    let (tot, neu, rest) = (j.gestorben.len(), j.geboren.len(), j.ein - j.aus);
    let aus = |miene, x: &[&'static str]| (miene, x[j.jahr as usize % x.len()]);
    match () {
        _ if tot >= 5 => aus("still", &["Ein schweres Jahr. Ich lese die Namen nicht vor, ich kenne sie auswendig.", "Dieses Jahr lese ich leise."]),
        _ if j.fehde.is_some_and(|f| f.1) => aus("froh", &["Wir haben eine Fehde gewonnen. Der Hof war noch nie so sauber.", "Gewonnen! Ich habe vorn gestanden. Vorn im Keller."]),
        _ if j.fehde.is_some() => aus("ernst", &["Die Fehde lassen wir weg. Ich habe die Seite zugeklebt.", "Verloren haben wir auch. Aber mit Haltung. Ich hatte Rücken."]),
        _ if j.streng => aus(
            "besorgt",
            &["Der Winter war so kalt, dass meine Witze liegen geblieben sind. Hier sind sie.", "Ein harter Winter. Mein Knie hatte recht und ist jetzt unausstehlich."],
        ),
        _ if rest < -80 => aus("besorgt", &["Der Beutel ist leichter. Das ist gut für den Rücken.", "Wir haben mehr ausgegeben als gehabt. Das muss man erst einmal können."]),
        _ if neu >= 4 => aus("froh", &["So viele Kinder! Ich habe beim Zählen Lärm für zwei gerechnet.", "Es gibt mehr Wiegen als Hocker. Ich stehe jetzt."]),
        _ if j.gebaut.len() >= 12 => {
            aus("froh", &["Gebaut haben wir. Ich habe zweimal nicht heimgefunden.", "Überall Häuser. Wo früher meine Bank stand, wohnt jetzt ein Müller."])
        }
        _ => aus(
            "vogt",
            &[
                "Ein ruhiges Jahr. Ich habe es trotzdem aufgeschrieben, die Tinte war offen.",
                "Nichts ist umgefallen. Ich auch nicht. Ein gutes Jahr.",
                "Alle sind satt, keiner brennt. So darf es weitergehen.",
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
        Auental => "Von allem etwas. Wer noch nie ein Dorf hatte, fängt hier an.",
        Weiherfeld => "Brot, so weit man schaut. Nur woraus baut man die Scheune?",
        Steingrund => "Erz vor der Haustür. Satt wird davon allerdings keiner.",
        Flusstal => "Fette Ufer, ein Fluss mittendurch. Das Beste liegt immer drüben.",
        Moor => "Torf und Fisch genug. Festen Boden muss man suchen, die Stiefel auch.",
    }
}
/// "Sommer 2, Jahr 1", as on the sundial.
pub fn datum(tag: u32, jahr: u32) -> String {
    format!("{} {}, Jahr {jahr}", JAHRESZEIT[(tag / 4 % 4) as usize], tag % 4 + 1)
}
