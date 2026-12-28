//! cargo run --profile proben --example winterprobe -- [seeds] [first] [years]
//! Three lords through the first winters: one who looks ahead and sees to everything, one who does so by halves, one who only builds.
//! What the village has when winter comes, and what it costs.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::{Tod, Was};
use regeln::*;
use spieler::winter::Wirt;

fn lauf(saat: u64, wirt: Wirt, jahre: u32) -> Vec<String> {
    let mut w = Welt::neu(saat);
    let mut s = wirt.suche();
    let mut aus = vec![];
    let (mut gelesen, mut h) = (0, 99);
    let (mut tote, mut weg, mut kalt, mut hunger, mut krank, mut anfang, mut lagen, mut gewaehlt) = ([0; 3], 0, 0, 0, 0, String::new(), 0, 0);
    let mut bekannt = vec![];
    while w.jahr() < jahre || w.im_jahr() < 2 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
            gewaehlt += spieler::winter::wirtschafte(&mut w, wirt);
        }
        for o in w.winterlagen() {
            if !bekannt.contains(&o.id) {
                bekannt.push(o.id);
                lagen += 1;
                if std::env::var_os("LAGEN").is_some() {
                    println!("{saat} {wirt:?} {} {:.0} Uhr {:?}", w.datum(), w.stunde(), o.lage);
                }
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match m.was {
                Was::Tot(_, Tod::Kaelte) => tote[0] += 1,
                Was::Tot(_, Tod::Hunger) => tote[1] += 1,
                Was::Tot(..) => tote[2] += 1,
                Was::Wegzug(_) => weg += 1,
                Was::Krank(_) => krank += 1,
                _ => {}
            }
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            kalt += w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
            hunger += w.haushalte.iter().filter(|h| h.hunger >= 1.).count();
            if h == 6 && w.im_jahr() == kalender::WINTER {
                let a = w.winteraussicht();
                anfang = format!("{} Leute, Essen {:.1} d, Holz {:.1} d", w.einwohner(), a.essen, a.holz);
                (tote, weg, kalt, hunger, krank, lagen, gewaehlt) = ([0; 3], 0, 0, 0, 0, 0, 0);
            }
            if h == 6 && w.im_jahr() == 1 && w.jahr() > 0 {
                aus.push(format!(
                    "Saat {saat:2} {wirt:?} Jahr {}{}: {anfang} | kalt {kalt} h, Hunger {hunger} h, krank {krank}, erfroren {}, verhungert {}, sonst {}, fort {weg} | {} Leute, {:?}, Laune {:.2} | Anlässe {lagen}, entschieden {gewaehlt}",
                    w.jahr(),
                    if w.jahrbuch.gelesen.as_ref().is_some_and(|s| s.streng) { " streng" } else { "" },
                    tote[0],
                    tote[1],
                    tote[2],
                    w.einwohner(),
                    w.rang,
                    w.frohe(),
                ));
            }
        }
    }
    w.bilanz().unwrap();
    aus
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, ab, jahre) = (zahl(1, 4), zahl(2, 0), zahl(3, 1) as u32);
    let faelle: Vec<_> = Wirt::ALLE.into_iter().flat_map(|a| (ab..ab + n).map(move |s| (a, s))).collect();
    let k = std::sync::atomic::AtomicUsize::new(0);
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(8);
    std::thread::scope(|t| {
        for _ in 0..faeden {
            t.spawn(|| {
                while let Some(&(a, s)) = faelle.get(k.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    lauf(s, a, jahre).into_iter().for_each(|z| println!("{z}"));
                }
            });
        }
    });
}
