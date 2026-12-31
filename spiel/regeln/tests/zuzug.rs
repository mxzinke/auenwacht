//! What keeps newcomers away: whom the lord is shown, and that one missed supper does not close the valley.
use regeln::leute::bleibt_frei;
use regeln::wunsch::Rang;
use regeln::zuzug::{Haelt, RUFSCHAEDLICH};
use regeln::*;

/// Four families under four roofs, one house more, and a full larder in summer.
fn dorf() -> Welt {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    w.zeit = (4. + 7. / 24.) * TAG as f64;
    w.haushalte.iter_mut().for_each(|h| {
        h.stelle_not(0., h.kalt());
        h.stelle_stimmung(0.2, h.dank(), h.verdrossen())
    });
    let leer = w.bauten.iter().filter(|b| b.art == Art::Wohnhaus).count();
    for k in 0..(w.haushalte.len() + 1).saturating_sub(leer) {
        w.stelle_hin(Art::Wohnhaus, [-22. - 12. * k as f32, 12.], 0.);
    }
    let haeuser: Vec<u32> = w.bauten.iter().filter(|b| b.art == Art::Wohnhaus).map(|b| b.id).collect();
    w.haushalte.iter_mut().zip(haeuser).for_each(|(h, b)| h.haus = Some(b));
    essen(&mut w, 60);
    assert_eq!((w.leere_haeuser(), w.zuzug_haelt()), (1, None));
    w
}
fn essen(w: &mut Welt, n: u16) {
    for b in &mut w.bauten {
        for x in Ware::ESSEN {
            b.stelle_lager(x, 0);
        }
    }
    w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap().stelle_lager(Ware::Kohl, n);
}
#[test]
fn ein_verpasstes_abendessen_verzeihen_fremde() {
    let mut w = dorf();
    let arm = w.haushalte[2].id;
    let h = &mut w.haushalte[2];
    h.stelle_not(RUFSCHAEDLICH, h.kalt());
    assert_eq!(w.zuzug_haelt(), None);
    let h = &mut w.haushalte[2];
    h.stelle_not(2., h.kalt());
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Hunger(vec![arm])));
    assert_eq!(w.zuzug_scheut(), Some(welt::Grund::Hunger));
}
#[test]
fn das_groesste_uebel_steht_vorn() {
    let mut w = dorf();
    let [a, b] = [0, 1].map(|i| w.haushalte[i].id);
    let h = &mut w.haushalte[0];
    h.stelle_not(1.5, h.kalt());
    let h = &mut w.haushalte[1];
    h.stelle_not(3., h.kalt());
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Hunger(vec![b, a])));
    w.haushalte[0].haus = None;
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Dach(vec![a])), "erst die eigenen Leute");
    // Whoever is about to leave takes nobody's house.
    w.haushalte[0].packen(0);
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Hunger(vec![b, a])));
}
#[test]
fn die_kammer_nennt_ihre_grenze() {
    let mut w = dorf();
    let n = w.haushalte.len() as u16;
    essen(&mut w, n);
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Vorrat));
    assert_eq!(w.essen_je_familie(), (1., not::speisekammer(false)));
    essen(&mut w, 2 * n);
    assert_eq!(w.zuzug_haelt(), None, "im Sommer reicht das");
    w.zeit += 8. * TAG as f64;
    assert_eq!((w.essen_je_familie().1, w.zuzug_haelt()), (not::speisekammer(true), Some(Haelt::Vorrat)), "vor dem Winter nicht");
}
#[test]
fn der_finsterste_steht_fuer_den_groll() {
    let mut w = dorf();
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(-0.2, h.dank(), h.verdrossen()));
    let h = &mut w.haushalte[1];
    h.stelle_stimmung(-0.9, h.dank(), h.verdrossen());
    assert_eq!(w.zuzug_haelt(), Some(Haelt::Groll(w.haushalte[1].id)));
}
#[test]
fn ein_volles_tal_erholt_sich_mit_der_zeit() {
    let mut w = dorf();
    w.rang = Rang::Marktflecken;
    w.absatz[Ware::Bretter as usize] = 2. * markt::SATT;
    let [heute, dann] = w.druck(Ware::Bretter);
    assert_eq!((heute as i32, w.uebersaettigt(Ware::Bretter)), (2, 2));
    assert!((dann - 2. * (1. - markt::VERBRAUCHT)).abs() < 1e-4);
    assert!(w.marktpreis(Ware::Bretter) < w.bestellpreis(Ware::Bretter) - 1, "der Bogen verspricht vor dem Markt nicht den vollen Preis");
}
#[test]
fn stumpf_bremst_erst_wenn_es_ein_besseres_gibt() {
    let mut w = dorf();
    let id = w.stelle_hin(Art::Saege, [20., 20.], 0.);
    w.bau_mut(id).unwrap().stelle_geschirr(-0.01);
    assert_eq!(w.bremst(w.bau(id).unwrap()), 1.);
    w.geschichte.gemacht[Ware::Werkzeug as usize] = 1;
    assert_eq!(w.bremst(w.bau(id).unwrap()), leute::STUMPF);
    w.bau_mut(id).unwrap().stelle_geschirr(0.5);
    assert_eq!(w.bremst(w.bau(id).unwrap()), 1.);
    assert!(bleibt_frei(6) == 2);
}
#[test]
fn der_wirt_sagt_was_ihm_fehlt() {
    let mut w = dorf();
    let id = w.stelle_hin(Art::Gaestehaus, [26., 26.], 0.);
    let n = w.haushalte.len() as u32;
    essen(&mut w, 0);
    let lager = w.stelle_hin(Art::Lager, [-26., -26.], 0.);
    w.bau_mut(lager).unwrap().stelle_lager(Ware::Brot, n as u16);
    assert_eq!(w.kueche(w.bau(id).unwrap()), (0, Some((Ware::Brot, n, n + 1))), "genau eins je Familie bleibt den Familien");
    w.bau_mut(lager).unwrap().einlagern(Ware::Brot, 1);
    assert_eq!(w.kueche(w.bau(id).unwrap()), (0, None));
}
