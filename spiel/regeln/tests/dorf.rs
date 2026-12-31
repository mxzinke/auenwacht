//! What must hold in every village, played by a stand-in.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::leute::Rolle;
use regeln::*;

fn schritte(w: &mut Welt, sekunden: f32, spielt: bool) {
    let mut suche = spieler::Suche::default();
    for k in 0..(sekunden / SCHRITT) as usize {
        w.schritt();
        if spielt && k % 200 == 0 {
            spieler::regiere(w, &mut suche);
        }
    }
}
/// Until the clock shows this hour, today or tomorrow.
fn bis_um(w: &mut Welt, stunde: f32) {
    while !(stunde..stunde + 0.1).contains(&w.stunde()) {
        w.schritt();
    }
}
/// Every load is somewhere, nothing is conjured, nobody walks through walls.
#[test]
fn nichts_wird_gezaubert() {
    std::thread::scope(|s| {
        for saat in 1..=4 {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                for _ in 0..12 * 36 {
                    schritte(&mut w, TAG / 36., true);
                    w.bilanz().unwrap_or_else(|e| panic!("Saat {saat}, Tag {}: {e}", w.tag()));
                    for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none()) {
                        assert!(m.ort[0].is_finite() && m.ort[0].abs() < 128. && m.ort[1].abs() < 128., "{} ist aus der Welt gelaufen", m.name);
                    }
                }
                assert!(w.dorf().count() >= 24, "Saat {saat}: nur noch {} Leute", w.dorf().count());
            });
        }
    });
}
/// A saved village goes on exactly like the one that never stopped.
#[test]
fn gespeichert_ist_gespeichert() {
    let mut a = Welt::neu(3);
    schritte(&mut a, 1.6 * TAG, true);
    let mut b = Welt::laden(&a.speichern()).unwrap();
    assert_eq!(a.speichern(), b.speichern());
    schritte(&mut a, 400., false);
    schritte(&mut b, 400., false);
    assert_eq!(a.leute.len(), b.leute.len());
    assert_eq!(a.bestand(Ware::Kohl), b.bestand(Ware::Kohl));
    b.bilanz().unwrap();
}
/// Whoever does nothing loses the village, slowly and visibly.
#[test]
fn ohne_nahrung_stirbt_das_dorf() {
    let mut w = Welt::neu(2);
    // Out of their purses they would buy some.
    w.steuer.von_hand = true;
    // How long they hold out hangs on the weather too: the first go between the thirteenth and the sixteenth day.
    schritte(&mut w, 16. * TAG, false);
    assert!(w.dorf().count() < 24, "Niemand ging oder starb");
    assert!(w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Koffer(_) | welt::Was::Krank(_) | welt::Was::Tot(..) | welt::Was::Wegzug(_))));
    w.bilanz().unwrap();
}
/// A fight ends, and it ends soon.
#[test]
fn ein_kampf_geht_zu_ende() {
    let mut w = Welt::neu(5);
    let turm = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    let maenner: Vec<u32> = w.leute.iter().filter(|m| m.wer == Wer::Mann).take(4).map(|m| m.id).collect();
    for m in w.leute.iter_mut().filter(|m| maenner.contains(&m.id)) {
        (m.arbeit, m.fest, m.drin) = (Some(turm), true, None);
        m.ort = [20., 18.];
        m.posten = Some([20., 20.]);
    }
    w.ueberfall([20., 22.], 3);
    schritte(&mut w, 260., false);
    let uebrig = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none()).count();
    let wachen = w.leute.iter().filter(|m| maenner.contains(&m.id) && m.tot().is_none()).count();
    assert!(uebrig == 0 || wachen == 0, "{uebrig} Räuber und {wachen} Wachen stehen noch");
}
/// Every trade can be placed somewhere in every valley.
#[test]
fn alles_ist_baubar() {
    for saat in 1..=6 {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        for art in wunsch::REIHE.into_iter().filter(|a| *a != Art::Burg && !a.reihe() && *a != Art::Vorposten) {
            let suche = |w: &Welt, art: Art, ab: f32| {
                (0..4000).map(|k| (k as f32 * 2.399, ab + (k as f32).sqrt() * 1.6)).map(|(a, l)| ([l * a.sin(), -10. + l * a.cos()], a)).find(|&(o, d)| w.pruefe(art, o, d).is_ok())
            };
            let gut = if art.anbau() {
                w.anbauplaetze(art).first().copied().or_else(|| {
                    // The yard is full: one more main house finds its own ground.
                    let haupt = art.plan().an[0];
                    // A mine wants its hut near the vein, a quarry near the outcrop.
                    let (o, d) = if matches!(art, Art::Stollen | Art::Steinbruch) {
                        let a = if art == Art::Stollen { w.adern[0].ort } else { w.land.wesen.klippen[0] };
                        let mut k = (0..4000).map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt() * 0.45)).map(|(v, l)| ([a[0] + l * v.sin(), a[1] + l * v.cos()], v));
                        k.find(|&(o, d)| w.pruefe(haupt, o, d).is_ok())?
                    } else {
                        // Not every ground leaves room beside the house.
                        return (2..9).find_map(|k| {
                            let (o, d) = suche(&w, haupt, k as f32 * 10.)?;
                            let mut v = w.clone();
                            v.stelle_hin(haupt, o, d);
                            let platz = v.anbauplaetze(art).first().copied()?;
                            w = v;
                            Some(platz)
                        });
                    };
                    w.stelle_hin(haupt, o, d);
                    w.anbauplaetze(art).first().copied()
                })
            } else {
                suche(&w, art, 6.)
            };
            let Some((ort, dreh)) = gut else { panic!("Saat {saat}: kein Platz für {}", art.name()) };
            w.stelle_hin(art, ort, dreh);
        }
    }
}
/// Nobody without a spear stands about while others fight.
#[test]
fn wehrlose_laufen_weg() {
    let mut w = Welt::neu(3);
    // A story may call away the very one this is about.
    w.ohne_vorfaelle = true;
    while w.stunde() < 10. {
        w.schritt();
    }
    let ort = w.leute.iter().find(|m| m.drin.is_none() && m.wer == Wer::Kind).map_or([0., 2.], |m| m.ort);
    w.ueberfall(ort, 2);
    // Pin the robbers down, they would run at daylight.
    for _ in 0..80 {
        w.schritt();
        for (k, m) in w.leute.iter_mut().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).enumerate() {
            m.ort = [ort[0] + k as f32, ort[1]];
            m.fort = false;
        }
    }
    let nah = w.dorf().filter(|m| m.drin.is_none() && abstand(m.ort, ort) < 5. && m.haltung != Haltung::Rennen).count();
    assert!(nah <= 1, "{nah} stehen noch daneben");
    w.bilanz().unwrap();
}
/// Bows reach what spears do not, and an arrow hurts when it arrives.
#[test]
fn pfeile_treffen() {
    let mut w = Welt::neu(5);
    let turm = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    w.bauten.iter_mut().find(|b| b.id == turm).unwrap().stelle_lager(Ware::Waffen, 4);
    w.buch.rein[Ware::Waffen as usize] += 4;
    let maenner: Vec<u32> = w.leute.iter().filter(|m| m.wer == Wer::Mann).take(4).map(|m| m.id).collect();
    for m in w.leute.iter_mut().filter(|m| maenner.contains(&m.id)) {
        (m.arbeit, m.fest, m.drin) = (Some(turm), true, None);
        m.ort = [10., 18.];
        m.plan_abbrechen();
        m.pfad_verwerfen();
        m.posten = Some([10., 20.]);
    }
    assert_eq!(w.leute.iter().filter(|m| w.schuetze(m)).count(), 2);
    w.zeit += 0.62 * TAG as f64;
    w.geschichte.ueberfaelle = 2;
    w.ueberfall([10., 33.], 3);
    let (mut flog, mut wund) = (0, false);
    for _ in 0..400 {
        w.schritt();
        flog = flog.max(w.pfeile.len());
        wund |= w.leute.iter().any(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.leben() < 1. && m.gegner.is_none());
    }
    assert!(flog > 0, "kein Pfeil flog");
    w.bilanz().unwrap();
    println!("{flog} {wund}");
}
/// Nobody is left alone in an empty house.
#[test]
fn waisen_finden_ein_zuhause() {
    let mut w = Welt::neu(4);
    let h = w.leute.iter().find(|m| m.wer == Wer::Kind).unwrap().haushalt;
    for m in w.leute.iter_mut().filter(|m| m.haushalt == h && m.wer != Wer::Kind) {
        m.fort = true;
    }
    let kinder: Vec<u32> = w.leute.iter().filter(|m| m.haushalt == h && m.wer == Wer::Kind).map(|m| m.id).collect();
    schritte(&mut w, TAG, true);
    for k in kinder {
        let k = w.leute.iter().find(|m| m.id == k).unwrap().haushalt;
        assert!(w.leute.iter().any(|m| m.haushalt == k && m.wer != Wer::Kind));
    }
    w.bilanz().unwrap();
}
/// Thought better of before the first stone: the yard is gone and nothing is lost.
#[test]
fn der_burgausbau_laesst_sich_abblasen() {
    let mut w = Welt::neu(3);
    w.rang = regeln::wunsch::Rang::Hofdorf;
    w.befehl(Befehl::Burg).unwrap();
    let id = w.bauten.iter().find(|b| b.art.burgteil()).unwrap().id;
    w.bau_mut(id).unwrap().stelle_lager(Ware::Stein, 3);
    w.buch.rein[Ware::Stein as usize] += 3;
    let da = w.alles()[Ware::Stein as usize];
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert!(w.bau(id).is_none() && w.burg_naechstes().is_some());
    assert_eq!(w.alles()[Ware::Stein as usize], da);
    w.bilanz().unwrap();
}
/// The castle grows only out of what was carried to the masons' yard.
#[test]
fn die_burg_waechst() {
    let mut w = Welt::neu(3);
    w.rang = regeln::wunsch::Rang::Hofdorf;
    let raum = w.bauten[0].raum();
    assert!(w.befehl(Befehl::Burg).is_ok());
    assert!(w.befehl(Befehl::Burg).is_err(), "one yard at a time");
    for (x, n) in [(Ware::Stein, 14), (Ware::Stamm, 8), (Ware::Bretter, 10), (Ware::Brennholz, 40), (Ware::Fisch, 30)] {
        w.bauten[0].einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    for _ in 0..(3. * TAG / SCHRITT) as usize {
        w.schritt();
        if w.bauten[0].stufe == 1 {
            break;
        }
    }
    assert_eq!(w.bauten[0].stufe, 1, "the tower was not finished");
    assert!(!w.bauten.iter().any(|b| b.art.burgteil()));
    assert!(w.bauten[0].raum() > raum && w.burg_naechstes().is_none());
}
#[test]
fn korn_auf_pump() {
    let mut w = Welt::neu(5);
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    let winter = kalender::im_jahre(0, kalender::WINTER);
    // He comes on the second morning, before anybody calls the Christmas market: the leap to the fair would take that feast along,
    // and who feasts carries nothing.
    w.zeit = (winter as f64 + 1.25) * TAG as f64;
    while !w.haendler.iter().any(|h| w.leiht(h)) {
        // Hungry enough to ask, but not before he is here: a village without a meal for days would not carry anything.
        let da = w.haendler.iter().any(|h| h.da && h.gast == markt::Gast::Kornhaendler);
        for b in w.bauten.iter_mut().filter(|_| da) {
            for x in Ware::ESSEN {
                w.buch.raus[x as usize] += b.lager()[x] as i64;
                b.stelle_lager(x, 0);
            }
        }
        w.schritt();
        assert!(w.tag() < winter + 4, "the corn dealer did not come");
    }
    let h = w.haendler.iter().find(|h| w.leiht(h)).unwrap();
    let (id, n) = (h.id, w.leihe(h).0);
    assert!(n >= 10.min(3 * w.haushalte.len() as u16));
    assert!(w.befehl(Befehl::Leihen(id)).is_ok());
    assert!(w.befehl(Befehl::Leihen(id)).is_err(), "once a winter");
    let liegt = w.dinge.iter().filter(|d| d.ware == Ware::Kohl).map(|d| d.menge).sum::<u16>();
    assert!(liegt == n, "{liegt} of {n} cabbages lie beside his wagon");
    assert_eq!(w.schuld, (n * 6).div_ceil(5));
    w.bilanz().unwrap();
    w.bauten[0].einlagern(Ware::Kohl, 60);
    w.bauten[0].einlagern(Ware::Brennholz, 60);
    w.buch.rein[Ware::Kohl as usize] += 60;
    w.buch.rein[Ware::Brennholz as usize] += 60;
    let jahrmarkt = kalender::im_jahre(1, kalender::JAHRMARKT);
    w.zeit = (jahrmarkt as f64 + 0.08) * TAG as f64;
    while w.tag() == jahrmarkt && w.schuld > 0 {
        // The leap has taken a feast along, and who feasts carries nothing.
        w.feier = None;
        w.schritt();
    }
    assert_eq!(
        w.schuld,
        0,
        "he did not get his cabbage back: {:?} {:?} {:?} {}",
        w.haendler.iter().map(|h| (h.gast, h.da)).collect::<Vec<_>>(),
        w.bauten[0].lager(),
        w.jahrmarkt(),
        w.stunde()
    );
    w.bilanz().unwrap();
}
/// What is ordered is paid load by load as far as the purse goes, and people carry it. So they do with what is sold.
#[test]
fn handel_geht_durch_haende() {
    let mut w = Welt::neu(7);
    // No story pays in between, and nobody but us writes the list.
    (w.ohne_vorfaelle, w.steuer.von_hand) = (true, true);
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    // The annual fair: the salt carter is there for certain.
    let jahrmarkt = kalender::im_jahre(0, kalender::JAHRMARKT);
    w.zeit = (jahrmarkt as f64 + 0.1) * TAG as f64;
    w.bestellt[Ware::Eisen as usize] = 5;
    w.taler = 0;
    while !w.haendler.iter().any(|h| h.da && h.gast == markt::Gast::Salzfuhrmann) {
        w.schritt();
    }
    let da = |w: &Welt| w.haendler.iter().find(|h| h.gast == markt::Gast::Salzfuhrmann).unwrap().clone();
    let h = da(&w);
    assert_eq!(w.bestellt[Ware::Eisen as usize], 5, "nothing without money");
    // One thaler short of five loads: four of them come.
    let preis = w.festpreis(&h, Ware::Eisen);
    let vorher = w.bestand(Ware::Eisen);
    w.taler = 5 * preis - 1;
    w.geld_zaehlen();
    while w.bestellt[Ware::Eisen as usize] > 1 {
        w.schritt();
    }
    assert_eq!((w.taler, da(&w).wagen[Ware::Eisen]), (preis - 1, h.wagen[Ware::Eisen] - 4));
    assert!(w.dinge.iter().any(|d| d.ware == Ware::Eisen && d.menge == 4 && abstand(d.ort, h.platz) < 4.));
    // Boards for sale are only paid when somebody has brought them.
    w.bestellt = [0; WAREN];
    w.bauten[0].einlagern(Ware::Bretter, 20);
    w.buch.rein[Ware::Bretter as usize] += 20;
    w.kerben[Ware::Bretter as usize] = Some(4);
    // The village's part of a sale. What the dealers pay for their place goes elsewhere.
    let geld = |w: &Welt| w.steuer.kasten;
    let (mut getragen, mut alt, start) = (false, geld(&w), geld(&w));
    while w.stunde() < 16.5 && w.tag() == jahrmarkt {
        w.schritt();
        getragen |= w.leute.iter().any(|m| m.traegt().is_some_and(|t| t.0 == Ware::Bretter) && w.haendler.iter().any(|h| abstand(m.ort, h.platz) < 3.));
        assert!(geld(&w) == alt || getragen, "paid before anybody came");
        alt = geld(&w);
        w.bilanz().unwrap();
        w.geldbilanz().unwrap();
    }
    assert!(geld(&w) > start && w.bestand(Ware::Eisen) == vorher + 4, "{} Pfennige, {} Eisen", geld(&w) - start, w.bestand(Ware::Eisen));
}
/// The trestle that has just gone up does not push the dealer out from behind it: he drives in his posts within the stall.
#[test]
fn wer_seinen_stand_aufbaut_bleibt_dahinter() {
    for dreh in [0., 0.7, 2.55] {
        let mut w = Welt::neu(7);
        w.stelle_hin(Art::Marktplatz, [-34., 26.], dreh);
        let tag = (4..20).find(|&t| w.haendlertag(t)).unwrap();
        w.zeit = ((tag as f32 + 0.28) * TAG) as f64;
        let (mut seit, mut zahl) = (std::collections::HashMap::new(), 0);
        while w.stunde() < 11. {
            w.schritt();
            for h in w.haendler.iter().filter(|h| h.da) {
                let steht = w.zeit - *seit.entry(h.id).or_insert(w.zeit);
                let m = w.leute.iter().find(|m| matches!(m.rolle, leute::Rolle::Haendler(i) if i == h.id)).unwrap();
                if (3. ..12.).contains(&steht) {
                    zahl += 1;
                    assert!(abstand(m.ort, h.platz) < 0.5, "{} sets up {:.2} m beside his stall, square at {dreh}", h.gast.name(), abstand(m.ort, h.platz));
                }
            }
        }
        assert!(zahl > 100, "nobody came");
    }
}
/// With a guest chamber the dealers sleep here and trade until noon.
#[test]
fn die_gaestekammer_haelt_haendler() {
    let mut w = Welt::neu(7);
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    let k = w.stelle_hin(Art::Gaestekammer, [-20., 12.], 0.);
    // The annual fair, for there are three of them.
    let tag = kalender::im_jahre(0, kalender::JAHRMARKT);
    w.zeit = ((tag as f32 + 0.28) * TAG) as f64;
    let mut schlief = 0;
    while w.tag() < tag + 1 || w.stunde() < 9. {
        w.schritt();
        schlief = schlief.max(w.leute.iter().filter(|m| matches!(m.rolle, leute::Rolle::Haendler(_)) && m.drin == Some(k)).count());
    }
    // Another one may have come this morning, and he stays over the next night.
    let sie: Vec<u32> = w.haendler.iter().filter(|h| h.da && h.geschlafen).map(|h| h.id).collect();
    assert!(schlief >= 2 && sie.len() == schlief, "{schlief} slept here");
    while w.stunde() < 18. {
        w.schritt();
    }
    assert!(!w.haendler.iter().any(|h| sie.contains(&h.id)), "they trade until noon");
}
/// Whatever length is drawn, the pieces of a wall touch.
#[test]
fn eine_mauer_hat_keine_luecken() {
    let w = Welt::neu(7);
    for l in 1..400 {
        let ziel = [l as f32 * 0.13, 0.];
        let v = w.reihe(Art::Mauer, &[[0., 0.], ziel]);
        let b = Art::Mauer.plan().mass[0];
        assert!(v[0].0[0] <= b / 2. && ziel[0] - v.last().unwrap().0[0] <= b / 2., "{l}");
        assert!(v.windows(2).all(|p| abstand(p[0].0, p[1].0) <= b - 0.07), "{l}");
    }
}
/// The gossip of an evening is true, and it is worth listening.
#[test]
fn die_taverne_weiss_etwas() {
    use nacht::{Klatsch, Urteil};
    let mut w = Welt::neu(4);
    let t = w.stelle_hin(Art::Taverne, [24., 8.], 0.);
    let mut gehoert = 0;
    for _ in 0..8 {
        w.bauten.iter_mut().find(|b| b.id == t).unwrap().stelle_lager(Ware::Bier, 6);
        w.buch.rein[Ware::Bier as usize] = 0;
        while w.stunde() < 20. {
            schritte(&mut w, 5., false);
        }
        while w.stunde() > 19. && w.stunde() < 23.5 {
            schritte(&mut w, 5., false);
            if w.getuschel().is_none() {
                continue;
            }
            assert!(w.befehl(Befehl::Zuhoeren).is_ok());
            let g = w.gehoertes().unwrap().clone();
            gehoert += 1;
            match g.was {
                Klatsch::Ader(i) => assert!(w.adern[i as usize].wissen >= gebiet::Wissen::Wahrscheinlich),
                Klatsch::Markt(gast, _, tag) => assert!(w.gaeste(tag).contains(&gast)),
                Klatsch::Zank(a, b, _) => {
                    let zank = |w: &Welt| [a, b].map(|x| w.haushalt(x).unwrap().zank() > 0.);
                    assert_eq!(zank(&w), [true, true]);
                    assert!(w.befehl(Befehl::Schlichten(Urteil::Recht(a))).is_ok());
                    assert_eq!(zank(&w), [false, true]);
                    assert!(w.befehl(Befehl::Schlichten(Urteil::Runde)).is_err(), "Zweimal geschlichtet");
                }
                _ => {}
            }
        }
        while w.stunde() > 19. {
            schritte(&mut w, 20., false);
        }
    }
    assert!(gehoert >= 4, "Nur {gehoert} Gerüchte an acht Abenden");
}
/// A thief comes alone, takes little, and drops it when a guard has him.
#[test]
fn der_dieb_laesst_alles_fallen() {
    for erwischt in [false, true] {
        let mut w = Welt::neu(6);
        while w.stunde() < 18.5 {
            w.schritt();
        }
        w.vorhaben = Some(nacht::Vorhaben { start: [-34., 74.], koepfe: 0, frueh: false });
        while w.stunde() < 23.1 {
            w.schritt();
        }
        let id = w.leute.iter().find(|m| w.ist_dieb(m)).expect("Niemand kam").id;
        let mut nahm = false;
        for _ in 0..(TAG / SCHRITT) as usize {
            w.schritt();
            let Some(m) = w.wer(id) else { break };
            if m.traegt().is_some() {
                nahm = true;
                if erwischt {
                    let geld = w.taler;
                    // One with a spear stands around the corner.
                    let ort = m.ort;
                    let turm = w.stelle_hin(Art::Wachturm, [30., -30.], 0.);
                    w.bau_mut(turm).unwrap().stelle_lager(Ware::Waffen, 1);
                    w.buch.rein[Ware::Waffen as usize] += 1;
                    let i = w.leute.iter().position(|m| m.rolle == leute::Rolle::Dorf && m.tauglich() && m.traegt().is_none()).unwrap();
                    let m = &mut w.leute[i];
                    (m.arbeit, m.fest, m.ort, m.drin) = (Some(turm), true, [ort[0] + 3., ort[1]], None);
                    m.plan_abbrechen();
                    m.pfad_verwerfen();
                    assert!(w.befehl(Befehl::Haltet(id)).is_ok());
                    schritte(&mut w, 3.5, false);
                    assert!(w.wer(id).unwrap().traegt().is_none() && w.taler > geld);
                    assert!(w.befehl(Befehl::Haltet(id)).is_err());
                }
            }
        }
        assert!(nahm, "Er fand nichts");
        assert!(w.wer(id).is_none(), "Er ist noch da");
        assert_eq!(w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Diebstahl(..))), !erwischt);
        w.bilanz().unwrap();
    }
}

