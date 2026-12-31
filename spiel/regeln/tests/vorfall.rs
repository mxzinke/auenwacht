//! Every small story, with every answer: it ends, it leaves its mark, and nothing is conjured.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::leute::{Haltung, Rolle};
use regeln::vorfall::{Fremd, Sache, Stand};
use regeln::*;

fn dorf() -> Welt {
    let mut w = Welt::neu(4);
    let mut s = spieler::Suche::default();
    for k in 0..(9. * TAG / SCHRITT) as usize {
        w.schritt();
        if k % 200 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w
}
/// Runs until the story can begin, and until it asks.
fn fragt(w: &mut Welt, was: Sache, stunde: f32) -> bool {
    for _ in 0..(1.2 * TAG / SCHRITT) as usize {
        w.schritt();
        let h = w.stunde();
        if h >= stunde && h < stunde + 2.5 && w.vorfall.is_none() && w.beginne(was) {
            break;
        }
        // Another story may be in the way; it gets no answer.
    }
    for _ in 0..(0.4 * TAG / SCHRITT) as usize {
        match &w.vorfall {
            Some(v) if v.was == was && v.stand == Stand::Offen => return true,
            Some(v) if v.was == was => w.schritt(),
            _ => return false,
        }
    }
    false
}
#[test]
fn jede_geschichte_geht_zu_ende() {
    let mut basis = dorf();
    // Only the incident under test can start during the observation.
    basis.ohne_vorfaelle = true;
    let alle = [
        (Sache::Verlaufen, 13.5, 3),
        (Sache::Fremder(Fremd::Spielmann), 14., 2),
        (Sache::Fremder(Fremd::Bader), 14., 2),
        (Sache::Fremder(Fremd::Soldat), 14., 2),
        (Sache::Fremder(Fremd::Pilger), 14., 2),
        (Sache::Fremder(Fremd::Gauner), 14., 2),
        (Sache::Fund, 8.5, 3),
        (Sache::Wette, 8., 3),
        (Sache::Nachbar, 9., 2),
        (Sache::Hochzeit, 15., 2),
        (Sache::Nickerchen, 9.5, 3),
        (Sache::Schlafwandler, 0.2, 2),
        (Sache::Nachtsuche, 0.2, 2),
    ];
    for gruppe in alle.chunks(4) {
        std::thread::scope(|s| {
            for &(was, stunde, n) in gruppe {
                let basis = &basis;
                s.spawn(move || {
                    // One more than there are answers: silence.
                    for k in 0..=n {
                        let mut w = basis.clone();
                        if was == Sache::Fremder(Fremd::Bader) {
                            w.leute.iter_mut().find(|m| m.tauglich()).unwrap().erkranken();
                        }
                        w.taler = 20;
                        let burg = w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap();
                        burg.einlagern(Ware::Bier, 6);
                        w.buch.rein[Ware::Bier as usize] += 6;
                        // Nobody takes a stranger in with the larder empty.
                        burg.einlagern(Ware::Brot, 90);
                        w.buch.rein[Ware::Brot as usize] += 90;
                        if was == Sache::Nachbar {
                            // The neighbour only asks where there is something to spare.
                            let burg = w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap();
                            burg.einlagern(Ware::Kohl, 90);
                            w.buch.rein[Ware::Kohl as usize] += 90;
                        }
                        if was == Sache::Hochzeit {
                            // A son who has grown up in one family, a daughter in another.
                            let mut haus = vec![];
                            for m in w.leute.iter_mut().filter(|m| m.wer == Wer::Kind) {
                                if haus.len() < 2 && !haus.contains(&m.haushalt) {
                                    haus.push(m.haushalt);
                                    m.wer = if haus.len() == 1 { Wer::Mann } else { Wer::Frau };
                                }
                            }
                        }
                        assert!(fragt(&mut w, was, stunde), "{was:?} kommt nicht zustande: {} h, {:?}", w.stunde(), w.vorfall);
                        let v = w.vorfall.clone().unwrap();
                        let (taler, koepfe) = (w.taler, w.dorf().count());
                        if k < n {
                            assert!(w.befehl(Befehl::Entscheide(k)).is_ok(), "{was:?}: Antwort {k} geht nicht");
                        }
                        let mut gemeinsam = false;
                        for i in 0..(0.9 * TAG / SCHRITT) as usize {
                            w.schritt();
                            gemeinsam |= w.leute.iter().filter(|m| m.haltung == Haltung::Umarmen).count() == 2;
                            if i % 300 == 0 {
                                w.bilanz().unwrap_or_else(|e| panic!("{was:?}/{k}: {e}"));
                            }
                        }
                        assert!(w.vorfall.as_ref().is_none_or(|x| x.id != v.id), "{was:?}/{k} endet nicht: {:?}", w.vorfall);
                        assert!(w.dorf().all(|m| !m.schlaf));
                        match (was, k) {
                            (Sache::Verlaufen, 0 | 2) => assert!(gemeinsam, "{k}: niemand nimmt das Kind in den Arm"),
                            (Sache::Fund, 0) => assert!(w.taler >= taler + 4),
                            (Sache::Fremder(Fremd::Soldat), 0) => assert!(w.dorf().count() > koepfe),
                            (Sache::Fremder(Fremd::Gauner), 0) => {
                                assert!(w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Schleicher | welt::Was::Diebstahl(..) | welt::Was::Erwischt(..))))
                            }
                            (Sache::Hochzeit, 0) => assert!(w.geschichte.feste > basis.geschichte.feste),
                            _ => {}
                        }
                        // Strangers go their way.
                        if was != Sache::Fremder(Fremd::Gauner) {
                            assert!(!w.leute.iter().any(|m| m.rolle == Rolle::Fremder && m.id == v.mensch) || k == 0, "{was:?}/{k}: der Fremde steht noch da");
                        }
                    }
                });
            }
        });
    }
}

