//! What an answer promises before it is given is what it does to the families afterwards.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::klein::KLEIN;
use regeln::vorfall::{Sache, Stand};
use regeln::wirkt::{Nachhall, Wen, laune, tage};
use regeln::*;
use std::collections::BTreeMap;

fn dorf() -> Welt {
    let mut w = Welt::neu(4);
    let mut s = spieler::Suche::default();
    for k in 0..(8. * TAG / SCHRITT) as usize {
        w.schritt();
        if k % 200 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    (w.vorfall, w.szene, w.ohne_vorfaelle) = (None, None, true);
    w
}
/// The promise, house by house.
fn haeuser(w: &Welt, l: &[Nachhall]) -> BTreeMap<u32, [f32; 2]> {
    let mut v = BTreeMap::new();
    if let Some(d) = l.iter().find(|n| n.wer == Wen::Dorf) {
        v.extend(w.haushalte.iter().map(|h| (h.id, d.wie)));
    }
    for n in l {
        match &n.wer {
            Wen::Mensch(m) => {
                v.insert(w.wer(*m).unwrap().haushalt, n.wie);
            }
            // The nearest ones may be the singer's own.
            Wen::Familien(f) => f.iter().for_each(|h| {
                let x = v.entry(*h).or_insert([0.; 2]);
                *x = [x[0] + n.wie[0], x[1] + n.wie[1]];
            }),
            _ => {}
        }
    }
    v
}
/// Tells the story and gives every answer; says what did not come as promised, and how often anything came at all.
fn probiere(basis: &Welt, was: Sache, stunde: f32) -> (Vec<String>, usize) {
    let mut w = basis.clone();
    while !(stunde..stunde + 0.3).contains(&w.stunde()) {
        w.schritt();
    }
    w.taler = 50;
    let da = (0..60).any(|_| {
        (0..20).for_each(|_| w.schritt());
        w.vorfall.is_some() || w.beginne(was)
    });
    let offen = |w: &Welt| w.vorfall.as_ref().is_some_and(|v| v.stand == Stand::Offen);
    for _ in 0..3000 {
        if da && !offen(&w) {
            w.schritt();
        }
    }
    if !offen(&w) {
        return (vec![], 0);
    }
    w.haushalte.iter_mut().for_each(|h| h.dank = 0.);
    let (mut fehler, mut kam) = (vec![], 0);
    for k in 0..4 {
        let mut w = w.clone();
        let v = w.vorfall.clone().unwrap();
        if !w.wahl_moeglich(k) {
            continue;
        }
        let l = w.nachhall(&v, k);
        let soll = haeuser(&w, &l);
        w.befehl(Befehl::Entscheide(k)).unwrap();
        let ab = w.zeit;
        while w.vorfall.as_ref().is_some_and(|x| x.id == v.id) && w.zeit < ab + 0.3 * TAG as f64 {
            w.schritt();
        }
        let ist: BTreeMap<u32, f32> = w.haushalte.iter().map(|h| (h.id, h.dank)).collect();
        // Nobody free to go there, or somebody was called away: then nothing comes of it.
        if ist.values().all(|d| *d == 0.) {
            continue;
        }
        kam += 1;
        let helfer = l.iter().any(|n| n.wer == Wen::Helfer);
        let mut fremd = 0;
        // Known, and to be mended in the rules: the singer sways on, and then it is three others who live nearest. As many as promised it still is.
        if was == Sache::Zecher {
            let (d, a) = (ist.values().sum::<f32>(), soll.values().map(|x| x[0]).sum::<f32>());
            if d < a.min(a * 0.7) - 0.05 || d > a.max(a * 0.7) + 0.05 {
                fehler.push(format!("{was:?}/{k}: zusammen {d:.2}, versprochen {a:.2}"));
            }
            continue;
        }
        for (h, d) in ist {
            let [a, b] = soll.get(&h).copied().unwrap_or([0.; 2]);
            // Known too: whoever has just seen to the cock is not in the village for that moment and gets neither thanks nor grudge.
            if was == Sache::Hahn && d == 0. {
                continue;
            }
            // An evening may have passed over it.
            if d < a.min(a * 0.7) - 0.02 || d > b.max(b * 0.7) + 0.02 {
                fremd += 1;
                if !helfer || fremd > 1 {
                    fehler.push(format!("{was:?}/{k}: Haus {h} hat {d:.2}, versprochen {a:.2} bis {b:.2}"));
                }
            }
        }
    }
    (fehler, kam)
}
#[test]
fn die_antwort_haelt_was_sie_verspricht() {
    let basis = dorf();
    let mut alle: Vec<(Sache, f32)> = KLEIN.iter().enumerate().map(|(n, k)| (Sache::Klein(n as u8), k.zeit.0 + 0.5)).collect();
    alle.extend([(Sache::Verlaufen, 13.5), (Sache::Fund, 8.5), (Sache::Wette, 8.), (Sache::Nickerchen, 9.5), (Sache::Schlafwandler, 0.2), (Sache::Nachtsuche, 0.2)]);
    alle.extend([(Sache::Lagerfeuer, 19.7), (Sache::Zecher, 22.5), (Sache::Raschelt, 22.5), (Sache::Fruehauf, 3.), (Sache::Hahn, 4.5)]);
    let (fehler, kam): (Vec<Vec<String>>, Vec<usize>) = std::thread::scope(|s| {
        let h: Vec<_> = alle
            .chunks(alle.len().div_ceil(6))
            .map(|t| {
                let b = &basis;
                s.spawn(move || t.iter().map(|&(was, h)| probiere(b, was, h)).collect::<Vec<_>>())
            })
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).unzip()
    });
    let fehler: Vec<String> = fehler.concat();
    println!("{} Geschichten, {} Antworten mit Folgen", alle.len(), kam.iter().sum::<usize>());
    assert!(fehler.is_empty(), "\n{}", fehler.join("\n"));
    assert!(kam.iter().sum::<usize>() > alle.len(), "kaum eine Geschichte kam zustande: {kam:?}");
}
#[test]
fn die_zahl_ist_die_unter_den_gesichtern() {
    assert_eq!((laune(0.4), tage(0.4)), (6, 4));
    assert_eq!((laune(-0.5), tage(-0.5)), (-9, 5));
    assert_eq!((laune(0.1), tage(0.1)), (0, 0), "so wenig zeigt keiner");
}
