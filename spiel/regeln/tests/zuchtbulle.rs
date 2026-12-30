//! The bull: on a rope to the pasture, calves and wool, now and then a walk through the town, and calves behind a dealer's wagon.
use regeln::bulle::{Bulle, KALB, KOPF, Lage, PREIS};
use regeln::vorhaben::Vorhaben;
use regeln::wunsch::Rang;
use regeln::*;

/// The bot's town at the end of a summer, with a market cross and all that comes before it.
fn flecken() -> Welt {
    let mut w = Welt::neu(7);
    (w.taler, w.rang, w.offen) = (400, Rang::Marktflecken, 99);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    for a in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus, Art::Marktkreuz] {
        let (ort, dreh) = w.vorhabenplaetze(a)[0];
        w.stelle_hin(a, ort, dreh);
    }
    for a in [Art::Bauernhof, Art::Weide] {
        // The nearest free ground, on a grid.
        let orte = (0..60).flat_map(|i| (0..60).map(move |j| [i as f32 * 2.5 - 75., j as f32 * 2.5 - 75.]));
        let ort = orte.filter(|&o| w.pruefe(a, o, 0.).is_ok()).min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]))).unwrap();
        w.stelle_hin(a, ort, 0.);
    }
    w.zeit = (1. + 9. / 24.) * TAG as f64;
    w
}
fn bis(w: &mut Welt, stunden: f32, mut fertig: impl FnMut(&mut Welt) -> bool) -> bool {
    let ende = w.zeit + (stunden / 24. * TAG) as f64;
    while w.zeit < ende {
        w.schritt();
        if fertig(w) {
            return true;
        }
    }
    false
}
fn bulle(w: &Welt) -> &Bulle {
    w.vieh.bulle.as_ref().unwrap()
}
/// Called and brought.
fn auf_der_weide() -> Welt {
    let mut w = flecken();
    assert!(bis(&mut w, 5., |w| w.vorhaben().contains(&Vorhaben::Zuchtbulle)), "keiner bringt einen");
    w.befehl(Befehl::Zuchtbulle).unwrap();
    assert!(bis(&mut w, 12., |w| bulle(w).lage == Lage::Weide), "{:?}", w.vieh);
    w
}
#[test]
fn er_kommt_am_strick_und_ohne_sprung() {
    let mut w = flecken();
    assert!(bis(&mut w, 5., |w| w.vorhaben().contains(&Vorhaben::Zuchtbulle)));
    let taler = w.taler;
    w.befehl(Befehl::Zuchtbulle).unwrap();
    assert_eq!(w.taler, taler - PREIS);
    let mut da = bulle(&w).gang.ort;
    assert!(bis(&mut w, 12., |w| {
        let o = bulle(w).gang.ort;
        assert!(abstand(o, da) < 0.35, "springt von {da:?} nach {o:?}");
        da = o;
        bulle(w).lage == Lage::Weide
    }));
    let b = w.bau(bulle(&w).weide).unwrap().clone();
    assert!(b.drin(da, 0.5), "steht bei {da:?}, die Weide bei {:?}", b.ort);
    // The dealer goes home, and there he stays, on the grass.
    assert!(bis(&mut w, 12., |w| !w.leute.iter().any(|m| m.gesicht == KOPF)));
    assert!(!w.vorhaben().contains(&Vorhaben::Zuchtbulle), "einer reicht");
    w.vieh.bulle.as_mut().unwrap().unruhe = -9.;
    assert!(!bis(&mut w, 24., |w| !b.drin(bulle(w).gang.ort, 0.3)));
}
#[test]
fn er_geht_spazieren_und_wird_geholt() {
    let mut w = auf_der_weide();
    w.zeit = (w.tag() as f64 + 1. + 8.5 / 24.) * TAG as f64;
    w.vieh.bulle.as_mut().unwrap().unruhe = 0.99;
    assert!(bis(&mut w, 2., |w| bulle(w).lage == Lage::Los), "bleibt brav");
    let weide = bulle(&w).weide;
    let mut weit = 0f32;
    let mut strick = false;
    let mitte = w.bau(weide).unwrap().ort;
    assert!(
        bis(&mut w, 24., |w| {
            weit = weit.max(abstand(bulle(w).gang.ort, mitte));
            strick |= matches!(bulle(w).lage, Lage::Strick(_));
            bulle(w).lage == Lage::Weide
        }),
        "{:?}",
        w.vieh
    );
    assert!(weit > 12., "nur {weit} m weit");
    assert!(strick, "keiner hat ihn geholt");
    // Let off the rope in the gate, the last step is his own.
    assert!(bis(&mut w, 0.5, |w| w.bau(weide).unwrap().drin(bulle(w).gang.ort, 0.)), "bleibt draußen: {:?}", bulle(&w).gang.ort);
}
#[test]
fn kaelber_kommen_wachsen_und_bringen_taler() {
    let mut w = auf_der_weide();
    let mut n = 0;
    assert!(
        bis(&mut w, 24. * 6., |w| {
            w.vieh.bulle.as_mut().unwrap().unruhe = 0.;
            n = n.max(w.vieh.kaelber.len());
            n > 0
        }),
        "kein Kalb"
    );
    let k = w.vieh.kaelber[0].id;
    let ende = 24. * 12.;
    assert!(
        bis(&mut w, ende, |w| {
            w.vieh.bulle.as_mut().unwrap().unruhe = 0.;
            w.vieh.kaelber.iter().any(|x| x.id == k && x.folgt.is_some())
        }),
        "keiner kauft es: {:?}",
        w.vieh.kaelber
    );
    assert!(w.vieh.verdient >= KALB);
    assert!(bis(&mut w, 48., |w| !w.vieh.kaelber.iter().any(|x| x.id == k)), "geht nicht mit");
    w.bilanz().unwrap();
}
#[test]
fn ohne_hirten_wird_er_frueher_unruhig() {
    let mut w = auf_der_weide();
    let mut z = w.clone();
    let weide = bulle(&w).weide;
    for (w, hirte) in [(&mut w, true), (&mut z, false)] {
        w.zeit = (w.tag() as f64 + 1. + 8.5 / 24.) * TAG as f64;
        w.vieh.bulle.as_mut().unwrap().unruhe = 0.;
        if !hirte {
            // Whoever could be sent there is ill.
            w.leute.iter_mut().for_each(|m| {
                m.erkranken();
                m.arbeit = m.arbeit.filter(|a| *a != weide);
            });
        }
        bis(w, 2., |_| false);
    }
    assert!(bulle(&z).unruhe > bulle(&w).unruhe * 2., "{} {}", bulle(&z).unruhe, bulle(&w).unruhe);
}
