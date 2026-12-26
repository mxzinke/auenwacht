//! What a raid costs, by how the village is protected.
//! cargo run --profile proben --example schutz -- SAVE.json|DAY[:SEED] [NIGHTS] [HEADS]      a day: the stand-in player builds the village first, without a wall
//! NUR=WORD tries only the levels with that word.
use regeln::leute::Rolle;
use regeln::truppe::Vorsorge;
use regeln::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq)]
enum Wie {
    Jung,
    Nichts,
    Vor(Vorsorge),
    Mauer,
    Wachen(u16),
    Beides,
    Hinterher(u16, bool),
}
use Wie::*;
#[path = "../tests/hilfe/spieler.rs"]
mod spieler;
fn dorf(wort: &str) -> String {
    let (tag, saat) = wort.split_once(':').unwrap_or((wort, "2"));
    let Ok(tag) = tag.parse::<u32>() else { return std::fs::read_to_string(wort).unwrap() };
    let mut w = Welt::neu(saat.parse().unwrap());
    let mut s = spieler::Suche::default();
    (s.mauern, s.tuechtig) = (0, true);
    while w.tag() < tag {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 200 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w.speichern()
}
#[derive(Default, Clone)]
struct Preis {
    lasten: f32,
    stueck: f32,
    wert: f32,
    taler: f32,
    wund: f32,
    tot: f32,
    brand: f32,
    steht: f32,
    raeuber: f32,
    dauer: f32,
    zurueck: f32,
}
fn turm(w: &mut Welt, n: usize, waffen: u16) {
    let t = (0..2500)
        .map(|k| (8. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
        .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 3.)))
        .unwrap();
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().lager[Ware::Waffen] = waffen;
    w.buch.rein[Ware::Waffen as usize] += waffen as i64;
    let ids: Vec<u32> = w.dorf().filter(|m| m.id != 0 && m.tauglich()).map(|m| m.id).take(n).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
}
fn spiele(text: &str, wie: Wie, saat: u64, koepfe: u16) -> Preis {
    let mut w = Welt::laden(text).unwrap();
    w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
    (0..8).for_each(|_| _ = w.zufall.zahl());
    w.ohne_vorfaelle = true;
    w.banden.retain(|b| b.lager.is_some());
    // Nobody is on guard except whom this level puts there.
    let tuerme: Vec<u32> = w.bauten.iter().filter(|b| b.art == Art::Wachturm).map(|b| b.id).collect();
    w.leute.iter_mut().filter(|m| m.arbeit.is_some_and(|a| tuerme.contains(&a))).for_each(|m| m.arbeit = None);
    w.bauten.iter_mut().filter(|b| b.art == Art::Wachturm).for_each(|b| b.betrieb = bauen::Betrieb::Steht);
    w.taler = 200;
    w.leute.iter_mut().for_each(|m| {
        if matches!(m.rolle, Rolle::Raeuber(_)) {
            m.fort = true
        }
    });
    while !(12. ..12.5).contains(&w.stunde()) {
        w.schritt();
        w.vorhaben = None;
    }
    if matches!(wie, Mauer | Beides) && !w.ring.zu {
        w.wehr_frei = true;
        if let Some(p) = w.ring_vorschlag() {
            w.zug_hin(&p, true, 0);
        }
        w.schritt();
    }
    match wie {
        Wachen(n) => {
            if n == 0 {
                for i in 0..w.bauten.len() {
                    let k = std::mem::take(&mut w.bauten[i].lager[Ware::Waffen]);
                    w.buch.raus[Ware::Waffen as usize] += k as i64;
                }
            }
            turm(&mut w, 4, n)
        }
        Beides => turm(&mut w, 4, 4),
        _ => {}
    }
    w.geschichte.ueberfaelle = if wie == Jung { 0 } else { 3 };
    while w.stunde() < 17.9 {
        w.schritt();
    }
    let start = w.versteck();
    w.vorhaben = Some(nacht::Vorhaben { start, koepfe, frueh: false });
    while w.stunde() < 18.2 {
        w.schritt();
    }
    if let Vor(v) = wie {
        w.befehl(Befehl::Vorsorge(v)).unwrap();
    }
    while w.vorhaben.is_some() {
        w.schritt();
    }
    let id = w.banden.last().unwrap().id;
    let taler = w.taler;
    let tote = w.geschichte.tote;
    let mut p = Preis::default();
    let (mut erst, mut letzt) = (f64::NAN, 0.);
    let mut wund = std::collections::HashSet::new();
    let mut gebrannt = std::collections::HashSet::new();
    let mut raeuber = 0;
    let mut gesandt = false;
    let bis = w.zeit + 0.95 * TAG as f64;
    while w.zeit < bis {
        w.schritt();
        if w.leute.iter().any(|m| m.gegner.is_some()) {
            if erst.is_nan() {
                erst = w.zeit;
            }
            letzt = w.zeit;
        }
        wund.extend(w.dorf().filter(|m| m.wund > 0).map(|m| m.id));
        gebrannt.extend(w.bauten.iter().filter(|b| !b.heil()).map(|b| b.id));
        raeuber = raeuber.max(w.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot.is_some()).count());
        let Some(b) = w.banden.iter().find(|b| b.id == id).cloned() else { break };
        p.steht = p.steht.max((b.gestoert.len() + b.brand.len()) as f32);
        if b.hort.summe() > 0 || b.truhe > 0 {
            p.lasten = p.lasten.max(b.beute as f32);
            p.stueck = p.stueck.max(b.hort.summe() as f32);
            p.wert = p.wert.max(b.hort.paare().map(|(x, n)| x.wert() * n as i32).sum::<i32>() as f32);
            p.taler = p.taler.max(b.truhe as f32);
        }
        if let Hinterher(n, gabeln) = wie {
            if b.gemeldet && !gesandt {
                // Only now, so that the night is the same with all of them.
                if n > 0 {
                    turm(&mut w, 4, n);
                }
                (erst, wund) = (f64::NAN, Default::default());
                gesandt = w.befehl(Befehl::Nachsetzen(id, gabeln)).is_ok();
            }
        } else if b.gemeldet {
            break;
        }
    }
    p.zurueck = w.meldungen.iter().any(|m| matches!(m.was, welt::Was::Zurueck(..))) as u8 as f32;
    p.taler = p.taler.max((taler - w.taler) as f32 * (p.zurueck == 0.) as u8 as f32);
    (p.wund, p.brand, p.raeuber) = (wund.len() as f32, gebrannt.len() as f32, raeuber as f32);
    p.tot = (w.geschichte.tote - tote) as f32;
    p.dauer = if erst.is_nan() { 0. } else { (letzt - erst) as f32 };
    w.bilanz().unwrap_or_else(|e| println!("BILANZ {e}"));
    p
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = dorf(&a[1]);
    let n: u64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(12);
    let koepfe: u16 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(8);
    let w = Welt::laden(&text).unwrap();
    println!("Tag {}, {} Leute, 200 Taler, {koepfe} Räuber, je {n} Nächte (Mittelwerte)", w.tag(), w.dorf().count());
    println!(
        "{:<34} {:>6} {:>6} {:>6} {:>6} {:>6} {:>5} {:>6} {:>6} {:>7} {:>6} {:>7}",
        "Schutz", "Lasten", "Stück", "Wert", "Taler", "wund", "tot", "Brand", "steht", "R. tot", "Kampf", "zurück"
    );
    let alle = [
        ("erstes Mal, junges Dorf", Jung),
        ("nichts", Nichts),
        ("Mistgabeln", Vor(Vorsorge::Mistgabeln)),
        ("Ware in die Burg", Vor(Vorsorge::Burg)),
        ("Topfdeckel", Vor(Vorsorge::Topfdeckel)),
        ("Palisade, keine Wache", Mauer),
        ("4 Wachen ohne Waffen", Wachen(0)),
        ("4 Wachen, Speere", Wachen(4)),
        ("4 Wachen, Speere, Rüstung", Wachen(8)),
        ("Palisade, 4 Wachen, Speere", Beides),
        ("nichts, morgens sechs Gabeln", Hinterher(0, true)),
        ("nichts, morgens 4 Speere", Hinterher(4, false)),
        ("nichts, morgens Speere + Gabeln", Hinterher(4, true)),
    ];
    let nur = std::env::var("NUR").ok();
    let alle: Vec<_> = alle.into_iter().filter(|x| nur.as_ref().is_none_or(|n| x.0.contains(n.as_str()))).collect();
    let naechste = AtomicUsize::new(0);
    let kerne = std::thread::available_parallelism().map_or(4, |k| k.get());
    let mut fertig: Vec<(usize, Preis)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..kerne)
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(1, Relaxed);
                        if k >= alle.len() * n as usize {
                            return v;
                        }
                        v.push((k / n as usize, spiele(&text, alle[k / n as usize].1, k as u64 % n, koepfe)));
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    fertig.sort_by_key(|x| x.0);
    for (i, (name, _)) in alle.iter().enumerate() {
        let v: Vec<&Preis> = fertig.iter().filter(|x| x.0 == i).map(|x| &x.1).collect();
        let m = |f: fn(&Preis) -> f32| v.iter().map(|p| f(p)).sum::<f32>() / v.len() as f32;
        println!(
            "{name:<34} {:>6.1} {:>6.1} {:>6.0} {:>6.0} {:>6.1} {:>5.1} {:>6.1} {:>6.1} {:>7.1} {:>5.0}s {:>6.0}%",
            m(|p| p.lasten),
            m(|p| p.stueck),
            m(|p| p.wert),
            m(|p| p.taler),
            m(|p| p.wund),
            m(|p| p.tot),
            m(|p| p.brand),
            m(|p| p.steht),
            m(|p| p.raeuber),
            m(|p| p.dauer),
            m(|p| p.zurueck) * 100.
        );
    }
}
