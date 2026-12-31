use super::*;
use crate::bauen::{Art::*, Betrieb};
use crate::{Welt, abstand};

#[test]
fn haus_fertig_der_meister_schlaegt_selbst_den_letzten_nagel_ein() {
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(Saege, [21., 21.], 0.);
    let b = w.bau_mut(id).unwrap();
    b.stelle_bau(0.999, None);
    let tuer = b.tuer();
    let mut m = std::mem::take(w.leute.iter_mut().find(|m| m.tauglich() && !m.fest).unwrap());
    w.meister.push(crate::wunsch::Meister { mensch: m.id, art: Saege, bis: w.zeit + 60. });
    assert!(w.waehrend(&mut m, Wirkung::Bauen(id), 10.));
    assert!(w.bau(id).unwrap().fertig());
    assert_eq!(m.arbeit, Some(id));
    assert!(w.meister.iter().all(|x| x.art != Saege));
    assert!(w.meldungen.iter().any(|x| matches!(x.was, crate::welt::Was::Fertig(Saege)) && x.ort == tuer));
}

#[test]
fn haus_fertig_nur_das_erste_tor_wird_gemeldet() {
    let mut w = Welt::neu(1);
    let mut m = std::mem::take(&mut w.leute[0]);
    for x in [21., 32.] {
        let id = w.stelle_hin(Tor, [x, 21.], 0.);
        let b = w.bau_mut(id).unwrap();
        b.stelle_bau(0.999, None);
        let wehr = b.wehr.as_mut().unwrap();
        wehr.bruch = true;
        wehr.schaden = 1.;
        assert!(w.waehrend(&mut m, Wirkung::Bauen(id), 10.));
        assert!(w.bau(id).unwrap().haelt());
        assert_eq!(w.meldungen.iter().filter(|x| matches!(x.was, crate::welt::Was::Fertig(Tor))).count(), 1);
    }
}

