//! Hardly a while with nothing to do, and few questions: three real hours in eight valleys, played by somebody who looks at everything and thinks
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
/// Mean of the eight longest silences in hours two and three before cases 143..=152.
const VORHER: f64 = 638.75;

#[test]
fn drei_stunden_ohne_leere_minute() {
    let laeufe: Vec<(f64, f64, usize, f64)> = std::thread::scope(|s| {
        let h: Vec<_> = (5000..5008)
            .map(|saat| {
                s.spawn(move || {
                    let (_, f) = fluss::spiele(Welt::neu(saat), STUNDEN * 3600., false);
                    let fragen: Vec<_> = f.ereignisse.iter().filter(|e| e.frage).collect();
                    for paar in fragen.windows(2) {
                        assert!(paar[1].zeit - paar[0].zeit >= 180., "Tal {saat}, zu dicht beieinander: {paar:?}");
                    }
                    let abstand = fragen.windows(2).map(|p| p[1].zeit - p[0].zeit).fold(f64::INFINITY, f64::min);
                    let spaete_fragen: Vec<_> = fragen.iter().filter(|e| e.zeit >= 3600.).map(|e| (e.zeit.round() as u32, &e.was)).collect();
                    println!("{saat}: kleinster Abstand {abstand:.0} s, Fragen nach einer Stunde {spaete_fragen:?}");
                    // Count only the part inside the last two hours, including silence at either end.
                    let spaet = f.luecken.iter().map(|l| l.ab + l.dauer - l.ab.max(3600.)).fold(0., f64::max);
                    let (alle, voll) = f.viertel.iter().fold((0, 0), |a, v| (a.0 + v.minuten, a.1 + v.eins_von_beiden));
                    f.luecken.iter().filter(|l| l.dauer > 120.).for_each(|l| println!("{saat}: ab {:.0} s, {:.0} s, {}", l.ab, l.dauer, l.warum));
                    let boten = f.ereignisse.iter().filter(|e| e.klasse == wert::Klasse::Botengang).count();
                    (voll as f64 / alle as f64, f.luecken.iter().map(|l| l.dauer).fold(0., f64::max), boten, spaet)
                })
            })
            .collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("Anteil der Minuten, längste Stille, Botengänge, Stille nach einer Stunde: {laeufe:.2?}");
    let mittel = laeufe.iter().map(|l| l.3).sum::<f64>() / laeufe.len() as f64;
    println!("Mittlere längste Stille nach einer Stunde: {mittel:.2} s");
    assert!(mittel < VORHER, "so lange wie vor den späten Fällen: {mittel:.2} s");
    assert!(laeufe.iter().all(|l| l.0 >= GEFUELLT), "zu viele leere Minuten: {laeufe:.2?}");
    let mut stille: Vec<f64> = laeufe.iter().map(|l| l.1).collect();
    stille.sort_by(f64::total_cmp);
    assert!(stille[stille.len() / 2] < STILLE, "zu lange still: {stille:.0?}");
    assert!(stille.iter().all(|&s| s < HOECHSTENS), "einmal viel zu lange still: {stille:.0?}");
    assert!(laeufe.iter().all(|l| l.2 == 0), "jemand schickt den Herrn etwas holen: {laeufe:.2?}");
}
