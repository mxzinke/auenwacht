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
    static DA: std::sync::OnceLock<Welt> = std::sync::OnceLock::new();
    DA.get_or_init(gewachsen).clone()
}
fn gewachsen() -> Welt {
    let mut w = Welt::neu(4);
    let mut s = spieler::Suche::default();
    while w.tag() < 5 || w.stunde() < 8.5 {
        w.schritt();
        if w.takt % 100 == 0 {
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
    let m = w
        .dorf()
        .find(|m| m.tauglich() && m.arbeit.is_none() && w.haushalt(m.haushalt).is_some_and(|h| h.haus.is_some()))
        .or(w.dorf().find(|m| m.tauglich() && w.haushalt(m.haushalt).is_some_and(|h| h.haus.is_some())))
        .unwrap()
        .clone();
    w.bitten.push(Bitte {
        id: 77777,
        mensch: m.id,
        haushalt: m.haushalt,
        name: m.name,
        was,
        stand: Stand::Offen,
        bis: w.zeit,
        lohn: was.lohn(),
        dank: false,
        trotz: 0.,
        mal: 0,
        besorgt: false,
        seit: 0.,
        still: false,
    });
    w.befehl(Befehl::Versprich(77777)).unwrap();
    (m.id, m.haushalt)
}
/// Four loads on the own shelf keep the word, and then somebody walks up and puts the thalers down.
#[test]
fn ein_gehaltenes_wort_bringt_taler_ans_tor() {
    let mut w = dorf();
    let (wer, haushalt) = bittet(&mut w, Anliegen::Holz);
    let haus = w.haushalt(haushalt).unwrap().haus.unwrap();
    let name = w.wer(wer).unwrap().name.clone();
    w.haushalte.iter_mut().filter(|h| h.id == haushalt).for_each(|h| h.stelle_not(h.hunger(), 1.));
    let weg = w.bauten.iter_mut().find(|b| b.id == haus).unwrap().nimm_hoechstens(Ware::Brennholz, u16::MAX);
    w.buch.raus[Ware::Brennholz as usize] += weg as i64;
    assert_eq!(w.bitte_menge(&w.bitten[0]), (0, 4));
    w.bauten.iter_mut().find(|b| b.id == haus).unwrap().einlagern(Ware::Brennholz, 4);
    w.buch.rein[Ware::Brennholz as usize] += 4;
    assert_eq!(w.bitte_menge(&w.bitten[0]), (4, 4));
    let ab = w.zeit;
    let mut bezahlt = None;
    while bezahlt.is_none() && w.zeit < ab + 0.45 * TAG as f64 {
        let vorher = w.taler;
        w.schritt();
        if let Some(Was::Lohn(_, n)) = w.meldungen.iter().rev().take(3).map(|m| m.was.clone()).find(|m| matches!(m, Was::Lohn(n, _) if *n == name)) {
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
    while w.bitten[0].stand != Stand::Gebrochen {
        w.schritt();
    }
    // Not the test's concern: an errand to the far end of the valley he may be on just now.
    w.leute.iter_mut().filter(|m| m.id == wer).for_each(|m| {
        m.plan_abbrechen();
    });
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
    let v = |was: Sache, ware, zahl| vorfall::Vorfall {
        id: 1,
        was,
        stand: vorfall::Stand::Offen,
        mensch: 1,
        zweiter: None,
        name: String::new(),
        ort: [0.; 2],
        bis: 0.,
        ware,
        gebracht: 0,
        zahl,
        punkte: [0; 2],
        wahl: None,
        fassung: 0,
        mal: 0,
    };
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
fn leg_hin(w: &mut Welt, haus: u32, x: Ware, n: u16) {
    let b = w.bauten.iter_mut().find(|b| b.id == haus).unwrap();
    let da = b.lager()[x];
    b.stelle_lager(x, n);
    w.buch.rein[x as usize] += n as i64;
    w.buch.raus[x as usize] += da as i64;
}
/// Gives the word and does what was asked. Whoever has done his part never sees a long face, and the wish comes true within `tage`.
fn wort_halten(was: Anliegen, tage: f64, bereite: impl FnOnce(&mut Welt, u32, u32)) {
    let mut w = dorf();
    // Nobody but the store has anything to give.
    for x in [Ware::Fisch, Ware::Kohl, Ware::Brennholz, Ware::Kohle, Ware::Tuch, Ware::Werkzeug, Ware::Bier] {
        for id in w.bauten.iter().map(|b| b.id).collect::<Vec<_>>() {
            leg_hin(&mut w, id, x, 0);
        }
    }
    for b in w.bauten.iter().filter(|b| b.art == Art::Wohnhaus && b.fertig()).map(|b| b.id).collect::<Vec<_>>() {
        // Three suppers of cabbage and three logs: enough not to stir for more.
        leg_hin(&mut w, b, Ware::Kohl, 3);
        leg_hin(&mut w, b, Ware::Brennholz, 3);
    }
    let (_, haushalt) = bittet(&mut w, was);
    let haus = w.haushalt(haushalt).unwrap().haus.unwrap();
    bereite(&mut w, haushalt, haus);
    let (ab, bis) = (w.zeit, w.bitten[0].bis);
    let mut erfuellt = None;
    while w.zeit < bis + 200. {
        w.schritt();
        if erfuellt.is_none() && w.erfuellt(&w.bitten[0].clone()) {
            erfuellt = Some((w.zeit - ab) / TAG as f64);
        }
        assert_ne!(w.bitten[0].stand, Stand::Gebrochen, "{was:?}: enttäuscht, obwohl alles da war");
    }
    assert_eq!(w.bitten[0].stand, Stand::Gehalten, "{was:?}");
    assert!(erfuellt.is_some_and(|t| t < tage), "{was:?} wurde nach {erfuellt:?} Tagen wahr");
}
fn lager(w: &Welt) -> u32 {
    w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().id
}
#[test]
fn wort_fisch() {
    wort_halten(Anliegen::Speise(Ware::Fisch), 0.3, |w, h, _| {
        w.haushalte.iter_mut().find(|x| x.id == h).unwrap().speisen = vec![Ware::Kohl; 4];
        let l = lager(w);
        leg_hin(w, l, Ware::Fisch, 5);
    });
}
#[test]
fn wort_essen() {
    wort_halten(Anliegen::Essen, 0.5, |w, h, haus| {
        let h = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
        h.stelle_not(2.5, h.kalt());
        leg_hin(w, haus, Ware::Kohl, 1);
        let l = lager(w);
        leg_hin(w, l, Ware::Fisch, 12);
    });
}
#[test]
fn wort_holz() {
    wort_halten(Anliegen::Holz, 0.5, |w, h, _| {
        let h = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
        h.stelle_not(h.hunger(), 1.);
        let l = lager(w);
        leg_hin(w, l, Ware::Brennholz, 20);
    });
}
#[test]
fn wort_tuch() {
    wort_halten(Anliegen::Tuch, 0.7, |w, h, _| {
        // The others are dressed, or they take both bolts first.
        w.haushalte.iter_mut().for_each(|x| x.tuch = if x.id == h { 0. } else { 1. });
        let l = lager(w);
        leg_hin(w, l, Ware::Tuch, 2);
    });
}
/// On an evening like any other, and on one when the whole village dances until late: the promised beer comes first.
#[test]
fn wort_bier() {
    for fest in [false, true] {
        wort_halten(Anliegen::Bier, 1.3, |w, h, _| {
            w.haushalte.iter_mut().find(|x| x.id == h).unwrap().bier = -1.;
            let t = w.stelle_hin(Art::Taverne, [-34., 30.], 0.);
            leg_hin(w, t, Ware::Bier, 8);
            if fest {
                w.feste(regeln::fest::Anlass::Wein);
            }
        });
    }
}
#[test]
fn wort_werkzeug() {
    wort_halten(Anliegen::Werkzeug, 0.7, |w, h, _| {
        let b = w.bauten.iter().find(|b| b.art == Art::Holzfaeller && b.fertig()).unwrap().id;
        w.leute.iter_mut().filter(|m| m.arbeit == Some(b)).for_each(|m| m.arbeit = None);
        w.leute.iter_mut().find(|m| m.haushalt == h && m.tauglich()).unwrap().arbeit = Some(b);
        w.bauten.iter_mut().find(|x| x.id == b).unwrap().stelle_geschirr(0.);
        w.geschichte.gemacht[Ware::Werkzeug as usize] = 1;
        let l = lager(w);
        leg_hin(w, l, Ware::Werkzeug, 2);
    });
}
#[test]
fn wort_wache() {
    wort_halten(Anliegen::Wache, 0.5, |w, _, _| {
        let t = w.stelle_hin(Art::Wachturm, [-34., 30.], 0.);
        let m = w.dorf().find(|m| m.tauglich() && m.arbeit.is_none()).unwrap().id;
        w.befehl(Befehl::Umsetzen { mensch: m, bau: Some(t) }).unwrap();
    });
}
/// The feast is called on the last day and begins when the term is over.
#[test]
fn wort_fest() {
    let mut w = dorf();
    // Today is Midsummer, and nobody calls a second feast on that day.
    while w.tag() < 6 || w.stunde() < 8.5 {
        w.schritt();
    }
    w.bitten.clear();
    bittet(&mut w, Anliegen::Fest);
    leg_hin(&mut w, 1, Ware::Wein, 1);
    w.befehl(Befehl::Fest).unwrap();
    w.bitten[0].bis = w.zeit + 0.05 * TAG as f64;
    while w.zeit < w.bitten[0].bis + 200. {
        w.schritt();
    }
    assert_eq!(w.bitten[0].stand, Stand::Gehalten);
}
/// Two families in the hall, one house: it goes to the one that has the lord's word, not to whoever came first.
#[test]
fn wort_dach() {
    let mut w = dorf();
    let (_, haushalt) = bittet(&mut w, Anliegen::Dach);
    let andere = w.haushalte.iter().find(|h| h.id != haushalt && h.haus.is_some()).unwrap().id;
    let mut leer = vec![];
    for h in w.haushalte.iter_mut().filter(|h| h.id == haushalt || h.id == andere) {
        leer.push(h.haus.take().unwrap());
        h.seit = if h.id == andere { 0 } else { 3 };
    }
    let weg = w.haushalte.iter().filter_map(|h| h.haus).collect::<Vec<_>>();
    w.bauten.retain(|b| b.id != leer[1] && (b.art != Art::Wohnhaus || !b.fertig() || b.id == leer[0] || weg.contains(&b.id)));
    let bis = w.bitten[0].bis;
    while w.zeit < bis {
        w.schritt();
    }
    assert_eq!(w.bitten[0].stand, Stand::Gehalten);
    assert!(w.haushalt(haushalt).unwrap().haus == Some(leer[0]) && w.haushalt(andere).unwrap().haus != Some(leer[0]));
}
/// What one family has just asked for no other comes with, neither the same evening nor the next.
#[test]
fn dieselbe_bitte_kommt_nicht_zweimal_hintereinander() {
    let mut w = dorf();
    let mut s = spieler::Suche::default();
    let mut alle: Vec<Bitte> = vec![];
    while w.tag() < 16 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let neu: Vec<Bitte> = w.bitten.iter().filter(|b| alle.iter().all(|a| a.id != b.id)).cloned().collect();
        alle.extend(neu);
    }
    let sagt: Vec<_> = alle.iter().map(|b| (b.was, b.seit / TAG as f64)).collect();
    assert!(sagt.len() > 3, "{sagt:?}");
    for (i, a) in sagt.iter().enumerate() {
        assert!(sagt[i + 1..].iter().all(|b| b.0 != a.0 || b.1 - a.1 > 1.1), "{a:?} in {sagt:?}");
    }
}
