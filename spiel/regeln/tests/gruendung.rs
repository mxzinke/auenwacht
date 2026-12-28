//! A village that begins with a cart: everybody has a place, nothing appears out of nowhere, and the castle is built like any house.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    gruendung::{Aufbruch, Burgstand, Kiste},
    welt::Was,
    wunsch::Rang,
    *,
};

fn dorf(saat: u64) -> Welt {
    Welt::gegruendet(saat, &Aufbruch::vorschlag(saat))
}
fn stunden(w: &mut Welt, h: f32) {
    let bis = w.zeit + (h * TAG / 24.) as f64;
    while w.zeit < bis {
        w.schritt();
    }
}

#[test]
fn zwei_familien_ein_karren_ein_feuer() {
    let mut gruppen = std::collections::HashSet::new();
    for saat in (0..12).chain([4711, 90210, 123456789]) {
        let w = dorf(saat);
        assert!(w.lagerplatz() && w.burgstand() == Burgstand::Lager, "Saat {saat}");
        assert_eq!((w.bauten.len(), w.einwohner(), w.haushalte.len()), (1, 8, 2), "Saat {saat}");
        let zelte = w.zelte();
        assert_eq!(zelte.len(), 2, "Saat {saat}: je Familie ein Zelt");
        for z in &zelte {
            let f = w.land.feld(z.ort).unwrap();
            assert!(w.land.pfad[f] < 0.5, "Saat {saat}: ein Zelt steht auf dem Weg");
        }
        let (feuer, karren, schlaf) = (w.feuerstelle().unwrap(), w.karren().unwrap(), w.schlafplatz().unwrap());
        assert!(!feuer.brennt, "Saat {saat}: Das Feuer zündet der Spieler an");
        // Nothing stands in anything else, in the water, or where the castle will be.
        let orte: Vec<_> = zelte.iter().map(|z| z.ort).chain([feuer.ort, karren.ort, schlaf.0]).collect();
        for (i, a) in orte.iter().enumerate() {
            assert!(w.land.y(*a) > 0.4 && !w.bauten[0].drin(*a, 1.), "Saat {saat}: {i} steht schlecht");
            assert!(orte[i + 1..].iter().all(|b| abstand(*a, *b) > 2.6), "Saat {saat}: {i} steht in etwas anderem");
        }
        let hat = |x: Ware| karren.ladung.iter().find(|l| l.0 == x).map_or(0, |l| l.1);
        assert!(hat(Ware::Stamm) >= 16 && hat(Ware::Bretter) == 14 && hat(Ware::Salzfisch) == 6 && hat(Ware::Korn) == 0, "Saat {saat}: {:?}", karren.ladung);
        w.bilanz().unwrap();
        gruppen.insert(w.haushalte.iter().map(|h| h.name.clone()).collect::<Vec<_>>());
    }
    assert!(gruppen.len() > 8, "Immer dieselben Leute: {gruppen:?}");
}

#[test]
fn die_kisten_und_die_gruppe_waehlt_der_spieler() {
    let mut wie = Aufbruch::vorschlag(3);
    wie.lade(Kiste::Saatkorn);
    assert_eq!(wie.kisten, [Kiste::Bretter, Kiste::Saatkorn]);
    wie.lade(Kiste::Saatkorn);
    assert_eq!(wie.kisten, [Kiste::Bretter, Kiste::Saatkorn], "Zweimal dieselbe ändert nichts");
    let a = Welt::gegruendet(3, &wie);
    let b = Welt::gegruendet(3, &Aufbruch { gruppe: 99, ..wie.clone() });
    assert_eq!(a.bauten[0].lager[Ware::Korn], 8);
    assert_ne!(a.haushalte.iter().map(|h| &h.name).collect::<Vec<_>>(), b.haushalte.iter().map(|h| &h.name).collect::<Vec<_>>());
    // The same valley, but for the ground levelled under the store that `neu` has already.
    let neu = Welt::neu(3);
    let halb = land::N as f32 / 2.;
    let ecke = |k: usize| [(k % (land::N + 1)) as f32 - halb, (k / (land::N + 1)) as f32 - halb];
    let anders: Vec<Ort> = (0..neu.land.hoehe.len()).filter(|&k| a.land.hoehe[k] != neu.land.hoehe[k]).map(ecke).collect();
    assert!(a.land.hoehe == b.land.hoehe && anders.iter().all(|&o| neu.bauten[1..].iter().any(|x| x.drin(o, 4.7))), "Das Tal bleibt dasselbe");
    // Same start, same orders, same game.
    let (mut a, mut c) = (a, Welt::gegruendet(3, &wie));
    stunden(&mut a, 6.);
    stunden(&mut c, 6.);
    assert_eq!(a.speichern(), c.speichern());
}

