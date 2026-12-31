//! Palisade, wall and gates: they close, they open, they are built, broken and mended.
use regeln::leute::{Rolle, Tun};
use regeln::*;

fn schritte(w: &mut Welt, sekunden: f32) {
    for _ in 0..(sekunden * 10.) as usize {
        w.schritt();
    }
}
/// A young village with a finished ring of this stage around it.
fn umringt(saat: u64, stufe: u8) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    let p = w.ring_vorschlag().unwrap();
    let z = w.zug_hin(&p, true, stufe);
    assert!(z.zu && z.nein.is_none(), "Saat {saat}: {:?}", z.nein);
    w.schritt();
    w
}
/// Walls may cross a brook, nobody may have to wade to the gate or to the door of a tower.
#[test]
fn tor_und_turm_stehen_trocken() {
    let mut ueber = 0;
    for saat in 1..9 {
        let mut w = Welt::neu(saat);
        w.wehr_frei = true;
        let Some(p) = w.ring_vorschlag() else { continue };
        w.zug_hin(&p, true, 1);
        for b in w.bauten.iter().filter(|b| b.art.wehr()) {
            let nass = (-5..6).any(|k| w.land.bachspiegel(b.welt([k as f32 * b.mass()[0] / 10., 0.])).is_some());
            ueber += u32::from(nass && b.art == Art::Mauer);
            assert!(!nass || b.art == Art::Mauer, "Saat {saat}: {:?} bei {:?}", b.art, b.ort);
        }
    }
    assert!(ueber > 0, "kein Bach unter einer Mauer");
}
/// Two guards or more, with their weapons.
fn bewacht(w: &mut Welt, n: usize) -> u32 {
    let t = (0..900)
        .find_map(|k| {
            let (r, a) = (6. + (k as f32).sqrt(), k as f32 * 2.399);
            let o = [r * a.sin(), -14. + r * a.cos()];
            (w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)) && w.drinnen(o)).then_some(o)
        })
        .unwrap();
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, n as u16);
    w.buch.rein[Ware::Waffen as usize] += n as i64;
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(n).collect();
    for m in w.leute.iter_mut().filter(|m| ids.contains(&m.id)) {
        (m.arbeit, m.fest) = (Some(id), true);
    }
    id
}

