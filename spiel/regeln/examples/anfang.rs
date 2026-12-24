//! cargo run --release --example anfang -- [seeds]
//! What a careful beginner sees in the first four hours, minute by minute.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{welt::Was, *};

fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(3);
    for saat in 0..n {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let mut gelesen = 0;
        println!("— Saat {saat}, {}", land::TAELER[w.land.tal as usize].name);
        while w.zeit < 4. * 3600. + 7. * 45. {
            w.schritt();
            if (w.zeit * 10.) as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            for m in w.meldungen.iter().skip(w.meldungen.len() - (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize) {
                if matches!(m.was, Was::Neu(_) | Was::Fertig(_) | Was::Rang(_) | Was::Ernte(..) | Was::Tot(..) | Was::Wegzug(_)) {
                    let t = m.zeit - (TAG * 7.4 / 24.) as f64;
                    println!("{}:{:02} Tag {} {:?}", t as u32 / 3600, t as u32 / 60 % 60, w.tag() + 1, m.was);
                }
            }
            gelesen = w.gemeldet;
        }
        println!("Leute {}, Korn {}, Brot {}", w.dorf().count(), w.geschichte.gemacht[Ware::Korn as usize], w.geschichte.gemacht[Ware::Brot as usize]);
    }
}
