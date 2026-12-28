//! How full the square is on the next market day: leutehaufen SAVE.json ...
use regeln::*;
fn main() {
    for datei in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&datei).unwrap()) else { continue };
        let Some(m) = w.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| b.ort) else { continue };
        let mut zeile = vec![];
        let vorher = w.geschichte.marktkauf;
        for _ in 0..8 * 24 {
            for _ in 0..(TAG / 24. / SCHRITT) as usize {
                w.schritt();
            }
            if w.fremder_markt() && (8. ..18.).contains(&w.stunde()) {
                let da = w.leute.iter().filter(|x| x.drin.is_none() && abstand(x.ort, m) < 11.).count();
                zeile.push(format!("{:.0}h {da}/{}", w.stunde(), w.staende.iter().filter(|s| s.da).count()));
            }
        }
        let weit = w.haushalte.iter().filter_map(|h| w.bau(h.haus?)).map(|b| abstand(b.ort, m)).sum::<f32>() / w.haushalte.len().max(1) as f32;
        println!("{} {} Leute, Häuser {weit:.0} m weit, {} Käufe: {}", datei.rsplit('/').next().unwrap(), w.dorf().count(), w.geschichte.marktkauf - vorher, zeile.join(" "));
    }
}
