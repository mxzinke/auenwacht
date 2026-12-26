//! What the shapes of a village cost on one core, piece by piece.
use std::time::{Duration, Instant};
use zimmerei::{Art, baue};

fn main() {
    let mut summe = [Duration::ZERO; 3];
    let mut zeilen = vec![];
    for art in Art::ALLE {
        for s in 0..2u64 {
            let a = Instant::now();
            let b = baue(art, s * 7919 + art as u64);
            let bau = a.elapsed();
            let a = Instant::now();
            std::hint::black_box(zimmerei::blick::gesehen(&b.nah, 0.05));
            let sehen = a.elapsed();
            let a = Instant::now();
            std::hint::black_box(zimmerei::gedeckt(&b.nah));
            std::hint::black_box(zimmerei::gedeckt(&b.fern));
            let decken = a.elapsed();
            for (x, y) in summe.iter_mut().zip([bau, sehen, decken]) {
                *x += y;
            }
            zeilen.push((
                bau + sehen + decken,
                format!("{art:?} {s}: bauen {bau:.1?}, sehen {sehen:.1?}, decken {decken:.1?}, {} Dreiecke", b.nah.iter().map(|n| n.index.len() / 3).sum::<usize>()),
            ));
        }
    }
    zeilen.sort();
    zeilen.iter().rev().take(12).for_each(|z| println!("{}", z.1));
    println!("{} Formen: bauen {:.0?}, sehen {:.0?}, decken {:.0?}", zeilen.len(), summe[0], summe[1], summe[2]);
}