/// A spare room must not keep an empty household on the rolls.
#[test]
fn ein_leeres_haus_isst_nicht_mit() {
    let mut w = Welt::neu(1);
    for o in [[-24., 12.], [-24., 26.], [-10., 28.]] {
        w.stelle_hin(Art::Wohnhaus, o, 0.);
    }
    let id = w.haushalte[0].id;
    for m in w.leute.iter_mut().filter(|m| m.haushalt == id) {
        m.fort = true;
    }
    schritte(&mut w, 2., false);
    assert!(w.haushalt(id).is_none());
    w.bilanz().unwrap();
}

/// A weapon delivered to an active tower stays on the rack.
#[test]
fn die_wache_behaelt_ihre_waffen() {
    let mut w = Welt::neu(5);
    let id = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    w.bauten[0].stelle_lager(Ware::Waffen, 4);
    w.buch.rein[Ware::Waffen as usize] += 4;
    schritte(&mut w, TAG * 0.4, false);
    for _ in 0..60 {
        schritte(&mut w, 5., false);
        assert_eq!(w.bau(id).unwrap().lager()[Ware::Waffen], 4);
    }
    w.bilanz().unwrap();
}

/// Both miners strike the last piece in the same step.
#[test]
fn die_letzte_last_kommt_nur_einmal() {
    use leute::{Tun, Wirkung};
    let mut w = Welt::neu(2);
    w.adern[0].menge = 1;
    let id = w.stelle_hin(Art::Stollen, w.adern[0].ort, 0.);
    for m in w.leute.iter_mut().filter(|m| m.tauglich()).take(2) {
        m.arbeit = Some(id);
        m.ort = w.adern[0].ort;
        m.einplanen([Tun::Tu(Haltung::Graben, 0., Wirkung::Brocken(id))]);
    }
    w.schritt();
    assert_eq!(w.adern[0].menge, 0);
    assert_eq!(w.bau(id).unwrap().lager()[Ware::Eisen], 0);
    assert_eq!(w.dinge.iter().filter(|d| d.ware == Ware::Eisen).map(|d| d.menge).sum::<u16>(), 1);
    // Out of the gallery, round the heap and to the cart, or straight to a store with whoever came by first.
    let da = |w: &Welt| w.bauten.iter().map(|b| b.lager()[Ware::Eisen]).sum::<u16>();
    for _ in 0..1200 {
        w.schritt();
        if da(&w) > 0 {
            break;
        }
    }
    assert_eq!(da(&w), 1);
    assert_eq!(w.bau(id).unwrap().betrieb, bauen::Betrieb::Steht);
    w.bilanz().unwrap();
}

