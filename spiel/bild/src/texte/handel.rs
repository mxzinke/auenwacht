//! Words of the market.
use super::*;

/// Nobody here makes it: the dealer brings it on his next day.
pub fn bestelle(w: Ware, g: regeln::markt::Gast, tage: u32) -> String {
    let wann = in_tagen(tage);
    format!("{} bringt {wann} Nachschub an {}, wenn Ihr jetzt bestellt.", g.name(), w.name())
}
/// Before and after the click that orders.
pub fn bestellt_wird(w: Ware, n: u16, preis: i32) -> String {
    format!("Du bestellst {} für etwa {preis} Taler. Bezahlt wird bei Lieferung.", stueck(n as u32, w))
}
/// The neighbours' wagon, paid already.
pub fn fuhre_kommt(w: Ware, n: u16, tage: u32) -> String {
    format!("Du hast {} bezahlt. Der Wagen kommt {}.", stueck(n as u32, w), in_tagen(tage))
}
pub fn bestellt(w: Ware, n: u16, tage: u32) -> String {
    format!("Du hast {} bestellt. Die Lieferung kommt {}.", stueck(n as u32, w), in_tagen(tage))
}
/// The dealer stands there and has it on the wagon.
pub fn am_stand(w: Ware, g: regeln::markt::Gast, tag: u32) -> String {
    fassung(
        tag as u64,
        &["Schaut doch mal auf dem Markt vorbei, solange {g} noch {w} im Wagen hat.", "Wenn Ihr {w} kaufen wollt, schaut mal auf dem Markt vorbei, da ist gerade {g}."],
    )
    .replace("{g}", g.name())
    .replace("{w}", w.name())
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
pub fn preisgrund(g: regeln::markt::Preisgrund, n: i32) -> &'static str {
    use regeln::markt::Preisgrund::*;
    match (g, n > 0) {
        (Jahreszeit, true) => "Zu dieser Jahreszeit steigt der Preis.",
        (Jahreszeit, false) => "Zu dieser Jahreszeit sinkt der Preis.",
        (Handel, true) => "Der Händler hat kaum noch Vorrat. Der Preis steigt.",
        (Handel, false) => "Der Wagen ist schon gut gefüllt. Der Preis sinkt.",
        (Satt, _) => "Die Händler haben genug davon. Biete eine andere Ware an.",
        (Krieg, _) => "Zwei Nachbarn führen Krieg. Deshalb zahlt man jetzt mehr dafür.",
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
            "Eigentlich ist das mein letzter Preis, aber wenn Ihr mich so anschaut, werd ich noch schwach.",
            "Wenn Ihr’s Euch anders überlegt, müsst Ihr’s schon selber weiterverkaufen.",
        ],
        Salzfuhrmann => [
            "Kommt ruhig ein bisschen näher, den Preis für mein Salz muss ja nicht jeder hören.",
            "Mein Ochse kennt den Weg zu Euch so gut, dass ich auf dem Kutschbock schlafen könnt.",
            "Wollt Ihr mein Salz mal kosten? Ich hoff, Ihr habt was zu trinken dabei.",
        ],
        Tuchhaendlerin => [
            "Darf ich Euch das blaue Tuch mal anhalten? Ich hab gleich gedacht, das wär was für Euch.",
            "Von da, wo Ihr steht, könnte man mein Tuch glatt für Seide halten, meint Ihr nicht?",
            "Fasst mein Tuch ruhig mal an, wenn Ihr Euch die Hände gewaschen habt.",
        ],
        Kornhaendler => [
            "Ihr dürft das Korn gern nachzählen, wenn Ihr mir die Wartezeit bezahlt.",
            "Ich sag ja jedes Jahr, das Korn war letztes Jahr besser, aber diesmal stimmt’s wirklich.",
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
        Ware::Korn => "Auf dem Acker wächst Korn für die Mühle und den Braukeller.",
        Ware::Mehl => "Die Mühle mahlt Korn zu Mehl für die Backstube.",
        Ware::Brot => "In der Backstube wird aus Mehl Brot für die Familien.",
        Ware::Kohl => "In den Gärten wächst Kohl für die Familien.",
        Ware::Fisch => "Der Fischer liefert frischen Fisch. Er verdirbt schnell.",
        Ware::Salzfisch => "Die Salzerei macht Fisch mit Salz haltbar.",
        Ware::Bier => "Im Braukeller entsteht Bier für die Taverne.",
        Ware::Wolle => "Die Schafe auf der Weide liefern Wolle. Die Tuchhändlerin kauft sie.",
        Ware::Eisen => "Eisen aus dem Stollen oder vom Markt braucht die Schmiede für Werkzeug und Waffen.",
        Ware::Werkzeug => "Die Schmiede stellt Werkzeug her. Ohne Werkzeug dauert die Arbeit länger.",
        Ware::Waffen => "Die Schmiede stellt Waffen für die Wache her.",
        Ware::Salz => "Beim Salzfuhrmann bekommst du Salz für die Salzerei.",
        Ware::Tuch => "Die Tuchhändlerin verkauft Tuch für neue Kleider. Sie heben die Stimmung.",
        Ware::Wein => "Kauf Wein auf dem Markt. Für ein Fest brauchst du ein Fass.",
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
