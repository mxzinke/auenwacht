//! The valley as letters: cargo run --example karte -- [seed]
use regeln::*;
fn main() {
    let saat = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let w = Welt::neu(saat);
    let mut zahl = [0; 8];
    for b in &w.land.baeume {
        zahl[w.land.gebiet(b.ort)] += 1;
    }
    for z in (0..256).step_by(5) {
        let mut s = String::new();
        for x in (0..256).step_by(3) {
            let p = [x as f32 - 127., z as f32 - 126.];
            let baum = w.land.baeume.iter().any(|b| (b.ort[0] - p[0]).abs() < 1.5 && (b.ort[1] - p[1]).abs() < 2.5);
            s.push(if w.bauten.iter().any(|b| b.drin(p, 0.5)) {
                '#'
            } else if w.land.nass(p) {
                '~'
            } else if w.land.ist_fels(p) {
                '^'
            } else if baum {
                'T'
            } else {
                [' ', '.', ':', '-', ',', '\'', ';', '"'][w.land.gebiet(p)]
            });
        }
        println!("{s}");
    }
    println!("Bäume je Gebiet {zahl:?}, Adern {:?}", w.adern.iter().map(|a| (a.was, a.ort, w.land.gebiet(a.ort))).collect::<Vec<_>>());
}
