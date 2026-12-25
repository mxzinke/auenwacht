//! All words of the game. Few, and with a wink where a person speaks.
use regeln::bauen::Lage;
use regeln::bauen::Nein;
use regeln::leute::{Haltung, Mensch, Wer};
use regeln::nacht::Klatsch;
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
        Forsthuette => "Für alles, was mit Holz zu tun hat.",
        Uferhaus => "Für alles, was aus dem Wasser kommt.",
        Bauernhof => "Daneben kommt der Acker. Später vielleicht ein Schaf.",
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
        Mauer => "Ein Ring ums Dorf. Erst aus Holz, dann aus Stein.",
        Eckturm => "Damit die Mauer weiß, wo sie abbiegt.",
        Tor => "Ein Loch in der Mauer, aber mit Absicht.",
        Weg => "Drück und zieh, wo es langgehen soll. Oder klick auf einen Pfad: Der weiß es schon.",
        Bergfried => "Ein Turm aus Stein. Räuber mögen keine Türme.",
        Palas => "Ein Saal, eine Kapelle und tiefe Keller.",
        Rundtuerme => "Zwei Türme links und rechts vom Tor.",
        Stadtburg => "Damit die Nachbarn etwas zum Reden haben.",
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
/// Wendelin's last entry.
pub fn ende(welt: &regeln::Welt) -> String {
    format!("Hier wohnt keiner mehr. Ich hab zweimal gerufen, dann hat mein eigenes Echo gekündigt. Das Essen, das Holz, der Winter: eins davon war zu spät dran. {} war ein gutes Dorf. Das nächste wird besser, wir wissen ja jetzt, wo die Fehler wohnen.", welt.ortsname())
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
        Forsthuette => {
            "Guten Morgen, Herrschaft! Ich bin Wendelin, der Vogt. Vier Häuser haben wir, einen Wald und ein Loch im Dach. Klick unten auf die Forsthütte!"
        }
        Holzfaeller => "Die Hütte steht. Fehlt noch jemand mit Axt. Klick auf die Hütte, dann auf den Holzfäller.",
        Saege => "Stämme haben wir. Bretter wären mir lieber, auf Stämmen schläft es sich krumm.",
        Uferhaus => "Schon wieder Kohl. Bitte, Herrschaft. Am Wasser gäbe es Fisch.",
        Fischer => "Ein Steg fehlt noch. Der Fischer sagt, vom Ufer aus lachen die Fische ihn aus.",
        Wohnhaus => "Meine Base will herziehen, mit Mann und Kindern. In meine Kammer kommen sie nicht. Bau ihnen ein Haus!",
        Berghuette => "Am Waldrand steht Fels. Mit einer Berghütte kämen wir an Steine. Sie laufen immerhin nicht weg.",
        Steinbruch => "Jetzt der Steinbruch, direkt an den Fels. Bitte nicht unter meine Füße.",
        Lager => "Das Lager wird voll. Gestern lag ein Fisch auf meinem Kopfkissen.",
        Bergfried | Palas | Rundtuerme | Stadtburg => "Die Steinmetze fragen, ob die Burg größer werden darf. Ich hab gesagt, ich frag mal.",
        Weg => "Wo sie laufen, stirbt das Gras. Klick auf so einen Pfad. Leuchtet er, klick noch mal, dann kommt Kies drauf.",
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
        Mauer => "Die spazieren hier rein wie in eine Taverne. Pfähle ums Dorf! Den Ring hab ich schon aufgemalt.",
        Eckturm => "Ein Turm an jeder Ecke. Sonst zieht es.",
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
        Backstube => "Riecht mal! Nichts. Seht ihr, genau das ist das Problem.",
        Schmiede => "Ich mach alles aus Eisen. Einmal hab ich einen Löffel gemacht. Es war ein Hufeisen, aber die Suppe hat gehalten.",
        Foerster => "Ich hab dem Ahorn versprochen, dass er Enkel kriegt.",
        Marktplatz => "Ich kann feilschen! Neulich hab ich meine Kuh verkauft und zurückgekauft. Fast ohne Verlust.",
        Karrenschuppen => "Mein Rücken macht Geräusche. Er will einen Karren, sagt er.",
        Taverne => "Ich kann acht Krüge auf einmal tragen. Vier davon kommen an.",
        Braukeller => "Ich trinke nicht, ich probiere. Den ganzen Tag. Gebt mir einen Keller!",
        Vorposten => "Drüben wohnt keiner. Da widerspricht mir auch keiner. Lasst mich hin!",
        Wachturm => "Heut Nacht stand einer vor meinem Fenster. Es war mein Schatten. Aber was, wenn nicht?",
        Mauer => "Bei mir ist eingebrochen worden. Gestohlen haben sie nichts, aber aufgeräumt! Ich will Pfähle. Mit Spitzen.",
        Tor => "Ich steh gern irgendwo und frag, wer da ist. Dafür bräuchte ich ein Tor.",
        Salzerei => "Der Fisch von gestern hat mich heut gegrüßt. Wir sollten ihn einsalzen.",
        Keller => "Meine Milch steht jetzt von allein. Wir brauchen es kühler.",
        Weide => "Ich hatte schon einen Namen für jedes Schaf. Jetzt fehlen nur die Schafe.",
        Ochsenstall => "Er heißt Gustav, wiegt so viel wie die Kapelle und sucht Arbeit.",
        Gaestekammer => "Der Händler hat letztes Mal bei mir geschlafen. In mir auch fast, so eng war es.",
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
/// The first one stands where nothing fits beside it.
pub fn kein_anbau(a: Art, an: Art) -> String {
    format!("{}: Hier ist kein Platz mehr. Bau woanders, erst {}, dann {}.", a.name(), an.name(), a.name())
}
/// Nobody here makes it: the dealer brings it on his next day.
pub fn bestelle(w: Ware, g: regeln::markt::Gast, tage: u32) -> String {
    let wann = in_tagen(tage);
    format!("{} kommt {wann} und bringt {}, wenn wir es bestellen. Angeschrieben wird nicht. Ich hab gefragt.", g.name(), w.name())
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
/// How a site gets on, in the words of the steward: what is really the matter there, and not twice the same.
pub fn baustelle(welt: &Welt, art: Option<Art>) -> Option<String> {
    let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss && !b.art.reihe() && art.is_none_or(|a| a == b.art))?;
    let n = b.art.name();
    let nr = b.id as u64 + welt.tag() as u64;
    let fehlt = b.posten().iter().map(|&(w, _)| (w, b.fehlt(w))).find(|x| x.1 > 0);
    let (w, k) = fehlt.unwrap_or((Ware::Stamm, 0));
    let nacht = !welt.arbeitszeit();
    let t = if fehlt.is_some() && welt.bestand(w) == 0 {
        fassung(
            nr,
            &[
                "{n}: {k} mal {w} zu wenig, und das Lager ist leer. Ich hab sogar unter meinem Bett nachgesehen.",
                "{n} braucht noch {k} mal {w}. Wir haben keins. Ich hab es zweimal gezählt, es blieb bei keins.",
                "{k} mal {w} für {n}, und nirgends liegt was. Wer hat das gebaut, bevor er gezählt hat? Ach so.",
                "Ohne {w} wird das nichts mit {n}. Es fehlen {k}. Ich könnte mein Bett spenden. Tu ich aber nicht.",
            ],
        )
    } else if nacht {
        fassung(nr, &["{n}: Da schläft jetzt alles, sogar der Hammer. Morgen geht es weiter.", "{n} muss warten, bis es hell ist. Im Dunkeln haben sie letztes Mal eine Tür ins Dach gebaut."])
    } else if fehlt.is_some() && welt.kommt(b.id, w) > 0 {
        fassung(
            nr,
            &[
                "{n}: Es fehlen noch {k} mal {w}. Einer ist schon unterwegs und schnauft.",
                "{w} für {n} ist unterwegs. Der Träger hat nur kurz jemanden getroffen. Und dann noch jemanden.",
                "Noch {k} mal {w}, dann hat {n} alles beisammen. Aus dem Weg, da kommt schon was!",
                "{n} kriegt gerade {w}. Ich trag ja nicht mit. Einer muss gucken.",
            ],
        )
    } else if fehlt.is_some() && !welt.dorf().any(|m| m.tauglich() && m.arbeit.is_none()) {
        fassung(
            nr,
            &[
                "{n}: {w} läge bereit, aber alle haben schon was zu tun. Oder sie tun so.",
                "Für {n} hat keiner eine Hand frei. Nimm irgendwo jemanden weg, dann trägt er.",
                "{n} wartet auf Träger. Ich würde ja, aber ich hab ein Amt.",
            ],
        )
    } else if fehlt.is_some() {
        fassung(
            nr,
            &[
                "{n}: Noch {k} mal {w}. Es liegt im Lager, jetzt muss es nur noch laufen lernen.",
                "{n} braucht noch {k} mal {w}. Vorrat ist da, der Nächste mit freien Händen bringt es.",
                "Noch {k} mal {w} für {n}. Ich hab es laut gerufen. Einer hat genickt.",
            ],
        )
    } else {
        fassung(
            nr,
            &[
                "{n}: Sie hämmern schon. {p} von 100 Teilen sitzen. Ich hab gezählt, dann hab ich geschlafen.",
                "{n} wird was. {p} von 100. Der Rest ist noch Haufen.",
                "Bei {n} fehlt kein Holz mehr, nur noch Fleiß. {p} von 100 haben wir.",
                "{n} steht zu {p} von 100. Einer hat sich auf den Daumen gehauen, es geht also voran.",
            ],
        )
    };
    Some(t.replace("{n}", n).replace("{w}", w.name()).replace("{k}", &k.to_string()).replace("{p}", &((b.fortschritt * 100.) as i32).to_string()))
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
        None => format!("Lehnt sich an „{n}“ an. Das fehlt noch"),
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
    let (n, nr) = (b.art.name(), id as u64 + welt.tag() as u64);
    if let Some(h) = welt.haushalte.iter().find(|h| h.haus == Some(id)) {
        return fassung(
            nr,
            &[
                "Da wohnt Familie {f}. Noch ein Klick, und du sagst es ihnen. Ich sag so was nicht.",
                "Familie {f} hat da gerade Suppe auf dem Herd. Wirklich? Dann klick noch mal.",
                "{f} zahlt nie, singt laut und wohnt genau da. Noch ein Klick, und es ist vorbei mit dem Dach.",
            ],
        )
        .replace("{f}", &h.name);
    }
    if f.haende > 0 {
        return fassung(
            nr,
            &["{n}: Da arbeitet jemand! Zumindest sieht es so aus. Noch ein Klick, wenn es sein muss.", "Wenn {n} fällt, steht einer mehr bei mir herum. Klick noch mal, wenn du das aushältst.", "{n} abreißen? Ich frag nur, weil da noch einer drin ist. Noch ein Klick."],
        )
        .replace("{n}", n);
    }
    fassung(nr, &["{n} ist nicht leer. Das müssen wir alles tragen. Wir heißt nicht ich. Noch ein Klick.", "Da liegen noch Sachen drin. Gute Sachen. Klick noch mal, wenn es dir ernst ist."]).replace("{n}", n)
}
/// The axe has been ordered, or called back.
pub fn abriss(welt: &Welt, id: u32, bleibt: bool) -> String {
    let n = welt.bau(id).map_or("", |b| b.art.name());
    let nr = id as u64 + (welt.zeit / 7.) as u64;
    let w: &[&str] = if bleibt {
        &["{n} bleibt. Hab ich mir gleich gedacht. Die Axt lag auch noch gar nicht da.", "Doch nicht? Gut. Ich hatte es noch keinem gesagt. Nur der Bäckerin. Also allen.", "Alle wieder rein, war nur ein Scherz! Sie lachen nicht."]
    } else {
        &["Also gut, {n} kommt weg. Ich zähl langsam. Falls du es dir überlegst.", "{n}, letzte Worte? Keine. Sie holen schon die Äxte. Sie suchen sie noch.", "Weg damit. Zwei von drei Brettern retten wir, das dritte war schon immer beleidigt."]
    };
    fassung(nr, w).replace("{n}", n)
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
        Nein::Ausverkauft => &["So viel hat er nicht dabei", "Der Wagen ist leer"],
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
        (Handel, false) => "Davon hat er schon einiges",
        (Gesucht, _) => "Das braucht er dringend",
        (Weg, true) => "Schnee auf der langen Straße",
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
        Kornhaendler => ["Schlechte Zeiten. Für mich. Immer.", "Letztes Jahr war das Korn besser. Sag ich jedes Jahr.", "Ich verdien daran nichts. Frag meine drei Häuser."],
    };
    w[(tag / 4) as usize % 3]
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
        Lage::Roden => "Erst roden, dann bauen",
        Lage::Waechst => "Wächst von allein",
        Lage::Winterruhe => "Wartet auf die Saatzeit",
        Lage::Ruht | Lage::Bewohnt => "",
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
        Lage::Winterruhe => "Gesät wird im Frühling und im Herbst",
        l => lage(l),
    }
}
/// What the place has become.
pub fn rangwort(r: regeln::wunsch::Rang) -> &'static str {
    use regeln::wunsch::Rang::*;
    match r {
        Stadt => "eine Stadt",
        Marktflecken => "ein Marktflecken",
        Dorf => "ein Dorf",
        Hofdorf => "ein Hofdorf",
        Weiler => "ein Weiler",
    }
}
/// Names for whoever cannot decide.
pub const ORTE: [&str; 24] = [
    "Hinterpfütz", "Oberlurch", "Klein Matsch", "Bad Gurgel", "Rübenau", "Krähwinkel", "Dreckenfurt", "Unterholz", "Schnarchbach", "Hühnerwalde", "Moosbüttel", "Kaltfuß", "Bröseln am Bach",
    "Zankhausen", "Ochsenrülps", "Groß Schweigen", "Pfannenstiel", "Wackelstein", "Ziegenruh", "Humpeln", "Suppengrün", "Birkenknie", "Nasenbach", "Letztes Bier",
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
        Grund::Dank => "Du hast geholfen",
        Grund::Groll => "Nimmt dir etwas übel",
        Grund::Matsch => "Matsch vor der Tür",
        Grund::Strasse => "Trockene Füße",
    }
}
pub const KIES: &str = "Trockene Schuhe für wenig Stein. Knirscht, wenn der Dieb kommt.";
pub const PFLASTER: &str = "Hier rollt der Karren von allein. Fast. Der Regen läuft ab und der Vogt rutscht aus.";
pub const HAUPTSTRASSE: &str = "Die Hauptstraße: vom Burgtor über den Markt zu Lager und Hafen. Händler verlangen dann weniger";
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
pub fn bittet(a: Anliegen, nr: u32) -> &'static str {
    let w = |x: &[&'static str]| x[nr as usize % x.len()];
    match a {
        Anliegen::Dach => w(&[
            "In der Halle schnarcht einer wie ein Ochse. Ein Haus, bitte.",
            "Ein Haus, oder wir ziehen zu meiner Schwiegermutter. Das wollen wir alle nicht.",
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
        Anliegen::Weg => w(&[
            "Schau dir meine Schuhe an. Das Braune ist kein Leder.",
            "Vor unserer Tür steckt seit gestern ein Schuh. Und der gehört mir.",
            "Meine Schwiegermutter ist im Matsch stecken geblieben. Zwei Tage. Schön war es, aber jetzt braucht es einen Weg.",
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
            [format!("{} kommt {wann} und sucht {w}. Der hat schon geweint deswegen.", g.name()), format!("{w}! {} träumt davon, sagt sein Ochse. Er kommt {wann}.", g.name())]
                [nr % 2]
                .clone()
        }
        Klatsch::Raeuber(..) => {
            ["Im Wald brennt Licht. Und es riecht nach Füßen. Nach vielen Füßen.", "Einer hat mich nach dem Weg gefragt. Er hatte einen leeren Sack und ein volles Messer."][nr % 2]
                .into()
        }
        Klatsch::Dieb => {
            ["Einer hat heut zwei Stunden unser Lager angeschaut. So schön ist es nicht.", "Heute Nacht schleicht wer. Wer ihn sieht, schreit. Ich nicht, ich bin heiser."][nr % 2]
                .into()
        }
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
pub fn meldung(w: &Was, ort: &str) -> Option<(&'static str, String, String, bool)> {
    let s = crate::tafel::schluessel;
    let gut = |o, b: &str, t: String| Some((o, b.to_string(), t, false));
    let schlecht = |o, b: &str, t: String| Some((o, b.to_string(), t, true));
    match w {
        Was::Fertig(a) => gut("bau", &s(a.name()), format!("{} fertig", a.name())),
        Was::Zuzug(n, k) => gut("grund", "dach", format!("Familie {n} zieht ein ({k})")),
        Was::Umzug(n) => gut("grund", "dach", format!("{n}: raus aus der Halle")),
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
        Was::Bitte(n) => gut("knopf", "wunsch", format!("{n} wartet am Burgtor")),
        Was::Gehalten(n) => gut("grund", "wort", format!("{n} dankt dir")),
        Was::Gebrochen(n) => schlecht("grund", "wortbruch", format!("{n} ist enttäuscht")),
        Was::Rang(r) => gut(
            "rang",
            &s(r.name()),
            format!("{ort} ist jetzt {}!", rangwort(*r)),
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
        Was::Vorfall(s, n) => gut("knopf", if matches!(s, Sache::Verlaufen | Sache::Nachtsuche) { "suche" } else { "anliegen" }, anlass(*s, n)),
        Was::Ausgang(s, n, k) => ausgang(*s, n, *k),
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
        Was::Abgezogen(n) => gut("knopf", "wache", format!("{n} Räuber geben auf")),
        Was::Geliefert(x, n, t) => gut("ware", &s(x.name()), format!("+{n}  −{t} Taler")),
    }
}
/// The slip that says somebody has a story.
fn anlass(s: Sache, n: &str) -> String {
    match s {
        Sache::Verlaufen => format!("Wo ist {n}?"),
        Sache::Fremder(_) => "Ein Fremder am Tor".into(),
        Sache::Nachbar => "Ein Bote am Tor".into(),
        Sache::Fund => format!("{n} hat etwas ausgegraben"),
        Sache::Wette => format!("{n} gibt an"),
        Sache::Hochzeit => format!("{n}!"),
        Sache::Nickerchen => format!("{n} ist sehr still"),
        Sache::Schlafwandler => "Da läuft einer im Hemd".into(),
        Sache::Nachtsuche => "Da geht ein Licht umher".into(),
        Sache::Lagerfeuer => format!("{n} hat ein Feuer an"),
        Sache::Morgenplan => format!("{n} plant morgen"),
        Sache::Nachtwache => "Die Wache fragt, wohin".into(),
        Sache::Zecher => format!("{n} singt"),
        Sache::Raschelt => "Im Lager raschelt es".into(),
        Sache::Fruehauf => format!("{n} ist schon wach"),
        Sache::Hahn => "Streit um einen Hahn".into(),
        Sache::Einkauf => format!("{n} schreibt einen Zettel"),
        Sache::Herold => format!("{n} schickt einen Boten"),
    }
}
fn ausgang(s: Sache, n: &str, k: i32) -> Option<(&'static str, String, String, bool)> {
    let taler = |t: String| Some(("ware", "taler".to_string(), t, false));
    let gut = |t: String| Some(("grund", "wort".to_string(), t, false));
    let na_ja = |t: String| Some(("grund", "wortbruch".to_string(), t, true));
    match (s, k) {
        (Sache::Verlaufen, 1) => gut(format!("{n} ist wieder da")),
        (Sache::Verlaufen, _) => na_ja(format!("{n} kam allein heim und schmollt")),
        (Sache::Fremder(Fremd::Gauner), 2) => gut("Der hatte einen sehr leeren Sack".into()),
        (Sache::Fremder(Fremd::Soldat), 1) => gut("Humpel bleibt für immer".into()),
        (Sache::Fremder(Fremd::Pilger), 2) => Some(("knopf", "schuerfer".into(), "Der Fels sah wirklich komisch aus".into(), false)),
        (Sache::Fremder(_), 1) => gut(format!("{n} bleibt über Nacht")),
        (Sache::Fremder(_), _) => None,
        (Sache::Nachbar, 1) => gut("Der Nachbar will sich erinnern".into()),
        (Sache::Nachbar, _) => na_ja("Der Bote geht. Er seufzt sehr laut.".into()),
        (Sache::Fund, 0) => gut(format!("{n} zählt zum dritten Mal")),
        (Sache::Fund, t) => taler(format!("+{t} Taler")),
        (Sache::Wette, _) if n.is_empty() => taler("Unentschieden. Beide sagen, sie waren besser.".into()),
        (Sache::Wette, 0) => na_ja(format!("{n} gewinnt. Dein Einsatz ist weg.")),
        (Sache::Wette, t) => taler(format!("{n} gewinnt! +{t} Taler")),
        (Sache::Hochzeit, _) => gut(format!("{n} sind ein Paar")),
        (Sache::Nickerchen, _) => gut(format!("{n} ist jetzt wach. Und nass.")),
        (Sache::Schlafwandler, 1) => gut(format!("{n} liegt wieder im Bett")),
        (Sache::Schlafwandler, 0) => na_ja(format!("{n} ist im Freien aufgewacht. Mit einem Huhn.")),
        (Sache::Schlafwandler, t) => taler(format!("{n} ist auf {} Talern aufgewacht", -t)),
        (Sache::Nachtsuche, 1) => gut("Die Zähne sind wieder da. Sie lagen im Bier.".into()),
        (Sache::Nachtsuche, 2) => gut("Der Ring war am Finger".into()),
        (Sache::Nachtsuche, 3) => gut("Die Ziege stand die ganze Zeit dahinter".into()),
        (Sache::Nachtsuche, _) => na_ja(format!("{n} geht murmelnd ins Bett")),
        (Sache::Lagerfeuer, 0) => gut("Feuer aus. Der Bär kam gar nicht mehr vor.".into()),
        (Sache::Lagerfeuer, _) => gut("Schön war es. Morgen schlafen sie länger.".into()),
        (Sache::Morgenplan, k) => {
            let (w, t) = [("stamm", "Morgen zuerst: Holz"), ("fisch", "Morgen zuerst: Essen"), ("bretter", "Morgen zuerst: Bauen")][k as usize % 3];
            Some(("ware", w.into(), t.into(), false))
        }
        (Sache::Nachtwache, k) => Some(("knopf", "wache".into(), ["Die Wache steht am Lager", "Die Wache steht an der Straße", "Die Wache geht ihre Runde"][k as usize % 3].into(), false)),
        (Sache::Zecher, 0) => gut(format!("{n} ist zu Hause. Es war das dritte Haus.")),
        (Sache::Zecher, 1) => na_ja(format!("{n} hat fertig gesungen. Drei Häuser sind wach.")),
        (Sache::Zecher, _) => gut(format!("{n} ist nüchtern. Und nass.")),
        (Sache::Raschelt, 1) => gut("Ein Marder! Er war schneller, das Essen ist noch da.".into()),
        (Sache::Raschelt, 2) => gut("Ein Igel. Er wollte auch nur schlafen.".into()),
        (Sache::Raschelt, 3) => gut("Der Wind. Er hat sich nicht entschuldigt.".into()),
        (Sache::Raschelt, 0) => None,
        (Sache::Raschelt, k) => na_ja(format!("Das war ein Marder. −{} Essen", -k)),
        (Sache::Fruehauf, _) => gut(format!("{n} liegt wieder")),
        (Sache::Herold, 0) => na_ja(format!("{n} fragt jetzt woanders")),
        (Sache::Herold, 2) => gut(format!("{n} zahlt mehr. Er weint dabei.")),
        (Sache::Herold, 3) => na_ja(format!("{n} nennt uns Krämer")),
        (Sache::Herold, _) => gut(format!("{n} hat unser Wort")),
        (Sache::Einkauf, k) => match Ware::ALLE.get(k as usize) {
            Some(w) => Some(("ware", crate::tafel::schluessel(w.name()), format!("{} steht auf dem Zettel", w.name()), false)),
            None => gut(format!("{n} hat umsonst schreiben gelernt")),
        },
        (Sache::Hahn, 0) => gut("Der Hahn ist jetzt Suppe".into()),
        (Sache::Hahn, 1) => na_ja("Der Hahn bleibt. Der Nachbar kauft Wachs.".into()),
        (Sache::Hahn, _) => gut("Der Hahn wohnt jetzt beim Vogt".into()),
    }
}
/// What the one with the story says. The second one has words of their own.
pub fn erzaehlt(welt: &Welt, v: &Vorfall, zweiter: bool) -> String {
    let nr = v.id as usize;
    let w = |x: &[&str]| x[nr % x.len()].to_string();
    let anderer = v.zweiter.and_then(|z| welt.wer(z)).map_or("Der da".to_string(), |m| m.name.clone());
    match v.was {
        Sache::Verlaufen if zweiter => {
            w(&["Ich hab mich nicht verlaufen. Das Dorf ist weg.", "Ein Eichhörnchen hat gesagt, hier geht es lang.", "Ich wein gar nicht. Das ist Tau."])
        }
        Sache::Verlaufen => {
            let n = &v.name;
            [
                format!("{n} ist weg! Eben hat {n} noch den Hund gewaschen."),
                format!("Hast du {n} gesehen? So groß, laut und klebrig."),
                format!("{n} wollte nur kurz einen Bären streicheln. Wir haben doch gar keinen Bären!"),
            ][nr % 3]
                .clone()
        }
        Sache::Fremder(Fremd::Spielmann) => {
            w(&["Ich spiele für ein Bett. Im letzten Dorf gab es das Bett, damit ich aufhöre.", "Ich kann vierzig Lieder. Dreißig davon sind über meine Füße."])
        }
        Sache::Fremder(Fremd::Bader) => {
            w(&["Zähne, Warzen, Fieber! Zwei von drei heile ich. Meist dieselben zwei.", "Wer ist krank? Nicht weglaufen! Ich seh doch, dass du humpelst."])
        }
        Sache::Fremder(Fremd::Soldat) => w(&[
            "Zwanzig Jahre Krieg, und keiner hat mir gesagt, worum es ging. Kann ich hier bleiben?",
            "Ich kann marschieren, graben und schweigen. Das Schweigen fällt mir schwer.",
        ]),
        Sache::Fremder(Fremd::Pilger) => {
            w(&["Ich war in Rom. Es war zu. Dafür hab ich unterwegs einen komischen Fels gesehen.", "Ich lauf seit zwei Jahren. Meine Schuhe sind schon da."])
        }
        Sache::Fremder(Fremd::Gauner) => {
            w(&["Ein Bett für die Nacht? Ich heiße ... Moment ... Hans. Wo steht denn das Lager? Nur so.", "Schönes Dorf. Schläft die Wache fest? Ich frag für einen Freund."])
        }
        Sache::Herold => welt.herren.angebot.as_ref().map_or(String::new(), |a| herrenwunsch(welt, a)),
        Sache::Nachbar => {
            let (x, n) = v.ware.unwrap_or((Ware::Brennholz, 6));
            [
                format!("Mein Herr hat kein {} mehr. Er sagt, es sei Absicht. Habt ihr {n}?", x.name()),
                format!("Wir bräuchten {n} {}. Mein Herr weint nicht, das ist der Rauch.", x.name()),
            ][nr % 2]
                .clone()
        }
        Sache::Fund => w(&[
            "Ich grab nach Rüben, und was kommt raus? Ein Topf voll Münzen. Die Rübe wär mir lieber gewesen.",
            "Da liegt Geld. In der Erde. Wer pflanzt denn so was?",
            "Klonk hat es gemacht. Erst dachte ich, das ist mein Knie.",
        ]),
        Sache::Wette if zweiter => "Ich red nicht. Ich gewinne.".into(),
        Sache::Wette => [
            format!("{anderer} sagt, ich wär langsam. Dabei verliert {anderer} sogar gegen den eigenen Schatten."),
            format!("Bis heut Abend schaff ich mehr als {anderer}. Mit einer Hand. Gut, mit zwei."),
        ][nr % 2]
            .clone(),
        Sache::Hochzeit if zweiter => "Ich hab ja gesagt. Dann hab ich gefragt, wozu.".into(),
        Sache::Hochzeit => [format!("Wir wollen heiraten! {anderer} weiß es auch schon."), format!("{anderer} hat mir den letzten Fisch gegeben. Das ist Liebe.")][nr % 2].clone(),
        Sache::Nickerchen => w(&[
            "Chrrr ... fünf Bretter ... chrrr ... sechs Bretter ... das sechste ist der Vogt ...",
            "Chrrr ... nein, Mutter ... ich steh schon ... chrrr ...",
            "Ich schlaf nicht. Ich prüf von innen, ob die Augen zu sind. Chrrr.",
        ]),
        Sache::Schlafwandler => {
            w(&["Ich bin ein Huhn. Alle Hühner müssen jetzt baden.", "Wer hat das Schwein auf den Turm gelassen? ... Schönes Schwein.", "Psst. Der Mond ist mir etwas schuldig."])
        }
        Sache::Nachtsuche => [
            "Huuu! Ach, du bist es. Ich such meine Zähne. Vorhin hab ich hier noch gelacht.",
            "Mein Ring ist weg. Wenn die daheim das merkt, schlaf ich bei den Hühnern.",
            "Meine Ziege ist fort. Sie heißt Wolf. Rufen ist deshalb schwierig.",
        ][v.zahl as usize % 3]
            .into(),
        Sache::Lagerfeuer => w(&[
            "Und dann stand der Bär vor mir. Also hinter mir. Er hat gegähnt. Soll ich weitererzählen?",
            "Es war einmal ein Vogt, der war fleißig. Doch, doch, das ist ein Märchen. Noch ein Scheit?",
            "Mein Großvater hat hier mal einen Wolf vertrieben. Mit Singen. Soll ich vorsingen?",
            "Der Mann ohne Kopf! Woran man ihn erkennt? Er grüßt nie. Bleiben wir noch?",
        ]),
        Sache::Morgenplan => w(&[
            "Ich kann nicht schlafen, ohne zu wissen, was morgen dran ist. Was denn?",
            "Morgen früh steh ich vor denen allen und muss was sagen. Was sag ich?",
            "Einer hat Holz gerufen, einer Fisch, einer Mama. Was machen wir morgen zuerst?",
        ]),
        Sache::Nachtwache => w(&[
            "Wohin heute Nacht? Letztes Mal haben wir uns gegenseitig bewacht.",
            "Meine Laterne reicht für eine Stelle. Welche?",
            "Wo sollen wir stehen? Im Bett war kein Vorschlag, ich frag nur.",
        ]),
        Sache::Zecher => w(&[
            "Oooh, die Gerda, die hat Waaaden ... Kennst du das? Es hat neun Strophen!",
            "Ich bin gar nicht laut. Die Nacht ist so leise. Laaaa!",
            "Das nächste Lied ist für meine Frau. Die da am Fenster. Mit dem Schuh in der Hand.",
        ]),
        Sache::Raschelt => w(&[
            "Pst! Hörst du das? Im Lager kaut was. Und ich bin es nicht.",
            "Da war was am Lager. Es hat geraschelt und dann so getan, als wär nichts.",
            "Entweder haben wir Mäuse mit Stiefeln, oder da ist einer.",
        ]),
        Sache::Fruehauf => w(&[
            "Ich lieg seit zwei Stunden wach und denk an Arbeit. Kann ich anfangen?",
            "Der Mond ist hell, der Rücken geht grad. Das gibt es nur einmal im Jahr. Darf ich?",
            "Wenn ich jetzt anfang, bin ich mittags fertig. Und abends tot. Soll ich?",
        ]),
        Sache::Einkauf => w(&[
            "Morgen kommt der Markt. Ich schreib auf, was fehlt. Ich kann nur ein Wort, welches nehmen wir?",
            "Letztes Mal hab ich alles vergessen und einen Hut gekauft. Was brauchen wir morgen?",
            "Der Bote reitet gleich los. Was soll morgen auf den Wagen?",
        ]),
        Sache::Hahn => {
            [
                format!("Der Hahn von {anderer} kräht seit drei. Einer von uns muss gehen. Der Hahn oder ich!"),
                format!("Drei Uhr! Kikeriki! Ich hab {anderer} geweckt, damit es gerecht ist."),
                format!("{anderer} sagt, der Hahn meint es nicht so. Ich schon."),
            ][nr % 3]
                .clone()
        }
    }
}
/// What a lord wants and why. Every reason fits what is asked for.
pub fn herrenwunsch(welt: &Welt, a: &regeln::herren::Auftrag) -> String {
    use regeln::herren::Ziel;
    let g = a.grund as usize % 3;
    let tage = a.bis.saturating_sub(a.seit);
    let t = match a.ziel {
        Ziel::Waren(w, _) => match w {
            Ware::Bretter | Ware::Stein | Ware::Stamm => {
                ["{h} hat eine neue Brücke gebaut. Quer zum Fluss wäre besser gewesen. {n} mal {w} für den zweiten Versuch!", "Der Kapelle von {h} fehlt das Dach. Der Wind hat es, und er gibt es nicht her. {n} mal {w}!", "{h} baut einen Turm. Höher als eurer, sagt er. Dafür braucht er {n} mal {w}. Von euch."][g]
            }
            Ware::Brennholz => ["{h} heizt zu wenig, hat der Arzt gesagt. Dann hat er sich eine Decke genommen. {n} mal {w}, bitte!", "Im Schloss von {h} friert die Suppe fest. {n} mal {w}, und wir reden wieder mit warmem Mund.", "{h} hat seine Möbel verheizt. Zuletzt den Stuhl, auf dem er saß. {n} mal {w}!"][g],
            Ware::Werkzeug => ["{h} hat allen Schaufeln versprochen und keine Schaufeln. {n} mal {w}!", "Bei {h} graben sie mit Löffeln. Seit dem Frühling. {n} mal {w}, schnell!", "Der Schmied von {h} hat geheiratet und arbeitet nicht mehr. {n} mal {w}!"][g],
            Ware::Bier => ["{h} feiert Taufe. Das Kind trinkt Milch, die Gäste nicht. {n} mal {w}!", "Drei Vettern von {h} kommen zu Besuch. Sie bleiben, bis das Fass leer ist. {n} mal {w}, dann geht es schneller.", "Der Keller von {h} stand unter Wasser. Jetzt steht das Wasser unter Bier. {n} mal {w}!"][g],
            _ => ["Bei {h} hat der Hagel alles geholt, nur den Zehnten nicht. {n} mal {w}, sonst wird der Winter lang.", "{h} hat hundert Gäste geladen und für zwanzig gekocht. {n} mal {w}!", "Die Mäuse von {h} sind dick und die Leute dünn. {n} mal {w}, damit es sich wieder dreht."][g],
        },
        Ziel::Fest => ["{h} will euch besuchen, in höchstens {t} Tagen. Er hat gehört, hier wird gefeiert. Bitte feiert dann auch!", "{h} hat daheim Streit und braucht dringend ein Fest. Wo, ist ihm gleich. Hauptsache, weit weg.", "{h} hat ein neues Lied gelernt und keinen, der es hören will. Macht ein Fest in {t} Tagen, er kommt!"][g],
        Ziel::Lager(_) => ["Räuber haben {h} die Kutsche geklaut. Er saß noch drin. Räumt ihr Lager in {o} aus!", "In {o} sitzt eine Bande und winkt, wenn {h} vorbeifährt. Mit seinem Hut. Holt ihn zurück!", "{h} traut sich nicht mehr durch {o}. Er sagt, es ist das Knie. Es sind die Räuber."][g],
        Ziel::Burg(_) => ["{h} hat gewettet, dass ihr eure Burg nie weiterbaut. Um sein Pferd. Er gönnt es dem anderen nicht.", "{h} will seinem Sohn eine ordentliche Burg zeigen. Seine eigene kann er nicht nehmen. Baut ihr weiter?", "{h} sagt, eure Burg sieht aus wie ein Stall mit Meinung. Baut etwas dran, dann zahlt er."][g],
    };
    let (w, n) = if let Ziel::Waren(w, n) = a.ziel { (w.name(), n) } else { ("", 0) };
    let ort = if let Ziel::Lager(g) = a.ziel { welt.land.gebiete.get(g).map_or("", |g| g.name.as_str()) } else { "" };
    let t = t.replace("{h}", a.herr.name()).replace("{n}", &n.to_string()).replace("{w}", w).replace("{t}", &tage.to_string()).replace("{o}", ort);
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
pub fn antworten(welt: &Welt, v: &Vorfall, zweiter: bool) -> Vec<(u8, String, Option<(Option<Ware>, i32)>)> {
    let a = |k: u8, t: &str| (k, t.to_string(), None);
    let mit = |k: u8, t: &str, w: Option<Ware>, n: i32| (k, t.to_string(), Some((w, n)));
    let name = |id: u32| welt.wer(id).map_or(String::new(), |m| m.name.clone());
    match v.was {
        Sache::Verlaufen if zweiter => vec![a(2, "Ab nach Hause!")],
        Sache::Verlaufen => vec![a(0, "Alle suchen!"), a(1, "Kommt schon wieder")],
        Sache::Fremder(_) => {
            let w = Ware::ESSEN.into_iter().find(|&w| welt.bestand(w) > 0).unwrap_or(Ware::Brot);
            vec![mit(0, "Bleib über Nacht", Some(w), -1), a(1, "Gute Reise")]
        }
        Sache::Nachbar => {
            let (w, n) = v.ware.unwrap_or((Ware::Brennholz, 6));
            vec![mit(0, "Schickt es ihm", Some(w), -(n as i32)), a(1, "Selber knapp")]
        }
        Sache::Herold => {
            let t = welt.herren.angebot.as_ref().map_or(0, |a| a.taler);
            vec![mit(0, "Unser Wort darauf", None, t), a(1, "Nicht unsere Sorge"), mit(2, "Für mehr Geld", None, t * 3 / 2)]
        }
        Sache::Fund => vec![mit(0, "In die Kasse", None, v.zahl as i32), mit(1, "Halbe-halbe", None, v.zahl as i32 / 2), a(2, "Behalt es")],
        Sache::Wette => {
            let e = regeln::vorfall::EINSATZ;
            vec![mit(0, &format!("Auf {}", name(v.mensch)), None, -e), mit(1, &format!("Auf {}", name(v.zweiter.unwrap_or(0))), None, -e), a(2, "Weiterarbeiten!")]
        }
        Sache::Hochzeit => {
            let (w, n) = v.ware.unwrap_or((Ware::Bier, 3));
            vec![mit(0, "Dann wird gefeiert!", Some(w), -(n as i32)), a(1, "Aber leise")]
        }
        Sache::Nickerchen => vec![a(0, "Wecken"), a(1, "Schlafen lassen"), a(2, "Eimer Wasser")],
        Sache::Schlafwandler => vec![a(0, "Heimbringen"), a(1, "Laufen lassen")],
        Sache::Nachtsuche => vec![a(0, "Einer hilft suchen"), a(1, "Geh ins Bett")],
        Sache::Lagerfeuer => vec![mit(0, "Noch ein Scheit!", Some(Ware::Brennholz), -1), a(1, "Ab ins Bett")],
        Sache::Morgenplan => vec![a(0, "Holz machen"), a(1, "Essen holen"), a(2, "Alle bauen")],
        Sache::Nachtwache => vec![a(0, "Ans Lager"), a(1, "An die Straße"), a(2, "Geht die Runde")],
        Sache::Zecher => vec![a(0, "Bringt ihn heim"), a(1, "Noch eine Strophe!"), a(2, "Eimer Wasser")],
        Sache::Raschelt => vec![a(0, "Einer sieht nach"), a(1, "Das ist der Wind")],
        Sache::Fruehauf => vec![a(0, "Fang an"), a(1, "Leg dich hin"), a(2, "Weck die anderen")],
        Sache::Einkauf => {
            let mut v: Vec<_> = welt.zettel().into_iter().enumerate().map(|(k, (w, n))| mit(k as u8, w.name(), Some(w), n as i32)).collect();
            v.push(a(2, "Die Taler bleiben hier"));
            v
        }
        Sache::Hahn => vec![a(0, "In den Topf"), a(1, "Der Hahn bleibt"), mit(2, "Der Vogt nimmt ihn", None, -regeln::vorfall::EINSATZ)],
    }
}
/// What goes through somebody's head right now.
pub fn denkt(welt: &Welt, m: &Mensch, regen: bool) -> String {
    let aus = |x: &[&'static str]| x[(m.id as usize * 7 + welt.tag() as usize) % x.len()].to_string();
    if m.tot.is_some() {
        return "...".into();
    }
    if let regeln::leute::Rolle::Raeuber(b) = m.rolle {
        return match welt.banden.iter().any(|x| x.id == b && x.dieb) {
            true => aus(&["Ich bin gar nicht hier.", "Das ist mein Sack. Der war schon immer so voll.", "Bloß nicht auf den Hund treten."]),
            _ => aus(&[
                "Taler her! Bitte. Nein, ohne bitte.",
                "Wer hat gesagt, hier wäre keine Wache?",
                "Mutter wollte, dass ich Müller werde.",
                "Meine Schicht geht noch bis Sonnenaufgang.",
            ]),
        };
    }
    let h = welt.haushalt(m.haushalt);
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
            "Wenn die Schnecke noch mal vorbeikommt, ist sie dran.",
            "Wir haben heut vom Essen erzählt. Das war das Essen.",
            "Mein Gürtel hat keine Löcher mehr übrig.",
        ]);
    }
    if h.is_some_and(|h| h.kalt > 0.3) {
        return aus(&[
            "Ich spür meine Zehen nicht. Alle neun.",
            "Der Hund wärmt. Leider will er nicht mehr.",
            "Drinnen ist es wie draußen, nur mit Tür.",
            "Den Tisch haben wir noch. Bis heut Abend.",
        ]);
    }
    if matches!(m.haltung, Haltung::Hinfallen | Haltung::Aufrappeln) {
        return aus(&["Das Eis hat angefangen.", "Ich wollte mich eh setzen.", "Hat das wer gesehen? Alle? Gut.", "Das war Absicht. Der Teil mit dem Knie nicht."]);
    }
    if welt.auf_dem_eis(m) || m.haltung == Haltung::Schlittern {
        return aus(match m.wer {
            Wer::Kind => &["Einmal noch! Einmal noch! Einmal noch!", "Bremsen? Dafür ist Till da.", "Da unten guckt ein Fisch. Der ist neidisch.", "Mama hat nein gesagt. Aber leise."],
            _ => &["Nur einmal. Zur Prüfung.", "Früher bin ich bis Weiherfeld gerutscht. Rückwärts.", "Es knackt. Das Eis oder ich."],
        });
    }
    if welt.bahn.as_ref().is_some_and(|b| regeln::abstand(m.ort, b.punkt(5., 0.)) < 11.) && matches!(m.haltung, Haltung::Rufen | Haltung::Staunen | Haltung::Zeigen | Haltung::Lachen | Haltung::Stehen) && m.wer != Wer::Kind {
        return aus(&["Runter da! Gleich! Na gut, nach dem hier.", "Das hält. Ich hab den Schwager vorgeschickt.", "Ich pass nur auf. Ich will gar nicht. Überhaupt nicht.", "Der fällt gleich. Der ... ja."]);
    }
    if m.wer == Wer::Kind {
        return aus(&[
            "Ich hab einen Frosch. Er heißt Vogt.",
            "Wer als Letzter am Brunnen ist, muss baden!",
            "Wenn ich groß bin, werd ich Räuber. Oder Bäcker.",
            "Ich hab nichts gemacht. Und das Huhn war vorher schon grün.",
            "Mir ist ein Zahn raus. Willst du mal fassen?",
            "Die Großen sagen, ich soll spielen gehen. Dabei arbeite ich schwer.",
            "Unter der Brücke wohnt einer. Es gibt keine Brücke. Unheimlich, oder?",
        ]);
    }
    let tut: &[&'static str] = match m.haltung {
        Haltung::Faellen => &[
            "Erst ruf ich, dann fällt er. Meistens.",
            "Der Baum ist älter als ich. Noch.",
            "Er neigt sich nach links. Oder ich.",
            "Noch drei Schläge. Das sag ich seit zwanzig Schlägen.",
        ],
        Haltung::Hacken => &["Holz wärmt zweimal. Einmal beim Hacken, einmal, wenn einer anderes es verheizt.", "Den Knorren da lass ich dem Neuen.", "Zack. Fast der Fuß."],
        Haltung::Eishacken => &["Jeden Morgen dasselbe Loch. Es lernt nichts.", "Klopf, klopf. Fisch da?", "Wenn ich singe, geht es schneller. Sagen die Fische nicht."],
        Haltung::Angeln if welt.eis.dick >= regeln::eis::TRAEGT => &["Der Fisch kommt nicht. Ihm ist auch kalt.", "Ich warte. Das Loch auch. Es wird schon kleiner.", "Pst. Er überlegt noch."],
        Haltung::Angeln => {
            &["Pst.", "Der Große war so lang. Ungelogen. Fast.", "Er guckt mich an. Ich guck zurück. So geht das seit Stunden.", "Daheim glauben sie, das hier ist Arbeit."]
        }
        Haltung::Haemmern => &["Hält. Glaub ich.", "Krumm? Das ist Absicht.", "Der Daumen war blau, jetzt ist er lila. Es wird.", "Wer hat hier gemessen? Ach so. Ich."],
        Haltung::Decken => &["Von hier oben sieht man, wer nichts tut.", "Bloß nicht runterschauen. Zu spät.", "Unten hieß es, die Leiter hält."],
        Haltung::Pflastern => &["Der passt. Der auch. Der da passt zu keinem, wie mein Schwager.", "Meine Knie kennen jetzt jeden Stein beim Vornamen.", "Immer schön klopfen. Der Stein muss wissen, wer Chef ist."],
        Haltung::Saegen => &["Hin. Her. Hin. Irgendwann ist es ein Brett.", "Neun Finger reichen.", "Das Sägemehl krieg ich nie wieder aus den Haaren."],
        Haltung::Graben => &["Tiefer, sagt er. Er steht oben.", "Ich hab einen Stein gefunden. Schon wieder.", "Ein Loch ist auch nur ein Haufen, der woanders liegt."],
        Haltung::Schmieden => &["Heiß. Heiß. Heiß. Schön heute.", "Augenbrauen werden überschätzt.", "Hören? Ja, früher."],
        Haltung::Liegen => &["Chrrr.", "Noch fünf Minuten.", "Nein, Herr Vogt, das ist mein Schwein ... chrrr.", "Wer hat die Decke?"],
        Haltung::Fegen => &["Der Dreck kommt wieder. Ich auch.", "Wer fegt eigentlich beim Vogt?", "Ich feg es zum Nachbarn. Er fegt es zurück."],
        Haltung::Schoepfen => &["Unten schwimmt was. Ich frag nicht.", "Der Eimer hat ein Loch. Seit Ostern.", "Hallo? ... Hallo! Der Brunnen gibt wenigstens Antwort."],
        Haltung::Giessen => &["Der Regen kommt heut von mir.", "Kalt ist es nicht. Eiskalt ist es."],
        Haltung::Trauern => &["Er hat mir noch zwei Eier geschuldet.", "Ich erzähl ihm, was es Neues gibt. Viel ist es nicht.", "So still war es hier noch nie."],
        Haltung::Jaeten => {
            &["Das Unkraut wächst besser als der Kohl. Können wir das essen?", "Eine Schnecke. Zwei Schnecken. Eine Versammlung.", "Raus damit. Oder war das der Kohl?"]
        }
        Haltung::Saeen => &["Eins für mich, eins für die Krähe.", "Die Krähe zählt mit.", "Jetzt noch warten. Das kann ich gut."],
        Haltung::Sicheln => &["Mein Rücken zählt mit.", "Das Korn ist reif. Ich bin es schon länger.", "Eine Maus. Und noch eine. Alles eine Familie."],
        Haltung::Kaufen => &["Was kostet das? Nein, was kostet es wirklich?", "Letzte Woche war es billiger. Und größer.", "Ich schau nur. Das hab ich daheim versprochen."],
        Haltung::Verkaufen => &["Frisch! Von heute! Gut, von gestern!", "Anfassen kostet auch.", "Für dich ein guter Preis. Für mich ein besserer."],
        Haltung::Kneten => &["Mehl in der Nase. Jeden Tag Mehl in der Nase.", "Der Teig ruht. Einer muss ja.", "Hau ihn, sagt die Meisterin. Ich denk dabei an meinen Schwager."],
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
        Some(Saege) => vec!["Ich träum schon in Brettern.", "Ruhe! Ach nein, ist ja Feierabend. Pfeift nur in den Ohren."],
        Some(Fischer) => vec!["Riech ich nach Fisch? Ich merk da nichts.", "Alle sitzen immer so weit weg von mir."],
        Some(Steinbruch) => vec!["Der Berg ist härter. Aber ich bin sturer.", "Staub zum Frühstück, Staub zum Abendbrot."],
        Some(Stollen) => vec!["Oben ist es so hell. Muss das?", "Unten regnet es nie. Es tropft nur."],
        Some(Bauernhof | Acker) => vec!["Zu nass, zu trocken. Irgendwas ist immer.", "Der Gockel und ich, wir mögen uns nicht."],
        Some(Weide) => vec!["Eins, zwei, drei ... Mist, eingeschlafen.", "Das schwarze Schaf ist gar nicht so übel."],
        Some(Muehle) => vec!["Kein Wind. Ich hab schon gepustet.", "Klapp, klapp, klapp. Nachts hör ich es auch."],
        Some(Backstube) => vec!["Um vier aufstehen. Wer hat sich das ausgedacht?", "Die Kruste war so gewollt."],
        Some(Schmiede) => vec!["Alle wollen es gestern. Und billig.", "Heute nur drei Finger verbrannt. Guter Tag."],
        Some(Salzerei) => vec!["Mir schmeckt nichts mehr. Alles zu fad.", "Fisch rein, Salz drauf, Deckel zu. Wie bei Onkel Gerold."],
        Some(Braukeller) => vec!["Probieren ist Teil der Arbeit. Der größte.", "Das Bier wird gut. Hick."],
        Some(Taverne) => vec!["Anschreiben? Bei dir? Nein.", "Der Letzte macht das Licht aus. Der Letzte schläft aber schon."],
        Some(Karrenschuppen) => vec!["Links zieht er. Also lauf ich rechts.", "Bergab geht es von allein. Das ist ja das Schlimme."],
        Some(Ochsenstall) => vec!["Der Ochse heißt Herbert. Er weiß es nur nicht.", "Hü! Hott! Bitte?"],
        Some(Wachturm) => vec!["Halt, wer da? Ach, ein Igel.", "Alles ruhig. Zu ruhig. Oder ich bin eingenickt.", "Der Spieß juckt. Oder ich."],
        _ => vec!["Heute pack ich an. Sag mir nur nicht, wo.", "Ich halt hier alles zusammen. Die Tür zum Beispiel."],
    };
    let (zeit, stunde) = (welt.jahreszeit(), welt.stunde());
    if regen && zeit != 3 {
        kopf.extend(["Schönes Wetter. Für Enten.", "Meine Schuhe schmatzen.", "Das hört gleich auf. Hat mein Vater auch gesagt, eine Woche lang."]);
    } else {
        kopf.extend(
            [
                ["Die Vögel sind wieder da. Um halb fünf.", "Alles blüht. Meine Nase auch."],
                ["Schatten! Wer hat den ganzen Schatten?", "Zu heiß zum Arbeiten. Sag das bitte dem Vogt."],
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
    kopf.extend(["Morgen fang ich an.", "Irgendwas hab ich vergessen. War es der Ofen?", "Früher war mehr Schatten."]);
    aus(&kopf)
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
