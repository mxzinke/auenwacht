//! Want, death and rescue: just, seen in time, and never hopeless while something lies in the store.
use regeln::leute::{Fuhre, Rolle};
use regeln::welt::Was;
use regeln::wunsch::{Anliegen, Bitte, Stand};
use regeln::*;

/// The second winter day, two families under their own roofs, the others in the hall, and nothing left anywhere.
fn winter(saat: u64) -> (Welt, Vec<u32>) {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.zeit = (13. + 9. / 24.) * TAG as f64;
    leeren(&mut w);
    let ids: Vec<u32> = w.haushalte.iter().map(|h| h.id).collect();
    for m in &mut w.leute {
        (m.plan, m.pfad, m.traegt, m.fuhre) = (Default::default(), vec![], None, Fuhre::Hand);
    }
    (w, ids)
}
fn leeren(w: &mut Welt) {
    for x in [Ware::ESSEN.as_slice(), &[Ware::Brennholz, Ware::Kohle, Ware::Korn, Ware::Mehl]].concat() {
        for b in &mut w.bauten {
            b.lager[x] = 0;
        }
        w.dinge.retain(|d| d.ware != x);
        for m in &mut w.leute {
            if m.traegt.is_some_and(|t| t.0 == x) {
                m.traegt = None;
            }
        }
        w.buch.raus[x as usize] = w.buch.rein[x as usize];
    }
}
fn fuelle(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].lager[x] += n;
    w.buch.rein[x as usize] += n as i64;
}
fn haus(w: &mut Welt, h: u32, neben: Ort) -> u32 {
    w.offen = 20;
    let ort = (0..3600).map(|k| [(k % 60) as f32 * 2. - 60., (k / 60) as f32 * 2. - 60.]).filter(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok()).min_by(|a, b| abstand(*a, neben).total_cmp(&abstand(*b, neben))).unwrap();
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
    (m.krank, m.arbeit) = (true, None);
    w.sterben(id, regeln::welt::Tod::Kaelte);
}
#[test]
fn kranke_bekommen_holz_und_suppe_gebracht() {
    let (mut w, ids) = winter(7);
    let h = ids[0];
    let id = haus(&mut w, h, [-18., 18.]);
    let mitte = w.bau(id).unwrap().ort;
    for m in w.leute.iter_mut().filter(|m| m.haushalt == h) {
        (m.krank, m.drin, m.ort) = (true, Some(id), mitte);
    }
    let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
    (x.kalt, x.hunger, x.glut) = (4.9, 4.9, 0.);
    fuelle(&mut w, Ware::Brennholz, 200);
    fuelle(&mut w, Ware::Kohl, 100);
    let mut traeger = std::collections::HashSet::new();
    let koepfe = w.einwohner();
    stunden(&mut w, 72., |w| {
        w.bilanz().unwrap();
        for m in w.leute.iter().filter(|m| m.haushalt != h && m.traegt.is_some_and(|t| matches!(t.0, Ware::Brennholz | Ware::Kohl))) {
            if m.plan.iter().any(|t| matches!(t, leute::Tun::Tu(_, _, leute::Wirkung::Gib(welt::Stelle::Bau(b), ..)) if *b == id)) {
                traeger.insert(m.traegt.unwrap().0);
            }
        }
    });
    assert_eq!(w.einwohner(), koepfe, "neben vollem Lager gestorben");
    assert_eq!(traeger.len(), 2, "getragen wurde nur {traeger:?}");
    let x = w.haushalt(h).unwrap();
    assert!(x.kalt < 1. && x.hunger < 1. && !w.liegt_danieder(h), "kalt {}, Hunger {}", x.kalt, x.hunger);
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
    w.leute.iter_mut().filter(|m| m.haushalt == ids[0]).for_each(|m| m.drin = Some(burg));
    for &id in &familie {
        tot(&mut w, id);
    }
    // Head and feet of each are clear of all others.
    let liegt: Vec<[Ort; 2]> = w.leute.iter().filter(|m| m.tot.is_some()).map(|m| [m.ort, [m.ort[0] - 1.8 * m.blick.sin(), m.ort[1] - 1.8 * m.blick.cos()]]).collect();
    for (i, a) in liegt.iter().enumerate() {
        for b in &liegt[..i] {
            let nah = (0..=6).flat_map(|k| (0..=6).map(move |l| (k as f32 / 6., l as f32 / 6.))).map(|(s, t)| abstand([0, 1].map(|x| a[0][x] + (a[1][x] - a[0][x]) * s), [0, 1].map(|x| b[0][x] + (b[1][x] - b[0][x]) * t))).fold(9., f32::min);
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
    w.haushalte.iter_mut().find(|h| h.id == ids[0]).unwrap().koffer = true;
    let familie: Vec<u32> = w.leute.iter().filter(|m| m.haushalt == ids[0]).map(|m| m.id).collect();
    let m = w.leute.iter().find(|m| m.id == familie[0]).unwrap().clone();
    let bitte = |id, stand| Bitte { id, mensch: m.id, haushalt: m.haushalt, name: m.name.clone(), was: Anliegen::Fest, stand, bis: w.zeit + 9e3 };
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
    assert_eq!(w.einwohner(), 0, "sie sind noch da: {:?}", w.leute.iter().map(|m| (&m.name, m.ort, m.haltung, &m.plan)).collect::<Vec<_>>());
    assert_eq!((w.geschichte.abgeholt.len(), w.geschichte.tote), (kinder.len(), 0));
    for (n, o) in zuletzt {
        assert!(abstand(o, w.eingang()) < 8., "{n} verschwand bei {o:?}");
    }
    assert!(!w.leute.iter().any(|m| m.rolle == Rolle::Fremder), "die Muhme steht noch da");
}
