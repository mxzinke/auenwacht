//! Which posture shows up when: wann SAVE.json ... runs the whole year from its spring on. Hours outside, first moment of each.
use regeln::*;
use std::collections::BTreeMap;

fn main() {
    for datei in std::env::args().skip(1) {
        let mut w = Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap();
        let jahr = TAG as f64 * kalender::JAHR as f64;
        w.zeit = kalender::im_jahre(w.jahr() + 1, 0) as f64 * TAG as f64 + TAG as f64 * 6. / 24.;
        let mut z: BTreeMap<(String, u32), (u32, String)> = BTreeMap::new();
        for s in 0..(jahr * 10.) as u32 {
            w.schritt();
            if s % 10 != 0 {
                continue;
            }
            let (j, t, h) = (w.jahreszeit(), w.im_jahr() % JAHRESZEIT, w.stunde());
            for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none()) {
                z.entry((format!("{:?}", m.haltung), j as u32)).or_insert((0, format!("{j} {h:.2} {t}"))).0 += 1;
            }
        }
        println!("## {}", datei.rsplit('/').next().unwrap());
        for ((h, j), (n, wo)) in z {
            println!("{h} {j}: {n} s, ab {wo}");
        }
    }
}