#[test]
fn der_vorschlag_schliesst_sich() {
    for saat in 0..6 {
        let mut w = Welt::neu(saat);
        w.wehr_frei = true;
        w.schritt();
        let p = w.ring_vorschlag().unwrap();
        let z = w.zug(&p, true, &w.wege_hinaus());
        assert!(z.zu && z.nein.is_none(), "Saat {saat}");
        assert!(z.stuecke.iter().any(|s| s.art == Art::Tor));
        // Every piece begins where the one before ends.
        let v: Vec<_> = z.stuecke.iter().filter(|s| s.art != Art::Eckturm).collect();
        for (a, b) in v.iter().zip(v.iter().cycle().skip(1)) {
            assert!(abstand(a.b, b.a) < 0.02, "Saat {saat}: Lücke {:?} {:?}", a.b, b.a);
        }
        w.zug_hin(&p, true, 0);
        assert!(w.ring.zu);
        for b in w.bauten.iter().filter(|b| matches!(b.art, Art::Wohnhaus | Art::Lager | Art::Burg)) {
            assert!(w.drinnen(b.tuer()), "Saat {saat}: {:?} bei {:.0?} steht draußen", b.art, b.ort);
        }
        assert!(!w.drinnen(w.eingang()));
    }
}
/// Whoever pulls one corner hears about that corner, not about a tower at the other end of the village.
#[test]
fn wer_eine_ecke_zieht_sperrt_nichts_am_anderen_ende() {
    for saat in 0..6 {
        let mut w = Welt::neu(saat);
        w.wehr_frei = true;
        w.schritt();
        let (p, wege) = (w.ring_vorschlag().unwrap(), w.wege_hinaus());
        for i in 0..p.len() {
            for (dx, dz) in [(8., -2.), (-10., -3.), (0., 4.)] {
                let mut q = p.clone();
                q[i] = [p[i][0] + dx, p[i][1] + dz];
                let z = w.zug(&q, true, &wege);
                let fern: Vec<_> = z.stuecke.iter().filter(|s| s.nein.is_some() && abstand(s.ort, q[i]) > 25.).map(|s| (s.art, s.nein, s.ort)).collect();
                assert!(fern.is_empty(), "Saat {saat}, Ecke {i} um {dx} {dz}: {fern:?}");
            }
        }
    }
}
/// A village with a field on the end of the road.
fn feld_an_der_strasse() -> Welt {
    use Art::*;
    let mut w = Welt::neu(13);
    (w.ohne_vorfaelle, w.wehr_frei) = (true, true);
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    for (art, ort, dreh) in [
        (Wohnhaus, [-28.8, 26.8], 2.42),
        (Wohnhaus, [23.9, 8.6], -2.12),
        (Wohnhaus, [-31.1, -10.7], 1.42),
        (Wohnhaus, [-10.2, 22.], 2.79),
        (Bauernhof, [13.3, 32.7], -2.81),
        (Acker, [29.6, 45.4], 1.45),
        (Acker, [2.1, 35.], -2.81),
        (Acker, [-9.9, 37.2], -2.81),
        (Muehle, [45., 30.2], -2.25),
        (Wohnhaus, [28.1, 21.9], -2.35),
        (Backstube, [40.6, 35.7], -0.68),
        (Wohnhaus, [-42.3, -7.7], 1.53),
        (Taverne, [50.2, 11.5], -1.91),
        (Wohnhaus, [-41., 1.8], 1.76),
        (Wohnhaus, [-49.7, -26.6], 1.18),
        (Wohnhaus, [42.8, -34.], -0.99),
        (Bauernhof, [-25.8, 43.4], 2.66),
        (Acker, [-35.5, 69.7], 2.66),
        (Acker, [-39.6, 49.7], -2.66),
        (Acker, [-18.2, 55.3], 2.66),
        (Wohnhaus, [11.1, 47.2], -2.94),
        (Wohnhaus, [58.3, 0.6], -1.68),
        (Wohnhaus, [53.5, -18.8], -1.34),
        (Wohnhaus, [-58.4, -16.], 1.4),
        (Wohnhaus, [50.7, -47.], -0.89),
        (Wohnhaus, [-65.8, -2.6], 1.62),
    ] {
        w.stelle_hin(art, ort, dreh);
    }
    w.schritt();
    w
}
/// The line once went round outside of it: strangers stepped out of the grass within the wall, the ring never
/// counted as shut, and nobody was told why.
#[test]
fn der_vorschlag_laesst_das_strassenende_draussen() {
    let mut w = feld_an_der_strasse();
    let p = w.ring_vorschlag().unwrap();
    let z = w.zug_hin(&p, true, 0);
    assert!(z.zu && w.ring.zu, "{:?} {p:.0?}", z.nein);
    assert!(!w.drinnen(w.eingang()));
}
/// A big village grows over the end of the road. A ring round all of it counts as shut; the road now begins outside.
#[test]
fn ein_ring_um_das_strassenende_schliesst_sich() {
    let ring = [
        [-3.5, 62.7],
        [19.3, 57.4],
        [39.9, 58.9],
        [56.1, 31.4],
        [64.7, 15.2],
        [68.5, -3.1],
        [66.1, -22.5],
        [63.7, -41.9],
        [57.4, -54.2],
        [45.7, -61.7],
        [26.5, -62.9],
        [7.2, -64.1],
        [-24.2, -59.8],
        [-39.4, -49.3],
        [-54.7, -38.9],
        [-67., -26.2],
        [-73.6, -15.4],
        [-74.8, 3.2],
        [-66.5, 19.2],
        [-58.1, 35.2],
        [-52.7, 53.9],
        [-46.1, 76.7],
        [-42.4, 80.3],
        [-34.4, 81.6],
        [-28.3, 77.9],
    ];
    let mut alt = feld_an_der_strasse();
    let strasse = alt.eingang();
    assert!(alt.zug_hin(&ring, true, 0).nein.is_none());
    alt.schritt();
    assert!(alt.ring.zu && alt.luecke().is_none());
    let mut w = Welt::laden(&alt.speichern()).unwrap();
    assert!(w.ring.zu && !w.drinnen(w.eingang()) && w.drinnen(strasse));
    assert_eq!((w.bauten.len(), w.meldungen.len()), (alt.bauten.len(), alt.meldungen.len()));
    // Once and for all, and whoever comes finds the gate.
    let e = w.eingang();
    w = Welt::laden(&w.speichern()).unwrap();
    assert!(w.ring.zu && w.eingang() == e);
    let vorher = w.leute.len();
    w.familie_kommt(4);
    let neu: Vec<u32> = w.leute[vorher..].iter().map(|m| m.id).collect();
    assert!(w.leute[vorher..].iter().all(|m| !w.drinnen(m.ort)));
    schritte(&mut w, 300.);
    // The rim of the well is no field to stand on, but it lies inside.
    assert!(w.leute.iter().filter(|m| neu.contains(&m.id)).all(|m| w.drinnen(m.ort) || abstand(m.ort, [0.; 2]) < 30.), "vor dem Tor stehen geblieben");
    w.bilanz().unwrap();
}
/// One piece gone: the game knows where.
#[test]
fn das_loch_im_ring_wird_gefunden() {
    let w = umringt(3, 1);
    assert!(w.luecke().is_none());
    let weg: Vec<(u32, Ort)> = w.bauten.iter().filter(|b| b.art == Art::Mauer && !b.wehr.as_ref().unwrap().pforte).map(|b| (b.id, b.ort)).step_by(7).collect();
    for (id, ort) in weg {
        let mut offen = w.clone();
        offen.befehl(Befehl::Abriss(id)).unwrap();
        schritte(&mut offen, 90.);
        if offen.bau(id).is_some() {
            continue;
        }
        let o = offen.luecke().expect("der Ring gilt noch als zu");
        assert!(abstand(o, ort) < 6., "Loch bei {ort:.0?}, gezeigt {o:.0?}");
    }
}
#[test]
fn wer_eine_mauer_ohne_tor_baut_bekommt_eine_pforte() {
    let mut w = umringt(2, 0);
    let tore: Vec<u32> = w.bauten.iter().filter(|b| b.art == Art::Tor).map(|b| b.id).collect();
    for t in tore {
        let (a, b, ort, dreh) = {
            let b = w.bau(t).unwrap();
            let x = b.wehr.as_ref().unwrap();
            (x.a, x.b, b.ort, b.dreh)
        };
        let _ = (ort, dreh);
        w.bauten.retain(|b| b.id != t);
        w.zug_hin(&[a, b], false, 0);
    }
    // Two corners make a wall, and the wall would shut everybody in.
    w.nach_dem_laden();
    let pforten = w.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|x| x.pforte)).count() + w.bauten.iter().filter(|b| b.art == Art::Tor).count();
    assert!(pforten >= 1);
    assert!(w.wege_hinaus().len() >= 1, "Niemand kommt mehr hinaus");
}
#[test]
fn der_holzfaeller_bekommt_eine_tuer() {
    let mut pforten = 0;
    for saat in 0..4 {
        let mut w = umringt(saat, 0);
        // A hut right behind the wall, as far from the gates as it goes.
        let tore: Vec<Ort> = w.bauten.iter().filter(|b| b.art == Art::Tor).map(|b| b.ort).collect();
        let weit = |p: Ort| tore.iter().map(|t| abstand(*t, p)).fold(f32::MAX, f32::min);
        let wo = w
            .bauten
            .iter()
            .filter(|b| b.art == Art::Mauer)
            .map(|b| b.welt([0., -7.]))
            .filter(|p| w.drinnen(*p) && w.bauten.iter().all(|b| !b.drin(*p, 4.)))
            .max_by(|a, b| weit(*a).total_cmp(&weit(*b)));
        let Some(p) = wo else { continue };
        w.stelle_hin(Art::Holzfaeller, p, 0.);
        schritte(&mut w, TAG * 1.2);
        assert!(w.ring.zu, "Saat {saat}: Die Tür steht dem Ring im Weg");
        let n = w.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|x| x.pforte)).count();
        assert!(n <= 4);
        pforten += n;
    }
    assert!(pforten > 0, "Alle laufen außen herum");
}
/// Two before the shut gate, one right at the wood and one at his heels: they waited for each other until the morning.
#[test]
fn zu_zweit_vor_dem_nachttor_klopft_der_vordere() {
    let mut w = umringt(1, 0);
    while w.stunde() < 21.5 {
        w.schritt();
    }
    let ziel = w.bauten[0].tuer();
    let t = w.bauten.iter().find(|b| b.art == Art::Tor).unwrap();
    let aussen = if w.drinnen(t.welt([0., 3.])) { -1. } else { 1. };
    // Where one knocks: before the grating, or behind it at the leaf.
    let vorn = if aussen > 0. { t.welt([0., 1.06]) } else { t.welt([0.45, -0.9]) };
    let hinten = [vorn[0] + 0.5 * aussen * t.dreh.sin(), vorn[1] + 0.5 * aussen * t.dreh.cos()];
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(2).collect();
    for (id, ort) in ids.iter().zip([vorn, hinten]) {
        let m = w.leute.iter_mut().find(|m| m.id == *id).unwrap();
        (m.ort, m.drin) = (ort, None);
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(ziel)].into());
    }
    schritte(&mut w, 40.);
    assert!(ids.iter().all(|&id| w.drinnen(w.wer(id).unwrap().ort)), "{:?}", ids.iter().map(|&id| w.wer(id).map(|m| (m.ort, m.haltung))).collect::<Vec<_>>());
}
#[test]
fn nachts_klopft_man_und_wird_eingelassen() {
    let mut w = umringt(1, 0);
    while w.stunde() < 21.5 {
        w.schritt();
    }
    let zu = |w: &Welt| w.bauten.iter().filter(|b| b.art == Art::Tor).all(|b| b.wehr.as_ref().unwrap().offen < 0.05);
    assert!(zu(&w), "Die Tore stehen nachts offen");
    let ziel = w.bauten[0].tuer();
    let draussen = w.eingang();
    let i = w.leute.iter().position(|m| m.tauglich()).unwrap();
    let id = w.leute[i].id;
    let m = &mut w.leute[i];
    (m.ort, m.drin) = (draussen, None);
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Geh(ziel)].into());
    let (mut geklopft, mut offen, mut drin) = (false, false, false);
    for _ in 0..3000 {
        w.schritt();
        let m = w.wer(id).unwrap();
        geklopft |= m.haltung == Haltung::Klopfen;
        offen |= w.bauten.iter().any(|b| b.art == Art::Tor && b.wehr.as_ref().unwrap().offen >= ring::SPALT);
        if w.drinnen(m.ort) {
            drin = true;
            break;
        }
    }
    assert!(geklopft && offen && drin, "geklopft {geklopft} offen {offen} drin {drin}");
    schritte(&mut w, 25.);
    assert!(zu(&w), "Hinter ihm bleibt es offen");
}
/// Wheels and horns need both leaves, room before them while they swing, and nothing shuts on the wagon behind.
#[test]
fn nachts_warten_karren_und_ochse_mit_abstand_auf_beide_fluegel() {
    use leute::Fuhre::*;
    for (stufe, fuhre, raus) in [(0, Ochse, false), (1, Ochse, true), (0, Karre, true), (1, Karre, false), (1, Karre, true)] {
        let fall = format!("Stufe {stufe}, {fuhre:?}, raus {raus}");
        let mut w = umringt(1, stufe);
        while w.stunde() < 21.5 {
            w.schritt();
        }
        let (mut von, mut ziel) = (w.eingang(), w.bauten[0].tuer());
        if raus {
            (von, ziel) = (ziel, von);
        }
        let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
        let id = m.id;
        (m.ort, m.drin, m.fuhre) = (von, None, fuhre);
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(ziel)].into());
        let (mut durch, mut da) = (false, false);
        for _ in 0..4000 {
            w.schritt();
            let m = w.wer(id).unwrap();
            let vorn = [m.ort[0] + 2.2 * m.blick.sin(), m.ort[1] + 2.2 * m.blick.cos()];
            let mut teile = vec![m.ort];
            teile.extend(if fuhre == Karre { vec![vorn] } else { m.zug.into_iter().flatten().collect() });
            for b in w.bauten.iter().filter(|b| b.art == Art::Tor) {
                let (offen, (s, c)) = (b.wehr.as_ref().unwrap().offen, b.dreh.sin_cos());
                for p in &teile {
                    let d = [p[0] - b.ort[0], p[1] - b.ort[1]];
                    let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
                    // The leaves sweep over the inside, the grating is in front.
                    if x.abs() < 1.3 && (-1.3..0.6).contains(&z) {
                        durch = true;
                        assert!(offen > 0.9, "{fall}: {z:.2} m, offen {offen}");
                    }
                }
            }
            da = m.plan().is_empty() || m.fuhre != fuhre;
            if da {
                break;
            }
        }
        assert!(durch && da, "{fall}: durch {durch}, da {da}");
    }
}
#[test]
fn das_dorf_lebt_im_ring_weiter() {
    // The same week with and without a ring: nobody is locked out, no work stands still.
    let woche = |mut w: Welt| {
        let mut spaet = 0;
        while w.tag() < 7 {
            w.schritt();
            // The night is short: whoever talked till eleven is only on his way to bed at two.
            if w.stunde() > 3. && w.stunde() < 3.01 {
                spaet = spaet.max(w.dorf().filter(|m| m.drin.is_none() && m.tot().is_none()).count());
            }
        }
        w.bilanz().unwrap();
        (spaet, w.geschichte.gemacht.iter().sum::<u32>(), w.leute.iter().filter(|m| m.haltung == Haltung::Klopfen && m.seit > 20.).count())
    };
    let mut frei = Welt::neu(3);
    frei.ohne_vorfaelle = true;
    let huette = |w: &mut Welt| {
        // Woodcutters work far out, behind the wall.
        let o = (0..2000)
            .find_map(|k| {
                let (r, a) = (62. + (k / 40) as f32, k as f32 * 0.157);
                let o = [r * a.sin(), -14. + r * a.cos()];
                w.pruefe(Art::Forsthuette, o, 0.).is_ok().then_some(o)
            })
            .unwrap();
        w.stelle_hin(Art::Forsthuette, o, 0.);
        w.offen = 5;
        let (p, d) = w.anbauplaetze(Art::Holzfaeller)[0];
        w.stelle_hin(Art::Holzfaeller, p, d);
    };
    huette(&mut frei);
    let mut ring = umringt(3, 0);
    huette(&mut ring);
    let (a, b) = (woche(frei), woche(ring));
    println!("frei {a:?} Ring {b:?}");
    assert!(b.0 <= a.0 + 1 && b.2 == 0, "{b:?} statt {a:?}");
    assert!(b.1 * 10 >= a.1 * 8, "Im Ring schafft das Dorf {} statt {}", b.1, a.1);
}
#[test]
fn die_mauer_waechst_und_schuetzt_dabei() {
    let mut w = Welt::neu(4);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    w.offen = 11;
    w.rang = wunsch::Rang::Dorf;
    let lager = w.bauten[1].id;
    for (x, n) in [(Ware::Stamm, 130), (Ware::Bretter, 60), (Ware::Stein, 260), (Ware::Kohl, 200), (Ware::Brennholz, 100)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    w.schritt();
    let p = w.ring_vorschlag().unwrap();
    let tage = w.zug(&p, true, &w.wege_hinaus()).tage;
    w.befehl(Befehl::Zug { punkte: p, zu: true }).unwrap();
    let start = w.zeit;
    while !w.ring.zu && w.tag() < 14 {
        w.schritt();
    }
    let gebraucht = ((w.zeit - start) / TAG as f64) as f32;
    println!("geschätzt {tage:.1} Tage, gebraucht {gebraucht:.1}");
    assert!(w.ring.zu, "{} Stücke offen", w.bauten.iter().filter(|b| b.wehr.is_some() && b.fortschritt() < 1.).count());
    assert!(gebraucht < tage * 2. && tage < gebraucht * 2.5);
    w.bilanz().unwrap();
    let (stufe, preis, _) = w.ausbau().unwrap();
    assert_eq!(stufe, 1);
    assert!(preis[Ware::Stein] > 60);
    w.befehl(Befehl::Ausbau).unwrap();
    let ab = w.tag();
    while w.wehrstufe() == 0 && w.tag() < ab + 25 {
        w.schritt();
        assert!(w.ring.zu, "Beim Ausbau klafft ein Loch");
    }
    println!("Stein nach {} Tagen", w.tag() - ab);
    assert_eq!(w.wehrstufe(), 1);
    w.bilanz().unwrap();
    // A save in the middle of it all stays what it was.
    let text = w.speichern();
    let x = Welt::laden(&text).unwrap();
    assert!(x.ring.zu && x.wehrstufe() == 1);
}
/// Whoever came for a log under a finished wall walked into the masonry.
#[test]
fn unter_der_mauer_liegt_nichts() {
    let mut w = umringt(5, 0);
    let unter: Vec<_> = w.bauten.iter().filter(|b| b.art == Art::Mauer).step_by(4).map(|b| (b.ort, b.dreh)).collect();
    for (i, &(ort, dreh)) in unter.iter().enumerate() {
        w.dinge.push(Ding { id: 900_000 + i as u32, ort, dreh, ware: Ware::Stamm, menge: 1, seit: w.zeit, holz: 0, hoch: 0., verplant: 0 });
    }
    w.nach_dem_laden();
    w.schritt();
    for d in w.dinge.iter().filter(|d| d.id >= 900_000) {
        assert!(!w.bauten.iter().any(|b| b.art.wehr() && b.drin(d.ort, 0.2)), "liegt in der Mauer: {:?}", d.ort);
        let weg = unter.iter().map(|u| abstand(u.0, d.ort)).fold(99., f32::min);
        assert!(weg < 6., "{weg} m weit fortgetragen");
    }
}
#[test]
fn schaden_wird_ausgebessert() {
    let mut w = umringt(5, 0);
    let t = w.bauten.iter().find(|b| b.art == Art::Tor).unwrap().id;
    let x = w.bau_mut(t).unwrap().wehr.as_mut().unwrap();
    (x.schaden, x.bruch) = (1., true);
    w.nach_dem_laden();
    assert!(!w.ring.zu, "Ein eingeschlagenes Tor hält niemanden auf");
    while w.tag() < 3 && w.bau(t).unwrap().wehr.as_ref().unwrap().schaden > 0. {
        w.schritt();
    }
    // The map follows a step later.
    w.schritt();
    let x = w.bau(t).unwrap();
    assert!(w.ring.zu && x.wehr.as_ref().unwrap().schaden <= 0., "Tag {}, Ring zu {}, {:?}, Lager {:?}", w.tag(), w.ring.zu, x.wehr, w.alles());
    w.bilanz().unwrap();
}
/// What a band gets away with, and who dies: without a wall, with one, with guards on it.
#[derive(Default, Debug)]
struct Ausgang {
    beute: u32,
    tote: u32,
    raeuber: u32,
    bruch: u32,
    abgezogen: u32,
    /// Arrows shot from the wall, and hits among them.
    oben: u32,
    treffer: u32,
}
fn angriff(saat: u64, stufe: Option<u8>, wachen: usize, koepfe: u16) -> Ausgang {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    if let Some(s) = stufe {
        let p = w.ring_vorschlag().unwrap();
        w.zug_hin(&p, true, s);
        w.schritt();
    }
    let lager = w.bauten[1].id;
    for (x, n) in [(Ware::Wein, 12), (Ware::Tuch, 12)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    if wachen > 0 {
        if stufe.is_none() {
            let id = w.stelle_hin(Art::Wachturm, [26., 6.], 0.);
            w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, wachen as u16);
            w.buch.rein[Ware::Waffen as usize] += wachen as i64;
            let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(wachen).collect();
            w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
        } else {
            bewacht(&mut w, wachen);
        }
    }
    while w.stunde() < 23. {
        w.schritt();
    }
    let e = w.eingang();
    w.ueberfall(e, koepfe);
    let tote = w.geschichte.tote;
    let vorher = w.gemeldet;
    let mut a = Ausgang::default();
    for _ in 0..4200 {
        w.schritt();
        let neu = w.pfeile.iter().filter(|p| p.hoch > 0. && p.seit <= 0.05);
        // What lies at their fire is gone from our stores as well.
        a.beute = a.beute.max(w.banden.iter().map(|b| b.hort.summe() as u32).sum());
        (a.oben, a.treffer) = neu.fold((a.oben, a.treffer), |x, p| (x.0 + 1, x.1 + p.sitzt as u32));
    }
    w.bilanz().unwrap();
    a.tote = w.geschichte.tote - tote;
    for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
        match &m.was {
            welt::Was::Diebstahl(_, n) => a.beute += *n as u32,
            welt::Was::Bruch(_) => a.bruch += 1,
            welt::Was::Abgezogen(_) | welt::Was::Umgekehrt(_, raub::Umkehr::Mauer, _) => a.abgezogen += 1,
            _ => {}
        }
    }
    a.raeuber = koepfe as u32 - w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none()).count() as u32;
    assert!(w.leute.iter().all(|m| m.hoch == 0. || w.ist_wache(m)), "Jemand hängt an der Mauer");
    a
}
#[test]
fn eine_mauer_lohnt_sich() {
    let summe = |stufe, wachen, koepfe| {
        (0..5).map(|s| angriff(s, stufe, wachen, koepfe)).fold(Ausgang::default(), |a, b| Ausgang {
            beute: a.beute + b.beute,
            tote: a.tote + b.tote,
            raeuber: a.raeuber + b.raeuber,
            bruch: a.bruch + b.bruch,
            abgezogen: a.abgezogen + b.abgezogen,
            oben: a.oben + b.oben,
            treffer: a.treffer + b.treffer,
        })
    };
    let klein = (summe(None, 0, 3), summe(Some(0), 0, 3));
    println!("drei Räuber, keine Wache: ohne {:?}\n  Palisade {:?}", klein.0, klein.1);
    assert!(klein.0.beute > 0 && klein.1.beute == 0 && klein.1.abgezogen == 5);
    // A wall that nobody mans only takes them longer.
    let leer = [0, 1].map(|s| summe(Some(s), 0, 6));
    println!("sechs Räuber, keine Wache: {leer:?}");
    assert!(leer[0].bruch > 0);
    let ohne = summe(None, 4, 6);
    let holz = summe(Some(0), 4, 6);
    let stein = summe(Some(1), 4, 6);
    println!("sechs Räuber, vier Wachen:\n  ohne {ohne:?}\n  Palisade {holz:?}\n  Stein {stein:?}");
    assert!(holz.beute <= ohne.beute && stein.beute <= holz.beute);
    assert!(stein.tote <= ohne.tote);
    // Whoever stands up there has a clear shot at the gate.
    assert!(stein.oben >= 5 && holz.oben >= 5);
}
#[test]
fn alte_mauern_bleiben_aus_stein() {
    let mut w = Welt::neu(7);
    w.wehr_frei = true;
    w.stelle_hin(Art::Mauer, [30., 20.], 0.);
    let mut v: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    v["fassung"].take();
    v.as_object_mut().unwrap().remove("fassung");
    for b in v["bauten"].as_array_mut().unwrap() {
        b.as_object_mut().unwrap().remove("wehr");
    }
    let w = Welt::laden(&v.to_string()).unwrap();
    let b = w.bauten.iter().find(|b| b.art == Art::Mauer).unwrap();
    assert!(b.stufe == 1 && b.haelt() && w.wehrziel == 1);
}
/// Seconds from the alarm to the first blow, from there to the hole, and how many guards stood ready by then.
fn belagerung(saat: u64, stufe: u8, wachen: usize) -> (f32, Option<f32>, usize) {
    let mut w = umringt(saat, stufe);
    if wachen > 0 {
        bewacht(&mut w, wachen);
    }
    let lager = w.bauten[1].id;
    w.bau_mut(lager).unwrap().einlagern(Ware::Wein, 12);
    w.buch.rein[Ware::Wein as usize] += 12;
    while w.stunde() < 22. {
        w.schritt();
    }
    let e = w.eingang();
    w.ueberfall(e, 4);
    // Four who know what they want.
    w.banden[0].koepfe = 6;
    let (start, mut erster) = (w.zeit, None);
    let schaden = |w: &Welt| w.bauten.iter().filter_map(|b| b.wehr.as_ref()).map(|x| x.schaden).fold(0., f32::max);
    while !(5. ..21.).contains(&w.stunde()) && !w.banden.is_empty() {
        w.schritt();
        if erster.is_none() && schaden(&w) > 0. {
            erster = Some(w.zeit);
        }
        if w.bauten.iter().any(|b| b.wehr.as_ref().is_some_and(|x| x.bruch)) {
            let da = w
                .dorf()
                .filter(|m| w.ist_wache(m) && (m.hoch >= 1. || m.gegner.is_some() || w.banden[0].tor.and_then(|t| w.bau(t)).is_some_and(|t| abstand(t.ort, m.ort) < 9.)))
                .count();
            return ((erster.unwrap() - start) as f32, Some((w.zeit - erster.unwrap()) as f32), da);
        }
    }
    (erster.map_or(f32::NAN, |x| (x - start) as f32), None, 0)
}
/// Two to three minutes behind wood, and behind stone until the cock crows: enough to wake up and send somebody.
#[test]
fn das_tor_laesst_zeit_zum_reagieren() {
    let holz: Vec<_> = (0..5).map(|s| belagerung(s, 0, 0)).collect();
    let stein: Vec<_> = (0..5).map(|s| belagerung(s, 1, 0)).collect();
    let bewacht: Vec<_> = (0..5).map(|s| belagerung(s, 0, 4)).collect();
    println!("Holz {holz:.0?}\nStein {stein:.0?}\nHolz, vier Wachen {bewacht:.0?}");
    for h in &holz {
        assert!(h.1.is_some_and(|t| (115. ..200.).contains(&t)), "{h:?}");
    }
    assert!(stein.iter().zip(&holz).all(|(s, h)| s.1.is_none_or(|t| t > h.1.unwrap() * 1.3)));
    // Whoever has guards has them at the gate before it gives way, or needs them there no more.
    assert!(bewacht.iter().all(|b| b.1.is_none() || b.2 >= 2), "{bewacht:?}");
    assert!(bewacht.iter().filter(|b| b.1.is_none()).count() >= 3, "{bewacht:?}");
}
#[test]
fn die_ramme_wird_zu_brennholz_und_balken() {
    // What they brought stays when they are gone, and turns into timber in the store.
    for saat in [1, 4, 7] {
        let mut w = umringt(saat, 0);
        bewacht(&mut w, 4);
        let lager = w.bauten[1].id;
        w.bau_mut(lager).unwrap().einlagern(Ware::Wein, 12);
        w.buch.rein[Ware::Wein as usize] += 12;
        while w.stunde() < 22. {
            w.schritt();
        }
        let start = w.eingang();
        w.vorhaben = None;
        w.ueberfall(start, 7);
        let id = w.banden.last().unwrap().id;
        let mut lag = None;
        for _ in 0..4000 {
            let vorher = w.banden.iter().find(|b| b.id == id).and_then(|b| b.geraet[0]);
            w.schritt();
            if let Some(x) = w.wracks.iter().find(|x| x.id == id && x.ramme) {
                // Not a jump from where it was.
                assert!(abstand(x.ort, vorher.unwrap().0) < 3.6, "Saat {saat}: {vorher:?} {:?}", x.ort);
                lag = Some(x.ort);
                break;
            }
        }
        let lag = lag.unwrap_or_else(|| panic!("Saat {saat}: keine Ramme"));
        assert!(!w.drinnen(lag), "Saat {saat}");
        let mut w = Welt::laden(&w.speichern()).unwrap();
        assert!(!w.wracks.is_empty());
        let mut balken = None;
        for _ in 0..(1.6 * TAG * 10.) as usize {
            let da = w.wracks.iter().any(|x| x.ramme);
            w.schritt();
            if da && !w.wracks.iter().any(|x| x.ramme) {
                // Somebody else may put something down in the same moment.
                let d = w.dinge.iter().rfind(|d| d.ware == Ware::Stamm && abstand(d.ort, lag) < 0.1).unwrap();
                assert!((6. ..19.).contains(&w.stunde()));
                balken = Some(d.id);
            }
        }
        let balken = balken.unwrap_or_else(|| panic!("Saat {saat}: niemand zerlegt die Ramme, {} Leute", w.dorf().count()));
        assert!(!w.dinge.iter().any(|d| d.id == balken), "Saat {saat}: der Stamm liegt noch da");
        assert!(w.wracks.is_empty(), "Saat {saat}");
        w.bilanz().unwrap();
    }
}
/// Nine before a closed ring: the trunk at one gate, the ladder somewhere else, and both of them mean it.
#[test]
fn neun_kommen_von_zwei_seiten() {
    let mut oben = 0;
    for saat in [1, 4, 7] {
        let mut w = umringt(saat, 0);
        bewacht(&mut w, 4);
        while w.stunde() < 21.8 {
            w.schritt();
        }
        w.geschichte.ueberfaelle = 4;
        w.vorhaben = Some(regeln::nacht::Vorhaben { start: w.eingang(), koepfe: 9, frueh: false });
        while w.stunde() < 22.05 && w.stunde() > 20. {
            w.schritt();
        }
        assert_eq!(w.banden.len(), 2, "Tal {saat}: es kommt nur eine Bande");
        assert_eq!(w.banden.iter().map(|b| b.koepfe).sum::<u16>(), 9);
        let (a, b) = (w.banden[0].start, w.banden[1].start);
        assert!(abstand(a, b) > 60., "Tal {saat}: beide von derselben Seite {a:?} {b:?}");
        let (id, mut tore, mut stieg) = (w.banden[1].id, [None; 2], false);
        for _ in 0..4000 {
            w.schritt();
            for (k, b) in w.banden.iter().enumerate().filter(|x| x.1.tor.is_some()) {
                tore[if b.zweite { 1 } else { 0 }] = b.tor;
                assert!(k < 2);
            }
            stieg |= w.leute.iter().any(|m| m.rolle == Rolle::Raeuber(id) && m.hoch > 0.);
        }
        println!("Tal {saat}: Tore {tore:?}, oben {stieg}, noch {} Banden, Bilanz {:?}", w.banden.len(), w.geschichte.nachtwerk);
        assert!(tore[1].is_some() && tore[0] != tore[1], "Tal {saat}: {tore:?}");
        oben += stieg as u32;
    }
    assert!(oben >= 2, "die Leiter kommt nur {oben} mal an die Mauer");
}
/// A ring is staked out, and beside it a house. The trunks go to the house and to the saw first: the points can wait.
#[test]
fn das_dach_kommt_vor_dem_pfahl() {
    use Ware::*;
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.wehr_frei = true;
    w.offen = wunsch::REIHE.len() - 1;
    w.stelle_hin(Art::Saege, [18., 12.], 0.);
    let p = w.ring_vorschlag().unwrap();
    w.befehl(Befehl::Zug { punkte: p, zu: true }).unwrap();
    let (ort, dreh) = (0..3000)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4))
        .map(|(a, l)| ([l * a.sin(), l * a.cos() - 6.], a))
        .find(|h| w.pruefe(Art::Handwerkerhaus, h.0, h.1).is_ok())
        .unwrap();
    w.befehl(Befehl::Bau { art: Art::Handwerkerhaus, ort, dreh }).unwrap();
    let haus = w.bauten.last().unwrap().id;
    // Enough for the ovens, and just what the house and its boards need.
    for (x, soll) in [(Brennholz, 200u32), (Stamm, 4), (Bretter, 0), (Stein, 12)] {
        let da = w.bestand(x) as i64;
        w.bauten.iter_mut().for_each(|b| b.stelle_lager(x, 0));
        w.bauten[0].stelle_lager(x, soll as u16);
        w.buch.rein[x as usize] += w.bestand(x) as i64 - da;
    }
    let am_ring = |w: &Welt| w.bauten.iter().filter(|b| b.wehr.is_some()).map(|b| b.lager()[Stamm] as u32).sum::<u32>();
    while w.am_bau_fehlt(Stamm) > 0 || w.am_bau_fehlt(Bretter) as u32 > w.bestand(Bretter) {
        w.schritt();
        assert_eq!(am_ring(&w), 0, "ein Stamm für den Ring, und dem Haus fehlen {} Stämme und {} Bretter", w.am_bau_fehlt(Stamm), w.am_bau_fehlt(Bretter));
        assert!(w.tag() < 2, "das Haus bekommt sein Holz nie: {:?}", w.lage(haus));
    }
    w.bilanz().unwrap();
}
/// A village as it really grew until it wanted a ring: the only place for its quarry went under it, and nobody ever had bread there.
#[test]
fn der_ring_laesst_platz_fuer_den_steinbruch() {
    use Art::*;
    let mut w = Welt::neu(33);
    w.wehr_frei = true;
    (w.offen, w.rang) = (wunsch::REIHE.len() - 1, wunsch::Rang::Dorf);
    let haeuser: [(Art, Ort); 14] = [
        (Forsthuette, [22., -7.]),
        (Uferhaus, [11., 27.]),
        (Wohnhaus, [10., 15.]),
        (Wohnhaus, [28., 20.]),
        (Wohnhaus, [-26., -16.]),
        (Wohnhaus, [-28., 3.]),
        (Wohnhaus, [-19., 17.]),
        (Wohnhaus, [-4., 27.]),
        (Wohnhaus, [33., 5.]),
        (Bauernhof, [29., -26.]),
        (Acker, [45., -34.]),
        (Acker, [52., -23.]),
        (Acker, [37., -14.]),
        (Berghuette, [34., -55.]),
    ];
    for (a, o) in haeuser {
        w.stelle_hin(a, o, (-o[0]).atan2(-6. - o[1]));
    }
    assert!(!w.anbauplaetze(Steinbruch).is_empty());
    let p = w.ring_vorschlag().unwrap();
    let z = w.zug_hin(&p, true, 1);
    assert!(z.zu && !w.anbauplaetze(Steinbruch).is_empty(), "der Ring steht im Steinbruch");
}
/// Ordered and thought better of: the wall is what it was, no stone is lost. Once the first one is set it goes on.
#[test]
fn der_umbau_laesst_sich_abblasen() {
    let mut w = umringt(2, 0);
    let lager = w.stelle_hin(Art::Lager, [25., 22.], 0.);
    let vorher = (w.wehrstufe(), w.unterhalt());
    w.wehrziel = 1;
    assert!(w.ausbau_haltbar());
    w.befehl(Befehl::AusbauHalt).unwrap();
    assert!(w.wehrziel == 0 && w.befehl(Befehl::AusbauHalt).is_err());
    w.wehrziel = 1;
    w.bau_mut(lager).unwrap().einlagern(Ware::Stein, 60);
    w.buch.rein[Ware::Stein as usize] += 60;
    while w.bauten.iter().all(|b| b.wehr.as_ref().is_none_or(|x| x.steht.is_none())) {
        w.schritt();
    }
    // The scaffold is up, the first load may be on its way. Whoever is free builds: nobody is missing there.
    (0..90).for_each(|_| {
        w.schritt();
        let fehlt = |b: &&Bau| b.wehr.is_some() && matches!(w.lage(b.id), bauen::Lage::KeineHand);
        assert!(w.bauten.iter().filter(|b| b.stellen() == 0).find(fehlt).is_none(), "an der Mauer wird jemand gesucht");
    });
    if w.ausbau_haltbar() {
        w.befehl(Befehl::AusbauHalt).unwrap();
        assert!(w.bauten.iter().filter(|b| b.wehr.is_some()).all(|b| b.stufe == 0 && b.fertig() && b.haelt() && b.lager().summe() == 0));
        assert_eq!((w.wehrstufe(), w.unterhalt()), vorher);
        w.bilanz().unwrap();
        w.wehrziel = 1;
    }
    let mut noch = 0;
    while w.ausbau_haltbar() {
        w.schritt();
        noch += 1;
        assert!(noch < 40_000, "niemand setzt einen Stein");
    }
    assert!(w.befehl(Befehl::AusbauHalt).is_err());
    w.bilanz().unwrap();
}

