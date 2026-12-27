//! How often ox, wagon and cart stand in a fence, a wall or a house: gespann SAVE.json DAYS
//! Prints the places, so that one can go and look.
use regeln::leute::Fuhre;
use regeln::*;
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    let ab = w.zeit;
    let bis = w.zeit + a[2].parse::<f64>().unwrap() * TAG as f64;
    let mut orte: BTreeMap<(String, [i32; 2]), (u32, f32, f64, String)> = BTreeMap::new();
    let (mut zaehlt, mut faehrt) = (BTreeMap::<String, u32>::new(), 0u32);
    while w.zeit < bis {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 5 > 0 {
            continue;
        }
        for m in w.leute.iter().filter(|m| m.fuhre != Fuhre::Hand && !m.fort) {
            faehrt += 1;
            // LINIE="ID FROM TO": where leader, ox and wagon are, every half second.
            let linie = std::env::var("LINIE").unwrap_or_default();
            let l: Vec<f64> = linie.split(' ').filter_map(|x| x.parse().ok()).collect();
            if let ([id, von, bis], Some([o, z])) = (&l[..], m.zug)
                && *id == m.id as f64
                && (*von..*bis).contains(&(w.zeit - ab))
            {
                println!("{:.1} s: {:?} {:.1?} ox {o:.1?} wagon {z:.1?}, {:.1} m apart, rope {:.1} m", w.zeit - ab, m.haltung, m.ort, abstand(o, z), abstand(o, m.ort));
            }
            // The ox turned back into its own wagon.
            if let Some([o, z]) = m.zug.filter(|z| m.fuhre == Fuhre::Ochse && !m.lose && abstand(z[0], z[1]) < 1.6) {
                *zaehlt.entry("Ochse im eigenen Wagen".into()).or_default() += 1;
                let e = orte.entry(("Ochse im eigenen Wagen".into(), [o[0] as i32 / 3 * 3, o[1] as i32 / 3 * 3])).or_insert((0, 0., w.zeit, String::new()));
                (e.0, e.1, e.3) = (e.0 + 1, e.1.max(2.2 - abstand(o, z)), format!("{} {:.1?} {:?} {:?} {:.1?}", m.id, m.ort, m.haltung, m.plan.front(), m.zug));
            }
            // NAH=1: when is a team beside a field, to go and look.
            if std::env::var_os("NAH").is_some()
                && m.fuhre == Fuhre::Ochse
                && m.tempo > 0.
                && let Some([_, z]) = m.zug
                && let Some(b) = w.bauten.iter().find(|b| matches!(b.art, Art::Acker | Art::Weide) && b.drin(z, 2.))
            {
                println!("nach {:.0} s, {:.2} Uhr: {} am {} {} {z:.1?}", w.zeit - ab, w.stunde(), m.id, b.art.name(), b.id);
            }
            if let Some((was, o, tief)) = w.gespann_steckt(m) {
                // WER=ID: the story of one of them.
                if std::env::var("WER").is_ok_and(|x| x == m.id.to_string()) {
                    println!(
                        "{:.1} s {was} {tief:.2} bei {o:.1?}: {:.1?} Blick {:.2} {:?} {:?} {:.1?}",
                        w.zeit - ab,
                        m.ort,
                        m.blick,
                        m.haltung,
                        m.plan.iter().take(4).collect::<Vec<_>>(),
                        m.zug
                    );
                }
                let k = format!("{:?} in {was}", m.fuhre);
                *zaehlt.entry(k.clone()).or_default() += 1;
                let e = orte.entry((k, [o[0] as i32 / 3 * 3, o[1] as i32 / 3 * 3])).or_insert((0, 0., w.zeit, String::new()));
                if tief > e.1 {
                    e.3 = format!("{} {:.1?} {:?} {:?} {:.1?}", m.id, m.ort, m.haltung, m.plan.front(), m.zug);
                }
                (e.0, e.1) = (e.0 + 1, e.1.max(tief));
            }
        }
    }
    println!("{faehrt} halbe Sekunden unterwegs: {zaehlt:?}");
    let mut v: Vec<_> = orte.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    for (k, (n, tief, wann, wer)) in v.into_iter().take(14) {
        println!("{n:>4} mal, {tief:.2} m tief, {k:?} zuerst nach {:.0} s {wer}", wann - ab);
    }
}
