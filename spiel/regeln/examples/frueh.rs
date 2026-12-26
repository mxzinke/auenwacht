//! When the first trades stand and the first bread is baked, one line per seed: frueh FROM TO
#[path = "../tests/hilfe/spieler.rs"]
mod spieler;
use regeln::{welt::Was, *};
fn main() {
    let a: Vec<u32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    for saat in a[0]..a[1] {
        let mut w = Welt::neu(saat as _);
        let (start, mut suche, mut brot) = (w.zeit, spieler::Suche::default(), 999.);
        let mut z = std::collections::BTreeMap::new();
        while w.zeit - start < 190. * 60. {
            let vorher = w.gemeldet;
            w.schritt();
            if (w.zeit * 10.) as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut suche);
            }
            let minute = (w.zeit - start) / 60.;
            for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
                if let Was::Fertig(a) = m.was {
                    z.entry(format!("{a:?}")).or_insert(minute);
                }
            }
            if brot > 900. && w.geschichte.gemacht[Ware::Brot as usize] > 0 {
                brot = minute;
            }
        }
        let t = |n: &str| z.get(n).copied().unwrap_or(999.);
        println!(
            "{saat} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {brot:.0} {}",
            t("Saege"),
            t("Fischer"),
            t("Bauernhof"),
            t("Acker"),
            t("Steinbruch"),
            t("Weg"),
            t("Muehle"),
            w.dorf().count()
        );
    }
}
