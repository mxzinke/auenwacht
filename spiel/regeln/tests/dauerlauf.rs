//! The same two observers as in examples/dauer.rs, including the converse of every exception.
#[path = "hilfe/griffe.rs"]
mod griffe;
#[path = "hilfe/waechter.rs"]
mod waechter;
use regeln::{
    leute::{Rolle, Tun, Wirkung},
    vorfall::{Fremd, Sache},
    welt::{Grab, Was},
    *,
};
use waechter::Waechter;

#[test]
fn nur_eine_mahlzeit_fuer_den_aufgenommenen_gast() {
    let mut w = Welt::neu(1);
    let ort = [81., 47.];
    let id = w.stelle_hin(Art::Lager, ort, 0.);
    let b = w.bauten.iter().position(|b| b.id == id).unwrap();
    w.bauten[b].stelle_lager(Ware::Fisch, 4);
    let mut g = griffe::Griffe::neu(&w);
    let gast = Sache::Fremder(Fremd::Pilger);
    w.erinnere([schritte::Akte { nr: gast.nummer(), fassung: 0, wahl: 0, tag: w.tag(), mensch: 1, zweiter: None, mal: 0 }]);
    w.meldungen.push_back(Meldung { zeit: w.zeit, was: Was::Ausgang(gast, String::new(), 2), ort, nr: 0 });
    w.buch.raus[Ware::Fisch as usize] += 1;
    w.bauten[b].entnehmen(Ware::Fisch, 1);
    assert!(g.schritt(&w).is_empty());
    w.bauten[b].entnehmen(Ware::Fisch, 1);
    assert_eq!(g.schritt(&w).len(), 1);
    w.zeit += 0.1;
    w.buch.raus[Ware::Fisch as usize] += 1;
    w.bauten[b].entnehmen(Ware::Fisch, 1);
    assert_eq!(g.schritt(&w).len(), 1);
}

fn meldet(g: &mut Waechter, w: &Welt, grund: &str, n: usize) -> bool {
    (0..n).any(|_| g.schritt(w).iter().any(|(art, _)| art == grund))
}

#[test]
fn nur_solange_jemand_das_richtige_grab_zuschuettet() {
    let mut w = Welt::neu(1);
    w.graeber.push(Grab { ort: [0.; 2], tag: 0, wer: 9911, name: String::new(), offen: true, tiefe: 1., zu: 0. });
    let mut g = Waechter::neu(&w);
    w.leute[0].neuer_plan([Tun::Tu(Haltung::Graben, 9., Wirkung::Zuschuetten(9911))].into());
    assert!(!meldet(&mut g, &w, "Verweis offenes Grab", 35));
    w.graeber[0].wer += 1;
    assert!(meldet(&mut g, &w, "Verweis offenes Grab", 35));
}

#[test]
fn ein_meister_hat_bis_zum_bauende_zeit() {
    let mut w = Welt::neu(1);
    let bau = w.stelle_hin(Art::Lager, [20., 25.], 0.);
    let b = w.bauten.iter().position(|b| b.id == bau).unwrap();
    w.bauten[b].stelle_bau(0.5, None);
    w.leute[0].rolle = Rolle::Fremder;
    w.baumeister.da = Some(meister::Gast { wer: 0, mensch: w.leute[0].id, bau, phase: meister::Phase::Baut, karren: None });
    let mut g = Waechter::neu(&w);
    g.befohlen(&w);
    assert!(!meldet(&mut g, &w, "Gast bleibt für immer", 10));
    w.takt += 40000;
    assert!(!meldet(&mut g, &w, "Gast bleibt für immer", 10));
    w.bauten[b].stelle_bau(1., None);
    w.takt += 40000;
    assert!(meldet(&mut g, &w, "Gast bleibt für immer", 10));
}

#[test]
fn wer_im_sterben_liegt_kann_den_betrieb_nicht_fuehren() {
    let mut w = Welt::neu(1);
    w.zeit = 10. * 45.;
    let bau = w.stelle_hin(Art::Fischer, [20., 25.], 0.);
    let b = w.bauten.iter_mut().find(|b| b.id == bau).unwrap();
    b.ruhe = 500.;
    b.betrieb = bauen::Betrieb::Immer;
    let m = w.leute.iter_mut().find(|m| m.tauglich() && m.rolle == Rolle::Dorf).unwrap();
    m.arbeit = Some(bau);
    m.plan_abbrechen();
    w.leben.geht = Some((m.id, 1));
    assert_eq!(w.lage(bau), Lage::Arbeitet);
    let mut g = Waechter::neu(&w);
    assert!(!meldet(&mut g, &w, "Betrieb hat alles und ruht", 9100));
    w.leben.geht = None;
    assert!(meldet(&mut g, &w, "Betrieb hat alles und ruht", 9100));
}

#[test]
fn der_aeussere_korb_vor_der_haustuer() {
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(Art::Wohnhaus, [20., 25.], 0.);
    let i = w.bauten.iter().position(|b| b.id == id).unwrap();
    let b = &mut w.bauten[i];
    while !b.hausbank() || !b.eckturm() {
        b.saat += 1;
    }
    let (p, _) = w.stapel(&w.bauten[i], Ware::Salzfisch).unwrap();
    let davor = [p[0], p[1] + 0.95];
    assert!(!w.bauten[i].drin(davor, 3.));
    w.leute[0].ort = davor;
    let mut g = griffe::Griffe::neu(&w);
    w.bauten[i].einlagern(Ware::Salzfisch, 1);
    assert!(g.schritt(&w).is_empty());
    w.leute[0].ort[0] += 3.;
    w.bauten[i].einlagern(Ware::Salzfisch, 1);
    assert_eq!(g.schritt(&w).len(), 1);
}

#[test]
fn maeuse_fressen_nur_das_gemeldete_korn_in_diesem_lager() {
    let mut w = Welt::neu(12);
    let id = w.stelle_hin(Art::Lager, [81., 47.], 0.);
    let b = w.bauten.iter().position(|b| b.id == id).unwrap();
    w.bauten[b].stelle_lager(Ware::Korn, 14);
    let mut g = griffe::Griffe::neu(&w);
    let tuer = w.bauten[b].tuer();
    for (ort, n, fehler) in [(tuer, 2, 0), (tuer, 3, 1), ([0.; 2], 2, 1)] {
        w.zeit += 0.1;
        for was in [Was::Verdorben(Ware::Korn, 2), Was::Winter(winterlage::Lage::Maeuse, None)] {
            w.meldungen.push_back(Meldung { zeit: w.zeit, was, ort, nr: 0 });
        }
        w.buch.raus[Ware::Korn as usize] += i64::from(n);
        w.bauten[b].entnehmen(Ware::Korn, n);
        assert_eq!(g.schritt(&w).len(), fehler);
    }
}
