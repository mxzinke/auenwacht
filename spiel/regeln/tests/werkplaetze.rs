//! Nobody works, sets something down or fetches it inside a wall: every place of the trades against the walls as they are drawn.
#[path = "../waende.rs"]
mod waende;
use regeln::*;
use waende::{LEIB, Waende};

/// Every place of one trade that has less air to the walls than half a body across the shoulders, and how many there are.
fn pruefe(art: Art, saaten: u64, versatz: f32) -> (usize, Vec<String>) {
    let mut plan = Waende::default();
    let mut schlecht = vec![];
    let mut n = 0;
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(art, [25., 22.], 0.42);
    for saat in 0..saaten {
        w.bau_mut(id).unwrap().saat = saat;
        let b = w.bau(id).unwrap();
        let mut orte = vec![("arbeitet", b.werk().map(|w| w.0))];
        orte.extend(Ware::ALLE.into_iter().map(|x| ("legt ab", b.ausgabe(x).map(|a| a.0))));
        orte.push(("kommt aus der Tür", (!art.offen() && !art.reihe()).then(|| b.tuer())));
        for (was, o) in orte {
            let Some(o) = o else { continue };
            n += 1;
            let luft = plan.luft(b, LEIB, [o[0] - versatz * b.dreh.sin(), o[1] - versatz * b.dreh.cos()]);
            if luft < 0.2 {
                schlecht.push(format!("{art:?} {saat} {was}: {luft:.1} m"));
            }
        }
    }
    (n, schlecht)
}
#[test]
fn jeder_werkplatz_ist_frei_von_den_gezeichneten_waenden() {
    let teile: Vec<_> = std::thread::scope(|s| Art::ALLE.into_iter().map(|art| s.spawn(move || pruefe(art, 8, 0.))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let n: usize = teile.iter().map(|t| t.0).sum();
    let schlecht: Vec<String> = teile.into_iter().flat_map(|t| t.1).collect();
    assert!(n > 200, "nur {n} Plätze geprüft");
    assert!(schlecht.is_empty(), "{n} Plätze, davon in der Wand:\n{}", schlecht.join("\n"));
}
/// The other way round: whoever comes out of the door one step further back stands in the wall, and the test sees it.
#[test]
fn ein_platz_in_der_wand_faellt_auf() {
    assert!(!pruefe(Art::Wohnhaus, 1, 0.9).1.is_empty());
}
