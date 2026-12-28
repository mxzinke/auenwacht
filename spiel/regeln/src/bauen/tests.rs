use super::*;
use crate::leute::Tun;

/// Before the woodcutter's hut lies a row of trunks: carts drove right over it. The door stays free, whichever way it faces.
#[test]
fn ueber_die_staemme_vor_der_huette_fuehrt_kein_weg() {
    let mut w = crate::Welt::neu(1);
    w.ohne_vorfaelle = true;
    let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = o.into_iter().find(|&[x, y]| (-7..=7).all(|k| (-7..=7).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
    for k in 0..24 {
        let mut w = w.clone();
        let id = w.stelle_hin(Holzfaeller, o, k as f32 * 0.2618 + 0.05);
        w.karte_pruefen();
        let b = w.bau(id).unwrap();
        let p = |x: f32, z: f32| b.welt([x * b.reihe(), z]);
        for x in [1.4, 2., 2.6] {
            assert!(!w.karte.sieht(p(x, 5.5), p(x, 2.2)), "turned {k}: across the trunks at {x}");
        }
        assert!(w.karte.nah(b.tuer()).is_some_and(|f| crate::abstand(w.land.ort(f), b.tuer()) < 0.8), "turned {k}: the door is blocked");
        assert!(w.karte.sieht(p(-1., 6.), p(-0.4, 3.2)), "turned {k}: no way to the door");
    }
}

/// Nobody walks through the rail of a long flight of steps, and from the street one still gets to its foot.
#[test]
fn quer_ueber_die_lange_haustreppe_fuehrt_kein_weg() {
    let mut w = crate::Welt::neu(1);
    w.ohne_vorfaelle = true;
    let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
    let mut lang = 0;
    for k in 0..24 {
        let mut w = w.clone();
        let id = w.stelle_hin(Wohnhaus, o, k as f32 * 0.2618 + 0.05);
        // The one kind of house that has it.
        w.bau_mut(id).unwrap().saat = (0..8).find(|s| (s * 7919 + Wohnhaus as u64) % 8 == 1).unwrap();
        w.hof_geaendert();
        w.karte_pruefen();
        let b = w.bau(id).unwrap();
        let vorn = b.mass()[1] / 2.;
        lang += !w.karte.sieht(b.welt([-3.2, vorn + 0.9]), b.welt([0.8, vorn + 0.9])) as u32;
        assert!(w.karte.nah(b.tuer()).is_some_and(|f| crate::abstand(w.land.ort(f), b.tuer()) < 1.), "turned {k}: the door is blocked");
        assert!(w.karte.sieht(b.welt([-1.25, vorn + 4.5]), b.welt([-1.25, vorn + 2.4])), "turned {k}: no way to the steps");
    }
    assert_eq!(lang, 24);
}

/// The town wall runs right past the front door: nobody has to stand in it for the baskets there, what does not fit goes inside.
#[test]
fn vor_dem_haus_an_der_mauer_steht_niemand_in_ihr() {
    let mut w = crate::Welt::neu(1);
    (w.ohne_vorfaelle, w.offen) = (true, 10);
    let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
    let haus = w.stelle_hin(Wohnhaus, o, 0.);
    let vorn = w.bau(haus).unwrap().mass()[1] / 2.;
    let waren = [Kohl, Fisch, Brot, Salzfisch, Bier, Korn];
    let drinnen = |w: &crate::Welt| waren.into_iter().filter(|&g| w.stapel(w.bau(haus).unwrap(), g).is_none()).count();
    assert_eq!(drinnen(&w), 0);
    w.stelle_hin(Mauer, [o[0], o[1] + vorn + 2.9], 0.);
    w.nach_dem_laden();
    for g in waren {
        let hier = w.griff(w.bau(haus).unwrap(), g).0;
        assert!(w.karte.frei(hier), "{g:?} bei {hier:?}");
    }
    assert!((1..6).contains(&drinnen(&w)), "{}", drinnen(&w));
}

/// Whoever gets up from the bench beside the loom goes round it, however the house is turned.
#[test]
fn von_der_bank_fuehrt_kein_weg_durch_den_webstuhl() {
    for k in 0..12 {
        let mut w = crate::Welt::neu(1);
        (w.ohne_vorfaelle, w.offen) = (true, 10);
        let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
        let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
        let haus = w.stelle_hin(Handwerkerhaus, o, k as f32 * 0.5236);
        w.nach_dem_laden();
        let b = w.bau(haus).unwrap().clone();
        let stuhl = (b.welt(crate::stube::WEBSTUHL), b.dreh + crate::stube::WEBBLICK, [1.2, 0.16]);
        let vorn = b.mass()[1] / 2. + 0.51;
        for x in [-1.52, -0.58] {
            let mut p = vec![b.welt([x, vorn])];
            p.extend(w.karte.suche(p[0], b.tuer()).unwrap());
            assert!(!p.windows(2).any(|q| crate::weg::kreuzt(q[0], q[1], &stuhl)), "turned {k}, from {x}: {p:?}");
        }
    }
}

/// With a house right across the alley a bench may be shut in by the loom: only seats somebody can get to are offered.
#[test]
fn auf_der_verstellten_bank_sitzt_niemand() {
    let (mut frei, mut zu) = (0, 0);
    for (k, gasse) in (0..12).flat_map(|k| [1.56, 1.8, 3.].map(|g| (k, g))) {
        let mut w = crate::Welt::neu(1);
        (w.ohne_vorfaelle, w.offen) = (true, 10);
        let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
        let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
        let haus = w.stelle_hin(Handwerkerhaus, o, k as f32 * 0.5236);
        let b = w.bau(haus).unwrap().clone();
        w.stelle_hin(Lager, b.welt([0., b.mass()[1] / 2. + gasse + Lager.plan().mass[1] / 2.]), b.dreh);
        w.nach_dem_laden();
        let b = w.bau(haus).unwrap().clone();
        let Some(bank) = w.hof(&b).into_iter().find(|s| s.was == crate::hof::Zeug::Bank) else { continue };
        let stuhl = (b.welt(crate::stube::WEBSTUHL), b.dreh + crate::stube::WEBBLICK, [1.2, 0.16]);
        let Some((sitz, _)) = w.sitzplatz(w.leute[0].id, bank.ort, 1.2) else {
            zu += 1;
            continue;
        };
        frei += 1;
        let mut p = vec![sitz];
        p.extend(w.karte.suche(sitz, b.tuer()).unwrap());
        assert!(!p.windows(2).any(|q| crate::weg::kreuzt(q[0], q[1], &stuhl)), "turned {k}, alley {gasse}: {p:?}");
    }
    assert!(frei > 5 && zu > 0, "{frei} open, {zu} shut");
}
/// One board is missing, and the one on the roof has stopped a hair before it: it is brought, and the house gets done.
#[test]
fn das_letzte_brett_kommt_aufs_dach() {
    let mut w = crate::Welt::neu(3);
    w.ohne_vorfaelle = true;
    // Trees on the plot would call for the rest of the wood in another way.
    w.land.baeume.retain(|b| crate::abstand(b.ort, [40.2, 3.3]) > 14.);
    let id = w.stelle_hin(Wohnhaus, [40.2, 3.3], -1.8);
    let b = w.bau_mut(id).unwrap();
    b.verbaut = b.preis();
    b.verbaut[Bretter] -= 1;
    b.lager = Default::default();
    b.fortschritt = b.deckel() - 5e-5;
    assert!(b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt)), "{} ist nicht am Dach", b.fortschritt);
    w.bauten[0].lager[Bretter] += 5;
    for _ in 0..(0.4 * crate::TAG / crate::SCHRITT) as usize {
        w.schritt();
    }
    let b = w.bau(id).unwrap();
    assert!(b.fertig(), "steht bei {}, es fehlen {} Bretter", b.fortschritt, b.fehlt(Bretter));
}

