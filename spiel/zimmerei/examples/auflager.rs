//! Sample the surfaces at every construction threshold, including movable parts.
//! This is a geometric smoke test, not a structural calculation.
use std::collections::{BTreeMap, HashMap, HashSet};
use zimmerei::{Art, Bau, Stoff, Zier, baue, burg_stufe, stand, ziere};

type Punkt = [f32; 3];
type Zelle = [i32; 3];
const RASTER: f32 = 0.075;

fn abstand(a: Punkt, b: Punkt) -> usize {
    (0..3).map(|i| ((a[i] - b[i]).abs() * 1.28 / RASTER).ceil() as usize).max().unwrap().max(1)
}
fn mische(a: Punkt, b: Punkt, t: f32) -> Punkt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn raster([a, b, c]: [Punkt; 3], mut setze: impl FnMut(Zelle)) {
    let m = abstand(a, b).max(abstand(a, c));
    for i in 0..=m {
        let t = i as f32 / m as f32;
        let (p, q) = (mische(a, b, t), mische(a, c, t));
        let n = abstand(p, q);
        for j in 0..=n {
            setze(mische(p, q, j as f32 / n as f32).map(|x| (x / RASTER).round() as i32));
        }
    }
}

fn pruefe(name: &str, bau: &Bau, nah: bool) -> usize {
    let fest = if nah { &bau.nah } else { &bau.fern };
    let dreh = bau.dreht.iter().flat_map(|d| d.netz.iter().map(|n| (n, d.ort)));
    let mut felder: HashMap<Zelle, (u32, Stoff)> = HashMap::new();
    for (n, v) in fest.iter().map(|n| (n, [0.; 3])).chain(dreh) {
        for e in n.index.as_chunks::<3>().0 {
            let punkte = e.map(|i| std::array::from_fn(|k| n.ort[i as usize][k] + v[k]));
            let f = n.folge[e[0] as usize].to_bits();
            raster(punkte, |p| {
                let z = felder.entry(p).or_insert((f, n.stoff));
                if f < z.0 {
                    *z = (f, n.stoff);
                }
            });
        }
    }
    let mut stufen = BTreeMap::<u32, Vec<Zelle>>::new();
    for (&p, &(f, _)) in &felder {
        stufen.entry(f).or_default().push(p);
    }
    let mut besucht = HashSet::new();
    let mut fehler = 0;
    for (f, punkte) in stufen {
        for p in punkte {
            if !besucht.insert(p) {
                continue;
            }
            // Each newly connected component must touch the ground or older work.
            let mut anliegend = false;
            let mut offen = vec![p];
            while let Some([a, b, c]) = offen.pop() {
                anliegend |= b <= 1;
                for x in a - 1..=a + 1 {
                    for y in b - 1..=b + 1 {
                        for z in c - 1..=c + 1 {
                            let q = [x, y, z];
                            if let Some(&(k, _)) = felder.get(&q) {
                                anliegend |= k < f;
                                if k == f && besucht.insert(q) {
                                    offen.push(q);
                                }
                            }
                        }
                    }
                }
            }
            if !anliegend {
                eprintln!("{name} {} {:.4} {:?} bei {:.2?}", if nah { "nah" } else { "fern" }, f32::from_bits(f), felder[&p].1, p.map(|x| x as f32 * RASTER));
                fehler += 1;
            }
        }
    }
    fehler
}
fn main() {
    let mut fehler = 0;
    let mut anzahl = 0;
    // Names on the command line leave out the rest.
    let nur: Vec<String> = std::env::args().skip(1).collect();
    let mut teste = |name: String, bau: Bau| {
        if !nur.is_empty() && !nur.iter().any(|n| name.starts_with(n.as_str())) {
            return;
        }
        for nah in [true, false] {
            fehler += pruefe(&name, &bau, nah);
            anzahl += 1;
        }
    };
    for i in 0..5 {
        teste(format!("Burg{i}"), burg_stufe(i, 42));
    }
    for i in 0..6 {
        teste(format!("Stand{i}"), stand(i, 42));
    }
    for i in 0..3 {
        teste(format!("Zelt{i}"), ziere(Zier::Zelt, i));
    }
    for art in Zier::ALLE {
        teste(format!("{art:?}"), ziere(art, 42));
    }
    for art in Art::ALLE {
        for saat in 0..if art == Art::Wohnhaus { 8 } else { 1 } {
            teste(format!("{art:?} {saat}"), baue(art, saat));
        }
    }
    println!("{anzahl} Modelle geprüft, {fehler} Gruppen ohne Anschluss.");
    assert_eq!(fehler, 0);
}
