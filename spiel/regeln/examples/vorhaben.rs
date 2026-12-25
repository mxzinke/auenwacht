//! The lord's projects in a grown town, for pictures: cargo run --release --example vorhaben -- STAND FOLDER
//! The guest house stands, and the evening, the night and the morning of the fullest day are written down.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    for art in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus] {
        if !w.bauten.iter().any(|b| b.art == art) {
            let (o, d) = w.vorhabenplaetze(art)[0];
            w.stelle_hin(art, o, d);
        }
    }
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let b = w.gasthaus().unwrap().clone();
    println!("Ring zu {}, drinnen {}", w.ring.zu, w.drinnen(b.ort));
    println!("Gästehaus {} bei {:.0?} Blick {:.2}", b.id, b.ort, b.dreh);
    let (mut stunde, mut meiste) = (99, 0);
    let mut fertig = vec![];
    let ende = w.tag() + 6;
    while w.tag() < ende {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let gast = |m: &&leute::Mensch| w.zimmer(m.id).is_some() && m.drin.is_none();
        for (name, da) in [("treppe", w.leute.iter().filter(gast).any(|m| m.hoch >= 1. && abstand(m.ort, b.welt([3., 3.7])) < 1.2)), ("tisch", w.leute.iter().filter(gast).any(|m| m.haltung == Haltung::Essen))] {
            if da && !fertig.contains(&name) {
                fertig.push(name);
                std::fs::write(format!("{}/gast-{name}.json", a[2]), w.speichern()).unwrap();
                println!("  {name}: Tag {} {:.1} Uhr", w.tag(), w.stunde());
            }
        }
        let h = w.stunde() as u32;
        if h == stunde {
            continue;
        }
        stunde = h;
        let n = w.herberge.zimmer.len();
        if h == 17 {
            println!("Tag {} {n} Gäste, {} Nächte, {} Taler verdient, {} Leute", w.tag(), w.herberge.naechte, w.herberge.verdient, w.dorf().count());
        }
        let name = match h {
            15..=16 => "nachmittag",
            18 => "abend",
            23 => "nacht",
            6 => "morgen",
            _ => continue,
        };
        if n >= meiste {
            meiste = n;
            std::fs::write(format!("{}/gast-{name}.json", a[2]), w.speichern()).unwrap();
            println!("  {name}: {n} Gäste am Tag {}", w.tag());
        }
    }
}
