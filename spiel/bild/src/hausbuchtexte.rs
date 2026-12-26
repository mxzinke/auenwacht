//! What stands in Wendelin's house book. Every number is asked of the rules, only the words are written here.
//! An entry is pictures first, then two or three plain sentences, then Wendelin. Only he may be silly.
use crate::texte;
use regeln::auskunft::STAPEL;
use regeln::bauen::{ANBAUTEN, BURGKELLER, REVIER, Rezept, Weise};
use regeln::fehde::{FRIST, HELFER, STURM};
use regeln::kampf::ATEMPAUSE;
use regeln::kasse::{SOLD, UNTERHALT};
use regeln::leben::BETTEN;
use regeln::leute::{AM_BRUNNEN, ELEND, SPALTEN, STUMPF, WINTERGEDULD, bleibt_frei, fuhrlast};
use regeln::markt::{GELAEUT, Gast, LEIHE, LOHNT_DEN_WEG, RUF, SATT as SATT_AB, SCHLUSS, STANDGELD, kommen};
use regeln::nachtleben::BACKZEIT;
use regeln::not::{ANKUNFT, BEET, BISS, ERHOLT, FOLGEN, FROH, GARBEN, HEIZT, JE_LAST, KARG, LUST, SATT, SCHUR, VERDIRBT, speisekammer};
use regeln::strasse::{Decke, JE_STEIN, schwung};
use regeln::vorhaben::{KIRCHWEIH, RUHE};
use regeln::welt::Grund;
use regeln::winter::OFEN;
use regeln::winterfrage::{EISFEUER, STUBEN, TAGE as FRAGETAGE};
use regeln::wunsch::{Anliegen, Rang};
use regeln::{Art, Ware, Welt, bulle, gasthaus, meister};