/// Whoever fences before the farm has its fields may take it the room for them, in one of ninety-six valleys the stand-in did.
/// What the pointer says then is what is left afterwards.
#[test]
fn wer_dem_hof_die_felder_nimmt_erfaehrt_es() {
    let (mut knapp, mut alle) = (0, 0);
    for saat in 0..6 {
        let mut w = Welt::neu(saat);
        w.wehr_frei = true;
        w.schritt();
        w.offen = wunsch::REIHE.iter().position(|a| *a == Art::Acker).unwrap();
        let orte =
            |um: Ort, von: f32, n: usize| (0..n).map(move |k| (von + (k as f32).sqrt() * 1.2, k as f32 * 2.399)).map(move |(r, a)| ([um[0] + r * a.sin(), um[1] + r * a.cos()], a));
        let Some((o, d)) = orte([0., 0.], 16., 900).find(|&(o, d)| w.pruefe(Art::Bauernhof, o, d).is_ok() && w.traegt_alle(Art::Bauernhof, o, d, &[Art::Acker; 2])) else {
            continue;
        };
        let hof = w.stelle_hin(Art::Bauernhof, o, d);
        let platz = |w: &Welt| w.anbauplaetze(Art::Acker).len().min(2);
        // Houses crowd in until there is hardly room for one field more.
        for (p, d) in orte(o, 12., 900).step_by(7) {
            if w.anbauplaetze(Art::Acker).len() > 1 && w.pruefe(Art::Wohnhaus, p, d).is_ok() {
                w.stelle_hin(Art::Wohnhaus, p, d);
            }
        }
        let vorher = platz(&w);
        // One line across each of the last places, one beside it, one far away.
        for (f, _) in w.anbauplaetze(Art::Acker) {
            for quer in [0., 7., 40.] {
                let linie = [[f[0] - 9., f[1] + quer], [f[0] + 9., f[1] + quer]];
                let z = w.zug(&linie, false, &[]);
                let gesagt = w.felder_nach(&z);
                // The same while the farm is going up.
                let mut bau = w.clone();
                bau.bau_mut(hof).unwrap().stelle_bau(0.4, None);
                assert_eq!(bau.felder_nach(&z), gesagt, "Saat {saat}, {quer} m");
                let mut fertig = w.clone();
                fertig.zug_hin(&linie, false, 0);
                let danach = platz(&fertig);
                assert_eq!(gesagt, (danach < vorher).then_some(danach), "Saat {saat}, {quer} m: {vorher} before, {danach} after");
                knapp += gesagt.is_some() as u32;
                alle += 1;
            }
        }
    }
    println!("{knapp} von {alle} knapp");
    assert!(knapp >= 3 && knapp < alle, "{knapp} von {alle}");
}

