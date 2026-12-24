//! On market day the square is full, and people really buy.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::Marktplatz, *};

#[test]
fn am_markttag_wird_gekauft_geschaut_und_geredet() {
    // The valleys know nothing of each other, so each has a thread of its own.
    let taeler = 1..=std::env::var("GENAU").ok().and_then(|x| x.parse().ok()).unwrap_or(3);
    let faeden: Vec<_> = taeler.map(|saat| std::thread::spawn(move || sechzig_tage(saat))).collect();
    let (mut kaeufe, mut tage, mut haushalte, mut voll, mut redet) = (vec![], 0, 0, vec![], 0);
    for f in faeden {
        let (k, t, h, v, r) = f.join().unwrap();
        kaeufe.extend(k);
        voll.extend(v);
        (tage, haushalte, redet) = (tage + t, haushalte + h, redet + r);
    }
    let summe = kaeufe.iter().sum::<u32>() as usize;
    println!("{tage} Markttage, {summe} Käufe, {haushalte} Haushaltstage, geredet an {redet}, Platz {voll:?}");
    assert!(summe * 3 > haushalte, "one family in three takes something home");
    assert!(redet * 10 > tage * 9);
}
/// Purchases, market days, households, how full the square was, days with talk.
fn sechzig_tage(saat: u64) -> (Vec<u32>, usize, usize, Vec<usize>, usize) {
    let (mut kaeufe, mut tage, mut haushalte, mut voll, mut redet) = (vec![], 0, 0, vec![], 0);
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
            println!("Saat {saat} Tag {} {:?}: {} Käufe, {} Haushalte, Stände {:?}, höchstens {meiste} auf dem Platz", w.tag() + 1, w.rang, n - vorher, w.haushalte.len(), w.staende.iter().map(|s| s.ware).collect::<Vec<_>>());
            kaeufe.push(n - vorher);
            voll.push(meiste);
            haushalte += w.haushalte.len();
            redet += (worte > 5) as usize;
            tage += 1;
            (vorher, meiste, worte) = (n, 0, 0);
        }
    }
    w.bilanz().unwrap();
    (kaeufe, tage, haushalte, voll, redet)
}
