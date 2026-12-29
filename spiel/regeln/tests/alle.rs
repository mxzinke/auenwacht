//! All tests of the rules in one program: werkzeug/proben [WORD …], the slow ones only with werkzeug/proben voll.
mod abbruch;
mod alarm;
mod anbauten;
mod anfang;
mod anlaesse;
mod baenke;
mod baumeister;
mod bauplatz;
mod baustelle;
mod begegnen;
mod beistand;
mod belebt;
mod beliebt;
mod bitten;
mod boten;
mod dauerlauf;
mod dorf;
mod eis;
mod erlass;
mod eroberung;
mod fehde;
mod fest;
mod flucht;
mod folgt;
mod freischalten;
mod frieden;
mod gasthaus;
mod gedaechtnis;
mod gedraenge;
mod gefahr;
mod geschichten;
mod gross;
mod gruendung;
mod handelsdorf;
mod handgriff;
mod herren;
mod herrschaft;
mod hofarbeit;
mod hopfen;
mod jagd;
mod jahr;
mod jahreszeiten;
mod johanni;
mod kampf;
mod kapelle;
mod kasse;
mod kenner;
mod kirche;
mod krieg;
mod land;
mod leben;
mod logik;
mod mauer;
mod meister;
mod nachbarfuhre;
mod nacht;
mod not;
mod plaetze;
mod raten;
mod raub;
mod raubzug;
mod regeljagd;
mod regisseur;
mod spielfluss;
mod springt;
mod stand;
mod steuern;
mod stille;
mod strasse;
mod streit;
mod stunde;
mod taeler;
mod taufe;
mod termine;
mod ueberfall;
mod vergehen;
mod vollzug;
mod vorfall;
mod vorhaben;
mod werkbank;
mod werkplaetze;
mod winter;
mod winterfrage;
mod winterlage;
mod wirkt;
mod wochenmarkt;
mod zahltag;
mod zuchtbulle;
mod zuzug;
mod zweck;

/// A file nobody names here would never be tried.
#[test]
fn keine_datei_fehlt() {
    let hier = include_str!("alle.rs");
    for d in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests")).unwrap() {
        let n = d.unwrap().file_name().into_string().unwrap();
        if let Some(n) = n.strip_suffix(".rs").filter(|n| *n != "alle") {
            assert!(hier.contains(&format!("mod {n};")), "tests/alle.rs kennt {n} nicht");
        }
    }
}
mod wein;
mod zufahrt;
