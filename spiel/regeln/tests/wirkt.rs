//! What an answer promises before it is given is what it does to the families afterwards.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::dank::Zug;
use regeln::klein::KLEIN;
use regeln::leute::Wer;
use regeln::vorfall::{Sache, Stand};
use regeln::wirkt::{Nachhall, UNSICHTBAR, Wen, laune, tage};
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
    w.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(h.laune(), 0., h.verdrossen()));
    w.bitten.clear();
    w.nichts_offen();
    let bekam = |w: &Welt| w.woche()[kasse::Posten::Dank as usize];
    let (mut fehler, mut kam) = (vec![], 0);
    for k in 0..4 {
        let mut w = w.clone();
        let v = w.vorfall.clone().unwrap();
        if !w.wahl_moeglich(k) {
            continue;
        }
        let l = w.nachhall(&v, k);
        let soll = haeuser(&w, &l);
        let vorher = w.clone();
        w.befehl(Befehl::Entscheide(k)).unwrap();
        let ab = w.zeit;
        while w.vorfall.as_ref().is_some_and(|x| x.id == v.id) && w.zeit < ab + 0.3 * TAG as f64 {
            w.schritt();
        }
        let ist: BTreeMap<u32, f32> = w.haushalte.iter().map(|h| (h.id, h.dank())).collect();
        // Nobody free to go there, or somebody was called away: then nothing comes of it.
        if ist.values().all(|d| *d == 0.) {
            continue;
        }
        kam += 1;
        let helfer = l.iter().any(|n| n.wer == Wen::Helfer);
        let mut fremd = 0;
        // Thalers as well: what is certain comes, and never more than what may be. Somebody walking in his sleep may step on a coin.
        let zahl = |fest: bool| w.zuege(&v, k).iter().filter(|x| x.1 == fest).filter_map(|x| if let Zug::Taler(n) = x.0 { Some(n) } else { None }).sum::<i32>();
        let (fest, dazu, taler) = (zahl(true), zahl(false), bekam(&w) - bekam(&vorher));
        // At midnight the oldest day drops out of the book.
        if w.tag() == vorher.tag() && (taler < fest || taler > fest + dazu && was != Sache::Schlafwandler) {
            fehler.push(format!("{was:?}/{k}: {taler:+} Taler, versprochen {fest:+} und vielleicht {dazu:+}"));
        }
        for (h, d) in ist {
            // What is too little to be seen is not promised, but it may come: a whole village shakes its head for a moment.
            let [a, b] = soll.get(&h).copied().unwrap_or([-UNSICHTBAR, UNSICHTBAR]);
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
/// With or without a feast the two are thankful, and as much as was said.
#[test]
fn ein_brautpaar_dankt_wie_versprochen() {
    let mut w = dorf();
    let bier = w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap();
    bier.einlagern(Ware::Bier, 6);
    w.buch.rein[Ware::Bier as usize] += 6;
    let mut haus = vec![];
    for m in w.leute.iter_mut().filter(|m| m.wer == Wer::Kind) {
        if haus.len() < 2 && !haus.contains(&m.haushalt) {
            haus.push(m.haushalt);
            m.wer = if haus.len() == 1 { Wer::Mann } else { Wer::Frau };
        }
    }
    while !(14. ..15.).contains(&w.stunde()) {
        w.schritt();
    }
    for _ in 0..3000 {
        if w.vorfall.is_none() {
            w.beginne(Sache::Hochzeit);
        }
        if w.vorfall_offen().is_none() {
            w.schritt();
        }
    }
    let v = w.vorfall_offen().expect("keiner heiratet").clone();
    for k in 0..2 {
        let mut w = w.clone();
        let l = w.nachhall(&v, k);
        assert_eq!(l.iter().map(|n| n.wer.clone()).collect::<Vec<_>>(), [Wen::Mensch(v.mensch), Wen::Mensch(v.zweiter.unwrap())]);
        let alt = w.haushalte.iter().map(|h| h.id).max().unwrap();
        w.befehl(Befehl::Entscheide(k)).unwrap();
        let paar = |w: &Welt| w.wer(v.mensch).unwrap().haushalt;
        let ab = w.zeit;
        // Asked late, they marry on the morrow.
        while k == 0 && paar(&w) <= alt && w.zeit < ab + 1.6 * TAG as f64 {
            w.schritt();
        }
        assert!(paar(&w) > alt, "Antwort {k}: kein neuer Haushalt");
        let d = w.haushalt(paar(&w)).unwrap().dank();
        assert!((d - l[0].wie[0]).abs() < 0.01, "Antwort {k}: {d:.2}, versprochen {:?}", l[0].wie);
    }
}
#[test]
fn die_zahl_ist_die_unter_den_gesichtern() {
    assert_eq!((laune(0.4), tage(0.4)), (6, 4));
    assert_eq!((laune(-0.5), tage(-0.5)), (-9, 5));
    assert_eq!((laune(0.1), tage(0.1)), (0, 0), "so wenig zeigt keiner");
}
