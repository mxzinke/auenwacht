//! What is behind a quarrel, and how it comes up again days later. Buttons and hints speak plainly.
use super::gelegenheit::frage;
use regeln::faelle::Woran;
use regeln::gelegenheit::Fall;
use regeln::nachspiel::{Ausweg, Wo};
use regeln::{Art, Ware};

/// The sign, a few words beside it, and what would help.
pub fn woran(w: Woran) -> ((&'static str, String), String, String) {
    use Woran::*;
    let s = crate::tafel::schluessel;
    let g = |z: &str, wort: &str, hilft: &str| (("grund", z.to_string()), wort.to_string(), hilft.to_string());
    match w {
        Nah => (("bau", "wohnhaus".into()), "Sie wohnen dicht an dicht".into(), "Weiter auseinander gebaut hören die Nachbarn weniger voneinander.".into()),
        KeinDach => g("keindach", "Es fehlt ein eigenes Dach", "Ein Wohnhaus für jede Familie hilft."),
        Voll => (("bau", "wohnhaus".into()), "Unter dem Dach ist es zu eng".into(), "Ein weiteres Wohnhaus schafft Platz.".into()),
        Fehlt(a) => (("bau", s(a.name())), format!("Hier fehlt: {}", a.name()), format!("Steht der Bau „{}“, ist der Ärger vorbei.", a.name())),
        NurEins(Art::Fischer) => (("bau", "fischer".into()), "Es gibt nur einen Steg".into(), "Ein zweiter Steg beendet den Streit.".into()),
        NurEins(a) => (("bau", s(a.name())), format!("Nur einmal da: {}", a.name()), format!("Ein zweites Mal „{}“ beendet den Streit.", a.name())),
        Bei(a) => (("bau", s(a.name())), "Die Werkstatt ist zu nah".into(), format!("Abstand zu „{}“ hilft beim nächsten Haus.", a.name())),
        Knapp(w, _) => (("ware", s(w.name())), format!("{} ist knapp", mehr(w)), "Mit vollem Lager gibt es diesen Streit nicht.".into()),
        Hunger => g("hunger", "Das Essen ist knapp", "Mit mehr Vorrat gibt es diesen Streit nicht."),
        Haende => (("lage", "keinehand".into()), "Es gibt zu viel Arbeit".into(), "Nicht jeder Arbeitsplatz ist besetzt. Neue Familien helfen.".into()),
        Zwist => g("zank", "Die zwei mögen sich nicht", "Ein Fest oder ein guter Ausgleich bringt sie zusammen."),
        Freunde => g("wort", "Die zwei sind gute Freunde", ""),
        Abgabe => g("steuer", "Auf den Lohn fällt Steuer an", "Die Familie hat seit der letzten Runde etwas verdient."),
        Ruecklage => g("steuer", "Die Rücklage ist angebrochen", "In der Truhe liegt weniger als die gewählte Rücklage."),
        Steuer => g("steuer", "Die Steuer drückt", "Bei höchstens zehn Prozent murrt keiner."),
        Unmut => g("groll", "Im Dorf ist man unzufrieden", "Je beliebter du bist, desto seltener kommt das vor."),
        Krank => g("krank", "Jemand ist krank", ""),
        Genug => (("lage", "genug".into()), "Bei uns gibt es genug".into(), "Das spricht sich herum.".into()),
        Dank => g("dank", "Man ist dir dankbar", ""),
        Name => (("knopf", "klatsch".into()), "So redet man über dich".into(), "Dein Ruf kommt von deinen Entscheidungen.".into()),
        Zeit => (("zeit", "sonnenuhr".into()), "Das liegt an der Jahreszeit".into(), String::new()),
    }
}
fn mehr(w: Ware) -> &'static str {
    match w {
        Ware::Stamm => "Bauholz",
        Ware::Stein => "Baustein",
        Ware::Bretter => "Schnittholz",
        w => w.name(),
    }
}
/// `namen`: whoever it comes up with, then the names of the old question.
pub fn nachspiel(was: Fall, wo: Wo, namen: &str, froh: bool) -> String {
    let (n, alt) = namen.split_once('|').unwrap_or((namen, ""));
    let sache = frage(was, alt);
    let was = match (wo, froh) {
        (Wo::Tuer, true) => format!("{n} hat die Steuer auf den Pfennig genau hingelegt."),
        (Wo::Tuer, false) => format!("Bei {n} lagen leider nur drei Pfennige im Topf."),
        (Wo::Aufgebot, true) => format!("Aus dem Haus von {n} kam gleich jemand mit."),
        (Wo::Aufgebot, false) => format!("Aus dem Haus von {n} wollte keiner mitkommen."),
        (Wo::Arbeit, true) => format!("{n} hat dir einen Arm voll Brennholz vor die Tür gelegt."),
        (Wo::Arbeit, false) => format!("{n} hat sich hingesetzt und will heut nicht arbeiten."),
        (Wo::Familien, true) => format!("{n} ist den Nachbarn vor aller Augen um den Hals gefallen."),
        (Wo::Familien, false) => format!("{n} hat sich mit den Nachbarn schon wieder in den Haaren."),
    };
    format!("{was} Das kommt noch von neulich: „{sache}“")
}
pub fn vergessen(was: Fall, wer: &str, wie: Ausweg) -> String {
    let _ = was;
    match wie {
        Ausweg::Geholfen => format!("{wer} ist wieder gut auf dich zu sprechen, weil du diesmal geholfen hast."),
        Ausweg::Behoben => format!("Worüber sich {wer} geärgert hat, das gibt es nicht mehr. Der alte Streit ist vergessen."),
        Ausweg::Fest => format!("{wer} hat beim Fest mitgetanzt und den alten Ärger dabei vergessen."),
    }
}
#[test]
fn alles_wird_gesagt() {
    use regeln::faelle::FAELLE;
    for (k, f) in FAELLE.iter().enumerate() {
        for w in f.woran {
            let ((ordner, bild), wort, _) = woran(*w);
            let da = format!("{}/../godot/tafel/{ordner}/{bild}.png", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&da).exists(), "Fall {k}: {da}");
            assert!(wort.chars().count() <= 34, "{wort}");
        }
        for wo in [Wo::Tuer, Wo::Aufgebot, Wo::Arbeit, Wo::Familien] {
            for froh in [true, false] {
                let t = nachspiel(Fall::Dorf(k as u8), wo, "Walburga|Hildegard|Eberhard", froh);
                assert!(!t.contains(['{', '|']) && t.chars().count() <= 170, "{t}");
            }
        }
    }
}
