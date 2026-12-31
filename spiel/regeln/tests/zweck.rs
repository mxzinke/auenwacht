//! Whoever is out of doors has a reason one can see.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::leute::{Haltung, Rolle, Tun, Wer, Wirkung};
use regeln::zweck::Tat;
use regeln::{TAG, Ware, Welt};

/// How much of their time by daylight the grown-ups spend outside with nothing one could name, from the second day on.
fn ohne_zweck(saat: u64, tage: f64, takt: Option<u64>) -> f64 {
    let (mut w, mut s) = (Welt::neu(saat), spieler::Suche::default());
    let (mut alle, mut ohne) = (0, 0);
    while w.zeit < tage * TAG as f64 {
        w.schritt();
        if takt.is_some_and(|t| w.takt % t == 0) {
            spieler::regiere(&mut w, &mut s);
        }
        if w.takt % 20 != 0 || w.zeit < TAG as f64 || !(6.5..20.).contains(&w.stunde()) {
            continue;
        }
        for m in w.dorf().filter(|m| m.wer != Wer::Kind && m.id != 0 && m.drin.is_none() && m.tot().is_none()) {
            alle += 1;
            ohne += (w.zweck(m).tat == Tat::Nichts) as u32;
        }
    }
    assert!(alle > 5000, "kaum jemand draussen: {alle}");
    ohne as f64 / alle as f64
}
#[test]
fn wer_draussen_ist_hat_einen_grund() {
    let teile: Vec<f64> =
        std::thread::scope(|s| (0..3).map(|k| s.spawn(move || ohne_zweck(k, 4., Some(100)))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    // At a narrow jetty they wait for each other now and then.
    assert!(teile.iter().all(|t| *t < 0.1) && teile.iter().sum::<f64>() < 0.2, "{teile:.3?}");
}
/// Where nobody gives orders there is less to do, but nobody stands about for that.
#[test]
fn auch_ohne_auftrag_steht_niemand_herum() {
    let teile: Vec<f64> = std::thread::scope(|s| (3..6).map(|k| s.spawn(move || ohne_zweck(k, 4., None))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    assert!(teile.iter().all(|t| *t < 0.1), "{teile:.3?}");
}
/// The words over a head follow from the plan alone.
#[test]
fn der_zweck_steht_im_plan() {
    let mut w = Welt::neu(1);
    let (haus, tuer) = w.bauten.iter().find(|b| b.art == regeln::Art::Wohnhaus && b.fertig()).map(|b| (b.id, b.tuer())).unwrap();
    let i = w.leute.iter().position(|m| m.id != 0 && m.wer == Wer::Mann && m.rolle == Rolle::Dorf).unwrap();
    let m = &mut w.leute[i];
    (m.ort, m.drin) = ([tuer[0] + 9., tuer[1]], None);
    m.hergeben();
    m.neuer_plan([Tun::Geh(tuer), Tun::Tu(Haltung::Haemmern, 9., Wirkung::Bauen(haus))].into());
    let z = w.zweck(&w.leute[i]);
    assert_eq!((z.tat, z.haus, z.ziel), (Tat::Baut, Some(haus), Some(tuer)));
    w.leute[i].aufnehmen(Ware::Bretter, 1);
    w.leute[i].neuer_plan([Tun::Geh(tuer), Tun::Tu(Haltung::Heben, 1., Wirkung::Gib(regeln::welt::Stelle::Bau(haus), Ware::Bretter, 1))].into());
    let z = w.zweck(&w.leute[i]);
    assert_eq!((z.tat, z.haus), (Tat::Bringt(Ware::Bretter), Some(haus)));
    // There is no whither for somebody who is there.
    w.leute[i].ort = tuer;
    assert_eq!(w.zweck(&w.leute[i]).ziel, None);
}
