//! cargo run --release --example wege -- [seeds] [days]
//! Orders are the proxy for decisions. Include both ends of the run and the nights.
#[path = "../tests/hilfe/wege.rs"]
mod wege;
use regeln::{
    welt::{Tod, Was},
    *,
};
use std::collections::BTreeMap;
use wege::{Rat, Weg};

#[derive(Default)]
struct Ergebnis {
    leute: usize,
    froh: f32,
    taler: i32,
    tote: [u32; 3],
    frei: f32,
    pause: f64,
    rang: usize,
}

fn spiele(saat: u64, weg: Weg, tage: u32) -> Ergebnis {
    let mut rat = Rat::neu(weg);
    let mut w = Welt::neu(saat);
    let mut e = Ergebnis::default();
    let mut zuletzt = w.zeit;
    let (mut frei, mut alle) = (0u64, 0u64);
    let mut wartet = BTreeMap::new();
    let mut gekauft = 0;
    while w.tag() < tage && !w.haushalte.is_empty() {
        let vorher = w.gemeldet;
        w.schritt();
        for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
            if let Was::Tot(_, grund) = m.was {
                e.tote[match grund {
                    Tod::Hunger => 0,
                    Tod::Kaelte => 1,
                    Tod::Kampf => 2,
                }] += 1;
            }
        }
        let takt = (w.zeit * 10.).round() as u64;
        if takt % 50 != 0 {
            continue;
        }
        if w.arbeitszeit() {
            for m in w.dorf().filter(|m| m.tauglich()) {
                alle += 1;
                frei += matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Sitzen) as u64;
            }
        }
        if takt % 200 != 0 {
            continue;
        }
        w.bilanz().unwrap();
        // Track the same load, an unmoving walker, or a site without progress.
        let mut pruefe = |id, wert, grenze, was| {
            let (alt, seit, da) = wartet.entry(id).or_insert((wert, w.zeit, takt));
            if *alt != wert {
                *alt = wert;
                *seit = w.zeit;
            }
            *da = takt;
            if (w.zeit - *seit) >= grenze && (w.zeit - *seit) < grenze + 20. {
                eprintln!("{weg:?} {saat}, Tag {}: {was} {id} seit {:.0}s", w.tag(), w.zeit - *seit);
            }
        };
        for m in w.dorf().filter(|m| m.tot.is_none()) {
            if let Some((x, n)) = m.traegt {
                pruefe(m.id, (x as u32, n as u32), TAG as f64, "Träger");
            } else if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
                pruefe(m.id, (m.ort[0].to_bits(), m.ort[1].to_bits()), 120., "Fußgänger");
            }
        }
        for d in &w.dinge {
            pruefe(d.id, (d.menge as u32, 0), 4. * TAG as f64, d.ware.name());
        }
        for b in w.bauten.iter().filter(|b| !b.fertig()) {
            pruefe(b.id, (b.fortschritt.to_bits(), b.lager.summe() as u32), 4. * TAG as f64, b.art.name());
        }
        wartet.retain(|_, v| v.2 == takt);
        if let Some(b) = rat.entscheide(&w) {
            let kauf = matches!(b, Befehl::Kaufe { .. });
            if w.befehl(b).is_ok() {
                e.pause = e.pause.max(w.zeit - zuletzt);
                zuletzt = w.zeit;
                gekauft += kauf as u32;
            }
        }
    }
    w.bilanz().unwrap();
    assert_eq!(e.tote.iter().sum::<u32>(), w.geschichte.tote);
    e.pause = e.pause.max(w.zeit - zuletzt);
    e.leute = w.dorf().filter(|m| m.tot.is_none()).count();
    e.rang = w.rang as usize;
    e.froh = 100. * w.frohe();
    e.frei = 100. * frei as f32 / alle.max(1) as f32;
    e.taler = w.taler;
    if std::env::var_os("EINZELN").is_some() {
        eprintln!(
            "{weg:?} {saat}: {} {:?} {:.0}% {} Taler {:?} Tote, Burg {}, {} Käufe, erzeugt {:?}, Bauten {:?}",
            e.leute,
            w.rang,
            e.froh,
            e.taler,
            e.tote,
            w.bauten[0].stufe,
            gekauft,
            w.geschichte.gemacht,
            w.bauten.iter().filter(|b| b.art != Art::Wohnhaus).map(|b| b.art).collect::<Vec<_>>()
        );
    }
    e
}
fn main() {
    let mut a = std::env::args().skip(1);
    let n = a.next().map(|x| x.parse::<u64>().unwrap()).unwrap_or(10);
    let tage = a.next().map(|x| x.parse().unwrap()).unwrap_or(96);
    assert!(n > 0);
    println!("Tag {tage}, Saaten 1–{n}. Mittelwerte, Ränge und Tote als Anzahlen, längste Pause.");
    println!("Weg       lebt  Leute   W/H/D/M/S    froh  Taler  Hunger/Kälte/Kampf  müßig  Pause");
    let laeufe = [Weg::Bauern, Weg::Bergbau, Weg::Handel].map(|weg| {
        std::thread::spawn(move || {
            let d: Vec<_> = (1..=n).map(|s| spiele(s, weg, tage)).collect();
            let zahl = |f: fn(&Ergebnis) -> f32| d.iter().map(f).sum::<f32>() / n as f32;
            let lebt = d.iter().filter(|e| e.leute > 0).count();
            let rang = (0..5).map(|i| d.iter().filter(|e| e.rang == i).count().to_string()).collect::<Vec<_>>().join("/");
            let tote = [0, 1, 2].map(|i| d.iter().map(|e| e.tote[i]).sum::<u32>().to_string()).join("/");
            let pause = d.iter().map(|e| e.pause).fold(0., f64::max);
            format!(
                "{:<8} {lebt:2}/{n}  {:5.1}   {rang:11} {:4.0}% {:6.1}  {tote:^18} {:4.1}% {:6.1} min",
                format!("{weg:?}"),
                zahl(|e| e.leute as f32),
                zahl(|e| e.froh),
                zahl(|e| e.taler as f32),
                zahl(|e| e.frei),
                pause / 60.
            )
        })
    });
    for l in laeufe {
        println!("{}", l.join().unwrap());
    }
}
