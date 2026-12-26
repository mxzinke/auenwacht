//! cargo run --release --example spielfluss -- [days] [seeds] [first seed]
//! How the first year feels: in the first summer, whether there is always something to save for; when the first bread comes;
//! whether the same wish is heard twice in a row; how often the winter asks about the ice.
//! EINFACH=1 the plain stand-in, FADEN=n threads (4), STUNDEN=1 one line for every hour of the summer.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    klein::{Frage, KLEIN},
    welt::Was,
    wunsch::{Anliegen, Rang},
    *,
};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering::Relaxed},
};

/// One hour of a summer day: thalers, thalers earned since the start, the cheapest thing on offer in the castle, the cheapest land.
type Stunde = (f64, i32, i32, Option<i32>, Option<i32>);
#[derive(Default)]
struct Lauf {
    saat: u64,
    sommer: Vec<Stunde>,
    verdient: Vec<(f64, i32)>,
    rang: Vec<(Rang, f64)>,
    brot: Option<f64>,
    bitten: Vec<(f64, u32, Anliegen)>,
    fragen: Vec<(u32, Frage)>,
    gekauft: Vec<(f64, String)>,
}
fn lauf(saat: u64, tage: u32) -> Lauf {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.tuechtig = std::env::var_os("EINFACH").is_none();
    s.hoert = true;
    let mut l = Lauf { saat, ..Default::default() };
    let (mut gelesen, mut stunde, mut verdient, mut letzte) = (0, 99, 0, 0);
    let mut gesehen: Vec<String> = vec![];
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let jetzt = w.zeit / TAG as f64;
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match &m.was {
                Was::Rang(r) => l.rang.push((*r, jetzt)),
                Was::Verkauf(_, _, t) => verdient += t,
                _ => {}
            }
        }
        l.brot = l.brot.or((w.geschichte.gemacht[Ware::Brot as usize] > 0).then_some(jetzt));
        for b in w.bitten.iter().filter(|b| b.id > letzte) {
            l.bitten.push((jetzt, b.haushalt, b.was));
        }
        letzte = w.bitten.iter().map(|b| b.id).max().unwrap_or(0).max(letzte);
        let h = w.stunde() as u32;
        if h == stunde {
            continue;
        }
        stunde = h;
        for x in w
            .bauten
            .iter()
            .filter(|b| b.art.vorhaben())
            .map(|b| b.art.name().to_string())
            .chain(w.land.gebiete.iter().filter(|g| g.eigen || g.kauf.is_some()).map(|g| g.name.clone()))
        {
            if !gesehen.contains(&x) {
                gesehen.push(x.clone());
                l.gekauft.push((jetzt, x));
            }
        }
        l.verdient.push((jetzt, verdient));
        if w.jahreszeit() == 1 && w.jahr() == 0 && (7..21).contains(&h) {
            let ziel = w.vorhaben().iter().map(|&v| w.vorhaben_preis(v)).min();
            let land = w.land.gebiete.iter().filter(|g| !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0).map(|g| g.preis).min();
            l.sommer.push((jetzt, w.taler, verdient, ziel, land));
            if std::env::var_os("STUNDEN").is_some() {
                println!(
                    "{saat} Tag {} {h:>2} Uhr: {} Taler, {verdient} verdient, Burg {ziel:?}, Land {land:?}, {:?} {} Leute, {} Gewerke",
                    w.tag(),
                    w.taler,
                    w.rang,
                    w.einwohner(),
                    w.gewerke()
                );
            }
        }
    }
    for a in w.chronik() {
        if let Some(f) = KLEIN.get(a.nr.wrapping_sub(klein::AB) as usize).and_then(|k| k.frage) {
            l.fragen.push((a.tag, f));
        }
    }
    l
}
/// Can be paid with what is in the purse and what the next four days bring in.
fn erreichbar(l: &Lauf, s: &Stunde, preis: Option<i32>) -> bool {
    let dann = l.verdient.iter().take_while(|v| v.0 <= s.0 + 4.).last().map_or(s.2, |v| v.1);
    preis.is_some_and(|p| p <= s.1 + dann - s.2)
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 16) as u32, zahl(2, 12), zahl(3, 0));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let (k, alle) = (AtomicU64::new(ab), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..faeden {
            s.spawn(|| {
                loop {
                    let i = k.fetch_add(1, Relaxed);
                    if i >= ab + n {
                        break;
                    }
                    let l = lauf(i, tage);
                    alle.lock().unwrap().push(l);
                }
            });
        }
    });
    let mut alle = alle.into_inner().unwrap();
    alle.sort_by_key(|l| l.saat);
    let mut summe = [0usize; 6];
    for l in &alle {
        let (mut burg, mut land, mut beides) = (0, 0, 0);
        for s in &l.sommer {
            let (b, g) = (erreichbar(l, s, s.3), erreichbar(l, s, s.4));
            (burg, land, beides) = (burg + b as usize, land + g as usize, beides + (b || g) as usize);
        }
        let doppelt = l.bitten.windows(2).filter(|p| p[0].2 == p[1].2 && p[1].0 - p[0].0 < 2.).count();
        let eis: Vec<u32> = l.fragen.iter().filter(|f| f.1 == Frage::Eis).map(|f| f.0).collect();
        println!(
            "Saat {:>4} Sommerstunden {}: Ziel in der Burg {burg}, Land {land}, eins von beiden {beides} | Brot {:.1?} | Bitten {}, zweimal gleich {doppelt} | Eisfrage {eis:?} von {} | Rang {} | gekauft {} | Kasse {:?}",
            l.saat,
            l.sommer.len(),
            l.brot,
            l.bitten.len(),
            l.fragen.len(),
            l.rang.iter().map(|r| format!("{} {:.1}", r.0.name(), r.1)).collect::<Vec<_>>().join(", "),
            l.gekauft.iter().skip(1).map(|g| format!("{} {:.1}", g.1, g.0)).collect::<Vec<_>>().join(", "),
            l.sommer.iter().step_by(7).map(|s| s.1).collect::<Vec<_>>()
        );
        for (a, b) in summe.iter_mut().zip([l.sommer.len(), burg, beides, l.bitten.len(), doppelt, eis.len()]) {
            *a += b;
        }
    }
    println!(
        "\n{} Täler: Sommerstunden mit erreichbarem Ziel in der Burg {:.0} %, mit Land {:.0} % | Bitten {}, zweimal gleich {} | Eisfragen {}",
        alle.len(),
        100. * summe[1] as f32 / summe[0].max(1) as f32,
        100. * summe[2] as f32 / summe[0].max(1) as f32,
        summe[3],
        summe[4],
        summe[5]
    );
}
