//! cargo run --profile proben -p regeln --example abstaende -- STAENDE [A1 ... A8 | alle]
//! One sample every tenth of a simulation second, including the opening frame.
//! The eight close-ups of roh-3, with their actual preroll and speed (probe-3/*.spur).
//! With 'alle' also check the people outside the shot. TRACE=1 prints each position.
use regeln::{Haltung::*, Mensch, Ort, Welt, Wer, abstand, hof::Zeug, leute::Rolle};
use std::collections::{BTreeMap, HashMap, VecDeque};

const BLICKE: [(&str, Ort, f32, usize, f32, f32); 8] = [
    ("trailer-tal1", [-3., -24.], 10., 0, 4., 0.48),
    ("trailer3-baum", [-30., -35.], 5., 54, 3., 1.28),
    ("trailer3-markt", [4.2, 31.8], 8., 0, 2.5, 0.8),
    ("trailer3-lachen", [-1.6, 25.], 5., 0, 2.5, 0.68),
    ("trailer3-fest", [-3.1, 26.3], 5., 0, 2.5, 1.),
    ("trailer3-flucht", [-12., 15.], 8., 0, 1.8, 0.67),
    ("trailer3-waldrand", [78.3, -3.4], 9., 0, 1.8, 0.83),
    ("trailer-tal3", [39.3, -2.], 5., 174, 2.5, 0.76),
];

