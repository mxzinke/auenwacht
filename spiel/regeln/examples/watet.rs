//! Who stands in the water, and why: watet DAYS SAVE.json …
use regeln::*;
use std::collections::BTreeMap;
fn main() {
    let mut a = std::env::args().skip(1);
    let tage: f64 = a.next().unwrap().parse().unwrap();
    for s in a {
        let mut w = Welt::laden(&std::fs::read_to_string(&s).unwrap()).unwrap();
        let ende = w.zeit + tage * TAG as f64;
        let mut faelle: BTreeMap<String, (u32, String)> = BTreeMap::new();
        while w.zeit < ende {
            w.schritt();
            for m in w.leute.iter().filter(|m| m.id != 0 && m.drin.is_none() && w.land.nass(m.ort) && w.eis.dick <= 0. && w.land.y(m.ort) < -0.25) {
                if w.bruecken().iter().any(|b| b.hoehe(m.ort).is_some()) || w.bauten.iter().any(|b| b.art == Art::Fischer && b.drin(m.ort, 0.1)) {
                    continue;
                }
                let steg = w.bauten.iter().filter(|b| b.art == Art::Fischer && abstand(b.ort, m.ort) < 7.).map(|b| b.id).next();
                let k = format!("{:?} am Steg {steg:?} {:?}", m.haltung, m.arbeit.and_then(|i| w.bau(i)).map(|b| b.art));
                let e = faelle.entry(k).or_insert_with(|| {
                    (0, format!("{} {:?} Tag {} {:.2} h y {:.2} pfad {:?} plan {:?}", m.name, m.ort, w.tag(), w.stunde(), w.land.y(m.ort), m.pfad, m.plan.front()))
                });
                e.0 += 1;
            }
        }
        println!("== {s}");
        for (k, (n, wo)) in faelle {
            println!("{n:>6} {k}: {wo}");
        }
    }
}