#[test]
fn aus_dem_lagerplatz_wird_die_burg() {
    let mut w = dorf(1);
    w.ohne_vorfaelle = true;
    assert_eq!(w.befehl(Befehl::Burg), Err(bauen::Nein::Gesperrt), "Ohne ein einziges Haus baut niemand eine Burg");
    w.rang = Rang::Hofdorf;
    assert_eq!(w.befehl(Befehl::Burg), Err(bauen::Nein::Gesperrt));
    w.familie_kommt(4);
    w.familie_kommt(4);
    let mut turm = false;
    let (ort, id) = (w.bauten[0].ort, w.bauten[0].id);
    assert_eq!(w.burg_naechstes(), Some(Art::Burg));
    w.befehl(Befehl::Burg).unwrap();
    assert_eq!(w.befehl(Befehl::Burg), Err(bauen::Nein::Gesperrt), "Nur eine auf einmal");
    assert!(w.lagerplatz() && w.burgstand() == Burgstand::Bau(0.) && w.burgbaustelle().is_some_and(|b| b.ort == ort && b.id != id));
    let preis = w.burgbaustelle().unwrap().preis();
    for (x, n) in preis.paare() {
        let da = w.bauten[0].lager[x];
        w.bauten[0].lager[x] = da.max(n + 2);
        w.buch.rein[x as usize] += (w.bauten[0].lager[x] - da) as i64;
    }
    w.bilanz().unwrap();
    let mut gemeldet = false;
    for _ in 0..12 {
        stunden(&mut w, 6.);
        for h in &mut w.haushalte {
            (h.hunger, h.kalt) = (0., 0.);
        }
        turm |= w.meldungen.iter().any(|m| m.was == Was::Turm);
        gemeldet |= w.meldungen.iter().any(|m| m.was == Was::Fertig(Art::Burg));
        w.bilanz().unwrap();
        if !w.lagerplatz() {
            break;
        }
    }
    assert!(turm && gemeldet && !w.lagerplatz(), "Nach drei Tagen steht keine Burg: {:?}", w.burgstand());
    assert_eq!(w.burgstand(), Burgstand::Steht(0));
    assert!(w.bauten[0].id == id && w.burgbaustelle().is_none() && w.bauten.iter().filter(|b| b.art == Art::Burg).count() == 1);
    assert!(w.karren().is_none() && w.zelte().is_empty() && w.feuerstelle().is_none() && w.schlafplatz().is_none());
    // Nobody is walled in.
    stunden(&mut w, 2.);
    assert!(w.dorf().filter(|m| m.drin.is_none()).all(|m| w.karte_frei(m.ort) || !w.bauten[0].drin(m.ort, 0.)), "Jemand steht in der Mauer");
}

#[test]
fn ein_stand_mit_lagerplatz_laedt_wieder() {
    let mut w = dorf(5);
    stunden(&mut w, 5.);
    let mut v = Welt::laden(&w.speichern()).unwrap();
    assert_eq!((v.lagerplatz(), v.zelte(), v.karren(), v.lehre()), (true, w.zelte(), w.karren(), w.lehre()));
    let kapelle = |w: &Welt| w.hof(&w.bauten[0]).iter().any(|s| s.was == hof::Zeug::Kapellchen);
    assert!(!kapelle(&v) && kapelle(&Welt::neu(5)), "Die Kapelle kommt mit der Burg");
    stunden(&mut w, 3.);
    stunden(&mut v, 3.);
    assert_eq!(v.einwohner(), w.einwohner());
    assert!(!Welt::neu(5).lagerplatz() && Welt::neu(5).lehre().is_none(), "Wer eine Burg hat, lernt nichts mehr");
}

#[test]
fn ein_kleiner_anfang_waechst_und_ueberlebt_den_winter() {
    let lang = std::env::var_os("ANFANG_LANG").is_some();
    for saat in 0..if lang { 8 } else { 2 } {
        let mut w = dorf(saat);
        w.kenner = true;
        let mut s = spieler::Suche::default();
        let mut vorher = w.baustufe();
        let winter = kalender::im_jahre(0, kalender::WINTER) + 1;
        let mut tote = 0;
        while w.tag() < winter || lang && w.baustufe() != Some(80) && w.tag() < kalender::im_jahre(2, 0) {
            w.schritt();
            if tote != w.geschichte.tote {
                tote = w.geschichte.tote;
                println!("Saat {saat}, Tag {}, Todesfall {:?}", w.tag(), w.meldungen.iter().rev().find(|m| matches!(m.was, Was::Tot(..))).map(|m| &m.was));
                if w.tag() < winter {
                    assert_eq!(tote, 0, "Saat {saat}");
                }
            }
            if w.baustufe() != vorher {
                vorher = w.baustufe();
                println!("Saat {saat}: Tag {}, {} Einwohner, Stufe {:?}", w.tag(), w.einwohner(), vorher);
                if vorher == Some(22)
                    && w.einwohner() == 22
                    && let Ok(dir) = std::env::var("ANFANG_FOTOS")
                {
                    std::fs::write(format!("{dir}/7-leiste.json"), w.speichern()).unwrap();
                }
            }
            if w.takt % 100 == 0 {
                if lang && w.tag() >= winter {
                    s.tuechtig = true;
                }
                spieler::regiere(&mut w, &mut s);
            }
        }
        println!("Saat {saat}: {} Leute, {:?}, {:?}, {} Tote", w.einwohner(), w.rang, w.burgstand(), w.geschichte.tote);
        if lang {
            assert_eq!(w.baustufe(), Some(80), "Saat {saat}");
        } else {
            assert_eq!(w.geschichte.tote, 0, "Saat {saat}");
        }
        assert!(w.einwohner() >= 16, "Saat {saat}: nur {} Leute", w.einwohner());
        w.bilanz().unwrap();
    }
}
