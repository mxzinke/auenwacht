//! What the messengers of the other lords say before our castle.
use regeln::herrschaft::Herrschaft;
use regeln::herrschaft::vertrag::Angebot;

pub fn spruch(h: &Herrschaft, was: &Angebot) -> String {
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
            format!("Mein Herr lässt fragen, ob {wer} bei Euch einheiraten darf. {n} Taler kommen als Mitgift mit. Was meint Ihr?")
        }
    }
}
