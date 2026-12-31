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
    let mut verbaut = b.preis();
    verbaut[Bretter] -= 1;
    b.stelle_bau(b.fortschritt(), Some(verbaut));
    b.lager_raeumen();
    b.stelle_bau(b.deckel() - 5e-5, None);
    assert!(b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt())), "{} ist nicht am Dach", b.fortschritt());
    w.bauten[0].einlagern(Bretter, 5);
    for _ in 0..(0.4 * crate::TAG / crate::SCHRITT) as usize {
        w.schritt();
    }
    let b = w.bau(id).unwrap();
    assert!(b.fertig(), "steht bei {}, es fehlen {} Bretter", b.fortschritt(), b.fehlt(Bretter));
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
        w.bau_mut(id).unwrap().stelle_bau(0.1, None);
        w.nach_dem_laden();
        let platz = |w: &crate::Welt, g| w.bau(id).unwrap().baustapel(g).unwrap();
        let (stamm, bretter) = (platz(&w, Stamm), platz(&w, Bretter));
        for n in 0..4 {
            w.bau_mut(id).unwrap().stelle_lager(Stamm, n);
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

fn mit_zelten(saat: u64) -> Welt {
    let mut w = Welt::gegruendet(saat, &crate::gruendung::Aufbruch::vorschlag(saat));
    w.ohne_vorfaelle = true;
    w.rang = crate::wunsch::Rang::Hofdorf;
    w.familie_kommt(4);
    w.familie_kommt(4);
    w.bauten[0].einlagern(Stein, 18);
    w.buch.rein[Stein as usize] += 18;
    w
}

fn anderer_burgplatz(w: &Welt) -> (Ort, f32) {
    // A sloping site well away from the crown. Prefer the side of the village with the least to clear.
    let mut frei = None;
    for r in 12..=48 {
        for x in -r..=r {
            for [i, j] in [[x, r], [x, -r], [r, x], [-r, x]] {
                let ort = [2. * i as f32, 2. * j as f32];
                if abstand(ort, crate::land::BURG) < 33. {
                    continue;
                }
                let zum_dorf = (-ort[0]).atan2(-ort[1]);
                for dreh in [zum_dorf, std::f32::consts::FRAC_PI_4, 0., -std::f32::consts::FRAC_PI_4] {
                    if w.pruefe(Burg, ort, dreh).is_err() {
                        continue;
                    }
                    let probe = Bau::probe(Burg, ort, dreh);
                    frei.get_or_insert((ort, dreh));
                    if w.gefaelle(&probe) > 0.4 && w.zu_roden(&probe).count() <= 8 {
                        return (ort, dreh);
                    }
                }
            }
        }
    }
    frei.expect("Kein anderer Platz im Tal")
}

#[test]
fn burgplatz_auf_der_kuppe_und_daneben() {
    for saat in 0..24 {
        let mut w = mit_zelten(saat);
        let (ort, dreh) = (w.bauten[0].ort, w.bauten[0].dreh);
        assert_eq!(w.pruefe(Burg, ort, dreh), Ok(None), "{saat}: Kuppe");
        assert!(w.pruefe(Wohnhaus, ort, dreh).is_ok(), "{saat}: Haus auf der Kuppe");
        assert_eq!(w.pruefe(Burg, w.feuerstelle().unwrap().ort, 0.), Err(Nein::Lager));
        let haus = w.stelle_hin(Wohnhaus, ort, dreh);
        assert_eq!(w.pruefe(Burg, ort, dreh), Err(Nein::Haus));
        w.befehl(crate::Befehl::Burg).unwrap();
        let baustelle = w.burgbaustelle().unwrap();
        assert!(!baustelle.drin(w.bau(haus).unwrap().ort, 0.));
        assert_eq!(w.pruefe(Burg, ort, dreh), Err(Nein::Gesperrt));
    }
}

#[test]
fn burgplatz_nur_auf_eigenem_trockenem_grund() {
    let mut w = mit_zelten(1);
    let (ort, dreh) = (w.bauten[0].ort, w.bauten[0].dreh);
    let geht_nicht = |w: &mut Welt, nein| {
        assert_eq!(w.hindernis_bei(Burg, ort, dreh).unwrap().nein, nein);
        assert_eq!(w.befehl(crate::Befehl::Bau { art: Burg, ort, dreh }), Err(nein));
        assert!(w.burgbaustelle().is_none());
    };
    let g = w.land.gebiet(ort);
    w.land.gebiete[g].eigen = false;
    geht_nicht(&mut w, Nein::Fremd);
    w.land.gebiete[g].eigen = true;
    let f = w.land.feld(ort).unwrap();
    w.land.fels[f] = true;
    geht_nicht(&mut w, Nein::Fels);
    w.land.fels[f] = false;
    let k = (0..w.land.hoehe.len()).find(|&k| w.land.raster.eckpunkt(k) == ort).unwrap();
    w.land.hoehe[k] = -1.;
    geht_nicht(&mut w, Nein::Wasser);
    w.land.hoehe[k] = 60.;
    geht_nicht(&mut w, Nein::Hang);
}

#[test]
fn burgplatz_einzug_und_wege() {
    use crate::Befehl;
    let mut gerodet = 0;
    for saat in 0..8 {
        let mut w = mit_zelten(saat);
        let id = w.bauten[0].id;
        let (ort, dreh) = anderer_burgplatz(&w);
        let stand = |name: &str, w: &Welt| {
            if let Ok(dir) = std::env::var("BURG_FOTOS") {
                std::fs::write(format!("{dir}/{saat}-{name}.json"), w.speichern()).unwrap();
            }
        };
        // One trunk deep inside, another in front of the gate. Both have to be reached before the walls rise.
        if saat == 0 {
            let probe = Bau::probe(Burg, ort, dreh);
            for p in [ort, probe.welt([0., 16.])] {
                w.land.baeume.push(crate::Baum::neu(p, 0, 0., 1.));
            }
        }
        stand("vor", &w);
        w.befehl(Befehl::Bau { art: Burg, ort, dreh }).unwrap();
        let b = w.burgbaustelle().unwrap();
        assert_eq!((b.ort, b.dreh), (ort, dreh));
        let gefaelle = w.gefaelle(b);
        gerodet += w.zu_roden(b).count();
        println!("Tal {saat}: {ort:?}, {dreh}, Höhe {gefaelle}");
        let alle: Vec<_> = w.dorf().map(|m| m.id).collect();
        let mut halb = false;
        for i in 0..100_000 {
            if i % 600 == 0 {
                for h in &mut w.haushalte {
                    h.stelle_not(0., 0.);
                }
                w.bilanz().unwrap();
            }
            w.schritt();
            if !w.lagerplatz() {
                break;
            }
            if !halb && w.burgbaustelle().unwrap().fortschritt() >= 0.45 {
                halb = true;
                assert!(w.zu_roden(w.burgbaustelle().unwrap()).next().is_none());
                assert!(!w.zelte().is_empty() && w.karren().is_some());
                stand("bau", &w);
                w = Welt::laden(&w.speichern()).unwrap();
                let b = w.burgbaustelle().unwrap();
                assert_eq!((b.ort, b.dreh), (ort, dreh));
            }
        }
        assert!(halb && !w.lagerplatz(), "{saat} {ort:?}: {:?}", w.burgstand());
        w.bilanz().unwrap();
        assert!(w.karren().is_none() && w.zelte().is_empty() && w.burgbaustelle().is_none());
        stand("fertig", &w);
        let mut w = Welt::laden(&w.speichern()).unwrap();
        let b = &w.bauten[0];
        let tor = b.tuer();
        assert_eq!((b.id, b.ort, b.dreh), (id, ort, dreh));
        assert!(w.gefaelle(b) < 0.1, "{saat}: Die Burg steht schief");
        assert!(w.zu_roden(b).next().is_none());
        assert_eq!(w.befehl(Befehl::Bau { art: Burg, ort: crate::land::BURG, dreh: 0. }), Err(Nein::Gesperrt));
        assert_eq!(w.befehl(Befehl::Abriss(id)), Err(Nein::Gesperrt));
        assert!(alle.iter().all(|&id| w.wer(id).is_some_and(|m| m.tot().is_none() && w.karte.suche(m.ort, tor).is_some())));
        assert!(w.karte.suche(tor, w.eingang()).is_some() && w.karte.suche(tor, crate::hof::PLATZ).is_some());
        let markt = w.stelle_hin(Marktplatz, crate::land::BURG, 0.12);
        w.karte_pruefen();
        assert!(w.karte.suche(tor, w.bau(markt).unwrap().tuer()).is_some());
        w.hauptweg_neu();
        assert!(w.hauptstrasse().iter().flatten().any(|&p| abstand(p, tor) < 2.5), "{saat}: Hauptstraße endet nicht am Tor");
        w.bilanz().unwrap();
    }
    assert!(gerodet >= 2);
}

#[test]
fn burgplatz_ausbau_mauer_und_ueberfall() {
    let mut w = mit_zelten(2);
    let (ort, dreh) = anderer_burgplatz(&w);
    w.befehl(crate::Befehl::Bau { art: Burg, ort, dreh }).unwrap();
    let id = w.burgbaustelle().unwrap().id;
    w.ebne(id, 1.);
    w.burg_steht(id);
    w.stuempfe_weg();
    w.karte_pruefen();
    let tor = w.bauten[0].tuer();
    let mut ausbau = w.clone();
    for _ in 0..4 {
        ausbau.familie_kommt(4);
    }
    assert_eq!(ausbau.burg_naechstes(), Some(Bergfried));
    ausbau.befehl(crate::Befehl::Burg).unwrap();
    let hof = ausbau.bauten.iter().find(|b| b.art == Bergfried).unwrap();
    assert_eq!((hof.an, hof.dreh), (Some(w.bauten[0].id), dreh));
    assert!(abstand(hof.ort, ort) < 34.);
    let ring = w.ring_vorschlag().unwrap();
    let zug = w.zug_hin(&ring, true, 1);
    assert!(zug.zu && zug.nein.is_none(), "{:?}", zug.nein);
    assert!(w.drinnen(tor) && !w.drinnen(w.eingang()));
    assert!(w.karte.suche(tor, w.eingang()).is_some());
    assert!(w.raeuberkarte().unwrap().suche(tor, w.eingang()).is_none());
    w.zeit = crate::TAG as f64 * 0.9;
    let start = w.versteck();
    w.ueberfall(start, 4);
    for _ in 0..3000 {
        w.schritt();
        if w.banden.is_empty() {
            break;
        }
    }
    assert!(w.meldungen.iter().any(|m| matches!(m.was, crate::welt::Was::Raeuber(4))));
    w.bilanz().unwrap();
}

#[test]
fn burgplatz_heimweg_im_grossen_tal() {
    use crate::welt::Stelle;
    let mut w = Welt::gross_gegruendet(1, &crate::gruendung::Aufbruch::vorschlag(1));
    w.sitze_beziehen(false);
    w.rang = crate::wunsch::Rang::Hofdorf;
    w.familie_kommt(4);
    w.familie_kommt(4);
    let id = w.bauten[0].id;
    let (ort, dreh) = anderer_burgplatz(&w);
    let nachbarn: Vec<_> = w.herrschaften.liste.iter().map(|h| (h.nr, h.dorf.bauten[0].ort)).collect();
    assert!(!nachbarn.is_empty());
    let alt = w.weg_zu(nachbarn[0].0).unwrap();
    w.herrschaften.wege = vec![alt; nachbarn.len()];
    w.befehl(crate::Befehl::Bau { art: Burg, ort, dreh }).unwrap();
    let platz = w.burgbaustelle().unwrap().id;
    w.ebne(platz, 1.);
    let leute: Vec<_> = w.dorf().take(3).map(|m| m.id).collect();
    let mut last = Default::default();
    w.hole(&mut last, Stelle::Bau(id), w.griff(&w.bauten[0], Stamm).0, Stamm, 1);
    w.bringe(&mut last, id, Stamm, 1);
    let mut heim = Default::default();
    let hier = w.wer(leute[1]).unwrap();
    w.heimwaerts(hier, &mut heim);
    w.ins_zelt(hier, &mut heim);
    for m in &mut w.leute {
        if m.id == leute[0] {
            m.neuer_plan(last.clone());
        }
        if m.id == leute[1] {
            m.neuer_plan(heim.clone());
        }
        if m.id == leute[2] {
            m.drin = Some(id);
        }
    }
    use crate::herrschaft::rotte::{Auftrag, Rotte, Truppenart};
    let wacht = Rotte { seite: crate::herrschaft::Seite::Wir, art: Truppenart::Wache, auftrag: Auftrag::Zurueck, sammelplatz: w.bauten[0].tuer(), ..Default::default() };
    w.herrschaften.rotten.push(wacht);
    let vorher = *w.bauten[0].lager();
    w.burg_steht(platz);
    w.karte_pruefen();
    let tor = w.bauten[0].tuer();
    let wacht = w.herrschaften.rotten.last().unwrap();
    assert_eq!((wacht.platz, wacht.sammelplatz), (tor, tor));
    for (i, n) in [(0, 2), (1, 1)] {
        assert_eq!(w.wer(leute[i]).unwrap().plan().iter().filter(|t| matches!(t, Tun::Geh(z) if *z == tor)).count(), n);
    }
    assert_eq!(w.wer(leute[2]).unwrap().ort, tor);
    assert!(Ware::ALLE.into_iter().all(|x| w.bauten[0].lager()[x] == vorher[x]));
    for (nr, burg) in nachbarn {
        assert_eq!(w.herrschaft(nr).unwrap().dorf.bauten[0].ort, burg);
        assert_eq!(w.weg_zu(nr).unwrap()[0], tor);
    }
    w.bilanz().unwrap();
}
