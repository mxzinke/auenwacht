//! cargo run --release --example meilen -- [seeds] [first] [days]
//! When the first of everything comes in many valleys, and what it waited for. GENAU=1 every house of every valley,
//! EINFACH=1 the plain stand-in, FADEN=n.
#[path = "../tests/hilfe/meilen.rs"]
mod meilen;
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::Welt;

fn main() {
    let zahl = |k: usize, d: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(d);
    let (n, ab, tage) = (zahl(1, 96), zahl(2, 0), zahl(3, 18) as u32);
    let alle = meilen::viele(ab, n, |saat| {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        s.tuechtig = std::env::var_os("EINFACH").is_none();
        let mut m = meilen::Meilen::neu(&w);
        while w.tag() < tage && w.dorf().count() > 0 {
            w.schritt();
            m.schau(&w);
            if (w.zeit * 10.).round() as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        m
    });
    print!("{}", meilen::bericht(&alle, ab));
}
