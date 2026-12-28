//! The first days beside other lords: who comes, when, why, and what is left of us.
//! cargo run --profile proben -p regeln --example nachbarn [days] [lands] [first seed]      KLEIN=1 one lord beside the small valley
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

#[derive(Default)]
struct Lauf {
    saat: u64,
    zeilen: Vec<String>,
    /// Day of the first raid, raids, called off, successful, beaten; thalers and people it has cost us; people at the end; guards.
    erster: Option<f32>,
    zahl: [u32; 4],
    verlust: i32,
    tote: usize,
    leute: usize,
    wachen: usize,
    schritt: f64,
}
fn lauf(saat: u64, tage: u32) -> Lauf {
    let mut w = if std::env::var_os("KLEIN").is_some() {
        let mut w = Welt::neu(saat);
        w.herrschaften_gruenden(&[Platz { ort: [100., -96.], dreh: -0.8, ..Default::default() }], false);
        w
    } else {
        let mut w = Welt::gross(saat);
        w.sitze_beziehen(false);
        w
    };
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let mut l = Lauf { saat, ..Default::default() };
    for h in &w.herrschaften.liste {
        l.zeilen.push(format!(
            "  {:<13} {:?}, {:?}, Mut {:.1}, {:.0} Leute, {} Waffen, Weg {:.0} m",
            h.name,
            h.wesen.ziel,
            h.wesen.kriegsart,
            h.wesen.wagemut,
            h.buch.einwohner,
            h.buch.waffen,
            w.weg_zu(h.nr).map_or(0., |p| p.windows(2).map(|w| abstand(w[0], w[1])).sum::<f32>())
        ));
    }
    let wachen = |w: &Welt| w.dorf().filter(|m| w.ist_wache(m)).count();
    let tot = |w: &Welt| w.dorf().filter(|m| m.tot.is_some()).count();
    let mut gemeldet = w.gemeldet;
    let mut vorher = tot(&w);
    let t = std::time::Instant::now();
    let schritte = (tage as f32 * TAG / SCHRITT) as u64;
    let mut n = 0u64;
    while w.tag() < tage && n < schritte {
        w.schritt();
        n += 1;
        if n % 10 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let jetzt = tot(&w);
        l.tote += jetzt.saturating_sub(vorher);
        vorher = jetzt;
        let neu = (w.gemeldet - gemeldet).min(w.meldungen.len() as u64) as usize;
        gemeldet = w.gemeldet;
        let neue: Vec<_> = w.meldungen.iter().rev().take(neu).cloned().collect();
        for m in neue.into_iter().rev() {
            let Was::Herrschaft(nr, name, k) = m.was else { continue };
            let tag = (w.zeit / TAG as f64) as f32;
            let z = w.herrschaften.zuege.iter().rev().find(|z| z.von == Seite::Herr(nr));
            match k {
                Kunde::Ruestet(h) => {
                    let e = w.erwaegt(nr);
                    l.zeilen.push(format!(
                        "    Tag {tag:>4.1} {name} rüstet für {h} Uhr: {} Leute, Aussicht {:.2}, Wert {:.0}, Not {:.1}; wir haben {} Wachen und {} Leute",
                        z.map_or(0, |z| z.koepfe),
                        z.map_or(0., |z| z.aussicht),
                        e.map_or(0., |e| e.wert),
                        w.herrschaft(nr).unwrap().not(),
                        wachen(&w),
                        w.einwohner()
                    ));
                }
                Kunde::Abgesagt => {
                    l.zahl[1] += 1;
                    l.zeilen.push(format!("    Tag {tag:>4.1} {name} bleibt daheim"));
                }
                Kunde::Angriff(n) => {
                    l.zahl[0] += 1;
                    l.erster.get_or_insert(tag);
                    l.zeilen.push(format!("    Tag {tag:>4.1} {n} aus {name} sind da, wir haben {} Wachen", wachen(&w)));
                }
                Kunde::Beraubt(n) => {
                    l.zahl[2] += 1;
                    l.verlust += n;
                    l.zeilen.push(format!("    Tag {tag:>4.1} {name} nimmt für {n} Taler mit, {} Tote bei uns bisher", l.tote));
                }
                Kunde::Abgewehrt(n) => {
                    l.zahl[3] += 1;
                    l.zeilen.push(format!("    Tag {tag:>4.1} {name} zieht leer ab, {n} von ihnen tot, {} bei uns bisher", l.tote));
                }
                _ => {}
            }
        }
    }
    l.schritt = t.elapsed().as_secs_f64() * 1000. / n as f64;
    (l.leute, l.wachen) = (w.einwohner() as usize, wachen(&w));
    for z in w.herrschaften.zuege.iter().filter(|z| z.im_gang()) {
        l.zeilen.push(format!("    am Ende: {:?} {:?} seit {:.0} s", z.von, z.stand, w.her(z.seit)));
    }
    w.bilanz().unwrap();
    l
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|n| n.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 12) as u32, zahl(2, 8), zahl(3, 5001));
    let kerne = std::thread::available_parallelism().map_or(4, |k| k.get().min(10)) as u64;
    let mut alle: Vec<Lauf> = std::thread::scope(|s| {
        let faeden: Vec<_> = (0..kerne).map(|k| s.spawn(move || (ab..ab + n).filter(|i| i % kerne == k).map(|i| lauf(i, tage)).collect::<Vec<_>>())).collect();
        faeden.into_iter().flat_map(|f| f.join().unwrap()).collect()
    });
    alle.sort_by_key(|l| l.saat);
    for l in &alle {
        println!("Saat {}: {} Leute und {} Wachen nach {tage} Tagen, {} Tote, {:.2} ms je Schritt", l.saat, l.leute, l.wachen, l.tote, l.schritt);
        l.zeilen.iter().for_each(|z| println!("{z}"));
    }
    let summe = |f: fn(&Lauf) -> f32| alle.iter().map(f).sum::<f32>();
    let mut erste: Vec<f32> = alle.iter().filter_map(|l| l.erster).collect();
    erste.sort_by(f32::total_cmp);
    println!(
        "\n{n} Länder, {tage} Tage: {} Überfälle, {} abgesagt, {} mit Beute, {} leer; {:.0} Taler und {} Tote. Der erste am Tag {:.1?}. {} Länder ohne.",
        summe(|l| l.zahl[0] as f32),
        summe(|l| l.zahl[1] as f32),
        summe(|l| l.zahl[2] as f32),
        summe(|l| l.zahl[3] as f32),
        summe(|l| l.verlust as f32),
        summe(|l| l.tote as f32),
        erste,
        alle.iter().filter(|l| l.erster.is_none()).count()
    );
}
