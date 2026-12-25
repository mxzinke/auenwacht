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
    assert!(fertig >= 9 && bekommen * 10 >= fertig * 9, "nur {bekommen} von {fertig} arbeiten, wo sie wollten");
}