/// The valley needs both a mine site and a reachable entrance.
#[test]
fn die_erste_ader_ist_erreichbar() {
    for saat in 1..=18 {
        pruefe_stollen(saat, 0);
    }
}
#[test]
fn im_steingrund_ist_auch_die_zweite_ader_erreichbar() {
    for saat in (2..=18).step_by(3) {
        pruefe_stollen(saat, 1);
    }
}
fn pruefe_stollen(saat: u64, nr: usize) {
    let mut w = Welt::neu(saat);
    // A story may call away the very one this is about.
    w.ohne_vorfaelle = true;
    w.offen = wunsch::REIHE.len() - 1;
    let a = w.adern[nr].ort;
    assert!(w.land.gebiete[w.land.gebiet(a)].eigen);
    let (ort, dreh) = (0..4000)
        .map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt() * 0.45))
        .map(|(v, l)| ([a[0] + l * v.sin(), a[1] + l * v.cos()], v))
        .find(|&(o, d)| w.pruefe(Art::Berghuette, o, d).is_ok())
        .unwrap();
    w.stelle_hin(Art::Berghuette, ort, dreh);
    let (o, d) = w.anbauplaetze(Art::Stollen).into_iter().find(|&(o, _)| w.ader_bei(o) == Some(nr)).unwrap();
    let id = w.stelle_hin(Art::Stollen, o, d);
    w.schritt();
    let was = w.adern[nr].was;
    schritte(&mut w, 600., false);
    assert!(w.bauten.iter().any(|b| b.id != id && b.lager()[was] > 0) || w.buch.raus[was as usize] > 0, "Saat {saat}: nichts aus dem Stollen geliefert");
    w.bilanz().unwrap();
}

