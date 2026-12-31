#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    leute::{Tun, Wirkung},
    *,
};
use std::collections::BTreeMap;

#[test]
fn ein_jahr_unterwegs() {
    let mut w = Welt::neu(1);
    let mut suche = spieler::Suche::default();
    let mut stand = BTreeMap::new();
    let (mut nah, mut sehr, mut alle, mut still) = (0u64, 0, 0, 0);
    for i in 1..=172800 {
        w.schritt();
        if w.takt % 200 == 0 {
            spieler::regiere(&mut w, &mut suche)
        }
        if i % 10 != 0 {
            continue;
        }
        w.bilanz().unwrap();
        if i % 10800 == 0 {
            w = Welt::laden(&w.speichern()).unwrap();
        }
        let leute: Vec<_> = w.leute.iter().filter(|m| m.tot().is_none() && m.drin.is_none() && !Welt::oben(m) && m.gegner.is_none()).collect();
        for (k, m) in leute.iter().enumerate() {
            let eintrag = stand.entry(m.id).or_insert((m.ort, 0));
            if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && abstand(m.ort, eintrag.0) < 0.02 {
                eintrag.1 += 1;
                if eintrag.1 > still && eintrag.1 >= 9 {
                    eprintln!("Still {} {} {:?} {:?} {:?} stau {} krank {} tempo {}", eintrag.1, m.name, m.ort, m.plan(), m.pfad(), m.stau(), m.krank(), m.tempo)
                }
                still = still.max(eintrag.1);
                if eintrag.1 == 16 {
                    // Whoever wants to look at it finds the village of that moment there.
                    std::env::var_os("STAND").map(|d| std::fs::write(std::path::Path::new(&d).join(format!("still-{}.json", m.name)), w.speichern()));
                }
            } else {
                *eintrag = (m.ort, 0)
            }
            for n in &leute[..k] {
                if m.hand == Some(n.id)
                    || matches!(m.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen | Haltung::Anstossen)
                        && matches!(n.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen | Haltung::Anstossen)
                {
                    continue;
                }
                alle += 1;
                let d = abstand(n.ort, m.ort);
                if d < 0.35 {
                    nah += 1;
                    if d < 0.2 {
                        sehr += 1;
                    }
                    if nah < 10 || nah % 200 == 0 {
                        eprintln!("Nah {} {:?} {:?} {:?} {:?}", i, m.ort, m.plan().front(), n.ort, n.plan().front())
                    }
                }
            }
        }
    }
    eprintln!("Unter 35 cm {nah}/{alle}, unter 20 cm {sehr}, Stillstand {still} s");
    assert!(nah * 10000 <= alle);
    // In the throng at a feast it can take a while.
    assert!(still < 20);
}

#[test]
fn zwei_am_selben_ziel() {
    let mut w = Welt::neu(1);
    w.zeit = 11.2 * 45.;
    let z = [20., 20.];
    let (a, b) = (w.leute[0].id, w.leute[1].id);
    let mut plaene = vec![];
    for (m, dx) in w.leute[..2].iter_mut().zip([-6., 6.]) {
        m.plan_abbrechen();
        m.pfad_verwerfen();
        m.drin = None;
        m.ort = [z[0] + dx, z[1]];
        m.posten = Some(z);
    }
    let turm = w.stelle_hin(Art::Wachturm, [24., 12.], 0.);
    for id in [a, b] {
        w.befehl(Befehl::Umsetzen { mensch: id, bau: Some(turm) }).unwrap();
    }
    // Before that they have a stretch, each in his own time.
    for _ in 0..68 {
        w.schritt();
    }
    for m in &w.leute[..2] {
        if let Some(Tun::Geh(o)) = m.plan().front() {
            plaene.push(*o)
        }
    }
    assert_eq!(plaene.len(), 2);
    assert!(abstand(plaene[0], plaene[1]) >= 0.7);
}

#[test]
fn entgegenkommende_weichen_rechts_aus() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.leute.truncate(2);
    for (m, r) in w.leute.iter_mut().zip([1., -1.]) {
        m.ort = [22., 20. - 4. * r];
        m.pfad_nehmen(vec![[22., 20. + 4. * r]]);
        m.neuer_plan([Tun::Geh([22., 20. + 4. * r]), Tun::Tu(Haltung::Stehen, 10., Wirkung::Nichts)].into());
    }
    let mut nah = 10f32;
    for _ in 0..100 {
        w.schritt();
        let (a, b) = (w.leute[0].ort, w.leute[1].ort);
        nah = nah.min(abstand(a, b));
        if (a[1] - b[1]).abs() < 0.3 {
            assert!(a[0] < 22. && b[0] > 22., "{a:?} {b:?}")
        }
    }
    assert!(nah > 0.6, "{nah}");
    assert_eq!(w.leute[0].ort, [22., 24.]);
    assert_eq!(w.leute[1].ort, [22., 16.]);
}

