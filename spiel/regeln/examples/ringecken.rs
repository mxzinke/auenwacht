//! Pulls each corner of the proposed ring about and tells which pieces no longer stand:  ringecken STAND.json
use regeln::*;
fn main() {
    for pfad in std::env::args().skip(1) {
        let w = Welt::laden(&std::fs::read_to_string(&pfad).unwrap()).unwrap();
        let Some(p) = w.ring_vorschlag() else {
            println!("{pfad}: kein Vorschlag");
            continue;
        };
        let wege = w.wege_hinaus();
        let zeig =
            |q: &[Ort]| w.zug(q, true, &wege).stuecke.iter().filter_map(|s| s.nein.map(|n| format!("{:?} {n:?} [{:.1}, {:.1}]", s.art, s.ort[0], s.ort[1]))).collect::<Vec<_>>();
        println!("{pfad}: {} Ecken, ohne Zug {:?}", p.len(), zeig(&p));
        let (mut alle, mut fern) = (0, 0);
        for i in 0..p.len() {
            for (dx, dz) in [(4., 0.), (-4., 0.), (0., 4.), (0., -4.), (8., -2.), (11., -2.), (-10., -3.)] {
                let mut q = p.clone();
                q[i] = [p[i][0] + dx, p[i][1] + dz];
                let weg: Vec<String> = w
                    .zug(&q, true, &wege)
                    .stuecke
                    .iter()
                    .filter(|s| s.nein.is_some() && regeln::abstand(s.ort, q[i]) > 25.)
                    .map(|s| format!("{:?} {:?} [{:.1}, {:.1}]", s.art, s.nein, s.ort[0], s.ort[1]))
                    .collect();
                alle += 1;
                if !weg.is_empty() {
                    fern += 1;
                    println!("  Ecke {i} [{:.0}, {:.0}] um {dx} {dz}: fern gesperrt {weg:?}", p[i][0], p[i][1]);
                }
            }
        }
        println!("  {fern} von {alle}");
    }
}