/// Right beside a wall the place next to somebody lies on closed ground, and the way there led round to the other side and through it.
#[test]
fn gefangen_wird_nur_wo_man_stehen_kann() {
    let mut w = Welt::neu(1);
    let m = [21., 21.];
    w.stelle_hin(crate::Art::Mauer, m, 0.785);
    w.nach_dem_laden();
    let kinder: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].wer == Wer::Kind && w.leute[i].id != 0).take(2).collect();
    let [a, b] = kinder[..] else { panic!("no two children") };
    w.leute.iter_mut().filter(|x| x.wer == Wer::Kind).for_each(|x| x.drin = Some(0));
    w.zeit = 10. * 45.;
    let mut faengt = 0;
    for k in 0..400 {
        let o = [m[0] + (k % 20) as f32 * 0.25 - 2.5, m[1] + (k / 20) as f32 * 0.25 - 2.5];
        for (i, ort) in [(a, o), (b, [o[0] + 3., o[1] - 3.])] {
            let x = &mut w.leute[i];
            (x.ort, x.drin) = (ort, None);
            x.neuer_plan([Tun::Tu(Haltung::Spielen, 99., Wirkung::Nichts)].into());
        }
        let mut ich = w.leute[b].clone();
        let mut p = Plan::default();
        w.kinderplan(&mut ich, &mut p);
        if p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gefangen(_)))) {
            let Some(Tun::Renn(z)) = p.front() else { panic!("{p:?}") };
            assert!(w.karte.frei(*z), "{z:?} neben {o:?}");
            faengt += 1;
        }
    }
    assert!(faengt > 20, "{faengt}");
}
/// In a thunderstorm no child is out in the open; in a mere shower one in four has a use for the puddles.
#[test]
fn bei_gewitter_sind_die_kinder_daheim() {
    let mut w = Welt::neu(1);
    let i = w.leute.iter().position(|x| x.wer == Wer::Kind && x.id != 0).unwrap();
    w.leute[i].drin = None;
    let (mut nass, mut draussen) = (0, 0);
    for k in 0..crate::kalender::JAHR * 48 {
        w.zeit = k as f64 * crate::TAG as f64 / 48.;
        if !w.regnet() || !(8. ..18.).contains(&w.stunde()) {
            continue;
        }
        let (mut ich, mut p) = (w.leute[i].clone(), Plan::default());
        w.kinderplan(&mut ich, &mut p);
        let heim = p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_))));
        nass += 1;
        draussen += !heim as u32;
        assert!(heim || w.himmel().gewitter(w.uhr()) < 0.3, "{p:?}");
    }
    assert!(nass > 20 && draussen < nass / 2, "{draussen} von {nass}");
}
/// Braids go with a girl's name.
#[test]
fn kopf_und_name_passen() {
    for saat in 1..6 {
        let w = Welt::neu(saat);
        for m in w.leute.iter().filter(|m| m.wer == Wer::Kind && m.id != 0) {
            assert_eq!(matches!(m.gesicht % 6, 2 | 5), crate::welt::NAMEN_F.contains(&m.name.as_str()), "{} {}", m.name, m.gesicht);
        }
    }
}
/// A round of running beside the town wall stays on one side of it.
#[test]
fn keine_runde_fuehrt_durch_die_mauer() {
    let mut w = Welt::neu(1);
    let m = [21., 21.];
    for x in [-5., 0., 5.] {
        w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.);
    }
    // Children stay within call of their door.
    let haus = w.stelle_hin(crate::Art::Wohnhaus, [m[0], m[1] + 16.], std::f32::consts::PI);
    w.haushalte.iter_mut().for_each(|h| h.haus = Some(haus));
    w.nach_dem_laden();
    w.zeit = 10. * 45.;
    let i = w.leute.iter().position(|x| x.wer == Wer::Kind && x.id != 0).unwrap();
    w.leute.iter_mut().filter(|x| x.wer == Wer::Kind).for_each(|x| x.drin = Some(0));
    let anderes = w.leute.iter().rposition(|x| x.wer == Wer::Kind && x.id != 0).unwrap();
    assert_ne!(i, anderes);
    (w.leute[anderes].ort, w.leute[anderes].drin) = ([m[0], m[1] + 2.], None);
    let mut runden = 0;
    for _ in 0..2000 {
        let mut ich = w.leute[i].clone();
        (ich.ort, ich.drin) = ([m[0] + 8., m[1] + 6.], None);
        let mut p = Plan::default();
        w.kinderplan(&mut ich, &mut p);
        let z: Vec<Ort> = p.iter().filter_map(|t| if let Tun::Renn(z) | Tun::Geh(z) = t { Some(*z) } else { None }).collect();
        if !matches!(p.back(), Some(Tun::Tu(Haltung::Spielen, d, Wirkung::Nichts)) if *d == 2.6) || abstand(z[0], m) > 6. {
            continue;
        }
        runden += 1;
        for o in &z {
            assert!(w.karte.frei(*o) && (o[1] > m[1]) == (z[0][1] > m[1]), "{o:?} in {z:?}");
        }
    }
    assert!(runden > 20, "{runden}");
}
#[test]
fn zu_zweit_ins_grab() {
    let mut w = Welt::neu(1);
    w.leute.retain(|m| m.tauglich());
    w.leute.truncate(3);
    let id = w.leute[0].id;
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.ort = [22. + i as f32 * 2., 16.];
        m.neuer_plan([Tun::Tu(Haltung::Stehen, 1000., Wirkung::Nichts)].into());
        if i > 0 {
            m.erkranken();
        }
    }
    w.sterben(id, crate::welt::Tod::Kampf);
    for _ in 0..910 {
        w.schritt()
    }
    assert!(w.wer(id).is_some());
    for m in &mut w.leute[1..] {
        m.genesen();
    }
    let (mut getragen, mut vorher) = (false, None);
    for _ in 0..4500 {
        w.schritt();
        // It comes through a door, moves no faster than legs do, and goes home through a door.
        let t = w.tragen.first().filter(|t| t.da).map(|t| (t.ort, t.haus));
        match (vorher, t) {
            (None, Some((o, haus))) | (Some((o, haus)), None) => assert!(abstand(o, w.bau(haus).unwrap().tuer()) < 1.4, "aus dem Nichts"),
            (Some((a, _)), Some((o, _))) => assert!(abstand(a, o) < 0.15),
            _ => {}
        }
        if getragen && t.is_none() {
            break;
        }
        vorher = t;
        let Some(t) = w.tragen.first().filter(|t| t.auf && t.hub >= 1.) else { continue };
        let [a, z] = t.helfer.unwrap().map(|x| w.wer(x).unwrap());
        assert!((abstand(a.ort, z.ort) - 2.3).abs() < 0.01);
        assert!(abstand(w.wer(id).unwrap().ort, t.ort) < 0.01);
        if !getragen {
            getragen = true;
            assert!(w.graeber[0].offen);
            w = Welt::laden(&w.speichern()).unwrap();
        }
    }
    assert!(getragen && w.wer(id).is_none() && w.tragen.is_empty());
    assert!(w.graeber.len() == 1 && !w.graeber[0].offen);
    w.bilanz().unwrap();
}
/// For a chat with somebody behind the town wall one stood in the middle of it.
#[test]
fn durch_die_mauer_plaudert_keiner() {
    let mut w = Welt::neu(1);
    w.zeit = 0.45 * crate::TAG as f64;
    let m = [21., 21.];
    for x in [-5., 0., 5.] {
        w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.);
    }
    w.schritt();
    let [a, b] = [0, 1].map(|k| w.dorf().filter(|m| m.id != 0 && m.wer != Wer::Kind).nth(k).unwrap().id);
    for x in w.leute.iter_mut() {
        (x.ort, x.drin, x.haltung) = if x.id == b { ([m[0], m[1] - 1.3], None, Haltung::Stehen) } else { ([-60., -60.], Some(0), Haltung::Stehen) };
    }
    let i = w.leute.iter().position(|m| m.id == a).unwrap();
    for _ in 0..60 {
        let (mut ich, mut p) = (std::mem::take(&mut w.leute[i]), Plan::default());
        (ich.ort, ich.drin) = ([m[0] + 0.4, m[1] + 4.], None);
        w.musse(&mut ich, &mut p);
        w.leute[i] = ich;
        let plaudert = p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Anrede(..))));
        if let (true, Some(Tun::Geh(z))) = (plaudert, p.front()) {
            assert!(w.karte.frei(*z) && w.karte.sieht(*z, w.wer(b).unwrap().ort), "{z:?}");
        }
    }
}
/// The crowd has pushed somebody over the corner of a house, and the straight way on leads through the parlour.
#[test]
fn um_die_hausecke_und_nicht_durch() {
    let mut w = Welt::neu(1);
    w.zeit = 0.4 * crate::TAG as f64;
    let b = w.bauten.iter().find(|b| b.art == Wohnhaus).unwrap().clone();
    let [x, z] = b.mass().map(|l| l / 2.);
    let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
    for (k, ecke) in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].into_iter().enumerate() {
        let mut w = w.clone();
        let ziel = b.welt([-ecke[0] * (x + 2.5), ecke[1] * (z - 2.5)]);
        let ziel = w.karte.nah_ort(ziel).unwrap();
        w.leute.retain(|m| m.id == 0 || m.id == id);
        let m = w.leute.last_mut().unwrap();
        (m.ort, m.drin, m.arbeit) = (b.welt([ecke[0] * (x - 0.3), ecke[1] * (z - 0.6)]), None, None);
        m.stelle_stau(m.stau(), 50.);
        m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        m.pfad_nehmen(vec![ziel]);
        let mut tief = 0;
        for _ in 0..120 {
            w.schritt();
            tief += b.drin(w.wer(id).unwrap().ort, -0.9) as u32;
        }
        let ort = w.wer(id).unwrap().ort;
        assert!(tief == 0 && !b.drin(ort, 0.) && abstand(ort, b.ort) > 1., "{k}: {tief} Schritte im Haus, {ort:?} nach {ziel:?}");
    }
}
/// From the closed ground at a corner the way found is the same straight line through the house, however often one looks.
#[test]
fn an_der_hausecke_haengt_keiner_fest() {
    let mut w = Welt::neu(1);
    w.baut = true;
    w.zeit = 0.4 * crate::TAG as f64;
    w.stelle_hin(Braukeller, [37.69728, -2.6552067], -1.9004909);
    w.nach_dem_laden();
    let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
    w.leute.retain(|m| m.id == 0 || m.id == id);
    let ziel = [41.04229, -1.9147899];
    let (mut fest, mut zahl) = (Vec::new(), 0);
    for von in (0..8).flat_map(|i| (0..8).map(move |j| [39.3 + 0.1 * i as f32, -5. + 0.1 * j as f32])) {
        if w.karte.frei(von) {
            continue;
        }
        zahl += 1;
        let mut w = w.clone();
        let m = w.leute.last_mut().unwrap();
        (m.ort, m.drin, m.arbeit) = (von, None, None);
        m.stelle_stau(m.stau(), 0.);
        m.pfad_nehmen(vec![ziel]);
        m.neuer_plan([Tun::Renn(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        let da = (0..100).any(|_| {
            w.schritt();
            abstand(w.wer(id).unwrap().ort, ziel) < 0.3
        });
        if !da {
            fest.push((von, w.wer(id).unwrap().ort));
        }
    }
    assert!(zahl > 20 && fest.is_empty(), "{} von {zahl} hängen fest: {fest:?}", fest.len());
}
/// A house is marked out right on top of him: he picks one way out and takes it.
#[test]
fn aus_dem_neuen_haus_findet_jeder_hinaus() {
    let mut w = Welt::neu(1);
    w.baut = true;
    w.zeit = 0.4 * crate::TAG as f64;
    let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
    w.leute.retain(|m| m.id == 0 || m.id == id);
    let haus = [22., 24.];
    let b = w.stelle_hin(Wohnhaus, haus, 2.01);
    w.bau_mut(b).unwrap().stelle_bau(0., None);
    w.nach_dem_laden();
    let (mut fest, mut zahl, mut lang) = (Vec::new(), 0, 0);
    for von in (0..441).map(|i| [haus[0] + (i % 21) as f32 * 0.5 - 5., haus[1] + (i / 21) as f32 * 0.5 - 5.]).filter(|&o| !w.karte.frei(o)) {
        for ziel in (0..4).map(|k| k as f32 * 1.57 + 0.3).map(|a| [haus[0] + 11. * a.sin(), haus[1] + 11. * a.cos()]).filter(|&o| w.karte.gut(o)) {
            zahl += 1;
            let mut w = w.clone();
            let m = w.leute.last_mut().unwrap();
            (m.ort, m.drin, m.arbeit) = (von, None, None);
            m.stelle_stau(m.stau(), 0.);
            m.pfad_nehmen(vec![ziel]);
            m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
            let mut still = 0;
            let frei = (0..200).any(|_| {
                let vorher = w.wer(id).unwrap().ort;
                w.schritt();
                let m = w.wer(id).unwrap();
                lang = lang.max(m.pfad().len());
                still += (abstand(m.ort, vorher) < 0.003) as u32;
                w.karte.frei(m.ort)
            });
            if !frei || still > 40 {
                fest.push((von, ziel, w.wer(id).unwrap().ort, still));
            }
        }
    }
    assert!(zahl > 600 && fest.is_empty() && lang < 12, "{} von {zahl} hängen fest, längster Weg {lang}: {fest:?}", fest.len());
}
/// The sawyer stands at his trestle, and past him others go: made room for, one stood askew before the trestle and looked for the same way every second, for ever.
#[test]
fn am_saegebock_kommt_jeder_vorbei() {
    let mut w = Welt::neu(1);
    w.zeit = 0.4 * crate::TAG as f64;
    w.leute.truncate(2);
    // Where the trestle lies between the fields matters, so whole fields only.
    let frei = |o: Ort| (-6..=6).all(|x| (-6..=11).all(|y| w.karte.gut([o[0] + x as f32, o[1] + y as f32])));
    let o = (0..3600).map(|k| [(k % 60) as f32 - 30.5, (k / 60) as f32 - 30.5]).filter(|o| o[0].hypot(o[1]) > 18.).find(|&o| frei(o)).unwrap();
    let bei = |x: f32, y: f32| [o[0] + x, o[1] + y];
    w.stelle_hin(Saege, bei(0.044418, -0.268803), 1.6);
    w.nach_dem_laden();
    let (a, id) = (w.leute[0].id, w.leute[1].id);
    (w.leute[0].ort, w.leute[0].drin, w.leute[0].arbeit) = (bei(0.24435, -0.274006), None, None);
    w.leute[0].neuer_plan([Tun::Tu(Haltung::Saegen, 999., Wirkung::Nichts)].into());
    let (mut fest, mut zahl) = (Vec::new(), 0);
    // From all round the trestle; the fields under it are closed.
    for (k, q) in (0..11).flat_map(|k| (0..9).map(move |q| (k, q))) {
        let (von, ziel) = (bei(-1.7 + 0.35 * k as f32, -2.9 + 0.2 * q as f32), bei(0., 9.));
        if !w.karte.frei(von) || !w.karte.gut(ziel) {
            continue;
        }
        zahl += 1;
        let mut w = w.clone();
        let m = &mut w.leute[1];
        (m.ort, m.drin, m.arbeit, m.blick) = (von, None, None, 0.);
        m.stelle_stau(m.stau(), 0.);
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        let (mut still, mut lang) = (0, 0);
        for _ in 0..250 {
            let vorher = w.wer(id).unwrap().ort;
            w.schritt();
            let m = w.wer(id).unwrap();
            if m.haltung != Haltung::Gehen {
                break;
            }
            still = if abstand(m.ort, vorher) < 0.003 { still + 1 } else { 0 };
            lang = lang.max(still);
        }
        if lang > 70 {
            fest.push((von, ziel, w.wer(id).unwrap().ort, lang));
        }
    }
    assert!(w.wer(a).is_some() && zahl > 40 && fest.is_empty(), "{} von {zahl} hängen fest: {fest:?}", fest.len());
}
/// The saw goes along the trunk with him who leads it, and comes back out of its cut before the boards are taken off.
#[test]
fn der_saeger_geht_mit_dem_schnitt() {
    let mut w = Welt::neu(1);
    w.zeit = 0.3 * crate::TAG as f64;
    w.land.baeume.clear();
    let id = w.stelle_hin(Saege, [25., 26.], 0.4);
    w.bau_mut(id).unwrap().stelle_lager(Stamm, 3);
    w.nach_dem_laden();
    let b = w.bau(id).unwrap().clone();
    let m = &mut w.leute[1];
    (m.ort, m.drin, m.arbeit) = (b.welt([-1.3, 0.3]), None, Some(id));
    m.neuer_plan(b.griffe(46., 1., Wirkung::Rezept(id)).into());
    let wer = m.id;
    let (von, bis) = (b.welt([crate::werk::SCHNITT[0], 0.2]), b.welt([crate::werk::SCHNITT[1], 0.2]));
    let (mut weit, mut sprung, mut zuletzt) = (0f32, 0f32, None);
    for _ in 0..900 {
        w.schritt();
        let m = w.wer(wer).unwrap();
        if m.haltung == Haltung::Saegen {
            weit = weit.max(abstand(m.ort, von));
            if let Some(o) = zuletzt {
                sprung = sprung.max(abstand(o, m.ort));
            }
            zuletzt = Some(m.ort);
        } else if zuletzt.is_some() {
            break;
        }
    }
    assert!((weit - abstand(von, bis)).abs() < 0.02 && sprung < 0.05, "er kommt {weit:.2} m weit, mit einem Satz von {sprung:.2} m");
    assert!(abstand(zuletzt.unwrap(), von) < 0.05);
    // The field under the trestle is closed: goods laid there are otherwise moved beside it, and hung in the air.
    let d = w.dinge.iter().find(|d| d.hoch > 0.).expect("keine Bretter auf dem Bock");
    assert!(abstand(d.ort, b.welt(crate::werk::BOCK)) < 0.01, "die Bretter hängen {:.2} m neben dem Bock", abstand(d.ort, b.welt(crate::werk::BOCK)));
}
/// Long timber does not whip round at the corners round the trestle, there and back with the boards.
#[test]
fn im_saegewerk_schwenkt_kein_brett() {
    for dreh in [0.4, 1.3, 2.4, 4.] {
        let mut w = Welt::neu(1);
        w.zeit = 0.3 * crate::TAG as f64;
        w.land.baeume.clear();
        let id = w.stelle_hin(Saege, [25., 26.], dreh);
        w.bau_mut(id).unwrap().stelle_lager(Stamm, 1);
        w.nach_dem_laden();
        let b = w.bau(id).unwrap().clone();
        let m = &mut w.leute[1];
        (m.ort, m.drin, m.arbeit) = (b.welt([-1.3, 0.3]), None, Some(id));
        m.neuer_plan(b.griffe(46., 1., Wirkung::Rezept(id)).into());
        let (wer, ab) = (m.id, w.zeit);
        let (mut blick, mut weit) = (vec![], 0f32);
        while w.bau(id).unwrap().lager()[Bretter] < 2 && w.zeit < ab + 120. {
            w.schritt();
            let m = w.wer(wer).unwrap();
            if !matches!(m.traegt(), Some((Stamm | Bretter, _))) {
                blick.clear();
                continue;
            }
            blick.push(m.blick);
            // Five steps are half a second.
            if let Some(&v) = blick.iter().rev().nth(5) {
                weit = weit.max((crate::rest(m.blick - v + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI).abs());
            }
        }
        assert!(w.zeit < ab + 60. && weit > 0.5 && weit < 0.9, "Drehung {dreh}: {:.1} s, {weit:.2} rad in einer halben Sekunde", w.zeit - ab);
    }
}
/// One piece of a wall is still to be built, and more come to help than have room beside it.
#[test]
fn keiner_mauert_im_nachbarstueck() {
    let mut w = Welt::neu(1);
    let m = [21., 21.];
    let ids = [-5., 0., 5.].map(|x| w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.));
    let b = w.bau_mut(ids[1]).unwrap();
    b.stelle_bau(0.5, None);
    b.stufe = 1;
    b.wehr.as_mut().unwrap().steht = None;
    w.nach_dem_laden();
    w.leute.iter_mut().for_each(|x| (x.ort, x.drin) = ([-60., -60.], Some(0)));
    let b = w.bau(ids[1]).unwrap().clone();
    let mut da = 0;
    for i in 0..w.leute.len() {
        let mut ich = w.leute[i].clone();
        (ich.ort, ich.drin) = ([m[0] + 9., m[1] + 3.], None);
        let mut p = Plan::default();
        if !w.baue(&ich, &b, &mut p, Wirkung::Bauen(b.id)) {
            break;
        }
        let Some(Tun::Geh(z)) = p.front().cloned() else { panic!() };
        assert!(w.karte.frei(z), "{da}: {z:?}");
        (w.leute[i].ort, w.leute[i].drin) = (z, None);
        da += 1;
    }
    assert!(da >= 3, "{da}");
}
#[test]
fn nach_dem_baecker() {
    let mut w = Welt::neu(1);
    // Who has a story to tell waits half the day for a click, and nobody clicks here.
    w.ohne_vorfaelle = true;
    let id = w.stelle_hin(Backstube, [24., 12.], 0.);
    let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
    m.arbeit = Some(id);
    let (wer, hh) = (m.id, m.haushalt);
    w.sterben(wer, crate::welt::Tod::Kampf);
    assert!(w.haushalt(hh).unwrap().trauer() > 0.);
    let nachfolger = w.dorf().find(|m| m.tauglich()).unwrap().id;
    w.befehl(crate::Befehl::Umsetzen { mensch: nachfolger, bau: Some(id) }).unwrap();
    w.bau_mut(id).unwrap().betrieb = Betrieb::Immer;
    w.bau_mut(id).unwrap().stelle_lager(Mehl, 12);
    w.buch.rein[Mehl as usize] += 12;
    let mut pausen = [0.; 4];
    let mut teig = [0.; 4];
    for i in 0..38300 {
        w.schritt();
        let tag = w.tag() as usize;
        if tag > 3 {
            break;
        }
        if i % 100 == 0 {
            w.bilanz().unwrap()
        }
        if i == 29000 {
            w.bau_mut(id).unwrap().einlagern(Mehl, 4);
            w.buch.rein[Mehl as usize] += 4;
        }
        if i == 4000 {
            w = Welt::laden(&w.speichern()).unwrap();
            w.ohne_vorfaelle = true;
        }
        if tag == 0 {
            assert_eq!(w.geschichte.gemacht[Brot as usize], 0);
        }
        let m = w.wer(nachfolger).unwrap();
        if m.haltung == Haltung::Suchen && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rezept(_)))) {
            pausen[tag] += crate::SCHRITT;
        }
        if m.haltung == Haltung::Kneten {
            teig[tag] += crate::SCHRITT;
        }
    }
    assert_eq!(teig[0], 0.);
    assert!(pausen[1] > 10. && pausen[2] > 5. && pausen[3] == 0. && teig[3] > 0., "{pausen:?} {teig:?}");
}
/// The wheel of a barrow stops before the stones round the floor of a saw.
#[test]
fn die_karre_haelt_vor_dem_saegesockel() {
    let mut w = Welt::neu(1);
    w.land.baeume.clear();
    let id = w.stelle_hin(Saege, [25., 26.], 0.4);
    w.schritt();
    let b = w.bau(id).unwrap().clone();
    for x in [b.tuer(), b.welt([3.4, 1.]), b.welt([-3.4, -1.])] {
        let o = w.karrenplatz(x, Some(b.ort));
        let l = abstand(o, b.ort);
        let rad = [0, 1].map(|k| o[k] + (b.ort[k] - o[k]) / l * 1.91);
        let frei = crate::platz::abstand_kasten(rad, &(b.ort, b.dreh, b.mass())).1;
        assert!(frei > 0.5, "das Rad steht {frei:.2} m vor dem Boden");
        assert!(crate::platz::abstand_kasten(o, &(b.ort, b.dreh, b.mass())).1 < 2.8, "zu weit weg");
    }
}
#[test]
fn am_stand_nur_kaufen_was_da_ist() {
    let mut w = Welt::neu(1);
    w.baut = true;
    let id = w.stelle_hin(Marktplatz, [24., 12.], 0.);
    let mut m = w.leute.remove(0);
    let heim = w.heim(m.haushalt);
    w.staende.push(crate::markt::Stand { ware: Brot, platz: [24., 17.8], blick: [24., 12.], wer: None, da: true, ab: 0. });
    w.leute.clear();
    let mut p = Plan::new();
    // Just to look one comes from this far only when a stranger brings something.
    assert!(!w.marktgang(&m, &mut p));
    w.anreise = vec![(crate::markt::Gast::Kraemer, w.zeit)];
    assert!(w.marktgang(&m, &mut p));
    w.anreise.clear();
    assert!(p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Reden, ..))));
    assert!(!p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))));
    w.bau_mut(id).unwrap().stelle_lager(Brot, 1);
    w.bau_mut(heim).unwrap().stelle_lager(Kohl, 2);
    w.buch.rein[Brot as usize] += 1;
    w.buch.rein[Kohl as usize] += 2;
    // Nobody buys at a stall that is still being put up.
    p.clear();
    w.staende[0].ab = w.zeit + 5.;
    w.marktgang(&m, &mut p);
    assert!(!p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))));
    w.staende[0].ab = 0.;
    p.clear();
    assert!(w.marktgang(&m, &mut p));
    w.merke(&p, 1);
    assert_eq!(w.uebrig(w.bau(id).unwrap(), Brot), 0);
    m.neuer_plan(p);
    w.leute.push(m);
    let mut hand = false;
    for _ in 0..1200 {
        w.schritt();
        w.bilanz().unwrap();
        if w.leute[0].traegt() == Some((Brot, 1)) {
            hand = true;
            assert_eq!(w.bau(id).unwrap().lager()[Brot] + w.bau(heim).unwrap().lager()[Brot], 0);
        }
        if w.bau(heim).unwrap().lager()[Brot] > 0 {
            break;
        }
    }
    assert!(hand);
    assert_eq!(w.bau(heim).unwrap().lager()[Brot], 1);
    let m = w.leute.remove(0);
    let mut p = Plan::new();
    w.besorgung(&m, &mut p);
    assert!(!p.iter().any(|t| matches!(t,Tun::Tu(_,_,Wirkung::Nimm(_,w,_)) if w.essbar())));
}

