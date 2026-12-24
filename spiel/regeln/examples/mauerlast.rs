//! cargo run --release --example mauerlast -- [seeds] [days]
//! What a ring costs a village: the same seed without a wall, with a palisade, with stone.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;

fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let faeden: Vec<_> = (0..zahl(1, 2))
        .flat_map(|saat| (0..3u8).map(move |art| (saat, art)))
        .map(|(saat, art)| {
            std::thread::spawn(move || {
                let mut w = Welt::neu(saat);
                let mut s = spieler::Suche::default();
                s.mauern = art;
                let mut aus = format!("Saat {saat} {}\n", ["ohne", "Palisade", "Stein"][art as usize]);
                let mut tag = 0;
                while w.tag() < zahl(2, 60) as u32 {
                    w.schritt();
                    if (w.zeit * 10.) as u64 % 100 == 0 {
                        spieler::regiere(&mut w, &mut s);
                    }
                    if w.tag() != tag {
                        tag = w.tag();
                        if tag % 6 == 0 {
                            let n = |a: Art| w.bauten.iter().filter(|b| b.art == a).count();
                            let b = |x: Ware| w.bestand(x);
                            let offen: Vec<_> = w.bauten.iter().filter(|b| !b.fertig() && !b.art.wehr()).map(|b| b.art).collect();
                            aus += &format!(
                                "  Tag {tag:2} {:?} Leute {:3} Familien {:2} Häuser {:2} | Essen {:3} Wärme {:3} Stamm {:3} Bretter {:3} Stein {:3} | offen {:?}, Mauer {}/{} Stufe {}\n",
                                w.rang,
                                w.dorf().count(),
                                w.haushalte.len(),
                                n(Art::Wohnhaus),
                                w.bauten.iter().map(|b| b.lager.essen() as usize).sum::<usize>(),
                                w.bauten.iter().map(|b| b.lager.waerme() as usize).sum::<usize>(),
                                b(Ware::Stamm),
                                b(Ware::Bretter),
                                b(Ware::Stein),
                                offen,
                                w.bauten.iter().filter(|b| b.art.wehr() && !b.fertig()).count(),
                                w.bauten.iter().filter(|b| b.art.wehr()).count(),
                                w.wehrstufe()
                            );
                        }
                    }
                }
                aus
            })
        })
        .collect();
    for f in faeden {
        print!("{}", f.join().unwrap());
    }
}
