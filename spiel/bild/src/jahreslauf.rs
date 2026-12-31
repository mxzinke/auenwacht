//! Several players carry one town on for years and keep a diary: `werkzeug/jahreslauf TAGE ARTEN [STAND]`.
use crate::folgsam::gehorche;
use crate::{platzsuche, rat, texte};
use regeln::bauen::Lage;
use regeln::*;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
#[path = "../../regeln/tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;

fn lauf(art: String, stand: String, tage: u32, ziel: String) {
    platzsuche::sofort(true);
    let mut w = Welt::laden(&std::fs::read_to_string(&stand).unwrap()).unwrap();
    let mut aus = std::fs::File::create(format!("{ziel}/{art}.txt")).unwrap();
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let (start, mut tag, mut h) = (w.tag(), w.tag(), 99);
    let mut gelesen = w.gemeldet;
    let (mut raete, mut worte): (BTreeMap<String, u32>, BTreeMap<String, u32>) = Default::default();
    let (mut zuletzt, mut ruht): (String, BTreeMap<u32, (String, f64)>) = Default::default();
    let mut lagen: BTreeMap<u32, BTreeMap<String, u32>> = Default::default();
    let mut geschichten: BTreeMap<String, u32> = Default::default();
    let mut letzte = 0;
    let mut voll: BTreeMap<u32, (f64, f64)> = Default::default();
    let mut takt = 0u64;
    let mut uhr = std::time::Instant::now();
    while w.tag() < start + tage {
        w.schritt();
        takt += 1;
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu).collect::<Vec<_>>().into_iter().rev() {
            let t = format!("{:?}", m.was);
            let _ = writeln!(aus, "  M {}.{:05.2} {t} | {}", w.tag(), w.stunde(), texte::meldung(m, "").map_or("-".into(), |x| x.2));
            *worte.entry(t.split('(').next().unwrap().into()).or_default() += 1;
        }
        if let Some(v) = &w.vorfall
            && v.id != letzte
        {
            letzte = v.id;
            let n = format!("{:?}/{}", v.was, v.fassung);
            *geschichten.entry(n.clone()).or_default() += 1;
            let _ = writeln!(aus, "  G {}.{:05.2} {n} {}", w.tag(), w.stunde(), v.name);
        }
        if takt % 450 == 0 {
            let r = rat::rat(&w);
            if r.text != zuletzt {
                *raete.entry(format!("{} > {}", r.warum.1, r.was.1)).or_default() += 1;
                let _ = writeln!(aus, "  R {}.{:05.2} {} > {} | {}", w.tag(), w.stunde(), r.warum.1, r.was.1, r.text);
                zuletzt = r.text.clone();
            }
            if art.contains("vogt") {
                if let Some(e) = gehorche(&mut w, &r, false) {
                    let _ = writeln!(aus, "  T {}.{:05.2} {e:?}", w.tag(), w.stunde());
                }
            }
        }
        if takt % 200 == 0 && art.contains("fleiss") {
            spieler::regiere(&mut w, &mut s);
        }
        if takt % 50 == 0 && (7. ..18.).contains(&w.stunde()) {
            for b in w.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0) {
                *lagen.entry(b.id).or_default().entry(format!("{:?}", w.lage(b.id))).or_default() += 1;
            }
        }
        if takt % 50 == 0 {
            for b in w.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0) {
                let e = voll.entry(b.id).or_insert((w.zeit, 0.));
                if w.lage(b.id) != Lage::Voll {
                    e.0 = w.zeit;
                } else {
                    e.1 = e.1.max(w.zeit - e.0);
                }
            }
        }
        // Whoever stands outdoors on one spot for long.
        if takt % 100 == 0 {
            let mut da: BTreeMap<u32, (String, f64)> = Default::default();
            for m in &w.leute {
                let k = format!("{:?}@{:.0},{:.0} drin {:?}", m.haltung, m.ort[0], m.ort[1], m.drin);
                let seit = ruht.get(&m.id).filter(|x| x.0 == k).map_or(w.zeit, |x| x.1);
                if m.drin.is_none() && w.zeit - seit > 400. && (w.zeit - seit) % 1080. < 10. {
                    let _ =
                        writeln!(aus, "  S {}.{:05.2} {} {} {k} seit {:.0} s, tot {:?}, plan {:?}", w.tag(), w.stunde(), m.id, m.name, w.zeit - seit, m.tot(), m.plan().front());
                }
                da.insert(m.id, (k, seit));
            }
            ruht = da;
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            if h == 12 && w.tag() % 2 == 0 {
                std::fs::write(format!("{ziel}/{art}-t{}.json", w.tag()), w.speichern()).unwrap();
            }
        }
        if w.tag() != tag {
            tag = w.tag();
            let mut z = String::new();
            let kinder = w.dorf().filter(|m| m.wer == Wer::Kind).count();
            let (a, b) = w.leute.iter().fold((0, 0), |a, m| (a.0 + (m.krank() && m.tot().is_none()) as u32, a.1 + m.tot().is_some() as u32));
            let mut haus: BTreeMap<u32, u32> = Default::default();
            w.haushalte.iter().filter_map(|h| h.haus).for_each(|h| *haus.entry(h).or_default() += 1);
            let gross = w.haushalte.iter().map(|h| w.dorf().filter(|m| m.haushalt == h.id).count()).max().unwrap_or(0);
            let ohne = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
            let _ = write!(
                z,
                "D {tag} j{} | {} Leute, {kinder} Kinder, {} HH (größter {gross}), dachlos {}, leer {}, doppelt {}, ohne Arbeit {ohne} | krank {a} tot {b} | hunger {} kalt {} froh {:.2} | {} Taler, Ansehen {}, {:?}, Land {}/{} | Kasse {:?} Sold {} Burg {} offen {} |",
                w.jahreszeit(),
                w.einwohner(),
                w.haushalte.len(),
                w.haushalte.iter().filter(|h| h.haus.is_none()).count(),
                w.leere_haeuser(),
                haus.values().filter(|n| **n > 1).count(),
                w.haushalte.iter().filter(|h| h.hunger() > 0.).count(),
                w.haushalte.iter().filter(|h| h.kalt() > 0.3).count(),
                w.frohe(),
                w.taler,
                w.ansehen(),
                w.rang,
                w.land.gebiete.iter().filter(|g| g.eigen).count(),
                w.land.gebiete.len(),
                w.woche(),
                w.sold_gesamt(),
                w.unterhalt(),
                w.leute.iter().map(|m| m.offen as u32).sum::<u32>()
            );
            for x in Ware::ALLE {
                let _ = write!(z, " {} {}", x.name(), w.bestand(x));
            }
            let offen: Vec<_> = w.bauten.iter().filter(|b| !b.fertig()).map(|b| format!("{:?}{:.1}{}", b.art, b.fortschritt(), if b.abriss() { "X" } else { "" })).collect();
            let _ = write!(
                z,
                " | Bauten {} offen {offen:?} | Dinge {} Wracks {} Tragen {} Gräber {} Requisiten {} Banden {} Szenen-/Bitten {} | {:?} | {:.0} s",
                w.bauten.len(),
                w.dinge.len(),
                w.wracks.len(),
                w.tragen.len(),
                w.graeber.len(),
                w.requisiten.len(),
                w.banden.len(),
                w.bitten.len(),
                w.bilanz(),
                uhr.elapsed().as_secs_f32()
            );
            uhr = std::time::Instant::now();
            let _ = writeln!(aus, "{z}");
            println!("{art} {z}");
            if tag % 8 == 0 {
                let t = w.speichern();
                let l: serde_json::Value = serde_json::from_str(&t).unwrap();
                let mut g: Vec<(usize, String)> = l.as_object().unwrap().iter().map(|(k, v)| (v.to_string().len(), k.clone())).collect();
                g.sort();
                let _ = writeln!(aus, "  J {tag} {} Bytes: {:?}", t.len(), g.iter().rev().take(6).collect::<Vec<_>>());
                for (id, l) in &lagen {
                    if let Some(b) = w.bau(*id) {
                        let alle: u32 = l.values().sum();
                        let gut = l.get("Arbeitet").copied().unwrap_or(0) as f32 / alle as f32;
                        if b.art != Art::Acker || gut < 0.35 {
                            let _ = writeln!(
                                aus,
                                "  L {tag} {:?} {id} arbeitet {:.0} %, sonst {l:?}, Hände {}, am längsten voll {:.0} s, Lager {:?}",
                                b.art,
                                gut * 100.,
                                w.haende(*id),
                                voll.get(id).map_or(0., |v| v.1),
                                Ware::ALLE.iter().filter(|x| b.lager()[**x] > 0).map(|x| format!("{} {}", x.name(), b.lager()[*x])).collect::<Vec<_>>()
                            );
                        }
                    }
                }
                lagen.clear();
                voll.clear();
                // Loaded again it has to go on the same way.
                let (mut a, mut b) = (Welt::laden(&t).unwrap(), Welt::laden(&t).unwrap());
                let gleich = a.speichern() == t;
                (0..2000).for_each(|_| a.schritt());
                (0..2000).for_each(|_| b.schritt());
                let doppelt = a.speichern() == b.speichern();
                let mut c = w.clone();
                (0..2000).for_each(|_| c.schritt());
                let (ta, tc) = (a.speichern(), c.speichern());
                let was: Vec<String> = if ta == tc {
                    vec![]
                } else {
                    let (va, vc): (serde_json::Value, serde_json::Value) = (serde_json::from_str(&ta).unwrap(), serde_json::from_str(&tc).unwrap());
                    va.as_object().unwrap().iter().filter(|(k, v)| vc.get(k.as_str()) != Some(v)).map(|(k, _)| k.clone()).collect()
                };
                let _ = writeln!(aus, "  P {tag} geladen = gespeichert {gleich}, zweimal geladen gleich {doppelt}, geladen = weitergespielt {} {was:?}", was.is_empty());
            }
            let _ = aus.flush();
        }
    }
    let _ = writeln!(aus, "RAETE {raete:#?}\nMELDUNGEN {worte:#?}\nGESCHICHTEN {geschichten:#?}");
    let bauten = w.bauten.iter().fold(BTreeMap::<String, u32>::new(), |mut m, b| {
        *m.entry(format!("{:?}", b.art)).or_default() += 1;
        m
    });
    let _ = writeln!(
        aus,
        "BAUTEN {bauten:?}\nLAND {:?}\nADERN {:?}",
        w.land.gebiete.iter().map(|g| (g.name.clone(), g.eigen, g.lager.is_some(), g.preis)).collect::<Vec<_>>(),
        w.adern.iter().map(|a| (a.was, a.menge, format!("{:?}", a.wissen))).collect::<Vec<_>>()
    );
}
#[test]
#[ignore = "hours of play, see werkzeug/jahreslauf"]
fn jahreslauf() {
    platzsuche::sofort(true);
    let v = |n: &str, d: &str| std::env::var(n).unwrap_or(d.into());
    let arten = v("ARTEN", "nichts,vogt,fleiss,vogtfleiss");
    let f: Vec<_> = arten
        .split(',')
        .map(|a| (a.to_string(), v("STAND", ""), v("TAGE", "48").parse().unwrap(), v("ZIEL", "/tmp")))
        .map(|(a, s, t, z)| std::thread::spawn(move || lauf(a, s, t, z)))
        .collect();
    f.into_iter().for_each(|f| f.join().unwrap());
}
