//! What a raid costs, where the loot goes, and how one gets it back.
use regeln::leute::Rolle;
use regeln::welt::Was;
use regeln::*;

/// A village of a few days with a store full of tools and a smithy, robbers on their way from their fire in the wood.
fn nacht(saat: u64, wachen: usize, koepfe: u16) -> (Welt, u32) {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    let lager = w.stelle_hin(Art::Lager, [25., 22.], 0.);
    for x in [Ware::Werkzeug, Ware::Brot, Ware::Wolle] {
        w.bau_mut(lager).unwrap().einlagern(x, 18);
        w.buch.rein[x as usize] += 18;
    }
    let s = w.stelle_hin(Art::Schmiede, [27., -6.], 0.);
    w.bau_mut(s).unwrap().stelle_lager(Ware::Bretter, 6);
    w.buch.rein[Ware::Bretter as usize] += 6;
    if wachen > 0 {
        let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
        w.bau_mut(t).unwrap().stelle_lager(Ware::Waffen, 2 * wachen as u16);
        w.buch.rein[Ware::Waffen as usize] += 2 * wachen as i64;
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).take(wachen).collect();
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(t), true));
    }
    while w.stunde() < 21.8 {
        w.schritt();
    }
    (w.taler, w.geschichte.ueberfaelle) = (200, 4);
    let start = w.versteck();
    w.ueberfall(start, koepfe);
    let id = w.banden.last().unwrap().id;
    (w, id)
}
fn bis(w: &mut Welt, stunden: f32, mut f: impl FnMut(&Welt) -> bool) -> bool {
    let ende = w.zeit + (stunden / 24. * TAG) as f64;
    for k in 0u32.. {
        if w.zeit >= ende {
            break;
        }
        w.schritt();
        if k % 600 == 0 {
            w.bilanz().unwrap();
        }
        if f(w) {
            return true;
        }
    }
    false
}
fn bande(w: &Welt, id: u32) -> Option<&kampf::Bande> {
    w.banden.iter().find(|b| b.id == id)
}

/// They carry it to their fire, sit there all day, and only in the evening it is gone for good.
#[test]
fn die_beute_liegt_bis_zum_abend_im_wald() {
    for saat in 0..3 {
        let (mut w, id) = nacht(saat, 0, 6);
        let vorher = w.bestand(Ware::Werkzeug);
        let start = bande(&w, id).unwrap().start;
        assert!(w.bauten.iter().filter(|b| b.art != Art::Weg).all(|b| abstand(b.ort, start) > 30.), "Saat {saat}: Feuer im Vorgarten");
        assert!(bis(&mut w, 10.5, |w| bande(w, id).is_some_and(|b| b.gemeldet)), "Saat {saat}: keine Spur am Morgen");
        let b = bande(&w, id).unwrap().clone();
        println!("Saat {saat}: {} Lasten, {} Stück, {} Taler, Brand {:?}, Beulen {}", b.beute, b.hort.summe(), b.truhe, b.brand, b.beulen);
        assert!(b.rast && b.beute >= 5 && b.truhe >= 30 && b.truhe <= 60);
        assert!(w.bestand(Ware::Werkzeug) >= vorher / 3 - 3, "sie haben alles genommen");
        assert!(w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id)).all(|m| abstand(m.ort, start) < 14.));
        let taler = w.taler;
        assert!(bis(&mut w, 20., |w| bande(w, id).is_none()), "Saat {saat}: sie gehen nicht");
        assert!(w.stunde() > 18. || w.stunde() < 4.);
        assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Verloren(n, t) if n > 0 && t == b.truhe)));
        assert!(w.taler <= taler + 20);
        w.bilanz().unwrap();
    }
}

