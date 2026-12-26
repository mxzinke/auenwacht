//! The lord's projects in a grown town, for pictures: cargo run --release --example vorhaben -- STAND FOLDER
//! The guest house stands, and the evening, the night and the morning of the fullest day are written down.
//! With 0, 1 or 2 as third word that travelling master comes for the market cross: on the road, at work, on the roof, leaving.
//! With "bulle" the breeding bull: on the rope, on the grass, on his walk, caught, his calves and how one is sold.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let wer: Option<u8> = a.get(3).and_then(|x| x.parse().ok());
    for art in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus] {
        if !w.bauten.iter().any(|b| b.art == art) {
            let Some(&(o, d)) = w.vorhabenplaetze(art).first() else { panic!("{art:?}") };
            w.stelle_hin(art, o, d);
        }
    }
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let b = w.gasthaus().unwrap().clone();
    if let Some(wer) = wer {
        return meister(w, s, wer, &a[2]);
    }
    if a.get(3).is_some_and(|x| x == "bulle") {
        return bulle(w, s, &a[2]);
    }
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
        for (name, da) in [
            ("treppe", w.leute.iter().filter(gast).any(|m| m.hoch >= 1. && abstand(m.ort, b.welt([3., 3.7])) < 1.2)),
            ("tisch", w.leute.iter().filter(gast).any(|m| m.haltung == Haltung::Essen)),
        ] {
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
/// Follows a master from the road to the road.
fn meister(mut w: Welt, mut s: spieler::Suche, wer: u8, ordner: &str) {
    if !w.bauten.iter().any(|b| b.art == Art::Marktkreuz) {
        let (ort, dreh) = w.vorhabenplaetze(Art::Marktkreuz)[0];
        w.taler += w.vorhaben_preis(vorhaben::Vorhaben::Bau(Art::Marktkreuz)) + 400;
        w.befehl(Befehl::Bau { art: Art::Marktkreuz, ort, dreh }).unwrap();
    }
    w.baumeister.reihe = wer;
    let (mut vorher, mut n) = (None, 0);
    let ende = w.tag() + 14;
    while w.tag() < ende {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            if n == 0 && w.meister_angebot().is_some() {
                std::fs::write(format!("{ordner}/meister{wer}-angebot.json"), w.speichern()).unwrap();
                w.befehl(Befehl::Baumeister).unwrap();
            }
            spieler::regiere(&mut w, &mut s);
        }
        // The player here buys whatever he sees.
        w.taler = w.taler.max(40);
        let phase = w.baumeister.da.as_ref().map(|g| g.phase);
        let abends = w.stunde() as u32 == 20 && n == 1;
        if phase != vorher || abends {
            let g = w.baumeister.da.clone();
            let kreuz = w.bauten.iter().find(|b| b.art == Art::Marktkreuz).unwrap();
            println!(
                "Tag {} {:.1} Uhr {phase:?}, Kreuz {:.2} bei {:.0?}, {} Taler, {:?}",
                w.tag(),
                w.stunde(),
                kreuz.fortschritt,
                kreuz.ort,
                w.taler,
                g.and_then(|g| w.bau(g.bau).map(|b| (b.art, b.ort, b.dreh, g.karren)))
            );
            let name = if phase == vorher { "Nacht".into() } else { phase.map_or("Fort".into(), |p| format!("{p:?}")) };
            std::fs::write(format!("{ordner}/meister{wer}-{}.json", name.to_lowercase()), w.speichern()).unwrap();
            n += (phase == Some(meister::Phase::Baut) || abends) as i32;
            if n > 0 && phase.is_none() {
                return;
            }
        }
        vorher = phase;
    }
}
/// The bull from the road to his first sold calf.
fn bulle(mut w: Welt, mut s: spieler::Suche, ordner: &str) {
    use bulle::Lage;
    if !w.hat(Art::Marktkreuz) {
        let (ort, dreh) = w.vorhabenplaetze(Art::Marktkreuz)[0];
        w.stelle_hin(Art::Marktkreuz, ort, dreh);
    }
    if !w.bauten.iter().any(|b| b.art == Art::Weide && w.karte_frei(b.ort)) {
        // The towns of the bot are full. One field too many becomes grass, and the map learns of it by reading it all again.
        let ort = w.bauten.iter().filter(|b| b.art == Art::Acker && b.fertig() && w.karte_frei(b.ort)).map(|b| b.id).last().unwrap();
        let b = w.bauten.iter_mut().find(|b| b.id == ort).unwrap();
        (b.art, b.wuchs, b.reif) = (Art::Weide, 0.5, 0);
        w.leute.iter_mut().filter(|m| m.arbeit == Some(ort)).for_each(|m| m.arbeit = None);
        w = Welt::laden(&w.speichern()).unwrap();
    }
    let mut da: Vec<String> = vec![];
    let ende = w.tag() + 16;
    while w.tag() < ende {
        w.schritt();
        w.taler = w.taler.max(200);
        if w.vieh.bulle.is_none() && (w.zeit * 10.).round() as u64 % 10800 == 4500 {
            println!("Tag {} noch keiner: {:?}, Hirten {}", w.tag(), w.vorhaben(), w.bauten.iter().filter(|b| b.art == Art::Weide).map(|b| w.haende(b.id)).sum::<usize>());
        }
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            if w.vorhaben().contains(&vorhaben::Vorhaben::Zuchtbulle) {
                std::fs::write(format!("{ordner}/bulle-angebot.json"), w.speichern()).unwrap();
                w.befehl(Befehl::Zuchtbulle).unwrap();
            }
            spieler::regiere(&mut w, &mut s);
        }
        let Some(b) = &w.vieh.bulle else { continue };
        let mitte = w.bau(b.weide).map_or([0.; 2], |x| x.ort);
        let weit = abstand(b.gang.ort, mitte);
        let kalb = w.vieh.kaelber.first();
        let mut jetzt = vec![];
        match b.lage {
            Lage::Strick(_) if b.ausfluege == 0 && weit < 22. => jetzt.push("kommt"),
            Lage::Strick(_) if b.ausfluege > 0 => jetzt.push("geholt"),
            Lage::Weide if kalb.is_none() => jetzt.push("weide"),
            Lage::Los => {
                jetzt.push("los");
                if weit > 15. && b.gang.tempo == 0. && !b.faenger.is_empty() {
                    jetzt.push("schaut");
                }
            }
            _ => {}
        }
        if let Some(k) = kalb {
            jetzt.push(if k.folgt.is_some() { "verkauft" } else { "kalb" });
            if k.folgt.and_then(|id| w.wer(id)).is_some_and(|m| m.tempo > 0. && m.fuhre != leute::Fuhre::Hand && abstand(m.ort, k.gang.ort) < 9.) {
                jetzt.push("zieht");
            }
            if w.vieh.kaelber.iter().filter(|k| abstand(k.gang.ort, mitte) < 6.).count() >= 2 && b.lage == Lage::Weide {
                jetzt.push("zwei");
            }
        }
        for n in jetzt {
            if !da.iter().any(|d| d == n) {
                da.push(n.into());
                std::fs::write(format!("{ordner}/bulle-{n}.json"), w.speichern()).unwrap();
                println!(
                    "{n}: Tag {} {:.1} Uhr, {:?} bei {:.0?}, Weide {} bei {mitte:.0?}, {} Kälber, Fänger {:?}",
                    w.tag(),
                    w.stunde(),
                    b.lage,
                    b.gang.ort,
                    b.weide,
                    w.vieh.kaelber.len(),
                    b.faenger
                );
            }
        }
    }
    println!("{} Ausflüge, {} Taler", w.vieh.bulle.as_ref().map_or(0, |b| b.ausfluege), w.vieh.verdient);
}
