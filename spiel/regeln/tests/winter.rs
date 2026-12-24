//! The first winter hurts whoever does not listen, and spares whoever does.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::{Tod, Was};
use regeln::*;

/// Day of the first warning, hours of frost of all households together, dead of cold and those who left.
fn winter(saat: u64, hacker: usize, folgt: bool) -> (Option<u32>, usize, usize) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.hacker = Some((hacker, folgt));
    let (mut warnung, mut stunden, mut fort, mut h, mut gelesen) = (None, 0, 0, 99, 0);
    while w.tag() < 16 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        fort += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Tot(_, Tod::Kaelte) | Was::Wegzug(_))).count();
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            stunden += w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
            warnung = warnung.or_else(|| w.vorsorge().map(|_| w.tag()));
        }
    }
    (warnung, stunden, fort)
}
#[test]
fn wer_auf_die_warnung_hoert_friert_nicht() {
    let laeufe: Vec<_> = std::thread::scope(|s| (0..3).map(|k| [(0, false), (1, true)].map(|(n, folgt)| s.spawn(move || winter(k, n, folgt)))).collect::<Vec<_>>().into_iter().map(|h| h.map(|x| x.join().unwrap())).collect());
    println!("{laeufe:?}");
    for (saat, [taub, hoert]) in laeufe.iter().enumerate() {
        // Before the first snow, with days left to split wood.
        assert!(taub.0.is_some_and(|t| t < 3 * JAHRESZEIT), "Saat {saat}: keine Warnung vor dem Winter, {taub:?}");
        assert!(hoert.1 == 0 && hoert.2 == 0, "Saat {saat}: trotz Vorsorge {hoert:?}");
    }
    assert!(laeufe.iter().filter(|l| l[0].1 > 24).count() == 3, "Ohne Vorsorge tut es nicht weh: {laeufe:?}");
}
