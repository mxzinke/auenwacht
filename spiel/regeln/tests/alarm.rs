//! When the horn blows: who has a spear runs to the threatened gate, everybody else runs for a door.
use regeln::leute::{Fuhre, Rolle, Tun, Wirkung};
use regeln::*;

/// A young village by night, `wachen` guards with spears, with a ring or without.
fn dorf(saat: u64, stufe: Option<u8>, wachen: usize, stunde: f32) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    if let Some(s) = stufe {
        let p = w.ring_vorschlag().unwrap();
        w.zug_hin(&p, true, s);
        w.schritt();
    }
    let t = (0..900)
        .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
        .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)) && (stufe.is_none() || w.drinnen(o)))
        .unwrap();
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, wachen as u16);
    w.buch.rein[Ware::Waffen as usize] += wachen as i64;
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(wachen).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
    while !(stunde..stunde + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    w
}

/// Down with the basket first, in full view; it lies there until somebody fetches it.
#[test]
fn die_wache_legt_ihre_last_ab_bevor_sie_kaempft() {
    for saat in 0..8 {
        let mut w = dorf(saat, None, 1, 14.);
        let i = w.leute.iter().position(|m| w.ist_wache(m)).unwrap();
        let (ort, id) = ([24., 20.], w.leute[i].id);
        let m = &mut w.leute[i];
        (m.ort, m.drin, m.fuhre) = (ort, None, Fuhre::Hand);
        m.aufnehmen(Ware::Brot, 2);
        m.eimer_verlieren();
        m.neuer_plan([Tun::Geh([40., 20.])].into());
        m.pfad_verwerfen();
        w.buch.rein[Ware::Brot as usize] += 2;
        w.bilanz().unwrap();
        w.ueberfall([ort[0], ort[1] + 9.], 1);
        let mut legt = 0;
        for _ in 0..80 {
            w.schritt();
            let m = w.wer(id).unwrap();
            legt += (m.haltung == Haltung::Ablegen) as u32;
            assert!(m.gegner.is_none() || m.traegt().is_none(), "Saat {saat}: kämpft mit dem Brot im Arm");
            assert!(!matches!(m.haltung, Haltung::Schlag | Haltung::Abwehr) || m.traegt().is_none());
        }
        assert!(legt >= 9, "Saat {saat}: man sieht nicht, wie die Last abgelegt wird ({legt})");
        // A quick fight, and he has already picked it up again.
        let brot = w.dinge.iter().find(|d| d.ware == Ware::Brot && d.menge == 2 && abstand(d.ort, ort) < 9.).map(|d| d.id);
        assert!(brot.is_some() || w.wer(id).unwrap().traegt() == Some((Ware::Brot, 2)), "Saat {saat}: das Brot ist weg");
        w.bilanz().unwrap();
        w.leute.iter_mut().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).for_each(|m| m.fort = true);
        for _ in 0..(1.2 * TAG * 10.) as usize {
            w.schritt();
        }
        assert!(!w.dinge.iter().any(|d| Some(d.id) == brot), "Saat {saat}: das Brot liegt noch da");
        w.bilanz().unwrap();
    }
}

/// Nobody without a spear strolls through a fight, children least of all.
#[test]
fn wer_keine_wache_ist_laeuft_ins_haus() {
    let (mut gesehen, mut kinder) = (0, 0);
    for saat in 0..16 {
        let mut w = dorf(saat, None, 4, 15.);
        w.ueberfall([22., 16.], 5);
        for k in 0..400 {
            w.schritt();
            let feinde: Vec<Ort> = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none()).map(|m| m.ort).collect();
            // The first moment belongs to the fright.
            if k < 20 {
                continue;
            }
            for m in w.dorf().filter(|m| m.drin.is_none() && m.tot().is_none() && !w.ist_wache(m) && !m.krank()) {
                let d = feinde.iter().map(|&f| abstand(f, m.ort)).fold(f32::MAX, f32::min);
                if d > 7. {
                    continue;
                }
                gesehen += 1;
                kinder += (m.wer == Wer::Kind) as u32;
                let ok = matches!(m.haltung, Haltung::Rennen | Haltung::Frieren | Haltung::Rufen)
                    || m.plan().iter().any(|t| matches!(t, Tun::Renn(_) | Tun::Tu(_, _, Wirkung::Rein(_))))
                    || m.fuhre != Fuhre::Hand;
                assert!(ok, "Saat {saat}, {:.1} s: {} ({:?}) {:?} {d:.1} m neben einem Räuber, {:?}", k as f32 / 10., m.name, m.wer, m.haltung, m.plan().front());
            }
        }
    }
    println!("{gesehen} Zehntelsekunden näher als sieben Meter, davon Kinder {kinder}");
}

