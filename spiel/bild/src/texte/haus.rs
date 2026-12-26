//! Words about houses: what they are for, why one cannot stand here, what happens when they go.
use super::*;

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
pub(super) fn bei(a: Art) -> String {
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
