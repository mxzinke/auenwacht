//! The market pays: nothing goes below its value unasked, sites and empty stomachs come first, and one sees who arrives.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use markt::{Bleibt, Gast};
use regeln::{welt::Was, *};

/// A village on the morning of a day on which a dealer comes, long before anybody drives up. Notches and list are the test's own.
fn dorf(tag: u32) -> Welt {
    let mut w = Welt::neu(3);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    while w.tag() < tag || !w.haendlertag(w.tag()) || w.stunde() < 2. {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    (w.ohne_vorfaelle, w.steuer.von_hand, w.kerben, w.bestellt) = (true, true, [None; WAREN], [0; WAREN]);
    if tag > 7 && !w.bauten.iter().any(|b| b.art == Art::Marktplatz && b.fertig()) {
        w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    }
    w
}
fn hinein(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].einlagern(x, n);
    w.buch.rein[x as usize] += n as i64;
}
const BIER: Ware = Ware::Bier;
/// What each load of beer brought on this day.
fn verkauft(w: &mut Welt) -> Vec<(u16, i32)> {
    let (mut v, mut gelesen) = (vec![], w.gemeldet);
    while w.stunde() < 17. {
        w.schritt();
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            if let Was::Verkauf(BIER, n, t) = m.was {
                v.push((n, t));
            }
        }
        gelesen = w.gemeldet;
    }
    v
}
#[test]
fn nichts_geht_unter_wert_ohne_erlaubnis() {
    // The annual fair, for then somebody comes who wants beer.
    let mut start = dorf(kalender::im_jahre(0, kalender::JAHRMARKT));
    // Nobody has whispered that beer is wanted today.
    start.gesucht = None;
    // This is about the price. Bare hands would leave the beer to a cart until noon, wherever its carter is just then.
    start.bauten.iter_mut().filter(|b| b.art == Art::Karrenschuppen).for_each(|b| b.betrieb = bauen::Betrieb::Steht);
    let tag = |billig: bool, satt: bool| {
        let mut w = start.clone();
        hinein(&mut w, BIER, 80);
        (w.kerben[BIER as usize], w.billig[BIER as usize]) = (Some(4), billig);
        // Those who drive up later have bought nothing yet.
        while w.haendler.len() < w.gaeste(w.tag()).len() {
            w.schritt();
        }
        // Whoever has bought so much elsewhere already that beer brings less than it is worth.
        for i in 0..w.haendler.len() {
            while satt && w.haendler[i].gast.will().contains(&BIER) && w.erloes(&w.haendler[i], BIER) >= BIER.wert() {
                w.haendler[i].gehandelt[BIER as usize] += 1;
            }
            if !satt {
                w.haendler[i].gehandelt[BIER as usize] = 0;
            }
        }
        let v = verkauft(&mut w);
        w.bilanz().unwrap();
        v
    };
    let wert = |v: &[(u16, i32)]| v.iter().all(|&(n, t)| t >= BIER.wert() * n as i32);
    let gut = tag(false, false);
    assert!(!gut.is_empty() && wert(&gut), "{gut:?}");
    assert_eq!(tag(false, true), vec![], "zu billig ist zu billig");
    let billig = tag(true, true);
    assert!(!billig.is_empty() && !wert(&billig) && billig.iter().all(|&(n, t)| 2 * t >= BIER.wert() * n as i32), "{billig:?}");
}
#[test]
fn baustellen_und_hungrige_kommen_vor_dem_haendler() {
    let mut w = dorf(7);
    for b in &mut w.bauten {
        b.abriss_absagen();
    }
    w.kerben[Ware::Bretter as usize] = Some(4);
    w.steuer.knapp = [false; 2];
    let vorher = w.am_bau_fehlt(Ware::Bretter) as u32;
    // However densely the village has grown, there is room further out.
    let ort = (0..1600).map(|k| (k as f32 * 2.4, 14. + 0.05 * k as f32)).map(|(a, r)| [r * a.sin(), r * a.cos()]).find(|&p| w.pruefe(Art::Wohnhaus, p, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. }).unwrap();
    assert_eq!(w.bleibt_hier(Ware::Bretter), Some((Bleibt::Bau, vorher + 6)));
    assert_eq!(w.kerbe_gilt(Ware::Bretter), Some((vorher + 6).max(4)));
    assert_eq!(w.kerbe_gilt(Ware::Fisch), None, "was nicht verkauft wird, hat keine Marke");
    w.kerben[Ware::Fisch as usize] = Some(0);
    w.haushalte.iter_mut().for_each(|h| h.stelle_not(0., h.kalt()));
    assert_eq!(w.kerbe_gilt(Ware::Fisch), Some(0));
    let h = &mut w.haushalte[0];
    h.stelle_not(1., h.kalt());
    assert_eq!(w.bleibt_hier(Ware::Fisch).map(|b| b.0), Some(Bleibt::Hunger));
}
/// He is announced when he drives up, not when his stall has been standing for hours.
#[test]
fn haendler_melden_sich_bei_der_ankunft() {
    let mut w = dorf(7);
    let mut gelesen = w.gemeldet;
    let mut gemeldet = vec![];
    while w.stunde() < 14. {
        w.schritt();
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            if let Was::Haendler(n) = &m.was {
                assert!(!w.haendler.iter().any(|h| h.gast.name() == n && h.da), "{n} steht schon da");
                gemeldet.push(n.clone());
            }
        }
        gelesen = w.gemeldet;
    }
    let da: Vec<_> = w.haendler.iter().filter(|h| h.da).map(|h| h.gast.name().to_string()).collect();
    assert!(!da.is_empty() && da.iter().all(|n| gemeldet.iter().filter(|g| *g == n).count() == 1), "{da:?} gemeldet {gemeldet:?}");
}
/// What is ordered has a price before he comes.
#[test]
fn die_bestellung_hat_eine_summe() {
    let mut w = dorf(7);
    (w.bestellt[Ware::Eisen as usize], w.bestellt[Ware::Werkzeug as usize]) = (3, 2);
    w.bauten.retain(|b| b.art != Art::Marktplatz);
    assert_eq!(w.bestellsumme(Gast::Kraemer), 3 * w.bestellpreis(Ware::Eisen) + 2 * w.bestellpreis(Ware::Werkzeug));
    assert_eq!(w.bestellsumme(Gast::Tuchhaendlerin), 0);
}
/// A place on the square costs every dealer something, out of his own purse and once a visit. Before the gate nobody asks for it.
/// It goes into the till on the square, and in the evening somebody brings that to the castle.
#[test]
fn haendler_zahlen_ihren_platz() {
    let mut w = Welt::neu(3);
    (w.rang, w.ohne_vorfaelle) = (wunsch::Rang::Marktflecken, true);
    w.zeit = (3. + 2. / 24.) * TAG as f64;
    assert_eq!(w.standgeld(), 0, "vor dem Tor fragt keiner");
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    (w.steuer.von_hand, w.kerben) = (true, [None; WAREN]);
    let tag = (3..20).find(|&t| w.gaeste(t).len() == 2).unwrap();
    w.zeit = (tag as f64 + 2. / 24.) * TAG as f64;
    let gaeste = w.gaeste(w.tag()).len() as i32;
    let soll = w.standgeld();
    assert_eq!((gaeste, soll), (2, 3 * markt::STANDGELD));
    let (mut gezahlt, mut gelesen, mut beutel) = (0, w.gemeldet, w.steuer.stand);
    let vorher = w.taler;
    while w.stunde() < 23. {
        let da: i32 = w.haendler.iter().map(|h| h.taler).sum();
        w.schritt();
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            if let Was::Standgeld(n) = m.was {
                assert_eq!(n, soll);
                gezahlt += n;
                let jetzt: i32 = w.haendler.iter().map(|h| h.taler).sum();
                assert!(jetzt <= da - n && w.steuer.stand >= beutel + n * steuer::PFENNIG, "aus seinem Beutel in unsere Kasse");
            }
        }
        (gelesen, beutel) = (w.gemeldet, w.steuer.stand);
    }
    assert_eq!(gezahlt, soll * gaeste);
    assert!(w.steuer.stand == 0 && w.taler >= vorher + gezahlt, "abends liegt es in der Truhe");
    w.zeit = (kalender::im_jahre(0, kalender::JAHRMARKT) as f64 + 0.5) * TAG as f64;
    assert_eq!(w.standgeld(), 2 * soll, "zum Jahrmarkt will jeder her");
}

