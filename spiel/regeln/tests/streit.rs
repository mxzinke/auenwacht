//! A quarrel has a ground in the village, the verdict shows at once, comes up again once within days, and can be made good.
use regeln::{
    faelle::{FAELLE, Woran},
    gelegenheit::*,
    herrschaft::rotte::{Rottenbefehl, Truppenart},
    nachspiel::{Ausweg, Wo},
    welt::Was,
    *,
};

/// Three that nothing in the village could be the ground of: they stay for old saves and never come by themselves.
const OHNE: [usize; 3] = [52, 83, 141];

#[test]
fn jeder_streit_hat_einen_grund() {
    for (k, f) in FAELLE.iter().enumerate() {
        assert_eq!(f.woran.is_empty(), f.danach || OHNE.contains(&k), "Fall {k}");
        // The season alone is only a ground where the case names one.
        if f.woran == [Woran::Zeit] {
            assert!(f.wenn.iter().any(|w| matches!(w, faelle::Wenn::Jahr(_) | faelle::Wenn::NichtWinter | faelle::Wenn::Nass)), "Fall {k}");
        }
    }
}
fn neu(w: &Welt, gelesen: &mut u64) -> Vec<Was> {
    let n = (w.gemeldet - *gelesen) as usize;
    *gelesen = w.gemeldet;
    w.meldungen.iter().rev().take(n).map(|m| m.was.clone()).collect()
}
/// In the running village: never two at once, none in the first ten minutes, and every one says what is behind it.
#[test]
fn einer_nach_dem_andern_und_mit_grund() {
    let mut n = 0;
    for saat in [2, 5001] {
        let mut w = Welt::neu(saat);
        while w.tag() < 4 {
            w.schritt();
            assert!(w.offene_fragen() <= 1, "zwei Fragen zugleich");
            if let Some(g) = w.gelegenheiten().first().filter(|g| matches!(g.was, Fall::Dorf(_))) {
                assert!(w.spielzeit() >= (TAG * 7.4 / 24.) as f64 + 600., "zu früh: {:?}", g.was);
                let Fall::Dorf(k) = g.was else { unreachable!() };
                assert!(g.woran.is_some() || FAELLE[k as usize].danach, "{:?} ohne Grund", g.was);
                if g.steht > 20. {
                    let id = g.id;
                    let k = (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(w.gelegenheit(id).unwrap(), k)).unwrap();
                    w.befehl(Befehl::Urteil { frage: id, weg: k }).unwrap();
                    n += 1;
                }
            }
        }
    }
    assert!(n >= 6, "nur {n} Streits in acht Tagen");
}
/// A village with a quarrel about the landing stage between two houses, decided for the first of them.
fn entschieden() -> (Welt, u32, u32) {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    let mut v: Vec<(u32, u32)> = vec![];
    for m in w.dorf().filter(|m| m.tauglich() && m.id != 0) {
        if !v.iter().any(|x| x.1 == m.haushalt) {
            v.push((m.id, m.haushalt));
        }
    }
    let (a, b) = (v[0], v[1]);
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(0.3, 0., h.verdrossen()));
    let mut g = Gelegenheit::neu(Fall::Dorf(107), a.0)
        .mit(b.0)
        .drang(Drang::Jetzt)
        .weg(Weg::neu(&[Folge::Dank(Seite::Er, 0.3), Folge::Dank(Seite::Sie, -0.3), Folge::Bund(-0.3)]))
        .weg(Weg::neu(&[Folge::Bund(0.2)]));
    g.woran = Some(Woran::NurEins(Art::Fischer));
    w.ohne_vorfaelle = false;
    assert!(w.anmelden(g));
    // Whatever else comes up meanwhile is settled and out of the way.
    while w.gelegenheiten().first().is_none_or(|g| g.was != Fall::Dorf(107)) {
        if let Some(g) = w.gelegenheiten().first() {
            let weg = (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(g, k)).unwrap();
            w.befehl(Befehl::Urteil { frage: g.id, weg }).unwrap();
        }
        w.schritt();
    }
    w.ohne_vorfaelle = true;
    let id = w.gelegenheiten()[0].id;
    assert_eq!(w.gelegenheiten()[0].was, Fall::Dorf(107));
    let vorher = [a.1, b.1].map(|h| w.haushalt(h).unwrap().laune());
    w.befehl(Befehl::Urteil { frage: id, weg: 0 }).unwrap();
    // Here both of them come back to it, and as early as can be.
    let tag = w.tag();
    w.regie.nachspiele.iter_mut().for_each(|n| (n.stumm, n.ab) = (false, tag + 2));
    // At once: hearts and clouds, and the moods move.
    assert!(w.regungen().any(|r| r.mensch == a.0 && r.froh) && w.regungen().any(|r| r.mensch == b.0 && !r.froh));
    assert!(w.haushalt(a.1).unwrap().laune() > vorher[0] && w.haushalt(b.1).unwrap().laune() < vorher[1]);
    (w, a.1, b.1)
}
fn tage(w: &mut Welt, n: u32) -> Vec<Was> {
    let (bis, mut gelesen, mut v) = (w.tag() + n, w.gemeldet, vec![]);
    while w.tag() < bis {
        w.schritt();
        v.extend(neu(w, &mut gelesen));
    }
    v
}
/// It comes up again, once for each of the two, within four days, and names the old matter.
#[test]
fn es_kommt_einmal_wieder() {
    let (mut w, _, _) = entschieden();
    // A landing stage that is not there cannot be missing: without this the ground would be gone at once.
    w.regie.nachspiele.iter_mut().for_each(|n| n.woran = None);
    let v = tage(&mut w, 5);
    let da: Vec<_> = v.iter().filter_map(|x| if let Was::Nachspiel(f, wo, n, froh) = x { Some((*f, *wo, n.clone(), *froh)) } else { None }).collect();
    println!("{da:?}");
    assert_eq!(da.iter().filter(|x| x.3).count(), 1, "{da:?}");
    assert_eq!(da.iter().filter(|x| !x.3).count(), 1, "{da:?}");
    assert!(da.iter().all(|x| x.0 == Fall::Dorf(107) && x.2.split('|').count() == 3));
    // And then it is over.
    assert!(!tage(&mut w, 5).iter().any(|x| matches!(x, Was::Nachspiel(..))));
    assert!(w.regie.nachspiele.is_empty());
}
/// Whoever was turned down stays at home when the lord calls, whoever was helped comes.
#[test]
fn beim_aufgebot() {
    let (mut w, a, b) = entschieden();
    w.regie.nachspiele.iter_mut().for_each(|n| (n.woran, n.tag) = (None, 0));
    while w.tag() < 1 || w.stunde() < 7. {
        w.schritt();
        w.regie.nachspiele.iter_mut().for_each(|n| n.kam = None);
    }
    let gern = |w: &Welt, h: u32| w.dorf().filter(|m| m.haushalt == h && m.wer != Wer::Kind).all(|m| w.kommt_gern(m));
    assert!(gern(&w, a) && !gern(&w, b));
    let mut gelesen = w.gemeldet;
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Landsturm, zahl: 4, zwang: 0 })).unwrap();
    assert!(neu(&w, &mut gelesen).iter().any(|x| matches!(x, Was::Nachspiel(_, Wo::Aufgebot, _, _))));
}
/// The ways out: help them the next time, see to what was behind it, dance.
#[test]
fn es_gibt_einen_ausweg() {
    // A feast.
    let (mut w, _, b) = entschieden();
    w.regie.nachspiele.iter_mut().for_each(|n| n.woran = None);
    w.feste(fest::Anlass::Wein);
    let v = tage(&mut w, 2);
    assert!(v.iter().any(|x| matches!(x, Was::Vergessen(_, _, Ausweg::Fest))), "{v:?}");
    assert!(w.haushalt(b).unwrap().dank() >= 0. && w.nachspiel(b).is_none());
    // What was missing is there. In this village there is no landing stage at all, so the quarrel about the only one is void.
    let (mut w, _, b) = entschieden();
    let v = tage(&mut w, 2);
    assert!(v.iter().any(|x| matches!(x, Was::Vergessen(_, _, Ausweg::Behoben))), "{v:?}");
    assert!(w.nachspiel(b).is_none());
    // Helped the next time.
    let (mut w, _, b) = entschieden();
    let wer = w.regie.nachspiele.iter().find(|n| n.haus == b).unwrap().mensch;
    w.ohne_vorfaelle = false;
    assert!(w.anmelden(Gelegenheit::neu(Fall::Markt(200), wer).drang(Drang::Jetzt).weg(Weg::neu(&[Folge::Dank(Seite::Er, 0.3)])).weg(Weg::neu(&[]))));
    let id = loop {
        w.schritt();
        if let Some(g) = w.gelegenheiten().iter().find(|g| g.was == Fall::Markt(200)) {
            break g.id;
        }
    };
    w.befehl(Befehl::Urteil { frage: id, weg: 0 }).unwrap();
    assert!(w.nachspiel(b).is_none() && w.haushalt(b).unwrap().dank() > 0.);
}
/// Loaded in the middle of it, it goes on just the same.
#[test]
fn gespeichert_mitten_im_groll() {
    let (mut w, _, _) = entschieden();
    let mut x = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(x.regie.nachspiele, w.regie.nachspiele);
    assert_eq!(tage(&mut w, 3).len(), tage(&mut x, 3).len());
    // And one from before has none.
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    alt["regie"].as_object_mut().unwrap().retain(|k, _| k != "nachspiele" && k != "regungen");
    assert!(Welt::laden(&alt.to_string()).unwrap().regie.nachspiele.is_empty());
}
