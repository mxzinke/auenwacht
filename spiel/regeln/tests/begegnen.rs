//! How people get along in the open: nobody is run over, nobody slides, nobody appears from nowhere.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::leute::{Fuhre, Haltung, Tun, Wirkung};
use regeln::vorfall::{Sache, Stand};
use regeln::*;

fn dorf(tage: f32) -> Welt {
    tal(4, tage)
}
fn tal(saat: u64, tage: f32) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    for k in 0..(tage * TAG / SCHRITT) as usize {
        w.schritt();
        if k % 200 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w.ohne_vorfaelle = true;
    w
}
#[test]
fn der_karre_macht_man_platz() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let mut ids: Vec<u32> = w.leute.iter().filter(|m| m.tauglich()).map(|m| m.id).collect();
    let karre = ids.remove(0);
    w.leute.retain(|m| m.id == karre || ids[..2].contains(&m.id));
    for m in &mut w.leute {
        m.pfad.clear();
        m.drin = None;
        if m.id == karre {
            m.ort = [22., 16.];
            m.fuhre = Fuhre::Karre;
            m.plan = [Tun::Geh([36., 16.]), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
        } else {
            m.ort = [28., 15.9 + 0.8 * (m.id % 2) as f32];
            m.plan = [Tun::Tu(Haltung::Reden, 90., Wirkung::Nichts)].into();
        }
    }
    let mut nah = f32::MAX;
    for _ in 0..200 {
        w.schritt();
        let k = w.wer(karre).unwrap();
        let bett = [k.ort[0] + 1.2 * k.blick.sin(), k.ort[1] + 1.2 * k.blick.cos()];
        for m in w.leute.iter().filter(|m| m.id != karre) {
            nah = nah.min(abstand(m.ort, bett));
        }
    }
    assert!(w.wer(karre).unwrap().ort[0] > 35., "die Karre steht im Stau");
    assert!(nah > 0.55, "überfahren: {nah}");
    assert!(w.leute.iter().filter(|m| m.id != karre).all(|m| m.haltung == Haltung::Reden), "der Schwatz geht nicht weiter");
}
#[test]
fn wer_sich_trifft_steht_beieinander() {
    let basis = dorf(9.);
    for (was, stunde) in [(Sache::Wette, 8.), (Sache::Schlafwandler, 0.3), (Sache::Nachtsuche, 0.3)] {
        let mut w = basis.clone();
        for _ in 0..(1.2 * TAG / SCHRITT) as usize {
            w.schritt();
            if (stunde..stunde + 2.5).contains(&w.stunde()) && w.beginne(was) {
                break;
            }
        }
        let mut offen = false;
        for _ in 0..(0.4 * TAG / SCHRITT) as usize {
            w.schritt();
            offen = w.vorfall.as_ref().is_some_and(|v| v.stand == Stand::Offen);
            if offen || w.vorfall.is_none() {
                break;
            }
        }
        assert!(offen, "{was:?} fragt nicht");
        let v = w.vorfall.clone().unwrap();
        // Nobody walks in his sleep who is still in bed.
        assert!(w.wer(v.mensch).unwrap().drin.is_none(), "{was:?} spielt im Bett");
        if was == Sache::Wette {
            let [a, b] = [v.mensch, v.zweiter.unwrap()].map(|i| w.wer(i).unwrap());
            assert!((0.9..1.7).contains(&abstand(a.ort, b.ort)), "{} m", abstand(a.ort, b.ort));
            continue;
        }
        w.befehl(Befehl::Entscheide(0)).unwrap();
        for _ in 0..(0.4 * TAG / SCHRITT) as usize {
            w.schritt();
            if w.vorfall.is_none() {
                break;
            }
        }
        // Somebody stands beside them and waves.
        let m = w.wer(v.mensch).unwrap();
        assert!(w.leute.iter().any(|x| x.id != m.id && x.drin.is_none() && abstand(x.ort, m.ort) < 1.9), "{was:?}: allein gelassen");
    }
}
#[test]
fn das_wasser_kommt_von_daheim_und_geht_heim() {
    let mut w = dorf(5.);
    let mut geholt = 0;
    let mut vorher: Vec<(u32, bool)> = vec![];
    for _ in 0..(2. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.tot.is_none()) {
            let alt = vorher.iter().find(|x| x.0 == m.id).map(|x| x.1);
            if alt == Some(!m.eimer) && m.drin.is_none() {
                // In the open the buckets are only put down and taken up at the well.
                geholt += m.eimer as u32;
                assert!(abstand(m.ort, regeln::hof::PLATZ) < 1.8, "{}: Eimer {} bei {:?}", m.name, m.eimer, m.ort);
            }
        }
        vorher = w.leute.iter().map(|m| (m.id, m.eimer)).collect();
    }
    assert!(geholt > 0, "niemand holt Wasser");
}
/// A step is about 0.7 m long. Two centimetres to the side is what an eye close by lets pass.
#[test]
fn die_fuesse_gehen_wohin_der_koerper_schaut() {
    let mut w = dorf(9.);
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    let (mut quer, mut weg) = (0f32, 0f32);
    for _ in 0..3000 {
        let vor: Vec<_> = w.leute.iter().map(|m| (m.id, m.ort, m.drin)).collect();
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none() && m.gegner.is_none() && !Welt::oben(m)) {
            let Some(v) = vor.iter().find(|v| v.0 == m.id && v.2.is_none()) else { continue };
            let d = abstand(v.1, m.ort);
            assert!(d < 0.48, "{} springt {d} m", m.name);
            if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
                quer += (d * ((m.ort[0] - v.1[0]).atan2(m.ort[1] - v.1[1]) - m.blick).sin()).abs();
                weg += d;
            } else {
                assert!(d < 0.16, "{} gleitet {d} m: {:?} {:?}", m.name, m.haltung, m.plan);
            }
        }
    }
    assert!(weg > 1000. && quer / weg < 0.02 / 0.7 / 4., "{:.1} cm je Schritt", 70. * quer / weg);
}

