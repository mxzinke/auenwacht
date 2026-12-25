//! cargo run --release --example handel -- [days] [seeds]
//! The same valleys twice: a village that makes everything itself, and one that lives by trade.
//! Also how much is bought at the own stalls on a market day. FADEN=n threads (4).
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::Marktplatz, welt::Was, wunsch::Rang, *};
#[derive(Clone)]
struct Dorf { handel: bool, saat: u64, leute: usize, rang: Rang, froh: f32, tot: u32, hunger: usize, kalt: usize, erloest: i32, gekauft: f32, taler: i32, kaeufe: Vec<u32>, staende: Vec<usize>, leer: bool }
fn lauf(saat: u64, tage: u32, handel: bool) -> Dorf {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    (s.tuechtig, s.handel) = (true, handel);
    let mut d = Dorf { handel, saat, leute: 0, rang: w.rang, froh: 0., tot: 0, hunger: 0, kalt: 0, erloest: 0, gekauft: 0., taler: 0, kaeufe: vec![], staende: vec![], leer: true };
    let (mut kauf, mut stunde, mut ein) = (0, 99, [0u32; WAREN]);
    let mut gelesen = w.gemeldet;
    let mut wagen: std::collections::HashMap<u32, Vorrat> = Default::default();
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        // What leaves the wagons came into the village.
        for h in &w.haendler {
            if let Some(alt) = wagen.insert(h.id, h.wagen) {
                for x in Ware::ALLE { ein[x as usize] += alt[x].saturating_sub(h.wagen[x]) as u32; }
            }
        }
        let frisch = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
        d.erloest += w.meldungen.iter().rev().take(frisch).map(|m| if let Was::Verkauf(_, _, t) = m.was { t } else { 0 }).sum::<i32>();
        gelesen = w.gemeldet;
        let h = w.stunde() as u32;
        if h == stunde { continue }
        stunde = h;
        d.hunger += w.haushalte.iter().filter(|h| h.hunger >= 1.).count();
        d.kalt += w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
        if w.markttag() && w.bauten.iter().any(|b| b.art == Marktplatz && b.fertig()) {
            if h == 7 { kauf = w.geschichte.marktkauf }
            if h == 12 { d.staende.push(w.staende.iter().filter(|s| s.da).count()) }
            if h == 21 { d.kaeufe.push(w.geschichte.marktkauf - kauf); d.leer &= w.staende.is_empty(); }
        }
    }
    let mahl = |x: Ware| ein[x as usize] as f32;
    let selbst: f32 = [Ware::Korn, Ware::Kohl, Ware::Fisch].iter().map(|&x| w.geschichte.gemacht[x as usize] as f32).sum();
    let fremd = mahl(Ware::Korn) + mahl(Ware::Mehl) + mahl(Ware::Kohl);
    (d.leute, d.rang, d.froh, d.tot, d.gekauft, d.taler) = (w.einwohner(), w.rang, w.frohe(), w.geschichte.tote, fremd / (fremd + selbst).max(1.), w.taler);
    d
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n) = (zahl(1, 48) as u32, zahl(2, 8));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let k = std::sync::atomic::AtomicU64::new(0);
    let alle = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..faeden { s.spawn(|| loop {
        let i = k.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if i >= 2 * n { break }
        let d = lauf(i / 2, tage, i % 2 == 1);
        alle.lock().unwrap().push(d);
    }); });
    let mut alle = alle.into_inner().unwrap();
    alle.sort_by_key(|d| (d.handel, d.saat));
    for d in &alle {
        println!("{} Saat {:>2}: {:?}, Leute {}, froh {:.2}, tot {}, Hungerstunden {}, kalte {}, verkauft für {} Taler, vom Händler {:.0} % des Essens, Taler {}, Käufe je Markttag {:?}, eigene Stände {:?}{}", if d.handel { "Handel" } else { "Selbst" }, d.saat, d.rang, d.leute, d.froh, d.tot, d.hunger, d.kalt, d.erloest, d.gekauft * 100., d.taler, d.kaeufe, d.staende, if d.leer { "" } else { ", abends nicht leer" });
    }
    for handel in [false, true] {
        let v: Vec<_> = alle.iter().filter(|d| d.handel == handel).collect();
        let m = |f: &dyn Fn(&Dorf) -> f32| v.iter().map(|d| f(d)).sum::<f32>() / v.len() as f32;
        let mut kaeufe: Vec<u32> = v.iter().flat_map(|d| d.kaeufe.clone()).collect();
        kaeufe.sort();
        println!("{}: im Mittel {:.0} Leute, froh {:.2}, {:.1} Tote, {:.0} Hungerstunden, für {:.0} Taler verkauft, {:.0} % des Essens gekauft; Käufe je Markttag Mitte {:?}, von {:?} bis {:?}, ohne Kauf {} von {}", if handel { "Handel" } else { "Selbst" }, m(&|d| d.leute as f32), m(&|d| d.froh), m(&|d| d.tot as f32), m(&|d| d.hunger as f32), m(&|d| d.erloest as f32), m(&|d| d.gekauft * 100.), kaeufe.get(kaeufe.len() / 2), kaeufe.first(), kaeufe.last(), kaeufe.iter().filter(|x| **x == 0).count(), kaeufe.len());
    }
}
