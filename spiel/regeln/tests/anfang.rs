//! The first hour brings one new thing after the other, never a heap, never a long silence.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
use regeln::{welt::Was, *};

#[test]
fn neues_kommt_einzeln_und_nie_ist_es_lange_still() {
    for saat in 0..4 {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let mut wahl = wahl::Wahl::neu(&w);
        let (start, mut gelesen, mut neu) = (w.zeit, 0, vec![]);
        while w.zeit < start + 3600. {
            w.schritt();
            let takt = (w.zeit * 10.).round() as u64;
            if takt % 50 == 0 {
                wahl.schau(&w);
            }
            if takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            let frisch = (w.gemeldet - gelesen) as usize;
            for m in w.meldungen.iter().rev().take(frisch) {
                if let Was::Neu(a) = m.was {
                    neu.push((m.zeit - start, a));
                }
            }
            gelesen = w.gemeldet;
        }
        println!("Saat {saat}: {neu:?}, längste Lücke ohne Schürfen {:.0} s", wahl.ohne_erkunden.dauer);
        assert!((4..=5).contains(&neu.len()), "Saat {saat}: {neu:?}");
        assert!(neu.windows(2).all(|x| x[1].0 - x[0].0 >= 80.), "Saat {saat}: zwei auf einmal, {neu:?}");
        assert!(wahl.anfang.dauer <= 180. && wahl.ohne_erkunden.dauer <= 210., "Saat {saat}: {}", wahl.ohne_erkunden.ort());
    }
}
