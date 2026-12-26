//! What stands on the square from hour to hour: markttag SAVE.json [OUT.json], OUT is the game a moment before the first dealer pays for his place
use regeln::leute::Haltung;
use regeln::*;

fn main() {
    let datei = std::env::args().nth(1).unwrap();
    let mut w = Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap();
    let aus = std::env::args().nth(2);
    let (mut halb, mut vorher) = (-1, String::new());
    for _ in 0..(TAG * 52.) as u32 {
        w.schritt();
        if let Some(p) = &aus {
            if w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Standgeld(_))) {
                std::fs::write(p, &vorher).unwrap();
                return println!("Standgeld an Tag {} um {:.2}", w.tag(), w.stunde());
            }
            if !w.haendler.is_empty() && (w.zeit * 10.).round() as u64 % 60 == 0 {
                vorher = w.speichern();
            }
        }
        let h = (w.stunde() * 2.) as i32;
        if h == halb {
            continue;
        }
        halb = h;
        let staende = w.staende.iter().filter(|s| s.da).count();
        let haendler: Vec<_> = w.haendler.iter().map(|h| (h.da, h.gast)).collect();
        let kauft = w.leute.iter().filter(|m| m.haltung == Haltung::Kaufen).count();
        if staende + haendler.len() > 0 || h == 0 {
            println!("Tag {} {:4.1} h: {staende} Stände, Händler {haendler:?}, {kauft} kaufen, Fest {:.1}", w.tag(), w.stunde(), w.fest);
        }
    }
}
