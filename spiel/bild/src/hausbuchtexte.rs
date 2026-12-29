//! What stands in Wendelin's house book. Every number is asked of the rules, only the words are written here.
//! An entry is pictures first, then two or three plain sentences, then Wendelin. Only he may be silly.
use crate::texte;
use regeln::auskunft::STAPEL;
use regeln::bauen::{ANBAUTEN, BURGKELLER, REVIER, Rezept, Weise};
use regeln::fehde::{FRIST, HELFER, STURM};
use regeln::kalender::{Datum, ERNTE, JAHR, JAHRMARKT, MAIMARKT, ROGGEN, RUNDE, SAATSCHLUSS, WINTER};
use regeln::kampf::ATEMPAUSE;
use regeln::kasse::{SOLD, UNTERHALT};
use regeln::leben::BETTEN;
use regeln::leute::{AM_BRUNNEN, ELEND, SPALTEN, STUMPF, WINTERGEDULD, bleibt_frei, fuhrlast};
use regeln::markt::{GELAEUT, Gast, LEIHE, LOHNT_DEN_WEG, RUF, SATT as SATT_AB, SCHLUSS, STANDGELD, kommen};
use regeln::nachtleben::BACKZEIT;
use regeln::not::{ANKUNFT, BEET, BISS, ERHOLT, FOLGEN, FROH, GARBEN, HEIZT, JE_LAST, KARG, LUST, SATT, SCHUR, VERDIRBT, speisekammer};
use regeln::steuer::{HOECHSTSATZ, RUECKLAGE, STEUERTAGE, ZEHNT};
use regeln::strasse::{Decke, JE_STEIN, schwung};
use regeln::vorhaben::{KIRCHWEIH, RUHE};
use regeln::welt::Grund;
use regeln::winter::OFEN;
use regeln::winterfrage::{EISFEUER, STUBEN, TAGE as FRAGETAGE};
use regeln::wunsch::{Anliegen, Rang};
use regeln::{Art, Ware, Welt, bulle, gasthaus, meister};

mod haeuser;
mod themen;
mod waren;
use self::{haeuser::*, themen::*, waren::*};

/// Folder and name of a painted sign.
pub type Zeichen = (&'static str, String);
fn z(ordner: &'static str, name: &str) -> Zeichen {
    (ordner, name.into())
}

/// „Ende Wintermond (November)“, for a day of the year.
fn am(im: u32) -> String {
    let d = Datum::im(im);
    d.heute().map_or(d.kurz(), |h| format!("{} ({h})", d.kurz()))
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
    Steuer,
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
/// Seconds of the rules as time on the village clock, by daylight in spring and autumn.
pub fn uhr(sek: f32) -> String {
    let (auf, ab) = regeln::welt::sonne_am(0.125);
    let h = sek * (ab - auf) / (regeln::TAG - regeln::welt::NACHT as f32);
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
                ("Dorf", bau(&[Burg, Wohnhaus, Lager, Keller, Karrenschuppen, Garten, Festplatz, Pranger, Kapelle])),
                ("Wald", bau(&[Forsthuette, Holzfaeller, Saege, Foerster])),
                ("Wasser", bau(&[Uferhaus, Fischer, Salzerei])),
                ("Hof", bau(&[Bauernhof, Acker, Weide, Ochsenstall, Muehle])),
                ("Berg", bau(&[Berghuette, Steinbruch, Stollen])),
                ("Handwerk", bau(&[Handwerkerhaus, Backstube, Schmiede, Braukeller, Hopfengarten, Weinberg, Kelter])),
                ("Markt", bau(&[Marktplatz, Taverne, Gaestekammer])),
                ("Land und Wehr", bau(&[Vorposten, Wachturm, Mauer, Tor, Eckturm, Weg])),
                ("Große Vorhaben", bau(&[Brunnenhaus, Glockenturm, Marktkreuz, Gaestehaus, Stadtkirche])),
                ("Burg", bau(&Art::BURG)),
            ],
            Kapitel::Waren => vec![
                ("Essen", ware(&Ware::ESSEN)),
                ("Vom Acker", ware(&[Ware::Korn, Ware::Mehl, Ware::Hopfen, Ware::Bier, Ware::Wolle])),
                ("Zum Bauen", ware(&[Ware::Stamm, Ware::Bretter, Ware::Stein, Ware::Glas])),
                ("Zum Heizen", ware(&[Ware::Brennholz, Ware::Kohle])),
                ("Schmiede und Wache", ware(&[Ware::Eisen, Ware::Werkzeug, Ware::Waffen])),
                ("Vom Händler", ware(&[Ware::Salz, Ware::Tuch, Ware::Wein])),
            ],
            Kapitel::Leute => vec![("", thema(&[T::Essen, T::Waerme, T::Not, T::Laune, T::Zuzug, T::Leben, T::Arbeit, T::Bitten]))],
            Kapitel::Zeit => vec![("", thema(&[T::Tag, T::Jahr, T::Winterfragen, T::Streng]))],
            Kapitel::Land => vec![("", thema(&[T::Gebiete, T::Adern, T::Wald, T::Boden]))],
            Kapitel::Markt => vec![
                ("Handeln", thema(&[T::Steuer, T::Markttag, T::Preise, T::Verkaufen, T::Bestellen, T::Winterkohl, T::Sold])),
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
            Seite::Bau(a) if a.burgteil() => welt.bau_frei(a) && welt.rang_reicht(a.ab()),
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
            T::Bitten => "Bitten",
            T::Tag => "Ein Tag",
            T::Jahr => "Ein Jahr",
            T::Gebiete => "Gebiete",
            T::Adern => "Adern",
            T::Wald => "Wald",
            T::Boden => "Ackerboden",
            T::Steuer => "Steuer und Truhe",
            T::Markttag => "Der Markt",
            T::Preise => "Preise",
            T::Verkaufen => "Verkaufen",
            T::Bestellen => "Einkaufen",
            T::Winterkohl => "Kohl auf Borg",
            T::Sold => "Sold und Mauern",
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
            T::Steuer => z("grund", "steuer"),
            T::Markttag => z("knopf", "markt"),
            T::Preise => z("ware", "taler"),
            T::Verkaufen => z("ware", "bretter"),
            T::Bestellen => z("knopf", "karre"),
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
        assert_eq!(regeln::welt::NACHT, 2. * 60., "Dunkel sind davon zwei");
        assert_eq!(Datum::von(0).to_string(), texte::GRUENDUNGSTAG);
        assert_eq!((regeln::kalender::JE_MONAT, regeln::kalender::RUNDE), (2, 4), "Zwei Tage aus jedem Monat, alle vier Tage Zahltag");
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
