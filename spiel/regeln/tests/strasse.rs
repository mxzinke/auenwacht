//! Roads: from the trail to the stretch, the bill, the site, the finished stone and back again.
use regeln::strasse::{Decke, laenge, naechster, punkt, schwung};
use regeln::*;

fn reich(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.offen = wunsch::REIHE.len() - 1;
    w.zeit = 0.3 * TAG as f64;
    w.bauten[0].einlagern(Ware::Stein, 60);
    w.buch.rein[Ware::Stein as usize] += 60;
    w.schritt();
    w
}
/// From the castle gate out to the first free spot in reach.
fn hinaus(w: &Welt, weit: f32) -> Vec<Ort> {
    let tor = w.bauten[0].tuer();
    let ziele = (0..40).map(|k| (k as f32 * 2.399).sin_cos()).map(|(s, c)| [tor[0] + weit * s, tor[1] + weit * c]);
    ziele
        .filter(|z| w.strasse_frei(*z).is_ok())
        .find_map(|z| w.trasse(tor, &[z]).filter(|t| t.iter().skip(4).all(|p| w.strasse_frei(*p).is_ok())))
        .expect("kein Platz für eine Straße")
}
fn bis_fertig(w: &mut Welt, tage: f64) {
    let ende = w.zeit + tage * TAG as f64;
    while w.bauten.iter().any(|b| b.art == Art::Weg) {
        w.schritt();
        assert!(w.zeit < ende, "die Straße wird nicht fertig: {:?}", w.bauten.iter().filter(|b| b.art == Art::Weg).map(|b| b.fortschritt()).collect::<Vec<_>>());
    }
    w.schritt();
    w.bilanz().unwrap();
}

