//! cargo run --release --example stau -- STAND [seconds] [hour]
//! Who wants to go and does not get ahead: every stop of three seconds and more, longest first, with the place.
use regeln::{leute::Haltung, *};
use std::collections::HashMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let z = |i: usize, d: f32| a.get(i).and_then(|x| x.parse().ok()).unwrap_or(d);
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    while a.len() > 3 && (w.stunde() - z(3, 0.)).abs() > 0.05 {
        w.schritt();
    }
    // Since when somebody walks without having come 30 cm further.
    let mut da: HashMap<u32, (Ort, f64)> = HashMap::new();
    let mut halt: Vec<(f64, f32, String, Ort)> = vec![];
    let mut plan: HashMap<u32, String> = HashMap::new();
    let (mut geht, ende) = (0u64, w.zeit + z(2, 600.) as f64);
    while w.zeit < ende {
        w.schritt();
        // Time indoors does not count.
        w.leute.iter().filter(|m| m.drin.is_some()).for_each(|m| {
            da.remove(&m.id);
        });
        for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none()) {
            let will = matches!(m.haltung, Haltung::Gehen | Haltung::Rennen);
            geht += will as u64;
            let e = da.entry(m.id).or_insert((m.ort, w.zeit));
            if !will || abstand(e.0, m.ort) > 0.3 {
                let lang = w.zeit - e.1;
                if lang > 3. && will {
                    halt.push((
                        lang,
                        w.stunde(),
                        format!(
                            "{} {:?} {:?}, davor {}, jetzt {:?}",
                            m.name,
                            m.haltung,
                            m.traegt,
                            plan.get(&m.id).cloned().unwrap_or_default(),
                            m.plan.iter().take(2).collect::<Vec<_>>()
                        ),
                        e.0,
                    ));
                }
                *e = (m.ort, w.zeit);
            } else if w.zeit - e.1 > 2.5 {
                plan.insert(m.id, format!("{:?} im Kreis {}", m.plan.iter().take(3).collect::<Vec<_>>(), m.seit));
            }
        }
    }
    halt.extend(
        w.leute
            .iter()
            .filter_map(|m| da.get(&m.id).filter(|e| w.zeit - e.1 > 3. && m.haltung == Haltung::Gehen).map(|e| (w.zeit - e.1, w.stunde(), format!("{} noch immer", m.name), e.0))),
    );
    halt.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} Stillstände über 3 s, zusammen {:.0} von {:.0} Personensekunden Gehen", halt.len(), halt.iter().map(|h| h.0).sum::<f64>(), geht as f32 * SCHRITT);
    for (s, h, wer, o) in halt.iter().take(25) {
        println!("{s:5.1} s  {h:4.1} Uhr  {:6.1} {:6.1}  {wer}", o[0], o[1]);
    }
}
