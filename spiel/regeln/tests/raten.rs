//! What the steward goes by: how long things last, what comes first, what is on its way, and when the next rank is given.
use regeln::markt::Gast;
use regeln::wunsch::Rang;
use regeln::*;

fn still(saat: u64, tag: f64) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    // What is ordered here is ordered by hand.
    w.steuer.von_hand = true;
    w.zeit = tag * TAG as f64;
    w
}
fn setze(w: &mut Welt, x: Ware, n: u16) {
    for b in &mut w.bauten {
        b.lager[x] = 0;
    }
    w.dinge.retain(|d| d.ware != x);
    w.bauten[0].lager[x] = n;
    w.buch.rein[x as usize] = w.buch.raus[x as usize] + n as i64;
}
/// Food for six days and not a log in the house: the wood ends first, and it is unloaded first when the purse is thin.
#[test]
fn was_zuerst_ausgeht_kommt_zuerst() {
    let mut w = still(7, 13. + 9. / 24.);
    for x in Ware::ESSEN.into_iter().chain([Ware::Kohle, Ware::Brennholz]) {
        setze(&mut w, x, 0);
    }
    w.leute.iter_mut().for_each(|m| (m.plan, m.traegt) = (Default::default(), None));
    let am_tag = w.haushalte.len() as u16 * 2;
    setze(&mut w, Ware::Kohl, 6 * am_tag);
    assert!(w.feuer_reicht() < 0.5 && w.essen_reicht() > 5., "{} und {}", w.feuer_reicht(), w.essen_reicht());
    assert!(w.holz_vor_essen());
    w.taler = 20;
    w.bestellt[Ware::Kohl as usize] = 40;
    w.bestellt[Ware::Brennholz as usize] = 40;
    let rein = |w: &Welt, x: Ware| w.buch.rein[x as usize];
    let (holz, kohl) = (rein(&w, Ware::Brennholz), rein(&w, Ware::Kohl));
    let tag = w.bringt_wann(Ware::Brennholz).unwrap().0;
    while w.zeit < (tag + 1) as f64 * TAG as f64 {
        w.schritt();
    }
    assert!(rein(&w, Ware::Brennholz) > holz, "kein Holz gekauft");
    assert_eq!(rein(&w, Ware::Kohl), kohl, "das Geld ging für Kohl weg");
    // In summer nobody asks after firewood.
    assert!(!still(7, 5.).holz_vor_essen());
}
/// Of what the purse does not bear nothing is suggested, and what is on order with the same dealer is paid first.
#[test]
fn der_beutel_setzt_die_menge() {
    let mut w = still(7, 13. + 9. / 24.);
    w.bestellt = [0; WAREN];
    let preis = w.bestellpreis(Ware::Kohl);
    w.taler = 3 * preis + preis - 1;
    assert_eq!(w.bezahlbar(Ware::Kohl), 3);
    w.bestellt[Ware::Kohl as usize] = 2;
    assert_eq!(w.bezahlbar(Ware::Kohl), 1);
    w.taler = 0;
    assert_eq!(w.bezahlbar(Ware::Kohl), 0);
}
/// A house at the end of its strength does not wait four days for a cart.
#[test]
fn ein_wagen_kommt_rechtzeitig_oder_nicht() {
    let mut w = still(7, 13. + 9. / 24.);
    for x in [Ware::Kohle, Ware::Brennholz] {
        setze(&mut w, x, 0);
    }
    w.haushalte.iter_mut().for_each(|h| (h.kalt, h.glut) = (0., 0.));
    assert!(w.kommt_rechtzeitig(Ware::Brennholz, w.tag() + 4));
    w.haushalte[0].kalt = 3.;
    assert!(w.kommt_rechtzeitig(Ware::Brennholz, w.tag() + 1));
    assert!(!w.kommt_rechtzeitig(Ware::Brennholz, w.tag() + 4));
    assert!(w.kommt_rechtzeitig(Ware::Waffen, w.tag() + 9), "auf Spieße wartet man");
}
/// Three spears ordered are three that nobody has to buy again: not on the wagon, not on the square, not in somebody's arms.
#[test]
fn bestellte_waffen_zaehlen_bis_auf_den_turm() {
    let mut w = still(7, 5. + 9. / 24.);
    let turm = w.stelle_hin(Art::Wachturm, [24., 24.], 0.);
    for b in &mut w.bauten {
        b.lager[Ware::Waffen] = 0;
    }
    let plaetze = Art::Wachturm.plan().haende as u16;
    assert_eq!(w.spiesse_fehlen(), plaetze);
    w.taler = 400;
    w.bestellt[Ware::Waffen as usize] = plaetze;
    let wachen: Vec<u32> = w.dorf().filter(|m| m.wer != Wer::Kind && m.id != 0).map(|m| m.id).take(plaetze as usize).collect();
    for id in wachen {
        w.befehl(Befehl::Umsetzen { mensch: id, bau: Some(turm) }).unwrap();
    }
    let (tag, _): (u32, Gast) = w.bringt_wann(Ware::Waffen).unwrap();
    while w.bau(turm).unwrap().lager[Ware::Waffen] < plaetze {
        w.schritt();
        assert_eq!(w.spiesse_fehlen(), 0, "Tag {} um {}: noch einmal kaufen?", w.tag(), w.stunde());
        assert!(w.tag() < tag + 3, "sie kommen nie an");
    }
}
/// All ticks are green: the hour is named, and at that hour it happens.
#[test]
fn der_neue_rang_hat_eine_stunde() {
    let mut w = still(7, 3. + 9. / 24.);
    assert_eq!(w.rang, Rang::Weiler);
    let ids: Vec<u32> = w.haushalte.iter().map(|h| h.id).collect();
    for (k, h) in ids.into_iter().enumerate() {
        let id = w.stelle_hin(Art::Wohnhaus, [-60. + 14. * (k % 8) as f32, -60. + 16. * (k / 8) as f32], 0.);
        w.haushalte.iter_mut().find(|x| x.id == h).unwrap().haus = Some(id);
    }
    w.haushalte.iter_mut().for_each(|h| (h.hunger, h.kalt) = (0., 0.));
    let bis = w.rang_steht_an().expect("alles ist da");
    assert!((7.9..8.1).contains(&bis), "{bis}");
    while w.stunde() < 16.9 {
        w.schritt();
        // Whoever arrives today has a roof as well.
        let dach = w.haushalte[0].haus;
        w.haushalte.iter_mut().for_each(|h| (h.hunger, h.kalt, h.haus) = (0., 0., h.haus.or(dach)));
        assert_eq!(w.rang, Rang::Weiler);
        assert!(w.rang_steht_an().is_some_and(|x| (x - (17. - w.stunde())).abs() < 0.01));
    }
    while w.stunde() < 17.1 {
        w.schritt();
    }
    assert_eq!(w.rang, Rang::Hofdorf);
    assert_eq!(w.rang_steht_an(), None, "für das Dorf fehlt noch viel");
}
