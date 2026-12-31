//! The neighbouring lords: a big order, its heap, the carter, the thanks.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    herren::{Herr, SCHICKT, Ziel},
    welt::Was,
    wunsch::Rang,
    *,
};

/// A market town with full stores and somebody free to carry.
fn stadt(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for (x, n) in [(Ware::Bretter, 30), (Ware::Stein, 30), (Ware::Brot, 24), (Ware::Brennholz, 40)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    w.rang = Rang::Marktflecken;
    w.zeit = 8. * TAG as f64 + 9. * 45.;
    w
}
fn bis(w: &mut Welt, sekunden: f64, mut f: impl FnMut(&Welt) -> bool) -> bool {
    let ende = w.zeit + sekunden;
    while w.zeit < ende {
        w.schritt();
        if f(w) {
            return true;
        }
    }
    false
}
fn mit(ziel: impl Fn(&Ziel) -> bool) -> Welt {
    for saat in 0..80 {
        let mut w = stadt(saat);
        if w.herold() && w.herren.angebot.as_ref().is_some_and(|a| ziel(&a.ziel)) {
            assert!(bis(&mut w, 400., |w| w.vorfall_offen().is_some()), "the messenger reaches the gate");
            return w;
        }
    }
    panic!("no such wish")
}

/// Whoever freezes asks for wood: from late autumn to the end of winter, never in the sun, and never where it would cost our own fires.
#[test]
fn um_brennholz_bittet_nur_wer_friert() {
    for (monat, holz, soll) in [(5, 400, false), (7, 400, false), (9, 400, false), (10, 400, true), (12, 400, true), (2, 400, true), (12, 10, false)] {
        let tag = kalender::im_jahre(0, kalender::am(monat, 31));
        let da = (0..60).any(|saat| {
            let mut w = stadt(saat);
            let lager = w.bauten.iter().rposition(|b| b.art == Art::Lager).unwrap();
            w.bauten[lager].stelle_lager(Ware::Brennholz, holz);
            w.zeit = tag as f64 * TAG as f64 + 9. * 45.;
            w.herold() && w.herren.angebot.as_ref().is_some_and(|a| matches!(a.ziel, Ziel::Waren(Ware::Brennholz, _)))
        });
        assert_eq!(da, soll, "{}, {holz} Bündel", kalender::Datum::von(tag));
    }
}

#[test]
fn waren_wachsen_zum_haufen_und_fahren_davon() {
    let mut w = mit(|z| matches!(z, Ziel::Waren(Ware::Bretter | Ware::Stein | Ware::Brennholz, _)));
    let a = w.herren.angebot.clone().unwrap();
    let taler = w.taler;
    w.befehl(Befehl::Entscheide(0)).unwrap();
    assert!(w.herren.auftrag.is_some());
    assert!(bis(&mut w, 3. * TAG as f64, |w| w.herren.auftrag.as_ref().is_some_and(|x| x.gebracht > 0)));
    let mut wagen = false;
    assert!(
        bis(&mut w, 4. * TAG as f64, |w| {
            wagen |= w.herren.auftrag.as_ref().is_some_and(|x| x.gast.is_some());
            w.herren.auftrag.is_none()
        }),
        "{:?}",
        a.ziel
    );
    assert!(wagen);
    let i = a.herr as usize;
    assert_eq!(w.herren.gunst[i], 1);
    assert!(w.taler >= taler + a.taler);
    assert!(bis(&mut w, 400., |w| !w.leute.iter().any(|m| m.name == "Fuhrmann")), "and he goes home");
    w.bilanz().unwrap();
}

#[test]
fn zum_besuch_gehoert_ein_fest_und_der_herr_kommt_selbst() {
    let mut w = Welt::neu(3);
    let mut da = None;
    for saat in 0..60 {
        w = stadt(saat);
        let burg = w.bauten[0].id;
        w.bau_mut(burg).unwrap().stelle_lager(Ware::Wein, 2);
        w.buch.rein[Ware::Wein as usize] += 2;
        if w.herold() && w.herren.angebot.as_ref().is_some_and(|a| a.ziel == Ziel::Fest) {
            da = w.herren.angebot.as_ref().map(|a| a.herr);
            break;
        }
    }
    let herr: Herr = da.unwrap();
    assert!(bis(&mut w, 400., |w| w.vorfall_offen().is_some()));
    w.befehl(Befehl::Entscheide(0)).unwrap();
    w.befehl(Befehl::Fest).unwrap();
    // He comes when it begins, in the evening.
    assert!(bis(&mut w, TAG as f64, |w| w.leute.iter().any(|m| m.name == herr.name() && w.herren.auftrag.as_ref().is_some_and(|a| a.gast == Some(m.id)))));
    assert!(bis(&mut w, TAG as f64, |w| w.herren.auftrag.is_none()));
    assert_eq!(w.herren.gunst[herr as usize], 2);
    assert!(w.herren.siedler > 0 && w.herren.gunst[herr as usize] >= SCHICKT);
}

#[test]
fn ein_gebrochenes_wort_kostet_und_feilschen_ist_ein_wagnis() {
    let mut w = mit(|z| matches!(z, Ziel::Waren(Ware::Bier | Ware::Bretter, _)));
    let a = w.herren.angebot.clone().unwrap();
    w.befehl(Befehl::Entscheide(0)).unwrap();
    // Everything burns, nobody can deliver.
    for b in &mut w.bauten {
        for x in Ware::ALLE {
            let n = b.nimm_hoechstens(x, u16::MAX);
            w.buch.raus[x as usize] += n as i64;
        }
    }
    assert!(bis(&mut w, 8. * TAG as f64, |w| w.herren.auftrag.is_none()));
    assert_eq!(w.herren.gunst[a.herr as usize], -1);
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Auftrag(_, 0))));
    let mut wie = std::collections::BTreeSet::new();
    for saat in 0..12 {
        let mut w = stadt(saat);
        assert!(w.herold());
        let a = w.herren.angebot.clone().unwrap();
        assert!(bis(&mut w, 400., |w| w.vorfall_offen().is_some()));
        w.befehl(Befehl::Entscheide(2)).unwrap();
        match &w.herren.auftrag {
            Some(b) => assert_eq!(b.taler, a.taler * 3 / 2),
            None => assert_eq!(w.herren.gunst[a.herr as usize], -1),
        }
        wie.insert(w.herren.auftrag.is_some());
    }
    assert_eq!(wie.len(), 2);
}

