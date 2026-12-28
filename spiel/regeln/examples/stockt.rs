//! What each workshop is held up by through the year, in hours of daylight: stockt SAVE.json ... NACH=40 only says how things stand after so many seconds.
use regeln::*;
use std::collections::BTreeMap;

fn main() {
    for datei in std::env::args().skip(1) {
        let mut w = Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap();
        if let Some(n) = std::env::var("NACH").ok().and_then(|n| n.parse::<f32>().ok()) {
            (0..(n / SCHRITT) as u32).for_each(|_| w.schritt());
            for b in w.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0) {
                println!("{:?} {} {:.0?} {:?}, ruhe {:.0}, {} Hände, {:?}", b.art, b.id, b.ort, w.lage(b.id), b.ruhe, w.haende(b.id), b.lager);
            }
            continue;
        }
        let mut z: BTreeMap<(String, String), u32> = BTreeMap::new();
        for s in 0..(TAG as f64 * kalender::JAHR as f64 * 10.) as u32 {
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
