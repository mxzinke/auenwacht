//! cargo run --profile proben --example kalter_herd -- [seed]
//! The winter of the one who listens, evening by evening: wood in store and whose hearth is cold, to find out why.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;

fn main() {
    let saat = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.hacker = Some((1, true));
    let (mut h, mut tag) = (99, 0);
    let mut kalt: Vec<(u32, String)> = vec![];
    while w.tag() < kalender::JAHR {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
            spieler::winter::wirtschafte(&mut w, spieler::winter::Wirt::Umsichtig);
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            kalt.extend(w.haushalte.iter().filter(|h| h.kalt >= 1.).map(|x| (h, format!("{} {:?}/{:?} {:.1}", x.name, x.haus, x.unter, x.kalt))));
        }
        if w.tag() != tag {
            tag = w.tag();
            let hacker = w.bauten.iter().filter(|b| b.art == Art::Holzfaeller).map(|b| (b.fertig(), b.lager[Ware::Brennholz], b.lager[Ware::Stamm])).collect::<Vec<_>>();
            if tag > 10 {
                println!(
                    "Tag {tag} Brennholz {} Stamm {} Haushalte {} Hacker {hacker:?} {:?} kalt {}: {:?}",
                    w.bestand(Ware::Brennholz),
                    w.bestand(Ware::Stamm),
                    w.haushalte.len(),
                    w.vorsorge(),
                    kalt.len(),
                    kalt.iter().take(4).collect::<Vec<_>>()
                );
            }
            kalt.clear();
            // WARUM=17: from this day on, what the woodcutters are at instead.
            if std::env::var("WARUM").is_ok_and(|v| v.parse().is_ok_and(|v: u32| tag >= v)) {
                while w.stunde() < 11. {
                    w.schritt();
                }
                let reif = w.land.baeume.iter().filter(|b| b.reif()).count();
                println!("  {} reife Bäume im Tal", reif);
                for b in w.bauten.iter().filter(|b| b.art == Art::Holzfaeller) {
                    let nah = w.land.baeume.iter().filter(|x| x.reif() && abstand(x.ort, b.revier) < 26.).count();
                    let wer: Vec<_> =
                        w.leute.iter().filter(|m| m.arbeit == Some(b.id)).map(|m| (&m.name, m.krank, m.haltung, m.drin, m.plan.front(), abstand(m.ort, b.ort) as u32)).collect();
                    println!("  Hütte {} {:?} Revier {:.0} m weg, {nah} reif, anderer Wald {:?}: {wer:?}", b.id, b.betrieb, abstand(b.ort, b.revier), w.anderer_wald(b.id));
                }
            }
        }
    }
}
