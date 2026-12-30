//! The dates at the top of the picture: what is coming, in order, and the feasts that are kept on their day.
use regeln::fest::Anlass;
use regeln::kalender::{self, WINTER};
use regeln::termine::{ERNTEDANK, JOHANNI, MAITANZ, Termin};
use regeln::*;

#[test]
fn der_naechste_termin_steht_vorn() {
    let mut w = Welt::neu(1);
    for tag in [0, 5, WINTER, kalender::JAHR - 1, kalender::JAHR + 9] {
        w.zeit = (tag as f64 + 0.5) * TAG as f64;
        let v = w.termine();
        assert!(v.windows(2).all(|x| x[0].0 <= x[1].0) && v.iter().all(|x| x.0 >= w.tag() && x.0 < w.tag() + kalender::JAHR), "{v:?}");
        // Each stands for the day of the year it is named after, and nobody has to be told twice when the winter begins.
        assert!(v.iter().all(|&(tag, t)| kalender::im_jahr(tag) == t.im()));
        assert_eq!(v.iter().filter(|x| x.1 == Termin::Winter).count(), 1);
    }
    // What is not there yet is not in the list.
    assert!(w.termine().iter().all(|x| !matches!(x.1, Termin::Reichstag | Termin::Jahrmarkt | Termin::Schur)));
}

#[test]
fn feste_liegen_auf_ihrem_tag_und_niemand_tanzt_hungrig() {
    let gefeiert = |im: u32, hunger: f32| {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.zeit = (kalender::im_jahre(1, im) as f64 + 7.9 / 24.) * TAG as f64;
        w.haushalte.iter_mut().for_each(|h| h.stelle_not(hunger, h.kalt()));
        for _ in 0..900 {
            w.schritt();
        }
        w.feier.as_ref().is_some_and(|f| f.anlass == Anlass::Kalender)
    };
    for im in [MAITANZ, JOHANNI, ERNTEDANK] {
        assert!(gefeiert(im, 0.), "kein Fest am {im}. Tag");
        assert!(!gefeiert(im, 1.5), "Tanz mit leerem Magen am {im}. Tag");
    }
    assert!(!gefeiert(MAITANZ + 1, 0.));
}

#[test]
fn ohne_einwohner_gibt_es_keinen_festaufbau() {
    for im in [MAITANZ, kalender::JAHRMARKT] {
        let mut w = Welt::neu(9);
        w.ohne_vorfaelle = true;
        w.zeit = (kalender::im_jahre(1, im) as f64 + 7.99 / 24.) * TAG as f64;
        assert!(w.termine().iter().any(|&(_, t)| t.fest()));
        let leute: Vec<_> = w.dorf().map(|m| m.id).collect();
        for id in leute {
            w.sterben(id, welt::Tod::Kaelte);
        }
        assert_eq!(w.einwohner(), 0);
        for _ in 0..15 {
            w.schritt();
        }
        assert!(w.feier.is_none(), "Fest trotz leerem Dorf am {}", kalender::Datum::von(w.tag()));
        assert!(!w.termine().iter().any(|&(_, t)| t.fest()));
    }
}