/// The horn blows: at once the threatened gate is known, and every guard is on the way there.
#[test]
fn die_wachen_rennen_sofort_ans_bedrohte_tor() {
    for saat in 0..12 {
        let mut w = dorf(saat, Some((saat % 2) as u8), 4, 21.5);
        let start = w.eingang();
        assert!(!w.drinnen(start));
        w.vorhaben = None;
        w.ueberfall(start, 6);
        for _ in 0..6 {
            w.schritt();
        }
        let ort = w.brennpunkt().unwrap_or_else(|| panic!("Saat {saat}: der Spieler sieht nicht, wohin"));
        let tor = w.bauten.iter().find(|b| b.art == Art::Tor && abstand(b.ort, ort) < 0.1).unwrap().id;
        let wachen: Vec<(u32, f32)> = w.leute.iter().filter(|m| w.ist_wache(m)).map(|m| (m.id, abstand(m.ort, ort))).collect();
        assert_eq!(wachen.len(), 4);
        let mut da = 0;
        let mut angekommen = [false; 4];
        for k in 0..900 {
            w.schritt();
            if k == 40 {
                for (id, weit) in &wachen {
                    let m = w.wer(*id).unwrap();
                    let naeher = abstand(m.ort, ort) < weit - 3. || abstand(m.ort, ort) < 12. || m.hoch > 0. || w.ring.aufgaenge.iter().any(|a| abstand(m.ort, a.fuss) < 1.5);
                    assert!(
                        naeher || m.haltung == Haltung::Rennen,
                        "Saat {saat}: {} trödelt, {weit:.0} -> {:.0} m, {:?} {:?}",
                        m.name,
                        abstand(m.ort, ort),
                        m.haltung,
                        m.plan().front()
                    );
                }
            }
            for (x, (id, _)) in angekommen.iter_mut().zip(&wachen) {
                *x |= w.wer(*id).is_none_or(|m| m.tot().is_some() || abstand(m.ort, ort) < 14.);
            }
            da = angekommen.iter().filter(|x| **x).count();
            if da == 4 || w.banden.is_empty() || w.bau(tor).is_none_or(|t| t.wehr.as_ref().unwrap().bruch) {
                break;
            }
        }
        assert!(da >= 3, "Saat {saat}: nur {da} von 4 Wachen am Tor");
    }
}

/// The spears wait beside the ladder, not at its foot, and the bows are up there before long.
#[test]
fn am_fuss_der_leiter_steht_niemand_im_weg() {
    for saat in 0..12 {
        let mut w = dorf(saat, Some((saat % 2) as u8), 6, 21.6);
        let start = w.eingang();
        w.vorhaben = None;
        w.ueberfall(start, 7);
        let mut steht: std::collections::HashMap<u32, u32> = Default::default();
        for _ in 0..1500 {
            w.schritt();
            if w.banden.iter().all(|b| b.flieht) {
                break;
            }
            for m in w.leute.iter().filter(|m| w.schuetze(m) && m.tot().is_none() && m.gegner.is_none() && m.hoch <= 0.) {
                let n = steht.entry(m.id).or_default();
                *n = if m.haltung == Haltung::Stehen { *n + 1 } else { 0 };
                assert!(*n < 120, "Saat {saat}: {} steht seit zwölf Sekunden unten, {:?}", m.name, m.plan());
            }
        }
    }
}

