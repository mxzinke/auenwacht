//! cargo run --release --example ring -- [save ...]
//! What the proposed ring looks like: pieces, price, days, refusals.
use regeln::*;
fn main() {
    let mut welten: Vec<(String, Welt)> = std::env::args().skip(1).map(|p| (p.clone(), Welt::laden(&std::fs::read_to_string(&p).unwrap()).unwrap())).collect();
    if welten.is_empty() {
        welten = (0..6).map(|s| (format!("Saat {s}"), Welt::neu(s))).collect();
    }
    for (name, mut w) in welten {
        w.wehr_frei = true;
        w.schritt();
        let t = std::time::Instant::now();
        let p = w.ring_vorschlag().unwrap();
        let dt = t.elapsed();
        let wege = w.wege_hinaus();
        let t = std::time::Instant::now();
        let z = w.zug(&p, true, &wege);
        let zahl = |a: Art| z.stuecke.iter().filter(|s| s.art == a && !s.natur).count();
        println!(
            "{name}: {} Ecken, {:.0} m, {} Mauern, {} Tore, {} Türme, natur {}, zu {}, {:.1} Tage, {:?}, nein {:?} | {dt:?} + {:?}",
            p.len(),
            z.laenge,
            zahl(Art::Mauer),
            zahl(Art::Tor),
            zahl(Art::Eckturm),
            z.stuecke.iter().filter(|s| s.natur).count(),
            z.zu,
            z.tage,
            z.preis.paare().map(|(w, n)| format!("{} {}", n, w.name())).collect::<Vec<_>>(),
            z.stuecke.iter().filter_map(|s| s.nein.map(|n| (n, s.ort.map(|x| x.round())))).collect::<Vec<_>>(),
            t.elapsed()
        );
        let mut bild = vec![vec![' '; 128]; 64];
        let mut setz = |p: Ort, c: char| {
            let (x, y) = (((p[0] + 128.) / 2.) as usize, ((p[1] + 128.) / 4.) as usize);
            if x < 128 && y < 64 {
                bild[y][x] = c;
            }
        };
        for f in 0..w.land.felder() {
            let o = w.land.ort(f);
            if w.land.nass(o) {
                setz(o, '~')
            } else if w.land.fels[f] {
                setz(o, '^')
            } else if w.land.pfad[f] > 0.4 {
                setz(o, '.')
            }
        }
        if std::env::var("GRUND").is_ok() {
            for f in 0..w.land.felder() {
                let o = w.land.ort(f);
                match w.wehrgrund(o) {
                    Some(bauen::Nein::Fremd) => setz(o, '%'),
                    Some(_) => setz(o, 'x'),
                    _ => {}
                }
            }
        }
        w.bauten.iter().for_each(|b| setz(b.ort, format!("{:?}", b.art).chars().next().unwrap()));
        for s in &z.stuecke {
            setz(
                s.ort,
                if s.nein.is_some() {
                    '!'
                } else if s.natur {
                    '-'
                } else {
                    match s.art {
                        Art::Tor => 'T',
                        Art::Eckturm => 'O',
                        _ => '#',
                    }
                },
            );
        }
        bild.iter().filter(|z| z.iter().any(|c| *c == '#')).for_each(|z| println!("{}", z.iter().collect::<String>().trim_end()));
    }
}