#[test]
fn fang_und_vlies_erst_in_der_hand() {
    for (art, haltung, ware) in [(Art::Fischer, Haltung::Fang, Ware::Fisch), (Art::Weide, Haltung::Scheren, Ware::Wolle)] {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(art, [25., 22.], 0.42);
        w.bau_mut(id).unwrap().reif = 1;
        w.bau_mut(id).unwrap().betrieb = bauen::Betrieb::Immer;
        w.leute.truncate(1);
        w.baut = true;
        w.leute[0].arbeit = Some(id);
        w.leute[0].ort = w.bau(id).unwrap().tuer();
        let mut zeit = 0.;
        let mut weg = 0.;
        let mut ablegen = false;
        for _ in 0..1800 {
            let alt = w.leute[0].ort;
            w.schritt();
            w.bilanz().unwrap();
            let m = &w.leute[0];
            if m.haltung == haltung {
                zeit += SCHRITT;
                if art == Art::Weide {
                    let (o, z) = w.bau(id).unwrap().werk().unwrap();
                    assert!(abstand(m.ort, o) < 0.01 && (abstand(m.ort, z) - 0.68).abs() < 0.01);
                }
            }
            if m.traegt() == Some((ware, 1)) {
                assert_eq!(w.bau(id).unwrap().lager()[ware], 0);
                weg += abstand(alt, m.ort);
                ablegen |= m.haltung == Haltung::Ablegen;
            }
            if w.bau(id).unwrap().lager()[ware] > 0 {
                break;
            }
        }
        assert_eq!(w.bau(id).unwrap().lager()[ware], 1);
        // Three fish fill the basket, each time with a turn towards it.
        let (soll, spiel) = if art == Art::Fischer { (7.5, 0.7) } else { (14., 0.25) };
        assert!(ablegen && weg > 0.6 && (zeit - soll).abs() < spiel, "{art:?} {zeit} {weg}");
        assert_eq!(w.bau(id).unwrap().korb, 0);
    }
}

#[test]
fn ein_tag_im_dorf() {
    // Three late evenings in one valley are still chance, so twenty have to show it: fewer than one in each.
    let spaet: Vec<u32> = (1..=20).map(ein_tag).collect();
    assert!(spaet.iter().sum::<u32>() < 20, "{spaet:?}");
}
fn ein_tag(saat: u64) -> u32 {
    use Haltung::*;
    let mut w = Welt::neu(saat);
    let mut protokoll = BTreeMap::new();
    for m in w.dorf().filter(|m| m.tauglich()) {
        protokoll.insert(m.id, Vec::new());
    }
    // Into the next morning, for some only stretch then.
    for _ in 0..11500 {
        w.schritt();
        for m in w.dorf().filter(|m| protokoll.contains_key(&m.id)).collect::<Vec<_>>() {
            let v = protokoll.get_mut(&m.id).unwrap();
            let station = match (m.haltung, m.plan().front()) {
                (Strecken, _) => "Aufstehen",
                (Gehen, _)
                    if v.contains(&"Mittag")
                        && m.plan().iter().any(|t| match t {
                            Tun::Tu(_, _, Wirkung::Abend | Wirkung::Eimer(false)) => true,
                            Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(id), _, _) | Wirkung::Rein(id)) => *id == w.haushalt(m.haushalt).unwrap().haus.unwrap_or(w.bauten[0].id),
                            _ => false,
                        }) =>
                {
                    "Heimweg"
                }
                (Gehen, _) => "Weg",
                (Heben | Ablegen | Schoepfen | Kurbeln | Fegen | Jaeten, _) => "Arbeit",
                (Essen, Some(Tun::Tu(_, _, Wirkung::Mittag))) => "Mittag",
                (Reden | Trinken | Sitzen, _) | (_, Some(Tun::Tu(_, _, Wirkung::Pause))) => "Pause",
                (Essen, Some(Tun::Tu(_, _, Wirkung::Abend))) if m.drin.is_some() => "Abend",
                (Liegen, _) if m.drin.is_some() => "Schlaf",
                _ => continue,
            };
            if !v.contains(&station) {
                v.push(station)
            }
        }
    }
    let mut spaet = 0;
    for (id, v) in protokoll {
        eprintln!("{} {v:?}", w.wer(id).unwrap().name);
        assert!(v.len() >= 6, "{id} {v:?}");
        // Whoever is home late misses supper with the others or is still up at midnight.
        spaet += (v.len() < 8) as u32;
    }
    spaet
}

#[test]
fn am_zaun_erst_durchs_tor() {
    for art in [Art::Acker, Art::Weide, Art::Mauer, Art::Wohnhaus] {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(art, [25., 22.], 0.27);
        let turm = w.stelle_hin(Art::Wachturm, [25., 10.], 0.);
        let b = w.bau(id).unwrap();
        let k = if matches!(art, Art::Acker | Art::Weide) { -art.plan().mass[1] / 2. } else { 0. };
        let (a, z) = (b.welt([0., k - 0.98]), b.welt([0., k + 0.98]));
        w.leute.truncate(1);
        w.leute[0].arbeit = Some(turm);
        w.leute[0].ort = a;
        w.ueberfall(z, 1);
        w.leute[1].ort = z;
        w.leute[1].einplanen([Tun::Tu(Haltung::Stehen, 80., Wirkung::Nichts)]);
        w.schritt();
        assert_eq!(w.leute[0].gegner, None, "{art:?}");
        if art == Art::Wohnhaus {
            continue;
        }
        let mut weit = 0f32;
        for _ in 0..700 {
            w.schritt();
            weit = weit.max(abstand(w.leute[0].ort, a));
            if w.leute[0].gegner.is_some() {
                break;
            }
        }
        assert!(weit > 2. && w.leute[0].gegner.is_some(), "{art:?} {weit} {:?} {:?}", w.leute[0].ort, w.leute[0].plan());
    }
}

