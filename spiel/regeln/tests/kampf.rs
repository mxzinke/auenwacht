//! What a lord can do about robbers and thieves: point at one, send the wounded home, get ready on the evening before.
use regeln::leute::{Rolle, Tun, Wirkung};
use regeln::*;

/// A village without a ring, `wachen` guards with spears.
fn dorf(saat: u64, wachen: usize, stunde: f32) -> (Welt, Option<u32>) {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    let mut turm = None;
    if wachen > 0 {
        let t = (0..900)
            .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
            .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
            .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)))
            .unwrap();
        let id = w.stelle_hin(Art::Wachturm, t, 0.);
        waffen(&mut w, id, wachen as u16);
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(wachen).collect();
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
        turm = Some(id);
    }
    while !(stunde..stunde + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    w.vorhaben = None;
    // Not the first time any more: these do not turn round at the sight of a fork.
    w.geschichte.ueberfaelle = 3;
    (w, turm)
}
fn waffen(w: &mut Welt, turm: u32, n: u16) {
    w.bau_mut(turm).unwrap().einlagern(Ware::Waffen, n);
    w.buch.rein[Ware::Waffen as usize] += n as i64;
}
fn raeuber(w: &Welt) -> Vec<u32> {
    w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none()).map(|m| m.id).collect()
}
fn laufe(w: &mut Welt, sekunden: f32) {
    for _ in 0..(sekunden / SCHRITT) as usize {
        w.schritt();
    }
}
/// Until steel meets steel.
fn bis_zum_zweikampf(w: &mut Welt) -> Option<(u32, u32)> {
    for _ in 0..3000 {
        w.schritt();
        if let Some(m) = w.dorf().find(|m| w.ist_wache(m) && m.gegner.is_some()) {
            return Some((m.id, m.gegner.unwrap()));
        }
    }
    None
}

/// In the middle of a duel an order counts, for a place and for a man.
#[test]
fn ein_befehl_gilt_auch_im_zweikampf() {
    let (mut fort, mut am_ziel) = (0, 0);
    for saat in 0..8 {
        let (mut w, _) = dorf(saat, 3, 21.6);
        w.ueberfall([24., 20.], 4);
        let Some((id, feind)) = bis_zum_zweikampf(&mut w) else { continue };
        fort += 1;
        if saat % 2 == 0 {
            let andere = raeuber(&w).into_iter().find(|&r| r != feind).unwrap();
            w.befehl(Befehl::Greif(vec![id], andere)).unwrap();
            assert_ne!(w.wer(id).unwrap().gegner, Some(feind), "Saat {saat}: er hört nicht");
            assert_eq!(w.wer(id).unwrap().ziel, Some(andere));
            let mut nah = false;
            for _ in 0..200 {
                w.schritt();
                let (Some(m), Some(z)) = (w.wer(id), w.wer(andere)) else { break };
                nah |= m.gegner == Some(andere) || abstand(m.ort, z.ort) < 2.;
                if nah || m.tot().is_some() || z.tot().is_some() {
                    break;
                }
            }
            am_ziel += nah as u32;
        } else {
            let ort = w.wer(id).unwrap().ort;
            let hin = [ort[0] - 6., ort[1] - 6.];
            w.befehl(Befehl::Wache(vec![id], Some(hin))).unwrap();
            assert_eq!(w.wer(id).unwrap().gegner, None, "Saat {saat}: er hört nicht");
            laufe(&mut w, 1.5);
            let m = w.wer(id).unwrap();
            am_ziel += (m.tot().is_some() || abstand(m.ort, ort) > 1.) as u32;
        }
        w.bilanz().unwrap();
    }
    assert!(fort >= 6 && am_ziel + 2 >= fort, "{am_ziel} von {fort}");
}