fn mauerrotte(w: &mut Welt) -> u32 {
    use regeln::herrschaft::rotte::{Rottenbefehl, Truppenart};
    w.bauten[0].einlagern(Ware::Waffen, 6);
    w.buch.rein[Ware::Waffen as usize] += 6;
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Bogen, zahl: 6, zwang: 6 })).unwrap();
    w.unsere_rotten().last().unwrap().id
}
fn besetze(w: &mut Welt, r: u32, id: u32) {
    use regeln::herrschaft::rotte::{Klick, Rottenbefehl};
    let platz = w.wehrplaetze(&[r], id).unwrap().pop().unwrap();
    assert!(!platz.oben.is_empty() && !platz.unten.is_empty());
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Bau(id)))).unwrap();
    assert_eq!(w.rotte(r).unwrap().wehr.as_ref(), Some(&platz));
    let da = |w: &Welt| {
        platz.oben.iter().all(|&(i, o)| w.wer(i).is_some_and(|m| m.hoch == 1. && abstand(m.ort, o) < 0.1))
            && platz.unten.iter().all(|&(i, o)| w.wer(i).is_some_and(|m| m.hoch == 0. && abstand(m.ort, o) < 0.65))
    };
    let mut aufgang = false;
    for _ in 0..1800 {
        w.schritt();
        aufgang |= w.rottenleute(w.rotte(r).unwrap()).any(|m| m.hoch > 0. && m.hoch < 1.);
        if da(w) {
            break;
        }
    }
    assert!(da(w), "{platz:?} {:?}", w.rottenleute(w.rotte(r).unwrap()).map(|m| (m.id, m.ort, m.hoch, m.plan())).collect::<Vec<_>>());
    assert!(aufgang);
    for &(id, o) in &platz.oben {
        assert!(!w.verborgen(w.wer(id).unwrap()));
        assert!(w.gang_y(o) > w.land.y(o) + 1.);
    }
}
#[test]
fn wehrposten_auf_mauer_tor_und_turm_und_geordnet_wieder_hinunter() {
    use regeln::herrschaft::rotte::{Auftrag, Rottenbefehl};
    for art in [Art::Mauer, Art::Tor, Art::Eckturm] {
        let mut w = umringt(3, 1);
        let r = mauerrotte(&mut w);
        let a = &w.ring.aufgaenge[0];
        let id = match art {
            Art::Tor => a.tor,
            Art::Mauer => a.mauer,
            _ => w.bauten.iter().filter(|b| b.art == art && w.wehrplaetze(&[r], b.id).is_ok()).min_by(|x, y| abstand(x.ort, a.fuss).total_cmp(&abstand(y.ort, a.fuss))).unwrap().id,
        };
        besetze(&mut w, r, id);
        let platz = w.rotte(r).unwrap().wehr.clone();
        let mut bruch = w.clone();
        bruch.bau_mut(id).unwrap().wehr.as_mut().unwrap().bruch = true;
        let mut bruch = Welt::laden(&bruch.speichern()).unwrap();
        bruch.schritt();
        assert!(bruch.rottenleute(bruch.rotte(r).unwrap()).all(|m| m.hoch == 0.), "{art:?}");
        if art == Art::Eckturm {
            let mut angriff = w.clone();
            let o = w.bau(id).unwrap().welt([0., 22.]);
            angriff.geschichte.ueberfaelle = 3;
            angriff.ueberfall(o, 1);
            let f = angriff.leute.last_mut().unwrap();
            f.ort = o;
            f.neuer_plan([Tun::Tu(Haltung::Stehen, 60., regeln::leute::Wirkung::Nichts)].into());
            let oben = &platz.as_ref().unwrap().oben;
            assert!((0..60).any(|_| {
                angriff.schritt();
                angriff.pfeile.iter().any(|p| oben.iter().any(|x| p.von == x.1))
            }));
        }
        let mut w = Welt::laden(&w.speichern()).unwrap();
        schritte(&mut w, 3.);
        assert_eq!(w.rotte(r).unwrap().wehr, platz);
        assert!(platz.unwrap().oben.iter().all(|&(i, o)| w.wer(i).is_some_and(|m| m.hoch == 1. && abstand(m.ort, o) < 0.1)));
        w.befehl(Befehl::Rotte(Rottenbefehl::Zurueck(r))).unwrap();
        let mut steigt = false;
        for _ in 0..1400 {
            w.schritt();
            let r = w.rotte(r).unwrap();
            steigt |= w.rottenleute(r).any(|m| m.hoch > 0. && m.hoch < 1.);
            if r.auftrag == Auftrag::Bereit {
                break;
            }
        }
        let r = w.rotte(r).unwrap();
        assert!(
            steigt && r.wehr.is_none() && w.rottenleute(r).all(|m| m.hoch == 0.) && r.auftrag == Auftrag::Bereit,
            "{art:?} {:?}",
            w.rottenleute(r).map(|m| (m.id, m.ort, m.hoch, m.plan())).collect::<Vec<_>>()
        );
    }
}

