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
        Angebot::Weingabe => "Mein Herr schickt Euch ein Fass Wein.".into(),
        Angebot::Geschenk(n) => format!("Diese {n} Taler schickt Euch mein Herr als Gabe. Er möcht gern in guter Nachbarschaft mit Euch leben."),
        Angebot::Handel(w, n, t) => format!("Wir haben heuer mehr {} als wir brauchen. Wollt Ihr {n} Lasten für {t} Taler? Ich hab sie gleich mitgebracht.", w.name()),
        Angebot::Frieden(0) => "Mein Herr ist des Streitens müde. Wollen wir uns nicht wieder vertragen?".into(),
        Angebot::Frieden(n) => format!("Es sind genug Leute gestorben. Mein Herr gibt Euch {n} Taler, so Ihr uns in Frieden lasst. Schlagt Ihr ein?"),
        Angebot::Bund => "Kommt es hart, so steht keiner von uns gern allein. Wollen wir einander beistehen?".into(),
        Angebot::Tribut(n) => format!("Mein Herr verlangt zu jeder Jahreszeit {n} Taler von Euch, dann lässt er Euch in Frieden. Was soll ich ihm ausrichten?"),
        Angebot::Abgabe(..) => "Hier sind die Abgaben. Wo soll ich abladen?".into(),
        Angebot::Heirat(n) => {
            let wer = h.heiratsfaehig().map_or("eins der Kinder", |k| h.haus.kinder[k].name.as_str());
            format!(
                "Mein Herr möcht {wer} gern in Euer Haus verheiraten, mit {n} Talern Mitgift. Vier Jahre lang stehen wir einander bei, falls man uns angreift. Willigt Ihr ein?"
            )
        }
    }
}
/// What a lord wants who has beaten us, how much of it we do not have, and until when he waits.
pub fn forderung(h: &Herrschaft, taler: i32, gebiet: Option<&str>, hat: i32, frist: &str) -> String {
    let (er, ihre) = if h.haus.herr.wer == Wer::Frau { ("sie", "ihre") } else { ("er", "seine") };
    let oder = gebiet.map_or(String::new(), |g| format!(" oder {g} hergebt"));
    let fehlt = match taler - hat {
        ..=0 => "So viel habt Ihr beisammen.".to_string(),
        1 => "Euch fehlt noch ein Taler.".into(),
        n => format!("Euch fehlen noch {n} Taler."),
    };
    let sonst = if gebiet.is_none() && hat < taler { format!(" Habt Ihr nicht genug, nimmt {er}, was da ist.") } else { String::new() };
    format!("{} zieht {ihre} Leute ab, wenn Ihr {taler} Taler zahlt{oder}. {fehlt} Bis {frist} habt Ihr Zeit.{sonst}", h.haus.herr.name)
}
/// What happens if nobody answers and the thalers do not suffice.
pub fn sonst(h: &Herrschaft, gebiet: &str, fehlt: i32, frist: &str) -> String {
    let er = if h.haus.herr.wer == Wer::Frau { "sie" } else { "er" };
    format!("Uns fehlen noch {fehlt} Taler. Haben wir sie bis {frist} nicht beisammen, nimmt {er} sich {gebiet}.")
}
/// A moment of today or tomorrow, as people say it who have no clock.
pub fn frist(jetzt: f64, bis: f64) -> String {
    let tag = |z: f64| (z / regeln::TAG as f64) as u32;
    let wann = match regeln::welt::stunde_um(bis) {
        ..10. => "früh",
        10. ..14. => "Mittag",
        14. ..18. => "Nachmittag",
        18. ..22. => "Abend",
        _ => "Nacht",
    };
    match tag(bis).saturating_sub(tag(jetzt)) {
        0 => format!("heute {wann}"),
        1 => format!("morgen {wann}"),
        n => format!("in {n} Tagen"),
    }
}
#[test]
fn eine_frist_ist_heute_oder_morgen() {
    let um = |tag: f64, h: f64| (tag + h / 24.) * regeln::TAG as f64;
    assert_eq!(frist(um(3., 8.), um(4., 8.)), "morgen früh");
    assert_eq!(frist(um(3., 20.), um(4., 19.)), "morgen Abend");
    assert_eq!(frist(um(4., 7.), um(4., 12.)), "heute Mittag");
}
/// The two answers, as one would call them down from the gate.
pub fn ja(was: &Angebot) -> &'static str {
    match was {
        Angebot::Geschenk(_) | Angebot::Weingabe => "Richte schönen Dank aus!",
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
        Angebot::Geschenk(_) | Angebot::Weingabe => "Nimm es wieder mit, wir brauchen nichts",
        Angebot::Handel(..) => "Nein danke, wir haben genug",
        Angebot::Frieden(_) => "Nein, dafür ist zu viel passiert",
        Angebot::Bund => "Lieber nicht, wir bleiben für uns",
        Angebot::Tribut(_) => "Von uns gibt es keinen Taler",
        Angebot::Heirat(_) => "Nein, daraus wird leider nichts",
        Angebot::Abgabe(..) => "Behaltet es dieses Mal",
    }
}