/// Building sites and workshops always want something: firewood at the rim of the valley and cabbage on the market lay there for years.
#[test]
fn vergessenes_wird_geholt_auch_wenn_gebaut_wird() {
    let mut w = Welt::neu(1);
    (w.ohne_vorfaelle, w.offen, w.taler) = (true, 10, 500);
    w.zeit = 7.3 * crate::TAG as f64;
    let burg = w.bauten[0].tuer();
    for (x, n) in [(crate::Ware::Bretter, 90), (crate::Ware::Stamm, 60)] {
        w.bauten[0].einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    let kreis = |r0: f32| (0..4000).map(move |k| (r0 + k as f32 * 0.02, k as f32 * 2.4)).map(|(r, a)| [r * a.sin(), r * a.cos()]);
    for _ in 0..8 {
        let o = kreis(14.).find(|&o| w.pruefe(Wohnhaus, o, 0.).is_ok()).unwrap();
        w.befehl(crate::Befehl::Bau { art: Wohnhaus, ort: o, dreh: 0. }).unwrap();
    }
    let fern = kreis(75.).find(|&o| w.karte.gut(o) && w.karte.suche(burg, o).is_some()).unwrap();
    w.lege_hin(fern, crate::Ware::Brennholz, 2);
    w.buch.rein[crate::Ware::Brennholz as usize] += 2;
    let id = w.dinge.last().unwrap().id;
    w.dinge.last_mut().unwrap().seit = w.zeit - 5. * crate::TAG as f64;
    // The boards lie there and nobody builds yet: whoever is free would go to one of the sites.
    let mut m = w.dorf().find(|m| m.wer == Wer::Mann && m.id != 0 && m.arbeit.is_none()).unwrap().clone();
    m.plan_abbrechen();
    m.pfad_nehmen(vec![]);
    m.hergeben();
    let mut plan = Plan::new();
    assert!(w.helfen(&mut m, &mut plan));
    let holt = |t: &Tun| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(i), ..)) if *i == id);
    assert!(plan.iter().any(holt), "{plan:?}");
    // From somewhere no way leads to nobody sets out for it, and work goes on.
    w.dinge.last_mut().unwrap().ort = [-159., -159.];
    let mut plan = Plan::new();
    assert!(w.helfen(&mut m, &mut plan) && !plan.iter().any(holt), "{plan:?}");
}