#[test]
fn ein_block_fuer_zwei_und_frei_beim_abriss() {
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(Art::Holzfaeller, [21., 21.], 0.3);
    w.zeit = 9. * 45.;
    (w.steuer.von_hand, w.kerben[Ware::Brennholz as usize]) = (true, Some(40));
    w.bau_mut(id).unwrap().stelle_lager(Ware::Stamm, 3);
    w.buch.rein[Ware::Stamm as usize] += 3;
    w.leute.truncate(2);
    for m in &mut w.leute {
        m.arbeit = Some(id);
        m.fest = true;
    }
    let (ort, _) = w.bau(id).unwrap().werk().unwrap();
    let hackt = |m: &Mensch| m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Hacken, ..)));
    for _ in 0..100 {
        w.schritt();
        if w.leute.iter().any(hackt) {
            break;
        }
    }
    let wer = w.leute.iter().find(|m| hackt(m)).unwrap().id;
    assert_eq!(w.leute.iter().filter(|m| hackt(m)).count(), 1);
    assert_eq!(w.wer(wer).unwrap().plan().front(), Some(&Tun::Geh(ort)));
    w.befehl(Befehl::Umsetzen { mensch: wer, bau: None }).unwrap();
    assert!(!w.leute.iter().any(hackt));
    w.befehl(Befehl::Umsetzen { mensch: wer, bau: Some(id) }).unwrap();
    w.schritt();
    assert!(w.leute.iter().any(hackt));
    w.befehl(Befehl::Abriss(id)).unwrap();
    w.zeit += regeln::abbruch::BEDENKZEIT;
    w.schritt();
    w.schritt();
    assert!(w.leute.iter().all(|m| !hackt(m) && m.arbeit != Some(id)));
    w.bilanz().unwrap();
}

#[test]
fn mittag_nach_langer_arbeit() {
    let mut w = Welt::neu(1);
    // A story may call away the very one this is about.
    w.ohne_vorfaelle = true;
    w.leute.truncate(1);
    for _ in 0..50 {
        w.schritt()
    }
    w.zeit = 11.9 * 45.;
    let m = &mut w.leute[0];
    m.neuer_plan([Tun::Tu(Haltung::Fegen, 165., Wirkung::Nichts)].into());
    m.seit = 0.;
    let mut gegessen = false;
    for _ in 0..2000 {
        w.schritt();
        let m = &w.leute[0];
        if matches!(m.plan().front(), Some(Tun::Tu(Haltung::Essen, _, Wirkung::Mittag))) {
            assert!(w.stunde() > 14.);
            gegessen = true;
            break;
        }
    }
    assert!(gegessen);
}

#[test]
fn drei_wachen_um_einen_raeuber() {
    let mut w = Welt::neu(1);
    let turm = w.stelle_hin(Art::Wachturm, [25., 10.], 0.);
    w.leute.retain(|m| m.tauglich());
    w.leute.truncate(3);
    let z = [24., 22.];
    for (m, dx) in w.leute.iter_mut().zip([-0.8, 0., 0.8]) {
        m.arbeit = Some(turm);
        m.ort = [z[0] + dx, z[1] - 3.6];
    }
    w.ueberfall(z, 1);
    w.leute[3].ort = z;
    w.leute[3].einplanen([Tun::Tu(Haltung::Stehen, 20., Wirkung::Nichts)]);
    w.schritt();
    let mut ring = vec![];
    for m in &w.leute[..3] {
        let Some(Tun::Renn(o)) = m.plan().front() else { panic!("{:?}", m.plan()) };
        assert!((abstand(z, *o) - 1.35).abs() < 0.01);
        assert!(ring.iter().all(|&q| abstand(q, *o) >= 0.7));
        ring.push(*o);
    }
}

#[test]
fn auf_dem_fest_tanzen_paare() {
    let (mut tanzt, mut paar) = (0, 0);
    for saat in 1..=4 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        while w.stunde() < 17. {
            w.schritt();
        }
        w.fest = 400.;
        for i in 0..2500 {
            w.schritt();
            if i % 10 > 0 {
                continue;
            }
            let t: Vec<_> = w.leute.iter().filter(|m| m.haltung == Haltung::Tanzen && m.wer != Wer::Kind && m.seit > 3.).map(|m| m.ort).collect();
            tanzt += t.len();
            // As far apart as the pair in the picture stands.
            paar += t.iter().filter(|a| t.iter().any(|b| (0.64..=1.07).contains(&abstand(**a, *b)))).count();
        }
    }
    println!("{paar} von {tanzt} zu zweit");
    assert!(tanzt > 1000 && paar * 3 > tanzt, "{paar} von {tanzt} zu zweit");
}
/// A square was once staked out on a piece of shore nobody could get to. Every idle hand set out for it again and
/// again, and for forty days nothing else was built.
#[test]
fn wohin_kein_weg_fuehrt_wird_nicht_gebaut() {
    let mut w = Welt::neu(104);
    w.ohne_vorfaelle = true;
    w.offen = wunsch::REIHE.len() - 1;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    w.schritt();
    let insel = [0.19605245, 108.582794];
    assert!((0..16).all(|k| w.pruefe(Art::Marktplatz, insel, k as f32 * 0.39) != Ok(None)), "auf der Insel ohne Weg darf man bauen");
    // An old save already has one there: the others go on.
    let id = w.stelle_hin(Art::Marktplatz, insel, 0.);
    w.bau_mut(id).unwrap().stelle_bau(0., None);
    let ort = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Forsthuette, ort, dreh: 0. }).unwrap();
    while w.tag() < 3 && !w.bauten.iter().any(|b| b.art == Art::Forsthuette && b.fertig()) {
        w.schritt();
    }
    assert!(w.bauten.iter().any(|b| b.art == Art::Forsthuette && b.fertig()), "eine Baustelle ohne Weg hält alle auf");
}

