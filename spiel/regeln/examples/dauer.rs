//! cargo run --release --example dauer -- [years] [valleys] [first seed]
//! Years played by the careful stand-in with an eye on what must never be: who gets stuck, what crashes, and what grows without end.
//! One line a valley, below it every kind of find with its first case, and the save at the end of each year with its longest parts.
//! FADEN=n threads (4), STAND=folder: the save of the moment somebody is first seen not getting on
#[path = "../tests/hilfe/griffe.rs"]
#[allow(dead_code)]
mod griffe;
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "../tests/hilfe/waechter.rs"]
#[allow(dead_code)]
mod waechter;
use regeln::*;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, atomic::AtomicU64, atomic::Ordering::Relaxed};

const JAHR: u32 = 4 * JAHRESZEIT;
type Teile = BTreeMap<String, usize>;

#[derive(Default)]
struct Lauf {
    saat: u64,
    /// The village at the end of each year: people, houses, and the save by its parts in bytes.
    jahre: Vec<(usize, usize, Teile)>,
    /// By kind: how many people or things, and the first of them.
    funde: BTreeMap<String, (Vec<String>, String)>,
    schritte: u64,
    sturz: Option<String>,
}
fn teile(w: &Welt) -> Teile {
    let serde_json::Value::Object(alles) = serde_json::to_value(w).unwrap() else { unreachable!() };
    alles.into_iter().map(|(k, v)| (k, v.to_string().len())).collect()
}
fn lauf(l: &mut Lauf, jahre: u32) {
    let mut w = Welt::neu(l.saat);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let mut wache = waechter::Waechter::neu(&w);
    for jahr in 1..=jahre {
        while w.tag() < jahr * JAHR {
            w.schritt();
            l.schritte += 1;
            for (art, text) in wache.schritt(&w) {
                // Not by the seconds some of them begin with.
                let wer: String = text.split_once(" s: ").map_or(&*text, |t| t.1).split(' ').take(2).collect::<Vec<_>>().join(" ");
                let f = l.funde.entry(art.clone()).or_insert_with(|| (vec![], format!("Schritt {} Tag {} {:.1} Uhr: {text}", l.schritte, w.tag(), w.stunde())));
                if f.0.is_empty()
                    && let Ok(d) = std::env::var("STAND")
                {
                    std::fs::write(format!("{d}/{}-{}.json", l.saat, art.replace(' ', "_")), w.speichern()).unwrap();
                }
                if !f.0.contains(&wer) {
                    f.0.push(wer);
                }
            }
            if (w.zeit * 10.).round() as u64 % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
                wache.befohlen(&w);
            }
        }
        l.jahre.push((w.dorf().count(), w.bauten.len(), teile(&w)));
        // What was saved can be loaded, and is the same village.
        let da = Welt::laden(&w.speichern()).unwrap();
        assert_eq!((da.leute.len(), da.bauten.len(), da.taler), (w.leute.len(), w.bauten.len(), w.taler));
    }
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (jahre, n, ab) = (zahl(1, 3) as u32, zahl(2, 12), zahl(3, 1));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let (k, alle) = (AtomicU64::new(ab), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..faeden {
            s.spawn(|| {
                loop {
                    let saat = k.fetch_add(1, Relaxed);
                    if saat >= ab + n {
                        break;
                    }
                    let mut l = Lauf { saat, ..Default::default() };
                    if let Err(e) = catch_unwind(AssertUnwindSafe(|| lauf(&mut l, jahre))) {
                        l.sturz = Some(e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default());
                    }
                    alle.lock().unwrap().push(l);
                }
            });
        }
    });
    let mut alle = alle.into_inner().unwrap();
    alle.sort_by_key(|l| l.saat);
    let mut funde: BTreeMap<&str, (usize, usize, String)> = BTreeMap::new();
    for l in &alle {
        let kb = |t: &Teile| t.values().sum::<usize>() / 1024;
        println!(
            "Saat {:>4} {:>8} Schritte | Leute, Bauten, KB: {} | {} {}",
            l.saat,
            l.schritte,
            l.jahre.iter().map(|j| format!("{} {} {}", j.0, j.1, kb(&j.2))).collect::<Vec<_>>().join(", "),
            l.funde.iter().map(|(a, f)| format!("{a} {}", f.0.len())).collect::<Vec<_>>().join(", "),
            l.sturz.as_ref().map_or(String::new(), |t| format!("ABSTURZ {t}")),
        );
        for (a, (wer, text)) in &l.funde {
            let f = funde.entry(a).or_insert((0, 0, format!("Saat {} {text}", l.saat)));
            (f.0, f.1) = (f.0 + 1, f.1 + wer.len());
        }
    }
    println!("\nFunde: Täler, Fälle, der erste");
    funde.iter().for_each(|(a, (t, f, text))| println!("  {a}: {t} {f} {text}"));
    println!("\nKB je Dorf am Jahresende, die größten Teile");
    let namen: Teile = alle.iter().filter_map(|l| l.jahre.last()).flat_map(|j| j.2.clone()).fold(Teile::new(), |mut m, (k, v)| (*m.entry(k).or_default() += v, m).1);
    let mut namen: Vec<_> = namen.into_iter().collect();
    namen.sort_by_key(|n| std::cmp::Reverse(n.1));
    for (name, _) in namen.iter().take(25) {
        let mittel = |j: usize| {
            let v: Vec<usize> = alle.iter().filter_map(|l| l.jahre.get(j)).map(|x| x.2.get(name).copied().unwrap_or(0)).collect();
            format!("{:>8.1}", v.iter().sum::<usize>() as f32 / v.len().max(1) as f32 / 1024.)
        };
        println!("  {name:14}{}", (0..jahre as usize).map(mittel).collect::<String>());
    }
    println!(
        "\n{} Täler zu {jahre} Jahren, {} Schritte, {} Abstürze, {} Täler ohne Fund",
        alle.len(),
        alle.iter().map(|l| l.schritte).sum::<u64>(),
        alle.iter().filter(|l| l.sturz.is_some()).count(),
        alle.iter().filter(|l| l.sturz.is_none() && l.funde.is_empty()).count()
    );
}
