//! What comes after a fight: what the winner may ask for, a village under a bailiff, and what it is to lose.
use regeln::herrschaft::eroberung::{Forderung, Siegwahl};
use regeln::herrschaft::gedaechtnis::Tat;
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::rotte::{Klick, Rottenbefehl, Stand, Truppenart};
use regeln::herrschaft::vertrag::Vertragsart;
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

/// Ten spears of ours, two of theirs, and somebody else who hears about it.
fn land(saat: u64) -> (Welt, u32) {
    let (w, r) = heer(saat, &[(Truppenart::Spiess, 10)], 2, 0, Default::default());
    (w, r[0])
}
/// These of ours, so many of theirs, and how far their wall is.
fn heer(saat: u64, rotten: &[(Truppenart, u8)], spiesse: u16, mauer: u8, strich: regeln::herrschaft::platz::Landstrich) -> (Welt, Vec<u32>) {
    let zahl = rotten.len() as u16;
    let mut w = Welt::probeland(saat, None);
    w.taler = 80;
    let burg = w.bauten[0].id;
    (0..8 * zahl).for_each(|_| w.familie_hin(3, burg));
    let b = w.bau_mut(burg).unwrap();
    (b.lager[Ware::Waffen], b.lager[Ware::Korn], b.lager[Ware::Brot]) = (b.lager[Ware::Waffen] + 12 * zahl, b.lager[Ware::Korn] + 60, b.lager[Ware::Brot] + 60);
    for (x, n) in [(Ware::Waffen, 12 * zahl as i64), (Ware::Korn, 60), (Ware::Brot, 60)] {
        w.buch.rein[x as usize] += n;
    }
    let platz = |ort| Platz { ort, dreh: -0.8, strich, ..Default::default() };
    w.herrschaften_gruenden(&[platz([104., -100.]), platz([-104., -100.])], true);
    w.herrschaften.liste.iter_mut().for_each(|h| h.naechster_bote = 999);
    w.herrschaften.liste[0].buch.waffen = spiesse;
    if mauer > 0 {
        w.herrschaften.liste[0].buch.mauer = mauer;
        w.burgen_ausrichten();
    }
    while w.stunde() < 7. {
        w.schritt();
    }
    let mut ids = vec![];
    for &(art, zahl) in rotten {
        w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl, zwang: u8::MAX })).unwrap();
        ids.push(w.unsere_rotten().last().unwrap().id);
    }
    assert!(bis(&mut w, 0.6, |w| ids.iter().all(|&r| w.rotte(r).unwrap().stand == Stand::Bereit)), "sie holen ihre Spieße nicht");
    (w, ids)
}
fn bis(w: &mut Welt, tage: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(tage * TAG / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
fn kunde(w: &Welt, k: impl Fn(&Kunde) -> bool) -> bool {
    w.meldungen.iter().any(|m| matches!(&m.was, Was::Herrschaft(_, _, x) if k(x)))
}
fn besiegt(saat: u64) -> (Welt, u32) {
    let (mut w, r) = land(saat);
    let burg = w.herrschaften.liste[0].dorf.bauten[0].id;
    assert!(w.siegwahlen(0).is_empty() && w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).is_err());
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(burg)))).unwrap();
    assert!(bis(&mut w, 1., |w| w.herrschaften.liste[0].besiegt), "sie geben nicht auf: {:?} {:?}", w.rotte(r).map(|r| (r.stand, r.auftrag)), w.besatzung(0));
    assert!(kunde(&w, |k| *k == Kunde::Besiegt));
    (Welt::laden(&w.speichern()).unwrap(), r)
}
/// Twenty spears before a stone wall: the gate shuts, it is rammed, in the yard they fight, and only then the lord gives in. At every kind of castle.
#[test]
fn durchs_tor_in_den_hof() {
    use regeln::herrschaft::platz::Landstrich::*;
    std::thread::scope(|s| {
        for (strich, mauer) in [(Auwald, 2), (Heide, 2), (Nadelwald, 2), (Hochalm, 2), (Rodung, 2), (Heide, 1)] {
            s.spawn(move || erstuermt(strich, mauer));
        }
    });
}
fn erstuermt(strich: regeln::herrschaft::platz::Landstrich, mauer: u8) {
    let (mut w, rotten) = heer(1, &[(Truppenart::Spiess, 10); 2], 6, mauer, strich);
    let burg = w.herrschaften.liste[0].dorf.bauten[0].id;
    for &r in &rotten {
        w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(burg)))).unwrap();
    }
    let ab = w.zeit;
    let [mut zu, mut gerammt, mut bruch, mut hof, mut leer, mut sieg] = [None::<f64>; 6];
    let mut geladen = false;
    for _ in 0..(0.8 * TAG / SCHRITT) as usize {
        w.schritt();
        let t = w.zeit - ab;
        let x = w.burgtor(0).unwrap().wehr.clone().unwrap();
        let (sie, wir) = w.im_burghof(0);
        // Nobody of ours is in before the leaves have given way, and theirs wait behind them.
        assert!(x.bruch || wir == 0, "{:?}: {wir} von uns sind bei heilem Tor im Hof", w.burgplan(0));
        if x.offen <= 0. {
            zu.get_or_insert(t);
        }
        if x.schaden > 0. {
            gerammt.get_or_insert(t);
        }
        if x.schaden > 0.5 && !std::mem::replace(&mut geladen, true) {
            assert!(w.ramme_lage().is_some_and(|r| r.2 >= 1.) && sie > 0, "{sie} im Hof");
            w = Welt::laden(&w.speichern()).unwrap();
        }
        if x.bruch {
            bruch.get_or_insert(t);
            if w.leute.iter().any(|m| m.gegner.is_some() && m.rolle == leute::Rolle::Nachbar(0) && w.in_der_burg(0, m.ort)) {
                hof.get_or_insert(t);
            }
            if sie == 0 && wir >= 4 {
                leer.get_or_insert(t);
            }
        }
        if w.herrschaften.liste[0].besiegt {
            sieg.get_or_insert(t);
        }
        if sieg.is_some() {
            break;
        }
    }
    let folge = [zu, gerammt, bruch, hof, leer, sieg];
    println!("{:?}, Mauer {mauer}: Tor zu, gerammt, durchbrochen, Kampf im Hof, Hof leer, Übergabe nach {folge:.0?} s", w.burgplan(0));
    assert!(folge.iter().all(|t| t.is_some()) && folge.windows(2).all(|p| p[0] <= p[1]), "{:?}: {folge:?}, {:?}", w.burgplan(0), w.im_burghof(0));
    w.bilanz().unwrap();
    // When it is over somebody mends the gate, and it stands open again.
    w.befehl(Befehl::Siegwort(0, Siegwahl::Abziehen)).unwrap();
    rotten.iter().for_each(|&r| w.befehl(Befehl::Rotte(Rottenbefehl::Zurueck(r))).unwrap());
    assert!(bis(&mut w, 1.5, |w| w.burgtor(0).unwrap().haelt()), "niemand flickt das Tor");
    assert!(w.burgtor(0).unwrap().wehr.as_ref().unwrap().offen >= 1.);
}
/// Won or not, what was promised, and how many stood on the wall.
fn sturm(saat: u64, wir: &[(Truppenart, u8)], mauer: u8) -> (bool, f32, usize) {
    use regeln::herrschaft::platz::Landstrich::*;
    let (mut w, rotten) = heer(saat, wir, 6, mauer, [Auwald, Heide, Nadelwald, Hochalm, Rodung][saat as usize % 5]);
    let aussicht = w.aussicht_gegen(&rotten, 0);
    let burg = w.herrschaften.liste[0].dorf.bauten[0].id;
    for &r in &rotten {
        w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(burg)))).unwrap();
    }
    let unsere = |w: &Welt| w.leute.iter().filter(|m| m.tot().is_some() && m.rolle == leute::Rolle::Dorf).count();
    let (ab, dort) = (w.zeit, w.herrschaften.liste[0].buch.einwohner);
    let [mut oben, mut bruch, mut am_tor] = [0, 0, 0];
    bis(&mut w, 0.9, |w| {
        oben = oben.max(w.leute.iter().filter(|m| m.rolle == leute::Rolle::Nachbar(0) && m.hoch >= 1.).count());
        if bruch == 0 && !w.burgtor(0).unwrap().haelt() {
            (bruch, am_tor) = ((w.zeit - ab) as usize, unsere(w));
        }
        w.herrschaften.liste[0].besiegt || rotten.iter().filter_map(|&r| w.rotte(r)).all(|r| !r.im_dienst())
    });
    let sieg = w.herrschaften.liste[0].besiegt;
    println!(
        "STURM {wir:?} Mauer {mauer} {:?} Saat {saat}: Aussicht {aussicht:.2}, {} nach {:.0} s, oben {oben}, Tor nach {bruch} s mit {am_tor} Toten, {} Tote bei uns, {:.0} drüben",
        w.burgplan(0),
        if sieg { "SIEG" } else { "verloren" },
        w.zeit - ab,
        unsere(&w),
        dort - w.herrschaften.liste[0].buch.einwohner
    );
    w.bilanz().unwrap();
    (sieg, aussicht, oben)
}
/// Ten spears are not enough for a stone wall with archers on it, two dozen with bows are, and one is told so before.
#[test]
fn eine_steinmauer_wehrt_sich() {
    use Truppenart::{Bogen, Spiess};
    let faelle: [(&[(Truppenart, u8)], bool); 2] = [(&[(Spiess, 10)], false), (&[(Spiess, 10), (Spiess, 6), (Bogen, 8)], true)];
    std::thread::scope(|s| {
        let laeufe: Vec<Vec<_>> = faelle.iter().map(|f| (0..8).map(|k| s.spawn(move || sturm(k, f.0, 2))).collect()).collect();
        for ((wir, gewinnt), v) in faelle.iter().zip(laeufe) {
            let erg: Vec<_> = v.into_iter().map(|t| t.join().unwrap()).collect();
            let siege = erg.iter().filter(|x| x.0).count();
            let aussicht = erg.iter().map(|x| x.1).sum::<f32>() / 8.;
            assert!(if *gewinnt { siege >= 6 } else { siege <= 2 }, "{wir:?}: {siege} von 8");
            assert!((aussicht - siege as f32 / 8.).abs() < 0.35, "{wir:?}: {siege} von 8, versprochen {aussicht:.2}");
            assert!(erg.iter().all(|x| x.2 > 0), "niemand auf der Mauer: {erg:?}");
        }
    });
}
#[test]
fn ein_lehnsmann_zahlt() {
    let (mut w, r) = besiegt(1);
    let zins = w.siegwahlen(0).into_iter().find(|x| matches!(x, Siegwahl::Lehen(_))).unwrap();
    w.befehl(Befehl::Siegwort(0, zins)).unwrap();
    assert!(w.siegwahlen(0).is_empty() && !w.feindlich(0));
    assert!(w.herrschaften.vertraege.iter().any(|v| v.a == Seite::Herr(0) && matches!(v.was, Vertragsart::Tribut(t) if t > 0)));
    assert!(w.herrschaften.verbuendet(Seite::Wir, Seite::Herr(0)));
    // Nobody had done us any wrong, and the other one says so.
    assert!(w.gunst_von(1, Seite::Wir) < -0.5, "{}", w.gunst_von(1, Seite::Wir));
    w.befehl(Befehl::Rotte(Rottenbefehl::Zurueck(r))).unwrap();
    w.herrschaften.liste[0].buch.taler = 60.;
    assert!(bis(&mut w, 6.5, |w| kunde(w, |k| matches!(k, Kunde::Tribut(n) if *n > 0))), "er zahlt nicht");
    w.bilanz().unwrap();
}
/// With a Rotte on the square it stays quiet and a cart comes; without one they throw us out.
#[test]
fn ein_dorf_unter_dem_vogt() {
    let (mut w, r) = besiegt(2);
    w.herrschaften.ansprueche.push((0, 99));
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    assert!(w.herrschaften.liste[0].vogtei.is_some() && w.gunst_von(1, Seite::Wir) > -0.1, "wir hatten einen Grund");
    let (da, braucht) = w.besatzung(0);
    assert!(da >= braucht, "{da} von {braucht}");
    w.herrschaften.liste[0].buch.waren = 12.;
    assert!(bis(&mut w, 6., |w| kunde(w, |k| matches!(k, Kunde::Abgabe(_)))), "kein Karren kommt: {:?}", w.herrschaften.boten);
    let v = w.herrschaften.liste[0].vogtei.clone().unwrap();
    assert!(v.gaerung < 0.1, "{v:?} mit {:?}", w.besatzung(0));
    w.befehl(Befehl::Rotte(Rottenbefehl::Zurueck(r))).unwrap();
    let ab = w.tag();
    assert!(bis(&mut w, 7., |w| w.herrschaften.liste[0].vogtei.is_none()), "sie lassen sich alles gefallen");
    assert!((3..=6).contains(&(w.tag() - ab)), "nach {} Tagen", w.tag() - ab);
    assert!(kunde(&w, |k| *k == Kunde::Gaert) && kunde(&w, |k| *k == Kunde::Aufstand) && w.herrschaften.liste[0].buch.waffen > 0);
    w.bilanz().unwrap();
}
#[test]
fn wer_verliert_zahlt_oder_gibt_land() {
    for zahlt in [true, false] {
        let (mut w, _) = land(3);
        let g = (0..w.land.gebiete.len()).find(|&g| !w.land.gebiete[g].eigen).unwrap();
        w.land.uebergeben(g, orte::SPIELER);
        let vorher = w.taler;
        w.herrschaften.forderung = Some(Forderung { nr: 0, taler: 30, gebiet: Some(g), bis: w.zeit + 50. });
        w.befehl(Befehl::Nachgeben(zahlt)).unwrap();
        assert_eq!((w.taler, w.land.gebiete[g].eigen), (vorher - if zahlt { 30 } else { 0 }, zahlt));
        assert_eq!(w.herrschaften.liste[0].gebiete.contains(&g), !zahlt);
        assert!(w.herrschaften.bindung(Seite::Wir, Seite::Herr(0)) == 1. && w.befehl(Befehl::Nachgeben(true)).is_err());
        w.tat_probe(0, Seite::Wir, Tat::Tote);
        w.bilanz().unwrap();
    }
}

