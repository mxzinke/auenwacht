//! How long a house takes, who works at it, and what it says when nobody does.
use regeln::bauen::{Lage, Warten};
use regeln::leute::{Tun, Wirkung};
use regeln::*;

/// The first morning of our own village, with goods for the first houses.
fn morgen(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.kenner = true;
    w.ohne_vorfaelle = true;
    for x in [Ware::Stamm, Ware::Bretter] {
        w.bauten[0].lager[x] += 40;
        w.buch.rein[x as usize] += 40;
    }
    while !(8. ..8.2).contains(&w.stunde()) {
        w.schritt();
    }
    w
}
fn platz(w: &Welt, art: Art) -> (Ort, f32) {
    let von = w.bauten[0].tuer();
    (0..4000)
        .map(|k| (3. + 0.03 * k as f32, k as f32 * 2.399))
        // The door looks to the castle.
        .map(|(r, a)| ([von[0] + r * a.sin(), von[1] + r * a.cos()], a + std::f32::consts::PI))
        .find(|&(o, d)| w.pruefe(art, o, d).is_ok())
        .unwrap_or_else(|| panic!("kein Platz für {art:?}"))
}
fn bau(w: &mut Welt, art: Art) -> u32 {
    let (ort, dreh) = platz(w, art);
    w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    w.bauten.last().unwrap().id
}
/// Ordered in the morning, a home or a farm stands before five minutes are over.
#[test]
fn haus_und_hof_stehen_in_fuenf_minuten() {
    for art in [Art::Wohnhaus, Art::Bauernhof] {
        let zeiten: Vec<f32> = (0..10)
            .map(|saat| {
                let mut w = morgen(saat);
                assert!(w.erlaubt(art), "{art:?} ist am ersten Morgen noch nicht frei");
                let id = bau(&mut w, art);
                // The calendar runs faster by night, so the steps are counted: that is what one waits for at the first speed.
                let mut schritte = 0u32;
                while !w.bau(id).unwrap().fertig() && schritte < 20_000 {
                    w.schritt();
                    schritte += 1;
                }
                schritte as f32 * SCHRITT
            })
            .collect();
        let mittel = zeiten.iter().sum::<f32>() / zeiten.len() as f32;
        println!("{art:?}: im Mittel {mittel:.0} s, {zeiten:.0?}");
        assert!(mittel < 300., "{art:?}: im Mittel {mittel:.0} s, {zeiten:.0?}");
    }
}
/// Four sites at once: the youngest is begun as well, long before the oldest has its roof.
#[test]
fn die_aelteste_baustelle_sperrt_keine_aus() {
    let mut spaet = vec![];
    for saat in 0..6 {
        let mut w = morgen(saat);
        let v: Vec<u32> = [Art::Bauernhof, Art::Wohnhaus, Art::Forsthuette, Art::Wohnhaus].map(|a| bau(&mut w, a)).into();
        let mut s = 0.;
        for &id in &v {
            while w.bau(id).unwrap().fortschritt <= 0. {
                w.schritt();
                s += SCHRITT;
                assert!(s < 150., "{saat}: nach {s:.0} s noch kein Spatenstich an {:?}", w.bau(id).unwrap().art);
            }
        }
        spaet.push(s);
    }
    println!("der letzte erste Spatenstich nach {spaet:.0?} s");
}
/// Six at a house, not more, and the shed is for four.
#[test]
fn sechs_haende_und_keine_sieben() {
    let mut w = morgen(3);
    let id = bau(&mut w, Art::Wohnhaus);
    let mut meist = 0;
    while !w.bau(id).unwrap().fertig() {
        w.schritt();
        meist = meist.max(w.leute.iter().filter(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == id))).count());
    }
    assert!((2..=6).contains(&meist), "{meist} zugleich am Bau");
}
/// A site on which nothing moves names what it waits for: the good, a hand, or the day.
#[test]
fn die_ruhende_baustelle_sagt_worauf_sie_wartet() {
    let mut w = morgen(2);
    let id = bau(&mut w, Art::Wohnhaus);
    let was = |w: &Welt| w.wartet_auf(w.bau(id).unwrap());
    let mut reif = w.clone();
    let b = reif.bauten.iter_mut().find(|b| b.id == id).unwrap();
    (b.fortschritt, b.ruhe) = (0.3, 30.);
    b.lager[Ware::Stamm] = 4;
    b.lager[Ware::Bretter] = 6;
    reif.leute.iter_mut().for_each(|m| m.plan.clear());
    assert_eq!(reif.lage(id), Lage::Bau);
    assert_eq!(was(&reif), Some(Warten::Haende));
    reif.zeit = 0.02 * TAG as f64 + TAG as f64 * reif.tag() as f64;
    assert_eq!(was(&reif), Some(Warten::Nacht));
    let b = reif.bauten.iter_mut().find(|b| b.id == id).unwrap();
    b.lager[Ware::Stamm] = 0;
    assert_eq!(was(&reif), Some(Warten::Ware(Ware::Stamm)));
    while w.bau(id).unwrap().fortschritt < 0.05 {
        w.schritt();
    }
    assert!(!matches!(was(&w), Some(Warten::Haende | Warten::Nacht)), "daran wird gearbeitet");
}