/// Whoever brings something to a building site puts it on the heap of its kind, not before the door, and every kind keeps its place.
#[test]
fn am_bau_kommt_alles_auf_seinen_stapel() {
    for (art, k) in [(Wohnhaus, 0), (Wohnhaus, 5), (Saege, 2), (Backstube, 7), (Lager, 3)] {
        let mut w = crate::Welt::neu(1);
        (w.ohne_vorfaelle, w.offen) = (true, 10);
        let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
        let o = o.into_iter().find(|&[x, y]| (-10..=10).all(|k| (-10..=10).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
        let id = w.stelle_hin(art, o, k as f32 * 0.7);
        w.bau_mut(id).unwrap().fortschritt = 0.1;
        w.nach_dem_laden();
        let platz = |w: &crate::Welt, g| w.bau(id).unwrap().baustapel(g).unwrap();
        let (stamm, bretter) = (platz(&w, Stamm), platz(&w, Bretter));
        for n in 0..4 {
            w.bau_mut(id).unwrap().lager[Stamm] = n;
            assert_eq!((platz(&w, Stamm), platz(&w, Bretter)), (stamm, bretter), "{art:?}: a heap has moved");
            for g in [Stamm, Bretter, Stein] {
                let mut p = crate::leute::Plan::new();
                w.bringe(&mut p, id, g, 1);
                let Some(Tun::Geh(hier)) = p.front() else { panic!("{p:?}") };
                let weit = crate::abstand(*hier, w.bau(id).unwrap().welt(platz(&w, g)));
                assert!(weit < 1., "{art:?}: {g:?} is put down {weit} from its heap");
            }
        }
    }
}
