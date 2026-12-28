//! The words for everything the director shows. Every module writes its own under its own number.
use super::faelle::{FAELLE, Wort};
use crate::geschichten::setze;
use regeln::gelegenheit::{Fall, Gelegenheit, Ruf};

/// Cases that do not come from the village: number and words, as in faelle.rs. Put yours here.
/// For the lordships {a} is the name of their seat.
#[rustfmt::skip]
const ANDERE: &[(Fall, Wort)] = &[
    (Fall::Herrschaft(0), ("In {a} geht das Brennholz aus", "Die Leute aus {a} haben kaum noch Holz für ihre Öfen. Sollen wir ihnen etwas schicken?", "",
        &[("Schenkt es ihnen", "Der Karren ist voll nach {a} gefahren und mit einem Korb Äpfel zurückgekommen."), ("Verkauft es ihnen", "{a} hat sieben Taler für das Holz bezahlt und war froh, dass überhaupt welches da war."), ("Wir brauchen es selbst", "Das Holz bleibt hier. In {a} werden sie sich das wohl merken.")],
        "{a} hat sich das Holz woanders geholt.")),
    (Fall::Herrschaft(1), ("Kühe aus {a} stehen auf unserer Wiese", "Auf unserer Wiese grasen schon wieder die Kühe aus {a}. Soll ich sie hinüberjagen?", "",
        &[("Jag sie zurück", "{n} hat die Kühe bis über die Grenze gescheucht. In {a} war man darüber gar nicht erfreut."), ("Lass sie fressen", "Die Kühe durften sich satt fressen und haben den Kohl am Rand gleich mitgenommen. {a} lässt schön grüßen."), ("Weidegeld verlangen", "{a} hat drei Taler für das Gras bezahlt, und die Kühe tragen jetzt sogar Glocken.")],
        "Die Kühe sind am Abend von allein heimgegangen.")),
    (Fall::Herrschaft(2), ("Zwei aus {a} sind davongelaufen", "Zwei junge Leute sind aus {a} davongelaufen, weil sie nicht heiraten dürfen. Können wir sie heute Nacht bei uns verstecken?", "",
        &[("Versteckt sie", "Die beiden haben bei {n} auf dem Heuboden geschlafen und sind am Morgen selig weitergezogen. {a} ist wütend auf uns."), ("Bringt sie zurück", "{n} hat die beiden nach {a} zurückgebracht. Auf dem ganzen Weg hat keiner etwas gesagt."), ("Ich rede mit den Eltern", "Ein kleines Geschenk und ein langes Gespräch haben geholfen. In {a} wird nun doch Hochzeit gefeiert.")],
        "Die beiden sind noch in der Nacht weitergezogen.")),
    (Fall::Herrschaft(3), ("{a} lädt uns zum Fest ein", "Aus {a} kam ein Bote, sie feiern ein großes Fest und wir sind eingeladen! Was bringen wir mit?", "",
        &[("Einen Korb Fisch", "Der Fisch aus unserem Dorf war als Erstes aufgegessen. {n} hat bis zum Morgen getanzt."), ("Ein richtiges Geschenk", "In {a} haben sie unser Geschenk auf den Ehrenplatz gestellt, und {n} saß gleich daneben."), ("Wir bleiben daheim", "Wir sind daheim geblieben. {n} hat am Abend noch lange zu den Lichtern von {a} hinübergeschaut.")],
        "Bis wir uns entschieden hatten, war das Fest in {a} schon vorbei.")),
    (Fall::Herrschaft(4), ("Der Grenzstein zu {a} ist gewandert", "Der Grenzstein steht zehn Schritt weiter bei uns als letzte Woche. Das waren doch die aus {a}! Was machen wir jetzt?", "",
        &[("Schiebt ihn zurück", "Der Stein steht wieder am alten Platz, und das Holz dahinter gehört uns. {a} hat das natürlich bemerkt."), ("Lasst ihn stehen", "Der Stein bleibt, wo er ist. {n} hat ihm im Vorbeigehen trotzdem einen Tritt gegeben."), ("Zusammen nachmessen", "Bei einem Krug Bier wurde nachgemessen. Der Stein steht jetzt genau dazwischen.")],
        "Den Stein hat niemand mehr angerührt, und jetzt wächst Moos darauf.")),
    (Fall::Herrschaft(5), ("{a} möchte Holz von uns kaufen", "In {a} wird gebaut, und sie würden uns acht Taler für vier Stämme geben. Sollen wir ihnen die verkaufen?", "",
        &[("Verkauft die Stämme", "Die Stämme sind unterwegs nach {a}, und acht Taler liegen in der Truhe."), ("Schenkt ihnen zwei", "{a} hat sich sehr über die zwei Stämme gefreut und will uns zum nächsten Fest einladen."), ("Die brauchen wir selbst", "Die Stämme bleiben hier. {n} hat dem Boten zum Trost einen Apfel mitgegeben.")],
        "{a} hat sich die Stämme anderswo besorgt.")),
    (Fall::Herrschaft(6), ("{a} bittet um Hilfe gegen Räuber", "Um {a} schleichen nachts Räuber herum. Sie fragen, ob ein paar von uns beim Wachen helfen. Sollen wir gehen?", "",
        &[("Geht hin und helft", "Unsere Leute haben zwei Nächte in {a} gewacht. Die Räuber sind weg, und hier ist einiges liegen geblieben."), ("Wir zahlen eine Wache", "Mit unserem Geld hat {a} zwei Wachen angeworben. Die Räuber haben sich nicht mehr blicken lassen."), ("Wir bleiben hier", "Alle sind daheim geblieben, und {n} hat nachts den Riegel zweimal geprüft.")],
        "Bevor wir geantwortet haben, sind die Räuber schon weitergezogen.")),
    (Fall::Herrschaft(7), ("{n} hat ein Spottlied auf {a} gemacht", "Ich hab ein Lied über {a} gedichtet, und alle lachen Tränen. Darf ich es heute Abend am Feuer singen?", "",
        &[("Sing es laut", "Das Lied hat jeder mitgesungen, leider auch ein Händler. Der ist gleich weiter nach {a} gefahren."), ("Das singst du nicht", "{n} hat das Lied nicht gesungen. In {a} hat man davon gehört und sich über uns gefreut."), ("Sing über uns selbst", "{n} hat schnell ein paar Namen ausgetauscht, und wir haben über uns selbst gelacht.")],
        "{n} hat das Lied nur leise gesummt, und niemand hat den Text verstanden.")),
];

