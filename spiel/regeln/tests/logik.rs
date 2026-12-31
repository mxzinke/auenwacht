//! What a stranger found odd when looking over the village. Each of these once went wrong.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    markt::Gast,
    welt::Was,
    wunsch::{Anliegen, Bitte, Rang, Stand},
    *,
};

/// Plays until this day and hour.
fn bis(w: &mut Welt, tag: u32, stunde: f32, spielt: bool) {
    let mut s = spieler::Suche::default();
    let ziel = (tag as f64 + stunde as f64 / 24.) * TAG as f64;
    while w.zeit < ziel {
        w.schritt();
        if spielt && w.takt % 100 == 0 {
            spieler::regiere(w, &mut s);
        }
    }
}
fn essen(w: &Welt) -> u32 {
    Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum()
}
/// Carries every bite from the houses into the castle.
fn regale_leeren(w: &mut Welt) {
    let haeuser: Vec<usize> = (1..w.bauten.len()).filter(|&i| w.bauten[i].art == Art::Wohnhaus).collect();
    for i in haeuser {
        for x in Ware::ESSEN {
            let n = w.bauten[i].nimm_hoechstens(x, u16::MAX);
            w.bauten[0].einlagern(x, n);
        }
    }
}
#[test]
fn neben_vollem_lager_hungert_niemand() {
    let mut w = Welt::neu(1);
    bis(&mut w, 4, 17.95, true);
    regale_leeren(&mut w);
    let weg = |w: &Welt| Ware::ESSEN.iter().map(|&x| w.buch.raus[x as usize]).sum::<i64>();
    let gegessen = weg(&w);
    // A family that has just come home for the first time has eaten on the way.
    let (vorher, haeuser) = (essen(&w), w.haushalte.iter().filter(|h| h.haus.is_some()).count() - 1);
    assert!(haeuser >= 4 && vorher > 16, "{haeuser} Haushalte, {vorher} Essen");
    bis(&mut w, 4, 23.005, false);
    assert!(w.haushalte.iter().all(|h| h.hunger() == 0.), "{:?}", w.haushalte.iter().map(|h| h.hunger()).collect::<Vec<_>>());
    // Everybody had something on the table, and it came from the store.
    let gegessen = weg(&w) - gegessen;
    // Who had a late dinner leaves supper out.
    assert!(gegessen * 4 >= haeuser as i64 * 3 && essen(&w) < vorher, "{gegessen} gegessen, {} nach {vorher}", essen(&w));
    w.bilanz().unwrap();
}
#[test]
fn wer_umzieht_nimmt_das_abendessen_mit() {
    let mut w = Welt::neu(1);
    bis(&mut w, 4, 13., true);
    regale_leeren(&mut w);
    let (h, haus) = w.haushalte.iter().find_map(|h| Some((h.id, h.haus?))).unwrap();
    // Everybody there has work, so nobody would go for food of their own accord.
    let arbeit = w.bauten.iter().find(|b| b.art == Art::Saege).map(|b| b.id);
    for m in w.leute.iter_mut().filter(|m| m.haushalt == h && m.arbeit.is_none()) {
        m.arbeit = arbeit;
    }
    w.haushalte.iter_mut().find(|x| x.id == h).unwrap().haus = None;
    bis(&mut w, 4, 13.05, false);
    assert_eq!(w.haushalt(h).unwrap().haus, Some(haus));
    // Firewood may go first where the hearth is cold as well. Supper is on its way right after: one trip for wood, the next for fish.
    let mut kommt = false;
    while w.stunde() < 15. && !kommt {
        w.schritt();
        kommt = Ware::ESSEN.iter().any(|&x| w.kommt(haus, x) > 0);
    }
    assert!(kommt, "Niemand trägt etwas hinüber");
    w.bilanz().unwrap();
}
#[test]
fn kinder_allein_essen_in_der_burg() {
    let mut w = Welt::neu(7);
    bis(&mut w, 0, 10., false);
    w.leute.retain(|m| m.wer == Wer::Kind || m.traegt().is_some());
    // Nobody fishes any more: what they need is there from the start.
    w.bauten[0].einlagern(Ware::Kohl, 60);
    w.buch.rein[Ware::Kohl as usize] += 60;
    let kinder = w.dorf().filter(|m| m.wer == Wer::Kind).count();
    bis(&mut w, 6, 21., false);
    assert!(w.haushalte.iter().all(|h| h.hunger() == 0.));
    assert!(w.dorf().filter(|m| m.wer == Wer::Kind).count() >= kinder);
    w.bilanz().unwrap();
}
#[test]
fn rodungsholz_bleibt_auf_dem_bauplatz() {
    let mut w = Welt::neu(7);
    bis(&mut w, 0, 9., false);
    // Deep in the own wood, where most trees stand.
    let baeume = |w: &Welt, o: Ort| w.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, o) < 3.).count();
    let platz = (0..6400).map(|k| [(k % 80) as f32 - 40., (k / 80) as f32 - 40.]).filter(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).max_by_key(|&o| baeume(&w, o)).unwrap();
    assert!(baeume(&w, platz) >= 3, "nur {} Bäume", baeume(&w, platz));
    w.befehl(Befehl::Bau { art: Art::Forsthuette, ort: platz, dreh: 0. }).unwrap();
    let id = w.bauten.last().unwrap().id;
    assert_eq!(w.lage(id), Lage::Roden);
    let mut holz = 0;
    while !w.bau(id).unwrap().fertig() && w.tag() < 2 {
        let vorher = (w.geschichte.gemacht[Ware::Stamm as usize], w.bau(id).unwrap().lager()[Ware::Stamm]);
        w.schritt();
        let b = w.bau(id).unwrap();
        // Felled in this very tenth of a second, and there it lies.
        holz += (w.geschichte.gemacht[Ware::Stamm as usize] > vorher.0) as u32 * b.lager()[Ware::Stamm].saturating_sub(vorher.1) as u32;
    }
    assert!(w.tag() == 0, "erst an Tag {} um {:.1} fertig", w.tag() + 1, w.stunde());
    assert!(holz > 0, "kein Stamm blieb liegen");
    w.bilanz().unwrap();
}
/// First somebody falls ill, then the suitcase, and death never without a day to act in between.
#[test]
fn wer_gehen_kann_geht_vorher() {
    let mut w = Welt::neu(7);
    let (mut krank, mut packt, mut koffer, mut weg, mut tot) = (None, None, vec![], 0, None);
    let mut gelesen = w.gemeldet;
    while w.tag() < 9 {
        w.schritt();
        for i in 0..w.bauten.len() {
            for x in [Ware::Fisch, Ware::Brot, Ware::Kohl, Ware::Salzfisch] {
                let n = w.bauten[i].nimm_hoechstens(x, u16::MAX);
                w.buch.raus[x as usize] += n as i64;
            }
        }
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            let tag = (m.zeit / TAG as f64) as u32;
            match m.was {
                Was::Krank(_) => _ = krank.get_or_insert(m.zeit),
                Was::Koffer(_) => {
                    packt.get_or_insert(m.zeit);
                    koffer.push(tag)
                }
                Was::Wegzug(_) => weg += 1,
                Was::Tot(..) => _ = tot.get_or_insert(m.zeit),
                _ => {}
            }
        }
        gelesen = w.gemeldet;
    }
    println!("krank {krank:?}, Koffer {koffer:?}, weg {weg}, tot {tot:?}, übrig {}", w.dorf().filter(|m| m.tot().is_none()).count());
    assert!(krank.unwrap() < packt.unwrap(), "krank {krank:?}, gepackt {packt:?}");
    assert!(weg >= 2 && koffer.iter().filter(|t| **t == koffer[0]).count() >= 2, "nur {weg} gingen, Koffer {koffer:?}");
    // The first grave comes a full day after the first in bed, and after the first suitcase.
    assert!(tot.is_some_and(|t| t >= krank.unwrap() + TAG as f64 && t > packt.unwrap()), "krank {krank:?}, gepackt {packt:?}, tot {tot:?}");
}
#[test]
fn im_kreis_handeln_bringt_nichts() {
    let mut w = Welt::neu(3);
    let gaeste = [Gast::Kraemer, Gast::Salzfuhrmann, Gast::Tuchhaendlerin, Gast::Kornhaendler];
    let stand = |id: u32, gast: Gast| markt::Haendler {
        id,
        gast,
        wagen: Vorrat::von(gast.bringt()),
        taler: 100,
        gehandelt: [0; WAREN],
        platz: [0.; 2],
        blick: [0., 1.],
        da: true,
        geschlafen: false,
        ausgeruht: false,
        umsatz: 0,
        gefragt: false,
        auftrag: [0; WAREN],
        gesehen: true,
    };
    w.haendler = gaeste.iter().enumerate().map(|(k, &g)| stand(9000 + k as u32, g)).collect();
    for tag in 0..16 {
        w.zeit = (tag as f64 + 0.5) * TAG as f64;
        for g in gaeste {
            for &x in g.will() {
                w.gesucht = Some((g, x, tag));
                let h = w.haendler.iter().find(|h| h.gast == g).unwrap();
                let billig = w.haendler.iter().filter(|v| v.wagen[x] > 0).map(|v| w.kaufpreis(v, x)).min().unwrap_or(i32::MAX);
                assert!(w.erloes(h, x) < billig, "Tag {tag}: {} zahlt {} für {}, es kostet {billig}", g.name(), w.erloes(h, x), x.name());
            }
        }
    }
}
#[test]
fn zum_markt_stehen_die_haendler_da() {
    for saat in [2, 5] {
        let mut w = Welt::neu(saat);
        bis(&mut w, 7, 0., true);
        while !w.haendlertag(w.tag()) {
            let morgen = w.tag() + 1;
            bis(&mut w, morgen, 0., true);
        }
        let mut gemeldet: Vec<(u32, f64)> = vec![];
        while w.stunde() < 9.7 {
            let vorher = w.gemeldet;
            w.schritt();
            // Whoever is announced drives up before one's eyes and opens soon.
            for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
                if let Was::Haendler(n) = &m.was {
                    let h = w.haendler.iter().find(|h| h.gast.name() == n).unwrap();
                    assert!(abstand(m.ort, h.platz) < 46., "{n} ist noch weit weg");
                    gemeldet.push((h.id, w.zeit));
                }
            }
            gemeldet.retain(|(id, wann)| {
                assert!(w.her(*wann) < 110., "seit {:.0} s gemeldet und noch kein Stand", w.her(*wann));
                !w.haendler.iter().any(|h| h.id == *id && h.da)
            });
        }
        assert!(!w.haendler.is_empty() && w.haendler.iter().all(|h| h.da), "Saat {saat}: um {:.1} fehlt noch wer", w.stunde());
    }
}
#[test]
fn frisches_haelt_bis_zur_zweiten_nacht() {
    let mut w = Welt::neu(6);
    bis(&mut w, 0, 23.9, false);
    let burg = |w: &Welt| w.bauten[0].lager()[Ware::Fisch];
    let alt = burg(&w);
    w.bauten[0].einlagern(Ware::Fisch, 30);
    w.buch.rein[Ware::Fisch as usize] += 30;
    bis(&mut w, 1, 0.1, false);
    assert!(burg(&w) >= 30, "von {} sind noch {} da", alt + 30, burg(&w));
    bis(&mut w, 1, 23.9, false);
    let abends = burg(&w);
    bis(&mut w, 2, 0.1, false);
    assert!(abends > 6 && burg(&w) < abends, "nach zwei Nächten noch {} von {abends}", burg(&w));
    w.bilanz().unwrap();
}
/// Whoever lets a wish lie has not broken his word: it is over, and nobody bears a grudge.
#[test]
fn schweigen_nimmt_niemand_uebel() {
    let mut w = Welt::neu(6);
    bis(&mut w, 1, 17.9, false);
    let m = w.dorf().next().unwrap().clone();
    w.bitten.push(Bitte {
        id: 77777,
        mensch: m.id,
        haushalt: m.haushalt,
        name: m.name,
        was: Anliegen::Fest,
        stand: Stand::Offen,
        bis: w.zeit - 0.8 * TAG as f64,
        lohn: 0,
        dank: false,
        trotz: 0.,
        mal: 0,
        besorgt: false,
        seit: 0.,
        still: false,
    });
    bis(&mut w, 1, 18.05, false);
    assert!(w.bitten.iter().any(|b| b.id == 77777 && b.stand == Stand::Vorbei));
    assert_eq!(w.haushalt(m.haushalt).unwrap().abgewiesen(), 0.);
}
#[test]
fn unsinn_wird_abgelehnt() {
    let mut w = Welt::neu(1);
    bis(&mut w, 2, 12., true);
    let vorher = w.speichern();
    let (nan, mensch) = ([f32::NAN, 3.], w.dorf().find(|m| m.tauglich()).unwrap().id);
    let art = Art::Wohnhaus;
    for b in [
        Befehl::Zug { punkte: vec![[0., 0.], nan, [20., 20.]], zu: true },
        Befehl::Zug { punkte: vec![[f32::INFINITY, 0.], [20., 20.]], zu: false },
        Befehl::Bau { art, ort: nan, dreh: 0. },
        Befehl::Bau { art, ort: [20., 20.], dreh: f32::NAN },
        Befehl::Reihe { art: Art::Weg, punkte: vec![nan, [1., 1.]] },
        Befehl::Strasse { zuege: vec![vec![nan, [1., 1.]]], decke: Decke::Kies },
        Befehl::Rueckbau(vec![nan, nan]),
        Befehl::Revier(w.bauten[0].id, nan),
        Befehl::Wache(vec![mensch], Some(nan)),
        Befehl::Umsetzen { mensch, bau: Some(999_999) },
        Befehl::Umsetzen { mensch: 999_999, bau: None },
        Befehl::Abriss(999_999),
        Befehl::Betrieb(999_999, bauen::Betrieb::Steht),
        Befehl::Zuerst(999_999),
        Befehl::Versprich(999_999),
        Befehl::Schuerfen(999_999),
        Befehl::Gebiet(999_999),
    ] {
        let wort = format!("{b:?}");
        assert!(w.befehl(b).is_err(), "{wort} ging durch");
    }
    assert!(w.speichern() == vorher, "Ein abgelehnter Befehl hat etwas verändert");
}
/// With wagons on the road, stalls up and paths worn since the map was drawn.
#[test]
fn laden_aendert_den_verlauf_nicht() {
    std::thread::scope(|s| {
        for (saat, tag, stunde) in [(1, 7, 9.31), (4, 5, 14.77)] {
            s.spawn(move || {
                let mut a = Welt::neu(saat);
                bis(&mut a, tag, stunde, true);
                for _ in 0..7 {
                    a.schritt();
                }
                let mut b = Welt::laden(&a.speichern()).unwrap();
                for k in 0..9000 {
                    a.schritt();
                    b.schritt();
                    assert!(k % 300 != 0 || a.speichern() == b.speichern(), "Saat {saat}: nach {k} Schritten anders");
                }
            });
        }
    });
}
#[test]
fn neue_familien_kommen_mit_dem_markt() {
    let (mut klein, mut gross) = (0, 0);
    for saat in [1, 2] {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let (mut tag, mut heute) = (0, 0);
        while w.tag() < 16 {
            let (vorher, rang) = (w.gemeldet, w.rang);
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            for _ in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize).filter(|m| matches!(m.was, Was::Zuzug(..))) {
                if rang >= Rang::Dorf {
                    gross += 1;
                    heute = if tag == w.tag() { heute + 1 } else { 1 };
                    tag = w.tag();
                    // The crowd comes along with a wagon, or at the end of a span in which there was none.
                    assert!(heute == 1 || w.fremder_markt() || w.tag() % markt::SPANNE == markt::SPANNE - 1, "Saat {saat}: {heute} Familien an Tag {}", w.tag() + 1);
                } else {
                    klein += 1;
                }
            }
        }
    }
    assert!(klein > 3 && gross > 1, "{klein} vorher, {gross} nachher");
}

