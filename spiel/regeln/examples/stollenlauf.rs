//! stollenlauf STAND.json HAUS SEKUNDEN [NEU.json]: what the miners of a gallery do, grip by grip, how much comes of it, and the village after it.
use regeln::Welt;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let (id, ab) = (a[1].parse().unwrap(), w.zeit);
    let bis = ab + a[2].parse::<f64>().unwrap();
    let liegt = |w: &Welt| w.adern.iter().map(|x| x.menge as u32).sum::<u32>();
    let mut alt = std::collections::HashMap::new();
    let vorher = liegt(&w);
    while w.zeit < bis {
        w.schritt();
        let b = w.bau(id).unwrap();
        for m in w.leute.iter().filter(|m| m.arbeit == Some(id)) {
            let t = format!("{:?}{} {:?}", m.haltung, if m.drin == Some(id) { " drin" } else { "" }, m.plan().front());
            if alt.insert(m.id, t.clone()).as_ref() != Some(&t) {
                let [x, z] = b.lokal(m.ort);
                println!("{:7.1} s  {:4} ({x:5.1} {z:5.1})  {t}", w.zeit - ab, m.id);
            }
        }
    }
    println!("{:?}: {} abgebaut", w.bau(id).unwrap().schatz, vorher - liegt(&w));
    if let Some(p) = a.get(3) {
        std::fs::write(p, w.speichern()).unwrap();
    }
}
