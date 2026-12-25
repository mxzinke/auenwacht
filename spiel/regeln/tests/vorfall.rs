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
                            w.leute.iter_mut().find(|m| m.tauglich()).unwrap().krank = true;
                        }
                        w.taler = 20;
                        let burg = w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap();
                        burg.lager[Ware::Bier] += 6;
                        w.buch.rein[Ware::Bier as usize] += 6;
                        if was == Sache::Nachbar {
                            // The neighbour only asks where there is something to spare.
                            let burg = w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap();
                            burg.lager[Ware::Kohl] += 90;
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
                        assert!(fragt(&mut w, was, stunde), "{was:?} kommt nicht zustande");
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
