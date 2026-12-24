//! DREHT=1 prints the last steps of whoever turned on the spot.
//! What an eye close by would stumble over in one day, counted: beobachte SAVE.json ...
#[path = "../pruefer.rs"]
mod pruefer;
use regeln::*;

fn main() {
    for datei in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&datei).unwrap()) else { continue };
        while !(6. ..6.1).contains(&w.stunde()) {
            w.schritt();
        }
        let mut p = pruefer::Pruefer { dreht: std::env::var("DREHT").is_ok(), ..Default::default() };
        while w.stunde() < 23. && w.stunde() >= 5.9 {
            w.schritt();
            p.schritt(&w);
        }
        println!("## {} – {} Leute, {} Personensekunden draußen\n{}", datei.rsplit('/').next().unwrap(), w.dorf().count(), p.sekunden, p.bericht());
    }
}
