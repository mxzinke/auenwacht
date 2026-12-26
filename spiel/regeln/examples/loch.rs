//! What stands in the way of the ring: loch STAND X Z
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let (x, z): (f32, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    w.wehr_frei = true;
    let p = w.ring_vorschlag().unwrap();
    let wege = w.wege_hinaus();
    let zug = w.zug(&p, true, &wege);
    println!("Vorschlag neu: zu {} nein {:?}", zug.zu, zug.stuecke.iter().filter_map(|s| s.nein.map(|n| (n, s.ort))).collect::<Vec<_>>());
    for j in -28..=28 {
        let s: String = (-40..=40).map(|i| {
            let o = [x + i as f32, z + j as f32];
            if zug.stuecke.iter().any(|s| abstand(s.ort, o) < 0.8) { return '@' }
            if let Some(b) = w.bauten.iter().find(|b| !b.art.wehr() && b.drin(o, 0.)) { return format!("{:?}", b.art).chars().next().unwrap() }
            if w.bauten.iter().any(|b| b.art.wehr() && b.drin(o, 0.)) { return '#' }
            match w.wehrgrund(o) { Some(bauen::Nein::Fremd) => 'x', Some(_) => 'o', None if w.land.nass(o) => '~', None if w.land.ist_fels(o) => '^', _ => '.' }
        }).collect();
        println!("{s}");
    }
}