/// Two people alone on the meadow, the rest behind their doors.
fn zwei_auf_der_wiese(plan: [Plan; 2]) -> (Welt, [usize; 2]) {
    let mut w = Welt::neu(1);
    w.baut = true;
    w.nach_dem_laden();
    w.zeit = 14. * 45.;
    let v: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0 && w.leute[i].wer != Wer::Kind).take(2).collect();
    let schlaeft = Tun::Tu(Haltung::Liegen, 999., Wirkung::Nichts);
    w.leute.iter_mut().filter(|x| x.id != 0).for_each(|x| {
        x.drin = Some(0);
        x.neuer_plan([schlaeft.clone()].into());
    });
    let o = w.karte.nah_ort([-70., -4.]).unwrap();
    for (k, p) in plan.into_iter().enumerate() {
        let x = &mut w.leute[v[k]];
        (x.ort, x.blick, x.drin, x.haltung, x.seit) = ([o[0] + k as f32 * 1.1, o[1]], 0., None, Haltung::Stehen, 0.);
        x.neuer_plan(p);
    }
    (w, [v[0], v[1]])
}
fn tut(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
#[test]
fn wer_redet_hat_jemanden_vor_sich() {
    let (mut w, [a, b]) = zwei_auf_der_wiese([[tut(Haltung::Reden, 6.)].into(), [tut(Haltung::Stehen, 14.)].into()]);
    let (mut redet, mut antwortet) = (0, 0);
    for _ in 0..120 {
        w.schritt();
        let sieht = |i: usize, j: usize| {
            let (x, y) = (&w.leute[i], &w.leute[j]);
            ((y.ort[0] - x.ort[0]) * x.blick.sin() + (y.ort[1] - x.ort[1]) * x.blick.cos()) / abstand(x.ort, y.ort)
        };
        if w.leute[a].haltung == Haltung::Reden && w.leute[a].seit > 0.6 {
            assert!(sieht(a, b) > 0.8 && sieht(b, a) > 0.8);
            redet += 1;
        }
        antwortet += (w.leute[b].haltung == Haltung::Reden) as u32;
    }
    assert!(redet > 40 && antwortet > 20, "{redet} {antwortet}");
    // Alone he keeps his mouth shut.
    let (mut w, [a, _]) = zwei_auf_der_wiese([[tut(Haltung::Reden, 6.)].into(), [tut(Haltung::Stehen, 14.)].into()]);
    w.leute[a].ort[1] += 12.;
    for _ in 0..50 {
        w.schritt();
        assert_ne!(w.leute[a].haltung, Haltung::Reden);
    }
}
#[test]
fn zwei_kruege_gehen_im_selben_augenblick_hoch() {
    let (mut w, [a, b]) = zwei_auf_der_wiese([
        [tut(Haltung::Anstossen, 2.65), tut(Haltung::Trinken, 7.)].into(),
        [tut(Haltung::Stehen, 1.4), tut(Haltung::Anstossen, 2.65), tut(Haltung::Trinken, 7.)].into(),
    ]);
    let mut n = 0;
    for _ in 0..80 {
        w.schritt();
        let (x, y) = (&w.leute[a], &w.leute[b]);
        if x.haltung == Haltung::Anstossen || y.haltung == Haltung::Anstossen {
            n += 1;
            assert!(n < 2 || x.haltung == y.haltung && (x.seit - y.seit).abs() < 0.35 || n > 24, "{n}: {:?} {} {:?} {}", x.haltung, x.seit, y.haltung, y.seit);
        }
    }
    assert!((24..34).contains(&n), "{n}");
    // With nobody there he just drinks.
    let (mut w, [a, _]) = zwei_auf_der_wiese([[tut(Haltung::Anstossen, 2.65)].into(), Plan::from([tut(Haltung::Stehen, 14.)])]);
    w.leute[a].ort[1] += 12.;
    for _ in 0..20 {
        w.schritt();
        assert_ne!(w.leute[a].haltung, Haltung::Anstossen);
    }
}

/// Short of trunks, all free hands walked to the far wood, and sites with everything on them stood still for half a day.
#[test]
fn bereiter_bau_geht_vor_holz_aus_dem_fernen_wald() {
    let mut w = Welt::neu(1);
    (w.ohne_vorfaelle, w.offen, w.taler) = (true, 10, 500);
    w.zeit = 7.4 * crate::TAG as f64;
    let burg = w.bauten[0].tuer();
    let kreis = |r0: f32| (0..4000).map(move |k| (r0 + k as f32 * 0.02, k as f32 * 2.4)).map(|(r, a)| [r * a.sin(), r * a.cos()]);
    let o = kreis(14.).find(|&o| w.pruefe(Wohnhaus, o, 0.).is_ok() && w.land.baeume.iter().all(|b| abstand(b.ort, o) > 9.)).unwrap();
    w.befehl(crate::Befehl::Bau { art: Wohnhaus, ort: o, dreh: 0. }).unwrap();
    let bau = w.bauten.last().unwrap().id;
    for (x, n) in [(crate::Ware::Stamm, 4), (crate::Ware::Bretter, 6)] {
        w.bauten.last_mut().unwrap().einlagern(x, n);
    }
    for b in w.bauten.iter_mut().filter(|b| b.id != bau) {
        b.stelle_lager(crate::Ware::Stamm, 0);
    }
    let fern = kreis(60.).find(|&o| w.weit_im_wald(o) && w.karte.gut(o) && w.karte.suche(burg, o).is_some()).unwrap();
    w.lege_hin(fern, crate::Ware::Stamm, 1);
    assert!(w.arbeitszeit() && w.bestand(crate::Ware::Stamm) < w.ziel(crate::Ware::Stamm));
    for m in &mut w.leute {
        m.plan_abbrechen();
        m.pfad_nehmen(vec![]);
        m.hergeben();
    }
    // One more than there is room for at the site.
    let platz = w.bauten.last().unwrap().bauplaetze();
    let frei: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].tauglich() && w.leute[i].arbeit.is_none()).take(platz + 1).collect();
    let plaene = frei.iter().map(|&i| {
        let (mut m, mut plan) = (w.leute[i].clone(), Plan::new());
        assert!(w.helfen(&mut m, &mut plan));
        w.leute[i].neuer_plan(plan.clone());
        plan
    });
    let plaene: Vec<Plan> = plaene.collect();
    let baut = |p: &Plan| p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == bau));
    let holt = |p: &Plan| p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(_), crate::Ware::Stamm, _))));
    println!("{platz} Plätze, {} frei: {:?}", frei.len(), plaene.iter().map(|p| (baut(p), holt(p))).collect::<Vec<_>>());
    assert!(plaene.iter().take(platz).all(baut), "{plaene:?}");
    // The site is full: the next one sees to the trunk.
    assert!(plaene.len() <= platz || holt(&plaene[platz]), "{plaene:?}");
}

