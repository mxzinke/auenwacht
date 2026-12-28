//! cargo run --profile schnell -p regeln --example grossdorf -- IN.json OUT.json [people]
//! IN: a small village, in the wide land for instance. Grown at one stroke to so many people with houses, farms and workshops around the
//! middle, for measuring what a picture of it costs. It lives a day before it is written down.
use regeln::{Art::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let soll: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(250);
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().filter(|g| abstand(g.mitte, [0.; 2]) < 170.).for_each(|g| g.eigen = true);
    // Every fourth house is no home.
    let sonst = [Bauernhof, Acker, Acker, Weide, Schmiede, Backstube, Taverne, Muehle, Marktplatz, Ochsenstall];
    let (mut k, mut n, mut stelle) = (0, 0, 0f32);
    while w.leute.len() < soll && k < 60_000 {
        k += 1;
        stelle += 0.13;
        let (r, wi) = (14. + stelle.sqrt() * 1.6, stelle.sqrt() * 9.);
        let o = [r * wi.sin(), r * wi.cos()];
        let art = if n % 4 == 3 { sonst[(n / 4) % sonst.len()] } else { Wohnhaus };
        let dreh = (-o[0]).atan2(-o[1]);
        if r > 165. {
            break;
        }
        if w.bauten.iter().any(|b| abstand(b.ort, o) < (b.art.plan().mass[1] + art.plan().mass[1]) / 2. + 0.8) || w.pruefe(art, o, dreh).is_err() {
            // What does not fit anywhere holds nobody up.
            if k % 4000 == 0 {
                n += 1;
            }
            continue;
        }
        let id = w.stelle_hin(art, o, dreh);
        n += 1;
        if art == Wohnhaus || art == Bauernhof {
            w.familie_hin(5, id);
        }
    }
    let ende = w.zeit + TAG as f64;
    while w.zeit < ende {
        w.schritt();
    }
    println!("{} Leute, {} Häuser, {} Herrschaften, {k} Versuche", w.leute.len(), w.bauten.len(), w.herrschaften.liste.len());
    std::fs::write(&a[1], w.speichern()).unwrap();
}
