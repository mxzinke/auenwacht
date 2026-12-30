//! Being liked is worth something, and not being liked costs something: taxes, volunteers, and in the end the people themselves.
use herrschaft::rotte::{Rottenbefehl, Truppenart};
use regeln::*;

fn dorf(laune: f32) -> Welt {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(laune, 0., h.verdrossen()));
    w
}
/// Everybody pays a glad lord, hardly anybody a hated one, and nobody jumps from one to the other.
#[test]
fn wer_mag_der_zahlt() {
    let zahlt = |l: f32| dorf(l).haushalte[0].zahlt();
    assert!(zahlt(0.5) == 1. && (0.6..0.8).contains(&zahlt(-0.2)) && zahlt(-1.) == 0.);
    assert!((-10..10).all(|i| zahlt(i as f32 / 10.) <= zahlt((i + 1) as f32 / 10.)));
    // What is owed for one good deed or one bad one counts more than the weather of the day.
    let mut w = dorf(-0.5);
    let h = &mut w.haushalte[0];
    h.stelle_stimmung(h.laune(), 0.5, h.verdrossen());
    assert_eq!(w.haushalte[0].zahlt(), 1.);
    let mut w = dorf(0.8);
    let h = &mut w.haushalte[0];
    h.stelle_stimmung(h.laune(), -0.5, h.verdrossen());
    assert!(w.haushalte[0].zahlt() <= 0.5);
    assert!(w.verschweigen().count() == 1);
    let taler = |l| dorf(l).steuer_vorschau(10).taler;
    assert!(taler(-0.6) < 0.5 * taler(0.5), "{} {}", taler(-0.6), taler(0.5));
}
/// Whoever is liked is followed. The others can be made to come, and that is remembered.
#[test]
fn freiwillige_und_gezwungene() {
    let gern = |l| dorf(l).freiwillige();
    let alle = dorf(0.).aufgebot().len();
    assert!(gern(0.5) == alle && gern(-0.61) == 0 && gern(-0.2) < alle, "{alle}: {} {} {}", gern(0.5), gern(-0.2), gern(-1.));
    let ruf = |l| {
        let mut w = dorf(l);
        w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Landsturm, zahl: 4, zwang: u8::MAX })).unwrap();
        let (herz, groll) = (w.unsere_rotten().last().unwrap().herz, w.haushalte.iter().filter(|h| h.dank() < 0.).count());
        (herz, groll)
    };
    assert_eq!(ruf(0.5).1, 0);
    assert!(ruf(-0.9).1 > 0 && ruf(-0.9).0 < ruf(0.5).0 - 0.2, "{:?} {:?}", ruf(-0.9), ruf(0.5));
}
/// One bad evening drives nobody away, a bad week does, and never the whole village at once.
#[test]
fn langer_unmut_vertreibt() {
    let mut w = dorf(0.);
    let mut erster = None;
    while w.tag() < 12 {
        w.schritt();
        // Fed and warm, only the lord they cannot stand any more.
        w.haushalte.iter_mut().for_each(|h| {
            h.stelle_not(0., 0.);
            h.wort_gehalten(false)
        });
        let packt = w.haushalte.iter().filter(|h| h.koffer()).count();
        assert!(packt <= 1 + w.haushalte.len() / 15, "{packt} auf einmal");
        if packt > 0 && erster.is_none() {
            erster = Some(w.tag());
        }
    }
    let laune: Vec<_> = w.haushalte.iter().map(|h| (h.laune(), h.verdrossen())).collect();
    assert!(erster.is_some_and(|t| t >= 4), "{erster:?} {laune:?}");
    // A good word in time, and the suitcase is unpacked.
    let mut h = w.haushalte[0].clone();
    h.stelle_stimmung(-0.5, h.dank(), 9);
    assert!(h.hat_genug());
    h.stelle_stimmung(0.1, h.dank(), h.verdrossen());
    assert!(!h.hat_genug());
}
/// It shows before anybody lies in bed, and the village knows why.
#[test]
fn man_sieht_es_kommen() {
    let mut w = dorf(0.5);
    let (gut, g) = (w.gesundheit(), w.beliebtheit());
    assert!(gut > 85. && (g - 75.).abs() < 0.1);
    w.haushalte.iter_mut().for_each(|h| h.stelle_not(1., 1.));
    assert!(w.gesundheit() < gut - 25. && !w.leute.iter().any(|m| m.krank()));
    w.haushalte.iter_mut().for_each(|h| h.gruende_festhalten(vec![(welt::Grund::Hunger, -0.55), (welt::Grund::Dach, 0.15)]));
    assert_eq!(w.beliebt_weil()[0].0, welt::Grund::Hunger);
    assert!(w.beliebtheit_zieht() < -20.);
}