/// With the life running out of him a guard breaks away, goes to bed, and is back in a day or so.
#[test]
fn der_verwundete_geht_heim_und_wird_gesund() {
    let (mut wund, mut heil) = (0, 0);
    for saat in 0..36 {
        let (mut w, turm) = dorf(saat, 4, 21.6);
        w.ueberfall([24., 20.], 5);
        let mut wer = None;
        for _ in 0..2400 {
            w.schritt();
            wer = w.dorf().find(|m| m.wund() > 0).map(|m| m.id);
            if wer.is_some() || w.banden.is_empty() {
                break;
            }
        }
        let Some(id) = wer else { continue };
        wund += 1;
        let m = w.wer(id).unwrap();
        assert!(m.gegner.is_none() && !m.tauglich() && !w.ist_wache(m), "Saat {saat}");
        w.leute.iter_mut().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).for_each(|m| m.fort = true);
        laufe(&mut w, 2. * TAG);
        if let Some(m) = w.wer(id).filter(|m| m.tot().is_none()) {
            assert!(m.wund() == 0 && m.leben() > 0.9 && m.arbeit == turm, "Saat {saat}: {} {} {:?}", m.wund(), m.leben(), m.arbeit);
            heil += 1;
        }
        w.bilanz().unwrap();
    }
    assert!(wund >= 5 && heil + 3 >= wund, "{heil} von {wund} gesund");
}

/// Nobody in the way: they come back for more, and one goes to the chest. The first night of all they are content with one load.
#[test]
fn ohne_wache_holen_sie_mehr() {
    let beute = |bisher: u32| {
        let (mut last, mut truhe) = (0, 0);
        for saat in 0..6 {
            let (mut w, _) = dorf(saat, 0, 22.2);
            let lager = w.stelle_hin(Art::Lager, [25., 22.], 0.);
            w.bau_mut(lager).unwrap().stelle_lager(Ware::Werkzeug, 30);
            w.buch.rein[Ware::Werkzeug as usize] += 30;
            (w.taler, w.geschichte.ueberfaelle) = (80, bisher);
            let vorher = w.gemeldet;
            w.ueberfall([40., 40.], 4);
            for _ in 0..(0.3 * TAG / SCHRITT) as usize {
                w.schritt();
                if w.banden.is_empty() {
                    break;
                }
            }
            for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
                match m.was {
                    welt::Was::Diebstahl(_, n) => last += n as u32,
                    welt::Was::Truhe(n) => truhe += n,
                    _ => {}
                }
            }
            w.bilanz().unwrap();
        }
        (last, truhe)
    };
    let (erst, dann) = (beute(1), beute(5));
    println!("beim ersten Mal {erst:?}, später {dann:?}");
    assert_eq!(erst.1, 0);
    assert!(dann.0 >= erst.0 * 3 / 2 && dann.1 >= 60, "{erst:?} {dann:?}");
}

/// Whoever wins finds something in the grass next morning.
#[test]
fn wer_gewinnt_findet_etwas() {
    let mut taler = 0;
    for saat in 0..6 {
        let (mut w, _) = dorf(saat, 6, 21.6);
        w.ueberfall([24., 20.], 3);
        laufe(&mut w, 0.12 * TAG);
        let gefallen = w.beutel.len();
        if gefallen == 0 {
            continue;
        }
        let da: i32 = w.beutel.iter().map(|b| b.taler).sum();
        w.leute.iter_mut().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).for_each(|m| m.fort = true);
        laufe(&mut w, TAG);
        assert!(w.beutel.is_empty(), "Saat {saat}: {gefallen} Beutel, {} liegen noch", w.beutel.len());
        taler += da;
        // A raid that brought them nothing is something to be proud of.
        assert!(w.haushalte.iter().all(|h| h.gruende().iter().all(|g| g.0 != regeln::welt::Grund::Angst)), "Saat {saat}: Angst nach dem Sieg");
        w.bilanz().unwrap();
    }
    assert!(taler >= 9, "nur {taler} Taler");
}

