//! A line of the village chronicle: what it was about, what the lord said, and what became of it.
use regeln::chronik::{Danach, Eintrag};
use regeln::gelegenheit::{Fall, Gelegenheit};
use regeln::nachspiel::{Ausweg, Wo};

/// The matter, the answer, and the longer end for the slip.
pub fn chronikworte(e: &Eintrag) -> [String; 3] {
    let mut g = Gelegenheit::neu(e.was, 0);
    g.namen = e.namen.clone();
    [super::frage(e.was, &e.namen), super::wegwort(&g, e.weg as usize), super::beschluss(e.was, &e.namen, Some(e.weg))]
}
/// Glad or not, and the short of it.
pub fn chronikfolge(d: &Danach) -> (bool, String) {
    match d {
        Danach::Wieder(wo, n, froh) => {
            let t = match (wo, froh) {
                (Wo::Tuer, true) => "zahlte danach ehrlich die Steuer",
                (Wo::Tuer, false) => "zeigte an der Tür nur drei Pfennige",
                (Wo::Aufgebot, true) => "kam beim Aufgebot gleich mit",
                (Wo::Aufgebot, false) => "blieb beim Aufgebot daheim",
                (Wo::Arbeit, true) => "brachte dir Brennholz",
                (Wo::Arbeit, false) => "ließ einen Tag die Arbeit liegen",
                (Wo::Familien, true) => "ist nun gut Freund mit den Nachbarn",
                (Wo::Familien, false) => "redet nicht mehr mit den Nachbarn",
            };
            (*froh, format!("{n} {t}."))
        }
        Danach::Vergessen(n, wie) => {
            let t = match wie {
                Ausweg::Geholfen => "hat dir verziehen, weil du später geholfen hast",
                Ausweg::Behoben => "hat keinen Grund mehr zum Ärger",
                Ausweg::Fest => "hat den Ärger beim Fest vergessen",
            };
            (true, format!("{n} {t}."))
        }
        Danach::Kunde(k, n) => (false, super::kunde(*k, n)),
    }
}
/// The sign in front of the line.
pub fn chronikzeichen(was: Fall) -> (&'static str, &'static str) {
    match was {
        Fall::Vergehen(regeln::vergehen::RAEUBER) => ("gesicht", "raeuber"),
        Fall::Vergehen(_) => ("knopf", "dieb"),
        Fall::Markt(_) => ("knopf", "markt"),
        Fall::Herrschaft(_) | Fall::Land(_) => ("knopf", "karte"),
        Fall::Winter(_) => ("zeit", "winter"),
        Fall::Dorf(_) | Fall::Einleitung(_) => ("knopf", "plausch"),
    }
}
#[test]
fn die_chronik_hat_kurze_saetze() {
    for wo in [Wo::Tuer, Wo::Aufgebot, Wo::Arbeit, Wo::Familien] {
        for froh in [true, false] {
            assert!(chronikfolge(&Danach::Wieder(wo, "Walburga".into(), froh)).1.chars().count() <= 60);
        }
    }
    let e = Eintrag { tag: 3, was: Fall::Vergehen(20), weg: 3, namen: "Walburga|Hildegard".into(), koepfe: vec![], danach: vec![] };
    assert!(chronikworte(&e).iter().all(|t| !t.is_empty() && !t.contains('{')));
}
