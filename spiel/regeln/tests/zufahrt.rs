//! An unbroken cart track all the way in. Corners touching across water do not count.
use regeln::{Ort, Welt, abstand, gruendung::Aufbruch, hof::PLATZ};

fn pruefe(w: &Welt, saat: u64) {
    let l = &w.land;
    let ein = w.eingang();
    let fest = |f: usize| (l.pfad[f] >= 0.6 || l.belag[f] > 0) && w.karte_frei(l.ort(f));
    let start = l.feld(ein).unwrap();
    assert!(fest(start), "{saat}: Einfahrt im Gras bei {ein:?}");
    let mut da = vec![start];
    let mut gesehen = std::collections::HashSet::from([start]);
    while let Some(f) = da.pop() {
        let [x, z] = l.ort(f);
        for p in [[x - 1., z], [x + 1., z], [x, z - 1.], [x, z + 1.]] {
            if let Some(g) = l.feld(p)
                && fest(g)
                && gesehen.insert(g)
            {
                da.push(g);
            }
        }
    }
    let nah = |p: Ort, r| gesehen.iter().any(|&f| abstand(l.ort(f), p) < r);
    // The well blocks every field within two metres. The track must reach its walkable rim.
    assert!(nah(PLATZ, 3.), "{saat}: Dorfplatz abgeschnitten");
    assert!(nah(w.feuerstelle().unwrap().ort, 3.), "{saat}: Lager abgeschnitten");
    if l.orte.strassen.is_empty() {
        assert!(gesehen.iter().any(|&f| l.raster.zum_rand(l.ort(f)) < 1.), "{saat}: Weg endet vor dem Talrand");
    } else {
        assert!(
            l.orte.strassen.iter().any(|s| s.punkte.iter().any(|&o| abstand(o, ein) < 2.) && s.punkte.iter().any(|&o| abstand(o, PLATZ) > 100. && nah(o, 1.5))),
            "{saat}: kein Anschluss an die Landstraße"
        );
    }
}

#[test]
fn vom_lager_durch_den_pass() {
    for saat in (0..3).chain(8600..8632).chain([6701, 7398]) {
        pruefe(&Welt::gegruendet(saat, &Aufbruch::vorschlag(saat)), saat);
    }
}

#[test]
fn vom_lager_auf_die_landstrasse() {
    for saat in [5001, 5003, 5004, 8317, 9182] {
        pruefe(&Welt::gross_gegruendet(saat, &Aufbruch::vorschlag(saat)), saat);
    }
}

#[test]
fn kraemer_und_familie_kommen_auf_dem_weg() {
    for saat in [8613, 7398, 6701] {
        let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
        let ein = w.eingang();
        let vorher = w.land.pfad.clone();
        let alt = w.leute.len();
        assert!(w.beginne(regeln::vorfall::Sache::Tausch));
        w.familie_kommt(4);
        let neu: Vec<_> = w.leute[alt..].iter().map(|m| m.id).collect();
        assert_eq!(neu.len(), 5);
        for id in &neu {
            assert!(abstand(w.wer(*id).unwrap().ort, ein) < 4.);
        }
        for _ in 0..100 {
            w.schritt();
        }
        for id in neu {
            let m = w.wer(id).unwrap();
            assert!(abstand(m.ort, ein) > 5., "{saat}: {} bleibt am Eingang", m.name);
            assert!(
                [-1., 0., 1.].into_iter().any(|x| [-1., 0., 1.].into_iter().any(|z| w.land.feld([m.ort[0] + x, m.ort[1] + z]).is_some_and(|f| vorher[f] >= 0.6))),
                "{saat}: {} läuft bei {:?} neben dem Weg",
                m.name,
                m.ort
            );
        }
    }
}

#[test]
fn die_zufahrt_bleibt_beim_laden_und_alte_staende_kommen_ohne_aus() {
    let w = Welt::gegruendet(7398, &Aufbruch::vorschlag(7398));
    let stand = w.speichern();
    let neu = Welt::laden(&stand).unwrap();
    pruefe(&neu, 7398);
    let mut alt: serde_json::Value = serde_json::from_str(&stand).unwrap();
    assert!(alt["land"].as_object_mut().unwrap().remove("zufahrt").is_some());
    let geladen = Welt::laden(&alt.to_string()).unwrap();
    assert_eq!(geladen.eingang(), w.eingang());
    assert_eq!(geladen.einwohner(), w.einwohner());
}

#[test]
fn keine_strasse_endet_kurz_vor_dem_lager() {
    for saat in 5001..5005 {
        let w = Welt::gross_gegruendet(saat, &Aufbruch::vorschlag(saat));
        let (o, heim) = (&w.land.orte.strassen, w.land.zufahrt().to_vec());
        for (i, s) in o.iter().enumerate().skip(1) {
            for &p in [s.punkte.first(), s.punkte.last()].into_iter().flatten().filter(|p| abstand(**p, regeln::hof::PLATZ) < 60.) {
                let nah = o.iter().enumerate().filter(|x| x.0 != i).map(|x| &x.1.punkte).chain([&heim]).map(|z| regeln::strasse::naechster(z, p).0).fold(99., f32::min);
                assert!(regeln::strasse::naechster(&heim, p).0 < 1.5, "{saat}: Straße {i} endet bei {p:?}, {nah:.1} m neben der nächsten");
            }
        }
    }
}
