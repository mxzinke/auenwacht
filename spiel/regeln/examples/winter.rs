//! cargo run --release --example winter -- [seeds] [first]
//! The first winter five times over: no woodcutter at all, one and deaf ears, one woodcutter and
//! Wendelin's warning, two of them and the warning, and the usual stand-in.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::{Tod, Was};
use regeln::*;

/// Day of the first warning, households that froze at once, hours of frost of all of them, dead of cold, gone, left over.
fn winter(saat: u64, hacker: Option<(usize, bool)>) -> (Option<f32>, usize, usize, usize, usize, usize) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.hacker = hacker;
    let (mut warnung, mut frost, mut stunden, mut tot, mut weg, mut h, mut gelesen) = (None, 0, 0, 0, 0, 99, 0);
    while w.tag() < 17 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match m.was {
                Was::Tot(_, Tod::Kaelte) => tot += 1,
                Was::Wegzug(_) => weg += 1,
                _ => {}
            }
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            let n = w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
            frost = frost.max(n);
            stunden += n;
            if warnung.is_none() && w.vorsorge().is_some() {
                warnung = Some(w.tag() as f32 + w.stunde() / 24.);
            }
            if std::env::var_os("STUNDEN").is_some() && h == 12 && w.tag() > 4 {
                let huetten: Vec<_> = w.bauten.iter().filter(|b| b.art == Art::Holzfaeller && b.fertig()).map(|b| w.haende(b.id)).collect();
                println!(
                    "{saat} {hacker:?} Tag {} fehlt {} Rat {:?} Hütten {huetten:?} Holz {} Stämme {} Haushalte {}",
                    w.tag(),
                    w.holz_fehlt(),
                    w.vorsorge(),
                    w.alles()[Ware::Brennholz as usize],
                    w.bestand(Ware::Stamm),
                    w.haushalte.len()
                );
            }
        }
    }
    (warnung, frost, stunden, tot, weg, w.dorf().count())
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, ab) = (zahl(1, 6), zahl(2, 0));
    let arten = [("gar kein Hacker", Some((0, false))), ("taub", Some((1, false))), ("ein Hacker, hört zu", Some((1, true))), ("zwei, hört zu", Some((2, true))), ("üblich", None)];
    let faelle: Vec<_> = (0..arten.len()).flat_map(|a| (ab..ab + n).map(move |s| (a, s))).collect();
    let k = std::sync::atomic::AtomicUsize::new(0);
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(6);
    let mut alle: Vec<_> = std::thread::scope(|sc| {
        let h: Vec<_> = (0..faeden)
            .map(|_| {
                sc.spawn(|| {
                    let mut v = vec![];
                    while let Some(&(a, s)) = faelle.get(k.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        v.push((a, s, winter(s, arten[a].1)));
                    }
                    v
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|x| (x.0, x.1));
    for (a, (name, _)) in arten.iter().enumerate() {
        let v: Vec<_> = alle.iter().filter(|x| x.0 == a).collect();
        println!(
            "{name}: Frost in {} von {n}, Tote {}, weggezogen {}",
            v.iter().filter(|x| x.2.1 > 0).count(),
            v.iter().map(|x| x.2.3).sum::<usize>(),
            v.iter().map(|x| x.2.4).sum::<usize>()
        );
        for (_, s, (warnung, frost, stunden, tot, weg, leute)) in v {
            println!(
                "  Saat {s:>2}: Warnung Tag {}, Frost {frost} Haushalte, {stunden} Stunden, tot {tot}, weg {weg}, Leute {leute}",
                warnung.map_or("nie".into(), |t| format!("{:.1}", t + 1.))
            );
        }
    }
}
