//! Words around the church.
use super::*;

/// A part of the church, and what is said when it stands.
pub fn kirchenteil(a: Abschnitt) -> (&'static str, &'static str) {
    match a {
        Abschnitt::Grundstein => ("Grundstein", "Der Grundstein liegt. Fast gerade."),
        Abschnitt::Chor => ("Chor", "Der Chor steht. Gesungen wird schon."),
        Abschnitt::Langhaus => ("Langhaus", "Das Langhaus steht. Es zieht noch von oben."),
        Abschnitt::Turm => ("Turm", "Der Turm steht. Auch bei Wind."),
        Abschnitt::Dach => ("Dach", "Das Dach ist drauf. Jetzt darf es regnen."),
        Abschnitt::Glocken => ("Glocken", "Die Glocken hängen. Ausschlafen ist vorbei."),
    }
}
/// What the master wants to know before he goes on.
pub fn baumeister(b: &regeln::bauen::Bau) -> &'static str {
    match b.abschnitt() {
        Some(Abschnitt::Chor) => "Jetzt der Chor. Guter Stein von weit her? Oder der krumme vom Feld? Man sieht es kaum. Man fühlt es nur, wenn man darunter steht.",
        Some(Abschnitt::Langhaus) => "An die Traufe kommt ein Wasserspeier. Mit Gesicht. Ich hätte zufällig eins dabei. Euer Vogt sagt, er auch.",
        _ if b.stufe == 3 => "Zuerst das Dach? Oder zuerst der Turm, ein Stockwerk höher? Dann regnet es halt noch hinein. Von oben sieht man es nicht.",
        Some(Abschnitt::Dach) => "Fehlt das Dach. Der Pfarrer predigt schon mit Hut.",
        Some(Abschnitt::Turm) => "Jetzt der Turm. Er wird gerade. Schaut dabei bitte nicht mich an.",
        Some(Abschnitt::Glocken) => "Fehlen die Glocken. Drei Stück. Mich stört der Lärm nicht. Was?",
        _ => "",
    }
}
/// An answer for him, and what comes of it.
pub fn kirchenwahl(w: regeln::kirche::Wahl) -> (&'static str, &'static [(&'static str, &'static str, &'static str)]) {
    use regeln::kirche::Wahl::*;
    match w {
        Weiter => ("Fang an!", &[]),
        GuterStein => ("Guter Stein", &[("grund", "stolz", "Glatt, hell und gerade. Die nächsten sechshundert Jahre")]),
        KrummerStein => (
            "Krummer Stein",
            &[("ware", "stein", "Ein Viertel kommt vom Feld, der Bruch hat weniger zu tun"), ("gesicht", "fremd_pilger", "Eine krumme Kirche lockt mehr Pilger an")],
        ),
        MeinGesicht => ("Sein Gesicht", &[("knopf", "tempo2", "Er baut den Rest schneller. Und singt dabei")]),
        Vogtgesicht => ("Wendelins", &[("grund", "dank", "Wenn es regnet, lachen die Leute")]),
        HoherTurm => ("Hoher Turm", &[("gesicht", "fremd_pilger", "Man sieht ihn vom Nachbartal, es kommen mehr Pilger"), ("ware", "stein", "Braucht viel mehr Stein")]),
        ErstDach => ("Erst das Dach", &[("grund", "dach", "Drinnen bleibt es trocken")]),
    }
}
/// The file with the face of a travelling master.
pub fn meisterbild(wer: u8) -> String {
    let w = regeln::meister::MEISTER[wer as usize % 3].1;
    let (n, g) = (regeln::leute::koepfe(w), regeln::meister::KOPF + wer);
    let art = if w == regeln::leute::Wer::Frau { "frau" } else { "mann" };
    let vetter = ["", "_1", "_2", "_3"][(g / n % 4) as usize];
    format!("{art}{}{vetter}", g % n)
}
/// What each of the travelling masters leaves behind.
pub fn schmuckname(wer: u8) -> &'static str {
    ["Drachen auf dem First", "Herzen auf dem Dach", "ein Türmchen, fast gerade"][wer as usize % 3]
}
