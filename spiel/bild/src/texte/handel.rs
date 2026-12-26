//! Words of the market.
use super::*;

/// Nobody here makes it: the dealer brings it on his next day.
pub fn bestelle(w: Ware, g: regeln::markt::Gast, tage: u32) -> String {
    let wann = in_tagen(tage);
    format!("{} kommt {wann} und bringt {}, wenn wir bestellen. Angeschrieben wird nicht. Ich hab gefragt.", g.name(), w.name())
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
/// How the one line for a morning of sales begins.
pub const MARKT: &str = "Markt: +";