#[test]
fn auch_bei_wechselnden_ecken_merkt_der_karren_dass_er_festsitzt() {
    let mut w = Welt::neu(1);
    let m = &mut w.leute[0];
    m.fuhre = Fuhre::Karre;
    m.neuer_plan([Tun::Geh([100., 0.])].into());
    m.pfad_nehmen(vec![[100., 0.], [65., 0.]]);
    for i in 0..700 {
        m.ort = [i as f32 * 0.09, 0.];
        m.fortschritt();
        assert!(!m.steckt());
    }
    for i in 0..605 {
        m.ort = [63., (i % 2) as f32];
        m.ecke_verlegen([65., (i % 2) as f32]);
        m.stau_vorbei();
        m.fortschritt();
    }
    assert!(m.steckt());
    m.schritt_ersetzen(0, Tun::Geh([80., 0.]));
    m.fortschritt();
    assert!(!m.steckt());
}

#[test]
fn am_zahltag_bleibt_der_helfer_bei_seiner_aufgabe() {
    let mut w = Welt::neu(1);
    let ort = w.bauten[0].tuer();
    let id = w.helfer(ort, &[])[0];
    for auftrag in [Wirkung::Unterhalt, Wirkung::Zahltisch, Wirkung::Zahltruhe(true), Wirkung::Zahltruhe(false)] {
        assert!(w.rufe(id, vec![Tun::Geh(ort), Tun::Tu(Haltung::Haemmern, 12., auftrag)]));
        assert!(!w.helfer(ort, &[]).contains(&id));
    }
}

