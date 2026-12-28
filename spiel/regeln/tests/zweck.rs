//! Whoever is out of doors has a reason one can see.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::leute::{Haltung, Rolle, Tun, Wer, Wirkung};
use regeln::zweck::Tat;
use regeln::{TAG, Ware, Welt};

/// How much of their time by daylight the grown-ups spend outside with nothing one could name, from the second day on.
fn ohne_zweck(saat: u64, tage: f64, takt: Option<u64>) -> f64 {
    let (mut w, mut s) = (Welt::neu(saat), spieler::Suche::default());
    let (mut alle, mut ohne) = (0, 0);
    let mut wie = std::collections::BTreeMap::<String, u32>::new();
    while w.zeit < tage * TAG as f64 {
        w.schritt();
        if takt.is_some_and(|t| w.takt % t == 0) {
            spieler::regiere(&mut w, &mut s);
        }
        if w.takt % 20 != 0 || w.zeit < TAG as f64 || !(6.5..20.).contains(&w.stunde()) {
            continue;
        }
        if saat == 2 && w.tag() == 1 && w.takt % 2000 == 0 {
            let da: Vec<_> = w.dorf().filter(|m| regeln::abstand(m.ort, [29.5, 20.]) < 9.).map(|m| (&m.name, m.haltung, format!("{:.90}", format!("{:?}", m.plan)))).collect();
            println!("WER {:.1} {} {da:#?}", w.stunde(), da.len());
        }
        for m in w.dorf().filter(|m| m.wer != Wer::Kind && m.id != 0 && m.drin.is_none() && m.tot.is_none()) {
            alle += 1;
            ohne += (w.zweck(m).tat == Tat::Nichts) as u32;
            if w.zweck(m).tat == Tat::Nichts {
                *wie.entry(format!("{:?} {:.220} Tag {} {}h {}", m.arbeit.and_then(|a| w.bau(a)).map(|b| (b.art, b.fertig())), format!("{:?}", m.plan), w.tag(), w.stunde() as u32 / 3 * 3, m.name)).or_default() += 1;
            }
        }
    }
    assert!(alle > 5000, "kaum jemand draussen: {alle}");
    let mut wie: Vec<_> = wie.into_iter().map(|(k, n)| (n, k)).collect();
    wie.sort_by(|a, b| b.cmp(a));
    println!("BAU {:?}", w.bauten.iter().filter(|b| regeln::abstand(b.ort, [29.5, 20.]) < 14.).map(|b| (b.art, b.ort, b.tuer())).collect::<Vec<_>>());
    println!("Saat {saat}: {ohne} von {alle}, am meisten {:#?}", &wie[..wie.len().min(8)]);
    ohne as f64 / alle as f64
}
#[test]
fn wer_draussen_ist_hat_einen_grund() {
    let teile: Vec<f64> =
        std::thread::scope(|s| (0..3).map(|k| s.spawn(move || ohne_zweck(k, 4., Some(100)))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    assert!(teile.iter().all(|t| *t < 0.05), "{teile:.3?}");
}
/// Where nobody gives orders there is less to do, but nobody stands about for that.
#[test]
fn auch_ohne_auftrag_steht_niemand_herum() {
    let teile: Vec<f64> = std::thread::scope(|s| (3..6).map(|k| s.spawn(move || ohne_zweck(k, 4., None))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    assert!(teile.iter().all(|t| *t < 0.1), "{teile:.3?}");
}
/// The words over a head follow from the plan alone.
#[test]
fn der_zweck_steht_im_plan() {
    let mut w = Welt::neu(1);
    let (haus, tuer) = w.bauten.iter().find(|b| b.art == regeln::Art::Wohnhaus && b.fertig()).map(|b| (b.id, b.tuer())).unwrap();
    let i = w.leute.iter().position(|m| m.id != 0 && m.wer == Wer::Mann && m.rolle == Rolle::Dorf).unwrap();
    let m = &mut w.leute[i];
    (m.ort, m.drin, m.traegt) = ([tuer[0] + 9., tuer[1]], None, None);
    m.plan = [Tun::Geh(tuer), Tun::Tu(Haltung::Haemmern, 9., Wirkung::Bauen(haus))].into();
    let z = w.zweck(&w.leute[i]);
    assert_eq!((z.tat, z.haus, z.ziel), (Tat::Baut, Some(haus), Some(tuer)));
    w.leute[i].traegt = Some((Ware::Bretter, 1));
    w.leute[i].plan = [Tun::Geh(tuer), Tun::Tu(Haltung::Heben, 1., Wirkung::Gib(regeln::welt::Stelle::Bau(haus), Ware::Bretter, 1))].into();
    let z = w.zweck(&w.leute[i]);
    assert_eq!((z.tat, z.haus), (Tat::Bringt(Ware::Bretter), Some(haus)));
    // There is no whither for somebody who is there.
    w.leute[i].ort = tuer;
    assert_eq!(w.zweck(&w.leute[i]).ziel, None);
}
