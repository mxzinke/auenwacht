//! cargo run --profile proben -p regeln --example bautempo -- [valleys] [first seed] [part of name]
//! The longer survey of all six church stages runs separately with 12 5000 Stadtkirche.
//! Seconds at 1×. Every tick counts once, in this order: nobody sent yet, trees still in the way,
//! missing goods, roofing (including the approach), progress below the levelling mark,
//! other progress, remaining walks and breaks. The last column is the worst valley.
#[path = "bautempo/messen.rs"]
mod messen;
use messen::{Zeit, tal};
use regeln::{Art::Stadtkirche, SCHRITT};
fn main() {
    let zahl = |i, n| std::env::args().nth(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(n);
    let (n, ab) = (zahl(1, 12), zahl(2, 5000));
    let filter = std::env::args().nth(3).unwrap_or_default();
    let faelle: Vec<_> = messen::faelle().filter(|(name, a)| if filter.is_empty() { *a != Stadtkirche } else { name.contains(&filter) }).collect();
    assert!(n > 0 && !faelle.is_empty(), "Mindestens ein Tal und ein passender Bau sind nötig.");
    let alle: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..3)
            .map(|k| {
                s.spawn({
                    let faelle = &faelle;
                    move || (ab + k..ab + n).step_by(3).map(|saat| tal(saat, faelle)).collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    println!("Bau             Ruf Roden Dach Boden Arbeit Ware Rest Mittel Max");
    for (i, (name, _)) in faelle.iter().enumerate() {
        let z: Vec<_> = alle.iter().map(|v| v[i]).collect();
        let mittel = |f: fn(&Zeit) -> f32| z.iter().map(f).sum::<f32>() / n as f32;
        print!("{name:15}");
        for k in [0, 1, 2, 3, 4, 5, 6] {
            print!(" {:4.1}", z.iter().map(|x| x.0[k]).sum::<u32>() as f32 * SCHRITT / n as f32);
        }
        println!(" {:6.1} {:6.1}", mittel(Zeit::sekunden), z.iter().map(Zeit::sekunden).fold(0., f32::max));
    }
}
