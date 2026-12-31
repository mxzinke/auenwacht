//! Want, death and rescue: just, seen in time, and never hopeless while something lies in the store.
use regeln::leute::{Fuhre, Rolle};
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, Bitte, Stand};
use regeln::*;

/// The second winter day.
const ZWEITER: f64 = kalender::im_jahre(0, kalender::WINTER + 1) as f64;
/// Two families under their own roofs, the others in the hall, and nothing left anywhere.
fn winter(saat: u64) -> (Welt, Vec<u32>) {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.zeit = (ZWEITER + 9. / 24.) * TAG as f64;
    leeren(&mut w);
    let ids: Vec<u32> = w.haushalte.iter().map(|h| h.id).collect();
    for m in &mut w.leute {
        m.plan_abbrechen();
        m.pfad_nehmen(vec![]);
        m.fuhre = Fuhre::Hand;
        m.hergeben();
    }
    (w, ids)
}
fn leeren(w: &mut Welt) {
    for x in [Ware::ESSEN.as_slice(), &[Ware::Brennholz, Ware::Kohle, Ware::Korn, Ware::Mehl]].concat() {
        for b in &mut w.bauten {
            b.stelle_lager(x, 0);
        }
        w.dinge.retain(|d| d.ware != x);
        for m in &mut w.leute {
            if m.traegt().is_some_and(|t| t.0 == x) {
                m.hergeben();
            }
        }
        w.buch.raus[x as usize] = w.buch.rein[x as usize];
    }
}
fn fuelle(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].einlagern(x, n);
    w.buch.rein[x as usize] += n as i64;
}
fn haus(w: &mut Welt, h: u32, neben: Ort) -> u32 {
    w.offen = 20;
    let ort = (0..3600)
        .map(|k| [(k % 60) as f32 * 2. - 60., (k / 60) as f32 * 2. - 60.])
        .filter(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok())
        .min_by(|a, b| abstand(*a, neben).total_cmp(&abstand(*b, neben)))
        .unwrap();
    let id = w.stelle_hin(Art::Wohnhaus, ort, 0.);
    w.haushalte.iter_mut().find(|x| x.id == h).unwrap().haus = Some(id);
    id
}
fn stunden(w: &mut Welt, h: f32, mut sieht: impl FnMut(&Welt)) {
    let ziel = w.zeit + (h * TAG / 24.) as f64;
    while w.zeit < ziel {
        w.schritt();
        sieht(w);
    }
}
fn tot(w: &mut Welt, id: u32) {
    let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
    m.erkranken();
    m.arbeit = None;
    w.sterben(id, regeln::welt::Tod::Kaelte);
}
#[test]
fn kranke_bekommen_holz_und_suppe_gebracht() {
    let (mut w, ids) = winter(7);
    let h = ids[0];
    let id = haus(&mut w, h, [-18., 18.]);
    let mitte = w.bau(id).unwrap().ort;
    for m in w.leute.iter_mut().filter(|m| m.haushalt == h) {
        m.erkranken();
        (m.drin, m.ort) = (Some(id), mitte);
    }
    let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
    x.stelle_not(4.9, 4.5);
    x.feuer_loeschen();
    fuelle(&mut w, Ware::Brennholz, 300);
    fuelle(&mut w, Ware::Kohl, 100);
    let mut traeger = std::collections::HashSet::new();
    let koepfe = w.einwohner();
    stunden(&mut w, 96., |w| {
        w.bilanz().unwrap();
        for m in w.leute.iter().filter(|m| m.haushalt != h && m.traegt().is_some_and(|t| matches!(t.0, Ware::Brennholz | Ware::Kohl))) {
            if m.plan().iter().any(|t| matches!(t, leute::Tun::Tu(_, _, leute::Wirkung::Gib(welt::Stelle::Bau(b), ..)) if *b == id)) {
                traeger.insert(m.traegt().unwrap().0);
            }
        }
    });
    assert_eq!(w.einwohner(), koepfe, "neben vollem Lager gestorben");
    assert_eq!(traeger.len(), 2, "getragen wurde nur {traeger:?}");
    let x = w.haushalt(h).unwrap();
    assert!(x.kalt() < 1. && x.hunger() < 1. && !w.liegt_danieder(h), "kalt {}, Hunger {}", x.kalt(), x.hunger());
}
#[test]
fn tote_kommen_unter_die_erde_auch_wenn_alle_arbeiten() {
    let (mut w, ids) = winter(7);
    fuelle(&mut w, Ware::Kohl, 200);
    fuelle(&mut w, Ware::Brennholz, 200);
    // Everybody has work, and a whole family lies at one door.
    let arbeit = w.stelle_hin(Art::Steinbruch, [19., 12.], 0.);
    for m in w.leute.iter_mut().filter(|m| m.wer != Wer::Kind) {
        (m.arbeit, m.fest) = (Some(arbeit), true);
    }
    let familie: Vec<u32> = w.leute.iter().filter(|m| m.haushalt == ids[0]).map(|m| m.id).collect();
    let burg = w.bauten[0].id;
    // All of them on the doorstep.
    let tuer = w.bau(burg).unwrap().tuer();
    w.leute.iter_mut().filter(|m| m.haushalt == ids[0]).for_each(|m| (m.drin, m.ort) = (None, tuer));
    for &id in &familie {
        tot(&mut w, id);
    }
    // Head and feet of each are clear of all others.
    let liegt: Vec<[Ort; 2]> = w.leute.iter().filter(|m| m.tot().is_some()).map(|m| [m.ort, [m.ort[0] - 1.8 * m.blick.sin(), m.ort[1] - 1.8 * m.blick.cos()]]).collect();
    for (i, a) in liegt.iter().enumerate() {
        for b in &liegt[..i] {
            let nah = (0..=6)
                .flat_map(|k| (0..=6).map(move |l| (k as f32 / 6., l as f32 / 6.)))
                .map(|(s, t)| abstand([0, 1].map(|x| a[0][x] + (a[1][x] - a[0][x]) * s), [0, 1].map(|x| b[0][x] + (b[1][x] - b[0][x]) * t)))
                .fold(9., f32::min);
            assert!(nah > 0.55, "zwei auf einem Fleck: {nah} m");
        }
    }
    stunden(&mut w, 0.1, |_| {});
    assert!(w.haushalt(ids[0]).is_none(), "ein toter Haushalt isst weiter");
    stunden(&mut w, 40., |_| {});
    assert!(w.graeber.len() == familie.len() && w.graeber.iter().all(|g| !g.offen), "{} von {} begraben", w.graeber.iter().filter(|g| !g.offen).count(), familie.len());
    assert!(w.tragen.is_empty(), "die Trage steht herum");
}
#[test]
fn wer_im_grab_liegt_zieht_nicht_weg() {
    let (mut w, ids) = winter(7);
    fuelle(&mut w, Ware::Kohl, 200);
    fuelle(&mut w, Ware::Brennholz, 200);
    w.haushalte.iter_mut().find(|h| h.id == ids[0]).unwrap().packen(0);
    let familie: Vec<u32> = w.leute.iter().filter(|m| m.haushalt == ids[0]).map(|m| m.id).collect();
    let m = w.leute.iter().find(|m| m.id == familie[0]).unwrap().clone();
    let bitte = |id, stand| Bitte {
        id,
        mensch: m.id,
        haushalt: m.haushalt,
        name: m.name.clone(),
        was: Anliegen::Fest,
        stand,
        bis: w.zeit + 9e3,
        lohn: 0,
        dank: false,
        trotz: 0.,
        mal: 0,
        besorgt: false,
        seit: 0.,
        still: false,
    };
    let bitten = [bitte(1, Stand::Offen), bitte(2, Stand::Versprochen)];
    w.bitten.extend(bitten);
    for id in familie {
        tot(&mut w, id);
    }
    assert!(w.bitten.iter().all(|b| b.stand == Stand::Vorbei), "ein Toter bittet weiter");
    stunden(&mut w, 40., |w| assert!(!w.meldungen.iter().any(|m| matches!(m.was, Was::Wegzug(_)))));
}
#[test]
fn das_unglueck_verteilt_sich_ueber_den_tag() {
    let (mut w, _) = winter(3);
    for _ in 0..8 {
        w.familie_kommt(4);
    }
    let (mut gelesen, mut minuten, mut kranke) = (w.gemeldet, std::collections::HashMap::<u32, Vec<String>>::new(), 0);
    stunden(&mut w, 96., |w| {
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            if let Was::Krank(n) | Was::Koffer(n) = &m.was {
                kranke += 1;
                minuten.entry((m.zeit / 5.) as u32).or_default().push(n.clone());
            }
        }
        gelesen = w.gemeldet;
    });
    let stoss = minuten.values().map(|v| v.len()).max().unwrap_or(0);
    assert!(kranke >= 12 && stoss <= 6, "{kranke} Meldungen, bis zu {stoss} auf einmal");
}
#[test]
fn kinder_allein_werden_abgeholt() {
    let (mut w, _) = winter(7);
    fuelle(&mut w, Ware::Kohl, 60);
    fuelle(&mut w, Ware::Brennholz, 60);
    w.leute.retain(|m| m.wer == Wer::Kind);
    let kinder: Vec<String> = w.dorf().map(|m| m.name.clone()).collect();
    assert!(!kinder.is_empty());
    let mut zuletzt = std::collections::HashMap::new();
    stunden(&mut w, 40., |w| {
        for m in w.dorf() {
            zuletzt.insert(m.name.clone(), m.ort);
        }
    });
    assert_eq!(w.einwohner(), 0, "sie sind noch da: {:?}", w.leute.iter().map(|m| (&m.name, m.ort, m.haltung, m.plan())).collect::<Vec<_>>());
    assert_eq!((w.geschichte.abgeholt.len(), w.geschichte.tote), (kinder.len(), 0));
    for (n, o) in zuletzt {
        assert!(abstand(o, w.eingang()) < 8., "{n} verschwand bei {o:?}");
    }
    assert!(!w.leute.iter().any(|m| m.rolle == Rolle::Fremder), "die Muhme steht noch da");
}
/// Nobody drops down before the door: the stretcher comes out of the house with who died in bed.
#[test]
fn wer_im_bett_stirbt_kommt_auf_der_trage_heraus() {
    let (mut w, ids) = winter(7);
    let h = ids[0];
    let id = haus(&mut w, h, [-18., 18.]);
    let mitte = w.bauten.iter().find(|b| b.id == id).unwrap().ort;
    let kranke: Vec<u32> = w.dorf().filter(|m| m.haushalt == h && m.id != 0).take(2).map(|m| m.id).collect();
    for &k in &kranke {
        let m = w.leute.iter_mut().find(|m| m.id == k).unwrap();
        (m.ort, m.drin) = (mitte, Some(id));
        tot(&mut w, k);
        assert_eq!(w.wer(k).unwrap().drin, Some(id), "out in the snow");
    }
    stunden(&mut w, 24., |w| {
        for k in kranke.iter().filter_map(|&k| w.wer(k)) {
            assert!(k.drin.is_some() || k.fort || w.tragen.iter().any(|t| t.wen == Some(k.id) && t.da), "{} lies outside without a stretcher", k.name);
        }
    });
    assert!(kranke.iter().all(|&k| w.graeber.iter().any(|g| g.wer == k && !g.offen)), "still in bed");
    w.bilanz().unwrap();
}
/// Whoever has run out of firewood can order some, market or not.
#[test]
fn der_haendler_bringt_bestelltes_brennholz() {
    let (mut w, _) = winter(7);
    w.taler = 400;
    fuelle(&mut w, Ware::Kohl, 80);
    let (tag, _) = w.bringt_wann(Ware::Brennholz).expect("nobody brings any");
    assert!(tag <= w.tag() + 4);
    w.steuer.von_hand = true;
    w.bestellt[Ware::Brennholz as usize] = 40;
    let vorher = w.buch.rein[Ware::Brennholz as usize];
    let lang = 24. * (tag - w.tag() + 1) as f32;
    stunden(&mut w, lang, |_| {});
    assert_eq!(w.bestellt[Ware::Brennholz as usize], 0);
    assert!(w.buch.rein[Ware::Brennholz as usize] >= vorher + 40);
    w.bilanz().unwrap();
}
/// With a thin purse the cabbage comes before the firewood, and the last pennies wait for it.
#[test]
fn erst_das_essen_dann_das_holz() {
    let (mut w, _) = winter(7);
    w.taler = 30;
    w.steuer.von_hand = true;
    w.bestellt[Ware::Brennholz as usize] = 40;
    w.bestellt[Ware::Kohl as usize] = 40;
    let kohl = w.buch.rein[Ware::Kohl as usize];
    let ende = w.zeit + 5. * TAG as f64;
    while w.buch.rein[Ware::Kohl as usize] < kohl + 5 && w.zeit < ende {
        w.schritt();
    }
    assert!(w.buch.rein[Ware::Kohl as usize] >= kohl + 5, "no cabbage");
    // Meanwhile the families may split a trunk of their own.
    assert_eq!(w.bestellt[Ware::Brennholz as usize], 40, "the purse went into firewood");
}
/// Recovery is checked once per household and day, even when the clock speeds up after dusk.
#[test]
fn jedes_haus_packt_genau_einmal_am_tag_aus() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.zeit = 5. * TAG as f64 / 24.;
    let mut anzahl = std::collections::HashMap::new();
    for h in &mut w.haushalte {
        h.packen(h.gepackt());
        anzahl.insert(h.id, 0);
    }
    while w.tag() == 0 {
        w.schritt();
        for h in &mut w.haushalte {
            if !h.koffer()
                && let Some(n) = anzahl.get_mut(&h.id)
            {
                *n += 1;
                // Make a second visit to the same house visible too.
                h.packen(h.gepackt());
            }
        }
    }
    assert!(anzahl.values().all(|&n| n == 1), "{anzahl:?}");
}
/// A market town that has not had a word from the castle for a week loses one family a season, fed and warm as they are.
/// A single order, even a no, and the suitcase is unpacked. Forty stay in any case.
#[test]
fn ohne_ein_wort_vom_herrn_packt_einer_nach_dem_andern() {
    // Including households whose turn falls after sunset, both when packing and when unpacking.
    for saat in [2, 7, 9] {
        verlassen(saat);
    }
}
fn verlassen(saat: u64) {
    let mut w = Welt::neu(saat);
    while w.einwohner() <= not::BLEIBEN + 4 {
        w.familie_kommt(4);
    }
    // Two of the founding families live in the hall as well. Nobody should pack for want of a roof.
    for k in 0..w.haushalte.iter().filter(|h| h.haus.is_none()).count() {
        w.stelle_hin(Art::Wohnhaus, [40. + 9. * (k % 4) as f32, -20. + 11. * (k / 4) as f32], 0.);
    }
    let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for x in [Ware::Brot, Ware::Brennholz] {
        w.bau_mut(lager).unwrap().einlagern(x, 400);
        w.buch.rein[x as usize] += 400;
    }
    w.rang = wunsch::Rang::Marktflecken;
    // Summer of the second year, a week after the last order.
    w.zeit += 20. * TAG as f64;
    w.geschichte.befohlen = w.tag() + 1 - (not::VERLASSEN - 1);
    let n = w.einwohner();
    let familien: Vec<u32> = w.haushalte.iter().map(|h| h.id).collect();
    let bleiben = |w: &Welt| familien.iter().filter(|&&f| w.haushalte.iter().any(|h| h.id == f)).count();
    let packt = |w: &Welt| w.haushalte.iter().filter(|h| h.koffer()).count();
    while packt(&w) == 0 {
        assert!(w.tag() < 24, "Saat {saat}: Nach {} Tagen packt keiner", w.allein());
        w.schritt();
    }
    assert!(w.verlassen() && w.tag() == 23, "Saat {saat}: Schon am Tag {}", w.tag());
    assert!(familien.iter().all(|&id| w.haushalt(id).is_some_and(|h| h.haus.is_some() && !h.hat_genug())), "Schon vor dem Befehl fehlt ein Dach oder eine Familie hat genug");
    let mut da = w.clone();
    da.befehl(Befehl::Steuersatz(9)).unwrap();
    for _ in 0..(20. * TAG) as u32 {
        w.schritt();
        da.schritt();
        assert!(packt(&w) <= 1);
    }
    // A child may be born meanwhile: the families count, not the heads.
    assert!(bleiben(&w) < familien.len(), "keiner von {} ist gegangen", familien.len());
    assert!(da.einwohner() >= n, "{} von {n}", da.einwohner());
    assert_eq!(bleiben(&da), familien.len(), "Eine Familie ist trotz Befehl gegangen");
    for h in &da.haushalte {
        assert!(!h.koffer(), "Saat {saat}: {} packt trotz Befehl: {:?}", h.name, h.gruende());
    }
}
/// Everybody lies in bed. Eight fish lie in the houses of two families that have gone, and the people next door starved.
#[test]
fn was_die_fortgezogenen_im_regal_lassen_isst_wer_noch_da_ist() {
    let (mut w, ids) = winter(7);
    w.zeit = (5. + 9. / 24.) * TAG as f64;
    let (leer, h) = (haus(&mut w, ids[1], [18., -18.]), ids[0]);
    let id = haus(&mut w, h, [-18., 18.]);
    w.leute.retain(|m| m.haushalt == h);
    w.haushalte.retain(|x| x.id == h);
    w.bau_mut(leer).unwrap().stelle_lager(Ware::Fisch, 8);
    w.buch.rein[Ware::Fisch as usize] += 8;
    let mitte = w.bau(id).unwrap().ort;
    w.leute.iter_mut().for_each(|m| {
        m.erkranken();
        (m.drin, m.ort, m.arbeit) = (Some(id), mitte, None);
    });
    let h = &mut w.haushalte[0];
    h.stelle_not(4.4, h.kalt());
    assert_eq!((w.bestand(Ware::Fisch), w.daheim(Ware::Fisch)), (8, 0), "das zählt als Vorrat für alle");
    let koepfe = w.einwohner();
    stunden(&mut w, 60., |w| w.bilanz().unwrap());
    assert_eq!(w.einwohner(), koepfe, "neben acht Fischen verhungert");
    assert!(w.haushalte[0].hunger() < 2., "{}", w.haushalte[0].hunger());
}
/// A full shelf next door, none in store: whoever has gone without for a day gets of what the neighbours do not need tomorrow.
#[test]
fn der_nachbar_gibt_ab_ehe_jemand_verhungert() {
    let (mut w, ids) = winter(7);
    w.zeit = (5. + 9. / 24.) * TAG as f64;
    let voll = haus(&mut w, ids[1], [18., -18.]);
    haus(&mut w, ids[0], [-18., 18.]);
    w.leute.retain(|m| m.haushalt == ids[0] || m.haushalt == ids[1]);
    w.haushalte.retain(|x| x.id == ids[0] || x.id == ids[1]);
    w.bau_mut(voll).unwrap().stelle_lager(Ware::Kohl, 12);
    w.buch.rein[Ware::Kohl as usize] += 12;
    let h = w.haushalte.iter_mut().find(|x| x.id == ids[0]).unwrap();
    h.stelle_not(3.4, h.kalt());
    w.leute.iter_mut().filter(|m| m.haushalt == ids[0]).for_each(|m| m.erkranken());
    stunden(&mut w, 15., |_| {});
    let (arm, reich) = (w.haushalt(ids[0]).unwrap().hunger(), w.haushalt(ids[1]).unwrap().hunger());
    assert!(arm < 2. && reich <= 0., "{arm} und {reich}");
    w.bilanz().unwrap();
}
/// One family in bed in winter, with nothing in the house and nobody else in the valley.
fn alle_im_bett(not: f32) -> Welt {
    let (mut w, ids) = winter(7);
    w.zeit = (ZWEITER + 5. / 24.) * TAG as f64;
    let h = ids[0];
    let id = haus(&mut w, h, [-18., 18.]);
    w.leute.retain(|m| m.haushalt == h);
    w.haushalte.retain(|x| x.id == h);
    let mitte = w.bau(id).unwrap().ort;
    w.leute.iter_mut().for_each(|m| {
        m.erkranken();
        (m.drin, m.ort, m.arbeit) = (Some(id), mitte, None);
    });
    let h = &mut w.haushalte[0];
    h.stelle_not(not, not);
    h.feuer_loeschen();
    w
}
/// Nobody is on his feet and there is nothing left: the brothers do not come for the funeral alone, they bring bread and wood.
/// But the word needs a day to get to them.
#[test]
fn die_brueder_kommen_ehe_jemand_stirbt() {
    let mut w = alle_im_bett(2.);
    let (koepfe, wann) = (w.einwohner(), w.brueder_kommen());
    assert_eq!(wann, Some(ZWEITER as u32 + 1));
    let mut da = None;
    stunden(&mut w, 40., |w| {
        da = da.or(w.meldungen.iter().any(|m| matches!(m.was, Was::Brueder)).then(|| w.tag()));
        w.bilanz().unwrap();
    });
    assert_eq!((da, w.einwohner()), (wann, koepfe));
    let x = &w.haushalte[0];
    let kalt = x.kalt();
    assert!(x.hunger() < 2. && kalt < 4., "Hunger {}, Kälte {kalt}", x.hunger());
    stunden(&mut w, 24., |_| {});
    assert!(w.haushalte[0].kalt() < kalt - 0.3, "am Tag darauf {} statt {kalt}", w.haushalte[0].kalt());
    assert!(w.beistand.is_empty(), "und dann gehen sie wieder heim");
}
/// The monastery makes up for one bad week, not for a lord who never does anything: after half a week somebody dies, and in the end the village is empty.
#[test]
fn wer_nie_etwas_tut_verliert_sein_dorf() {
    let mut w = alle_im_bett(4.);
    let koepfe = w.einwohner();
    let mut gaben = 0;
    let mut gesehen = w.gemeldet;
    let mut toter = None;
    for _ in 0..10 * 24 {
        stunden(&mut w, 1., |_| {});
        let neu = (w.gemeldet - gesehen).min(w.meldungen.len() as u64) as usize;
        gaben += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Brueder)).count();
        gesehen = w.gemeldet;
        if w.geschichte.tote > 0 && toter.is_none() {
            toter = Some(w.zeit / TAG as f64 - ZWEITER);
        }
        // Whatever somebody might still find or earn: here nothing ever gets into the stores.
        w.bauten.iter_mut().filter(|b| b.art != Art::Wohnhaus).for_each(|b| {
            b.lager_raeumen();
        });
        w.land.baeume.clear();
    }
    println!("erster Toter nach {toter:?} Tagen, {gaben} mal Gaben, von {koepfe} noch {}", w.einwohner());
    assert!(toter.is_some_and(|t| t < 2.), "{toter:?}");
    assert_eq!(gaben, 1);
    assert!(w.geschichte.tote >= 2, "{}", w.geschichte.tote);
}
