use regeln::{
    leute::{Tun, Wirkung},
    *,
};

#[test]
fn drei_betriebe_und_dann_nur_ducken() {
    for saat in 0..24 {
        let mut w = Welt::neu(saat);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(7);
        let z = [19., 18.];
        for i in 0..7 {
            let id = w.stelle_hin(Art::Backstube, [24. + i as f32 * 8., 36.], 0.);
            let m = &mut w.leute[i];
            m.arbeit = Some(id);
            m.fest = true;
            m.ort = [z[0] + i as f32 - 3., z[1] + 1.];
            m.neuer_plan([Tun::Tu(Haltung::Kneten, 120., Wirkung::Rezept(id))].into());
            m.seit = 18.;
            m.haltung = Haltung::Kneten;
        }
        w.ueberfall(z, 1);
        // Without the horn: this is about the one who bursts in on them.
        w.banden[0].verkuendet = true;
        w.leute[7].ort = z;
        w.leute[7].einplanen([Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)]);
        for _ in 0..10 {
            w.schritt();
        }
        assert_eq!(w.banden[0].gestoert.len(), 3);
        assert!(w.leute[3..7].iter().all(|m| matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))))));
        w = Welt::laden(&w.speichern()).unwrap();
        w.leute[7].ort = [z[0], z[1] + 6.];
        w.schritt();
        for m in &w.leute[3..7] {
            assert_eq!(m.haltung, Haltung::Kneten);
            assert!(m.seit > 18.);
        }
        w.leute[7].fort = true;
        for _ in 0..1100 {
            w.schritt();
        }
        assert!(w.banden.is_empty());
        assert!(w.leute.iter().all(|m| m.haltung != Haltung::Rennen && !matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))))));
        w.bilanz().unwrap();
    }
}

/// A robber on the run keeps going four metres in front of the one with the bucket: that one stays down until he is well ahead.
#[test]
fn wer_mit_dem_eimer_rennt_zappelt_nicht_hinter_dem_raeuber() {
    let mut w = Welt::neu(1);
    w.leute.truncate(1);
    let z = w.leute[0].ort;
    w.ueberfall([z[0] + 3., z[1]], 1);
    w.banden[0].verkuendet = true;
    let (l, r) = w.leute.split_at_mut(1);
    l[0].zum_giessen(true);
    l[0].haltung = Haltung::Rennen;
    l[0].neuer_plan([Tun::Renn([z[0] + 30., z[1]])].into());
    r[0].neuer_plan([Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)].into());
    let duckt = |w: &Welt| matches!(w.leute[0].plan().front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))));
    for (weit, unten) in [(3., true), (5., true), (7., true), (9., false)] {
        let o = w.leute[0].ort;
        w.leute[1].ort = [o[0] + weit, o[1]];
        for _ in 0..if unten { 6 } else { 1 } {
            w.schritt();
        }
        assert_eq!(duckt(&w), unten, "{weit} m");
    }
}

#[test]
fn drei_tuerme_zwoelf_wachen() {
    let mut w = Welt::neu(1);
    let mut leute = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect::<Vec<_>>().into_iter();
    for x in [-25., 0., 25.] {
        let id = w.stelle_hin(Art::Wachturm, [x, 25.], 0.);
        for _ in 0..4 {
            w.befehl(Befehl::Umsetzen { mensch: leute.next().unwrap(), bau: Some(id) }).unwrap();
        }
    }
    assert_eq!(w.dorf().filter(|m| w.ist_wache(m)).count(), 12);
    assert_eq!(w.dorf().filter(|m| w.schuetze(m)).count(), 6);
}