#[test]
fn eine_stadt_verkauft_mehr_ehe_die_taeler_satt_sind() {
    let mut w = Welt::neu(3);
    let viel = |w: &mut Welt, r| {
        w.rang = r;
        w.uebersaettigt(Ware::Bretter)
    };
    w.absatz[Ware::Bretter as usize] = markt::SATT + 1.;
    assert_eq!(viel(&mut w, wunsch::Rang::Marktflecken), 1);
    assert_eq!(viel(&mut w, wunsch::Rang::Stadt), 0, "in die Stadt kommen sie von weiter her");
    w.absatz[Ware::Bretter as usize] = markt::SATT + markt::RUF + 1.;
    assert_eq!(viel(&mut w, wunsch::Rang::Stadt), 1, "aber auch dort ist einmal genug");
}

/// Cheap things in bulk are worth the way: he thinks in thalers, not in loads.
#[test]
fn von_billigem_nimmt_er_mehr_ehe_der_preis_faellt() {
    let mut w = Welt::neu(3);
    let g = Gast::Salzfuhrmann;
    let [stamm, bretter, bier] = [Ware::Stamm, Ware::Bretter, BIER].map(|x| w.stufe(g, x));
    assert_eq!((stamm, bretter, bier), (12, 8, 4));
    w.zeit = (kalender::im_jahre(0, kalender::JAHRMARKT) as f64 + 0.5) * TAG as f64;
    assert_eq!(w.stufe(g, Ware::Stamm), 24, "am Jahrmarkt doppelt so viel");
}