/// Both work far out, the store is full of wood: nobody freezes for want of a free hand.
#[test]
fn neben_vollem_holzlager_friert_niemand() {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    let winter = kalender::im_jahre(0, kalender::WINTER) as f64;
    w.zeit = (winter + 7. / 24.) * TAG as f64;
    let haus = w.stelle_hin(Art::Wohnhaus, [-22., 12.], 0.);
    let h = w.haushalte[0].id;
    w.haushalte[0].haus = Some(haus);
    let bruch = w.stelle_hin(Art::Steinbruch, [42., 12.], 0.);
    w.befehl(Befehl::Betrieb(bruch, bauen::Betrieb::Immer)).unwrap();
    for m in w.leute.iter_mut().filter(|m| m.haushalt == h && m.wer != Wer::Kind) {
        m.arbeit = Some(bruch);
    }
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().id;
    for (x, n) in [(Ware::Brennholz, 60), (Ware::Fisch, 60)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    let ofen = |w: &Welt| w.haushalt(h).unwrap().glut() + w.bau(haus).unwrap().lager().waerme() as f32;
    while w.zeit < (winter + 8.5 / 24.) * TAG as f64 {
        w.schritt();
    }
    let da = w.bau_mut(haus).unwrap().nimm_hoechstens(Ware::Brennholz, u16::MAX);
    w.buch.raus[Ware::Brennholz as usize] += da as i64;
    w.haushalte[0].feuer_loeschen();
    while w.zeit < (winter + 14. / 24.) * TAG as f64 && ofen(&w) == 0. {
        w.schritt();
    }
    assert!(ofen(&w) > 0., "um {:.1} Uhr noch kein Holz im Haus, im Dorf {}", w.stunde(), w.bestand(Ware::Brennholz));
}

#[test]
fn kalender_und_sonne_gehen_gleich() {
    let mut w = Welt::neu(1);
    assert_eq!(TAG, 18. * 60.);
    for tag in 0..32 {
        let (mut nacht, mut ganz) = (0., 0.);
        for minute in 0..24 * 60 {
            w.zeit = (tag as f64 + (minute as f64 + 0.5) / 1440.) * TAG as f64;
            // Minutes in front of the screen, not in the village.
            let echt = TAG as f64 / 1440. / w.uhrgang() / 60.;
            ganz += echt;
            nacht += if w.nacht() { echt } else { 0. };
        }
        assert_eq!((w.tag(), w.jahreszeit(), w.jahr()), (tag, kalender::jahreszeit(tag), kalender::jahr(tag)));
        assert!((ganz - 18.).abs() < 0.05 && (nacht - 2.).abs() < 0.05, "Tag {tag}: {nacht} von {ganz} Minuten Nacht");
    }
}
