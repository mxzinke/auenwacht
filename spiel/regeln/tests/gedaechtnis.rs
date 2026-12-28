//! A town remembers: who has asked before, what has been told before, and what only a town has to tell.
use regeln::klein::KLEIN;
use regeln::schritte::{Akte, MAL};
use regeln::vorfall::Sache;
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, Rang, Stand};
use regeln::*;

fn ort(rang: Rang) -> Welt {
    let mut w = Welt::neu(7);
    w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for (x, z) in [(-22., 26.), (-34., 26.), (-46., 26.), (-22., 40.)] {
        w.stelle_hin(Art::Wohnhaus, [x, z], 0.);
    }
    (w.rang, w.taler) = (rang, 300);
    w.zeit = 50. * TAG as f64 + 8. * 45.;
    w
}
fn dringend(a: Anliegen) -> bool {
    matches!(a, Anliegen::Essen | Anliegen::Holz | Anliegen::Dach)
}
/// Every fancy stays one. Nobody stands there again with a fancy before the week is over.
#[test]
fn wer_gefragt_hat_macht_eine_woche_pause() {
    let mut w = ort(Rang::Marktflecken);
    let (mut gefragt, mut gesehen) = (Vec::<(f64, u32, Anliegen, u8)>::new(), 0);
    while w.tag() < 74 {
        w.schritt();
        for b in w.bitten.iter().filter(|b| b.id > gesehen).cloned().collect::<Vec<_>>() {
            gesehen = b.id;
            gefragt.push((w.zeit / TAG as f64, b.haushalt, b.was, b.mal));
            if b.stand == Stand::Offen {
                w.befehl(Befehl::Ablehnen(b.id)).unwrap();
            }
        }
    }
    assert!(gefragt.len() > 6, "{gefragt:?}");
    for (i, b) in gefragt.iter().enumerate() {
        let vorher = gefragt[..i].iter().rev().find(|x| x.1 == b.1);
        assert!(dringend(b.2) || vorher.is_none_or(|x| b.0 - x.0 > 6.9), "{vorher:?} und dann {b:?}");
        // And whoever asks for the same again is known for it.
        assert_eq!(b.3 as usize, gefragt[..i].iter().filter(|x| x.1 == b.1 && x.2 == b.2).count(), "{b:?}");
    }
    assert!(gefragt.iter().any(|b| b.3 > 0), "keiner kam wieder: {gefragt:?}");
}
/// Counts the stories that come in so many days, each with the number of its words.
fn erzaehlt(w: &mut Welt, tage: u32) -> Vec<(Sache, u8)> {
    let (bis, mut gelesen, mut v) = (w.tag() + tage, w.gemeldet, vec![]);
    while w.tag() < bis {
        w.schritt();
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        v.extend(w.meldungen.iter().rev().take(neu).filter_map(|m| if let Was::Vorfall(s, _) = m.was { Some((s, m.nr)) } else { None }));
        gelesen = w.gemeldet;
    }
    v
}
#[test]
fn was_nur_eine_stadt_hat_kommt_erst_in_der_stadt() {
    let stadt = |v: &[(Sache, u8)]| v.iter().filter(|x| matches!(x.0, Sache::Klein(k) if KLEIN[k as usize].stadt)).count();
    assert!(KLEIN.iter().filter(|k| k.stadt).count() >= 8);
    for (rang, soll) in [(Rang::Marktflecken, false), (Rang::Stadt, true)] {
        let mut w = ort(rang);
        // Everything a village has to tell has been told.
        let voll = (0..KLEIN.len() as u8).filter(|&k| !KLEIN[k as usize].stadt);
        w.erinnere(voll.map(|k| Akte { nr: klein::AB + k, fassung: 0, wahl: 0, tag: 49, mensch: 0, zweiter: None, mal: 0 }));
        let v = erzaehlt(&mut w, 12);
        assert_eq!(stadt(&v) > 1, soll, "{rang:?}: {v:?}");
    }
}
#[test]
fn die_ziege_schon_wieder() {
    for (rang, tag, soll) in [(Rang::Dorf, 10, 0), (Rang::Stadt, 30, 0), (Rang::Stadt, 10, 2)] {
        let mut w = ort(rang);
        let alle = (0..KLEIN.len() as u8).flat_map(|k| {
            [
                Akte { nr: klein::AB + k, fassung: 0, wahl: 0, tag: tag - 5, mensch: 0, zweiter: None, mal: 0 },
                Akte { nr: klein::AB + k, fassung: 0, wahl: 0, tag, mensch: 0, zweiter: None, mal: 1 },
            ]
        });
        w.erinnere(alle);
        let v: Vec<_> = erzaehlt(&mut w, 8).into_iter().filter(|x| matches!(x.0, Sache::Klein(_))).collect();
        assert_eq!(v.is_empty(), soll == 0, "{rang:?}: {v:?}");
        assert!(v.iter().all(|x| x.1 == MAL * soll && !matches!(x.0, Sache::Klein(k) if KLEIN[k as usize].nach.is_some())), "{v:?}");
    }
    // The first shoe at the well is told as a first one, the same words a year later are not.
    let mut w = ort(Rang::Marktflecken);
    for (nr, soll) in [(0, 0), (1, 1), (2, 2)] {
        w.vorfall = None;
        assert!((0..4000).any(|_| {
            w.vorfall = None;
            w.schritt();
            w.vorfall = None;
            w.beginne_als(Sache::Klein(5), 0)
        }));
        assert_eq!(w.vorfall.as_ref().unwrap().mal, soll, "beim {nr}. Mal");
        w.erinnere([Akte { nr: klein::AB + 5, fassung: 0, wahl: 0, tag: 50, mensch: 0, zweiter: None, mal: soll }]);
    }
}
/// Sixty lines of news: small talk makes room first, and what was built is still there in the evening.
#[test]
fn geschwaetz_verdraengt_keine_nachricht() {
    let mut w = ort(Rang::Dorf);
    w.meldungen.clear();
    for i in 0..10 {
        w.melde(Was::Fertig(Art::Wohnhaus), [i as f32, 0.]);
    }
    for _ in 0..200 {
        w.melde(Was::Szene(0, "Gisela".into()), [0., 0.]);
    }
    assert_eq!(w.meldungen.len(), 60);
    assert_eq!(w.meldungen.iter().filter(|m| m.was == Was::Fertig(Art::Wohnhaus)).count(), 10);
    assert!(w.meldungen.iter().zip(w.meldungen.iter().skip(1)).all(|(a, b)| a.zeit <= b.zeit));
    for _ in 0..100 {
        w.melde(Was::Fertig(Art::Lager), [0., 0.]);
    }
    assert!(w.meldungen.iter().all(|m| m.was == Was::Fertig(Art::Lager)));
}
