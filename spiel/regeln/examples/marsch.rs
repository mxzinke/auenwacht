//! What a raid across a whole land is like: how far, how long, what happens on the way: cargo run --profile proben -p regeln --example marsch [lands]
use regeln::herrschaft::rotte::{Rottenbefehl, Stand, Truppenart};
use regeln::herrschaft::zug::*;
use regeln::*;
use std::time::Instant;

fn land(saat: u64) {
    let mut w = Welt::gross(saat);
    w.ohne_vorfaelle = true;
    let a = Instant::now();
    w.sitze_beziehen(false);
    println!("\nSaat {saat}: {} Herren, bezogen in {:.0} ms", w.herrschaften.liste.len(), a.elapsed().as_secs_f32() * 1000.);
    let burg = w.bauten[0].id;
    (0..6).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, 12);
    w.buch.rein[Ware::Waffen as usize] += 12;
    while w.stunde() < 7. {
        w.schritt();
    }
    let wege: Vec<f32> = w.herrschaften.liste.iter().map(|h| w.weg_zu(h.nr).map_or(f32::MAX, |p| p.windows(2).map(|w| abstand(w[0], w[1])).sum())).collect();
    for (h, weg) in w.herrschaften.liste.iter().zip(&wege) {
        let b: Vec<&Bau> = h.dorf.bauten.iter().filter(|b| b.wehr.is_none()).collect();
        let fern = b.iter().skip(1).map(|b| abstand(b.ort, h.platz.mitte())).fold(0., f32::max);
        println!(
            "  {:<14} Weg {weg:>4.0} m, Burg {:>3.0} m vom Platz und {:>4.1} m darüber, {} Bauten bis {fern:.0} m, {} fehlen",
            h.name,
            abstand(h.platz.ort, h.platz.mitte()),
            w.land.y(h.platz.ort) - w.land.y(h.platz.mitte()),
            b.len(),
            h.buch.haeuser as usize + 3 + (h.buch.einwohner > 26.) as usize + (h.buch.einwohner > 30.) as usize + 1 + (h.buch.einwohner / 30.) as usize - b.len()
        );
    }
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl: 6, zwang: u8::MAX })).unwrap();
    let r = w.unsere_rotten().last().unwrap().id;
    let t = (0..6000).find(|_| {
        w.schritt();
        w.rotte(r).unwrap().stand == Stand::Bereit
    });
    let nr = (0..wege.len()).min_by(|&a, &b| wege[a].total_cmp(&wege[b])).unwrap();
    let ziel = w.herrschaften.liste[nr].dorf.bauten.iter().find(|b| b.art == Art::Bauernhof).unwrap().id;
    let plan = Raubplan { rotten: vec![r], ziel, tageszeit: Tageszeit::Mittag, wunsch: Beutewunsch::Vieh, brand: false };
    let a = Instant::now();
    let rat = w.raubrat(&plan).unwrap();
    println!("  Rotte steht nach {:.0} s, Rat in {:.1} ms: hin {:.0} s, heim {:.0} s", t.unwrap_or(0) as f32 * SCHRITT, a.elapsed().as_secs_f32() * 1000., rat.hin, rat.heim);
    w.befehl(Befehl::Raubzug(plan)).unwrap();
    let (mut stand, mut seit, mut lang) = (Zugstand::Ruestet, 0, 0f32);
    for t in 0..30000 {
        let a = Instant::now();
        w.schritt();
        lang = lang.max(a.elapsed().as_secs_f32() * 1000.);
        let z = w.herrschaften.zuege.last().unwrap();
        if z.gesehen.is_some() && z.wort.is_none() {
            println!("  Hirte nach {:.0} s", (t - seit) as f32 * SCHRITT);
            let id = z.id;
            w.befehl(Befehl::Zugwort(id, Zugwort::Verstecken)).unwrap();
            continue;
        }
        if z.stand != stand {
            println!("  {stand:?} {:.0} s, danach {:?} um {:.1} Uhr{}", (t - seit) as f32 * SCHRITT, z.stand, w.stunde(), if z.bemerkt { ", bemerkt" } else { "" });
            (stand, seit) = (z.stand, t);
            let id = z.id;
            if stand == Zugstand::InSicht {
                w.befehl(Befehl::Zugwort(id, Zugwort::Weiter)).unwrap();
            }
        }
        if stand == Zugstand::Daheim {
            println!("  {:?}, {} Tiere, längster Schritt {lang:.1} ms", w.herrschaften.zuege.last().unwrap().ausgang, w.herrschaften.zuege.last().unwrap().tiere.len());
            return;
        }
    }
    println!("  hängt in {stand:?}");
}
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(4);
    (5001..5001 + n).for_each(land);
}
