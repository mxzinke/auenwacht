//! Whoever asks for a trade waits at the gate and works there afterwards.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{welt::Was, *};

#[test]
fn wer_fragt_bekommt_die_stelle() {
    let (mut fertig, mut bekommen, mut am_tor) = (0, 0, 0);
    for saat in 0..3 {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let mut offen: Vec<(u32, Art)> = vec![];
        assert!(w.meister_wartet().next().is_some(), "Am ersten Morgen fragt niemand");
        for k in 0..(8. * TAG / SCHRITT) as u32 {
            w.schritt();
            for x in w.meister_wartet() {
                if !offen.contains(&(x.mensch, x.art)) {
                    offen.push((x.mensch, x.art));
                }
                let m = w.wer(x.mensch).unwrap();
                am_tor += (abstand(m.ort, w.bauten[0].tuer()) < 9.) as u32;
            }
            // The house that has just been finished may call for its other half in the same moment.
            let neu: Vec<Was> = w.meldungen.iter().rev().take_while(|m| m.zeit >= w.zeit - SCHRITT as f64 * 1.5).map(|m| m.was.clone()).collect();
            for a in neu.into_iter().filter_map(|m| if let Was::Fertig(a) = m { Some(a) } else { None }) {
                if let Some(k) = offen.iter().position(|o| o.1 == a && a.plan().haende > 0) {
                    let wer = offen.remove(k).0;
                    let da = w.wer(wer).and_then(|m| m.arbeit).and_then(|id| w.bau(id)).is_some_and(|b| b.art == a);
                    bekommen += da as u32;
                    fertig += 1;
                }
            }
            if k % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        w.bilanz().unwrap();
    }
    println!("fertig {fertig}, bekommen {bekommen}, Schritte am Tor {am_tor}");
    assert!(am_tor > 3000, "Niemand steht am Tor");
    // Woodcutter, saw, fisher and quarry come by themselves, nobody asks for those any more.
    assert!(fertig >= 6 && bekommen * 10 >= fertig * 9, "nur {bekommen} von {fertig} arbeiten, wo sie wollten");
}
/// Whoever asks may die or leave before the house stands: another asks in his place.
#[test]
fn geht_wer_fragt_so_fragt_ein_anderer() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let x = w.meister[0].clone();
    // A guard still has an eye on him.
    w.leute.iter_mut().find(|m| m.id != x.mensch).unwrap().ziel = Some(x.mensch);
    w.leute.iter_mut().find(|m| m.id == x.mensch).unwrap().fort = true;
    for _ in 0..3 {
        w.schritt();
    }
    assert!(w.wer(x.mensch).is_none());
    assert!(w.meister.iter().any(|m| m.art == x.art) && w.meister.iter().all(|m| w.wer(m.mensch).is_some()), "niemand fragt mehr");
    assert!(w.leute.iter().all(|m| m.ziel.is_none_or(|z| w.wer(z).is_some())), "er sucht ihn noch");
}
/// Flour lies in the mill, and only an oven makes bread of it: the baker asks at once, not after two others.
#[test]
fn nach_dem_mueller_fragt_der_baecker() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.rang = wunsch::Rang::Hofdorf;
    w.offen = wunsch::REIHE.iter().position(|&a| a == Art::Muehle).unwrap();
    w.stelle_hin(Art::Steinbruch, [30., 10.], 0.);
    w.stelle_hin(Art::Muehle, [24., -20.], 0.);
    w.zeit += 4. * TAG as f64;
    for _ in 0..600 {
        w.schritt();
    }
    assert!(w.erlaubt(Art::Backstube), "stattdessen {:?}", wunsch::REIHE[w.offen]);
}

/// The lord has given the place away while the house was still being built, and the new man drives the last nail himself.
#[test]
fn wer_den_letzten_nagel_schlaegt_hat_seine_stelle_schon() {
    use leute::{Tun, Wirkung};
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    let id = w.stelle_hin(Art::Saege, [21., 21.], 0.3);
    let (a, b) = {
        let mut l = w.leute.iter().filter(|m| m.tauglich()).map(|m| m.id);
        (l.next().unwrap(), l.next().unwrap())
    };
    w.bau_mut(id).unwrap().stelle_bau(0.999, None);
    w.befehl(Befehl::Umsetzen { mensch: a, bau: Some(id) }).unwrap();
    w.meister = vec![wunsch::Meister { mensch: b, art: Art::Saege, bis: w.zeit + 9999. }];
    let m = w.leute.iter_mut().find(|m| m.id == a).unwrap();
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Tu(Haltung::Haemmern, 16., Wirkung::Bauen(id))].into());
    for _ in 0..200 {
        w.schritt();
    }
    assert!(w.bau(id).unwrap().fertig());
    assert_eq!((w.haende(id), w.wer(a).unwrap().arbeit), (1, Some(id)));
}