#[test]
fn vor_dem_lager_steht_keiner_im_stamm_des_andern() {
    let mut w = Welt::neu(1);
    let (id, tuer) = w.bauten.iter().find(|b| b.art == Art::Lager).map(|b| (b.id, b.tuer())).unwrap();
    let vier: Vec<u32> = w.leute.iter().filter(|m| m.wer != Wer::Kind).take(4).map(|m| m.id).collect();
    for (k, m) in w.leute.iter_mut().filter(|m| vier.contains(&m.id)).enumerate() {
        m.ort = [tuer[0] - 3. + k as f32 * 2., tuer[1] + 14.];
        m.drin = None;
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(tuer), Tun::Tu(Haltung::Ablegen, 12., Wirkung::Gib(welt::Stelle::Bau(id), Ware::Stamm, 0))].into());
    }
    // With firewood at some other door they may stand closer.
    let am_lager = |m: &Mensch| matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(b), ..))) if *b == id);
    let mut dicht = 9f32;
    let mut da = 0;
    for _ in 0..600 {
        w.schritt();
        let legt: Vec<Ort> = w.leute.iter().filter(|m| vier.contains(&m.id) && m.haltung == Haltung::Ablegen && am_lager(m)).map(|m| m.ort).collect();
        da = da.max(legt.len());
        for (k, a) in legt.iter().enumerate() {
            dicht = legt[..k].iter().map(|b| abstand(*a, *b)).fold(dicht, f32::min);
        }
    }
    assert!(da >= 3 && dicht > 1., "{da} zugleich, Abstand {dicht}");
}

/// With only the two places by the door open, everybody saw everybody else's way to the door and waited, all winter long.
#[test]
fn vor_dem_lager_wartet_keiner_auf_den_andern() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let b = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().clone();
    let leute: Vec<u32> = w.leute.iter().filter(|m| m.wer != Wer::Kind).take(8).map(|m| m.id).collect();
    for (k, &id) in leute.iter().enumerate() {
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        m.drin = None;
        m.hergeben();
        m.pfad_verwerfen();
        if k < 4 {
            m.ort = b.welt([[-3.25, -1.95, 1.95, 3.25][k], b.mass()[1] / 2. + 1.2]);
            m.neuer_plan([Tun::Tu(Haltung::Stehen, 900., Wirkung::Nichts)].into());
        } else {
            m.ort = b.welt([k as f32 * 2. - 11., b.mass()[1] / 2. + 9.]);
            m.neuer_plan([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Ablegen, 2., Wirkung::Gib(welt::Stelle::Bau(b.id), Ware::Stamm, 0))].into());
        }
    }
    let wartet = |w: &Welt| {
        w.leute
            .iter()
            .filter(|m| leute[4..].contains(&m.id) && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(i), Ware::Stamm, 0)) if *i == b.id)))
            .count()
    };
    for _ in 0..600 {
        w.schritt();
    }
    assert_eq!(wartet(&w), 0, "nach einer Minute stehen sie noch da");
}

/// Half the village stood behind the store for days: each had a place in front reserved by somebody still far away.
#[test]
fn vor_dem_lager_haelt_kein_ferner_den_platz_frei() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let b = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().clone();
    let leute: Vec<u32> = w.leute.iter().filter(|m| m.wer != Wer::Kind).take(8).map(|m| m.id).collect();
    let (vorn, hinten) = (b.mass()[1] / 2. + 1.2, -b.mass()[1] / 2. - 1.5);
    for (k, &id) in leute.iter().enumerate() {
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        m.drin = None;
        m.hergeben();
        m.pfad_verwerfen();
        let rampe = b.welt([[-3.25, -1.95, 1.95, 3.25, -0.65, 0.65][k.min(5)], vorn]);
        let steht = Tun::Tu(Haltung::Stehen, 900., Wirkung::Nichts);
        let (ort, plan) = match k {
            0..4 => (rampe, [steht].into()),
            4..6 => (b.welt([k as f32 * 2., 40.]), [steht, Tun::Geh(rampe)].into()),
            _ => (b.welt([k as f32 * 2. - 13., hinten]), [Tun::Geh(b.tuer()), Tun::Tu(Haltung::Ablegen, 2., Wirkung::Gib(welt::Stelle::Bau(b.id), Ware::Stamm, 0))].into()),
        };
        m.ort = ort;
        m.neuer_plan(plan);
    }
    for _ in 0..600 {
        w.schritt();
    }
    let wartet = w
        .leute
        .iter()
        .filter(|m| leute[6..].contains(&m.id) && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(i), Ware::Stamm, 0)) if *i == b.id)))
        .count();
    assert_eq!(wartet, 0, "they still wait for places nobody stands on");
}

