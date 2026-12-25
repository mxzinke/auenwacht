//! What stands on the square from hour to hour: markttag SAVE.json
use regeln::leute::Haltung;
use regeln::*;

fn main() {
    let datei = std::env::args().nth(1).unwrap();
    let mut w = Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap();
    let mut halb = -1;
    for _ in 0..(TAG * 52.) as u32 {
        w.schritt();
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
