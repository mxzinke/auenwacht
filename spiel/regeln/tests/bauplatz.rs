//! What stands beside what: roofs and walks, roads and walls, doorsteps and brooks, fences and beds.
use regeln::bauen::{Nein, fluegel_tief};
use regeln::hof::Zeug;
use regeln::leute::{Tun, Wirkung};
use regeln::strasse::Decke;
use regeln::*;

fn reif(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.offen = wunsch::REIHE.len() - 1;
    w.wehr_frei = true;
    w.zeit = 0.3 * TAG as f64;
    w.bauten[0].einlagern(Ware::Stein, 80);
    w.buch.rein[Ware::Stein as usize] += 80;
    w.schritt();
    w
}
fn rund(um: Ort, n: usize) -> impl Iterator<Item = Ort> {
    (0..n).map(move |k| (3. + 0.03 * k as f32, k as f32 * 2.399)).map(move |(r, a)| [um[0] + r * a.sin(), um[1] + r * a.cos()])
}
/// Whichever came first: no eaves over the walk, neither inside nor outside of the wall.
#[test]
fn kein_dach_ueber_dem_wehrgang() {
    let mut w = reif(3);
    let von = w.bauten[0].ort;
    let o = rund(von, 3000).find(|&o| abstand(o, von) > 30. && w.pruefe(Art::Handwerkerhaus, o, 0.5).is_ok()).expect("kein Platz");
    let id = w.stelle_hin(Art::Handwerkerhaus, o, 0.5);
    let haus = w.bau(id).unwrap().clone();
    let mut steht = 0;
    for k in 0..24 {
        // Closer and closer past each side of it.
        let (weit, d) = (4. + 0.5 * (k / 4) as f32, 0.5 + (k % 4) as f32 * 1.5708);
        let p = |l: f32| [o[0] + weit * d.sin() + l * d.cos(), o[1] + weit * d.cos() - l * d.sin()];
        let z = w.zug(&[p(-12.), p(12.)], false, &[]);
        for s in z.stuecke.iter().filter(|s| s.nein.is_none() && !s.natur && s.art == Art::Mauer) {
            let mut v = w.clone();
            v.zug_hin(&[s.a, s.b], false, 1);
            for m in v.bauten.iter().filter(|b| b.art == Art::Mauer) {
                steht += 1;
                assert!(!m.dach_stoesst_an(&haus), "Mauer {:?} unter dem Dach, {weit} m", m.ort);
            }
        }
    }
    assert!(steht > 10, "nur {steht} Stücke");
}
#[test]
fn durch_die_mauer_nur_am_tor() {
    let mut w = reif(1);
    let p = w.ring_vorschlag().expect("kein Ring");
    w.zug_hin(&p, true, 1);
    w.schritt();
    let quer = |b: &Bau| vec![b.welt([0., -7.]), b.welt([0., 7.])];
    let frei = |w: &Welt, b: &Bau| (-14..=14).filter(|k: &i32| k.abs() > 6).all(|k| w.strasse_frei(b.welt([0., k as f32 * 0.5])).is_ok());
    let mauer = w.bauten.iter().find(|b| b.art == Art::Mauer && frei(&w, b)).expect("keine freie Mauer").clone();
    let v = w.vorschlag(&[quer(&mauer)], Decke::Kies);
    assert!(v.neu.is_empty() && v.nein == Some(Nein::Mauer), "{:?}", v.nein);
    assert_eq!(w.befehl(Befehl::Strasse { zuege: vec![quer(&mauer)], decke: Decke::Kies }), Err(Nein::Mauer));
    let turm = w.bauten.iter().find(|b| b.art == Art::Eckturm).expect("kein Turm").clone();
    assert_eq!(w.vorschlag(&[quer(&turm)], Decke::Kies).nein, Some(Nein::Mauer));
    let tor = w.bauten.iter().find(|b| b.art == Art::Tor && frei(&w, b)).expect("kein freies Tor").clone();
    let v = w.vorschlag(&[quer(&tor)], Decke::Kies);
    assert!(v.nein != Some(Nein::Mauer) && v.laenge + w.befestigt(&[quer(&tor)]) > 11., "{:?} {} m", v.nein, v.laenge);
    // And the way somebody looks for by himself leads through a gate as well.
    let z = w.trasse(tor.welt([0., -8.]), &[tor.welt([0., 8.])]).expect("kein Weg durchs Tor");
    assert!(w.vorschlag(&[z], Decke::Kies).nein != Some(Nein::Mauer));
}
/// A wall drawn over a road that finds no room for its gate there: the road ends before it.
#[test]
fn keine_strasse_unter_der_mauer() {
    let mut w = reif(1);
    let tor = w.bauten[0].tuer();
    let ziel = rund(tor, 3000).filter(|p| abstand(*p, tor) > 34.).find(|p| w.strasse_frei(*p).is_ok() && w.trasse(tor, &[*p]).is_some()).unwrap();
    let zug = w.trasse(tor, &[ziel]).unwrap();
    let _ = w.befehl(Befehl::Strasse { zuege: vec![zug], decke: Decke::Kies });
    for b in w.bauten.iter_mut().filter(|b| b.art == Art::Weg) {
        b.stelle_bau(1., Some(b.preis()));
    }
    w.schritt();
    let p = w.ring_vorschlag().unwrap();
    let _ = w.befehl(Befehl::Zug { punkte: p, zu: true });
    for b in w.bauten.iter().filter(|b| matches!(b.art, Art::Mauer | Art::Eckturm)) {
        for s in &w.land.strassen {
            assert!(strasse::gleichmaessig(&s.punkte, 0.3).iter().all(|p| !b.drin(*p, 0.1)), "{:?} {:?} auf der Straße", b.art, b.ort);
        }
    }
}
/// One road beside the other is the same road.
#[test]
fn zwei_wege_nebeneinander_sind_einer() {
    let mut w = reif(1);
    let tor = w.bauten[0].tuer();
    let ziel = rund(tor, 3000).filter(|p| abstand(*p, tor) > 26.).find(|p| w.strasse_frei(*p).is_ok() && w.trasse(tor, &[*p]).is_some()).unwrap();
    let zug = w.trasse(tor, &[ziel]).unwrap();
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Kies }).unwrap();
    let daneben: Vec<Ort> = zug.iter().map(|p| [p[0] + 1.3, p[1] + 1.1]).collect();
    assert!(w.vorschlag(&[daneben], Decke::Kies).neu.iter().all(|z| strasse::laenge(z) < 3.));
}
#[test]
fn die_haustreppe_bleibt_trocken() {
    let mut w = reif(2);
    let mut n = 0;
    let bach: Vec<Ort> = w.land.laeufe.iter().flatten().map(|q| [q[0], q[1]]).filter(|p| abstand(*p, w.bauten[0].ort) < 75.).collect();
    assert!(bach.len() > 20);
    let mut plaetze = vec![];
    for (i, b) in bach.iter().enumerate().step_by(3) {
        for k in 0..8 {
            let (a, r) = (k as f32 * 0.785, 5. + (i % 6) as f32);
            plaetze.push(([b[0] + r * a.sin(), b[1] + r * a.cos()], (i % 7) as f32 * 0.9));
        }
    }
    let ohne = w.bauten.len();
    for (o, d) in plaetze {
        for art in [Art::Wohnhaus, Art::Handwerkerhaus, Art::Bauernhof] {
            if w.pruefe(art, o, d).is_ok() {
                n += 1;
                let id = w.stelle_hin(art, o, d);
                let t = w.bau(id).unwrap().tuer();
                assert!(!w.land.im_bach(t) && w.land.y(t) > 0.15, "{art:?} an {o:?}: Tür im Wasser");
                w.bauten.truncate(ohne);
            }
        }
    }
    assert!(n > 5, "nur {n} Plätze am Bach");
}
#[test]
fn das_lager_brennt_nicht_im_bach() {
    for saat in 0..24 {
        let w = Welt::neu(saat);
        for l in w.land.gebiete.iter().filter_map(|g| g.lager) {
            let nass = (0..24).map(|k| (k as f32 * 0.262, 2. + (k % 3) as f32)).any(|(a, r)| w.land.im_bach([l[0] + r * a.sin(), l[1] + r * a.cos()]));
            assert!(!nass && w.land.y(l) > 0.5, "Tal {saat}: Lager {l:?} im Wasser");
        }
        assert!(w.land.baeume.iter().all(|b| !w.land.im_bach(b.ort) || w.land.laeufe.is_empty()), "Tal {saat}: Baum im Bach");
    }
}
/// Goods before a dwelling hug its wall, and what the rain spoils stays indoors.
#[test]
fn vorrat_steht_an_der_wand() {
    let mut w = reif(1);
    let haus = w.bauten.iter().find(|b| b.art == Art::Wohnhaus).unwrap().clone();
    let da: Vec<_> = Ware::ALLE.into_iter().filter_map(|x| w.stapel(&haus, x).map(|p| (x, p.0))).collect();
    assert!(!da.is_empty() && da.iter().all(|(x, _)| !matches!(x, Ware::Tuch | Ware::Werkzeug | Ware::Waffen)));
    assert!(da.iter().all(|(_, p)| haus.drin(*p, 1.8)), "{da:?}");
    let (kohl, ort) = da[0];
    w.land.strassen.push(strasse::Strasse { punkte: vec![[ort[0] - 4., ort[1]], [ort[0] + 4., ort[1]]], decke: Decke::Pflaster });
    let mut w = Welt::laden(&w.speichern()).unwrap();
    for f in 0..w.land.belag.len() {
        if abstand(w.land.ort(f), ort) < 1.2 {
            w.land.belag[f] = 2;
        }
    }
    assert!(w.stapel(&haus, kohl).is_none(), "{kohl:?} steht auf dem Pflaster");
}
#[test]
fn garten_und_feld_teilen_den_zaun() {
    let mut w = reif(3);
    let mut faelle = 0;
    let von = w.bauten[0].ort;
    let stellen: Vec<Ort> = rund(von, 3000).filter(|p| abstand(*p, von) > 32.).step_by(7).collect();
    for o in stellen {
        if faelle > 5 || w.pruefe(Art::Wohnhaus, o, 0.).is_err() {
            continue;
        }
        let ohne = w.bauten.len();
        let id = w.stelle_hin(Art::Wohnhaus, o, 0.);
        let haus = w.bau(id).unwrap().clone();
        let zaun = |w: &Welt| w.hof(&haus).into_iter().filter(|s| matches!(s.was, Zeug::Flechtzaun | Zeug::Lattenzaun)).collect::<Vec<_>>();
        let vorher = zaun(&w).len();
        let m = haus.garten([0., 0.]);
        let seite = (m[0] - o[0]).signum();
        w.stelle_hin(Art::Acker, [m[0] + seite * (2.1 + 0.5 + 6.), m[1]], 0.);
        let neu = zaun(&w);
        if vorher == 6 {
            faelle += 1;
            assert!(neu.len() + 3 <= vorher, "{} von {vorher} Zäunen neben dem Feld", neu.len());
        }
        w.bauten.truncate(ohne);
    }
    assert!(faelle > 0);
}
#[test]
fn unter_den_fluegeln_geht_man_aufrecht() {
    assert!((-10..=10).all(|k| fluegel_tief(k as f32 * 0.2) >= 2.3));
    let w = reif(4);
    let von = w.bauten[0].ort;
    let mut n = 0;
    for (k, o) in rund(von, 3000).enumerate() {
        let d = k as f32 * 0.7;
        if w.pruefe(Art::Muehle, o, d).is_ok() {
            n += 1;
            let hof = w.land.boden_unter(Art::Muehle, o, d);
            let (s, c) = d.sin_cos();
            for x in -4..=4 {
                let p = [o[0] + x as f32 * c + 4.4 * s, o[1] - x as f32 * s + 4.4 * c];
                assert!(hof + fluegel_tief(x as f32) - w.land.y(p) > 2.1, "Flügel am Boden bei {o:?}");
            }
        }
    }
    assert!(n > 20, "nur {n} Plätze für die Mühle");
}
#[test]
fn die_kapelle_gehoert_zum_dorf() {
    for saat in 0..12 {
        let mut w = reif(saat);
        let ort = rund(w.bauten[0].ort, 1500).find(|&o| w.pruefe(Art::Kapelle, o, 0.).is_ok()).unwrap();
        let id = w.stelle_hin(Art::Kapelle, ort, 0.);
        assert!(w.pruefe(Art::Wohnhaus, ort, 0.).is_err(), "man baut auf die Kapelle");
        assert_eq!(Welt::laden(&w.speichern()).unwrap().bau(id).unwrap().ort, ort);
        if saat < 3 {
            let p = w.ring_vorschlag().expect("kein Ring");
            w.zug_hin(&p, true, 1);
            w.schritt();
            let da = w.bau(id).unwrap();
            assert!(w.bauten.iter().filter(|b| b.wehr.is_some()).all(|b| (0..9).all(|i| !b.drin(da.welt([(i % 3) as f32 * 1.7 - 1.7, (i / 3) as f32 * 2.4 - 2.4]), 0.2))));
        }
    }
}
/// Somebody builds wildly for a while: into gaps, on slopes, by the brook, roads across everything and walls past houses.
/// Whatever the rules allow must stand beside each other afterwards.
#[test]
fn wild_gebaut_steht_nichts_ineinander() {
    let taeler: Vec<_> = std::thread::scope(|s| (0..6).map(|saat| s.spawn(move || wild_gebaut(saat))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let haeuser: Vec<u32> = taeler.iter().map(|t| t.0).collect();
    let fehler: Vec<String> = taeler.into_iter().flat_map(|t| t.1).collect();
    println!("gebaut {haeuser:?}, {} Fehler\n{}", fehler.len(), fehler.join("\n"));
    assert!(haeuser.iter().sum::<u32>() > 60, "{haeuser:?}");
    assert!(fehler.is_empty(), "{} Fehler, der erste: {}", fehler.len(), fehler[0]);
}
fn wild_gebaut(saat: u64) -> (u32, Vec<String>) {
    use Art::*;
    let arten = [Wohnhaus, Handwerkerhaus, Bauernhof, Backstube, Muehle, Schmiede, Taverne, Wohnhaus, Lager, Acker, Braukeller, Wachturm, Keller, Karrenschuppen, Weide];
    let mut fehler: Vec<String> = vec![];
    let mut haeuser = 0;
    let mut w = reif(saat);
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    let mut z = Zufall(saat * 77 + 5);
    for k in 0..400 {
        let um = w.bauten[(z.zahl() * w.bauten.len() as f32) as usize].ort;
        let ort = |z: &mut Zufall, r0: f32, r1: f32| {
            let (a, r) = (z.zahl() * 6.283, z.zwischen(r0, r1));
            [um[0] + r * a.sin(), um[1] + r * a.cos()]
        };
        let (o, d) = (ort(&mut z, 6., 26.), z.zahl() * 6.283);
        match k % 41 {
            4 | 9 | 17 | 30 => {
                let ziel = ort(&mut z, 12., 40.);
                // By hand as a straight line, or the way the village would choose.
                let zug = if k % 2 == 0 { Some(vec![o, ziel]) } else { w.trasse(o, &[ziel]) };
                let Some(zug) = zug else { continue };
                let _ = w.befehl(Befehl::Strasse { zuege: vec![zug], decke: if k % 3 == 0 { Decke::Pflaster } else { Decke::Kies } });
            }
            12 | 38 => {
                let e = ort(&mut z, 10., 30.);
                let _ = w.befehl(Befehl::Zug { punkte: vec![o, e, ort(&mut z, 14., 34.)], zu: false });
            }
            22 | 34 => {
                let i = (z.zahl() * w.bauten.len() as f32) as usize;
                if w.bauten[i].art != Art::Burg {
                    let id = w.bauten[i].id;
                    let _ = w.befehl(Befehl::Abriss(id));
                }
            }
            _ => {
                let art = arten[(z.zahl() * arten.len() as f32) as usize];
                if w.pruefe(art, o, d).is_ok() && w.befehl(Befehl::Bau { art, ort: o, dreh: d }).is_ok() {
                    haeuser += 1;
                }
            }
        }
        for b in w.bauten.iter_mut() {
            if b.abriss() {
                b.stelle_bau(0., Some(Default::default()));
                b.lager_raeumen();
            } else if !b.fertig() {
                b.stelle_bau(1., Some(b.preis()));
            }
        }
        w.schritt();
    }
    let steht: Vec<&Bau> = w.bauten.iter().filter(|b| b.art != Weg && b.art != Burg).collect();
    let ecken = |b: &Bau, rand: f32| {
        let m = b.mass().map(|m| m / 2. - rand);
        (-3..=3).flat_map(move |x| (-3..=3).map(move |z| [m[0] * x as f32 / 3., m[1] * z as f32 / 3.])).map(|p| b.welt(p)).collect::<Vec<_>>()
    };
    for (i, a) in steht.iter().enumerate() {
        let name = |b: &Bau| format!("{:?} {:.1}/{:.1}", b.art, b.ort[0], b.ort[1]);
        let mut nein = |was: &str, b: String| fehler.push(format!("{saat}: {} {was} {b}", name(a)));
        for b in steht.iter().skip(i + 1).filter(|b| abstand(a.ort, b.ort) < 26.) {
            if a.art.wehr() && b.art.wehr() {
                continue;
            }
            if ecken(a, 0.15).iter().any(|p| b.drin(*p, -0.15)) || ecken(b, 0.15).iter().any(|p| a.drin(*p, -0.15)) {
                nein("steht in", name(b));
            }
            // Neighbours saw off what is too much, a wall does not give way.
            if a.art.wehr() != b.art.wehr() && a.dach_stoesst_an(b) {
                nein("Dach an", name(b));
            }
            for (a, b) in [(a, b), (b, a)] {
                if ecken(a, 0.2).iter().any(|p| b.im_garten(*p, -0.2)) {
                    nein("im Garten von oder umgekehrt", name(b));
                }
                if !a.art.wehr() && ecken(b, 0.).iter().any(|p| a.im_fluegel(*p, 0.)) {
                    nein("Flügel über oder umgekehrt", name(b));
                }
            }
        }
        if a.art.wehr() {
            continue;
        }
        let t = a.tuer();
        if steht.iter().any(|b| b.id != a.id && b.drin(t, 0.)) {
            nein("Tür", "zugebaut".into());
        }
        if a.art != Fischer && (w.land.im_bach(t) || w.land.y(t) < 0.1) {
            nein("Tür", "im Wasser".into());
        }
    }
    for s in &w.land.strassen {
        for p in strasse::gleichmaessig(&s.punkte, 0.5) {
            if let Some(b) = steht.iter().find(|b| {
                if b.art == Marktplatz {
                    false
                } else if b.art == Tor {
                    b.drin(p, 0.) && ((p[0] - b.ort[0]) * b.dreh.cos() - (p[1] - b.ort[1]) * b.dreh.sin()).abs() > 1.3
                } else {
                    b.drin(p, 0.) || b.im_garten(p, 0.)
                }
            }) {
                fehler.push(format!(
                    "{saat}: Straße bei {:.1}/{:.1} in {:?} {:.1}/{:.1}, haus {} quer {:.2}",
                    p[0],
                    p[1],
                    b.art,
                    b.ort[0],
                    b.ort[1],
                    b.drin(p, 0.),
                    (p[0] - b.ort[0]) * b.dreh.cos() - (p[1] - b.ort[1]) * b.dreh.sin()
                ));
                break;
            }
        }
    }
    let auf = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(auf.bauten.len(), w.bauten.len(), "Saat {saat}: beim Laden verschwindet etwas");
    (haeuser, fehler)
}
/// Two stages side by side stand in each other's boats and nets. A house on the shore still has room for more than one.
#[test]
fn stege_halten_abstand() {
    let mut anzahl = vec![];
    for saat in 1..7 {
        let mut w = reif(saat);
        let ufer = (0..60 * 60)
            .map(|k| [(k % 60) as f32 * 2. - 20., (k / 60) as f32 * 2. - 20.])
            .find(|&o| w.pruefe(Art::Uferhaus, o, 0.).is_ok() && w.taugt(Art::Uferhaus, o, 0., Art::Fischer));
        let ufer = ufer.expect("kein Platz für ein Uferhaus");
        w.stelle_hin(Art::Uferhaus, ufer, 0.);
        // By hand one may put it anywhere along the bank, not only where the game proposes it.
        let hand = |w: &Welt| {
            (0..32 * 32 * 12)
                .map(|k| ([ufer[0] + (k / 12 % 32) as f32 - 16., ufer[1] + (k / 384) as f32 - 16.], (k % 12) as f32 * 0.5236))
                .filter(|p| w.land.nass(p.0))
                .find(|&(o, d)| w.pruefe(Art::Fischer, o, d).is_ok())
        };
        let mut stege: Vec<Ort> = vec![];
        while let Some((o, d)) = hand(&w) {
            assert!(stege.iter().all(|s| regeln::abstand(*s, o) >= 7.), "Saat {saat}: Steg bei {o:?} zu nah an {stege:?}");
            w.stelle_hin(Art::Fischer, o, d);
            stege.push(o);
        }
        anzahl.push(stege.len());
    }
    assert!(anzahl.iter().all(|n| *n > 0) && anzahl.iter().filter(|n| **n > 1).count() > 2, "Stege je Uferhaus: {anzahl:?}");
}
/// Nobody pitches a tent on a slope that he would roll down in his sleep.
#[test]
fn das_lager_steht_nicht_am_steilhang() {
    for saat in 0..24 {
        let w = Welt::neu(saat);
        for l in w.land.gebiete.iter().filter_map(|g| g.lager) {
            let y = (0..24).map(|k| (k as f32 * 0.262, 6.4)).map(|(a, r)| w.land.y([l[0] + r * a.sin(), l[1] + r * a.cos()]));
            let (tief, hoch) = y.fold((f32::MAX, f32::MIN), |(t, h), y| (t.min(y), h.max(y)));
            println!("Tal {sait} {l:?} {:.1}", hoch - tief, sait = saat);
            assert!(hoch - tief < 3.6, "Tal {saat}: Lager {l:?} fällt um {:.1} m", hoch - tief);
        }
    }
}

/// Where a stage is only planned the fish lay on the water, as if its boards were there already.
#[test]
fn auf_dem_geplanten_steg_liegt_noch_nichts() {
    let mut w = Welt::neu(1);
    w.offen = wunsch::REIHE.len() - 1;
    let wasser = (0..200 * 200).map(|k| [(k % 200) as f32 - 100., (k / 200) as f32 - 100.]);
    let ufer = wasser.clone().find(|&o| w.pruefe(Art::Uferhaus, o, 0.).is_ok() && w.taugt(Art::Uferhaus, o, 0., Art::Fischer)).unwrap();
    w.stelle_hin(Art::Uferhaus, ufer, 0.);
    let (ort, dreh) = w.anbauplaetze(Art::Fischer)[0];
    w.befehl(Befehl::Bau { art: Art::Fischer, ort, dreh }).unwrap();
    let id = w.bauten.iter().find(|b| b.art == Art::Fischer).unwrap().id;
    let kopf = w.bau(id).unwrap().welt([0., 1.]);
    assert!(w.land.nass(kopf));
    let wer = w.leute.iter().position(|m| m.tauglich()).unwrap();
    let lege = |w: &mut Welt| {
        w.buch.rein[Ware::Fisch as usize] += 1;
        let m = &mut w.leute[wer];
        (m.ort, m.drin) = (kopf, None);
        m.aufnehmen(Ware::Fisch, 1);
        m.pfad_verwerfen();
        m.neuer_plan([leute::Tun::Tu(Haltung::Ablegen, 0.2, leute::Wirkung::Fallen)].into());
        let da = w.dinge.len();
        for _ in 0..12 {
            w.schritt();
        }
        assert!(w.dinge.len() > da);
        w.dinge.last().unwrap().ort
    };
    let o = lege(&mut w);
    assert!(!w.land.nass(o), "{o:?}");
    w.bau_mut(id).unwrap().stelle_bau(1., None);
    w.nach_dem_laden();
    let o = lege(&mut w);
    assert!(w.bau(id).unwrap().drin(o, 1.), "{o:?}");
}
/// Nobody has drawn this house, and still one lays the roof from the ladder: a village runs the same with a picture and without.
#[test]
fn ohne_bild_wird_das_dach_auch_gedeckt() {
    let mut w = Welt::neu(3);
    (w.ohne_vorfaelle, w.taler, w.offen) = (true, 500, 10);
    let o = (0..4000).map(|k| (k as f32 * 2.4, 14. + k as f32 * 0.02)).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort: o, dreh: 0. }).unwrap();
    let id = w.bauten.last().unwrap().id;
    let (mut oben, mut boden) = (0, 0);
    for _ in 0..TAG as usize * 40 {
        w.schritt();
        let b = w.bauten.iter_mut().find(|b| b.id == id).unwrap();
        if b.fertig() {
            break;
        }
        for (x, n) in b.preis().paare().collect::<Vec<_>>() {
            let da = b.lager()[x] + b.verbaut()[x];
            b.einlagern(x, n.saturating_sub(da));
            w.buch.rein[x as usize] += n.saturating_sub(da) as i64;
        }
        let f = w.bau(id).unwrap().fortschritt();
        for m in w.dorf().filter(|m| (0.75..0.9).contains(&f) && abstand(m.ort, o) < 12.) {
            oben += (m.haltung == Haltung::Decken) as u32;
            boden += matches!(m.plan().front(), Some(Tun::Tu(Haltung::Haemmern, _, Wirkung::Bauen(i))) if *i == id) as u32;
        }
    }
    assert!(w.bau(id).unwrap().fertig(), "es steht bei {}", w.bau(id).unwrap().fortschritt());
    assert!(oben >= 60 && boden < oben / 10, "auf dem Dach {oben}, am Boden {boden} Zehntelsekunden");
}
/// How far the lowest ground at the walls lies under the floor, and the highest over it.
fn unter_und_ueber(w: &Welt, b: &Bau) -> (f32, f32) {
    let boden = w.land.boden_unter(b.art, b.ort, b.dreh);
    let [x, z] = b.mass().map(|m| m / 2.);
    let h = (0..64).map(|k| k as f32 / 16.).map(|t| {
        let u = t.fract() * 2. - 1.;
        w.land.y(b.welt([[u * x, -z], [x, u * z], [-u * x, z], [-x, -u * z]][t as usize]))
    });
    let (tief, hoch) = h.fold((f32::MAX, f32::MIN), |(t, h), y| (t.min(y), h.max(y)));
    (boden - tief, hoch - boden)
}
/// A slope of up to three metres is dug into a terrace: no house hangs in the air, none is stuck in the hill, and the neighbours stand as they stood.
#[test]
fn am_hang_schwebt_kein_haus_und_keins_steckt_im_berg() {
    use Art::*;
    let (mut n, mut frei, mut drin, mut stufe) = (0, 0f32, 0f32, 0f32);
    let mut fehler = vec![];
    for saat in 0..8 {
        let mut w = reif(saat);
        let von = w.bauten[0].ort;
        for (k, o) in rund(von, 3000).enumerate().step_by(5) {
            let (art, d) = ([Wohnhaus, Bauernhof, Forsthuette, Taverne, Handwerkerhaus, Lager, Wachturm][k % 7], k as f32 * 0.7);
            let mut plan = w.bauten[1].clone();
            (plan.art, plan.ort, plan.dreh) = (art, o, d);
            if w.pruefe(art, o, d).is_err() || w.gefaelle(&plan) < 1.2 {
                continue;
            }
            let vorher: Vec<(u32, (f32, f32))> = w.bauten.iter().filter(|b| b.art != Burg).map(|b| (b.id, unter_und_ueber(&w, b))).collect();
            let id = w.stelle_hin(art, o, d);
            let b = w.bau(id).unwrap();
            let (unter, ueber) = unter_und_ueber(&w, b);
            let boden = w.land.boden_unter(art, o, b.dreh);
            (n, frei, drin) = (n + 1, frei.max(unter), drin.max(ueber));
            stufe = stufe.max((w.land.y(b.tuer()) - boden).abs());
            if unter > 0.9 || ueber > 0.6 {
                fehler.push(format!("{saat}: {art:?} bei {o:?} steht {unter:.2} über und {ueber:.2} unter dem Hang"));
            }
            for (id, alt) in vorher {
                let neu = unter_und_ueber(&w, w.bau(id).unwrap());
                if neu.0 > alt.0.max(0.8) + 0.06 || neu.1 > alt.1.max(0.3) + 0.12 {
                    fehler.push(format!("{saat}: {art:?} bei {o:?} gräbt dem Nachbarn {:?} den Boden ab: {alt:?} {neu:?}", w.bau(id).unwrap().art));
                }
            }
        }
    }
    println!("{n} Häuser am Hang, höchstens {frei:.2} m unter und {drin:.2} m über dem Boden, vor der Tür {stufe:.2} m");
    assert!(n > 40 && fehler.is_empty(), "{n} Häuser am Hang, {} Fehler: {fehler:#?}", fehler.len());
}
/// Every refusal has a reason of its own, and the spot it is about.
#[test]
fn jedes_nein_zeigt_seine_stelle() {
    let mut w = reif(1);
    let haus = w.bauten.iter().find(|b| b.art == Art::Wohnhaus && b.hat_garten()).unwrap().clone();
    let bei = |w: &Welt, art, o, d| w.hindernis_bei(art, o, d).unwrap_or_else(|| panic!("{art:?} darf bei {o:?} stehen"));
    let h = bei(&w, Art::Wohnhaus, haus.ort, haus.dreh);
    assert_eq!((h.nein, h.bau), (Nein::Haus, Some(haus.id)));
    // A field needs its farm first, and only then does the ground matter.
    let acker = |w: &Welt| bei(w, Art::Acker, haus.garten([0., 0.]), 0.);
    assert_eq!((acker(&w).nein, acker(&w).stellen.len()), (Nein::OhneHaus, 0));
    let mut hof = w.clone();
    let (o, d) = rund([0., 0.], 6000).map(|o| (o, 0.)).find(|p| w.pruefe(Art::Bauernhof, p.0, p.1).is_ok()).unwrap();
    hof.stelle_hin(Art::Bauernhof, o, d);
    assert_eq!(acker(&hof).stellen.len(), 1);
    assert_eq!(bei(&w, Art::Wohnhaus, [-1., -5.], 0.).nein, Nein::Brunnen);
    assert_eq!(bei(&w, Art::Saege, rund([0., 0.], 3000).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok()).unwrap(), 0.).nein, Nein::OhneHaus);
    let mut da = std::collections::BTreeSet::new();
    for (k, o) in rund([0., 0.], 6000).enumerate() {
        for art in [Art::Wohnhaus, Art::Muehle, Art::Uferhaus, Art::Berghuette] {
            let d = k as f32 * 0.7;
            let Some(h) = w.hindernis_bei(art, o, d) else {
                assert!(w.pruefe(art, o, d).is_ok());
                continue;
            };
            assert_eq!(w.pruefe(art, o, d), Err(h.nein));
            assert!(!h.stellen.is_empty() && h.stellen.iter().all(|p| abstand(*p, o) < 16.), "{:?}: {:?}", h.nein, h.stellen);
            assert_ne!(h.nein, Nein::Belegt, "{art:?} bei {o:?}: kein Grund");
            da.insert(format!("{:?}", h.nein));
        }
    }
    println!("{da:?}");
    assert!(da.len() >= 9, "{da:?}");
    // One house right before the door of another.
    let t = haus.tuer();
    let vorn = haus.welt([0., haus.mass()[1] / 2. + 1. + 2.5]);
    w.bauten.retain(|b| b.id == haus.id || abstand(b.ort, t) > 16.);
    assert!(matches!(bei(&w, Art::Wachturm, vorn, haus.dreh).nein, Nein::Tuer | Nein::Dach | Nein::Brunnen));
}
/// Squeezed in between others a house goes without its cabbages, and nobody looks for them.
#[test]
fn ein_haus_ohne_garten_bleibt_ohne() {
    let mut w = reif(3);
    let mut n = 0;
    for (k, o) in rund(w.bauten[0].ort, 3000).enumerate() {
        let d = k as f32 * 0.4;
        if w.pruefe(Art::Wohnhaus, o, d).is_err() {
            continue;
        }
        let id = w.stelle_hin(Art::Wohnhaus, o, d);
        let b = w.bau(id).unwrap();
        let m = b.garten([0., 0.]);
        if b.gartenlos {
            n += 1;
            assert!(!b.im_garten(m, 1.) && w.beet(b) == 0. && w.hof_stand(b).1 == w.hof_soll(b).len());
        } else {
            assert!(w.bauten.iter().all(|h| h.id == id || !h.drin(m, 0.)));
        }
    }
    let v = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(v.bauten.iter().filter(|b| b.gartenlos).count(), n);
    assert!(n > 3, "nur {n} ohne Garten");
}
/// A saw at the other end of our land saws as well, with the boards carried home, and goes on when the hut is gone.
#[test]
fn die_ferne_saege_arbeitet_auch_ohne_forsthuette() {
    use Art::*;
    let mut w = reif(1);
    w.ohne_vorfaelle = true;
    let burg = w.bauten[0].ort;
    let huette = rund(burg, 3000).find(|&o| w.pruefe(Forsthuette, o, 0.).is_ok()).unwrap();
    let huette = w.stelle_hin(Forsthuette, huette, 0.);
    let hier = w.bau(huette).unwrap().ort;
    let fern = rund(burg, 6000).filter(|&o| abstand(o, hier) > 45.).find(|&o| w.pruefe(Saege, o, 0.).is_ok()).expect("kein ferner Platz");
    assert_eq!(w.pruefe(Saege, fern, 0.), Ok(Some(huette)));
    let (_, weg) = w.verbindung(Saege, fern, 0.).unwrap();
    assert!(strasse::laenge(&weg) >= abstand(fern, hier) - 12.);
    w.befehl(Befehl::Bau { art: Saege, ort: fern, dreh: 0. }).unwrap();
    let saege = w.bauten.last().unwrap().id;
    let gib = |w: &mut Welt| {
        w.bauten[0].einlagern(Ware::Stamm, 20);
        w.buch.rein[Ware::Stamm as usize] += 20;
        // Boards enough and it would rest.
        let n: u16 = w.bauten.iter_mut().map(|b| b.nimm_hoechstens(Ware::Bretter, 99)).sum();
        w.buch.raus[Ware::Bretter as usize] += n as i64;
    };
    let tag = |w: &mut Welt, n: f32| (0..(n * TAG / SCHRITT) as usize).for_each(|_| w.schritt());
    gib(&mut w);
    tag(&mut w, 2.);
    assert!(w.bau(saege).unwrap().fertig(), "nach zwei Tagen noch nicht fertig: {}", w.bau(saege).unwrap().fortschritt());
    let gesaegt = |w: &Welt| w.buch.rein[Ware::Bretter as usize];
    gib(&mut w);
    let vorher = gesaegt(&w);
    tag(&mut w, 1.);
    let mit = gesaegt(&w) - vorher;
    w.befehl(Befehl::Abriss(huette)).unwrap();
    tag(&mut w, 1.);
    assert!(w.bau(huette).is_none(), "die Hütte steht noch");
    assert_eq!(w.bau(saege).map(|b| (b.abriss(), b.an)), Some((false, None)));
    gib(&mut w);
    let vorher = gesaegt(&w);
    tag(&mut w, 1.);
    let ohne = gesaegt(&w) - vorher;
    println!("Bretter am Tag: {mit} mit Hütte, {ohne} ohne, Weg {:.0} m", strasse::laenge(&weg));
    assert!(mit > 0 && ohne > 0);
    // A new hut takes it on.
    let o = rund(burg, 3000).find(|&o| w.pruefe(Forsthuette, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Forsthuette, ort: o, dreh: 0. }).unwrap();
    let neu = w.bauten.last().unwrap().id;
    gib(&mut w);
    tag(&mut w, 1.5);
    assert!(w.bau(neu).unwrap().fertig());
    assert_eq!(w.bau(saege).unwrap().an, Some(neu));
}
/// Trees and slopes hold a house up for a moment, never for half a day: together a tenth of its time at most.
#[test]
fn roden_und_ebnen_halten_kaum_auf() {
    use Ware::*;
    let dauer = |w: &Welt, art, o, d| {
        let mut w = w.clone();
        w.befehl(Befehl::Bau { art, ort: o, dreh: d }).unwrap();
        let (id, seit) = (w.bauten.last().unwrap().id, w.zeit);
        while !w.bau(id).unwrap().fertig() && w.zeit < seit + TAG as f64 {
            w.schritt();
        }
        (w.zeit - seit) as f32
    };
    let (mut mit, mut ohne, mut n) = (0., 0., 0);
    for saat in 0..12 {
        let mut w = reif(saat);
        w.ohne_vorfaelle = true;
        for x in [Stamm, Bretter, Stein] {
            w.bauten[0].einlagern(x, 40);
            w.buch.rein[x as usize] += 40;
        }
        for art in [Art::Wohnhaus, Art::Bauernhof] {
            let mut plan = w.bauten[1].clone();
            let Some((o, d, baeume)) = rund(w.bauten[0].ort, 3000).enumerate().map(|(k, o)| (o, k as f32 * 0.7)).find_map(|(o, d)| {
                (plan.art, plan.ort, plan.dreh) = (art, o, d);
                let t = w.land.baeume.iter().filter(|t| t.gefaellt.is_none() && plan.baum_stoert(t)).count();
                ((1..4).contains(&t) && w.gefaelle(&plan) > 1.2 && w.pruefe(art, o, d).is_ok()).then_some((o, d, t))
            }) else {
                continue;
            };
            let mut kahl = w.clone();
            kahl.land.baeume.retain(|t| abstand(t.ort, o) > 14.);
            let h = kahl.land.y(o);
            let halb = land::N as f32 / 2.;
            for k in 0..kahl.land.hoehe.len() {
                let p = [(k % (land::N + 1)) as f32 - halb, (k / (land::N + 1)) as f32 - halb];
                if plan.drin(p, 1.) {
                    kahl.land.hoehe[k] = h;
                }
            }
            let (a, b) = (dauer(&w, art, o, d), dauer(&kahl, art, o, d));
            println!("{saat} {art:?}: {baeume} Bäume, {:.1} m Hang: {a:.0} s statt {b:.0} s", w.gefaelle(&plan));
            (mit, ohne, n) = (mit + a, ohne + b, n + 1);
        }
    }
    println!("{n} Bauten: {:.0} s statt {:.0} s", mit / n as f32, ohne / n as f32);
    assert!(n > 8 && mit < 1.1 * ohne, "{n} Bauten, {mit} statt {ohne}");
}
/// The floor of a mill lies open until its walls are up: the hill must not show in it.
#[test]
fn der_boden_der_muehle_liegt_frei() {
    let (mut n, mut fehler) = (0, vec![]);
    for saat in 0..6 {
        let mut w = reif(saat);
        let von = w.bauten[0].ort;
        for (k, o) in rund(von, 3000).enumerate().step_by(3) {
            let d = k as f32 * 0.7;
            let mut plan = w.bauten[1].clone();
            (plan.art, plan.ort, plan.dreh) = (Art::Muehle, o, d);
            if w.gefaelle(&plan) < 0.8 || w.pruefe(Art::Muehle, o, d).is_err() {
                continue;
            }
            let id = w.stelle_hin(Art::Muehle, o, d);
            let b = w.bau(id).unwrap();
            let boden = w.land.boden_unter(b.art, o, b.dreh);
            // The round floor reaches four metres out.
            let ragt = (0..64).map(|k| (k as f32 * 0.0982, [1., 2.5, 3.8][k % 3])).map(|(a, r)| w.land.y(b.welt([r * a.sin(), r * a.cos()])) - boden).fold(f32::MIN, f32::max);
            n += 1;
            if ragt > 0.02 {
                fehler.push(format!("{saat}: bei {o:?} ragt der Hang {ragt:.2} m durch"));
            }
        }
    }
    assert!(n > 10 && fehler.is_empty(), "{n} Mühlen, {fehler:#?}");
}