/// The shout alone frightens him; caught he is only where a guard reaches him.
#[test]
fn den_dieb_faengt_nur_die_wache() {
    let mut gefangen = [0; 2];
    for (k, mit) in [false, true].into_iter().enumerate() {
        for saat in 0..6 {
            let (mut w, _) = dorf(saat, if mit { 3 } else { 0 }, 23.);
            w.ueberfall([34., 30.], 1);
            w.banden[0].dieb = true;
            let id = raeuber(&w)[0];
            laufe(&mut w, 8.);
            if w.wer(id).is_none() || w.befehl(Befehl::Haltet(id)).is_err() {
                continue;
            }
            assert!(w.befehl(Befehl::Haltet(id)).is_err(), "zweimal gerufen");
            laufe(&mut w, 0.2 * TAG);
            assert!(w.wer(id).is_none(), "Saat {saat}: er ist noch da");
            gefangen[k] += w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Erwischt(..))) as u32;
            w.bilanz().unwrap();
        }
    }
    println!("ohne und mit Wache gefangen: {gefangen:?}");
    assert_eq!(gefangen[0], 0);
}

/// On the evening before there is still time: forks, castle or pots, and only one of them.
#[test]
fn am_abend_davor_ist_noch_zeit() {
    use truppe::Vorsorge::*;
    for was in [Mistgabeln, Burg, Topfdeckel] {
        let (mut w, _) = dorf(5, 0, 16.5);
        let lager = w.stelle_hin(Art::Lager, [25., 22.], 0.);
        w.bau_mut(lager).unwrap().stelle_lager(Ware::Werkzeug, 12);
        w.buch.rein[Ware::Werkzeug as usize] += 12;
        assert!(w.befehl(Befehl::Vorsorge(was)).is_err(), "ohne Nachricht keine Vorsorge");
        while w.stunde() < 17.8 {
            w.schritt();
        }
        w.vorhaben = Some(nacht::Vorhaben { start: [44., 60.], koepfe: 5, frueh: false });
        while w.stunde() < 18.3 {
            w.schritt();
        }
        assert!(w.getuschel().is_some(), "niemand hat das Feuer gesehen");
        assert!(w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Feuerschein(_))));
        w.befehl(Befehl::Vorsorge(was)).unwrap();
        assert!(w.befehl(Befehl::Vorsorge(was)).is_err(), "nur eins an einem Abend");
        let burg = w.bauten[0].lager()[Ware::Werkzeug];
        while w.stunde() < 21.9 {
            w.schritt();
        }
        match was {
            Mistgabeln => {
                let wer: Vec<u32> = w.dorf().filter(|m| m.miliz > 0).map(|m| m.id).collect();
                assert_eq!(wer.len(), 4);
                assert!(w.dorf().all(|m| !w.ist_wache(m)));
                while w.banden.is_empty() && w.stunde() > 12. {
                    w.schritt();
                }
                laufe(&mut w, 25.);
                assert_eq!(w.dorf().filter(|m| w.ist_wache(m) && !w.bewaffnet(m)).count() + w.dorf().filter(|m| m.wund() > 0).count(), 4);
                laufe(&mut w, TAG);
                assert!(w.dorf().all(|m| m.miliz == 0), "die Gabeln stehen noch in der Stube");
            }
            Burg => assert!(w.bauten[0].lager()[Ware::Werkzeug] > burg, "nichts in der Burg"),
            Topfdeckel => assert_eq!(w.vorhaben.as_ref().unwrap().koepfe, 3),
        }
        w.bilanz().unwrap();
    }
}

/// An afternoon at the straw man, one after another, until they know it.
#[test]
fn am_strohmann_wird_geuebt() {
    let (mut w, turm) = dorf(3, 3, 12.);
    let t = w.bau(turm.unwrap()).unwrap().clone();
    let [vor, puppe] = w.strohmann(&t).expect("kein Strohmann im Hof");
    assert!((1. ..1.8).contains(&abstand(vor, puppe)));
    let mut sticht = 0;
    for _ in 0..(5. * TAG / SCHRITT) as usize {
        w.schritt();
        let ueben: Vec<_> = w.dorf().filter(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Uebung)))).collect();
        assert!(ueben.len() < 2, "zwei vor einem Strohmann");
        sticht += ueben.iter().filter(|m| m.haltung == Haltung::Schlag && abstand(m.ort, puppe) < 1.8).count();
    }
    let g: Vec<u8> = w.dorf().filter(|m| m.arbeit == turm && w.bewaffnet(m)).map(|m| m.geuebt).collect();
    println!("{g:?}, {sticht} Zehntelsekunden am Strohmann");
    assert!(g.len() >= 3 && g.iter().all(|&g| g >= 2) && sticht > 100, "{g:?}, {sticht}");
}

