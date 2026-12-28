//! Whether anything runs differently than before: `verlauf [STEPS] [SEED or SAVE.json …]` plays each valley with the careful stand-in and prints a number for the save every so often.
//! The same numbers before and after a change mean the same course, bit by bit. Behind them the milliseconds a thousand steps took.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;
use std::hash::{DefaultHasher, Hash, Hasher};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let schritte: u64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(12_000);
    let saaten = if a.len() > 1 { a[1..].to_vec() } else { [1, 2, 3, 5000, 5001, 5002, 5003, 5004].map(|s| s.to_string()).to_vec() };
    for saat in saaten {
        let t = std::time::Instant::now();
        let mut w = saat.parse().map_or_else(|_| Welt::laden(&std::fs::read_to_string(&saat).unwrap()).unwrap(), Welt::neu);
        eprintln!("{saat}: neu in {} ms", t.elapsed().as_millis());
        let mut s = spieler::Suche::default();
        s.tuechtig = true;
        let summe = |w: &Welt| {
            let text = w.speichern();
            let mut h = DefaultHasher::new();
            text.hash(&mut h);
            (h.finish(), text.len())
        };
        let mut zeile = format!("{saat} {:016x}", summe(&w).0);
        let mut ms = 0.;
        for k in 1..=schritte {
            let t = std::time::Instant::now();
            w.schritt();
            ms += t.elapsed().as_secs_f64() * 1000.;
            if k % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if k % (schritte / 4).max(1) == 0 {
                zeile += &format!(" {:016x}", summe(&w).0);
            }
        }
        println!("{zeile}");
        eprintln!("{saat}: {} Leute, {} Bauten, {} KB, {:.1} ms je 1000 Schritte", w.dorf().count(), w.bauten.len(), summe(&w).1 / 1024, ms * 1000. / schritte as f64);
    }
}
