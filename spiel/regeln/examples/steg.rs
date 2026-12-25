//! Depth of the water along every fishing stage: steg SAVE.json ...
use regeln::*;
fn main() {
    for a in std::env::args().skip(1) {
        let Ok(w) = Welt::laden(&std::fs::read_to_string(&a).unwrap()) else { continue };
        for b in w.bauten.iter().filter(|b| b.art == bauen::Art::Fischer) {
            let y: Vec<_> = (-4..=8).map(|z| format!("{:.2}", w.land.y(b.welt([0., z as f32])))).collect();
            println!("{} {} {:?} dreh {:.2} y(z=-4..8) {}", a.rsplit('/').next().unwrap(), b.id, b.ort, b.dreh, y.join(" "));
        }
    }
}
