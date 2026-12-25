//! Two hours of play: always something to decide, and new things one at a time.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
use regeln::{welt::Was, *};

/// Every wait of more than three minutes, and when which building became possible.
fn zwei_stunden(saat: u64) -> (Vec<wahl::Luecke>, Vec<f64>) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let mut wahl = wahl::Wahl::neu(&w);
    let (start, mut gelesen, mut neu) = (w.zeit, 0, vec![]);
    while w.zeit < start + 7205. {
        w.schritt();
        let takt = (w.zeit * 10.).round() as u64;
        if takt % 50 == 0 {
            wahl.schau(&w);
        }
        if takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let frisch = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
        neu.extend(w.meldungen.iter().rev().take(frisch).filter(|m| matches!(m.was, Was::Neu(_))).map(|m| m.zeit - start));
        gelesen = w.gemeldet;
    }
    (wahl.luecken, neu)
}
#[test]
fn nie_lange_ohne_entscheidung_und_neues_einzeln() {
    let laeufe: Vec<_> = std::thread::scope(|s| (0..8).map(|k| s.spawn(move || zwei_stunden(k))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let mut warten = 0;
    for (saat, (luecken, neu)) in laeufe.iter().enumerate() {
        for l in luecken {
            println!("Saat {saat}: {}", l.ort());
            assert!(l.dauer < 270., "Saat {saat}: {}", l.ort());
        }
        warten += (!luecken.is_empty()) as usize;
        let stunde = neu.iter().filter(|t| **t < 3600.).count();
        assert!((3..=5).contains(&stunde), "Saat {saat}: {stunde} neue Bauten in der ersten Stunde");
        assert!(neu.windows(2).all(|x| x[1] - x[0] > 60.), "Saat {saat}: zwei neue Sachen auf einmal, {neu:.0?}");
    }
    // Chance leaves a hole now and then; 45 of 48 villages have none.
    assert!(warten <= 1, "{warten} von 8 Dörfern warten länger als drei Minuten");
}
