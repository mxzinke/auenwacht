//! cargo run --release --example ringe -- [days] [seeds] [first seed]
//! Does the ring we suggest really close? Each valley is played for some days without walls, then the suggested ring
//! is put there at once. One line a valley, and the hole if there is one. AUS=directory keeps the open ones as saves.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 14) as u32, zahl(2, 24), zahl(3, 0));
    let aus = std::env::var("AUS").ok();
    let naechste = std::sync::atomic::AtomicU64::new(ab);
    let offen = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                loop {
                    let saat = naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if saat >= ab + n {
                        return;
                    }
                    let mut w = Welt::neu(saat);
                    let mut sp = spieler::Suche::default();
                    (sp.tuechtig, sp.mauern) = (true, 0);
                    while w.tag() < tage && !w.bauten.iter().any(|b| b.art.wehr()) {
                        w.schritt();
                        if (w.zeit * 10.).round() as u64 % 100 == 0 {
                            spieler::regiere(&mut w, &mut sp);
                        }
                    }
                    let weg: Vec<u32> = w.bauten.iter().filter(|b| b.art.wehr()).map(|b| b.id).collect();
                    w.bauten.retain(|b| !weg.contains(&b.id));
                    w.wehr_frei = true;
                    w.schritt();
                    let Some(p) = w.ring_vorschlag() else {
                        println!("Saat {saat:>3} Tag {} kein Vorschlag", w.tag());
                        continue;
                    };
                    let plan = w.zug_hin(&p, true, 1);
                    w.schritt();
                    let nein: Vec<_> = plan
                        .stuecke
                        .iter()
                        .filter(|s| s.nein.is_some())
                        .map(|s| format!("{:?} {:.0} {:.0} {:.1} m", s.nein.unwrap(), s.a[0], s.a[1], (s.a[0] - s.b[0]).hypot(s.a[1] - s.b[1])))
                        .collect();
                    println!(
                        "Saat {saat:>3} Tag {} Häuser {} plan {} wirklich {} {}",
                        w.tag(),
                        w.bauten.iter().filter(|b| !b.art.wehr()).count(),
                        if plan.zu { "zu" } else { "OFFEN" },
                        if w.ring.zu { "zu" } else { "OFFEN" },
                        nein.join(", ")
                    );
                    if let Some(o) = w.luecke() {
                        let da: Vec<_> = plan
                            .stuecke
                            .iter()
                            .filter(|s| (s.ort[0] - o[0]).hypot(s.ort[1] - o[1]) < 7.)
                            .map(|s| {
                                format!(
                                    "{:?}{}{} {:.1} {:.1} bis {:.1} {:.1}",
                                    s.art,
                                    if s.natur { " natur" } else { "" },
                                    if s.nein.is_some() { " NEIN" } else { "" },
                                    s.a[0],
                                    s.a[1],
                                    s.b[0],
                                    s.b[1]
                                )
                            })
                            .collect();
                        println!("   {saat}: Loch bei {:.0} {:.0}, Eingang {:?}: {}", o[0], o[1], w.eingang(), da.join(" | "));
                    }
                    if !w.ring.zu {
                        offen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if let Some(d) = &aus {
                            std::fs::write(format!("{d}/ring-{saat}.json"), w.speichern()).unwrap();
                        }
                    }
                }
            });
        }
    });
    println!("{} von {n} Ringen offen", offen.into_inner());
}
