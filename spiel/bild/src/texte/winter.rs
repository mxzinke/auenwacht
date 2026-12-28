//! What the winter asks and how it went. The rules know only signs and numbers, see winterlage.rs.
use regeln::Welt;
use regeln::winterlage::{Lage, Offen, Ration};

/// Heading, picture, and what is the matter.
pub fn winterlage(welt: &Welt, o: &Offen) -> String {
    let person = || o.mensch.and_then(|m| welt.wer(m)).map_or("Jemand", |m| m.name.as_str());
    let familie = || welt.haushalte.iter().find(|h| h.haus.is_some() && h.haus == o.haus).map_or("nebenan", |h| h.name.as_str());
    match o.lage {
        Lage::Schneelast => "Auf dem Dach liegt so viel nasser Schnee, dass die Balken schon knarren.".into(),
        Lage::Brunnen => "Der Brunnen ist zugefroren, und der Eimer kommt nicht mehr bis ans Wasser.".into(),
        Lage::Woelfe => "Heute Nacht sind Wölfe um die letzten Häuser gelaufen. Die Holzfäller möchten so nicht in den Wald gehen.".into(),
        Lage::Holz => "Das Brennholz reicht nicht mehr bis zum Frühling.".into(),
        Lage::Stube => "Zwei Familien wohnen gerade in einer Stube, und seit heute früh reden sie nicht mehr miteinander.".into(),
        Lage::Krank => format!("{} liegt krank im Bett, und im selben Haus schlafen noch andere.", person()),
        Lage::Nachbar => "Unser Essen reicht nicht bis zum Frühling. Im Nachbardorf ist die Scheune noch voll.".into(),
        Lage::Schneewege => "Zwischen den Häusern liegt der Schnee kniehoch, und alle kommen nur langsam voran.".into(),
        Lage::Maeuse => "Im Korn sind Mäuse. Die Säcke stehen zu dicht an der Wand.".into(),
        Lage::Kalt => format!("Familie {} hat kein Holz mehr, und ihr Ofen ist aus.", familie()),
        Lage::Winterarbeit => "Die Felder liegen unter dem Schnee, und auf dem Hof ist Zeit für andere Arbeit.".into(),
        Lage::Eisfang => "Der See trägt, und unter dem Eis stehen die Fische dicht beieinander.".into(),
        Lage::Lichtabend => "Es wird früh dunkel, und alle sitzen für sich allein in ihren Stuben.".into(),
        Lage::Glatteis => "Auf dem Platz ist es spiegelglatt. Heute früh sind schon zwei hingefallen.".into(),
        Lage::Frostkohl => "Der Frost kommt durch die Wand vom Lager, und der Kohl an der Außenseite wird schon glasig.".into(),
        Lage::Duenneis => "Die Kinder möchten auf den See, aber das Eis ist noch dünn.".into(),
        Lage::Russ => format!("Im Kamin von Familie {} sitzt zu viel Ruß, und der Rauch bleibt in der Stube.", familie()),
        Lage::Vieh => "Auf der Weide liegt der Schnee so hoch, dass die Tiere kein Gras mehr finden.".into(),
        Lage::Alte => format!("{} friert auch neben dem Ofen noch und steht kaum mehr auf.", person()),
    }
}
pub fn winterkopf(l: Lage) -> (&'static str, (&'static str, &'static str)) {
    match l {
        Lage::Schneelast => ("Schnee auf dem Dach", ("grund", "dach")),
        Lage::Brunnen => ("Eis im Brunnen", ("grund", "eiszapfen")),
        Lage::Woelfe => ("Wölfe am Waldrand", ("grund", "angst")),
        Lage::Holz => ("Zu wenig Brennholz", ("ware", "brennholz")),
        Lage::Stube => ("Streit in der Stube", ("grund", "zank")),
        Lage::Krank => ("Jemand ist krank", ("grund", "krank")),
        Lage::Nachbar => ("Das Essen wird knapp", ("grund", "hunger")),
        Lage::Schneewege => ("Tiefer Schnee", ("zeit", "winter")),
        Lage::Maeuse => ("Mäuse im Korn", ("ware", "korn")),
        Lage::Kalt => ("Ein kalter Ofen", ("grund", "kalt")),
        Lage::Winterarbeit => ("Zeit auf dem Bauernhof", ("bau", "bauernhof")),
        Lage::Eisfang => ("Fische unter dem Eis", ("ware", "fisch")),
        Lage::Lichtabend => ("Ein langer Abend", ("grund", "dunkel")),
        Lage::Glatteis => ("Glatteis auf dem Platz", ("grund", "eiszapfen")),
        Lage::Frostkohl => ("Frost im Kohl", ("ware", "kohl")),
        Lage::Duenneis => ("Dünnes Eis", ("grund", "angst")),
        Lage::Russ => ("Rauch in der Stube", ("grund", "warm")),
        Lage::Vieh => ("Hungrige Tiere", ("bau", "weide")),
        Lage::Alte => ("Kalte Hände", ("grund", "kalt")),
    }
}
/// What stands on the button, and what comes of it once it is done.
pub fn winterweg(l: Lage, k: u8) -> (&'static str, &'static str) {
    match (l, k) {
        (Lage::Schneelast, 0) => ("Schnee herunterschieben", "Der Schnee ist vom Dach, und die Balken haben gehalten."),
        (Lage::Schneelast, _) => ("Balken abstützen", "Das Dach ist abgestützt und hält jetzt bis zum Frühling."),
        (Lage::Brunnen, 0) => ("Ein Feuer daneben machen", "Neben dem Brunnen brennt ein Feuer, und es gibt wieder Wasser."),
        (Lage::Brunnen, _) => ("Das Eis aufhacken", "Das Eis ist aufgehackt, und alle können wieder Wasser holen."),
        (Lage::Woelfe, 0) => ("Feuer am Waldrand machen", "Am Waldrand brennt ein Feuer, und die Holzfäller gehen wieder hinaus."),
        (Lage::Woelfe, 1) => ("Die Wölfe vertreiben", "Drei Leute haben am Waldrand Lärm gemacht, und die Wölfe sind weitergezogen."),
        (Lage::Woelfe, _) => ("Heute nicht in den Wald", "Die Holzfäller bleiben bis morgen im Dorf."),
        (Lage::Holz, 0) => ("Bauholz verheizen", "Aus drei Stämmen ist Brennholz geworden. Auf der Baustelle fehlen sie jetzt."),
        (Lage::Holz, _) => ("Zusammen Reisig sammeln", "Die Leute haben im Schnee Reisig gesammelt und tragen es ins Lager."),
        (Lage::Stube, 0) => ("Ein Bier ausgeben", "Beim Bier haben sich die beiden Familien wieder vertragen."),
        (Lage::Stube, 1) => ("Mit beiden reden", "Die beiden Familien haben sich ausgesprochen. In der Stube ist es wieder ruhig."),
        (Lage::Stube, _) => ("Die Familien trennen", "Jede Familie heizt jetzt wieder ihre eigene Stube."),
        (Lage::Krank, 0) => ("Heiße Suppe bringen", "Die Suppe ist angekommen und hat gutgetan."),
        (Lage::Krank, _) => ("Den Bader holen", "Der Bader war da und hat geholfen."),
        (Lage::Nachbar, 0) => ("Kohl borgen", "Der Nachbar schickt morgen einen Wagen Kohl. Zum Jahrmarkt möchte er mehr zurückhaben."),
        (Lage::Nachbar, 1) => ("Heimlich Kohl holen", "Drei Leute haben beim Nachbarn heimlich Kohl geholt. Er hat ihre Spuren im Schnee gesehen."),
        (Lage::Nachbar, _) => ("Allein zurechtkommen", "Wir kommen ohne den Nachbarn aus."),
        (Lage::Schneewege, 0) => ("Die Wege freischaufeln", "Die Wege sind frei, bis es wieder schneit."),
        (Lage::Schneewege, _) => ("Die Kinder schippen lassen", "Die Kinder haben schmale Wege freigeschippt und einen großen Haufen gebaut."),
        (Lage::Maeuse, 0) => ("Die Säcke umräumen", "Die Säcke stehen jetzt frei, und die Mäuse kommen nicht mehr daran."),
        (Lage::Maeuse, _) => ("Angefressenes gleich kochen", "Aus dem angefressenen Korn gab es für alle einen dicken Brei."),
        (Lage::Kalt, 0) => ("Zu den Nachbarn ziehen", "Die Familie ist bei den Nachbarn untergekommen und sitzt wieder im Warmen."),
        (Lage::Kalt, _) => ("Einen Stamm klein hacken", "Vor dem Haus liegt frisch gehacktes Brennholz."),
        (Lage::Eisfang, 0) => ("Ein Netz unters Eis ziehen", "Das Netz ist wieder oben, und es war gut gefüllt."),
        (Lage::Eisfang, _) => ("Die Kinder angeln lassen", "Die Kinder haben am Eisloch geangelt und bringen ihre Fische nach Hause."),
        (Lage::Lichtabend, 0) => ("Auf ein Bier einladen", "Es war ein schöner Abend, und alle sind spät nach Hause gegangen."),
        (Lage::Lichtabend, 1) => ("Zusammen spinnen und nähen", "Aus der Wolle ist beim Erzählen ein warmes Tuch geworden."),
        (Lage::Lichtabend, _) => ("Früh schlafen gehen", "Heute gehen alle früh schlafen."),
        (Lage::Glatteis, 0) => ("Asche streuen", "Auf dem Platz liegt Asche, und niemand rutscht mehr aus."),
        (Lage::Glatteis, _) => ("Das Eis auftauen", "Neben dem Platz brennt ein Feuer, und das Eis ist weg."),
        (Lage::Frostkohl, 0) => ("In Stroh packen", "Der Kohl liegt jetzt in Stroh und bleibt frisch."),
        (Lage::Frostkohl, _) => ("Eine große Suppe kochen", "Aus dem angefrorenen Kohl gab es Suppe für das ganze Dorf."),
        (Lage::Duenneis, 0) => ("Jemanden mitschicken", "Einer hat den Kindern gezeigt, wo das Eis schon trägt."),
        (Lage::Duenneis, _) => ("Heute verbieten", "Die Kinder bleiben heute vom Eis weg und maulen ein wenig."),
        (Lage::Russ, 0) => ("Den Kamin fegen", "Der Kamin ist gefegt, und der Rauch zieht wieder ab."),
        (Lage::Russ, _) => ("Den Ofen klein halten", "Die Familie heizt heute nur wenig und lüftet zwischendurch."),
        (Lage::Vieh, 0) => ("Korn streuen", "Auf der Weide liegt Korn, und die Tiere sind satt."),
        (Lage::Vieh, _) => ("Das Gras freischaufeln", "Ein Stück Weide ist frei, und die Tiere fressen wieder."),
        (Lage::Alte, 0) => ("Eine Decke nähen", "Aus der Wolle ist eine dicke Decke geworden, und nun ist es im Bett warm."),
        (Lage::Alte, 1) => ("Brennholz bringen", "Vor dem Bett steht jetzt ein Korb Brennholz."),
        (Lage::Alte, _) => ("Gesellschaft leisten", "Beim Erzählen ist der Nachmittag schnell vergangen, und dabei wurde auch gelacht."),
        (Lage::Winterarbeit, 0) => ("Körbe flechten", "Die geflochtenen Körbe sind verkauft."),
        (Lage::Winterarbeit, 1) => ("Werkzeug richten", "Das Werkzeug im Dorf ist gerichtet und wieder scharf."),
        (Lage::Winterarbeit, _) => ("Reisig sammeln", "Vom Hof aus haben sie Reisig gesammelt und tragen es ins Lager."),
    }
}
/// Nobody was sent, or nobody got round to it.
pub fn winterstill(l: Lage) -> Option<&'static str> {
    Some(match l {
        Lage::Schneelast => "Der Schnee auf dem Dach ist liegen geblieben.",
        Lage::Brunnen => "Der Brunnen ist noch zugefroren, deshalb trinken die Leute geschmolzenen Schnee.",
        Lage::Woelfe => "Wegen der Wölfe bleiben die Holzfäller ein paar Stunden im Dorf.",
        Lage::Stube => "Die beiden Familien in der einen Stube reden noch immer nicht miteinander.",
        Lage::Krank => "Nach dem Krankenbett hat heute niemand gesehen.",
        Lage::Maeuse => "Die Mäuse sind noch im Korn.",
        Lage::Glatteis => "Auf dem glatten Platz ist wieder jemand hingefallen.",
        Lage::Frostkohl => "Ein Teil vom Kohl ist erfroren und nicht mehr zu gebrauchen.",
        Lage::Duenneis => "Die Kinder waren auf dem dünnen Eis, und eines hatte danach nasse Füße.",
        Lage::Russ => "In der Stube steht noch immer Rauch, und alle husten.",
        Lage::Vieh => "Die Tiere haben heute nicht genug zu fressen gefunden.",
        Lage::Alte => "Nach den Alten hat heute niemand gesehen.",
        Lage::Eisfang | Lage::Lichtabend | Lage::Holz | Lage::Nachbar | Lage::Schneewege | Lage::Kalt | Lage::Winterarbeit => return None,
    })
}
pub fn ration(r: Ration) -> (&'static str, &'static str) {
    match r {
        Ration::Voll => ("Satt", "Alle essen sich satt."),
        Ration::Knapp => ("Knapp", "Jeder bekommt drei Viertel. Das spart Essen, aber die Stimmung sinkt."),
        Ration::Not => ("Halb", "Jeder bekommt nur die Hälfte. Nach ein paar Tagen werden die Ersten krank."),
    }
}
pub const KINDER: (&str, &str) = ("Kinder zuerst warm", "Familien mit Kindern oder Kranken heizen wie immer. Alle anderen sparen Brennholz und haben es kühl.");
pub const ZUSAMMEN: (&str, &str) = ("Zusammenrücken", "Kleine Familien ziehen am Abend zu Nachbarn und teilen sich einen Ofen. Das spart Brennholz, aber es wird eng.");
pub const HALLE: (&str, &str) = ("Burghalle öffnen", "Wer keinen warmen Ofen hat, schläft in der Halle der Burg.");
