//! What a farm does once the corn is in.
use regeln::hof::Zeug;
use regeln::leute::{Haltung, Rolle, Tun, Wer, Wirkung};
use regeln::tenne::{Griff, Lage, NACHLESE};
use regeln::*;

const HOF: Ort = [25., 26.];
/// A farm with two fields and a hand for each, on this day of the year at this hour.
fn hof(tag: u32, stunde: f32, garben: u8) -> (Welt, u32, [u32; 2]) {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.land.baeume.clear();
    let id = w.stelle_hin(Art::Bauernhof, HOF, 0.);
    let felder = [[8., 22.], [8., 38.]].map(|o| w.stelle_hin(Art::Acker, o, 0.));
    for f in felder {
        let b = w.bau_mut(f).unwrap();
        (b.an, b.wuchs, b.reif) = (Some(id), 0.3, 0);
    }
    w.tenne_suchen(id);
    w.bau_mut(id).unwrap().hof_steht = bauen::ALLES;
    w.bau_mut(id).unwrap().tenne.as_mut().unwrap().garben = garben;
    let mut frei = felder.iter();
    for m in w.leute.iter_mut().filter(|m| m.id != 0 && m.rolle == Rolle::Dorf && m.wer != Wer::Kind) {
        m.arbeit = frei.next().copied();
        m.fest = true;
        m.ort = [HOF[0], HOF[1] + 9.];
    }
    w.zeit = ((tag as f32 + stunde / 24.) * TAG) as f64;
    (w, id, felder)
}
/// The one over the village of `hof`.
const HIMMEL: wetter::Himmel = wetter::Himmel(1);
fn trocken(tage: std::ops::Range<u32>) -> u32 {
    tage.clone().find(|t| (0..60).all(|k| !HIMMEL.faellt(((*t as f32 + (7. + k as f32 / 6.) / 24.) * TAG) as f64))).unwrap_or(tage.start)
}
#[test]
fn im_winter_dreschen_zwei_im_takt_und_kein_korn_entsteht() {
    let (mut w, id, _) = hof(trocken(12..16), 7.2, 6);
    assert!(w.tenne(w.bau(id).unwrap()).is_some(), "keine Tenne auf freiem Feld");
    let korn = w.bestand(Ware::Korn);
    let (mut zu_zweit, mut stand, mut sack) = (0., vec![], false);
    for _ in 0..(0.36 * TAG / SCHRITT) as u32 {
        w.schritt();
        let s = w.tenne(w.bau(id).unwrap()).unwrap();
        let da: Vec<_> = w.leute.iter().filter(|m| m.haltung == Haltung::Dreschen && matches!(m.plan().front(), Some(Tun::Tu(Haltung::Dreschen, ..)))).collect();
        for m in &da {
            assert!((abstand(m.ort, s.welt(regeln::tenne::MITTE)) - 1.72).abs() < 0.3, "drischt neben der Tenne");
        }
        if let [a, b] = da[..] {
            assert!(w.drischt_dagegen(a) != w.drischt_dagegen(b) && abstand(a.ort, b.ort) > 3.);
            zu_zweit += SCHRITT;
        }
        let t = w.bau(id).unwrap().tenne.as_ref().unwrap();
        if stand.last() != Some(&t.lage) {
            stand.push(t.lage);
        }
        sack |= w.leute.iter().any(|m| m.festlast() == Some(regeln::festbau::Festlast::Korn));
    }
    assert!(zu_zweit > 15., "nur {zu_zweit} s zu zweit");
    assert!(stand.starts_with(&[Lage::Leer, Lage::Eine, Lage::Zwei, Lage::Stroh, Lage::Korn, Lage::Leer]), "{stand:?}");
    assert!(sack && w.bau(id).unwrap().tenne.as_ref().unwrap().garben <= 4);
    assert_eq!(w.bestand(Ware::Korn), korn);
    w.bilanz().unwrap();
}
#[test]
fn im_fruehling_und_im_regen_ruht_der_flegel() {
    let nass = (8..16)
        .chain(24..32)
        .chain(40..48)
        .flat_map(|t| (8..14).map(move |h| (t, h as f32)))
        .find(|&(t, h)| (0..12).all(|k| HIMMEL.faellt(((t as f32 + (h + k as f32 / 12.) / 24.) * TAG) as f64)));
    let (tag, stunde) = nass.expect("kein nasser Vormittag");
    for (tag, stunde, sek) in [(trocken(0..4), 7.5, 200.), (tag, stunde, 40.)] {
        let (mut w, id, _) = hof(tag, stunde, 6);
        for _ in 0..(sek / SCHRITT) as u32 {
            w.schritt();
            assert!(!w.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hofwerk(_, Griff::Nimm | Griff::Drisch))))), "Tag {tag}, {stunde} Uhr");
        }
        assert_eq!(w.bau(id).unwrap().tenne.as_ref().unwrap().garben, 6);
    }
}
#[test]
fn vor_dem_umgraben_wird_nachgelesen() {
    let (mut w, id, felder) = hof(trocken(8..12), 7.2, 0);
    let b = w.bau_mut(felder[0]).unwrap();
    (b.garben, b.wuchs) = (14, 0.02);
    let mut arm_voll = false;
    for _ in 0..(0.4 * TAG / SCHRITT) as u32 {
        w.schritt();
        arm_voll |= w.leute.iter().any(|m| m.festlast() == Some(regeln::festbau::Festlast::Garbe));
    }
    let gelesen = w.bau(felder[0]).unwrap().tenne.as_ref().unwrap().garben;
    assert!(arm_voll && gelesen == NACHLESE, "{gelesen} Garben gelesen");
    assert!(w.bau(id).unwrap().tenne.as_ref().unwrap().garben + 2 >= NACHLESE);
    w.bilanz().unwrap();
}
/// In the morning somebody finds room for a floor, and it is laid before anybody threshes on it.
#[test]
fn eine_tenne_wird_erst_gebaut() {
    let (mut w, id, _) = hof(trocken(12..16), 4.8, 6);
    w.bau_mut(id).unwrap().tenne = Some(Default::default());
    let mut gebaut = false;
    for _ in 0..(0.3 * TAG / SCHRITT) as u32 {
        w.schritt();
        let b = w.bau(id).unwrap();
        gebaut |= b.tenne.as_ref().unwrap().ort.is_some() && b.hof_steht != bauen::ALLES;
        assert!(w.tenne(b).is_none() || gebaut);
    }
    assert!(gebaut && w.tenne(w.bau(id).unwrap()).is_some());
}
/// On most farms of a grown village there is room for a floor, and nothing stands on it.
#[test]
fn die_tenne_liegt_frei() {
    let (w, id, _) = hof(1, 12., 0);
    let v = w.hof(w.bau(id).unwrap());
    let s = v.iter().find(|s| s.was == Zeug::Tenne).unwrap();
    assert_eq!(v.iter().filter(|s| matches!(s.was, Zeug::Tenne | Zeug::Misthaufen)).count(), 2);
    for p in (0..63).map(|k| [(k % 9) as f32 * 0.55 - 2.2, (k / 9) as f32 * 0.6 - 1.8]).map(|q| s.welt(q)) {
        assert!(!v.iter().any(|x| x.was != Zeug::Tenne && x.drin(p, 0.05)) && !w.bauten.iter().any(|b| b.drin(p, 0.1)));
    }
}
#[test]
fn die_tenne_liegt_nicht_auf_dem_sautrog() {
    let (mut w, id, _) = hof(1, 12., 0);
    let trog = w.bau(id).unwrap().welt(w.bau(id).unwrap().sautrog());
    // An old game has laid it there.
    w.bau_mut(id).unwrap().tenne.as_mut().unwrap().ort = Some((trog, 0.));
    assert!(w.tenne(w.bau(id).unwrap()).is_none());
    w.tenne_suchen(id);
    let v = w.hof_soll(w.bau(id).unwrap());
    assert!(!v.iter().find(|s| s.was == Zeug::Tenne).unwrap().drin(trog, 0.8));
}
#[test]
fn das_tor_ist_in_der_mitte_der_front() {
    for art in [Art::Acker, Art::Weide] {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(art, HOF, 0.);
        let [b, t] = art.plan().mass.map(|m| m / 2. - 0.078);
        let steht = |x: f32| w.zaeune().iter().any(|(o, dreh, m)| dreh.abs() < 0.01 && (o[1] - HOF[1] - t).abs() < 0.1 && (o[0] - HOF[0] - x).abs() < m[0] / 2.);
        for x in (0..60).map(|k| k as f32 * 0.1 + 0.05).filter(|&x| x < b) {
            assert!(steht(x) == steht(-x) && steht(x) == (x > 2.), "{art:?} {x}");
        }
        assert_eq!(w.bau(id).unwrap().art, art);
    }
}
#[test]
fn vor_dem_handwerkerhaus_wird_gewebt_geflickt_und_geschustert() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.land.baeume.clear();
    let id = w.stelle_hin(Art::Handwerkerhaus, HOF, 0.);
    w.bau_mut(id).unwrap().hof_steht = bauen::ALLES;
    for m in w.leute.iter_mut().filter(|m| m.id != 0 && m.rolle == Rolle::Dorf && m.wer != Wer::Kind) {
        (m.arbeit, m.fest, m.ort) = (None, true, [HOF[0], HOF[1] + 9.]);
    }
    // Dry, no market day, and nothing else to do in the village.
    let tag = (12..90)
        .find(|&t| kalender::jahreszeit(t) == 3 && !w.haendlertag(t) && (0..60).all(|k| !w.himmel().faellt(((t as f32 + (7. + k as f32 / 6.) / 24.) * TAG) as f64)))
        .unwrap();
    w.zeit = ((tag as f32 + 7.5 / 24.) * TAG) as f64;
    let vorher = w.alles();
    let b = w.bau(id).unwrap().clone();
    let (mut webt, mut naeht, mut klopft, mut teppich) = (0., 0., 0., false);
    let mut nass = 0.;
    for _ in 0..(0.4 * TAG / SCHRITT) as u32 {
        w.schritt();
        // Elsewhere somebody may well mend a shirt on the bench before the own door.
        let da = |h| w.leute.iter().filter(move |m| m.haltung == h && (h == Haltung::Weben || abstand(m.ort, HOF) < 12.));
        for m in da(Haltung::Weben) {
            assert!(abstand(m.ort, b.welt(regeln::stube::WEBSTUHL)) < 0.75, "webt ohne Webstuhl");
        }
        assert!(da(Haltung::Weben).count() <= 1 && da(Haltung::Naehen).chain(da(Haltung::Schustern)).count() <= 2);
        webt += da(Haltung::Weben).count() as f32 * SCHRITT;
        naeht += da(Haltung::Naehen).count() as f32 * SCHRITT;
        klopft += da(Haltung::Schustern).count() as f32 * SCHRITT;
        // The first drops drive everybody in.
        if w.himmel().faellt(w.zeit) {
            nass += (da(Haltung::Weben).count() + da(Haltung::Schustern).count()) as f32 * SCHRITT;
        }
        teppich |= w.leute.iter().any(|m| m.festlast() == Some(regeln::festbau::Festlast::Teppich));
    }
    assert!(nass < 2., "{nass:.1} s im Regen gewebt und geklopft");
    println!("webt {webt:.0} s, näht {naeht:.0} s, klopft {klopft:.0} s, Teppich {teppich}");
    assert!(webt > 60. && naeht > 20. && klopft > 20. && teppich, "webt {webt:.0} s, näht {naeht:.0} s, klopft {klopft:.0} s, Teppich {teppich}");
    // Out of rags for the house itself: no cloth comes from nowhere.
    assert_eq!(w.alles()[Ware::Tuch as usize], vorher[Ware::Tuch as usize]);
}
#[test]
fn der_ochse_kommt_aus_dem_stall_ins_joch_und_wieder_zurueck() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.land.baeume.clear();
    let id = w.stelle_hin(Art::Ochsenstall, HOF, 0.);
    w.bau_mut(id).unwrap().hof_steht = bauen::ALLES;
    let wer = w.leute.iter().find(|m| m.id != 0 && m.rolle == Rolle::Dorf && m.wer != Wer::Kind).unwrap().id;
    for m in w.leute.iter_mut() {
        m.fest = true;
        if m.id == wer {
            (m.arbeit, m.ort) = (Some(id), [HOF[0] + 4., HOF[1] + 9.]);
        }
    }
    // Something worth an ox lies far off.
    w.dinge.push(regeln::welt::Ding { id: 900_000, ort: [-20., 40.], dreh: 0., ware: Ware::Stein, menge: 8, seit: 0., holz: 0, hoch: 0., verplant: 0 });
    w.zeit = ((40. + 8. / 24.) * TAG) as f64;
    let b = w.bau(id).unwrap().clone();
    let (mut lose, mut wagen, mut im_joch, mut daheim, mut fett) = (0., None, false, false, false);
    let mut vorher: Option<Ort> = None;
    for _ in 0..(0.75 * TAG / SCHRITT) as u32 {
        w.schritt();
        let m = w.wer(wer).unwrap();
        fett |= m.haltung == Haltung::Schmieren;
        let Some([o, k]) = m.zug.filter(|_| m.fuhre == regeln::leute::Fuhre::Ochse) else {
            daheim |= im_joch;
            vorher = None;
            continue;
        };
        match vorher {
            // Not out of nowhere, and never in a leap.
            None => assert!(abstand(o, Welt::ochsenplatz(&b)) < 0.6, "der Ochse beginnt bei {o:?}"),
            Some(v) => assert!(
                abstand(v, o) < 0.6,
                "der Ochse springt {:.2} m, lose {}, {:?}, drin {:?}, {:?}, Hand {:?}, {v:?} nach {o:?}",
                abstand(v, o),
                m.lose,
                m.haltung,
                m.drin,
                m.plan().front(),
                m.ort
            ),
        }
        vorher = Some(o);
        if m.lose {
            lose += SCHRITT;
            let steht = *wagen.get_or_insert(k);
            assert!(abstand(steht, k) < 0.01, "der Wagen rollt ohne Ochsen");
        } else {
            if wagen.take().is_some() {
                let z = w.deichsel(w.bau(id).unwrap());
                assert!(im_joch || abstand(o, z[0]) < 0.3, "angespannt {:.2} m neben der Deichsel", abstand(o, z[0]));
            }
            im_joch = true;
        }
    }
    println!("lose {lose:.0} s, im Joch {im_joch}, daheim {daheim}, Fett {fett}");
    assert!(lose > 8. && im_joch && daheim && fett, "lose {lose:.0} s, im Joch {im_joch}, daheim {daheim}, Fett {fett}");
}
/// One of them works alone in this workshop from this hour on. How long he had his hands on it, by the hour.
fn werkstunden(art: Art, vorrat: &[(Ware, u16)], ab: f32, stunden: f32, was: &[Haltung]) -> [f32; 24] {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.land.baeume.clear();
    let id = w.stelle_hin(art, HOF, 0.);
    let b = w.bau_mut(id).unwrap();
    (b.betrieb, b.hof_steht) = (bauen::Betrieb::Immer, bauen::ALLES);
    vorrat.iter().for_each(|&(x, n)| b.stelle_lager(x, n));
    let wer = w.leute.iter().find(|m| m.id != 0 && m.rolle == Rolle::Dorf && m.wer != Wer::Kind).unwrap().id;
    for m in w.leute.iter_mut() {
        m.fest = true;
        m.arbeit = (m.id == wer).then_some(id);
    }
    w.zeit = (ab * TAG) as f64;
    let mut v = [0.; 24];
    let ende = w.zeit + (stunden / 24. * TAG) as f64;
    while w.zeit < ende {
        w.schritt();
        if was.contains(&w.wer(wer).unwrap().haltung) {
            v[w.stunde() as usize] += SCHRITT;
        }
    }
    v
}
#[test]
fn der_baecker_ist_ab_vier_am_ofen() {
    let v = werkstunden(Art::Backstube, &[(Ware::Mehl, 10)], 1.95, 22., &[Haltung::Kneten, Haltung::Einschiessen, Haltung::Ausbacken]);
    assert!(v[4] + v[5] > 8. && v[..4].iter().sum::<f32>() == 0. && v[19..].iter().sum::<f32>() == 0., "{v:?}");
}
#[test]
fn vor_dem_markttag_brennt_beim_schmied_licht() {
    let schmied = |tag: f32| werkstunden(Art::Schmiede, &[(Ware::Eisen, 5), (Ware::Brennholz, 6)], tag + 17. / 24., 6.8, &[Haltung::Schmieden, Haltung::Gluehen]);
    // The evening before a wagon comes, and one before a day without.
    let w = Welt::neu(1);
    let abend = |kommt: bool| (1..9).find(|&t| w.haendlertag(t + 1) == kommt).unwrap() as f32;
    let (vor, sonst) = (schmied(abend(true)), schmied(abend(false)));
    // One piece and no more.
    assert!(vor[20..].iter().sum::<f32>() > 15. && vor[20..].iter().sum::<f32>() < 115., "{vor:?}");
    // On other evenings he only finishes what is in the fire.
    assert_eq!(sonst[22..].iter().sum::<f32>(), 0., "{sonst:?}");
}
/// Nobody grazes on snow: the shepherd brings an armful from the farm every winter morning, and none in summer.
#[test]
fn im_schnee_bekommen_die_schafe_heu() {
    for (tag, liegt) in [(kalender::im_jahre(0, kalender::am(12, 24)), true), (kalender::im_jahre(0, kalender::am(1, 6)), true), (5, false)] {
        let (mut w, id, felder) = hof(tag, 7.2, 0);
        w.bau_mut(felder[0]).unwrap().art = Art::Weide;
        let mut da = false;
        for _ in 0..(0.35 * TAG / SCHRITT) as u32 {
            w.schritt();
            da |= w.heu_liegt(w.bau(felder[0]).unwrap());
        }
        assert_eq!(da, liegt, "Tag {tag}, Hof {id}");
    }
}
/// Shearing is in May: until then the coats are thick, one sheep after the other loses its own, and by autumn it has grown again.
#[test]
fn geschoren_wird_im_mai() {
    let (mut w, _, felder) = hof(0, 5.5, 0);
    let id = felder[0];
    w.bau_mut(id).unwrap().art = Art::Weide;
    let mut wolle = [0.; kalender::JAHR as usize];
    let (mut dick, mut zuletzt) = ([0f32; kalender::JAHR as usize], 0);
    while w.tag() < kalender::JAHR {
        w.schritt();
        let (t, b) = (w.tag().min(kalender::JAHR - 1) as usize, w.bau(id).unwrap());
        dick[t] = (0..6).map(|i| w.wolle(b, i)).sum::<f32>() / 6.;
        assert!(t == 3 || t == 4 || b.reif == 0, "Tag {t}: {} Schafe warten auf die Schere", b.reif);
        let da = w.buch.rein[Ware::Wolle as usize];
        wolle[t] += (da - zuletzt) as f32;
        zuletzt = da;
    }
    assert_eq!(wolle[3] + wolle[4], regeln::not::SCHUR as f32, "{wolle:?}");
    assert_eq!(wolle.iter().sum::<f32>(), regeln::not::SCHUR as f32, "{wolle:?}");
    assert!(dick[2] > 0.9 && dick[5] < 0.3 && dick[19] > 0.75, "{dick:?}");
}
/// Nobody digs or sows a whole field from one spot, and the sheaf lies where it was tied.
#[test]
fn feldarbeit_geht_ueber_den_acker() {
    for (wuchs, reif, was, weit) in [(0.02, 0, Haltung::Graben, 5.), (0.12, 0, Haltung::Saeen, 12.), (0.5, 0, Haltung::Jaeten, 2.), (0.97, 25, Haltung::Binden, 0.)] {
        let (mut w, _, felder) = hof(trocken(if reif > 0 { 7..9 } else { 0..3 }), 8., 0);
        for f in felder {
            let b = w.bau_mut(f).unwrap();
            (b.wuchs, b.reif, b.garben) = (wuchs, reif, reif);
        }
        let (mut anfang, mut schnitt) = (None, 0_f32);
        let (mut orte, mut saet, mut garbe): (Vec<Ort>, f32, Option<Ort>) = (vec![], 0., None);
        let id = w.leute.iter().find(|m| m.arbeit == Some(felder[0])).unwrap().id;
        for _ in 0..(200. / SCHRITT) as u32 {
            w.schritt();
            let m = w.wer(id).unwrap();
            if m.saet() {
                saet += SCHRITT;
                assert!(w.bau(felder[0]).unwrap().drin(m.ort, 0.3) && m.tempo < 0.9, "{:?} {} {:?} {:?}", m.ort, m.tempo, m.haltung, m.pfad());
            }
            if m.haltung == Haltung::Sicheln {
                let von = *anfang.get_or_insert(m.ort);
                schnitt = schnitt.max(abstand(von, m.ort));
            } else {
                anfang = None;
            }
            if m.haltung == was {
                orte.push(m.ort);
            }
            if m.haltung == Haltung::Binden {
                garbe = Some([m.ort[0] + 0.5 * m.blick.sin(), m.ort[1] + 0.5 * m.blick.cos()]);
            } else if let Some(o) = garbe.take() {
                assert!(
                    w.dinge.iter().any(|d| d.ware == Ware::Korn && abstand(d.ort, o) < 0.1),
                    "keine Garbe bei {o:?}: {:?}",
                    w.dinge.iter().map(|d| (d.ware, d.ort)).collect::<Vec<_>>()
                );
            }
        }
        let quer = orte.iter().map(|o| abstand(*o, orte[0])).fold(0., f32::max);
        assert!(!orte.is_empty() && quer >= weit, "{was:?}: nur {quer} m");
        assert!(saet > 15. || was != Haltung::Saeen, "sät nur {saet} s im Gehen");
        assert!(was != Haltung::Binden || schnitt > 0.35, "beim Sicheln nur {schnitt} m vorgerückt");
        w.bilanz().unwrap();
    }
}

