//! Offences: each has its cause and stays away without it, leaves a trace, can be cleared up and judged, and what follows is felt.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{gelegenheit::*, leute::Rolle, vergehen::*, welt::Was, *};
use std::collections::HashMap;

fn hinein(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].einlagern(x, n);
    w.buch.rein[x as usize] += n as i64;
}
fn essen(w: &mut Welt, abende: f32) {
    for i in 0..w.bauten.len() {
        for x in Ware::ALLE.into_iter().filter(|x| x.essbar()) {
            let n = w.bauten[i].nimm_hoechstens(x, u16::MAX);
            w.buch.raus[x as usize] += n as i64;
        }
    }
    // What is in their homes and on the way counts as well.
    let schon = w.essen_reicht();
    hinein(w, Ware::Kohl, 10);
    let je = (w.essen_reicht() - schon) / 10.;
    hinein(w, Ware::Kohl, ((abende - schon) / je - 10.).max(0.) as u16);
}
/// A quiet village on its second day: full stores, low tax, nobody cross, no guard and no dealer.
fn ruhig() -> Welt {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    while w.tag() < 1 || w.stunde() < 7. {
        w.schritt();
    }
    w.ohne_vorfaelle = false;
    w.taler = 60;
    w.geld_zaehlen();
    w.haushalte.iter_mut().for_each(|h| {
        h.stelle_stimmung(0., 0., h.verdrossen());
        h.streiten(0.);
    });
    w
}
fn wache(w: &mut Welt) {
    let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
    let wer: Vec<u32> = w.dorf().filter(|m| m.id != 0 && m.tauglich() && m.wer == Wer::Mann).map(|m| m.id).take(2).collect();
    w.leute.iter_mut().filter(|m| wer.contains(&m.id)).for_each(|m| m.arbeit = Some(t));
}
/// What has to be the case every day for this one, or everything but that.
fn lage(w: &mut Welt, tat: Untat, da: bool) {
    w.haushalte.iter_mut().for_each(|h| {
        h.stelle_not(0., h.kalt());
        h.stelle_stimmung(0., 0., h.verdrossen());
        h.streiten(0.)
    });
    w.steuer.satz = steuer::ZEHNT;
    w.steuer.gesperrt = [false; WAREN];
    essen(w, if da && tat == Untat::Mundraub { 3.8 } else { 12. });
    match tat {
        Untat::Mundraub => {}
        Untat::Kasse => w.steuer.satz = if da { 30 } else { 10 },
        Untat::Pansch | Untat::Schlaegerei => {
            let art = if tat == Untat::Pansch { Art::Marktplatz } else { Art::Taverne };
            if !w.bauten.iter().any(|b| b.art == art) {
                w.stelle_hin(art, [25., 22.], 0.);
            }
            // On the market it is the guard who makes the difference.
            if tat == Untat::Pansch && !da && !w.bauten.iter().any(|b| b.art == Art::Wachturm) {
                wache(w);
            }
            if tat == Untat::Schlaegerei {
                let b = w.bauten.iter_mut().find(|b| b.art == art).unwrap();
                let n = 12u16.saturating_sub(b.lager()[Ware::Bier]);
                b.einlagern(Ware::Bier, n);
                w.buch.rein[Ware::Bier as usize] += n as i64;
                if da {
                    w.haushalte[0].streiten(3.);
                    w.haushalte[1].streiten(3.);
                }
            }
        }
        Untat::Schwarz => w.steuer.gesperrt[Ware::Kohl as usize] = da,
        Untat::Sabotage => {
            let h = &mut w.haushalte[2];
            h.stelle_stimmung(h.laune(), if da { -0.6 } else { 0. }, h.verdrossen());
        }
    }
}
/// Steps on; all other questions are out of the way.
fn schritt(w: &mut Welt) {
    w.schritt();
    if w.takt % 10 == 0 {
        w.regie.offen.retain(|g| matches!(g.was, Fall::Vergehen(_)));
        w.vorfall = None;
        assert!(w.gelegenheiten().len() <= 1);
    }
}
/// Until it happens, at most so many days.
fn bis_zur_tat(w: &mut Welt, tat: Untat, da: bool, tage: u32) -> Option<Untat> {
    let (bis, mut heut) = (w.tag() + tage, u32::MAX);
    while w.tag() < bis {
        if w.tag() != heut {
            heut = w.tag();
            lage(w, tat, da);
        }
        if tat == Untat::Schlaegerei && !da {
            // A quarrel that comes up by itself in these days would be a cause all right.
            w.haushalte.iter_mut().for_each(|h| h.streiten(0.));
            w.regie.bande.retain(|b| b.2 > 0.);
        }
        schritt(w);
        if let Some(v) = &w.vergehen.offen {
            return Some(v.tat);
        }
    }
    None
}
fn frage(w: &mut Welt, ab: u8, bis: u8) -> Gelegenheit {
    let ende = w.zeit + 2.5 * TAG as f64;
    loop {
        schritt(w);
        if let Some(g) = w.gelegenheiten().iter().find(|g| matches!(g.was, Fall::Vergehen(k) if (ab..=bis).contains(&k))) {
            return g.clone();
        }
        assert!(w.zeit < ende, "keine Frage {ab} bis {bis}: {:?}", w.vergehen.offen);
    }
}
/// Whoever is content with the lord stays awake at his post and tells what he has seen.
fn zufrieden(w: &mut Welt) {
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(0.5, h.dank(), h.verdrossen()));
}
fn antwort(w: &mut Welt, g: &Gelegenheit, weg: u8) {
    w.befehl(Befehl::Urteil { frage: g.id, weg }).unwrap();
}
/// Somebody has eaten what was not theirs, and it is known already who.
fn ertappt(tat: Untat) -> (Welt, Gelegenheit) {
    let mut w = ruhig();
    lage(&mut w, tat, true);
    assert!(w.begehen(tat));
    let g = frage(&mut w, SPUR, 5);
    // Whoever is fond of the lord tells him.
    antwort(&mut w, &g, 0);
    let g = frage(&mut w, URTEIL, ROCK);
    let frau = tat == Untat::Mundraub && w.wer(g.mensch).unwrap().wer == Wer::Frau;
    assert_eq!((g.was, g.mensch), (Fall::Vergehen(if frau { ROCK } else { URTEIL + tat as u8 }), w.vergehen.offen.as_ref().unwrap().taeter));
    (w, g)
}
fn dank(w: &Welt, h: u32) -> f32 {
    w.haushalt(h).unwrap().dank()
}