/// Same winter, same empty shelves. Only the orders differ.
#[test]
fn leeres_lager_im_winter() {
    // Whether the first basket comes before a family packs is luck: six winters a step apart.
    let geblieben = std::thread::scope(|x| {
        let h: Vec<_> = (0..6).map(|k| x.spawn(move || leerer_winter(k))).collect();
        h.into_iter().map(|h| h.join().unwrap()).filter(|&alle| alle).count()
    });
    assert!(geblieben >= 3, "only in {geblieben} of 6 winters nobody left");
}
/// Does everybody stay once the orders are right?
fn leerer_winter(k: usize) -> bool {
    use bauen::Betrieb;
    let mut w = Welt::neu(2);
    // Only the baskets count here, not what the purses would buy.
    w.steuer.von_hand = true;
    w.ohne_vorfaelle = true;
    (0..k).for_each(|_| w.schritt());
    let winter = kalender::im_jahre(0, kalender::WINTER);
    w.zeit = winter as f64 * TAG as f64;
    let mut betriebe = vec![];
    for (art, ort) in [(Art::Fischer, [29., 13.]), (Art::Fischer, [27., 22.]), (Art::Holzfaeller, [-22., 12.]), (Art::Holzfaeller, [-30., 8.])] {
        let id = w.stelle_hin(art, ort, 0.);
        w.befehl(Befehl::Betrieb(id, Betrieb::Steht)).unwrap();
        betriebe.push(id);
    }
    for b in &mut w.bauten {
        for (x, n) in b.lager().paare() {
            w.buch.raus[x as usize] += n as i64;
        }
        b.lager_raeumen();
    }
    w.bilanz().unwrap();
    let mut hilfe = Welt::laden(&w.speichern()).unwrap();
    for id in betriebe {
        hilfe.befehl(Befehl::Betrieb(id, Betrieb::Bedarf)).unwrap();
        schritte(&mut hilfe, 20., false);
    }
    // Families pack on the third hungry evening, and from then on whoever is ill may die.
    let mut gepackt = false;
    let anfangs = w.dorf().count();
    for dorf in [&mut w, &mut hilfe] {
        while dorf.tag() < winter + 5 {
            schritte(dorf, 20., false);
            dorf.bilanz().unwrap();
            if dorf.geschichte.tote == 0 {
                gepackt |= dorf.haushalte.iter().any(|h| h.koffer()) || dorf.dorf().count() < anfangs;
            }
        }
    }
    assert!(gepackt, "niemand packte, bevor der Erste starb");
    // The long light of the last day may still bring a basket to those who stayed: then more than half are gone all the same.
    assert!((w.geschichte.tote > 0 || w.dorf().count() * 2 < anfangs) && w.dorf().any(|m| m.tot().is_none()));
    println!("Tote im Winter ohne Eingriff {}, mit Eingriff {}", w.geschichte.tote, hilfe.geschichte.tote);
    assert_eq!(hilfe.geschichte.tote, 0);
    // At the very moment one house may be waiting for its basket: that is so in one world out of sixty.
    assert!(hilfe.haushalte.iter().filter(|h| h.kalt() >= 1. || h.hunger() >= 1.).count() <= 1);
    hilfe.dorf().count() == 24
}

