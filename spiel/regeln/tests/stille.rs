//! Two hours of play: always something to decide, and new things one at a time.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
use regeln::{welt::Was, *};

/// Every wait of more than three minutes, and when which building became possible.
fn zwei_stunden(saat: u64) -> (Vec<wahl::Luecke>, Vec<f64>) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let mut wahl = wahl::Wahl::neu(&w);
    let (start, mut gelesen, mut neu) = (w.zeit, 0, vec![]);
    while w.her(start) < 7205. {
        w.schritt();
        let takt = w.takt;
        if takt % 50 == 0 {
            wahl.schau(&w);
        }
        if takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let frisch = ((w.gemeldet - gelesen) as usize).min(w.meldungen.len());
        neu.extend(w.meldungen.iter().rev().take(frisch).filter(|m| matches!(m.was, Was::Neu(_))).map(|_| w.her(start)));
        gelesen = w.gemeldet;
    }
    (wahl.luecken, neu)
}
#[test]
fn nie_lange_ohne_entscheidung_und_neues_einzeln() {
    let laeufe: Vec<_> = std::thread::scope(|s| (0..8).map(|k| s.spawn(move || zwei_stunden(k))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let mut warten = 0;
    for (saat, (luecken, neu)) in laeufe.iter().enumerate() {
        for l in luecken {
            println!("Saat {saat}: {}", l.ort());
            assert!(l.dauer < 330., "Saat {saat}: {}", l.ort());
        }
        warten += (!luecken.is_empty()) as usize;
        let stunde = neu.iter().filter(|t| **t < 3600.).count();
        // The farm and its field belong together and come at the end of it.
        assert!((3..=9).contains(&stunde), "Saat {saat}: {stunde} neue Bauten in der ersten Stunde");
        assert!(neu.windows(2).all(|x| x[1] - x[0] > 60.), "Saat {saat}: zwei neue Sachen auf einmal, {neu:.0?}");
    }
    // Eleven of 96 villages waited over three minutes, the longest 305 seconds: by chance two of eight happen.
    assert!(warten <= 2, "{warten} von 8 Dörfern warten länger als drei Minuten");
}
/// In a new camp the first building stage already includes a home.
#[test]
fn die_baustufe_gilt_auch_ohne_meister() {
    let w = Welt::gegruendet(1, &gruendung::Aufbruch::vorschlag(1));
    let bauen = wahl::Wahl::neu(&w).baubar(&w);
    assert!(bauen.contains(&Art::Wohnhaus), "{bauen:?}");
    assert!(bauen.iter().all(|&a| w.erlaubt(a)));
}
/// The second saw needs a whole new hut when all three plots are taken.
/// Count that choice only if both can be paid for and boards are short.
#[test]
fn eine_volle_forsthuette_und_zu_wenig_bretter() {
    use Art::{Forsthuette, Holzfaeller, Saege};
    let mut w = Welt::neu(1);
    w.offen = wunsch::REIHE.iter().position(|&a| a == Saege).unwrap();
    let haus = w.stelle_hin(Forsthuette, [24., 14.], 0.);
    for (x, art) in [(16., Holzfaeller), (24., Saege), (32., Holzfaeller)] {
        let id = w.stelle_hin(art, [x, 21.], 0.);
        w.bau_mut(id).unwrap().an = Some(haus);
    }
    assert!(!w.nimmt_auf(Saege));
    for b in &mut w.bauten {
        b.stelle_lager(Ware::Stamm, 0);
        b.stelle_lager(Ware::Bretter, 0);
    }
    let bau = |w: &Welt| wahl::Wahl::neu(w).baubar(w).contains(&Forsthuette);
    w.bauten[0].stelle_lager(Ware::Stamm, 6);
    assert!(!bau(&w));
    w.bauten[0].einlagern(Ware::Stamm, 1);
    assert!(bau(&w));
    let ziel = w.ziel(Ware::Bretter) as u16;
    w.bauten[0].stelle_lager(Ware::Bretter, ziel);
    assert!(!bau(&w));
}
/// It pours: whoever has time stands under a roof or goes home, nobody sits down on a wet bench, and work goes on.
#[test]
fn bei_regen_unter_das_dach() {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    let (mut nass, mut sitzt, mut dach) = (0., 0., 0.);
    let ende = w.zeit + 4. * TAG as f64;
    let mut seit = 0.;
    while w.zeit < ende {
        w.schritt();
        seit = if w.regnet() { seit + SCHRITT } else { 0. };
        // Those who sat already finish their break.
        if seit > 45. {
            nass += SCHRITT;
            sitzt += w.dorf().filter(|m| m.drin.is_none() && m.haltung == leute::Haltung::Sitzen && m.wer != leute::Wer::Kind).count() as f32 * SCHRITT;
            dach += w
                .dorf()
                .filter(|m| {
                    m.drin.is_none()
                        && m.tempo == 0.
                        && w.bauten.iter().any(|b| [-1.5, 1.5, -2.3, 2.3].iter().any(|&x| abstand(b.welt([x, b.art.plan().mass[1] / 2. + 0.5]), m.ort) < 0.3))
                })
                .count() as f32
                * SCHRITT;
        }
    }
    println!("{nass:.0} s Regen, {sitzt:.0} s auf nassen Bänken, {dach:.0} s unter dem Dachrand");
    assert!(nass > 60. && dach > 30. && sitzt < nass * 0.05);
}
/// Whoever talks has somebody in front of him, and most of the time that one looks back.
#[test]
fn wer_redet_schaut_jemanden_an() {
    let (mut redet, mut allein, mut zurueck) = (0u32, 0u32, 0u32);
    for saat in [3, 8] {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        let ende = w.zeit + 5. * TAG as f64;
        while w.zeit < ende {
            for _ in 0..10 {
                w.schritt();
            }
            for m in w.dorf().filter(|m| m.haltung == leute::Haltung::Reden && m.drin.is_none() && m.seit > 1.) {
                let vor = |a: &leute::Mensch, b: Ort| {
                    let d = abstand(a.ort, b).max(0.01);
                    ((b[0] - a.ort[0]) * a.blick.sin() + (b[1] - a.ort[1]) * a.blick.cos()) / d > 0.7
                };
                let wem = w
                    .leute
                    .iter()
                    .filter(|x| x.id != m.id && x.drin.is_none() && abstand(x.ort, m.ort) < 3.2 && vor(m, x.ort))
                    .min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)));
                redet += 1;
                match wem {
                    None => allein += 1,
                    Some(x) => zurueck += vor(x, m.ort) as u32,
                }
            }
        }
    }
    println!("{redet} s Gespräch, {allein} s ins Leere, {zurueck} s mit Blick zurück");
    assert!(allein * 6 < redet && zurueck * 5 > redet * 2);
}
