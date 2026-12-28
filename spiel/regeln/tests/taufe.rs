//! What the place is called, and what another name costs.
use regeln::bauen::Nein;
use regeln::befehl::UMTAUFEN;
use regeln::*;

fn heisst(w: &mut Welt, n: &str) -> Result<(), Nein> {
    w.befehl(Befehl::Name(n.into()))
}
#[test]
fn am_ersten_tag_umsonst_danach_fuer_taler() {
    let mut w = Welt::neu(1);
    let taler = w.taler;
    heisst(&mut w, "  Gänsewinkel ").unwrap();
    assert_eq!((w.ortsname(), w.taler), ("Gänsewinkel", taler));
    w.zeit = 1.3 * TAG as f64;
    w.taler = UMTAUFEN - 1;
    assert_eq!(heisst(&mut w, "Rübenau"), Err(Nein::Taler));
    assert_eq!((w.ortsname(), w.taler), ("Gänsewinkel", UMTAUFEN - 1));
    w.taler = UMTAUFEN;
    heisst(&mut w, "Rübenau").unwrap();
    assert_eq!((w.ortsname(), w.taler), ("Rübenau", 0));
    assert_eq!(w.woche()[kasse::Posten::Bauen as usize], -UMTAUFEN);
}
/// Nobody pays for the name the place has already, or for none.
#[test]
fn derselbe_name_und_keiner_kosten_nichts() {
    let mut w = Welt::neu(1);
    w.zeit = 1.3 * TAG as f64;
    w.taler = 500;
    let jetzt = w.ortsname().to_string();
    for n in [jetzt.as_str(), "", "   "] {
        assert!(heisst(&mut w, n).is_err());
    }
    assert_eq!(w.taler, 500);
    heisst(&mut w, &"Ä".repeat(60)).unwrap();
    assert_eq!(w.ortsname().chars().count(), befehl::NAMENSLAENGE);
}
