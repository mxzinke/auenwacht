//! A feast at any time of the year, for a picture: festbild SAVE.json DAY(1-16) HOUR OUT.json. With SCHLEPPT=1 it stops as soon as the fir is on its way.
use regeln::fest::Anlass;
use regeln::festbau::Festlast;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [von, tag, stunde, nach] = a.as_slice() else { panic!("festbild SAVE.json TAG STUNDE AUS.json") };
    let mut w = Welt::laden(&std::fs::read_to_string(von).unwrap()).unwrap();
    let (tag, stunde): (u32, f32) = (tag.parse().unwrap(), stunde.parse().unwrap());
    // The same hour a few days on, so that nobody is out of his bed or his work.
    let hin = (tag + 15 - w.tag() % 16) % 16;
    w.zeit += (hin as f32 * TAG) as f64;
    w.ohne_vorfaelle = true;
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    if w.feier.is_none() {
        w.feste(Anlass::Wein);
    }
    let schleppt = std::env::var_os("SCHLEPPT").is_some();
    let mut seit = 0;
    while !(stunde..stunde + 0.1).contains(&w.stunde()) {
        w.schritt();
        if let Some(m) = w.leute.iter().find(|m| m.festlast == Some(Festlast::Tanne)).filter(|_| schleppt) {
            seit += 1;
            if seit > 160 {
                println!("{} {:?}", m.name, m.ort);
                break;
            }
        }
    }
    let f = w.feier.as_ref().map(|f| (f.ort, f.zeit, f.dinge.iter().map(|a| (a.was, a.ort, a.stand)).collect::<Vec<_>>()));
    println!("Tag {} {:.1} Uhr {f:?}", w.tag() % 16 + 1, w.stunde());
    std::fs::write(nach, w.speichern()).unwrap();
}