/// Through two years the same thing comes back only after eight others had their turn or twelve days, and the supply does not run dry.
/// The second year counts where the place has become a market town in time: before that no herald comes, and with him a third of all stories.
#[test]
fn dieselbe_geschichte_kommt_erst_nach_acht_anderen_wieder() {
    let faeden: Vec<_> = (1..=4u64)
        .map(|saat| {
            std::thread::spawn(move || {
                let mut w = Welt::neu(saat);
                let mut s = spieler::Suche::default();
                let mut k = 0;
                let mut markt = false;
                while w.zeit < 44. * TAG as f64 {
                    w.schritt();
                    markt |= w.tag() < 26 && w.rang >= wunsch::Rang::Marktflecken;
                    k += 1;
                    if k % 200 == 0 {
                        spieler::regiere(&mut w, &mut s);
                    }
                }
                let alle: Vec<(u8, u32)> = w.chronik().iter().map(|a| (a.nr, a.tag)).collect();
                // A herald rides when his lord wants something, not when the village is bored.
                let herold = Sache::Herold.nummer();
                for (j, &(nr, tag)) in alle.iter().enumerate().filter(|x| x.1.1 >= 9 && x.1.0 != herold) {
                    let Some(i) = alle[..j].iter().rposition(|x| x.0 == nr) else { continue };
                    let mut andere: Vec<u8> = alle[i + 1..j].iter().map(|x| x.0).collect();
                    andere.sort_unstable();
                    andere.dedup();
                    assert!(andere.len() >= 8 || tag >= alle[i].1 + 12, "Saat {saat}: {nr} on day {} and again on day {tag}, after {} others", alle[i].1, andere.len());
                }
                // The second year is as full as the first, with stories and with what they ask the lord to settle.
                let fragen: Vec<(u8, u32)> =
                    w.regie.urteile.iter().filter_map(|u| if let gelegenheit::Fall::Dorf(k) = u.was { Some((k, (u.zeit / TAG as f64) as u32)) } else { None }).collect();
                let jahr = |von: u32| {
                    let v = |v: &[(u8, u32)], frage: bool| v.iter().filter(|x| (von..von + 16).contains(&x.1)).map(|x| (frage, x.0)).collect::<Vec<_>>();
                    [v(&alle, false), v(&fragen, true)].concat()
                };
                let (erstes, zweites) = (jahr(10), jahr(26));
                let mut arten = zweites.clone();
                arten.sort_unstable();
                arten.dedup();
                println!("Saat {saat}: {} then {} stories, {} kinds in the second year", erstes.len(), zweites.len(), arten.len());
                assert!(zweites.len() >= 30 && (!markt || arten.len() >= 24), "Saat {saat}: {} stories of {} kinds in the second year", zweites.len(), arten.len());
                markt
            })
        })
        .collect();
    let gezaehlt = faeden.into_iter().map(|f| f.join().unwrap()).filter(|m| *m).count();
    assert!(gezaehlt >= 2, "only {gezaehlt} of 4 became a market town before the second year");
}

/// After the first winter most valleys have a market town. The middle of twenty-four is asked, a count out of twelve
/// throws dice: over three times 96 seeds the middle lay between day 16 and 18, and 20 to 24 of 24 had one by day 25.
#[test]
fn nach_dem_ersten_winter_kommt_der_markt() {
    let faeden: Vec<_> = (1..=24u64)
        .map(|saat| {
            std::thread::spawn(move || {
                let mut w = Welt::neu(saat);
                let mut s = spieler::Suche::default();
                let mut k = 0;
                while w.tag() < kalender::im_jahre(1, 10) && w.rang < wunsch::Rang::Marktflecken {
                    w.schritt();
                    k += 1;
                    if k % 200 == 0 {
                        spieler::regiere(&mut w, &mut s);
                    }
                }
                w.tag()
            })
        })
        .collect();
    let mut tage: Vec<u32> = faeden.into_iter().map(|f| f.join().unwrap()).collect();
    tage.sort_unstable();
    let bis = |t: u32| tage.iter().filter(|x| **x <= t).count();
    println!("Marktflecken {tage:?}");
    assert!(tage[12] <= kalender::im_jahre(1, 4) && bis(kalender::im_jahre(1, 9)) >= 16, "{tage:?}");
}
