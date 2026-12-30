//! cargo run --release --example stille -- [seeds] [first seed]
//! Two hours of play on many seeds: where is there nothing to decide for more than three minutes, by day or by night,
//! and how many new kinds of building does the first hour bring? FADEN=n threads (6).
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "../tests/hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
use regeln::{welt::Was, *};

struct Ergebnis {
    saat: u64,
    neu: Vec<(f64, Art)>,
    laengste: wahl::Luecke,
    luecken: Vec<wahl::Luecke>,
}
fn spiele(saat: u64) -> Ergebnis {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let mut wahl = wahl::Wahl::neu(&w);
    let (start, mut gelesen, mut neu) = (w.zeit, 0, vec![]);
    while w.zeit < start + 7205. {
        w.schritt();
        let takt = w.takt;
        if w.stunde() > 19.01 && w.stunde() < 19.013 && std::env::var_os("BITTEN").is_some() && w.tag() < 8 {
            println!(
                "{saat} Tag {} {:?} Laune {:.1?}",
                w.tag() + 1,
                w.bitten.iter().map(|b| (b.was, b.stand)).collect::<Vec<_>>(),
                w.haushalte.iter().map(|h| h.laune()).collect::<Vec<_>>()
            );
        }
        if takt % 50 == 0 {
            wahl.schau(&w);
        }
        if takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let frisch = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
        neu.extend(w.meldungen.iter().rev().take(frisch).filter_map(|m| if let Was::Neu(a) = m.was { Some((m.zeit - start, a)) } else { None }));
        gelesen = w.gemeldet;
    }
    Ergebnis { saat, neu, laengste: wahl.ohne_erkunden, luecken: wahl.luecken }
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, ab) = (zahl(1, 24), zahl(2, 0));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(6);
    let naechste = std::sync::atomic::AtomicU64::new(ab);
    let mut alle: Vec<Ergebnis> = std::thread::scope(|s| {
        let h: Vec<_> = (0..faeden)
            .map(|_| s.spawn(|| std::iter::from_fn(|| Some(naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|k| *k < ab + n)).map(spiele).collect::<Vec<_>>()))
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|e| e.saat);
    let mut stunden = std::collections::BTreeMap::new();
    for e in &alle {
        let erste: Vec<_> = e.neu.iter().filter(|x| x.0 < 3600.).collect();
        let eng = e.neu.windows(2).map(|x| x[1].0 - x[0].0).fold(f64::MAX, f64::min);
        println!(
            "Saat {:>3}: {} neue Bauten in der ersten Stunde, {} in zweien, engster Abstand {eng:.0} s, längste Lücke {:.0} s",
            e.saat,
            erste.len(),
            e.neu.len(),
            e.laengste.dauer
        );
        for l in &e.luecken {
            println!("    {}", l.ort());
            *stunden.entry((l.ab / 3600.) as u32).or_insert(0) += 1;
        }
    }
    let ohne = alle.iter().filter(|e| e.luecken.is_empty()).count();
    let max = alle.iter().map(|e| e.laengste.dauer).fold(0., f64::max);
    let viel = alle.iter().map(|e| e.neu.iter().filter(|x| x.0 < 3600.).count()).max().unwrap_or(0);
    println!(
        "{ohne} von {n} Saaten ohne Lücke über drei Minuten, die längste {max:.0} s, Lücken nach Spielstunde vor dem Bildschirm {stunden:?}, höchstens {viel} neue Bauten in der ersten Stunde"
    );
}
