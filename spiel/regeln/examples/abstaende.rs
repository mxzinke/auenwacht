//! cargo run --profile proben -p regeln --example abstaende -- STAENDE [A1 ... A10 | A5-reigen | A5-fest | A7-zug | B10 | alle]
//! One sample every tenth of a simulation second, including the opening frame.
//! Close-ups from roh-3 and roh-4, with their actual preroll and speed (probe-3 and probe-4).
//! With 'alle' also check the people outside the shot. TRACE=1 prints each position.
use regeln::{Haltung::*, Mensch, Ort, Welt, Wer, abstand, hof::Zeug, leute::Rolle};
use std::collections::{BTreeMap, HashMap, VecDeque};

const BLICKE: [(&str, Ort, f32, usize, f32, f32); 14] = [
    ("trailer-tal1", [-3., -24.], 10., 0, 4., 0.48),
    ("trailer3-baum", [-30., -35.], 5., 54, 3., 1.28),
    ("trailer3-markt", [4.2, 31.8], 8., 0, 2.5, 0.8),
    ("trailer3-lachen", [-1.6, 25.], 5., 0, 2.5, 0.68),
    ("trailer3-fest", [-3.1, 26.3], 5., 0, 2.5, 1.),
    ("trailer3-flucht", [-12., 15.], 8., 0, 1.8, 0.67),
    ("trailer3-waldrand", [78.3, -3.4], 9., 0, 1.8, 0.83),
    ("trailer-tal3", [39.3, -2.], 5., 174, 2.5, 0.76),
    ("trailer3-feuer", [-10.4, -20.6], 6., 0, 4., 0.74),
    ("trailer3-reigen", [-1.88, 24.12], 4., 0, 2.47, 0.94),
    ("trailer3-fest", [-3.1, 26.3], 5., 0, 4.13, 0.87),
    ("trailer3-alarm", [60., -6.8], 6., 0, 2., 1.92),
    ("trailer3-heimweg", [-13., 10.1], 6., 0, 2., 0.49),
    ("trailer3-fackelzug", [79.1, 29.4], 8., 0, 3.8, 0.64),
];

