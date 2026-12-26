//! Raids on the square and between the houses: how often a pair stands in a thing or in somebody else, 4 s after it met. kampfluft SAVE.json ...
use regeln::*;
use std::collections::HashMap;
fn main() {
    let mut z = [0u32; 6];
    for a in std::env::args().skip(1) {
        let s = std::fs::read_to_string(&a).unwrap();
        for lauf in 0..10 {
            let Ok(mut w) = Welt::laden(&s) else { break };
            let f = lauf as f32 * 0.63;
            let o = [hof::PLATZ[0] + 4. * f.sin(), hof::PLATZ[1] + 4. * f.cos()];
            let Some(turm) = w.bauten.iter().find(|b| b.art == bauen::Art::Wachturm && b.fertig()).map(|b| b.id).or_else(|| {
                let mut k = (0..4000).map(|k| (k as f32 * 2.399, 10. + (k as f32).sqrt())).map(|(a, l)| [o[0] + l * a.sin(), o[1] + l * a.cos()]);
                k.find(|&p| w.pruefe(bauen::Art::Wachturm, p, 0.).is_ok()).map(|p| w.stelle_hin(bauen::Art::Wachturm, p, 0.))
            }) else {
                continue;
            };
            w.ueberfall([o[0], o[1] - 4.], 4);
            for (k, m) in w.leute.iter_mut().filter(|m| m.wer == Wer::Mann && m.rolle == leute::Rolle::Dorf).take(4).enumerate() {
                (m.arbeit, m.drin, m.posten) = (Some(turm), None, Some(o));
                let f = k as f32;
                m.ort = [o[0] + (1. + f * 0.35) * (f * 2.4).sin() + 0.2, o[1] + (1. + f * 0.35) * (f * 2.4).cos() + 1.5];
                m.plan.clear();
                m.pfad.clear();
            }
            let mut seit: HashMap<u32, u32> = HashMap::new();
            for _ in 0..900 {
                w.schritt();
                seit.retain(|id, _| w.leute.iter().any(|m| m.id == *id && m.gegner.is_some() && m.tot.is_none()));
                let dinge: Vec<_> = w.bauten.iter().flat_map(|b| w.hof(b)).collect();
                for m in w.leute.iter().filter(|m| m.gegner.is_some() && m.tot.is_none() && m.hoch <= 0.) {
                    let n = seit.entry(m.id).or_default();
                    *n += 1;
                    if *n < 40 {
                        continue;
                    }
                    let g = w.leute.iter().find(|x| Some(x.id) == m.gegner).map_or(m.ort, |x| x.ort);
                    z[0] += 1;
                    z[1] += dinge.iter().any(|s| s.drin(m.ort, 0.25)) as u32;
                    z[2] += (abstand(m.ort, g) < 1.) as u32;
                    z[3] += w
                        .leute
                        .iter()
                        .any(|x| x.id != 0 && x.id != m.id && Some(x.id) != m.gegner && x.drin.is_none() && x.tot.is_none() && x.hoch <= 0. && abstand(x.ort, m.ort) < 0.6)
                        as u32;
                    z[4] += w
                        .leute
                        .iter()
                        .any(|x| x.id != 0 && x.id != m.id && Some(x.id) != m.gegner && x.drin.is_none() && x.tot.is_none() && x.hoch <= 0. && abstand(x.ort, m.ort) < 1.)
                        as u32;
                }
            }
            z[5] += w.leute.iter().filter(|m| m.gegner.is_some()).count() as u32;
        }
    }
    let p = |k: usize| z[k] as f32 * 100. / z[0].max(1) as f32;
    println!("Kampfschritte {}: im Möbel {:.1} %, Gegner < 1 m {:.1} %, Dritter < 0,6 m {:.1} %, < 1 m {:.1} %; nach 90 s noch im Kampf {}", z[0], p(1), p(2), p(3), p(4), z[5]);
}
