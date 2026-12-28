//! What is said about offences, in the numbers of regeln/src/vergehen.rs: the trace, whom to point at, the verdict, the band.
use super::faelle::Wort;
use regeln::vergehen::Kunde;

/// The five ways to look into it, or three if everybody has seen it. The names stand on the buttons of the second question.
const KLAEREN: [(&str, &str); 5] = [
    ("Zeugen fragen", "{n} geht in Gedanken noch einmal alles durch und fragt auch bei den Nachbarn herum."),
    ("Nachts eine Wache aufstellen", "Heut Nacht liegt jemand auf der Lauer. Bis zum Morgen wissen wir mehr."),
    ("Einen Köder auslegen", "Der Köder liegt bereit. Nun heißt es warten, wer heut Nacht zugreift."),
    ("Gleich jemanden beschuldigen", "Im Dorf spitzen alle die Ohren, wen Ihr wohl meint."),
    ("Nicht weiter nachforschen", "Wir lassen es gut sein. Wer es war, wird sich ins Fäustchen lachen."),
];
const OFFEN: [(&str, &str); 3] = [
    ("Zeugen fragen", "{n} geht in Gedanken noch einmal alles durch und fragt auch am Nebentisch."),
    ("Gleich jemanden beschuldigen", "Im Dorf spitzen alle die Ohren, wen Ihr wohl meint."),
    ("Nicht weiter nachforschen", "Die Schemel sind geflickt, und keiner fragt, wer damit geworfen hat."),
];
/// Up to three names, and never mind. The name comes in front of the first ones, see `wegwort`.
const WEN: [(&str, &str); 4] = [("", GEHOLT), ("", GEHOLT), ("", GEHOLT), ("Lieber doch keinen", UNKLAR)];
const GEHOLT: &str = "Wer beschuldigt ist, wird geholt und soll sich vor allen erklären.";
const UNKLAR: &str = "Wer es war, bleibt fürs Erste ein Rätsel. {n} schaut nun öfter über die Schulter.";
const URTEILE: [(&str, &str); 6] = [
    ("Laufen lassen", "{n} darf gehen und kann das Glück kaum fassen. Mancher denkt nun, dass man es ja auch einmal versuchen könnte."),
    ("Schaden ersetzen", "{n} hat alles bezahlt, was fehlte, und sich bei {a} entschuldigt."),
    ("Doppelt bezahlen", "{n} hat das Doppelte bezahlt. Was übrig war, liegt nun im Topf für das ganze Dorf."),
    ("An den Pranger", "{n} steht einen Tag lang vor allen Leuten. Die Kinder haben schon faulen Kohl gesammelt."),
    ("Verbannen", "{n} hat ein Bündel geschnürt und muss fort aus dem Tal. Daheim weinen sie."),
    ("In Dienst nehmen", "{n} hält von nun an für Euch die Augen offen. Wer selbst schleichen kann, der hört auch andere."),
];
const SCHWEIGEN: &str = "Weil keiner ein Urteil sprach, ist {n} einfach wieder heimgegangen.";

