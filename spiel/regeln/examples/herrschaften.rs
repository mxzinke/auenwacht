//! The books of many lordships over the years, and what a far village costs: cargo run --profile proben -p regeln --example herrschaften [years]
use regeln::herrschaft::buch::{Kontobuch, Tag};
use regeln::herrschaft::platz::{Landstrich, Platz};
use regeln::*;

fn main() {
    let jahre: u32 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(4);
    let platz = |strich| Platz { ort: [66., -52.], dreh: -0.8, strich, gebiete: vec![2], dorf: None };
    println!("{:<12}{:>6}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>8}{:>8}", "", "Jahr", "Köpfe", "Häuser", "Essen", "Holz", "Taler", "Heer", "Mauer", "Hunger");
    for strich in Landstrich::ALLE {
        let mut buecher: Vec<_> = (0..12)
            .map(|saat| {
                let mut w = Welt::probeland(saat % 3, None);
                w.saat = saat * 7919 + 13;
                w.herrschaften_gruenden(&[platz(strich)], false);
                let h = &w.herrschaften.liste[0];
                (h.wesen, h.buch.clone(), 0u32)
            })
            .collect();
        for jahr in 0..=jahre {
            let n = buecher.len() as f32;
            let m = |f: fn(&Kontobuch) -> f32| buecher.iter().map(|b| f(&b.1)).sum::<f32>() / n;
            println!(
                "{:<12}{:>6}{:>7.0}{:>7.1}{:>7.0}{:>7.0}{:>7.0}{:>7.1}{:>8.1}{:>8.1}",
                format!("{strich:?}"),
                jahr,
                m(|b| b.einwohner),
                m(|b| b.haeuser as f32),
                m(|b| b.vorrat_tage()),
                m(|b| b.holz),
                m(|b| b.taler),
                m(|b| b.heer() as f32),
                m(|b| b.mauer as f32),
                buecher.iter().map(|b| b.2 as f32).sum::<f32>() / n
            );
            for tag in 0..4 * JAHRESZEIT {
                for (w, b, hunger) in &mut buecher {
                    b.ein_tag(w, Tag { jahreszeit: (tag / JAHRESZEIT) as usize, strich, sorge: 0. });
                    *hunger += (b.hunger > 0) as u32;
                }
            }
        }
    }
    let plaetze: Vec<Platz> = [[66., -52.], [-66., -62.], [-64., 66.], [70., 60.]].into_iter().map(|ort| Platz { ort, ..platz(Landstrich::Auwald) }).collect();
    let zeit = |n: usize, schaut: Option<Ort>| {
        let mut w = Welt::probeland(4, None);
        w.herrschaften_gruenden(&plaetze[..n], false);
        w.herrschaften.schaut = schaut;
        while w.stunde() < 9. {
            w.schritt();
        }
        (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                (0..1000).for_each(|_| w.schritt());
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let (ohne, fern, nah) = (zeit(0, None), zeit(4, None), zeit(4, Some(plaetze[0].ort)));
    println!("ms je Schritt: ohne {ohne:.3}, vier in der Ferne {fern:.3}, eine davon vor Augen {nah:.3}");
}
