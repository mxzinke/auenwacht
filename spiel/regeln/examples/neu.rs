//! A fresh valley as a save: neu SEED > OUT.json
fn main() {
    println!("{}", regeln::Welt::neu(std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(1)).speichern());
}
