//! cargo run --release --example fang -- [days] [seeds] [first seed]
//! What the stages bring in by season, and how the winters end: the scale for everything that changes fishing.
//! Each line: fish per fisher and day in spring, summer, autumn, winter; then hungry households at worst, dead, gone, people.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    welt::{Tod, Was},
    *,
};
#[derive(Default, Clone)]
struct Lauf {
    saat: u64,
    fang: [f64; 4],
    tage: [f64; 4],
    hunger: usize,
    hungertage: usize,
    tot: [usize; 3],
    weg: usize,
    leute: usize,
}
fn spiele(saat: u64, tage: u32) -> Lauf {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let mut l = Lauf { saat, ..Default::default() };
    let (mut gelesen, mut h, mut fisch) = (0, 99, w.geschichte.gemacht[Ware::Fisch as usize]);
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            if std::env::var_os("TAGEBUCH").is_some() && matches!(m.was, Was::Tot(..)) {
                println!("Tag {:.2} Eis {:.0}: {:?} {:?}, auf dem Eis {}", w.zeit / TAG as f64, w.eis.dick, m.was, m.ort, w.leute.iter().filter(|m| w.auf_dem_eis(m)).count());
            }
            match m.was {
                Was::Tot(_, t) => l.tot[t as usize] += 1,
                Was::Wegzug(_) => l.weg += 1,
                _ => {}
            }
        }
        if w.stunde() as u32 == h {
            continue;
        }
        h = w.stunde() as u32;
        let j = w.jahreszeit() as usize;
        if std::env::var_os("TAGEBUCH").is_some() && h % 6 == 0 {
            println!(
                "Tag {:>2} {h:>2} Uhr: Essen {:>3}, hungrig {:>2} von {}, {}",
                w.tag(),
                Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum::<u32>(),
                w.haushalte.iter().filter(|h| h.hunger >= 1.).count(),
                w.haushalte.len(),
                Ware::ESSEN.map(|x| format!("{} {}", x.name(), w.bestand(x))).join(", ")
            );
        }
        if j == 3 {
            let n = w.haushalte.iter().filter(|h| h.hunger >= 1.).count();
            l.hunger = l.hunger.max(n);
            l.hungertage += n;
        }
        if h == 21 {
            let f = w.geschichte.gemacht[Ware::Fisch as usize];
            l.fang[j] += (f - fisch) as f64;
            fisch = f;
            l.tage[j] += w.dorf().filter(|m| m.arbeit.and_then(|a| w.bau(a)).is_some_and(|b| b.art == bauen::Art::Fischer && b.fertig())).count() as f64;
        }
    }
    let _ = Tod::Hunger;
    l.leute = w.dorf().count();
    l
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 34) as u32, zahl(2, 24), zahl(3, 0));
    let naechste = std::sync::atomic::AtomicU64::new(ab);
    let mut alle: Vec<Lauf> = std::thread::scope(|s| {
        let h: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= ab + n {
                            return v;
                        }
                        v.push(spiele(k, tage));
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|l| l.saat);
    let zeile = |l: &Lauf| {
        format!(
            "{} | Hunger {} ({} Haushaltsstunden) tot {:?} weg {} Leute {}",
            (0..4).map(|j| format!("{:.2}", l.fang[j] / l.tage[j].max(1.))).collect::<Vec<_>>().join(" "),
            l.hunger,
            l.hungertage,
            l.tot,
            l.weg,
            l.leute
        )
    };
    let mut g = Lauf::default();
    for l in &alle {
        println!("Saat {:>3} {}", l.saat, zeile(l));
        for j in 0..4 {
            g.fang[j] += l.fang[j];
            g.tage[j] += l.tage[j];
        }
        g.hunger += (l.hunger > 0) as usize;
        g.hungertage += l.hungertage;
        (0..3).for_each(|i| g.tot[i] += l.tot[i]);
        g.weg += l.weg;
        g.leute += l.leute;
    }
    println!("Alle {} | Fisch {:?} Fischertage {:?}", zeile(&g), g.fang, g.tage);
}
