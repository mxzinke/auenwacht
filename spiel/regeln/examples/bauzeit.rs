//! cargo run --release --example bauzeit -- [seeds]
//! When the test player has which building, as the share of villages that are late.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{bauen::Art, welt::Was, wunsch::Rang, *};

fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(40);
    let laeufe: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = (0..6).map(|t| s.spawn(move || (0..n).filter(|x| x % 6 == t).map(lauf).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    for (name, k) in [("Bauernhof", 0), ("Acker", 1), ("Steinbruch", 2), ("Muehle", 3), ("Hofdorf", 4), ("Dorf", 5), ("volles Feld", 6)] {
        let mut v: Vec<f64> = laeufe.iter().map(|l| l[k]).collect();
        v.sort_by(f64::total_cmp);
        println!("{name:10} Mitte {:.0} min, 90 % {:.0}, schlimmste {:?}", v[v.len() / 2], v[v.len() * 9 / 10], &v[v.len() - 4..]);
        if k >= 4 {
            println!("  {:.0?}", v);
        }
    }
}
fn lauf(saat: u64) -> [f64; 7] {
    let mut w = Welt::neu(saat);
    let (mut s, start, mut v) = (spieler::Suche::default(), w.zeit, [999.; 7]);
    while w.zeit - start < 190. * 60. {
        let vorher = w.gemeldet;
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let t = (w.zeit - start) / 60.;
        for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
            let k = match m.was {
                Was::Fertig(Art::Bauernhof) => 0,
                Was::Fertig(Art::Acker) => 1,
                Was::Fertig(Art::Steinbruch) => 2,
                Was::Fertig(Art::Muehle) => 3,
                Was::Rang(Rang::Hofdorf) => 4,
                Was::Rang(Rang::Dorf) => 5,
                Was::Ernte(Ware::Korn, _) if w.tag() == 8 => {
                    v[6] = w.bauten.iter().filter(|b| b.art == Art::Acker && b.wuchs >= 0.25).map(|b| b.reif as f64).fold(0., f64::max);
                    continue;
                }
                _ => continue,
            };
            v[k] = f64::min(v[k], t);
        }
    }
    v
}
