//! rein SAVE.json: which houses are entered and left in a day, and where people stand when they do.
use regeln::*;
use std::collections::BTreeMap;
fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut w = Welt::laden(&text).unwrap();
    let bis: u32 = std::env::var("BIS").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut z: BTreeMap<String, (u32, u32, f32)> = BTreeMap::new();
    for t in 0..10800 {
        let vor: BTreeMap<u32, Option<u32>> = w.leute.iter().map(|m| (m.id, m.drin)).collect();
        w.schritt();
        for m in &w.leute {
            let Some(&alt) = vor.get(&m.id) else { continue };
            if alt == m.drin {
                continue;
            }
            let Some(b) = m.drin.or(alt).and_then(|id| w.bau(id)) else { continue };
            if t < bis * 10 {
                println!(
                    "{:5.1} s {:?} {} {} {:?} {:?} {:.2} Saat {}",
                    t as f32 / 10.,
                    m.wer,
                    if m.drin.is_some() { "rein" } else { "raus" },
                    m.id,
                    b.art,
                    b.tuer(),
                    b.dreh.to_degrees(),
                    b.saat % 8
                );
            }
            let e = z.entry(format!("{:?}", b.art)).or_default();
            if m.drin.is_some() {
                e.0 += 1
            } else {
                e.1 += 1
            }
            e.2 = e.2.max(abstand(m.ort, b.tuer()));
        }
    }
    println!("{z:#?}");
}
