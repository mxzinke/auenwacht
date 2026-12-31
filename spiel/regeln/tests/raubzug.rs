//! Raids of ours: what is said beforehand, how they go, and that nothing comes from nowhere.
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::rotte::{Rottenbefehl, Stand, Truppenart};
use regeln::herrschaft::zug::*;
use regeln::herrschaft::{Kunde, Seite};
use regeln::*;

fn land(saat: u64) -> Welt {
    let mut w = Welt::probeland(saat, None);
    let burg = w.bauten[0].id;
    (0..5).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, 12);
    w.buch.rein[Ware::Waffen as usize] += 12;
    w.herrschaften_gruenden(&[Platz { ort: [70., -62.], dreh: -0.8, ..Default::default() }], false);
    w
}
fn bis(w: &mut Welt, sekunden: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(sekunden / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
fn trupp(w: &mut Welt, zahl: u8) -> u32 {
    while w.stunde() < 7. {
        w.schritt();
    }
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl, zwang: u8::MAX })).unwrap();
    let r = w.unsere_rotten().last().unwrap().id;
    assert!(bis(w, 300., |w| w.rotte(r).unwrap().stand == Stand::Bereit));
    r
}
fn haus(w: &Welt, a: Art) -> u32 {
    w.herrschaften.liste[0].dorf.bauten.iter().find(|b| b.art == a).unwrap().id
}
fn plan(w: &Welt, r: u32, a: Art, tageszeit: Tageszeit, wunsch: Beutewunsch) -> Raubplan {
    Raubplan { rotten: vec![r], ziel: haus(w, a), tageszeit, wunsch, brand: false }
}
fn zug(w: &Welt) -> &Zug {
    w.herrschaften.zuege.last().unwrap()
}

