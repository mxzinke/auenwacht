//! Where everybody is through the day, and how many of them the middle view shows: wo SAVE.json … (TAGE=2, WER=1 names the idle ones indoors)
#[path = "../tests/hilfe/ausblick.rs"]
mod ausblick;
use regeln::leute::{Haltung, Tun, Wirkung};
use regeln::*;
use std::collections::BTreeMap;

/// What somebody is about, in a word.
fn treibt(w: &Welt, m: &Mensch) -> &'static str {
    let arbeitet = m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, x) if !matches!(x, Wirkung::Nichts | Wirkung::Rein(_) | Wirkung::Eimer(_) | Wirkung::Anrede(..) | Wirkung::Mittag | Wirkung::Abend | Wirkung::Pause | Wirkung::AnHand(_) | Wirkung::Gefangen(_) | Wirkung::Prost(_) | Wirkung::Zeche)));
    let daheim = |id: u32| w.haushalt(m.haushalt).and_then(|h| h.haus).unwrap_or(w.bauten[0].id) == id;
    match m.drin {
        Some(id) if daheim(id) && m.haltung == Haltung::Liegen => "Bett",
        Some(id) if daheim(id) => "daheim",
        Some(_) => "Betrieb innen",
        None if m.eimer => "Wasser",
        None if m.traegt.is_some() => "trägt",
        None if m.wer == Wer::Kind => "Kind draußen",
        None if arbeitet => "Arbeit draußen",
        None if m.tempo > 0. => "geht müßig",
        None if m.auf_bank() => "Bank",
        None if matches!(m.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen) => "redet",
        None => "steht sonst",
    }
}
fn main() {
    let tage = std::env::var("TAGE").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    for datei in std::env::args().skip(1) {
        let mut w = match datei.strip_prefix("neu") {
            Some(s) => Welt::neu(s.parse().unwrap_or(4)),
            None => Welt::laden(&std::fs::read_to_string(&datei).unwrap()).unwrap(),
        };
        w.ohne_vorfaelle = true;
        // SICHT="X Z TURN DISTANCE" [UM=hour]: who is in this one picture and where, 1440 by 900.
        if let Ok(s) = std::env::var("SICHT") {
            if let Some(h) = std::env::var("UM").ok().and_then(|x| x.parse::<f32>().ok()) {
                while !(h..h + 0.1).contains(&w.stunde()) {
                    w.schritt();
                }
            }
            let z: Vec<f32> = s.split(' ').filter_map(|x| x.parse().ok()).collect();
            for (m, o, zu) in ausblick::im_rahmen(&w, [z[0], z[1]], z[2], z[3]) {
                println!(
                    "{:4.0} {:4.0} {} {} {:?} {:?} {} {:.0?}",
                    o[0] * 1440.,
                    o[1] * 900.,
                    if zu { "verdeckt" } else { "offen   " },
                    m.id,
                    m.wer,
                    m.haltung,
                    treibt(&w, m),
                    m.ort
                );
            }
            continue;
        }
        println!(
            "{datei}: {} Leute, davon {} Kinder, {} ohne Stelle",
            w.einwohner(),
            w.dorf().filter(|m| m.wer == Wer::Kind).count(),
            w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count()
        );
        for _ in 0..tage {
            while w.stunde() > 1. {
                w.schritt();
            }
            println!("Tag {} Jahreszeit {}{}", w.tag() + 1, w.jahreszeit(), if w.fremder_markt() { " MARKT" } else { "" });
            for h in 6..22 {
                while (w.stunde() as i32) < h {
                    w.schritt();
                }
                // STAENDE=DIR keeps the village as it is at each full hour, to be looked at.
                if let Ok(d) = std::env::var("STAENDE") {
                    let name = std::path::Path::new(&datei).file_stem().unwrap().to_string_lossy().into_owned();
                    std::fs::write(format!("{d}/{name}-{}-{h}.json", w.tag() + 1), w.speichern()).unwrap();
                }
                let mut n: BTreeMap<&str, f32> = BTreeMap::new();
                let (mut bild, mut nah, mut regen, mut proben) = ([0f32; 3], 0., 0., 0.);
                let mut wer: BTreeMap<String, usize> = BTreeMap::new();
                while w.stunde() as i32 == h {
                    for _ in 0..90 {
                        w.schritt();
                    }
                    proben += 1.;
                    let kerne = ausblick::kerne(&w);
                    // The well and the square from all sides, and the well as the game opens.
                    for (k, o) in [kerne[0], *kerne.last().unwrap()].into_iter().enumerate() {
                        bild[k] += ausblick::im_mittel(&w, o);
                    }
                    bild[2] += ausblick::sichtbar(&w, kerne[0], 0.35, 60.).len() as f32;
                    regen += w.regnet() as u8 as f32;
                    for m in w.dorf() {
                        *n.entry(treibt(&w, m)).or_default() += 1.;
                        nah += (m.drin.is_none() && abstand(m.ort, kerne[0]) < 32.) as u8 as f32;
                        // WOHIN: what the idle walkers are on their way to.
                        if std::env::var_os("WOHIN").is_some() && treibt(&w, m) == "geht müßig" {
                            let ziel = m.plan.iter().find_map(|t| if let Tun::Geh(o) | Tun::Renn(o) = t { Some(abstand(*o, m.ort)) } else { None }).unwrap_or(0.);
                            let was = m
                                .plan
                                .iter()
                                .find_map(|t| if let Tun::Tu(h, _, x) = t { Some(format!("{h:?}/{x:?}").chars().take(24).collect::<String>()) } else { None })
                                .unwrap_or_default();
                            *wer.entry(format!("{was}{}", if ziel > 25. { " weit" } else { "" })).or_default() += 1;
                        }
                        if m.drin.is_some() && std::env::var_os("WER").is_some() {
                            let beruf = m.arbeit.and_then(|a| w.bau(a)).map_or("frei".into(), |b| format!("{:?}", b.art));
                            *wer.entry(format!("{beruf}/{:?}{}", m.haltung, if m.krank { "/krank" } else { "" })).or_default() += 1;
                        }
                    }
                }
                let mut v: Vec<_> = n.into_iter().map(|(k, z)| (k, z / proben)).filter(|x| x.1 >= 0.5).collect();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                let zeile = v.iter().map(|(k, z)| format!("{k} {z:.0}")).collect::<Vec<_>>().join(", ");
                println!(
                    "{h:2} Uhr: im Bild {:4.1} Markt {:4.1} Anfang {:4.1} | im Kern draußen {:4.1}{} | {zeile}",
                    bild[0] / proben,
                    bild[1] / proben,
                    bild[2] / proben,
                    nah / proben,
                    if regen > proben / 2. { " REGEN" } else { "" }
                );
                if !wer.is_empty() {
                    let mut v: Vec<_> = wer.into_iter().collect();
                    v.sort_by_key(|x| std::cmp::Reverse(x.1));
                    println!("         {}", v.iter().take(10).map(|(k, z)| format!("{k} {:.1}", *z as f32 / proben)).collect::<Vec<_>>().join(", "));
                }
            }
        }
    }
}