/// By turns one of them is up on the tower, never two, and nobody once the horn has blown.
#[test]
fn auf_dem_turm_steht_einer() {
    let (mut w, turm) = dorf(3, 3, 12.);
    let (mut oben, mut zeit) = (0, 0);
    let mut wer = std::collections::BTreeSet::new();
    for _ in 0..(3. * TAG / SCHRITT) as usize {
        w.schritt();
        let da: Vec<u32> = w.dorf().filter(|m| w.auf_ausguck(m) == turm).map(|m| m.id).collect();
        assert!(da.len() < 2, "zwei auf einem Turm");
        if (14.5..17.).contains(&w.stunde()) {
            (oben, zeit) = (oben + da.len(), zeit + 1);
            wer.extend(da);
        }
    }
    println!("am Nachmittag {oben} von {zeit}, {} Leute", wer.len());
    assert!(oben * 4 > zeit && wer.len() > 1, "{oben} von {zeit}, {wer:?}");
    // By day robbers may turn round at once, before anybody has heard the horn.
    while !(20.5..22.).contains(&w.stunde()) || w.dorf().all(|m| w.auf_ausguck(m).is_none()) {
        w.schritt();
    }
    w.ueberfall([24., 20.], 6);
    let (mut alarm, mut noch) = (0, 0);
    for _ in 0..600 {
        w.schritt();
        if w.alarm() {
            (alarm, noch) = (alarm + 1, noch + w.dorf().any(|m| w.auf_ausguck(m).is_some()) as u32);
        }
    }
    // Once a second it is drawn whether he has heard it.
    assert!(alarm > 10 && noch < 50, "von {alarm} Zehntelsekunden Alarm noch {noch} oben");
}

/// Mail costs as much again and keeps men alive.
#[test]
fn das_kettenhemd_rettet_leben() {
    let verluste = |ruestung: bool| {
        let mut n = 0;
        for saat in 0..16 {
            let (mut w, turm) = dorf(saat, 4, 21.6);
            if ruestung {
                waffen(&mut w, turm.unwrap(), 4);
            }
            w.ueberfall([24., 20.], 6);
            for _ in 0..3000 {
                w.schritt();
                if w.banden.iter().all(|b| b.flieht) {
                    break;
                }
            }
            n += w.geschichte.tote + w.dorf().filter(|m| m.wund() > 0).count() as u32;
        }
        n
    };
    let (ohne, mit) = (verluste(false), verluste(true));
    println!("gefallen oder verwundet: ohne {ohne}, mit {mit}");
    assert!(mit < ohne);
}

