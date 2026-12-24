//! cargo run --release --example rang -- [seeds] [days]
//! What the next rank still wants, every evening at five.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;

fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    for saat in 0..zahl(1, 6) {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let mut stunde = 0;
        while w.tag() < zahl(2, 12) as u32 {
            w.schritt();
            if (w.zeit * 10.) as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if w.stunde() as u32 == 17 && stunde != 17 {
                let b: Vec<_> = w.bedingungen().iter().map(|b| format!("{} {:.2}/{}", b.was, b.ist, b.soll)).collect();
                print!("{:?} {}  ", w.rang, b.join(" "));
            }
            if w.stunde() as u32 == 4 && stunde != 4 {
                let essen: u32 = w.bauten.iter().map(|b| b.lager.essen() as u32).sum();
                print!("[leer {} {:?} essen {essen}] ", w.leere_haeuser(), w.zuzug_scheut());
            }
            stunde = w.stunde() as u32;
        }
        println!("\n— Saat {saat}");
    }
}