/// A town wall ran past the store so close that only one place kept its run-up, and that lay behind the wall. One man had
/// taken it and walked round the whole town, and half the village stood waiting for him, for six days and nights.
#[test]
fn vor_dem_lager_an_der_mauer_wartet_keiner() {
    for (e, f) in [(0.5, 1.9), (1., 1.9), (0.75, 2.2)] {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        let b = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().clone();
        let v = b.mass()[1] / 2.;
        for (von, bis) in [([-7., v + e], [-2.2, v + f]), ([-2.2, v + 3.2], [2.7, v + 3.2]), ([2.7, v + 3.2], [7.6, v + 3.2])] {
            let (a, z) = (b.welt(von), b.welt(bis));
            w.stelle_hin(Art::Mauer, [(a[0] + z[0]) / 2., (a[1] + z[1]) / 2.], (a[1] - z[1]).atan2(z[0] - a[0]));
        }
        let leute: Vec<u32> = w.leute.iter().filter(|m| m.wer != Wer::Kind).take(8).map(|m| m.id).collect();
        for (k, m) in w.leute.iter_mut().filter(|m| leute.contains(&m.id)).enumerate() {
            m.drin = None;
            m.hergeben();
            m.pfad_verwerfen();
            // The first comes from the far side.
            m.ort = b.welt([k as f32 * 1.2 - 4., if k == 0 { v + 12. } else { -v - 4. }]);
            m.neuer_plan([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Ablegen, 2., Wirkung::Gib(welt::Stelle::Bau(b.id), Ware::Stamm, 0))].into());
        }
        for _ in 0..700 {
            w.schritt();
        }
        let gibt = |m: &&Mensch| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(i), Ware::Stamm, 0)) if *i == b.id));
        assert_eq!(w.leute.iter().filter(|m| leute.contains(&m.id)).filter(gibt).count(), 0, "Mauer {e} {f}: nach gut einer Minute stehen sie noch da");
    }
}

/// Coal alone is no quarry: whoever is shown a place for the hut finds rock for the quarry beside it.
#[test]
fn neben_die_berghuette_passt_der_steinbruch() {
    let (mut leer, mut alle) = (0, 0);
    for saat in 0..8 {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        let um = w.bauten[0].tuer();
        let orte: Vec<_> = (0..9000)
            .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.15))
            .map(|(a, l)| [um[0] + l * a.sin(), um[1] + l * a.cos()])
            .filter(|&o| w.pruefe(Art::Berghuette, o, 0.).is_ok())
            .step_by(40)
            .collect();
        let taugt: Vec<_> = orte.iter().filter(|&&o| w.taugt(Art::Berghuette, o, 0., Art::Steinbruch)).collect();
        assert!(!taugt.is_empty(), "Saat {saat}: nirgends in der Nähe passt beides");
        (leer, alle) = (leer + orte.len() - taugt.len(), alle + orte.len());
        for &&o in taugt.iter().take(4) {
            let mut w = w.clone();
            w.stelle_hin(Art::Berghuette, o, 0.);
            assert!(!w.anbauplaetze(Art::Steinbruch).is_empty(), "Saat {saat}: {o:?} zugesagt, aber kein Platz");
            // Nor does a hut that already stands there spoil the promise for the next one.
            let zweite = (0..200)
                .map(|k| (k as f32 * 2.399, 7. + k as f32 * 0.05))
                .map(|(a, r)| [o[0] + r * a.sin(), o[1] + r * a.cos()])
                .find(|&p| w.pruefe(Art::Berghuette, p, 0.).is_ok() && w.taugt(Art::Berghuette, p, 0., Art::Steinbruch));
            if let Some(p) = zweite {
                let id = w.stelle_hin(Art::Berghuette, p, 0.);
                w.bauten.retain(|b| b.id == id || b.ort != o);
                w.stelle_hin(Art::Berghuette, o, 0.);
                assert!(!w.anbauplaetze(Art::Steinbruch).is_empty(), "Saat {saat}: neben {o:?} auch {p:?} zugesagt, aber kein Platz");
            }
        }
    }
    println!("{leer} von {alle} Plätzen für die Hütte haben keinen für den Steinbruch");
}

/// Two huts side by side: a place for the quarry counts, whichever of them it leans on in the end. The search around one of them
/// passed over what lay nearer to the other, and the village got no stone.
#[test]
fn der_bruch_darf_auch_an_der_anderen_huette_lehnen() {
    for saat in 0..4 {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        let um = w.land.wesen.klippen[0];
        let huetten = [0, 1].map(|_| {
            let o = (0..6000)
                .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.15))
                .map(|(a, l)| [um[0] + l * a.sin(), um[1] + l * a.cos()])
                .find(|&o| w.pruefe(Art::Berghuette, o, 0.).is_ok() && w.taugt(Art::Berghuette, o, 0., Art::Steinbruch))
                .unwrap();
            w.stelle_hin(Art::Berghuette, o, 0.);
            o
        });
        // One place after the other is built over, until the game knows no more.
        let mut zu = 0;
        while let Some(&(o, d)) = w.anbauplaetze(Art::Steinbruch).first() {
            w.stelle_hin(Art::Mauer, o, d);
            zu += 1;
        }
        assert!(zu > 1, "Saat {saat}: {zu}");
        for m in huetten {
            let frei = (0..700).find_map(|k| {
                let (r, v) = (6. + (k as f32 / 700.).sqrt() * 36., k as f32 * 2.399);
                let o = [m[0] + r * v.sin(), m[1] + r * v.cos()];
                let y = |x: f32, z: f32| w.land.y([o[0] + x, o[1] + z]);
                w.pruefe(Art::Steinbruch, o, (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.))).is_ok().then_some(o)
            });
            assert_eq!(frei, None, "Saat {saat}: neben {m:?} wäre noch Platz, nach {zu}");
        }
    }
}

