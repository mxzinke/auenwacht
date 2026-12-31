//! cargo run --profile schnell -p regeln --example wegbau -- IN.json OUT.json X Z X Z [kies|pflaster] [ANTEIL]
//! Orders a road between two spots, gives what it takes and stops when so much of it is laid.
use regeln::{strasse::Decke, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let z: Vec<f32> = a[2..6].iter().map(|v| v.parse().unwrap()).collect();
    let decke = if a.get(6).is_some_and(|d| d == "kies") { Decke::Kies } else { Decke::Pflaster };
    let anteil: f32 = a.get(7).and_then(|v| v.parse().ok()).unwrap_or(0.5);
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap_or(&w.bauten[0]).id;
    w.bau_mut(lager).unwrap().einlagern(Ware::Stein, 80);
    w.buch.rein[Ware::Stein as usize] += 80;
    println!("{:?}", w.befehl(Befehl::Strasse { zuege: vec![vec![[z[0], z[1]], [z[2], z[3]]]], decke }));
    let bis = w.zeit + 6. * f64::from(TAG);
    let weit = |w: &Welt| w.bauten.iter().filter(|b| b.art == Art::Weg).map(|b| b.fortschritt()).fold(0., f32::max);
    while w.zeit < bis && weit(&w) < anteil {
        w.schritt();
    }
    println!("gelegt {:.2}, Uhr {:.1}", weit(&w), w.stunde());
    std::fs::write(&a[1], w.speichern()).unwrap();
}