#[test]
fn wechselschlag_im_richtigen_bild() {
    use regeln::kampf::{TREFFER, schlagzeit};
    let mut treffer = 0;
    for saat in 1..=12 {
        let mut w = Welt::neu(saat);
        let id = w.stelle_hin(Art::Wachturm, [25., 12.], 0.);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(1);
        w.leute[0].arbeit = Some(id);
        w.leute[0].ort = [22., 18.];
        w.leute[0].einplanen([Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)]);
        w.ueberfall([22., 18.5], 1);
        w.leute[1].einplanen([Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)]);
        let mut leben = [1.; 2];
        for _ in 0..800 {
            w.schritt();
            // Badly hurt he limps home, and the fight is over.
            if w.leute.len() < 2 || w.leute[0].wund() > 0 {
                break;
            }
            let (a, b) = (&w.leute[0], &w.leute[1]);
            if a.tot().is_some() || b.tot().is_some() {
                w.schritt();
                assert!(w.leute[..2].iter().all(|m| m.gegner.is_none()));
                break;
            }
            if let Some(i) = w.leute[..2].iter().position(|m| m.haltung == Haltung::Schlag) {
                let (x, y) = (&w.leute[i], &w.leute[1 - i]);
                assert!(matches!(y.haltung, Haltung::Getroffen | Haltung::Abwehr));
                assert_eq!(x.stich, y.stich);
                assert_eq!(x.stich, i == 0 || x.id % 3 == 2);
                assert_eq!(x.seit, y.seit);
                assert!((abstand(x.ort, y.ort) - 1.35).abs() < 0.011);
                if y.leben() < leben[1 - i] {
                    treffer += 1;
                    assert_eq!(x.seit, TREFFER);
                    for tempo in [1., 1.5, 2.] {
                        let dt = tempo / 60.;
                        assert!(schlagzeit(TREFFER - SCHRITT, 1. - dt / SCHRITT, 0.55) < 0.55);
                        assert_eq!(schlagzeit(TREFFER, 0., 0.55), 0.55);
                    }
                }
            }
            leben = [a.leben(), b.leben()];
        }
        w.bilanz().unwrap();
    }
    assert!(treffer >= 20);
}

#[test]
fn pfeil_und_schaden_im_selben_schritt() {
    use regeln::kampf::LOSLASSEN;
    let mut treffer = 0;
    for saat in 1..=12 {
        let mut w = Welt::neu(saat);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(1);
        w.ueberfall([23., 20.], 1);
        w.banden[0].verkuendet = true;
        let ziel = w.leute[1].id;
        w.leute[1].ort = [23., 20.];
        w.leute[1].neuer_plan([Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)].into());
        w.leute[0].ort = [16., 20.];
        w.leute[0].arbeit = Some(w.stelle_hin(Art::Wachturm, [25., 12.], 0.));
        w.leute[0].neuer_plan([Tun::Tu(Haltung::Schuss, LOSLASSEN, Wirkung::Pfeil(ziel)), Tun::Tu(Haltung::Schuss, 0.85, Wirkung::Nichts)].into());
        for _ in 0..22 {
            w.schritt();
            let Some(p) = w.pfeile.first() else { continue };
            if p.seit < p.flug {
                assert_eq!(w.leute[1].leben(), 1.);
            } else if p.sitzt {
                assert_eq!(p.seit, p.flug);
                assert!(w.leute[1].leben() < 1.);
                assert_eq!(w.leute[1].haltung, Haltung::Getroffen);
                assert!((w.leute[1].blick + std::f32::consts::FRAC_PI_2).abs() < 0.01);
                treffer += 1;
                break;
            }
        }
        w.bilanz().unwrap();
    }
    assert!(treffer > 0);
}

/// No smith far and wide: the pedlar brings what was ordered, and the guards fetch it.
#[test]
fn waffen_ohne_schmiede() {
    let mut w = Welt::neu(1);
    w.zeit = 3.2 * TAG as f64;
    w.taler = 100;
    w.geld_zaehlen();
    let turm = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    let wer: Vec<u32> = w.dorf().filter(|m| m.tauglich()).take(3).map(|m| m.id).collect();
    for mensch in wer {
        w.befehl(Befehl::Umsetzen { mensch, bau: Some(turm) }).unwrap();
    }
    assert_eq!(w.lage(turm), bauen::Lage::Fehlt(Ware::Waffen));
    assert_eq!(w.unbewaffnet(w.bau(turm).unwrap()), 3);
    let (tag, wer) = w.bringt_wann(Ware::Waffen).unwrap();
    assert!(wer == markt::Gast::Kraemer && tag < 3 + 2 * markt::SPANNE);
    // The fourth place fills up by itself, and so does the list for the pedlar.
    w = Welt::laden(&w.speichern()).unwrap();
    while w.tag() < tag + 2 && w.unbewaffnet(w.bau(turm).unwrap()) > 0 {
        w.schritt();
    }
    assert_eq!(w.unbewaffnet(w.bau(turm).unwrap()), 0, "Tag {}, Stunde {}", w.tag(), w.stunde());
    assert_eq!(w.lage(turm), bauen::Lage::Arbeitet);
    assert_eq!(w.bestellt[Ware::Waffen as usize], 0);
    assert_eq!(w.woche()[kasse::Posten::Einkauf as usize], -40);
    w.geldbilanz().unwrap();
    w.bilanz().unwrap();
}

