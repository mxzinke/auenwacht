//! How people get along in the open: nobody is run over, nobody slides, nobody appears from nowhere.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::leute::{Fuhre, Haltung, Tun, Wirkung};
use regeln::vorfall::{Sache, Stand};
use regeln::*;

fn dorf(tage: f32) -> Welt {
    let mut w = Welt::neu(4);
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
