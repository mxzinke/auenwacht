//! What the messengers of the other lords say before our castle.
use regeln::herrschaft::Herrschaft;
use regeln::herrschaft::vertrag::Angebot;
use regeln::leute::Wer;

pub fn spruch(h: &Herrschaft, was: &Angebot) -> String {
    let t = worte(h, was);
    if h.haus.herr.wer != Wer::Frau {
        return t;
    }
    // Where a lady rules.
    [("ein Herr ", "eine Herrin "), ("ein Herr,", "eine Herrin,"), (" Er möcht", " Sie möcht"), ("lässt er ", "lässt sie "), ("soll ich ihm", "soll ich ihr")]
        .iter()
        .fold(t, |t, (a, b)| t.replace(a, b))
}
fn worte(h: &Herrschaft, was: &Angebot) -> String {
    match *was {
        Angebot::Geschenk(n) => format!("Die {n} Taler schickt Euch mein Herr, einfach so. Er möcht gern gut mit Euch auskommen."),
        Angebot::Handel(w, n, t) => format!("Wir haben dies Jahr mehr {} als wir brauchen. Wollt Ihr {n} Lasten für {t} Taler haben? Ich hab sie gleich dabei.", w.name()),
        Angebot::Frieden(0) => "Mein Herr will keinen Streit mehr. Wollen wir uns wieder vertragen?".into(),
        Angebot::Frieden(n) => format!("Es sind genug Leute gestorben. Mein Herr gibt Euch {n} Taler, wenn Ihr uns in Frieden lasst. Schlagt Ihr ein?"),
        Angebot::Bund => "Allein kommt keiner von uns weit, wenn's hart wird. Wollen wir uns gegenseitig helfen?".into(),
        Angebot::Tribut(n) => format!("Mein Herr will jede Jahreszeit {n} Taler von Euch, dann lässt er Euch in Ruhe. Was soll ich ihm ausrichten?"),
        Angebot::Abgabe(..) => "Hier sind die Abgaben. Wo soll ich abladen?".into(),
        Angebot::Heirat(n) => {
            let wer = h.heiratsfaehig().map_or("eins der Kinder", |k| h.haus.kinder[k].name.as_str());
            format!(
                "Mein Herr würde {wer} gern in Euer Haus verheiraten und gibt {n} Taler Mitgift dazu. Vier Jahre lang stehen wir uns dann bei, wenn jemand angreift. Wärt Ihr dazu bereit?"
            )
        }
    }
}
/// The two answers, as one would call them down from the gate.
pub fn ja(was: &Angebot) -> &'static str {
    match was {
        Angebot::Geschenk(_) => "Richte schönen Dank aus!",
        Angebot::Handel(..) => "Ja, lad gleich hier ab",
        Angebot::Frieden(_) => "Gut, vertragen wir uns",
        Angebot::Bund => "Ja, wir halten zusammen",
        Angebot::Tribut(_) => "Na gut, wir zahlen",
        Angebot::Heirat(_) => "Ja, dann feiern wir bald Hochzeit",
        Angebot::Abgabe(..) => "Stell es zum Lager",
    }
}
pub fn nein(was: &Angebot) -> &'static str {
    match was {
        Angebot::Geschenk(_) => "Nimm es wieder mit, wir brauchen nichts",
        Angebot::Handel(..) => "Nein danke, wir haben genug",
        Angebot::Frieden(_) => "Nein, dafür ist zu viel passiert",
        Angebot::Bund => "Lieber nicht, wir bleiben für uns",
        Angebot::Tribut(_) => "Von uns gibt es keinen Taler",
        Angebot::Heirat(_) => "Nein, daraus wird leider nichts",
        Angebot::Abgabe(..) => "Behaltet es dieses Mal",
    }
}
