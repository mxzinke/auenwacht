//! The stories carry the game: no word twice in the first four hours, each has an end, and each answer is seen.
#[path = "../../bild/src/geschichten.rs"]
#[allow(dead_code)]
mod geschichten;
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    klein::{KLEIN, Mit, S, STUMM},
    leute::Haltung,
    szene::{AUFRUF, BILDER},
    vorfall::{Fremd, Sache, Stand},
    welt::Was,
    *,
};
use std::collections::{BTreeMap, BTreeSet};

/// What one player gets to read in a stretch of time, and when.
struct Gelesen {
    worte: Vec<(f64, String)>,
    arten: Vec<(f64, Sache)>,
    plaene: Vec<u32>,
    stille: (f64, String),
}
fn spiele(saat: u64, stunden: f64, stumm: bool) -> Gelesen {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let (start, mut n) = (w.zeit, w.gemeldet);
    let mut g = Gelesen { worte: vec![], arten: vec![], plaene: vec![], stille: (0., String::new()) };
    let mut zuletzt = w.zeit;
    while w.zeit < start + stunden * 3600. {
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 && !stumm {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - n) as usize;
        n = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match &m.was {
                Was::Vorfall(Sache::Herold, _) | Was::Ausgang(Sache::Herold, ..) => {}
                Was::Vorfall(s, namen) => {
                    // Without the names: the same joke about somebody else is the same joke.
                    let _ = namen;
                    g.worte.push((m.zeit, geschichten::zettel(*s, m.nr, "{n}|{a}")));
                    g.worte.push((m.zeit, geschichten::sagt(*s, m.nr, "{n}|{a}", false)));
                    g.worte.extend((0..3).map(|k| geschichten::antwort(*s, m.nr, "{n}|{a}", k)).filter(|t| !t.is_empty()).map(|t| (m.zeit, t)));
                    g.arten.push((m.zeit / TAG as f64, *s));
                    if *s == Sache::Morgenplan {
                        g.plaene.push(w.tag());
                    }
                }
                Was::Ausgang(s, namen, k) => {
                    g.worte.extend(geschichten::ausgang(*s, m.nr, if namen.is_empty() { "" } else { "{n}|{a}" }, *k).map(|t| (m.zeit, t)));
                }
                Was::Szene(nr, _) => g.worte.push((m.zeit, geschichten::szene(*nr, m.nr, "{n}|{a}"))),
                _ => {}
            }
        }
        let nacht = !(5.5..20.).contains(&w.stunde());
        if !nacht || w.szene.is_some() || w.vorfall_offen().is_some() || w.feiert().is_some() || !w.banden.is_empty() || w.getuschel().is_some() || w.feuer.is_some() {
            zuletzt = w.zeit;
        }
        if w.tag() >= 1 && w.zeit - zuletzt > g.stille.0 {
            g.stille = (w.zeit - zuletzt, format!("Tag {} {:.1} h, {}", w.tag() + 1, w.stunde(), w.vorfall_wartet()));
        }
    }
    g
}
#[test]
fn vier_stunden_ohne_ein_wort_doppelt() {
    // One who answers and one who never does.
    let laeufe: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = [(0, false), (1, false), (2, false), (3, true)].map(|(saat, stumm)| s.spawn(move || (saat, spiele(saat, 4., stumm)))).into_iter().collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut fehler = vec![];
    for (saat, g) in &laeufe {
        let mut mal = BTreeMap::<&str, Vec<f64>>::new();
        for (t, w) in &g.worte {
            mal.entry(w).or_default().push(*t);
        }
        for (w, t) in mal.iter().filter(|(_, t)| t.len() > 1) {
            fehler.push(format!("Saat {saat}: {}-mal „{w}“ nach {:?} min", t.len(), t.iter().map(|t| (t / 60.) as u32).collect::<Vec<_>>()));
        }
        // The same kind of story rests for some days, the cock for good. In a night with nothing at all
        // one may come a night earlier, in other words.
        let mut frueher = 0;
        for (i, (tag, s)) in g.arten.iter().enumerate() {
            let pause = match s {
                Sache::Morgenplan => 1.5,
                s if s.nachts() => 2.5,
                _ => 3.2,
            };
            if let Some((vorher, _)) = g.arten[..i].iter().rev().find(|x| x.1 == *s).filter(|x| tag - x.0 < pause) {
                if s.nachts() && *s != Sache::Morgenplan && tag - vorher > 1.8 && frueher < 2 {
                    frueher += 1;
                    continue;
                }
                fehler.push(format!("Saat {saat}: {s:?} an Tag {vorher:.1} und {tag:.1}"));
            }
        }
        let abende: BTreeSet<_> = g.plaene.iter().collect();
        if abende.len() != g.plaene.len() {
            fehler.push(format!("Saat {saat}: zweimal am Abend geplant, {:?}", g.plaene));
        }
        println!("Saat {saat}: {} Geschichten, {} Worte, Pläne an {:?}, längste stille Nachtzeit {:.0} s bis {}", g.arten.len(), g.worte.len(), g.plaene, g.stille.0, g.stille.1);
        if g.stille.0 > 180. {
            fehler.push(format!("Saat {saat}: {:.0} s nichts zu sehen bis {}", g.stille.0, g.stille.1));
        }
        if g.arten.len() < 40 {
            fehler.push(format!("Saat {saat}: nur {} Geschichten", g.arten.len()));
        }
    }
    assert!(fehler.is_empty(), "\n{}", fehler.join("\n"));
}
#[test]
fn jede_geschichte_hat_ihre_worte() {
    assert_eq!(geschichten::KLEINE.len(), KLEIN.len());
    let teile = |t: &str| t.split('|').count();
    for (k, (x, w)) in KLEIN.iter().zip(geschichten::KLEINE).enumerate() {
        let enden: usize = x.antworten.iter().map(|a| a.aus.len()).sum();
        assert_eq!((teile(w.3), teile(w.4)), (x.antworten.len(), enden), "{k}: {}", w.0);
        assert!(!w.5.is_empty(), "{k}: kein Ende ohne Antwort");
        if x.mit == Mit::Keiner {
            assert!(![w.0, w.1, w.3, w.4, w.5].iter().any(|t| t.contains("{a}")), "{k}: spricht von einem, den es nicht gibt");
        } else {
            assert!(!w.2.is_empty(), "{k}: der zweite schweigt");
        }
        // Whatever the answer: somebody does something before it is over.
        for (i, a) in x.antworten.iter().enumerate() {
            let tut = a.a.iter().chain(a.b).filter(|s| !matches!(s, klein::S::Aus | klein::S::Schau(_))).count();
            assert!(tut >= 2, "{k}/{i}: man sieht nichts");
        }
    }
    for w in geschichten::ALTE.iter().map(|w| w.0).collect::<BTreeSet<_>>() {
        let n = geschichten::ALTE.iter().filter(|x| x.0 == w).count();
        assert!((0..n as u8).all(|f| geschichten::ALTE.iter().any(|x| (x.0, x.1) == (w, f))), "{w}");
    }
    let alte = [Sache::Verlaufen, Sache::Fund, Sache::Wette, Sache::Nachbar, Sache::Hochzeit, Sache::Nickerchen, Sache::Schlafwandler, Sache::Nachtsuche, Sache::Lagerfeuer, Sache::Morgenplan, Sache::Nachtwache, Sache::Zecher, Sache::Raschelt, Sache::Fruehauf, Sache::Hahn, Sache::Einkauf]
        .into_iter()
        .chain([Fremd::Spielmann, Fremd::Bader, Fremd::Soldat, Fremd::Pilger, Fremd::Gauner].map(Sache::Fremder));
    for s in alte {
        assert_eq!(geschichten::ALTE.iter().filter(|x| x.0 == s.nummer()).count(), s.fassungen() as usize, "{s:?}");
    }
    // No text stands in two places, and nobody speaks in dashes.
    let mut da = BTreeMap::new();
    for (wo, t) in geschichten::alle() {
        assert!(!t.contains('—') && !t.contains('–'), "{wo}: {t}");
        assert!(!t.contains("  ") && t.trim() == t, "{wo}: {t}");
        if let Some(vorher) = da.insert(t, wo.clone()) {
            panic!("„{t}“ steht bei {vorher} und {wo}");
        }
    }
}
/// SAAT=n looks at another village.
fn saat() -> u64 {
    std::env::var("SAAT").ok().and_then(|x| x.parse().ok()).unwrap_or(4)
}
fn dorf(saat: u64, tage: f64) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.zeit < tage * TAG as f64 {
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w
}
/// Every one of the small ones, with every answer and with none.
#[test]
fn jede_kleine_geschichte_laesst_sich_ansehen() {
    let basis = dorf(saat(), 6.);
    let nr: Vec<u8> = (0..KLEIN.len() as u8).collect();
    let fehler: Vec<String> = std::thread::scope(|s| {
        let h: Vec<_> = nr.chunks(nr.len().div_ceil(4)).map(|teil| (teil.to_vec(), basis.clone())).map(|(teil, b)| s.spawn(move || teil.into_iter().flat_map(|k| probiere(&b, k)).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    // What has nobody or no place for it in this village gets its chance in the next one.
    let (fehlt, mut fehler): (Vec<_>, Vec<_>) = fehler.into_iter().partition(|f| f.contains("kommt nicht"));
    if !fehlt.is_empty() {
        let zweites = dorf(saat() + 1, 6.);
        fehler.extend(nr.iter().filter(|&&k| fehlt.iter().any(|f| f.starts_with(&format!("{k} ")))).flat_map(|&k| probiere(&zweites, k)));
    }
    let ohne = fehler.iter().filter(|f| f.contains("kommt nicht")).count();
    println!("{}", fehler.join("\n"));
    // A trade this village does not have yet.
    assert!(ohne <= 2 && ohne == fehler.len(), "\n{}", fehler.join("\n"));
}
fn probiere(basis: &Welt, k: u8) -> Vec<String> {
    let x = &KLEIN[k as usize];
    let mut w = basis.clone();
    w.vorfall = None;
    w.szene = None;
    w.ohne_vorfaelle = true;
    // To the hour it belongs to.
    let ziel = x.zeit.0 + 0.7;
    while !(ziel..ziel + 0.2).contains(&w.stunde()) {
        w.schritt();
    }
    w.taler = 50;
    w.vorgeschichte(k);
    let mut fehler = vec![];
    let geht = (0..40).any(|_| {
        (0..20).for_each(|_| w.schritt());
        w.vorfall.is_none() && w.beginne(Sache::Klein(k)) || w.vorfall.is_some()
    });
    if !geht {
        return vec![format!("{k} kommt nicht zustande: {}", geschichten::KLEINE[k as usize].0)];
    }
    let id = w.vorfall.as_ref().unwrap().id;
    let offen = |w: &Welt| w.vorfall.as_ref().is_some_and(|v| v.id == id && v.stand == Stand::Offen);
    for _ in 0..1500 {
        if !offen(&w) {
            w.schritt();
        }
    }
    if !offen(&w) {
        return vec![format!("{k} wird nie gefragt: {:?}", w.vorfall)];
    }
    for a in 0..=x.antworten.len() as u8 {
        let mut w = w.clone();
        let n = w.gemeldet;
        let stumm = a == x.antworten.len() as u8;
        if !stumm && w.befehl(Befehl::Entscheide(a)).is_err() {
            continue;
        }
        let v = w.vorfall.clone().unwrap();
        let ab = w.zeit;
        let (mut tut, mut ende) = (BTreeSet::new(), None);
        while ende.is_none() && w.zeit < ab + 260. {
            w.schritt();
            for id in [Some(v.mensch), v.zweiter].into_iter().flatten() {
                tut.extend(w.wer(id).filter(|m| m.drin.is_none()).map(|m| format!("{:?}", m.haltung)));
            }
            let neu = (w.gemeldet - n) as usize;
            ende = w.meldungen.iter().rev().take(neu).find_map(|m| if let Was::Ausgang(Sache::Klein(x), _, wie) = m.was { (x == k).then_some((m.zeit - ab, wie)) } else { None });
        }
        match ende {
            None => fehler.push(format!("{k}/{a} endet nicht: {:?}", w.vorfall)),
            Some((_, wie)) if stumm != (wie == STUMM as i32) => fehler.push(format!("{k}/{a}: Ende {wie}")),
            Some((t, _)) if !stumm && t > 105. => fehler.push(format!("{k}/{a}: erst nach {t:.0} s, {tut:?}")),
            _ if !stumm && tut.iter().filter(|h| *h != "Stehen").count() == 0 => fehler.push(format!("{k}/{a}: keiner tut etwas")),
            _ => {}
        }
        if let Err(e) = w.bilanz() {
            fehler.push(format!("{k}/{a}: {e}"));
        }
    }
    fehler
}
/// Whoever is read to does not walk away in the middle of the sentence.
#[test]
fn beim_lesen_laeuft_keine_frist() {
    let mut w = dorf(2, 1.4);
    w.vorfall = None;
    let k = (0..KLEIN.len() as u8).find(|&k| KLEIN[k as usize].nach.is_none() && KLEIN[k as usize].zeit.0 < 10. && KLEIN[k as usize].zeit.1 > 16. && w.beginne(Sache::Klein(k))).unwrap();
    while w.vorfall_offen().is_none() {
        w.schritt();
    }
    w.ohne_vorfaelle = true;
    let mensch = w.vorfall.as_ref().unwrap().mensch;
    w.liest = Some(mensch);
    (0..4000).for_each(|_| w.schritt());
    assert!(w.vorfall_offen().is_some(), "die Frage ist beim Lesen verfallen");
    // The card is closed: the time that was left is still left, and then it ends in words.
    w.liest = None;
    (0..200).for_each(|_| w.schritt());
    assert!(w.vorfall_offen().is_some());
    let n = w.gemeldet;
    (0..2000).for_each(|_| w.schritt());
    assert!(w.vorfall.is_none());
    let neu = (w.gemeldet - n) as usize;
    assert!(w.meldungen.iter().rev().take(neu).any(|m| m.was == Was::Ausgang(Sache::Klein(k), if let Was::Ausgang(_, n, _) = &m.was { n.clone() } else { String::new() }, STUMM as i32)));
}
/// Somebody goes for the bucket, pours it, and the sleeper is on his feet.
#[test]
fn der_eimer_trifft() {
    for saat in 0..3 {
        let mut w = dorf(saat, 2.4);
        w.vorfall = None;
        w.ohne_vorfaelle = true;
        while !(0..10).any(|_| w.beginne(Sache::Nickerchen)) {
            w.schritt();
        }
        while w.vorfall_offen().is_none() && w.vorfall.is_some() {
            w.schritt();
        }
        let v = w.vorfall.clone().unwrap();
        w.befehl(Befehl::Entscheide(2)).unwrap();
        let (mut eimer, mut guss, mut wach) = (false, false, false);
        for _ in 0..1200 {
            w.schritt();
            eimer |= w.leute.iter().any(|m| m.eimer && m.guss && m.drin.is_none());
            guss |= w.leute.iter().any(|m| m.haltung == Haltung::Giessen && abstand(m.ort, v.ort) < 2.5);
            wach |= guss && w.wer(v.mensch).unwrap().haltung == Haltung::Aufschrecken;
        }
        assert!(eimer && guss && wach, "Saat {saat}: Eimer {eimer}, Guss {guss}, wach {wach}");
    }
}
/// Every scene of the night is played to its end by both of them.
#[test]
fn jede_nachtszene_wird_gespielt() {
    let basis = dorf(saat(), 6.);
    let fehler: Vec<String> = std::thread::scope(|s| {
        let h: Vec<_> = (0..4).map(|t| (t, basis.clone())).map(|(t, b)| s.spawn(move || (t..AUFRUF as usize).step_by(4).flat_map(|k| spiele_szene(&b, k)).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("{}", fehler.join("\n"));
    assert!(fehler.iter().all(|f| f.contains("niemand")) && fehler.len() <= 2, "\n{}", fehler.join("\n"));
}
fn spiele_szene(basis: &Welt, k: usize) -> Vec<String> {
    let b = &BILDER[k];
    let mut w = basis.clone();
    (w.vorfall, w.szene, w.ohne_vorfaelle) = (None, None, true);
    while w.feier.is_some() || !(b.zeit.0 + 0.3..b.zeit.0 + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    let geht = (0..30).any(|_| {
        (0..20).for_each(|_| w.schritt());
        w.szene_beginnt(k as u8, 0, None)
    });
    if !geht {
        return vec![format!("{k}: niemand dafür da")];
    }
    let s = w.szene.clone().unwrap();
    let ab = w.zeit;
    let mut tut = [BTreeSet::new(), BTreeSet::new()];
    while w.szene.is_some() {
        w.schritt();
        for (t, id) in tut.iter_mut().zip([Some(s.mensch), s.zweiter]) {
            // Out of bed one stretches behind the window.
            t.extend(id.and_then(|id| w.wer(id)).filter(|m| m.drin.is_none() || m.haltung == Haltung::Strecken).map(|m| format!("{:?}", m.haltung)));
        }
    }
    let soll = |p: &[S]| p.iter().filter_map(|s| match s { S::Tu(h, _) => Some(format!("{h:?}")), S::Guss => Some("Giessen".into()), S::Umarme => Some("Umarmen".into()), _ => None }).collect::<BTreeSet<_>>();
    let mut fehler = vec![];
    for (wer, (t, p)) in ["erste", "zweite"].iter().zip(tut.iter().zip([b.a, b.b])) {
        let fehlt: Vec<_> = soll(p).difference(t).cloned().collect();
        if !fehlt.is_empty() {
            fehler.push(format!("{k}: der {wer} tut nie {fehlt:?}, nur {t:?}, Ende nach {:.0} s", w.zeit - ab));
        }
    }
    fehler
}
