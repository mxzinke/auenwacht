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
/// Of all minutes have a decision or a plan worth following, and so long the longest wait for a new decision is in the mean of the valleys.
/// Of 48 valleys the emptiest had 0.64, the mean was 0.78.
const GEFUELLT: f64 = 0.6;
const GEFUELLT_IM_MITTEL: f64 = 0.72;
const STILLE: f64 = 600.;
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
    let voll = laeufe.iter().map(|l| l.0).sum::<f64>() / laeufe.len() as f64;
    assert!(voll >= GEFUELLT_IM_MITTEL, "im Mittel zu viele leere Minuten: {voll:.2}, {laeufe:.2?}");
    // The longest one is 430 or 640 seconds, hardly ever in between: the mean says more than the one in the middle. In four times eight valleys it was 497 to 541.
    let stille: Vec<f64> = laeufe.iter().map(|l| l.1).collect();
    assert!(stille.iter().sum::<f64>() / (stille.len() as f64) < STILLE, "zu lange still: {stille:.0?}");
    assert!(stille.iter().all(|&s| s < HOECHSTENS), "einmal viel zu lange still: {stille:.0?}");
    assert!(laeufe.iter().all(|l| l.2 == 0), "jemand schickt den Herrn etwas holen: {laeufe:.2?}");
}

/// Somebody who has understood that people come where a roof waits for them, and that planks come from a saw.
fn baut_haeuser(w: &mut Welt) {
    if !w.hat(Art::Saege) {
        return;
    }
    let offen = w.bauten.iter().filter(|b| b.art == Art::Wohnhaus && !b.fertig()).count();
    let ohne = w.haushalte.iter().filter(|h| h.haus.is_none()).count();
    if w.leere_haeuser() + offen > ohne || offen > 1 {
        return;
    }
    let um = w.bauten[0].welt([0., 22.]);
    let ort =
        (0..2600).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.8)).map(|(a, r)| [um[0] + r * a.sin(), um[1] + r * a.cos()]).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok());
    if let Some(ort) = ort {
        let _ = w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. });
    }
}
/// How a game really begins: two families, a cart, a wide land and lords around it.
#[test]
fn drei_stunden_im_grossen_land() {
    let laeufe: Vec<(usize, usize, f64, f64)> = std::thread::scope(|s| {
        let h: Vec<_> = (100..112)
            .map(|saat| {
                s.spawn(move || {
                    let mut w = Welt::gross_gegruendet(saat, &gruendung::Aufbruch::vorschlag(saat));
                    w.sitze_beziehen(false);
                    let (w, f) = fluss::spiele_und(w, STUNDEN * 3600., false, baut_haeuser);
                    // The first minutes are staged, one thing after the other.
                    let fragen: Vec<_> = f.ereignisse.iter().filter(|e| e.frage && !e.was.starts_with("Einleitung")).collect();
                    assert!(fragen.iter().all(|e| !e.gefahr), "Land {saat}, während Kampf oder Feuer: {:?}", fragen.iter().find(|e| e.gefahr));
                    let dicht = fragen.windows(2).map(|p| p[1].zeit - p[0].zeit).fold(f64::INFINITY, f64::min);
                    let still = f.luecken.iter().map(|l| l.dauer).fold(0., f64::max);
                    println!("Land {saat}: {} Leute, {} Fragen, dichteste {dicht:.0} s, längste Stille {still:.0} s", w.einwohner(), fragen.len());
                    f.luecken.iter().filter(|l| l.dauer > 420.).for_each(|l| println!("Land {saat} still ab {:.0} min, {:.0} s, {}", l.ab / 60., l.dauer, l.warum));
                    println!("  {:?}", fragen.iter().map(|e| ((e.zeit / 60.).round() as u32, &e.was)).collect::<Vec<_>>());
                    (w.einwohner(), fragen.len(), dicht, still)
                })
            })
            .collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    // Of 72 lands the busiest had 39, the mean was 36.1.
    let mittel = laeufe.iter().map(|l| l.1).sum::<usize>() as f64 / laeufe.len() as f64;
    assert!(mittel <= 37.5 && laeufe.iter().all(|l| l.1 <= 40), "zu viele Fragen: {mittel:.1} im Mittel, {laeufe:.0?}");
    assert!(laeufe.iter().all(|l| l.2 >= 180.), "zu dicht beieinander: {laeufe:.0?}");
    assert!(laeufe.iter().all(|l| l.3 <= STILLE), "zu lange still: {laeufe:.0?}");
    // Two of 36 lands on average, whichever way small things fall. Here both may be among the twelve.
    assert!(laeufe.iter().filter(|l| l.3 >= 480.).count() <= 2, "mehrmals acht Minuten still: {laeufe:.0?}");
    assert!(laeufe.iter().all(|l| l.0 >= 30), "wer Häuser baut, bekommt Leute: {laeufe:.0?}");
}
