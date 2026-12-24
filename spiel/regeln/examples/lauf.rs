//! Plays years without a picture: cargo run --release --example lauf -- [days] [seed] [quiet]
use regeln::*;

/// A player without much cleverness, to see whether the numbers hold.
fn spiele(w: &mut Welt) {
    let offen = w.bauten.iter().filter(|b| !b.fertig()).count();
    if offen >= 2 {
        return;
    }
    let zahl = |a: Art| w.bauten.iter().filter(|b| b.art == a).count();
    let leute = w.dorf().count();
    use Art::*;
    let mut wunsch: Vec<Art> = vec![];
    let h = w.haushalte.len();
    for (art, soll) in [
        (Forsthuette, 1 + (leute > 70) as usize),
        (Holzfaeller, 1 + (w.tag() > 1) as usize + (leute > 45) as usize + (leute > 90) as usize),
        (Saege, 1 + (leute > 70) as usize),
        (Uferhaus, 1 + (leute > 60) as usize),
        (Fischer, 1 + (leute > 36) as usize + (leute > 80) as usize),
        (Berghuette, 1),
        (Steinbruch, 1),
        (Bauernhof, 1 + (leute > 60) as usize),
        (Acker, (leute / 14).min(6)),
        (Muehle, 1),
        (Handwerkerhaus, 1),
        (Backstube, 1 + (leute > 70) as usize),
        (Schmiede, 1),
        (Foerster, 1),
        (Marktplatz, 1),
        (Lager, 1 + leute / 45),
        (Taverne, 1),
        (Karrenschuppen, 1),
        (Braukeller, 1),
        (Wachturm, 1),
        (Salzerei, 1),
        (Keller, 1),
        (Weide, 1),
        (Ochsenstall, 1),
        (Stollen, 1),
    ] {
        if zahl(art) < soll && w.erlaubt(art) {
            wunsch.push(art);
        }
    }
    if w.erlaubt(Wohnhaus) && zahl(Wohnhaus) <= h + 1 {
        wunsch.insert(wunsch.len().min(1), Wohnhaus);
    }
    for art in wunsch {
        if art.anbau() {
            if let Some(&(ort, dreh)) = w.anbauplaetze(art).first() {
                if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                    return;
                }
            }
        }
        let von = if art.anbau() { w.bauten.iter().find(|b| art.plan().an.contains(&b.art)).map(|b| b.ort) } else { Some([0., -6.]) };
        let Some(mitte) = von else { continue };
        for r in 0..900 {
            let (a, l) = (r as f32 * 2.399, 6. + (r as f32).sqrt() * 1.9);
            let ort = [mitte[0] + l * a.sin(), mitte[1] + l * a.cos()];
            let dreh = if art == Fischer { continue } else { (-ort[0]).atan2(-6. - ort[1]) };
            if w.befehl(Befehl::Bau { art, ort, dreh }).is_ok() {
                return;
            }
        }
    }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (tage, saat, leise) = (a.first().copied().unwrap_or(16) as u32, a.get(1).copied().unwrap_or(1), a.get(2).is_some());
    let mut w = Welt::neu(saat);
    let uhr = std::time::Instant::now();
    let mut gesehen = 0;
    let mut tag = u32::MAX;
    let (mut mus, mut alle) = (0f32, 0f32);
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 200 == 0 {
            spiele(&mut w);
            for b in w.bitten.clone().iter().filter(|b| b.stand == wunsch::Stand::Offen) {
                let _ = w.befehl(Befehl::Versprich(b.id));
            }
            if w.taler > 20 {
                for h in w.haendler.clone() {
                    for x in [Ware::Eisen, Ware::Tuch, Ware::Salz, Ware::Korn] {
                        let _ = w.befehl(Befehl::Kaufe { haendler: h.id, ware: x, menge: 1 });
                    }
                }
            }
            w.kerben[Ware::Bretter as usize] = Some(24);
            w.kerben[Ware::Wolle as usize] = Some(0);
            w.kerben[Ware::Bier as usize] = Some(20);
        }
        if (w.zeit * 10.).round() as u64 % 50 == 0 && w.arbeitszeit() {
            for m in w.dorf().filter(|m| m.tauglich()) {
                alle += 1.;
                mus += matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Sitzen) as u8 as f32;
            }
        }
        if !leise {
            let neu = (w.gemeldet - gesehen) as usize;
            for m in w.meldungen.iter().skip(w.meldungen.len().saturating_sub(neu)) {
                if !matches!(m.was, welt::Was::Verkauf(..) | welt::Was::Bitte(..)) {
                    println!("  {:>3} {:05.2} {:?}", w.tag(), w.stunde(), m.was);
                }
            }
        }
        gesehen = w.gemeldet;
        if let Err(e) = w.bilanz() {
            println!("BILANZ Tag {} {:.2}: {e}", w.tag(), w.stunde());
            return;
        }
        if w.tag() != tag && w.stunde() > 21. {
            tag = w.tag();
            let v: Vec<String> = Ware::ALLE.iter().filter(|&&x| w.bestand(x) > 0).map(|&x| format!("{} {}", x.name(), w.bestand(x))).collect();
            println!(
                "Tag {:>3} J{} {:?} Leute {} Haush. {} froh {:.0}% Hunger {:.1} Kalt {:.1} Taler {} Bauten {} | {}",
                tag,
                w.jahreszeit(),
                w.rang,
                w.dorf().count(),
                w.haushalte.len(),
                w.frohe() * 100.,
                w.haushalte.iter().map(|h| h.hunger).fold(0., f32::max),
                w.haushalte.iter().map(|h| h.kalt).fold(0., f32::max),
                w.taler,
                w.bauten.len(),
                v.join(", ")
            );
            let g: Vec<String> =
                Ware::ALLE.iter().filter(|&&x| w.geschichte.gemacht[x as usize] > 0).map(|&x| format!("{} {}", x.name(), w.geschichte.gemacht[x as usize])).collect();
            let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
            println!("        gemacht {} | frei {frei}, Krank {}, müßig {:.0}%", g.join(", "), w.dorf().filter(|m| m.krank).count(), mus * 100. / alle.max(1.));
            (mus, alle) = (0., 0.);
            if a.get(2) == Some(&9) {
                for b in w.bauten.iter().filter(|b| b.art.plan().haende > 0 || !b.fertig()) {
                    println!("        {} bei {:.0?} {:?} {:?} drin {:?}", b.art.name(), b.ort, w.lage(b.id), b.betrieb, b.lager.paare().collect::<Vec<_>>());
                }
                println!("        zuerst Dinge {:?}", w.dinge.iter().map(|d| (d.ware, d.menge, d.ort)).collect::<Vec<_>>());
                for m in w.dorf().filter(|m| m.arbeit.is_some()) {
                    println!("        {} {:?} {:?}", m.name, m.haltung, m.ort);
                }
            }
            if w.dorf().count() == 0 {
                println!("ausgestorben");
                break;
            }
        }
    }
    // STAND=file keeps the village for a look in the picture.
    if let Ok(p) = std::env::var("STAND") {
        while w.stunde() < 10. {
            w.schritt();
        }
        std::fs::write(p, w.speichern()).unwrap();
    }
    println!("{:.1} s, Spielstand {} kB", uhr.elapsed().as_secs_f32(), w.speichern().len() / 1000);
}
