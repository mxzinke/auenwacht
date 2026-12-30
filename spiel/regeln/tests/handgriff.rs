//! What is worth a click right now is shown, can be done, and is gone once it is done.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    handgriff::{Griff, Weil},
    *,
};

fn pruefe(w: &Welt, gesehen: &mut [i32; 3]) {
    let v = w.handgriffe();
    assert!(v.len() <= 3 && v.windows(2).all(|p| p[0].weil >= p[1].weil), "das Dringendste steht vorn: {v:?}");
    for h in v {
        let m = w.wer(h.wer).expect("jemand von hier zeigt es");
        assert!(m.tot().is_none() && m.rolle == leute::Rolle::Dorf, "{h:?}");
        assert_eq!(w.handgriff_von(h.wer).map(|x| x.wer), Some(h.wer));
        let mut danach = w.clone();
        danach.befehl(h.befehl()).unwrap_or_else(|n| panic!("{h:?} geht nicht: {n:?}"));
        assert!(!danach.handgriffe().contains(&h), "{h:?} ist getan und steht noch da");
        match h.griff {
            Griff::Zuerst(b) => {
                assert!(!w.bau(b).unwrap().fertig());
                assert!(h.weil != Weil::Dach || w.haushalte.iter().any(|h| h.haus.is_none()));
                gesehen[0] += 1;
            }
            Griff::Hilf(_) => gesehen[1] += 1,
            Griff::Umsetzen(m, b) => {
                assert_eq!(danach.wer(m).unwrap().arbeit, Some(b));
                gesehen[2] += 1;
            }
        }
    }
}
/// Three valleys, two days each: whatever is shown is right, and a click settles it.
#[test]
fn was_sich_lohnt_geht_mit_einem_klick() {
    let mut gesehen = [0; 3];
    for saat in [2, 5001, 5017] {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        s.tuechtig = true;
        while w.tag() < 3 {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if w.takt % 300 != 0 {
                continue;
            }
            // While the village is young it finds work for everybody by itself. Here somebody has just left the bench.
            let mut ohne = w.clone();
            if let Some(b) = w.bauten.iter().find(|b| b.fertig() && w.haende(b.id) > 0).map(|b| b.id) {
                ohne.leute.iter_mut().filter(|m| m.arbeit == Some(b)).for_each(|m| m.arbeit = None);
            }
            for w in [&w, &ohne] {
                pruefe(w, &mut gesehen);
            }
        }
    }
    println!("Zuerst, Hilf, Umsetzen: {gesehen:?}");
    assert!(gesehen[0] > 0 && gesehen[2] > 0, "das kommt nie vor: {gesehen:?}");
}
/// The bell rings, and nobody waves for a bench.
#[test]
fn im_alarm_zeigt_niemand_etwas() {
    let mut w = Welt::neu(2);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    while w.handgriffe().is_empty() {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        assert!(w.tag() < 4);
    }
    w.ueberfall([24., 21.], 4);
    for _ in 0..1200 {
        if w.alarm() {
            break;
        }
        w.schritt();
    }
    assert!(w.alarm());
    assert!(w.handgriffe().is_empty());
}
