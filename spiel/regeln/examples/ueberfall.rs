//! Raids by the clock: when the first guard is at the gate, the first arrow flies, the first hit lands, the first robber falls, and when it is over.
//! cargo run --profile proben --example ueberfall -- wacht|ring|jung|offen|platz [SEEDS] [SAVE.json]
//! BEFEHL=halten|drauf|schonen|sammeln, also joined with +: what the lord calls out.
//! EINZELN=1 prints what happens in every single one, EINZELN=SEED tells its story.
use regeln::leute::{Rolle, Tun};
use regeln::*;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Default, Clone, Debug)]
struct Lauf {
    saat: u64,
    /// Seconds after they set out; NaN for never.
    da: f32,
    wache: f32,
    pfeil: f32,
    treffer: f32,
    faellt: f32,
    bruch: f32,
    ende: f32,
    /// The longest stretch between the first robber at the wall and the end in which nothing is to be seen.
    still: f32,
    still_ab: f32,
    pfeile: u32,
    sitzt: u32,
    raeuber: u32,
    dorf: u32,
    wund: u32,
    beute: u32,
    betriebe: usize,
    koepfe: u16,
}
/// On ground from which one gets somewhere.
fn frei(w: &Welt, o: Ort) -> Ort {
    let rund = |p: Ort| (0..25).all(|k| w.karte_frei([p[0] + (k % 5) as f32 * 2. - 4., p[1] + (k / 5) as f32 * 2. - 4.]));
    (0..900).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [o[0] + l * a.sin(), o[1] + l * a.cos()]).find(|&p| rund(p)).unwrap_or(o)
}
const NIE: f32 = f32::NAN;
fn turm(w: &mut Welt, n: usize) {
    let t = (0..900)
        .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
        .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)) && (w.drinnen(o) || !w.ring.zu))
        .unwrap();
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().lager[Ware::Waffen] = n as u16;
    w.buch.rein[Ware::Waffen as usize] += n as i64;
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(n).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
}
fn spiele(art: &str, text: Option<&str>, saat: u64, laut: bool) -> Lauf {
    let mut w = match text {
        Some(t) => Welt::laden(t).unwrap(),
        None => Welt::neu(saat),
    };
    w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
    (0..8).for_each(|_| _ = w.zufall.zahl());
    w.ohne_vorfaelle = true;
    if art == "jung" {
        w.wehr_frei = true;
        let p = w.ring_vorschlag().unwrap();
        w.zug_hin(&p, true, (saat % 2) as u8);
        w.schritt();
        turm(&mut w, 4);
    }
    if art == "offen" {
        turm(&mut w, 4);
    }
    // STUNDE=10.5: by day, when everybody is at work.
    let bis = if let Some(h) = std::env::var("STUNDE").ok().and_then(|x| x.parse().ok()) {
        h
    } else if art == "platz" {
        22.5
    } else {
        21.6
    };
    while !(bis..bis + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    for _ in 0..saat * 7 {
        w.schritt();
    }
    let (a, b) = (w.zufall.zwischen(-6., 6.), w.zufall.zwischen(-6., 6.));
    let start = match art {
        "wacht" => frei(&w, [76. + a, -8. + b]),
        "offen" => w.versteck(),
        "ring" => frei(&w, [-80. + a, 24. + b]),
        _ => w.eingang(),
    };
    let vorher = w.bilanz();
    let koepfe = 5 + (saat % 4) as u16;
    // Only this one tonight.
    w.vorhaben = None;
    w.geschichte.ueberfaelle = 3;
    w.ueberfall(start, koepfe);
    let id = w.banden.last().unwrap().id;
    let ab = w.zeit;
    let mut l = Lauf { saat, da: NIE, wache: NIE, pfeil: NIE, treffer: NIE, faellt: NIE, bruch: NIE, ende: NIE, koepfe, ..Default::default() };
    let ist = |m: &leute::Mensch| m.rolle == Rolle::Raeuber(id);
    let mut leben: std::collections::HashMap<u32, f32> = w.leute.iter().map(|m| (m.id, m.leben)).collect();
    let (mut werk, mut verlassen) = (std::collections::HashMap::<u32, f64>::new(), std::collections::HashSet::<u32>::new());
    let tote = w.geschichte.tote;
    let (mut gerufen, mut wund) = (false, std::collections::HashSet::new());
    let (mut gemeldet, mut zuletzt, mut lage) = (w.gemeldet, NIE, String::new());
    let setze = |x: &mut f32, t: f32| {
        if x.is_nan() {
            *x = t
        }
    };
    while w.zeit < ab + 480. {
        w.schritt();
        let t = (w.zeit - ab) as f32;
        let tor = w.banden.iter().find(|b| b.id == id).and_then(|b| b.tor).and_then(|t| w.bau(t)).map(|b| b.ort);
        if w.leute.iter().any(|m| ist(m) && (tor.is_some_and(|o| abstand(o, m.ort) < 10.) || m.gegner.is_some())) {
            if l.da.is_nan() {
                zuletzt = t;
            }
            setze(&mut l.da, t);
        }
        if let Some(o) = tor
            && w.dorf().any(|m| w.ist_wache(m) && m.drin.is_none() && abstand(m.ort, o) < 9.)
        {
            setze(&mut l.wache, t);
        }
        let neu = w.pfeile.iter().filter(|p| p.seit <= 0.05).count() as u32;
        if neu > 0 {
            setze(&mut l.pfeil, t);
        }
        l.pfeile += neu;
        let mut was = neu > 0;
        for m in &w.leute {
            let alt = leben.insert(m.id, m.leben).unwrap_or(1.);
            if m.leben < alt - 0.01 {
                setze(&mut l.treffer, t);
                l.sitzt += 1;
                was = true;
                if laut {
                    println!("{t:6.1} {} {:?} getroffen, noch {:.2}{}", m.id, m.rolle, m.leben, if m.tot.is_some() { ", fällt" } else { "" });
                }
            }
            was |= matches!(m.haltung, Haltung::Schlag | Haltung::Ramme | Haltung::Steigen | Haltung::Schuss) || ist(m) && matches!(m.haltung, Haltung::Faellen | Haltung::Heben);
        }
        if w.leute.iter().any(|m| ist(m) && m.tot.is_some()) {
            setze(&mut l.faellt, t);
        }
        let neue = (w.gemeldet - gemeldet).min(w.meldungen.len() as u64) as usize;
        gemeldet = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neue) {
            match &m.was {
                welt::Was::Bruch(_) => setze(&mut l.bruch, t),
                welt::Was::Diebstahl(_, n) => l.beute += *n as u32,
                _ => {}
            }
            if laut {
                println!("{t:6.1} {:?}", m.was);
            }
        }
        if laut && (t * 10.).round() as u32 % 50 == 0 {
            let v: Vec<String> = w
                .leute
                .iter()
                .filter(|m| m.tot.is_none() && (ist(m) || w.ist_wache(m)))
                .map(|m| {
                    format!(
                        "{}{}{:?}{}@{:.0},{:.0}",
                        if ist(m) {
                            "R"
                        } else if w.schuetze(m) {
                            "B"
                        } else {
                            "S"
                        },
                        m.id,
                        m.haltung,
                        if m.hoch > 0. { "^" } else { "" },
                        m.ort[0],
                        m.ort[1]
                    )
                })
                .collect();
            let neu = v.join(" ");
            if std::env::var_os("PLAN").is_some() {
                for m in w.leute.iter().filter(|m| w.ist_wache(m)) {
                    println!("       {} {:?} {:?}", m.id, m.posten, m.plan.iter().take(3).collect::<Vec<_>>());
                }
            }
            if neu != lage {
                println!("{t:6.1} {neu}");
                lage = neu;
            }
        }
        // BEFEHL=halten|drauf|schonen|sammeln: what a lord calls out, two seconds after the first of them is there.
        if !l.da.is_nan() && t - l.da > 2. && !gerufen {
            gerufen = true;
            for wort in std::env::var("BEFEHL").unwrap_or_default().split('+') {
                match wort {
                    "halten" => _ = w.befehl(Befehl::Kampfart(gefecht::Kampfart::Halten)),
                    "drauf" => _ = w.befehl(Befehl::Kampfart(gefecht::Kampfart::Drauf)),
                    "schonen" => _ = w.befehl(Befehl::Schonen),
                    "sammeln" => {
                        let (ids, wo) = (w.dorf().filter(|m| w.ist_wache(m)).map(|m| m.id).collect(), w.brennpunkt());
                        _ = w.befehl(Befehl::Wache(ids, wo));
                    }
                    _ => {}
                }
            }
        }
        wund.extend(w.dorf().filter(|m| m.wund > 0).map(|m| m.id));
        l.wund = wund.len() as u32;
        // Counted from outside: who was at the bench and now runs from it.
        for m in w.dorf().filter(|m| m.drin.is_none() && !w.ist_wache(m)) {
            if let (Haltung::Rennen, Some(a), Some(h)) = (m.haltung, m.arbeit, werk.get(&m.id))
                && *h > w.zeit - 2.
            {
                verlassen.insert(a);
            }
            if matches!(m.plan.front(), Some(Tun::Tu(_, _, x)) if !matches!(x, leute::Wirkung::Nichts | leute::Wirkung::Nimm(..) | leute::Wirkung::Gib(..) | leute::Wirkung::Mittag | leute::Wirkung::Abend | leute::Wirkung::Pause | leute::Wirkung::Rein(_) | leute::Wirkung::Fallen | leute::Wirkung::Eimer(_)))
            {
                werk.insert(m.id, w.zeit);
            }
        }
        l.betriebe = verlassen.len();
        if was || l.da.is_nan() {
            zuletzt = t;
        } else if t - zuletzt > l.still {
            (l.still, l.still_ab) = (t - zuletzt, zuletzt);
        }
        l.raeuber = l.raeuber.max(koepfe as u32 - w.leute.iter().filter(|m| ist(m) && m.tot.is_none()).count() as u32);
        if w.banden.iter().find(|b| b.id == id).is_none_or(|b| b.flieht) {
            l.beute += w.banden.iter().find(|b| b.id == id).map_or(0, |b| b.beute as u32);
            l.ende = t;
            break;
        }
    }
    l.raeuber = l.raeuber.min(koepfe as u32);
    l.dorf = w.geschichte.tote - tote;
    if let (Err(e), true) = (w.bilanz(), w.bilanz() != vorher) {
        println!("Saat {saat}: BILANZ {e}");
    }
    l
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let art = a.get(1).map_or("jung", |x| x).to_string();
    let n: u64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(24);
    let text = a.get(3).map(|p| std::fs::read_to_string(p).unwrap());
    let einzeln = std::env::var("EINZELN").ok().and_then(|x| x.parse::<u64>().ok());
    if let Some(s) = einzeln {
        println!("{:?}", spiele(&art, text.as_deref(), s, true));
        return;
    }
    let naechste = AtomicU64::new(0);
    let mut alle: Vec<Lauf> = std::thread::scope(|s| {
        let h: Vec<_> = (0..std::thread::available_parallelism().map_or(3, |k| k.get().min(8)))
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(1, Relaxed);
                        if k >= n {
                            return v;
                        }
                        v.push(spiele(&art, text.as_deref(), k, false));
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|l| l.saat);
    println!("{art}: Saat Köpfe | da Wache Pfeil Treffer fällt Bruch Ende | still ab | Pfeile sitzt | Räuber tot/fort, Dorf tot, Beute, Betriebe");
    for l in &alle {
        println!(
            "{:>3} {:>2} | {:>4.0} {:>4.0} {:>4.0} {:>4.0} {:>4.0} {:>4.0} {:>4.0} | {:>4.0} {:>4.0} | {:>3} {:>3} | {} {} {} {}",
            l.saat, l.koepfe, l.da, l.wache, l.pfeil, l.treffer, l.faellt, l.bruch, l.ende, l.still, l.still_ab, l.pfeile, l.sitzt, l.raeuber, l.dorf, l.beute, l.betriebe
        );
    }
    let reihe = |f: &dyn Fn(&Lauf) -> f32| {
        let mut v: Vec<f32> = alle.iter().map(f).collect();
        let nie = v.iter().filter(|x| x.is_nan()).count();
        v.retain(|x| !x.is_nan());
        v.sort_by(f32::total_cmp);
        if v.is_empty() {
            return format!("nie in {nie}");
        }
        format!("{:.0} / {:.0} / {:.0} / {:.0}{}", v[0], v[v.len() / 2], v[v.len() * 9 / 10], v[v.len() - 1], if nie > 0 { format!(", nie in {nie}") } else { String::new() })
    };
    println!("kürzest / Mitte / 90 % / längst, ab Eintreffen am Tor:");
    println!("  Wache am Tor   {}", reihe(&|l| l.wache - l.da));
    println!("  erster Pfeil   {}", reihe(&|l| l.pfeil - l.da));
    println!("  erster Treffer {}", reihe(&|l| l.treffer - l.da));
    println!("  erster fällt   {}", reihe(&|l| l.faellt - l.da));
    println!("  Ende           {}", reihe(&|l| l.ende - l.da));
    println!("  längste Stille {}", reihe(&|l| l.still));
    println!(
        "Bruch {}, Beute {}, verwundet {}, Dorf tot {}, Räuber weg {}",
        alle.iter().filter(|l| !l.bruch.is_nan()).count(),
        alle.iter().map(|l| l.beute).sum::<u32>(),
        alle.iter().map(|l| l.wund).sum::<u32>(),
        alle.iter().map(|l| l.dorf).sum::<u32>(),
        alle.iter().map(|l| l.raeuber).sum::<u32>()
    );
}