#[test]
fn wehrposten_schiessen_weiter_und_stehen_nicht_auf_dem_bruch() {
    use regeln::leute::{Tun, Wirkung};
    let mut w = umringt(3, 1);
    let r = mauerrotte(&mut w);
    let id = w.ring.aufgaenge[0].mauer;
    besetze(&mut w, r, id);
    let o = w.bau(id).unwrap().welt([0., 21.]);
    w.geschichte.ueberfaelle = 3;
    w.ueberfall(o, 1);
    let f = w.leute.last_mut().unwrap();
    f.ort = o;
    f.neuer_plan([Tun::Tu(Haltung::Stehen, 60., Wirkung::Nichts)].into());
    let mut schuss = false;
    for _ in 0..50 {
        w.schritt();
        schuss |= w.pfeile.iter().any(|p| p.hoch > 1. && abstand(p.von, p.nach) > 19.);
    }
    assert!(schuss);
    w.bau_mut(id).unwrap().wehr.as_mut().unwrap().bruch = true;
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.schritt();
    assert!(w.rottenleute(w.rotte(r).unwrap()).all(|m| m.hoch == 0.));
}

#[test]
fn wehrposten_wechseln_mitten_auf_der_leiter_den_auftrag() {
    use regeln::herrschaft::rotte::{Klick, Rottenbefehl};
    let mut w = umringt(3, 1);
    let r = mauerrotte(&mut w);
    let a = w.ring.aufgaenge[0].mauer;
    w.befehl(Befehl::Rotte(Rottenbefehl::Besetzen(vec![r], a))).unwrap();
    let steigt = |w: &Welt| w.rottenleute(w.rotte(r).unwrap()).any(|m| (0.25..0.75).contains(&m.hoch));
    for _ in 0..1200 {
        w.schritt();
        if steigt(&w) {
            break;
        }
    }
    assert!(steigt(&w));
    let mut bruch = w.clone();
    bruch.bau_mut(a).unwrap().wehr.as_mut().unwrap().bruch = true;
    let mut bruch = Welt::laden(&bruch.speichern()).unwrap();
    bruch.schritt();
    assert!(bruch.rottenleute(bruch.rotte(r).unwrap()).all(|m| m.hoch == 0.));
    let platz = w.rotte(r).unwrap().sammelplatz;
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Boden(platz)))).unwrap();
    assert!(w.rotte(r).unwrap().wehr.is_none());
    schritte(&mut w, 130.);
    let r = w.rotte(r).unwrap();
    // A ground order uses the nearby hilltop as its centre.
    assert!(w.rottenleute(r).all(|m| m.hoch == 0. && abstand(m.ort, r.platz) < 2.3));
}

