//! On market day the square is full, and people really buy.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::Marktplatz, *};

/// Purchases, households, the fullest square and words overheard, for each market day.
fn markttage(saat: u64) -> Vec<(u32, usize, usize, usize)> {
    let mut tage = vec![];
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let (mut vorher, mut meiste, mut worte) = (0, 0, 0);
    while w.zeit < 60. * TAG as f64 {
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let Some(m) = w.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map(|b| b.ort) else { continue };
        if w.ist_markttag(w.tag()) && (w.zeit * 10.) as u64 % 20 == 0 && (9. ..16.).contains(&w.stunde()) {
            let da: Vec<_> = w.dorf().filter(|x| abstand(x.ort, m) < 11. && x.drin.is_none()).collect();
            meiste = meiste.max(da.len());
            worte += da.iter().filter(|x| matches!(x.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)).count();
        }
        if std::env::var_os("GENAU").is_some() && w.ist_markttag(w.tag()) && (w.zeit * 10.).round() as u64 % 900 == 0 && (8. ..17.).contains(&w.stunde()) {
            let markt = w.bau(w.marktort()).unwrap();
            let voll: Vec<u16> = w.haushalte.iter().filter_map(|h| h.haus).filter_map(|h| w.bau(h)).map(|b| b.lager.essen()).collect();
            let da: Vec<_> = w.staende.iter().map(|s| (s.ware, s.da, s.wer.is_some(), markt.lager[s.ware], w.bestand(s.ware))).collect();
            println!("  {:.1} h {da:?}, daheim {voll:?}, ohne Arbeit {}", w.stunde(), w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count());
        }
        if w.ist_markttag(w.tag()) && w.stunde() >= 17. && w.stunde() < 17. + 24. * SCHRITT / TAG {
            let n = w.geschichte.marktkauf;
            println!("Saat {saat} Tag {} {:?}: {} Käufe, {} Haushalte, Stände {:?}, höchstens {meiste} auf dem Platz, {worte} Worte", w.tag() + 1, w.rang, n - vorher, w.haushalte.len(), w.staende.iter().map(|s| s.ware).collect::<Vec<_>>());
            tage.push((n - vorher, w.haushalte.len(), meiste, worte));
            (vorher, meiste, worte) = (n, 0, 0);
        }
    }
    w.bilanz().unwrap();
    tage
}
#[test]
fn am_markttag_wird_gekauft_geschaut_und_geredet() {
    let saaten: u64 = std::env::var("GENAU").ok().and_then(|x| x.parse().ok()).unwrap_or(3);
    let alle: Vec<_> = std::thread::scope(|s| (1..=saaten).map(|k| s.spawn(move || markttage(k))).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    let (tage, redet) = (alle.len(), alle.iter().filter(|t| t.3 > 5).count());
    let (summe, haushalte) = (alle.iter().map(|t| t.0 as usize).sum::<usize>(), alle.iter().map(|t| t.1).sum::<usize>());
    println!("{tage} Markttage, {summe} Käufe, {haushalte} Haushaltstage, geredet an {redet}, Platz {:?}", alle.iter().map(|t| t.2).collect::<Vec<_>>());
    assert!(summe * 3 > haushalte, "one family in three takes something home");
    assert!(redet * 10 > tage * 9);
}
