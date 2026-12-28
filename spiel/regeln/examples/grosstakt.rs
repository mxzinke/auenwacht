//! What a step of the rules costs in a small valley and in a whole land: `grosstakt [SEED] [MINUTES]`, with one, sixty and two hundred people.
//! The mean, and how long the slowest one in a hundred and the slowest of all took. In brackets what the rules themselves had of it, when others use the machine as well.
use regeln::*;
use std::time::Instant;

/// Houses in a spiral around the square and a family in each, until there are enough.
fn bevoelkern(w: &mut Welt, viele: usize) {
    let mut k = 0;
    while w.dorf().count() < viele && k < 4000 {
        let (a, l) = (k as f32 * 2.399, 14. + (k as f32).sqrt() * 1.6);
        let o = [hof::PLATZ[0] + l * a.sin(), hof::PLATZ[1] + l * a.cos()];
        k += 1;
        if w.pruefe(Art::Wohnhaus, o, a).is_ok() {
            let haus = w.stelle_hin(Art::Wohnhaus, o, a);
            w.familie_hin(5, haus);
        }
    }
    if viele == 1 {
        w.leute.truncate(1);
    }
    let id = w.bauten[1].id;
    for (ware, n) in [(Ware::Kohl, 900), (Ware::Brennholz, 400), (Ware::Bretter, 60)] {
        let lager = &mut w.bauten.iter_mut().find(|b| b.id == id).unwrap().lager;
        lager[ware] += n;
    }
}
/// Milliseconds this thread has been working, all in all.
fn gerechnet() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.) / 1e6
}
fn main() {
    let zahl = |k: usize, sonst: f64| std::env::args().nth(k).and_then(|a| a.parse().ok()).unwrap_or(sonst);
    let (saat, minuten) = (zahl(1, 5001.) as u64, zahl(2, 8.));
    let faeden: Vec<_> = [("klein", Welt::neu(saat).speichern()), ("groß", Welt::gross(saat).speichern())]
        .into_iter()
        .flat_map(|(name, stand)| [1, 60, 200].map(|viele| (name, stand.clone(), viele)))
        .map(|(name, stand, viele)| {
            std::thread::spawn(move || {
                let mut w = Welt::laden(&stand).unwrap();
                bevoelkern(&mut w, viele);
                (0..200).for_each(|_| w.schritt());
                let mut lang: Vec<(f32, f32, f64)> = (0..(minuten * 600.) as usize)
                    .map(|_| {
                        let (t, r) = (Instant::now(), gerechnet());
                        w.schritt();
                        (t.elapsed().as_secs_f32() * 1e3, w.stunde(), gerechnet() - r)
                    })
                    .collect();
                let rechnen = lang.iter().map(|m| m.2).fold(0., f64::max);
                let mut ms: Vec<f32> = lang.iter().map(|m| m.0).collect();
                lang.sort_by(|a, b| b.0.total_cmp(&a.0));
                let mitte = ms.iter().sum::<f32>() / ms.len() as f32;
                ms.sort_by(f32::total_cmp);
                let bei = |x: f32| ms[((ms.len() - 1) as f32 * x) as usize];
                format!(
                    "{name:>5} {:>3} Leute: im Mittel {mitte:.3} ms, Hälfte unter {:.3}, eins von hundert über {:.2}, eins von tausend über {:.2}, längster {:.2} (gerechnet {rechnen:.1}; um {})",
                    w.dorf().count(),
                    bei(0.5),
                    bei(0.99),
                    bei(0.999),
                    bei(1.),
                    lang.iter().take(6).map(|m| format!("{:.1} Uhr: {:.0} ({:.0})", m.1, m.0, m.2)).collect::<Vec<_>>().join(", ")
                )
            })
        })
        .collect();
    faeden.into_iter().for_each(|f| println!("{}", f.join().unwrap()));
}