/// Before anybody has put on a shoe one can say what it might bring, how it might end and whether the dogs will bark.
#[test]
fn der_rat_nennt_beute_und_gefahr() {
    let mut w = land(4);
    let r = trupp(&mut w, 6);
    let rat = |a, t, b| w.raubrat(&plan(&w, r, a, t, b)).unwrap();
    let vieh = rat(Art::Bauernhof, Tageszeit::Nacht, Beutewunsch::Vieh);
    assert!(vieh.tiere >= 1 && vieh.beute.summe() == 0 && vieh.taler == 0);
    let korn = rat(Art::Lager, Tageszeit::Mittag, Beutewunsch::Vorraete);
    assert!(korn.beute.summe() >= 6 && korn.tiere == 0 && korn.taler == 0);
    let truhe = rat(Art::Burg, Tageszeit::Nacht, Beutewunsch::Taler);
    assert!(truhe.taler > 0 && truhe.taler as f32 <= w.herrschaften.liste[0].buch.taler * 0.25);
    println!("Nachts {:.2}, mittags {:.2} bemerkt", vieh.bemerkt, korn.bemerkt);
    assert!(vieh.bemerkt < 0.8 && vieh.bemerkt < korn.bemerkt && vieh.aussicht > korn.aussicht, "{vieh:?} {korn:?}");
    assert!(vieh.heim > vieh.hin && vieh.tagwerk == 18);
    // Not without people, not against a wall, not against our own house.
    let falsch = |p: Raubplan| w.raubrat(&p).is_err();
    assert!(falsch(Raubplan { rotten: vec![], ..plan(&w, r, Art::Lager, Tageszeit::Mittag, Beutewunsch::Alles) }));
    assert!(falsch(Raubplan { ziel: w.bauten[0].id, ..plan(&w, r, Art::Lager, Tageszeit::Mittag, Beutewunsch::Alles) }));
}
/// They set out, look, go in, load up and come home; every sack and every beast has been somewhere before.
#[test]
fn ein_raubzug_kommt_heim() {
    let mut gelungen = 0;
    for saat in 0..4 {
        let mut w = land(saat);
        let r = trupp(&mut w, 8);
        let (vieh, essen, kaelber) = (w.herrschaften.liste[0].buch.vieh, w.herrschaften.liste[0].buch.essen, w.vieh.kaelber.len());
        let p = plan(&w, r, Art::Bauernhof, Tageszeit::Nacht, Beutewunsch::Alles);
        w.befehl(Befehl::Raubzug(p.clone())).unwrap();
        assert!(w.befehl(Befehl::Raubzug(p)).is_err(), "eine Rotte geht nur auf einen Zug");
        assert!(bis(&mut w, 1100., |w| zug(w).stand == Zugstand::Marsch), "Saat {saat}: {:?}", zug(&w).stand);
        assert!(w.stunde() > 17. || w.stunde() < 3., "Aufbruch um {}", w.stunde());
        // A saved game goes on with it.
        w = Welt::laden(&w.speichern()).unwrap();
        assert!(bis(&mut w, 300., |w| zug(w).stand == Zugstand::InSicht), "Saat {saat}: {:?}", zug(&w).stand);
        w.bilanz().unwrap();
        let id = zug(&w).id;
        w.befehl(Befehl::Zugwort(id, Zugwort::Weiter)).unwrap();
        assert!(bis(&mut w, 700., |w| zug(w).stand == Zugstand::Daheim), "Saat {saat}: {:?} seit {}", zug(&w).stand, zug(&w).seit);
        w.bilanz().unwrap();
        let z = zug(&w).clone();
        assert!(z.ausgang != Ausgang::Offen);
        assert!(w.leute.iter().all(|m| !m.treibt));
        if z.ausgang == Ausgang::Gelungen {
            gelungen += 1;
            assert!(z.tiere.len() + z.beute.summe() as usize > 0);
            assert_eq!(w.vieh.kaelber.len(), kaelber + z.tiere.len());
            let b = &w.herrschaften.liste[0].buch;
            assert!(b.vieh < vieh + 0.6 && (z.beute.summe() == 0 || b.essen < essen + 20.));
            assert!(w.gunst_von(0, Seite::Wir) < -0.3);
        }
    }
    assert!(gelungen >= 2, "nur {gelungen} von 4 gelungen");
}
/// In sight one can still think better of it, and whoever has not been seen has done nothing.
#[test]
fn in_sichtweite_kann_man_umkehren() {
    let mut w = land(1);
    let r = trupp(&mut w, 5);
    let p = plan(&w, r, Art::Lager, Tageszeit::Nacht, Beutewunsch::Vorraete);
    w.befehl(Befehl::Raubzug(p)).unwrap();
    assert!(bis(&mut w, 1400., |w| zug(w).stand == Zugstand::InSicht));
    let id = zug(&w).id;
    assert!(w.befehl(Befehl::Zugwort(id, Zugwort::Festhalten)).is_err());
    w.befehl(Befehl::Zugwort(id, Zugwort::Umkehren)).unwrap();
    assert!(bis(&mut w, 400., |w| zug(w).stand == Zugstand::Daheim));
    assert_eq!((zug(&w).ausgang, zug(&w).beute.summe()), (Ausgang::Umgekehrt, 0));
    if !zug(&w).bemerkt {
        assert!(w.gunst_von(0, Seite::Wir) > -0.1);
    }
    assert!(!w.rotte(r).unwrap().im_dienst());
}
/// Drop it and run: what lies there is theirs again, down to the last sack.
#[test]
fn wer_alles_fallen_laesst_hat_nichts() {
    let mut w = land(2);
    let r = trupp(&mut w, 8);
    let p = plan(&w, r, Art::Lager, Tageszeit::Mittag, Beutewunsch::Vorraete);
    w.befehl(Befehl::Raubzug(p)).unwrap();
    let mut verfolgt = false;
    for _ in 0..20000 {
        w.schritt();
        verfolgt |= w.meldungen.iter().any(|m| matches!(m.was, regeln::welt::Was::Herrschaft(_, _, Kunde::Verfolgt)));
        let (id, stand) = (zug(&w).id, zug(&w).stand);
        match stand {
            Zugstand::InSicht => drop(w.befehl(Befehl::Zugwort(id, Zugwort::Weiter))),
            Zugstand::Rueckweg if verfolgt => drop(w.befehl(Befehl::Zugwort(id, Zugwort::Fallenlassen))),
            Zugstand::Daheim => break,
            _ => {}
        }
    }
    assert_eq!(zug(&w).stand, Zugstand::Daheim);
    if verfolgt {
        assert_eq!((zug(&w).beute.summe(), zug(&w).taler), (0, 0));
    }
    w.bilanz().unwrap();
}
/// Whoever burns a farm is hated for it, by them for years and by his own people for a day.
#[test]
fn eine_fackel_wird_nicht_vergessen() {
    let gunst = |brand: bool| {
        let mut w = land(3);
        let r = trupp(&mut w, 8);
        let p = Raubplan { brand, ..plan(&w, r, Art::Bauernhof, Tageszeit::Nacht, Beutewunsch::Alles) };
        w.befehl(Befehl::Raubzug(p)).unwrap();
        // They mend it again within a day or two.
        let mut hof = 0f32;
        let hier = haus(&w, Art::Bauernhof);
        let ende = bis(&mut w, 2200., |w| {
            hof = hof.max(w.fremder_bau(hier).unwrap().1.schaden());
            zug(w).stand == Zugstand::Daheim
        });
        assert!(ende, "{:?}", zug(&w).stand);
        (
            zug(&w).brand == Some(true),
            hof > 0.,
            w.gunst_von(0, Seite::Wir),
            w.herrschaften.liste[0].gedaechtnis.0.iter().any(|e| e.was == regeln::herrschaft::gedaechtnis::Tat::Brand),
        )
    };
    let (mit, ohne) = (gunst(true), gunst(false));
    assert!(!ohne.0 && !ohne.1 && !ohne.3);
    // In the rain, or with an arrow in the back, nobody holds a torch to anything.
    assert_eq!((mit.0, mit.1), (mit.3, mit.3));
}

