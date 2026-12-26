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
    w.bauten[0].lager[Ware::Stein] += 80;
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
        b.fortschritt = 1.;
        b.verbaut = b.preis();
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
        if abstand(Land::ort(f), ort) < 1.2 {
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
        let w = reif(saat);
        let burg = w.bauten[0].clone();
        let k = |w: &Welt| w.hof(&w.bauten[0]).into_iter().find(|s| s.was == Zeug::Kapellchen);
        let da = k(&w).unwrap_or_else(|| panic!("Tal {saat}: keine Kapelle"));
        assert!(abstand(da.ort, burg.ort) < 40.);
        assert!(w.pruefe(Art::Wohnhaus, da.ort, 0.).is_err(), "man baut auf die Kapelle");
        // Saved and read again it stands where it stood.
        assert_eq!(k(&Welt::laden(&w.speichern()).unwrap()).unwrap().ort, da.ort);
        if saat < 3 {
            let mut v = w.clone();
            let p = v.ring_vorschlag().expect("kein Ring");
            v.zug_hin(&p, true, 1);
            v.schritt();
            assert!(v.ring.zu && v.drinnen(da.welt([0., 4.])), "Tal {saat}: die Kapelle steht vor der Mauer");
            assert!(v.bauten.iter().filter(|b| b.wehr.is_some()).all(|b| (0..9).all(|i| !b.drin(da.welt([(i % 3) as f32 * 1.7 - 1.7, (i / 3) as f32 * 2.4 - 2.4]), 0.2))));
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
            if b.abriss {
                (b.fortschritt, b.verbaut, b.lager) = Default::default();
            } else if !b.fertig() {
                (b.fortschritt, b.verbaut) = (1., b.preis());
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
        (m.ort, m.drin, m.traegt) = (kopf, None, Some((Ware::Fisch, 1)));
        m.pfad.clear();
        m.plan = [leute::Tun::Tu(Haltung::Ablegen, 0.2, leute::Wirkung::Fallen)].into();
        let da = w.dinge.len();
        for _ in 0..12 {
            w.schritt();
        }
        assert!(w.dinge.len() > da);
        w.dinge.last().unwrap().ort
    };
    let o = lege(&mut w);
    assert!(!w.land.nass(o), "{o:?}");
    w.bau_mut(id).unwrap().fortschritt = 1.;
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
            let da = b.lager[x] + b.verbaut[x];
            b.lager[x] += n.saturating_sub(da);
            w.buch.rein[x as usize] += n.saturating_sub(da) as i64;
        }
        let f = w.bau(id).unwrap().fortschritt;
        for m in w.dorf().filter(|m| (0.75..0.9).contains(&f) && abstand(m.ort, o) < 12.) {
            oben += (m.haltung == Haltung::Decken) as u32;
            boden += matches!(m.plan.front(), Some(Tun::Tu(Haltung::Haemmern, _, Wirkung::Bauen(i))) if *i == id) as u32;
        }
    }
    assert!(w.bau(id).unwrap().fertig(), "es steht bei {}", w.bau(id).unwrap().fortschritt);
    assert!(oben > 100 && boden < oben / 10, "auf dem Dach {oben}, am Boden {boden} Zehntelsekunden");
}
