//! Who is stuck half way between the ground and the wall walk during a raid, and for how long.
//! cargo run --example haengt -- STAND.json X Z HEADS [SEEDS]
use regeln::*;
use std::collections::HashMap;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let z = |k: usize, v: f32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(v);
    let text = std::fs::read_to_string(&a[0]).unwrap();
    let (mut haenger, mut laengster) = (0, 0f32);
    for saat in 0..z(4, 12.) as u64 {
        let mut w = Welt::laden(&text).unwrap();
        if saat > 0 {
            w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
        }
        w.ohne_vorfaelle = true;
        for _ in 0..550 {
            w.schritt();
        }
        w.ueberfall([z(1, 76.), z(2, -8.)], z(3, 7.) as u16);
        let mut fest: HashMap<u32, (f32, f32)> = HashMap::new();
        for _ in 0..1500 {
            w.schritt();
            for m in &w.leute {
                let x = fest.entry(m.id).or_insert((0., 0.));
                if m.hoch > 0.02 && m.hoch < 0.98 && m.hoch == x.0 {
                    x.1 += SCHRITT;
                    if (x.1 - 1.).abs() < SCHRITT / 2. {
                        haenger += 1;
                        println!(
                            "Saat {saat}, {:.1} s: {} {:?} hängt bei {:.2}, {:?}, tot {:?}, Gegner {:?}, vorn {:?}",
                            w.zeit,
                            m.name,
                            m.rolle,
                            m.hoch,
                            m.haltung,
                            m.tot(),
                            m.gegner,
                            m.plan().front()
                        );
                    }
                    laengster = laengster.max(x.1);
                } else {
                    *x = (m.hoch, 0.);
                }
            }
        }
    }
    println!("{haenger} Hänger, der längste {laengster:.0} s");
}
