//! What is said over their heads: before they set off, when it is done, and days later when they come back to it.
use super::beschluss;
use regeln::gelegenheit::Fall;
use regeln::nachspiel::Wo;
use regeln::vollzug::{Art, Sagt, Spruch};

fn los(art: Art, gern: bool) -> &'static str {
    match (art, gern) {
        (Art::Gleich, _) => "Gut, so machen wir’s.",
        (Art::Bauen, true) => "Dann hol ich gleich Bretter und Hammer!",
        (Art::Bauen, false) => "Na gut, dann hol ich eben den Hammer.",
        (Art::Graben, true) => "Wo ist die Schaufel? Ich fang gleich an!",
        (Art::Graben, false) => "Na gut, dann hol ich eben die Schaufel.",
        (Art::Hacken, true) => "Ich hol gleich die Axt!",
        (Art::Hacken, false) => "Wenn es sein muss, dann hack ich eben.",
        (Art::Pflanzen, true) => "Dann pflanzen wir gleich los, solang der Boden weich ist!",
        (Art::Pflanzen, false) => "Na gut, dann pflanz ich eben.",
        (Art::Tragen, true) => "Ich trag gleich alles hin!",
        (Art::Tragen, false) => "Ist ja gut, ich trag es schon hin.",
        (Art::Sammeln, true) => "Wer kommt mit? Ich geh gleich los!",
        (Art::Sammeln, false) => "Na gut, dann geh ich eben suchen.",
        (Art::Feiern, true) => "Kommt alle her, jetzt wird’s lustig!",
        (Art::Feiern, false) => "Na gut, aber ich bleib nicht lang.",
        (Art::Reden, true) => "Dann geh ich gleich hin und rede darüber.",
        (Art::Reden, false) => "Na gut, dann red ich eben mit den andern.",
        (Art::Putzen, true) => "Gebt mir einen Besen, ich fang gleich an!",
        (Art::Putzen, false) => "Na gut, dann putz ich eben.",
        (Art::Weile, true) => "Das machen wir so! Morgen erzähl ich Euch, wie es war.",
        (Art::Weile, false) => "Na gut. Warten wir ab, wie es ausgeht.",
    }
}
fn wieder(was: Fall, wo: Wo, froh: bool) -> &'static str {
    // After a judgement it is that what they think of, not help that did not come.
    let urteil = matches!(was, Fall::Vergehen(_));
    match (wo, froh) {
        (Wo::Tuer, false) if urteil => "Drei Pfennige sind noch da. An Euer Urteil von neulich denken wir nämlich noch.",
        (Wo::Aufgebot, false) if urteil => "Geht nur ohne uns. Euer Urteil von neulich haben wir noch nicht vergessen.",
        (Wo::Arbeit, false) if urteil => "Ich mag heut nicht. Euer Urteil von neulich geht mir einfach nicht aus dem Kopf.",
        (Wo::Tuer, true) => "Hier ist alles, auf den Pfennig genau. Ihr habt uns neulich ja auch geholfen.",
        (Wo::Tuer, false) => "Drei Pfennige sind noch da. Neulich habt Ihr uns ja auch nicht geholfen.",
        (Wo::Aufgebot, true) => "Natürlich kommen wir mit! Ihr habt neulich ja auch zu uns gehalten.",
        (Wo::Aufgebot, false) => "Geht nur ohne uns. Wir haben neulich schon gemerkt, zu wem Ihr haltet.",
        (Wo::Arbeit, true) => "Das Holz ist für Euch, weil Ihr uns neulich geholfen habt.",
        (Wo::Arbeit, false) => "Ich mag heut nicht. Das von neulich geht mir einfach nicht aus dem Kopf.",
        (Wo::Familien, true) => "Gut, dass wir uns neulich wieder vertragen haben!",
        (Wo::Familien, false) => "Fang du mir bloß nicht noch einmal mit neulich an!",
    }
}
pub fn spruch(s: &Spruch) -> String {
    match s.sagt {
        Sagt::Los(Art::Bauen, _) if s.was == Fall::Dorf(regeln::faelle::ESSE) => "Dann mach ich mich an die Esse.".into(),
        Sagt::Los(art, gern) => los(art, gern).into(),
        Sagt::Ausgang => beschluss(s.was, &s.namen, s.weg),
        Sagt::Wieder(wo, froh) => wieder(s.was, wo, froh).into(),
    }
}
/// Every way of every case has its letter: how it is carried out.
#[test]
fn jeder_weg_wird_ausgefuehrt() {
    for (k, f) in regeln::faelle::FAELLE.iter().enumerate() {
        assert_eq!(regeln::vollzug::wege(k as u8), f.wege.len(), "Fall {k}");
    }
}
