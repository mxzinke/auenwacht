//! Raids of the others on us: seen a day before, walked, fought, carried home, and never without a reason.
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::wesen::Kriegsart;
use regeln::herrschaft::zug::*;
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

/// A village with full stores and nobody to guard them, and a bold lord with six spears beyond the meadows.
fn land(saat: u64, art: Kriegsart, friedlich: bool) -> Welt {
    let mut w = Welt::probeland(saat, None);
    let burg = w.bauten[0].id;
    (0..5).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Tuch, 10);
    w.buch.rein[Ware::Tuch as usize] += 10;
    w.herrschaften_gruenden(&[Platz { ort: [104., -100.], dreh: -0.8, ..Default::default() }], friedlich);
    let h = &mut w.herrschaften.liste[0];
    (h.wesen.kriegsart, h.wesen.wagemut, h.naechste_tat) = (art, 0.8, 0);
    (h.buch.waffen, h.buch.einwohner) = (6, 62.);
    w
}
fn bis(w: &mut Welt, tage: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(tage * TAG / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
fn kunden(w: &Welt) -> Vec<Kunde> {
    w.meldungen.iter().filter_map(|m| if let Was::Herrschaft(_, _, k) = &m.was { Some(*k) } else { None }).collect()
}
#[test]
fn sie_kommen_nicht_ohne_vorzeichen() {
    for (saat, art) in [(1, Kriegsart::Viehdieb), (2, Kriegsart::Belagerer), (3, Kriegsart::Droher)] {
        let mut w = land(saat, art, false);
        assert!(bis(&mut w, 6., |w| w.herrschaften.zuege.iter().any(|z| z.von == Seite::Herr(0))), "{art:?}: niemand rüstet, {:?}", w.erwaegt(0));
        let seit = w.zeit;
        assert!(bis(&mut w, 3., |w| w.herrschaften.zuege.iter().any(|z| z.stand == Zugstand::Marsch)), "{art:?}: niemand zieht los");
        assert!(w.zeit - seit >= TAG as f64, "{art:?}: nur {} Tage vorher zu sehen", (w.zeit - seit) / TAG as f64);
        assert!(w.herrschaften.liste[0].buch.fort > 0);
        // They are somewhere on the way, in a saved game as well.
        w = Welt::laden(&w.speichern()).unwrap();
        assert!(bis(&mut w, 0.5, |w| w.herrschaften.zuege[0].stand == Zugstand::Kampf), "{art:?}: sie kommen nicht an");
        let z = &w.herrschaften.zuege[0];
        assert!(z.gelaufen > 2., "{}", z.gelaufen);
        assert_eq!(w.banden.iter().filter(|b| b.land == Some(0)).map(|b| b.koepfe).sum::<u16>(), z.koepfe);
        assert!(bis(&mut w, 1.5, |w| w.herrschaften.zuege.first().is_none_or(|z| z.stand == Zugstand::Daheim)), "{art:?}: {:?}", w.herrschaften.zuege[0].stand);
        let z = w.herrschaften.zuege[0].clone();
        println!("{art:?}: {:?}, {} kamen, {} gingen, Beute {:?} und {} Taler", z.ausgang, z.koepfe, z.heim, z.beute.paare().collect::<Vec<_>>(), z.taler);
        let h = &w.herrschaften.liste[0];
        assert!(h.buch.fort == 0 && h.naechste_tat > w.tag() + 3 && w.anspruch_auf(0));
        assert_eq!((z.beute.summe() > 0 || z.taler > 0), z.ausgang == Ausgang::Gelungen);
        w.bilanz().unwrap();
        println!("{:?}", kunden(&w));
    }
}
#[test]
fn friedlich_heisst_nie() {
    let mut w = land(1, Kriegsart::Viehdieb, true);
    assert!(!bis(&mut w, 8., |w| !w.herrschaften.zuege.is_empty()));
}
/// Spears are reason enough to stay at home, and an empty barn over there is reason enough to come.
#[test]
fn es_hat_gruende() {
    let mut w = land(1, Kriegsart::Belagerer, false);
    while w.tag() < 4 {
        w.schritt();
    }
    let wert = |w: &Welt| w.erwaegt(0).unwrap().wert;
    let vorher = wert(&w);
    w.herrschaften.liste[0].buch.essen = 0.;
    let hungrig = wert(&w);
    assert!(hungrig > vorher, "{hungrig} {vorher}");
    for m in w.leute.iter_mut().filter(|m| m.rolle == leute::Rolle::Dorf && m.id != 0 && m.wer != leute::Wer::Kind).take(8) {
        m.waffe = true;
    }
    assert!(wert(&w) < vorher.min(0.), "acht Spieße schrecken nicht: {}", wert(&w));
}

#[test]
fn nach_der_niederlage_keine_neue_angriffswelle() {
    use regeln::herrschaft::eroberung::Siegwahl;
    let mut w = land(1, Kriegsart::Viehdieb, false);
    assert!(bis(&mut w, 6., |w| w.herrschaften.zuege.iter().any(|z| z.stand == Zugstand::Ruestet)));
    w.herrschaften.liste[0].besiegt = true;
    w.befehl(Befehl::Siegwort(0, Siegwahl::Abziehen)).unwrap();
    w = Welt::laden(&w.speichern()).unwrap();
    assert!(!bis(&mut w, 3., |w| w.herrschaften.zuege.iter().any(|z| z.stand == Zugstand::Marsch)));
    assert_eq!(w.herrschaften.liste[0].buch.fort, 0);
}

#[test]
fn bei_der_einnahme_zieht_auch_die_bande_ab() {
    use regeln::herrschaft::eroberung::Siegwahl;
    let mut w = land(2, Kriegsart::Belagerer, false);
    w.sie_kommen(0, 4);
    assert!(bis(&mut w, 0.3, |w| w.herrschaften.zuege[0].stand == Zugstand::Kampf));
    let id = w.herrschaften.zuege[0].bande.unwrap();
    w.herrschaften.liste[0].besiegt = true;
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    let mut w = Welt::laden(&w.speichern()).unwrap();
    bis(&mut w, 2. / TAG, |_| false);
    assert!(w.banden.iter().all(|b| b.id != id || b.flieht));
    assert!(bis(&mut w, 0.5, |w| w.banden.iter().all(|b| b.id != id)));
    assert!(w.herrschaften.forderung.is_none() && !w.anspruch_auf(0));
    w.bilanz().unwrap();
}