/// What one puts down lies where his hands were, stays there until somebody shoulders it, and nobody walks through the fire beside it.
#[test]
fn jeder_haufen_bleibt_wo_er_liegt() {
    for saat in 0..6 {
        let (mut w, id) = nacht(saat, 0, 6);
        let mut lag: Vec<(Ware, Ort, u16)> = vec![];
        let (mut meiste, mut gehoben) = (0, 0);
        let weg = bis(&mut w, 26., |w| {
            let Some(b) = bande(w, id) else { return true };
            let liegt = w.hortlage(b);
            let da = |o: Ort, r: f32| w.leute.iter().any(|m| m.rolle == Rolle::Raeuber(id) && abstand(m.ort, o) < r);
            for h in liegt.iter().filter(|h| !lag.iter().any(|x| x.0 == h.0 && abstand(x.1, h.1) < 0.01)) {
                assert!(da(h.1, 0.7), "Saat {saat}: {:?} liegt auf einmal bei {:?}", h.0, h.1);
            }
            for (i, a) in liegt.iter().enumerate() {
                assert!(liegt[..i].iter().all(|x| abstand(x.1, a.1) > 0.4), "Saat {saat}: zwei Haufen an einem Platz");
            }
            let hebt = w.leute.iter().filter(|m| m.haltung == Haltung::Heben && w.schultert(m).is_some());
            for m in hebt {
                gehoben += 1;
                assert!(abstand(w.schultert(m).unwrap().1, m.ort) < 0.8, "Saat {saat}: {} steht {:?} und hebt {:?}, {}", m.name, m.ort, w.schultert(m), m.seit);
            }
            meiste = meiste.max(liegt.len());
            lag = liegt;
            let brennt = w.leute.iter().find(|m| b.rast && m.rolle == Rolle::Raeuber(id) && abstand(m.ort, b.start) < 0.45).map(|m| (m.ort, m.haltung, m.plan().clone(), m.pfad()));
            assert!(brennt.is_none(), "Saat {saat}: einer steht im Feuer bei {:?}, {brennt:?}", b.start);
            false
        });
        assert!(weg && meiste >= 4 && gehoben > 0, "Saat {saat}: {meiste} Haufen, {gehoben} mal gehoben");
    }
}

/// In and out of a tent leads straight down its middle: beside it the cloth is lower than a man.
#[test]
fn niemand_streift_die_zeltwand() {
    use regeln::kampf::{ZELTE, ZELTKREIS};
    let mut w = Welt::neu(0);
    w.ohne_vorfaelle = true;
    let mut schlief = 0;
    while w.tag() < 4 {
        w.rang = wunsch::Rang::Dorf;
        w.schritt();
        for b in w.banden.iter().filter(|b| b.lager.is_some()) {
            for m in w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b.id) && m.gegner.is_none() && b.im_zelt(m.ort)) {
                schlief += (m.haltung == Haltung::Liegen) as u32;
                let [x, y] = [m.ort[0] - b.start[0], m.ort[1] - b.start[1]];
                let mitte = ZELTE.iter().any(|z| (x * z.cos() - y * z.sin()).abs() < 0.2 && x * z.sin() + y * z.cos() > 0.);
                let davor = x.hypot(y) < ZELTKREIS - 1.;
                assert!(mitte || davor, "{} streift das Tuch bei {:?}, Feuer {:?}, {:?}", m.name, m.ort, b.start, m.plan());
            }
        }
        if schlief > 5000 {
            return;
        }
    }
    panic!("nur {schlief} mal schlief dort einer");
}

/// With spears one goes there in the morning; what lies there is carried home again.
#[test]
fn am_morgen_holt_man_sie_zurueck() {
    let mut gut = 0;
    for saat in 0..4 {
        let (mut w, id) = nacht(saat, 0, 5);
        assert!(bis(&mut w, 10.5, |w| bande(w, id).is_some_and(|b| b.gemeldet)));
        let b = bande(&w, id).unwrap().clone();
        let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
        w.bau_mut(t).unwrap().stelle_lager(Ware::Waffen, 8);
        w.buch.rein[Ware::Waffen as usize] += 8;
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).take(4).collect();
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(t), true));
        w.schritt();
        w.befehl(Befehl::Nachsetzen(id, false)).unwrap();
        assert!(w.befehl(Befehl::Nachsetzen(id, false)).is_err(), "zweimal geschickt");
        // They wait for each other before they go in.
        let mut nah = 0;
        bis(&mut w, 8., |w| {
            if let Some(x) = bande(w, id).filter(|b| b.angriff && nah == 0) {
                nah = w.dorf().filter(|m| m.posten.is_some() && abstand(m.ort, x.treff) < 6.5).count();
            }
            bande(w, id).is_none_or(|x| !x.verfolgt)
        });
        assert!(nah == 4, "Saat {saat}: nur {nah} am Treffpunkt");
        if !w.meldungen.iter().any(|m| matches!(m.was, Was::Zurueck(..))) {
            continue;
        }
        gut += 1;
        let taler = w.taler;
        assert!(bis(&mut w, 30., |w| w.dinge.iter().all(|d| abstand(d.ort, b.start) > 15.) && w.beutel.is_empty()), "Saat {saat}: die Beute liegt noch da");
        assert!(w.taler >= taler + b.truhe);
        assert!(w.dorf().all(|m| m.miliz == 0 && m.posten.is_none()));
        w.bilanz().unwrap();
    }
    assert!(gut >= 3, "nur {gut} von 4 Mal zurückgeholt");
}

