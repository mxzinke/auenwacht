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
    assert_eq!(w.hochzeit_fehlt(0, Mitgift::Land).as_deref(), Some("Dir fehlen noch 4 Ansehen."));
    let h = &mut w.herrschaften.liste[0];
    h.gedaechtnis.merke(Seite::Wir, Tat::Geschenk, 1., tag, h.wesen.gedaechtnis);
    let taler = w.taler;
    assert!(w.befehl(Befehl::Hochzeit(0, Mitgift::Land)).is_err());
    w.befehl(Befehl::Hochzeit(0, Mitgift::Taler)).unwrap();
    assert_eq!(w.taler, taler + 30);
}

fn mit_weiler() -> Welt {
    // Only the wide map persists its hamlets. The small test valley has no territory grid.
    let mut w = Welt::gross(5001);
    w.sitze_beziehen(true);
    w.taler = 100;
    for h in &mut w.haushalte {
        h.stelle_stimmung(0.8, h.dank(), h.verdrossen());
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
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 3);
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
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(0., h.dank(), h.verdrossen()));
    w.herren_allein(1);
    assert_eq!(w.weiler_aussicht(0).unwrap().tage, 0);
}

use regeln::herrschaft::abhaengig::{Handel, LAST, TAGE};
fn handelsdorf() -> Welt {
    let mut w = nachbarn();
    let ware = w.herrschaft(0).unwrap().wesen.mangel;
    let n = LAST * TAGE as u16;
    w.bauten[0].einlagern(ware, n);
    w.buch.rein[ware as usize] += n as i64;
    w
}
#[test]
fn lieferungen_bringen_land_ohne_besatzung() {
    let mut w = handelsdorf();
    let ware = w.herrschaft(0).unwrap().wesen.mangel;
    let (taler, da) = (w.taler, w.lieferbar(ware));
    for tag in 0..TAGE {
        assert!(w.befehl(Befehl::Nachbarhandel(0, Handel::Fuegen)).is_err());
        w.befehl(Befehl::Nachbarhandel(0, if tag == 0 { Handel::Verkaufen } else { Handel::Schenken })).unwrap();
        assert_eq!(w.bindung_an_uns(0).tage, tag + 1);
        assert!(w.befehl(Befehl::Nachbarhandel(0, Handel::Schenken)).is_err());
        w.zeit += TAG as f64;
    }
    assert_eq!(w.taler, taler + LAST as i32 * ware.wert());
    assert_eq!(w.lieferbar(ware), da - LAST as u32 * TAGE as u32);
    w.bilanz().unwrap();
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.befehl(Befehl::Nachbarhandel(0, Handel::Fuegen)).unwrap();
    assert!(w.land.gebiete[2].eigen);
    assert_eq!(w.besatzung(0), (0, 0));
    assert!(w.befehl(Befehl::Nachbarhandel(0, Handel::Verkaufen)).is_err());
    w.herren_allein(6);
    assert!(w.herrschaft(0).unwrap().vogtei.is_some());
}
#[test]
fn keine_eigenen_oder_zurueckverkauften_waren() {
    let mut w = handelsdorf();
    assert!(w.befehl(Befehl::Nachbarhandel(255, Handel::Schenken)).is_err());
    let h = &mut w.herrschaften.liste[0];
    h.wesen.ueberfluss = h.wesen.mangel;
    assert!(w.befehl(Befehl::Nachbarhandel(0, Handel::Verkaufen)).is_err());
    assert_eq!(w.bindung_an_uns(0).tage, 0);
}
#[test]
fn sperre_kostet_ansehen_und_lieferpausen_zaehlen() {
    let mut w = handelsdorf();
    w.befehl(Befehl::Nachbarhandel(0, Handel::Schenken)).unwrap();
    let vorher = w.gunst_von(0, Seite::Wir);
    w.befehl(Befehl::Nachbarhandel(0, Handel::Sperren)).unwrap();
    assert!(w.gunst_von(0, Seite::Wir) < vorher);
    w.zeit += TAG as f64;
    assert!(w.befehl(Befehl::Nachbarhandel(0, Handel::Schenken)).is_err());
    w.zeit += 2. * TAG as f64;
    assert_eq!(w.bindung_an_uns(0).tage, 0);
    w.befehl(Befehl::Nachbarhandel(0, Handel::Oeffnen)).unwrap();
    w.befehl(Befehl::Nachbarhandel(0, Handel::Schenken)).unwrap();
    assert_eq!(w.bindung_an_uns(0).tage, 1);
}

#[test]
fn verschwagerte_bitten_um_hilfe_und_merken_sich_den_wortbruch() {
    use regeln::herrschaft::{
        Kunde,
        sinn::Erwaegung,
        zug::{Beutewunsch, Tageszeit},
    };
    let mut w = nachbarn();
    w.herrschaften.friedlich = false;
    for h in &mut w.herrschaften.liste {
        h.naechste_tat = 999;
        h.naechster_bote = 999;
        h.buch.einwohner = 60.;
        h.buch.waffen = 6;
    }
    w.befehl(Befehl::Hochzeit(1, Mitgift::Taler)).unwrap();
    let vorher = w.gunst_von(1, Seite::Wir);
    w.ruesten_probe(0, Erwaegung { gegen: Seite::Herr(1), koepfe: 4, tageszeit: Tageszeit::Mittag, wunsch: Beutewunsch::Alles, aussicht: 0.6, wert: 9. });
    assert!(w.meldungen.iter().any(|m| matches!(&m.was, welt::Was::Herrschaft(1, _, Kunde::Hilferuf))));
    w.herren_allein(3);
    assert!(w.herrschaft(1).unwrap().gedaechtnis.0.iter().any(|x| x.von == Seite::Wir && x.was == Tat::Wortbruch && x.mass >= 1.));
    assert!(w.gunst_von(1, Seite::Wir) < vorher - 3.);
}
