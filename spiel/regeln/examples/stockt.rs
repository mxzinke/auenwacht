//! What each workshop is held up by through the year, in hours of daylight: stockt SAVE.json ...
use regeln::*;
use std::collections::BTreeMap;

fn main() {
    for datei in std::env::args().skip(1) {
        let mut w = Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap();
        let mut z: BTreeMap<(String, String), u32> = BTreeMap::new();
        for s in 0..(TAG as f64 * JAHRESZEIT as f64 * 40.) as u32 {
            w.schritt();
            if s % 50 == 0 && (7. ..18.).contains(&w.stunde()) {
                for b in w.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0) {
                    *z.entry((format!("{:?}", b.art), format!("{:?}", w.lage(b.id)))).or_default() += 1;
                }
            }
        }
        println!("## {}", datei.rsplit('/').next().unwrap());
        for ((a, l), n) in z {
            println!("{a:14} {l:18} {:5.0} h", n as f32 * 5. / TAG * 24.);
        }
    }
}
