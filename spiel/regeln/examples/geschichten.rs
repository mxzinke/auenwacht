//! cargo run --release --example geschichten -- [seeds or FILE] [hours] [stumm]
//! Which stories a player hears, when, and how often the same one.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{welt::Was, *};
use std::fmt::Write;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or("3".into());
    let stunden = std::env::args().nth(2).and_then(|x| x.parse::<f64>().ok()).unwrap_or(4.);
    // Somebody who only watches gives no answers.
    let stumm = std::env::args().nth(3).is_some();
    let welten: Vec<Welt> = match arg.parse::<u64>() {
        Ok(n) => (0..n).map(Welt::neu).collect(),
        _ => vec![Welt::laden(&std::fs::read_to_string(&arg).unwrap()).unwrap()],
    };
    // Four villages at a time, told one after the other.
    for (k, gruppe) in welten.chunks(4).enumerate() {
        let texte: Vec<String> =
            std::thread::scope(|s| gruppe.iter().map(|w| s.spawn(move || lauf(w.clone(), stunden, stumm))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        for (i, t) in texte.iter().enumerate() {
            println!("— Saat {}\n{t}", k * 4 + i);
        }
    }
}
fn lauf(mut w: Welt, stunden: f64, stumm: bool) -> String {
    let mut aus = String::new();
    let mut s = spieler::Suche::default();
    let start = w.zeit;
    let mut gelesen = w.gemeldet;
    let mut wie_oft = std::collections::BTreeMap::new();
    while w.zeit < start + stunden * 3600. {
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 && !stumm {
            spieler::regiere(&mut w, &mut s);
        }
        for m in w.meldungen.iter().skip(w.meldungen.len() - (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize) {
            let min = (m.zeit - start) / 60.;
            let h = (m.zeit / TAG as f64).fract() * 24.;
            if let Was::Vorfall(s, n) = &m.was {
                *wie_oft.entry(format!("{s:?}")).or_insert(0) += 1;
                writeln!(aus, "{min:6.1} T{} {h:5.2}  {s:?} {n}", (m.zeit / TAG as f64) as u32).unwrap();
            } else if matches!(m.was, Was::Ausgang(..) | Was::Fest | Was::Rang(_) | Was::Raeuber(_) | Was::Schleicher | Was::Bitte(_)) {
                writeln!(aus, "{min:6.1} T{} {h:5.2}      {:?}", (m.zeit / TAG as f64) as u32, m.was).unwrap();
            }
        }
        gelesen = w.gemeldet;
    }
    writeln!(aus, "{} Geschichten: {wie_oft:?}, Leute {}, Rang {:?}", wie_oft.values().sum::<i32>(), w.einwohner(), w.rang).unwrap();
    aus
}