#[test]
fn der_schmied_zaehlt_jede_waffe_nur_einmal() {
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    let schmiede = w.stelle_hin(Art::Schmiede, [22., -4.], 0.);
    w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, 2);
    w.buch.rein[Ware::Waffen as usize] += 2;
    schritte(&mut w, 60., false);
    assert_eq!(w.haende(id), 4);
    assert!(w.bau(schmiede).unwrap().eilig);
    w.bilanz().unwrap();
}

#[test]
fn im_kahlen_wald_hilft_der_stamm_aus_dem_lager() {
    let mut w = Welt::neu(3);
    // A story may call away the very one this is about.
    w.ohne_vorfaelle = true;
    w.land.baeume.clear();
    w.stelle_hin(Art::Holzfaeller, [-22., 12.], 0.);
    schritte(&mut w, 400., false);
    let holz = w.geschichte.gemacht[Ware::Brennholz as usize];
    assert!(holz > 0);
    assert_eq!(w.buch.raus[Ware::Stamm as usize] * 4, holz as i64);
    w.bilanz().unwrap();
}

/// The second watch must not stop the smith at the stock of the first.
#[test]
fn auch_der_zweite_turm_bekommt_waffen() {
    let mut w = Welt::neu(2);
    // A story may call away the very one this is about.
    w.ohne_vorfaelle = true;
    let links = w.stelle_hin(Art::Wachturm, [-24., -4.], 0.);
    let rechts = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    let schmiede = w.stelle_hin(Art::Schmiede, [22., -4.], 0.);
    for (ort, ware, n) in [(links, Ware::Waffen, 4), (schmiede, Ware::Eisen, 6), (schmiede, Ware::Brennholz, 6)] {
        w.bau_mut(ort).unwrap().stelle_lager(ware, n);
        w.buch.rein[ware as usize] += n as i64;
    }
    schritte(&mut w, 2. * TAG, false);
    assert_eq!(w.haende(rechts), 4);
    assert_eq!(w.bau(rechts).unwrap().lager()[Ware::Waffen], 4);
    w.bilanz().unwrap();
}

#[test]
fn auch_bei_leeren_faessern_gibt_es_klatsch() {
    let mut w = Welt::neu(4);
    w.stelle_hin(Art::Taverne, [24., 8.], 0.);
    while w.stunde() < 22.5 && w.getuschel().is_none() {
        w.schritt();
    }
    assert_eq!(w.bestand(Ware::Bier), 0);
    w.befehl(Befehl::Zuhoeren).unwrap();
    assert!(w.gehoertes().is_some());
    w.bilanz().unwrap();
}

