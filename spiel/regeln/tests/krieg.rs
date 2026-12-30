//! What the others do to each other: an army on the road, smoke, another banner, and who inherits.
use regeln::herrschaft::Seite;
use regeln::herrschaft::gedaechtnis::Tat;
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::wesen::Trachten;
use regeln::herrschaft::zug::*;
use regeln::welt::Was;
use regeln::*;

/// The first one is hungry, bold and has eight spears; the second one a full barn and two.
fn land(saat: u64, friedlich: bool) -> Welt {
    let mut w = Welt::probeland(saat, None);
    let burg = w.bauten[0].id;
    (0..4).for_each(|_| w.familie_hin(3, burg));
    let platz = |ort| Platz { ort, dreh: 0., ..Default::default() };
    w.herrschaften_gruenden(&[platz([104., -100.]), platz([-104., -100.])], friedlich);
    for h in &mut w.herrschaften.liste {
        (h.wesen.ziel, h.naechste_tat, h.naechster_bote) = (Trachten::Taler, 0, 99);
    }
    let [a, b] = &mut w.herrschaften.liste[..] else { panic!() };
    (a.wesen.wagemut, a.buch.waffen, a.buch.einwohner, a.buch.essen, a.buch.taler) = (0.9, 8, 85., 20., 5.);
    (b.wesen.wagemut, b.wesen.ziel, b.buch.waffen, b.buch.taler) = (0.1, Trachten::Ruhe, 2, 150.);
    w
}
fn bis(w: &mut Welt, tage: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(tage * TAG / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
#[test]
fn einer_zieht_gegen_den_andern() {
    let mut w = land(1, false);
    // There is nothing to be had with us.
    for m in w.leute.iter_mut().filter(|m| m.rolle == leute::Rolle::Dorf && m.id != 0) {
        m.waffe = true;
        w.buch.rein[Ware::Waffen as usize] += 1;
    }
    w.tat_probe(0, Seite::Herr(1), Tat::Erbfeind);
    let gegen = Seite::Herr(1);
    assert!(bis(&mut w, 6., |w| w.herrschaften.zuege.iter().any(|z| z.gegen == gegen)), "{:?}", w.erwaegt_gegen(0, 1));
    let seit = w.zeit;
    assert!(bis(&mut w, 2., |w| w.herrschaften.zuege.iter().any(|z| z.stand == Zugstand::Marsch)), "{:?}", w.herrschaften.zuege);
    assert!(w.zeit - seit >= TAG as f64);
    w = Welt::laden(&w.speichern()).unwrap();
    let vorher: f32 = w.herrschaften.liste.iter().map(|h| h.buch.taler).sum();
    assert!(bis(&mut w, 0.5, |w| w.herrschaften.zuege.iter().any(|z| z.stand == Zugstand::Rueckweg)));
    let z = w.herrschaften.zuege.iter().find(|z| z.gegen == gegen).unwrap().clone();
    println!("{:?}, {} von {} gehen heim, {:?} und {} Taler", z.ausgang, z.heim, z.koepfe, z.beute.paare().collect::<Vec<_>>(), z.taler);
    if z.ausgang == Ausgang::Gelungen {
        assert!(w.herrschaften.liste[1].dorf.bauten.iter().any(|b| b.brand() > 0.), "kein Rauch");
        assert!(z.taler > 0 || z.beute.summe() > 0);
    }
    assert!(w.gunst_von(1, Seite::Herr(0)) < -1.);
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Herrenkrieg(..))));
    assert!(bis(&mut w, 1., |w| w.herrschaften.liste[0].buch.fort == 0));
    let nachher: f32 = w.herrschaften.liste.iter().map(|h| h.buch.taler).sum();
    assert!(nachher < vorher + 90., "Taler aus dem Nichts: {vorher} {nachher}");
    w.bilanz().unwrap();
}
#[test]
fn im_frieden_zieht_keiner() {
    let mut w = land(1, true);
    w.herren_allein(24);
    assert!(w.herrschaften.zuege.is_empty() && !w.meldungen.iter().any(|m| matches!(m.was, Was::Herrenzug(..))));
}
/// Years pass for them as well, and nobody stays without a lord.
#[test]
fn haeuser_werden_alt() {
    let mut w = land(2, true);
    let alter: Vec<u8> = w.herrschaften.liste.iter().map(|h| h.haus.herr.alter).collect();
    // The only child of the second house lives with us.
    let h = &mut w.herrschaften.liste[1].haus;
    (h.herr.alter, h.gatte) = (75, None);
    h.kinder.truncate(1);
    if h.kinder.is_empty() {
        h.kinder.push(h.herr.clone());
    }
    (h.kinder[0].alter, h.kinder[0].vergeben) = (20, Some(Seite::Wir));
    w.herren_allein(kalender::JAHR * 8);
    assert!(w.herrschaften.geerbt == [1] && w.anspruch_auf(1), "{:?}", w.herrschaften.liste[1].haus);
    for (h, a) in w.herrschaften.liste.iter().zip(alter) {
        println!("{}: {:?}", h.name, h.haus);
        assert!(!h.haus.herr.name.is_empty() && h.haus.herr.alter != a && h.haus.kinder.len() < 4);
    }
}