/// Fire on a roof: buckets, a hole, boards, and the smith is back at work.
#[test]
fn es_brennt_und_wird_geflickt() {
    let mut n = 0;
    for saat in 0..4 {
        let (mut w, id) = nacht(saat, 0, 6);
        let mut brennt = None;
        bis(&mut w, 7., |w| {
            brennt = w.bauten.iter().find(|b| b.brand() > 0.).map(|b| b.id);
            brennt.is_some()
        });
        let Some(haus) = brennt else { continue };
        n += 1;
        assert_eq!(w.lage(haus), Lage::Kaputt);
        assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Brand(_))));
        let mut eimer = 0;
        assert!(bis(&mut w, 8., |w| {
            eimer = eimer.max(w.dorf().filter(|m| m.haltung == Haltung::Giessen && w.bau(haus).is_some_and(|b| abstand(b.ort, m.ort) < 12.)).count());
            w.bau(haus).unwrap().brand() <= 0.
        }));
        let schaden = w.bau(haus).unwrap().schaden();
        println!("Saat {saat}: gelöscht mit {eimer} zugleich, Schaden {schaden:.2}");
        assert!(eimer >= 1 && schaden < 0.85, "Saat {saat}: niemand löscht");
        assert!(bis(&mut w, 36., |w| w.bau(haus).unwrap().heil()), "Saat {saat}: nicht geflickt");
        assert!(w.dorf().all(|m| !m.guss()), "die Eimer sind noch unterwegs");
        assert!(bande(&w, id).is_none_or(|b| b.brand.len() + b.gestoert.len() <= 3));
        w.bilanz().unwrap();
    }
    assert!(n >= 3, "nur {n} Mal Feuer");
}
/// Whoever carries water does not throw it away because a robber passes at some distance: the roof is put out.
#[test]
fn der_eimer_kommt_an() {
    let mut aus = 0;
    for saat in 0..6 {
        let (mut w, id) = nacht(saat, 0, 6);
        w.schritt();
        let Some(k) = w.bauten.iter().position(|b| b.fertig() && b.art.plan().haende > 0) else { continue };
        let b = &mut w.bauten[k];
        b.stelle_brand(0.25, b.schaden());
        let haus = w.bauten[k].id;
        let _ = id;
        bis(&mut w, 3., |w| w.bau(haus).is_none_or(|b| b.brand() <= 0.));
        aus += w.bau(haus).is_some_and(|b| b.brand() <= 0. && b.schaden() < 0.85) as u32;
    }
    assert!(aus >= 4, "nur {aus} von 6 Häusern gelöscht");
}
/// The hunt that sets out before six is still on after six.
#[test]
fn um_sechs_geht_keiner_heim() {
    let mut n = 0;
    for saat in 0..6 {
        let (mut w, id) = nacht(saat, 0, 6);
        if !bis(&mut w, 9., |w| bande(w, id).is_some_and(|b| b.rast && b.gemeldet)) {
            continue;
        }
        // Back to a time before six, as after a short night.
        if w.stunde() > 5.8 || w.befehl(Befehl::Nachsetzen(id, true)).is_err() {
            continue;
        }
        n += 1;
        let vorher = w.dorf().filter(|m| m.miliz > 0).count();
        while w.stunde() < 6.05 {
            w.schritt();
        }
        assert!(bande(&w, id).is_none_or(|b| b.verfolgt || b.verjagt), "Tal {saat}: die Jagd ist um sechs aus");
        assert!(bande(&w, id).is_none() || w.dorf().filter(|m| m.miliz > 0).count() * 2 >= vorher, "Tal {saat}: sie gehen heim");
    }
    assert!(n > 0, "in keinem Tal brachen sie vor sechs auf");
}
/// The first time they only try their luck: two with forks, and they turn round. Nobody is hurt.
#[test]
fn vor_zwei_gabeln_kehren_sie_um() {
    let mut um = 0;
    for saat in 0..6 {
        let (mut w, id) = nacht(saat, 0, 3);
        w.geschichte.ueberfaelle = 0;
        let morgen = w.tag() + 2;
        for m in w.leute.iter_mut().filter(|m| m.rolle == Rolle::Dorf && m.wer != Wer::Kind).take(4) {
            m.miliz = morgen;
        }
        if !w.schont() {
            continue;
        }
        let mut sah = false;
        bis(&mut w, 8., |w| {
            sah |= bande(w, id).is_some_and(|b| b.umgekehrt);
            bande(w, id).is_none()
        });
        um += sah as u32;
        assert!(!sah || w.dorf().all(|m| m.wund() == 0 && m.tot().is_none()), "Tal {saat}: es gab Verletzte");
    }
    assert!(um >= 3, "nur in {um} Tälern kehrten sie um");
}
/// What lies at their fire is missing, even if another band went home with nothing; and by day it was no night.
#[test]
fn die_bilanz_zaehlt_was_im_wald_liegt() {
    let bilanz = |w: &Welt| w.meldungen.iter().rev().find_map(|m| if let Was::Bilanz { am_tag, im_wald, .. } = m.was { Some((am_tag, im_wald)) } else { None });
    let (mut w, id) = nacht(2, 0, 6);
    assert!(bis(&mut w, 9., |w| bande(w, id).is_some_and(|b| b.rast)), "sie holen nichts");
    let b = bande(&w, id).unwrap();
    let liegt = (b.hort.summe(), b.truhe.max(0));
    assert!(liegt.0 > 0 && liegt.1 > 0);
    w.geschichte.nachtwerk = Some((4, 6));
    // In every third valley they only sit down after six.
    let soll = w.stunde().ceil().max(6.);
    assert!(bis(&mut w, 12., |w| bilanz(w).is_some()));
    assert_eq!(bilanz(&w), Some((false, liegt)));
    assert!((soll..soll + 0.2).contains(&w.stunde()), "um {} statt {soll}", w.stunde());

    // In the morning somebody comes, sees the forks and turns round.
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    while w.stunde() < 10. {
        w.schritt();
    }
    let start = w.versteck();
    w.ueberfall(start, 2);
    let id = w.banden.last().unwrap().id;
    w.banden.last_mut().unwrap().flieht = true;
    assert!(bis(&mut w, 8., |w| bande(w, id).is_none()), "sie gehen nicht");
    assert!(bis(&mut w, 1.1, |w| bilanz(w).is_some()), "erst am nächsten Morgen");
    assert_eq!(bilanz(&w), Some((true, (0, 0))));
}

