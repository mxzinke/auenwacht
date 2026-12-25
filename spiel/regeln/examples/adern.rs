//! Which valleys have no room for a mine at a vein of their own: cargo run --release --example adern -- 60
use regeln::*;
fn main() {
    let n = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(30);
    for saat in 0..n {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        for nr in 0..w.adern.len() {
            let a = w.adern[nr].ort;
            if !w.land.gebiete[w.land.gebiet(a)].eigen { continue }
            let huette = (0..4000).map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt() * 0.45)).map(|(v, l)| ([a[0] + l * v.sin(), a[1] + l * v.cos()], v)).find(|&(o, d)| w.pruefe(Art::Berghuette, o, d).is_ok());
            let Some((ort, dreh)) = huette else { println!("Saat {saat} Ader {nr} {a:?}: kein Platz für die Hütte"); continue };
            let mut v = w.clone();
            v.stelle_hin(Art::Berghuette, ort, dreh);
            let n = v.anbauplaetze(Art::Stollen).into_iter().filter(|&(o, _)| v.ader_bei(o) == Some(nr)).count();
            if n == 0 { println!("Saat {saat} Ader {nr} {a:?}: kein Stollen, Bach {}", w.land.am_bach(a, 8.)); }
        }
    }
}
