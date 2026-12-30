//! Land is bought with coins and becomes ours by people who walk there.
use regeln::*;

/// Wagons at the border with thalers in hand, by day.
fn dorf() -> Welt {
    let mut w = Welt::neu(7);
    w.taler = 300;
    for _ in 0..3600 {
        w.schritt();
    }
    w
}
#[test]
fn gekauftes_land_wird_abgesteckt() {
    let mut w = dorf();
    let g = (1..w.land.gebiete.len()).find(|&g| w.land.gebiete[g].lager.is_none()).unwrap();
    let preis = w.land.gebiete[g].preis;
    let vorher = w.taler;
    w.befehl(Befehl::Gebiet(g)).unwrap();
    assert_eq!(w.taler, vorher - preis, "bezahlt wird gleich");
    assert!(!w.land.gebiete[g].eigen && w.zieht_aus(g), "erst muss jemand hin");
    assert!(w.befehl(Befehl::Gebiet(g)).is_err(), "zweimal kauft man es nicht");
    let n = w.land.gebiete[g].marken.len();
    assert_eq!(n, 3, "drei Fähnlein");
    let mut stehen = 0;
    let mut zugleich = 0;
    for i in 0.. {
        let da = w.land.gebiete[g].marken.iter().filter(|m| m.steht).count();
        zugleich = zugleich.max(w.leute.iter().filter(|m| m.festlast().is_some()).count());
        // Whoever rams it in stands beside it.
        if da > stehen {
            let nah = w.land.gebiete[g].marken.iter().filter(|m| m.steht && w.leute.iter().any(|x| abstand(x.ort, m.ort) < 2.5)).count();
            assert!(nah > 0, "ein Fähnlein stand von selbst auf");
            stehen = da;
        }
        if w.land.gebiete[g].eigen {
            break;
        }
        assert!(i < 10_800, "nach einem Tag noch nicht abgesteckt, {da} von {n}");
        w.schritt();
    }
    assert_eq!(stehen, n);
    assert!(zugleich >= 2, "ein Auszug ist mehr als einer allein");
    assert!(w.leute.iter().all(|m| m.festlast().is_none()), "keiner trägt sein Fähnlein wieder heim");
    w.bilanz().unwrap();
}
#[test]
fn wo_keiner_hinkommt_gilt_das_wort() {
    let mut w = dorf();
    let g = (1..w.land.gebiete.len()).find(|&g| w.land.gebiete[g].lager.is_none()).unwrap();
    w.befehl(Befehl::Gebiet(g)).unwrap();
    // Out in the lake nobody rams anything in.
    for m in &mut w.land.gebiete[g].marken {
        m.ort = [900., 900.];
    }
    for _ in 0..(1.7 * TAG as f32 * 10.) as usize {
        w.schritt();
    }
    assert!(w.land.gebiete[g].eigen, "bezahlt ist bezahlt");
}
#[test]
fn kein_faehnlein_steht_im_bach() {
    for saat in 0..8 {
        let mut w = Welt::neu(saat);
        w.taler = 2000;
        for g in 1..w.land.gebiete.len() {
            if w.befehl(Befehl::Gebiet(g)).is_ok() {
                for m in &w.land.gebiete[g].marken {
                    assert!(!w.land.im_bach(m.ort), "Tal {saat}, Gebiet {g}: {:?}", m.ort);
                }
            }
        }
    }
}
