//! Does anybody listen? Out of doors, second by second: gesellig SAVE.json [HOURS] [POSTURE] [OUT.json]. For every word, laugh, toast and dance
//! whether somebody stands before it, looks back, and lifts the mug in the same moment. With POSTURE it prints each case in which not.
//! With OUT the first case in which it is so becomes a save, four seconds before it, for looking at.
use regeln::leute::{Haltung::*, Mensch, Wer};
use regeln::*;
use std::collections::BTreeMap;

fn sieht(a: &Mensch, b: &Mensch, weit: f32) -> bool {
    let d = abstand(a.ort, b.ort);
    d > 0.2 && d < weit && ((b.ort[0] - a.ort[0]) * a.blick.sin() + (b.ort[1] - a.ort[1]) * a.blick.cos()) / d > 0.4
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let bis = w.zeit + a.get(1).map_or(24., |h| h.parse::<f32>().unwrap()) as f64 * TAG as f64 / 24.;
    let zeige = a.get(2);
    // Seconds altogether, before somebody, looked back at.
    let mut n: BTreeMap<String, [u32; 3]> = BTreeMap::new();
    let mut faelle: BTreeMap<String, u32> = BTreeMap::new();
    let mut vorher = std::collections::VecDeque::new();
    while w.zeit < bis {
        if a.len() > 3 {
            vorher.push_back(w.clone());
            if vorher.len() > 4 {
                vorher.pop_front();
            }
        }
        for _ in 0..10 {
            w.schritt();
        }
        let da: Vec<&Mensch> = w.leute.iter().filter(|m| m.id != 0 && m.drin.is_none() && m.tot().is_none()).collect();
        for m in da.iter().filter(|m| matches!(m.haltung, Reden | Lachen | Anstossen | Tanzen | Sitzen | Musizieren | Singen | Jonglieren | Umarmen) && m.am_band().is_none()) {
            let weit = match m.haltung {
                Musizieren | Jonglieren | Singen => 12.,
                Tanzen => 1.1,
                _ => 3.2,
            };
            let vor: Vec<_> = da
                .iter()
                .filter(|x| x.id != m.id && if m.haltung == Sitzen { x.auf_bank() && abstand(x.ort, m.ort) < 1.5 } else { sieht(m, x, weit) })
                .filter(|x| !matches!(m.haltung, Anstossen | Tanzen | Umarmen) || x.haltung == m.haltung && (m.haltung != Anstossen || (x.seit - m.seit).abs() < 0.35))
                .collect();
            let z = n.entry(format!("{:?}{}", m.haltung, if m.wer == Wer::Kind { " Kind" } else { "" })).or_default();
            z[0] += 1;
            z[1] += !vor.is_empty() as u32;
            if a.len() > 3
                && vor.iter().any(|x| x.wer != Wer::Kind && (m.haltung == Sitzen || sieht(x, m, weit)))
                && zeige.is_some_and(|h| format!("{:?}", m.haltung) == *h)
                && m.wer != Wer::Kind
            {
                std::fs::write(&a[3], vorher[0].speichern()).unwrap();
                println!("{} {} [{:.1}, {:.1}] {:.1} Uhr", m.id, m.name, m.ort[0], m.ort[1], w.stunde());
                return;
            }
            z[2] += vor.iter().any(|x| m.haltung == Sitzen || sieht(x, m, weit)) as u32;
            if vor.is_empty() && zeige.is_some_and(|h| format!("{:?}", m.haltung) == *h) {
                *faelle
                    .entry(format!("{:4} {:12} {:4.0} {:4.0} {:02} Uhr  {:?}", m.id, m.name, m.ort[0], m.ort[1], w.stunde() as u32, m.plan().iter().take(3).collect::<Vec<_>>()))
                    .or_default() += 1;
            }
        }
    }
    for (k, [z, vor, zurueck]) in n {
        println!("{k:18} {z:6} s, vor jemandem {:3} %, der schaut zurück {:3} %", 100 * vor / z, 100 * zurueck / z);
    }
    let mut v: Vec<_> = faelle.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (k, z) in v.iter().take(40) {
        println!("{z:4} s  {k}");
    }
}
