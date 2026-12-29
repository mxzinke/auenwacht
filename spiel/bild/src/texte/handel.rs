//! Words of the market.
use super::*;

/// The neighbours' wagon, paid already.
pub fn fuhre_kommt(w: Ware, n: u16, tage: u32) -> String {
    format!("Du hast {} bezahlt. Der Wagen kommt {}.", stueck(n as u32, w), in_tagen(tage))
}
/// What there is to decide, in the words of whoever stands there with it.
pub fn handelsanlass(welt: &regeln::Welt, a: &regeln::anlass::Anlass) -> String {
    use regeln::anlass::Geschaeft::*;
    let name = |id: u32| welt.partner(id).map_or("Der Nachbar", |p| p.name.as_str()).to_string();
    match &a.was {
        Posten { ware, menge, preis, .. } if welt.restposten(a.id) => {
            format!("Die letzten {} für {preis} Taler. Um fünf pack ich ein.", stueck(*menge as u32, *ware))
        }
        Posten { ware, menge, preis, .. } => fassung(
            a.id as u64,
            &[
                "Ich hab noch {m} auf dem Wagen, und mein Ochse zieht das nur ungern wieder heim. Nehmt Ihr mir alles für {n} Taler ab?",
                "Für {n} Taler sollt Ihr {m} haben, dann muss ich das nicht den weiten Weg zurückfahren. Nun, was sagt Ihr?",
                "Weil Ihr es seid: {m} für {n} Taler, wenn Ihr mir alles auf einmal abnehmt. So wohlfeil bekommt Ihr das nimmer.",
            ],
        )
        .replace("{m}", &stueck(*menge as u32, *ware))
        .replace("{n}", &preis.to_string()),
        Nachfrage { partner, feind, ware, .. } => fassung(
            a.id as u64,
            &[
                "{p} liegt mit {f} im Streit und braucht dringend „{w}“. Die Händler bieten uns mehr dafür als sonst. Wie halten wir’s damit?",
                "{p} und {f} führen Krieg. Darum zahlt man uns für „{w}“ mehr als sonst. Sollen wir etwas davon abgeben?",
            ],
        )
        .replace("{p}", &name(*partner))
        .replace("{f}", &name(*feind))
        .replace("{w}", ware.name()),
        Schuld { haushalt, taler } => {
            let n = welt.haushalt(*haushalt).map_or(String::new(), |h| h.name.clone());
            fassung(
                a.id as u64,
                &[
                    "Familie {n} schuldet Euch noch {t} an Steuern. Was soll ich den Leuten sagen?",
                    "Familie {n} kann die Steuer noch nicht zahlen. Es geht um {t}. Gebt Ihr den Leuten noch ein wenig Zeit?",
                ],
            )
            .replace("{n}", &n)
            .replace("{t}", &if *taler == 1 { "einen Taler".into() } else { format!("{taler} Taler") })
        }
    }
}
/// The picture on each way out and what it means.
pub fn anlassweg(was: &regeln::anlass::Geschaeft, k: usize) -> (&'static str, &'static str, &'static str) {
    use regeln::anlass::Geschaeft::*;
    match (was, k) {
        (Posten { .. }, 0) => ("ware", "taler", "Du zahlst es aus der Truhe."),
        (Posten { .. }, 1) => ("knopf", "leute", "Die Familien legen zusammen und zahlen es selbst."),
        (Posten { .. }, _) => ("knopf", "nein", "Der Händler nimmt alles wieder mit."),
        (Nachfrage { .. }, 0) => ("knopf", "karre", "Wir geben her, was wir entbehren können, auch einen Teil vom eigenen Vorrat. Der andere Nachbar nimmt uns das übel."),
        (Nachfrage { .. }, 1) => ("knopf", "ja", "Wir verkaufen wie immer nur, was übrig ist. Das nimmt uns keiner übel."),
        (Nachfrage { .. }, _) => ("knopf", "nein", "Wir verkaufen nichts davon, bis der Streit vorbei ist. Das freut den anderen Nachbarn."),
        (Schuld { .. }, 0) => ("grund", "dank", "Du erlässt der Familie die Steuer."),
        (Schuld { .. }, 1) => ("lage", "wartet", "Die Familie darf später zahlen."),
        (Schuld { .. }, _) => ("grund", "groll", "Du lässt mitnehmen, was die Familie noch hat. Das vergisst sie dir nicht so schnell."),
    }
}
pub fn gastbild(g: regeln::markt::Gast) -> &'static str {
    ["haendler_kraemer", "haendler_salz", "haendler_tuch", "haendler_korn"][g as usize]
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
        Kohl | Fisch | Hopfen => ("Korb", "Körbe"),
        Bier | Wein | Salzfisch => ("Fass", "Fässer"),
        Eisen => ("Barren Eisen", "Barren Eisen"),
        Glas => ("Scheibe Glas", "Scheiben Glas"),
        Tuch => ("Ballen Tuch", "Ballen Tuch"),
        Werkzeug | Waffen => ("Kiste", "Kisten"),
    };
    let wort = if n == 1 { eins } else { viele };
    // Sacks, casks and baskets say what is in them.
    if matches!(w, Korn | Mehl | Salz | Wolle | Kohle | Kohl | Fisch | Hopfen | Bier | Wein | Salzfisch | Werkzeug | Waffen) {
        format!("{n} {wort} {}", w.name())
    } else {
        format!("{n} {wort}")
    }
}
pub fn preisgrund(g: regeln::markt::Preisgrund, n: i32) -> &'static str {
    use regeln::markt::Preisgrund::*;
    match (g, n > 0) {
        (Jahreszeit, true) => "Zu dieser Jahreszeit steigt der Preis.",
        (Jahreszeit, false) => "Zu dieser Jahreszeit sinkt der Preis.",
        (Handel, true) => "Der Händler hat kaum noch Vorrat. Der Preis steigt.",
        (Handel, false) => "Der Wagen ist schon gut gefüllt. Der Preis sinkt.",
        (Satt, _) => "Die Händler haben genug davon. Biete eine andere Ware an.",
        (Krieg, _) => "Zwei Nachbarn führen Krieg. Deshalb zahlt man jetzt mehr dafür.",
        (Gehopft, _) => "Der letzte Sud war mit Hopfen. Dafür zahlt der Händler mehr.",
        (Gesucht, _) => "Diese Ware ist gerade besonders gefragt.",
        (Weg, true) => "Im Winter kostet der Transport mehr.",
        (Weg, false) => "Die feste Straße macht den Transport günstiger.",
    }
}
/// What a dealer has to say, whether one asks or not.
pub fn haendler(g: regeln::markt::Gast, tag: u32) -> &'static str {
    use regeln::markt::Gast::*;
    let w: [&str; 3] = match g {
        Kraemer => [
            "Schaut nur, wie gut meine Ware noch aussieht! Wer die vorher hatte, muss sie arg lieb gehabt haben.",
            "Eigentlich ist das mein letzter Preis. Schaut mich nicht so an, sonst werd ich noch schwach.",
            "Wenn Ihr’s Euch anders überlegt, müsst Ihr’s schon selber weiterverkaufen.",
        ],
        Salzfuhrmann => [
            "Kommt ein wenig näher, den Preis für mein Salz muss ja nicht jeder hören.",
            "Mein Ochse kennt den Weg zu Euch so gut, dass ich auf dem Kutschbock schlafen könnt.",
            "Wollt Ihr mein Salz kosten? Ich hoff, Ihr habt was zu trinken dabei.",
        ],
        Tuchhaendlerin => [
            "Darf ich Euch das blaue Tuch anhalten? Ich hab gleich gedacht, das wär was für Euch.",
            "Von da, wo Ihr steht, könnte man mein Tuch glatt für Seide halten, meint Ihr nicht?",
            "Fasst das Tuch nur an … Ihr habt Euch doch die Hände gewaschen?",
        ],
        Kornhaendler => [
            "Zählt die Körner nur nach, wenn Ihr mir derweil den Ochsen füttert.",
            "Ich weiß, ich sag jedes Jahr, das Korn war im Jahr davor besser. Diesmal stimmt’s aber wirklich!",
            "Von dem bisschen, was mir bei dem Preis bleibt, kann ich kaum meine drei Häuser unterhalten.",
        ],
    };
    w[(tag / 4) as usize % 3]
}
pub fn ware(w: Ware) -> String {
    format!("{}\n{}", w.name(), woher(w))
}
/// Where a good comes from and what it is good for.
pub fn woher(w: Ware) -> &'static str {
    match w {
        Ware::Stamm => "Der Holzfäller liefert Stämme für den Bau und die Säge.",
        Ware::Brennholz => "Der Holzfäller hackt Brennholz für die Öfen.",
        Ware::Bretter => "Die Säge macht aus Stämmen Bretter für den Bau.",
        Ware::Stein => "Im Steinbruch gewinnst du Steine für Mauern und Gebäude.",
        Ware::Korn => "Auf dem Acker wächst Korn für die Mühle und das Brauhaus.",
        Ware::Mehl => "Die Mühle mahlt Korn zu Mehl für die Backstube.",
        Ware::Brot => "In der Backstube wird aus Mehl Brot für die Familien.",
        Ware::Kohl => "In den Gärten wächst Kohl für die Familien.",
        Ware::Fisch => "Der Fischer liefert frischen Fisch. Er verdirbt schnell.",
        Ware::Salzfisch => "Die Salzerei macht Fisch mit Salz haltbar.",
        Ware::Hopfen => "Mit Hopfen gibt es ein Fass Bier mehr pro Sud. Den Rest kannst du verkaufen.",
        Ware::Bier => "Im Brauhaus entsteht Bier für die Taverne.",
        Ware::Wolle => "Die Schafe auf der Weide liefern Wolle. Die Tuchhändlerin kauft sie.",
        Ware::Eisen => "Eisen aus dem Stollen oder vom Markt braucht die Schmiede für Werkzeug und Waffen.",
        Ware::Werkzeug => "Die Schmiede stellt Werkzeug her. Ohne Werkzeug dauert die Arbeit länger.",
        Ware::Waffen => "Die Schmiede stellt Waffen für die Wache her.",
        Ware::Salz => "Beim Salzfuhrmann bekommst du Salz für die Salzerei.",
        Ware::Tuch => "Die Tuchhändlerin verkauft Tuch für neue Kleider. Sie heben die Stimmung.",
        Ware::Wein => "Wein kommt aus der Kelter oder von der Tuchhändlerin. Ein Fass reicht fürs Fest.",
        Ware::Kohle => "Im Stollen gewinnst du Kohle. Der Salzfuhrmann kauft sie.",
        Ware::Glas => "Beim Händler bekommst du Glas für die Kirchenfenster.",
    }
}
/// When in the year it comes in, for what does not come all year round.
pub fn erntezeit(w: Ware) -> &'static [(usize, &'static str)] {
    match w {
        Ware::Korn => &[(2, "Das Korn wird einmal im Jahr geerntet.")],
        Ware::Kohl => &[(2, "Jetzt wird der Kohl geerntet.")],
        Ware::Wolle => &[(0, "Im Mai werden die Schafe geschoren.")],
        _ => &[],
    }
}
/// How the one line for a morning of sales begins.
pub const MARKT: &str = "Markt: +";
