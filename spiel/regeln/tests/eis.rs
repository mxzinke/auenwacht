//! The lake freezes, carries, thaws, and nobody is still out there when it does.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{eis::TRAEGT, leute::Tun, *};

fn eis(zeit: f64) -> wetter::Eis {
    wetter::Himmel(1).eis(zeit, 1.)
}
/// Second year, so many sixteenths of it after the first day of spring.
fn am(teil: f64) -> f64 {
    (kalender::im_jahre(1, 0) as f64 + teil / 16. * kalender::JAHR as f64) * TAG as f64
}
#[test]
fn es_friert_vom_ufer_her_und_taut_wieder() {
    assert_eq!(eis(TAG as f64 * 0.3), eis(am(6.)), "Eis im ersten Frühling oder im Sommer");
    let dick = |t: f64| eis(am(t)).dick;
    assert!(dick(11.5) == 0. && (2. ..TRAEGT).contains(&dick(12.4)), "Am ersten Wintertag nur dünnes Eis: {}", dick(12.4));
    assert!(dick(13.4) > TRAEGT + 2. && dick(14.4) > dick(13.4) + 3. && dick(15.) > 18.);
    let fruehling = eis(am(16.375));
    assert!(fruehling.dick > 4. && fruehling.tau > 0.4 && dick(17.3) == 0., "{fruehling:?}");
    let mut vor = eis(am(11.));
    for k in 0..6500 {
        let e = eis(am(11. + k as f64 / 1000.));
        assert!((e.dick - vor.dick).abs() < 0.3 && e.tau >= vor.tau - 1e-3 || e.dick == 0., "Sprung bei Tag {}", 11. + k as f64 / 1000.);
        vor = e;
    }
    for saat in 0..3 {
        let w = Welt::neu(saat);
        let see: Vec<_> = (0..w.land.felder()).map(|f| w.land.ort(f)).filter(|p| w.land.y(*p) < 0. && !w.land.am_bach(*p, 0.5)).collect();
        let offen = |d: f32| see.iter().filter(|p| d <= w.land.eisverzug(**p)).count() as f32 / see.len() as f32;
        println!("Tal {saat}: offen {:?}", [12.4, 12.9, 13.4, 14.4, 15.].map(|t| (offen(dick(t)) * 100.) as u32));
        assert!(offen(dick(12.4)) > 0.25 && offen(dick(13.4)) > offen(dick(14.4)), "Tal {saat}");
        assert!((0.005..0.12).contains(&offen(dick(15.))), "Tal {saat}: am kältesten Tag {} offen", offen(dick(15.)));
    }
}
/// Where two saved games differ.
fn verschieden(wo: &str, a: &serde_json::Value, b: &serde_json::Value, aus: &mut Vec<String>) {
    use serde_json::Value::*;
    match (a, b) {
        (Object(x), Object(y)) if x.len() == y.len() => x.iter().for_each(|(k, v)| verschieden(&format!("{wo}.{k}"), v, y.get(k).unwrap_or(&Null), aus)),
        (Array(x), Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().for_each(|(i, (v, w))| verschieden(&format!("{wo}.{i}"), v, w, aus)),
        _ if a != b => aus.push(format!("{wo}: {:.120} / {:.120}", a.to_string(), b.to_string())),
        _ => {}
    }
}
fn winter(saat: u64) -> (bool, bool) {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    let mut s = spieler::Suche::default();
    while w.tag() < 8 && !w.bauten.iter().any(|b| b.art == Art::Fischer && b.fertig()) {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w.zeit = am(11.7);
    let (mut kinder, mut stuerze, mut loecher) = (std::collections::BTreeSet::new(), 0, 0);
    let mut zwilling: Option<Welt> = None;
    let mut bahn = false;
    let mut geprueft = 0;
    let mut doppelt = vec![];
    while w.zeit < am(17.4) {
        w.schritt();
        if let Some(z) = &mut zwilling {
            z.schritt();
        }
        let takt = w.takt;
        if takt % 10 != 0 {
            continue;
        }
        bahn |= w.bahn.is_some();
        let vorher = loecher;
        loecher = loecher.max(w.bauten.iter().flat_map(|b| b.loch).filter(|l| *l == w.tag() + 1).count());
        assert!(loecher == vorher || w.eis.dick >= TRAEGT);
        for m in w.leute.iter().filter(|m| w.auf_dem_eis(m)) {
            let d = w.eisdicke(m.ort);
            // The very first step off the bank and the last one onto it.
            assert!(d >= TRAEGT - 2., "Saat {saat} Tag {:.2}: {} auf {d:.1} cm, {:?} {:?}", w.zeit / TAG as f64, m.name, m.ort, m.plan());
            if m.haltung == Haltung::Schlittern && m.wer == Wer::Kind {
                kinder.insert(m.id);
            }
            stuerze += (m.haltung == Haltung::Hinfallen && m.seit < 1.) as usize;
            // Not in the second of the comparison: the two have to walk some of the way side by side.
            if zwilling.is_none() && m.haltung == Haltung::Schlittern && geprueft < 2 && takt % 1200 != 0 {
                zwilling = Some(Welt::laden(&w.speichern()).unwrap());
                geprueft += 1;
            }
        }
        // Each waits for his run in a place of his own.
        let warten: Vec<_> = w
            .leute
            .iter()
            .filter(|m| matches!(m.haltung, Haltung::Stehen | Haltung::Spielen) && m.plan().iter().any(|t| matches!(t, Tun::Eis(_, Haltung::Schlittern))))
            .map(|m| m.ort)
            .collect();
        doppelt.extend((0..warten.len()).flat_map(|i| (0..i).map(move |k| (i, k))).filter(|&(i, k)| abstand(warten[i], warten[k]) < 0.2).map(|(i, _)| (w.tag(), warten[i])));
        if takt % 1200 == 0
            && let Some(z) = zwilling.take()
        {
            let [a, b] = [&z, &w].map(|w| serde_json::from_str::<serde_json::Value>(&w.speichern()).unwrap());
            let mut anders = vec![];
            verschieden("", &a, &b, &mut anders);
            assert!(anders.is_empty(), "Saat {saat}: Nach dem Laden geht es auf dem Eis anders weiter: {:#?}", &anders[..anders.len().min(12)]);
        }
        if w.eis.dick <= 0. {
            assert!(
                !w.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Eis(..))) || w.auf_dem_eis(m)),
                "Saat {saat}: jemand ist noch draußen, obwohl das Eis weg ist"
            );
        }
    }
    assert!(doppelt.is_empty(), "Saat {saat}: {} Sekunden zu zweit auf einem Fleck: {:?}", doppelt.len(), &doppelt[..doppelt.len().min(5)]);
    // Where the brook runs in the water stays open, and they fish as in summer.
    let offen = w.bauten.iter().filter(|b| b.art == Art::Fischer).all(|b| [0, 1].iter().all(|&i| w.land.eisverzug(b.eisloch(i)) > 12.));
    let kinder = kinder.len();
    println!("Saat {saat}: Bahn {bahn}, {kinder} Kinder, {stuerze} Stürze, {loecher} Löcher, offenes Wasser am Steg {offen}");
    if bahn {
        assert!(kinder >= 3 && stuerze > 0, "Saat {saat}: {kinder} auf der Bahn, {stuerze} Stürze");
    } else {
        assert_eq!(kinder, 0, "Saat {saat}: Schlittern ohne Bahn");
    }
    assert!(loecher > 0 || offen, "Saat {saat}: kein Eisloch");
    (bahn, loecher > 0)
}
#[test]
fn schlittern_angeln_und_alle_wieder_an_land() {
    // A stage or the current can leave no safe straight stretch along the bank.
    // Still exercise three full slides, and check fishing and the thaw everywhere.
    let v: Vec<_> = std::thread::scope(|s| (0..4).map(|k| s.spawn(move || winter(k))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    assert!(v.iter().filter(|(bahn, _)| *bahn).count() >= 3, "Zu wenige Rutschbahnen: {v:?}");
    assert!(v.iter().filter(|(_, loch)| *loch).count() > 1, "Nur in einem Tal ein Eisloch: {v:?}");
}
