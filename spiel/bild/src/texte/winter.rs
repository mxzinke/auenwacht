//! What the winter asks and how it went. The rules know only signs and numbers, see winterlage.rs.
use regeln::Welt;
use regeln::winterlage::{Lage, Offen, Ration};

/// Heading, picture, and what is the matter.
pub fn winterlage(welt: &Welt, o: &Offen) -> String {
    let person = || o.mensch.and_then(|m| welt.wer(m)).map_or("Jemand", |m| m.name.as_str());
    let familie = || welt.haushalte.iter().find(|h| h.haus.is_some() && h.haus == o.haus).map_or("nebenan", |h| h.name.as_str());
    match o.lage {
        Lage::Schneelast => "Auf dem Dach liegt so viel nasser Schnee, dass die Balken schon knarren.".into(),
        Lage::Brunnen => "Der Brunnen ist zugefroren. So oft wir den Eimer hinablassen, stößt er bloß aufs Eis.".into(),
        Lage::Woelfe => "Heut Nacht sind Wölfe um die letzten Häuser geschlichen. Die Holzfäller trauen sich so nicht in den Wald.".into(),
        Lage::Holz => "Das Brennholz reicht nicht mehr bis zum Frühling.".into(),
        Lage::Stube => "Zwei Familien teilen sich eine Stube, und seit heut früh reden sie kein Wort mehr miteinander.".into(),
        Lage::Krank => format!("{} liegt krank im Bett, und im selben Haus schlafen noch andere.", person()),
        Lage::Nachbar => "Unser Essen reicht nicht bis zum Frühling. Im Nachbardorf ist die Scheune noch voll.".into(),
        Lage::Schneewege => "Zwischen den Häusern waten wir bis zu den Knien im Schnee und kommen kaum voran.".into(),
        Lage::Maeuse => "Im Korn sind Mäuse. Die Säcke stehen zu dicht an der Wand.".into(),
        Lage::Kalt => format!("Familie {} hat kein Holz mehr, und ihr Ofen ist aus.", familie()),
        Lage::Winterarbeit => "Die Äcker liegen unterm Schnee. Auf dem Hof hätten die Leute Zeit für andere Arbeit.".into(),
        Lage::Eisfang => "Der See trägt, und unter dem Eis stehen die Fische dicht beieinander.".into(),
        Lage::Lichtabend => "Kaum wird’s dunkel, sitzt jede Familie für sich in der Stube. Da wird der Abend lang.".into(),
        Lage::Glatteis => "Auf dem Platz ist es spiegelglatt. Heute früh sind schon zwei hingefallen.".into(),
        Lage::Frostkohl => "Der Frost zieht durch die Wand vom Lager. Der Kohl, der dort liegt, wird schon glasig.".into(),
        Lage::Duenneis => "Die Kinder wollen aufs Eis, und dabei ist es noch so dünn.".into(),
        Lage::Russ => format!("Bei Familie {} ist der Kamin so voller Ruß, dass der Rauch in der Stube bleibt.", familie()),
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
        (Lage::Schneelast, _) => ("Balken abstützen", "Die Balken sind abgestützt. So hält das Dach bis zum Frühling."),
        (Lage::Brunnen, 0) => ("Ein Feuer daneben machen", "Am Brunnen brennt ein Feuer, und wir können wieder Wasser schöpfen."),
        (Lage::Brunnen, _) => ("Das Eis aufhacken", "Das Eis ist aufgehackt, und alle können wieder Wasser holen."),
        (Lage::Woelfe, 0) => ("Feuer am Waldrand machen", "Am Waldrand brennt ein Feuer, und die Holzfäller gehen wieder hinaus."),
        (Lage::Woelfe, 1) => ("Die Wölfe vertreiben", "Drei Leute haben am Waldrand Lärm gemacht, und die Wölfe sind weitergezogen."),
        (Lage::Woelfe, _) => ("Heute nicht in den Wald", "Die Holzfäller bleiben bis morgen im Dorf."),
        (Lage::Holz, 0) => ("Bauholz verheizen", "Drei Stämme haben wir zu Brennholz gehackt. Die fehlen uns jetzt beim Bauen."),
        (Lage::Holz, _) => ("Zusammen Reisig sammeln", "Die Leute haben im Schnee Reisig gesammelt und tragen es ins Lager."),
        (Lage::Stube, 0) => ("Ein Bier ausgeben", "Beim Bier haben sich die beiden Familien wieder vertragen."),
        (Lage::Stube, 1) => ("Mit beiden reden", "Die beiden Familien haben sich ausgesprochen. In der Stube ist es wieder ruhig."),
        (Lage::Stube, _) => ("Die Familien trennen", "Jede Familie heizt wieder ihre eigene Stube."),
        (Lage::Krank, 0) => ("Heiße Suppe bringen", "Die heiße Suppe hat gutgetan."),
        (Lage::Krank, _) => ("Den Bader holen", "Der Bader war da und hat geholfen."),
        (Lage::Nachbar, 0) => ("Kohl borgen", "Morgen schickt der Nachbar einen Wagen voll Kohl. Zum Jahrmarkt will er mehr zurück, als er uns leiht."),
        (Lage::Nachbar, 1) => ("Heimlich Kohl holen", "Drei Leute haben heimlich Kohl beim Nachbarn geholt, doch der hat ihre Spuren im Schnee gesehen."),
        (Lage::Nachbar, _) => ("Allein zurechtkommen", "Wir kommen ohne den Nachbarn aus."),
        (Lage::Schneewege, 0) => ("Die Wege freischaufeln", "Die Wege sind frei, bis es wieder schneit."),
        (Lage::Schneewege, _) => ("Die Kinder schippen lassen", "Die Kinder haben schmale Pfade freigeschaufelt und den Schnee zu einem großen Berg aufgetürmt."),
        (Lage::Maeuse, 0) => ("Die Säcke umräumen", "Die Säcke stehen nicht mehr an der Wand. So kommen die Mäuse nicht mehr ans Korn."),
        (Lage::Maeuse, _) => ("Angefressenes gleich kochen", "Aus dem angefressenen Korn gab es für alle einen dicken Brei."),
        (Lage::Kalt, 0) => ("Zu den Nachbarn ziehen", "Die Familie ist bei den Nachbarn untergekommen und sitzt wieder im Warmen."),
        (Lage::Kalt, _) => ("Einen Stamm klein hacken", "Vor dem Haus liegt frisch gehacktes Brennholz."),
        (Lage::Eisfang, 0) => ("Ein Netz unters Eis ziehen", "Als wir das Netz aus dem Eisloch zogen, war es voller Fische."),
        (Lage::Eisfang, _) => ("Die Kinder angeln lassen", "Die Kinder bringen stolz ihren Fang vom Eisloch heim."),
        (Lage::Lichtabend, 0) => ("Auf ein Bier einladen", "So gemütlich war’s beim Bier, dass alle erst spät heimgingen."),
        (Lage::Lichtabend, 1) => ("Zusammen spinnen und nähen", "Aus der Wolle ist beim Erzählen ein warmes Tuch geworden."),
        (Lage::Lichtabend, _) => ("Früh schlafen gehen", "Heute gehen alle früh schlafen."),
        (Lage::Glatteis, 0) => ("Asche streuen", "Auf dem Platz liegt Asche, und niemand rutscht mehr aus."),
        (Lage::Glatteis, _) => ("Das Eis auftauen", "Neben dem Platz brennt ein Feuer, und das Eis ist weg."),
        (Lage::Frostkohl, 0) => ("In Stroh packen", "In Stroh eingepackt hält sich der Kohl frisch."),
        (Lage::Frostkohl, _) => ("Eine große Suppe kochen", "Aus dem angefrorenen Kohl gab es Suppe für das ganze Dorf."),
        (Lage::Duenneis, 0) => ("Jemanden mitschicken", "Einer hat den Kindern gezeigt, wo das Eis schon trägt."),
        (Lage::Duenneis, _) => ("Heute verbieten", "Die Kinder schimpfen ein wenig, doch aufs Eis gehen sie heute nicht."),
        (Lage::Russ, 0) => ("Den Kamin fegen", "Der Kamin ist gefegt, und der Rauch zieht wieder ab."),
        (Lage::Russ, _) => ("Den Ofen klein halten", "Die Familie legt nur wenig Holz nach und lässt ab und zu frische Luft herein."),
        (Lage::Vieh, 0) => ("Korn streuen", "Auf der Weide liegt Korn, und die Tiere sind satt."),
        (Lage::Vieh, _) => ("Das Gras freischaufeln", "Ein Stück Weide ist frei, und die Tiere fressen wieder."),
        (Lage::Alte, 0) => ("Eine Decke nähen", "Aus der Wolle haben die Leute eine dicke Decke genäht. Darunter ist’s schön warm."),
        (Lage::Alte, 1) => ("Brennholz bringen", "Neben dem Bett steht ein Korb voll Brennholz."),
        (Lage::Alte, _) => ("Gesellschaft leisten", "Beim Erzählen und Lachen ist der Nachmittag im Nu vergangen."),
        (Lage::Winterarbeit, 0) => ("Körbe flechten", "Die Leute vom Hof haben ihre Körbe für sechs Taler verkauft."),
        (Lage::Winterarbeit, 1) => ("Werkzeug richten", "Auf dem Hof haben sie das Werkzeug fürs ganze Dorf ausgebessert und geschärft."),
        (Lage::Winterarbeit, _) => ("Reisig sammeln", "Die Leute vom Hof bringen das gesammelte Reisig ins Lager."),
    }
}
/// Nobody was sent, or nobody got round to it.
pub fn winterstill(l: Lage) -> Option<&'static str> {
    Some(match l {
        Lage::Schneelast => "Der Schnee auf dem Dach ist liegen geblieben.",
        Lage::Brunnen => "Der Brunnen ist noch zugefroren, deshalb trinken die Leute geschmolzenen Schnee.",
        Lage::Woelfe => "Wegen der Wölfe bleiben die Holzfäller ein paar Stunden im Dorf.",
        Lage::Stube => "Die beiden Familien in der einen Stube reden noch immer nicht miteinander.",
        Lage::Krank => "Heute ist niemand ans Krankenbett gekommen.",
        Lage::Maeuse => "Die Mäuse sind noch im Korn.",
        Lage::Glatteis => "Auf dem glatten Platz ist wieder jemand hingefallen.",
        Lage::Frostkohl => "Einen Teil vom Kohl hat der Frost verdorben.",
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