/// The stakes round a camp stop nobody who comes through the gap, and nobody of the camp gets stuck in them.
#[test]
fn die_pfaehle_lassen_den_weg_frei() {
    let (mut lager, mut da, mut stuecke) = (0, 0, 0);
    for saat in 0..4 {
        let (mut w, _) = dorf(saat, 4, 9.);
        w.rang = regeln::wunsch::Rang::Dorf;
        laufe(&mut w, 90.);
        let Some(o) = w.banden.iter().find(|b| b.lager.is_some()).map(|b| b.start) else { continue };
        lager += 1;
        let ring = w.pfahlring(o);
        stuecke += ring.len();
        assert!(ring.iter().all(|(p, _)| !w.karte_frei(*p)), "Tal {saat}: durch einen Pfahl kann man gehen");
        assert!(w.karte_frei(w.pfahltor(o).0) || ring.len() < 6, "Tal {saat}: die Lücke ist zu");
        for _ in 0..600 {
            w.schritt();
            for m in w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none()) {
                assert!(ring.iter().all(|(p, _)| abstand(*p, m.ort) > 0.4), "Tal {saat}: {} steht in den Pfählen", m.id);
            }
        }
        let ids: Vec<u32> = w.dorf().filter(|m| w.ist_wache(m)).map(|m| m.id).collect();
        let _ = w.befehl(Befehl::Wache(ids.clone(), Some(o)));
        for _ in 0..4000 {
            w.schritt();
            if ids.iter().filter_map(|i| w.wer(*i)).any(|m| abstand(m.ort, o) < 7.) {
                da += 1;
                break;
            }
        }
    }
    assert!(lager > 0 && stuecke > 4 * lager, "{lager} Lager, {stuecke} Stück");
    assert_eq!(da, lager, "nicht jede Wache kam ins Lager");
}

/// One click each: hold, at them, the hurt go home. It counts for this night only.
#[test]
fn ein_wort_im_kampf() {
    use regeln::gefecht::Kampfart::*;
    let (mut w, _) = dorf(2, 4, 21.6);
    assert!(w.befehl(Befehl::Kampfart(Halten)).is_err() && w.befehl(Befehl::Schonen).is_err(), "ohne Alarm");
    w.geschichte.ueberfaelle = 3;
    let start = w.versteck();
    w.ueberfall(start, 6);
    laufe(&mut w, 1.);
    w.befehl(Befehl::Kampfart(Halten)).unwrap();
    let tor = w.bauten[0].tuer();
    laufe(&mut w, 45.);
    for _ in 0..300 {
        w.schritt();
        let weit: Vec<f32> = w.dorf().filter(|m| w.ist_wache(m) && m.gegner.is_none()).map(|m| abstand(m.ort, tor)).filter(|d| *d > 20.).collect();
        assert!(weit.is_empty(), "sie laufen davon: {weit:?}");
    }
    // The same again takes it back.
    w.befehl(Befehl::Kampfart(Halten)).unwrap();
    assert_eq!(w.kampfart, Frei);
    w.befehl(Befehl::Kampfart(Drauf)).unwrap();
    let frei = w.dorf().find(|m| w.ist_wache(m) && m.gegner.is_none()).map(|m| m.id);
    if let Some(id) = frei {
        w.leute.iter_mut().filter(|m| m.id == id).for_each(|m| m.stelle_leben(0.5));
        w.befehl(Befehl::Schonen).unwrap();
        let m = w.wer(id).unwrap();
        assert!(m.wund() == 0 && m.gegner.is_none() && !m.plan().is_empty(), "er soll verschnaufen, nicht ins Bett: {:?}", m.plan());
        laufe(&mut w, 30.);
        assert!(w.wer(id).is_none_or(|m| m.tot().is_some() || m.wund() > 0 || m.leben() > 0.6 || m.gekaempft), "er ist nach der Pause nicht frischer");
    }
    for _ in 0..(0.6 * TAG / SCHRITT) as usize {
        w.schritt();
    }
    assert!(!w.alarm() && w.kampfart == Frei && !w.schonen, "es gilt noch am Tag");
    w.bilanz().unwrap();
}
/// A third of them down: once they fall back, count heads, shout, and come again.
/// Over 120 nights it is two in three. In six nights alone it was now and then only one.
#[test]
fn sie_kommen_ein_zweites_mal() {
    let mut n = 0;
    for saat in 0..24 {
        let (mut w, _) = dorf(saat, 5, 21.6);
        let start = w.versteck();
        w.ueberfall(start, 7);
        let id = w.banden.last().unwrap().id;
        let (mut weg, mut wieder) = (false, false);
        for _ in 0..3500 {
            w.schritt();
            let Some(b) = w.banden.iter().find(|b| b.id == id && !b.flieht) else { break };
            let kaempft = w.leute.iter().any(|m| m.rolle == Rolle::Raeuber(id) && m.gegner.is_some());
            weg |= b.gesammelt && b.atem > 0. && !kaempft;
            wieder |= weg && b.atem <= 0. && kaempft;
        }
        n += (weg && wieder) as u32;
        w.bilanz().unwrap();
    }
    println!("zweite Welle in {n} von 24 Nächten");
    assert!(n >= 8, "nur {n} von 24");
}

