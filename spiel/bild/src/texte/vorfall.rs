//! Words of the little stories somebody tells at his door.
use super::*;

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
/// The slip that says somebody has a story.
pub(super) fn anlass(s: Sache, nr: u8, n: &str) -> String {
    match s {
        Sache::Herold => format!("{n} schickt einen Boten"),
        _ => geschichten::zettel(s, nr, n),
    }
}
pub(super) fn ausgang(s: Sache, nr: u8, n: &str, k: i32) -> Option<(&'static str, String, String, bool)> {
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
pub(super) fn namen(welt: &Welt, v: &Vorfall) -> String {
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