#[test]
fn auch_der_landsturm_legt_die_waffen_nieder() {
    let (mut w, _) = besiegt(2);
    assert!(w.leute.iter().any(|m| m.rolle == leute::Rolle::Nachbar(0) && m.rotte.is_some() && !m.waffe && m.tot().is_none()));
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    let w = Welt::laden(&w.speichern()).unwrap();
    assert!(w.leute.iter().filter(|m| m.rolle == leute::Rolle::Nachbar(0)).all(|m| !m.waffe && m.rotte.is_none()));
}

#[test]
fn die_eigene_vogtei_ist_kein_angriffsziel() {
    let (mut w, r) = besiegt(1);
    let burg = w.herrschaften.liste[0].dorf.bauten[0].id;
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(burg)))).unwrap();
    assert!(matches!(w.rotte(r).unwrap().auftrag, regeln::herrschaft::rotte::Auftrag::Halten(_)));
    let mensch = w.leute.iter().find(|m| m.rolle == leute::Rolle::Nachbar(0) && m.tauglich()).unwrap().id;
    assert!(w.rottenziel(r, Klick::Mensch(mensch)).is_err());
}

#[test]
fn wer_sich_ergibt_treibt_keine_alte_forderung_ein() {
    let (mut w, _) = besiegt(3);
    w.herrschaften.forderung = Some(Forderung { nr: 0, taler: 30, gebiet: None, bis: w.zeit + 5. });
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    let taler = w.taler;
    let mut w = Welt::laden(&w.speichern()).unwrap();
    bis(&mut w, 10. / TAG, |_| false);
    assert_eq!(w.taler, taler);
    assert!(w.herrschaften.forderung.is_none());
    assert_eq!(w.herrschaften.bindung(Seite::Wir, Seite::Herr(0)), 0.);
}
