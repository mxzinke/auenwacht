//! Where people touch what is drawn, in the frame of each kind of house: wandkarte SECONDS SAVE.json ...
#[path = "../waende.rs"]
mod waende;
use regeln::leute::{Tun, Wirkung};
use regeln::*;
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut plan = waende::Waende::default();
    let mut je: BTreeMap<String, BTreeMap<(i32, i32), (u32, String)>> = Default::default();
    for d in &a[1..] {
        let mut w = Welt::laden(&std::fs::read_to_string(d).unwrap()).unwrap();
        for k in 0..(a[0].parse::<f32>().unwrap() / SCHRITT) as usize {
            w.schritt();
            if k % 5 != 0 {
                continue;
            }
            for m in w.leute.iter().filter(|m| {
                m.drin.is_none()
                    && m.tot.is_none()
                    && m.bahre.is_none()
                    && !Welt::oben(m)
                    && !m.plan.iter().take(2).any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_))))
                    && !matches!(m.haltung, Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen)
            }) {
                for b in w.bauten.iter() {
                    let l = plan.luft(b, waende::LEIB, m.ort);
                    if l < 0.12 {
                        let (s, c) = b.dreh.sin_cos();
                        let d = [m.ort[0] - b.ort[0], m.ort[1] - b.ort[1]];
                        let q = [d[0] * c - d[1] * s, d[0] * s + d[1] * c];
                        let e = je
                            .entry(format!("{:?}{}", b.art, if b.art == Art::Wohnhaus { format!(" {}", b.saat % 8) } else { String::new() }))
                            .or_default()
                            .entry((q[0].round() as i32, q[1].round() as i32))
                            .or_default();
                        e.0 += 1;
                        e.1 = format!("{:.1?} {:?} {l:.1} {:.1?} in {}", q, m.haltung, m.ort, d_name(&a, &w));
                    }
                }
            }
        }
    }
    fn d_name(_: &[String], w: &Welt) -> String {
        format!("{:.2}h", w.stunde())
    }
    let mut je: Vec<_> = je.into_iter().collect();
    je.sort_by_key(|x| std::cmp::Reverse(x.1.values().map(|v| v.0).sum::<u32>()));
    for (art, z) in je {
        println!("{art}: {}", z.values().map(|v| v.0).sum::<u32>());
        let mut z: Vec<_> = z.into_iter().collect();
        z.sort_by_key(|x| std::cmp::Reverse(x.1.0));
        for (k, (n, wo)) in z.into_iter().take(6) {
            println!("   {n:4} {k:?} {wo}");
        }
    }
}
