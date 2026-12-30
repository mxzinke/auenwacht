//! Six years with somebody who does what Wendelin says: people, coins and rank at the end of every year.
//! ZAHL valleys from VON on, TAGE days. A measurement, so it only runs when asked for.
use crate::folgsam;
use regeln::kalender::{JAHR, im_jahr};
use regeln::{Befehl, TAG, Welt, welt::Was, wunsch::Rang};

#[derive(Clone, Copy)]
struct Stand {
    leute: usize,
    taler: i32,
    /// The fullest evening of the year.
    voll: i32,
    /// Evenings with less than ten coins.
    klamm: u32,
    rang: Rang,
    tot: u32,
    weg: u32,
    hunger: bool,
}
/// Yes, no or wait, by the day: not every question gets the best answer.
pub fn antworte(w: &mut Welt) {
    if w.vorfall_offen().is_some() {
        let k = (w.tag() % 3) as u8;
        let _ = [k, 0, 1].into_iter().any(|k| w.befehl(Befehl::Entscheide(k)).is_ok());
    }
}
fn spiele(saat: u64, tage: u32) -> Vec<Stand> {
    crate::platzsuche::sofort(true);
    let mut w = Welt::neu(saat);
    let (mut v, mut gelesen) = (vec![], 0);
    let mut s = Stand { leute: 0, taler: 0, voll: 0, klamm: 0, rang: w.rang, tot: 0, weg: 0, hunger: false };
    let mut abend = w.tag();
    folgsam::tage(&mut w, tage, false, 45., &mut |_| (), &mut |w| {
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            s.tot += matches!(m.was, Was::Tot(..)) as u32;
            s.weg += matches!(m.was, Was::Wegzug(_)) as u32;
        }
        if w.takt % 200 == 0 {
            antworte(w);
            s.hunger |= w.haushalte.iter().any(|h| h.hunger() >= 1.);
        }
        if w.stunde() >= 21. && abend == w.tag() {
            abend += 1;
            s.voll = s.voll.max(w.taler);
            s.klamm += (w.taler < 10) as u32;
            if im_jahr(abend) == 0 {
                (s.leute, s.taler, s.rang) = (w.einwohner(), w.taler, w.rang);
                v.push(s);
                s = Stand { voll: 0, klamm: 0, tot: 0, weg: 0, hunger: false, ..s };
            }
        }
    });
    debug_assert!(w.zeit >= tage as f64 * TAG as f64);
    v
}
#[test]
#[ignore = "a measurement, not a test"]
fn sechs_jahre_mit_dem_vogt() {
    let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (n, von, tage) = (zahl("ZAHL", 24), zahl("VON", 0), zahl("TAGE", 6 * JAHR as u64) as u32);
    let naechste = std::sync::atomic::AtomicU64::new(von);
    let mut alle: Vec<(u64, Vec<Stand>)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..zahl("FADEN", 14))
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= von + n {
                            return v;
                        }
                        v.push((k, spiele(k, tage)));
                        eprintln!("Saat {k} fertig");
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|x| x.0);
    for (saat, v) in &alle {
        println!(
            "{saat:>3} {}",
            v.iter()
                .map(|s| format!(
                    "{:?} {} L {} T (voll {}, klamm {}, tot {}, weg {}{})",
                    s.rang,
                    s.leute,
                    s.taler,
                    s.voll,
                    s.klamm,
                    s.tot,
                    s.weg,
                    if s.hunger { ", Hunger" } else { "" }
                ))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    println!("Jahr | Leute 10/50/90 % | Taler 10/50/90 % | vollster Abend 50/90 % | klamme Abende | tot | weg | Hunger | Ränge");
    for j in 0..(tage / JAHR) as usize {
        let v: Vec<Stand> = alle.iter().filter_map(|a| a.1.get(j).copied()).collect();
        let q = |f: &dyn Fn(&Stand) -> i64| {
            let mut x: Vec<i64> = v.iter().map(f).collect();
            x.sort_unstable();
            [x[x.len() / 10], x[x.len() / 2], x[x.len() * 9 / 10]]
        };
        let summe = |f: &dyn Fn(&Stand) -> u32| v.iter().map(f).sum::<u32>();
        let mut rang: Vec<_> = v.iter().map(|s| s.rang).collect();
        rang.sort();
        let voll = q(&|s| s.voll as i64);
        let mut namen: Vec<(Rang, usize)> = vec![];
        for r in rang {
            match namen.last_mut().filter(|n| n.0 == r) {
                Some(n) => n.1 += 1,
                None => namen.push((r, 1)),
            }
        }
        println!(
            "{} | {:?} | {:?} | {} {} | {:.1} | {} | {} | {} | {:?}",
            j + 1,
            q(&|s| s.leute as i64),
            q(&|s| s.taler as i64),
            voll[1],
            voll[2],
            summe(&|s| s.klamm) as f32 / v.len() as f32,
            summe(&|s| s.tot),
            summe(&|s| s.weg),
            summe(&|s| s.hunger as u32),
            namen
        );
    }
}
