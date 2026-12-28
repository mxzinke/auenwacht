//! What thalers are for: a well house, a bell, a market cross, and a fair now and then.
use regeln::vorhaben::Vorhaben;
use regeln::wunsch::Rang;
use regeln::*;

fn dorf(rang: Rang, taler: i32) -> Welt {
    let mut w = Welt::neu(7);
    w.taler = taler;
    w.rang = rang;
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    w
}
fn tage(w: &mut Welt, n: f32) {
    for _ in 0..(n * TAG as f32 * 10.) as usize {
        w.schritt();
    }
}
#[test]
fn volle_truhe_zwei_auf_einmal() {
    let bau = |t: i32| dorf(Rang::Marktflecken, t).vorhaben().iter().filter(|v| matches!(v, Vorhaben::Bau(_))).count();
    assert_eq!((bau(vorhaben::VOLLE_TRUHE - 1), bau(vorhaben::VOLLE_TRUHE)), (1, 2));
    let mut w = dorf(Rang::Marktflecken, vorhaben::VOLLE_TRUHE);
    for art in [Art::Brunnenhaus, Art::Glockenturm] {
        let (ort, dreh) = w.vorhabenplaetze(art)[0];
        w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    }
    assert_eq!(w.bauten.iter().filter(|b| b.art.vorhaben() && !b.fertig()).count(), 2);
}
#[test]
fn hoechstens_drei_und_der_reihe_nach() {
    assert!(dorf(Rang::Weiler, 2000).vorhaben().is_empty(), "am Anfang gibt es andere Sorgen");
    assert_eq!(dorf(Rang::Hofdorf, 2000).vorhaben()[0], Vorhaben::Bau(Art::Brunnenhaus), "wohin mit den ersten Talern?");
    assert!(!dorf(Rang::Hofdorf, 2000).vorhaben().contains(&Vorhaben::Bau(Art::Glockenturm)), "die Glocke braucht ein Dorf");
    let mut w = dorf(Rang::Marktflecken, 2000);
    let mut gesehen = vec![];
    for art in Art::VORHABEN {
        let v = w.vorhaben();
        assert!(v.len() <= 3, "{v:?}");
        assert!(v.contains(&Vorhaben::Bau(art)), "{art:?} fehlt in {v:?}");
        gesehen.push(art);
        let (ort, dreh) = *w.vorhabenplaetze(art).first().expect("ein Platz am Markt");
        let vorher = w.taler;
        w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
        assert_eq!(w.taler, vorher - art.taler());
        assert!(w.befehl(Befehl::Bau { art, ort: [ort[0] + 9., ort[1]], dreh }).is_err(), "nur eins davon");
        assert!(!w.hat(art), "erst muss es gebaut sein");
    }
    assert!(w.vorhaben().iter().all(|v| *v == Vorhaben::Kirchweih));
}
#[test]
fn ohne_taler_kein_meister_und_unberuehrt_gibt_er_sie_zurueck() {
    let mut w = dorf(Rang::Dorf, 50);
    let art = Art::Brunnenhaus;
    let (ort, dreh) = w.vorhabenplaetze(art)[0];
    assert!(matches!(w.befehl(Befehl::Bau { art, ort, dreh }), Err(bauen::Nein::Taler)));
    w.taler = 200;
    w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    let id = w.bauten.iter().find(|b| b.art == art).unwrap().id;
    assert_eq!(w.taler, 200 - art.taler());
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert_eq!(w.taler, 200, "noch kein Stein gesetzt, also alles zurück");
}
/// Every stone of it is carried there, and only then does it do something.
#[test]
fn das_brunnenhaus_wird_getragen_und_gebaut() {
    let mut w = dorf(Rang::Dorf, 400);
    for (x, n) in [(Ware::Stein, 14), (Ware::Stamm, 8), (Ware::Bretter, 12)] {
        w.bauten[0].lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
    let art = Art::Brunnenhaus;
    let (ort, dreh) = w.vorhabenplaetze(art)[0];
    w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    for _ in 0..40 {
        tage(&mut w, 0.1);
        if w.hat(art) {
            break;
        }
    }
    assert!(w.hat(art), "nach vier Tagen steht es nicht: {:?}", w.bauten.iter().find(|b| b.art == art).map(|b| (b.fortschritt, b.verbaut.clone())));
    assert_eq!(w.vorhaben_fertig(), 1);
    w.bilanz().unwrap();
}
#[test]
fn glocke_und_kreuz_aendern_den_markt() {
    let mut w = dorf(Rang::Marktflecken, 0);
    let g = markt::Gast::Kraemer;
    let vorher = w.stufe(g, Ware::Bier);
    w.stelle_hin(Art::Glockenturm, [40., 24.], 0.);
    assert_eq!(w.stufe(g, Ware::Bier), vorher + 2, "zwei Fuhren mehr, ehe der Preis fällt");
    let maerkte = |w: &mut Welt| {
        (0..16)
            .filter(|t| {
                w.zeit = (*t as f64 + 0.5) * TAG as f64;
                w.jahrmarkt()
            })
            .count()
    };
    assert_eq!(maerkte(&mut w), 1);
    w.stelle_hin(Art::Marktkreuz, [40., 34.], 0.);
    assert_eq!(maerkte(&mut w), 2, "zweimal im Jahr Jahrmarkt");
}
/// By hand, at the hours people know: it opens and closes the market every day. Once the church has bells, that is all that is left.
#[test]
fn einer_zieht_am_seil() {
    for kirche in [false, true] {
        let mut w = dorf(Rang::Marktflecken, 0);
        let turm = w.stelle_hin(Art::Glockenturm, [40., 24.], 0.4);
        if kirche {
            w.stelle_hin(Art::Stadtkirche, [-60., 40.], 0.);
        }
        w.zeit = 2. * TAG as f64;
        let mut wann = vec![];
        for _ in 0..(2. * TAG * 10.) as usize {
            w.schritt();
            if w.zieht_am_seil(w.bau(turm).unwrap()).is_some_and(|t| t > 0. && t <= 0.11) {
                let m = w.glockenlaeuter().unwrap();
                assert!(abstand(m.ort, w.bau(turm).unwrap().welt(gelaeut::SEIL)) < 0.5, "{:?} zieht an der Luft", m.ort);
                wann.push((w.tag(), (w.stunde() * 10.).round() / 10.));
            }
        }
        let stunden: &[f32] = if kirche { &[8., 17.] } else { &[8., 12., 17.] };
        let soll: Vec<(u32, f32)> = [2, 3].into_iter().flat_map(|t| stunden.iter().map(move |h| (t, *h))).collect();
        assert!(wann.len() == soll.len() && wann.iter().zip(&soll).all(|(a, b)| a.0 == b.0 && (0. ..0.2).contains(&(a.1 - b.1))), "Kirche {kirche}: {wann:?}");
    }
}
#[test]
fn kirchweih_kostet_taler_und_bringt_ein_fest() {
    let mut w = dorf(Rang::Marktflecken, 500);
    w.stelle_hin(Art::Brunnenhaus, [40., 24.], 0.);
    tage(&mut w, 0.35);
    let (preis, ansehen) = (w.vorhaben_preis(Vorhaben::Kirchweih), w.ansehen());
    let vorher = w.taler;
    w.befehl(Befehl::Kirchweih).unwrap();
    assert_eq!(w.taler, vorher - preis);
    assert_eq!(w.ansehen(), ansehen + 1);
    assert!(w.fest_steht_an());
    assert!(w.befehl(Befehl::Kirchweih).is_err(), "nicht zweimal hintereinander");
    let feste = w.geschichte.feste;
    tage(&mut w, 0.6);
    assert_eq!(w.geschichte.feste, feste + 1, "gefeiert wurde wirklich");
    assert!(!w.vorhaben().contains(&Vorhaben::Kirchweih), "erst muss wieder Ruhe sein");
}
/// Sixty people want new shirts, but the cloth for the cross is spoken for.
#[test]
fn das_tuch_fuers_marktkreuz_wird_kein_hemd() {
    let mut w = dorf(Rang::Marktflecken, 2000);
    let art = Art::Marktkreuz;
    for a in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus] {
        let (ort, dreh) = w.vorhabenplaetze(a)[0];
        w.stelle_hin(a, ort, dreh);
    }
    let (ort, dreh) = w.vorhabenplaetze(art)[0];
    w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    w.bauten[0].lager[Ware::Tuch] += 1;
    w.buch.rein[Ware::Tuch as usize] += 1;
    let (haus, bau) = (w.bauten[1].id, w.bauten.iter().find(|b| b.art == art).unwrap().id);
    assert!(!w.zu_haben(Ware::Tuch, haus), "nicht für die Haushalte");
    assert!(w.zu_haben(Ware::Tuch, bau), "aber für den Bau");
    w.bauten[0].lager[Ware::Tuch] += 1;
    w.buch.rein[Ware::Tuch as usize] += 1;
    assert!(w.zu_haben(Ware::Tuch, haus), "was übrig ist, darf ins Hemd");
}
/// Half the price is an idea, the whole price is news, and neither is said twice.
#[test]
fn was_bezahlbar_ist_wird_einmal_gesagt() {
    use regeln::welt::Was;
    let mut w = dorf(Rang::Dorf, Art::Brunnenhaus.taler() / 2);
    w.ohne_vorfaelle = true;
    w.zeit = 7.5 / 24. * TAG as f64;
    let hoere = |w: &mut Welt, taler: i32, n: f32| {
        let mut v = vec![];
        let mut alt = w.gemeldet;
        for _ in 0..(n * TAG as f32 * 10.) as usize {
            w.taler = taler;
            w.schritt();
            let neu = (w.gemeldet - alt) as usize;
            alt = w.gemeldet;
            v.extend(w.meldungen.iter().rev().take(neu).filter_map(|m| match m.was {
                Was::Vorhaben(a) => Some((a, false)),
                Was::Bezahlbar(a) => Some((a, true)),
                _ => None,
            }));
        }
        v
    };
    let preis = Art::Brunnenhaus.taler();
    assert_eq!(hoere(&mut w, preis / 2, 0.3), [(Art::Brunnenhaus, false)]);
    assert_eq!(hoere(&mut w, preis, 0.3), [(Art::Brunnenhaus, true)]);
    assert!(hoere(&mut w, preis + 5, 1.5).is_empty(), "er drängelt");
    // The guards' pay is not for spending: with it still to come the purse is not up to it.
    let mut w = dorf(Rang::Marktflecken, preis);
    w.ohne_vorfaelle = true;
    w.zeit = 7.5 / 24. * TAG as f64;
    w.kasse.ab = 1;
    assert!(w.unterhalt() > 0);
    assert_eq!(hoere(&mut w, preis, 0.3), [(Art::Brunnenhaus, false)]);
    let rest = w.unterhalt() + w.sold_gesamt();
    assert_eq!(hoere(&mut w, preis + rest, 0.2), [(Art::Brunnenhaus, true)]);
}

/// On the eve of pay day all of it stays, before the market only half: the dealers bring the rest.
#[test]
fn vor_dem_markt_reicht_der_halbe_lohn() {
    let mut w = dorf(Rang::Marktflecken, 0);
    w.kasse.ab = 1;
    let soll = w.unterhalt() + w.sold_gesamt();
    assert!(soll > 1);
    for (tag, bleibt) in [(1, soll / 2), (2, soll / 2), (3, soll), (4, soll)] {
        w.zeit = (tag as f64 + 0.3) * TAG as f64;
        assert_eq!(w.eiserne_taler(), bleibt, "Tag {tag}, Zahltag in {}", w.zahltag_in());
    }
}
