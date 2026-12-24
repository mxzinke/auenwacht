//! Plays years without a picture: cargo run --release --example lauf -- [days] [seed] [quiet]
//! TAKT=1 measures individual simulation steps, excluding orders and accounting.
use regeln::*;
use std::time::Instant;

#[path = "../tests/hilfe/spieler.rs"]
mod spieler;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (tage, saat, leise) = (a.first().and_then(|x| x.parse().ok()).unwrap_or(16), a.get(1).and_then(|x| x.parse().ok()).unwrap_or(1), a.len() >= 3);
    let mut w = Welt::neu(saat);
    let uhr = Instant::now();
    let messen = std::env::var_os("TAKT").is_some();
    let mut zeiten = Vec::new();
    let mut suche = spieler::Suche::default();
    let mut gesehen = 0;
    let mut tag = u32::MAX;
    let (mut mus, mut alle) = (0f32, 0f32);
    while w.tag() < tage {
        let start = messen.then(Instant::now);
        w.schritt();
        if let Some(start) = start {
            zeiten.push(start.elapsed().as_secs_f32() * 1000.);
        }
        if (w.zeit * 10.).round() as u64 % 200 == 0 {
            spieler::regiere(&mut w, &mut suche);
        }
        if (w.zeit * 10.).round() as u64 % 50 == 0 && w.arbeitszeit() {
            for m in w.dorf().filter(|m| m.tauglich()) {
                alle += 1.;
                mus += matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Sitzen) as u8 as f32;
            }
        }
        if !leise {
            let neu = (w.gemeldet - gesehen) as usize;
            for m in w.meldungen.iter().skip(w.meldungen.len().saturating_sub(neu)) {
                if !matches!(m.was, welt::Was::Verkauf(..) | welt::Was::Bitte(..)) {
                    println!("  {:>3} {:05.2} {:?}", w.tag(), w.stunde(), m.was);
                }
            }
        }
        gesehen = w.gemeldet;
        w.bilanz().unwrap_or_else(|e| panic!("BILANZ Tag {} {:.2}: {e}", w.tag(), w.stunde()));
        if w.tag() != tag && w.stunde() > 21. {
            tag = w.tag();
            let v: Vec<String> = Ware::ALLE.iter().filter(|&&x| w.bestand(x) > 0).map(|&x| format!("{} {}", x.name(), w.bestand(x))).collect();
            println!(
                "Tag {:>3} J{} {:?} Leute {} Haush. {} froh {:.0}% Hunger {:.1} Kalt {:.1} Taler {} Bauten {} | {}",
                tag,
                w.jahreszeit(),
                w.rang,
                w.dorf().count(),
                w.haushalte.len(),
                w.frohe() * 100.,
                w.haushalte.iter().map(|h| h.hunger).fold(0., f32::max),
                w.haushalte.iter().map(|h| h.kalt).fold(0., f32::max),
                w.taler,
                w.bauten.len(),
                v.join(", ")
            );
            let g: Vec<String> =
                Ware::ALLE.iter().filter(|&&x| w.geschichte.gemacht[x as usize] > 0).map(|&x| format!("{} {}", x.name(), w.geschichte.gemacht[x as usize])).collect();
            let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
            println!("        gemacht {} | frei {frei}, Krank {}, müßig {:.0}%", g.join(", "), w.dorf().filter(|m| m.krank).count(), mus * 100. / alle.max(1.));
            (mus, alle) = (0., 0.);
            let mut warum: std::collections::BTreeMap<String, f32> = Default::default();
            for (g, x) in w.haushalte.iter().flat_map(|h| h.gruende.iter()) {
                *warum.entry(format!("{g:?}")).or_default() += x / w.haushalte.len() as f32;
            }
            println!("        Laune {}", warum.iter().map(|(g, x)| format!("{g} {x:+.2}")).collect::<Vec<_>>().join(", "));
            if a.get(2).is_some_and(|x| x == "9") {
                for b in w.bauten.iter().filter(|b| b.art.plan().haende > 0 || !b.fertig()) {
                    println!("        {} bei {:.0?} {:?} {:?} drin {:?}", b.art.name(), b.ort, w.lage(b.id), b.betrieb, b.lager.paare().collect::<Vec<_>>());
                }
                println!("        zuerst Dinge {:?}", w.dinge.iter().map(|d| (d.ware, d.menge, d.ort)).collect::<Vec<_>>());
                for m in w.dorf().filter(|m| m.arbeit.is_some()) {
                    println!("        {} {:?} {:?}", m.name, m.haltung, m.ort);
                }
            }
            if w.dorf().count() == 0 {
                println!("ausgestorben");
                break;
            }
        }
    }
    if !zeiten.is_empty() {
        let n = zeiten.len();
        let p99 = *zeiten.select_nth_unstable_by(n * 99 / 100, f32::total_cmp).1;
        let spitze = zeiten.iter().copied().fold(0., f32::max);
        println!("{n} Schritte, 99 % bis {p99:.3} ms, Spitze {spitze:.3} ms, {} über 2 ms", zeiten.iter().filter(|&&t| t > 2.).count());
    }
    // STAND=file keeps the village for a look in the picture.
    if let Ok(p) = std::env::var("STAND") {
        let bis = std::env::var("STUNDE").ok().and_then(|s| s.parse().ok()).unwrap_or(10.);
        while w.stunde() < bis {
            w.schritt();
        }
        std::fs::write(p, w.speichern()).unwrap();
    }
    println!("{:.1} s, Spielstand {} kB", uhr.elapsed().as_secs_f32(), w.speichern().len() / 1000);
}
