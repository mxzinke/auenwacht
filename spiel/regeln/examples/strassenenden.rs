//! cargo run --profile proben --example strassenenden -- [seed]
//! Where the old roads of a new land begin and end near the camp.
use regeln::{hof::PLATZ, *};
fn main() {
    let saat = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(77);
    let w = Welt::gross_gegruendet(saat, &gruendung::Aufbruch::vorschlag(saat));
    let z = w.land.zufahrt();
    println!("Zufahrt {:.0} m, {:?} bis {:?}", strasse::laenge(z), z.first(), z.last());
    for (i, s) in w.land.orte.strassen.iter().enumerate() {
        for (wo, p) in [("vorn", s.punkte.first()), ("hinten", s.punkte.last())] {
            let p = *p.unwrap();
            let nah = s.punkte.iter().map(|q| abstand(*q, PLATZ)).fold(999., f32::min);
            println!("Straße {i} {wo} {p:.0?} {:.0} m vom Platz, {:.1} m von der Zufahrt, am nächsten {nah:.1}", abstand(p, PLATZ), strasse::naechster(z, p).0);
        }
    }
}
