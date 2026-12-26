//! A wish has a measure, a term and a reward, and what comes of the word can be seen before the castle.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    dank::Zug,
    vorfall::Sache,
    welt::Was,
    wunsch::{Anliegen, Bitte, Stand},
    *,
};

fn dorf() -> Welt {
    let mut w = Welt::neu(4);
    let mut s = spieler::Suche::default();
    while w.tag() < 5 || w.stunde() < 8.5 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w.ohne_vorfaelle = true;
    w.vorfall = None;
    w.bitten.clear();
    w
}
/// Somebody who lives in a house of their own asks for this.
fn bittet(w: &mut Welt, was: Anliegen) -> (u32, u32) {
    let m = w.dorf().find(|m| m.tauglich() && m.arbeit.is_none() && w.haushalt(m.haushalt).is_some_and(|h| h.haus.is_some())).or(w.dorf().find(|m| m.tauglich() && w.haushalt(m.haushalt).is_some_and(|h| h.haus.is_some()))).unwrap().clone();
    w.bitten.push(Bitte { id: 77777, mensch: m.id, haushalt: m.haushalt, name: m.name, was, stand: Stand::Offen, bis: w.zeit, lohn: was.lohn(), dank: false, trotz: 0., mal: 0 });
    w.befehl(Befehl::Versprich(77777)).unwrap();
    (m.id, m.haushalt)
}
/// Four loads on the own shelf keep the word, and then somebody walks up and puts the thalers down.
#[test]
fn ein_gehaltenes_wort_bringt_taler_ans_tor() {
    let mut w = dorf();
    let (wer, haushalt) = bittet(&mut w, Anliegen::Holz);
    let haus = w.haushalt(haushalt).unwrap().haus.unwrap();
    w.haushalte.iter_mut().filter(|h| h.id == haushalt).for_each(|h| h.kalt = 1.);
    let weg = std::mem::take(&mut w.bauten.iter_mut().find(|b| b.id == haus).unwrap().lager[Ware::Brennholz]);
    w.buch.raus[Ware::Brennholz as usize] += weg as i64;
    assert_eq!(w.bitte_menge(&w.bitten[0]), (0, 4));
    w.bauten.iter_mut().find(|b| b.id == haus).unwrap().lager[Ware::Brennholz] += 4;
    w.buch.rein[Ware::Brennholz as usize] += 4;
    assert_eq!(w.bitte_menge(&w.bitten[0]), (4, 4));
    let ab = w.zeit;
    let mut bezahlt = None;
    while bezahlt.is_none() && w.zeit < ab + 0.45 * TAG as f64 {
        let vorher = w.taler;
        w.schritt();
        if let Some(Was::Lohn(_, n)) = w.meldungen.iter().rev().take(3).map(|m| m.was.clone()).find(|m| matches!(m, Was::Lohn(..))) {
            let m = w.wer(wer).unwrap();
            assert!(abstand(m.ort, w.bauten[0].tuer()) < 6. && m.drin.is_none(), "{} steht bei {:?}", m.name, m.ort);
            assert_eq!(w.taler - vorher, n);
            bezahlt = Some(n);
        }
    }
    assert_eq!(bezahlt, Some(2));
    assert_eq!(w.bitten[0].stand, Stand::Gehalten);
    w.bilanz().unwrap();
}
/// A broken word: they stand before the castle and shout instead of working, for a while.
#[test]
fn ein_gebrochenes_wort_schimpft_vor_der_burg() {
    let mut w = dorf();
    let (wer, _) = bittet(&mut w, Anliegen::Wache);
    w.bitten[0].bis = w.zeit;
    let ab = w.zeit;
    let mut laut = 0.;
    while w.zeit < ab + 0.5 * TAG as f64 {
        w.schritt();
        let m = w.wer(wer).unwrap();
        if matches!(m.haltung, Haltung::Rufen | Haltung::Zeigen) && abstand(m.ort, w.bauten[0].ort) < 22. {
            laut += SCHRITT;
        }
    }
    assert_eq!(w.bitten[0].stand, Stand::Gebrochen);
    assert!(laut > 20., "nur {laut:.0} s Lärm");
    assert!(!w.trotzt(wer), "irgendwann ist es gut");
}
/// Whatever costs thalers or goods says so beforehand, in every story.
#[test]
fn jede_antwort_sagt_was_sie_kostet() {
    let mut w = dorf();
    let v = |was: Sache, ware, zahl| vorfall::Vorfall { id: 1, was, stand: vorfall::Stand::Offen, mensch: 1, zweiter: None, name: String::new(), ort: [0.; 2], bis: 0., ware, gebracht: 0, zahl, punkte: [0; 2], wahl: None, fassung: 0, mal: 0 };
    for (n, k) in klein::KLEIN.iter().enumerate() {
        for (i, a) in k.antworten.iter().enumerate() {
            let z = w.zuege(&v(Sache::Klein(n as u8), None, 0), i as u8);
            assert!(a.taler == 0 || z.contains(&(Zug::Taler(-a.taler), true)), "Geschichte {n}, Antwort {i}");
            assert!(a.ware.is_none_or(|(x, m)| z.contains(&(Zug::Ware(x, -(m as i32)), true))), "Geschichte {n}, Antwort {i}");
        }
    }
    assert_eq!(w.zuege(&v(Sache::Fund, None, 9), 0)[0], (Zug::Taler(9), true));
    let nachbar = w.zuege(&v(Sache::Nachbar, Some((Ware::Brennholz, 6)), 0), 0);
    assert_eq!(nachbar, [(Zug::Ware(Ware::Brennholz, -6), true), (Zug::Taler(9), true)]);
    w.taler = 0;
}
