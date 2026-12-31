//! The director: never too much at once, nothing twice, silent when it matters, and every question is worth asking.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "hilfe/wert.rs"]
#[allow(dead_code)]
mod wert;
use regeln::{
    faelle::{FAELLE, Mit},
    gelegenheit::*,
    regisseur::{MIT_FRIST, OFFEN},
    welt::Was,
    *,
};
use std::collections::HashSet;

/// Three days in three valleys, the lord answers now and then, and another one never does. What the market brings is another wagon every time.
#[test]
fn nie_zu_viel_auf_einmal_und_nichts_zweimal() {
    for (saat, stumm) in [(2, false), (5001, false), (5017, true)] {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        (s.tuechtig, s.bedenkt, s.uebergeht) = (true, 20., stumm);
        let (mut gefragt, mut gelesen) = (vec![], 0);
        while w.tag() < 4 {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if w.takt % 10 != 0 {
                continue;
            }
            let neu = (w.gemeldet - gelesen) as usize;
            gelesen = w.gemeldet;
            gefragt.extend(w.meldungen.iter().rev().take(neu).filter_map(|m| if let Was::Frage(f, _) = &m.was { Some(*f) } else { None }).filter(|f| !matches!(f, Fall::Markt(_))));
            assert!(w.gelegenheiten().len() <= OFFEN && w.gelegenheiten().iter().filter(|g| g.frist.is_some()).count() <= MIT_FRIST);
            for g in w.gelegenheiten() {
                assert!(w.wer(g.mensch).is_some_and(|m| m.tot().is_none()), "{:?} ohne Fragenden", g.was);
                assert!(!g.namen.is_empty() && g.zweiter.is_none_or(|_| g.namen.contains('|')), "{:?} nennt niemanden", g.was);
            }
        }
        let verschieden: HashSet<_> = gefragt.iter().collect();
        println!("Tal {saat}: {} Fragen in vier Tagen: {gefragt:?}", gefragt.len());
        assert_eq!(verschieden.len(), gefragt.len(), "Tal {saat}: etwas kam zweimal");
        assert!(gefragt.len() >= if stumm { 6 } else { 10 }, "Tal {saat}: nur {} Fragen", gefragt.len());
    }
}
/// The lord is asked by the clock on his wall. However fast he lets the days go by, minutes lie between two questions, whoever asks them.
#[test]
fn schnelle_tage_bringen_nicht_mehr_fragen() {
    for eile in [1f32, 4.] {
        let (mut w, mut s) = (Welt::neu(5001), spieler::Suche::default());
        (s.tuechtig, s.bedenkt, w.eile) = (true, 20., eile);
        let (mut gefragt, mut gelesen, mut andere) = (0, 0, HashSet::new());
        while w.takt < (eile * 3600. / SCHRITT) as u64 {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            // Whoever asks counts: the case in the lane and the wish as well.
            andere.extend(w.vorfall_fragt().map(|v| (true, v.id)));
            andere.extend(w.bitten.iter().filter(|b| !b.still).map(|b| (false, b.id)));
            if w.takt % 10 == 0 {
                let neu = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
                gelesen = w.gemeldet;
                gefragt += w.meldungen.iter().rev().take(neu).filter(|m| matches!(&m.was, Was::Frage(f, _) if !matches!(f, Fall::Markt(_)))).count();
            }
        }
        println!("Tempo {eile}: {gefragt} Fragen und {} von anderen in einer Stunde", andere.len());
        let gefragt = gefragt + andere.len();
        assert!((6..=17).contains(&gefragt), "Tempo {eile}: {gefragt} Fragen in einer Stunde");
    }
}
/// Benches, swings and grindstones: they see to that themselves, and what is owed is paid without a nod from the lord.
#[test]
fn kleinkram_fragt_niemand() {
    let mut w = Welt::neu(2);
    let frei: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).collect();
    let taler = w.taler;
    let g = Gelegenheit::neu(Fall::Dorf(faelle::RUECKZAHLUNG), frei[0]).mit(frei[1]).weg(Weg::neu(&[Folge::Taler(4)])).weg(Weg::neu(&[])).von_bis(10., 5000.);
    assert!(w.anmelden(g));
    for _ in 0..20_000 {
        w.schritt();
        let klein = |f: Fall| matches!(f, Fall::Dorf(k) if faelle::UNTER_SICH.contains(&k));
        assert!(!w.gelegenheiten().iter().any(|g| klein(g.was)));
        if let Some(u) = w.urteil(Fall::Dorf(faelle::RUECKZAHLUNG)) {
            assert!(u.weg == Some(0) && w.taler >= taler, "die Taler sind nicht da");
            return;
        }
    }
    panic!("niemand zahlt zurück");
}
/// Two ways somebody would go, a price, and something that stays: judged from the numbers.
#[test]
fn jede_frage_lohnt() {
    let danach: HashSet<Fall> =
        FAELLE.iter().flat_map(|f| f.wege.iter().flat_map(|w| w.folgen).chain(f.sonst)).filter_map(|f| if let Folge::Spaeter(x, _) = f { Some(*x) } else { None }).collect();
    for (k, f) in FAELLE.iter().enumerate() {
        let mut g = Gelegenheit::neu(Fall::Dorf(k as u8), 1);
        g.zweiter = (f.mit != Mit::Keiner).then_some(2);
        g.wege = f.wege.iter().map(|w| Weg { taler: w.taler, ware: w.ware, folgen: w.folgen.to_vec() }).collect();
        let x = wert::frage(&g);
        assert!(x.lohnt(), "Fall {k} lohnt nicht: {x:?}");
        assert!((2..=4).contains(&f.wege.len()), "Fall {k}");
        // At least one way is open to somebody without a thaler and with bare stores.
        assert!(
            f.wege.iter().any(|w| w.taler == 0 && w.ware.is_none()) || f.wenn.iter().any(|w| matches!(w, faelle::Wenn::Da(..) | faelle::Wenn::Taler(_))),
            "Fall {k} sperrt arme Herren aus"
        );
        assert_eq!(f.danach, danach.contains(&Fall::Dorf(k as u8)), "Fall {k}: nichts führt dahin, oder er kommt auch von selbst");
    }
}
fn fragt(w: &mut Welt) -> u32 {
    for _ in 0..40_000 {
        if let Some(g) = w.gelegenheiten().first() {
            return g.id;
        }
        w.schritt();
    }
    panic!("niemand fragt");
}
/// While the bell rings or the lord has a house in his hands no clock runs and nobody comes.
#[test]
fn still_beim_hinstellen_und_im_kampf() {
    let mut w = Welt::neu(2);
    fragt(&mut w);
    let vorher: Vec<_> = w.gelegenheiten().iter().map(|g| (g.id, g.steht)).collect();
    w.baut = true;
    for _ in 0..3000 {
        w.schritt();
    }
    let nachher: Vec<_> = w.gelegenheiten().iter().map(|g| (g.id, g.steht)).collect();
    assert!(nachher.iter().all(|x| vorher.contains(x)), "{vorher:?} {nachher:?}");
    w.baut = false;
    w.ueberfall([24., 21.], 4);
    for _ in 0..1200 {
        if w.alarm() {
            break;
        }
        w.schritt();
    }
    assert!(w.alarm() && w.regie_ruht());
}
/// All patience is counted in seconds before the screen: a night of the calendar brings nothing forward.
#[test]
fn nachts_wird_nichts_auf_einmal_faellig() {
    let mut w = Welt::neu(2);
    while w.stunde() < 20. {
        w.schritt();
    }
    let frei: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0 && w.gelegenheit_von(m.id).is_none()).map(|m| m.id).collect();
    let g = |n: u8, wer: u32| Gelegenheit::neu(Fall::Markt(n), wer).drang(Drang::Jetzt).weg(Weg::neu(&[Folge::Ruf(Ruf::Mild)])).weg(Weg::neu(&[Folge::Ruf(Ruf::Streng)]));
    assert!(w.anmelden(g(200, frei[0]).von_bis(600., 5000.)) && w.anmelden(g(201, frei[1]).von_bis(0., 100.)));
    let (ab, mut letzte) = (w.spielzeit(), None::<(f64, usize)>);
    while w.spielzeit() < ab + 900. {
        let vorher = w.regie.urteile.len() + w.gelegenheiten().len();
        w.schritt();
        let da = |n: u8| w.gelegenheiten().iter().any(|g| g.was == Fall::Markt(n));
        assert!(w.spielzeit() >= ab + 599. || !da(200), "zu früh nach {} s", w.spielzeit() - ab);
        assert!(w.spielzeit() <= ab + 580. || !da(201) || w.gelegenheiten().iter().any(|g| g.was == Fall::Markt(201) && g.steht > 200.), "zu spät");
        let jetzt = w.regie.urteile.len() + w.gelegenheiten().len();
        if jetzt > vorher {
            assert_eq!(jetzt, vorher + 1, "zwei auf einmal");
            assert!(letzte.is_none_or(|l| w.spielzeit() - l.0 >= 14.9), "zu dicht hintereinander");
            letzte = Some((w.spielzeit(), jetzt));
        }
    }
}
/// Another module registers something: it comes, it can be answered, and what comes of it is written down.
#[test]
fn andere_melden_etwas_an() {
    let mut w = Welt::neu(2);
    fragt(&mut w);
    // At night nobody is called out of bed, whatever the hurry.
    while !(8. ..12.).contains(&w.stunde()) {
        w.schritt();
    }
    let frei: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0 && w.gelegenheit_von(m.id).is_none()).map(|m| m.id).collect();
    let g = Gelegenheit::neu(Fall::Markt(200), frei[0])
        .mit(frei[1])
        .drang(Drang::Jetzt)
        .frist(120.)
        .weg(Weg::neu(&[Folge::Dank(Seite::Er, 0.5), Folge::Bund(-0.5), Folge::Ruf(Ruf::Streng)]))
        .weg(Weg::neu(&[Folge::Dank(Seite::Sie, 0.5)]).kostet(10_000));
    assert!(w.anmelden(g.clone()) && !w.anmelden(g), "zweimal dasselbe");
    let id = (0..3000)
        .find_map(|_| {
            w.schritt();
            w.gelegenheiten().iter().find(|g| g.was == Fall::Markt(200)).map(|g| g.id)
        })
        .expect("was eilt, kommt bald");
    let (a, b) = (w.wer(frei[0]).unwrap().haushalt, w.wer(frei[1]).unwrap().haushalt);
    assert!(w.befehl(Befehl::Urteil { frage: id, weg: 1 }).is_err(), "so viele Taler hat keiner");
    assert!(w.befehl(Befehl::Urteil { frage: id, weg: 0 }).is_ok());
    assert!(w.befehl(Befehl::Urteil { frage: id, weg: 0 }).is_err(), "schon entschieden");
    assert_eq!(w.urteil(Fall::Markt(200)).unwrap().weg, Some(0));
    assert!(a == b || w.bund(a, b) < 0.);
    assert!(w.haushalt(a).unwrap().dank() > 0.);
}
/// Nobody answers: they settle it among themselves, and nobody bears the lord a grudge for it.
#[test]
fn schweigen_kraenkt_niemanden() {
    let mut w = Welt::neu(2);
    let id = fragt(&mut w);
    let was = w.gelegenheit(id).unwrap().was;
    let vorher = w.leumund();
    for _ in 0..7000 {
        w.schritt();
    }
    assert!(w.gelegenheit(id).is_none());
    assert_eq!(w.urteil(was).unwrap().weg, None);
    assert_eq!(w.leumund(), vorher);
}
/// A village that is loaded in the middle of it goes on just the same.
#[test]
fn geladen_geht_es_genauso_weiter() {
    let mut w = Welt::neu(5001);
    fragt(&mut w);
    let mut x = Welt::laden(&w.speichern()).unwrap();
    for _ in 0..6000 {
        w.schritt();
        x.schritt();
    }
    let stand = |w: &Welt| (w.gelegenheiten().to_vec(), w.regie.urteile.clone(), w.taler, w.gemeldet);
    assert_eq!(stand(&w), stand(&x));
}
#[path = "../../bild/src/texte/faelle.rs"]
mod worte;
/// Words for every case and every way, none too long, and no name without a person.
#[test]
fn jeder_fall_hat_seine_worte() {
    assert_eq!(worte::FAELLE.len(), FAELLE.len());
    for (k, (f, w)) in FAELLE.iter().zip(worte::FAELLE).enumerate() {
        assert_eq!(f.wege.len(), w.3.len(), "Fall {k}: Wege");
        assert_eq!(f.mit == Mit::Keiner, w.2.is_empty(), "Fall {k}: Gegenrede");
        let mut alle = vec![(w.0, 62), (w.1, 190), (w.2, 170), (w.4, 130)];
        w.3.iter().for_each(|(a, b)| alle.extend([(*a, 34), (*b, 140)]));
        for (t, lang) in alle {
            assert!(t.chars().count() <= lang, "Fall {k} zu lang ({}): {t}", t.chars().count());
            assert!(f.mit != Mit::Keiner || !t.contains("{a}"), "Fall {k}: {t}");
            assert!(!t.replace("{n}", "").replace("{a}", "").contains(['{', '}', '|']), "Fall {k}: {t}");
        }
        assert!(!w.0.ends_with('.') && w.4.ends_with(['.', '!', '?']) && w.3.iter().all(|x| x.1.ends_with(['.', '!'])), "Fall {k}: Satzende");
    }
}
/// What needs no answer goes on without one: no story to smile at waits for a click, no wish for a promise, and nobody is cross about it.
#[test]
fn anekdoten_und_wuensche_laufen_von_allein() {
    let (mut w, mut s) = (Welt::neu(5001), spieler::Suche::default());
    (s.tuechtig, s.bedenkt) = (true, 20.);
    let (mut seit, mut gespielt, mut wuensche) = (None::<(u32, f64)>, 0, HashSet::new());
    while w.tag() < 4 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let v = w.vorfall_offen().filter(|v| v.was.von_allein()).map(|v| (v.id, v.was));
        match (v, seit) {
            (Some((id, was)), Some((alt, ab))) if id == alt => assert!(w.spielzeit() - ab < 19., "{was:?} wartet auf eine Antwort"),
            (Some((id, _)), _) => {
                gespielt += 1;
                seit = Some((id, w.spielzeit()));
            }
            _ => seit = None,
        }
        for b in &w.bitten {
            assert!(!b.still || !matches!(b.stand, wunsch::Stand::Offen | wunsch::Stand::Gebrochen), "{:?}", b.was);
            assert!(b.still || b.was == wunsch::Anliegen::Fest, "{:?} ist ein Botengang", b.was);
            wuensche.insert(b.id);
        }
    }
    println!("{gespielt} Szenen, {} Wünsche", wuensche.len());
    assert!(gespielt >= 4 && !wuensche.is_empty(), "{gespielt} Szenen, {} Wünsche", wuensche.len());
}
/// Between tents and a cart nobody complains about a stove, a gate or what grows in the garden.
#[test]
fn im_lager_fragt_keiner_nach_dem_ofen() {
    use faelle::Wenn::*;
    for (k, (f, w)) in FAELLE.iter().zip(worte::FAELLE).enumerate() {
        if f.danach || f.wenn.iter().any(|x| matches!(x, Haeuser | ImDorf | Jahr(1..) | Hat(_) | Feinde | Freunde)) {
            continue;
        }
        for t in [w.0, w.1, w.2] {
            for x in ["Brunnen", "Ofen", "Tor ", "Stube", "Beet", "Fenster", "Hühner", "Ziege", "Dach ", "Haustür"] {
                assert!(!t.contains(x), "Fall {k} im Zeltlager: {t}");
            }
        }
    }
}
