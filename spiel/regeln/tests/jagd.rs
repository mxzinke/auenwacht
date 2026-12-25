//! What the hunt with thrown orders has found (tests/hilfe/jagd.rs), each fault as small as it gets.
use regeln::{abbruch::BEDENKZEIT, leute::Tun, welt::Stelle, *};

fn lauf(w: &mut Welt, sekunden: f64) {
    let bis = w.zeit + sekunden;
    while w.zeit < bis {
        w.schritt();
    }
}
/// A free place for this near the square.
fn platz(w: &Welt, art: Art) -> Ort {
    let o = (0..900).map(|i| (14. + (i as f32).sqrt() * 1.5, i as f32 * 2.399)).map(|(r, a)| [r * a.sin(), r * a.cos()]);
    o.into_iter().find(|&o| w.pruefe(art, o, 0.).is_ok()).unwrap()
}
fn nennt(m: &Mensch, id: u32) -> bool {
    use leute::Wirkung::*;
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Abtragen(b) | Bauen(b) | Rein(b) | Gib(Stelle::Bau(b), ..) | Nimm(Stelle::Bau(b), ..)) if *b == id))
}

#[test]
fn ein_haus_das_weg_ist_nennt_niemand_mehr() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    w.zeit = 9. * 45.;
    let haus = w.stelle_hin(Art::Wohnhaus, platz(&w, Art::Wohnhaus), 0.);
    w.befehl(Befehl::Zuerst(haus)).unwrap();
    w.befehl(Befehl::Abriss(haus)).unwrap();
    let mut half = 0;
    while w.bau(haus).is_some() {
        half = half.max(w.leute.iter().filter(|m| nennt(m, haus)).count());
        assert!(w.zeit < 3. * TAG as f64, "it never comes down");
        w.schritt();
    }
    assert!(half > 1, "only {half} ever at work there");
    assert!(!w.leute.iter().any(|m| nennt(m, haus)));
    assert_eq!(w.zuerst, None);
    w.bilanz().unwrap();
}

#[test]
fn ein_anbau_bleibt_nicht_ohne_sein_haus() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    let hof = w.stelle_hin(Art::Bauernhof, platz(&w, Art::Bauernhof), 0.);
    let (ort, dreh) = w.anbauplaetze(Art::Acker)[0];
    let feld = w.stelle_hin(Art::Acker, ort, dreh);
    assert_eq!(w.bau(feld).unwrap().an, Some(hof));
    w.befehl(Befehl::Abriss(hof)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    assert!(w.bau(feld).unwrap().abriss);
    // Nothing new leans on what goes, and the field alone cannot be kept.
    assert!(!w.anbauplaetze(Art::Acker).iter().any(|p| w.pruefe(Art::Acker, p.0, p.1) == Ok(Some(hof))));
    assert!(w.pruefe(Art::Weide, ort, dreh) != Ok(Some(hof)));
    w.befehl(Befehl::Abriss(feld)).unwrap();
    assert!(!w.bau(feld).unwrap().abriss && !w.bau(hof).unwrap().abriss, "house and field stay together");
}

#[test]
fn nie_mehr_haende_als_plaetze() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    let turm = w.stelle_hin(Art::Wachturm, [21., 21.], 0.);
    let voll = Art::Wachturm.plan().haende as usize;
    let leute: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect();
    let setze = |w: &mut Welt, m: u32| w.befehl(Befehl::Umsetzen { mensch: m, bau: Some(turm) });
    assert!(leute.len() > voll);
    for &m in &leute[..voll] {
        setze(&mut w, m).unwrap();
    }
    w.befehl(Befehl::Abriss(turm)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    for &m in &leute[voll..] {
        setze(&mut w, m).unwrap_err();
    }
    w.befehl(Befehl::Abriss(turm)).unwrap();
    assert_eq!(w.haende(turm), voll);
}
