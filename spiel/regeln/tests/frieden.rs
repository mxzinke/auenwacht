//! Peaceful changes of ownership, including repeated commands and saves from before the change.
use regeln::herrschaft::{Seite, gedaechtnis::Tat, hochzeit::Mitgift, platz::Platz};
use regeln::*;

fn nachbarn() -> Welt {
    let mut w = Welt::probeland(43, None);
    w.herrschaften_gruenden(&[Platz { ort: [90., -100.], gebiete: vec![2], ..Default::default() }, Platz { ort: [-90., 90.], gebiete: vec![3], ..Default::default() }], true);
    for nr in 0..2 {
        w.land.uebergeben(2 + nr, orte::SPIELER + 1 + nr as u8);
        let tag = w.tag();
        let h = &mut w.herrschaften.liste[nr];
        h.gedaechtnis.merke(Seite::Wir, Tat::Hilfe, 2., tag, h.wesen.gedaechtnis);
    }
    w
}

#[test]
fn hochzeit_bringt_land_bund_und_fest() {
    let mut w = nachbarn();
    let g = (1..w.land.gebiete.len()).find(|&g| w.land.besitzer(g) == orte::NIEMAND && g != w.land.gebiet(w.herrschaft(0).unwrap().platz.mitte())).unwrap();
    w.land.uebergeben(g, orte::SPIELER + 1);
    w.herrschaften.liste[0].gebiete.insert(0, g);
    w.herrschaften.liste[0].haus.kinder.clear();
    assert_eq!(w.hochzeiten_frei(), 2);
    w.befehl(Befehl::Hochzeit(0, Mitgift::Land)).unwrap();
    assert!(w.land.gebiete[g].eigen && !w.herrschaft(0).unwrap().gebiete.contains(&g));
    assert!(w.herrschaften.verbuendet(Seite::Wir, Seite::Herr(0)));
    assert_eq!(w.feier.as_ref().unwrap().anlass, fest::Anlass::Hochzeit);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert!(w.befehl(Befehl::Hochzeit(0, Mitgift::Taler)).is_err());
    assert_eq!(w.hochzeiten_frei(), 1);
    w.bauten[0].stufe = 1;
    assert_eq!(w.hochzeiten_frei(), 2);
    w.bauten[0].stufe = 0;
    w.bauten[0].stufe = 1;
    assert_eq!(w.hochzeiten_frei(), 2);
}
#[test]
fn alte_ehe_zaehlt_und_truppen_kommen_nur_einmal() {
    let mut w = nachbarn();
    w.herrschaften.ehen.push(0);
    let mut stand: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    let herren = stand["herrschaften"].as_object_mut().unwrap();
    herren.remove("anschluss");
    herren.remove("handel");
    let mut w = Welt::laden(&stand.to_string()).unwrap();
    assert_eq!(w.hochzeiten_frei(), 1);
    let n = w.dorf().count();
    w.befehl(Befehl::Hochzeit(1, Mitgift::Truppen)).unwrap();
    assert_eq!(w.dorf().count(), n + 4);
    assert_eq!(w.unsere_rotten().next().unwrap().leute.len(), 4);
    assert!(w.befehl(Befehl::Hochzeit(1, Mitgift::Truppen)).is_err());
    assert_eq!(w.hochzeiten_frei(), 0);
    w.bilanz().unwrap();
}
#[test]
fn taler_brauchen_weniger_ansehen_als_land() {
    let mut w = nachbarn();
    let tag = w.tag();
    let h = &mut w.herrschaften.liste[0];
    h.gedaechtnis.0.clear();
    h.gedaechtnis.merke(Seite::Wir, Tat::Geschenk, 1., tag, h.wesen.gedaechtnis);
    let taler = w.taler;
    assert!(w.befehl(Befehl::Hochzeit(0, Mitgift::Land)).is_err());
    w.befehl(Befehl::Hochzeit(0, Mitgift::Taler)).unwrap();
    assert_eq!(w.taler, taler + 30);
}

fn mit_weiler() -> Welt {
    let mut w = nachbarn();
    let g = (1..w.land.gebiete.len()).find(|&g| w.land.besitzer(g) == orte::NIEMAND).unwrap();
    let platz = orte::Bauplatz { ort: w.land.gebiete[g].mitte, dreh: 0., weit: 9. };
    w.land.orte.weiler.push(orte::Weiler { name: "Linden".into(), gebiet: g, platz, hoefe: vec![] });
    w.taler = 100;
    for h in &mut w.haushalte {
        h.laune = 0.8;
    }
    w.geschichte.feste = 1;
    w.geschichte.letztes_fest = w.tag();
    w
}
#[test]
fn weiler_schliesst_sich_nach_vier_guten_tagen_an() {
    let mut w = mit_weiler();
    let g = w.land.orte.weiler[0].gebiet;
    w.herren_allein(3);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 3);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.herren_allein(1);
    assert_eq!(w.land.besitzer(g), orte::SPIELER);
    assert!(!w.weiler_frei(0));
}
#[test]
fn ein_festtag_reicht_nicht_und_der_balken_faellt() {
    let mut w = mit_weiler();
    w.herren_allein(1);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 1);
    w.taler = 0;
    w.herren_allein(1);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 0);
    w.taler = 100;
    w.geschichte.feste = 0;
    w.herren_allein(5);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 0);
    w.geschichte.feste = 1;
    w.geschichte.letztes_fest = w.tag();
    w.haushalte.iter_mut().for_each(|h| h.laune = 0.);
    w.herren_allein(1);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 0);
}
