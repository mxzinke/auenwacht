//! One harvest, two recipes, one beer.
#[path = "hilfe/altstadt.rs"]
mod altstadt;
use regeln::{
    Art::*,
    Ware::*,
    abbruch::BEDENKZEIT,
    kalender::{self, am},
    markt::{Gast, Preisgrund},
    *,
};

fn dorf(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.steuer.von_hand = true;
    w.kerben = [None; WAREN];
    w.offen = wunsch::REIHE.len() - 1;
    w
}

fn dazu(w: &mut Welt, id: u32, ware: Ware, n: u16) {
    w.bau_mut(id).unwrap().lager[ware] += n;
    w.buch.rein[ware as usize] += n as i64;
}

fn brauer(w: &mut Welt) -> u32 {
    let id = w.stelle_hin(Braukeller, [25., 26.], 0.);
    let m = &mut w.leute[1];
    (m.arbeit, m.fest, m.ort, m.drin) = (Some(id), true, [25., 29.7], None);
    m.plan.clear();
    w.nach_dem_laden();
    id
}

#[test]
fn im_september_von_der_stange_ins_lager() {
    for saat in 1..=3 {
        let mut w = dorf(saat);
        let id = brauer(&mut w);
        let g = w.stelle_hin(Hopfengarten, [18., 26.], 0.);
        w.bau_mut(g).unwrap().an = Some(id);
        assert_eq!(w.bau(g).unwrap().stellen(), 0);
        let tag = |im| kalender::im_jahre(0, im) as f64 * TAG as f64;
        for im in am(4, 16)..=am(9, 8) {
            w.zeit = tag(im) - 0.01;
            w.schritt();
            let b = w.bau(g).unwrap();
            if im < am(9, 8) {
                assert_eq!(b.reif, 0);
            }
            if im == am(4, 16) {
                assert!(b.wuchs > 0. && b.wuchs < 0.5);
            }
            if im == am(7, 25) {
                assert!(b.wuchs > 0.6);
            }
        }
        let reif = w.bau(g).unwrap().reif;
        assert!(reif > 0);
        let mut gepflueckt = false;
        let mut getragen = false;
        while w.zeit < tag(am(10, 10)) && w.bau(g).unwrap().reif > 0 {
            w.schritt();
            gepflueckt |= w.leute.iter().any(|m| m.arbeit == Some(id) && m.haltung == Haltung::Schirren);
            getragen |= w.leute.iter().any(|m| matches!(m.traegt, Some((Hopfen, _))));
        }
        for _ in 0..500 {
            w.schritt();
        }
        assert!(gepflueckt && getragen, "Tal {saat}");
        assert_eq!(w.bauten.iter().filter(|b| b.art.lager()).map(|b| b.lager[Hopfen]).sum::<u16>(), reif, "Tal {saat}");
        w.zeit = tag(am(1, 6)) - 0.01;
        w.schritt();
        let b = w.bau(g).unwrap();
        assert_eq!((b.reif, b.wuchs), (0, 0.));
        w.bilanz().unwrap();
    }
}

#[test]
fn der_brauer_holt_hopfen_und_braut_auch_ohne_ihn() {
    let mut w = dorf(1);
    let id = brauer(&mut w);
    let lager = w.bauten[1].id;
    dazu(&mut w, lager, Hopfen, 1);
    dazu(&mut w, id, Korn, 2);
    dazu(&mut w, id, Brennholz, 2);
    for (bier, mit) in [(3, true), (5, false)] {
        let bis = w.tag() + 2;
        while w.tag() < bis && w.buch.rein[Bier as usize] < bier {
            w.schritt();
        }
        assert_eq!(w.buch.rein[Bier as usize], bier);
        assert_eq!(w.gehopft, mit);
        assert_eq!(w.buch.raus[Hopfen as usize], 1);
        assert_eq!(w.buch.raus[Korn as usize], if mit { 1 } else { 2 });
        assert_eq!(w.marktpreis(Bier), Bier.wert() + mit as i32);
        w.bilanz().unwrap();
        w = Welt::laden(&w.speichern()).unwrap();
        assert_eq!(w.gehopft, mit);
    }
}

#[test]
fn haendler_zahlt_fuer_hopfen_und_mehr_fuers_bier() {
    let mut w = dorf(2);
    w.stelle_hin(Marktplatz, [-34., 26.], 0.);
    let lager = w.bauten[1].id;
    dazu(&mut w, lager, Hopfen, 7);
    w.befehl(Befehl::Sperre(Hopfen, true)).unwrap();
    assert_eq!(w.kerbe_gilt(Hopfen), None);
    w.befehl(Befehl::Sperre(Hopfen, false)).unwrap();
    w.kerben[Hopfen as usize] = Some(4);
    assert_eq!(Hopfen.kaeufer().count(), 2);
    let tag = (1..=24).find(|&t| w.gaeste(t).contains(&Gast::Salzfuhrmann)).unwrap();
    w.zeit = (tag as f64 + 0.08) * TAG as f64;
    while w.tag() == tag && !w.haendler.iter().any(|h| h.gehandelt[Hopfen as usize] > 0) {
        w.schritt();
    }
    let h = w.haendler.iter().find(|h| h.gehandelt[Hopfen as usize] > 0).unwrap();
    assert_eq!(h.gehandelt[Hopfen as usize], 3);
    assert_eq!(w.bestand(Hopfen), 4);
    let preis = w.erloes(h, Bier);
    w.gehopft = true;
    assert_eq!(w.erloes(h, Bier), preis + 1);
    assert!(w.preisgruende(h, Bier, false).contains(&(Preisgrund::Gehopft, 1)));
    assert!(!w.preisgruende(h, Hopfen, false).contains(&(Preisgrund::Gehopft, 1)));
    w.bilanz().unwrap();
}

#[test]
fn am_brauhaus_bauen_und_mit_der_taverne_abreissen() {
    let mut w = Welt::gegruendet(1, &gruendung::Aufbruch::vorschlag(1));
    while w.einwohner() < 29 {
        w.familie_kommt((29 - w.einwohner()).min(4));
    }
    assert!(!w.erlaubt(Hopfengarten) && !w.erlaubt(Braukeller));
    w.familie_kommt(1);
    assert!(w.erlaubt(Hopfengarten) && w.erlaubt(Braukeller));
    let haus = w.stelle_hin(Taverne, [25., 26.], 0.);
    let (o, d) = w.anbauplaetze(Braukeller)[0];
    let brau = w.stelle_hin(Braukeller, o, d);
    let (o, d) = w.anbauplaetze(Hopfengarten)[0];
    assert_eq!(w.pruefe(Hopfengarten, o, d), Ok(Some(brau)));
    let g = w.stelle_hin(Hopfengarten, o, d);
    w.haushalten();
    assert_eq!(w.kerbe_gilt(Hopfen), Some(38));
    assert_eq!(w.abriss_folgen(haus).anbauten, 2);
    w.befehl(Befehl::Abriss(haus)).unwrap();
    w.zeit += BEDENKZEIT;
    w.schritt();
    assert!(w.bau(g).unwrap().abriss);
    w.befehl(Befehl::Abriss(g)).unwrap();
    assert!([g, brau, haus].into_iter().all(|id| w.bau(id).unwrap().fertig()));
    w.bilanz().unwrap();
}

#[test]
fn alte_stadt_kennt_noch_keinen_hopfen() {
    let w = Welt::laden(&altstadt::geschrieben().to_string()).unwrap();
    assert_eq!(w.bestand(Hopfen), 0);
    assert!(!w.gehopft);
    w.bilanz().unwrap();
}