/// An empty purse gets nothing, and the order stays on the list.
#[test]
fn bestellt_ist_nicht_bezahlt() {
    let mut w = Welt::neu(1);
    w.zeit = 3.2 * TAG as f64;
    (w.taler, w.steuer.von_hand, w.steuer.satz) = (12, true, 0);
    // A sleepwalker may find a coin somebody has lost.
    w.ohne_vorfaelle = true;
    w.geld_zaehlen();
    w.bestellt[Ware::Waffen as usize] = 3;
    let tag = w.bringt_wann(Ware::Waffen).unwrap().0;
    while w.tag() < tag || w.stunde() < 16. {
        w.schritt();
    }
    assert_eq!((w.bestellt[Ware::Waffen as usize], w.taler), (2, 2));
    w.bilanz().unwrap();
    w.geldbilanz().unwrap();
}

/// The morning after one can still ask why just this shelf.
#[test]
fn der_diebstahl_hat_gruende() {
    let mut w = Welt::neu(1);
    w.zeit = 23. * 45.;
    let id = w.stelle_hin(Art::Lager, [25., 22.], 0.);
    let n = w.bau(id).unwrap().raum() / 2;
    w.bau_mut(id).unwrap().stelle_lager(Ware::Wein, n);
    w.buch.rein[Ware::Wein as usize] += n as i64;
    w.ueberfall([40., 40.], 1);
    w.banden[0].dieb = true;
    for _ in 0..(0.4 * TAG / SCHRITT) as usize {
        w.schritt();
    }
    let t = w.bestohlen(id).expect("nichts gestohlen");
    assert!(t.menge > 0 && t.ware == Ware::Wein);
    assert_eq!(t.warum, nacht::Gruende { voll: true, dunkel: true, unbewacht: true });
    let m = w.meldungen.iter().find(|m| matches!(m.was, welt::Was::Diebstahl(..))).unwrap();
    assert_eq!(m.ort, w.bau(id).unwrap().tuer());
    w.zeit += 3. * TAG as f64;
    assert!(w.bestohlen(id).is_none());
    w.bilanz().unwrap();
}

/// Six guards against five robbers by night: who is not in it himself keeps out of the picture.
/// 0.9 to 1.2 % over 480 valleys and over these, before and after the last changes to the ways. Forty-eight valleys at a time had 0.7 to 1.9 %: one fight in a narrow
/// place counts for much. Hence twice as many of them and a limit of 2 %, clear of that swing and still short of twice the mean.
#[test]
fn um_einen_kampf_ist_platz() {
    let (mut alle, mut eng, mut wer) = (0, 0, std::collections::BTreeMap::new());
    for saat in 1..=96 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(6).collect();
        for k in 0..2 {
            let id = w.stelle_hin(Art::Wachturm, [18. + 9. * k as f32, 16.], 0.);
            w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, 4);
            w.buch.rein[Ware::Waffen as usize] += 4;
            for m in w.leute.iter_mut().filter(|m| ids[k * 3..k * 3 + 3].contains(&m.id)) {
                (m.arbeit, m.fest) = (Some(id), true);
            }
        }
        while w.stunde() < 22. {
            w.schritt();
        }
        w.ueberfall([22., 30.], 5);
        for _ in 0..1500 {
            w.schritt();
            for (i, a) in w.leute.iter().enumerate().filter(|(_, m)| m.gegner.is_some() && m.hoch < 0.5) {
                alle += 1;
                if let Some(m) = w
                    .leute
                    .iter()
                    .enumerate()
                    .find(|&(k, m)| k != i && a.gegner != Some(m.id) && m.drin.is_none() && m.tot().is_none() && m.hoch < 0.5 && abstand(m.ort, a.ort) < 1.)
                {
                    eng += 1;
                    *wer.entry(format!("{:?} {:?} {}", m.1.haltung, m.1.rolle == regeln::leute::Rolle::Dorf, m.1.gegner.is_some())).or_insert(0) += 1;
                }
            }
        }
    }
    println!("{eng} von {alle} {wer:?}");
    assert!(alle > 24000 && eng * 50 < alle, "{eng} von {alle} {wer:?}");
}
