//! Ninety instances, with shared plans as in the game.
use std::{collections::HashMap, time::Instant};
use zimmerei::{Art, Bau, Stoff, baue};

fn main() {
    let dorf: Vec<_> = (0..90)
        .map(|i| {
            let art = if i < 31 {
                Art::ALLE[i]
            } else if i < 68 {
                Art::Wohnhaus
            } else {
                Art::ALLE[i - 67]
            };
            (art, i as u64 % 8 * 7919 + art as u64)
        })
        .collect();
    let mut zeiten = vec![];
    let mut formen = HashMap::<_, Bau>::new();
    for _ in 0..21 {
        formen.clear();
        let anfang = Instant::now();
        for &(art, saat) in &dorf {
            formen.entry((art, saat)).or_insert_with(|| baue(art, saat));
        }
        zeiten.push(anfang.elapsed());
    }
    zeiten.sort();
    println!("{} Pläne, Median {:?}", formen.len(), zeiten[10]);
    for nah in [true, false] {
        fn netze(b: &Bau, nah: bool) -> &Vec<zimmerei::Netz> {
            if nah { &b.nah } else { &b.fern }
        }
        let mut dreiecke = 0;
        let mut aufrufe = 0;
        let mut speicher = 0;
        for schluessel in &dorf {
            let b = &formen[schluessel];
            for teil in std::iter::once(netze(b, nah)).chain(b.dreht.iter().map(|d| &d.netz)) {
                dreiecke += teil.iter().map(|n| n.index.len() / 3).sum::<usize>();
                // Opaque surface, glass and its glow where applicable.
                aufrufe += 1 + 2 * usize::from(teil.iter().any(|n| n.stoff == Stoff::Glas));
            }
        }
        for b in formen.values() {
            for n in netze(b, nah).iter().chain(b.dreht.iter().flat_map(|d| &d.netz)) {
                speicher += n.ort.len() * 52 + n.index.len() * 4;
            }
        }
        println!("{}: {dreiecke} Dreiecke, {aufrufe} Oberflächen, {speicher} Bytes", if nah { "Nah" } else { "Fern" });
    }
}
