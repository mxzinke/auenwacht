//! Tearing down: think twice, and take it back whole.
use regeln::{
    abbruch::BEDENKZEIT,
    leute::{Tun, Wirkung},
    *,
};

/// A house with a family and full stores, a bakery with a baker.
fn dorf() -> (Welt, u32, u32) {
    let mut w = Welt::neu(1);
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    let hof = w.stelle_hin(Art::Bauernhof, [-24., 24.], 0.3);
    w.haushalte[0].haus = Some(haus);
    w.leute[1].arbeit = Some(hof);
    w.leute[1].fest = true;
    w.bau_mut(hof).unwrap().stelle_lager(Ware::Korn, 7);
    w.buch.rein[Ware::Korn as usize] += 7;
    (w, haus, hof)
}
fn lauf(w: &mut Welt, sekunden: f64) {
    let ab = w.zeit;
    while w.her(ab) < sekunden {
        w.schritt();
    }
}

#[test]
fn der_widerruf_bringt_haus_leute_und_waren_zurueck() {
    let (mut w, haus, hof) = dorf();
    assert!(w.will_frage(haus) && w.will_frage(hof));
    let vorher = |w: &Welt, id: u32| {
        let b = w.bau(id).unwrap();
        (b.fortschritt(), w.buch.raus[Ware::Korn as usize], b.abriss(), w.haushalte[0].haus, w.wer(1).map(|m| m.arbeit), w.leute[1].fest)
    };
    for id in [haus, hof] {
        let v = vorher(&w, id);
        w.befehl(Befehl::Abriss(id)).unwrap();
        assert_eq!(w.widerruf().map(|x| x.0), Some(id));
        lauf(&mut w, BEDENKZEIT * 0.8);
        assert!(w.bau(id).unwrap().fertig(), "still in use");
        w.befehl(Befehl::Abriss(id)).unwrap();
        assert!(w.widerruf().is_none() && !w.wird_abgerissen(id));
        lauf(&mut w, 2. * BEDENKZEIT);
        assert_eq!(vorher(&w, id), v);
    }
    w.bilanz().unwrap();
}

#[test]
fn nach_der_bedenkzeit_faellt_es_und_auch_dann_kehren_alle_heim() {
    let (mut w, haus, hof) = dorf();
    for id in [haus, hof] {
        w.befehl(Befehl::Abriss(id)).unwrap();
    }
    // The pause of a save file changes nothing.
    let mut w = Welt::laden(&w.speichern()).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    assert!(w.bau(haus).unwrap().abriss() && w.bau(hof).unwrap().abriss());
    assert!(w.haushalte[0].haus.is_none() && w.leute[1].arbeit.is_none());
    for id in [haus, hof] {
        w.befehl(Befehl::Abriss(id)).unwrap();
        assert!(!w.bau(id).unwrap().abriss());
    }
    assert_eq!(w.haushalte[0].haus, Some(haus));
    assert_eq!((w.leute[1].arbeit, w.leute[1].fest), (Some(hof), true));
    w.bilanz().unwrap();
}

/// Taken back while somebody already lifts the hammer: not another board comes off.
#[test]
fn nach_dem_widerruf_faellt_kein_brett_mehr() {
    for hof in [false, true] {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.zeit = 9. * 45.;
        let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
        w.befehl(Befehl::Abriss(haus)).unwrap();
        let dran = |w: &Welt| {
            w.leute.iter().any(|m| m.seit > 0. && matches!(m.plan().front(), Some(Tun::Tu(h, _, x)) if *h == m.haltung && match x { Wirkung::Abtragen(_) => !hof, Wirkung::Hof(_, auf) => hof && !auf, _ => false }))
        };
        while !dran(&w) {
            w.schritt();
            assert!(w.zeit < 4. * TAG as f64, "nobody comes");
        }
        w.befehl(Befehl::Abriss(haus)).unwrap();
        let stand = |w: &Welt| w.bau(haus).map(|b| if hof { b.hof_steht as f32 } else { b.fortschritt() }).unwrap();
        let vorher = stand(&w);
        // Clearing one piece takes two seconds. Later the yard is set up anew, once the house is whole again.
        for _ in 0..if hof { 25 } else { 600 } {
            w.schritt();
            let jetzt = stand(&w);
            assert!(jetzt >= vorher, "Hof {hof}: {vorher:?} -> {jetzt:?}");
        }
    }
}

#[test]
fn die_rueckgabe_stimmt_mit_dem_was_kommt() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    w.zeit = 9. * 45.;
    let sagt = w.abriss_folgen(haus).zurueck;
    assert!(sagt.summe() > 0);
    let vorher = [Ware::Stamm, Ware::Bretter, Ware::Stein].map(|x| w.buch.rein[x as usize]);
    w.befehl(Befehl::Abriss(haus)).unwrap();
    for _ in 0..30000 {
        w.schritt();
        if w.bau(haus).is_none_or(|b| b.fortschritt() <= 0.) {
            break;
        }
    }
    assert!(w.bau(haus).is_none_or(|b| b.fortschritt() <= 0.));
    for (i, x) in [Ware::Stein].into_iter().enumerate() {
        assert_eq!((w.buch.rein[x as usize] - vorher[i + 2]) as u16, sagt[x], "{x:?}");
    }
    w.bilanz().unwrap();
}

#[test]
fn eine_leere_baustelle_geht_ohne_frage() {
    let mut w = Welt::neu(1);
    w.offen = 10;
    let o = (0..900).find_map(|i| {
        let (s, c) = (i as f32 * 2.399).sin_cos();
        let r = 14. + (i as f32).sqrt() * 1.5;
        w.pruefe(Art::Wohnhaus, [r * s, r * c], 0.).is_ok().then_some([r * s, r * c])
    });
    w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort: o.unwrap(), dreh: 0. }).unwrap();
    let id = w.bauten.last().unwrap().id;
    assert!(!w.will_frage(id));
    w.befehl(Befehl::Abriss(id)).unwrap();
    lauf(&mut w, 1.);
    assert!(w.bau(id).is_none());
}

