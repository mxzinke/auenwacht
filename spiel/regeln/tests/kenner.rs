//! Who knows the trade may build ahead, as far as the rank reaches. Everybody else is led as before.
use regeln::bauen::Art::*;
use regeln::wunsch::{REIHE, Rang};
use regeln::*;

fn tal(kenner: bool) -> Welt {
    let mut w = Welt::neu(3);
    w.kenner = kenner;
    w
}

#[test]
fn kenner_bauen_bis_zum_rang_und_nicht_weiter() {
    let (neu, mut alt) = (tal(false), tal(true));
    assert!(!neu.erlaubt(Wohnhaus) && !neu.erlaubt(Fischer), "der Anfänger wird geführt");
    for r in Rang::ALLE {
        alt.rang = r;
        for (i, a) in REIHE.into_iter().enumerate().skip(1) {
            assert_eq!(alt.erlaubt(a), i < r.reicht(), "{a:?} als {r:?}");
        }
    }
}

/// The steward goes on introducing one thing after the other, but never what stands already.
#[test]
fn kenner_hoeren_nicht_von_dem_was_steht() {
    let mut w = tal(true);
    w.offen = REIHE.iter().position(|a| *a == Uferhaus).unwrap();
    assert!(!w.eingefuehrt(Bauernhof) && w.erlaubt(Bauernhof));
    let ort = |w: &Welt| (0..4000).map(|i| [(i % 80) as f32 * 3. - 120., (i / 80) as f32 * 5. - 120.]).find(|&o| w.pruefe(Bauernhof, o, 0.).is_ok()).unwrap();
    let o = ort(&w);
    w.befehl(Befehl::Bau { art: Bauernhof, ort: o, dreh: 0. }).expect("am ersten Morgen ein Bauplatz");
    let (mut neu, mut gelesen) = (vec![], w.gemeldet);
    for _ in 0..(4 * TAG as usize * 10) {
        w.schritt();
        neu.extend(w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize).filter_map(|m| if let welt::Was::Neu(a) = m.was { Some(a) } else { None }));
        gelesen = w.gemeldet;
    }
    assert!(!neu.contains(&Bauernhof), "{neu:?}");
    assert!(!neu.is_empty() && !w.meister_wartet().any(|m| m.art == Bauernhof), "{neu:?}");
}

/// An old save knows nothing of it and stays as it was.
#[test]
fn alte_staende_bleiben_gefuehrt() {
    let text = tal(true).speichern();
    assert!(Welt::laden(&text).unwrap().kenner, "die Wahl steht im Stand");
    let ohne = text.replacen("\"kenner\":true,", "", 1);
    assert_ne!(ohne, text);
    let w = Welt::laden(&ohne).unwrap();
    assert!(!w.kenner && !w.erlaubt(Fischer));
}
