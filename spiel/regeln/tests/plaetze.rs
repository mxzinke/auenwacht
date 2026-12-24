#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    leute::{Tun, Wirkung},
    *,
};
use std::collections::BTreeMap;

#[test]
fn ein_jahr_unterwegs() {
    let mut w = Welt::neu(1);
    let mut suche = spieler::Suche::default();
    let mut stand = BTreeMap::new();
    let (mut nah, mut sehr, mut alle, mut still) = (0u64, 0, 0, 0);
    for i in 1..=172800 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 200 == 0 {
            spieler::regiere(&mut w, &mut suche)
        }
        if i % 10 != 0 {
            continue;
        }
        w.bilanz().unwrap();
        if i % 10800 == 0 {
            w = Welt::laden(&w.speichern()).unwrap();
        }
        let leute: Vec<_> = w.leute.iter().filter(|m| m.tot.is_none() && m.drin.is_none() && !Welt::oben(m) && m.gegner.is_none()).collect();
        for (k, m) in leute.iter().enumerate() {
            let eintrag = stand.entry(m.id).or_insert((m.ort, 0));
            if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && abstand(m.ort, eintrag.0) < 0.02 {
                eintrag.1 += 1;
                if eintrag.1 > still && eintrag.1 % 20 == 0 {
                    eprintln!("Still {} {} {:?} {:?} {:?}", eintrag.1, m.name, m.ort, m.plan, m.pfad)
                }
                still = still.max(eintrag.1);
            } else {
                *eintrag = (m.ort, 0)
            }
            for n in &leute[..k] {
                if m.hand == Some(n.id)
                    || matches!(m.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen | Haltung::Anstossen)
                        && matches!(n.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen | Haltung::Anstossen)
                {
                    continue;
                }
                alle += 1;
                let d = abstand(n.ort, m.ort);
                if d < 0.35 {
                    nah += 1;
                    if d < 0.2 {
                        sehr += 1;
                    }
                    if nah < 10 || nah % 200 == 0 {
                        eprintln!("Nah {} {:?} {:?} {:?} {:?}", i, m.ort, m.plan.front(), n.ort, n.plan.front())
                    }
                }
            }
        }
    }
    eprintln!("Unter 35 cm {nah}/{alle}, unter 20 cm {sehr}, Stillstand {still} s");
    assert!(nah * 10000 <= alle);
    assert!(still < 10);
}

#[test]
fn zwei_am_selben_ziel() {
    let mut w = Welt::neu(1);
    let z = [20., 20.];
    let (a, b) = (w.leute[0].id, w.leute[1].id);
    let mut plaene = vec![];
    for m in &mut w.leute[..2] {
        m.plan.clear();
        m.pfad.clear();
        m.drin = None;
        m.ort = z;
        m.posten = Some(z);
    }
    let turm = w.stelle_hin(Art::Wachturm, [24., 12.], 0.);
    for id in [a, b] {
        w.befehl(Befehl::Umsetzen { mensch: id, bau: Some(turm) }).unwrap();
    }
    w.schritt();
    for m in &w.leute[..2] {
        if let Some(Tun::Geh(o)) = m.plan.front() {
            plaene.push(*o)
        }
    }
    assert_eq!(plaene.len(), 2);
    assert!(abstand(plaene[0], plaene[1]) >= 0.7);
}

#[test]
fn entgegenkommende_weichen_rechts_aus() {
    let mut w = Welt::neu(1);
    w.leute.truncate(2);
    for (m, r) in w.leute.iter_mut().zip([1., -1.]) {
        m.ort = [22., 20. - 4. * r];
        m.pfad = vec![[22., 20. + 4. * r]];
        m.plan = [Tun::Geh([22., 20. + 4. * r]), Tun::Tu(Haltung::Stehen, 10., Wirkung::Nichts)].into();
    }
    let mut nah = 10f32;
    for _ in 0..100 {
        w.schritt();
        let (a, b) = (w.leute[0].ort, w.leute[1].ort);
        nah = nah.min(abstand(a, b));
        if (a[1] - b[1]).abs() < 0.3 {
            assert!(a[0] < 22. && b[0] > 22., "{a:?} {b:?}")
        }
    }
    assert!(nah > 0.6, "{nah}");
    assert_eq!(w.leute[0].ort, [22., 24.]);
    assert_eq!(w.leute[1].ort, [22., 16.]);
}

#[test]
fn fang_und_vlies_erst_in_der_hand() {
    for (art, haltung, ware) in [(Art::Fischer, Haltung::Fang, Ware::Fisch), (Art::Weide, Haltung::Scheren, Ware::Wolle)] {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(art, [25., 22.], 0.42);
        w.bau_mut(id).unwrap().reif = 1;
        w.bau_mut(id).unwrap().betrieb = bauen::Betrieb::Immer;
        w.leute.truncate(1);
        w.leute[0].arbeit = Some(id);
        w.leute[0].ort = w.bau(id).unwrap().tuer();
        let mut zeit = 0.;
        let mut weg = 0.;
        let mut ablegen = false;
        for _ in 0..1800 {
            let alt = w.leute[0].ort;
            w.schritt();
            w.bilanz().unwrap();
            let m = &w.leute[0];
            if m.haltung == haltung {
                zeit += SCHRITT;
                if art == Art::Weide {
                    let (o, z) = w.bau(id).unwrap().werk().unwrap();
                    assert!(abstand(m.ort, o) < 0.01 && (abstand(m.ort, z) - 0.68).abs() < 0.01);
                }
            }
            if m.traegt == Some((ware, 1)) {
                assert_eq!(w.bau(id).unwrap().lager[ware], 0);
                weg += abstand(alt, m.ort);
                ablegen |= m.haltung == Haltung::Ablegen;
            }
            if w.bau(id).unwrap().lager[ware] > 0 {
                break;
            }
        }
        assert_eq!(w.bau(id).unwrap().lager[ware], 1);
        assert!(ablegen && weg > 0.6 && (zeit - if art == Art::Fischer { 2.5 } else { 14. }).abs() < 0.25, "{art:?} {zeit} {weg}");
    }
}
