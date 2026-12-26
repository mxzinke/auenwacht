//! Looks for scenes worth filming: who works out of doors, where and when.
//!   cargo run --release -p regeln --example filmsuche -- STAND SEASON HOUR DAY SECONDS [WORD …]
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let z = |i: usize| a[i].parse::<f64>().unwrap();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let tag = TAG as f64;
    let jahr = tag * JAHRESZEIT as f64 * 4.;
    if z(2) >= 0. {
        w.zeit = (w.zeit / jahr).floor() * jahr + jahr + tag * (z(2) * JAHRESZEIT as f64 + z(4) + z(3) / 24.);
    }
    let mut t = 0.;
    while t < z(5) {
        for _ in 0..300 {
            w.schritt();
        }
        t += 30.;
        let mut v: Vec<String> = vec![];
        for m in w.leute.iter() {
            let tor = w.bauten[0].tuer();
            let bitte = w.bitten.iter().any(|b| b.mensch == m.id && b.stand == wunsch::Stand::Offen);
            let am = if m.drin.is_none() && bitte && (m.ort[0] - tor[0]).hypot(m.ort[1] - tor[1]) < 9. { "Tor" } else { "" };
            let s = am.to_string() + &format!("{:?} {:?} {:?} {:?}", m.haltung, m.traegt, m.fuhre, m.rolle);
            if a[6..].iter().any(|x| s.contains(x.as_str())) {
                let bei = m.drin.and_then(|d| w.bau(d)).map(|b| format!("{:?}", b.art)).unwrap_or_default();
                v.push(format!(
                    "{:?}{}{}@{:.0},{:.0}/{:.1}{}",
                    m.haltung,
                    m.traegt.map_or(String::new(), |x| format!("+{x:?}")),
                    if m.fuhre != leute::Fuhre::Hand { format!("+{:?}", m.fuhre) } else { String::new() },
                    m.ort[0],
                    m.ort[1],
                    m.blick,
                    if bei.is_empty() { bei } else { format!(" in {bei}") }
                ));
            }
        }
        println!("{t:.0}s {:.1}h: {}", w.stunde(), v.join(" | "));
    }
}