/// A siege may take its time, but never stands still.
#[test]
fn waehrend_der_belagerung_geschieht_immer_etwas() {
    for saat in 0..12 {
        let mut w = dorf(saat, Some((saat % 2) as u8), 4, 21.6);
        let start = w.eingang();
        w.vorhaben = None;
        w.ueberfall(start, 5 + (saat % 4) as u16);
        let id = w.banden.last().unwrap().id;
        let (mut da, mut treffer, mut zuletzt, mut still) = (None, None, 0., 0f32);
        let mut leben: std::collections::HashMap<u32, f32> = w.leute.iter().map(|m| (m.id, m.leben())).collect();
        let ab = w.zeit;
        let mut ende = f32::MAX;
        for _ in 0..4000 {
            w.schritt();
            let t = (w.zeit - ab) as f32;
            let ist = |m: &leute::Mensch| m.rolle == Rolle::Raeuber(id);
            let tor = w.banden.iter().find(|b| b.id == id).and_then(|b| b.tor).and_then(|t| w.bau(t)).map(|b| b.ort);
            if da.is_none() && w.leute.iter().any(|m| ist(m) && tor.is_some_and(|o| abstand(o, m.ort) < 10.)) {
                (da, zuletzt) = (Some(t), t);
            }
            let mut was = w.pfeile.iter().any(|p| p.seit <= 0.05);
            for m in &w.leute {
                if m.leben() < leben.insert(m.id, m.leben()).unwrap_or(1.) - 0.01 {
                    treffer = treffer.or(Some(t));
                    was = true;
                }
                was |=
                    matches!(m.haltung, Haltung::Schlag | Haltung::Ramme | Haltung::Steigen | Haltung::Schuss) || ist(m) && matches!(m.haltung, Haltung::Faellen | Haltung::Heben);
            }
            if was {
                zuletzt = t;
            } else if da.is_some() {
                still = still.max(t - zuletzt);
            }
            if w.banden.iter().find(|b| b.id == id).is_none_or(|b| b.flieht) {
                ende = t;
                break;
            }
        }
        let da = da.unwrap_or(0.);
        println!("Saat {saat}: am Tor {da:.0}, erster Treffer nach {:.0}, Ende nach {:.0}, längste Stille {still:.0}", treffer.unwrap_or(f32::NAN) - da, ende - da);
        assert!(treffer.is_some_and(|t| t - da < 60.) && ende - da < 150. && still < 20., "Saat {saat}");
    }
}

/// The baker who took a spear and fell is missing at the oven, and at home.
#[test]
fn faellt_der_baecker_bleibt_der_ofen_kalt() {
    assert!((3..12).any(der_baecker_faellt), "er lebt noch");
}
/// False if the dice let him limp home.
fn der_baecker_faellt(saat: u64) -> bool {
    let mut w = dorf(saat, None, 1, 14.);
    // Keep newcomers away for the day too. A new family would put someone else at the oven.
    w.steuer.gefuehlt = regeln::steuer::HOECHSTSATZ as f32;
    // Children only besides: with idle hands about, one of them would take over.
    let alt = w.leute.iter().find(|m| w.ist_wache(m)).unwrap().id;
    w.leute.retain(|m| m.id == alt || m.wer == Wer::Kind);
    let ofen = w.stelle_hin(Art::Backstube, [44., 30.], 0.);
    let turm = w.bauten.iter().find(|b| b.art == Art::Wachturm).unwrap().id;
    let id = w.leute.iter().find(|m| w.ist_wache(m)).unwrap().id;
    w.befehl(Befehl::Umsetzen { mensch: id, bau: Some(ofen) }).unwrap();
    assert_eq!(w.haende(ofen), 1);
    w.befehl(Befehl::Umsetzen { mensch: id, bau: Some(turm) }).unwrap();
    let (koepfe, heim) = (w.dorf().filter(|m| m.tot().is_none()).count(), w.wer(id).unwrap().haushalt);
    let i = w.leute.iter().position(|m| m.id == id).unwrap();
    let m = &mut w.leute[i];
    (m.ort, m.drin) = ([24., 20.], None);
    m.stelle_leben(0.05);
    m.plan_abbrechen();
    m.pfad_verwerfen();
    w.ueberfall([24., 21.], 2);
    // Whoever could still limp home would: he cannot any more.
    for _ in 0..1200 {
        w.schritt();
        if let Some(m) = w.leute.iter_mut().find(|m| m.id == id && m.tot().is_none()) {
            m.stelle_leben(0.01);
        }
    }
    if w.wer(id).is_some_and(|m| m.tot().is_none()) {
        return false;
    }
    w.leute.iter_mut().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).for_each(|m| m.fort = true);
    for _ in 0..(TAG * 10.) as usize {
        w.schritt();
    }
    assert!(w.dorf().filter(|m| m.tot().is_none()).count() < koepfe);
    assert_eq!(
        (w.haende(ofen), w.haende(turm)),
        (0, 0),
        "{:?}",
        w.leute.iter().filter(|m| m.arbeit == Some(ofen) || m.arbeit == Some(turm)).map(|m| (m.id, &m.name, m.fest, m.tot())).collect::<Vec<_>>()
    );
    assert_eq!(w.bau(ofen).unwrap().lager()[Ware::Brot], 0);
    assert!(!w.graeber.is_empty());
    assert!(w.haushalt(heim).is_none_or(|h| h.trauer() > 0.), "daheim trauert niemand");
    w.bilanz().unwrap();
    true
}
