#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::*, welt::Was, *};
struct L {
    saat: u64,
    zeile: String,
    fischer: f64,
    luecke: f64,
    fehlt: f64,
}
fn lauf(saat: u64) -> L {
    let mut w = Welt::neu(saat);
    let start = w.zeit;
    let mut s = spieler::Suche::default();
    let mut z: Vec<String> = vec![];
    let mut gesetzt = std::collections::BTreeSet::new();
    let (mut fischer, mut lage) = (f64::NAN, std::collections::BTreeMap::<String, u32>::new());
    let (mut summe, mut seit, mut luecke, mut wann) = (0f32, 0., 0f64, 0.);
    let mut fehlt = 0.;
    while w.zeit - start < 70. * 60. {
        let g = w.gemeldet;
        w.schritt();
        let t = (w.zeit - start) / 60.;
        if (w.zeit * 10.) as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
            for b in &w.bauten {
                if gesetzt.insert(b.id) && b.art != Burg && b.art != Lager {
                    z.push(format!("+{:?} {t:.0}", b.art))
                }
            }
            if let Some(b) = w.bauten.iter().find(|b| b.art == Fischer && !b.fertig()) {
                *lage.entry(format!("{:?}{}", w.lage(b.id), if w.stunde() < 6. || w.stunde() > 20. { " nachts" } else { "" })).or_default() += 1;
                if b.fehlt(Ware::Bretter) > 0 {
                    fehlt += 1. / 6.;
                }
            }
            let x: f32 = w.bauten.iter().filter(|b| !b.fertig()).map(|b| b.fortschritt).sum::<f32>() + w.bauten.iter().filter(|b| b.fertig()).count() as f32 * 10.;
            let offen = w.bauten.iter().any(|b| !b.fertig());
            if x != summe || !offen || w.stunde() < 6. || w.stunde() > 20. {
                (summe, seit) = (x, t)
            }
            if t - seit > luecke {
                (luecke, wann) = (t - seit, t)
            }
        }
        for m in w.meldungen.iter().rev().take((w.gemeldet - g) as usize) {
            if let Was::Fertig(a) = m.was {
                z.push(format!("{a:?}! {t:.0}"));
                if a == Fischer && fischer.is_nan() {
                    fischer = t
                }
            }
        }
    }
    L { saat, fischer, luecke, fehlt, zeile: format!("{} | {lage:?} | Lücke bis {wann:.0}", z.join(" ")) }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let k = std::sync::atomic::AtomicU64::new(a[0]);
    let alle = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = k.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= a[1] {
                        break;
                    }
                    let l = lauf(i);
                    alle.lock().unwrap().push(l);
                }
            });
        }
    });
    let mut v = alle.into_inner().unwrap();
    v.sort_by(|a, b| b.fischer.total_cmp(&a.fischer));
    for l in v.iter().take(8) {
        println!("Saat {} Fischer {:.1} ohne Bretter {:.0} Lücke {:.1} | {}", l.saat, l.fischer, l.fehlt, l.luecke, l.zeile);
    }
    let q = |f: fn(&L) -> f64| {
        let mut x: Vec<f64> = v.iter().map(f).collect();
        x.sort_by(f64::total_cmp);
        [0.5, 0.8, 0.9, 0.95, 1.].map(|p| (x[((x.len() - 1) as f64 * p) as usize] * 10.).round() / 10.)
    };
    println!(
        "{} Saaten, Mitte 80 90 95 schlimmste: Fischer {:?}, Bretter fehlen {:?}, ohne Baufortschritt {:?}; über 45 min {}",
        v.len(),
        q(|l| l.fischer),
        q(|l| l.fehlt),
        q(|l| l.luecke),
        v.iter().filter(|l| !(l.fischer <= 45.)).count()
    );
}