/// Pegged out, the pit half dug, two trunks there: given up it is gone with the click, not when somebody finds the time, and the trunks lie beside it.
#[test]
fn eine_aufgegebene_baustelle_ist_sofort_weg() {
    for (fortschritt, sofort) in [(0., true), (0.1, true), (0.3, false)] {
        let mut w = Welt::neu(1);
        (w.offen, w.ohne_vorfaelle) = (10, true);
        let ort =
            (0..900).map(|i| (14. + (i as f32).sqrt() * 1.5, i as f32 * 2.399)).map(|(r, a)| [r * a.sin(), r * a.cos()]).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok()).unwrap();
        w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. }).unwrap();
        let id = w.bauten.last().unwrap().id;
        let b = w.bau_mut(id).unwrap();
        b.stelle_bau(fortschritt, None);
        b.einlagern(Ware::Stamm, 2);
        w.buch.rein[Ware::Stamm as usize] += 2;
        let liegt = |w: &Welt| w.dinge.iter().filter(|d| d.ware == Ware::Stamm && abstand(d.ort, ort) < 12.).map(|d| d.menge).sum::<u16>();
        let vorher = liegt(&w);
        w.befehl(Befehl::Abriss(id)).unwrap();
        assert_eq!(w.bau(id).is_none(), sofort, "{fortschritt}");
        if sofort {
            assert!(w.widerruf().is_none());
            assert_eq!(liegt(&w), vorher + 2, "{fortschritt}");
        }
        w.bilanz().unwrap();
        lauf(&mut w, 60.);
        w.bilanz().unwrap();
    }
}

/// The axe called back at the shed of a falling house saves the house with it: no shed stands there leaning on nothing.
#[test]
fn der_anbau_ueberlebt_das_haupthaus_nicht() {
    let mut w = Welt::neu(1);
    let haus = w.stelle_hin(Art::Forsthuette, [21., 21.], 0.3);
    let anbau = w.stelle_hin(Art::Saege, [27., 21.], 0.3);
    w.bau_mut(anbau).unwrap().an = Some(haus);
    w.leute[1].arbeit = Some(anbau);
    let steht = |w: &Welt| [haus, anbau].map(|i| w.bau(i).is_some_and(|b| !b.abriss()));
    // The shed first by itself, then the whole house.
    for erst in [&[haus][..], &[anbau, haus]] {
        for &i in erst {
            w.befehl(Befehl::Abriss(i)).unwrap();
            // Give the second order while the shed is still there.
            lauf(&mut w, if i == anbau { 0.5 } else { BEDENKZEIT + 0.5 });
        }
        assert_eq!(steht(&w), [false, false]);
        w.befehl(Befehl::Abriss(anbau)).unwrap();
        assert_eq!(steht(&w), [true, true]);
        assert_eq!(w.leute[1].arbeit, Some(anbau));
    }
    // And the next click means it again.
    w.befehl(Befehl::Abriss(anbau)).unwrap();
    lauf(&mut w, BEDENKZEIT + 0.5);
    assert_eq!(steht(&w), [true, false]);
    w.bilanz().unwrap();
}

#[test]
fn nach_widerruf_erst_wieder_einziehen_wenn_das_dach_steht() {
    let (mut w, haus, _) = dorf();
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    w.befehl(Befehl::Abriss(haus)).unwrap();
    for _ in 0..20000 {
        w.schritt();
        if w.bau(haus).unwrap().fortschritt() < 0.6 {
            break;
        }
    }
    assert!(w.bau(haus).unwrap().fortschritt() < 0.6);
    w.befehl(Befehl::Abriss(haus)).unwrap();
    assert!(!w.bau(haus).unwrap().fertig());
    assert!(w.haushalte.iter().all(|h| h.haus != Some(haus)));
    w.bilanz().unwrap();
}

#[test]
fn widerruf_am_anbau_hebt_auch_den_spaeteren_auftrag_auf() {
    let mut w = Welt::neu(1);
    let haus = w.stelle_hin(Art::Forsthuette, [21., 21.], 0.);
    let saege = w.stelle_hin(Art::Saege, [27., 21.], 0.);
    w.bau_mut(saege).unwrap().an = Some(haus);
    w.befehl(Befehl::Abriss(haus)).unwrap();
    lauf(&mut w, BEDENKZEIT / 2.);
    w.befehl(Befehl::Abriss(saege)).unwrap();
    lauf(&mut w, BEDENKZEIT / 2. + 0.5);
    assert!(w.bau(saege).unwrap().abriss());
    w.befehl(Befehl::Abriss(saege)).unwrap();
    assert!(w.widerruf().is_none());
    lauf(&mut w, BEDENKZEIT);
    assert!([haus, saege].into_iter().all(|id| !w.bau(id).unwrap().abriss()));
}

#[test]
fn widerruf_besetzt_keine_stelle_mit_einem_toten() {
    let (mut w, _, hof) = dorf();
    let wer = w.leute[1].id;
    w.befehl(Befehl::Abriss(hof)).unwrap();
    lauf(&mut w, BEDENKZEIT + 0.5);
    assert_eq!(w.wer(wer).unwrap().arbeit, None);
    w.sterben(wer, welt::Tod::Kampf);
    w.befehl(Befehl::Abriss(hof)).unwrap();
    assert_eq!(w.wer(wer).unwrap().arbeit, None);
    w.bilanz().unwrap();
}
