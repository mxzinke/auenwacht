//! The master from the road: comes for a big site, drives it on, leaves something on a roof and goes again.
use regeln::meister::*;
use regeln::wunsch::Rang;
use regeln::*;

/// A market town with a guest house and the bell tower half finished.
fn flecken() -> (Welt, u32) {
    let mut w = Welt::neu(7);
    (w.taler, w.rang) = (300, Rang::Marktflecken);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    for a in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus] {
        let (ort, dreh) = w.vorhabenplaetze(a)[0];
        w.stelle_hin(a, ort, dreh);
    }
    let b = w.bauten.iter_mut().find(|b| b.art == Art::Glockenturm).unwrap();
    b.stelle_bau(0.3, None);
    let id = b.id;
    w.zeit = (1. + 9. / 24.) * TAG as f64;
    (w, id)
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
fn bau(w: &mut Welt, id: u32) -> &mut Bau {
    w.bauten.iter_mut().find(|b| b.id == id).unwrap()
}
/// The site stays where it is.
fn halb(w: &mut Welt, id: u32) -> bool {
    bau(w, id).stelle_bau(0.3, None);
    true
}
fn phase(w: &Welt) -> Option<Phase> {
    w.baumeister.da.as_ref().map(|g| g.phase)
}
#[test]
fn er_kommt_nur_wenn_es_sich_lohnt() {
    let (mut w, id) = flecken();
    assert_eq!(w.meister_angebot(), Some((0, id)));
    let halb = w.bau(id).unwrap().fortschritt();
    bau(&mut w, id).stelle_bau(0.9, None);
    assert!(w.meister_angebot().is_none(), "für den Rest kommt keiner");
    bau(&mut w, id).stelle_bau(halb, None);
    w.rang = Rang::Dorf;
    assert!(w.meister_angebot().is_none(), "ins Dorf kommt keiner");
    w.rang = Rang::Marktflecken;
    w.taler = HANDGELD - 1;
    assert!(w.befehl(Befehl::Baumeister).is_err());
    w.bauten.retain(|b| b.art != Art::Gaestehaus);
    assert!(w.meister_angebot().is_none(), "ohne Bett kommt keiner");
}
/// With the cart up to the site, the work goes twice as fast, he sleeps upstairs, and a roof is another one afterwards.
#[test]
fn er_treibt_schmueckt_und_geht() {
    let (mut w, id) = flecken();
    w.befehl(Befehl::Baumeister).unwrap();
    assert_eq!(w.taler, 300 - HANDGELD);
    let wer = w.baumeister.da.as_ref().unwrap().mensch;
    assert_eq!(w.meister_treibt(id), 1., "unterwegs treibt er noch niemanden");
    assert!(bis(&mut w, 8., |w| phase(w) == Some(Phase::Baut)), "kommt nicht an");
    let (karren, _) = w.baumeister.da.as_ref().unwrap().karren.unwrap();
    assert!(abstand(karren, w.bau(id).unwrap().ort) < 9.);
    assert_eq!(w.meister_treibt(id), TRIEB);
    let gast = w.gasthaus().unwrap().id;
    // Half a town works on it. What he does at night is the question here, so there must be something left.
    assert!(bis(&mut w, 16., |w| halb(w, id) && w.wer(wer).unwrap().drin == Some(gast)), "schläft nicht im Gästehaus");
    assert_eq!(w.meister_treibt(id), 1., "im Schlaf treibt er niemanden");
    assert!(bis(&mut w, 14., |w| halb(w, id) && (6.98..7.).contains(&w.stunde())));
    let mut vorher = w.taler;
    assert!(bis(&mut w, 0.1, |w| w.taler < std::mem::replace(&mut vorher, w.taler)), "bekommt keinen Lohn");
    bau(&mut w, id).stelle_bau(1., None);
    assert!(bis(&mut w, 30., |w| w.geschmueckt() == 1), "auf dem Dach ist nichts: {:?}", w.baumeister.da);
    let b = w.bauten.iter().find(|b| b.schmuck.is_some()).unwrap();
    assert_eq!((b.art, b.schmuck.unwrap().wer), (Art::Gaestehaus, 0));
    assert!(bis(&mut w, 30., |w| w.wer(wer).is_none()), "geht nicht: {:?}", w.baumeister.da);
    assert!(bis(&mut w, 2., |w| w.baumeister.da.is_none()));
    assert!(w.meister_angebot().is_none(), "der nächste kommt erst in ein paar Tagen");
    assert_eq!(w.baumeister.reihe, 1);
    w.bilanz().unwrap();
}
#[test]
fn ohne_lohn_geht_er_ohne_schmuck() {
    let (mut w, id) = flecken();
    w.befehl(Befehl::Baumeister).unwrap();
    assert!(bis(&mut w, 8., |w| phase(w) == Some(Phase::Baut)));
    assert!(bis(&mut w, 30., |w| halb(w, id) && (6.98..7.).contains(&w.stunde())));
    w.taler = 0;
    assert!(bis(&mut w, 1., |w| { phase(w) == Some(Phase::Geht) }), "bleibt umsonst");
    assert!(bis(&mut w, 24., |w| w.baumeister.da.is_none()));
    assert!(w.geschmueckt() == 0 && w.taler >= 0);
}
