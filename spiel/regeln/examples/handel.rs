//! cargo run --release --example handel -- [days] [seeds]
//! The same valleys twice: a village that makes everything itself, and one that lives by trade.
//! Also how much is bought at the own stalls on a market day. FADEN=n threads (4), BUCH=1 what changed hands each market
//! day, NUR=handel or NUR=selbst one kind only. Third argument: first seed.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::Marktplatz, welt::Was, wunsch::Rang, *};
#[derive(Clone)]
struct Dorf {
    handel: bool,
    saat: u64,
    leute: usize,
    rang: Rang,
    froh: f32,
    tot: u32,
    hunger: usize,
    kalt: usize,
    erloest: i32,
    gekauft: f32,
    spaeter: f32,
    taler: i32,
    kaeufe: Vec<u32>,
    staende: Vec<usize>,
    leer: bool,
}
/// Bought, made, eaten so far.
type Zahlen = [[f32; WAREN]; 3];
fn jetzt(w: &Welt, ein: &[u32; WAREN], aus: &[u32; WAREN]) -> Zahlen {
    [
        std::array::from_fn(|k| ein[k] as f32),
        std::array::from_fn(|k| w.geschichte.gemacht[k] as f32),
        std::array::from_fn(|k| {
            // What went into the salt was not eaten: three make three.
            let salz = if k == Ware::Fisch as usize { w.geschichte.gemacht[Ware::Salzfisch as usize] } else { 0 };
            (w.buch.raus[k] - aus[k] as i64 - salz as i64) as f32
        }),
    ]
}
/// Bought food as a share of what was eaten since `ab`: a loaf counts as bought as far as the corn was.
fn anteil(z: &Zahlen, ab: &Zahlen) -> f32 {
    let n = |k: usize, x: Ware| z[k][x as usize] - ab[k][x as usize];
    let teil = |x: Ware| match x {
        Ware::Brot => (n(0, Ware::Korn) + n(0, Ware::Mehl)) / (n(0, Ware::Korn) + n(0, Ware::Mehl) + n(1, Ware::Korn)).max(1.),
        _ => n(0, x) / (n(0, x) + n(1, x)).max(1.),
    };
    Ware::ESSEN.iter().map(|&x| n(2, x) * teil(x)).sum::<f32>() / Ware::ESSEN.iter().map(|&x| n(2, x)).sum::<f32>().max(1.)
}
fn lauf(saat: u64, tage: u32, handel: bool) -> Dorf {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    (s.tuechtig, s.handel) = (true, handel);
    let mut d = Dorf {
        handel,
        saat,
        leute: 0,
        rang: w.rang,
        froh: 0.,
        tot: 0,
        hunger: 0,
        kalt: 0,
        erloest: 0,
        gekauft: 0.,
        spaeter: 0.,
        taler: 0,
        kaeufe: vec![],
        staende: vec![],
        leer: true,
    };
    let (mut kauf, mut stunde, mut ein, mut aus) = (0, 99, [0u32; WAREN], [0u32; WAREN]);
    let mut gemacht_alt = w.geschichte.gemacht;
    let (mut ein_alt, mut aus_alt, mut erloest_alt) = (ein, aus, 0);
    let buch = std::env::var_os("BUCH").is_some();
    let mut gelesen = w.gemeldet;
    let mut wagen: std::collections::HashMap<u32, Vorrat> = Default::default();
    let mut halb = Zahlen::default();
    while w.tag() < tage {
        w.schritt();
        if w.tag() == tage / 2 && halb[2] == [0.; WAREN] {
            halb = jetzt(&w, &ein, &aus)
        }
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        // What leaves the wagons came into the village.
        for h in &w.haendler {
            if let Some(alt) = wagen.insert(h.id, h.wagen) {
                for x in Ware::ALLE {
                    ein[x as usize] += alt[x].saturating_sub(h.wagen[x]) as u32;
                }
            }
        }
        let frisch = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
        for m in w.meldungen.iter().rev().take(frisch) {
            if let Was::Verkauf(x, n, t) = m.was {
                aus[x as usize] += n as u32;
                d.erloest += t;
            }
        }
        gelesen = w.gemeldet;
        let h = w.stunde() as u32;
        if h == stunde {
            continue;
        }
        stunde = h;
        d.hunger += w.haushalte.iter().filter(|h| h.hunger >= 1.).count();
        if buch && h == 21 && w.haushalte.iter().any(|h| h.hunger > 0.) {
            println!(
                "{} {saat} Hunger Tag {}: {:?}, Essen {:?}",
                if handel { "H" } else { "S" },
                w.tag(),
                w.haushalte.iter().filter(|h| h.hunger > 0.).map(|h| h.hunger).collect::<Vec<_>>(),
                [Ware::Korn, Ware::Mehl, Ware::Brot, Ware::Kohl, Ware::Fisch, Ware::Salzfisch].map(|x| w.bestand(x))
            );
        }
        d.kalt += w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
        if w.markttag() && w.bauten.iter().any(|b| b.art == Marktplatz && b.fertig()) {
            if h == 7 {
                kauf = w.geschichte.marktkauf
            }
            if h == 12 {
                d.staende.push(w.staende.iter().filter(|s| s.da).count())
            }
            if h == 16 && buch {
                let neu = |a: &[u32; WAREN], b: &[u32; WAREN]| {
                    Ware::ALLE.iter().filter(|&&x| a[x as usize] > b[x as usize]).map(|&x| format!("{x:?} {}", a[x as usize] - b[x as usize])).collect::<Vec<_>>().join(", ")
                };
                let beutel: Vec<_> = w
                    .haendler
                    .iter()
                    .map(|h| {
                        (
                            h.gast,
                            h.taler,
                            h.gast
                                .will()
                                .iter()
                                .map(|&x| (x, w.bestand(x) as i32 - w.kerben[x as usize].map_or(9999, |k| k as i32), w.erloes(h, x)))
                                .filter(|x| x.1 > 0)
                                .collect::<Vec<_>>(),
                        )
                    })
                    .collect();
                let offen: Vec<_> = Ware::ALLE.iter().filter(|&&x| w.bestellt[x as usize] > 0).map(|&x| (x, w.bestellt[x as usize])).collect();
                let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
                println!(
                    "{} {saat} Tag {} {:?} {} Leute, {frei} frei, {} T | verkauft {} für {} | gekauft {} | offen {offen:?} | übrig {beutel:?} | Essen {:?}",
                    if handel { "H" } else { "S" },
                    w.tag(),
                    w.rang,
                    w.einwohner(),
                    w.taler,
                    neu(&aus, &aus_alt),
                    d.erloest - erloest_alt,
                    neu(&ein, &ein_alt),
                    [Ware::Korn, Ware::Mehl, Ware::Brot, Ware::Kohl, Ware::Fisch, Ware::Salzfisch].map(|x| w.bestand(x))
                );
                let werk: Vec<_> = w
                    .bauten
                    .iter()
                    .filter(|b| b.art.plan().haende > 0 && !matches!(b.art, Art::Burg | Art::Wachturm))
                    .map(|b| {
                        format!(
                            "{:?}{} {}/{} {:?}",
                            b.art,
                            if b.fertig() { "" } else { "*" },
                            w.leute.iter().filter(|m| m.arbeit == Some(b.id)).count(),
                            b.art.plan().haende,
                            b.betrieb
                        )
                    })
                    .collect();
                println!("    {}", werk.join(", "));
                println!("    gemacht {}", neu(&w.geschichte.gemacht, &gemacht_alt));
                gemacht_alt = w.geschichte.gemacht;
                (ein_alt, aus_alt, erloest_alt) = (ein, aus, d.erloest);
            }
            if h == 21 {
                d.kaeufe.push(w.geschichte.marktkauf - kauf);
                d.leer &= !w.staende.iter().any(|s| s.da);
            }
        }
    }
    (d.leute, d.rang, d.froh, d.tot, d.taler) = (w.einwohner(), w.rang, w.frohe(), w.geschichte.tote, w.taler);
    if buch {
        let z = jetzt(&w, &ein, &aus);
        let n = |k: usize, x: Ware| z[k][x as usize] - halb[k][x as usize];
        println!(
            "{} {saat} zweite Hälfte: {}",
            if handel { "H" } else { "S" },
            [Ware::Fisch, Ware::Brot, Ware::Kohl, Ware::Salzfisch, Ware::Korn].map(|x| format!("{x:?} weg {} gekauft {} gemacht {}", n(2, x), n(0, x), n(1, x))).join(", ")
        );
    }
    (d.gekauft, d.spaeter) = (anteil(&jetzt(&w, &ein, &aus), &Default::default()), anteil(&jetzt(&w, &ein, &aus), &halb));
    d
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 48) as u32, zahl(2, 8), zahl(3, 0));
    let nur = std::env::var("NUR").ok();
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let k = std::sync::atomic::AtomicU64::new(0);
    let alle = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..faeden {
            s.spawn(|| {
                loop {
                    let i = k.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= 2 * n {
                        break;
                    }
                    if nur.as_deref().is_some_and(|x| x != ["selbst", "handel"][i as usize % 2]) {
                        continue;
                    }
                    let d = lauf(ab + i / 2, tage, i % 2 == 1);
                    alle.lock().unwrap().push(d);
                }
            });
        }
    });
    let mut alle = alle.into_inner().unwrap();
    alle.sort_by_key(|d| (d.handel, d.saat));
    for d in &alle {
        println!(
            "{} Saat {:>2}: {:?}, Leute {}, froh {:.2}, tot {}, Hungerstunden {}, kalte {}, verkauft für {} Taler, vom Händler {:.0} % des Essens, in der zweiten Hälfte {:.0} %, Taler {}, Käufe je Markttag {:?}, eigene Stände {:?}{}",
            if d.handel { "Handel" } else { "Selbst" },
            d.saat,
            d.rang,
            d.leute,
            d.froh,
            d.tot,
            d.hunger,
            d.kalt,
            d.erloest,
            d.gekauft * 100.,
            d.spaeter * 100.,
            d.taler,
            d.kaeufe,
            d.staende,
            if d.leer { "" } else { ", abends nicht leer" }
        );
    }
    for handel in [false, true] {
        let v: Vec<_> = alle.iter().filter(|d| d.handel == handel).collect();
        if v.is_empty() {
            continue;
        }
        let m = |f: &dyn Fn(&Dorf) -> f32| v.iter().map(|d| f(d)).sum::<f32>() / v.len() as f32;
        let mut kaeufe: Vec<u32> = v.iter().flat_map(|d| d.kaeufe.clone()).collect();
        kaeufe.sort();
        println!(
            "{}: Stadt {} von {}, im Mittel {:.0} Leute, froh {:.2}, {:.1} Tote, {:.0} Hungerstunden, für {:.0} Taler verkauft, {:.0} % des Essens gekauft, in der zweiten Hälfte {:.0} %; Käufe je Markttag Mitte {:?}, von {:?} bis {:?}, ohne Kauf {} von {}",
            if handel { "Handel" } else { "Selbst" },
            v.iter().filter(|d| d.rang >= Rang::Stadt).count(),
            v.len(),
            m(&|d| d.leute as f32),
            m(&|d| d.froh),
            m(&|d| d.tot as f32),
            m(&|d| d.hunger as f32),
            m(&|d| d.erloest as f32),
            m(&|d| d.gekauft * 100.),
            m(&|d| d.spaeter * 100.),
            kaeufe.get(kaeufe.len() / 2),
            kaeufe.first(),
            kaeufe.last(),
            kaeufe.iter().filter(|x| **x == 0).count(),
            kaeufe.len()
        );
    }
}
