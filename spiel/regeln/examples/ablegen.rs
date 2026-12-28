//! Where people really stand and look when they put something down at a building site.
use regeln::leute::{Haltung, Tun, Wirkung};
use regeln::welt::Stelle;
fn main() {
    let mut w = regeln::Welt::laden(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let mut da = std::collections::HashSet::new();
    let mut n = 0;
    for _ in 0..200_000 {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.haltung == Haltung::Ablegen) {
            let Some(Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(b), g, _))) = m.plan.front() else { continue };
            let Some(b) = w.bau(*b).filter(|b| !b.fertig()) else { continue };
            if m.seit < 0.8 || !da.insert((m.id, (w.zeit / 20.) as u64)) {
                continue;
            }
            let (s, c) = b.dreh.sin_cos();
            let d = [m.ort[0] - b.ort[0], m.ort[1] - b.ort[1]];
            let p = [d[0] * c - d[1] * s, d[0] * s + d[1] * c];
            println!(
                "{:?} {:?} {:?} liegt {:?} steht [{:.2}, {:.2}] blickt {:.0} Grad, da {}",
                b.art,
                g,
                m.fuhre,
                b.baustapel(*g),
                p[0],
                p[1],
                ((m.blick - b.dreh).to_degrees() + 540.).rem_euclid(360.) - 180.,
                b.lager[*g]
            );
            n += 1;
        }
        if n > 25 {
            break;
        }
    }
}