#[test]
fn wehrposten_werden_nur_einmal_vergeben() {
    use regeln::herrschaft::rotte::{Rottenbefehl, Truppenart};
    let mut w = umringt(3, 1);
    let r = mauerrotte(&mut w);
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Landsturm, zahl: 4, zwang: 4 })).unwrap();
    let s = w.unsere_rotten().last().unwrap().id;
    let a = w.ring.aufgaenge[0].mauer;
    let p = w.wehrplaetze(&[r, s], a).unwrap();
    assert!(!p[0].oben.is_empty() && p[1].oben.is_empty());
    let orte: Vec<_> = p.iter().flat_map(|x| x.oben.iter().chain(&x.unten)).collect();
    for (i, o) in orte.iter().enumerate() {
        assert!(orte[..i].iter().all(|q| abstand(o.1, q.1) > 0.88));
    }
    w.befehl(Befehl::Rotte(Rottenbefehl::Besetzen(vec![r, s], a))).unwrap();
    assert_eq!(w.wehrplaetze(&[s], a).unwrap(), p[1..]);
}

#[test]
fn schuetzen_raeumen_den_leiterkopf() {
    let mut w = umringt(2, 1);
    let turm = bewacht(&mut w, 6);
    let a = w.ring.aufgaenge[0].clone();
    w.zeit = 22. * TAG as f64 / 24.;
    w.bauten[1].einlagern(Ware::Wein, 12);
    w.buch.rein[Ware::Wein as usize] += 12;
    let draussen = w.bau(a.tor).unwrap().welt([0., 8.]);
    w.ueberfall(draussen, 7);
    let ids: Vec<_> = w.dorf().filter(|m| w.schuetze(m)).map(|m| m.id).collect();
    assert!(ids.len() >= 2);
    w.bau_mut(turm).unwrap().entnehmen(Ware::Waffen, ids.len() as u16);
    for id in &ids {
        let m = w.leute.iter_mut().find(|m| m.id == *id).unwrap();
        m.waffe = true;
        m.ort = a.oben;
        m.hoch = 1.;
        m.drin = None;
        m.plan_abbrechen();
    }
    let mut schossen = std::collections::HashSet::new();
    for _ in 0..150 {
        w.schritt();
        for m in w.dorf().filter(|m| ids.contains(&m.id) && m.hoch == 1. && m.haltung == Haltung::Schuss) {
            assert!(abstand(m.ort, a.oben) >= 1., "Schütze {} am Aufgang {:?}", m.id, m.ort);
            assert!(w.dorf().filter(|x| x.id != m.id && x.hoch == 1. && x.haltung == Haltung::Schuss).all(|x| abstand(x.ort, m.ort) >= 0.9));
            schossen.insert(m.id);
        }
    }
    assert_eq!(schossen.len(), ids.len());
}

