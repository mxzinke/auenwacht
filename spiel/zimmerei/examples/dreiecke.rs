//! How many triangles each kind of building has, near and far.
use zimmerei::{Art, baue};

fn main() {
    let zahl = |n: &[zimmerei::Netz]| n.iter().map(|n| n.index.len() / 3).sum::<usize>();
    for art in Art::ALLE {
        let b = baue(art, 3);
        println!("{art:?} nah {} fern {}", zahl(&b.nah) + b.dreht.iter().map(|d| zahl(&d.netz)).sum::<usize>(), zahl(&b.fern));
    }
}
