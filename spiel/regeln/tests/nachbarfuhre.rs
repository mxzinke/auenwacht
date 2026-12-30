//! A wagon from the neighbours: paid at once, two days on its way, and every piece of it comes over the road.
use regeln::nachbarfuhre::{LADUNG, TAGE};
use regeln::wunsch::Rang;
use regeln::*;

fn dorf(taler: i32) -> Welt {
    let mut w = Welt::neu(7);
    w.ohne_vorfaelle = true;
    (w.taler, w.rang) = (taler, Rang::Dorf);
    w
}
#[test]
fn die_fuhre_kommt_mit_dem_wagen_und_wird_abgeladen() {
    let mut w = dorf(400);
    let (n, preis) = (LADUNG[0].1 as u32, w.fuhrpreis(Ware::Stein).unwrap());
    let (vorher, taler, tag) = (w.bestand(Ware::Stein), w.taler, w.tag());
    w.befehl(Befehl::Fuhre(Ware::Stein)).unwrap();
    assert_eq!(w.taler, taler - preis);
    assert!(w.befehl(Befehl::Fuhre(Ware::Eisen)).is_err(), "eine nach der anderen");
    assert_eq!(w.bestand(Ware::Stein), vorher, "nichts herbeigezaubert");
    let (mut gesehen, mut halb, mut nah) = (false, false, false);
    let weit = |w: &Welt, m: &Mensch| abstand(m.ort, w.bauten[0].ort);
    while w.tag() < tag + TAGE + 1 && w.nachbarfuhre.da.is_some() {
        w.schritt();
        if let Some(m) = w.nachbarfuhre.da.as_ref().and_then(|f| f.mensch).and_then(|id| w.wer(id)) {
            assert!(w.tag() >= tag + TAGE, "zu früh");
            gesehen |= m.fuhre == leute::Fuhre::Ochse && weit(&w, m) > 40. && m.traegt() == Some((Ware::Stein, n as u16));
            nah |= weit(&w, m) < 40.;
            halb |= m.traegt().is_some_and(|t| t.1 < n as u16);
        }
    }
    assert!(gesehen && nah && halb, "vom Waldrand mit dem Ochsen bis vor die Burg, Arm für Arm: {gesehen} {nah} {halb}");
    w.bilanz().unwrap();
    let da = |w: &Welt| {
        w.bestand(Ware::Stein)
            + w.dinge.iter().filter(|d| d.ware == Ware::Stein).map(|d| d.menge as u32).sum::<u32>()
            + w.leute.iter().filter_map(|m| m.traegt()).filter(|t| t.0 == Ware::Stein).map(|t| t.1 as u32).sum::<u32>()
    };
    assert_eq!(da(&w), vorher + n, "alles ist angekommen");
    for _ in 0..TAG as usize * 3 {
        w.schritt();
    }
    assert!(!w.leute.iter().any(|m| m.name == "Fuhrmann"), "und er ist wieder fort");
    assert!(!w.dinge.iter().any(|d| d.ware == Ware::Stein), "die Träger haben es weggeräumt");
}
/// A way out, not a quarry: dear, and dearer each time.
#[test]
fn sie_ist_teuer_und_wird_teurer() {
    let mut w = dorf(1000);
    let p = w.fuhrpreis(Ware::Stein).unwrap();
    assert!(p >= 3 * Ware::Stein.wert() * LADUNG[0].1 as i32);
    w.befehl(Befehl::Fuhre(Ware::Stein)).unwrap();
    assert!(w.fuhrpreis(Ware::Stein).unwrap() > p);
    let mut arm = dorf(p - 1);
    assert!(matches!(arm.befehl(Befehl::Fuhre(Ware::Stein)), Err(bauen::Nein::Taler)));
    arm.rang = Rang::Hofdorf;
    arm.taler = 1000;
    assert!(arm.befehl(Befehl::Fuhre(Ware::Stein)).is_err(), "erst als Dorf");
}
