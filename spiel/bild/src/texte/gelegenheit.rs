//! The words for everything the director shows. Every module writes its own under its own number.
use super::faelle::{FAELLE, Wort};
use crate::geschichten::setze;
use regeln::Ware;
use regeln::gelegenheit::{Fall, Gelegenheit, Ruf};

/// Cases that do not come from the village: number and words, as in faelle.rs. Put yours here.
/// For the lordships {a} is the name of their seat. In trade there is more to name, see `namen`.
#[rustfmt::skip]
const ANDERE: &[(Fall, Wort)] = &[
    (regeln::stunde::KRAEMER, ("{n} bietet dir {t} Taler", "Ich hab noch Platz auf meiner Karre. Gebt Ihr mir {m} für {t} Taler mit?", "",
        &[("Für {t} Taler verkaufen", "{n} hat uns {t} Taler für {m} gegeben. Morgen will er wiederkommen und mit uns tauschen."), ("Wir brauchen das selbst", "{n} ist weitergezogen. Vielleicht kommen wir beim nächsten Mal ins Geschäft.")], "")),
    (regeln::stunde::GRUSS, ("{a} schickt einen Reiter", "Wir haben drüben den Rauch von Eurem Feuer gesehen. Wer seid Ihr denn? Was soll ich daheim erzählen?", "",
        &[("Freundlich · Setz dich zu uns!", "{a} hat von unserem freundlichen Empfang gehört. Unser Ansehen steigt um zwei."),
          ("Stolz · Wir bauen hier eine Burg!", "{a} traut uns einiges zu. Unser Ansehen steigt um eins."),
          ("Frech · Das wüsstest du gern!", "{a} hat sich über die Antwort geärgert. Unser Ansehen sinkt um eins.")], "")),
    (Fall::Markt(0), ("{n} will {m} loswerden", "Ich hab noch {m} auf dem Wagen. Nehmt Ihr mir alles für {t} Taler ab? Dann spar ich meinem Ochsen die Last auf dem Heimweg.", "",
        &[("Kauf alles", "{m} gehören jetzt uns, und mit {t} Talern waren sie richtig günstig."), ("Das Dorf legt zusammen", "Jede Familie hat etwas dazugegeben, und jetzt gehören {m} dem ganzen Dorf. Ein paar brummen noch wegen des Geldes."), ("Heute nicht", "{n} lädt alles wieder auf und versucht es im nächsten Dorf noch einmal.")],
        "{n} hat vergeblich auf eine Antwort gewartet und alles wieder aufgeladen.")),
    (Fall::Markt(1), ("{a} zahlt jetzt mehr für {w}", "{a} und {f} führen Krieg. Darum zahlt uns {a} für {w} jetzt {t} Taler mehr als sonst. Wie viel sollen wir verkaufen?", "",
        &[("Verkauft, so viel es geht", "Wir verkaufen alles davon, was wir irgendwie entbehren können. {a} freut sich, und {f} ist sauer auf uns."), ("Verkauft wie immer", "Wir verkaufen wie immer nur, was übrig ist, und freuen uns über den guten Preis."), ("Verkauft nichts davon", "Davon verkaufen wir erst einmal nichts mehr. {f} rechnet uns das hoch an, {a} leider auch.")],
        "Wir verkaufen weiter wie immer und halten uns aus dem Streit heraus.")),
    (Fall::Markt(2), ("{n} kann die Steuer nicht bezahlen", "Zweimal wart Ihr schon wegen der Steuer bei uns. Wir schulden Euch noch {t} Taler und haben nichts mehr im Beutel. Was sollen wir bloß tun?", "",
        &[("Die Schuld erlassen", "{n} schuldet Euch nichts mehr und erzählt es schon im ganzen Dorf."), ("Mehr Zeit geben", "{n} hat acht Tage mehr Zeit und will bis dahin alles zusammenhaben."), ("Trotzdem eintreiben", "{n} hat das letzte Geld hergegeben und ist weinend nach Hause gegangen.")],
        "Die halbe Schuld ist vergessen. Den Rest bringt {n}, sobald wieder Geld im Haus ist.")),
    (Fall::Herrschaft(0), ("In {a} geht das Brennholz aus", "Die Leute aus {a} haben kaum noch Holz für ihre Öfen. Sollen wir ihnen etwas schicken?", "",
        &[("Schenkt es ihnen", "Der Karren ist voll nach {a} gefahren und mit einem Korb Äpfel zurückgekommen."), ("Verkauft es ihnen", "{a} hat sieben Taler für das Holz bezahlt und war froh, dass überhaupt welches da war."), ("Wir brauchen es selbst", "Das Holz bleibt hier. In {a} werden sie sich das wohl merken.")],
        "{a} hat sich das Holz woanders geholt.")),
    (Fall::Herrschaft(1), ("Kühe aus {a} stehen auf unserer Wiese", "Auf unserer Wiese grasen schon wieder die Kühe aus {a}. Soll ich sie hinüberjagen?", "",
        &[("Jag sie zurück", "{n} hat die Kühe bis über die Grenze gescheucht. In {a} war man darüber gar nicht erfreut."), ("Lass sie fressen", "Die Kühe durften sich satt fressen und haben den Kohl am Rand gleich mitgenommen. {a} lässt schön grüßen."), ("Weidegeld verlangen", "{a} hat drei Taler für das Gras bezahlt, und die Kühe tragen jetzt sogar Glocken.")],
        "Die Kühe sind am Abend von allein heimgegangen.")),
    (Fall::Herrschaft(2), ("Zwei aus {a} sind davongelaufen", "Zwei junge Leute aus {a} sind davongelaufen, weil sie nicht heiraten dürfen. Dürfen wir sie für die Nacht bei uns verstecken?", "",
        &[("Versteckt sie", "Die beiden haben bei {n} auf dem Heuboden geschlafen und sind am Morgen selig weitergezogen. {a} ist wütend auf uns."), ("Bringt sie zurück", "{n} hat die beiden nach {a} zurückgebracht. Auf dem ganzen Weg hat keiner etwas gesagt."), ("Ich rede mit den Eltern", "Ein kleines Geschenk und ein langes Gespräch haben geholfen. In {a} wird nun doch Hochzeit gefeiert.")],
        "Die beiden sind noch in der Nacht weitergezogen.")),
    (Fall::Herrschaft(3), ("{a} lädt uns zum Fest ein", "Ein Bote aus {a} war da. Wir sind zum großen Fest eingeladen! Was bringen wir mit?", "",
        &[("Einen Korb Fisch", "Der Fisch aus unserem Dorf war als Erstes aufgegessen. {n} hat bis zum Morgen getanzt."), ("Ein richtiges Geschenk", "In {a} haben sie unser Geschenk auf den Ehrenplatz gestellt, und {n} saß gleich daneben."), ("Wir bleiben daheim", "Wir sind daheim geblieben. {n} hat am Abend noch lange zu den Lichtern von {a} hinübergeschaut.")],
        "Bis wir uns entschieden hatten, war das Fest in {a} schon vorbei.")),
    (Fall::Herrschaft(4), ("Der Grenzstein zu {a} ist gewandert", "Letzte Woche stand der Grenzstein noch zehn Schritt weiter drüben. Da haben sich die aus {a} ein Stück von unserm Land genommen! Was tun wir?", "",
        &[("Schiebt ihn zurück", "Der Stein steht wieder am alten Platz, und das Holz dahinter gehört uns. {a} hat das natürlich bemerkt."), ("Lasst ihn stehen", "Der Stein bleibt, wo er ist. {n} hat ihm im Vorbeigehen trotzdem einen Tritt gegeben."), ("Zusammen nachmessen", "Bei einem Krug Bier wurde nachgemessen. Der Stein steht jetzt genau dazwischen.")],
        "Den Stein hat niemand mehr angerührt, und jetzt wächst Moos darauf.")),
    (Fall::Herrschaft(5), ("{a} möchte Holz von uns kaufen", "In {a} wird gebaut. Für vier Stämme bieten sie uns acht Taler. Sollen wir einschlagen?", "",
        &[("Verkauft die Stämme", "Die Stämme sind unterwegs nach {a}, und acht Taler liegen in der Truhe."), ("Schenkt ihnen zwei", "{a} hat sich sehr über die zwei Stämme gefreut und will uns zum nächsten Fest einladen."), ("Die brauchen wir selbst", "Die Stämme bleiben hier. {n} hat dem Boten zum Trost einen Apfel mitgegeben.")],
        "{a} hat sich die Stämme anderswo besorgt.")),
    (Fall::Herrschaft(6), ("{a} bittet um Hilfe gegen Räuber", "In {a} schleichen nachts Räuber um die Häuser. Die Leute bitten uns, mit ihnen Wache zu halten. Sollen ein paar von uns hinübergehen?", "",
        &[("Geht hin und helft", "Unsere Leute haben zwei Nächte in {a} gewacht. Die Räuber sind weg, und hier ist einiges liegen geblieben."), ("Wir zahlen eine Wache", "Mit unserem Geld hat {a} zwei Wachen angeworben. Die Räuber haben sich nicht mehr blicken lassen."), ("Wir bleiben hier", "Alle sind daheim geblieben, und {n} hat nachts den Riegel zweimal geprüft.")],
        "Bevor wir geantwortet haben, sind die Räuber schon weitergezogen.")),
    (Fall::Herrschaft(7), ("{n} hat ein Spottlied auf {a} gemacht", "Ich hab ein Lied über {a} gedichtet, und alle lachen Tränen. Darf ich es heute Abend am Feuer singen?", "",
        &[("Sing es laut", "Das Lied hat jeder mitgesungen, leider auch ein Händler. Der ist gleich weiter nach {a} gefahren."), ("Das singst du nicht", "{n} hat das Lied nicht gesungen. In {a} hat man davon gehört und sich über uns gefreut."), ("Sing über uns selbst", "{n} hat schnell ein paar Namen ausgetauscht, und wir haben über uns selbst gelacht.")],
        "{n} hat das Lied nur leise gesummt, und niemand hat den Text verstanden.")),
];

