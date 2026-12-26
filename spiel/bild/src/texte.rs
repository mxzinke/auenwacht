//! All words of the game. Few, and with a wink where a person speaks.
use crate::geschichten;
use regeln::bauen::Lage;
use regeln::bauen::Nein;
use regeln::festzeit::{Festzeit, festzeit};
use regeln::kirche::Abschnitt;
use regeln::leute::{Haltung, Mensch, Wer};
use regeln::nacht::Klatsch;
use regeln::nachtleben::Schwung;
use regeln::vorfall::{Fremd, Sache, Vorfall};
use regeln::welt::{Grund, Tod, Was};
use regeln::wunsch::Anliegen;
use regeln::{Art, Ware, Welt};

pub const JAHRESZEIT: [&str; 4] = ["Frühling", "Sommer", "Herbst", "Winter"];

pub fn wozu(a: Art) -> &'static str {
    use Art::*;
    match a {
        Burg => "Hier wohnst du.",
        Lager => "Platz für Vorräte.",
        Wohnhaus => "Ein Dach für eine Familie.",
        Forsthuette => "Daran baut man Holzfäller, Säge und Förster.",
        Uferhaus => "Daran baut man Fischer und Salzerei.",
        Bauernhof => "Daneben kommt der Acker. Später vielleicht ein Schaf.",
        Berghuette => "Daran baut man Steinbruch und Stollen.",
        Muehle => "Mahlt Korn zu Mehl.",
        Handwerkerhaus => "Daran baut man Backstube und Schmiede.",
        Marktplatz => "Lockt Händler an.",
        Taverne => "Bier gegen schlechte Laune.",
        Wachturm => "Platz für vier Wachen.",
        Holzfaeller => "Fällt Bäume, hackt Brennholz.",
        Saege => "Macht Bretter aus Stämmen.",
        Foerster => "Pflanzt neue Bäume.",
        Fischer => "Fängt Fisch.",
        Salzerei => "Macht Fisch haltbar.",
        Acker => "Hier wächst Korn für Brot und Bier.",
        Weide => "Schafe. Und Wolle.",
        Ochsenstall => "Ein Ochse trägt für vier.",
        Steinbruch => "Bricht Stein aus dem Fels.",
        Stollen => "Holt Erz aus einer Ader.",
        Backstube => "Bäckt Brot aus Mehl.",
        Schmiede => "Werkzeug oder Waffen.",
        Braukeller => "Braut Bier aus Korn.",
        Karrenschuppen => "Karren tragen mehr als Arme.",
        Keller => "Kühl. Essen hält länger.",
        Gaestekammer => "Händler bleiben über Nacht.",
        Vorposten => "Macht Nachbarland zu deinem.",
        Mauer => "Ein Ring ums Dorf. Erst aus Holz, dann aus Stein.",
        Eckturm => "Damit die Mauer weiß, wo sie abbiegt.",
        Tor => "Ein Loch in der Mauer, aber mit Absicht.",
        Weg => "Zieh den Weg mit der Maus oder klick auf einen Trampelpfad.",
        Bergfried => "Ein Turm aus Stein. Räuber mögen keine Türme.",
        Palas => "Ein Saal, eine Kapelle und tiefe Keller.",
        Rundtuerme => "Zwei Türme links und rechts vom Tor.",
        Stadtburg => "Damit die Nachbarn etwas zum Reden haben.",
        Brunnenhaus => "Gutes Wasser. Brot und Bier werden schneller fertig, und wer schwach ist, wird seltener krank.",
        Glockenturm => "Die hört man drei Täler weit. Händler nehmen mehr ab, ehe der Preis fällt.",
        Gaestehaus => "Vier Kammern für Fremde. Sie zahlen, erzählen und handeln einen Tag länger.",
        Marktkreuz => "Zweimal im Jahr Jahrmarkt, mit Brief und Siegel.",
        Stadtkirche => "Ein Jahr Arbeit, eher zwei. Bezahlt wird Stück für Stück.",
    }
}
/// What stands above the panel of a house.
pub fn bauname(b: &regeln::bauen::Bau) -> &'static str {
    match (b.art, b.steht_als()) {
        (Art::Mauer, 0) => "Palisade",
        (Art::Mauer, 2) => "Wehrgang",
        (a, _) => a.name(),
    }
}
/// "Uta, Till und Klaus", and beyond four only how many.
pub fn und(namen: &[&str]) -> String {
    match namen {
        [] => String::new(),
        [a] => a.to_string(),
        [v @ .., z] => format!("{} und {z}", v.join(", ")),
    }
}
/// Wendelin's last entry.
pub fn ende(welt: &regeln::Welt) -> String {
    let kinder: Vec<&str> = welt.geschichte.abgeholt.iter().map(|n| n.as_str()).collect();
    if !kinder.is_empty() {
        let (wer, wohnt) = match kinder.len() {
            1 => (kinder[0].to_string(), "wohnt"),
            2..=4 => (und(&kinder), "wohnen"),
            n => (format!("Alle {n} Kinder"), "wohnen"),
        };
        return format!(
            "{wer} {wohnt} jetzt bei der Muhme, gleich hinter dem Hügel. Ich hab sie bis zum Bach gebracht. Es gibt dort einen warmen Ofen, eine dicke Katze und jeden Abend Suppe. Um die Gräber hier kümmere ich mich. {} war ein gutes Dorf.",
            welt.ortsname()
        );
    }
    format!("Herrschaft? Hier ist keiner mehr. Ich bin zweimal von Tür zu Tür. Den Schlüssel von {} hab ich noch. Ich behalt ihn, wenn es recht ist.", welt.ortsname())
}
/// When the next family arrives, as short as a label.
pub fn ankunft(welt: &Welt) -> String {
    match welt.naechster_zuzug() {
        (0, h) => format!("Heute, {h} Uhr"),
        (_, h) => format!("Morgen, {h} Uhr"),
    }
}
/// What the steward has to say when a new trade is open.
pub fn vogt(a: Art) -> &'static str {
    use Art::*;
    match a {
        Forsthuette => "Guten Morgen, Herrschaft! Ich bin Wendelin, der Vogt. Vier Häuser haben wir, Wald und ein Loch im Dach. Klickt unten auf die Forsthütte!",
        Holzfaeller => "Die Hütte steht. Jetzt noch wer mit Axt. Klickt auf die Hütte, nehmt den Holzfäller und setzt ihn gleich daneben.",
        Saege => "Bretter bräuchten wir, also eine Säge. Auf Stämmen schläft es sich krumm, ich hab einen Abdruck.",
        Uferhaus => "Schon wieder Kohl. Bitte, Herrschaft, ein Uferhaus! Am Wasser gäbe es Fisch.",
        Fischer => "Am Uferhaus fehlt noch der Fischer. Vom Ufer aus lachen ihn die Fische aus, sagt er.",
        Wohnhaus => "Meine Base zieht her, mit Mann und Kindern. In meine Kammer kommen sie nicht. Baut ihnen ein Haus!",
        Berghuette => "Am Waldrand steht Fels. Mit einer Berghütte kämen wir an Steine. Sie laufen immerhin nicht weg.",
        Steinbruch => "Jetzt der Steinbruch, direkt an den Fels. Bitte nicht unter meine Füße.",
        Lager => "Das Lager wird voll. Gestern lag ein Fisch auf meinem Kopfkissen.",
        Bergfried | Palas | Rundtuerme | Stadtburg => "Die Steinmetze fragen, ob die Burg größer werden darf. Ich hab gesagt, ich frag mal.",
        Weg => "Wo sie laufen, stirbt das Gras. Klickt auf einen Pfad. Leuchtet er, klickt noch mal. Dann kommt Kies drauf.",
        Bauernhof => "Am Tor steht ein Bauer. Riecht nach Arbeit. Gebt ihm einen Hof!",
        Acker => "Zum Hof gehört ein Acker. Wir säen bis Frühsommer und im Herbst. Jammern geht immer.",
        Muehle => "Korn ist wie Kies, nur staubiger. Baut eine Mühle, sonst brauchen wir einen Zahnzieher.",
        Handwerkerhaus => "Handwerker wollen ein Haus für sich. Sie sagen, wir andern stehen im Weg.",
        Backstube => "Baut die Backstube. Um vier bin ich da. Weckt mich halt.",
        Schmiede => "Die Äxte sind so stumpf, die Bäume lachen schon. Ein Schmied muss her.",
        Foerster => "Hinter dem Haus wird der Wald dünn. Ein Förster setzt neue Bäume. Er redet auch mit ihnen.",
        Marktplatz => "Pfiffig verkauft uns alles, was er sonst nicht loswird. Mit einem Marktplatz kämen richtige Händler.",
        Karrenschuppen => "Die Leute tragen sich krumm. Mit Karren ginge es besser. Bremsen haben sie keine.",
        Taverne => "Eine Taverne! Nicht für mich. Für die Stimmung.",
        Braukeller => "Kein Bier, Herrschaft! Ein Braukeller, ich fleh Euch an.",
        Vorposten => "Nebenan liegt Land herum und keiner räumt es auf. Ein Vorposten, und es ist unser.",
        Wachturm => "Volle Lager sprechen sich herum. Auch bei den Falschen. Ein Turm wäre gut.",
        Mauer => "Die spazieren hier rein wie in eine Taverne. Pfähle ums Dorf! Den Ring hab ich schon aufgemalt.",
        Eckturm => "Ein Turm an jeder Ecke. Sonst zieht es.",
        Tor => "Ohne Tor kommt auch keiner mehr raus. Ich hab es ausprobiert.",
        Salzerei => "Nach zwei Nächten kann Fisch verderben. Salzfisch hält ewig.",
        Keller => "Im Keller bleibt alles frisch. Der Weg hinunter ist steil, sagt mein Knie.",
        Weide => "Schafe, Herrschaft! Vorne Lärm, außen Wolle.",
        Ochsenstall => "Ein Ochse zieht, was vier Leute tragen, und beschwert sich seltener.",
        Gaestekammer => "Händler mit Bett bleiben länger. Händler mit Wein auch.",
        Stollen => "Unter dem Berg liegt Erz. Einer muss runter. Ich hab Rücken.",
        Brunnenhaus => "Baut dem Wasser ein Haus! Ich bin schon dreimal hineingefallen. Zweimal im Dunkeln.",
        Glockenturm => "Einer will eine Glocke. Er sagt, sonst verschläft er noch die eigene Beerdigung.",
        Gaestehaus => "Letzte Nacht schlief ein Händler in meinem Schrank. Er sagt, das Bett war hart und der Wirt war ich.",
        Marktkreuz => "Ein Marktkreuz, Herrschaft! Zweimal im Jahr Jahrmarkt. Und dreimal im Jahr Kopfweh.",
        Stadtkirche => "Ein Baumeister steht am Tor. Er heißt Lotrecht, geht aber etwas schief. Er will uns eine Kirche bauen, so eine richtige.",
        Burg => "",
    }
}
/// What the one at the gate says who wants to work there.
pub fn meister(a: Art) -> &'static str {
    use Art::*;
    match a {
        Forsthuette => "Ich hab eine Säge, eine Axt und keine Tür. Eine Hütte im Wald, mehr will ich gar nicht.",
        Holzfaeller => "Der Baum da drüben schaut mich seit Tagen blöd an. Lasst mich ran!",
        Saege => "Mein Vater hat gesägt, mein Großvater hat gesägt. Ich hab noch alle Finger. Einer muss es ja schaffen.",
        Uferhaus => "Ich will ans Wasser. Hier oben riecht es nach meinem Schwager.",
        Fischer => "Ich red nicht viel. Fische mögen das. Mein Hund auch.",
        Wohnhaus => "Wir schlafen zu fünft in einem Bett. Drei davon treten.",
        Berghuette => "Steine kann man stapeln, werfen und verkaufen. Zeigt mir einen Kohlkopf, der das kann!",
        Steinbruch => "Gebt mir einen Hammer. Ich bin eh grad wütend.",
        Lager => "Ich hab gestern vier Stunden einen Käse gesucht. Er war unter mir. Wir brauchen ein Lager!",
        Weg => "Mein linker Schuh steckt noch vor dem Haus. Der rechte dahinter. Können wir da Steine hinlegen?",
        Bauernhof => "Ich kann säen, ernten und auf das Wetter schimpfen. Das Schimpfen mach ich schon. Fehlt der Hof.",
        Acker => "Ich hab die Taschen voll Korn. Wenn ich nicht bald säe, wächst es mir aus der Hose.",
        Muehle => "Zwei runde Steine, mehr braucht es nicht. Und jemand, der sie dreht. Das bin dann wohl ich.",
        Handwerkerhaus => "Ich hämmere daheim. Meine Schwiegermutter wohnt auch daheim. Einer von uns muss raus.",
        Backstube => "Riecht Ihr Brot? Eben. Mir fehlt die Backstube.",
        Schmiede => "Ich mach alles aus Eisen. Einmal hab ich einen Löffel gemacht. Es war ein Hufeisen, aber die Suppe hat gehalten.",
        Foerster => "Ich hab dem Ahorn versprochen, dass er Enkel kriegt.",
        Marktplatz => "Ich kann feilschen! Neulich hab ich meine Kuh verkauft und zurückgekauft. Fast ohne Verlust.",
        Karrenschuppen => "Mein Rücken macht Geräusche. Er will einen Karren, sagt er.",
        Taverne => "Ich kann acht Krüge auf einmal tragen. Vier davon kommen an.",
        Braukeller => "Herrschaft, ich brauch den Keller. Oben zählt der Wirt mit.",
        Vorposten => "Drüben wohnt keiner. Da widerspricht mir auch keiner. Lasst mich hin!",
        Wachturm => "Heut Nacht stand einer vor meinem Fenster. Es war mein Schatten. Aber was, wenn nicht?",
        Mauer => "Bei mir ist eingebrochen worden. Gestohlen haben sie nichts, aber aufgeräumt! Ich will Pfähle. Mit Spitzen.",
        Tor => "Ich steh gern irgendwo und frag, wer da ist. Dafür bräuchte ich ein Tor.",
        Salzerei => "Der Fisch von gestern hat mich heut gegrüßt. Wir sollten ihn einsalzen.",
        Keller => "Meine Milch steht jetzt von allein. Wir brauchen es kühler.",
        Weide => "Ich hatte schon einen Namen für jedes Schaf. Jetzt fehlen nur die Schafe.",
        Ochsenstall => "Er heißt Gustav, wiegt so viel wie die Kapelle und sucht Arbeit.",
        Gaestekammer => "Der Händler schlief bei mir. Zum Umdrehen mussten wir beide aufstehen.",
        Stollen => "Ich bin klein, ich seh gut im Dunkeln und keiner vermisst mich zum Essen. Wo ist der Berg?",
        _ => "Ich hätte da eine Idee. Sie ist groß und aus Stein.",
    }
}
/// What this trade needs before it: the first missing piece of its chain.
pub fn grundlage(welt: &Welt, a: Art) -> Art {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x);
    let davor = match a {
        Art::Muehle => Some(Art::Acker),
        Art::Backstube => Some(Art::Muehle),
        Art::Braukeller => Some(Art::Acker),
        _ => None,
    };
    let haus = a.plan().an.iter().copied().find(|x| welt.erlaubt(*x));
    match [haus, davor].into_iter().flatten().find(|&x| x != a && !da(x) && !a.plan().an.iter().any(|y| *y != x && da(*y) && Some(x) == haus)) {
        Some(x) if welt.erlaubt(x) => grundlage(welt, x),
        _ => a,
    }
}
/// Houses in a sentence want their article. m, f and n; the round towers are many.
fn geschlecht(a: Art) -> char {
    use Art::*;
    match a {
        Holzfaeller | Foerster | Fischer | Bauernhof | Acker | Marktplatz | Wachturm | Ochsenstall | Steinbruch | Stollen | Braukeller | Karrenschuppen | Keller | Vorposten
        | Eckturm | Weg | Bergfried | Palas | Glockenturm => 'm',
        Lager | Wohnhaus | Uferhaus | Handwerkerhaus | Tor | Brunnenhaus | Gaestehaus | Marktkreuz => 'n',
        Rundtuerme => 'p',
        _ => 'f',
    }
}
pub fn der(a: Art) -> String {
    let der = match geschlecht(a) {
        'm' => "der",
        'n' => "das",
        _ => "die",
    };
    format!("{der} {}", a.name())
}
pub fn den(a: Art) -> String {
    if geschlecht(a) == 'm' { format!("den {}", a.name()) } else { der(a) }
}
/// Where somebody works: at the woodcutter's, on the field, in the mill.
fn bei(a: Art) -> String {
    use Art::*;
    let wo = match a {
        Holzfaeller | Foerster | Fischer => "beim",
        Acker | Marktplatz | Wachturm | Vorposten => "auf dem",
        Weide => "auf der",
        _ if geschlecht(a) == 'f' => "in der",
        Rundtuerme => "in den",
        _ => "im",
    };
    format!("{wo} {}", a.name())
}
fn vorne_gross(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str())
}
/// Puts a house into a sentence: {n} the bare name, {der} and {den} with the article, {bei} the place. Large letter, large word.
pub fn haus(t: &str, a: Art) -> String {
    let mut t = t.replace("{n}", a.name());
    for (k, w) in [("der", der(a)), ("den", den(a)), ("bei", bei(a))] {
        t = t.replace(&format!("{{{k}}}"), &w).replace(&format!("{{{}}}", vorne_gross(k)), &vorne_gross(&w));
    }
    t
}
/// The first one stands where nothing fits beside it.
pub fn kein_anbau(a: Art, an: Art) -> String {
    format!("{}: Hier ist kein Platz. Baut woanders, erst {}, dann {}.", a.name(), den(an), den(a))
}
/// Nobody here makes it: the dealer brings it on his next day.
pub fn bestelle(w: Ware, g: regeln::markt::Gast, tage: u32) -> String {
    let wann = in_tagen(tage);
    format!("{} kommt {wann} und bringt {}, wenn wir bestellen. Angeschrieben wird nicht. Ich hab gefragt.", g.name(), w.name())
}
/// What the steward says when something happens for the first time that one should not miss.
pub fn moment(w: &regeln::welt::Was) -> Option<&'static str> {
    use regeln::{welt::Was, wunsch::Rang::*};
    Some(match w {
        Was::Rang(Hofdorf) => "Herrschaft! Wir sind jetzt ein Hofdorf. Ich hab mir schon ein neues Schild für meine Tür gemalt.",
        Was::Rang(Dorf) => "Ein richtiges Dorf! Meine Mutter hat immer gesagt, aus mir wird nichts. Aus dem Dorf schon.",
        Was::Rang(_) => "Schon wieder größer! Bald kenn ich die Leute nicht mehr. Es hat auch Vorteile.",
        Was::Ernte(..) => "Das Korn ist reif! Unser erstes. Ich hab schon mal reingebissen. Man muss es wohl erst mahlen.",
        _ => return None,
    })
}
/// What the robbers have got: only what there is, never nought pieces.
fn beute(n: impl Into<i64>, taler: impl Into<i64>) -> String {
    match (n.into(), taler.into()) {
        (n, ..=0) => format!("{n} Stück"),
        (0, t) => format!("{t} Taler"),
        (n, t) => format!("{n} Stück und {t} Taler"),
    }
}
/// Who has seen them go, and what there is to say about it.
fn umgekehrt(n: u16, warum: regeln::raub::Umkehr, wer: &str, zeit: f64) -> String {
    use regeln::raub::Umkehr::*;
    let saetze: &[&str] = match warum {
        Mauer => &[
            "Einer hat ans Tor geklopft. Ich hab gesagt, es ist keiner da.",
            "Sie wollten über die Mauer. Dann hat einer gefragt, wer zuerst geht.",
            "Einer hat gedrückt, wo ziehen steht. Dann sind sie heim.",
            "Der Lange hat sich dagegen gelehnt. Die Mauer hat gewonnen.",
        ],
        Wache => &["Ich hab nur geniest. Da sind sie gerannt.", "Ich hab den Spieß gehoben. Er war mir bloß im Weg.", "Ich hab Buh gesagt. Mehr war nicht geplant."],
        Gabeln => &["Mist fahr ich jeden Tag. Der hier ist selber gelaufen.", "Sie haben an der Gabel gerochen. Dann hatten sie es eilig."],
        Hell => &[
            "Ich hab gewinkt. Da haben sie gemerkt, dass man sie sieht.",
            "Räuber am hellen Tag! Einer hat sich hinter seinem Hut versteckt.",
            "Sie haben die Nacht gesucht. Ich hab gesagt, die kommt später.",
        ],
    };
    let wort = if n == 1 { "Einer kehrt um".into() } else { format!("{n} kehren um") };
    format!("{wort}. {wer}: „{}“", fassung((zeit / 60.) as u64, saetze))
}
/// Before and after the click that orders.
pub fn bestellt_wird(w: Ware, n: u16, preis: i32) -> String {
    format!("{n} {} bestellen, rund {preis} Taler. Bezahlt wird, wenn der Wagen da ist.", w.name())
}
/// The neighbours' wagon, paid already.
pub fn fuhre_kommt(w: Ware, n: u16, tage: u32) -> String {
    format!("{n} {}, bezahlt. Der Wagen kommt {} über die Straße.", w.name(), in_tagen(tage))
}
pub fn bestellt(w: Ware, n: u16, tage: u32) -> String {
    format!("{n} {} bestellt, kommt {}", w.name(), in_tagen(tage))
}
/// The dealer stands there and has it on the wagon.
pub fn am_stand(w: Ware, g: regeln::markt::Gast, tag: u32) -> String {
    fassung(tag as u64, &["{g} steht am Markt und hat {w} dabei. Schaut hin, ehe der Wagen rollt.", "{g} hat {w} dabei. Ich hab schon gewunken. Kaufen müsst Ihr."])
        .replace("{g}", g.name())
        .replace("{w}", w.name())
}
pub fn gastbild(g: regeln::markt::Gast) -> &'static str {
    ["haendler_kraemer", "haendler_salz", "haendler_tuch", "haendler_korn"][g as usize]
}
pub fn in_tagen(n: u32) -> String {
    match n {
        0 => "heute".into(),
        1 => "morgen".into(),
        n => format!("in {n} Tagen"),
    }
}
/// So much of it, the way one says it.
pub fn stueck(n: u32, w: Ware) -> String {
    use Ware::*;
    let (eins, viele) = match w {
        Stamm => ("Stamm", "Stämme"),
        Bretter => ("Brett", "Bretter"),
        Stein => ("Stein", "Steine"),
        Brennholz => ("Bündel Brennholz", "Bündel Brennholz"),
        Korn | Mehl | Salz | Wolle | Kohle => ("Sack", "Säcke"),
        Brot => ("Laib Brot", "Laibe Brot"),
        Kohl | Fisch => ("Korb", "Körbe"),
        Bier | Wein | Salzfisch => ("Fass", "Fässer"),
        Eisen => ("Barren Eisen", "Barren Eisen"),
        Glas => ("Scheibe Glas", "Scheiben Glas"),
        Tuch => ("Ballen Tuch", "Ballen Tuch"),
        Werkzeug | Waffen => ("Kiste", "Kisten"),
    };
    let wort = if n == 1 { eins } else { viele };
    // Sacks, casks and baskets say what is in them.
    if matches!(w, Korn | Mehl | Salz | Wolle | Kohle | Kohl | Fisch | Bier | Wein | Salzfisch | Werkzeug | Waffen) {
        format!("{n} {wort} {}", w.name())
    } else {
        format!("{n} {wort}")
    }
}
/// How a site gets on, in the words of the steward: what is really the matter there, and not twice the same.
pub fn baustelle(welt: &Welt, art: Option<Art>) -> Option<String> {
    // The church takes years: about her only when asked.
    let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss && !b.art.reihe() && art.map_or(b.kirche.is_none(), |a| a == b.art))?;
    let n = b.art.name();
    // Each site has its say once a day, and the next one hears the next version.
    let tag = (b.id as u64) << 32 | welt.tag() as u64;
    let fehlt = b.posten().iter().map(|&(w, _)| (w, b.fehlt(w))).find(|x| x.1 > 0);
    let (w, k) = fehlt.unwrap_or((Ware::Stamm, 0));
    let nacht = !welt.arbeitszeit();
    let axt = welt.bauten.iter().any(|b| b.art == Art::Holzfaeller && b.fertig());
    let t = if fehlt.is_some() && w == Ware::Stamm && !axt && welt.gezaehlt(w)[0] == 0 {
        reihum(
            7,
            tag,
            &[
                "{n}: Kein Stamm mehr da, und noch kein Holzfäller. Einer geht mit der alten Axt in den Wald. Sie ist sehr alt.",
                "{n}: Alles Holz verbaut. Einer fällt Baum für Baum, mit der Axt vom Opa. Wenn Ihr was abreißt, geht es schneller.",
            ],
        )
    } else if fehlt.is_some() && welt.gezaehlt(w)[0] == 0 {
        reihum(
            0,
            tag,
            &[
                "{n}: {m} zu wenig, und das Lager ist leer. Ich hab sogar unter meinem Bett nachgesehen.",
                "{n}: Wir brauchen noch {m} und haben null. Ich hab zweimal gezählt, es blieb bei null.",
                "{n}: Es fehlt noch was, nämlich {m}. Wer hat das gebaut, bevor er gezählt hat? Ach so.",
                "{n}: Ohne {m} wird das nichts. Ich könnte mein Bett spenden. Tu ich aber nicht.",
            ],
        )
    } else if nacht {
        reihum(
            1,
            tag,
            &[
                "{n}: Da schläft alles, sogar der Hammer. Lasst ihn noch kurz.",
                "{n}: Lasst sie ausschlafen. Letztes Mal haben sie eine Tür ins Dach gebaut.",
                "{n}: Erst nach dem Aufstehen. Wer weckt den mit der Axt?",
            ],
        )
    } else if fehlt.is_some() && welt.kommt(b.id, w) > 0 {
        reihum(
            2,
            tag,
            &[
                "{n}: Es fehlt noch was, nämlich {m}. Einer ist schon unterwegs und schnauft.",
                "{n}: Da kommt gleich was. Der Träger hat nur kurz jemanden getroffen. Und dann noch jemanden.",
                "{n}: Noch {m}, dann ist alles beisammen. Aus dem Weg, da kommt schon was!",
                "{n}: Sie schleppen schon. Ich trag ja nicht mit. Einer muss gucken.",
                "{n}: Noch {m}. Der Träger sagt, das war gestern leichter.",
                "{n}: Ich hab den Träger angefeuert. Er hat gesagt, ich soll lieber anfassen. Frech.",
            ],
        )
    } else if fehlt.is_some() && welt.gezaehlt(w)[0] < k as u32 {
        // Some of it is there, but not enough: nobody says the store is full then.
        reihum(
            6,
            tag,
            &[
                "{n}: Noch {m}, und es liegen nur {d} da. Ich hab von hinten gezählt, es wurden nicht mehr.",
                "{n}: {d} da, {m} gebraucht. Den Rest muss erst wer machen.",
                "{n}: Es fehlen {m}. {d} haben wir. Ich hab den Bauplan umgedreht, da steht dasselbe.",
            ],
        )
    } else if fehlt.is_some() && !welt.dorf().any(|m| m.tauglich() && m.arbeit.is_none()) {
        reihum(
            3,
            tag,
            &[
                "{n}: Alles läge bereit, aber die Leute haben schon was zu tun. Oder sie tun so.",
                "{n}: Keine Hand frei. Zieht jemanden ab, dann kann er tragen.",
                "{n}: Da fehlt ein Träger. Ich würde ja, aber ich hab ein Amt.",
            ],
        )
    } else if fehlt.is_some() {
        reihum(
            4,
            tag,
            &[
                "{n}: Noch {m}. Es liegt im Lager, jetzt muss es nur noch laufen lernen.",
                "{n}: Noch {m}. Vorrat ist da, der Nächste mit freien Händen bringt es.",
                "{n}: Noch {m}. Ich hab es laut gerufen. Einer hat genickt.",
            ],
        )
    } else {
        reihum(
            5,
            tag,
            &[
                "{n}: Sie hämmern schon. Ich hab die Schläge gezählt, dann hab ich geschlafen.",
                "{n}: Das wird was. Es sieht nur noch aus wie ein Haufen.",
                "{n}: Holz ist da, Nägel sind da. Jetzt fehlt nur noch Fleiß.",
                "{n}: Einer hat sich auf den Daumen gehauen, es geht also voran.",
                "{n}: Ich hab gesagt, das ist schief. Sie haben gesagt, ich steh schief.",
            ],
        )
    };
    Some(t.replace("{n}", n).replace("{m}", &stueck(k as u32, w)).replace("{d}", &welt.gezaehlt(w)[0].to_string()))
}
/// The next version whenever there is something new to say, so that nothing comes twice before all had their turn.
fn reihum<'a>(fach: usize, anlass: u64, worte: &[&'a str]) -> &'a str {
    thread_local! {
        static DRAN: std::cell::Cell<[(u64, usize); 8]> = const { std::cell::Cell::new([(u64::MAX, usize::MAX); 8]) };
    }
    let mut d = DRAN.get();
    if d[fach].0 != anlass {
        // Not every village starts with the same one.
        let nr = if d[fach].1 == usize::MAX { (anlass >> 32) as usize } else { d[fach].1 + 1 };
        d[fach] = (anlass, nr);
        DRAN.set(d);
    }
    worte[d[fach].1 % worte.len()]
}
/// Too far off for something that leans on a house: which house it leans on is worth more than that it is far.
pub fn zu_weit(a: Art) -> Option<String> {
    let an = a.plan().an;
    a.anbau().then(|| an.first().map(|h| format!("Gleich neben „{}“", h.name()))).flatten()
}
/// Why an annexe finds no room anywhere: its house is not there, not done, or hemmed in.
pub fn kein_platz(welt: &Welt, a: Art) -> String {
    let an = a.plan().an;
    let haus = |b: &&regeln::Bau| an.contains(&b.art) && !b.abriss;
    let Some(n) = an.first().map(|x| x.name()) else { return nein(Nein::Belegt).into() };
    if let Some(b) = welt.bauten.iter().filter(haus).find(|b| b.fertig()) {
        return format!("Neben „{}“ ist kein Platz mehr", b.art.name());
    }
    match welt.bauten.iter().find(haus) {
        Some(b) => format!("„{}“ ist erst zu {} von 100 fertig", b.art.name(), (b.fortschritt * 100.) as i32),
        None => format!("Bau zuerst „{n}“ für diesen Anbau."),
    }
}
/// One of several ways to put it. The same number always picks the same one.
pub fn fassung<'a>(nr: u64, worte: &[&'a str]) -> &'a str {
    worte[(nr % worte.len() as u64) as usize]
}
/// Before the axe falls on something that is lived in, worked in or full.
pub fn abriss_frage(welt: &Welt, id: u32) -> String {
    let f = welt.abriss_folgen(id);
    let Some(b) = welt.bau(id) else { return String::new() };
    let nr = id as u64 + welt.tag() as u64;
    if let Some(h) = welt.haushalte.iter().find(|h| h.haus == Some(id)) {
        return fassung(
            nr,
            &[
                "Da wohnt Familie {f}. Noch ein Klick, und Ihr sagt es ihnen. Ich sag so was nicht.",
                "Familie {f} hat noch Suppe auf dem Herd. Wirklich? Dann klickt noch mal.",
                "{f} zahlt nie, singt laut und wohnt genau da. Noch ein Klick, und es ist vorbei mit dem Dach.",
            ],
        )
        .replace("{f}", &h.name);
    }
    if f.anbauten > 0 {
        let k = if f.anbauten == 1 { "der Anbau" } else { "alles, was dranhängt," };
        return haus(
            fassung(
                nr,
                &[
                    "{Der} geht nicht allein. Da fällt {k} gleich mit. Noch ein Klick, und ich halte mir die Ohren zu.",
                    "Wenn {der} fällt, fällt {k} mit. Aus Treue. Klickt noch mal, wenn Ihr das aushaltet.",
                ],
            ),
            b.art,
        )
        .replace("{k}", k);
    }
    if f.haende > 1 {
        return haus(
            fassung(
                nr,
                &[
                    "{n}: Da arbeiten {k}! Zumindest sieht es so aus. Noch ein Klick, wenn es sein muss.",
                    "Fällt {der}, stehen {k} mehr bei mir herum. Klickt noch mal, wenn Ihr das aushaltet.",
                ],
            ),
            b.art,
        )
        .replace("{k}", &f.haende.to_string());
    }
    if f.haende > 0 {
        return haus(
            fassung(
                nr,
                &[
                    "{n}: Da arbeitet jemand! Zumindest sieht es so aus. Noch ein Klick, wenn es sein muss.",
                    "Fällt {der}, steht einer mehr bei mir herum. Klickt noch mal, wenn Ihr das aushaltet.",
                    "{Den} abreißen? Ich frag nur, weil da noch einer drin ist. Noch ein Klick.",
                ],
            ),
            b.art,
        );
    }
    haus(
        fassung(
            nr,
            &[
                "{Der} ist nicht leer. Das müssen wir alles tragen. Wir heißt nicht ich. Noch ein Klick.",
                "Da liegt noch was drin. Gute Sachen. Klickt noch mal, wenn Ihr’s ernst meint.",
            ],
        ),
        b.art,
    )
}
/// The axe has been ordered, or called back.
pub fn abriss(welt: &Welt, id: u32, bleibt: bool) -> String {
    let nr = id as u64 + (welt.zeit / 7.) as u64;
    let w: &[&str] = if bleibt {
        &[
            "{Der} bleibt. Hab ich mir gleich gedacht. Die Axt lag auch noch gar nicht da.",
            "Doch nicht? Gut. Ich hatte es noch keinem gesagt. Nur der Bäckerin. Also allen.",
            "Alle wieder rein, war nur ein Scherz! Sie lachen nicht.",
        ]
    } else {
        &[
            "Gut, {der} kommt weg. Ich zähl langsam. Falls Ihr’s Euch überlegt.",
            "{n}, letzte Worte? Keine. Sie holen schon die Äxte. Sie suchen sie noch.",
            "Weg damit. Zwei von drei Brettern retten wir, das dritte war schon immer beleidigt.",
        ]
    };
    welt.bau(id).map_or(String::new(), |b| haus(fassung(nr, w), b.art))
}
thread_local! {
    static VERSUCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
/// After every try in vain the next word is another one.
pub fn vergeblich() {
    VERSUCH.set(VERSUCH.get() + 1);
}
/// Why it does not go.
pub fn nein(n: Nein) -> &'static str {
    let w: &[&'static str] = match n {
        Nein::Fremd => &["Nicht unser Land", "Das gehört dem Nachbarn, und der zählt nach", "Fremder Boden"],
        Nein::Wasser => &["Zu nass", "Da steht Wasser", "Das schwimmt uns weg"],
        Nein::Hang => &["Zu steil", "Da rollt der Tisch zur Tür hinaus", "Such was Flacheres"],
        Nein::Belegt => &["Hier ist kein Platz", "Da steht schon was", "Zu eng"],
        Nein::Fels => &["Blanker Fels", "Da bricht der Spaten", "Fels. Der Spaten sagt nein"],
        Nein::KeinWeg => &["Da führt kein Weg hin", "Hinfliegen kann nur die Krähe"],
        Nein::KeinWasser => &["Das muss ans Wasser", "Hier ist es trocken", "Näher ans Ufer"],
        Nein::KeinFels => &["Das braucht Fels", "Hier ist nur Wiese", "Näher an die Steine"],
        Nein::ZuWeit => &["Zu weit weg", "So weit läuft keiner"],
        Nein::Voll => &["Hier ist alles besetzt", "Kein Platz mehr an der Werkbank"],
        Nein::Gesperrt => &["Das geht noch nicht", "Dafür ist es zu früh"],
        Nein::Taler => &["Dafür reichen die Taler nicht", "Der Beutel sagt nein", "Zu teuer für uns"],
        Nein::Mauer => &["Nur durchs Tor", "Setz erst ein Tor", "Erst ein Tor!"],
        Nein::Ausverkauft => &["So viel ist nicht auf dem Wagen", "Nicht genug da"],
        Nein::Luecke => &["Da bleibt eine Lücke", "An einer Stelle ging es nicht"],
    };
    fassung(VERSUCH.get(), w)
}
pub fn preisgrund(g: regeln::markt::Preisgrund, n: i32) -> &'static str {
    use regeln::markt::Preisgrund::*;
    match (g, n > 0) {
        (Jahreszeit, true) => "Teurer um diese Jahreszeit",
        (Jahreszeit, false) => "Billiger um diese Jahreszeit",
        (Handel, true) => "Viel ist nicht mehr da",
        (Handel, false) => "Davon liegt schon einiges auf dem Wagen",
        (Satt, _) => "Davon haben die Leute drei Täler weiter noch den Keller voll. Bring mal was anderes",
        (Gesucht, _) => "Das wird dringend gesucht",
        (Weg, true) => "Im Winter ist der Weg teuer",
        (Weg, false) => "Auf fester Straße kommt der Wagen leicht her",
    }
}
/// What a dealer has to say, whether one asks or not.
pub fn haendler(g: regeln::markt::Gast, tag: u32) -> &'static str {
    use regeln::markt::Gast::*;
    let w: [&str; 3] = match g {
        Kraemer => ["Fast neu! Der Vorbesitzer hat kaum gelitten.", "Bei mir kostet alles immer dasselbe. Außer du guckst so.", "Umtausch? Das Wort kenn ich nicht."],
        Salzfuhrmann => ["Salz. Mehr sag ich nicht. Doch: teuer.", "Der Ochse kennt den Weg. Ich lauf nur mit.", "Leck mal dran. Siehst du? Salz."],
        Tuchhaendlerin => [
            "Blau steht dir. Blau steht jedem. Ich hab nur noch Blau.",
            "Das ist Seide. Fast. Von weitem.",
            "Nicht mit den Fingern! Hast du überhaupt Hände gewaschen, dieses Jahr?",
        ],
        Kornhaendler => ["Körner zählen kostet extra.", "Letztes Jahr war das Korn besser. Sag ich jedes Jahr.", "Ich verdien daran nichts. Frag meine drei Häuser."],
    };
    w[(tag / 4) as usize % 3]
}
/// At half past four in the morning nobody has knocked off. They sleep.
pub fn lage_um(l: Lage, stunde: f32) -> &'static str {
    if l == Lage::Feierabend && !(5. ..21.).contains(&stunde) { "Schläft" } else { lage(l) }
}
pub fn lage(l: Lage) -> &'static str {
    match l {
        Lage::Bau => "Im Bau",
        Lage::WartetBau(_) => "Wartet auf Material",
        Lage::Arbeitet => "Arbeitet",
        Lage::Feierabend => "Feierabend",
        Lage::Steht => "Steht still",
        Lage::Leer => "Die Ader ist leer",
        Lage::KeineHand => "Niemand arbeitet hier",
        Lage::Fehlt(_) => "Wartet auf Ware",
        Lage::Voll => "Alles voll",
        Lage::Genug => "Genug davon da",
        Lage::KeinBaum => "Kein Baum mehr in der Nähe",
        Lage::Roden => "Erst roden, dann bauen",
        Lage::Waechst => "Wächst von allein",
        Lage::Winterruhe => "Wartet auf die Saatzeit",
        Lage::Kaputt => "Angekokelt",
        Lage::Ruht | Lage::Bewohnt => "",
    }
}
/// A house in flames, a hole in the roof, or four walls and a chimney: the sign beside it, and what is to be done.
pub fn brandlage(b: &regeln::bauen::Bau) -> Option<(&'static str, &'static str)> {
    if b.brand > 0. {
        Some(("Brennt!", "Es brennt! Wer Hände frei hat, holt Wasser."))
    } else if b.schaden >= 0.75 {
        Some(("Ausgebrannt", "Ausgebrannt. Die Mauern stehen noch. Erst viele Bretter, dann Arbeit."))
    } else if b.schaden > 0. {
        Some(("Angekokelt", "Angekokelt. Erst Bretter, dann Arbeit."))
    } else {
        None
    }
}
/// The same, and what one can do about it.
pub fn lage_warum(l: Lage) -> &'static str {
    match l {
        Lage::KeineHand => "Niemand arbeitet hier. Klick auf einen leeren Platz holt jemanden.",
        Lage::Voll => "Das Regal ist voll. Es muss erst jemand etwas wegtragen.",
        Lage::Genug => "Es ist genug davon da. Weiter geht es, wenn etwas fehlt.",
        Lage::KeinBaum => "Kein Baum mehr in der Nähe. Such eine andere Stelle im Wald.",
        Lage::Steht => "Steht still, weil du es so wolltest",
        Lage::Leer => "Hier ist alles heraus. Abreißen gibt das Holz zurück, die nächste Ader zeigt die Bodenschau.",
        Lage::Kaputt => "Angekokelt. Erst Bretter, dann Arbeit.",
        Lage::Winterruhe => "Saat bis Frühsommer und im Herbst",
        l => lage(l),
    }
}
/// What the place has become.
pub fn rangwort(r: regeln::wunsch::Rang) -> &'static str {
    use regeln::wunsch::Rang::*;
    match r {
        Reichsstadt => "eine Reichsstadt",
        Stadt => "eine Stadt",
        Marktflecken => "ein Marktflecken",
        Dorf => "ein Dorf",
        Hofdorf => "ein Hofdorf",
        Weiler => "ein Weiler",
    }
}
/// Names for whoever cannot decide.
pub const ORTE: [&str; 24] = [
    "Hinterpfütz",
    "Oberlurch",
    "Klein Matsch",
    "Bad Gurgel",
    "Rübenau",
    "Krähwinkel",
    "Dreckenfurt",
    "Unterholz",
    "Schnarchbach",
    "Hühnerwalde",
    "Moosbüttel",
    "Kaltfuß",
    "Bröseln am Bach",
    "Zankhausen",
    "Ochsenrülps",
    "Groß Schweigen",
    "Pfannenstiel",
    "Wackelstein",
    "Ziegenruh",
    "Humpeln",
    "Suppengrün",
    "Birkenknie",
    "Nasenbach",
    "Letztes Bier",
];
pub fn grund(g: Grund) -> &'static str {
    match g {
        Grund::Satt => "Satt",
        Grund::Hunger => "Hunger",
        Grund::Warm => "Warme Stube",
        Grund::Kalt => "Friert",
        Grund::Dach => "Eigenes Dach",
        Grund::KeinDach => "Schläft in der Halle",
        Grund::Abwechslung => "Immer etwas anderes im Topf",
        Grund::Eintoenig => "Schon wieder dasselbe",
        Grund::Bier => "Bier",
        Grund::KeinBier => "Kein Bier",
        Grund::KeinSold => "Wartet auf den Sold",
        Grund::Tuch => "Neues Gewand",
        Grund::KeinTuch => "Löcher im Rock",
        Grund::Wort => "Du hast Wort gehalten",
        Grund::Wortbruch => "Du hast dein Wort gebrochen",
        Grund::Abgewiesen => "Am Burgtor weggeschickt",
        Grund::Fest => "Es wurde gefeiert",
        Grund::Trauer => "Trauert",
        Grund::Angst => "Angst vor Räubern",
        Grund::Stolz => "Die Räuber gingen leer aus",
        Grund::Sicher => "Kein Dieb kommt durch",
        Grund::Zank => "Streit mit den Nachbarn",
        Grund::Dank => "Du hast geholfen",
        Grund::Groll => "Nimmt dir etwas übel",
        Grund::Matsch => "Matsch vor der Tür",
        Grund::Strasse => "Trockene Füße",
        Grund::Schoen => "Unser Dorf kann sich sehen lassen",
        Grund::Allein => "Vom Herrn hört man nichts",
    }
}
pub const KIES: &str = "Trockene Schuhe für wenig Stein. Knirscht, wenn der Dieb kommt.";
pub const PFLASTER: &str = "Hier rollt der Karren von allein. Fast. Der Regen läuft ab und der Vogt rutscht aus.";
pub const HAUPTSTRASSE: &str = "Die Hauptstraße: vom Burgtor über den Markt zu Lager und Hafen. Händler verlangen dann weniger.";
/// Why just this shelf was robbed, and what helps against it.
pub const VOLL: &str = "Das Regal platzt, das spricht sich herum. Ein zweites Lager verteilt die Versuchung.";
pub const DUNKEL: &str = "Hier ist es nachts stockfinster. Ein Wachturm oder ein bewohntes Haus macht Licht.";
pub const UNBEWACHT: &str = "Keine Wache weit und breit. Nur ein Igel, und der hat geschlafen.";
pub fn bitte(a: Anliegen) -> &'static str {
    match a {
        Anliegen::Dach => "Will ein Haus",
        Anliegen::Holz => "Braucht Brennholz",
        Anliegen::Essen => "Hat Hunger",
        Anliegen::Speise(_) => "Will etwas anderes essen",
        Anliegen::Bier => "Will Bier",
        Anliegen::Tuch => "Will Tuch",
        Anliegen::Werkzeug => "Braucht Werkzeug",
        Anliegen::Wache => "Will eine Wache",
        Anliegen::Weg => "Will einen Weg vor der Tür",
        Anliegen::Fest => "Will ein Fest",
    }
}
/// What they say at the gate. Whoever comes with the same thing again knows it.
pub fn bittet(welt: &Welt, b: &regeln::wunsch::Bitte) -> String {
    let satz = bittet_um(welt, b.was, b.id, b.mensch);
    match b.mal {
        0 => satz.into(),
        _ => format!(
            "{} {satz}",
            ["Ich schon wieder.", "Man kennt mich ja.", "Nicht erschrecken, wieder ich.", "Wie letztes Mal, nur dringender."][b.id as usize % if b.mal > 1 { 3 } else { 4 }]
        ),
    }
}
fn bittet_um(welt: &Welt, a: Anliegen, nr: u32, wer: u32) -> &'static str {
    let w = |x: &[&'static str]| x[nr as usize % x.len()];
    // Whoever makes the thing asks for it in another way.
    let kann = welt.wer(wer).and_then(|m| m.arbeit).and_then(|b| welt.bau(b)).map(|b| b.art);
    match (a, kann) {
        (Anliegen::Speise(Ware::Fisch | Ware::Salzfisch), Some(Art::Fischer | Art::Salzerei)) => {
            return "Den ganzen Tag hab ich Fisch in der Hand. Abends ist Kohl auf dem Teller. Erklär mir das.";
        }
        (Anliegen::Speise(Ware::Brot), Some(Art::Backstube | Art::Muehle)) => return "Ich mach Brot für alle. Bei uns daheim gibt es die Krümel.",
        (Anliegen::Bier, Some(Art::Taverne | Art::Braukeller)) => return "Unten gluckert es, und oben sitz ich trocken. Das ist doch kein Beruf.",
        (Anliegen::Holz, Some(Art::Holzfaeller | Art::Saege | Art::Foerster)) => return "Herrschaft, darf ich heut ein Scheit mit heimnehmen? Wir frieren.",
        (Anliegen::Werkzeug, Some(Art::Schmiede)) => return "Ich steh in der Schmiede und hau mit einem Stein. Sag es keinem.",
        (Anliegen::Tuch, Some(Art::Weide)) => return "Darf ich beim nächsten Schaf die Ärmel dranlassen?",
        (Anliegen::Wache, Some(Art::Wachturm)) => return "Allein bewachen ist schwer. Hinten bin ich blind.",
        _ => {}
    }
    match a {
        Anliegen::Dach => w(&[
            "In der Halle schnarcht einer wie ein Ochse. Ein Haus, bitte.",
            "Ein Haus, oder wir ziehen zu meiner Schwiegermutter. Das wollen wir alle nicht.",
            "Vier in einem Bett. Und zwei davon treten.",
        ]),
        Anliegen::Holz => w(&["Unser Ofen ist aus. Holz, bitte!", "Gestern haben wir den Schemel verheizt. Er war noch gut."]),
        Anliegen::Essen => w(&["Der Hund guckt mich schon so an.", "Wir hatten heute Wasser. Mit nichts.", "Mein Magen redet lauter als meine Schwiegermutter."]),
        Anliegen::Speise(Ware::Brot) => w(&["Kohl. Kohl. Kohl. Einmal Brot, bitte!", "Herrschaft, Brot! Die Kruste tät’s schon."]),
        Anliegen::Speise(Ware::Fisch) => w(&["Fisch wär schön. Der Kohl spricht nachts mit mir.", "Der Fischer lässt mich am Korb riechen. Ich möcht mal reinbeißen."]),
        Anliegen::Speise(_) => w(&["Immer dasselbe. Sogar die Schweine haben sich beschwert.", "Was die anderen da kochen, riecht bis zu uns. Das ist Folter."]),
        Anliegen::Bier => w(&["Nüchtern sieht das Dorf ganz anders aus.", "Ich singe auch nicht. Versprochen. Nur ein Bier!"]),
        Anliegen::Tuch => w(&["Mein Rock besteht aus Löchern mit etwas Rand.", "Der Pfarrer schaut weg, wenn ich komme. Es liegt am Rock."]),
        Anliegen::Werkzeug => w(&["Mein Hammer ist jetzt ein Stiel.", "Die Säge hat noch einen Zahn. Ich nenne ihn Otto."]),
        Anliegen::Wache => w(&["Die Räuber wissen jetzt, wo mein Bett steht.", "Ein Turm mit jemandem drauf. Und bitte einem, der wach ist."]),
        Anliegen::Weg => w(&[
            "Schau dir meine Schuhe an. Das Braune ist kein Leder.",
            "Vor unserer Tür steckt seit gestern ein Schuh. Und der gehört mir.",
            "Herrschaft, seit zwei Tagen geh ich barfuß zum Weg. Legt uns Kies vor die Tür. Ich hätt die Schuhe gern wieder.",
        ]),
        Anliegen::Fest => w(&["Wann haben wir zuletzt getanzt? Mein Knie weiß es nicht mehr.", "Ein Fass Wein und eine Fiedel. Mehr verlange ich nicht. Gut, zwei Fass."]),
    }
}
/// What a guest whispers over the mug.
pub fn klatsch(welt: &Welt, k: &Klatsch) -> String {
    let familie = |id: u32| welt.haushalt(id).map_or("Irgendwer".to_string(), |h| h.name.clone());
    let nr = welt.tag() as usize;
    match k {
        Klatsch::Ader(i) => {
            let a = &welt.adern[*i as usize];
            let ort = welt.gebiet_name(a.ort);
            let was = a.was.name();
            [
                format!("Mein Schwager ist bei {ort} in ein Loch gefallen. Unten lag {was}. Er liegt auch noch da. Nein, Spaß."),
                format!("Die Ziege vom Müller leckt bei {ort} am Fels. Ziegen lecken nur an {was}. Weiß jeder."),
            ][nr % 2]
                .clone()
        }
        Klatsch::Markt(g, w, tag) => {
            let wann = match tag.saturating_sub(welt.tag()) {
                0 => "heute".to_string(),
                1 => "morgen".to_string(),
                n => format!("in {n} Tagen"),
            };
            let w = w.name();
            [
                format!("{} kommt {wann} und sucht {w}. Deswegen sind schon Tränen geflossen.", g.name()),
                format!("{w}! {} träumt davon, sagt der Ochse. Beide kommen {wann}.", g.name()),
            ][nr % 2]
                .clone()
        }
        Klatsch::Raeuber(..) => {
            ["Im Wald brennt Licht. Und es riecht nach Füßen. Nach vielen Füßen.", "Einer fragte nach dem Weg zum Lager. Den Sack hielt er schon auf."][nr % 2].into()
        }
        Klatsch::Dieb => {
            ["Einer hat heut zwei Stunden unser Lager angeschaut. So schön ist es nicht.", "Heute Nacht schleicht wer. Wer ihn sieht, schreit. Ich nicht, ich bin heiser."][nr % 2]
                .into()
        }
        Klatsch::Zank(a, b, was) => {
            let (a, b) = (familie(*a), familie(*b));
            let (as_, bs) = (geschichten::wessen(&a), geschichten::wessen(&b));
            match was {
                0 => format!("{as_} Ziege hat {bs} Hose gefressen. Es steckte noch einer drin."),
                1 => format!("{b} hat {as_} Kelle geliehen. Zu Ostern. Vor drei Jahren."),
                2 => format!("{a} sagt, {bs} Gockel kräht mit Absicht."),
                3 => format!("{b} hat gesagt, {as_} Suppe wäre ein gutes Dichtmittel."),
                4 => format!("{a} und {b} streiten um einen Zaun. Er steht auf keinem der beiden Grundstücke."),
                _ => format!("{as_} Kind hat {bs} Hund blau angemalt. Dem Hund gefällt es."),
            }
        }
    }
}
pub fn ware(w: Ware) -> String {
    format!("{}\n{}", w.name(), woher(w))
}
/// Where a good comes from and what it is good for.
pub fn woher(w: Ware) -> &'static str {
    match w {
        Ware::Stamm => "Vom Holzfäller. Für Häuser und die Säge.",
        Ware::Brennholz => "Vom Holzfäller. Jeder Ofen will es.",
        Ware::Bretter => "Aus der Säge. Ohne Bretter ist ein Haus nur ein Platz mit Pfosten.",
        Ware::Stein => "Aus dem Steinbruch. Für alles, was der Wolf nicht umpusten soll.",
        Ware::Korn => "Vom Acker. Wird Mehl oder Bier. Meistens gewinnt das Bier.",
        Ware::Mehl => "Aus der Mühle. Der Bäcker macht Brot daraus und eine weiße Nase.",
        Ware::Brot => "Aus der Backstube. Macht satt.",
        Ware::Kohl => "Aus den Gärten. Macht satt und einsam.",
        Ware::Fisch => "Vom Fischer. Macht satt, hält aber nicht lange.",
        Ware::Salzfisch => "Hält den ganzen Winter. Der Geschmack auch.",
        Ware::Bier => "Aus dem Braukeller. Für die Laune in der Taverne.",
        Ware::Wolle => "Von der Weide. Die Tuchhändlerin zahlt gut dafür. Das Schaf bekommt nichts.",
        Ware::Eisen => "Aus dem Stollen oder vom Händler. Der Schmied macht Werkzeug oder Spieße daraus. Und Lärm.",
        Ware::Werkzeug => "Aus der Schmiede. Ohne Werkzeug dauert die Arbeit länger.",
        Ware::Waffen => "Aus der Schmiede. Ohne Spieß kämpft die Wache mit bloßen Händen.",
        Ware::Salz => "Vom Salzfuhrmann. Drei Fische und eine Prise, und der Winter kann kommen.",
        Ware::Tuch => "Von der Tuchhändlerin. Warme Kleider heben die Laune. Neue erst recht.",
        Ware::Wein => "Vom Markt. Ein Fass, ein Fest.",
        Ware::Kohle => "Aus dem Stollen. Brennt heiß. Der Salzfuhrmann nimmt sie gern.",
        Ware::Glas => "Vom Händler, in viel Stroh. Für die Kirchenfenster. Bitte nicht mit dem Ellbogen darauf zeigen.",
    }
}
/// When in the year it comes in, for what does not come all year round.
pub fn erntezeit(w: Ware) -> &'static [(usize, &'static str)] {
    match w {
        Ware::Korn => &[(2, "Ernte einmal im Jahr. Das muss reichen.")],
        Ware::Kohl => &[(2, "dann aber überall")],
        Ware::Wolle => &[(0, "Schur im Mai. Die Schafe sind dagegen.")],
        _ => &[],
    }
}
/// What Wendelin says about a year as a whole: the most important first.
pub fn jahresspruch(j: &regeln::jahr::Seite) -> (&'static str, &'static str) {
    let (tot, neu, rest) = (j.gestorben.len(), j.geboren.len(), j.ein - j.aus);
    let aus = |miene, x: &[&'static str]| (miene, x[j.jahr as usize % x.len()]);
    match () {
        _ if tot >= 5 => aus("still", &["Ein schweres Jahr. Ich lese die Namen nicht vor, ich kenne sie auswendig.", "Dieses Jahr lese ich leise."]),
        _ if j.fehde.is_some_and(|f| f.1) => aus("froh", &["Wir haben eine Fehde gewonnen. Der Hof war noch nie so sauber.", "Gewonnen! Ich habe vorn gestanden. Vorn im Keller."]),
        _ if j.fehde.is_some() => aus("ernst", &["Die Fehde lassen wir weg. Ich habe die Seite zugeklebt.", "Verloren haben wir auch. Aber mit Haltung. Ich hatte Rücken."]),
        _ if j.streng => aus(
            "besorgt",
            &["Der Winter war so kalt, dass meine Witze liegen geblieben sind. Hier sind sie.", "Ein harter Winter. Mein Knie hatte recht und ist jetzt unausstehlich."],
        ),
        _ if rest < -80 => aus("besorgt", &["Der Beutel ist leichter. Das ist gut für den Rücken.", "Wir haben mehr ausgegeben als gehabt. Das muss man erst einmal können."]),
        _ if neu >= 4 => aus("froh", &["So viele Kinder! Ich habe beim Zählen Lärm für zwei gerechnet.", "Es gibt mehr Wiegen als Hocker. Ich stehe jetzt."]),
        _ if j.gebaut.len() >= 12 => {
            aus("froh", &["Gebaut haben wir. Ich habe zweimal nicht heimgefunden.", "Überall Häuser. Wo früher meine Bank stand, wohnt jetzt ein Müller."])
        }
        _ => aus(
            "vogt",
            &[
                "Ein ruhiges Jahr. Ich habe es trotzdem aufgeschrieben, die Tinte war offen.",
                "Nichts ist umgefallen. Ich auch nicht. Ein gutes Jahr.",
                "Alle sind satt, keiner brennt. So darf es weitergehen.",
            ],
        ),
    }
}
/// The one thing everybody still talks about.
pub fn komisch(k: &regeln::jahr::Komisch) -> Option<String> {
    meldung(&regeln::welt::Meldung { zeit: 0., was: k.was.clone(), ort: [0.; 2], nr: k.nr }, "").map(|m| if m.2.ends_with(['.', '!', '?']) { m.2 } else { m.2 + "." })
}
pub fn aufzaehlung(n: &[String]) -> String {
    match n {
        [] => String::new(),
        [a] => a.clone(),
        [v @ .., l] => format!("{} und {l}", v.join(", ")),
    }
}
/// What hangs before the castle, in his own words. Spelling mistakes have been put right.
pub fn fehdebrief(f: &regeln::fehde::Fehde) -> &'static str {
    match (f.herr as u8, f.neid) {
        (0, false) => "„Ihr habt mich dreimal nicht gegrüßt. Ich habe mitgezählt. Zahlt, oder ich komme!“",
        (0, true) => "„Eure Straße ist gerader als meine. Das ist Absicht. Zahlt, oder ich komme!“",
        (1, false) => "„So redet man nicht mit mir. Auch nicht, wenn ich nicht da bin. Zahlt, oder ich schicke Hilde.“",
        (1, true) => "„Meine Gäste reden nur noch von eurem Markt. Bei meinem Kuchen! Zahlt, oder ich schicke Hilde.“",
        (_, false) => "„Wir vergeben euch. Das kostet aber. Sonst kommen wir und vergeben euch persönlich.“",
        (_, true) => "„Neid ist eine Sünde, und ihr seid schuld daran. Zahlt, oder wir kommen beten. Laut.“",
    }
}
/// How it went, and what is not in our store: only with nothing at their fire is nothing missing.
fn raubbilanz(tot: u16, fort: u16, am_tag: bool, (stueck, taler): (u16, i32)) -> String {
    let was = if am_tag { "Überfall überstanden" } else { "Nacht überstanden" };
    let teile: Vec<String> = [(stueck as i32, "Stück"), (taler, "Taler")].into_iter().filter(|x| x.0 > 0).map(|(n, w)| format!("{n} {w}")).collect();
    if !teile.is_empty() {
        return format!("{was}. {} {} noch im Wald", teile.join(" und "), if stueck as i32 + taler == 1 { "liegt" } else { "liegen" });
    }
    match (tot, fort) {
        (0, 1) => format!("{was}: einer umgekehrt, nichts fehlt"),
        (0, f) => format!("{was}: {f} umgekehrt, nichts fehlt"),
        (1, 0) => format!("{was}: einer erschlagen, nichts fehlt"),
        (n, 0) => format!("{was}: alle {n} erschlagen, nichts fehlt"),
        (n, f) => format!("{was}: {n} erschlagen, {f} gerannt, nichts fehlt"),
    }
}
/// Picture, words, and whether it is bad news.
pub fn meldung(m: &regeln::welt::Meldung, ort: &str) -> Option<(&'static str, String, String, bool)> {
    let s = crate::tafel::schluessel;
    // All parts of the castle share one picture.
    let hausbild = |a: Art| if a.burgteil() { "burg".to_string() } else { s(a.name()) };
    let gut = |o, b: &str, t: String| Some((o, b.to_string(), t, false));
    let schlecht = |o, b: &str, t: String| Some((o, b.to_string(), t, true));
    match &m.was {
        Was::Fertig(a) => gut("bau", &hausbild(*a), format!("{} fertig", a.name())),
        Was::Zuzug(n, k) => gut("grund", "dach", format!("Familie {n} zieht ein ({k})")),
        Was::Umzug(n) => gut("grund", "dach", format!("{n}: raus aus der Halle")),
        Was::Wegzug(n) => schlecht("grund", "koffer", format!("Familie {n} ist fort")),
        Was::Koffer(n) => schlecht("grund", "koffer", format!("Familie {n} packt")),
        Was::Krank(n) => schlecht("grund", "krank", format!("{n} ist krank")),
        Was::Tot(n, Tod::Alter) => gut("grund", "trauer", format!("{n} ist im Schlaf gestorben. Ein langes Leben")),
        Was::Wiege(n) => gut("grund", "wiege", format!("Bei {n} wird eine Wiege gebaut")),
        Was::Geboren(k, n) => gut("grund", "wiege", format!("{k} ist da! Familie {n} schläft vorerst nicht")),
        Was::Laeuft(k) => gut("grund", "wiege", format!("{k} läuft. Drei Schritte, dann der Boden")),
        Was::Erwachsen(n, 0) => gut("knopf", "leute", format!("{n} ist jetzt groß und hilft ab heute mit")),
        Was::Erwachsen(n, k) => gut("knopf", "leute", format!("{n} und {k} mehr sind jetzt groß und helfen ab heute mit")),
        Was::Gaense => schlecht("grund", "eiszapfen", "Die Gänse ziehen früh. Und die Zwiebeln haben sieben Häute".into()),
        Was::Woelfe => schlecht("grund", "eiszapfen", "Heute Nacht hat der Wald geheult. Die Spuren gehen einmal ums Haus".into()),
        Was::Muede(n) => gut("grund", "trauer", format!("{n} ist alt und müde und geht noch einmal durchs Dorf")),
        Was::Tot(n, t) => schlecht(
            "grund",
            "trauer",
            format!(
                "{n} ist {}",
                match t {
                    Tod::Hunger => "verhungert",
                    Tod::Kaelte => "erfroren",
                    Tod::Kampf => "gefallen",
                    Tod::Alter => "gestorben",
                }
            ),
        ),
        Was::Mangel(Ware::Brennholz, n) => {
            schlecht("grund", "eiszapfen", if *n == 1 { "In einem Haus ist der Ofen aus".into() } else { format!("In {n} Häusern ist der Ofen aus") })
        }
        Was::Mangel(_, n) => schlecht("grund", "hunger", if *n == 1 { "In einem Haus blieb der Topf leer".into() } else { format!("In {n} Häusern blieb der Topf leer") }),
        Was::Bleibt(n) => gut("grund", "dach", format!("Familie {n} packt wieder aus")),
        Was::Brueder => gut("grund", "trauer", "Zwei Brüder vom Kloster helfen beim Begraben".into()),
        Was::Muhme(n, 1) => gut("knopf", "leute", format!("{n} kommt das Kind holen")),
        Was::Muhme(n, k) => gut("knopf", "leute", format!("{n} kommt die {k} Kinder holen")),
        Was::Bitte(n) => gut("knopf", "wunsch", format!("{n} hat {}eine Bitte", if m.nr > 0 { "wieder " } else { "" })),
        Was::Gehalten(n) => gut("grund", "wort", format!("Wort gehalten! {n} dankt dir")),
        Was::Gebrochen(n) => schlecht("grund", "wortbruch", format!("{n} ist enttäuscht")),
        Was::Rang(r) => gut("rang", &s(r.name()), format!("{ort} ist jetzt {}!", rangwort(*r))),
        Was::Haendler(n) => gut("knopf", "markt", format!("{n} kommt")),
        Was::HaendlerWeg(_) => None,
        Was::Lohn(n, t) => gut("ware", "taler", format!("{n} hält Wort und Beutel auf: +{t}")),
        Was::Verkauf(x, n, t) => gut("ware", &s(x.name()), format!("−{n}  +{t} Taler")),
        Was::Ernte(x, n) => gut("ware", &s(x.name()), format!("{n} {} reif", x.name())),
        Was::Raeuber(n) => schlecht("knopf", "wache", if *n == 1 { "Ein Räuber!".into() } else { format!("{n} Räuber!") }),
        Was::Leiter(n) => schlecht("knopf", "wache", format!("{n} davon mit einer Leiter!")),
        Was::Ueberstanden(n, fort) => gut("knopf", "wache", raubbilanz(*n, *fort, false, (0, 0))),
        Was::Bilanz { tot, fort, am_tag, im_wald } => Some(("knopf", "wache".into(), raubbilanz(*tot, *fort, *am_tag, *im_wald), *im_wald != (0, 0))),
        Was::Schleicher => schlecht("knopf", "dieb", "Der Hund knurrt. Da schleicht einer!".into()),
        Was::Diebstahl(x, n) => schlecht("ware", &s(x.name()), format!("{n} gestohlen")),
        Was::Erwischt(n, t) => gut("knopf", "dieb", format!("{n} am Kragen! +{t} Taler")),
        Was::Entwischt(n) => gut("knopf", "dieb", format!("{n} rennt mit leeren Händen")),
        // He reads it himself.
        Was::Jahr(_) => return None,
        Was::Fehde(h, k) => {
            use regeln::fehde::Kunde as K;
            let wappen = crate::tafel::WAPPEN[*h as usize];
            let haupt = regeln::fehde::HAUPTLEUTE[*h as usize];
            match k {
                K::Brief => schlecht("grund", wappen, format!("{} schreibt uns. Der Brief kommt mit Pfahl", h.name())),
                K::Helfer => gut("grund", wappen, format!("{} schickt fünf Leute. Sie fragen nach dem Essen", h.name())),
                K::Hungrig => schlecht("grund", "hunger", format!("Die Leute von {} haben nichts zu essen. Sie schauen schon das Schwein an", h.name())),
                K::Lager(n) => schlecht("grund", wappen, format!("{haupt} lagert mit {n} Leuten vor dem Tor")),
                K::Sturm => schlecht("grund", wappen, format!("{haupt} ruft: Drauf! Und bleibt sitzen")),
                K::Sieg => gut("grund", wappen, format!("Gewonnen! {haupt} hat sich ergeben. Dem Ersten, der kam")),
                K::Besiegt => schlecht("grund", wappen, format!("Verloren. {haupt} stellt sein Banner vor unsere Burg")),
                K::Loesegeld(n) => gut("ware", "taler", format!("{n} Taler für {haupt}. Gefegt hat er umsonst")),
                K::Suehne(n) => gut("ware", "taler", format!("{n} Taler gehen hinaus. Die Truhe wollen wir zurück")),
                K::Friede => gut("knopf", "fest", format!("Friede mit {}! Heute Abend wird angestoßen", h.name())),
            }
        }
        Was::Sieg(_) => gut("knopf", "wache", "Die Räuber sind weg".into()),
        Was::Verwundet(n) => schlecht("grund", "krank", format!("{n} {} heim", if n.contains(" und ") { "hinken" } else { "hinkt" })),
        Was::Truhe(n) => schlecht("ware", "taler", format!("An der Truhe! −{n} Taler")),
        Was::Geraubt(n, t) => schlecht("knopf", "dieb", format!("Rauch im Wald: da liegen {} von uns", beute(*n, *t))),
        Was::Abgeblasen => schlecht("knopf", "dieb", "Die Verfolger sind umgekehrt. Der Rauch steht noch im Wald".into()),
        Was::Zurueck(n, t) => gut("bau", "lager", format!("Wieder unser: {}", beute(*n, *t))),
        Was::Verloren(n, t) => schlecht("knopf", "dieb", format!("Über alle Berge: {}", beute(*n, *t))),
        Was::Brand(a) => schlecht("bau", &s(a.name()), format!("{} brennt!", a.name())),
        Was::Heil(a) => gut("bau", &s(a.name()), format!("{} wieder heil", a.name())),
        Was::Beute(n) => gut("ware", "taler", format!("Im Gras gefunden: +{n} Taler")),
        Was::Feuerschein(n) => schlecht("knopf", "klatsch", format!("{n} hat im Wald Feuer gesehen")),
        Was::Abschied(namen) => {
            let alle = match &namen[..] {
                [a] => a.clone(),
                [v @ .., z] => format!("{} und {z}", v.join(", ")),
                [] => String::new(),
            };
            schlecht("grund", "trauer", format!("Am Grab: {alle}. Heute Nacht für uns gefallen"))
        }
        Was::Hehlerware(n) => gut("bau", "lager", format!("Im Räubernest liegt, was uns fehlte: {n} {}", if *n == 1 { "Last" } else { "Lasten" })),
        Was::Meister(i, was) => {
            let n = regeln::meister::MEISTER[*i as usize % 3].0;
            let kopf = meisterbild(*i);
            match was {
                0 => gut("gesicht", &kopf, format!("{n} ist da und weiß alles besser")),
                1 => gut("gesicht", &kopf, format!("{n}: {}", schmuckname(*i))),
                2 => gut("gesicht", &kopf, format!("{n} zieht weiter")),
                _ => schlecht("gesicht", &kopf, format!("Kein Lohn. {n} geht, das Dach bleibt kahl")),
            }
        }
        Was::Vieh(n, 4) => {
            gut("gesicht", "kalb", format!("{} verkauft. +{} Taler", if *n == 1 { "Ein Kalb".into() } else { format!("{n} Kälber") }, *n as i32 * regeln::bulle::KALB))
        }
        Was::Vieh(i, was) => {
            let n = regeln::bulle::NAMEN[*i as usize % regeln::bulle::NAMEN.len()];
            match was {
                0 => gut("gesicht", "bulle", format!("{n} ist da. Das Gras gehört jetzt ihm")),
                1 => schlecht("gesicht", "bulle", format!("{n} geht spazieren")),
                2 => gut("gesicht", "bulle", format!("{n} ist wieder da. Er bereut nichts")),
                _ => gut("gesicht", "kalb", format!("Ein Kalb! Ganz der Vater, sagt {n}")),
            }
        }
        Was::Standgeld(t) => gut("knopf", "markt", format!("Standgeld für den Platz am Markt: +{t} Taler")),
        Was::Zeche(n, t) => gut("bau", "gaestehaus", format!("{n} hat gut geschlafen. +{t} Taler")),
        Was::Vorhaben(a) => gut("bau", &s(a.name()), haus(&format!("{{Der}} kostet {} Taler. Die Hälfte wäre da", a.taler()), *a)),
        Was::Bezahlbar(a) => gut("bau", &s(a.name()), haus("Für {den} reichen die Taler", *a)),
        Was::Soldbeginn(n) => gut(
            "ware",
            "taler",
            if *n < regeln::kasse::SOLD {
                format!("Die Wache will Sold: {n} je Kopf, alle vier Tage")
            } else {
                format!("Das erste Jahr war Freundschaftspreis. Bald will die Wache {n} je Kopf")
            },
        ),
        Was::Soldlos(n, 0..2) => schlecht("grund", "keinsold", format!("Der Beutel ist leer. {n} hat dreimal nachgesehen")),
        Was::Soldlos(n, _) => schlecht("grund", "keinsold", format!("{n} geht morgen, wenn kein Sold kommt")),
        Was::Abgedankt(n) => schlecht("knopf", "wache", format!("{n} hat den Spieß vors Tor gelegt")),
        Was::Broeckelt(0..2) => schlecht("bau", "burg", "Von der Burg fällt was ab. Der Maurer kam nicht, das Geld auch nicht".into()),
        Was::Broeckelt(_) => schlecht("bau", "burg", "Die Burg bröckelt weiter. Die Nachbarn gucken schon".into()),
        Was::Auszug(n) => gut("knopf", "karte", format!("Drei mit Fähnlein ziehen los und stecken {n} ab")),
        Was::Gebiet(n) => gut("knopf", "karte", format!("{n} gehört dir")),
        Was::Aufgenommen(f, k) => gut("knopf", "leute", format!("{k} wohnt jetzt bei {f}")),
        Was::Schuerfer(n, true) => gut("knopf", "schuerfer", format!("{n} gefunden")),
        Was::Versiegt(w) => schlecht("ware", &s(w.name()), format!("Die Ader ist leer: {}", w.name())),
        Was::Schuerfer(n, _) => gut("knopf", "schuerfer", format!("Überraschung: {n}")),
        Was::Fest => {
            let text = match festzeit((m.zeit / regeln::TAG as f64) as u32) {
                Festzeit::Schlicht => "Heute wird am Feuer gefeiert".into(),
                z => format!("Heute ist {}", z.name()),
            };
            gut("knopf", "fest", text)
        }
        Was::Neu(a) => gut("bau", &hausbild(*a), format!("Neu: {}", a.name())),
        Was::Vorfall(s, n) => gut("knopf", crate::tafel::antwort::blase(*s), anlass(*s, m.nr, n)),
        Was::Ausgang(s, n, k) => ausgang(*s, m.nr, n, *k),
        Was::Szene(nr, n) => gut("knopf", "plausch", geschichten::szene(*nr, m.nr, n)),
        Was::Geschafft(s, n) => match s {
            Schwung::Holz => gut("ware", "stamm", format!("Vor dem Mittag schon {}", stueck(*n as u32, Ware::Stamm))),
            Schwung::Essen => gut("ware", "fisch", format!("Vor dem Mittag schon {n} Essen")),
            Schwung::Bauen => gut("ware", "bretter", if *n == 1 { "Einer hat bis Mittag gebaut".into() } else { format!("{n} haben bis Mittag gebaut") }),
        },
        Was::Gegengabe(t) => gut("ware", "taler", format!("Der Nachbar dankt. +{t} Taler")),
        Was::Gesund(n) => gut("grund", "wort", format!("{n} ist wieder gesund")),
        Was::Auftrag(h, 1) => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("{} ist zufrieden", h.name())),
        Was::Auftrag(h, _) => schlecht("grund", "wortbruch", format!("{} ist beleidigt", h.name())),
        Was::Frei => gut("rang", &s(regeln::wunsch::Rang::Stadt.name()), format!("{ort} ist freie Stadt!")),
        Was::Verdorben(x, n) => schlecht("ware", &s(x.name()), format!("{n} verdorben")),
        Was::Ring(0) => gut("bau", "mauer", "Der Ring ist zu!".into()),
        Was::Ring(1) => gut("bau", "mauer", "Ringsum Stein!".into()),
        Was::Ring(_) => gut("bau", "mauer", "Ein Dach für die Wache!".into()),
        Was::Bruch(Art::Tor) => schlecht("bau", "tor", "Das Tor ist hin!".into()),
        Was::Bruch(_) => schlecht("bau", "mauer", "Ein Loch in der Mauer!".into()),
        Was::Umgekehrt(n, warum, wer) => gut("knopf", "wache", umgekehrt(*n, *warum, wer, m.zeit)),
        Was::Abgezogen(n) => gut("knopf", "wache", if *n == 1 { "Ein Räuber gibt auf".into() } else { format!("{n} Räuber geben auf") }),
        Was::Kirche(a) => gut("bau", "stadtkirche", kirchenteil(*a).1.into()),
        Was::Pilger(t) => gut("bau", "stadtkirche", format!("Pilger waren da. +{t} Taler im Kasten")),
        Was::Reichstag => gut("rang", "reichsstadt", "Reichstag! Erst wird geredet, dann gefeiert. Ich komm zu dann.".into()),
        Was::Fuhre(x, n, false) => gut("knopf", "karre", format!("Der Wagen vom Nachbarn ist im Tal: {n} {}", x.name())),
        Was::Fuhre(x, n, true) => gut("ware", &s(x.name()), format!("{n} {} abgeladen. Der Fuhrmann hat gezählt, ich hab genickt.", x.name())),
        Was::Geliefert(x, n, t) => gut("ware", &s(x.name()), format!("+{n}  −{t} Taler")),
    }
}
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
/// The same from several houses stands on one slip.
pub fn meldung_viele(was: &[&Was]) -> Option<String> {
    // A market morning is one line, not one for every board that changed hands.
    let taler: Vec<i32> = was.iter().filter_map(|w| if let Was::Verkauf(_, _, t) = w { Some(*t) } else { None }).collect();
    if taler.len() >= 2 && taler.len() == was.len() {
        return Some(format!("{MARKT}{} Taler", taler.iter().sum::<i32>()));
    }
    let mut namen: Vec<&str> = vec![];
    for w in was {
        if let Was::Krank(n) | Was::Gesund(n) | Was::Koffer(n) | Was::Bleibt(n) | Was::Wegzug(n) | Was::Zuzug(n, _) | Was::Tot(n, _) = w
            && !namen.contains(&n.as_str())
        {
            namen.push(n);
        }
    }
    let n = namen.len();
    if n < 2 {
        return None;
    }
    let viele = n > 3;
    let wer = |leute: &str| if viele { format!("{n} {leute}") } else { und(&namen) };
    let gleich = was.iter().all(|w| matches!((w, was[0]), (Was::Tot(_, a), Was::Tot(_, b)) if a == b));
    Some(match was[0] {
        Was::Krank(_) => format!("{} sind krank", wer("Leute")),
        Was::Gesund(_) => format!("{} sind wieder gesund", wer("Leute")),
        Was::Koffer(_) => format!("{} packen", wer("Familien")),
        Was::Bleibt(_) => format!("{} packen wieder aus", wer("Familien")),
        Was::Wegzug(_) => format!("{} sind fort", wer("Familien")),
        Was::Zuzug(..) => format!("{} ziehen ein", wer("Familien")),
        Was::Tot(_, t) => format!(
            "{} sind {}",
            wer("Leute"),
            match t {
                Tod::Hunger if gleich => "verhungert",
                Tod::Kaelte if gleich => "erfroren",
                Tod::Kampf if gleich => "gefallen",
                _ => "gestorben",
            }
        ),
        _ => return None,
    })
}
/// How the one line for a morning of sales begins.
pub const MARKT: &str = "Markt: +";
/// The slip that says somebody has a story.
fn anlass(s: Sache, nr: u8, n: &str) -> String {
    match s {
        Sache::Herold => format!("{n} schickt einen Boten"),
        _ => geschichten::zettel(s, nr, n),
    }
}
fn ausgang(s: Sache, nr: u8, n: &str, k: i32) -> Option<(&'static str, String, String, bool)> {
    let zeile = |o, b: &str, t: String, schlimm| Some((o, b.to_string(), t, schlimm));
    if s == Sache::Herold {
        return match k {
            0 => zeile("grund", "wortbruch", format!("{n} fragt jetzt woanders"), true),
            2 => zeile("grund", "wort", format!("{n} zahlt mehr. Unter Tränen."), false),
            3 => zeile("grund", "wortbruch", format!("{n} nennt uns Krämer"), true),
            _ => zeile("grund", "wort", format!("{n} hat unser Wort"), false),
        };
    }
    if let (Sache::Einkauf, Some(w)) = (s, Ware::ALLE.get(k as usize)) {
        return zeile("ware", &crate::tafel::schluessel(w.name()), format!("{} steht auf dem Zettel", w.name()), false);
    }
    let t = geschichten::ausgang(s, nr, n, k)?;
    match (s, k) {
        _ if t.contains(" Taler") => zeile("ware", "taler", t, false),
        _ if t.contains("+3 Fisch") => zeile("ware", "fisch", t, false),
        (Sache::Fremder(Fremd::Pilger), 2) => zeile("knopf", "schuerfer", t, false),
        (Sache::Morgenplan, 0..=2) => zeile("ware", ["stamm", "fisch", "bretter"][k as usize], t, false),
        (Sache::Nachtwache, 0..=2) => zeile("knopf", "wache", t, false),
        (Sache::Verlaufen | Sache::Wette | Sache::Schlafwandler | Sache::Nachtsuche | Sache::Nachbar, 0) => zeile("grund", "wortbruch", t, true),
        (Sache::Raschelt, ..0) => zeile("grund", "wortbruch", t, true),
        // It is told, and that was that.
        _ => zeile("knopf", "plausch", t, false),
    }
}
/// Who has the story and who else is in it, as the words want it.
fn namen(welt: &Welt, v: &Vorfall) -> String {
    let z = v.zweiter.and_then(|z| welt.wer(z)).map(|m| m.name.clone());
    // A pair is called by both names; a bet and a wedding need the single ones as well.
    z.map_or(v.name.clone(), |z| format!("{}|{z}", v.name))
}
/// What the one with the story says. The second one has words of their own.
pub fn erzaehlt(welt: &Welt, v: &Vorfall, zweiter: bool) -> String {
    if v.was == Sache::Herold {
        return welt.herren.angebot.as_ref().map_or(String::new(), |a| herrenwunsch(welt, a));
    }
    let (x, n) = v.ware.unwrap_or((Ware::Brennholz, 6));
    geschichten::sagt(v.was, v.worte(), &namen(welt, v), zweiter).replace("{w}", &stueck(n as u32, x))
}
/// What a lord wants and why. Every reason fits what is asked for.
pub fn herrenwunsch(welt: &Welt, a: &regeln::herren::Auftrag) -> String {
    use regeln::herren::Ziel;
    let g = a.grund as usize % 3;
    // As it was on the day he sent for it.
    let jetzt = |x: [&'static str; 3], g: usize| {
        let x = regeln::natur::passende(&x, a.seit as f64 * regeln::TAG as f64);
        x[g % x.len()]
    };
    let tage = a.bis.saturating_sub(a.seit);
    let t = match a.ziel {
        Ziel::Waren(w, _) => match w {
            Ware::Bretter | Ware::Stein | Ware::Stamm => [
                "{h} hat eine neue Brücke gebaut. Quer zum Fluss wäre besser gewesen. {m} für den zweiten Versuch!",
                "Der Kapelle von {h} fehlt das Dach. Der Wind hat es, und er gibt es nicht her. {m}!",
                "{h} baut einen Turm. Höher als eurer, sagt er. Dafür braucht er {m}. Von euch.",
            ][g],
            Ware::Brennholz => [
                "{h} heizt zu wenig, hat der Arzt gesagt. Dann hat er sich eine Decke genommen. {m}, bitte!",
                "Der Ofen im Schloss von {h} ist aus. {m}, ich trag schon den Vorhang!",
                "{h} hat seine Möbel verheizt. Zuletzt den Stuhl, auf dem er saß. {m}!",
            ][g],
            Ware::Werkzeug => jetzt(
                [
                    "{h} hat allen Schaufeln versprochen und keine Schaufeln. {m}!",
                    "Bei {h} graben sie mit Löffeln. Seit dem Frühling. {m}, schnell!",
                    "Der Schmied von {h} hat geheiratet und arbeitet nicht mehr. {m}!",
                ],
                g,
            ),
            Ware::Bier => [
                "{h} feiert Taufe. Das Kind trinkt Milch, die Gäste nicht. {m}!",
                "Drei Vettern von {h} kommen zu Besuch. Sie bleiben, bis das Fass leer ist. {m}, dann geht es schneller.",
                "Der Keller von {h} stand unter Wasser. Jetzt steht das Wasser unter Bier. {m}!",
            ][g],
            _ => [
                "Bei {h} haben sie sich bei der Ernte verzählt. Beim Zehnten leider nicht. {m}, bitte!",
                "{h} hat hundert Gäste geladen und für zwanzig gekocht. {m}!",
                "Die Mäuse von {h} sind dick und die Leute dünn. {m}, damit es sich wieder dreht.",
            ][g],
        },
        Ziel::Fest => [
            "{h} will euch besuchen, in höchstens {t} Tagen. Er hat gehört, hier wird gefeiert. Bitte feiert dann auch!",
            "{h} hat daheim Streit und braucht dringend ein Fest. Wo, ist ihm gleich. Hauptsache, weit weg.",
            "{h} hat ein neues Lied gelernt und keinen, der es hören will. Macht ein Fest in {t} Tagen, er kommt!",
        ][g],
        Ziel::Lager(_) => [
            "Räuber haben {h} die Kutsche geklaut. Er saß noch drin. Räumt ihr Lager in {o} aus!",
            "In {o} winken die Räuber, wenn {h} vorbeifährt. Mit seinem Hut. Räumt ihr Lager!",
            "{h} traut sich nicht mehr durch {o}. Er sagt, es ist das Knie. Es sind die Räuber.",
        ][g],
        Ziel::Burg(_) => [
            "{h} hat gewettet, dass ihr eure Burg nie weiterbaut. Um sein Pferd. Er gönnt es dem anderen nicht.",
            "{h} will seinem Sohn eine ordentliche Burg zeigen. Seine eigene kann er nicht nehmen. Baut ihr weiter?",
            "{h} sagt, eure Burg sieht aus wie ein Stall mit Meinung. Baut etwas dran, dann zahlt er.",
        ][g],
    };
    let m = if let Ziel::Waren(w, n) = a.ziel { stueck(n as u32, w) } else { String::new() };
    let ort = if let Ziel::Lager(g) = a.ziel { welt.land.gebiete.get(g).map_or("", |g| g.name.as_str()) } else { "" };
    let t = t.replace("{h}", a.herr.name()).replace("{m}", &m).replace("{t}", &tage.to_string()).replace("{o}", ort);
    // The lady is a lady.
    if a.herr == regeln::herren::Herr::Walburga {
        return t
            .replace(" Er hat ", " Sie hat ")
            .replace(" Er saß", " Sie saß")
            .replace(" Er sagt", " Sie sagt")
            .replace(" Er gönnt", " Sie gönnt")
            .replace("sagt er.", "sagt sie.")
            .replace("braucht er ", "braucht sie ")
            .replace("dann zahlt er", "dann zahlt sie")
            .replace("Mit seinem Hut", "Mit ihrem Hut")
            .replace("hat seine Möbel", "hat ihre Möbel")
            .replace("auf dem er saß", "auf dem sie saß")
            .replace("Dann hat er sich", "Dann hat sie sich")
            .replace("er kommt!", "sie kommt!")
            .replace("ist ihm gleich", "ist ihr gleich")
            .replace("Um sein Pferd", "Um ihr Pferd")
            .replace("will seinem Sohn", "will ihrem Sohn")
            .replace("Seine eigene kann er", "Ihre eigene kann sie");
    }
    t
}
/// The answers: the words, and what they cost or bring as picture and number.
pub fn antworten(welt: &Welt, v: &Vorfall, zweiter: bool) -> Vec<(u8, String)> {
    let wer = namen(welt, v);
    let a = |k: u8| (k, geschichten::antwort(v.was, v.fassung, &wer, k));
    match v.was {
        Sache::Verlaufen if zweiter => vec![a(2)],
        Sache::Herold => vec![(0, "Unser Wort darauf".into()), (1, "Nicht unsere Sorge".into()), (2, "Für mehr Geld".into())],
        Sache::Einkauf => {
            let mut v: Vec<_> = welt.zettel().into_iter().enumerate().map(|(k, (w, _))| (k as u8, w.name().to_string())).collect();
            v.push(a(2));
            v
        }
        Sache::Klein(n) => (0..regeln::klein::KLEIN[n as usize].antworten.len() as u8).map(a).collect(),
        Sache::Fund | Sache::Wette | Sache::Hahn | Sache::Nickerchen | Sache::Morgenplan | Sache::Nachtwache | Sache::Zecher | Sache::Fruehauf => vec![a(0), a(1), a(2)],
        _ => vec![a(0), a(1)],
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
/// What goes through somebody's head right now.
pub fn denkt(welt: &Welt, m: &Mensch, regen: bool) -> String {
    // What cannot be at this time of the year does not come to anybody's mind.
    let aus = |x: &[&'static str]| {
        let x = regeln::natur::passende(x, welt.zeit);
        x[(m.id as usize * 7 + welt.tag() as usize) % x.len()].to_string()
    };
    if m.tot.is_some() {
        return "...".into();
    }
    if let Some(s) = welt.szene.as_ref().filter(|s| s.mensch == m.id || s.zweiter == Some(m.id)) {
        let name = |id: u32| welt.wer(id).map_or(String::new(), |m| m.name.clone());
        let t = geschichten::szene_denkt(s.nr, s.fassung, &s.zweiter.map_or(name(s.mensch), |z| format!("{}|{}", name(s.mensch), name(z))), s.zweiter == Some(m.id));
        if !t.is_empty() {
            return t;
        }
    }
    if let Some(b) = welt.vieh.bulle.as_ref().filter(|b| b.faenger.contains(&m.id)) {
        let n = regeln::bulle::NAMEN[b.name as usize % regeln::bulle::NAMEN.len()];
        return if welt.am_strick(m.id) {
            aus(&["Ich führe. Er geht nur zufällig in dieselbe Richtung.", "Nicht umdrehen. Er merkt, wenn man Angst hat.", "Brav. Ganz brav. Das gilt für uns beide."])
        } else {
            aus(&["Ganz ruhig, {}. Ganz ruhig. Ich meine mich.", "Er schaut den Strick an, als hätte ich ihn beleidigt.", "{}! Daheim gibt es Heu! Er weiß es. Es ist ihm egal."])
                .replace("{}", n)
        };
    }
    // Whoever is only passing through has no job here and no plans for tomorrow.
    if m.rolle == regeln::leute::Rolle::Fremder {
        return aus(match m.name.as_str() {
            n if n.contains("Frieder") => {
                &["Mein Publikum ist sehr aufmerksam. Es sind Hühner.", "Die Fiedel ist verstimmt. Ich hab sie gestern beleidigt.", "Lied zwölf handelt von Lied elf."]
            }
            n if n.contains("Bader") => {
                &["Schöne Zähne habt ihr hier. Noch.", "Die Zange kühlt nur. Kein Grund zum Rennen.", "Der eine Kranke drüben ist jetzt gesund. Er hat mich nur gesehen."]
            }
            n if n.contains("Humpel") => &[
                "Links ist das gute Bein. Rechts ist das schlechte. In der Schlacht war es umgekehrt.",
                "Hier riecht es nach Frieden. Und nach Kohl.",
                "Ich hab das Tor gezählt. Eins.",
            ],
            n if n.contains("Blasius") => {
                &["Ich hab Schweigen gelobt. Bis Mittag. Es war ein langer Vormittag.", "Dieser Stein im Schuh ist aus Jerusalem.", "Gesegnet sei die Bank. Wo ist eine?"]
            }
            n if n.ends_with("Schnörkel") => &[
                "Ein Dach ohne Drachen ist nur ein Deckel.",
                "Gerade Balken? Und wo sitzt der Drache?",
                "Schneller, Leute! Der Drache wird nicht jünger.",
                "Die Drachen schauen zur Straße. Dann überlegen es sich die Schwiegermütter.",
            ],
            n if n.ends_with("Herzele") => &[
                "Da oben fehlt ein Herz. Da auch.",
                "Ich hab einmal ein Dach ohne Herz gebaut. Es war traurig.",
                "Wer mault, bekommt zwei Herzen über die Tür.",
                "Hübsch! Nochmal, aber hübscher.",
            ],
            n if n.ends_with("Windschief") => &[
                "Das Lot lügt. Mein Auge nicht.",
                "Es steht. Also ist es gerade.",
                "Meine Türme fallen nie um. Sie lehnen sich nur an die Luft.",
                "Drei Finger nach links. Vom anderen Links.",
            ],
            n if n.ends_with("Zupf") => &[
                "Lammfromm, der Kerl. Das hab ich auch dem Letzten gesagt.",
                "Nicht in die Augen schauen. Und nicht in die Hosentasche, da ist sein Apfel.",
                "Er beißt nicht. Er lehnt sich nur an.",
                "Umtausch? Er kennt den Weg nicht zurück. Ich schon.",
            ],
            "Herold" => &[
                "Vier Tage laufe ich mit diesem Pfahl. Er hat einen Namen. Er heißt Pfahl.",
                "Ich les bloß vor. Steine bitte zum Verfasser.",
                "Gleich rufe ich etwas, und dann gehe ich sehr schnell.",
            ],
            "Fuhrmann" => &["Ich trage nur. Zählen muss ein anderer.", "Leicht ist sie nicht. Schön.", "Mein Herr hat gesagt: nicht hineinschauen. Ich hab hineingeschaut."],
            "Hauptmann Zwickel" => &["Der Hof hatte es nötig. Die Ecken zuerst!", "Ich wollte Bäcker werden.", "Von hier hinten hat man den besten Überblick."],
            "Hauptfrau Hilde" => &["Wer nicht folgt, spült.", "So fegt man das. Seht ihr? So.", "Ich hab fünf Söhne. Das hier ist Urlaub."],
            "Bruder Ingbert" => &["Selig sind die Friedfertigen. Aber der Abt wollte es so.", "Darf ich beim Fegen knien?", "Ich habe drei von euch gesegnet. Aus Versehen."],
            "Graf Kuno" => &["Gerade Straßen. Unerhört. Wie macht ihr das?", "Der Streit war gut. Das Bier ist besser.", "Nächstes Jahr wieder?"],
            "Frau Walburga" => &["Der Kuchen ist gut. Fast wie meiner. Fast.", "Ich trag Pantoffeln. Es ist ja jetzt Friede.", "Wer hat hier gefegt? Das ist ja sauber!"],
            "Abt Ambros" => &["Ich prüfe das Bier. Ich prüfe gründlich.", "Friede sei mit euch. Und mit dem dritten Krug.", "Neidisch? Ich? Auf dieses Fass? Ja."],
            n if n.starts_with("Leute von") => &[
                "Wann gibt es Essen?",
                "Zu Hause hat keiner gesagt, dass die Mauern so hoch sind. Gut so.",
                "Wir helfen gern. Nach dem Essen.",
                "Ich kämpfe besser, wenn ich satt bin. Also noch nie.",
            ],
            n if n.starts_with("Muhme") => {
                &["Mützen auf. Alle. Auch du.", "Der Ofen daheim ist schon an.", "Sie haben die Augen von meiner Schwester.", "Ein Schritt, noch einer. Und nachher gibt es Suppe."]
            }
            n if n.starts_with("Bruder") => {
                &["Ruhe sanft. Der Boden ist hart, aber wir sind zu zweit.", "Wir sagen jeden Namen einmal laut.", "Wir bleiben, bis die Erde wieder glatt ist."]
            }
            n if n.contains("Hans") => &["Ich zähl die Fenster nur aus Freude.", "Hans, ja. Oder Franz. Je nachdem, wer fragt.", "Das Klappern im Sack ist mein Herz."],
            _ => &[
                "Mein Pferd steht auf dem Hügel. Es wollte nicht mit rein.",
                "Drüben ist alles besser. Nur wohnen will da keiner.",
                "Ich bring nur die Nachrichten. Die schlechten sing ich.",
                "Mein Herr sagt, beeil dich. Darum steh ich hier so schnell herum.",
            ],
        });
    }
    if let regeln::leute::Rolle::Raeuber(b) = m.rolle {
        return match welt.banden.iter().any(|x| x.id == b && x.dieb) {
            _ if welt.herr_von(m).is_some() && welt.banden.iter().any(|x| x.id == b && x.wartet) => aus(&[
                "Dein Tor ist schief! Das ruf ich jetzt gleich.",
                "Hoffentlich machen die auf. Laufen kann ich, klettern nicht.",
                "Die Suppe ist dünn. Drinnen riecht es nach Braten.",
                "Wir haben drei Schmählieder. Eins davon reimt sich.",
                "Er zahlt uns nach dem Sieg, sagt er. Wir sind im vierten Jahr.",
            ]),
            true => aus(&["Ich bin gar nicht hier.", "Das ist mein Sack. Der war schon immer so voll.", "Bloß nicht auf den Hund treten."]),
            _ if welt.banden.iter().any(|x| x.id == b && (x.verjagt || x.umgekehrt)) => aus(&[
                "Mistgabeln! Die haben richtige Mistgabeln!",
                "Ich hab gleich gesagt, wir nehmen das andere Dorf.",
                "Lauf nicht so schnell, ich hab nur einen Schuh.",
                "Wir kommen wieder! Nein, tun wir nicht!",
            ]),
            _ if welt.banden.iter().any(|x| x.id == b && x.rast) => aus(&[
                "Leise singen, haben sie gesagt. Ich kann nur laut.",
                "Endlich Feierabend. Wer hat das Bier fallen lassen?",
                "Das Fass wiegt mehr als meine Schwiegermutter. Beide bleiben jetzt hier.",
                "Heute Abend teilen wir. Ich kann bis drei zählen, das reicht.",
                "Uns findet hier keiner. Außer der Rauch ist zu sehen.",
            ]),
            _ => aus(&[
                "Taler her! Bitte. Nein, ohne bitte.",
                "Wer hat gesagt, hier wäre keine Wache?",
                "Mutter wollte, dass ich Müller werde.",
                "Meine Schicht geht noch bis Sonnenaufgang.",
            ]),
        };
    }
    let h = welt.haushalt(m.haushalt);
    // Somewhere the joking stops.
    if m.wer == Wer::Kind && welt.muhme.is_some() {
        return aus(&["Die Muhme riecht nach Brot.", "Darf der Frosch mit?", "Ich hab die Mütze auf. Die von Papa.", "Ist es weit?"]);
    }
    if welt.liegt_im_sterben(m) {
        return aus(&[
            "Der Vogt war auch schon mal jünger.",
            "Ich hab alles gesehen. Zweimal, wegen dem Nebel.",
            "Die Suppe war gut. Sagt ihr das. Heute war sie gut.",
            "Noch einmal zum Brunnen. Der Weg war früher kürzer.",
        ]);
    }
    if m.gross > 0 && welt.tag() < m.gross + 3 && m.arbeit.is_none() {
        return aus(&[
            "Die Ärmel gehören mir. Beide.",
            "Ich bin jetzt groß. Der Frosch bleibt trotzdem.",
            "Bäcker oder Räuber. Der Bäcker hat gesagt, Räuber stehen später auf.",
            "Alle sagen jetzt Sie. Also einer. Der Hund.",
        ]);
    }
    if welt.strenger_winter() && m.wer != Wer::Kind && !m.krank && m.arbeit.is_none() && (m.id + welt.tag()) % 3 == 0 && h.is_some_and(|h| h.hunger <= 0. && h.kalt <= 0.3) {
        return if welt.jahreszeit() == 3 {
            aus(&[
                "Der Wolf hat geheult. Der Hund hat unterm Bett geantwortet.",
                "Das war bestimmt nur der Wind. Mit Zähnen.",
                "Oma sagt, zwölfundzwanzig war es kälter. Da war sie drei.",
            ])
        } else {
            aus(&["Die Zwiebel hat sieben Häute. Meine Hose hat eine.", "Die Gänse sind früh dran. Grüßen hätten sie können.", "Der Vogt hat Knie. Da hackt man besser Holz."])
        };
    }
    if m.krank && h.is_some_and(|h| h.hunger.max(h.kalt) >= 3.) {
        return aus(&["Ist da jemand?", "Nur kurz die Augen zu.", "Mir ist gar nicht mehr kalt. Komisch.", "Klopft es? Ich hab gedacht, es klopft."]);
    }
    if m.krank {
        return aus(&[
            "Lass mich. Ich sterbe. Oder ich nies nur.",
            "Alles dreht sich. Das Dorf auch?",
            "Oma sagt Zwiebel aufs Ohr. Ich hab Bauchweh.",
            "Nicht näher kommen. Außer mit Suppe.",
        ]);
    }
    if h.is_some_and(|h| h.hunger > 0.) {
        return aus(&[
            "Ich hab heute an einem Zaun geleckt. Er war nicht schlecht.",
            "Gib mir mal dein Brot. Nur zum Riechen.",
            "Wir haben heut vom Essen erzählt. Das war das Essen.",
            "Mein Gürtel hat keine Löcher mehr übrig.",
        ]);
    }
    if h.is_some_and(|h| h.kalt > 0.3) {
        return aus(&[
            "Ich spür meine Zehen nicht. Alle neun.",
            "Der Hund wärmt. Leider will er nicht mehr.",
            "Drinnen ist es wie draußen, nur mit Tür.",
            "Wie lang brennt wohl so ein Tisch?",
        ]);
    }
    if matches!(m.haltung, Haltung::Hinfallen | Haltung::Aufrappeln) {
        return aus(&["Wer schubst da?", "Ich wollte mich eh setzen.", "Hat das wer gesehen? Alle? Gut.", "Das war Absicht. Der Teil mit dem Knie nicht."]);
    }
    if welt.auf_dem_eis(m) || m.haltung == Haltung::Schlittern {
        return aus(match m.wer {
            Wer::Kind => {
                &["Einmal noch! Einmal noch! Einmal noch!", "Bremsen? Dafür ist Till da.", "Da unten guckt ein Fisch. Der ist neidisch.", "Mama hat nein gesagt. Aber leise."]
            }
            _ => &["Nur einmal. Zur Prüfung.", "Früher bin ich bis Weiherfeld gerutscht. Rückwärts.", "Es knackt. Das Eis oder ich."],
        });
    }
    if welt.bahn.as_ref().is_some_and(|b| regeln::abstand(m.ort, b.punkt(5., 0.)) < 11.)
        && matches!(m.haltung, Haltung::Rufen | Haltung::Staunen | Haltung::Zeigen | Haltung::Lachen | Haltung::Stehen)
        && m.wer != Wer::Kind
    {
        return aus(&[
            "Runter da! Gleich! Na gut, nach dem hier.",
            "Das hält. Ich hab den Schwager vorgeschickt.",
            "Ich pass nur auf. Ich will gar nicht. Überhaupt nicht.",
            "Der fällt gleich. Der ... ja.",
        ]);
    }
    if m.wer == Wer::Kind {
        return aus(&[
            "Ich hab einen Frosch. Er heißt Vogt.",
            "Wer als Letzter am Brunnen ist, muss baden!",
            "Wenn ich groß bin, werd ich Räuber. Oder Bäcker.",
            "Ich hab nichts gemacht. Und das Huhn war vorher schon grün.",
            "Mir ist ein Zahn raus. Willst du mal fassen?",
            "Ich pass auf den Boden auf. Fuß weg!",
            "Unter der Brücke wohnt einer. Es gibt keine Brücke. Unheimlich, oder?",
        ]);
    }
    // Just called off the field: the sickle is still in the hand, the head is elsewhere.
    let feld = m.arbeit.and_then(|a| welt.bau(a)).is_none_or(|b| b.art == Art::Acker);
    let tut: &[&'static str] = match m.haltung {
        Haltung::Faellen => &[
            "Erst ruf ich, dann fällt er. Meistens.",
            "Der Baum ist älter als ich. Noch.",
            "Er neigt sich nach links. Oder ich.",
            "Noch drei Schläge. Das sag ich seit zwanzig Schlägen.",
        ],
        Haltung::Hacken => &["Heute spalt ich jedes Scheit zweimal. Der Vogt zählt Stücke.", "Den Knorren da lass ich dem Neuen.", "Zack. Fast der Fuß."],
        Haltung::Eishacken => &["Jeden Morgen dasselbe Loch. Es lernt nichts.", "Klopf, klopf. Fisch da?", "Wenn ich singe, geht es schneller. Sagen die Fische nicht."],
        Haltung::Angeln if welt.eis.dick >= regeln::eis::TRAEGT => {
            &["Der Fisch kommt nicht. Ihm ist auch kalt.", "Ich warte. Das Loch auch. Es wird schon kleiner.", "Pst. Er überlegt noch."]
        }
        Haltung::Angeln => {
            &["Pst.", "Der Große war so lang. Ungelogen. Fast.", "Er guckt mich an. Ich guck zurück. So geht das seit Stunden.", "Daheim glauben sie, das hier ist Arbeit."]
        }
        Haltung::Haemmern => &["Hält. Glaub ich.", "Krumm? Das ist Absicht.", "Der Daumen war blau, jetzt ist er lila. Es wird.", "Wer hat hier gemessen? Ach so. Ich."],
        Haltung::Decken => &["Von hier oben sieht man, wer nichts tut.", "Bloß nicht runterschauen. Zu spät.", "Unten hieß es, die Leiter hält."],
        Haltung::Pflastern => &[
            "Der passt. Der auch. Der da passt zu keinem, wie mein Schwager.",
            "Meine Knie kennen jetzt jeden Stein beim Vornamen.",
            "Bleib liegen. Ich hab dich eben erst gesetzt.",
        ],
        Haltung::Saegen => &["Hin. Her. Hin. Irgendwann ist es ein Brett.", "Neun Finger reichen.", "Das Sägemehl krieg ich nie wieder aus den Haaren."],
        Haltung::Graben => &["Tiefer, sagt er. Er steht oben.", "Ich hab einen Stein gefunden. Schon wieder.", "Wer hat mir da oben den Himmel zugestellt?"],
        Haltung::Schmieden => &["Heiß. Heiß. Heiß. Schön heute.", "Riechst du auch Haar?", "Hören? Ja, früher."],
        Haltung::Liegen => &["Chrrr.", "Noch fünf Minuten.", "Nein, Herr Vogt, das ist mein Schwein ... chrrr.", "Wer hat die Decke?"],
        Haltung::Fegen => &["Der Dreck kommt wieder. Ich auch.", "Wer fegt eigentlich beim Vogt?", "Ich feg es zum Nachbarn. Er fegt es zurück."],
        Haltung::Schoepfen => &["Unten schwimmt was. Ich frag nicht.", "Der Eimer hat ein Loch. Seit Ostern.", "Hallo? ... Hallo! Der Brunnen gibt wenigstens Antwort."],
        Haltung::Giessen => &["Ein bisschen Regen von mir.", "Kalt ist es nicht. Eiskalt ist es."],
        Haltung::Trauern => &["Zwei Eier waren noch offen zwischen uns.", "Ich erzähl immer, was es Neues gibt. Viel ist es nicht.", "So still war es hier noch nie."],
        Haltung::Jaeten => &["Das Unkraut wächst besser als der Kohl. Können wir das essen?", "Zwei Knie hab ich. Beide knacken.", "Raus damit. Oder war das der Kohl?"],
        Haltung::Saeen if feld => &["Eins für mich, eins für die Krähe.", "Die Krähe zählt mit.", "Jetzt noch warten. Das kann ich gut."],
        Haltung::Sicheln if feld => &["Mein Rücken zählt mit.", "Das Korn ist reif. Ich bin es schon länger.", "Eine Maus. Und noch eine. Alles eine Familie."],
        Haltung::Kaufen => &["Was kostet das? Nein, was kostet es wirklich?", "Letzte Woche war es billiger. Und größer.", "Ich schau nur. Das hab ich daheim versprochen."],
        Haltung::Verkaufen => &["Frisch! Von heute! Gut, von gestern!", "Anfassen kostet auch.", "Sag daheim, du hast mich übers Ohr gehauen."],
        Haltung::Einschiessen | Haltung::Ausbacken => {
            &["Rein damit. Und Tür zu, es zieht.", "Einer fällt immer hinten runter. Der gehört dann mir.", "Schwarz ist nicht verbrannt. Schwarz ist kräftig."]
        }
        Haltung::Kneten if m.arbeit.and_then(|a| welt.bau(a)).is_some_and(|b| b.art == Art::Backstube) => {
            &["Mehl in der Nase. Jeden Tag Mehl in der Nase.", "Der Teig ruht. Einer muss ja.", "Hau ihn, sagt die Meisterin. Ich denk dabei an meinen Schwager."]
        }
        Haltung::Tanzen => &["Mein Knie weiß noch nichts davon.", "Wer führt hier eigentlich?", "Das war kein Schritt, ich bin gestolpert. Aber schön."],
        Haltung::Musizieren => &["Ich kann zwei Lieder. Das hier ist beide.", "Die Katze ist gegangen. Kein Geschmack.", "Lauter spielen, dann hört man die Fehler nicht."],
        Haltung::Reden => &[
            "Und dann sagt sie zu mir ... nein, das kann ich nicht laut sagen.",
            "Hast du gehört? Der Vogt hat wieder im Stall geschlafen.",
            "Ich will ja nichts sagen. Setz dich, das dauert.",
            "Und der Ochse hat auch noch genickt!",
        ],
        Haltung::Essen => &["Heiß! Heiß! Gut.", "Isst du das noch?", "Da schwimmt was. Ach, das soll so."],
        Haltung::Trinken | Haltung::Anstossen => &["Eins noch. Das sag ich seit dreien.", "Auf den Wirt! Er schreibt es ja an.", "Wer morgen früh aufsteht, ist selber schuld."],
        Haltung::Frieren if welt.jahreszeit() != 3 => &["Klapper ich so laut?", "Wer war das? Wer lacht da?", "Halt mal meine Knie."],
        Haltung::Frieren => &["K-k-kalt.", "Meine Nase knistert.", "Wer hat den Winter bestellt?"],
        _ => &[],
    };
    if !tut.is_empty() {
        return aus(tut);
    }
    if m.traegt.is_some() {
        return aus(&[
            "Schwer? Nein. Ich atme immer so.",
            "Wer hat das so weit weg gestellt?",
            "Mein Kreuz knackt im Takt.",
            "Hinlegen darf ich es nicht. Dann bleib ich auch liegen.",
        ]);
    }
    // Nothing special in hand: the trade, the weather or the hour comes to mind.
    use Art::*;
    let mut kopf: Vec<&'static str> = match m.arbeit.and_then(|a| welt.bau(a)).map(|b| b.art) {
        Some(Holzfaeller) => vec!["Ich red mit den Bäumen. Zum Abschied.", "Splitter Nummer vier. Ich sammle sie."],
        Some(Foerster) => vec!["Der kleine da heißt Udo. Der wird mal ein Balken.", "Ich pflanz, die Holzfäller fällen. Wir reden nicht viel."],
        Some(Saege) => vec!["Ich träum schon in Brettern.", "Ist die Säge aus? Bei mir sägt’s noch."],
        Some(Fischer) => vec!["Riech ich nach Fisch? Ich merk da nichts.", "Alle sitzen immer so weit weg von mir."],
        Some(Steinbruch) => vec!["Der Berg ist härter. Aber ich bin sturer.", "Staub zum Frühstück, Staub zum Abendbrot."],
        Some(Stollen) => vec!["Oben verlauf ich mich immer.", "Unten regnet es nie. Es tropft nur."],
        Some(Bauernhof | Acker) => vec!["Zu nass, zu trocken. Irgendwas ist immer.", "Der Gockel und ich, wir mögen uns nicht."],
        Some(Weide) => vec!["Eins, zwei, drei ... Mist, eingeschlafen.", "Das schwarze Schaf ist gar nicht so übel."],
        Some(Muehle) => vec!["Ich puste bloß, wenn wer guckt.", "Klapp, klapp, klapp. Nachts hör ich es auch."],
        Some(Backstube) => vec!["Um vier aufstehen. Wer hat sich das ausgedacht?", "Die Kruste war so gewollt."],
        Some(Schmiede) => vec!["Alle wollen es gestern. Und billig.", "Heute nur drei Finger verbrannt. Guter Tag."],
        Some(Salzerei) => vec!["Mir schmeckt nichts mehr. Alles zu fad.", "Fisch rein, Salz drauf, Deckel zu. Wie bei Onkel Gerold."],
        Some(Braukeller) => vec!["Probieren ist Teil der Arbeit. Der größte.", "Das Bier wird gut. Hick."],
        Some(Taverne) => vec!["Anschreiben? Bei dir? Nein.", "Der Letzte macht das Licht aus. Der Letzte schläft aber schon."],
        Some(Karrenschuppen) => vec!["Links zieht er. Also lauf ich rechts.", "Bergab geht es von allein. Das ist ja das Schlimme."],
        Some(Ochsenstall) => vec!["Der Ochse heißt Herbert. Er weiß es nur nicht.", "Hü! Hott! Bitte?"],
        Some(Wachturm) => vec!["Halt, wer da? Ach, mein Fuß.", "Alles ruhig. Zu ruhig. Oder ich bin eingenickt.", "Der Spieß juckt. Oder ich."],
        _ => vec!["Heute pack ich an. Sag mir nur nicht, wo.", "Ich halt hier alles zusammen. Die Tür zum Beispiel."],
    };
    let (zeit, stunde) = (welt.jahreszeit(), welt.stunde());
    if regen && zeit != 3 {
        kopf.extend(["Schönes Wetter. Für Enten.", "Meine Schuhe schmatzen.", "Das hört gleich auf. Hat mein Vater auch gesagt, eine Woche lang."]);
    } else {
        kopf.extend(
            [
                ["Die Vögel sind wieder da. Um halb fünf.", "Alles blüht. Meine Nase auch."],
                ["Ich wohn jetzt im Bach. Bis Herbst.", "Im Sommer ruh ich. Auf Vorrat für den Winter."],
                ["Blätter fegen, während sie fallen. Mein Leben.", "Es riecht nach Regen. Oder nach Ottmar."],
                ["Mein Atem war vor mir da.", "Früher lag mehr Schnee. Und wir auch, drunter."],
            ][zeit as usize % 4],
        );
    }
    if !(5.5..20.5).contains(&stunde) {
        kopf.extend(["Pst. Alles schläft. Fast alles.", "Was hat da geraschelt? Hoffentlich ich."]);
    } else if stunde < 8. {
        kopf.push("Ich bin schon wach. Frag bitte nichts.");
    }
    // Everybody has one thing on their mind, whatever the weather. It weighs as much as all the rest.
    let eigen = TICKS[m.id as usize % TICKS.len()];
    if (m.id + welt.tag()) % 2 == 0 { eigen[(m.id + welt.tag()) as usize / 2 % 3].into() } else { aus(&kopf) }
}
/// What somebody comes back to again and again.
const TICKS: [[&str; 3]; 20] = [
    [
        "Ich zähl Schritte. Von daheim bis hier sind es viele.",
        "Heute waren es zwei Schritte mehr. Einer hat das Dorf verschoben.",
        "Beim Zählen bin ich in den Bach gelaufen. Bei vierzig.",
    ],
    ["Mein Huhn heißt Frau Schmidt. Wir siezen uns.", "Frau Schmidt schaut heute streng.", "Frau Schmidt hat ein Ei gelegt. Ich hab gratuliert."],
    ["Mein linkes Knie sagt Regen.", "Das rechte Knie sagt Sonne. Die zwei reden nicht mehr.", "Heut sagt das Knie gar nichts. Das macht mir Angst."],
    ["Ich hab eine Erfindung. Es ist ein Eimer, aber unten offen.", "Die Erfindung ist fertig. Sie macht jetzt auch die Füße nass.", "Räder unter Kühe. Denk mal drüber nach."],
    [
        "Mein Vetter hat einen Turm gesehen. Der war doppelt so hoch wie der höchste.",
        "Mein Vetter kennt den König. Der König weiß es nur nicht.",
        "Mein Vetter hat gesagt, er kommt. Das war vor sechs Jahren.",
    ],
    [
        "Ich sammle Steine. Der hier ist rund. Der andere auch.",
        "Einer hat meinen Stein ausgetauscht. Der hier schaut anders.",
        "Siebenundvierzig Steine. Meine Familie weiß von zwölf.",
    ],
    [
        "Ich glaub, der Mond schaut nur bei uns rein.",
        "Die Sonne ist jeden Tag dieselbe. Ich hab ein Zeichen gemacht.",
        "Wohin geht die Sonne? Hinter den Zaun vom Nachbarn. Typisch.",
    ],
    ["Ich ess alles. Nur nicht nacheinander.", "Es gibt heute Suppe. Ich hab drei Häuser weit gerochen.", "Hunger hab ich nicht. Ich ess nur vor."],
    ["Die Ziege hat mich nachgemacht. Alle haben gelacht. Auch die Ziege.", "Ich übe Ziegenblick. Schau.", "Die Ziege gewinnt beim Anstarren. Noch."],
    ["Psst. Sag keinem, dass ich nichts weiß.", "Ich hab ein Geheimnis. Leider vergessen.", "Du hast nichts gesehen. Was war es denn?"],
    [
        "Ich grüß jeden Baum. Bei zweien bin ich nicht sicher, ob sie mich mögen.",
        "Der krumme Baum hat heute nicht gerauscht. Bestimmt was Persönliches.",
        "Bäume hören gut zu. Und sie erzählen es nur den Spechten.",
    ],
    ["Ich bin in Eile. Ich weiß nur noch nicht, wohin.", "Ich war schon da. Jetzt muss ich zurück und losgehen.", "Schnell, schnell! ... Wie bitte? Nein, nur so."],
    ["Früher war ich größer. Das kommt vom Tragen.", "Mein Vater war so groß, der hat sich im Freien gebückt.", "Ich steh gerade. Das Gelände ist schief."],
    ["Ich hab heute schon dreimal geniest. Einer denkt an mich. Einer mit Pfeffer.", "Hatschi. Das war keine Meinung.", "Gesundheit hat keiner gesagt. Ich merk mir das."],
    [
        "Bei uns daheim spukt es. Es räumt aber nichts auf.",
        "Der Geist hat heut die Tür zugemacht. Endlich einer, der dran denkt.",
        "Ich stell ihm Milch hin. Morgens ist sie weg, und die Katze schaut fromm.",
    ],
    ["Ich dichte. Auf Kohl reimt sich nichts Schönes.", "Mein Gedicht hat jetzt zwei Zeilen. Die zweite ist die erste.", "Ziege. Fliege. Liege. Es wird."],
    ["Mein Hut hat eine Seite für Sonntag. Welche, sag ich nicht.", "Unter dem Hut ist noch ein Hut. Man weiß nie.", "Ohne Hut erkennt mich keiner. Mit Hut grüßen sie den Hut."],
    ["Ich kann rückwärts reden. Aber nur Otto.", "Anna geht auch.", "Heute hab ich rückwärts gedacht. Ich bin wieder bei gestern."],
    [
        "Der Wind und ich haben ausgemacht: Er lässt mir den Zaun, ich lass ihm die Wäsche.",
        "Der Wind hält sich nicht an Abmachungen.",
        "Zaun weg, Wäsche da. Er hat das falsch verstanden.",
    ],
    ["Ich hab vor nichts Angst. Außer vor Gänsen.", "Eine Gans hat mich angesehen. Ich geh heute außen herum.", "Da war sie wieder. Sie hat Freunde mitgebracht."],
];

pub fn talspruch(tal: regeln::tal::Talart) -> &'static str {
    use regeln::tal::Talart::*;
    match tal {
        Auental => "Von allem etwas. Wer noch nie ein Dorf hatte, fängt hier an.",
        Weiherfeld => "Brot, so weit man schaut. Nur woraus baut man die Scheune?",
        Steingrund => "Erz vor der Haustür. Satt wird davon allerdings keiner.",
        Flusstal => "Fette Ufer, ein Fluss mittendurch. Das Beste liegt immer drüben.",
        Moor => "Torf und Fisch genug. Festen Boden muss man suchen, die Stiefel auch.",
    }
}

/// What somebody with a spear says while it is loud.
pub fn im_kampf(id: u32) -> &'static str {
    ["Jetzt nicht!", "Der hat angefangen!", "Ich hab ihn! Oder er mich!", "Mein Fuß! Nein, seiner. Gut."][id as usize % 4]
}
/// What the others call somebody who has come through a few nights like that.
pub fn beiname(siege: u8, id: u32) -> Option<&'static str> {
    let v: &[&str] = match siege {
        0 => return None,
        1 => &["einmal gestolpert, trotzdem gewonnen", "hat die Augen zugehabt", "war der mit dem Eimer", "hat laut geschrien"],
        2 | 3 => &["der Unerschrockene, meistens", "trifft inzwischen auch Räuber", "zwei Narben, drei Geschichten", "fürchtet nur noch die Schwiegermutter"],
        _ => &["die Räuber grüßen schon", "schläft mit dem Spieß im Arm", "hat aufgehört zu zählen, bei vier", "wird im Wald mit Vornamen genannt"],
    };
    Some(v[id as usize % v.len()])
}