fn worte(was: Fall) -> Option<&'static Wort> {
    match was {
        Fall::Dorf(k) => FAELLE.get(k as usize),
        _ => ANDERE.iter().find(|x| x.0 == was).map(|x| &x.1),
    }
}
/// The slip at the edge.
pub fn frage(was: Fall, namen: &str) -> String {
    setze(worte(was).map_or("{n} möchte dich etwas fragen", |w| w.0), namen, 0)
}
/// What the one or the other one says. The other one says nothing if it is not their matter.
pub fn frage_sagt(g: &Gelegenheit, zweiter: bool) -> String {
    setze(worte(g.was).map_or("", |w| if zweiter { w.2 } else { w.1 }), &g.namen, 0)
}
pub fn wegwort(g: &Gelegenheit, k: usize) -> String {
    setze(worte(g.was).and_then(|w| w.3.get(k)).map_or("", |w| w.0), &g.namen, 0)
}
/// How it went, also if nobody answered.
pub fn beschluss(was: Fall, namen: &str, weg: Option<u8>) -> String {
    setze(worte(was).map_or("", |w| weg.map_or(w.4, |k| w.3.get(k as usize).map_or("", |w| w.1))), namen, 0)
}
/// What people say of the lord.
pub fn ruf(r: Ruf) -> &'static str {
    match r {
        Ruf::Streng => "streng",
        Ruf::Mild => "mild",
        Ruf::Geizig => "geizig",
        Ruf::Freigebig => "großzügig",
        Ruf::Gerecht => "gerecht",
        Ruf::Parteiisch => "parteiisch",
    }
}
#[test]
fn nachbarn_haben_fuer_alles_worte() {
    for (k, s) in regeln::nachbarfragen::SACHEN.iter().enumerate() {
        let w = worte(Fall::Herrschaft(k as u8)).unwrap_or_else(|| panic!("Fall {k} hat keine Worte"));
        assert_eq!((w.3.len(), w.2), (s.wege.len(), ""), "Fall {k}");
        assert!(w.0.chars().count() <= 62 && w.1.chars().count() <= 190 && w.3.iter().all(|x| x.0.chars().count() <= 34 && x.1.chars().count() <= 140), "Fall {k} ist zu lang");
        // What is dear and what pleases them is not the same way for everybody.
        assert!(s.wege.iter().any(|w| w.taler == 0 && w.ware.is_none()), "Fall {k} sperrt arme Herren aus");
    }
}