#[test]
fn das_brot_kommt_aus_dem_ofen() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let id = w.stelle_hin(Art::Backstube, [44., 30.], 0.7);
    let wer = w.leute.iter().find(|m| m.tauglich()).unwrap().id;
    w.befehl(Befehl::Umsetzen { mensch: wer, bau: Some(id) }).unwrap();
    w.bau_mut(id).unwrap().stelle_lager(Ware::Mehl, 12);
    w.buch.rein[Ware::Mehl as usize] += 12;
    let (ofen, _) = w.bau(id).unwrap().backofen().unwrap();
    let mut folge = vec![];
    for _ in 0..30000 {
        w.schritt();
        let m = w.wer(wer).unwrap();
        if matches!(m.haltung, Haltung::Kneten | Haltung::Aufnehmen | Haltung::Einschiessen | Haltung::Ausbacken | Haltung::Abschieben) && folge.last() != Some(&m.haltung) {
            folge.push(m.haltung);
            if !matches!(m.haltung, Haltung::Kneten | Haltung::Aufnehmen) {
                assert!(abstand(m.ort, ofen) < 0.1, "steht neben dem Ofen");
            }
        }
        if w.geschichte.gemacht[Ware::Brot as usize] > 2 {
            break;
        }
    }
    let brote = w.geschichte.gemacht[Ware::Brot as usize];
    assert!(brote > 2, "{brote} Brote, {folge:?}");
    assert!(
        folge.windows(2).all(|p| matches!(
            p,
            [Haltung::Kneten, Haltung::Aufnehmen]
                | [Haltung::Aufnehmen, Haltung::Einschiessen]
                | [Haltung::Einschiessen, Haltung::Ausbacken]
                | [Haltung::Ausbacken, Haltung::Abschieben]
                | [Haltung::Abschieben, Haltung::Kneten]
        )),
        "{folge:?}"
    );
    w.bilanz().unwrap();
}

#[test]
fn in_den_vollen_betrieb_wird_getauscht() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let (voll, turm) = (w.stelle_hin(Art::Backstube, [44., 30.], 0.), w.stelle_hin(Art::Wachturm, [24., 12.], 0.));
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect();
    let auf = |w: &mut Welt, mensch, bau| w.befehl(Befehl::Umsetzen { mensch, bau: Some(bau) }).unwrap();
    auf(&mut w, ids[0], voll);
    auf(&mut w, ids[1], turm);
    auf(&mut w, ids[1], voll);
    assert_eq!((w.wer(ids[1]).unwrap().arbeit, w.wer(ids[0]).unwrap().arbeit), (Some(voll), Some(turm)));
    assert_eq!(w.haende(voll), 1);
    // Whoever came from nowhere sends the other one off without a post.
    auf(&mut w, ids[2], voll);
    assert_eq!((w.wer(ids[2]).unwrap().arbeit, w.wer(ids[1]).unwrap().arbeit), (Some(voll), None));
    // The same place twice changes nothing.
    auf(&mut w, ids[2], voll);
    assert_eq!(w.haende(voll), 1);
    w.bilanz().unwrap();
}
/// No roof grows into another: whoever gets a close neighbour builds a narrower one, and new sites keep off.
#[test]
fn daecher_bleiben_auseinander() {
    let mut w = Welt::neu(3);
    let frei = |w: &Welt, art: Art, von: Ort| {
        (0..3000).map(|k| (3. + 0.25 * k as f32 / 8., k as f32 * 2.399)).map(|(r, a)| [von[0] + r * a.sin(), von[1] + r * a.cos()]).find(|&o| w.pruefe(art, o, 0.4).is_ok())
    };
    w.offen = wunsch::REIHE.len() - 1;
    for art in [Art::Handwerkerhaus, Art::Schmiede, Art::Wohnhaus, Art::Lager, Art::Wohnhaus] {
        let von = w.bauten.last().unwrap().ort;
        let o = frei(&w, art, von).unwrap_or_else(|| panic!("kein Platz für {art:?}"));
        w.stelle_hin(art, o, 0.4);
    }
    // Neighbours shorten their eaves, but none loses more than a good half.
    let eng = w.enge_dachraender();
    for b in &w.bauten[w.bauten.len() - 5..] {
        let voll = b.art.traufe().unwrap();
        let kurz = eng.get(&b.id).copied().unwrap_or(voll);
        assert!((0..4).all(|k| kurz[k] >= 0.4 * voll[k]), "{:?}: {kurz:?} von {voll:?}", b.art);
    }
}
/// Two fields side by side share one fence, and the gate stays.
#[test]
fn zwei_felder_ein_zaun() {
    let mut w = Welt::neu(3);
    let o = w.bauten[0].ort;
    let a = w.stelle_hin(Art::Acker, [o[0] + 40., o[1]], 0.);
    let b = w.stelle_hin(Art::Acker, [o[0] + 52.5, o[1]], 0.);
    let ohne = w.doppelte_zaeune();
    assert_eq!(ohne.len(), 1, "{ohne:?}");
    // The right side of the left one or the left side of the right one, all eight stretches.
    assert!(ohne.get(&a) == Some(&(0xff << 20)) || ohne.get(&b) == Some(&(0xff << 12)), "{ohne:?}");
    w.bauten.retain(|x| x.id != a);
    assert!(w.doppelte_zaeune().is_empty());
}
/// A field right beside the farm: the ladder of the hen house does not end in the corn.
#[test]
fn die_huehnerleiter_bleibt_aus_dem_acker() {
    let mut w = Welt::neu(3);
    let o = w.bauten[0].ort;
    let hof = w.stelle_hin(Art::Bauernhof, [o[0] + 40., o[1]], 0.);
    w.bau_mut(hof).unwrap().stelle_bau(1., None);
    let b = w.bau(hof).unwrap().clone();
    let stall = |w: &Welt| w.hof(&b).into_iter().find(|s| s.was == hof::Zeug::Huehnerstall).expect("kein Stall");
    let vorher = stall(&w);
    let ende = vorher.welt([0., 2.3]);
    // As close to the coop as a field may come.
    let weg = [(ende[0] - vorher.ort[0]) / 2.3, (ende[1] - vorher.ort[1]) / 2.3];
    let m = Art::Acker.plan().mass;
    let weit = 1.5 + if weg[0].abs() > 0.5 { m[0] } else { m[1] } / 2.;
    w.stelle_hin(Art::Acker, [vorher.ort[0] + weg[0] * weit, vorher.ort[1] + weg[1] * weit], 0.);
    let acker = w.bauten.last().unwrap();
    assert!(acker.drin(ende, 0.));
    let s = stall(&w);
    assert!(!acker.drin(s.welt([0., 2.3]), 0.1) && !b.drin(s.welt([0., 2.3]), 0.), "{s:?}");
}

