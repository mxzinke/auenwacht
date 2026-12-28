//! Goods do not jump, see hilfe/griffe.rs.
#[path = "hilfe/griffe.rs"]
mod griffe;
#[path = "hilfe/spieler.rs"]
mod spieler;
use griffe::Griffe;
use regeln::*;

#[test]
fn keine_ware_springt() {
    zaehle(1..=3, 10.);
}
/// A year and more with market, castle, war and church. Takes a while, runs by hand.
#[test]
#[ignore]
fn keine_ware_springt_in_der_stadt() {
    let ab = std::env::var("SAAT").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    zaehle(ab..=ab, 26.);
}
fn zaehle(saaten: std::ops::RangeInclusive<u64>, tage: f32) {
    let mut alle: Vec<String> = vec![];
    for saat in saaten {
        let mut w = Welt::neu(saat);
        let mut suche = spieler::Suche::default();
        let mut griffe = Griffe::neu(&w);
        for k in 0..(tage * TAG / SCHRITT) as usize {
            w.schritt();
            let weg = griffe.schritt(&w);
            // What people settle among themselves is paid out of the store at once.
            let abgemacht = w
                .meldungen
                .iter()
                .rev()
                .take(4)
                .any(|m| matches!(m.was, regeln::welt::Was::Beschluss(..) | regeln::welt::Was::Ausgang(..)) && w.zeit - m.zeit < SCHRITT as f64 * 1.5);
            if !abgemacht {
                alle.extend(weg.into_iter().map(|z| format!("Saat {saat} {z} {:?}", w.meldungen.iter().rev().take(2).map(|m| (w.zeit - m.zeit, &m.was)).collect::<Vec<_>>())));
            }
            if k % 200 == 0 {
                spieler::regiere(&mut w, &mut suche);
                griffe = Griffe::neu(&w);
            }
        }
    }
    for z in alle.iter().take(60) {
        println!("{z}");
    }
    assert!(alle.is_empty(), "{} Waren sind gesprungen", alle.len());
}
