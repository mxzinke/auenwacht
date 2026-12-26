//! How far roofs, turrets and chimneys reach over the plot of the rules: per kind and shape left, right, back, front.
//! cargo run --release --example traufe
use zimmerei::{Art::*, *};
fn main() {
    // The number is the place in the list of the rules.
    for (art, nr, mass) in [
        (Lager, 1, [8f32, 10f32]),
        (Wohnhaus, 2, [7., 9.]),
        (Forsthuette, 3, [7., 8.]),
        (Uferhaus, 4, [7., 8.]),
        (Bauernhof, 5, [9., 13.]),
        (Berghuette, 6, [7., 8.]),
        (Muehle, 7, [8., 8.]),
        (Handwerkerhaus, 8, [8., 10.]),
        (Taverne, 10, [10., 12.]),
        (Wachturm, 11, [5., 5.]),
        (Holzfaeller, 12, [4., 4.]),
        (Saege, 13, [4., 5.]),
        (Foerster, 14, [4., 4.]),
        (Fischer, 15, [3., 8.]),
        (Salzerei, 16, [4., 5.]),
        (Ochsenstall, 19, [5., 7.]),
        (Steinbruch, 20, [9., 9.]),
        (Stollen, 21, [7., 8.]),
        (Backstube, 22, [5., 5.]),
        (Schmiede, 23, [5., 6.]),
        (Braukeller, 24, [5., 6.]),
        (Karrenschuppen, 25, [6., 6.]),
        (Keller, 26, [5., 5.]),
        (Gaestekammer, 27, [5., 6.]),
        (Vorposten, 28, [5., 5.]),
        (Gaestehaus, 41, [11., 9.]),
    ] {
        for saat in 0..8u64 {
            let b = baue(art, saat * 7919 + nr);
            let mut r = [f32::MIN; 4];
            let mut tief = f32::MAX;
            for n in &b.fern {
                for d in n.index.as_chunks::<3>().0 {
                    let p = d.map(|i| n.ort[i as usize]);
                    if p.iter().all(|p| p[1] < 2.) {
                        continue;
                    }
                    for p in p {
                        for (r, x) in r.iter_mut().zip([-p[0] - mass[0] / 2., p[0] - mass[0] / 2., -p[2] - mass[1] / 2., p[2] - mass[1] / 2.]) {
                            if x > *r {
                                *r = x
                            }
                            if x > 0.2 {
                                tief = tief.min(p[1])
                            }
                        }
                    }
                }
            }
            println!("{art:?} {saat} {:.2} {:.2} {:.2} {:.2}  tief {tief:.1} hoch {:.1}", r[0], r[1], r[2], r[3], b.hoehe);
        }
    }
    for s in 0..5 {
        let b = burg_stufe(s, 0);
        for (u, o) in [(-9., 0.5), (0.5, 2.), (2., 99.)] {
            let mut r = [f32::MIN; 4];
            let mut rund = 0f32;
            for p in b.fern.iter().flat_map(|n| &n.ort).filter(|p| (u..o).contains(&p[1])) {
                for (r, x) in r.iter_mut().zip([-p[0], p[0], -p[2], p[2]]) {
                    *r = r.max(x)
                }
                rund = rund.max(p[0].hypot(p[2]));
            }
            println!("Burg {s} y {u}..{o} {r:.2?} rund {rund:.2}");
        }
    }
}