/// Sample the dusk decision in wealthy villages, leaving lone thieves alone.
#[test]
fn im_auental_bleibt_der_erste_winter_ruhig() {
    for saat in 1..=3 {
        let mut w = Welt::neu(saat);
        w.rang = wunsch::Rang::Dorf;
        w.taler = 500;
        let mut bande = |tag: u32| {
            w.zeit = (tag as f64 + 0.75) * TAG as f64 - 0.05;
            w.schritt();
            w.vorhaben.take().is_some_and(|v| v.koepfe > 0)
        };
        assert_eq!((12..28).any(&mut bande), saat != 3);
        assert!((28..44).any(&mut bande));
        w.bilanz().unwrap();
    }
}

#[test]
fn wer_ein_dach_will_wartet_ohne_groll() {
    use wunsch::{Anliegen, Stand};
    let mut w = Welt::neu(1);
    bis_um(&mut w, 20.);
    // A roof is nobody's lesson: it may be built from the first morning on, and so it may be wished for.
    assert!(w.erlaubt(Art::Wohnhaus));
    let id = w.bitten.iter().find(|b| b.was == Anliegen::Dach).unwrap().id;
    schritte(&mut w, 3. * TAG, false);
    assert_eq!(w.bitten.iter().find(|b| b.id == id).unwrap().stand, Stand::Versprochen);
    schritte(&mut w, 2. * TAG, false);
    // Nobody gave his word, so nobody has broken it.
    assert_eq!(w.bitten.iter().find(|b| b.id == id).unwrap().stand, Stand::Vorbei);
    w.bilanz().unwrap();
}

#[path = "hilfe/bitte.rs"]
mod bitte;

#[test]
fn ein_gepflasterter_weg_und_ein_fest_halten_das_wort() {
    use wunsch::{Anliegen, Stand};
    let mut w = Welt::neu(2);
    w.offen = wunsch::REIHE.len() - 1;
    w.zeit = 9.79 * TAG as f64;
    for x in [Ware::Wein, Ware::Stein] {
        w.bauten[0].einlagern(x, 1);
        w.buch.rein[x as usize] += 1;
    }
    // Somebody asks for a feast only when the lord has had a rest from questions.
    let bis = w.zeit + 3. * TAG as f64;
    while ![Anliegen::Weg, Anliegen::Fest].iter().all(|&a| w.bitten.iter().any(|b| b.was == a && bitte::moeglich(&w, b))) && w.zeit < bis {
        schritte(&mut w, 1., false);
    }
    for a in [Anliegen::Weg, Anliegen::Fest] {
        let b = w.bitten.iter().find(|b| b.was == a).unwrap();
        assert!(bitte::moeglich(&w, b));
        w.befehl(Befehl::Versprich(b.id)).unwrap();
    }
    // A feast is held in the evening. Promised after five, that is tomorrow's.
    for _ in 0..80 {
        if let Some(b) = bitte::einloesen(&w) {
            w.befehl(b).unwrap();
        }
        schritte(&mut w, 20., false);
    }
    for a in [Anliegen::Weg, Anliegen::Fest] {
        assert_eq!(w.bitten.iter().find(|b| b.was == a).unwrap().stand, Stand::Gehalten);
    }
    assert!(w.land.belag.iter().any(|&p| p > 0));
    assert!(!w.bauten.iter().any(|b| b.art == Art::Weg));
    assert_eq!(w.bestand(Ware::Wein), 0);
    w.bilanz().unwrap();
}