/// A house close in front left one place with a straight way to it. Whoever had it in mind went a long way round, and half the village stood waiting for days beside free places.
#[test]
fn vor_dem_lager_reicht_der_weg_an_der_wand_entlang() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let b = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().clone();
    let vorn = b.mass()[1] / 2.;
    w.stelle_hin(Art::Wohnhaus, b.welt([-1.3, vorn + 2.4 + 4.5]), b.dreh);
    let leute: Vec<u32> = w.leute.iter().filter(|m| m.wer != Wer::Kind).take(8).map(|m| m.id).collect();
    for (k, &id) in leute.iter().enumerate() {
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        m.drin = None;
        m.hergeben();
        m.pfad_verwerfen();
        if k == 0 {
            // Has the one straight place in mind and is far from it.
            m.ort = b.welt([9., vorn + 14.]);
            m.neuer_plan([Tun::Tu(Haltung::Stehen, 900., Wirkung::Nichts), Tun::Geh(b.welt([3.25, vorn + 1.2]))].into());
        } else {
            m.ort = b.welt([-6. - 0.8 * k as f32, vorn + 1.2]);
            m.neuer_plan([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Ablegen, 2., Wirkung::Gib(welt::Stelle::Bau(b.id), Ware::Stamm, 0))].into());
        }
    }
    let wartet = |w: &Welt| {
        w.leute
            .iter()
            .filter(|m| leute[1..].contains(&m.id) && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(welt::Stelle::Bau(i), Ware::Stamm, 0)) if *i == b.id)))
            .count()
    };
    for _ in 0..900 {
        w.schritt();
    }
    assert_eq!(wartet(&w), 0, "nach anderthalb Minuten stehen sie noch da");
}

/// Two of one house with a morning off do not sweep on one and the same spot before their door.
#[test]
fn zwei_fegen_nicht_auf_einem_fleck() {
    let mut w = Welt::neu(1);
    let mut suche = spieler::Suche::default();
    let (mut zu_zweit, mut eng) = (0, 0);
    for i in 1..=120000 {
        w.schritt();
        if w.takt % 200 == 0 {
            spieler::regiere(&mut w, &mut suche)
        }
        // Every hour the threshold waits again for whoever has no work. By itself it hardly ever meets two at once.
        if i % 450 == 0 {
            w.leute.iter_mut().filter(|m| m.arbeit.is_none()).for_each(|m| m.tagwerk.arbeit = false);
        }
        if i % 10 != 0 {
            continue;
        }
        let fegt: Vec<_> =
            w.leute.iter().filter(|m| m.haltung == Haltung::Fegen && m.drin.is_none() && matches!(m.plan().front(), Some(Tun::Tu(Haltung::Fegen, _, Wirkung::Nichts)))).collect();
        for (k, a) in fegt.iter().enumerate() {
            for b in fegt[k + 1..].iter().filter(|b| b.haushalt == a.haushalt) {
                zu_zweit += 1;
                eng += usize::from(abstand(a.ort, b.ort) < 1.);
            }
        }
    }
    println!("{zu_zweit} times two of one house swept together");
    assert!(zu_zweit > 0, "nobody of one house swept together, the test saw nothing");
    assert_eq!(eng, 0, "{eng} of {zu_zweit} times two of one house swept closer than a metre");
}