// Exact clearance at a corner as well as along the long edge.
fn randabstand(p: Ort, (o, w, mass): &(Ort, f32, Ort)) -> f32 {
    let (s, c) = w.sin_cos();
    let [x, z] = [0, 1].map(|i| p[i] - o[i]);
    let a = (x * c - z * s).abs() - mass[0] * 0.5;
    let b = (x * s + z * c).abs() - mass[1] * 0.5;
    a.max(0.).hypot(b.max(0.)) + a.max(b).min(0.)
}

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
        let (name, stunde) = match i {
            8 => ("A9".to_string(), Some(20.0f32)),
            9 => ("A5-reigen".to_string(), Some(21.1)),
            10 => ("A5-fest".to_string(), Some(21.3)),
            11 => ("A10".to_string(), Some(21.15)),
            12 => ("B10".to_string(), None),
            13 => ("A7-zug".to_string(), None),
            _ => (format!("A{}", i + 1), None),
        };
        if !auswahl.is_empty() && !alles && !auswahl.contains(&name) {
            continue;
        }
        let mut w = Welt::laden(&std::fs::read_to_string(format!("{ordner}/{stand}.json")).unwrap()).unwrap();
        // Spur::neu waits 20 frames. Four frames after "still" the first pause takes effect,
        // four after resuming the slate opens. At 30 fps this adds eight steps plus the run-up.
        for _ in 0..8 {
            w.schritt();
        }
        if let Some(h) = stunde {
            w.zeit = regeln::TAG as f64 * (w.tag() as f64 + h as f64 / 24.);
        }
        for _ in 0..vor + (4. * tempo / 3.) as usize {
            w.schritt();
        }
        let nah = |o| alles || abstand(mitte, o) < radius + 24.;
        let zaun: Vec<_> = w.zaeune().into_iter().filter(|z| nah(z.0)).collect();
        let hof: Vec<_> = w.bauten.iter().filter(|b| nah(b.ort)).flat_map(|b| w.hof(b)).filter(|s| s.was == Zeug::Fass).collect();
        let baeume: Vec<_> = w.land.baeume.iter().enumerate().filter(|(_, b)| nah(b.ort)).map(|(i, _)| i).collect();
        let beete: Vec<_> = w.bauten.iter().filter(|b| nah(b.ort) && w.beet(b) > 0.).map(|b| (b.garten([0., 0.]), b.dreh, regeln::hof::BEET.map(|r| 2. * r))).collect();
        let mut zaunrand = f32::INFINITY;
        let mut beetrand = f32::INFINITY;
        let mut leiter = f32::INFINITY;
        let mut tanzweg = BTreeMap::<u32, (Ort, usize, f32)>::new();
        let mut kommt = HashMap::<u32, usize>::new();
        let mut eingang = 0.0f32;
        let mut weg: HashMap<u32, VecDeque<(usize, Ort)>> = HashMap::new();
        let mut summe = BTreeMap::new();
        let mut klein = (f32::INFINITY, 0, 0);
        let mut stumpf = f32::INFINITY;
        for t in 0..=(dauer * tempo * 10.).floor() as usize {
            if t > 0 {
                let draussen: Vec<_> = w.leute.iter().filter(|m| m.drin.is_none() && (alles || abstand(m.ort, mitte) < radius)).map(|m| m.id).collect();
                w.schritt();
                for id in draussen {
                    let Some(m) = w.wer(id) else { continue };
                    if let Some(b) = m.drin.and_then(|id| w.bau(id)) {
                        let d = abstand(b.tuer(), m.ort);
                        eingang = eingang.max(d);
                        if kommt.insert(b.id, t).is_some_and(|k| t - k < 4) {
                            *summe.entry("Schwelle".to_string()).or_insert(0usize) += 1;
                            println!("{name} {t:02} Schwelle {} Haus {}", m.id, b.id);
                        }
                        if trace {
                            println!("{name} {t:02} Rein {} Haus {} Weg {d:.2}", m.id, b.id);
                        }
                    }
                }
            }
            let traeger = w.lasttraeger();
            let brunnen: Vec<_> = w.kurbeln().collect();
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
                if m.haltung == Tanzen && m.wer != Wer::Kind {
                    let (alt, takt, weg) = tanzweg.entry(m.id).or_insert((p, t, 0.));
                    if *takt + 1 == t {
                        *weg += abstand(*alt, p);
                    }
                    *takt = t;
                    *alt = p;
                }
                for &n in &leute[j + 1..] {
                    let d = abstand(p, n.ort);
                    if d < klein.0 {
                        klein = (d, m.id, n.id);
                    }
                    if (m.haltung == Jubeln || n.haltung == Jubeln) && d < if m.wer == Wer::Kind || n.wer == Wer::Kind { 0.9 } else { 1.05 } {
                        melde("Arm", format!("{} {:?} {d:.3}", n.id, n.haltung));
                    }
                    if d < mass(&w, m, n) {
                        melde("Paar", format!("{} {:?} {d:.3}", n.id, n.haltung));
                    }
                }
                let rand = if m.wer == Wer::Kind {
                    0.15
                } else if matches!(m.rolle, Rolle::Raeuber(_)) && !regeln::rammzug::an_der_ramme(m) {
                    0.75
                } else {
                    0.23
                };
                let bis_zaun = zaun.iter().map(|z| randabstand(p, z)).fold(f32::INFINITY, f32::min);
                zaunrand = zaunrand.min(bis_zaun);
                if bis_zaun < rand {
                    melde("Zaun", format!("{bis_zaun:.3}"));
                }
                let bis_beet = beete.iter().map(|z| randabstand(p, z)).fold(f32::INFINITY, f32::min);
                beetrand = beetrand.min(bis_beet);
                if bis_beet < 0. {
                    melde("Beet", format!("{bis_beet:.3}"));
                }
                if traeger.contains(&Some(m.id)) {
                    // Shoulder, half-width of the ladder and radius of the pole. Level carry only.
                    let (s, c) = m.blick.sin_cos();
                    for a in w.land.gebiete.iter().flat_map(|g| &g.marken).filter(|a| a.steht && w.karte_frei(a.ort)) {
                        let [x, z] = [0, 1].map(|k| p[k] - a.ort[k]);
                        if (x * s + z * c).abs() <= 2.25 {
                            let luft = (x * c - z * s - 0.35).abs() - 0.30 - 0.06;
                            leiter = leiter.min(luft);
                            if luft < 0. {
                                melde("Leiter", format!("{luft:.3}"));
                            }
                        }
                    }
                }
                for b in w.bauten.iter().filter(|b| abstand(b.ort, p) < 22.) {
                    if b.art == regeln::Art::Tor
                        && let Some(v) = b.wehr.as_ref().filter(|v| !v.bruch)
                    {
                        let (s, c) = b.dreh.sin_cos();
                        let [a, h] = [0, 1].map(|i| p[i] - b.ort[i]);
                        let (x, z) = (a * c - h * s, a * s + h * c);
                        if trace {
                            println!("{name} {t:02} Torort {} {x:.3} {z:.3} offen {:.3}", m.id, v.offen);
                        }
                        let blatt = if b.steht_als() > 0 { 0.22 } else { 0.04 };
                        if (regeln::ring::SPALT..=0.52).contains(&v.offen) && (z - blatt).abs() < 0.65 && (-0.58..1.4).contains(&x) && m.hoch <= 0. {
                            melde("Tor", format!("{} {x:.3} {z:.3}", b.id));
                        }
                    }
                    if b.fertig() && !b.art.offen() && !b.zeltlager && b.in_der_wand(p, 0.) {
                        melde("Wand", format!("{} {:?}", b.id, b.art));
                    }
                    if trace && m.haltung == Sicheln && b.art == regeln::Art::Acker && b.drin(p, 0.) {
                        println!("{name} {t:02} Mahd {:.3} Schnitt {:.3?}", b.mahd_bei(p), b.schnitt());
                    }
                }
                for k in &brunnen {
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
        for (id, (_, _, d)) in tanzweg {
            println!("{name} Tanzweg {id} {d:.3}");
        }
        println!("{name} Summe {summe:?} Minimum {klein:.3?} Stumpfrand {stumpf:.3} Zaunrand {zaunrand:.3} Beetrand {beetrand:.3} Leiter {leiter:.3} Tuerweg {eingang:.3}");
    }
}