#[rustfmt::skip]
pub const VERGEHEN: &[(u8, Wort)] = &[
    (0, ("Im Lager fehlt etwas zu essen", "Gestern lag im Lager noch viel mehr zu essen! Nun find ich bloß Krümel, einen abgenagten Knochen und Fußspuren, die von der Tür wegführen.", "", &KLAEREN, UNKLAR)),
    (1, ("In Eurer Truhe fehlen Taler", "Vor der Burg liegen Münzen im Gras! Hat Euch da jemand in die Truhe gelangt? Eine Fußspur führt von der Tür weg, mitten ins Dorf.", "", &KLAEREN, UNKLAR)),
    (2, ("Auf dem Markt wird gepanscht", "Das Bier auf dem Markt schmeckt nach Regenwasser, und das Pfund wiegt heut auch nur ein halbes. Seht nur, hier steht noch der nasse Eimer!", "", &KLAEREN, UNKLAR)),
    (3, ("Jemand verkauft heimlich Gesperrtes", "Ihr habt doch verboten, davon etwas herzugeben. Heut Nacht ist trotzdem ein ganzer Zuber voll verschwunden, und ein Schuh ist liegen geblieben.", "", &KLAEREN, UNKLAR)),
    (4, ("In der Taverne flogen die Schemel", "Gestern Abend sind bei uns die Schemel geflogen! Mein Hut ist platt, das Bier ist verschüttet, und angefangen haben will es keiner.", "", &OFFEN, UNKLAR)),
    (5, ("Jemand hat das Werkzeug zerschlagen", "Kommt schnell und seht Euch das an! Alles Werkzeug ist entzwei, so kann hier keiner arbeiten. Das war doch kein Wind, das war jemand mit einem Hammer.", "", &KLAEREN, UNKLAR)),
    (10, ("Wer hat das Essen genommen?", "Beschwören kann ich’s nicht, es war ja dunkel. Aber einer von diesen könnt es gewesen sein. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (11, ("Wer war an Eurer Truhe?", "Ich hab nur einen Schatten gesehen, und der hatte es sehr eilig. Einer von diesen könnt es gewesen sein. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (12, ("Wer hat das Bier gepanscht?", "Am Stand standen gestern so viele Leute. Einer von diesen könnt es gewesen sein. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (13, ("Wer schafft heimlich Ware fort?", "Ich hab nur einen Karren quietschen hören. Einer von diesen könnt es gewesen sein. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (14, ("Wer hat die Schlägerei angefangen?", "Ich saß gerade unterm Tisch und hab nur Füße gesehen. Einer von diesen hat wohl angefangen. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (15, ("Wer hat das Werkzeug zerschlagen?", "Gehört hab ich den Krach, gesehen hab ich leider wenig. Einer von diesen könnt es gewesen sein. Auf wen zeigt Ihr?", "", &WEN, UNKLAR)),
    (20, ("{n} hatte den Käse in der Hose", "Der Käse? In meiner Hose? Den muss mir jemand … Ach, was red ich. Wir hatten solchen Hunger daheim. Es tut mir leid.", "Aus dem Hosenbein hat es gebröselt, bei jedem Schritt! Da brauchte ich bloß den Krümeln nachzugehen.", &URTEILE, SCHWEIGEN)),
    (21, ("{n} hat in Eure Truhe gegriffen", "Nach der Steuer war unser Topf leer, und bei Euch hat es so schön geklimpert. Ich wollt es ja wieder hineinlegen, gewiss!", "Bei jedem Schritt hat es im Stiefel geklimpert. So viel Hühneraugen hat doch kein Mensch!", &URTEILE, SCHWEIGEN)),
    (22, ("{n} hat das Bier gepanscht", "Es war doch so heiß, da wollt ich das Bier ein wenig kühlen. Mit Wasser. Von innen. Und die Waage ist eben schon alt.", "In meinem Krug schwamm eine Kaulquappe! Und die hat noch munter ausgesehen.", &URTEILE, SCHWEIGEN)),
    (23, ("{n} hat Gesperrtes verkauft", "Ihr habt gesagt, dass wir nichts davon verkaufen dürfen. Ich hab es doch nur gegen etwas anderes getauscht. Zählt das auch?", "Wer schiebt denn mitten in der Nacht einen Kinderwagen durchs Dorf, in dem kein Kind liegt?", &URTEILE, SCHWEIGEN)),
    (24, ("{n} hat mit Schemeln geworfen", "Ich hab bloß einen Schemel hinübergereicht. Etwas schwungvoll vielleicht. Wir haben zurzeit eben Streit, das weiß doch jeder.", "Der Schemel kam geflogen, als ich gerade trinken wollt. Um mein Bier ist es wirklich schade!", &URTEILE, SCHWEIGEN)),
    (25, ("{n} hat das Werkzeug zerschlagen", "Ja, ich war’s! Auf uns hört hier ja sonst keiner. Da wollt ich, dass Ihr auch einmal merkt, wie das ist, wenn nichts geht.", "Mit dem Hammer in der Hand hat {n} noch behauptet, das Werkzeug sei von selbst zerfallen.", &URTEILE, SCHWEIGEN)),
    (26, ("{n} will es nicht gewesen sein", "Ich? Ich hab die ganze Nacht geschlafen, fragt daheim, ich schnarche doch! Ihr macht einen Fehler, wenn Ihr mich bestraft.", "Gesehen hab ich es nicht. Wenn Ihr sicher seid, dann urteilt, sonst lasst es lieber.", &URTEILE, SCHWEIGEN)),
    (27, ("{n} hatte den Käse unterm Rock", "Der Käse? Unter meinem Rock? Den muss mir jemand … Ach, was red ich. Wir hatten solchen Hunger daheim. Es tut mir leid.", "Unter dem Rock hat es gebröselt, bei jedem Schritt! Da brauchte ich bloß den Krümeln nachzugehen.", &URTEILE, SCHWEIGEN)),
    (30, ("{a} haust mit einer Bande im Wald", "Im Wald sitzt {a} mit zwei andern am Feuer, und nachts holen sie sich unsere Vorräte. Es ist ja lange keiner mehr dafür bestraft worden.", "",
        &[("Jagt sie davon", "Alle, die sich trauen, ziehen los in den Wald. Heut bekommt {a} Besuch."), ("Bezahlen, damit sie gehen", "{a} hat die Taler zweimal nachgezählt und ist mit den andern über die Hügel. Das Diebesgut liegt noch am Feuer."), ("{a} in Dienst nehmen", "{a} hat eingeschlagen und hält nun im Wald für Euch die Augen offen. Das Diebesgut bekommen wir zurück."), ("Vorerst nichts tun", "Die Bande bleibt im Wald, und wir zählen morgens lieber zweimal nach.")],
        "Die Bande sitzt noch immer im Wald und lässt es sich mit unsern Vorräten gut gehen.")),
];
/// The name on the button when the lord points at somebody.
pub fn verdacht(was: u8, namen: &str, k: usize) -> Option<String> {
    let v: Vec<&str> = namen.split('|').skip(1).collect();
    (10..16).contains(&was).then(|| v.get(k).map_or(WEN[3].0, |n| n).to_string())
}
/// The last button may be the third one: fewer are under suspicion.
pub fn verdacht_ende(was: u8, namen: &str, k: usize) -> Option<&'static str> {
    (10..16).contains(&was).then(|| if k < namen.split('|').count() - 1 { GEHOLT } else { UNKLAR })
}
pub fn kunde(k: Kunde, namen: &str) -> String {
    let t = match k {
        Kunde::Wahrheit => "{n} war es gar nicht! {a} hat sich verplappert, und nun ärgert sich das ganze Dorf über dein Urteil.",
        Kunde::Bande => "Keiner musste für das Stibitzen büßen. Nun sitzt {n} mit einer ganzen Bande im Wald und bestiehlt uns.",
        Kunde::Wiedersehen => "Unter den Räubern ist ein bekanntes Gesicht. {n} wurde von dir verbannt.",
        Kunde::Kundschafter => "{n} hat heute Nacht einen Dieb verscheucht, bevor er im Dorf war.",
    };
    crate::geschichten::setze(t, namen, 0)
}
#[test]
fn vergehen_haben_worte() {
    use regeln::gelegenheit::{Fall, Gelegenheit};
    let lang = |t: &str, n: usize| assert!(!t.is_empty() && !t.contains(['{', '|']) && t.chars().count() <= n, "{} Zeichen: {t}", t.chars().count());
    for (k, w) in VERGEHEN {
        let was = Fall::Vergehen(*k);
        let namen = if (10..16).contains(k) { "Walburga|Hildegard|Eberhard|Adelheid" } else { "Walburga|Hildegard" };
        let mut g = Gelegenheit::neu(was, 1);
        g.namen = namen.into();
        lang(&super::frage(was, namen), 62);
        lang(&super::frage_sagt(&g, false), 190);
        if (20..=27).contains(k) {
            lang(&super::frage_sagt(&g, true), 190);
        }
        for i in 0..w.3.len() {
            lang(&super::wegwort(&g, i), 34);
            lang(&super::beschluss(was, namen, Some(i as u8)), 150);
        }
        lang(&super::beschluss(was, namen, None), 150);
    }
    for k in [Kunde::Wahrheit, Kunde::Bande, Kunde::Wiedersehen, Kunde::Kundschafter] {
        lang(&kunde(k, "Walburga|Hildegard"), 150);
    }
    assert_eq!(verdacht(10, "Walburga|Hildegard|Eberhard", 1).as_deref(), Some("Eberhard"));
    assert_eq!(verdacht(10, "Walburga|Hildegard|Eberhard", 2).as_deref(), Some("Lieber doch keinen"));
}
