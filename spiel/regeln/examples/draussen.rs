//! Who is out of doors, and doing what, hour by hour: draussen SAVE.json ...
use regeln::*;
use std::collections::BTreeMap;
fn main() {
    for datei in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&datei).unwrap()) else { continue };
        println!("{datei}: {} Leute", w.dorf().count());
        while w.stunde() > 1. {
            w.schritt();
        }
        for tag in 0..2 {
            for h in 5..23 {
                let mut n: BTreeMap<String, usize> = BTreeMap::new();
                let (mut frei, mut proben, mut drin) = (0, 0, BTreeMap::<String, usize>::new());
                while (w.stunde() as i32) < h || w.stunde() as i32 == 23 || (h == 5 && w.stunde() > 22.) {
                    w.schritt();
                }
                while w.stunde() as i32 == h {
                    for _ in 0..50 {
                        w.schritt();
                    }
                    proben += 1;
                    for m in w.dorf() {
                        if let Some(d) = m.drin {
                            *drin.entry(w.bau(d).map_or("?".into(), |b| format!("{:?}", b.art))).or_default() += 1;
                            continue;
                        }
                        frei += 1;
                       
                        *n.entry(format!("{:?}", m.haltung)).or_default() += 1;
                    }
                }
                let p = proben.max(1);
                let zeig = |n: BTreeMap<String, usize>| {
                    let mut v: Vec<_> = n.into_iter().filter(|x| x.1 >= p).collect();
                    v.sort_by_key(|x| std::cmp::Reverse(x.1));
                    v.iter().take(7).map(|(k, z)| format!("{k} {}", z / p)).collect::<Vec<_>>().join(", ")
                };
                println!("Tag {tag} {h:2} Uhr{}: draußen {:3} | {} || drin: {}", if w.markttag() { " Markt" } else { "" }, frei / p, zeig(n), zeig(drin));
            }
        }
    }
}
