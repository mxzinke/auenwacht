//! Nobody works, sets something down or fetches it inside a wall: every place of the trades against the walls as they are drawn.
#[path = "../waende.rs"]
mod waende;
use regeln::*;
use waende::{LEIB, Waende};

#[test]
fn jeder_werkplatz_ist_frei_von_den_gezeichneten_waenden() {
    let mut plan = Waende::default();
    let mut schlecht = vec![];
    let mut n = 0;
    for art in Art::ALLE {
        for saat in 0..8 {
            let mut w = Welt::neu(1);
            let id = w.stelle_hin(art, [25., 22.], 0.42);
            w.bau_mut(id).unwrap().saat = saat;
            let b = w.bau(id).unwrap();
            let mut orte = vec![("arbeitet", b.werk().map(|w| w.0))];
            orte.extend(Ware::ALLE.into_iter().map(|x| ("legt ab", b.ausgabe(x).map(|a| a.0))));
            orte.push(("kommt aus der Tür", (!art.offen() && !art.reihe()).then(|| b.tuer())));
            for (was, o) in orte {
                let Some(o) = o else { continue };
                n += 1;
                // Half a body across the shoulders.
                let luft = plan.luft(b, LEIB, o);
                if luft < 0.2 {
                    schlecht.push(format!("{art:?} {saat} {was}: {luft:.1} m"));
                }
            }
        }
    }
    assert!(n > 200, "nur {n} Plätze geprüft");
    assert!(schlecht.is_empty(), "{n} Plätze, davon in der Wand:\n{}", schlecht.join("\n"));
}
