//! Where the day of the grown-ups goes, in seconds each, and how fast they get along: zeitmass FROM TO (seeds, forty days of youth)
#[path = "../tests/hilfe/spieler.rs"]
mod spieler;
use regeln::{leute::Haltung, *};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<u32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let mut z: BTreeMap<String, f64> = BTreeMap::new();
    let (mut weg, mut geht, mut n) = (0f64, 0f64, 0f64);
    for saat in a[0]..a[1] {
        let mut w = Welt::neu(saat as _);
        let (start, mut suche) = (w.zeit, spieler::Suche::default());
        while w.zeit - start < 100. * 60. {
            w.schritt();
            let takt = (w.zeit * 10.) as u64;
            if takt % 100 == 0 {
                spieler::regiere(&mut w, &mut suche);
            }
            if takt % 5 != 0 {
                continue;
            }
            for m in w.dorf().filter(|m| m.wer != Wer::Kind && m.id != 0) {
                n += 1.;
                let wo = if m.drin.is_some() { "drin".to_string() } else { format!("{:?}", m.haltung) };
                *z.entry(wo).or_default() += 1.;
                if m.drin.is_none() && m.haltung == Haltung::Gehen {
                    geht += 1.;
                    weg += m.tempo as f64;
                }
            }
        }
    }
    let mut v: Vec<_> = z.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("Gehen {:.3} m/s; {}", weg / geht, v.iter().take(22).map(|(k, x)| format!("{k} {:.2}", x / n * 100.)).collect::<Vec<_>>().join(", "));
}
