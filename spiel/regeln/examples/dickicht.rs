//! What stands within three metres of a spot: dickicht SAVE.json X Z
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.schritt();
    for o in a[1..].chunks(2) {
        let o = [o[0].parse().unwrap(), o[1].parse().unwrap()];
        println!("{o:?} frei {}\n  {}", w.karte_frei(o), w.land.umstand(o).join("\n  "));
    }
}
