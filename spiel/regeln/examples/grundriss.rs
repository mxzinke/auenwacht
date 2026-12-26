//! The drawn walls of a house from above, every 0.25 m, with its box in the rules: grundriss ART [SAAT]
#[path = "../waende.rs"]
mod waende;
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for art in Art::ALLE.into_iter().filter(|x| a[0] == "alle" || format!("{x:?}") == a[0]) {
        for saat in 0..8u64 {
            if a.get(1).is_some_and(|s| s.parse() != Ok(saat)) || art == Art::Burg && saat > 4 {
                continue;
            }
            let Some(g) = waende::Grundriss::neu(art, saat) else { continue };
            let mut w = Welt::neu(1);
            let id = w.stelle_hin(art, [25., 22.], 0.);
            w.bau_mut(id).unwrap().saat = saat;
            let b = w.bau(id).unwrap();
            let m = b.mass();
            let halb = m.map(|x| x / 2.);
            let zu = |x: f32, z: f32| g.luft(waende::LEIB, [x, z]) <= 0.;
            let k = |i: i32| i as f32 * 0.1;
            let (mut lo, mut hi) = ([9f32; 2], [-9f32; 2]);
            for i in -200..200 {
                for j in -200..200 {
                    if zu(k(i), k(j)) {
                        (lo, hi) = ([lo[0].min(k(i)), lo[1].min(k(j))], [hi[0].max(k(i)), hi[1].max(k(j))]);
                    }
                }
            }
            println!("{art:?} {saat}: Regeln ±{:.2} ±{:.2}, gezeichnet x {:.1}..{:.1} z {:.1}..{:.1}", halb[0], halb[1], lo[0], hi[0], lo[1], hi[1]);
            if a.len() > 1 {
                let t = b.tuer();
                let t = [t[0] - 25., t[1] - 22.];
                for j in ((-halb[1] - 1.5) * 4.) as i32..=((halb[1] + 2.) * 4.) as i32 {
                    let z = j as f32 / 4.;
                    let zeile: String = (((-halb[0] - 1.5) * 4.) as i32..=((halb[0] + 1.5) * 4.) as i32)
                        .map(|i| {
                            let x = i as f32 / 4.;
                            let voll = [[0., 0.], [0.12, 0.], [0., 0.12], [0.12, 0.12]].iter().any(|d| zu(x + d[0], z + d[1]));
                            if (x - t[0]).abs() < 0.13 && (z - t[1]).abs() < 0.13 {
                                'T'
                            } else if voll {
                                '#'
                            } else if x.abs() < halb[0] && z.abs() < halb[1] {
                                '.'
                            } else {
                                ' '
                            }
                        })
                        .collect();
                    println!("{z:6.2} {zeile}");
                }
            }
        }
    }
}