#[test]
fn eine_strasse_waechst_und_geht_wieder() {
    let mut w = reich(1);
    let zug = hinaus(&w, 26.);
    let v = w.vorschlag(&[zug.clone()], Decke::Pflaster);
    assert!((v.laenge - laenge(&zug)).abs() < 4., "{} statt {}", v.laenge, laenge(&zug));
    let stein = v.kosten[Ware::Stein] as f32;
    assert!((stein - v.laenge / 4.).abs() < 2., "{stein} Stein für {} m", v.laenge);
    assert!(w.vorschlag(&[zug.clone()], Decke::Kies).kosten[Ware::Stein] < v.kosten[Ware::Stein]);
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Pflaster }).unwrap();
    // It grows from one end to the other, and ordering it twice does nothing.
    assert!(w.vorschlag(&[zug.clone()], Decke::Pflaster).neu.is_empty());
    let vorher = w.bestand(Ware::Stein);
    bis_fertig(&mut w, 6.);
    assert!(vorher - w.bestand(Ware::Stein) >= v.kosten[Ware::Stein] as u32);
    assert_eq!(w.land.strassen.len(), 1, "ein Zug, eine Straße: {:?}", w.land.strassen);
    let s = w.land.strassen[0].punkte.clone();
    assert!(s.windows(2).all(|p| abstand(p[0], p[1]) < 1.8), "Lücke in der Straße");
    assert!(s.iter().all(|p| w.land.fest(*p) == 2));
    assert!(s.iter().all(|p| naechster(&zug, *p).0 < 0.5));
    // No corners: the direction turns by little from metre to metre.
    for p in s.windows(3).skip(2) {
        let r = |a: Ort, b: Ort| (b[0] - a[0]).atan2(b[1] - a[1]);
        let d = (r(p[1], p[2]) - r(p[0], p[1])).sin().abs();
        assert!(d < 0.62, "Knick von {d}");
    }
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(neu.land.strassen, w.land.strassen);
    assert!(neu.land.fest(s[s.len() / 2]) == 2);
    let vorher = neu.bestand(Ware::Stein);
    let (meter, ertrag) = neu.weg_ertrag(std::slice::from_ref(&s));
    assert!((meter - laenge(&s)).abs() < 0.5);
    neu.befehl(Befehl::Rueckbau(s.clone())).unwrap();
    let steine: u16 = neu.bauten.iter().filter(|b| b.art == Art::Weg && b.abriss()).map(|b| b.verbaut()[Ware::Stein] * 2 / 3).sum();
    assert_eq!(ertrag[Ware::Stein], steine);
    assert!(neu.land.strassen.is_empty() && neu.land.belag.iter().all(|b| *b == 0));
    bis_fertig(&mut neu, 6.);
    for _ in 0..TAG as usize * 10 {
        neu.schritt();
    }
    neu.bilanz().unwrap();
    assert!(neu.bestand(Ware::Stein) > vorher, "kein Stein kam zurück");
}
#[test]
fn gezogene_wege_schliessen_an() {
    let mut w = reich(1);
    let zug = hinaus(&w, 26.);
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Kies }).unwrap();
    bis_fertig(&mut w, 6.);
    // Someone lets go of the mouse a little beside the road.
    for (i, seite) in (0..20).flat_map(|i| [(i, -1.57f32), (i, 1.57)]) {
        let (m, dreh) = punkt(&zug, 5. + 0.8 * i as f32);
        let r = [(dreh + seite).sin(), (dreh + seite).cos()];
        let weit = [m[0] + 14. * r[0], m[1] + 14. * r[1]];
        let nah = [m[0] + 1.6 * r[0], m[1] + 1.6 * r[1]];
        let z = w.freihand(&[weit, [m[0] + 7. * r[0] + 1., m[1] + 7. * r[1]], nah]);
        assert!(naechster(&w.land.strassen[0].punkte, *z.last().unwrap()).0 < 0.05);
        if !z.iter().all(|p| w.strasse_frei(*p).is_ok()) {
            continue;
        }
        w.befehl(Befehl::Strasse { zuege: vec![z.clone()], decke: Decke::Pflaster }).unwrap();
        bis_fertig(&mut w, 6.);
        // Every step along it is firm, the crossing included, and the first road has no hole.
        assert!(z.iter().all(|p| w.land.fest(*p) > 0));
        assert!(zug.iter().filter(|p| w.strasse_frei(**p).is_ok()).all(|p| w.land.fest(*p) > 0));
        return;
    }
    panic!("kein Platz für einen Abzweig");
}
#[test]
fn der_vorschlag_reicht_von_kreuzung_zu_kreuzung() {
    let mut w = Welt::neu(1);
    w.land.pfad.iter_mut().for_each(|p| *p = 0.);
    let mut spur = |p: Ort| {
        let f = w.land.feld(p).unwrap();
        for g in [f, f + 1] {
            w.land.pfad[g] = 0.9;
        }
    };
    let da = [-30., 30.];
    let frei = |x: f32| [da[0] + x, da[1] + 2. * (x * 0.2).sin()];
    (0..=80).for_each(|k| spur(frei(k as f32 * 0.5)));
    // A side trail in the middle.
    (0..=30).for_each(|k| spur([da[0] + 20., da[1] + k as f32 * 0.5 - 1.5]));
    let netz = w.wegenetz();
    let links = w.wegstueck(&netz, frei(8.)).unwrap();
    let rechts = w.wegstueck(&netz, frei(32.)).unwrap();
    for z in [&links, &rechts] {
        assert!((16. ..25.).contains(&laenge(z)), "{} m: {z:?}", laenge(z));
        assert!([z[0], z[z.len() - 1]].iter().any(|e| abstand(*e, frei(20.)) < 3.), "endet nicht an der Kreuzung: {z:?}");
    }
    assert!(w.wegstueck(&netz, [da[0] + 8., da[1] + 14.]).is_none(), "daneben ist kein Weg");
}
#[test]
fn die_hauptstrasse_verbindet() {
    let mut w = reich(0);
    let zuege = w.hauptstrasse().to_vec();
    assert!(!zuege.is_empty());
    assert!(w.hauptstrasse_fest() < 0.05);
    // One tree: every line starts or ends on another or at the gate.
    for (i, z) in zuege.iter().enumerate().skip(1) {
        let an = zuege[..i].iter().any(|a| [z[0], z[z.len() - 1]].iter().any(|e| naechster(a, *e).0 < 1.8));
        assert!(an, "Zug {i} hängt in der Luft");
    }
    let gast = markt::Haendler {
        id: 0,
        gast: markt::Gast::Salzfuhrmann,
        wagen: Default::default(),
        taler: 0,
        gehandelt: Default::default(),
        platz: [0.; 2],
        blick: [0.; 2],
        da: true,
        geschlafen: false,
        ausgeruht: false,
        umsatz: 0,
        gefragt: false,
        auftrag: [0; WAREN],
        gesehen: true,
    };
    let vorher = w.kaufpreis(&gast, Ware::Salz);
    w.befehl(Befehl::Strasse { zuege, decke: Decke::Kies }).unwrap();
    bis_fertig(&mut w, 9.);
    (0..5).for_each(|_| w.schritt());
    assert!(w.hauptstrasse_fest() > 0.9, "{}", w.hauptstrasse_fest());
    assert_eq!(w.kaufpreis(&gast, Ware::Salz), vorher - 1, "auf fester Straße kommt der Ochse leichter her");
    assert!(w.preisgruende(&gast, Ware::Salz, true).contains(&(markt::Preisgrund::Weg, -1)));
}
#[test]
fn auf_stein_geht_es_schneller() {
    for karre in [false, true] {
        for nass in [0., 1.] {
            let v = [0, 1, 2].map(|f| schwung(1., f, karre, nass));
            assert!(v[0] < v[1] && v[1] < v[2], "{v:?}");
        }
        assert_eq!(schwung(1., 2, karre, 0.), schwung(1., 2, karre, 1.), "Regen macht Pflaster nichts");
    }
    // Wheels gain more than feet, and most in the wet.
    let gewinn = |karre, nass| schwung(1., 2, karre, nass) / schwung(1., 0, karre, nass);
    assert!(gewinn(true, 0.) > 1.5 && gewinn(true, 0.) > gewinn(false, 0.) + 0.2);
    assert!(gewinn(true, 1.) > 2. && gewinn(false, 1.) > gewinn(false, 0.));
}
/// Old saves know only paved fields. They become a road.
#[test]
fn alte_staende_behalten_ihr_pflaster() {
    let mut w = reich(1);
    let zug = hinaus(&w, 26.);
    w.befehl(Befehl::Strasse { zuege: vec![zug], decke: Decke::Pflaster }).unwrap();
    bis_fertig(&mut w, 6.);
    let felder = w.land.belag.iter().filter(|b| **b > 0).count();
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    let land = alt["land"].as_object_mut().unwrap();
    land.remove("strassen");
    for b in land["belag"].as_array_mut().unwrap() {
        *b = (b.as_u64() != Some(0)).into();
    }
    let neu = Welt::laden(&alt.to_string()).unwrap();
    let n = neu.land.belag.iter().filter(|b| **b == 2).count();
    assert!(!neu.land.strassen.is_empty());
    assert!(n * 10 > felder * 7 && n * 10 < felder * 13, "{n} Felder statt {felder}");
}
/// The valley with the brooks: whoever crosses one on a road walks above the water.
#[test]
fn an_der_strasse_steht_etwas_und_nichts_im_weg() {
    let mut w = reich(1);
    let zug = hinaus(&w, 40.);
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Kies }).unwrap();
    bis_fertig(&mut w, 8.);
    assert!(w.zierde().is_empty(), "am Kiesweg steht noch nichts");
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Pflaster }).unwrap();
    bis_fertig(&mut w, 8.);
    let z = w.zierde();
    let laternen: Vec<Ort> = z.iter().filter(|a| a.was == Zierde::Laterne).map(|a| a.ort).collect();
    assert!(!laternen.is_empty() && z.len() < 14, "{z:?}");
    for (i, a) in z.iter().enumerate() {
        assert!(w.land.fest(a.ort) == 0 && !w.bauten.iter().any(|b| b.art != Art::Burg && b.drin(a.ort, 0.)), "im Weg: {a:?}");
        assert!(z[..i].iter().all(|b| b.id != a.id && abstand(a.ort, b.ort) > 0.7), "aufeinander: {a:?}");
    }
    for (i, a) in laternen.iter().enumerate() {
        assert!(laternen[..i].iter().all(|b| abstand(*a, *b) > 11.));
    }
    // It stands there again after loading, in the same places.
    let neu = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(neu.zierde().iter().map(|a| a.id).collect::<Vec<_>>(), z.iter().map(|a| a.id).collect::<Vec<_>>());
}
#[test]
fn ueber_den_bach_fuehrt_eine_bruecke() {
    let mut w = (0..12).map(reich).find(|w| w.land.tal == 2).expect("kein Tal mit Bach");
    let nah = (0..w.land.bach.len()).map(|f| w.land.ort(f)).filter(|p| w.land.im_bach(*p) && w.strasse_frei(*p).is_ok());
    let tor = w.bauten[0].tuer();
    let mut orte: Vec<Ort> = nah.collect();
    orte.sort_by(|a, b| abstand(*a, tor).total_cmp(&abstand(*b, tor)));
    let zug = orte
        .iter()
        .flat_map(|p| (0..8).map(move |k| (*p, (k as f32 * 0.4).sin_cos())))
        .map(|(p, (s, c))| [[p[0] - 7. * s, p[1] - 7. * c], p, [p[0] + 7. * s, p[1] + 7. * c]])
        .find(|z| !w.land.im_bach(z[0]) && !w.land.im_bach(z[2]) && strasse::gleichmaessig(z, 1.).iter().all(|p| w.strasse_frei(*p).is_ok()))
        .expect("kein Platz für eine Brücke")
        .to_vec();
    let v = w.vorschlag(&[zug.clone()], Decke::Kies);
    assert!(v.kosten[Ware::Bretter] >= 3, "{v:?}");
    w.bauten[0].einlagern(Ware::Bretter, 9);
    w.buch.rein[Ware::Bretter as usize] += 9;
    w.befehl(Befehl::Strasse { zuege: vec![zug.clone()], decke: Decke::Kies }).unwrap();
    bis_fertig(&mut w, 9.);
    let b = *w.bruecken().iter().find(|b| b.decke == Some(Decke::Kies)).expect("keine Brücke");
    assert!(b.lang() < 13., "{} m", b.lang());
    let mitte = [(b.von[0] + b.nach[0]) / 2., (b.von[1] + b.nach[1]) / 2.];
    assert!(w.boden_hoehe(mitte) > w.land.y(mitte) + 0.25);
    assert!((w.boden_hoehe(b.von) - w.land.y(b.von)).abs() < 0.1, "Stufe an der Auffahrt");
    // Across the slope, too, the deck meets the ground on both sides.
    let quer = [(b.nach[1] - b.von[1]) / b.lang(), (b.von[0] - b.nach[0]) / b.lang()];
    for p in [b.von, b.nach] {
        for q in [-0.6, 0.6] {
            let p = [p[0] + q * quer[0], p[1] + q * quer[1]];
            assert!((w.boden_hoehe(p) - w.land.y(p)).abs() < 0.2, "{:.2} statt {:.2}", w.boden_hoehe(p), w.land.y(p));
        }
    }
}
#[test]
fn durch_die_furt_geht_man_trocken() {
    let mut w = (0..12).map(reich).find(|w| w.land.tal == 2).expect("kein Tal mit Bach");
    while !w.bruecken().iter().any(|b| b.decke.is_none()) && w.zeit < 6. * TAG as f64 {
        w.schritt();
    }
    let b = *w.bruecken().iter().find(|b| b.decke.is_none()).expect("keine Furt");
    let ort = |t: f32, q: f32| {
        let quer = [(b.nach[1] - b.von[1]) / b.lang(), (b.von[0] - b.nach[0]) / b.lang()];
        [0, 1].map(|k| b.von[k] + (b.nach[k] - b.von[k]) * t + q * quer[k])
    };
    for i in 1..20 {
        let p = ort(i as f32 / 20., 0.);
        let Some(wasser) = w.land.bachspiegel(p) else { continue };
        assert!(w.tritt_hoehe(p) > wasser, "nasse Füße bei {i}");
        // Whoever drives goes beside the stones, and there it is the bed again.
        let p = ort(i as f32 / 20., 0.8);
        assert_eq!(w.tritt_hoehe(p), w.boden_hoehe(p));
    }
}

