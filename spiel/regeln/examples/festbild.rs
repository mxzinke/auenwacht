//! A feast at any time of the year, for a picture: festbild SAVE.json DAY(1-16) HOUR OUT.json. With SCHLEPPT=6 it stops when the fir has been on its way for six seconds.
//! A save in which the feast is on already goes on from there, without a leap.
use regeln::fest::Anlass;
use regeln::festbau::Festlast;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [von, tag, stunde, nach] = a.as_slice() else { panic!("festbild SAVE.json TAG STUNDE AUS.json") };
    let mut w = Welt::laden(&std::fs::read_to_string(von).unwrap()).unwrap();
    let (tag, stunde): (u32, f32) = (tag.parse().unwrap(), stunde.parse().unwrap());
    // The same hour a few days on, so that nobody is out of his bed or his work.
    w.ohne_vorfaelle = true;
    if w.feier.is_none() {
        let hin = (tag + kalender::JAHR - 1 - w.im_jahr()) % kalender::JAHR;
        // Nine o'clock has to come first, and that may be tomorrow.
        let hin = if w.stunde() > 9. { (hin + kalender::JAHR - 1) % kalender::JAHR } else { hin };
        w.zeit += (hin as f32 * TAG) as f64;
        while !(9. ..9.1).contains(&w.stunde()) {
            w.schritt();
        }
        w.feste(Anlass::Wein);
    }
    let schleppt: Option<f32> = std::env::var("SCHLEPPT").ok().and_then(|x| x.parse().ok());
    let mut seit = 0.;
    while w.im_jahr() + 1 != tag || !(stunde..stunde + 0.1).contains(&w.stunde()) {
        w.schritt();
        if let Some(m) = w.leute.iter().find(|m| m.festlast() == Some(Festlast::Tanne))
            && let Some(genug) = schleppt
        {
            seit += 0.1;
            if seit > genug {
                println!("{} {:?}", m.name, m.ort);
                break;
            }
        }
    }
    let f = w.feier.as_ref().map(|f| (f.ort, f.zeit, f.dinge.iter().map(|a| (a.was, a.ort, a.stand)).collect::<Vec<_>>()));
    println!("Tag {} {:.1} Uhr {f:?}", w.im_jahr() + 1, w.stunde());
    std::fs::write(nach, w.speichern()).unwrap();
}