/// A cart that has missed a bend must still find its way to the other side with the same load.
#[test]
fn dauerlauf_karre_sucht_auch_auf_dem_letzten_stueck() {
    let mut w = Welt::neu(1);
    let ort = [22., 24.];
    w.stelle_hin(Wachturm, ort, 0.);
    w.nach_dem_laden();
    let mut m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    let ziel = w.karte.nah_ort([26., 24.]).unwrap();
    m.ort = w.karte.nah_ort([18., 24.]).unwrap();
    assert!(!w.karte.sieht(m.ort, ziel));
    m.drin = None;
    m.fuhre = Fuhre::Karre;
    m.aufnehmen(crate::Ware::Brennholz, 2);
    m.neuer_plan([Tun::Geh(ziel)].into());
    m.pfad_nehmen(vec![ziel]);
    m.stelle_stau(1000, 1.);
    w.verkehr.erfasse(&w.leute);
    for _ in 0..10 {
        w.mensch_schritt(&mut m, crate::SCHRITT);
        if m.pfad().len() > 1 {
            break;
        }
    }
    assert!(m.pfad().len() > 1 && m.pfad()[0] == ziel);
    assert_eq!(m.traegt(), Some((crate::Ware::Brennholz, 2)));
}

#[test]
fn dauerlauf_ein_altes_ziel_im_wachturm_endet_vor_der_wand() {
    let mut w = Welt::neu(1);
    let ort = [22., 24.];
    let id = w.stelle_hin(Wachturm, ort, 0.51);
    w.nach_dem_laden();
    let mut m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    m.ort = w.karte.nah_ort([17., 24.]).unwrap();
    m.drin = None;
    w.herren.auftrag = Some(crate::herren::Auftrag {
        id: 3879,
        herr: crate::herren::Herr::Walburga,
        ziel: crate::herren::Ziel::Waren(crate::Ware::Bier, 14),
        grund: 0,
        taler: 87,
        seit: 35,
        bis: 41,
        ort,
        gebracht: 0,
        gast: None,
    });
    w.nach_dem_laden();
    w.verkehr.erfasse(&w.leute);
    let stapel = w.herren.auftrag.as_ref().unwrap().ort;
    assert!(w.karte.frei(stapel));
    m.neuer_plan([Tun::Geh(ort), Tun::Schau(ort), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(3879, 1))].into());
    m.pfad_verwerfen();
    for _ in 0..150 {
        w.mensch_schritt(&mut m, crate::SCHRITT);
        assert!(!w.bau(id).unwrap().drin(m.ort, -0.5));
        if !matches!(m.plan().front(), Some(Tun::Geh(_))) {
            assert!(abstand(m.ort, stapel) < 2.);
            return;
        }
    }
    panic!("still on the way");
}

