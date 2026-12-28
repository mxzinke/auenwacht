//! Why whole lands are thrown again: `wurf [FROM] [COUNT] [THROWS]`, with what each throw took.
use regeln::Welt;
use std::time::Instant;

fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|a| a.parse().ok()).unwrap_or(sonst);
    let (von, viele, wuerfe) = (zahl(1, 5000), zahl(2, 8), zahl(3, 3));
    let faeden: Vec<_> = (von..von + viele)
        .map(|saat| {
            std::thread::spawn(move || {
                for wurf in 0..wuerfe {
                    let t = Instant::now();
                    let grund = Welt::gross_wurf(saat, 0, wurf).err();
                    println!("{saat}.{wurf}: {:.2} s {}", t.elapsed().as_secs_f32(), grund.unwrap_or("gut"));
                }
            })
        })
        .collect();
    faeden.into_iter().for_each(|f| f.join().unwrap());
}
