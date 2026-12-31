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
        w.bauten[0].einlagern(x, 40);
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
            while w.bau(id).unwrap().fortschritt() <= 0. {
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
        meist = meist.max(w.leute.iter().filter(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == id))).count());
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
    b.stelle_bau(0.3, None);
    b.ruhe = 30.;
    b.stelle_lager(Ware::Stamm, 4);
    b.stelle_lager(Ware::Bretter, 6);
    reif.leute.iter_mut().for_each(|m| {
        m.plan_abbrechen();
    });
    assert_eq!(reif.lage(id), Lage::Bau);
    assert_eq!(was(&reif), Some(Warten::Haende));
    reif.zeit = 0.02 * TAG as f64 + TAG as f64 * reif.tag() as f64;
    assert_eq!(was(&reif), Some(Warten::Nacht));
    let b = reif.bauten.iter_mut().find(|b| b.id == id).unwrap();
    b.stelle_lager(Ware::Stamm, 0);
    assert_eq!(was(&reif), Some(Warten::Ware(Ware::Stamm)));
    while w.bau(id).unwrap().fortschritt() < 0.05 {
        w.schritt();
    }
    assert!(!matches!(was(&w), Some(Warten::Haende | Warten::Nacht)), "daran wird gearbeitet");
}

/// A shortage stops the walls exactly where the boards are needed. Supplying
/// one bundle must be enough to finish the house, without another order.
#[test]
fn ohne_bretter_wartet_der_bau_auf_nachschub() {
    use Ware::Bretter;
    for saat in 0..4 {
        let mut w = morgen(saat);
        for b in &mut w.bauten {
            w.buch.raus[Bretter as usize] += i64::from(b.nimm_hoechstens(Bretter, u16::MAX));
        }
        let id = bau(&mut w, Art::Wohnhaus);
        for _ in 0..1200 {
            w.schritt();
        }
        let b = w.bau(id).unwrap();
        assert!(b.fortschritt() > 0. && b.fortschritt() <= 0.4 && b.fehlt(Bretter) == 6, "{saat}: {}", b.fortschritt());
        w.bilanz().unwrap();
        w.bauten[1].einlagern(Bretter, 6);
        w.buch.rein[Bretter as usize] += 6;
        let mut buendel = false;
        for _ in 0..1800 {
            w.schritt();
            for m in w.dorf().filter(|m| m.traegt() == Some((Bretter, 6))) {
                assert_ne!(m.haltung, Haltung::Rennen);
                buendel |= m.haltung == Haltung::Gehen;
            }
            if w.bau(id).unwrap().fertig() {
                break;
            }
        }
        assert!(buendel && w.bau(id).unwrap().fertig(), "Saat {saat}, Bündel {buendel}");
        w.bilanz().unwrap();
    }
}

#[path = "../examples/bautempo/messen.rs"]
mod messen;

/// One order, the same twelve valleys as in the before/after survey. First-day
/// orders start with the actual camp and cart. Every case checks the ledger.
#[test]
fn bauzeiten_im_dorf_und_im_lager() {
    use Art::*;
    pruefe_zeiten(&messen::faelle().filter(|&(_, a)| a != Stadtkirche).collect::<Vec<_>>());
}

/// All six stages with a continuous supply of materials, including nights.
#[test]
fn bauzeit_der_stadtkirche() {
    pruefe_zeiten(&[(Art::Stadtkirche.name(), Art::Stadtkirche)]);
}

fn pruefe_zeiten(faelle: &[(&str, Art)]) {
    use Art::*;

    let zeiten: Vec<_> = (5000..5012).map(|saat| messen::tal(saat, faelle)).collect();
    let mut langsam = vec![];
    for (i, &(name, art)) in faelle.iter().enumerate() {
        let ziel = match (name, art) {
            ("Erstes Haus", _) => 120.,
            ("Forstgruppe", _) => 180.,
            ("Palisade", _) => 87. / 3.,
            ("Steinmauer", _) => 31.,
            (_, Weg) => 80. / 3.,
            // With trees on the plot. On open ground it is a minute less.
            (_, Burg) => 400.,
            (_, Stadtkirche) => 14083.8 / 4.,
            (_, Glockenturm | Gaestehaus | Bergfried) => 300.,
            (_, Palas) => 400.,
            (_, Rundtuerme) => 480.,
            (_, Stadtburg) => 600.,
            (_, Brunnenhaus | Marktkreuz) => 120.,
            (_, Bauernhof | Muehle | Taverne | Marktplatz | Wachturm) => 120.,
            // Both stand far out. Over 48 valleys they take 41 to 46 s, by the dozen up to 55.
            (_, Salzerei | Ochsenstall) => 56.,
            // Its trees fall across the fence, and what lies outside is carried over.
            (_, Weide) => 50.,
            (_, a) if a.anbau() => 45.,
            // A house: twelve valleys lie between 54 and 110 s, so their mean moves by five from one change to the next.
            _ => 82.,
        };
        let werte: Vec<_> = zeiten.iter().map(|z| z[i].sekunden()).collect();
        let mittel = werte.iter().sum::<f32>() / werte.len() as f32;
        // What a village is proud of must not stand there in passing.
        let gross = matches!(art, Burg | Glockenturm | Gaestehaus) || art.burgteil();
        if mittel > ziel || gross && mittel < ziel * 0.6 || werte.iter().any(|&s| s > 2. * ziel) {
            langsam.push(format!("{name}: {mittel:.1} s, soll {ziel:.1} s, Täler ab 5000 {werte:.1?}"));
        }
    }
    assert!(langsam.is_empty(), "{}", langsam.join("\n"));
}
