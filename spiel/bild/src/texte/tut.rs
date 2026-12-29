//! What somebody is doing, in a picture and as few words as there are.
use super::*;
use crate::rat::{Zeichen, warenbild};
use regeln::Haltung;
use regeln::zweck::Tat;

fn z(ordner: &'static str, name: &str) -> Zeichen {
    (ordner, name.into())
}
fn griff(h: Haltung) -> (Zeichen, &'static str) {
    use Haltung::*;
    match h {
        Faellen => (warenbild(Ware::Stamm), "Fällt einen Baum"),
        Hacken => (warenbild(Ware::Brennholz), "Spaltet Brennholz"),
        Saegen => (warenbild(Ware::Bretter), "Sägt Bretter"),
        Angeln | Fang => (warenbild(Ware::Fisch), "Angelt"),
        Eishacken => (warenbild(Ware::Fisch), "Hackt ein Eisloch"),
        Scheren => (warenbild(Ware::Wolle), "Schert die Schafe"),
        Kneten | Einschiessen | Ausbacken | Aufnehmen | Abschieben => (warenbild(Ware::Brot), "Backt Brot"),
        Schmieden | Gluehen | Abschrecken => (warenbild(Ware::Werkzeug), "Schmiedet"),
        Einmaischen => (warenbild(Ware::Bier), "Braut Bier"),
        Brechen => (warenbild(Ware::Stein), "Bricht Stein"),
        Setzen => (z("knopf", "setzling"), "Pflanzt einen Baum"),
        Saeen => (warenbild(Ware::Korn), "Streut Körner"),
        Sicheln => (warenbild(Ware::Korn), "Erntet Korn"),
        Dreschen => (warenbild(Ware::Korn), "Drischt Korn"),
        Gabeln => (warenbild(Ware::Korn), "Wendet Heu"),
        Jaeten => (warenbild(Ware::Kohl), "Pflegt den Garten"),
        Fegen => (z("grund", "schoen"), "Fegt vor der Tür"),
        Weben => (warenbild(Ware::Tuch), "Webt Tuch"),
        Naehen => (warenbild(Ware::Tuch), "Flickt Kleider"),
        Schustern => (z("knopf", "schuh"), "Flickt Schuhe"),
        Haemmern => (z("knopf", "bauen"), "Flickt den Zaun"),
        Klopfen | Heben => (z("grund", "schoen"), "Räumt auf"),
        Verkaufen => (z("knopf", "markt"), "Verkauft am Stand"),
        Rufen => (z("knopf", "plausch"), "Ruft die Hühner"),
        Schirren | Schmieren => (z("knopf", "karre"), "Richtet den Wagen"),
        _ => (z("lage", "arbeitet"), "Arbeitet"),
    }
}
/// A picture and at most five words. Whither shows the picture of the house beside it.
pub fn tut(welt: &Welt, m: &Mensch) -> Option<(Zeichen, String)> {
    let fest = |ordner, name, wort: &str| Some((z(ordner, name), wort.to_string()));
    let tat = welt.zweck(m).tat;
    // On the way to a trade the hands do nothing yet.
    match tat {
        Tat::Bringt(w) => Some((warenbild(w), format!("Bringt {}", w.name()))),
        Tat::Holt(w) => Some((warenbild(w), format!("Holt {}", w.name()))),
        Tat::Kauft(w) => Some((warenbild(w), format!("Kauft {}", w.name()))),
        Tat::Arbeitet(h) | Tat::Haus(h) => {
            let art = welt.zweck(m).haus.and_then(|id| welt.bau(id)).map(|b| b.art);
            let (z, wort) = match h {
                Haltung::Schirren if art == Some(Art::Weinberg) => (warenbild(Ware::Wein), "Liest Trauben"),
                Haltung::Jaeten if art == Some(Art::Weinberg) => (warenbild(Ware::Wein), "Schneidet Reben"),
                Haltung::Ablegen if art == Some(Art::Kelter) => (warenbild(Ware::Wein), "Bringt Trauben"),
                Haltung::Gehen if art == Some(Art::Kelter) => (warenbild(Ware::Wein), "Tritt Trauben"),
                Haltung::Schirren if art == Some(Art::Hopfengarten) => (warenbild(Ware::Hopfen), "Pflückt Hopfen"),
                Haltung::Jaeten if art == Some(Art::Hopfengarten) => (warenbild(Ware::Hopfen), "Pflegt den Hopfen"),
                Haltung::Graben | Haltung::Jaeten if art == Some(Art::Acker) => (warenbild(Ware::Korn), "Bestellt das Feld"),
                Haltung::Graben if matches!(tat, Tat::Arbeitet(_)) => griff(Haltung::Setzen),
                Haltung::Graben => griff(Haltung::Jaeten),
                h => griff(h),
            };
            Some((z, wort.into()))
        }
        Tat::Kaempft => fest("zeiger", "schwert_64", "Kämpft"),
        Tat::Wacht => fest("knopf", "wache", "Hält Wache"),
        Tat::Krank => fest("grund", "krank", "Muss sich auskurieren"),
        Tat::Schlaeft => fest("zeit", "zapfen", "Geht schlafen"),
        Tat::Isst => fest("grund", "satt", "Macht Brotzeit"),
        Tat::Wasser => fest("bau", "brunnenhaus", "Holt Wasser"),
        Tat::Waesche => fest("grund", "tuch", "Macht die Wäsche"),
        Tat::Gespann => fest("knopf", "karre", "Kümmert sich ums Gespann"),
        Tat::Baut => fest("knopf", "bauen", "Baut"),
        Tat::Reisst => fest("knopf", "abriss", "Baut ab"),
        Tat::Feiert => fest("grund", "fest", "Ist beim Fest"),
        Tat::Trauert => fest("grund", "trauer", "Trauert"),
        Tat::Trinkt if welt.zweck(m).haus.is_some() => fest("grund", "bier", "Trinkt ein Bier"),
        Tat::Trinkt => fest("grund", "satt", "Trinkt einen Schluck"),
        Tat::Musiziert => fest("knopf", "musik", "Macht Musik"),
        Tat::Plaudert => fest("knopf", "plausch", "Plaudert"),
        Tat::Bummelt => fest("knopf", "markt", "Schaut sich am Markt um"),
        Tat::SchautZu => fest("grund", "abwechslung", "Schaut bei der Arbeit zu"),
        Tat::Ruht => fest("lage", "feierabend", "Ruht sich aus"),
        Tat::Stellt => fest("grund", "dach", "Wartet den Regen ab"),
        Tat::Heim => fest("bau", "wohnhaus", "Geht nach Hause"),
        Tat::Spielt => fest("grund", "abwechslung", "Spielt"),
        Tat::Bittet => fest("knopf", "anliegen", "Will mit dir reden"),
        Tat::Auftrag => fest("grund", "wort", "Hat etwas zu erledigen"),
        Tat::Steuer => fest("grund", "steuer", "Sammelt die Steuer ein"),
        Tat::Dient => fest("knopf", "wache", "Dient in der Rotte"),
        Tat::Reist => fest("knopf", "schuh", "Ist auf der Reise"),
        Tat::Nichts => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hoechstens_fuenf_worte() {
        let (mut w, mut da) = (Welt::neu(3), std::collections::BTreeSet::new());
        for _ in 0..30_000 {
            w.schritt();
            if w.takt % 20 != 0 {
                continue;
            }
            for m in &w.leute {
                if let Some((_, wort)) = tut(&w, m) {
                    assert!(wort.split(' ').count() <= 5, "{wort}");
                    da.insert(wort);
                }
            }
        }
        assert!(da.len() > 8, "immer nur {da:?}");
    }
}
