//! Which farms of these villages have room for a threshing floor and a dung heap: cargo run --example hoefe -- STAND.json …
use regeln::{Art, Welt, hof::Zeug};
fn main() {
    for a in std::env::args().skip(1) {
        let w = Welt::laden(&std::fs::read_to_string(&a).unwrap()).unwrap();
        for b in w.bauten.iter().filter(|b| b.art == Art::Bauernhof && b.fertig()) {
            let v = w.hof(b);
            let da = |z: Zeug| v.iter().find(|s| s.was == z).map(|s| s.ort.map(|x| x.round()));
            println!("{} Hof {} Tenne {:?} Mist {:?} Garben {}", a.rsplit('/').next().unwrap(), b.id, da(Zeug::Tenne), da(Zeug::Misthaufen), b.tenne.as_ref().unwrap().garben);
        }
    }
}
