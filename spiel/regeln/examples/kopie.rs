//! What a copy of the land costs beside the game, and the first step on it afterwards: `kopie [SEED]`.
use regeln::Welt;
use std::time::Instant;

fn main() {
    let saat = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(5001);
    for (name, mut w) in [("klein", Welt::neu(saat)), ("groß", Welt::gross(saat))] {
        let us = |t: Instant| t.elapsed().as_secs_f32() * 1e6;
        let mut mittel = [0f32; 4];
        for _ in 0..20 {
            let t = Instant::now();
            let kopie = w.land.clone();
            mittel[0] += us(t) / 20.;
            let t = Instant::now();
            w.land.tritt([1.5, 1.5], 0.01);
            mittel[1] += us(t) / 20.;
            let t = Instant::now();
            w.land.baeume[7].wuchs = 0.9;
            mittel[2] += us(t) / 20.;
            let t = Instant::now();
            assert!(w.land.baeume.seit(kopie.baeume.stand()).unwrap() == [7]);
            mittel[3] += us(t) / 20.;
        }
        let [kopie, tritt, baum, seit] = mittel.map(|m| m.round());
        println!(
            "{name}: Kopie {kopie} µs, erster Tritt danach {tritt} µs, erster Baum {baum} µs, Bäume seit {seit} µs, {} Bäume, {} Büsche",
            w.land.baeume.len(),
            w.land.buesche.len()
        );
    }
}
