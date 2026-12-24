//! cargo run --release --example alt -- FILES…
//! Loads old saves and lets each village live on for two days, with the books checked.
use regeln::Welt;

fn main() {
    let mut schlecht = 0;
    for pfad in std::env::args().skip(1) {
        let Ok(text) = std::fs::read_to_string(&pfad) else { continue };
        let name = pfad.rsplit('/').next().unwrap_or(&pfad);
        let mut w: Welt = match Welt::laden(&text) {
            Ok(w) => w,
            Err(e) => {
                schlecht += 1;
                println!("{name}: lädt nicht, {e}");
                continue;
            }
        };
        let tag = w.tag();
        let mut fehler = w.bilanz().err().map(|f| format!("schon beim Laden {f}"));
        for k in 0..21_600 {
            w.schritt();
            if k % 200 == 0 && fehler.is_none() {
                fehler = w.bilanz().err().map(|f| format!("{f} an Tag {}", w.tag()));
            }
        }
        schlecht += fehler.is_some() as u32;
        println!("{name}: Tag {tag} → {}, {} Leute, {}", w.tag(), w.dorf().count(), fehler.map_or("stimmt".into(), |f| format!("{f}")));
    }
    std::process::exit(schlecht.min(1) as i32);
}