#[test]
fn jede_untat_hat_ihre_ursache() {
    std::thread::scope(|t| {
        for tat in Untat::ALLE {
            t.spawn(move || {
                let mut w = ruhig();
                assert_eq!(bis_zur_tat(&mut w, tat, true, 9), Some(tat), "{tat:?} mit Ursache");
                let mut w = ruhig();
                assert_eq!(bis_zur_tat(&mut w, tat, false, 9), None, "{tat:?} ohne Ursache");
            });
        }
    });
}
/// A guard for so few people is enough for all that happens in the dark.
#[test]
fn eine_wache_beugt_vor() {
    let mut w = ruhig();
    lage(&mut w, Untat::Mundraub, true);
    w.steuer.satz = 30;
    assert!(w.anlass_zur_tat(Untat::Mundraub) && w.anlass_zur_tat(Untat::Kasse));
    wache(&mut w);
    assert!(!w.anlass_zur_tat(Untat::Mundraub) && !w.anlass_zur_tat(Untat::Kasse));
}
/// It lies there for whoever looks, and leads to the right door.
#[test]
fn die_spur_fuehrt_heim() {
    let mut w = ruhig();
    lage(&mut w, Untat::Mundraub, true);
    let vorher = w.bestand(Ware::Kohl);
    assert!(w.begehen(Untat::Mundraub));
    assert!(w.bestand(Ware::Kohl) < vorher);
    let v = w.vergehen.offen.clone().unwrap();
    assert!(w.requisiten_von(v.nr).count() >= 3);
    let heim = w.haushalt(v.haus).unwrap().haus.and_then(|h| w.bau(h)).map(|b| b.tuer()).unwrap();
    assert!(abstand(v.spur[0], v.ort) < 1. && abstand(*v.spur.last().unwrap(), heim) < 4., "{:?} {heim:?}", v.spur.last());
    assert!(w.schlechtes_gewissen(v.taeter));
    let g = frage(&mut w, SPUR, 5);
    assert!(w.requisiten_von(v.nr).count() >= 3 && g.mensch != v.taeter);
    // Cleared up by nobody: then it is swept away too.
    antwort(&mut w, &g, 4);
    for _ in 0..1200 {
        schritt(&mut w);
    }
    assert_eq!(w.requisiten_von(v.nr).count(), 0);
    assert!(!w.schlechtes_gewissen(v.taeter));
}
/// Asking, lying in wait and a bait all lead to whoever it was; a crowd that does not like the lord only shrugs.
#[test]
fn klaeren() {
    for weg in [0, 1, 2] {
        let mut w = ruhig();
        lage(&mut w, Untat::Mundraub, true);
        w.begehen(Untat::Mundraub);
        let g = frage(&mut w, SPUR, 5);
        let ab = w.zeit;
        zufrieden(&mut w);
        antwort(&mut w, &g, weg);
        let g = frage(&mut w, URTEIL, ROCK);
        assert_ne!(g.was, Fall::Vergehen(LEUGNET));
        assert_eq!(g.mensch, w.vergehen.offen.as_ref().unwrap().taeter);
        assert!(weg == 0 || w.zeit > ab + 0.3 * TAG as f64, "in einer Nacht");
    }
    let mut w = ruhig();
    lage(&mut w, Untat::Mundraub, true);
    w.begehen(Untat::Mundraub);
    let g = frage(&mut w, SPUR, 5);
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(-0.5, h.dank(), h.verdrossen()));
    antwort(&mut w, &g, 0);
    let g = frage(&mut w, VERDACHT, 15);
    assert_eq!(g.namen.split('|').count(), 3);
    assert!(w.vergehen.offen.as_ref().unwrap().verdacht.contains(&w.vergehen.offen.as_ref().unwrap().taeter));
}
/// Every verdict, and what it does at once.
#[test]
fn sechs_urteile() {
    for weg in 0..6 {
        let (mut w, g) = ertappt(Untat::Mundraub);
        let v = w.vergehen.offen.clone().unwrap();
        w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(0.1, 0., h.verdrossen()));
        let (truhe, kasten, lockt) = (w.taler, w.steuer.kasten, w.vergehen.lockt);
        antwort(&mut w, &g, weg);
        assert!(w.vergehen.offen.is_none());
        let d = dank(&w, v.haus);
        match weg {
            LAUFEN => assert!(d > 0.2 && w.vergehen.lockt > lockt),
            ERSETZEN => assert!(d.abs() < 0.1 && w.steuer.kasten > kasten && w.taler == truhe),
            BUSSE => assert!(d < -0.1 && w.steuer.kasten > kasten && w.taler == truhe),
            PRANGER => assert!(d < -0.3 && w.vergehen.lockt < lockt),
            VERBANNEN => assert!(d < -0.5 && w.vergehen.verbannte.len() == 1),
            _ => assert!(d > 0.1 && w.vergehen.kundschafter == Some(v.taeter)),
        }
        w.geldbilanz().unwrap();
        // One sees it too: at the pillory for a day, or gone for good.
        // Even who has a load in their arms at that moment.
        w.leute.iter_mut().filter(|m| m.id == v.taeter && m.traegt().is_none()).for_each(|m| m.aufnehmen(Ware::Stamm, 1));
        w.buch.rein[Ware::Stamm as usize] += 1;
        if weg == PRANGER {
            let platz = Some(w.schandplatz().0);
            let mut stand = 0;
            let ab = w.tag();
            while w.vergehen.pranger.is_some() {
                schritt(&mut w);
                let m = w.wer(v.taeter).unwrap();
                stand += (m.haltung == leute::Haltung::Trauern && platz.is_none_or(|p| abstand(p, m.ort) < 1.5)) as u32;
            }
            assert!(stand > 300 && w.tag() <= ab + 1, "nur {stand} Schritte am Pranger");
        }
        if weg == VERBANNEN {
            let ende = w.zeit + TAG as f64;
            while w.wer(v.taeter).is_some() && w.zeit < ende {
                schritt(&mut w);
            }
            assert!(w.wer(v.taeter).is_none(), "ist noch da");
            w.geldbilanz().unwrap();
        }
    }
}
/// Days later it comes up again, with the old matter named.
#[test]
fn das_urteil_wirkt_nach() {
    let (mut w, g) = ertappt(Untat::Mundraub);
    let haus = w.vergehen.offen.as_ref().unwrap().haus;
    antwort(&mut w, &g, PRANGER);
    assert!(!w.nachspiel(haus).unwrap().froh);
    w.regie.nachspiele.iter_mut().for_each(|n| n.stumm = n.haus != haus);
    let (bis, mut da) = (w.tag() + 7, 0);
    let mut gelesen = w.gemeldet;
    while w.tag() < bis {
        schritt(&mut w);
        let n = (w.gemeldet - gelesen) as usize;
        gelesen = w.gemeldet;
        da += w.meldungen.iter().rev().take(n).filter(|m| matches!(m.was, Was::Nachspiel(Fall::Vergehen(_), _, _, false))).count();
    }
    assert_eq!(da, 1);
}
/// Pointing at the wrong one: it comes out the next day, and everybody minds.
#[test]
fn den_falschen_strafen_kostet_bei_allen() {
    let mut w = ruhig();
    lage(&mut w, Untat::Mundraub, true);
    w.begehen(Untat::Mundraub);
    let g = frage(&mut w, SPUR, 5);
    antwort(&mut w, &g, 3);
    let g = frage(&mut w, VERDACHT, 15);
    let v = w.vergehen.offen.clone().unwrap();
    let falsch = v.verdacht.iter().position(|x| *x != v.taeter).unwrap();
    antwort(&mut w, &g, falsch as u8);
    let g = frage(&mut w, URTEIL, ROCK);
    assert_eq!((g.was, g.mensch), (Fall::Vergehen(LEUGNET), v.verdacht[falsch]));
    // Before the answer it is said that this may go wrong.
    assert!(w.weg_nachhall(&g, PRANGER as usize).iter().any(|n| n.gut().is_none()));
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(h.laune(), 0., h.verdrossen()));
    let haus = w.wer(g.mensch).unwrap().haushalt;
    antwort(&mut w, &g, PRANGER);
    let tag = w.tag();
    let raus = |w: &Welt| w.meldungen.iter().any(|m| matches!(m.was, Was::Vergehen(Kunde::Wahrheit, _)));
    while !raus(&w) {
        schritt(&mut w);
        assert!(w.tag() < tag + 5, "kommt nie heraus");
    }
    // That is what comes of it. Nobody sulks on top.
    assert!(w.tag() > tag && w.regie.nachspiele.iter().all(|n| n.stumm));
    assert!(w.haushalte.iter().all(|h| h.dank() < -0.05), "{:?}", w.haushalte.iter().map(|h| h.dank()).collect::<Vec<_>>());
    assert!(w.haushalte.iter().all(|h| h.id == haus || dank(&w, haus) < h.dank()));
}
/// Whoever lets everything go has a band in the wood; it can be bought off, taken on or driven out.
#[test]
fn aus_nachsicht_wird_eine_bande() {
    for weg in 0..3 {
        let mut w = ruhig();
        let tag = w.tag();
        lage(&mut w, Untat::Mundraub, false);
        for h in 0..3 {
            let haus = w.haushalte[h].id;
            w.vergehen.akten.push(Akte { tat: Untat::Mundraub, haus, urteil: Some(LAUFEN), tag });
        }
        while w.vergehen.bande.is_none() {
            schritt(&mut w);
            assert!(w.tag() < tag + 3, "keine Bande");
        }
        let id = w.vergehen.bande.unwrap();
        let da = |w: &Welt| w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none()).count();
        assert_eq!(da(&w), 3);
        assert!(w.leute.iter().any(|m| m.rolle == Rolle::Raeuber(id) && m.name == w.vergehen.anfuehrer));
        // They stay, and the village goes on asking its questions.
        let g = frage(&mut w, RAEUBER, RAEUBER);
        assert!(!w.regie_ruht());
        w.taler = 60;
        w.geld_zaehlen();
        if weg == 0 {
            let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
            hinein(&mut w, Ware::Waffen, 6);
            let wer: Vec<u32> = w.dorf().filter(|m| m.id != 0 && m.tauglich() && m.wer == Wer::Mann).map(|m| m.id).take(4).collect();
            w.leute.iter_mut().filter(|m| wer.contains(&m.id)).for_each(|m| (m.arbeit, m.waffe) = (Some(t), true));
            w.buch.rein[Ware::Waffen as usize] += wer.len() as i64;
        }
        let hort = w.banden.iter().find(|b| b.id == id).unwrap().hort.summe();
        assert!(hort > 0, "nichts gestohlen");
        antwort(&mut w, &g, weg);
        assert_eq!(w.taler, 60 - [0, SCHWEIGEGELD, HANDGELD][weg as usize]);
        let ende = w.zeit + 2. * TAG as f64;
        while w.banden.iter().any(|b| b.id == id) {
            schritt(&mut w);
            assert!(w.zeit < ende, "Weg {weg}: {} noch da", da(&w));
        }
        assert!(w.vergehen.kundschafter.is_some() == (weg == 2));
    }
}
/// Whoever was sent away is among the next robbers.
#[test]
fn verbannte_kommen_wieder() {
    let (mut w, g) = ertappt(Untat::Mundraub);
    let name = w.wer(g.mensch).unwrap().name.clone();
    antwort(&mut w, &g, VERBANNEN);
    let bis = w.tag() + 3;
    while w.tag() < bis || w.stunde() < 17.5 {
        schritt(&mut w);
    }
    let start = w.versteck();
    w.vorhaben = Some(nacht::Vorhaben { start, koepfe: 4, frueh: false });
    let ende = w.zeit + 0.4 * TAG as f64;
    while !w.leute.iter().any(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.name == name) {
        schritt(&mut w);
        assert!(w.zeit < ende, "{name} ist nicht dabei");
    }
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Vergehen(Kunde::Wiedersehen, _))));
}
/// Saved at every stage, it goes on the same way.
#[test]
fn gespeichert_mitten_im_klaeren() {
    let mut w = ruhig();
    lage(&mut w, Untat::Mundraub, true);
    w.begehen(Untat::Mundraub);
    let g = frage(&mut w, SPUR, 5);
    let mut x = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(x.vergehen, w.vergehen);
    zufrieden(&mut x);
    antwort(&mut x, &g, 1);
    let mut y = Welt::laden(&x.speichern()).unwrap();
    assert_eq!(y.vergehen, x.vergehen);
    let g = frage(&mut y, URTEIL, ROCK);
    antwort(&mut y, &g, PRANGER);
    let z = Welt::laden(&y.speichern()).unwrap();
    assert_eq!(z.vergehen, y.vergehen);
    // One from before knows nothing of all this.
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    alt.as_object_mut().unwrap().remove("vergehen");
    assert_eq!(Welt::laden(&alt.to_string()).unwrap().vergehen, Buch::default());
}
/// Judging makes nobody rich, letting off gets cheaper every time, and the same house is not drawn again and again.
#[test]
fn keine_schlupfloecher() {
    // The hand in the chest: what was taken comes back, never more.
    let mut w = ruhig();
    lage(&mut w, Untat::Kasse, true);
    let truhe = w.taler;
    assert!(w.begehen(Untat::Kasse));
    let fehlt = truhe - w.taler;
    assert!(fehlt > 0);
    let haus = w.vergehen.offen.as_ref().unwrap().haus;
    let h = w.haushalte.iter_mut().find(|h| h.id == haus).unwrap();
    h.stelle_beutel(h.beutel() + 10_000, h.verdient(), h.schuldet(), h.besteuert());
    w.geld_zaehlen();
    let g = frage(&mut w, SPUR, 5);
    antwort(&mut w, &g, 0);
    let g = frage(&mut w, URTEIL, ROCK);
    let vorher = w.taler;
    antwort(&mut w, &g, BUSSE);
    assert_eq!(w.taler, vorher + fehlt);
    w.geldbilanz().unwrap();
    // The same house again: not for days.
    lage(&mut w, Untat::Mundraub, true);
    assert!(w.begehen(Untat::Mundraub));
    assert_ne!(w.vergehen.offen.as_ref().unwrap().haus, haus);
    // Mercy over and over: the village stops thanking for it.
    let (mut w, g) = ertappt(Untat::Mundraub);
    let erste = g.wege[LAUFEN as usize].clone();
    antwort(&mut w, &g, LAUFEN);
    lage(&mut w, Untat::Mundraub, true);
    assert!(w.begehen(Untat::Mundraub));
    let g = frage(&mut w, SPUR, 5);
    antwort(&mut w, &g, 0);
    let g = frage(&mut w, URTEIL, ROCK);
    let alle = |x: &Weg| x.folgen.iter().any(|f| matches!(f, Folge::DankAllen(n) if *n > 0.));
    assert!(alle(&erste) && !alle(&g.wege[LAUFEN as usize]));
    // Children are not left alone, and one scout is enough.
    let haus = w.wer(g.mensch).unwrap().haushalt;
    w.leute.iter_mut().filter(|m| m.haushalt == haus && m.id != g.mensch).for_each(|m| m.wer = Wer::Kind);
    w.vergehen.kundschafter = Some(0);
    let kinder = w.dorf().filter(|m| m.haushalt == haus).count() > 1;
    assert!(!w.weg_moeglich(&g, DIENST) && w.weg_moeglich(&g, VERBANNEN) != kinder);
}
/// A whole year under a lord they are fond of and one they are not, with the same causes lying about.
#[test]
fn ein_jahr_beliebt_und_verhasst() {
    let jahr = |laune: f32| {
        let mut w = ruhig();
        let (bis, mut heut, mut nr, mut n) = (w.tag() + kalender::JAHR, u32::MAX, 0, HashMap::<Untat, u32>::new());
        let mut taeter = vec![];
        while w.tag() < bis {
            if w.tag() != heut {
                heut = w.tag();
                // Now and then food is short, the tax is high, something is kept back.
                essen(&mut w, if heut % 4 == 0 { 3.8 } else { 12. });
                w.steuer.satz = if heut % 6 < 3 { 20 } else { 10 };
                w.steuer.gesperrt[Ware::Kohl as usize] = heut % 5 < 2;
                w.taler = 60;
                w.geld_zaehlen();
            }
            if w.takt % 600 == 0 {
                w.haushalte.iter_mut().for_each(|h| {
                    h.stelle_not(0., 0.);
                    h.auspacken();
                    h.stelle_stimmung(laune, 0.6 * laune, h.verdrossen())
                });
            }
            w.schritt();
            assert!(
                w.offene_fragen() <= 1,
                "zwei Fragen zugleich: {:?}, {:?}, {:?}, {:?}",
                w.regie.offen.iter().map(|g| g.was).collect::<Vec<_>>(),
                w.vorfall_fragt().map(|v| v.was),
                w.bitten.iter().filter(|b| b.stand == wunsch::Stand::Offen).map(|b| b.was).collect::<Vec<_>>(),
                w.fehde()
            );
            if let Some(v) = w.vergehen.offen.as_ref().filter(|v| v.nr != nr) {
                nr = v.nr;
                *n.entry(v.tat).or_default() += 1;
                // Not the same family over and over.
                assert!(taeter.iter().all(|x: &(u32, u32)| x.0 != v.haus || x.1 + 8 <= w.tag()), "schon wieder Haus {}: {taeter:?}", v.haus);
                taeter.push((v.haus, w.tag()));
            }
            if let Some(g) = w.gelegenheiten().first().filter(|g| g.steht > 15.).cloned() {
                let k = match g.was {
                    Fall::Vergehen(SPUR..=5) => 0,
                    Fall::Vergehen(URTEIL..=ROCK) => ERSETZEN,
                    _ => (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(&g, k)).unwrap_or(0),
                };
                let _ = w.befehl(Befehl::Urteil { frage: g.id, weg: k });
            }
        }
        println!("Laune {laune}: {n:?}");
        assert!(n.values().all(|&x| x <= 4) && (n.values().sum::<u32>() < 4 || n.len() > 1), "immer dasselbe: {n:?}");
        n.values().sum::<u32>()
    };
    let (gut, schlecht) = std::thread::scope(|t| {
        let a = t.spawn(|| jahr(0.7));
        let b = t.spawn(|| jahr(-0.5));
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("im Jahr: beliebt {gut}, verhasst {schlecht}");
    assert!(gut <= 2, "beliebt und doch {gut} Vergehen");
    assert!((4..=9).contains(&schlecht), "verhasst: {schlecht} Vergehen");
}
/// Every verdict gets its line, what comes of it stands under it, and the book does not grow for ever.
#[test]
fn die_chronik_schreibt_mit() {
    let (mut w, g) = ertappt(Untat::Mundraub);
    antwort(&mut w, &g, PRANGER);
    let e = w.dorfchronik.last().unwrap().clone();
    assert_eq!((e.was, e.weg, e.koepfe.len()), (g.was, PRANGER, 2));
    let haus = w.wer(g.mensch).unwrap().haushalt;
    w.regie.nachspiele.iter_mut().for_each(|n| n.stumm = n.haus != haus);
    let bis = w.tag() + 7;
    while w.tag() < bis {
        schritt(&mut w);
    }
    assert!(!w.dorfchronik.iter().find(|x| x.namen == e.namen).unwrap().danach.is_empty());
    assert_eq!(Welt::laden(&w.speichern()).unwrap().dorfchronik, w.dorfchronik);
    // Looking into it is no line, and only so many are kept.
    for _ in 0..chronik::ZEILEN + 5 {
        w.dorfchronik.push(e.clone());
    }
    let mut x = w;
    x.vergehen.akten.clear();
    lage(&mut x, Untat::Mundraub, true);
    assert!(x.begehen(Untat::Mundraub));
    let f = frage(&mut x, SPUR, 5);
    antwort(&mut x, &f, 0);
    let f = frage(&mut x, URTEIL, ROCK);
    antwort(&mut x, &f, ERSETZEN);
    assert_eq!(x.dorfchronik.len(), chronik::ZEILEN);
    assert_eq!((x.dorfchronik.last().unwrap().was, x.dorfchronik.last().unwrap().weg), (f.was, ERSETZEN));
}
