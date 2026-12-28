//! How long whole lands take to come into being, one after the other, and what was wrong with those that were thrown before: `entstehen [from] [how many]`.
use std::time::Instant;
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|a| a.parse().ok()).unwrap_or(sonst);
    let (ab, viele) = (zahl(1, 5000), zahl(2, 12));
    let mut zeiten: Vec<f32> = vec![];
    for saat in ab..ab + viele {
        let t = Instant::now();
        let (_, warum) = regeln::Welt::gross_gewuerfelt(saat);
        zeiten.push(t.elapsed().as_secs_f32());
        println!("{saat}: {:.2} s {}", zeiten.last().unwrap(), warum.join(", "));
    }
    zeiten.sort_by(f32::total_cmp);
    println!("Mitte {:.2} s, längste {:.2} s", zeiten[zeiten.len() / 2], zeiten.last().unwrap());
}
