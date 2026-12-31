//! Battles on trial land against what `aussicht` promises: cargo run --profile proben -p regeln --example schlachten [battles each]
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::rotte::{Klick, Rottenbefehl, Stand, Truppenart};
use regeln::*;

struct Fall {
    was: &'static str,
    spiess: u8,
    bogen: u8,
    sie: u16,
    huegel: bool,
}
#[derive(Default)]
struct Ergebnis {
    siege: u32,
    offen: u32,
    unsere: f32,
    ihre: f32,
    dauer: f32,
    stellung: u32,
    gerechnet: f32,
    n: u32,
}
fn schlacht(f: &Fall, saat: u64, e: &mut Ergebnis) {
    let ort = [66., -52.];
    let mut w = Welt::probeland(saat, f.huegel.then_some([48., -30.]));
    let burg = w.bauten[0].id;
    (0..8).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, 20);
    w.buch.rein[Ware::Waffen as usize] += 20;
    w.herrschaften_gruenden(&[Platz { ort, dreh: -0.8, ..Default::default() }], false);
    // As many soldiers as wanted, whatever the book says.
    let b = &mut w.herrschaften.liste[0].buch;
    (b.waffen, b.einwohner) = (f.sie, f.sie as f32 / 0.0975 + 1.);
    while w.stunde() < 7. {
        w.schritt();
    }
    let mut ids = vec![];
    for (art, zahl) in [(Truppenart::Spiess, f.spiess), (Truppenart::Bogen, f.bogen)] {
        if zahl > 0 {
            w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl, zwang: u8::MAX })).unwrap();
            ids.push(w.unsere_rotten().last().unwrap().id);
        }
    }
    (0..1500).for_each(|_| w.schritt());
    e.gerechnet += w.aussicht_gegen(&ids, 0);
    let ziel = w.herrschaften.liste[0].dorf.bauten.iter().find(|b| b.art == Art::Lager).unwrap().id;
    ids.iter().for_each(|&r| w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(ziel)))).unwrap());
    let (wir, sie) = (w.dorf().filter(|m| m.tot().is_none()).count(), w.herrschaften.liste[0].buch.einwohner);
    let (mut erster, mut stellung) = (None, false);
    let mut ende = 9000;
    for t in 0..9000 {
        w.schritt();
        if erster.is_none() && w.leute.iter().any(|m| m.gegner.is_some()) {
            erster = Some(t);
        }
        stellung |= ids.iter().filter_map(|&r| w.rotte(r)).any(|r| r.stand == Stand::Stellung);
        if ids.iter().filter_map(|&r| w.rotte(r)).all(|r| r.stand == Stand::Fertig || !r.im_dienst()) {
            ende = t;
            break;
        }
    }
    e.n += 1;
    e.stellung += stellung as u32;
    e.offen += (ende == 9000) as u32;
    e.siege += ids.iter().filter_map(|&r| w.rotte(r)).any(|r| r.stand == Stand::Fertig) as u32;
    e.unsere += (wir - w.dorf().filter(|m| m.tot().is_none()).count()) as f32;
    e.ihre += sie - w.herrschaften.liste[0].buch.einwohner;
    e.dauer += (ende - erster.unwrap_or(ende)) as f32 * SCHRITT;
    w.bilanz().unwrap();
}
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(24);
    let f = |was, spiess, bogen, sie, huegel| Fall { was, spiess, bogen, sie, huegel };
    let faelle = [
        f("4 Spieße gegen 4", 4, 0, 4, false),
        f("6 Spieße gegen 4", 6, 0, 4, false),
        f("8 Spieße gegen 4", 8, 0, 4, false),
        f("6 Spieße gegen 8", 6, 0, 8, false),
        f("8 Spieße gegen 8", 8, 0, 8, false),
        f("8 Spieße, 4 Bogen gegen 8", 8, 4, 8, false),
        f("10 Spieße, 6 Bogen gegen 8", 10, 6, 8, false),
        f("8 Spieße, 4 Bogen gegen 8, Hügel davor", 8, 4, 8, true),
    ];
    println!("{:<42}{:>7}{:>11}{:>8}{:>8}{:>8}{:>7}{:>10}", "", "Siege", "gerechnet", "unsere", "ihre", "Dauer", "offen", "Stellung");
    let kerne = std::thread::available_parallelism().map_or(4, |k| k.get().min(12)) as u64;
    for f in &faelle {
        let teile: Vec<Ergebnis> = std::thread::scope(|s| {
            let faeden: Vec<_> = (0..kerne)
                .map(|k| {
                    s.spawn(move || {
                        let mut e = Ergebnis::default();
                        (0..n).filter(|i| i % kerne == k).for_each(|i| schlacht(f, i, &mut e));
                        e
                    })
                })
                .collect();
            faeden.into_iter().map(|f| f.join().unwrap()).collect()
        });
        let e = teile.into_iter().fold(Ergebnis::default(), |a, b| Ergebnis {
            siege: a.siege + b.siege,
            offen: a.offen + b.offen,
            unsere: a.unsere + b.unsere,
            ihre: a.ihre + b.ihre,
            dauer: a.dauer + b.dauer,
            stellung: a.stellung + b.stellung,
            gerechnet: a.gerechnet + b.gerechnet,
            n: a.n + b.n,
        });
        let k = e.n as f32;
        println!(
            "{:<42}{:>6.0}%{:>10.0}%{:>8.1}{:>8.1}{:>7.0}s{:>7}{:>9.0}%",
            f.was,
            e.siege as f32 / k * 100.,
            e.gerechnet / k * 100.,
            e.unsere / k,
            e.ihre / k,
            e.dauer / k,
            e.offen,
            e.stellung as f32 / k * 100.
        );
    }
}
