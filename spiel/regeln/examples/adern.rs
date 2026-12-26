//! Which valleys have no room for a mine at a vein of their own: cargo run --release --example adern -- 60
use regeln::*;
fn main() {
    let n = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(30);
    for saat in 0..n {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        for nr in 0..w.adern.len() {
            let a = w.adern[nr].ort;
            if !w.land.gebiete[w.land.gebiet(a)].eigen {
                continue;
            }
            // The first hut that comes to mind may stand in the way itself: twelve in all directions.
            let huetten: Vec<_> = (0..4000)
                .map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt() * 0.45))
                .map(|(v, l)| ([a[0] + l * v.sin(), a[1] + l * v.cos()], v))
                .filter(|&(o, d)| w.pruefe(Art::Berghuette, o, d).is_ok())
                .step_by(7)
                .take(12)
                .collect();
            let gut = huetten.iter().filter(|&&(ort, dreh)| {
                let mut v = w.clone();
                v.stelle_hin(Art::Berghuette, ort, dreh);
                v.anbauplaetze(Art::Stollen).into_iter().any(|(o, _)| v.ader_bei(o) == Some(nr))
            });
            let (gut, alle) = (gut.count(), huetten.len());
            if gut * 2 < alle || gut == 0 {
                println!("Saat {saat} Ader {nr} {a:?}: Stollen bei {gut} von {alle} Hütten, Bach {}", w.land.am_bach(a, 8.));
            }
        }
    }
}
