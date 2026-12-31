//! Follow each intruder from one step to the next, including the last step before removal.
use regeln::leute::{Rolle, Tun, Wirkung};
use regeln::*;

fn gedeckt(w: &Welt, o: Ort) -> bool {
    let baeume = w.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.4 && abstand(o, b.ort) < 6.);
    w.land.raster.zum_rand(o) < 1. || baeume.clone().any(|b| abstand(o, b.ort) < 2.5) && baeume.count() >= 3
}

#[test]
fn keiner_verschwindet_auf_der_wiese() {
    let mut fehler = vec![];
    for saat in 0..24 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        w.zeit = TAG as f64 * 22.999 / 24.;
        let start = w.versteck();
        w.vorhaben = Some(nacht::Vorhaben { start, koepfe: 0, frueh: false });
        while w.vorhaben.is_some() {
            w.schritt();
        }
        let dieb = w.leute.iter().find(|m| w.ist_dieb(m)).unwrap().id;
        if saat % 3 == 1 {
            w.befehl(Befehl::Haltet(dieb)).unwrap();
        }
        // Daybreak just as they start back to their camp in the open.
        if saat % 3 == 2 {
            w.zeit = TAG as f64 * (1. + 4.999 / 24.);
            w.ueberfall(w.eingang(), 3);
            let b = w.banden.last_mut().unwrap();
            (b.flieht, b.verkuendet) = (true, true);
        }
        let ids: Vec<_> = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(i) if w.banden.iter().any(|b| b.id==i && b.lager.is_none()))).map(|m| m.id).collect();
        let mut geladen = false;
        for _ in 0..3600 {
            let vorher: Vec<_> = ids.iter().filter_map(|&id| w.wer(id)).filter(|m| m.tot().is_none()).map(|m| (m.id, m.ort)).collect();
            if vorher.is_empty() {
                break;
            }
            if !geladen && saat % 4 == 0 && w.wer(dieb).is_some_and(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Fort)))) {
                w = Welt::laden(&w.speichern()).unwrap();
                geladen = true;
            }
            w.schritt();
            for (id, o) in vorher {
                match w.wer(id) {
                    None if !gedeckt(&w, o) => fehler.push(format!("Tal {saat}, {id} bei {o:?} verschwunden")),
                    Some(m) if abstand(m.ort, o) > 0.7 => fehler.push(format!("Tal {saat}, {id} springt von {o:?} nach {:?}", m.ort)),
                    _ => {}
                }
            }
        }
        for m in ids.iter().filter_map(|&id| w.wer(id)).filter(|m| m.tot().is_none()) {
            fehler.push(format!("Tal {saat}, {} noch bei {:?}, {:?}", m.id, m.ort, m.plan()));
        }
        w.bilanz().unwrap();
    }
    assert!(fehler.is_empty(), "{} Fehler\n{}", fehler.len(), fehler.join("\n"));
}

#[test]
fn auch_beim_nachbarn_ist_der_sammelplatz_kein_ausgang() {
    use regeln::herrschaft::platz::Platz;
    for saat in 1..=4 {
        let mut w = Welt::probeland(saat, None);
        w.herrschaften_gruenden(&[Platz { ort: [104., -100.], dreh: -0.8, ..Default::default() }], false);
        w.sie_kommen(0, 4);
        for _ in 0..3200 {
            if w.herrschaften.zuege[0].bande.is_some() {
                break;
            }
            w.schritt();
        }
        let b = w.herrschaften.zuege[0].bande.unwrap();
        w.banden.iter_mut().find(|x| x.id == b).unwrap().flieht = true;
        let mut da = vec![];
        for _ in 0..3000 {
            da = w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(b) && m.tot().is_none()).map(|m| (m.id, m.ort)).collect();
            if da.is_empty() {
                break;
            }
            w.schritt();
            for &(id, o) in &da {
                if w.wer(id).is_none() {
                    assert!(gedeckt(&w, o), "Tal {saat}, {id} bei {o:?}");
                }
            }
        }
        assert!(da.is_empty(), "Tal {saat}: {da:?}");
        if let Some(z) = w.herrschaften.zuege.iter().find(|z| z.bande == Some(b)) {
            assert!(z.heim <= 4, "Tal {saat}: {} Heimkehrer", z.heim);
        }
        w.bilanz().unwrap();
    }
}