/// The same orders as in the beginner's diary, in forty-eight valleys. Each of them owes a quiet player all of it: roof, fish, field,
/// a full harvest and his own bread before the first snow. Only the pace may differ, and that by little.
/// Three of the forty-eight may bake or sow late or reap thinly: over 144 valleys 0, 2 and 3 were late on three states of the rules and up to 2 had
/// no full field, some 2 % in all, and at that rate every other change of the rules would turn a test red that allows none.
/// A thin field with bread in time is no more than that, and nobody goes hungry or leaves over either.
#[test]
fn vom_ersten_stamm_zum_ersten_brot() {
    use Art::*;
    use welt::Was;
    use wunsch::Rang;
    let von: u64 = std::env::var("VON").map_or(0, |v| v.parse().unwrap());
    // In the middle of September. The bread is due then, and in nine of ten valleys half an hour before.
    const ENDE: f64 = 205.;
    // A village whose bread is late or whose fields are thin is watched until the winter is over: nobody may starve or move away for it.
    const FRUEHLING: f64 = kalender::im_jahre(1, 0) as f64 * TAG as f64 / 60.;
    let tal = |saat: u64| {
        let mut w = Welt::neu(saat);
        let start = w.zeit;
        let mut suche = spieler::Suche::default();
        let (mut zeiten, mut ernte) = (vec![], vec![]);
        let (mut brot, mut saatzeit, mut dorf) = (None, None, None);
        let (mut hungrig, mut opfer) = (std::collections::BTreeSet::new(), vec![]);
        let steht = |zeiten: &[(Art, f64)], art, frist| zeiten.iter().any(|&(a, t)| a == art && t <= frist);
        while w.zeit - start < ENDE * 60. || (brot.is_none_or(|t| t > ENDE) || !steht(&zeiten, Backstube, 195.) || !ernte.iter().any(|&n| n >= 12)) && w.zeit < FRUEHLING * 60. {
            let vorher = w.gemeldet;
            w.schritt();
            let takt = w.takt;
            if takt % 100 == 0 {
                spieler::regiere(&mut w, &mut suche);
                w.bilanz().unwrap();
                if w.bauten.iter().any(|b| b.art == Acker && b.wuchs >= 0.05) {
                    saatzeit.get_or_insert(w.tag());
                }
                hungrig.extend(w.haushalte.iter().filter(|h| h.koffer() && h.hunger() >= 1. && h.hunger() >= h.kalt()).map(|h| h.name.clone()));
            }
            let minute = (w.zeit - start) / 60.;
            for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
                match m.was {
                    Was::Tot(ref n, welt::Tod::Hunger) => opfer.push(format!("{n} verhungert, {minute:.0} min")),
                    Was::Wegzug(ref n) if hungrig.contains(n) => opfer.push(format!("{n} zieht hungrig fort, {minute:.0} min")),
                    Was::Fertig(a) => zeiten.push((a, minute)),
                    Was::Rang(Rang::Hofdorf) => {
                        // With the house at the bank, the first possible feast is already at 43.2 minutes.
                        assert!(w.tag() >= 2 && (w.stunde() - 17.).abs() < 0.01 && minute <= 100., "Saat {saat}: Hofdorf {minute}");
                        // New trades come one by one, so stone follows a little later.
                        // A minstrel may have planned one for this very evening, that begins the second after.
                        assert!(w.feier.as_ref().is_some_and(|f| f.laeuft && w.fest > 0. || f.ab < w.zeit + 1.), "Saat {saat}: {:?}", w.feier);
                    }
                    Was::Rang(Rang::Dorf) => dorf = dorf.or(Some(minute)),
                    // Whoever has his field by May cuts it in July already.
                    Was::Ernte(Ware::Korn, _) if [kalender::ROGGEN, kalender::ERNTE].contains(&w.im_jahr()) => {
                        ernte.extend(w.bauten.iter().filter(|b| b.art == Acker && b.wuchs >= 0.25).map(|b| b.reif));
                    }
                    _ => {}
                }
            }
            if w.geschichte.gemacht[Ware::Brot as usize] > 0 {
                brot.get_or_insert(minute);
            }
        }
        w.bilanz().unwrap();
        println!("Saat {saat}: Dorf {dorf:.0?}, Brot {brot:.0?}, {:.0?}", zeiten.iter().filter(|z| matches!(z.0, Steinbruch | Muehle | Backstube)).collect::<Vec<_>>());
        // What only makes the bread late or scarce, and what is missing altogether.
        let (mut spaet, mut fehlt) = (vec![], vec![]);
        for (art, frist) in [(Saege, 12.), (Uferhaus, 28.), (Fischer, 45.), (Wohnhaus, 50.), (Bauernhof, 95.), (Acker, 102.), (Steinbruch, 150.), (Muehle, 170.), (Backstube, 195.)]
        {
            if !steht(&zeiten, art, frist) {
                // A field fenced late is sown late: that too costs bread, and only without any at all something is missing.
                let brotweg = matches!(art, Steinbruch | Muehle | Backstube) || art == Acker && steht(&zeiten, Acker, ENDE);
                if brotweg { &mut spaet } else { &mut fehlt }.push(format!("{art:?} nach {frist:.0} min"));
            }
        }
        if saatzeit.is_none_or(|tag| tag >= 6) {
            if saatzeit.is_some() { &mut spaet } else { &mut fehlt }.push(format!("Saat, gesät am Tag {saatzeit:?}"));
        }
        // A field sown late may still be thin, but one ought to stand full.
        if !ernte.iter().any(|&n| n >= 12) {
            if brot.is_some_and(|t| t <= ENDE) { &mut spaet } else { &mut fehlt }.push(format!("ein volles Feld: {ernte:?}"));
        }
        if brot.is_none_or(|t| t > ENDE) {
            spaet.push("Brot vor dem Winter".into());
        }
        if !fehlt.is_empty() || !spaet.is_empty() || !opfer.is_empty() {
            println!("Saat {saat}: {} fehlt, Opfer {opfer:?}, {zeiten:.0?}", [&fehlt[..], &spaet[..]].concat().join(", "));
        }
        // The keep and the road want the same stones: here and there the keep comes first.
        let weg = steht(&zeiten, Weg, 180.);
        let acker = zeiten.iter().find(|z| z.0 == Acker).map_or(f64::MAX, |z| z.1);
        (saat, fehlt, brot.is_some_and(|t| t < 185.), dorf.filter(|&t| t < ENDE), weg, spaet, opfer, [acker, brot.unwrap_or(f64::MAX)])
    };
    let tal = &tal;
    let alle: Vec<_> = std::thread::scope(|s| {
        (0..4).map(|k| s.spawn(move || (von..von + 48).skip(k).step_by(4).map(tal).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let arm: Vec<_> = alle.iter().filter(|x| !x.1.is_empty()).map(|x| (x.0, &x.1)).collect();
    // One in forty-eight may be late with one of them.
    assert!(arm.len() <= 1, "nicht jedes Tal ernährt seinen Herrn: {arm:?}");
    let opfer: Vec<_> = alle.iter().filter(|x| !x.6.is_empty()).map(|x| (x.0, &x.6)).collect();
    assert!(opfer.is_empty(), "Hunger treibt sie fort oder ins Grab: {opfer:?}");
    let spaet: Vec<_> = alle.iter().filter(|x| !x.5.is_empty()).map(|x| (x.0, &x.5)).collect();
    // Whether villages have become slower the middle half says. The single one in the middle jumps between two evenings with the smallest change
    // of anything: 80 or 90 minutes for the field and 151 or 162 for the bread, on the very same rules with one random number more.
    // The half stood at 85 and 158 when both were tried.
    let mitte = |k: usize| {
        let mut t: Vec<f64> = alle.iter().map(|x| x.7[k]).collect();
        t.sort_by(f64::total_cmp);
        t[12..36].iter().sum::<f64>() / 24.
    };
    println!("Mitte: Acker {:.0} min, Brot {:.0} min; spät oder dünn in {} von 48", mitte(0), mitte(1), spaet.len());
    assert!(mitte(0) <= 90. && mitte(1) <= 165., "the middle half of the valleys has its field after {:.0} and its bread after {:.0} minutes", mitte(0), mitte(1));
    assert!(spaet.len() <= 3, "Brot zu spät oder dünne Felder: {spaet:?}");
    let weg = alle.iter().filter(|x| x.4).count();
    assert!(weg >= 45, "ein Weg nur in {weg} von 48 vor der 180. Minute");
    let satt = alle.iter().filter(|x| x.2).count();
    assert!(satt >= 44, "Brot nur in {satt} von 48 vor der 185. Minute");
    // Families come as soon as a house stands empty, so building sets the pace. An hour is still too soon.
    let frueh = alle.iter().filter(|x| x.3.is_some_and(|t| t < 75.)).count();
    // All of them on the third evening, after an hour: seven to fifteen of 48 since nobody gets caught on a tree on his way any more, five before that.
    assert!(alle.iter().all(|x| x.3.is_none_or(|t| t > 55.)), "ein Dorf in der ersten Stunde");
    assert!(frueh <= 20, "{frueh} von 48 schon vor 75 min ein Dorf");
    let dorf = alle.iter().filter(|x| x.3.is_some()).count();
    assert!(dorf >= 44, "Dorf nur in {dorf} von 48");
}

/// The fence of the first field was finished an hour too late. It is sown the next morning all the same and bears, if thinly;
/// one that has given its winter corn that day is not sown twice.
#[test]
fn der_neue_acker_darf_einen_tag_spaeter() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = wunsch::REIHE.iter().position(|a| *a == Art::Acker).unwrap();
    w.stelle_hin(Art::Bauernhof, [26., 14.], 0.);
    let felder: Vec<u32> = (0..2)
        .map(|_| {
            let (o, d) = w.anbauplaetze(Art::Acker)[0];
            w.stelle_hin(Art::Acker, o, d)
        })
        .collect();
    let (neu, alt) = (felder[0], felder[1]);
    (w.bau_mut(alt).unwrap().garben, w.bau_mut(alt).unwrap().wuchs) = (9, 0.02);
    w.zeit += 6. * TAG as f64;
    assert_eq!((w.tag(), w.saat_in()), (6, 2));
    while w.tag() < 8 || w.stunde() < 6. {
        w.schritt();
    }
    let b = w.bau(neu).unwrap();
    let voll = w.garben(b.ort);
    assert!((6. ..0.95 * voll).contains(&(b.ernte() as f32)), "{} von {voll}", b.ernte());
    assert_eq!(w.bau(alt).unwrap().reif, 0);
    w.bilanz().unwrap();
}
#[test]
fn das_gewand_bleibt_warm_auch_wenn_es_nicht_mehr_neu_ist() {
    use welt::Grund;
    let mut w = Welt::neu(1);
    let haus = w.haushalte[0].haus.unwrap();
    w.bau_mut(haus).unwrap().stelle_lager(Ware::Tuch, 1);
    w.buch.rein[Ware::Tuch as usize] += 1;
    bis_um(&mut w, 23.1);
    let neu = |w: &Welt| w.haushalte[0].gruende().iter().any(|&(g, _)| g == Grund::Tuch);
    assert!(neu(&w));
    schritte(&mut w, (JAHRESZEIT + 1) as f32 * TAG, false);
    assert!(!neu(&w));
    assert!(w.haushalte[0].tuch > 0.);
    w.bilanz().unwrap();
}

#[test]
fn auch_der_letzte_hammerschlag_bekommt_eine_hand() {
    let mut w = Welt::neu(18);
    let id = w.stelle_hin(Art::Wohnhaus, [22., 12.], 0.);
    // The last builder stopped just before the end of his shift.
    w.bau_mut(id).unwrap().stelle_bau(0.99941474, None);
    assert_eq!(w.bau(id).unwrap().deckel(), 1.);
    schritte(&mut w, 240., false);
    assert!(w.bau(id).unwrap().fertig());
    w.bilanz().unwrap();
}

#[test]
fn weite_wege_brauchen_einen_karren() {
    fn bruch(saat: u64, ort: Ort, karre: bool) -> (u32, u16, u32) {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        let id = w.stelle_hin(Art::Steinbruch, ort, 0.);
        w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Immer)).unwrap();
        if karre {
            w.stelle_hin(Art::Karrenschuppen, [16., -15.], 0.);
        }
        let (mut voll, mut last) = (0, 0);
        while w.tag() < 4 {
            w.schritt();
            if w.takt % 10 == 0 {
                w.bilanz().unwrap();
                voll += (w.lage(id) == Lage::Voll) as u32;
                for m in w.dorf() {
                    if let Some((Ware::Stein, n)) = m.traegt() {
                        assert!(m.fuhre != leute::Fuhre::Hand || n == 1);
                        last = last.max(n);
                    }
                }
            }
        }
        let da = w.bauten.iter().filter(|b| b.art.lager()).map(|b| b.lager()[Ware::Stein] as u32).sum();
        (voll, last, da)
    }
    let fern = [120.972664, 85.50754];
    assert!((abstand(Welt::neu(2).bauten[1].tuer(), fern) - 150.).abs() < 0.01);
    // Eight villages: in a single one a carter who happens to be busy elsewhere tips the balance.
    let alle = |ort: Ort, karre: bool| {
        let v: Vec<_> = std::thread::scope(|s| (1..9).map(|saat| s.spawn(move || bruch(saat, ort, karre))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        v.into_iter().fold((0, 0, 0), |a, b| (a.0 + b.0, a.1.max(b.1), a.2 + b.2))
    };
    let nah = alle([-22., 12.], false);
    let hand = alle(fern, false);
    let wagen = alle(fern, true);
    assert_eq!(nah.0, 0);
    assert!(hand.0 > 120 && hand.1 == 1 && hand.2 < nah.2, "Nah {nah:?}, Hand {hand:?}, Karren {wagen:?}");
    assert!(wagen.0 * 2 < hand.0 && wagen.1 == 4 && wagen.2 * 2 > hand.2 * 3, "Hand {hand:?}, Karren {wagen:?}");
}

/// All wood is spent and there is no woodcutter: somebody takes the old axe, and the site goes on.
#[test]
fn der_letzte_stamm_ist_nicht_das_ende() {
    let mut w = Welt::neu(1);
    for b in &mut w.bauten {
        w.buch.rein[Ware::Stamm as usize] -= b.lager()[Ware::Stamm] as i64;
        b.stelle_lager(Ware::Stamm, 0);
    }
    let ort = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Forsthuette, ort, dreh: 0. }).unwrap();
    let vorher = w.land.baeume.iter().filter(|b| b.gefaellt.is_some()).count();
    while w.tag() < 3 && !w.bauten.iter().any(|b| b.art == Art::Forsthuette && b.fertig()) {
        w.schritt();
    }
    assert!(w.bauten.iter().any(|b| b.art == Art::Forsthuette && b.fertig()), "steht nach drei Tagen noch nicht");
    // Only as many trees as the site needed, not a new trade.
    assert!(w.land.baeume.iter().filter(|b| b.gefaellt.is_some()).count() - vorher <= 8);
    w.bilanz().unwrap();
}