/// Seven in the morning is past, the newcomer reaches the bed at eight: that must not cost the whole day.
#[test]
fn wer_zu_spaet_ins_bett_kommt_verschlaeft_nicht_den_tag() {
    let mut w = Welt::neu(3);
    while !(8.0..8.1).contains(&w.stunde()) {
        w.schritt();
    }
    let wer: Vec<u32> = w.dorf().map(|m| m.id).collect();
    for m in &mut w.leute {
        m.plan = [Tun::Bis(Haltung::Liegen, 6.5)].into();
    }
    for _ in 0..50 {
        w.schritt();
    }
    assert!(wer.iter().all(|&id| w.wer(id).unwrap().haltung != Haltung::Liegen));
}

/// Nobody dances with an ox on the rope, and nobody goes to bed with one.
#[test]
fn abends_stehen_karren_und_ochsen_im_stall() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.stelle_hin(Art::Karrenschuppen, [16., -15.], 0.);
    let bruch = w.stelle_hin(Art::Steinbruch, [42., 12.], 0.);
    w.befehl(Befehl::Betrieb(bruch, bauen::Betrieb::Immer)).unwrap();
    let mut gefahren = 0;
    for _ in 0..(2. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.dorf().filter(|m| m.fuhre != Fuhre::Hand) {
            gefahren += 1;
            assert!(m.drin.is_none() && !matches!(m.haltung, Haltung::Tanzen | Haltung::Sitzen | Haltung::Liegen), "{} {:?} mit {:?}", m.name, m.haltung, m.fuhre);
        }
    }
    assert!(gefahren > 1000, "niemand fährt");
}
#[test]
fn auf_die_buehne_fuehrt_nur_die_treppe() {
    let mut w = dorf(9.);
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    while !(16.5..17.).contains(&w.stunde()) {
        w.schritt();
    }
    w.fest = 5.;
    let (mut hoch, mut gespielt, mut stand) = (std::collections::HashMap::new(), 0, false);
    for _ in 0..(10. / 24. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none()) {
            let y = w.bretter(m.ort);
            let alt = hoch.insert(m.id, y).unwrap_or(0.);
            assert!((y - alt).abs() < 0.3, "{} springt an {:?} von {alt} auf {y}, Bühne {:?}, {:?} {:?} {:?} stau {}", m.name, m.ort, w.buehne(), m.haltung, m.plan, m.pfad, m.stau);
            gespielt += (y > 0.7 && matches!(m.haltung, Haltung::Musizieren | Haltung::Jonglieren)) as u32;
        }
        stand |= w.buehne().is_some();
    }
    assert!(stand && gespielt > 100, "niemand spielt auf: {stand} {gespielt}");
    assert!(w.buehne().is_none(), "die Bühne steht noch nach dem Fest");
}
#[test]
fn niemand_vertreibt_sich_die_zeit_vor_einer_wand() {
    let mut w = dorf(9.);
    let (mut alle, mut wand) = (0, 0);
    for _ in 0..(2. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none() && m.id != 0 && (m.seit - 2.).abs() < 0.05) {
            if !matches!(m.plan.front(), Some(Tun::Tu(Haltung::Stehen | Haltung::Spielen | Haltung::Essen, d, Wirkung::Nichts | Wirkung::Mittag)) if *d > 4.) {
                continue;
            }
            alle += 1;
            let vor = [m.ort[0] + 0.6 * m.blick.sin(), m.ort[1] + 0.6 * m.blick.cos()];
            wand += w.bauten.iter().any(|b| !b.art.offen() && b.drin(vor, 0.)) as u32;
        }
    }
    assert!(alle > 50 && wand * 20 < alle, "{wand} von {alle} mit der Nase an der Wand");
}
#[test]
fn am_markt_liegt_die_ware_wo_man_sie_ablegt() {
    let mut n = 0;
    // Over 40 valleys nobody carries beer to the market in every second one: go on until somebody does.
    for saat in 4..12 {
        let mut w = tal(saat, 9.);
        w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
        for tag in 0..12 {
            // The village may finish one of its own meanwhile, and the first one is the one in use.
            let markt = w.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()).unwrap().id;
            w.bau_mut(markt).unwrap().lager[Ware::Bier] = 0;
            let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap().id;
            w.bau_mut(lager).unwrap().lager[Ware::Bier] = 24;
            let mut lag = None;
            for _ in 0..(TAG / SCHRITT) as usize {
                w.schritt();
                let b = w.bau(markt).unwrap();
                // A stall that goes up in this very moment takes the pile with it.
                let liegt = w.stapel(b, Ware::Bier);
                if std::mem::replace(&mut lag, liegt) != liegt {
                    continue;
                }
                for m in &w.leute {
                    let Some(Tun::Tu(Haltung::Ablegen, _, Wirkung::Gib(regeln::welt::Stelle::Bau(x), ware, _))) = m.plan.front() else { continue };
                    if *x == markt && *ware == Ware::Bier && m.seit > 0.05 && m.seit < 0.2 {
                        let (dort, _) = w.stapel(b, *ware).unwrap();
                        assert!(abstand(m.ort, dort) < 1.9, "Tag {tag}: {ware:?} liegt {:.1} m weit weg", abstand(m.ort, dort));
                        n += 1;
                    }
                }
            }
        }
        if n > 0 {
            break;
        }
    }
    assert!(n > 0, "niemand bringt etwas");
}
