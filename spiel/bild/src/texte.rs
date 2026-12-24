//! All words of the game. Few, and with a wink where a person speaks.
use regeln::bauen::Lage;
use regeln::leute::{Haltung, Mensch, Wer};
use regeln::nacht::Klatsch;
use regeln::welt::{Grund, Tod, Was};
use regeln::bauen::Nein;
use regeln::wunsch::{Anliegen, REIHE};
use regeln::{Art, Ware, Welt};

pub const JAHRESZEIT: [&str; 4] = ["Frühling", "Sommer", "Herbst", "Winter"];

pub fn wozu(a: Art) -> &'static str {
    use Art::*;
    match a {
        Burg => "Hier wohnst du.",
        Lager => "Platz für Vorräte.",
        Wohnhaus => "Ein Dach für eine Familie.",
        Forsthuette => "Für alles, was mit Holz zu tun hat.",
        Uferhaus => "Für alles, was aus dem Wasser kommt.",
        Bauernhof => "Für Felder und Vieh.",
        Berghuette => "Für Stein und Erz.",
        Muehle => "Mahlt Korn zu Mehl.",
        Handwerkerhaus => "Für Leute mit Feuer und Hammer.",
        Marktplatz => "Lockt Händler an.",
        Taverne => "Bier gegen schlechte Laune.",
        Wachturm => "Vier Leute mit guten Augen.",
        Holzfaeller => "Fällt Bäume, hackt Brennholz.",
        Saege => "Macht Bretter aus Stämmen.",
        Foerster => "Pflanzt neue Bäume.",
        Fischer => "Fängt Fisch.",
        Salzerei => "Macht Fisch haltbar.",
        Acker => "Wächst im Sommer, wird im Herbst geerntet.",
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
        Mauer => "Hält Räuber auf.",
        Tor => "Ein Loch in der Mauer, aber mit Absicht.",
        Weg => "Auf Stein geht es sich schneller.",
        Bergfried => "Ein Turm aus Stein. Räuber mögen keine Türme.",
        Palas => "Ein Saal, eine Kapelle und tiefe Keller.",
        Rundtuerme => "Zwei Türme links und rechts vom Tor.",
        Stadtburg => "Damit die Nachbarn etwas zum Reden haben.",
    }
}
/// What the steward has to say when a new trade is open.
pub fn vogt(a: Art) -> &'static str {
    use Art::*;
    match a {
        Forsthuette => {
            "Guten Morgen, Herrschaft! Ich bin Wendelin, der Vogt. Wir haben vier Häuser, einen Wald und ein Loch im Dach. Klick in den Wald, dort soll die Forsthütte hin."
        }
        Holzfaeller => "Die Hütte steht. Jetzt noch jemand mit Axt. Klick auf die Hütte, dann auf den Holzfäller. Wo er hinpasst, leuchtet es.",
        Saege => "Stämme haben wir. Bretter wären mir lieber, auf Stämmen schläft es sich krumm.",
        Uferhaus => "Schon wieder Kohl. Bitte, Herrschaft. Am Wasser gäbe es Fisch.",
        Fischer => "Ein Steg fehlt noch. Der Fischer sagt, vom Ufer aus lachen die Fische ihn aus.",
        Wohnhaus => "Meine Base will herziehen, mit Mann und Kindern. In meine Kammer kommen sie nicht. Bau ihnen ein Haus!",
        Berghuette => "Am Waldrand steht Fels. Mit einer Berghütte kämen wir an Steine. Sie laufen immerhin nicht weg.",
        Steinbruch => "Jetzt der Steinbruch, direkt an den Fels. Bitte nicht unter meine Füße.",
        Lager => "Das Lager wird voll. Gestern lag ein Fisch auf meinem Kopfkissen.",
        Bergfried | Palas | Rundtuerme | Stadtburg => "Die Steinmetze fragen, ob die Burg größer werden darf. Ich hab gesagt, ich frag mal.",
        Weg => "Schau, wo sie laufen, da stirbt das Gras. Leg Steine drauf, dann laufen sie schneller. Einmal drücken und ziehen.",
        Bauernhof => "Ein Bauer steht am Tor. Er riecht nach Arbeit. Gib ihm einen Hof!",
        Acker => "Zum Hof gehört ein Acker. Gesät wird im Frühling und im Herbst, gejammert das ganze Jahr.",
        Muehle => "Korn kann man kauen. Ich hab es versucht. Bau lieber eine Mühle.",
        Handwerkerhaus => "Handwerker wollen ein Haus für sich. Sie sagen, wir andern stehen im Weg.",
        Backstube => "Mehl, Feuer, fertig. Der Bäcker fängt um vier an. Ich nicht.",
        Schmiede => "Die Äxte sind so stumpf, die Bäume lachen schon. Ein Schmied muss her.",
        Foerster => "Hinter dem Haus wird der Wald dünn. Ein Förster setzt neue Bäume. Er redet auch mit ihnen.",
        Marktplatz => "Pfiffig verkauft uns alles, was er sonst nicht loswird. Mit einem Marktplatz kämen richtige Händler.",
        Karrenschuppen => "Die Leute tragen sich krumm. Mit Karren ginge es besser. Bremsen haben sie keine.",
        Taverne => "Eine Taverne! Nicht für mich. Für die Stimmung.",
        Braukeller => "Die Taverne ist trocken. Das ist kein Witz, das ist ein Notstand.",
        Vorposten => "Nebenan liegt Land herum und keiner räumt es auf. Ein Vorposten, und es ist unser.",
        Wachturm => "Volle Lager sprechen sich herum. Auch bei den Falschen. Ein Turm wäre gut.",
        Mauer => "Eine Mauer sagt höflich: heute nicht.",
        Tor => "Ohne Tor kommt auch keiner mehr raus. Ich hab es ausprobiert.",
        Salzerei => "Fisch hält zwei Tage. Mit Salz hält er bis zum Winter, und keiner freut sich.",
        Keller => "Im Keller bleibt alles frisch. Der Weg hinunter ist steil, sagt mein Knie.",
        Weide => "Schafe, Herrschaft! Vorne Lärm, außen Wolle.",
        Ochsenstall => "Ein Ochse zieht, was vier Leute tragen, und beschwert sich seltener.",
        Gaestekammer => "Händler mit Bett bleiben länger. Händler mit Wein auch.",
        Stollen => "Unter dem Berg liegt Erz. Einer muss runter. Ich hab Rücken.",
        Burg => "",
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
/// What to do next, and the house it is about.
pub fn rat(welt: &Welt) -> (String, Option<Art>) {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x);
    let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
    if !da(neu) && !neu.reihe() {
        let a = grundlage(welt, neu);
        return (vogt(a).into(), Some(a));
    }
    if let Some(t) = baustelle(welt, None) {
        return (t, None);
    }
    use Art::*;
    let wichtig = [Holzfaeller, Saege, Uferhaus, Fischer, Berghuette, Steinbruch, Bauernhof, Acker, Muehle, Backstube, Handwerkerhaus, Schmiede, Marktplatz, Taverne];
    if let Some(a) = wichtig.into_iter().find(|&a| welt.erlaubt(a) && !da(a)) {
        let a = grundlage(welt, a);
        return (vogt(a).into(), Some(a));
    }
    if welt.haushalte.iter().any(|h| h.haus.is_none()) && welt.erlaubt(Wohnhaus) {
        return ("In der Halle schlafen immer noch welche. Einer davon redet dabei. Bau ein Haus!".into(), Some(Wohnhaus));
    }
    if let Some(b) = welt.bitten.iter().find(|b| b.stand == regeln::wunsch::Stand::Offen) {
        return (format!("{} steht am Tor und tritt von einem Bein aufs andere. Klick auf die Burg.", b.name), None);
    }
    let fehlt = welt.bedingungen().into_iter().find(|b| b.ist < b.soll);
    let t = match (welt.naechster_rang(), fehlt) {
        (Some(r), Some(b)) => match b.was {
            "leute" => format!("Für „{}“ brauchen wir {} Leute. Wir sind {}. Ich hab die Hühner mal nicht mitgezählt.", r.name(), b.soll, b.ist),
            "winter" => "Wenn alle den Winter satt und warm überstehen, sprechen wir uns wieder. Leg Holz und Fisch zurück.".into(),
            "froh" => "Die Leute maulen. Klick auf ihre Häuser, dann siehst du, was fehlt.".into(),
            "satt" => "Einer hat Hunger, ich hör es bis hierher.".into(),
            "warm" => "In einem Haus ist der Ofen kalt. Brennholz macht der Holzfäller.".into(),
            _ => "Fast geschafft. Ich hab schon mal gefegt.".into(),
        },
        (Some(r), None) => format!("Heute Abend sind wir „{}“. Ich hab mir ein frisches Hemd angezogen.", r.name()),
        _ => "Alles läuft. Das macht mich nervös.".into(),
    };
    (t, None)
}
/// How a site gets on, in the words of the steward.
pub fn baustelle(welt: &Welt, art: Option<Art>) -> Option<String> {
    let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss && !b.art.reihe() && art.is_none_or(|a| a == b.art))?;
    let n = b.art.name();
    let fehlt = b.art.plan().preis.iter().map(|&(w, _)| (w, b.fehlt(w))).find(|x| x.1 > 0);
    Some(match fehlt {
        Some((w, k)) if welt.bestand(w) == 0 => format!("{n}: Es fehlen {k} {}, und das Lager ist leer. Ich hab sogar unter meinem Bett nachgesehen.", w.name()),
        Some((w, k)) => format!("{n}: {k} {} sind unterwegs. Der Träger hat nur kurz jemanden getroffen.", w.name()),
        None => format!("{n}: Sie hämmern schon. {} von 100 Teilen sitzen. Ich hab gezählt, dann hab ich geschlafen.", (b.fortschritt * 100.) as i32),
    })
}
/// Why it does not go.
pub fn nein(n: Nein) -> &'static str {
    match n {
        Nein::Fremd => "Nicht unser Land",
        Nein::Wasser => "Zu nass",
        Nein::Hang => "Zu steil",
        Nein::Belegt => "Hier ist kein Platz",
        Nein::Fels => "Blanker Fels",
        Nein::KeinWasser => "Das muss ans Wasser",
        Nein::KeinFels => "Das braucht Fels",
        Nein::ZuWeit => "Zu weit weg",
        Nein::Voll => "Hier ist alles besetzt",
        Nein::Gesperrt => "Das geht noch nicht",
    }
}
pub fn lage(l: Lage) -> &'static str {
    match l {
        Lage::Bau => "Im Bau",
        Lage::WartetBau(_) => "Wartet auf Material",
        Lage::Arbeitet => "Arbeitet",
        Lage::Feierabend => "Feierabend",
        Lage::Steht => "Steht still",
        Lage::KeineHand => "Niemand arbeitet hier",
        Lage::Fehlt(_) => "Wartet auf Ware",
        Lage::Voll => "Alles voll",
        Lage::Genug => "Genug davon da",
        Lage::KeinBaum => "Kein Baum mehr in der Nähe",
        Lage::Waechst => "Wächst von allein",
        Lage::Winterruhe => "Wartet auf die Saatzeit",
        Lage::Ruht | Lage::Bewohnt => "",
    }
}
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
        Grund::Tuch => "Neues Gewand",
        Grund::KeinTuch => "Löcher im Rock",
        Grund::Wort => "Du hast Wort gehalten",
        Grund::Wortbruch => "Du hast dein Wort gebrochen",
        Grund::Abgewiesen => "Am Burgtor weggeschickt",
        Grund::Fest => "Es wurde gefeiert",
        Grund::Trauer => "Trauert",
        Grund::Angst => "Angst vor Räubern",
        Grund::Sicher => "Der Dieb ist gelaufen",
        Grund::Zank => "Streit mit den Nachbarn",
    }
}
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
pub fn bittet(a: Anliegen, nr: u32) -> &'static str {
    let w = |x: &[&'static str]| x[nr as usize % x.len()];
    match a {
        Anliegen::Dach => w(&[
            "In der Halle schnarcht einer wie ein Ochse. Ein Haus, bitte.",
            "Meine Frau sagt, ein Haus oder sie zieht zu ihrer Mutter.",
            "Vier in einem Bett. Und zwei davon treten.",
        ]),
        Anliegen::Holz => w(&["Bei uns friert die Suppe im Topf.", "Gestern haben wir den Schemel verheizt. Er war noch gut."]),
        Anliegen::Essen => w(&["Der Hund guckt mich schon so an.", "Wir hatten heute Wasser. Mit nichts.", "Mein Magen redet lauter als meine Schwiegermutter."]),
        Anliegen::Speise(Ware::Brot) => w(&["Kohl. Kohl. Kohl. Einmal Brot, bitte!", "Ein Stück Brot, und ich sage nie wieder Kohlkopf zu dir."]),
        Anliegen::Speise(Ware::Fisch) => w(&["Fisch wär schön. Der Kohl spricht nachts mit mir.", "Drüben am Wasser springen sie. Bei uns springt nur der Kohl vom Tisch."]),
        Anliegen::Speise(_) => w(&["Immer dasselbe. Sogar die Schweine haben sich beschwert.", "Was die anderen da kochen, riecht bis zu uns. Das ist Folter."]),
        Anliegen::Bier => w(&["Nüchtern sieht das Dorf ganz anders aus.", "Ich singe auch nicht. Versprochen. Nur ein Bier!"]),
        Anliegen::Tuch => w(&["Mein Rock besteht aus Löchern mit etwas Rand.", "Der Pfarrer schaut weg, wenn ich komme. Es liegt am Rock."]),
        Anliegen::Werkzeug => w(&["Mein Hammer ist jetzt ein Stiel.", "Die Säge hat noch einen Zahn. Ich nenne ihn Otto."]),
        Anliegen::Wache => w(&["Die Räuber wissen jetzt, wo mein Bett steht.", "Ein Turm mit jemandem drauf. Und bitte einem, der wach ist."]),
        Anliegen::Weg => w(&["Vor unserer Tür steckt seit gestern ein Schuh. Und der gehört mir.", "Meine Schwiegermutter ist im Matsch stecken geblieben. Zwei Tage. Schön war es, aber jetzt braucht es einen Weg."]),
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
                format!("{} kommt {wann} und sucht {w}. Der hat schon geweint deswegen.", g.name()),
                format!("{w}! {} träumt davon, sagt sein Ochse. Er kommt {wann}.", g.name()),
            ][nr % 2]
                .clone()
        }
        Klatsch::Raeuber(..) => ["Im Wald brennt Licht. Und es riecht nach Füßen. Nach vielen Füßen.", "Einer hat mich nach dem Weg gefragt. Er hatte einen leeren Sack und ein volles Messer."][nr % 2].into(),
        Klatsch::Dieb => ["Einer hat heut zwei Stunden unser Lager angeschaut. So schön ist es nicht.", "Heute Nacht schleicht wer. Wer ihn sieht, schreit. Ich nicht, ich bin heiser."][nr % 2].into(),
        Klatsch::Zank(a, b, was) => {
            let (a, b) = (familie(*a), familie(*b));
            match was {
                0 => format!("{a}s Ziege hat {b}s Hose gefressen. Er hatte sie noch an."),
                1 => format!("{b} hat {a}s Kelle geliehen. Zu Ostern. Vor drei Jahren."),
                2 => format!("{a} sagt, {b}s Gockel kräht mit Absicht."),
                3 => format!("{b} hat gesagt, {a}s Suppe wäre ein gutes Dichtmittel."),
                4 => format!("{a} und {b} streiten um einen Zaun. Er steht auf keinem der beiden Grundstücke."),
                _ => format!("{a}s Kind hat {b}s Hund blau angemalt. Dem Hund gefällt es."),
            }
        }
    }
}
pub fn ware(w: Ware) -> String {
    let t = match w {
        Ware::Stamm => "Vom Holzfäller. Für Häuser und die Säge.",
        Ware::Brennholz => "Vom Holzfäller. Jeder Ofen will es.",
        Ware::Bretter => "Aus der Säge.",
        Ware::Stein => "Aus dem Steinbruch.",
        Ware::Korn => "Vom Acker. Wird Mehl oder Bier.",
        Ware::Mehl => "Aus der Mühle.",
        Ware::Brot => "Aus der Backstube.",
        Ware::Kohl => "Aus den Gärten.",
        Ware::Fisch => "Vom Steg. Hält nicht lange.",
        Ware::Salzfisch => "Hält den ganzen Winter.",
        Ware::Bier => "Aus dem Braukeller.",
        Ware::Wolle => "Von der Weide.",
        Ware::Eisen => "Aus dem Stollen oder vom Händler.",
        Ware::Werkzeug => "Aus der Schmiede. Ohne geht alles langsamer.",
        Ware::Waffen => "Aus der Schmiede, für die Wache.",
        Ware::Salz => "Vom Salzfuhrmann.",
        Ware::Tuch => "Von der Tuchhändlerin.",
        Ware::Wein => "Vom Markt. Ein Fass, ein Fest.",
        Ware::Kohle => "Aus dem Stollen. Brennt heiß.",
    };
    format!("{}\n{t}", w.name())
}
/// Picture, words, and whether it is bad news.
pub fn meldung(w: &Was) -> Option<(&'static str, String, String, bool)> {
    let s = crate::tafel::schluessel;
    let gut = |o, b: &str, t: String| Some((o, b.to_string(), t, false));
    let schlecht = |o, b: &str, t: String| Some((o, b.to_string(), t, true));
    match w {
        Was::Fertig(a) => gut("bau", &s(a.name()), format!("{} fertig", a.name())),
        Was::Zuzug(n, k) => gut("grund", "dach", format!("Familie {n} zieht ein ({k})")),
        Was::Wegzug(n) => schlecht("grund", "koffer", format!("Familie {n} ist fort")),
        Was::Koffer(n) => schlecht("grund", "koffer", format!("Familie {n} packt")),
        Was::Krank(n) => schlecht("grund", "krank", format!("{n} ist krank")),
        Was::Tot(n, t) => schlecht(
            "grund",
            "trauer",
            format!(
                "{n} ist {}",
                match t {
                    Tod::Hunger => "verhungert",
                    Tod::Kaelte => "erfroren",
                    Tod::Kampf => "gefallen",
                }
            ),
        ),
        Was::Mangel(x) => schlecht("ware", &s(x.name()), format!("{} fehlt", x.name())),
        Was::Bitte(n) => gut("knopf", "leute", format!("{n} wartet am Burgtor")),
        Was::Gehalten(n) => gut("grund", "wort", format!("{n} dankt dir")),
        Was::Gebrochen(n) => schlecht("grund", "wortbruch", format!("{n} ist enttäuscht")),
        Was::Rang(r) => gut(
            "rang",
            &s(r.name()),
            format!(
                "Auenwacht ist jetzt {}!",
                match *r {
                    regeln::wunsch::Rang::Stadt => "eine Stadt",
                    regeln::wunsch::Rang::Marktflecken => "ein Marktflecken",
                    regeln::wunsch::Rang::Dorf => "ein Dorf",
                    regeln::wunsch::Rang::Hofdorf => "ein Hofdorf",
                    regeln::wunsch::Rang::Weiler => "ein Weiler",
                }
            ),
        ),
        Was::Haendler(n) => gut("knopf", "markt", format!("{n} kommt")),
        Was::HaendlerWeg(_) => None,
        Was::Verkauf(x, n, t) => gut("ware", &s(x.name()), format!("−{n}  +{t} Taler")),
        Was::Ernte(x, n) => gut("ware", &s(x.name()), format!("{n} {} reif", x.name())),
        Was::Raeuber(n) => schlecht("knopf", "wache", format!("{n} Räuber!")),
        Was::Schleicher => schlecht("knopf", "dieb", "Der Hund knurrt. Da schleicht einer!".into()),
        Was::Diebstahl(x, n) => schlecht("ware", &s(x.name()), format!("{n} gestohlen")),
        Was::Erwischt(n, t) => gut("knopf", "dieb", format!("{n} rennt! +{t} Taler")),
        Was::Sieg(_) => gut("knopf", "wache", "Die Räuber sind weg".into()),
        Was::Gebiet(n) => gut("knopf", "karte", format!("{n} gehört dir")),
        Was::Aufgenommen(f, k) => gut("knopf", "leute", format!("{k} wohnt jetzt bei {f}")),
        Was::Schuerfer(n, true) => gut("knopf", "schuerfer", format!("{n} gefunden")),
        Was::Schuerfer(n, _) => gut("knopf", "schuerfer", format!("Überraschung: {n}")),
        Was::Fest => gut("knopf", "fest", "Heute wird gefeiert".into()),
        Was::Neu(a) => gut("bau", &s(a.name()), format!("Neu: {}", a.name())),
        Was::Verdorben(x, n) => schlecht("ware", &s(x.name()), format!("{n} verdorben")),
    }
}
/// What goes through somebody's head right now.
pub fn denkt(welt: &Welt, m: &Mensch) -> String {
    let w = |x: &[&'static str]| x[(m.id as usize * 7 + welt.tag() as usize) % x.len()].to_string();
    let h = welt.haushalt(m.haushalt);
    if m.krank {
        return w(&["Lass mich. Ich sterbe. Oder ich nies nur.", "Alles dreht sich. Das Dorf auch?"]);
    }
    if h.is_some_and(|h| h.hunger > 0.) {
        return w(&["Ich hab heute an einem Zaun geleckt. Er war nicht schlecht.", "Wenn die Schnecke noch mal vorbeikommt, ist sie dran."]);
    }
    if h.is_some_and(|h| h.kalt > 0.3) {
        return w(&["Ich spür meine Zehen nicht. Alle neun.", "Der Hund wärmt. Leider will er nicht mehr."]);
    }
    if m.wer == Wer::Kind {
        return w(&["Ich hab einen Frosch. Er heißt Vogt.", "Wer als Letzter am Brunnen ist, muss baden!", "Wenn ich groß bin, werd ich Räuber. Oder Bäcker."]);
    }
    match m.haltung {
        Haltung::Faellen => w(&["Erst ruf ich, dann fällt er. Meistens.", "Der Baum ist älter als ich. Noch."]),
        Haltung::Angeln => w(&["Pst.", "Der Große war so lang. Ungelogen. Fast."]),
        Haltung::Haemmern => w(&["Hält. Glaub ich.", "Krumm? Das ist Absicht."]),
        Haltung::Saegen => w(&["Hin. Her. Hin. Irgendwann ist es ein Brett.", "Neun Finger reichen."]),
        Haltung::Liegen => w(&["Chrrr.", "Noch fünf Minuten."]),
        Haltung::Fegen => w(&["Der Dreck kommt wieder. Ich auch.", "Wer fegt eigentlich beim Vogt?"]),
        Haltung::Schoepfen => w(&["Unten schwimmt was. Ich frag nicht.", "Der Eimer hat ein Loch. Seit Ostern."]),
        Haltung::Trauern => w(&["Er hat mir noch zwei Eier geschuldet.", "Ich erzähl ihm, was es Neues gibt. Viel ist es nicht."]),
        Haltung::Sicheln => w(&["Mein Rücken zählt mit.", "Das Korn ist reif. Ich bin es schon länger."]),
        Haltung::Kaufen => w(&["Was kostet das? Nein, was kostet es wirklich?", "Letzte Woche war es billiger. Und größer."]),
        Haltung::Kneten => w(&["Mehl in der Nase. Jeden Tag Mehl in der Nase.", "Der Teig ruht. Einer muss ja."]),
        Haltung::Tanzen => w(&["Mein Knie weiß noch nichts davon.", "Wer führt hier eigentlich?"]),
        Haltung::Reden => w(&["Und dann sagt sie zu mir... nein, das kann ich nicht laut sagen.", "Hast du gehört? Der Vogt hat wieder im Stall geschlafen."]),
        Haltung::Essen => w(&["Heiß! Heiß! Gut.", "Isst du das noch?"]),
        _ if m.traegt.is_some() => w(&["Schwer? Nein. Ich atme immer so.", "Wer hat das so weit weg gestellt?"]),
        _ => w(&["Morgen fang ich an.", "Schönes Wetter. Das macht mich misstrauisch.", "Irgendwas hab ich vergessen. War es der Ofen?", "Früher war mehr Schatten."]),
    }
}

/// How plenty bread, wood, ore and fish are in a valley, 0..1.
pub fn talgaben(tal: usize) -> [(Ware, f32); 4] {
    let [korn, holz, erz, fisch] = [[0.6, 0.65, 0.45, 0.9], [1., 0.35, 0.3, 0.6], [0.25, 0.95, 1., 0.35]][tal];
    [(Ware::Korn, korn), (Ware::Stamm, holz), (Ware::Eisen, erz), (Ware::Fisch, fisch)]
}
pub fn talspruch(tal: usize) -> &'static str {
    [
        "Von allem etwas. Wer noch nie ein Dorf hatte, fängt hier an.",
        "Brot, so weit man schaut. Nur woraus baut man die Scheune?",
        "Erz vor der Haustür. Satt wird davon allerdings keiner.",
    ][tal]
}