/// Sent into the lake, the guards stand on its shore. In the middle of nowhere the order is refused, and an old post in the water moves.
#[test]
fn keine_wache_steht_im_see() {
    let (mut ufer, mut abgelehnt) = (0, 0);
    for saat in 0..6 {
        let (mut w, _) = dorf(saat, 3, 12.);
        let ids: Vec<u32> = w.dorf().filter(|m| w.ist_wache(m)).map(|m| m.id).collect();
        let nass = (0..14400).map(|k| [(k % 120) as f32 * 2. - 119., (k / 120) as f32 * 2. - 119.]).filter(|&o| w.land.y(o) < -0.3 && !w.karte_frei(o));
        let mut nass: Vec<Ort> = nass.collect();
        nass.sort_by(|a, b| abstand(*a, [0., 0.]).total_cmp(&abstand(*b, [0., 0.])));
        let Some(see) = nass.iter().copied().find(|&o| w.postenplatz(o).is_ok_and(|p| abstand(p, o) > 3.)) else { continue };
        w.befehl(Befehl::Wache(ids.clone(), Some(see))).unwrap();
        let post = w.wer(ids[0]).unwrap().posten.unwrap();
        assert!(w.karte_frei(post), "Saat {saat}: der Posten liegt im Wasser");
        // The same out of a save from before.
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| m.posten = Some(see));
        let mut w = Welt::laden(&w.speichern()).unwrap();
        assert_eq!(w.wer(ids[0]).unwrap().posten, Some(post), "Saat {saat}");
        laufe(&mut w, 150.);
        assert!(ids.iter().filter_map(|&i| w.wer(i)).all(|m| abstand(m.ort, post) < 10.), "Saat {saat}: nicht alle am Ufer");
        ufer += 1;
        if let Some(&weit) = nass.iter().find(|&&o| w.postenplatz(o).is_err()) {
            assert!(w.befehl(Befehl::Wache(ids.clone(), Some(weit))).is_err());
            assert_eq!(w.wer(ids[0]).unwrap().posten, Some(post), "Saat {saat}: abgelehnt und doch gegangen");
            abgelehnt += 1;
        }
    }
    assert!(ufer > 1, "{ufer} Ufer, {abgelehnt} abgelehnt");
}
/// A post from quiet days far outside does not keep the guards from a fight between the houses. One given during the
/// raid does.
#[test]
fn ferne_posten_enden_wenn_sie_im_dorf_sind() {
    let mut gekommen = [0; 2];
    for saat in 1..5 {
        for im_alarm in [false, true] {
            let (mut w, _) = dorf(saat, 4, 12.);
            let ids: Vec<u32> = w.dorf().filter(|m| w.ist_wache(m)).map(|m| m.id).collect();
            let fern = (0..72)
                .map(|k| k as f32 * 0.0873)
                .map(|a| [95. * a.sin(), 95. * a.cos()])
                .find_map(|o| w.postenplatz(o).ok().filter(|&p| w.karte_frei(p) && !w.bauten.iter().any(|b| abstand(b.ort, p) < 45.)));
            let Some(fern) = fern else { continue };
            w.befehl(Befehl::Wache(ids.clone(), Some(fern))).unwrap();
            laufe(&mut w, 120.);
            w.ueberfall([0., -5.], 5);
            if im_alarm {
                w.schritt();
                w.befehl(Befehl::Wache(ids.clone(), Some(fern))).unwrap();
            }
            laufe(&mut w, 60.);
            gekommen[im_alarm as usize] += ids.iter().filter_map(|&i| w.wer(i)).filter(|m| m.posten.is_none()).count();
        }
    }
    println!("{gekommen:?}");
    assert!(gekommen[0] >= 8 && gekommen[1] == 0, "{gekommen:?}");
}