/// After the last rank the village still has somewhere to go.
#[test]
fn nach_der_stadt_kommt_die_freie_stadt() {
    let mut w = stadt(2);
    w.rang = Rang::Stadt;
    let offen: Vec<_> = w.bedingungen().iter().map(|b| b.was).collect();
    assert_eq!(offen, ["leute", "burg", "land", "vorhaben", "ansehen"]);
}
/// Where real neighbours live, one of them asks, pays out of his own chest and remembers it.
#[test]
fn im_grossen_land_bittet_ein_echter_nachbar() {
    use regeln::herrschaft::{Kunde, Seite, platz::Platz};
    let nachbarn = |w: &mut Welt| w.herrschaften_gruenden(&[Platz { ort: [104., -100.], dreh: -0.8, ..Default::default() }], true);
    let mut w = (0..80)
        .find_map(|saat| {
            let mut w = Welt::probeland(saat, None);
            let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
            w.bau_mut(lager).unwrap().einlagern(Ware::Bretter, 30);
            w.buch.rein[Ware::Bretter as usize] += 30;
            w.rang = Rang::Marktflecken;
            w.zeit = 8. * TAG as f64 + 9. * 45.;
            nachbarn(&mut w);
            w.herrschaften.liste[0].buch.taler = 300.;
            w.herrschaften.liste[0].naechster_bote = 99;
            (w.herold() && w.herren.angebot.as_ref().is_some_and(|a| matches!(a.ziel, Ziel::Waren(..)))).then_some(w)
        })
        .expect("er bittet um nichts");
    let a = w.herren.angebot.clone().unwrap();
    assert_eq!((w.herren_da(), a.herr), (vec![Herr::Kuno], Herr::Kuno));
    let h = &w.herrschaften.liste[0];
    assert_eq!(w.herr_name(a.herr), format!("{} von {}", h.haus.herr.name, h.name));
    assert!(bis(&mut w, 400., |w| w.vorfall_offen().is_some()), "sein Bote kommt nicht an");
    w = Welt::laden(&w.speichern()).unwrap();
    let gast = w.wer(w.vorfall_offen().unwrap().mensch).unwrap();
    let herr = &w.herrschaften.liste[0].haus.herr;
    assert_eq!((gast.wer, gast.gesicht), (herr.wer, herr.gesicht));
    w.befehl(Befehl::Entscheide(0)).unwrap();
    let (kasse, gunst) = (w.herrschaften.liste[0].buch.taler, w.gunst_von(0, Seite::Wir));
    assert!(bis(&mut w, 6. * TAG as f64, |w| w.herren.auftrag.is_none()), "{:?}", w.herren.auftrag);
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Herrschaft(0, _, Kunde::Auftrag(true)))));
    assert!(w.gunst_von(0, Seite::Wir) > gunst + 0.8 && w.herrengunst(Herr::Kuno) == 1 && w.ansehen() == 1, "{}", w.gunst_von(0, Seite::Wir));
    // Whatever he has earned in these days, it is less than what he has paid.
    assert!(w.herrschaften.liste[0].buch.taler < kasse, "{kasse} -> {} bei {} Talern", w.herrschaften.liste[0].buch.taler, a.taler);
    assert_eq!(w.herren.gunst, [0; 3], "die drei alten gibt es hier nicht");
    w.bilanz().unwrap();
}