#[test]
fn ein_geplanter_raubzug_faellt_nach_der_einnahme_aus() {
    use regeln::herrschaft::eroberung::Siegwahl;
    let mut w = land(4);
    let r = trupp(&mut w, 6);
    let p = plan(&w, r, Art::Lager, Tageszeit::Nacht, Beutewunsch::Alles);
    w.befehl(Befehl::Raubzug(p.clone())).unwrap();
    w.herrschaften.liste[0].besiegt = true;
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    w = Welt::laden(&w.speichern()).unwrap();
    bis(&mut w, 2., |_| false);
    assert!(w.im_raub(r).is_none());
    assert!(w.raubrat(&p).is_err());
    assert!(w.befehl(Befehl::Raubzug(p)).is_err());
}

#[test]
fn nach_der_niederlage_keine_heimkehr_der_gefallenen() {
    let mut w = land(4);
    let r = trupp(&mut w, 6);
    let p = plan(&w, r, Art::Lager, Tageszeit::Morgen, Beutewunsch::Alles);
    w.befehl(Befehl::Raubzug(p)).unwrap();
    assert!(bis(&mut w, 1100., |w| zug(w).stand == Zugstand::Marsch));
    for id in w.rotte(r).unwrap().leute.clone() {
        w.sterben(id, welt::Tod::Kampf);
    }
    assert!(bis(&mut w, 3., |w| zug(w).stand == Zugstand::Daheim));
    assert!(!w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Herrschaft(0, _, Kunde::Heimgekehrt(_)))));
    assert_eq!(zug(&w).ausgang, Ausgang::Geschlagen);
    w.bilanz().unwrap();
}
