//! DREHT=1 prints the last steps of whoever turned on the spot.
//! What an eye close by would stumble over in one day, counted: beobachte SAVE.json ...
use regeln::leute::{Fuhre, Haltung, Rolle, Tun, Wirkung};
use regeln::*;
use std::collections::BTreeMap;

fn was(m: &Mensch) -> String {
    let f = if m.fuhre == Fuhre::Hand { String::new() } else { format!("{:?}+", m.fuhre) };
    let r = match m.rolle {
        Rolle::Dorf => "",
        Rolle::Haendler(_) => "Händler ",
        Rolle::Raeuber(_) => "Räuber ",
        Rolle::Fremder => "Fremder ",
    };
    format!("{r}{f}{:?}", m.haltung)
}
#[derive(Default)]
struct Spur {
    blick: f32,
    ort: Ort,
    gedreht: f32,
    seit: f32,
    haltung: Haltung,
    wechsel: Vec<f32>,
    schritte: Vec<String>,
}
fn main() {
    for datei in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&datei).unwrap()) else { continue };
        while !(6. ..6.1).contains(&w.stunde()) {
            w.schritt();
        }
        let mut zaehl: BTreeMap<&str, BTreeMap<String, (u32, String)>> = BTreeMap::new();
        let mut spuren: BTreeMap<u32, Spur> = BTreeMap::new();
        let mut merke = |art: &'static str, wer: String, wo: String| {
            let e = zaehl.entry(art).or_default().entry(wer).or_insert((0, wo.clone()));
            e.0 += 1;
        };
        let mut sekunden = 0u32;
        let (dreht, mut gezeigt) = (std::env::var("DREHT").is_ok(), 0);
        let mut t = 0f32;
        while w.stunde() < 23. && w.stunde() >= 5.9 {
            w.schritt();
            t += SCHRITT;
            let zehntel = (t * 10.).round() as u32;
            let leute: Vec<_> = w.leute.iter().filter(|m| m.tot.is_none() && m.drin.is_none() && !Welt::oben(m) && m.gegner.is_none() && m.bahre.is_none()).collect();
            let hier = |m: &Mensch| format!("{:.2}h {} {} {:.1?} {:?}", w.stunde(), m.id, m.name, m.ort, m.plan.front());
            for m in &leute {
                let s = spuren.entry(m.id).or_insert(Spur { blick: m.blick, ort: m.ort, haltung: m.haltung, ..Default::default() });
                // Turning on the spot.
                let d = (m.blick - s.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                s.blick = m.blick;
                if abstand(m.ort, s.ort) > 0.4 || t - s.seit > 5. {
                    if s.gedreht > 7. {
                        if dreht && gezeigt < 4 {
                            gezeigt += 1;
                            println!("-- {}\n{}", hier(m), s.schritte.join("\n"));
                        }
                        merke("dreht sich (>400° in 5 s)", was(m), hier(m));
                    }
                    (s.ort, s.seit, s.gedreht) = (m.ort, t, 0.);
                    s.schritte.clear();
                }
                s.gedreht += d.abs();
                if dreht {
                    let nah = leute.iter().filter(|n| n.id != m.id).map(|n| (abstand(n.ort, m.ort), n.haltung)).min_by(|a, b| a.0.total_cmp(&b.0));
                    s.schritte.push(format!("{t:.1} {:.2?} blick {:.2} stau {} weicht {:.2} v {:.2} pfad {:.1?} nah {nah:.2?} {:?}", m.ort, m.blick, m.stau, m.weicht, m.tempo, m.pfad.last(), m.haltung));
                }
                // Fidgeting: many postures in a short time.
                if s.haltung != m.haltung {
                    s.haltung = m.haltung;
                    s.wechsel.push(t);
                    s.wechsel.retain(|x| t - x < 4.);
                    if s.wechsel.len() >= 6 {
                        merke("zappelt (6 Haltungen in 4 s)", was(m), hier(m));
                        s.wechsel.clear();
                    }
                }
            }
            if zehntel % 10 != 0 {
                continue;
            }
            sekunden += leute.len() as u32;
            for (k, m) in leute.iter().enumerate() {
                let arbeitet = matches!(m.plan.front(), Some(Tun::Tu(_, _, x)) if *x != Wirkung::Nichts);
                if !w.karte_frei(m.ort) && !arbeitet && !matches!(m.haltung, Haltung::Gehen | Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen) {
                    merke("steht im Verbauten", was(m), hier(m));
                }
                if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(m.ort, -0.15)) {
                    merke("in der Hauswand", format!("{} {}", was(m), b.art.name()), hier(m));
                }
                if !arbeitet && w.bauten.iter().any(|b| b.fertig() && b.im_garten(m.ort, -0.2)) {
                    merke("im Beet", was(m), hier(m));
                }
                if w.land.baeume.iter().any(|b| b.gefaellt.is_none() && b.wuchs > 0.5 && abstand(b.ort, m.ort) < 0.4) {
                    merke("im Baum", was(m), hier(m));
                }
                if m.haltung == Haltung::Stehen && m.seit > 8. && m.seit < 9. {
                    merke("steht 8 s nur da", format!("{} {:?}", was(m), m.plan.front().map(|t| if let Tun::Tu(_, d, x) = t { format!("{d:.0} {x:?}") } else { format!("{t:?}") })), hier(m));
                }
                if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && m.stau >= 30 {
                    merke("kommt nicht voran", was(m), hier(m));
                }
                for n in &leute[..k] {
                    if m.hand == Some(n.id) || n.hand == Some(m.id) || [m, n].iter().any(|x| matches!(x.haltung, Haltung::Umarmen | Haltung::Tanzen)) {
                        continue;
                    }
                    let d = abstand(m.ort, n.ort);
                    if d < 0.45 {
                        let mut p = [was(m), was(n)];
                        p.sort();
                        merke("Leib in Leib (<45 cm)", p.join(" / "), format!("{d:.2} m {} | {}", hier(m), hier(n)));
                    }
                }
                let (s, c) = m.blick.sin_cos();
                let bett: &[(f32, f32)] = match m.fuhre {
                    Fuhre::Hand => &[],
                    Fuhre::Karre => &[(1.25, 0.6)],
                    Fuhre::Ochse => &[],
                };
                for (l, r) in bett {
                    let o = [m.ort[0] + l * s, m.ort[1] + l * c];
                    for n in leute.iter().filter(|n| n.id != m.id && abstand(n.ort, o) < *r) {
                        merke("Leib im Karren", format!("{} / {}", was(m), was(n)), format!("{} | {}", hier(m), hier(n)));
                    }
                    if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(o, 0.1)) {
                        merke("Karren im Haus", format!("{} {}", was(m), b.art.name()), hier(m));
                    }
                }
            }
            // The real bodies of ox and wagon, also of a team whose leader is at the inn.
            for (z, [o, q]) in w.leute.iter().filter_map(|z| Some((z, z.zug?))) {
                let d = (o[0] - q[0]).atan2(o[1] - q[1]);
                let in_kasten = |p: Ort, m: Ort, vor: f32, hinten: f32, halb: f32| {
                    let (a, b) = (p[0] - m[0], p[1] - m[1]);
                    (-hinten..vor).contains(&(a * d.sin() + b * d.cos())) && (a * d.cos() - b * d.sin()).abs() < halb
                };
                if z.drin.is_none() && (in_kasten(z.ort, o, 1.75, 0.9, 0.3) || in_kasten(z.ort, q, 0.5, 2.5, 0.8)) {
                    merke("Im eigenen Gespann", was(z), hier(z));
                }
                for n in leute.iter().filter(|n| n.id != z.id) {
                    if in_kasten(n.ort, o, 1.75, 0.9, 0.4) {
                        merke("Leib im Ochsen", format!("{} / {}", was(z), was(n)), format!("{} | {}", hier(z), hier(n)));
                    }
                    if in_kasten(n.ort, q, 0.5, 2.5, 0.95) {
                        merke("Leib im Wagen", format!("{} / {}", was(z), was(n)), format!("{} | {}", hier(z), hier(n)));
                    }
                }
                for l in [0.3, -0.8, -2.2] {
                    let p = [q[0] + l * d.sin(), q[1] + l * d.cos()];
                    if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(p, 0.4)) {
                        merke("Wagen im Haus", format!("{} {}", was(z), b.art.name()), hier(z));
                        break;
                    }
                }
                for (y, [o2, q2]) in w.leute.iter().filter(|y| y.id < z.id).filter_map(|y| Some((y, y.zug?))) {
                    if abstand(q, q2) < 1.8 || abstand(o, q2) < 1.3 || abstand(o2, q) < 1.3 {
                        merke("Wagen in Wagen", format!("{} / {}", was(z), was(y)), format!("{} | {}", hier(z), hier(y)));
                    }
                }
            }
        }
        println!("## {} – {} Leute, {sekunden} Personensekunden draußen", datei.rsplit('/').next().unwrap(), w.dorf().count());
        for (art, z) in zaehl {
            let summe: u32 = z.values().map(|e| e.0).sum();
            println!("{art}: {summe}");
            let mut z: Vec<_> = z.into_iter().collect();
            z.sort_by_key(|e| std::cmp::Reverse(e.1.0));
            for (wer, (n, wo)) in z.into_iter().take(7) {
                println!("   {n:4} {wer}   z. B. {}", wo.chars().take(210).collect::<String>());
            }
        }
    }
}