/// Where a band lies in wait it lights a fire: not in a bush.
#[test]
fn kein_feuer_im_busch() {
    let mut im_busch = 0;
    for saat in 0..12 {
        let mut w = Welt::neu(saat);
        for _ in 0..4 {
            let o = w.versteck();
            im_busch += w.land.buesche.iter().any(|b| abstand(b.0, o) - b.1 < 0.9) as u32;
        }
    }
    assert!(im_busch <= 2, "{im_busch} von 48 Lagern im Busch");
}

/// While one of them fights, those with free hands come to his side and threaten. They do not go for a walk.
#[test]
fn die_bande_steht_einander_bei() {
    let (mut dabei, mut zu_viele) = (0, 0);
    for saat in 0..8 {
        let (mut w, _) = dorf(saat, 3, 21.6);
        w.ueberfall([24., 20.], 6);
        if bis_zum_zweikampf(&mut w).is_none() {
            continue;
        }
        let mut droht = 0;
        for _ in 0..300 {
            let vorher = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.gegner.is_some()).count();
            w.schritt();
            let frei = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none() && m.gegner.is_none());
            let kaempft: Vec<Ort> = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none() && m.gegner.is_some()).map(|m| m.ort).collect();
            let helfer = frei.filter(|m| m.haltung == Haltung::Schlag && kaempft.iter().any(|&o| abstand(o, m.ort) < 6.)).count();
            droht += (helfer > 0) as u32;
            // When one of them falls, his helpers still have the arm up in this very step: they were his.
            let zu_viel = helfer > 2 * kaempft.len().max(vorher);
            if zu_viel {
                println!("Saat {saat}, {:.1}: {helfer} helfen bei {} Kämpfen, eben noch {vorher}", w.zeit, kaempft.len());
            }
            zu_viele += zu_viel as u32;
        }
        dabei += (droht > 5) as u32;
    }
    println!("in {dabei} von 8 Kämpfen steht jemand bei");
    assert!(dabei >= 3, "nur in {dabei} von 8 Kämpfen steht jemand bei");
    assert_eq!(zu_viele, 0);
}

/// Over the wall they come by ladder. Whoever is struck on the rungs does not stay there in the air.
#[test]
fn niemand_haengt_an_der_mauer() {
    let mut oben = 0;
    for saat in 0..4 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        w.wehr_frei = true;
        let p = w.ring_vorschlag().unwrap();
        w.zug_hin(&p, true, (saat % 2) as u8);
        w.schritt();
        let t = (0..900)
            .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
            .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
            .find(|&o| w.land.y(o) > 0.5 && w.drinnen(o) && !w.bauten.iter().any(|b| b.drin(o, 4.)))
            .unwrap();
        let turm = w.stelle_hin(Art::Wachturm, t, 0.);
        waffen(&mut w, turm, 5);
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(5).collect();
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(turm), true));
        while !(21.6..22.1).contains(&w.stunde()) {
            w.schritt();
        }
        w.vorhaben = None;
        w.geschichte.ueberfaelle = 3;
        w.ueberfall(w.eingang(), 8);
        let mut fest = std::collections::HashMap::new();
        for _ in 0..3000 {
            w.schritt();
            for m in w.leute.iter().filter(|m| m.hoch > 0.02 && m.hoch < 0.98) {
                oben += 1;
                let x = fest.entry(m.id).or_insert((0f32, 0));
                *x = if x.0 == m.hoch { (x.0, x.1 + 1) } else { (m.hoch, 0) };
                assert!(x.1 < 25, "Saat {saat}: {} hängt bei {:.2}, {:?}, {:?}", m.name, m.hoch, m.haltung, m.plan().front());
            }
        }
    }
    assert!(oben > 0, "niemand war auf einer Leiter");
}
