//! Whole lands over years, only the lords among themselves: who grows, who fights, who marries whom.
//! cargo run --profile proben -p regeln --example herrenjahre [years] [lands] [first seed]
use regeln::herrschaft::Seite;
use regeln::herrschaft::vertrag::Vertragsart;
use regeln::welt::Was;
use regeln::*;

fn lauf(saat: u64, jahre: u32) -> (String, [f32; 6]) {
    let mut w = Welt::gross(saat);
    w.ohne_vorfaelle = true;
    w.sitze_beziehen(false);
    let mut aus = format!("Saat {saat}\n");
    let mut zahl = [0f32; 6];
    for h in &w.herrschaften.liste {
        aus += &format!(
            "  {:<14} {:?} {:?}, Wagemut {:.2}, Wort {:.2}, {} an Waren, {:.0} Leute, {} Waffen\n",
            h.name,
            h.wesen.ziel,
            h.wesen.kriegsart,
            h.wesen.wagemut,
            h.wesen.wort,
            h.wesen.ueberfluss.name(),
            h.buch.einwohner,
            h.buch.waffen
        );
    }
    let t = std::time::Instant::now();
    for jahr in 1..=jahre {
        let mut zeilen = vec![];
        for _ in 0..kalender::JAHR {
            let vorher = w.gemeldet;
            w.herren_allein(1);
            let neu = (w.gemeldet - vorher).min(w.meldungen.len() as u64) as usize;
            let tag = w.tag();
            for m in w.meldungen.iter().rev().take(neu) {
                match &m.was {
                    Was::Herrenkrieg(a, b, sieg) => {
                        zahl[0] += 1.;
                        zahl[1] += *sieg as u8 as f32;
                        zeilen.push(format!("Tag {tag}: {a} gegen {b}, {}", if *sieg { "mit Beute" } else { "geschlagen" }));
                    }
                    Was::NeuerHerr(h, a, n) => {
                        zahl[2] += 1.;
                        zeilen.push(format!("Tag {tag}: in {h} stirbt {a}, {n} folgt"));
                    }
                    Was::Herrenland(h, g) => zeilen.push(format!("Tag {tag}: {h} kauft {g}")),
                    Was::Erbschaft(h, a) => zeilen.push(format!("Tag {tag}: in {h} stirbt {a} ohne Erben")),
                    _ => {}
                }
            }
        }
        aus += &format!("  Jahr {jahr}: {}\n", zeilen.join("; "));
        for h in &w.herrschaften.liste {
            let g: Vec<String> = (0..w.herrschaften.liste.len() as u8).filter(|n| *n != h.nr).map(|n| format!("{:+.1}", w.gunst_von(h.nr, Seite::Herr(n)))).collect();
            aus += &format!(
                "    {:<14} {:>3.0} Leute, {:>2} im Heer, Mauer {}, {:>3.0} Taler, Essen {:>2.0} Tage, {} Gebiete, Gunst {}\n",
                h.name,
                h.buch.einwohner,
                h.buch.heer(),
                h.buch.mauer,
                h.buch.taler,
                h.buch.vorrat_tage(),
                h.gebiete.len(),
                g.join(" ")
            );
        }
        let v: Vec<String> = w
            .herrschaften
            .vertraege
            .iter()
            .map(|v| {
                format!(
                    "{:?}-{:?} {}",
                    v.a,
                    v.b,
                    match v.was {
                        Vertragsart::Frieden => "Frieden".into(),
                        Vertragsart::Bund => "Bund".into(),
                        Vertragsart::Tribut(t) => format!("Tribut {t}"),
                    }
                )
            })
            .collect();
        aus += &format!("    {}\n", v.join(", "));
    }
    zahl[3] = w.herrschaften.vertraege.iter().filter(|v| v.was == Vertragsart::Bund).count() as f32;
    zahl[4] = w.herrschaften.liste.iter().flat_map(|h| &h.haus.kinder).filter(|k| k.vergeben.is_some()).count() as f32;
    zahl[5] = t.elapsed().as_secs_f32() * 1000. / (jahre * kalender::JAHR) as f32;
    (aus, zahl)
}
fn main() {
    let arg = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|n| n.parse().ok()).unwrap_or(sonst);
    let (jahre, n, ab) = (arg(1, 5) as u32, arg(2, 8), arg(3, 7001));
    let mut summe = [0f32; 6];
    std::thread::scope(|s| {
        let faeden: Vec<_> = (ab..ab + n).map(|i| s.spawn(move || lauf(i, jahre))).collect();
        for f in faeden {
            let (text, zahl) = f.join().unwrap();
            println!("{text}");
            (0..6).for_each(|k| summe[k] += zahl[k]);
        }
    });
    let je = |k: usize| summe[k] / n as f32;
    println!(
        "{n} Länder, {jahre} Jahre, je Land: {:.1} Züge, {:.1} mit Beute, {:.1} Herren gestorben, {:.1} Bünde und {:.1} Ehen am Ende, {:.1} ms je Tag",
        je(0),
        je(1),
        je(2),
        je(3),
        je(4),
        je(5)
    );
}