/// Puts the names in. Trade says more than two of them: the good, how much of it, a number of thalers, and the other neighbour.
fn namen(text: &str, namen: &str) -> String {
    let v: Vec<&str> = namen.split('|').collect();
    let &[n, a, w, m, t, f] = v.as_slice() else { return setze(text, namen, 0) };
    let zahl = |x: &str| x.parse::<i32>().unwrap_or(0);
    let w = Ware::ALLE[zahl(w) as usize % Ware::ALLE.len()];
    let ware = match w {
        Ware::Stamm => "Baumstämme",
        Ware::Stein => "Steine",
        w => w.name(),
    };
    setze(&text.replace("{w}", ware).replace("{m}", &super::stueck(zahl(m) as u32, w)).replace("{f}", f), &format!("{n}|{a}"), zahl(t))
}
fn worte(was: Fall) -> Option<&'static Wort> {
    match was {
        Fall::Dorf(k) => FAELLE.get(k as usize),
        Fall::Vergehen(k) => super::vergehen::VERGEHEN.iter().find(|x| x.0 == k).map(|x| &x.1),
        _ => ANDERE.iter().find(|x| x.0 == was).map(|x| &x.1),
    }
}
/// The slip at the edge.
pub fn frage(was: Fall, wer: &str) -> String {
    namen(worte(was).map_or("{n} möchte dich etwas fragen", |w| w.0), wer)
}
/// What the one or the other one says. The other one says nothing if it is not their matter.
pub fn frage_sagt(g: &Gelegenheit, zweiter: bool) -> String {
    namen(worte(g.was).map_or("", |w| if zweiter { w.2 } else { w.1 }), &g.namen)
}
pub fn wegwort(g: &Gelegenheit, k: usize) -> String {
    if let Fall::Vergehen(was) = g.was
        && let Some(name) = super::vergehen::verdacht(was, &g.namen, k)
    {
        return name;
    }
    namen(worte(g.was).and_then(|w| w.3.get(k)).map_or("", |w| w.0), &g.namen)
}
/// How it went, also if nobody answered.
pub fn beschluss(was: Fall, wer: &str, weg: Option<u8>) -> String {
    if let (Fall::Vergehen(f), Some(k)) = (was, weg)
        && let Some(t) = super::vergehen::verdacht_ende(f, wer, k as usize)
    {
        return namen(t, wer);
    }
    namen(worte(was).map_or("", |w| weg.map_or(w.4, |k| w.3.get(k as usize).map_or("", |w| w.1))), wer)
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
/// With the longest names there are, and nothing left between braces.
#[test]
fn der_handel_hat_worte() {
    for (k, wege) in [(0, 3), (1, 3), (2, 3)] {
        for w in 0..Ware::ALLE.len() {
            let n = format!("Tuchhändlerin Seidel|Frau Walburga|{w}|13|27|Abt Ambros");
            let (was, mut g) = (Fall::Markt(k), Gelegenheit::neu(Fall::Markt(k), 1));
            g.namen = n.clone();
            let mut alle = vec![(frage(was, &n), 62), (frage_sagt(&g, false), 190), (beschluss(was, &n, None), 140)];
            (0..wege).for_each(|i| alle.extend([(wegwort(&g, i), 34), (beschluss(was, &n, Some(i as u8)), 150)]));
            assert!(frage_sagt(&g, true).is_empty() && wegwort(&g, wege).is_empty());
            for (t, lang) in alle {
                assert!(!t.is_empty() && !t.contains('{') && t.chars().count() <= lang, "Fall {k}, {} ({}): {t}", Ware::ALLE[w].name(), t.chars().count());
            }
        }
    }
}
