//! Whole lands: that they hang together, and that a village lives in one.
use regeln::*;
use std::sync::OnceLock;

fn land() -> &'static Welt {
    static W: OnceLock<Welt> = OnceLock::new();
    W.get_or_init(|| Welt::gross(5001))
}
#[test]
fn ein_grosses_land_haengt_zusammen() {
    let w = land();
    let l = &w.land;
    assert_eq!((l.n(), l.hoehe.len()), (1024, 1025 * 1025));
    assert!(l.raster.ecke().iter().all(|k| k % 32. == 0.), "die Ecke liegt auf einer Kachel des Bildes");
    assert!((16..=20).contains(&l.gebiete.len()), "{} Gebiete", l.gebiete.len());
    assert!((3..=5).contains(&l.orte.sitze.len()), "zwei bis vier Herrschaften und wir");
    assert_eq!(l.orte.fundorte.len(), 12);
    for (i, s) in l.orte.sitze.iter().enumerate() {
        assert_eq!((s.besitzer as usize, l.besitzer(s.gebiet)), (i + 1, s.besitzer));
        assert_eq!(l.gebiet(s.dorf.ort), s.gebiet, "{}", s.name);
        assert!(s.mangel != s.ueberfluss && l.orte.sitze.iter().any(|t| t.ueberfluss == s.mangel), "{}", s.name);
        assert!(l.orte.sitze.iter().filter(|t| t.boden == s.boden).count() == 1, "zwei auf demselben Boden");
    }
    for g in 0..l.gebiete.len() {
        assert!(!l.gebiete[g].name.is_empty() && !l.angrenzend(g).is_empty());
        let u = l.umriss(g);
        assert!(u[0].windows(2).all(|w| abstand(w[0], w[1]) < 4.), "die Linie springt");
    }
}
#[test]
fn kein_name_steht_zweimal_auf_der_karte() {
    for saat in 0..4 {
        let w = Welt::gross(saat);
        let mut namen: Vec<_> = w.land.gebiete.iter().map(|g| g.name.as_str()).chain(w.land.orte.weiler.iter().map(|d| d.name.as_str())).collect();
        let alle = namen.len();
        namen.sort();
        namen.dedup();
        assert_eq!(namen.len(), alle, "Saat {saat}: {namen:?}");
    }
}
#[test]
fn ein_grosser_stand_kommt_heil_zurueck() {
    let text = land().speichern();
    let w = Welt::laden(&text).unwrap();
    assert_eq!(w.land.n(), 1024);
    assert!(w.speichern() == text, "beim Laden ändert sich nichts");
}
#[test]
fn ein_tag_im_grossen_land() {
    let mut w = Welt::laden(&land().speichern()).unwrap();
    for _ in 0..(TAG * 10.) as usize {
        w.schritt();
    }
    w.bilanz().unwrap();
    assert!(w.leute.iter().filter(|m| m.tot().is_none()).count() >= 24);
}
/// Whoever founds a village finds the land that was on the map before.
#[test]
fn gegruendet_wird_im_selben_land() {
    let (w, l) = (Welt::gross_gegruendet(5001, &gruendung::Aufbruch::vorschlag(5001)), &land().land);
    assert!(w.lagerplatz() && !w.zelte().is_empty());
    assert_eq!(w.land.raster, l.raster);
    assert!(w.land.orte.sitze.len() == l.orte.sitze.len() && w.land.orte.gebiete.0 == l.orte.gebiete.0);
    assert!(w.land.orte.sitze.iter().zip(&l.orte.sitze).all(|(a, b)| a.name == b.name && a.dorf == b.dorf && a.burg == b.burg));
}
