//! cargo run --release --example anfang -- [seeds] [hours]
//! What a careful beginner sees in the first four hours, minute by minute.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "../tests/hilfe/wahl.rs"]
mod wahl;
use regeln::{welt::Was, *};

fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(3);
    let stunden = std::env::args().nth(2).and_then(|x| x.parse::<f64>().ok()).unwrap_or(4.);
    for saat in 0..n {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let messen = std::env::var_os("MESSEN").is_some();
        let start = w.zeit;
        let mut wahl = wahl::Wahl::neu(&w);
        if messen {
            eprintln!("Baustellen in Minuten, Sekunden außerhalb der Arbeitszeit / Material fehlt / Lieferung / 0, 1, 2+ Bauleute");
        }
        let mut bau = std::collections::BTreeMap::new();
        let mut brot = false;
        let mut gelesen = 0;
        println!("— Saat {saat}, {}", land::TAELER[w.land.tal as usize].name);
        while w.zeit < stunden * 3600. + start {
            w.schritt();
            if (w.zeit * 10.).round() as u64 % 50 == 0 {
                wahl.schau(&w);
            }
            if (w.zeit * 10.) as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if messen && (w.zeit * 10.).round() as u64 % 10 == 0 {
                for b in &w.bauten {
                    if b.fertig() {
                        if let Some((ab, grund)) = bau.remove(&b.id) {
                            eprintln!("{saat} {:?} {:.1}–{:.1} {:?}", b.art, ab, (w.zeit - start) / 60., grund);
                        }
                        continue;
                    }
                    let (_, sek) = bau.entry(b.id).or_insert(((w.zeit - start) / 60., [0u32; 6]));
                    let i = if !w.arbeitszeit() {
                        0
                    } else if w.baustoff_fehlt(b) {
                        1
                    } else if matches!(w.lage(b.id), Lage::WartetBau(_)) {
                        2
                    } else {
                        let n = w.dorf().filter(|m| matches!(m.plan.front(), Some(leute::Tun::Tu(_, _, leute::Wirkung::Bauen(id))) if *id == b.id)).count();
                        3 + n.min(2)
                    };
                    sek[i] += 1;
                }
            }
            if !brot && w.geschichte.gemacht[Ware::Brot as usize] > 0 {
                brot = true;
                println!("Brot nach {:.1} min", (w.zeit - start) / 60.);
            }
            for m in w.meldungen.iter().skip(w.meldungen.len() - (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize) {
                if matches!(m.was, Was::Neu(_) | Was::Fertig(_) | Was::Rang(_) | Was::Ernte(..) | Was::Tot(..) | Was::Wegzug(_)) {
                    let t = m.zeit - start;
                    println!("{}:{:02} Tag {} {:?}", t as u32 / 3600, t as u32 / 60 % 60, w.tag() + 1, m.was);
                }
            }
            gelesen = w.gemeldet;
            if (w.zeit * 10.).round() as u64 % 200 == 0 {
                w.bilanz().unwrap();
            }
        }
        w.bilanz().unwrap();
        for l in &wahl.luecken {
            eprintln!("Lücke {saat} {}", l.ort());
        }
        println!("Erste 2 h: {}, ohne Schürfen: {}", wahl.anfang.ort(), wahl.ohne_erkunden.ort());
        println!("Leute {}, Korn {}, Brot {}", w.dorf().count(), w.geschichte.gemacht[Ware::Korn as usize], w.geschichte.gemacht[Ware::Brot as usize]);
    }
}
