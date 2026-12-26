//! How the next three market days of a save go: marktzahl SAVE.json ...
use regeln::{Art::Marktplatz, *};
fn main() {
    for d in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&d).unwrap()) else { continue };
        let Some(m) = w.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map(|b| b.ort) else { continue };
        let (mut tage, mut da, mut n, mut stand, mut soll) = (vec![], 0, 0, 0, 0);
        let mut vorher = w.geschichte.marktkauf;
        while tage.len() < 3 {
            w.schritt();
            let markt = w.ist_markttag(w.tag()) && (8. ..17.).contains(&w.stunde());
            if markt && (w.zeit * 10.).round() as u64 % 50 == 0 {
                da += w.dorf().filter(|x| abstand(x.ort, m) < 11. && x.drin.is_none()).count();
                stand += w.staende.iter().filter(|s| s.da).count() + w.haendler.iter().filter(|h| h.da).count();
                soll += w.staende.len() + w.haendler.len();
                n += 1;
            }
            if !markt && n > 0 {
                tage.push(format!(
                    "Käufe {} Leute {:.1} Stände {:.1}/{:.1}",
                    w.geschichte.marktkauf - vorher,
                    da as f32 / n as f32,
                    stand as f32 / n as f32,
                    soll as f32 / n as f32
                ));
                (da, n, stand, soll, vorher) = (0, 0, 0, 0, w.geschichte.marktkauf);
            }
        }
        println!("{} {}", d.rsplit('/').next().unwrap(), tage.join(" | "));
    }
}
