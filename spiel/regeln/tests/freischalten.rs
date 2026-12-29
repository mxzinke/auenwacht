//! What opens when: only heads count, nobody suffers for want of what is still locked, and whoever builds houses never waits long.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{gruendung::Aufbruch, *};

fn hausplatz(w: &Welt) -> Option<Ort> {
    let um = w.bauten[0].welt([0., 22.]);
    (0..2600).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.8)).map(|(a, r)| [um[0] + r * a.sin(), um[1] + r * a.cos()]).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok())
}
/// The number on the grey picture is the whole truth: no rank, no winter and no other work stands behind it.
#[test]
fn nur_die_koepfe_sperren() {
    let mut w = Welt::gegruendet(3, &Aufbruch::vorschlag(3));
    let haus = w.stelle_hin(Art::Wohnhaus, hausplatz(&w).unwrap(), 0.);
    w.haushalte[0].haus = Some(haus);
    let zu = |w: &mut Welt, n: usize| {
        while w.einwohner() < n {
            w.familie_kommt((n - w.einwohner()).min(5));
        }
    };
    zu(&mut w, 16);
    assert_eq!((w.rang, w.burg_naechstes()), (wunsch::Rang::Weiler, Some(Art::Burg)));
    assert!(w.erlaubt(Art::Mauer) && w.erlaubt(Art::Wachturm) && !w.fuhrleute());
    zu(&mut w, 20);
    assert!(w.fuhrleute(), "Ab dem Marktplatz fahren die Nachbarn");
    // The camp has become a castle.
    let art = w.bauten[0].art;
    (w.bauten[0].zeltlager, w.bauten[0].stufe) = (false, 0);
    assert_eq!(art, Art::Burg);
    for (i, a) in Art::BURG.into_iter().enumerate() {
        w.bauten[0].stufe = i as u8;
        zu(&mut w, a.ab_einwohnern() - 1);
        assert_eq!(w.burg_naechstes(), None, "{a:?} zu früh");
        zu(&mut w, a.ab_einwohnern());
        assert_eq!((w.rang, w.burg_naechstes()), (wunsch::Rang::Weiler, Some(a)));
    }
    assert!(w.vorhaben().iter().all(|v| !matches!(v, vorhaben::Vorhaben::Bau(a) if !w.erlaubt(*a))), "Vorgeschlagen, aber gesperrt");
}
/// Nobody may suffer for want of something that cannot be built yet.
#[test]
fn niemand_leidet_an_gesperrtem() {
    use Art::*;
    // From forty on: ill without a well, sour without beer, and tired of eating the same.
    for a in [Brunnenhaus, Taverne, Braukeller, Backstube, Muehle, Marktplatz, Weg, Kapelle] {
        assert!(a.ab_einwohnern() < 40, "{a:?} fehlt den Leuten, bevor es geht");
    }
}

/// Somebody who has understood that people come for houses. Between two steps lies a good hour at most, and the first four come within one.
#[test]
fn wer_haeuser_baut_wartet_nicht_lange() {
    let lauf = |saat: u64| {
        // The land every new game begins in.
        let mut w = Welt::gross_gegruendet(saat, &Aufbruch::vorschlag(saat));
        w.sitze_beziehen(false);
        assert_eq!(w.naechste_baustufe(), Some(12));
        let mut s = spieler::Suche::default();
        (s.tuechtig, s.bedenkt) = (true, 20.);
        let mut wann = vec![0.; 1];
        while w.tag() < 10 && wann.len() < 6 {
            w.schritt();
            if w.takt % 100 != 0 {
                continue;
            }
            spieler::regiere(&mut w, &mut s);
            let offen = w.bauten.iter().filter(|b| b.art == Art::Wohnhaus && !b.fertig()).count();
            let ohne = w.haushalte.iter().filter(|h| h.haus.is_none()).count();
            // Planks come from a saw: whoever spends the last ones on houses before that waits for ever.
            if w.takt % 300 == 0
                && w.hat(Art::Saege)
                && offen < 2
                && w.leere_haeuser() + offen < ohne + 1
                && let Some(ort) = hausplatz(&w)
            {
                let _ = w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. });
            }
            while w.baustufe() >= freischalten::STUFEN.get(wann.len()).copied() && wann.len() < 6 {
                wann.push(w.takt as f64 * SCHRITT as f64 / 60.);
            }
        }
        wann
    };
    let alle: Vec<Vec<f64>> = std::thread::scope(|s| (100..106).map(|i| s.spawn(move || lauf(i))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    println!("Minuten bis zu jeder Stufe: {alle:.0?}");
    assert!(alle.iter().all(|a| a.len() == 6), "Jemand kommt in zehn Tagen nicht auf 40: {alle:.0?}");
    assert!(alle.iter().filter(|a| a[3] <= 60.).count() >= 5, "Mühle und Markt lassen auf sich warten: {alle:.0?}");
    // The longest wait of each valley. Over twenty-four of them it is an hour and ten in the middle, and one in four waits an hour and twenty or more.
    let mut warten: Vec<f64> = alle.iter().map(|a| a.windows(2).map(|x| x[1] - x[0]).fold(0., f64::max)).collect();
    warten.sort_by(f64::total_cmp);
    assert!(warten[3] <= 90., "Zu lange nichts Neues: {warten:.0?}, {alle:.0?}");
}