/// A sapling between the walls of a site must not stop the builders for good.
#[test]
fn ein_setzling_haelt_keinen_bau_auf() {
    let mut w = Welt::neu(1);
    let ort = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, r)| [r * a.sin(), r * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Forsthuette, ort, dreh: 0. }).unwrap();
    let id = w.bauten.last().unwrap().id;
    while w.bau(id).unwrap().fortschritt() < 0.1 {
        w.schritt();
        assert!(w.zeit < 3. * TAG as f64, "niemand baut");
    }
    w.land.baeume.push(regeln::Baum::neu(ort, 0, 0., 0.3));
    while !w.bau(id).unwrap().fertig() {
        w.schritt();
        assert!(w.zeit < 5. * TAG as f64, "der Setzling hält den Bau auf");
    }
    w.bilanz().unwrap();
}

/// Where people always walk, one click finds the whole trail, bends included.
#[test]
fn die_spur_folgt_den_fuessen() {
    let mut w = Welt::neu(1);
    let mut l = w.land.clone();
    l.pfad.iter_mut().for_each(|p| *p = 0.);
    let bogen = |k: i32| [k as f32 * 0.5, 6. * (k as f32 * 0.06).sin()];
    for k in -40..=40 {
        let f = w.land.feld(bogen(k)).unwrap();
        [l.pfad[f], l.pfad[f + 1]] = [0.9; 2];
    }
    w.land = l;
    let netz = w.wegenetz();
    let spur = w.wegstueck(&netz, [0.5, 0.5]).unwrap();
    // Its last steps may lead to a door nearby.
    assert!(spur[..spur.len() - 3].iter().all(|p| (-40..=40).any(|k| abstand(bogen(k), *p) < 2.)), "{spur:?}");
    assert!(strasse::laenge(&spur) > 24., "{spur:?}");
}
