//! Hardly a while with nothing to do, and few questions: three real hours in five valleys, played by somebody who looks at everything and thinks
//! before he answers. Questions come minutes apart, so in between it is the plans that fill the time.
#[path = "hilfe/fluss.rs"]
#[allow(dead_code)]
mod fluss;
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
#[path = "hilfe/wert.rs"]
#[allow(dead_code)]
mod wert;
use regeln::*;

const STUNDEN: f64 = 3.;
/// Of all minutes have a decision or a plan worth following, and so long the longest wait for a new decision is in the middle one of the valleys.
const GEFUELLT: f64 = 0.65;
const STILLE: f64 = 1080.;
/// And in none of them it is ever longer than this.
const HOECHSTENS: f64 = 1200.;

#[test]
fn drei_stunden_ohne_leere_minute() {
    let laeufe: Vec<(f64, f64, usize)> = std::thread::scope(|s| {
        let h: Vec<_> = (5000..5005)
            .map(|saat| {
                s.spawn(move || {
                    let (_, f) = fluss::spiele(Welt::neu(saat), STUNDEN * 3600., false);
                    let (alle, voll) = f.viertel.iter().fold((0, 0), |a, v| (a.0 + v.minuten, a.1 + v.eins_von_beiden));
                    f.luecken.iter().filter(|l| l.dauer > 120.).for_each(|l| println!("{saat}: ab {:.0} s, {:.0} s, {}", l.ab, l.dauer, l.warum));
                    let boten = f.ereignisse.iter().filter(|e| e.klasse == wert::Klasse::Botengang).count();
                    (voll as f64 / alle as f64, f.luecken.iter().map(|l| l.dauer).fold(0., f64::max), boten)
                })
            })
            .collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("Anteil der Minuten, längste Stille, Botengänge: {laeufe:.2?}");
    assert!(laeufe.iter().all(|l| l.0 >= GEFUELLT), "zu viele leere Minuten: {laeufe:.2?}");
    let mut stille: Vec<f64> = laeufe.iter().map(|l| l.1).collect();
    stille.sort_by(f64::total_cmp);
    assert!(stille[stille.len() / 2] < STILLE, "zu lange still: {stille:.0?}");
    assert!(stille.iter().all(|&s| s < HOECHSTENS), "einmal viel zu lange still: {stille:.0?}");
    assert!(laeufe.iter().all(|l| l.2 == 0), "jemand schickt den Herrn etwas holen: {laeufe:.2?}");
}
