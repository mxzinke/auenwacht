//! Words around the church.
use super::*;

/// A part of the church, and what is said when it stands.
pub fn kirchenteil(a: Abschnitt) -> (&'static str, &'static str) {
    match a {
        Abschnitt::Grundstein => ("Grundstein", "Der Grundstein der Kirche liegt."),
        Abschnitt::Chor => ("Chor", "Der Chor steht. Gesungen wird schon."),
        Abschnitt::Langhaus => ("Langhaus", "Das Langhaus steht. Es zieht noch von oben."),
        Abschnitt::Turm => ("Turm", "Der Kirchturm steht. Er hält auch bei Wind."),
        Abschnitt::Dach => ("Dach", "Das Dach ist drauf. Jetzt darf es regnen."),
        Abschnitt::Glocken => ("Glocken", "Die Glocken hängen. Ausschlafen ist vorbei."),
    }
}
/// What the master wants to know before he goes on.
pub fn baumeister(b: &regeln::bauen::Bau) -> &'static str {
    match b.abschnitt() {
        Some(Abschnitt::Chor) => "Was für Steine wollt Ihr für den Chor? Glatt behauene aus dem Bruch oder krumme Feldsteine?",
        Some(Abschnitt::Langhaus) => "Der Wasserspeier am Langhaus braucht ein Gesicht. Nehmen wir meines oder Wendelins?",
        _ if b.stufe == 3 => "Decken wir erst das Dach oder bauen wir gleich den hohen Turm?",
        Some(Abschnitt::Dach) => "Wollen wir das Dach decken? Der Pfarrer muss schon mit dem Hut auf dem Kopf predigen.",
        Some(Abschnitt::Turm) => "Nun können wir den Kirchturm bauen. Soll ich anfangen?",
        Some(Abschnitt::Glocken) => "Nur die Glocken fehlen uns noch. Sollen wir sie aufhängen?",
        _ => "",
    }
}
/// An answer for him, and what comes of it.
pub fn kirchenwahl(w: regeln::kirche::Wahl) -> (&'static str, &'static [(&'static str, &'static str, &'static str)]) {
    use regeln::kirche::Wahl::*;
    match w {
        Weiter => ("Fang an!", &[]),
        GuterStein => ("Guter Stein", &[("grund", "stolz", "Der Chor bekommt glatte, gleichmäßige Steine.")]),
        KrummerStein => (
            "Krummer Stein",
            &[("ware", "stein", "Feldsteine ersetzen ein Viertel der Steine aus dem Bruch."), ("gesicht", "fremd_pilger", "Die krumme Kirche lockt mehr Pilger an.")],
        ),
        MeinGesicht => ("Sein Gesicht", &[("knopf", "tempo2", "Der Baumeister arbeitet danach schneller.")]),
        Vogtgesicht => ("Wendelins", &[("grund", "dank", "Bei Regen bringt Wendelins Gesicht die Leute zum Lachen.")]),
        HoherTurm => ("Hoher Turm", &[("gesicht", "fremd_pilger", "Der hohe Turm lockt mehr Pilger an."), ("ware", "stein", "Der hohe Turm braucht mehr Stein.")]),
        ErstDach => ("Erst das Dach", &[("grund", "dach", "In der Kirche bleibt es trocken.")]),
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