/// Whoever comes is announced, by night and by day, and whoever goes home with nothing is seen off by somebody with a name.
#[test]
fn keiner_kommt_unbemerkt() {
    for (saat, stunde, wachen, koepfe) in [(0, 10., 0, 6), (1, 15., 0, 3), (2, 22., 0, 6), (3, 22., 3, 5), (4, 6., 2, 4)] {
        let (mut w, alt) = nacht(saat, wachen, 1);
        w.banden.retain(|b| b.id != alt);
        w.leute.retain(|m| m.rolle != Rolle::Raeuber(alt));
        while (w.stunde() - stunde).abs() > 0.1 {
            w.schritt();
        }
        let vorher = w.gemeldet;
        let start = w.versteck();
        w.ueberfall(start, koepfe);
        let id = w.banden.last().unwrap().id;
        let neu = |w: &Welt| w.meldungen.iter().skip(w.meldungen.len().saturating_sub((w.gemeldet - vorher) as usize)).map(|m| m.was.clone()).collect::<Vec<_>>();
        assert!(bis(&mut w, 0.1, |w| neu(w).contains(&Was::Raeuber(koepfe))), "Tal {saat}: um {stunde} Uhr kommen {koepfe}, und keiner sagt etwas");
        if stunde < 20. {
            assert!(
                bis(&mut w, 1., |w| neu(w).iter().any(|x| matches!(x, Was::Umgekehrt(n, raub::Umkehr::Hell, wer) if *n == koepfe && !wer.is_empty()))),
                "Tal {saat}: am hellen Tag kehren sie nicht um: {:?}",
                neu(&w)
            );
        }
        assert!(
            bis(&mut w, 34., |w| bande(w, id).is_none()),
            "Tal {saat}: sie gehen nicht: {:?} {:?} um {}",
            bande(&w, id).map(|b| (b.lager, b.flieht, b.beute, b.truhe, b.koepfe, b.gemeldet)),
            w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id)).map(|m| (m.ort, m.traegt(), m.tot(), m.plan().clone())).collect::<Vec<_>>(),
            w.stunde()
        );
        let v = neu(&w);
        assert!(
            v.iter().any(|x| matches!(x, Was::Umgekehrt(..) | Was::Sieg(_) | Was::Geraubt(..) | Was::Zurueck(..) | Was::Verloren(..))),
            "Tal {saat}: niemand weiß, wie es ausging: {v:?}"
        );
        assert_eq!(v.iter().filter(|x| matches!(x, Was::Raeuber(_))).count(), 1, "Tal {saat}: zweimal ins Horn geblasen");
        // Told once is enough: no word in the morning about those everybody has seen turn round.
        bis(&mut w, 1.1, |_| false);
        bis(&mut w, 11., |w| (6.2..19.).contains(&w.stunde()));
        let v = neu(&w);
        let schon = v.iter().any(|x| matches!(x, Was::Umgekehrt(..))) && !v.iter().any(|x| matches!(x, Was::Sieg(_)));
        let bilanz = v.iter().filter(|x| matches!(x, Was::Bilanz { .. })).count();
        assert!(bilanz <= !schon as usize, "Tal {saat}: zweimal dasselbe gemeldet: {v:?}");
    }
}