fn mass(w: &Welt, a: &Mensch, b: &Mensch) -> f32 {
    if a.gegner == Some(b.id) || b.gegner == Some(a.id) || a.haltung == Umarmen && b.haltung == Umarmen {
        0.3
    } else if w.tragen.iter().any(|t| t.da && t.helfer.is_some_and(|p| p.contains(&a.id) && p.contains(&b.id))) {
        1.6
    } else if a.wer == Wer::Kind || b.wer == Wer::Kind {
        0.35
    } else if a.haltung == Tanzen && b.haltung == Tanzen {
        0.8
    } else {
        0.45
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let ordner = args.next().expect("Pfad zum Ordner mit den Spielständen");
    let auswahl: Vec<_> = args.collect();
    let alles = auswahl.iter().any(|s| s == "alle");
    let trace = std::env::var_os("TRACE").is_some();
    for (i, (stand, mitte, radius, vor, dauer, tempo)) in BLICKE.into_iter().enumerate() {
        let name = format!("A{}", i + 1);
        if !auswahl.is_empty() && !alles && !auswahl.contains(&name) {
            continue;
        }
        let mut w = Welt::laden(&std::fs::read_to_string(format!("{ordner}/{stand}.json")).unwrap()).unwrap();
        // Spur::neu waits 20 frames. Four frames after "still" the first pause takes effect,
        // four after resuming the slate opens. At 30 fps this adds eight steps plus the run-up.
        for _ in 0..vor + 8 + (4. * tempo / 3.) as usize {
            w.schritt();
        }
        let nah = |o| alles || abstand(mitte, o) < radius + 24.;
        let zaun: Vec<_> = w.zaeune().into_iter().filter(|z| nah(z.0)).collect();
        let hof: Vec<_> = w.bauten.iter().filter(|b| nah(b.ort)).flat_map(|b| w.hof(b)).filter(|s| s.was == Zeug::Fass).collect();
        let baeume: Vec<_> = w.land.baeume.iter().enumerate().filter(|(_, b)| nah(b.ort)).map(|(i, _)| i).collect();
        let mut weg: HashMap<u32, VecDeque<(usize, Ort)>> = HashMap::new();
        let mut summe = BTreeMap::new();
        let mut klein = (f32::INFINITY, 0, 0);
        let mut stumpf = f32::INFINITY;
        for t in 0..=(dauer * tempo * 10.).floor() as usize {
            if t > 0 {
                w.schritt();
            }
            let leute: Vec<_> =
                w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && m.bahre.is_none() && !Welt::oben(m) && (alles || abstand(m.ort, mitte) < radius)).collect();
            for (j, &m) in leute.iter().enumerate() {
                let p = m.ort;
                let mut melde = |art: &str, info: String| {
                    *summe.entry(art.to_string()).or_insert(0usize) += 1;
                    println!("{name} {t:02} {art} {} {} {:?} {p:.2?} {info}", m.id, m.name, m.haltung);
                };
                if trace {
                    println!(
                        "{name} {t:02} Ort {} {} {:?} {p:.3?} v={:.2} seit={:.2} stau={} blick={:.2} ziel={:.2?}",
                        m.id,
                        m.name,
                        m.haltung,
                        m.tempo,
                        m.seit,
                        m.stau(),
                        m.blick,
                        m.pfad().last()
                    );
                }
                for &n in &leute[j + 1..] {
                    let d = abstand(p, n.ort);
                    if d < klein.0 {
                        klein = (d, m.id, n.id);
                    }
                    if d < mass(&w, m, n) {
                        melde("Paar", format!("{} {:?} {d:.3}", n.id, n.haltung));
                    }
                }
                let rand = if m.wer == Wer::Kind {
                    0.15
                } else if matches!(m.rolle, Rolle::Raeuber(_)) && !regeln::rammzug::an_der_ramme(m) {
                    0.43
                } else {
                    0.23
                };
                if let Some(z) = zaun.iter().find(|&&(o, w, mass)| regeln::weg::kreuzt(p, p, &(o, w, mass.map(|l| l + 2. * rand)))) {
                    melde("Zaun", format!("{z:.2?}"));
                }
                for b in w.bauten.iter().filter(|b| abstand(b.ort, p) < 22.) {
                    if b.im_garten(p, 0.) && w.beet(b) > 0. {
                        melde("Beet", b.id.to_string());
                    }
                    if b.fertig() && !b.art.offen() && !b.zeltlager && b.in_der_wand(p, 0.) {
                        melde("Wand", format!("{} {:?}", b.id, b.art));
                    }
                    if trace && m.haltung == Sicheln && b.art == regeln::Art::Acker && b.drin(p, 0.) {
                        println!("{name} {t:02} Mahd {:.3} Schnitt {:.3?}", b.mahd_bei(p), b.schnitt());
                    }
                }
                for k in w.kurbeln() {
                    if abstand(k.brunnen, p) < 1.25 + rand {
                        melde("Brunnen", format!("{:.2?}", k.brunnen));
                    }
                }
                for a in w.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.was == regeln::fest::Festding::Tisch && a.stand > 0.) {
                    if abstand(a.ort, p) < 0.763 + rand {
                        melde("Fasstisch", format!("{:.2?}", a.ort));
                    }
                }
                for s in &hof {
                    if abstand(s.ort, p) < s.was.mass()[0] * 0.5 + rand {
                        melde("Fass", format!("{:.2?}", s.ort));
                    }
                }
                for &k in &baeume {
                    let b = &w.land.baeume[k];
                    if let Some(b) = b.stumpf.as_deref().or_else(|| b.gefaellt.map(|_| b)) {
                        let d = abstand(b.ort, p) - b.dicke();
                        stumpf = stumpf.min(d);
                        if d < rand {
                            melde("Stumpf", format!("{k} {d:.3}"));
                        }
                    }
                }
                let spur = weg.entry(m.id).or_default();
                if !matches!(m.haltung, Gehen | Rennen) || spur.back().is_some_and(|(k, _)| *k + 1 != t) {
                    spur.clear();
                }
                if matches!(m.haltung, Gehen | Rennen) {
                    spur.push_back((t, p));
                    if spur.len() > 5 && abstand(spur.pop_front().unwrap().1, p) < 0.08 {
                        melde("Still", format!("{:?}", m.wer));
                    }
                }
            }
        }
        println!("{name} Summe {summe:?} Minimum {klein:.3?} Stumpfrand {stumpf:.3}");
    }
}