/// Two anglers on one stage stand an arm's length apart, also while one pulls in the catch.
#[test]
fn zwei_angler_stehen_nebeneinander() {
    // In summer, and in winter when each first opens his hole.
    for (saat, frost) in (1..=4).flat_map(|s| [(s, false), (s, true)]) {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        if frost {
            w.zeit = (kalender::im_jahre(1, kalender::WINTER + 1) as f64 + 0.4) * TAG as f64;
        }
        // Its foot on dry land, the rest over the lake and not at the mouth of a brook, where no ice holds.
        let fest = |w: &Welt, o: Ort, d: f32| w.land.eisverzug([o[0] + 5.3 * d.sin(), o[1] + 5.3 * d.cos()]) < 3.;
        let steg = |w: &Welt, o: Ort, d: f32, z: f32| w.land.nass([o[0] + z * d.sin(), o[1] + z * d.cos()]);
        let (ort, dreh) = (0..80 * 80 * 12)
            .map(|k| ([(k / 12 % 80) as f32 * 2. - 80., (k / 960) as f32 * 2. - 80.], (k % 12) as f32 * 0.5236))
            .find(|&(o, d)| !steg(&w, o, d, -4.6) && !steg(&w, o, d, -1.) && steg(&w, o, d, 0.5) && steg(&w, o, d, 5.) && fest(&w, o, d))
            .unwrap();
        let id = w.stelle_hin(Art::Fischer, ort, dreh);
        w.bau_mut(id).unwrap().betrieb = bauen::Betrieb::Immer;
        w.leute.truncate(2);
        let tuer = w.bau(id).unwrap().tuer();
        for m in &mut w.leute {
            (m.arbeit, m.ort) = (Some(id), tuer);
        }
        let mut kam = false;
        let (mut zu_zweit, mut nah, mut gehackt) = (0, f32::MAX, std::collections::BTreeSet::new());
        for _ in 0..3600 {
            // The second one comes while the first is down on the ice and his seat looks free.
            if frost && !kam {
                kam = w.leute[0].haltung == Haltung::Eishacken;
                let m = &mut w.leute[1];
                (m.arbeit, m.ort, m.drin) = (kam.then_some(id), tuer, None);
                m.plan_abbrechen();
                m.pfad_verwerfen();
            }
            w.schritt();
            let (a, b) = (&w.leute[0], &w.leute[1]);
            let ([x, z], [breit, tief]) = (w.bau(id).unwrap().welt(regeln::werk::FISCHBANK[0]), regeln::werk::FISCHBANK[1]);
            for m in [a, b].iter().filter(|m| m.drin.is_none()) {
                let (d, (s, c)) = ([m.ort[0] - x, m.ort[1] - z], dreh.sin_cos());
                let (quer, laengs) = ((d[0] * c - d[1] * s).abs(), (d[0] * s + d[1] * c).abs());
                assert!(
                    quer > breit + 0.05 || laengs > tief + 0.05,
                    "Saat {saat}: {} walks through the bench at {:?}, {:?} on his way {:?}",
                    m.name,
                    [d[0] * c - d[1] * s, d[0] * s + d[1] * c],
                    m.plan(),
                    m.pfad()
                );
            }
            gehackt.extend([a, b].iter().filter(|m| m.haltung == Haltung::Eishacken).map(|m| m.id));
            if [a, b].iter().all(|m| matches!(m.haltung, Haltung::Angeln | Haltung::Fang | Haltung::Eishacken)) {
                zu_zweit += 1;
                nah = nah.min(abstand(a.ort, b.ort));
            }
        }
        assert_eq!(gehackt.len(), if frost { 2 } else { 0 }, "Saat {saat}: who opened a hole");
        assert!(zu_zweit > 100, "Saat {saat}: the two never fished together, the test saw nothing");
        assert!(nah > 1.2, "Saat {saat}: two anglers {nah} m apart");
    }
}

/// Where the tables of a tavern stand no bush stays: its guests sat in the leaves.
#[test]
fn am_wirtshaustisch_waechst_kein_busch() {
    let mut gesehen = 0;
    for saat in 1..=6 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        let burg = w.bauten[0].ort;
        let buesche: Vec<Ort> = w.land.gebuesch().map(|b| b.0).filter(|o| (25. ..80.).contains(&abstand(*o, burg))).collect();
        // The table to the right of the door comes to stand right on a bush.
        for o in buesche.into_iter().step_by(7).take(5) {
            let id = w.stelle_hin(Art::Taverne, [o[0] - 3.13, o[1] - 6.92], 0.);
            for _ in 0..20 {
                w.schritt();
            }
            let b = w.bau(id).unwrap().clone();
            for x in [-3.13, 3.13] {
                let tisch = b.welt([x, 6.92]);
                let naechster = w.land.gebuesch().map(|g| abstand(g.0, tisch)).fold(f32::MAX, f32::min);
                assert!(naechster > 1.2, "Saat {saat}: a bush {naechster} m from the table at {tisch:?}");
            }
            gesehen += 1;
        }
    }
    assert!(gesehen >= 20);
}
/// Deep in the rock there is no free ground within five metres of the quarrymen. Whoever has broken a stone picks it up all the same.
#[test]
fn auch_aus_der_engsten_grube_kommt_der_stein() {
    let mut w = Welt::neu(13);
    w.ohne_vorfaelle = true;
    w.stelle_hin(Art::Berghuette, [-52., -39.], 0.);
    let bruch = w.stelle_hin(Art::Steinbruch, [-48.83, -54.86], -2.8);
    while w.zeit < 2. * TAG as f64 {
        w.schritt();
    }
    let liegt = w.dinge.iter().filter(|d| d.ware == Ware::Stein).count();
    let da = w.bestand(Ware::Stein);
    assert!(da > 5 && liegt < 3, "{da} Steine im Lager, {liegt} liegen noch im Bruch, {:?}", w.lage(bruch));
}