#[test]
fn der_ring_trifft_tuer_pfad_und_baustellenende() {
    let mut w = reich(1);
    let mut netz = strasse::Wegenetz::default();
    let tuer = w.bauten[0].tuer();
    assert_eq!(w.weganschluss(&netz, tuer), Some(tuer));
    assert_eq!(w.weganschluss(&netz, [tuer[0] + 0.4, tuer[1]]), Some(tuer));
    let z = hinaus(&w, 26.);
    let ende = *z.last().unwrap();
    assert_eq!(w.weganschluss(&netz, ende), None);
    let zug = w.handwege(tuer)(ende);
    assert_eq!((zug[0], *zug.last().unwrap()), (tuer, ende));
    netz.kanten.push((0, 1, vec![ende, [ende[0] + 8., ende[1]]]));
    assert_eq!(w.weganschluss(&netz, [ende[0] + 4., ende[1] + 1.]), Some([ende[0] + 4., ende[1]]));
    w.befehl(Befehl::Strasse { zuege: vec![z], decke: Decke::Kies }).unwrap();
    let ende = *w.bauten.last().unwrap().zug.last().unwrap();
    let ring = w.weganschluss(&netz, [ende[0] + 0.5, ende[1]]).unwrap();
    assert!(abstand(ring, ende) < 0.01);
}

#[test]
fn zurueck_gibt_alle_gelieferten_steine_des_auftrags_frei() {
    let mut w = reich(1);
    let z = hinaus(&w, 26.);
    let vorher = w.alles();
    let ab = w.bauten.len();
    w.befehl(Befehl::Strasse { zuege: vec![z], decke: Decke::Pflaster }).unwrap();
    assert!(w.bauten.len() > ab + 1);
    for i in ab..w.bauten.len() {
        let n = w.bauten[i].preis()[Ware::Stein];
        w.bauten[0].entnehmen(Ware::Stein, n);
        w.bauten[i].einlagern(Ware::Stein, n);
    }
    w.befehl(Befehl::Abriss(w.bauten[ab + 1].id)).unwrap();
    assert_eq!(w.bauten.len(), ab);
    assert_eq!(w.alles(), vorher);
    w.bilanz().unwrap();
}
