//! What an eye close by would stumble over, and what a step costs: regelsuche SAVE.json SECONDS [SUMMARY]
#[path = "../pruefer.rs"]
mod pruefer;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let n = (a[1].parse::<f32>().unwrap() / SCHRITT) as usize;
    let mut p = pruefer::Pruefer::default();
    p.dreht = std::env::var("DREHT").is_ok();
    for _ in 0..n {
        w.schritt();
        p.schritt(&w);
    }
    let b = p.bericht();
    b.lines().filter(|z| a.get(2).is_none() || !z.starts_with(' ')).for_each(|z| println!("{z}"));
    println!("{} Personensekunden draußen, {} mit langem Holz", p.sekunden, p.getragen);
}