#[test]
fn bei_nacht_durch_den_offenen_torfluegel() {
    for stufe in [0, 1] {
        let mut w = umringt(1, stufe);
        w.zeit = TAG as f64 * 21.5 / 24.;
        let t = w.bauten.iter_mut().find(|b| b.art == Art::Tor).unwrap();
        t.wehr.as_mut().unwrap().offen = 0.5;
        let ziel = t.welt([-0.9, 2.]);
        let start = t.welt([0.85, -1.2]);
        let (s, c) = t.dreh.sin_cos();
        let ort = t.ort;
        let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
        let id = m.id;
        m.ort = start;
        m.drin = None;
        m.blick = (ziel[0] - start[0]).atan2(ziel[1] - start[1]);
        m.neuer_plan([Tun::Geh(ziel)].into());
        m.pfad_nehmen(vec![ziel]);
        for _ in 0..60 {
            w.schritt();
            let p = w.wer(id).unwrap().ort;
            let [u, v] = [0, 1].map(|i| p[i] - ort[i]);
            let (x, z) = (u * c - v * s, u * s + v * c);
            let blatt = if stufe == 1 { 0.22 } else { 0.04 };
            if (z - blatt).abs() < 0.65 {
                assert!((-1.15..=-0.58).contains(&x), "Stufe {stufe}, x={x}, z={z}");
            }
            if abstand(p, ziel) < 0.2 {
                break;
            }
        }
        assert!(abstand(w.wer(id).unwrap().ort, ziel) < 0.2, "Im Tor stehen geblieben");
    }
}
