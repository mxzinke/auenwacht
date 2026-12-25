//! cargo run --release --example ringstand -- IN.json OUT.json [stage] [days] [baut]
//! Puts the suggested ring around the village of a save, finished, and lets it settle.
//! IN may be a number instead: a fresh valley of that seed. What stands over a brook is listed.
//! With `baut` everything lies ready and the village builds this stage itself during those days.
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = a[0].parse().map_or_else(|_| Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(), Welt::neu);
    let stufe = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(1);
    w.wehr_frei = true;
    w.schritt();
    let punkte = w.ring_vorschlag().expect("kein Ring");
    if a.len() > 4 {
        let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap_or(&w.bauten[0]).id;
        for (x, n) in [(Ware::Stamm, 140), (Ware::Bretter, 160), (Ware::Stein, 240)] {
            w.bau_mut(lager).unwrap().lager[x] += n;
            w.buch.rein[x as usize] += n as i64;
        }
        if stufe == 0 {
            w.befehl(Befehl::Zug { punkte, zu: true }).unwrap();
        } else {
            w.zug_hin(&punkte, true, stufe - 1);
            w.schritt();
            w.befehl(Befehl::Ausbau).unwrap();
        }
    } else {
        w.zug_hin(&punkte, true, stufe);
    }
    let ende = w.zeit + a.get(3).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.) as f64 * TAG as f64;
    while w.zeit < ende {
        w.schritt();
    }
    println!("zu {} innen {} Stücke {}", w.ring.zu, w.ring.innen.iter().filter(|x| **x).count(), w.bauten.iter().filter(|b| b.art.wehr()).count());
    for b in w.bauten.iter().filter(|b| b.art.wehr()) {
        if (-5..6).any(|k| w.land.bachspiegel(b.welt([k as f32 * b.mass()[0] / 10., 0.])).is_some()) {
            println!("{:?} über dem Bach: {:.1} {:.1}, Blick {:.0}", b.art, b.ort[0], b.ort[1], b.dreh.to_degrees());
        }
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