/// Only the second field got seed. A few turns of the spade on the first must not give grain.
#[test]
fn ohne_saat_keine_ernte() {
    let (mut w, _, [leer, bestellt]) = hof(0, 7., 0);
    w.bau_mut(leer).unwrap().wuchs = 0.;
    for _ in 0..6000 {
        w.schritt();
        if w.bau(leer).unwrap().wuchs > 0. {
            break;
        }
    }
    let gegraben = w.bau(leer).unwrap().wuchs;
    assert!(gegraben > 0. && gegraben < bauen::GEGRABEN);
    for id in [leer, bestellt] {
        w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Steht)).unwrap();
    }
    for tag in 1..=kalender::naechster(0, kalender::ERNTE) {
        w.zeit = tag as f64 * TAG as f64 - 0.01;
        w.schritt();
    }
    assert!(w.bau(bestellt).unwrap().reif > 0);
    let b = w.bau(leer).unwrap();
    assert_eq!((b.reif, b.wuchs), (0, gegraben));
}

#[test]
fn stehen_gelassenes_korn_ist_keine_wintersaat() {
    let (mut w, _, [alt, roggen]) = hof(0, 7., 0);
    for id in [alt, roggen] {
        w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Steht)).unwrap();
    }
    let b = w.bau_mut(alt).unwrap();
    (b.wuchs, b.reif, b.garben) = (1., 25, 25);
    for tag in kalender::naechster(0, kalender::WINTER)..=kalender::im_jahre(1, kalender::ERNTE) {
        w.zeit = tag as f64 * TAG as f64 - 0.01;
        w.schritt();
    }
    assert!(w.bau(roggen).unwrap().reif > 0);
    assert_eq!(w.bau(alt).unwrap().reif, 0);
}

#[test]
fn eine_versaeumte_schur_wird_im_winter_nicht_nachgeholt() {
    let (mut w, _, [id, _]) = hof(0, 7., 0);
    w.bau_mut(id).unwrap().art = Art::Weide;
    w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Steht)).unwrap();
    for tag in 1..=kalender::naechster(0, kalender::WINTER) {
        w.zeit = tag as f64 * TAG as f64 - 0.01;
        w.schritt();
        if w.im_jahr() == kalender::SCHUR {
            assert_eq!(w.bau(id).unwrap().reif, not::SCHUR);
        } else if w.im_jahr() == kalender::ROGGEN {
            assert_eq!(w.bau(id).unwrap().reif, 0);
        }
    }
    assert_eq!(w.jahreszeit(), 3);
    w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Bedarf)).unwrap();
    let b = w.bau(id).unwrap();
    assert_eq!(b.reif, 0, "keine Schur im Schnee");
    assert!(w.wolle(b, 0) > 0.75);
}
