//! cargo run --release --example gedraenge -- STAND.json [seconds] [first hour]
//! How often two people out of doors stand in one another, which postures meet there, and the places where it lasts longest.
use regeln::{Haltung, Welt, abstand};
use std::collections::HashMap;
const ENG: f32 = 0.34;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let sek: f64 = a.get(1).map_or(1080., |x| x.parse().unwrap());
    if let Some(h) = a.get(2) {
        let h: f32 = h.parse().unwrap();
        while (w.stunde() - h).abs() > 0.1 {
            w.schritt();
        }
    }
    let (ab, mut leute, mut eng, mut art, mut paar) = (w.zeit, 0u64, 0u64, HashMap::<String, u64>::new(), HashMap::<(u32, u32), (u64, String)>::new());
    while w.zeit < ab + sek {
        w.schritt();
        let v: Vec<_> = w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && m.hoch <= 0. && m.bahre.is_none() && !m.gefasst && m.hand.is_none()).collect();
        leute += v.len() as u64;
        for (i, x) in v.iter().enumerate() {
            for y in &v[i + 1..] {
                if abstand(x.ort, y.ort) > ENG
                    || matches!((x.haltung, y.haltung), (Haltung::Umarmen | Haltung::Tanzen, Haltung::Umarmen | Haltung::Tanzen))
                    || x.gegner.is_some()
                    || y.gegner.is_some()
                {
                    continue;
                }
                eng += 1;
                let mut n = [format!("{:?}", x.haltung), format!("{:?}", y.haltung)];
                n.sort();
                *art.entry(n.join(" + ")).or_default() += 1;
                let p = paar.entry((x.id, y.id)).or_default();
                p.0 += 1;
                p.1 = format!("{:.1} Uhr [{:.1}, {:.1}] {} {:?}, {} {:?}", w.stunde(), x.ort[0], x.ort[1], x.name, x.plan().front(), y.name, y.plan().front());
            }
        }
    }
    println!(
        "{:.0} s: im Mittel {:.0} Leute draußen, {:.1} Paarsekunden ineinander, je Mensch und Stunde Spielzeit {:.2} s",
        sek,
        leute as f64 / (sek * 10.),
        eng as f64 / 10.,
        eng as f64 / 10. * 2. / (leute as f64 / 10.) * 45.
    );
    let mut art: Vec<_> = art.into_iter().collect();
    art.sort_by_key(|x| std::cmp::Reverse(x.1));
    art.iter().take(14).for_each(|(n, k)| println!("{:6.1} s  {n}", *k as f32 / 10.));
    let mut paar: Vec<_> = paar.into_values().collect();
    paar.sort_by_key(|x| std::cmp::Reverse(x.0));
    paar.iter().take(14).for_each(|(k, t)| println!("{:6.1} s  {t}", *k as f32 / 10.));
}
