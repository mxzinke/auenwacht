//! What can be walked on, as letters: gaenge SAVE X0 X1 Z0 Z1 — '#' closed, 'T' gate, 'W' wall, 'f' yard thing.
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let z: Vec<i32> = a[2..6].iter().map(|x| x.parse().unwrap()).collect();
    for _ in 0..20 {
        w.schritt();
    }
    println!("Ring gibt es {} zu {}, Stunde {:.1}", w.ring.gibt_es, w.ring.zu, w.stunde());
    // What is reached from the square before the castle without passing a gate reads '.', the rest ','.
    let t = w.bauten[0].tuer();
    let start = [t[0].floor() as i32, t[1].floor() as i32];
    let m = |i: i32, j: i32| [i as f32 + 0.5, j as f32 + 0.5];
    let offen = |i: i32, j: i32| w.karte_frei(m(i, j)) && !w.bauten.iter().any(|b| b.art == Art::Tor && b.drin(m(i, j), 0.));
    let (mut da, mut rand) = (std::collections::HashSet::from([start]), vec![start]);
    while let Some([i, j]) = rand.pop() {
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let n = [i + x, j + y];
            if n[0].abs() < 110 && n[1].abs() < 110 && offen(n[0], n[1]) && (x * y == 0 || offen(i + x, j) && offen(i, j + y)) && da.insert(n) {
                rand.push(n)
            }
        }
    }
    for s in w.bauten.iter().filter(|b| b.art == Art::Wachturm) {
        println!("Turm {} bei {:?}, Strohmann {:?}", s.id, s.ort, w.strohmann(s))
    }
    for j in z[2]..z[3] {
        let s: String = (z[0]..z[1])
            .map(|i| {
                let p = [i as f32 + 0.5, j as f32 + 0.5];
                let b = w.bauten.iter().find(|b| b.art != Art::Weg && b.drin(p, 0.));
                match b {
                    Some(b) if b.art == Art::Tor => 'T',
                    Some(b) if b.art.wehr() => 'W',
                    Some(_) if !w.karte_frei(p) => 'H',
                    _ if !w.karte_frei(p) => '#',
                    _ if da.contains(&[i, j]) => '.',
                    _ => ',',
                }
            })
            .collect();
        println!("{j:>4} {s}");
    }
}
