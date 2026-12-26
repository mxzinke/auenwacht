//! Follows one person second by second: kreist SAVE.json ID HOUR SECONDS
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let z = |i: usize| a[i].parse::<f32>().unwrap();
    while !(z(3)..z(3) + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    for t in 0..(z(4) * 10.) as u32 {
        w.schritt();
        if t % 5 == 0 {
            let m = w.wer(z(2) as u32).unwrap();
            println!(
                "{:.2}h [{:.2}, {:.2}] {:?} blick {:.0} stau {} {:?} pfad {:?}",
                w.stunde(),
                m.ort[0],
                m.ort[1],
                m.haltung,
                m.blick.to_degrees(),
                m.stau,
                m.plan.front(),
                &m.pfad[m.pfad.len().saturating_sub(3)..]
            );
        }
        if t == 0 {
            let m = w.wer(z(2) as u32).unwrap();
            for b in w.bauten.iter().filter(|b| abstand(b.ort, m.ort) < 14.) {
                println!("{:?} {} ort {:?} dreh {:.0} tuer {:?}", b.art, b.id, b.ort, b.dreh.to_degrees(), b.tuer());
            }
        }
    }
}
