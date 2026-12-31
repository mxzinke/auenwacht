//! Only the player puts a chapel in the village.
use regeln::{Art::Kapelle, Befehl, Haltung, Ort, TAG, Welt, abstand, gruendung::Aufbruch};

fn platz(w: &Welt) -> Ort {
    let von = w.bauten[0].tuer();
    (0..4000)
        .map(|k| (5. + 0.015 * k as f32, k as f32 * 2.399))
        .map(|(r, a)| [von[0] + r * a.sin(), von[1] + r * a.cos()])
        .find(|&o| w.platz_in_der_hand(Kapelle, o, 0.))
        .expect("kein Platz für die Kapelle")
}

#[test]
fn erst_ab_20_und_nur_eine() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    for n in [5, 5, 1] {
        w.familie_kommt(n);
    }
    assert_eq!(w.einwohner(), 19);
    assert!(!w.erlaubt(Kapelle));
    w.familie_kommt(1);
    assert_eq!(w.einwohner(), 20);
    assert!(w.erlaubt(Kapelle));
    let ort = platz(&w);
    w.befehl(Befehl::Bau { art: Kapelle, ort, dreh: 0. }).unwrap();
    assert!(!w.erlaubt(Kapelle) && !w.hat(Kapelle));
    assert!(w.befehl(Befehl::Bau { art: Kapelle, ort: [ort[0] + 10., ort[1]], dreh: 0. }).is_err());
    let id = w.bauten.last().unwrap().id;
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert!(w.erlaubt(Kapelle));
}

#[test]
fn alter_stand_uebernimmt_nur_was_da_war() {
    let w = Welt::neu(5);
    let ort = platz(&w);
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    assert!(Welt::laden(&alt.to_string()).unwrap().bauten.iter().all(|b| b.art != Kapelle));
    alt["kapelle"] = serde_json::json!([ort, 0.37]);
    let v = Welt::laden(&alt.to_string()).unwrap();
    let mut v = Welt::laden(&v.speichern()).unwrap();
    assert_eq!(v.bauten.iter().filter(|b| b.art == Kapelle).count(), 1);
    let id = v.versetzbare_kapelle().unwrap();
    let b = v.bau(id).unwrap();
    assert_eq!((b.ort, b.dreh), (ort, 0.37));
    assert!(b.fertig() && v.reissbar(id));
    let neu = platz(&v);
    assert!(v.befehl(Befehl::Bau { art: Kapelle, ort: neu, dreh: 0. }).is_err());
    assert!(v.befehl(Befehl::KapelleVersetzen(ort, 0.)).is_err());
    assert!(v.hat(Kapelle));
    v.befehl(Befehl::KapelleVersetzen(neu, 0.)).unwrap();
    assert!(v.bau(id).is_none());
    let baustelle = v.bauten.last().unwrap();
    assert_eq!((baustelle.art, baustelle.ort), (Kapelle, neu));
    assert!(!baustelle.fertig());
    v.bilanz().unwrap();
}

#[test]
fn die_leute_bauen_sie_und_trauern_vor_der_tuer() {
    let mut w = Welt::neu(4);
    w.ohne_vorfaelle = true;
    for &(ware, n) in Kapelle.plan().preis {
        w.bauten[0].einlagern(ware, n);
        w.buch.rein[ware as usize] += n as i64;
    }
    let ort = platz(&w);
    w.befehl(Befehl::Bau { art: Kapelle, ort, dreh: 0. }).unwrap();
    for _ in 0..20000 {
        w.schritt();
        if w.hat(Kapelle) {
            break;
        }
    }
    let id = w.versetzbare_kapelle().expect("Kapelle nicht fertig");
    let tuer = w.bau(id).unwrap().tuer();
    while !(8. ..8.1).contains(&w.stunde()) {
        w.schritt();
    }
    w.haushalte[0].trauern(1.);
    let haus = w.haushalte[0].id;
    let mut besucht = std::collections::HashSet::new();
    while w.stunde() < 18. {
        w.schritt();
        // A horseman may be waiting right before the door: then they stand beside him.
        for m in w.dorf().filter(|m| m.haushalt == haus && m.haltung == Haltung::Trauern && abstand(m.ort, tuer) < 3.) {
            if (1. ..1. + regeln::SCHRITT).contains(&m.seit) {
                assert!(besucht.insert(m.id), "Zweiter Besuch am selben Tag");
            }
        }
    }
    assert!(!besucht.is_empty());
    w.bilanz().unwrap();
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert!(w.wird_abgerissen(id));
}

#[test]
fn erst_das_fertige_haus_troestet() {
    let mut w = Welt::neu(3);
    w.haushalte[0].trauern(1.);
    w.zeit = TAG as f64 * (23. / 24.) - 0.01;
    let ort = platz(&w);
    w.befehl(Befehl::Bau { art: Kapelle, ort, dreh: 0. }).unwrap();
    let mut v = w.clone();
    v.bauten.last_mut().unwrap().stelle_bau(1., None);
    w.schritt();
    v.schritt();
    assert_eq!(w.haushalte[0].trauer(), 0.75);
    assert_eq!(v.haushalte[0].trauer(), 0.6);
}

#[test]
fn niemand_trauert_auf_dem_leeren_platz() {
    use regeln::leute::Tun;
    let mut w = Welt::neu(4);
    w.ohne_vorfaelle = true;
    let alt = platz(&w);
    w.stelle_hin(Kapelle, alt, 0.);
    let neu = platz(&w);
    w.haushalte[0].trauern(1.);
    let besuch =
        |w: &Welt| w.dorf().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Schau(o) if *o == alt)) && m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Trauern, ..))));
    for _ in 0..12000 {
        w.schritt();
        if besuch(&w) {
            break;
        }
    }
    assert!(besuch(&w));
    w.befehl(Befehl::KapelleVersetzen(neu, 0.)).unwrap();
    w.schritt();
    assert!(!besuch(&w));
    w.bilanz().unwrap();
}