#[test]
fn dauerlauf_auch_ohne_wehrgang_erst_hinabsteigen() {
    let mut w = Welt::neu(1);
    w.setze_wehr(Mauer, [19., 24.], [24., 24.], 0., 0, false);
    let mut m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    (m.ort, m.hoch, m.drin) = ([22., 24.], 1., None);
    let fuss = w.innenfuss(m.ort);
    assert!(abstand(m.ort, fuss) > 1.);
    assert!(w.hinab(m.ort).is_none());
    m.neuer_plan([Tun::Geh([22., 16.])].into());
    for _ in 0..100 {
        let vorher = m.ort;
        w.mensch_schritt(&mut m, crate::SCHRITT);
        assert!(abstand(m.ort, vorher) < 0.4);
        if m.hoch == 0. {
            assert_eq!(m.ort, fuss);
            assert!(matches!(m.plan().front(), Some(Tun::Geh(_))));
            return;
        }
    }
    panic!("still on the wall");
}

#[test]
fn dauerlauf_nach_dem_bruch_zu_fuss_aus_dem_schutt() {
    let mut w = Welt::neu(1);
    w.setze_wehr(Mauer, [19., 24.], [24., 24.], 0., 0, false);
    let ort = [22., 24.];
    let fuss = w.innenfuss(ort);
    let i = w.leute.iter().position(|m| m.rolle == Rolle::Dorf && m.tauglich()).unwrap();
    let m = &mut w.leute[i];
    (m.ort, m.hoch, m.drin) = (ort, 1., None);
    m.neuer_plan([Tun::Geh([22., 16.])].into());
    w.wehrposten_pruefen();
    let mut m = w.leute[i].clone();
    assert_eq!((m.ort, m.hoch), (ort, 0.));
    for _ in 0..40 {
        let vorher = m.ort;
        w.mensch_schritt(&mut m, crate::SCHRITT);
        assert!(abstand(m.ort, vorher) < 0.3);
        if m.plan().is_empty() {
            break;
        }
    }
    assert_eq!(m.ort, fuss);
}
#[test]
fn um_den_stamm_und_nicht_hindurch() {
    let ziele = [1.4, 0.1, -0.1];
    for (hin, viele_wege) in ziele.into_iter().flat_map(|z| [(z, false), (z, true)]) {
        let mut w = Welt::neu(1);
        w.schritt();
        let baum = w.land.baeume.iter().find(|b| b.gefaellt.is_none() && b.wuchs > 0.5 && (-4..=4).all(|k| w.karte.frei([b.ort[0] + k as f32 * 0.4, b.ort[1]]))).unwrap().ort;
        let mut m = std::mem::take(w.leute.iter_mut().find(|m| m.tauglich()).unwrap());
        (m.ort, m.drin) = ([baum[0] - 0.7, baum[1]], None);
        if viele_wege {
            // Short errands from one spot are no reason to push through whatever stands there.
            (0..9).for_each(|k| m.nach_der_suche([baum[0] - 3., baum[1] + k as f32]));
        }
        m.weg_abbrechen();
        m.neuer_plan(Plan::from([Tun::Geh([baum[0] + hin, baum[1]]), Tun::Tu(Haltung::Stehen, 60., Wirkung::Nichts)]));
        for _ in 0..80 {
            w.mensch_schritt(&mut m, 0.1);
            assert!(abstand(m.ort, baum) > 0.27, "{hin} {viele_wege}: {:?} an {baum:?}", m.ort);
        }
        assert!(matches!(m.plan().front(), Some(Tun::Tu(..))), "{hin} {viele_wege}: {:?}", m.plan());
    }
}