/// Folder and name of a painted sign.
pub type Zeichen = (&'static str, String);
fn z(ordner: &'static str, name: &str) -> Zeichen {
    (ordner, name.into())
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Seite {
    Kapitel(Kapitel),
    Bau(Art),
    Ware(Ware),
    Rang(Rang),
    Thema(Thema),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kapitel {
    /// Every picture of the book on one page: whoever looks for something looks for its picture.
    Alles,
    Bauten,
    Waren,
    Leute,
    Zeit,
    Land,
    Markt,
    Wege,
    Gefahr,
    Raenge,
    Maus,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Thema {
    Bauen,
    Betrieb,
    Lagern,
    Tragen,
    Abreissen,
    Essen,
    Waerme,
    Not,
    Laune,
    Zuzug,
    Arbeit,
    Bitten,
    Tag,
    Jahr,
    Gebiete,
    Adern,
    Wald,
    Boden,
    Markttag,
    Preise,
    Verkaufen,
    Bestellen,
    Winterkohl,
    Sold,
    Leben,
    Streng,
    Winterfragen,
    Fehde,
    Haendler(Gast),
    Strassen,
    Ring,
    Raeuber,
    Diebe,
    Wachen,
    Feuer,
    Nachbarn,
    Vorhaben,
    Feste,
    Meister,
    Bulle,
    Waehlen,
    Kamera,
    Werkzeughand,
    Zeichen,
}
use Thema as T;

pub enum Stueck {
    /// A picture that leads to its own entry, with a number before it.
    Zu(Seite, String),
    /// A picture that only says what it is.
    Bild(Zeichen, String, &'static str),
    Wort(String),
    Pfeil,
    Plus,
    /// A sign with its word and how good or bad it is for the mood, from minus one to one.
    Wiegt(Zeichen, &'static str, f32),
    /// A sign with its word, in columns.
    Zelle(Zeichen, &'static str),
    /// What stands on both sides of it stays together at the end of a line.
    Klebt,
    /// The next piece begins a new line.
    Zeile,
}
use Stueck::{Bild, Klebt, Pfeil, Plus, Wort, Zeile};
pub struct Reihe {
    pub was: &'static str,
    pub stuecke: Vec<Stueck>,
}
pub struct Eintrag {
    pub titel: String,
    pub kurz: String,
    /// From this rank on, for what is not there from the start.
    pub ab: Option<Rang>,
    pub reihen: Vec<Reihe>,
    pub text: String,
    pub wendelin: String,
}
fn zu(s: Seite, n: impl std::fmt::Display) -> Stueck {
    Stueck::Zu(s, n.to_string())
}
fn geh(s: Seite) -> Stueck {
    zu(s, "")
}
fn w(x: Ware, n: impl std::fmt::Display) -> Stueck {
    zu(Seite::Ware(x), n)
}
fn b(a: Art) -> Stueck {
    geh(Seite::Bau(a))
}
fn t(x: Thema) -> Stueck {
    geh(Seite::Thema(x))
}
fn reihe(was: &'static str, stuecke: Vec<Stueck>) -> Reihe {
    Reihe { was, stuecke }
}
fn wort(t: impl Into<String>) -> Stueck {
    Wort(t.into())
}
fn taler(n: impl std::fmt::Display) -> Stueck {
    Bild(z("ware", "taler"), n.to_string(), "Taler")
}
fn leute(n: impl std::fmt::Display) -> Stueck {
    Bild(z("knopf", "leute"), n.to_string(), "So viele Leute")
}
fn dauer(sek: f32) -> Stueck {
    Bild(z("zeit", "sonnenuhr"), uhr(sek), "So lange dauert es, gemessen an der Sonnenuhr")
}
/// Seconds of the rules as time on the village clock.
pub fn uhr(sek: f32) -> String {
    let h = sek * 24. / regeln::TAG;
    if h < 0.95 { format!("{:.0} Min.", (h * 12.).round() * 5.) } else { format!("{} Std.", komma((h * 2.).round() / 2.)) }
}
/// With the comma people write, and none where nothing stands behind it.
pub fn komma(x: f32) -> String {
    let t = format!("{x:.1}");
    t.strip_suffix(".0").map_or_else(|| t.replace('.', ","), String::from)
}
fn stunde(h: f32) -> String {
    let m = ((h.fract() * 60.) / 5.).round() as i32 * 5;
    format!("{}:{:02}", h as i32 + m / 60, m % 60)
}
fn prozent(x: f32) -> String {
    format!("{:.0} %", x * 100.)
}

impl Kapitel {
    pub const ALLE: [Kapitel; 11] = [
        Kapitel::Alles,
        Kapitel::Bauten,
        Kapitel::Waren,
        Kapitel::Leute,
        Kapitel::Zeit,
        Kapitel::Land,
        Kapitel::Markt,
        Kapitel::Wege,
        Kapitel::Gefahr,
        Kapitel::Raenge,
        Kapitel::Maus,
    ];
    pub fn name(self) -> &'static str {
        ["Suchen", "Bauten", "Waren", "Leute", "Zeit", "Land", "Markt", "Weg und Mauer", "Gefahr", "Ränge", "Maus"][self as usize]
    }
    pub fn zeichen(self) -> Zeichen {
        match self {
            Kapitel::Alles => z("knopf", "suche"),
            Kapitel::Bauten => z("knopf", "bauen"),
            Kapitel::Waren => z("ware", "korn"),
            Kapitel::Leute => z("knopf", "leute"),
            Kapitel::Zeit => z("zeit", "sonnenuhr"),
            Kapitel::Land => z("knopf", "karte"),
            Kapitel::Markt => z("knopf", "markt"),
            Kapitel::Wege => z("knopf", "ring"),
            Kapitel::Gefahr => z("knopf", "wache"),
            Kapitel::Raenge => z("rang", "stadt"),
            Kapitel::Maus => z("zeiger", "hand_64"),
        }
    }
    /// What stands in it, under a few headings.
    pub fn inhalt(self) -> Vec<(&'static str, Vec<Seite>)> {
        use Art::*;
        let bau = |v: &[Art]| v.iter().map(|&a| Seite::Bau(a)).collect::<Vec<_>>();
        let ware = |v: &[Ware]| v.iter().map(|&x| Seite::Ware(x)).collect::<Vec<_>>();
        let thema = |v: &[Thema]| v.iter().map(|&x| Seite::Thema(x)).collect::<Vec<_>>();
        match self {
            Kapitel::Alles => Self::ALLE[1..].iter().map(|k| (k.name(), k.inhalt().into_iter().flat_map(|g| g.1).collect())).collect(),
            Kapitel::Bauten => vec![
                ("Wie es geht", thema(&[T::Bauen, T::Betrieb, T::Lagern, T::Tragen, T::Abreissen])),
                ("Dorf", bau(&[Burg, Wohnhaus, Lager, Keller, Karrenschuppen])),
                ("Wald", bau(&[Forsthuette, Holzfaeller, Saege, Foerster])),
                ("Wasser", bau(&[Uferhaus, Fischer, Salzerei])),
                ("Hof", bau(&[Bauernhof, Acker, Weide, Ochsenstall, Muehle])),
                ("Berg", bau(&[Berghuette, Steinbruch, Stollen])),
                ("Handwerk", bau(&[Handwerkerhaus, Backstube, Schmiede, Braukeller])),
                ("Markt", bau(&[Marktplatz, Taverne, Gaestekammer])),
                ("Land und Wehr", bau(&[Vorposten, Wachturm, Mauer, Tor, Eckturm, Weg])),
                ("Große Vorhaben", bau(&[Brunnenhaus, Glockenturm, Marktkreuz, Gaestehaus, Stadtkirche])),
                ("Burg", bau(&Art::BURG)),
            ],
            Kapitel::Waren => vec![
                ("Essen", ware(&Ware::ESSEN)),
                ("Vom Acker", ware(&[Ware::Korn, Ware::Mehl, Ware::Bier, Ware::Wolle])),
                ("Zum Bauen", ware(&[Ware::Stamm, Ware::Bretter, Ware::Stein, Ware::Glas])),
                ("Zum Heizen", ware(&[Ware::Brennholz, Ware::Kohle])),
                ("Schmiede und Wache", ware(&[Ware::Eisen, Ware::Werkzeug, Ware::Waffen])),
                ("Vom Händler", ware(&[Ware::Salz, Ware::Tuch, Ware::Wein])),
            ],
            Kapitel::Leute => vec![("", thema(&[T::Essen, T::Waerme, T::Not, T::Laune, T::Zuzug, T::Leben, T::Arbeit, T::Bitten]))],
            Kapitel::Zeit => vec![("", thema(&[T::Tag, T::Jahr, T::Winterfragen, T::Streng]))],
            Kapitel::Land => vec![("", thema(&[T::Gebiete, T::Adern, T::Wald, T::Boden]))],
            Kapitel::Markt => vec![
                ("Handeln", thema(&[T::Markttag, T::Preise, T::Verkaufen, T::Bestellen, T::Winterkohl, T::Sold])),
                ("Händler", Gast::ALLE.map(|g| Seite::Thema(T::Haendler(g))).to_vec()),
            ],
            Kapitel::Wege => vec![("", thema(&[T::Strassen, T::Ring]))],
            Kapitel::Gefahr => vec![("", thema(&[T::Raeuber, T::Diebe, T::Wachen, T::Feuer, T::Nachbarn, T::Fehde]))],
            Kapitel::Raenge => {
                vec![("Vom Weiler zur Reichsstadt", Rang::ALLE.map(Seite::Rang).to_vec()), ("Taler ausgeben", thema(&[T::Vorhaben, T::Feste, T::Meister, T::Bulle]))]
            }
            Kapitel::Maus => vec![("", thema(&[T::Waehlen, T::Kamera, T::Werkzeughand, T::Zeichen]))],
        }
    }
}
impl Seite {
    /// The whole book from front to back.
    #[cfg(any(test, werkzeug))]
    pub fn alle() -> Vec<Seite> {
        let mut v: Vec<Seite> = Kapitel::ALLE.into_iter().flat_map(|k| std::iter::once(Seite::Kapitel(k)).chain(k.inhalt().into_iter().flat_map(|g| g.1))).collect();
        let mut da = std::collections::HashSet::new();
        v.retain(|s| da.insert(*s));
        v
    }
    /// The chapter it belongs to.
    pub fn kapitel(self) -> Kapitel {
        match self {
            Seite::Kapitel(k) => k,
            Seite::Bau(_) => Kapitel::Bauten,
            Seite::Ware(_) => Kapitel::Waren,
            Seite::Rang(_) => Kapitel::Raenge,
            Seite::Thema(_) => Kapitel::ALLE[1..].iter().copied().find(|k| k.inhalt().iter().any(|g| g.1.contains(&self))).unwrap_or(Kapitel::Alles),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Seite::Kapitel(k) => k.name(),
            Seite::Bau(a) => a.name(),
            Seite::Ware(x) => x.name(),
            Seite::Rang(r) => r.name(),
            Seite::Thema(x) => x.name(),
        }
    }
    pub fn zeichen(self) -> Zeichen {
        match self {
            Seite::Kapitel(k) => k.zeichen(),
            Seite::Bau(a) if a.burgteil() => z("bau", "burg"),
            Seite::Bau(a) => ("bau", crate::tafel::schluessel(a.name())),
            Seite::Ware(x) => ("ware", crate::tafel::schluessel(x.name())),
            Seite::Rang(r) => ("rang", crate::tafel::schluessel(r.name())),
            Seite::Thema(x) => x.zeichen(),
        }
    }
    /// Whether it is already there to be used. What is not stands in the book as well, only paler.
    pub fn offen(self, welt: &Welt) -> bool {
        match self {
            Seite::Bau(Art::Burg) => true,
            Seite::Bau(a) if a.burgteil() => welt.rang >= a.ab(),
            Seite::Bau(a) => welt.erlaubt(a) || welt.hat(a),
            Seite::Rang(r) => welt.rang >= r,
            _ => true,
        }
    }
    pub fn eintrag(self, welt: &Welt) -> Option<Eintrag> {
        Some(match self {
            Seite::Kapitel(_) => return None,
            Seite::Bau(a) => bau(a),
            Seite::Ware(x) => ware(x),
            Seite::Rang(r) => rang(r, welt),
            Seite::Thema(x) => thema(x),
        })
    }
}
impl Thema {
    pub fn name(self) -> &'static str {
        match self {
            T::Bauen => "Bauen",
            T::Betrieb => "Arbeiten lassen",
            T::Lagern => "Lagern",
            T::Tragen => "Tragen",
            T::Abreissen => "Abreißen",
            T::Essen => "Essen",
            T::Waerme => "Heizen",
            T::Not => "Not und Krankheit",
            T::Laune => "Laune",
            T::Zuzug => "Zuzug",
            T::Arbeit => "Wer arbeitet wo",
            T::Bitten => "Bitten am Tor",
            T::Tag => "Ein Tag",
            T::Jahr => "Ein Jahr",
            T::Gebiete => "Gebiete",
            T::Adern => "Adern",
            T::Wald => "Wald",
            T::Boden => "Ackerboden",
            T::Markttag => "Markttag",
            T::Preise => "Preise",
            T::Verkaufen => "Verkaufen",
            T::Bestellen => "Bestellen",
            T::Winterkohl => "Kohl auf Borg",
            T::Sold => "Sold und Beutel",
            T::Leben => "Wiege und Alter",
            T::Streng => "Strenger Winter",
            T::Winterfragen => "Der Winter fragt",
            T::Fehde => "Fehde",
            T::Haendler(g) => g.name(),
            T::Strassen => "Straßen",
            T::Ring => "Mauerring",
            T::Raeuber => "Räuber",
            T::Diebe => "Diebe",
            T::Wachen => "Wachen",
            T::Feuer => "Feuer",
            T::Nachbarn => "Nachbarn",
            T::Vorhaben => "Große Vorhaben",
            T::Feste => "Feste",
            T::Meister => "Baumeister auf Zeit",
            T::Bulle => "Zuchtbulle",
            T::Waehlen => "Wählen und schließen",
            T::Kamera => "Umschauen",
            T::Werkzeughand => "Haus in der Hand",
            T::Zeichen => "Alle Zeichen",
        }
    }
    fn zeichen(self) -> Zeichen {
        match self {
            T::Bauen => z("knopf", "bauen"),
            T::Betrieb => z("lage", "arbeitet"),
            T::Lagern => z("lage", "voll"),
            T::Tragen => z("knopf", "karre"),
            T::Abreissen => z("knopf", "abriss"),
            T::Essen => z("grund", "satt"),
            T::Waerme => z("grund", "warm"),
            T::Not => z("grund", "krank"),
            T::Laune => z("grund", "dank"),
            T::Zuzug => z("grund", "koffer"),
            T::Arbeit => z("lage", "keinehand"),
            T::Bitten => z("knopf", "frage"),
            T::Tag => z("zeit", "sonnenuhr"),
            T::Jahr => z("zeit", "herbst"),
            T::Gebiete => z("knopf", "karte"),
            T::Adern => z("knopf", "schuerfer"),
            T::Wald => z("knopf", "setzling"),
            T::Boden => z("knopf", "boden"),
            T::Markttag => z("knopf", "markt"),
            T::Preise => z("ware", "taler"),
            T::Verkaufen => z("ware", "bretter"),
            T::Bestellen => z("knopf", "wunsch"),
            T::Winterkohl => z("zeit", "winter"),
            T::Sold => z("grund", "keinsold"),
            T::Leben => z("grund", "wiege"),
            T::Streng => z("zeit", "zapfen"),
            T::Winterfragen => z("zeit", "winter"),
            T::Fehde => z("grund", "wappen0"),
            T::Haendler(g) => z("gesicht", texte::gastbild(g)),
            T::Strassen => z("bau", "pflaster"),
            T::Ring => z("knopf", "ring"),
            T::Raeuber => z("gesicht", "raeuber"),
            T::Diebe => z("gesicht", "dieb"),
            T::Wachen => z("gesicht", "wache"),
            T::Feuer => z("lage", "bau"),
            T::Nachbarn => z("grund", "wort"),
            T::Vorhaben => z("bau", "glockenturm"),
            T::Feste => z("knopf", "fest"),
            T::Meister => z("bau", "zierde0"),
            T::Bulle => z("gesicht", "bulle"),
            T::Waehlen => z("zeiger", "hand_64"),
            T::Kamera => z("zeiger", "greifen_64"),
            T::Werkzeughand => z("zeiger", "bauen_64"),
            T::Zeichen => z("lage", "wartet"),
        }
    }
}
/// One piece of work: what goes in, how long it takes one pair of hands, what comes out.
fn rezeptreihe((d, ein, aus): Rezept) -> Vec<Stueck> {
    let mut v = vec![];
    for (k, &(x, n)) in ein.iter().enumerate() {
        if k > 0 {
            v.push(Plus);
        }
        v.push(w(x, n));
    }
    if d > 0. {
        v.push(dauer(d));
    }
    v.push(Pfeil);
    v.extend(aus.iter().map(|&(x, n)| w(x, if n > 0 { n.to_string() } else { String::new() })));
    v
}
/// The way of a good up to here: from field, forest or rock through every workshop.
pub fn herkunft(x: Ware) -> Vec<Stueck> {
    let Some(a) = x.woher().next() else {
        return x.haendler().map(|g| t(T::Haendler(g))).chain([Pfeil, w(x, "")]).collect();
    };
    let r = a.arbeiten().into_iter().find(|r| r.2.iter().any(|y| y.0 == x)).unwrap_or((0., &[], &[]));
    let mut v = r.1.first().map_or(vec![], |&(y, _)| {
        let mut v = herkunft(y);
        v.push(Pfeil);
        v
    });
    // Other ways are the same good from somebody else.
    v.extend([b(a), Pfeil, w(x, "")]);
    v
}
/// And on from here, one way for each use, until it is used up.
pub fn verbleib(x: Ware) -> Vec<Vec<Stueck>> {
    let mut wege = vec![];
    for a in x.wohin() {
        for r in a.arbeiten().into_iter().filter(|r| r.1.iter().any(|y| y.0 == x)) {
            for &(aus, _) in r.2 {
                let mut weiter = verbleib(aus);
                // Where the ways part, its own page goes on.
                if weiter.len() > 1 {
                    weiter.clear();
                }
                let kopf = || vec![Pfeil, b(a), Pfeil, w(aus, "")];
                if weiter.is_empty() {
                    wege.push(kopf());
                }
                for rest in weiter {
                    wege.push(kopf().into_iter().chain(rest).collect());
                }
            }
        }
    }
    let ziel = match x {
        _ if x.essbar() => vec![T::Essen],
        Ware::Brennholz | Ware::Kohle => vec![T::Waerme],
        Ware::Tuch => vec![T::Waerme, T::Laune],
        Ware::Bier => vec![T::Laune],
        Ware::Wein => vec![T::Feste],
        Ware::Waffen => vec![T::Wachen],
        Ware::Werkzeug => vec![T::Betrieb],
        _ => vec![],
    };
    if !ziel.is_empty() {
        let durch = (x == Ware::Bier).then_some([Pfeil, b(Art::Taverne)]);
        wege.push(durch.into_iter().flatten().chain([Pfeil]).chain(ziel.into_iter().map(t)).collect());
    }
    wege
}
fn ware(x: Ware) -> Eintrag {
    let mut reihen = vec![];
    if x.woher().next().is_some() {
        reihen.push(reihe("Woher", herkunft(x)));
    } else {
        reihen.push(reihe("Woher", x.haendler().map(|g| t(T::Haendler(g))).chain([Pfeil, w(x, "")]).collect()));
    }
    let wege = verbleib(x);
    if !wege.is_empty() {
        let mut v = vec![];
        for (k, weg) in wege.into_iter().enumerate() {
            if k > 0 {
                v.push(Zeile);
            }
            v.push(w(x, ""));
            v.extend(weg);
        }
        reihen.push(reihe("Wohin", v));
    }
    let bauten: Vec<_> = x.verbaut_in().map(|a| zu(Seite::Bau(a), a.plan().preis.iter().find(|p| p.0 == x).map_or(0, |p| p.1))).collect();
    if x == Ware::Glas {
        reihen.push(reihe("Steckt in", vec![b(Art::Stadtkirche)]));
    } else if !bauten.is_empty() {
        reihen.push(reihe("Steckt in", bauten));
    }
    let mut preis = vec![];
    if x.haendler().next().is_some() {
        preis.extend([taler(x.wert() + 1), wort("kaufen bei")].into_iter().chain(x.haendler().map(|g| t(T::Haendler(g)))));
    }
    if x.kaeufer().next().is_some() {
        if !preis.is_empty() {
            preis.push(Zeile);
        }
        preis.extend([taler(x.wert()), wort("verkaufen an")].into_iter().chain(x.kaeufer().map(|g| t(T::Haendler(g)))));
    }
    reihen.push(reihe("Preis", preis));
    reihen.push(reihe(
        "Auf einmal",
        vec![
            Bild(z("knopf", "schuh"), x.last().to_string(), "So viel trägt einer"),
            zu(Seite::Bau(Art::Karrenschuppen), fuhrlast(x, false)),
            zu(Seite::Bau(Art::Ochsenstall), fuhrlast(x, true)),
        ],
    ));
    if let Some(n) = x.haltbar() {
        reihen.push(reihe(
            "Hält",
            vec![Bild(z("lage", "wartet"), format!("ab der {n}. Nacht verdirbt 1 von {VERDIRBT}"), "In jeder weiteren Nacht wieder"), Zeile, b(Art::Keller), wort("hier nie")],
        ));
    }
    let text = match x {
        Ware::Stamm => format!(
            "Kommt nur vom Holzfäller. Einer trägt einen einzigen Stamm. Karren und Ochsen lohnen sich also zuerst im Wald. Bei {STAPEL} Stämmen im Hof fällt der Holzfäller nichts mehr, bis jemand abholt."
        ),
        Ware::Brennholz => format!(
            "Aus einem Stamm werden {}. Jede Familie heizt damit, auch Schmiede und Braukeller brauchen es. Im Winter verbrennt ein Haus rund {}-mal so viel wie im Sommer.",
            SPALTEN.1,
            (HEIZT[3] / HEIZT[1]).round()
        ),
        Ware::Bretter => {
            "Fast jedes Haus braucht Bretter, und jedes angekokelte auch. Verkaufen lassen sie sich an drei von vier Händlern. Die Baustellen holen sich zuerst, was sie brauchen."
                .into()
        }
        Ware::Stein => format!("Für Mühle, Werkstätten, Straßen und Mauern. Einer trägt nur einen Stein. Bei {STAPEL} Steinen im Hof macht der Steinbruch Pause."),
        Ware::Korn => "Geerntet wird einmal im Jahr. Das muss für Mühle und Braukeller bis zur nächsten Ernte reichen. Bier und Brot nehmen sich gegenseitig das Korn weg.".into(),
        Ware::Mehl => "Nur ein Zwischenschritt: Essen kann man es nicht. Im Freien verdirbt es nach einem Tag, im Lager nie.".into(),
        Ware::Brot => format!("Eine Ladung macht {JE_LAST:.0} Leute satt. Bei mehr als einem Tag Vorrat lohnt sich ein Keller."),
        Ware::Kohl => format!("Wächst in den Gärten der Wohnhäuser, bis {BEET} im Jahr und Haus. Er verdirbt nie und ist damit der einfachste Wintervorrat."),
        Ware::Fisch => "Gibt es das ganze Jahr, im Winter weniger. Was ihr nicht gleich esst, gehört in den Keller oder ins Salz.".into(),
        Ware::Salzfisch => "Verdirbt nie. Auf den Tisch kommt er zuletzt, denn gegessen wird zuerst, was schnell schlecht wird. Räuber mögen ihn auch.".into(),
        Ware::Bier => "Bier gibt es nur in der Taverne. Es hebt die Laune für ein paar Tage. Ab dem Rang „Dorf“ drückt fehlendes Bier die Stimmung.".into(),
        Ware::Wolle => "Braucht im Dorf niemand. Sie ist zum Verkaufen da, am besten an die Tuchhändlerin.".into(),
        Ware::Eisen => "Aus dem Stollen, wenn darunter eine Eisenader liegt, sonst vom Händler. Der Schmied macht daraus Werkzeug oder Waffen.".into(),
        Ware::Werkzeug => format!(
            "Jeder Arbeitsplatz außer der Schmiede nutzt sein Werkzeug langsam ab und holt sich dann ein neues. Hat das Dorf schon einmal Werkzeug gemacht und fehlt es nun, dauert dort alles {}-mal so lange.",
            komma(STUMPF)
        ),
        Ware::Waffen => "Jede Wache braucht eine Waffe. Am Turm bestellst du eine zweite als Rüstung. Ohne Spieß bleiben die Fäuste.".into(),
        Ware::Salz => "Macht hier niemand. Bestell es, bevor der Fisch verdirbt.".into(),
        Ware::Tuch => {
            format!("Macht hier niemand. Eine Familie in neuem Tuch heizt nur halb so viel und freut sich {} Tage lang darüber. Ab 60 Leuten murren die ohne.", regeln::JAHRESZEIT)
        }
        Ware::Wein => "Ein Fass reicht für ein Fest mit dem ganzen Dorf. Sobald eins da ist, steht der Knopf dafür unten in der Leiste.".into(),
        Ware::Kohle => "Brennt dreimal so lange wie Brennholz. Kommt nur aus einer Kohlenader.".into(),
        Ware::Glas => "Nur für die Fenster der Stadtkirche. Kein Händler hat es von selbst dabei. Bestell es.".into(),
    };
    let wendelin = match x {
        Ware::Stamm => "Zu zweit trägt man ihn leichter. Man muss sich nur einig sein, wohin.",
        Ware::Brennholz => "Einmal hab ich im Dunkeln nachgelegt. Es war mein Hocker.",
        Ware::Bretter => "Ein gerades Brett ist etwas Schönes. Ich hab mal eins gesehen.",
        Ware::Stein => "Steine beschweren sich nie. Ich beschwere mich gern für sie mit.",
        Ware::Korn => "Entweder Brot oder Bier. Ich hab schon Ehen daran scheitern sehen.",
        Ware::Mehl => "Einmal geniest, und zwei Tage lang hat man mich für meinen Großvater gehalten.",
        Ware::Brot => "Die Kruste ist das Beste. Das Innere ist nur da, damit sie nicht umfällt.",
        Ware::Fisch => "Er schaut einen an, bis zuletzt. Ich esse ihn mit geschlossenen Augen.",
        Ware::Salzfisch => "Hält ewig. Ich hab einen von meinem Vorgänger. Wir grüßen uns.",
        Ware::Kohl => "Ich sage nichts. Ich habe schon alles über Kohl gesagt, und meistens hinterher.",
        Ware::Bier => "Aus demselben Korn wie Brot, nur mit besserer Laune.",
        Ware::Wolle => "Kratzt. Das Schaf sagt nie, ob es das vorher wusste.",
        Ware::Eisen => "Ich hab es gebissen, um zu sehen, ob es echt ist. Es war echt. Der Zahn auch.",
        Ware::Werkzeug => "Wem hab ich den Hammer geliehen? Der Schmied sucht ihn.",
        Ware::Waffen => "Bitte mit dem spitzen Ende zu den anderen. Man muss es dazusagen.",
        Ware::Salz => "Ein Sack Salz, und plötzlich ist jeder in der Familie Koch.",
        Ware::Tuch => "Mein Rock hat schon drei Herren gehabt. Ich glaube, der zweite ist noch drin.",
        Ware::Wein => "Ich rieche am Becher und sage „Südhang“. Bis jetzt hat keiner nachgefragt.",
        Ware::Kohle => "Man fasst sie einmal an, und die ganze Woche weiß jeder, wo man sich gekratzt hat.",
        Ware::Glas => "Das ist Glas? Ich bin schon dreimal dagegengelaufen und hab mich jedes Mal entschuldigt.",
    };
    Eintrag { titel: x.name().into(), kurz: String::new(), ab: None, reihen, text, wendelin: wendelin.into() }
}
fn preisreihe(preis: &[(Ware, u16)], tal: i32) -> Vec<Stueck> {
    let mut v: Vec<_> = preis.iter().map(|&(x, n)| w(x, n)).collect();
    if tal > 0 {
        v.push(taler(tal));
    }
    v
}
fn bauzeit(muehe: f32) -> Vec<Stueck> {
    let mit = |sek: f32, wer: &str| Bild(z("zeit", "sonnenuhr"), format!("{} {wer}", uhr(sek)), "So lange dauert es, gemessen an der Sonnenuhr");
    vec![mit(muehe, "allein"), mit(muehe / 4., "zu viert")]
}
fn bau(a: Art) -> Eintrag {
    use Art::*;
    let p = a.plan();
    let mut reihen = vec![];
    let mut arbeit = vec![];
    for r in a.arbeiten() {
        if !arbeit.is_empty() {
            arbeit.push(Zeile);
        }
        if a == Acker {
            // From the poorest to the best soil.
            let [arm, gut] = [KARG, SATT].map(|x| (GARBEN * x).round());
            arbeit.extend([Bild(z("zeit", "herbst"), String::new(), "Einmal im Jahr, im Herbst"), Pfeil, w(Ware::Korn, format!("{arm} bis {gut}"))]);
            continue;
        }
        if a == Weide {
            arbeit.push(Bild(z("zeit", "fruehling"), String::new(), "Einmal im Jahr, im Mai"));
        }
        if a == Wohnhaus {
            arbeit.push(Bild(z("zeit", "herbst"), String::new(), "Einmal im Jahr, im Herbst"));
        }
        if a == Holzfaeller && r.1.is_empty() {
            arbeit.push(t(T::Wald));
        }
        if a == Stollen {
            arbeit.push(t(T::Adern));
        }
        arbeit.extend(rezeptreihe(r));
    }
    if !arbeit.is_empty() {
        reihen.push(reihe(if a == Wohnhaus { "Garten" } else { "Arbeit" }, arbeit));
    }
    if a == Wohnhaus {
        reihen.push(reihe("Darin", vec![leute("3 bis 5")]));
    }
    if matches!(p.weise, Weise::Fuhre) {
        let ochse = a == Ochsenstall;
        reihen.push(reihe("Trägt", [Ware::Stamm, Ware::Bretter, Ware::Brot].map(|x| w(x, fuhrlast(x, ochse))).into()));
    }
    match a {
        Weg => {
            for d in [Decke::Kies, Decke::Pflaster] {
                let i = d as usize;
                reihen.push(reihe(
                    ["Kies", "Pflaster"][i],
                    vec![Bild(z("bau", ["kiesweg", "pflaster"][i]), String::new(), ["Kies", "Pflaster"][i]), w(Ware::Stein, 1), wort(format!("je {:.0} m", JE_STEIN[i]))],
                ));
            }
            reihen.push(reihe("Schneller", vec![t(T::Strassen)]));
        }
        Mauer | Tor | Eckturm => {
            for s in 0..=regeln::ring::hoechste(a) {
                let Some((preis, muehe)) = regeln::ring::kosten(a, s) else { continue };
                let mut v = preisreihe(preis, 0);
                v.push(bauzeit(muehe).remove(0));
                reihen.push(reihe(["Aus Holz", "Aus Stein", "Wehrgang"][s as usize], v));
            }
        }
        Stadtkirche => reihen.extend(kirche()),
        Burg => reihen.push(reihe("Ausbau", Art::BURG.map(b).into())),
        _ => {
            let mut v = preisreihe(p.preis, a.taler());
            v.extend(bauzeit(p.muehe));
            reihen.push(reihe("Bau", v));
        }
    }
    if a.anbau() {
        reihen.push(reihe("Steht an", p.an.iter().map(|&x| b(x)).collect()));
    }
    let an: Vec<_> = Art::ALLE.into_iter().filter(|x| x.plan().an.contains(&a)).map(b).collect();
    if !an.is_empty() {
        reihen.push(reihe("Anbauten", an));
    }
    if a.lager() || matches!(a, Taverne | Wohnhaus) {
        reihen.push(reihe("Platz für", vec![Bild(z("lage", "voll"), format!("{} Ladungen", a.platz()), "So viel passt hinein")]));
    }
    if a == Weide {
        reihen.push(reihe("Mehr Wolle", vec![t(T::Bulle), Pfeil, w(Ware::Wolle, bulle::WOLLE)]));
    }
    if a == Gaestehaus {
        let [pilger, bote, haendler] = gasthaus::BETT;
        reihen.push(reihe(
            "Zahlen",
            vec![
                Bild(z("gesicht", "fremd_pilger"), String::new(), "Pilger"),
                Klebt,
                taler(pilger),
                Bild(z("gesicht", "fremd_bote"), String::new(), "Boten und Reisende"),
                Klebt,
                taler(bote),
                Bild(z("gesicht", texte::gastbild(Gast::Kraemer)), String::new(), "Händler"),
                Klebt,
                taler(haendler),
                Zeile,
                Bild(z("grund", "satt"), String::new(), "Abendbrot"),
                Klebt,
                taler(format!("+{}", gasthaus::ZEHRUNG)),
                wort("mit Abendbrot"),
            ],
        ));
        reihen.push(reihe("Mehr Gäste", vec![t(T::Strassen), b(Glockenturm), b(Stadtkirche), t(T::Meister)]));
    }
    // Several goods at their work go the same ways: a click leads to whatever helps or hinders.
    let mut schneller: Vec<Stueck> = match a {
        Backstube | Braukeller => vec![b(Brunnenhaus), w(Ware::Werkzeug, "")],
        // The smith never waits for a tool: he makes his own as he goes.
        Schmiede => vec![t(T::Laune)],
        _ if p.haende > 0 && !matches!(a, Wachturm | Taverne | Gaestehaus) => vec![w(Ware::Werkzeug, ""), t(T::Laune)],
        Brunnenhaus => vec![b(Backstube), b(Braukeller), t(T::Not)],
        Glockenturm | Marktkreuz => vec![t(T::Preise), t(T::Markttag)],
        Wachturm => vec![w(Ware::Waffen, ""), t(T::Wachen)],
        Taverne => vec![w(Ware::Bier, ""), t(T::Laune)],
        Gaestehaus => vec![t(T::Markttag)],
        Marktplatz | Gaestekammer => vec![t(T::Markttag), t(T::Zuzug)],
        Vorposten => vec![t(T::Gebiete)],
        Mauer | Tor | Eckturm => vec![t(T::Ring), t(T::Raeuber), t(T::Diebe)],
        Bergfried | Palas | Rundtuerme | Stadtburg => vec![t(T::Raeuber), b(Burg)],
        Burg => vec![t(T::Bitten), t(T::Vorhaben)],
        Lager | Keller => vec![t(T::Lagern), t(T::Diebe)],
        Wohnhaus => vec![t(T::Zuzug), t(T::Essen), t(T::Waerme)],
        _ => vec![],
    };
    // Who works there and what makes them quicker is one line, right below the work itself.
    let mit = p.haende > 0 && !matches!(a, Wachturm | Taverne | Gaestehaus);
    if !schneller.is_empty() && !mit {
        reihen.push(reihe("Siehe auch", std::mem::take(&mut schneller)));
    }
    if p.haende > 0 {
        let mut v = vec![leute(p.haende)];
        if mit {
            v.push(wort("schneller mit"));
            v.append(&mut schneller);
        }
        let da = reihen.iter().position(|r| r.was == "Arbeit").map_or(0, |i| i + 1);
        reihen.insert(da, reihe("Stellen", v));
    }
    let viertel = |x: f32| prozent(1. - x);
    let text = match a {
        Burg => format!("Familien ohne Haus schlafen in der Burghalle. Klick auf die Burg für Bitten, Vorhaben und Ausbau. Jede Stufe bringt {BURGKELLER} Lagerplätze. Bis zum Baubeginn kannst du den Ausbau absagen."),
        Lager => "Hierhin kommt, was übrig ist, und hier holt jeder, was er braucht. Kurze Wege zählen: Bau das Lager neben die Werkstätten. Ist es übervoll, lockt das Diebe.".into(),
        Wohnhaus => "Jedes Haus nimmt eine Familie auf. Ein leeres Haus ist die Einladung für die nächste. Im Garten wächst Kohl, geerntet wird im Herbst.".into(),
        Forsthuette => format!("Allein tut sie nichts. Sie trägt bis zu {ANBAUTEN} Anbauten, und die machen die Arbeit. Bau sie an den Waldrand."),
        Uferhaus => format!("Allein tut es nichts. Es muss nah am Wasser stehen und trägt bis zu {ANBAUTEN} Anbauten."),
        Bauernhof => format!("Acker und Weide dürfen höchstens {:.0} m vom Hof liegen. Mit Stall sind bis zu {ANBAUTEN} Anbauten möglich.", Acker.plan().weit),
        Berghuette => format!("Allein tut sie nichts. Sie muss nah an Fels oder an einer Ader stehen und trägt bis zu {ANBAUTEN} Anbauten."),
        Handwerkerhaus => format!("Allein tut es nichts. Bis zu {ANBAUTEN} Werkstätten lehnen sich daran."),
        Holzfaeller => format!("Fällt Bäume im Umkreis von {REVIER:.0} m und hackt Brennholz, je nachdem, was gerade fehlt. Den Kreis ziehst du mit der Maus in einen anderen Wald. Liegen {STAPEL} Stämme im Hof, wartet er, bis jemand abholt."),
        Saege => "Sie braucht Stämme vom Holzfäller. Steht sie auf „bei Bedarf“, hört sie auf, sobald genug Bretter da sind, und lässt dir das Holz.".into(),
        Foerster => format!("Setzt junge Bäume, zuerst wo gefällt wurde. Nach etwa {:.0} Tagen sind sie groß genug für die Axt.", ((regeln::land::REIF - regeln::land::SETZLING) / regeln::land::ZUWACHS).round()),
        Fischer => format!("Zwei Leute angeln vom Steg, ein Korb fasst drei Fische. Auf dem Eis hacken sie sich ein Loch. Dort dauert es {}-mal so lange.", komma(WINTERGEDULD)),
        Salzerei => "Macht aus Fisch etwas, das nie verdirbt. Salz gibt es nur vom Händler. Bestell es rechtzeitig vor dem Winter.".into(),
        Acker => "Gesät wird im Frühling, bis zum zweiten Sommertag und wieder im Herbst. Ein neuer Acker darf einen Tag länger. Herbstsaat ist schon am dritten Sommertag reif. Was im Winter noch steht, ist verloren. Wie viel wächst, hängt vom Boden ab.".into(),
        Weide => format!("Im Mai scheren wir die Schafe. Das gibt {SCHUR} Wolle. Dann wächst sie wieder nach."),
        Ochsenstall => "Ein Ochse mit Wagen schleppt vor allem Schweres: Stämme, Stein und Korn. Auf fester Straße geht es noch einmal deutlich schneller.".into(),
        Steinbruch => format!("Muss am Fels stehen. Der Fels geht nie aus. Liegen {STAPEL} Steine im Hof, wartet er, bis jemand abholt."),
        Stollen => "Muss auf einer Ader stehen. Die Ader bestimmt, ob Eisen oder Kohle herauskommt. Ist sie leer, ist Schluss: Dann reiß ihn ab und nimm das Holz mit.".into(),
        Muehle => "Ein Müller mahlt Korn, eines nach dem anderen. Eine Backstube darf direkt an die Mühle gebaut werden. Das spart den Weg.".into(),
        Backstube => format!("Der Bäcker fängt schon um {BACKZEIT:.0} Uhr an und hört früher auf, wenn genug Brot da ist. Mit einem Brunnenhaus im Dorf ist er {} schneller.", viertel(AM_BRUNNEN)),
        Schmiede => "Werkzeug oder Waffen stellst du am Haus ein. Fehlt der Wache etwas und liegen mindestens zwei Werkzeuge bereit, macht der Schmied von selbst Waffen.".into(),
        Braukeller => format!("Braut Bier für die Taverne. Mit einem Brunnenhaus im Dorf geht es {} schneller. Behalt das Korn im Auge.", viertel(AM_BRUNNEN)),
        Taverne => "Der Wirt schenkt ab 17 Uhr aus, solange Bier da ist. Abends wird hier getuschelt: über Räuber, Diebe und Adern, die noch keiner kennt.".into(),
        Gaestekammer => "Händler schlafen hier und handeln am nächsten Tag noch bis Mittag. An Markttagen findet eine Familie mehr zu uns.".into(),
        Gaestehaus => "Reisende kommen am Nachmittag und zahlen am Morgen. Fürs Abendbrot holt der Wirt Brot, Fisch oder Bier, aber nur, wenn das Dorf genug davon hat. Auch der Baumeister auf Zeit schläft hier, und zwar umsonst.".into(),
        Marktplatz => format!("Ohne ihn steht nur Pfiffig am Burgtor. Mit ihm kommen jeden vierten Tag {} Händler, ab dem Marktflecken {}. Und erst mit ihm darfst du pflastern.", kommen(Rang::Dorf), kommen(Rang::Marktflecken)),
        Karrenschuppen => format!("Zwei Leute mit Karren. Jeder schafft {}-mal so viel wie einer zu Fuß, auf Pflaster dazu viel schneller.", fuhrlast(Ware::Bretter, false) / Ware::Bretter.last()),
        Keller => "Fisch und Brot verderben hier nie. Er steht am Lager oder an der Taverne.".into(),
        Vorposten => "Du setzt ihn in ein Gebiet neben deinem. Ist er fertig, gehört das Gebiet dir, ohne Taler. Wo Räuber lagern, geht das nicht.".into(),
        Wachturm => "Vier Wachen. Jede braucht eine Waffe, jede zweite nimmt einen Bogen. Auf Wunsch gibt es eine zweite Waffe als Rüstung.".into(),
        Mauer => "Klick Ecke für Ecke, bis der Ring zu ist. Erst geschlossen hilft er. Später machst du ihn am Stück zu Stein und setzt einen Wehrgang darauf. Beides kannst du abblasen, solange niemand daran gebaut hat. Alle Zahlen gelten für ein Stück von etwa 5 m.".into(),
        Tor => "Ohne Tor kommt niemand mehr hinaus. Es setzt sich selbst dorthin, wo die Leute laufen. Räuber gehen meistens aufs Tor los, eines zwischen Steinmauern hält länger.".into(),
        Eckturm => "Setzt sich von selbst an die Ecken der Mauer und wird mit ihr zu Stein.".into(),
        Weg => "Klick auf einen Trampelpfad, dann leuchtet das Stück und zeigt, was es kostet. Oder zieh selbst eine Linie. Über einen Bach gehört die Brücke gleich dazu.".into(),
        Brunnenhaus => format!("Backstube und Braukeller arbeiten {} schneller. Wer Not leidet, wird nur halb so oft krank. Außerdem sind alle ein wenig stolz.", viertel(AM_BRUNNEN)),
        Glockenturm => "Jeder Händler nimmt zwei Ladungen mehr ab, bevor der Preis fällt. Außerdem sind alle ein wenig stolz.".into(),
        Marktkreuz => "Damit gibt es auch im Frühling einen Jahrmarkt und nicht nur im Herbst. Außerdem sind alle ein wenig stolz.".into(),
        Stadtkirche => "Gebaut wird Stück für Stück, und jedes Stück bezahlst du einzeln. Die Leute sammeln mit. Wer sonst keine Arbeit hat, hilft in der Bauhütte. Fertig macht sie das ganze Dorf froher.".into(),
        Bergfried | Palas | Rundtuerme | Stadtburg => {
            let i = Art::BURG.iter().position(|&x| x == a).unwrap_or(0) + 1;
            format!("Ausbaustufe {i} von {}. {}Sie bringt {BURGKELLER} Plätze mehr im Burgkeller, und Räuber trauen sich seltener her. Den Auftrag gibst du an der Burg.", Art::BURG.len(), if i > 1 { "Kommt nach der Stufe davor. " } else { "" })
        }
    };
    let wendelin = match a {
        Burg => "Ich wohne unter der Treppe. Man hört jeden. Jeden.",
        Bergfried => "Ganz oben zieht es. Ich weiß es, ich hab mich dort ausgesperrt.",
        Palas => "Ein Saal für Feste! Vorher haben wir im Stall getanzt. Die Kuh kann es besser.",
        Rundtuerme => "Zwei Türme, damit sich keiner einsam fühlt.",
        Stadtburg => "Wenn sie noch größer wird, brauch ich ein Pferd bis zum Abort.",
        Forsthuette => "Die Tür klemmt. Der Specht klopft trotzdem jedes Mal an.",
        Holzfaeller => "Sie rufen „Baum fällt“, damit man weiß, wo man nicht stehen soll. Ich steh immer woanders falsch.",
        Saege => "Den ganzen Tag dieses Geräusch. Nachts träum ich davon und wach in Scheiben auf.",
        Foerster => "Er gibt jedem Baum einen Namen. Im Herbst muss er viele Leute grüßen.",
        Uferhaus => "Wer hier wohnt, wird nie wieder ganz trocken. Ich war einmal zum Essen da.",
        Fischer => "Ich hab auch geangelt. Gefangen hab ich mein Hosenbein.",
        Salzerei => "Man riecht sie, bevor man sie sieht. Man riecht auch mich, wenn ich dort war.",
        Wohnhaus => "Innen riecht es nach Kohl. Außen auch, aber da ist mehr Platz.",
        Lager => "Alles hat seinen Platz. Nur ich steh immer im Weg.",
        Keller => "Siebzehn Stufen hinunter, achtzehn hinauf. Ich hab es dreimal gezählt.",
        Karrenschuppen => "Einmal hab ich mich hineingesetzt. Es ging bergab. Mehr sag ich nicht.",
        Bauernhof => "Der Hahn kräht um vier. Ich hab mit ihm geredet. Er kräht jetzt um drei.",
        Acker => "Ich hab der Vogelscheuche guten Morgen gesagt. Sie war netter als die meisten.",
        Weide => "Schafe zählen hilft beim Einschlafen. Ich musste geweckt werden, bei Schaf zwei.",
        Ochsenstall => "Er hört auf Gustav. Eigentlich hört er auf niemanden, aber er heißt so.",
        Muehle => "Man darf nicht zu nah hin, wenn sie sich dreht. Mein Hut war schon oben. Zweimal.",
        Berghuette => "Schöne Aussicht. Man sieht von hier aus genau, wie weit es nach Hause ist.",
        Steinbruch => "Jeden Tag machen sie aus großen Steinen kleine. Keiner hat mir je gesagt, warum das Arbeit ist.",
        Stollen => "Drinnen ist es dunkel, eng und still. Meine Base würde sofort einziehen.",
        Handwerkerhaus => "Drei Werkstätten an einem Haus. Dem in der Mitte ist immer warm.",
        Backstube => "Er wirft jeden Morgen einen Laib weg, weil er schief ist. Ich stehe zufällig jeden Morgen dort.",
        Schmiede => "Fass das nicht an, hat er gesagt. Danach hat er „siehst du“ gesagt.",
        Braukeller => "Ich prüfe jedes Fass. Danach prüfe ich, ob ich das Fass schon geprüft habe.",
        Marktplatz => "Ich wollte einen Eimer kaufen. Jetzt hab ich zwei Eimer und keine Schuhe.",
        Taverne => "Hier hört man alles zuerst. Am nächsten Morgen weiß man es nur nicht mehr.",
        Gaestekammer => "Ein Händler hat sich über das Bett beschwert. Es war der Schrank.",
        Gaestehaus => "Vor jeder Tür stehen Stiefel. Ich hab sie einmal alle sortiert, nach Größe. Das war falsch.",
        Vorposten => "Er schreibt, dort sei es sehr ruhig. Der Brief war vier Seiten lang.",
        Wachturm => "Sie sehen von oben alles. Bitte sag ihnen, dass ich nur kurz am Brunnen saß.",
        Mauer => "Ich fühl mich viel sicherer, seit ich weiß, auf welcher Seite ich bin.",
        Tor => "Nachts fragt einer „wer da“. Ich sag dann immer die Wahrheit, und er lässt mich trotzdem warten.",
        Eckturm => "Oben ist Platz für einen. Zu zweit muss man sich mögen.",
        Weg => "Früher blieb hier ein Schuh stecken. Heute nur noch Leute, wenn sie reden.",
        Brunnenhaus => "Seit es ein Dach hat, falle ich nur noch von vorne hinein.",
        Glockenturm => "Wenn sie läutet, fällt mir jedes Mal ein, was ich vergessen habe. Und sofort wieder heraus.",
        Marktkreuz => "Zweimal im Jahr kommen alle her. Danach zähle ich Hühner und Löffel.",
        Stadtkirche => "Der Baumeister sagt, sie wird höher als mein längster Satz.",
    };
    let ab = Some(a.ab()).filter(|r| *r > Rang::Weiler);
    Eintrag { titel: a.name().into(), kurz: texte::wozu(a).into(), ab, reihen, text, wendelin: wendelin.into() }
}
fn kirche() -> Vec<Reihe> {
    use regeln::kirche::{Abschnitt as A, GRUNDSTEIN, raten};
    let p = Art::Stadtkirche.plan();
    let mut v = vec![reihe("Grundstein", preisreihe(p.preis, GRUNDSTEIN))];
    let mut rest = vec![];
    for (teil, stufe) in [(A::Chor, 1), (A::Langhaus, 2), (A::Dach, 4), (A::Turm, 4), (A::Glocken, 5)] {
        let r = raten(Some(teil), stufe);
        let [klein, viel] = [r.iter().map(|x| x.1).min(), r.iter().map(|x| x.1).max()].map(Option::unwrap_or_default);
        rest.push(Bild(z("bau", crate::tafel::kirchenbild(teil)), String::new(), texte::kirchenteil(teil).0));
        rest.push(Klebt);
        rest.push(taler(if klein == viel { klein.to_string() } else { format!("{klein} bis {viel}") }));
    }
    v.push(reihe("Danach", rest));
    v
}
/// How a condition of a rank looks: its sign, and where one reads more.
fn bedingung(was: &str) -> (Stueck, &'static str) {
    match was {
        "leute" => (t(T::Zuzug), "Leute"),
        "satt" => (t(T::Essen), "alle satt"),
        "warm" => (t(T::Waerme), "alle warm"),
        "dach" => (b(Art::Wohnhaus), "alle unter eigenem Dach"),
        "gewerke" => (t(T::Arbeit), "verschiedene Gewerke an der Arbeit"),
        "winter" => (Bild(z("zeit", "winter"), String::new(), "Winter"), "ein Winter ohne Not"),
        "strasse" => (t(T::Strassen), "der Hauptstraße fest"),
        "ring" => (t(T::Ring), "ein geschlossener Mauerring"),
        "vorhaben" => (t(T::Vorhaben), "große Vorhaben fertig"),
        "burg" => (b(Art::Burg), "Stufen an der Burg"),
        "land" => (t(T::Gebiete), "Gebiete, also das ganze Tal"),
        "ansehen" => (t(T::Nachbarn), "Ansehen bei den Nachbarn zusammen"),
        "kirche" => (b(Art::Stadtkirche), "Teile der Stadtkirche"),
        _ => (t(T::Laune), "der Familien froh"),
    }
}
fn rang(r: Rang, welt: &Welt) -> Eintrag {
    let mut reihen = vec![];
    for frei in [false, true] {
        if frei && r != Rang::Reichsstadt {
            continue;
        }
        let mut v = vec![];
        for x in welt.bedingungen_fuer(r, frei) {
            let (bild, text) = bedingung(x.was);
            let ganz = matches!(x.was, "satt" | "warm" | "dach" | "winter" | "ring");
            let teil = matches!(x.was, "froh" | "strasse");
            if !v.is_empty() {
                v.push(Zeile);
            }
            v.push(bild);
            v.push(wort(if ganz {
                gross(text)
            } else if teil {
                format!("{} {text}", prozent(x.soll))
            } else if x.was == "vorhaben" && x.soll == 1. {
                "1 großes Vorhaben fertig".into()
            } else {
                format!("{} {text}", x.soll)
            }));
            // How far we are, as long as it still matters.
            if welt.naechster_rang() == Some(r) && frei == (r == Rang::Reichsstadt && welt.geschichte.frei > 0) {
                if x.ist >= x.soll {
                    v.push(Bild(z("knopf", "ja"), String::new(), "Geschafft"));
                } else if !ganz {
                    v.push(wort(format!("(jetzt {})", if teil { prozent(x.ist) } else { x.ist.to_string() })));
                }
            }
        }
        if !v.is_empty() {
            reihen.push(reihe(
                if r != Rang::Reichsstadt {
                    "Dafür nötig"
                } else if frei {
                    "Dann"
                } else {
                    "Erst: freie Stadt"
                },
                v,
            ));
        }
    }
    let neu: Vec<_> = Art::ALLE.into_iter().filter(|a| *a != Art::Burg && a.ab() == r).map(b).collect();
    if !neu.is_empty() {
        reihen.push(reihe("Bringt", neu));
    }
    let (text, wendelin) = match r {
        Rang::Weiler => (
            "So fängt es an. Neue Meister kommen einer nach dem anderen ans Tor, nie alle auf einmal. Bau, was der letzte wollte, dann kommt bald der nächste.",
            "Vier Häuser und ein Huhn. Das Huhn hat das Sagen.",
        ),
        Rang::Hofdorf => (
            "Für die ersten Taler gibt es jetzt das Brunnenhaus. Geprüft wird jeden Tag um 17 Uhr, frühestens am dritten. Es müssen alle Punkte zugleich stimmen. Nur eine kalte Stube, und es wird morgen.",
            "Ab jetzt heißen wir Dorf. Fast. Vorn steht noch Hof.",
        ),
        Rang::Dorf => (
            "Jetzt kommen Markt, Taverne, Wachturm und der Glockenturm. Es kommen aber auch Räuberbanden.",
            "Vierzig Leute, und jeder weiß alles besser. Endlich ein richtiges Dorf.",
        ),
        Rang::Marktflecken => (
            "Ein Winter ohne Not heißt: Keine Familie bleibt zwei Abende hungrig, keine friert einen ganzen Tag. Jetzt darfst du Mauern bauen, die Nachbarn melden sich, und zu jedem Markt kommt ein Händler mehr.",
            "Marktflecken! Der Fleck auf meinem Hemd ist schon da.",
        ),
        Rang::Stadt => {
            ("Jetzt darf die Stadtkirche beginnen. Die Mauer muss ringsum geschlossen sein, ein Tor gehört dazu.", "Stadtluft macht frei. Unsere macht erst mal Husten.")
        }
        Rang::Reichsstadt => (
            "Das geht in zwei Schritten: Erst wird die Stadt frei, dann kommt die Kirche dazu. Mehr kann ein Ort hier nicht werden.",
            "Der Kaiser kennt uns! Er hat gefragt, wo das ist.",
        ),
    };
    Eintrag { titel: r.name().into(), kurz: format!("Rang {} von {}.", r as usize + 1, Rang::ALLE.len()), ab: None, reihen, text: text.into(), wendelin: wendelin.into() }
}
fn gross(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
}
fn jahreszeiten(f: impl Fn(usize) -> String) -> Vec<Stueck> {
    (0..4).map(|i| Bild(z("zeit", ["fruehling", "sommer", "herbst", "winter"][i]), f(i), texte::JAHRESZEIT[i])).collect()
}
/// Reasons for a mood, each with its weight.
fn gruende(v: &[(Grund, f32)]) -> Vec<Stueck> {
    v.iter().map(|&(g, n)| Stueck::Wiegt(("grund", crate::tafel::grund(g)), texte::grund(g), g.wiegt(n))).collect()
}
fn zeichenliste(v: &[(&'static str, &'static str, &'static str)]) -> Vec<Stueck> {
    v.iter().map(|&(o, n, was)| Stueck::Zelle(z(o, n), was)).collect()
}
fn lohn(v: &[Anliegen]) -> Vec<Stueck> {
    v.iter()
        .flat_map(|&a| {
            let (o, n) = crate::tafel::anliegen(a);
            [Bild((o, n), String::new(), texte::bitte(a)), Klebt, taler(a.lohn())]
        })
        .collect()
}
/// How much faster than on a dry trail, or on a wet one.
fn flott(karre: bool, decke: Decke, nass: f32) -> String {
    let i = decke as u8 + 1;
    format!("+{:.0} %", (schwung(1., i, karre, nass) / schwung(1., 0, karre, nass) - 1.) * 100.)
}
fn thema(x: Thema) -> Eintrag {
    let (kurz, reihen, text, wendelin): (&str, Vec<Reihe>, String, &str) = match x {
        T::Bauen => (
            "Vom Bauplatz zum Haus.",
            vec![reihe(
                "Der Reihe nach",
                vec![
                    Bild(z("zeiger", "axt_64"), String::new(), "Bäume auf dem Bauplatz fallen zuerst"),
                    Pfeil,
                    Bild(z("lage", "wartet"), String::new(), "Freie Leute tragen das Material hin"),
                    Pfeil,
                    Bild(z("lage", "bau"), String::new(), "Dann wird gebaut"),
                    leute("bis zu 4"),
                ],
            ),
            reihe("Vorbauen", vec![Bild(z("knopf", "bauen"), String::new(), "„Ich kenne das“, bei den Tälern"), Pfeil, Bild(z("rang", "weiler"), String::new(), "Alles, was der Rang erlaubt"), wort("alles, was der Rang erlaubt")])],
            "Zuerst fallen die Bäume auf dem Platz, dann kommt das Material, dann wird gebaut. Tragen und bauen tun die Leute ohne feste Arbeit. Mit dem Knopf „zuerst“ kommt eine Baustelle vor allen anderen dran. In deinem ersten Dorf kommen die Häuser eins nach dem anderen. Wer schon eines bis zum achten Tag gebracht hat oder beim Tal „Ich kenne das“ wählt, darf gleich alles bauen, was der Rang erlaubt.".into(),
            "Ich hab auch mal gebaut. Das Haus ist jetzt ein Hügel.",
        ),
        T::Betrieb => (
            "Drei Einstellungen für jeden Betrieb.",
            vec![
                reihe("Einstellung", vec![Bild(z("lage", "genug"), String::new(), "Bei Bedarf"), wort("bei Bedarf"), Bild(z("lage", "arbeitet"), String::new(), "Immer"), wort("immer"), Bild(z("lage", "steht"), String::new(), "Steht still"), wort("steht still")]),
                reihe(
                    "Dauert länger",
                    vec![w(Ware::Werkzeug, ""), wort(format!("fehlt: ×{}", komma(STUMPF))), Zeile, t(T::Not), wort(format!("Hunger oder Kälte: ×{}", komma(ELEND))), Zeile, t(T::Laune), wort(format!("Laune: bis {:.0} % mehr oder weniger", LUST * 100.))],
                ),
            ],
            "„Bei Bedarf“ hört auf, sobald genug davon im Dorf liegt, und fängt von selbst wieder an. „Immer“ macht weiter, bis der Platz voll ist. Bei „steht still“ gehen die Leute und suchen sich etwas anderes.".into(),
            "Es gibt noch eine vierte Einstellung. Die heißt Mittagspause.",
        ),
        T::Lagern => (
            "Wohin mit dem Zeug?",
            vec![
                reihe("Platz für", [Art::Lager, Art::Burg, Art::Keller, Art::Marktplatz].map(|a| zu(Seite::Bau(a), a.platz())).into()),
                reihe("Verdirbt", vec![w(Ware::Fisch, ""), w(Ware::Brot, ""), Bild(z("lage", "wartet"), format!("1 von {VERDIRBT} jede Nacht"), "So viel verdirbt"), Zeile, wort("nie im"), b(Art::Keller)]),
            ],
            format!("Fisch und Brot halten die erste Nacht. Was dann noch liegt, schrumpft jede weitere Nacht: Von {VERDIRBT} Ladungen verdirbt eine. Nur im Keller hält es ewig."),
            "Der Fisch von vorgestern hat mich gegrüßt. Ich hab zurückgegrüßt.",
        ),
        T::Tragen => (
            "Alles wird getragen. Alles.",
            vec![
                reihe("Einer trägt", [Ware::Stamm, Ware::Bretter, Ware::Brot].map(|x| w(x, x.last())).into()),
                reihe("Ein Karren", vec![b(Art::Karrenschuppen), w(Ware::Stamm, fuhrlast(Ware::Stamm, false)), w(Ware::Bretter, fuhrlast(Ware::Bretter, false)), w(Ware::Brot, fuhrlast(Ware::Brot, false))]),
                reihe("Ein Ochse", vec![b(Art::Ochsenstall), w(Ware::Stamm, fuhrlast(Ware::Stamm, true)), w(Ware::Bretter, fuhrlast(Ware::Bretter, true)), w(Ware::Brot, fuhrlast(Ware::Brot, true))]),
                reihe("Schneller", vec![t(T::Strassen), b(Art::Weg)]),
            ],
            "Weite Wege sind der häufigste Grund, warum etwas stockt. Bau Lager nah an die Werkstätten. Für Schweres lohnen sich Karren und Ochsen, für beide lohnt sich eine feste Straße.".into(),
            "Ich trage Verantwortung. Die wiegt nichts, zum Glück.",
        ),
        T::Abreissen => (
            "Weg damit, aber ordentlich.",
            vec![reihe("Kommt zurück", vec![Bild(z("knopf", "abriss"), String::new(), "Abreißen"), Pfeil, wort("rund zwei Drittel vom Material"), Zeile, Bild(z("lage", "voll"), String::new(), "Was im Haus lag"), Pfeil, wort("alles, was darin lag")])],
            "Nach dem Klick hast du einen Moment Zeit, es dir anders zu überlegen. Dann wird das Haus Stück für Stück abgetragen. Die Burg lässt sich nicht abreißen, die Kirche nur, solange der Chor nicht steht.".into(),
            "Abreißen kann ich gut. Meistens merke ich es erst hinterher.",
        ),
        T::Essen => (
            "Einmal am Tag, am Abend.",
            vec![
                reihe("Am Tag", vec![Bild(z("knopf", "leute"), format!("{JE_LAST:.0}"), "Köpfe"), wort("teilen sich eine Ladung")]),
                reihe("Zuerst", Ware::ESSEN.iter().enumerate().flat_map(|(k, &x)| if k > 0 { vec![Pfeil, w(x, "")] } else { vec![w(x, "")] }).collect()),
                reihe("Wann", vec![Bild(z("zeit", "sonnenuhr"), "20 bis 23 Uhr".into(), "Abendessen")]),
            ],
            "Auf den Tisch kommt zuerst, was schnell verdirbt. Hat die Familie nichts im Haus, holt jemand etwas aus dem nächsten Lager. Zwei oder mehr verschiedene Speisen in vier Mahlzeiten machen gute Laune.".into(),
            "Kohl am Montag, Kohl am Dienstag. Am Mittwoch gab es Überraschung. Es war Kohl.",
        ),
        T::Waerme => (
            "Was ein Haus am Tag verheizt.",
            vec![
                reihe("Brennholz", jahreszeiten(|i| komma((HEIZT[i] * 10.).round() / 10.))),
                reihe("Hilft", vec![w(Ware::Kohle, "3×"), wort("so lange"), w(Ware::Tuch, "½"), wort("so viel Holz")]),
                reihe("Ohne Feuer", jahreszeiten(|i| if BISS[i] > 0. { format!("+{} Tag", komma(BISS[i])) } else { "–".into() })),
            ],
            "Gemessen in Ladungen je Familie und Tag. Geht das Feuer aus, sammelt sich Kälte an, im Winter ein ganzer Tag je Tag. Am warmen Ofen ist sie schnell wieder weg. Ein strenger Winter braucht noch mehr.".into(),
            "Im Winter umarme ich den Ofen. Er ist da nicht so der Typ für.",
        ),
        T::Not => (
            "Was Hunger und Kälte anrichten.",
            vec![reihe("Nach", {
                let folge = |n: &str, i: usize, was: &'static str| [Bild(z(if i == 2 { "knopf" } else { "grund" }, n), String::new(), was), wort(format!("{} Tagen: {was}", komma(FOLGEN[i])))];
                let mut v = vec![];
                for (n, i, was) in [("krank", 0, "jemand kann krank werden"), ("koffer", 1, "die Familie packt"), ("weg", 2, "sie zieht fort"), ("trauer", 3, "Kranke sterben")] {
                    if !v.is_empty() {
                        v.push(Zeile);
                    }
                    v.extend(folge(n, i, was));
                }
                v
            })],
            format!("Jeder Abend ohne Essen zählt einen Tag Hunger, ein sattes Abendessen nimmt {ERHOLT:.0} wieder weg. Kranke arbeiten nicht. Sind Hunger und Kälte unter einem Tag, werden alle gesund, und die Koffer werden wieder ausgepackt."),
            "Ich war mal zwei Tage krank. Das Dorf lief besser. Darüber reden wir nicht.",
        ),
        T::Laune => {
            use Grund::*;
            (
                "Was gute und was schlechte Laune macht.",
                vec![
                    reihe("Hebt", gruende(&[(Fest, 1.), (Stolz, 1.), (Wort, 1.), (Satt, 1.), (Abwechslung, 2.), (Bier, 1.), (Tuch, 1.), (Dach, 1.), (Sicher, 1.), (Warm, 1.), (Strasse, 1.), (Schoen, 1.)])),
                    reihe("Drückt", gruende(&[(Hunger, 1.), (Kalt, 1.), (Trauer, 1.), (Wortbruch, -1.), (Groll, -1.), (KeinDach, 2.), (Angst, 1.), (Zank, 1.), (Abgewiesen, 1.), (Allein, 2.), (Matsch, 1.), (KeinSold, 1.), (KeinBier, 1.), (KeinTuch, 1.), (Eintoenig, 1.)])),
                    reihe("Schönes Dorf", vec![t(T::Vorhaben), b(Art::Stadtkirche), t(T::Meister)]),
                ],
                format!("Jede Familie zählt zusammen, was sie freut und ärgert. Ab {} von 1 gilt sie als froh. Frohe Leute arbeiten schneller, locken neue Familien an und zählen für den nächsten Rang.", komma(FROH)),
                "Ich bin immer gut gelaunt. Man sieht es nur nicht. Schon seit Jahren nicht.",
            )
        }
        T::Zuzug => (
            "Wann neue Familien kommen.",
            vec![
                reihe("Nötig", vec![b(Art::Wohnhaus), wort("ein leeres Haus"), Zeile, Bild(z("grund", "dach"), String::new(), "Alle haben ein Dach"), wort("niemand schläft in der Halle"), Zeile, t(T::Essen), wort("niemand hungert zwei Abende"), Zeile, t(T::Laune), wort("die Laune ist im Schnitt nicht schlecht")]),
                reihe("Essen im Lager", vec![Bild(z("zeit", "sommer"), komma(speisekammer(false)), "Frühling und Sommer"), Bild(z("zeit", "winter"), komma(speisekammer(true)), "Herbst und Winter"), wort("Ladungen je Familie")]),
                reihe("Uhrzeit", vec![Bild(z("zeit", "sonnenuhr"), format!("{} Uhr", ANKUNFT[0]), "Jeden Morgen"), Bild(z("rang", "hofdorf"), format!("auch {} Uhr", ANKUNFT[1]), "Bis zum Hofdorf")]),
                reihe("Noch mehr", vec![t(T::Markttag), t(T::Laune), b(Art::Gaestekammer), t(T::Nachbarn)]),
            ],
            "Alle Punkte müssen stimmen. Ein verpasstes Abendessen verzeihen Fremde, zwei hintereinander nicht. Wer oder was gerade aufhält, siehst du am leeren Haus und oben auf dem Blatt „Leute“. Sonst kommt eine Familie auf einmal, an Markttagen mehr. Warum welche fortziehen, steht unter „Not und Krankheit“.".into(),
            "Neue Leute! Bitte welche, die meine Witze noch nicht kennen.",
        ),
        T::Arbeit => (
            "So finden Leute und Arbeit zusammen.",
            vec![
                reihe("Von selbst", vec![Bild(z("lage", "keinehand"), String::new(), "Freie Stelle"), Pfeil, Bild(z("knopf", "leute"), String::new(), "Freie Leute"), wort("wer am nächsten wohnt")]),
                reihe("Von Hand", vec![Bild(z("knopf", "leute"), String::new(), "Jemanden anklicken"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick aufs Haus"), wort("Rechtsklick aufs Haus")]),
                reihe("Bleiben frei", vec![wort("bei 6 Familien"), leute(bleibt_frei(6)), wort("bei 18"), leute(bleibt_frei(18))]),
            ],
            "Jeder Betrieb bekommt erst eine Hand, dann die zweite. Ein paar Leute bleiben mit Absicht ohne Stelle, denn jemand muss tragen und bauen. Wen du selbst hinschickst, der bleibt dort.".into(),
            "Freie Hände? Ich hab zwei. Ich verrate nur keinem, wo.",
        ),
        T::Bitten => (
            "Wer am Burgtor wartet, will etwas.",
            vec![
                reihe("Dank", lohn(&[Anliegen::Dach, Anliegen::Wache, Anliegen::Fest, Anliegen::Tuch, Anliegen::Werkzeug, Anliegen::Weg, Anliegen::Holz, Anliegen::Essen, Anliegen::Bier])),
                reihe("Zeit", vec![
                    Bild(z("knopf", "frage"), "1 Tag".into(), "So lange wartet jemand auf Ja oder Nein"),
                    Bild(z("grund", "wort"), format!("{} bis {}", crate::tafel::antwort::dauerwort(Anliegen::Holz.frist(true) as f32 * 24.), crate::tafel::antwort::dauerwort(Anliegen::Fest.frist(true) as f32 * 24.)), "So lange gilt dein Wort"),
                ]),
            ],
            "Sag nur ja, wenn du es schaffst. Gehaltenes Wort bringt Taler und viel gute Laune. Gebrochenes Wort ärgert mehr als ein Nein. Gar keine Antwort zählt als Nein.".into(),
            "Gestern wollte einer meine Mütze. Ich hab gesagt, das prüfen wir.",
        ),
        T::Tag => {
            let hell = |g: f32| {
                let (auf, ab) = regeln::welt::sonne_am(g);
                format!("{} bis {}", stunde(auf), stunde(ab))
            };
            (
                "Ein Tag dauert 18 Minuten.",
                vec![
                    reihe("Hell", vec![Bild(z("zeit", "sommer"), hell(0.375), "Mitten im Sommer"), Bild(z("zeit", "winter"), hell(0.875), "Mitten im Winter")]),
                    reihe(
                        "Uhrzeiten",
                        vec![
                            t(T::Zuzug),
                            wort(format!("{} Uhr: neue Familien", ANKUNFT[0])),
                            Zeile,
                            geh(Seite::Rang(Rang::Hofdorf)),
                            wort("17 Uhr: Prüfung für den nächsten Rang"),
                            Zeile,
                            b(Art::Taverne),
                            wort("ab 17 Uhr: Ausschank"),
                            Zeile,
                            t(T::Essen),
                            wort("ab 20 Uhr: Abendessen"),
                            Zeile,
                            t(T::Diebe),
                            wort("ab 23 Uhr: Diebe"),
                        ],
                    ),
                ],
                format!("Gearbeitet wird, solange es hell ist, im Winter also deutlich kürzer. Fischer stehen eine Stunde früher auf, Bäcker schon um {BACKZEIT:.0} Uhr. An der Sonnenuhr stellst du die Zeit schneller oder hältst sie an."),
                "Ich weck den Hahn. Der soll mich dann wecken.",
            )
        }
        T::Jahr => (
            "Vier Jahreszeiten zu je vier Tagen.",
            vec![
                reihe("Frühling", vec![Bild(z("zeit", "fruehling"), String::new(), "Frühling"), b(Art::Acker), wort("säen"), w(Ware::Wolle, ""), wort("scheren")]),
                reihe("Sommer", vec![Bild(z("zeit", "sommer"), String::new(), "Sommer"), b(Art::Acker), wort("säen bis zum 2. Tag"), w(Ware::Brennholz, ""), wort("zurücklegen")]),
                reihe("Herbst", vec![Bild(z("zeit", "herbst"), String::new(), "Herbst"), w(Ware::Korn, ""), w(Ware::Kohl, ""), wort("ernten"), t(T::Markttag), wort("Jahrmarkt am letzten Tag")]),
                reihe("Winter", vec![Bild(z("zeit", "winter"), String::new(), "Winter"), t(T::Waerme), wort("viel heizen"), w(Ware::Fisch, ""), wort("weniger Fisch")]),
            ],
            "Ein Jahr hat 16 Tage. Der Winter kommt immer pünktlich. Was bis dahin nicht im Lager liegt, musst du kaufen oder borgen.".into(),
            "Der Winter ist gar nicht so schlimm. Man muss nur bis zum Frühling schlafen.",
        ),
        T::Gebiete => (
            "Drei Wege zu mehr Land.",
            vec![
                reihe("Kaufen", vec![taler(""), Pfeil, Bild(z("knopf", "karte"), String::new(), "Auf der Karte der Ländereien"), wort("Preis steht auf der Karte")]),
                reihe("Besiedeln", vec![b(Art::Vorposten), Pfeil, wort("gehört dir, sobald er steht")]),
                reihe("Erobern", vec![t(T::Wachen), Pfeil, t(T::Raeuber), wort("wo Räuber lagern")]),
            ],
            "Bauen kannst du nur auf eigenem Land. Jedes Gebiet hat etwas anderes: Wald, Fels, Wasser, guten Boden. Vertreibst du Räuber, kommen am nächsten Tag ihre Freunde, dafür bleibt ihre Beute liegen.".into(),
            "Land kann man nie genug haben. Man muss es ja nicht fegen.",
        ),
        T::Adern => {
            let [wenig, viel] = regeln::tal::ADERMENGE;
            (
                "Eisen und Kohle unter der Erde.",
                vec![
                    reihe("Finden", vec![Bild(z("knopf", "boden"), String::new(), "Bodenschau, neben der Karte"), Pfeil, Bild(z("knopf", "schuerfer"), String::new(), "Schürfer schicken"), Pfeil, b(Art::Stollen)]),
                    reihe("Darin", vec![w(Ware::Eisen, ""), wort("oder"), w(Ware::Kohle, ""), wort(format!("{wenig} bis {viel} Ladungen"))]),
                ],
                "Die Bodenschau zeigt mögliche Adern. Schick einen Schürfer hin, um sicherzugehen. Abgebaute Adern füllen sich nie wieder.".into(),
                "Ich hab auch mal gegraben. Gefunden hab ich einen Maulwurf. Er war nicht erfreut.",
            )
        }
        T::Wald => {
            let tage = |von: f32| ((regeln::land::REIF - von) / regeln::land::ZUWACHS).round();
            (
                "Bäume wachsen nach, nur langsam.",
                vec![
                    reihe("Ein Baum", vec![wort("gibt"), w(Ware::Stamm, "1 bis 2")]),
                    reihe("Wächst", vec![b(Art::Foerster), wort(format!("rund {:.0} Tage bis zur Axt", tage(regeln::land::SETZLING)))]),
                    reihe("Umkreis", vec![b(Art::Holzfaeller), wort(format!("{REVIER:.0} m"))]),
                ],
                "Der Holzfäller nimmt nur Bäume, die groß genug sind. Ist sein Umkreis leer, ziehst du ihn in einen anderen Wald. Mit einem Förster daneben reicht derselbe Wald viel länger.".into(),
                "Ein Baum hat mir mal zugehört. Zwei Stunden. Dann ist er umgefallen.",
            )
        }
        T::Boden => {
            let [arm, gut] = [KARG, SATT].map(|x| (GARBEN * x).round());
            (
                "Guter Boden, mehr Korn.",
                vec![reihe("Je Acker", vec![Bild(z("knopf", "boden"), String::new(), "Bodenschau, neben der Karte"), wort("blass"), w(Ware::Korn, arm), Pfeil, wort("sattgrün"), w(Ware::Korn, gut)])],
                "Die Bodenschau färbt das Land: je grüner, desto mehr Korn wächst dort. Das zählt nur für den Acker, nicht für Gärten oder Weiden. Hältst du einen Acker in der Hand, leuchten die drei besten Plätze am Hof.".into(),
                "Ich hab den Boden probiert. Für dich. Schmeckt nach Boden.",
            )
        }
        T::Markttag => (
            "Jeden vierten Tag.",
            vec![
                reihe("Es kommen", vec![Bild(z("rang", "dorf"), kommen(Rang::Dorf).to_string(), "Bis zum Dorf"), Bild(z("rang", "marktflecken"), kommen(Rang::Marktflecken).to_string(), "Ab dem Marktflecken"), wort("Händler")]),
                reihe("Ohne Markt", vec![t(T::Haendler(Gast::Kraemer)), wort("nur er, am Burgtor")]),
                reihe("Dazwischen", vec![b(Art::Marktplatz), wort("eine eigene Bude, wenn Essen übrig ist")]),
                reihe("Standgeld", vec![Bild(z("rang", "dorf"), (STANDGELD * Rang::Dorf as i32).to_string(), "Im Dorf"), Bild(z("rang", "marktflecken"), (STANDGELD * Rang::Marktflecken as i32).to_string(), "Im Marktflecken"), Bild(z("rang", "stadt"), (STANDGELD * Rang::Stadt as i32).to_string(), "In der Stadt"), wort("Taler von jedem Händler")]),
                reihe("Länger", vec![b(Art::Gaestekammer), wort("bis zum nächsten Mittag"), Zeile, b(Art::Gaestehaus), wort("bis zum nächsten Abend")]),
                reihe("Jahrmarkt", vec![Bild(z("zeit", "herbst"), String::new(), "Am letzten Herbsttag"), wort("und mit"), b(Art::Marktkreuz), wort("auch im Frühling")]),
            ],
            format!("Händler bleiben bis zum Abend, gebracht wird aber nur bis gegen {} Uhr. Auf dem Jahrmarkt nehmen und bringen sie mehr, ehe sich der Preis bewegt.", stunde((SCHLUSS * 2.).round() / 2.)),
            "Markttag! Ich halte die Taler fest. Sie halten mich nicht.",
        ),
        T::Preise => (
            "Was den Preis bewegt.",
            vec![
                reihe("Am Anfang", vec![taler("Wert + 1"), wort("beim Kaufen"), taler("Wert"), wort("beim Verkaufen")]),
                reihe("Bewegt sich", vec![wort("um 1 Taler nach"), w(Ware::Stamm, regeln::markt::je_taler(Ware::Stamm, false)), w(Ware::Bretter, regeln::markt::je_taler(Ware::Bretter, false)), w(Ware::Bier, regeln::markt::je_taler(Ware::Bier, false)), wort("Ladungen"), Zeile, wort("Jahrmarkt: doppelt so viele")]),
                reihe("Länger stabil", vec![b(Art::Glockenturm), wort(format!("+{}", regeln::markt::MEHR)), Bild(z("grund", "wort"), format!("bis +{}", 3 * regeln::markt::MEHR), "Guter Kunde: Wer viel mit einem Händler handelt, bekommt festere Preise")]),
                reihe("Sinkt", vec![Bild(z("lage", "voll"), String::new(), "Die Täler sind satt"), wort("um 1 je"), Bild(z("rang", "marktflecken"), format!("{SATT_AB:.0}"), "Im Marktflecken"), Bild(z("rang", "stadt"), format!("{:.0}", SATT_AB + RUF), "In der Stadt"), wort("Ladungen einer Ware"), Zeile, b(Art::Glockenturm), wort(format!("+{GELAEUT:.0}"))]),
                reihe("Billiger", vec![t(T::Strassen), wort("feste Hauptstraße: Waren von weit her −1")]),
            ],
            "Verkauf jedem Händler ein bisschen statt einem alles. Nach der Ernte ist Korn billig, im Winter sind Korn, Kohl, Fisch und Brennholz teurer. Ab dem Marktflecken wird jede Ware billiger, die du dauernd in Massen verkaufst, und erholt sich, wenn du sie behältst.".into(),
            "Ich kann rechnen. Bis zwölf. Dann zieh ich die Schuhe aus.",
        ),
        T::Verkaufen => (
            "Du sagst, wie viel hier bleibt.",
            vec![
                reihe("So geht es", vec![Bild(z("knopf", "markt"), String::new(), "Marktknopf unter der Ware"), Pfeil, wort("Zahl einstellen"), Pfeil, wort("darüber wird verkauft")]),
                reihe("Bleibt immer", vec![Bild(z("knopf", "bauen"), String::new(), "Was Baustellen noch brauchen"), wort("für Baustellen"), Zeile, Bild(z("grund", "hunger"), String::new(), "Essen, solange jemand hungert"), wort("Essen, wenn jemand hungert"), Zeile, Bild(z("grund", "kalt"), String::new(), "Brennholz, solange jemand friert"), wort("Brennholz, wenn jemand friert")]),
            ],
            "So viel, wie du einstellst, bleibt fürs Dorf. Am Marktstand kannst du den Verkauf unter Wert erlauben. Dann ist der halbe Wert das Mindeste.".into(),
            "Wir verkaufen nur, was wir nicht brauchen. Ich hab mich versteckt.",
        ),
        T::Bestellen => (
            "Was hier niemand macht.",
            vec![
                reihe("So geht es", vec![Bild(z("knopf", "wunsch"), String::new(), "Bestellen"), Pfeil, t(T::Markttag), Pfeil, taler("")]),
                reihe("Eigene Fahrt", vec![wort(format!("ab {LOHNT_DEN_WEG} bestellten Ladungen"))]),
                reihe("Fuhre vom Nachbarn", vec![geh(Seite::Rang(Rang::Dorf)), w(Ware::Stein, regeln::nachbarfuhre::LADUNG[0].1), Pfeil, taler(200), wort(format!("nach {} Tagen", regeln::nachbarfuhre::TAGE))]),
            ],
            format!("Bestell im Vorrat oder am Markt. Rät Wendelin zum Kauf, schickst du die Bestellung mit dem Haken ab. Am Wagen zahlst du den festen Stückpreis. Ab {LOHNT_DEN_WEG} Ladungen kommt der Händler auch zwischen Markttagen. Die Fuhre vom Nachbarn bezahlst du sofort. Sie kommt vor die Burg. Jede weitere kostet in derselben Jahreszeit mehr."),
            "Ich schrieb „Beeren“. Wer hat den Bären angenommen?",
        ),
        T::Winterkohl => (
            "Wenn der Winter zu lang wird.",
            vec![reihe("Er leiht", vec![t(T::Haendler(Gast::Kornhaendler)), w(Ware::Kohl, LEIHE.0), wort(format!("je Familie, mindestens {}", LEIHE.1))]), reihe("Er will", vec![Bild(z("zeit", "herbst"), String::new(), "Am nächsten Jahrmarkt"), wort("ein Fünftel mehr zurück")])],
            "Das geht nur einmal im Winter, und nur, wenn weniger als vier Mahlzeiten je Familie da sind. Zurück kommt der Kohl beim nächsten Jahrmarkt, bei dem der Kornhändler da ist.".into(),
            "Kohl auf Borg. Er schmeckt auch geborgt.",
        ),
        T::Sold => (
            "Was Burg und Wache kosten.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken)), wort(format!("alle {} Tage", regeln::JAHRESZEIT))]),
                reihe("Je Wache", vec![Bild(z("gesicht", "wache"), String::new(), "Wache"), taler(SOLD / 2), wort("im ersten Jahr, dann"), taler(SOLD)]),
                reihe("Maurer", vec![b(Art::Burg), taler(UNTERHALT[0]), Plus, taler(UNTERHALT[1]), wort("je Ausbau"), Zeile, b(Art::Mauer), taler(1), wort(format!("je {} Stück aus Holz, Stein zählt doppelt", UNTERHALT[2])), Zeile, wort("im ersten Jahr die Hälfte")]),
            ],
            "Klick oben auf die Taler, dann siehst du, was am Tag kommt und geht. Reicht das Geld nicht, murrt die Wache, und Ziegel fallen. Bleibt der Sold zweimal aus, geht am Tag darauf eine Wache.".into(),
            "Ich arbeite umsonst. Man sieht es an der Arbeit.",
        ),
        T::Leben => (
            "Kinder kommen, Alte gehen.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken))]),
                reihe("Wiege", vec![b(Art::Wohnhaus), wort("ein Bett frei, alle satt und warm"), t(T::Laune)]),
                reihe("Dann", vec![Bild(z("grund", "wiege"), String::new(), "Säugling"), wort("1 Jahr"), Pfeil, wort("Kind, 2 Jahre"), Pfeil, Bild(z("grund", "lehrling"), String::new(), "Lehrling")]),
                reihe("Alter", vec![Bild(z("grund", "trauer"), String::new(), "Abschied"), wort("höchstens einer im Jahr")]),
            ],
            format!("In ein Haus passen {BETTEN} Leute. Groß wird man am ersten Frühlingstag und sucht sich dann eine Lehre. Wer alt ist, sagt zwei Tage vorher Bescheid. Größer wird das Dorf vor allem durch neue Familien."),
            "Ich war auch mal ein Kind. Es gibt keine Zeugen mehr.",
        ),
        T::Winterfragen => (
            "Alle zwei Tage höchstens eine Frage.",
            vec![
                reihe("Öfen", vec![w(Ware::Brennholz, format!("×{}", komma(STUBEN[0]))), wort("alle froh"), w(Ware::Brennholz, format!("×{}", komma(STUBEN[1]))), wort("alle brummen")]),
                reihe("Wanderer", vec![Bild(z("grund", "koffer"), String::new(), "Will ein Bett"), wort("bleibt und packt mit an, oder nur eine Nacht")]),
                reihe("Eis", vec![w(Ware::Brennholz, EISFEUER), Pfeil, w(Ware::Fisch, ""), wort("beißt schneller, oder alle rutschen")]),
            ],
            format!("Bei Öfen und Eis gilt die Wahl {FRAGETAGE} Tage. Mehr heizen geht nur, wenn das Holz bis zum Frühling reicht. Den Wanderer nimmst du auf oder beherbergst ihn über Nacht. Ohne Antwort bleibt alles beim Alten."),
            "Der Winter fragt mich auch immer was. Meistens, wo meine Handschuhe sind.",
        ),
        T::Streng => (
            "Etwa jeder dritte Winter.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken)), wort("nie zwei hintereinander")]),
                reihe("Vorzeichen", vec![Bild(z("zeit", "herbst"), String::new(), "Am ersten Herbsttag"), wort("Gänse ziehen früh"), Bild(z("zeit", "zapfen"), String::new(), "Eiszapfen"), wort("an der Sonnenuhr")]),
                reihe("Heizen", vec![t(T::Waerme), w(Ware::Brennholz, format!("×{}", komma(OFEN)))]),
            ],
            "Der Herbst verrät ihn. Dann hast du vier Tage, um mehr Holz zu stapeln. Nachts heult es im Wald, aber die Wölfe kommen nicht ins Dorf.".into(),
            "Mein linkes Knie weiß es zuerst. Das rechte glaubt ihm nie.",
        ),
        T::Fehde => (
            "Ein Herr schickt einen bösen Brief.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Stadt)), wort("höchstens einmal im Jahr")]),
                reihe("Von", vec![Bild(z("grund", "wappen0"), String::new(), "Graf Kuno"), Bild(z("grund", "wappen1"), String::new(), "Frau Walburga"), Bild(z("grund", "wappen2"), String::new(), "Abt Ambros"), wort("wer uns nicht mag oder neidisch ist")]),
                reihe(
                    "Antwort",
                    vec![taler(""), wort("zahlen: Dann ist Ruhe"), Zeile, t(T::Nachbarn), wort(format!("Freund bitten: {HELFER} Leute, kostet 1 Ansehen")), Zeile, t(T::Wachen), wort("standhalten")],
                ),
            ],
            format!("Du hast {FRIST} Tage Zeit. Dann lagern seine Leute vor dem Dorf und greifen um {STURM} Uhr an. Bis dahin kannst du noch zahlen, aber anderthalbmal so viel. Helfer wollen essen, sonst gehen sie wieder."),
            "Ich hab den Brief dreimal gelesen. Er wird davon nicht netter.",
        ),
        T::Haendler(g) => {
            let bringt = g.bringt().iter().map(|&(x, n)| if n > 0 { w(x, format!("bis {n}")) } else { w(x, "auf Bestellung") }).collect();
            let mut reihen = vec![reihe("Bringt", bringt), reihe("Kauft", g.will().iter().map(|&x| w(x, "")).collect())];
            reihen.push(reihe("Wann", if g == Gast::Kraemer { vec![b(Art::Burg), wort("ans Burgtor, solange es keinen Marktplatz gibt")] } else { vec![b(Art::Marktplatz), t(T::Markttag)] }));
            let text = match g {
                Gast::Kraemer => "Er ist der Erste, der kommt. Er hat von allem etwas, aber wenig. Seine Preise schwanken nicht mit der Jahreszeit.".into(),
                Gast::Salzfuhrmann => "Ohne ihn gibt es kein Salz und keinen Salzfisch. Er nimmt gern Kohle und Bier.".into(),
                Gast::Tuchhaendlerin => "Sie bringt, was warm und froh macht, und kauft Wolle und Salzfisch.".into(),
                Gast::Kornhaendler => "Im Winter kommt er zu jedem Markt. Werden die Vorräte knapp, leiht er Kohl.".into(),
            };
            let (kurz, wendelin) = match g {
                Gast::Kraemer => ("Der Erste am Tor.", "Er sagt, er sei ehrlich. Er sagt es sehr oft."),
                Gast::Salzfuhrmann => ("Bringt, was schwer ist.", "Er redet nicht. Ich hab für ihn mitgeredet. Am Ende hatten wir Streit."),
                Gast::Tuchhaendlerin => ("Bringt, was schön ist.", "Sie hat gefragt, ob mein Rock Absicht ist. Ich hab ja gesagt."),
                Gast::Kornhaendler => ("Bringt, was satt macht.", "Er weint bei jedem Preis. Bei seinem auch, aber leiser."),
            };
            (kurz, reihen, text, wendelin)
        }
        T::Strassen => (
            "Wie viel schneller als auf dem Trampelpfad.",
            vec![
                reihe("Kies", vec![Bild(z("bau", "kiesweg"), String::new(), "Kies"), Bild(z("knopf", "schuh"), flott(false, Decke::Kies, 0.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Kies, 0.), "Mit Rädern")]),
                reihe("Pflaster", vec![Bild(z("bau", "pflaster"), String::new(), "Pflaster"), Bild(z("knopf", "schuh"), flott(false, Decke::Pflaster, 0.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Pflaster, 0.), "Mit Rädern")]),
                reihe("Bei Regen", vec![Bild(z("bau", "pflaster"), String::new(), "Pflaster"), Bild(z("knopf", "schuh"), flott(false, Decke::Pflaster, 1.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Pflaster, 1.), "Mit Rädern")]),
                reihe("Hauptstraße", vec![Bild(z("bau", "hauptstrasse"), String::new(), "Vom Burgtor über den Markt"), b(Art::Marktplatz), b(Art::Lager)]),
            ],
            "Bei Regen wird aus dem Pfad Matsch, fester Boden bleibt gleich schnell. Die Hauptstraße geht vom Burgtor über den Markt zu Lager und Hafen. Ist sie zu vier Fünfteln fest, kommen Waren von weit her billiger.".into(),
            "Früher war hier alles Matsch. Jetzt ist es Matsch mit Rand.",
        ),
        T::Ring => {
            let s = regeln::streife::SCHRECKT;
            let zeile = |k: usize| (0..3).map(|i| Bild(z("bau", ["palisade", "mauer", "mauer"][i]), prozent(s[k][i]), ["Aus Holz", "Aus Stein", "Mit Wehrgang"][i])).collect();
            (
                "So viele kommen noch, wenn er zu ist.",
                vec![reihe("Räuber", zeile(0)), reihe("Diebe", zeile(1)), reihe("Kosten", vec![b(Art::Mauer), b(Art::Tor), b(Art::Eckturm)])],
                "Holz, Stein, Stein mit Wehrgang: Jede Stufe hält mehr ab. Das zählt nur, wenn der Ring ganz geschlossen ist. Eine Lücke, und er hilft gar nicht. Beschädigte Stücke flicken die Leute selbst.".into(),
                "Die Mauer ist dicht. Wer hat die Gans reingelassen?",
            )
        }
        T::Raeuber => (
            "Banden, die nachts kommen.",
            vec![
                reihe("Lockt an", vec![taler(""), w(Ware::Waffen, ""), w(Ware::Wein, ""), w(Ware::Tuch, ""), w(Ware::Werkzeug, ""), w(Ware::Bier, "")]),
                reihe("Schreckt ab", vec![t(T::Wachen), t(T::Ring), b(Art::Bergfried), t(T::Nachbarn)]),
                reihe("Wie viele", vec![Bild(z("gesicht", "raeuber"), "2 bis 10".into(), "Räuber auf einmal")]),
            ],
            format!("Sie kommen erst ab dem Dorf und frühestens zum ersten oder zweiten Winter. Nach einem Überfall ist mindestens {ATEMPAUSE} Tage Ruhe, außer du vertreibst Räuber aus ihrem Lager: Dann kommen ihre Freunde. Beute kannst du am nächsten Tag zurückholen. Wer bei Tag ohne Beute entdeckt wird, kehrt um. Im Kampf stehen sie einander bei."),
            "Ich hab keine Angst vor Räubern. Ich steh nur gern unter dem Tisch.",
        ),
        T::Diebe => (
            "Einer, leise, ab 23 Uhr.",
            vec![
                reihe("Lockt an", vec![Bild(z("grund", "vollesregal"), String::new(), "Volle Regale"), Bild(z("grund", "dunkel"), String::new(), "Dunkle Ecken"), Bild(z("grund", "unbewacht"), String::new(), "Keine Wache in der Nähe")]),
                reihe("Hilft", vec![b(Art::Wachturm), wort(format!("Laterne: {:.0} m", regeln::nacht::LATERNE)), t(T::Ring), b(Art::Lager)]),
            ],
            "Der Dieb sucht die teuerste Ware in dunklen, unbewachten Lagern und Werkstätten. Burg und Wohnhäuser meidet er. Klick ihn an. Ein Ruf rettet die Beute. Zwei Wachen können ihn leise fassen.".into(),
            "Mir hat mal einer die Socken geklaut. Er hat sie zurückgebracht.",
        ),
        T::Wachen => (
            "Wer auf uns aufpasst.",
            vec![
                reihe("Woher", vec![b(Art::Wachturm), Pfeil, Bild(z("gesicht", "wache"), Art::Wachturm.plan().haende.to_string(), "Wachen je Turm")]),
                reihe("Braucht", vec![w(Ware::Waffen, 1), wort("je Wache, als Rüstung eine zweite")]),
                reihe("Befehl", vec![Bild(z("gesicht", "wache"), String::new(), "Wache anklicken"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick"), wort("dorthin gehen")]),
            ],
            format!("Mit einer Waffe üben sie nachmittags und treffen dann besser. Ohne Waffe sind sie nicht einmal halb so stark. Wer verwundet wird, liegt {} Stunden im Bett.", regeln::truppe::BETT),
            "Die Wache schläft nie. Sie ruht nur im Stehen. Mit Geräusch.",
        ),
        T::Feuer => (
            "Räuber zünden gern an.",
            vec![
                reihe("Löschen", vec![Bild(z("knopf", "leute"), format!("bis zu {}", regeln::raub::LOESCHER), "Wer Hände frei hat, holt Wasser"), wort("mit Eimern")]),
                reihe("Flicken", vec![w(Ware::Bretter, format!("bis {:.0}", regeln::raub::VERBRANNT / regeln::raub::JE_BRETT)), Pfeil, Bild(z("lage", "bau"), String::new(), "Wird repariert")]),
            ],
            "Gelöscht wird von selbst, je näher ein Brunnen, desto schneller. Ohne Brunnen holen sie das Wasser aus dem Bach. Im Regen geht das Feuer von selbst aus. Danach braucht das Haus Bretter, vorher arbeitet dort niemand. Eine Wache in der Nähe verhindert, dass überhaupt einer zündelt.".into(),
            "Ich hab auch gelöscht. Mit Bier. Es gab Beschwerden.",
        ),
        T::Nachbarn => (
            "Drei Nachbarn, drei Wappen.",
            vec![
                reihe("Ansehen", vec![Bild(z("grund", "zank"), "−3".into(), "Schlechter geht es nicht"), Pfeil, Bild(z("grund", "wort"), "+5".into(), "Besser geht es nicht")]),
                reihe("Ab", vec![Bild(z("grund", "wort"), regeln::herren::SCHICKT.to_string(), "Ansehen"), Pfeil, t(T::Zuzug), wort("schickt Familien"), Zeile, Bild(z("grund", "wort"), regeln::herren::SCHUETZT.to_string(), "Ansehen"), Pfeil, t(T::Raeuber), wort("hält Räuber zurück")]),
                reihe("Freie Stadt", vec![Bild(z("grund", "wort"), regeln::herren::GUNST_FREI.to_string(), "Zusammen bei allen dreien"), wort("bei allen dreien zusammen")]),
            ],
            "Ab dem Marktflecken schicken sie Boten mit Wünschen: Waren, ein Fest, ein geräumtes Räuberlager. Erfüllst du sie rechtzeitig, gibt es Taler und Ansehen. Wer ein Jahr nichts von dir hört, vergisst dich langsam.".into(),
            "Graf Kuno, Frau Walburga und Abt Ambros. Einer davon ist nett. Es wechselt.",
        ),
        T::Vorhaben => {
            let mut v = vec![];
            for a in Art::VORHABEN.into_iter().chain([Art::Stadtkirche]) {
                v.extend([b(a), Klebt, taler(a.taler())]);
            }
            (
                "Wofür Taler gut sind.",
                vec![reihe("Meisterlohn", v), reihe("Auch", vec![t(T::Feste), t(T::Meister), Klebt, taler(meister::HANDGELD), t(T::Bulle), Klebt, taler(bulle::PREIS)])],
                format!("In der Burg wählst du ein großes Vorhaben. Du zahlst den Meister, das Dorf liefert Steine und Bretter. Ab {} Talern in der Truhe stehen zwei Ideen zugleich zur Wahl. Jedes fertige Vorhaben hebt die Laune dauerhaft.", regeln::vorhaben::VOLLE_TRUHE),
                "Eine Statue von mir war auch im Gespräch. Das Gespräch war kurz.",
            )
        }
        T::Feste => (
            "Ein Abend, von dem alle reden.",
            vec![
                reihe("Anlässe", vec![w(Ware::Wein, 1), wort("ein Fass aufmachen"), Zeile, t(T::Markttag), wort("Jahrmarkt"), Zeile, geh(Seite::Rang(Rang::Dorf)), wort("ein neuer Rang"), Zeile, Bild(z("knopf", "fest"), String::new(), "Kirchweih"), wort("Kirchweih, sobald ein Brunnenhaus begonnen ist")]),
                reihe(
                    "Im Jahr",
                    vec![
                        Bild(z("zeit", "fruehling"), "3–4".into(), "Frühling"),
                        wort("Maitanz"),
                        Zeile,
                        Bild(z("zeit", "sommer"), String::new(), "Sommer"),
                        wort("Johannisfeuer"),
                        Zeile,
                        Bild(z("zeit", "herbst"), "1–3".into(), "Herbst"),
                        wort("Erntedank"),
                        Zeile,
                        Bild(z("zeit", "winter"), String::new(), "Winter"),
                        wort("Weihnachtsmarkt, vom letzten Herbsttag bis zum 2. Wintertag"),
                    ],
                ),
                reihe("Bringt", vec![Stueck::Wiegt(z("grund", "fest"), "gute Laune", Grund::Fest.wiegt(1.)), wort("drei Tage lang")]),
            ],
            format!("Ab 20 Uhr feiern wir erst am nächsten Abend, sonst noch heute. Kirchweih kostet {KIRCHWEIH} Taler und einen je Einwohner. Sie geht nur alle {RUHE} Tage und nie im Winter."),
            "Ich tanze nur, wenn keiner schaut. Deshalb schauen immer alle.",
        ),
        T::Meister => (
            "Treibt eine große Baustelle an.",
            vec![
                reihe("Nötig", vec![geh(Seite::Rang(Rang::Marktflecken)), b(Art::Gaestehaus), wort("ein freies Bett")]),
                reihe("Kostet", vec![taler(meister::HANDGELD), wort("sofort, dann"), taler(meister::TAGELOHN), wort("jeden Morgen")]),
                reihe("Bringt", vec![t(T::Bauen), wort(format!("×{}, wo er danebensteht", komma(meister::TRIEB)))]),
                reihe(
                    "Zum Abschied",
                    [0, 1, 2]
                        .map(|i| Bild(("bau", format!("zierde{i}")), String::new(), texte::schmuckname(i)))
                        .into_iter()
                        .chain([Pfeil, Bild(z("grund", "schoen"), format!("+{:.0}", meister::ZIERDE * 100.), "Laune für alle"), wort(format!("je Dach, höchstens {} zählen", meister::ZIERDEN))])
                        .collect(),
                ),
            ],
            format!("Du rufst ihn an der Burg oder an der Baustelle. Zu Mauern, zur Stadtkirche und im Winter kommt er nicht, und nach jedem Besuch ist {} Tage Pause. Fehlt am Morgen sein Lohn, geht er, und das Dach bleibt kahl.", meister::RUHE),
            "Er hat sich mein Haus angesehen und den Hut abgenommen. So wie auf dem Friedhof.",
        ),
        T::Bulle => {
            let tage = bulle::GEDULD / bulle::LANGWEILIG.len() as f32;
            (
                "Macht Kälber, Mist und Ausflüge.",
                vec![
                    reihe("Nötig", vec![geh(Seite::Rang(Rang::Marktflecken)), b(Art::Marktkreuz), b(Art::Weide), wort("mit Hirte"), taler(bulle::PREIS)]),
                    reihe("Kälber", vec![b(Art::Bauernhof), Pfeil, Bild(z("gesicht", "kalb"), "1".into(), "Kalb"), wort(format!("alle {} Tage je Hof, höchstens {} zugleich", bulle::REIF, bulle::KAELBER))]),
                    reihe("Verkauf", vec![Bild(z("gesicht", "kalb"), String::new(), "Kalb"), wort(format!("nach {} Tagen", bulle::REIF)), Pfeil, t(T::Markttag), Pfeil, taler(bulle::KALB)]),
                    reihe("Wolle", vec![b(Art::Weide), Pfeil, w(Ware::Wolle, bulle::WOLLE), wort(format!("statt {SCHUR}"))]),
                    reihe("Reißt aus", vec![wort(format!("mit Hirte alle {tage:.0} Tage, ohne {}-mal so oft", komma(bulle::ALLEIN)))]),
                ],
                "Wird ihm langweilig, geht er durchs Dorf und tritt Korn nieder. Zwei Leute fangen ihn wieder ein, sonst kommt er am Abend selbst heim. Im Winter bleibt er auf der Weide.".into(),
                "Ich hab ihm fest in die Augen geschaut. Danach hab ich ihm mein Brot gegeben.",
            )
        }
        T::Waehlen => (
            "Links wählt, rechts schließt.",
            vec![
                reihe("Links", vec![Bild(z("zeiger", "hand_64"), String::new(), "Linke Taste"), wort("wählen, öffnen, bestätigen")]),
                reihe("Rechts", vec![Bild(z("knopf", "rechts"), String::new(), "Rechte Taste"), wort("abbrechen, schließen")]),
                reihe("Zwei Finger", vec![wort("tippen gilt wie die rechte Taste")]),
                reihe("Mit jemandem", vec![Bild(z("knopf", "leute"), String::new(), "Jemand ist gewählt"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick auf ein Haus"), wort("arbeitet jetzt dort")]),
                reihe("Darüberfahren", vec![Bild(z("zeiger", "hand_64"), String::new(), "Kurz stillhalten"), wort("sagt, was es ist")]),
            ],
            "Das Spiel braucht nur die Maus. Auf fast allem kannst du stehen bleiben und erfährst, was es bedeutet. Ein Klick auf eine Ware im Vorrat zeigt, wo sie liegt. Der kleine Pfeil daneben vergleicht mit gestern: rauf heißt mehr, runter heißt weniger.".into(),
            "Klick mich ruhig an. Ich sag dann was. Meistens was mit Kohl.",
        ),
        T::Kamera => (
            "So schaust du dich um.",
            vec![
                reihe("Verschieben", vec![Bild(z("zeiger", "greifen_64"), String::new(), "Links ziehen"), wort("links ziehen, oder an den Bildrand")]),
                reihe("Drehen", vec![Bild(z("knopf", "rechts"), String::new(), "Rechts ziehen"), wort("rechts ziehen")]),
                reihe("Näher", vec![Bild(z("knopf", "suche"), String::new(), "Mausrad"), wort("Mausrad")]),
                reihe("Zwei Finger", vec![wort("ziehen verschiebt, spreizen holt heran, drücken und ziehen dreht")]),
                reihe("Zurück", vec![Bild(z("bau", "burg"), String::new(), "Zur Burg, neben der Karte"), wort("Knopf „Zur Burg“ neben der Karte")]),
            ],
            "Du holst die Stelle unter dem Mauszeiger näher heran. Klick auf die kleine Karte, um dorthin zu springen.".into(),
            "Von oben sehen wir alle gleich aus. Ich bin der mit der Mütze.",
        ),
        T::Werkzeughand => (
            "Was die Maus gerade trägt.",
            vec![
                reihe("Bauen", vec![Bild(z("knopf", "bauen"), String::new(), "Haus wählen"), Pfeil, Bild(z("zeiger", "bauen_64"), String::new(), "Platz suchen"), Pfeil, wort("klicken")]),
                reihe("Geht nicht", vec![Bild(z("zeiger", "nein_64"), String::new(), "Hier nicht"), wort("roter Boden, der Grund steht daneben")]),
                reihe("Bleibt in der Hand", vec![Bild(z("bau", "wohnhaus"), String::new(), "Wohnhaus"), Bild(z("bau", "acker"), String::new(), "Acker")]),
                reihe("Weglegen", vec![Bild(z("knopf", "rechts"), String::new(), "Rechtsklick"), wort("Rechtsklick")]),
            ],
            "Ein Klick auf freien Boden schlägt gleich ein Haus vor. Anbauten leuchten dort auf, wo sie passen. Mauern setzt du Ecke für Ecke, Straßen ziehst du oder klickst auf einen Trampelpfad.".into(),
            "Trag nie ein Haus allein. Steht so in meinem Rücken.",
        ),
        T::Zeichen => (
            "Was die kleinen Bilder bedeuten.",
            vec![
                reihe("Am Haus", zeichenliste(LAGE)),
                reihe("Knöpfe", zeichenliste(KNOEPFE)),
                reihe("Bei den Leuten", zeichenliste(GRUENDE)),
                reihe("Zeit", zeichenliste(ZEIT)),
            ],
            "Halte die Maus kurz über ein Zeichen, um seine Bedeutung zu lesen.".into(),
            "Ein Zeichen fehlt: das für „Wendelin hat recht“. Es war nie nötig.",
        ),
    };
    Eintrag { titel: x.name().into(), kurz: kurz.into(), ab: None, reihen, text, wendelin: wendelin.into() }
}
/// Folder, name, meaning.
type Liste = &'static [(&'static str, &'static str, &'static str)];
const LAGE: Liste = &[
    ("lage", "arbeitet", "Arbeitet"),
    ("lage", "bau", "Im Bau oder wird repariert"),
    ("lage", "wartet", "Wartet auf Ware"),
    ("lage", "keinehand", "Niemand arbeitet hier"),
    ("lage", "voll", "Alles voll"),
    ("lage", "genug", "Genug davon da"),
    ("lage", "keinbaum", "Kein Baum in der Nähe"),
    ("lage", "feierabend", "Feierabend"),
    ("lage", "steht", "Steht still"),
];
const KNOEPFE: Liste = &[
    ("knopf", "bauen", "Bauen"),
    ("knopf", "abriss", "Abreißen"),
    ("knopf", "mauer_weg", "Mauer abreißen"),
    ("knopf", "strasse_weg", "Straße aufreißen"),
    ("knopf", "zuerst", "Diese Baustelle zuerst"),
    ("knopf", "anbau", "Hier kann etwas angebaut werden"),
    ("knopf", "setzling", "Pflanzt Bäume nach"),
    ("knopf", "ausbau", "Ausbauen"),
    ("knopf", "buch", "Dieses Buch"),
    ("knopf", "karte", "Ländereien"),
    ("knopf", "boden", "Bodenschau"),
    ("knopf", "markt", "Markt und Verkaufen"),
    ("knopf", "leute", "Leute"),
    ("knopf", "nachlese", "Was war los?"),
    ("knopf", "anliegen", "Eilt. Da braucht dich jemand"),
    ("knopf", "frage", "Jemand fragt dich etwas"),
    ("knopf", "plausch", "Nur eine Geschichte"),
    ("knopf", "wunsch", "Eine Bitte oder Bestellung"),
    ("knopf", "klatsch", "Getuschel, hör zu"),
    ("knopf", "schuerfer", "Schürfer schicken"),
    ("knopf", "karre", "Schwer, oder mit Rädern"),
    ("knopf", "schuh", "Zu Fuß, oder unterwegs"),
    ("knopf", "weg", "Weg"),
    ("knopf", "wache", "Wachen"),
    ("knopf", "helm", "Zweite Waffe als Rüstung"),
    ("knopf", "mauer", "Halten, Schild an Schild"),
    ("knopf", "dieb", "Ein Dieb schleicht herum"),
    ("knopf", "ring", "Mauerring"),
    ("knopf", "fest", "Fest"),
    ("knopf", "suche", "Hier gibt es etwas zu sehen"),
    ("knopf", "rechts", "Rechte Maustaste"),
    ("knopf", "ja", "Ja, geschafft"),
    ("knopf", "nein", "Nein"),
    ("knopf", "zurueck", "Zurück, rückgängig"),
    ("knopf", "schliessen", "Zu"),
    ("knopf", "pause", "Pause"),
    ("knopf", "tempo1", "Normal schnell"),
    ("knopf", "tempo15", "Etwas schneller"),
    ("knopf", "tempo2", "Doppelt so schnell"),
    ("knopf", "speichern", "Speichern"),
    ("knopf", "laden", "Laden"),
    ("knopf", "einstellungen", "Menü und Einstellungen"),
    ("knopf", "ton", "Geräusche, oder laut rufen"),
    ("knopf", "musik", "Musik"),
    ("knopf", "wuerfel", "Würfeln"),
];
const GRUENDE: Liste = &[
    ("grund", "dank", "Gut gelaunt, dankbar"),
    ("grund", "groll", "Schlecht gelaunt, nimmt etwas übel"),
    ("grund", "satt", "Satt"),
    ("grund", "hunger", "Hunger"),
    ("grund", "abwechslung", "Abwechslung im Topf"),
    ("grund", "eintoenig", "Schon wieder dasselbe"),
    ("grund", "warm", "Warme Stube"),
    ("grund", "kalt", "Friert"),
    ("grund", "eiszapfen", "Ofen ist aus"),
    ("grund", "dach", "Eigenes Dach"),
    ("grund", "keindach", "Kein eigenes Dach"),
    ("grund", "bier", "Bier"),
    ("grund", "keinbier", "Kein Bier"),
    ("grund", "tuch", "Neues Gewand"),
    ("grund", "keintuch", "Löcher im Rock"),
    ("grund", "wort", "Wort gehalten, Ansehen"),
    ("grund", "wortbruch", "Wort gebrochen, weggeschickt"),
    ("grund", "fest", "Es wurde gefeiert"),
    ("grund", "trauer", "Trauert"),
    ("grund", "angst", "Angst vor Räubern"),
    ("grund", "keinsold", "Der Sold fehlt"),
    ("grund", "wiege", "Ein Säugling im Haus"),
    ("grund", "wappen0", "Graf Kuno"),
    ("grund", "wappen1", "Frau Walburga"),
    ("grund", "wappen2", "Abt Ambros"),
    ("grund", "schoen", "Schönes in der Nähe"),
    ("grund", "stolz", "Stolz"),
    ("grund", "sicher", "Fühlt sich sicher"),
    ("grund", "zank", "Streit mit den Nachbarn"),
    ("grund", "matsch", "Matsch vor der Tür"),
    ("grund", "strasse", "Trockene Füße"),
    ("grund", "krank", "Krank"),
    ("grund", "koffer", "Koffer sind gepackt"),
    ("grund", "lehrling", "Lernt noch"),
    ("grund", "fehlt", "Davon fehlt etwas"),
    ("grund", "steigt", "Wird mehr als gestern"),
    ("grund", "faellt", "Wird weniger. Stillhalten zeigt, wie lang es reicht"),
    ("grund", "vollesregal", "Volles Regal lockt Diebe"),
    ("grund", "dunkel", "Nachts zu dunkel"),
    ("grund", "unbewacht", "Keine Wache in der Nähe"),
];
const ZEIT: Liste = &[
    ("zeit", "zapfen", "Strenger Winter kommt"),
    ("zeit", "sonnenuhr", "Uhrzeit oder Dauer"),
    ("zeit", "fruehling", "Frühling"),
    ("zeit", "sommer", "Sommer"),
    ("zeit", "herbst", "Herbst"),
    ("zeit", "winter", "Winter"),
];

#[cfg(test)]
mod proben {
    use super::*;
    use std::collections::HashSet;
    use std::path::Path;

    /// Nothing where only the source is, as on the rented server: there nobody can look for pictures.
    fn bilder() -> Option<std::path::PathBuf> {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../godot/tafel");
        if !p.exists() {
            eprintln!("Keine Bilder hier, die Zeichen bleiben ungeprüft");
        }
        p.exists().then_some(p)
    }
    fn gibt_es((ordner, name): &Zeichen) -> bool {
        bilder().is_none_or(|p| p.join(format!("{ordner}/{name}.png")).exists())
    }
    #[test]
    fn alles_steht_im_buch() {
        let da: HashSet<_> = Seite::alle().into_iter().collect();
        for a in Art::ALLE {
            assert!(da.contains(&Seite::Bau(a)), "{a:?} steht in keinem Kapitel");
        }
        for x in Ware::ALLE {
            assert!(da.contains(&Seite::Ware(x)), "{x:?} steht in keinem Kapitel");
        }
        for r in Rang::ALLE {
            assert!(da.contains(&Seite::Rang(r)), "{r:?} steht in keinem Kapitel");
        }
    }
    #[test]
    fn jeder_verweis_hat_ein_ziel_und_jedes_zeichen_ein_bild() {
        let welt = Welt::neu(1);
        let da: HashSet<_> = Seite::alle().into_iter().collect();
        for s in Seite::alle() {
            assert!(gibt_es(&s.zeichen()), "{s:?}: kein Bild {:?}", s.zeichen());
            let Some(e) = s.eintrag(&welt) else { continue };
            assert!(!e.titel.is_empty() && !e.text.is_empty() && !e.wendelin.is_empty() && !e.reihen.is_empty(), "{s:?} hat eine Lücke");
            for r in &e.reihen {
                assert!(!r.stuecke.is_empty(), "{s:?}: {} ist leer", r.was);
                for x in &r.stuecke {
                    match x {
                        Stueck::Zu(z, _) => assert!(da.contains(z), "{s:?} verweist auf {z:?}"),
                        Bild(z, ..) | Stueck::Zelle(z, _) => assert!(gibt_es(z), "{s:?}: kein Bild {z:?}"),
                        _ => {}
                    }
                }
            }
            // Three sentences, four where one of them is a word or two.
            assert!(e.text.len() < 420, "{s:?} erzählt zu viel: {} Zeichen", e.text.len());
            for x in ["–", "—", " ;", "  "] {
                assert!(!e.text.contains(x), "{s:?}: „{x}“ im Text");
            }
        }
    }
    /// Every painted sign of the game has its word on the page of signs.
    #[test]
    fn kein_zeichen_ohne_wort() {
        let erklaert: HashSet<_> = [LAGE, KNOEPFE, GRUENDE, ZEIT].into_iter().flatten().map(|x| format!("{}/{}", x.0, x.1)).collect();
        let Some(p) = bilder() else { return };
        for ordner in ["lage", "knopf", "grund", "zeit"] {
            for f in std::fs::read_dir(p.join(ordner)).unwrap() {
                let f = f.unwrap().file_name().into_string().unwrap();
                let Some(n) = f.strip_suffix(".png") else { continue };
                assert!(n == "zeiger" || erklaert.contains(&format!("{ordner}/{n}")), "{ordner}/{n} ist nicht erklärt");
            }
        }
    }
    /// What the sentences say in words instead of taking it from the rules.
    #[test]
    fn worte_im_text_gelten_noch() {
        assert_eq!(regeln::TAG, 18. * 60., "Ein Tag dauert 18 Minuten");
        assert_eq!(regeln::JAHRESZEIT, 4, "Vier Jahreszeiten zu je vier Tagen, Markt jeden vierten");
        assert_eq!(Art::Wachturm.plan().haende, 4, "Vier Wachen");
        assert_eq!((Art::Fischer.plan().haende, Art::Karrenschuppen.plan().haende), (2, 2), "Zwei Leute");
    }
    /// The chains follow the recipes from field, forest and rock to the table.
    #[test]
    fn ketten_gehen_bis_zum_ende() {
        let nur = |v: &[Stueck]| v.iter().filter_map(|s| if let Stueck::Zu(s, _) = s { Some(*s) } else { None }).collect::<Vec<_>>();
        assert_eq!(
            nur(&herkunft(Ware::Brot)),
            [Seite::Bau(Art::Acker), Seite::Ware(Ware::Korn), Seite::Bau(Art::Muehle), Seite::Ware(Ware::Mehl), Seite::Bau(Art::Backstube), Seite::Ware(Ware::Brot)]
        );
        let korn = verbleib(Ware::Korn);
        assert_eq!(korn.len(), 2);
        assert!(korn.iter().any(|w| nur(w).ends_with(&[Seite::Ware(Ware::Brot), Seite::Thema(T::Essen)])));
        assert!(korn.iter().any(|w| nur(w).ends_with(&[Seite::Bau(Art::Taverne), Seite::Thema(T::Laune)])));
        for x in Ware::ALLE {
            assert!(!herkunft(x).is_empty(), "{x:?} kommt nirgends her");
        }
    }
    /// The rank in the book is the one at which the game lets us build it.
    #[test]
    fn rang_im_buch_ist_der_rang_im_spiel() {
        assert!(Art::ALLE.into_iter().filter(|a| a.vorhaben()).all(|a| a.ab() >= Rang::Hofdorf), "ein Vorhaben ohne Rang");
        let mut welt = Welt::neu(1);
        for r in Rang::ALLE {
            (welt.rang, welt.offen) = (r, r.reicht() - 1);
            for a in Art::ALLE.into_iter().filter(|a| *a != Art::Burg && !a.burgteil() && !a.vorhaben()) {
                assert_eq!(welt.erlaubt(a), r >= a.ab(), "{a:?} als {r:?}");
            }
            // One after the other, so only the first of them can be asked for in an empty valley.
            assert_eq!(welt.erlaubt(Art::VORHABEN[0]), r >= Art::VORHABEN[0].ab(), "{r:?}");
            for (i, a) in Art::BURG.into_iter().enumerate() {
                welt.bauten[0].stufe = i as u8;
                assert_eq!(welt.burg_naechstes() == Some(a), r >= a.ab(), "{a:?} als {r:?}");
            }
        }
    }
}