#[test]
fn alter_karrenauftrag_haelt_vor_der_werktreppe() {
    let mut w = Welt::neu(1);
    w.land.baeume.clear();
    let id = w.stelle_hin(Holzfaeller, [25., 26.], 0.17);
    w.schritt();
    let b = w.bau(id).unwrap().clone();
    let m = &mut w.leute[0];
    m.tagwerk.tag = 0;
    m.drin = None;
    m.ort = b.welt([0., 2.5]);
    m.fuhre = Fuhre::Karre;
    m.neuer_plan([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Haltung::Heben, 1.2, Wirkung::Nimm(Stelle::Bau(id), Brennholz, 4))].into());
    let w = Welt::laden(&w.speichern()).unwrap();
    let Tun::Geh(o) = w.leute[0].plan()[0] else { panic!() };
    let rad = [0, 1].map(|i| o[i] + (b.ort[i] - o[i]) * 1.91 / abstand(o, b.ort));
    for k in [(b.ort, b.dreh, b.mass()), (b.welt([0., 2.72]), b.dreh, [1.52, 1.44])] {
        let d = crate::platz::abstand_kasten(rad, &k).1;
        assert!(d >= crate::platz::KARRENRAD, "Rad bei {rad:?}, Abstand {d}");
    }
    assert!(b.drin(o, 2.8));
}

#[test]
fn wagenweg_um_werkstatt_und_treppe() {
    let mut w = Welt::neu(1);
    w.land.baeume.clear();
    let id = w.stelle_hin(Holzfaeller, [6.5, 26.5], 0.);
    w.schritt();
    let b = w.bau(id).unwrap().clone();
    for z in [0., 3.] {
        let (von, nach) = (b.welt([-3., z]), b.welt([4., z]));
        let weg = w.treppenweg(von, nach, true).unwrap();
        assert_eq!(weg.last(), Some(&nach));
        for k in [(b.ort, b.dreh, b.mass()), (b.welt([0., 2.72]), b.dreh, [1.52, 1.44])] {
            assert!(weg.windows(2).all(|p| !crate::weg::kreuzt(p[0], p[1], &k)), "{weg:?}");
        }
    }
}

#[test]
fn beide_fuhrwerke_vom_holzplatz_in_jedes_lager() {
    let mut tal = Welt::neu(1);
    tal.ohne_vorfaelle = true;
    tal.land.baeume.clear();
    let holz = tal.stelle_hin(Holzfaeller, [25., 26.], 0.17);
    let keller = tal.stelle_hin(Keller, [15., 22.], 0.);
    tal.schritt();
    let b = tal.bau(holz).unwrap().clone();
    for ziel in [tal.bauten[0].id, tal.bauten[1].id, keller] {
        assert!(tal.bau(ziel).unwrap().art.lager());
        for fuhre in [Fuhre::Karre, Fuhre::Ochse] {
            let mut w = tal.clone();
            w.bau_mut(holz).unwrap().stelle_lager(Brennholz, 4);
            w.buch.rein[Brennholz as usize] += 4;
            let vorher = w.bau(ziel).unwrap().lager()[Brennholz];
            let mut m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
            (m.ort, m.blick, m.fuhre, m.drin) = (b.welt([0., 12.]), b.dreh + std::f32::consts::PI, fuhre, None);
            m.pfad_verwerfen();
            let mut p = Plan::new();
            w.hole(&mut p, Stelle::Bau(holz), b.tuer(), Brennholz, 4);
            w.bringe(&mut p, ziel, Brennholz, 4);
            w.zufahrt(&m, &mut p);
            m.neuer_plan(p);
            w.leute = vec![m];
            w.nach_dem_laden();
            for _ in 0..1800 {
                w.schritt();
                if let Some((was, o, d)) = w.gespann_steckt(&w.leute[0]) {
                    assert_ne!(was, b.art.name(), "{fuhre:?} bei {o:?} um {d} im Sockel, {:?}", w.leute[0].plan());
                }
                if w.bau(ziel).unwrap().lager()[Brennholz] == vorher + 4 {
                    break;
                }
            }
            assert_eq!(w.bau(ziel).unwrap().lager()[Brennholz], vorher + 4, "{fuhre:?} nach {ziel}: {:?}", w.leute[0].plan());
        }
    }
}
