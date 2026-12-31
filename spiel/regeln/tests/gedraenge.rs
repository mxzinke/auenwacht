//! Loads, bushes and benches: what one carries takes room, a bush is walked round, and a free bench is sat on.
use regeln::leute::{Fuhre, Haltung, Tun, Wirkung};
use regeln::*;

/// A few grown-ups on the open green, everybody else gone.
fn wiese(n: usize) -> (Welt, Vec<u32>) {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let ids: Vec<u32> = w.leute.iter().filter(|m| m.tauglich()).map(|m| m.id).take(n).collect();
    w.leute.retain(|m| ids.contains(&m.id));
    for m in &mut w.leute {
        m.pfad_verwerfen();
        m.drin = None;
        m.fuhre = Fuhre::Hand;
        m.hergeben();
    }
    (w, ids)
}
fn winkel(a: f32, b: f32) -> f32 {
    ((a - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs()
}
#[test]
fn bretter_schwenken_nicht_und_treffen_niemanden() {
    let (mut w, ids) = wiese(5);
    for (k, m) in w.leute.iter_mut().enumerate() {
        if m.id == ids[0] {
            // The goal lies behind: with boards on the shoulder one turns round slowly.
            m.ort = [28., 16.];
            m.blick = std::f32::consts::FRAC_PI_2;
            m.aufnehmen(Ware::Bretter, 2);
            m.neuer_plan([Tun::Geh([18., 16.]), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        } else {
            m.ort = [21. + k as f32 * 1.1, 15.4 + 1.2 * (k % 2) as f32];
            m.neuer_plan([Tun::Tu(Haltung::Reden, 90., Wirkung::Nichts)].into());
        }
    }
    let mut vorher = std::f32::consts::FRAC_PI_2;
    let mut nah = f32::MAX;
    for _ in 0..300 {
        w.schritt();
        let m = w.wer(ids[0]).unwrap();
        assert!(winkel(m.blick, vorher) < 0.2, "{:.2} rad in einem Schritt", winkel(m.blick, vorher));
        vorher = m.blick;
        let (s, c) = m.blick.sin_cos();
        for n in w.leute.iter().filter(|n| n.id != ids[0]) {
            let (a, b) = (n.ort[0] - m.ort[0], n.ort[1] - m.ort[1]);
            let l = (a * s + b * c).clamp(-0.9, 1.);
            nah = nah.min(abstand(n.ort, [m.ort[0] + l * s - 0.18 * c, m.ort[1] + l * c + 0.18 * s]));
        }
    }
    assert!(abstand(w.wer(ids[0]).unwrap().ort, [18., 16.]) < 0.5, "kommt nicht an: {:?}", w.wer(ids[0]).unwrap().ort);
    assert!(nah > 0.2, "das Brett geht durch jemanden: {nah:.2} m");
}
/// Every seventh way past a bush, and that seven times over, each time from another one on. All together 3.0 to 3.1 % of the steps are in a bush, before and
/// after the last changes to the ways; a single one of the seven has 0.6 to 6.9 %. Hence one limit for all of them, half a point above the mean:
/// one way that runs differently does not reach it, a rule that sends people through the leaves does.
#[test]
fn durch_den_busch_geht_niemand() {
    let (mut w, ids) = wiese(1);
    w.schritt();
    let frei = |w: &Welt, p: Ort| w.karte_frei(p) && w.land.gebuesch().all(|b| abstand(b.0, p) > b.halb() + 0.5);
    let alle: Vec<(Ort, Ort)> = w
        .land
        .gebuesch()
        .filter(|b| b.halb() > 0.6)
        .flat_map(|b| [([b.0[0] - 4., b.0[1]], [b.0[0] + 4., b.0[1]]), ([b.0[0], b.0[1] - 4.], [b.0[0], b.0[1] + 4.])])
        .filter(|(a, b)| frei(&w, *a) && frei(&w, *b))
        .collect();
    let wege: Vec<(usize, (Ort, Ort))> = (0..7).flat_map(|ab| alle.iter().skip(ab).step_by(7).take(40).enumerate()).map(|(k, x)| (k, *x)).collect();
    assert!(wege.len() > 140, "nur {} Wege", wege.len());
    let morgen = w.clone();
    let (mut drin, mut schritte, mut zu_spaet) = (0, 0, 0);
    for (nr, (a, b)) in &wege {
        // Each round on the same morning, or it gets late and he goes home instead.
        if *nr == 0 {
            w = morgen.clone();
        }
        let m = w.leute.iter_mut().find(|m| m.id == ids[0]).unwrap();
        (m.ort, m.drin) = (*a, None);
        m.stau_vorbei();
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(*b), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        // One of these ways leads round a slope and takes 32 seconds.
        for k in 0..360 {
            w.schritt();
            let o = w.wer(ids[0]).unwrap().ort;
            schritte += 1;
            drin += w.land.gebuesch().any(|b| abstand(b.0, o) < b.halb() * 0.85) as u32;
            if abstand(o, *b) < 0.3 {
                break;
            }
            zu_spaet += (k == 359) as u32;
        }
    }
    assert!(zu_spaet == 0, "{zu_spaet} kommen nicht an");
    // Straight through it would be one step in five. Now and then the gap between two is narrower than it looks.
    println!("{drin} von {schritte} Schritten im Busch");
    assert!(drin * 1000 <= schritte * 35, "{drin} von {schritte} Schritten im Busch");
}
#[test]
fn mittags_ist_die_bank_besser_als_das_gras() {
    let (mut w, ids) = wiese(1);
    let id = w.stelle_hin(Art::Handwerkerhaus, [25., 22.], 0.42);
    let bank = w.hof(w.bau(id).unwrap()).into_iter().find(|s| s.was == hof::Zeug::Bank).unwrap().ort;
    w.schritt();
    // A dry noon.
    w.zeit = (0..8).map(|t| (t as f64 + 13.5 / 24.) * TAG as f64).find(|&t| w.himmel().nass(t) < 0.05).unwrap();
    let tag = w.tag() + 1;
    let m = &mut w.leute[0];
    // One of those who would sit down.
    m.id = if ids[0] % 4 == 0 { 9001 } else { ids[0] };
    m.arbeit = None;
    m.tagwerk = serde_json::from_value(serde_json::json!({ "tag": tag, "auf": true, "arbeit": true, "mittag": false, "pause": false, "abend": false })).unwrap();
    m.ort = [bank[0] + 1., bank[1] + 5.];
    m.plan_abbrechen();
    let mut gesessen = false;
    for _ in 0..400 {
        w.schritt();
        let m = &w.leute[0];
        if m.haltung == Haltung::Essen {
            assert!(abstand(m.ort, bank) < 0.8, "isst {:.1} m neben der Bank", abstand(m.ort, bank));
            assert!(m.auf_bank());
            gesessen = true;
        }
    }
    assert!(gesessen, "hat nicht gegessen");
}

#[test]
fn um_den_frischen_stumpf_herum() {
    let (mut w, _) = wiese(1);
    let ort = [23., 16.];
    let mut baum = Baum::neu(ort, 1, 0., 1.);
    baum.gefaellt = Some(2.);
    let r = baum.dicke();
    w.land.baeume.push(baum);
    w.nach_dem_laden();
    let m = &mut w.leute[0];
    m.ort = [21., 16.];
    m.blick = std::f32::consts::FRAC_PI_2;
    let ziel = [25., 16.];
    m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 15., Wirkung::Nichts)].into());
    for _ in 0..100 {
        w.schritt();
        let p = w.leute[0].ort;
        assert!(abstand(p, ort) > r + 0.23, "{p:?}");
        if abstand(p, ziel) < 0.1 {
            return;
        }
    }
    panic!("Am Stumpf stehen geblieben");
}
#[test]
fn das_paar_dreht_sich_mit_abstand_um_die_gemeinsame_mitte() {
    let (mut w, _) = wiese(2);
    let mitte = [25., 13.];
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.ort = [mitte[0] + (i as f32 - 0.5) * 0.85, mitte[1]];
        m.haltung = Haltung::Tanzen;
        m.neuer_plan([Tun::Tu(Haltung::Tanzen, 14., Wirkung::Nichts)].into());
    }
    let start = w.leute[0].ort;
    for _ in 0..18 {
        w.schritt();
        let [a, b] = [0, 1].map(|i| w.leute[i].ort);
        assert!((abstand(a, b) - 0.85).abs() < 0.01);
        assert!(abstand([0, 1].map(|i| (a[i] + b[i]) * 0.5), mitte) < 0.01);
    }
    assert!(abstand(w.leute[0].ort, start) > 0.45);
}
#[test]
fn beim_jubeln_bleibt_platz_fuer_die_arme() {
    let (mut w, _) = wiese(3);
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.ort = [23. + i as f32 * 0.78, 16.];
        m.haltung = Haltung::Jubeln;
        m.neuer_plan([Tun::Tu(Haltung::Jubeln, 4., Wirkung::Nichts)].into());
    }
    for _ in 0..10 {
        w.schritt();
    }
    assert!(w.leute.windows(2).all(|p| abstand(p[0].ort, p[1].ort) > 1.05));
}

#[test]
fn vor_dem_strecken_bleibt_platz_fuer_das_kind() {
    let (mut w, _) = wiese(3);
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.ort = [25. + (i as f32 - 1.) * 0.62, 13.];
        m.neuer_plan([Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts), Tun::Tu(Haltung::Strecken, 3., Wirkung::Nichts)].into());
    }
    w.leute[1].wer = Wer::Kind;
    for _ in 0..10 {
        w.schritt();
    }
    assert!(w.leute.windows(2).all(|p| abstand(p[0].ort, p[1].ort) > 0.92));
}

#[test]
fn erst_zum_weg_drehen_dann_losgehen() {
    let (mut w, _) = wiese(1);
    let m = &mut w.leute[0];
    m.ort = [25., 13.];
    m.blick = std::f32::consts::PI;
    m.neuer_plan([Tun::Geh([25., 16.]), Tun::Tu(Haltung::Stehen, 8., Wirkung::Nichts)].into());
    for _ in 0..25 {
        let o = w.leute[0].ort;
        w.schritt();
        let m = &w.leute[0];
        if abstand(m.ort, o) > 0.05 {
            assert_eq!(m.haltung, Haltung::Gehen);
            return;
        }
        assert_eq!(m.haltung, Haltung::Stehen);
    }
    panic!("Nie losgegangen")
}

#[test]
fn auch_der_letzte_laufschritt_braucht_platz() {
    let (mut w, _) = wiese(2);
    let z = [25., 13.];
    for m in &mut w.leute {
        m.ort = z;
        m.neuer_plan([Tun::Tu(Haltung::Stehen, 8., Wirkung::Nichts)].into());
    }
    let m = &mut w.leute[0];
    m.ort[1] -= 0.52;
    m.blick = 0.;
    let ziel = [25., 12.74];
    m.vorziehen(Tun::Renn(ziel));
    m.pfad_nehmen(vec![ziel]);
    w.schritt();
    assert!(abstand(w.leute[0].ort, z) >= 0.45);
}

#[test]
fn mit_schwung_die_zaunecke_umrunden() {
    let (mut w, _) = wiese(1);
    let id = w.stelle_hin(Art::Acker, [25., 13.], 0.);
    let b = w.bau_mut(id).unwrap();
    b.stelle_bau(1., None);
    w.nach_dem_laden();
    let z = w.zaeune().into_iter().find(|z| z.2[0] > 10. && z.1.cos().abs() > 0.99 && abstand(z.0, [25., 13.]) < 10.).unwrap();
    let m = &mut w.leute[0];
    m.ort = [z.0[0], z.0[1] + 0.43];
    let ziel = [z.0[0] + 0.19, z.0[1] + 0.24];
    m.blick = 2.36;
    m.neuer_plan([Tun::Renn(ziel), Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts)].into());
    m.pfad_nehmen(vec![ziel]);
    w.schritt();
    assert!(w.leute[0].ort[1] >= z.0[1] + z.2[1] * 0.5 + 0.23, "{:?} {z:?}", w.leute[0].ort);
}

#[test]
fn bei_der_flucht_einzeln_bis_an_die_tuer() {
    let (mut w, _) = wiese(3);
    let id = w.stelle_hin(Art::Wohnhaus, [25., 13.], 0.);
    let b = w.bau_mut(id).unwrap();
    b.stelle_bau(1., None);
    let t = b.tuer();
    for (i, m) in w.leute.iter_mut().enumerate() {
        let ziel = [t[0] + (i as f32 - 1.) * 1.1, t[1] + 1.];
        m.ort = [ziel[0], ziel[1] + 2.];
        m.blick = std::f32::consts::PI;
        m.neuer_plan([Tun::Renn(ziel), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Rein(id)), Tun::Tu(Haltung::Stehen, 60., Wirkung::Nichts)].into());
    }
    w.nach_dem_laden();
    let mut drin = 0;
    let mut zuletzt = -10;
    for k in 0..180 {
        w.schritt();
        let anzahl = w.leute.iter().filter(|m| m.drin == Some(id)).count();
        if anzahl > drin {
            assert!(w.leute.iter().filter(|m| m.drin == Some(id)).all(|m| abstand(m.ort, t) < 0.6));
            assert!(anzahl == drin + 1 && k - zuletzt >= 4);
            (drin, zuletzt) = (anzahl, k);
            if drin == 3 {
                return;
            }
        }
    }
    panic!("Nur {drin} drinnen");
}

#[test]
fn mit_der_sturmleiter_am_grenzpfahl_vorbei() {
    let (mut w, _) = wiese(1);
    let ort = [25., 13.];
    w.land.gebiete[0].marken.push(auszug::Marke { ort, steht: true });
    let m = &mut w.leute[0];
    m.rolle = regeln::leute::Rolle::Raeuber(1);
    m.ort = [25.55, 9.];
    m.blick = 0.;
    let ziel = [25.55, 17.];
    m.neuer_plan([Tun::Geh(ziel), Tun::Schau(ziel), Tun::Tu(Haltung::Heben, 3., Wirkung::Leiter(1))].into());
    m.pfad_nehmen(vec![ziel]);
    for _ in 0..110 {
        w.schritt();
        let m = &w.leute[0];
        let (s, c) = m.blick.sin_cos();
        let (x, z) = (m.ort[0] - ort[0], m.ort[1] - ort[1]);
        if (x * s + z * c).abs() < 2.25 {
            assert!((x * c - z * s - 0.35).abs() > 0.36, "{:?}", m.ort);
        }
        if abstand(m.ort, ziel) < 0.2 {
            return;
        }
    }
    panic!("Am Pfahl stehen geblieben");
}

#[test]
fn mit_dem_schild_am_lattenzaun_entlang() {
    let (mut w, _) = wiese(1);
    let id = w.stelle_hin(Art::Acker, [25., 13.], 0.);
    w.bau_mut(id).unwrap().stelle_bau(1., None);
    w.nach_dem_laden();
    let z = w.zaeune().into_iter().find(|z| z.2[0] > 10. && z.1.cos().abs() > 0.99 && abstand(z.0, [25., 13.]) < 10.).unwrap();
    let m = &mut w.leute[0];
    m.rolle = regeln::leute::Rolle::Raeuber(1);
    m.ort = [z.0[0] - 1., z.0[1] - 0.94];
    let ziel = [z.0[0] + 1.4, z.0[1] - 0.52];
    m.blick = 1.36;
    m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts)].into());
    m.pfad_nehmen(vec![ziel]);
    for _ in 0..30 {
        w.schritt();
        let p = w.leute[0].ort;
        assert!(p[1] <= z.0[1] - z.2[1] * 0.5 - 0.74, "{p:?} {z:?}");
        if p[0] > z.0[0] + 0.7 {
            return;
        }
    }
    panic!("Am Zaun stehen geblieben")
}

/// Where the way ends right at a fence, the room for the shield gives way, and nobody leaps aside.
#[test]
fn auch_mit_schild_bis_dicht_an_den_zaun() {
    let (mut w, _) = wiese(1);
    let id = w.stelle_hin(Art::Acker, [25., 13.], 0.);
    w.bau_mut(id).unwrap().stelle_bau(1., None);
    w.nach_dem_laden();
    let z = w.zaeune().into_iter().find(|z| z.2[0] > 10. && z.1.cos().abs() > 0.99 && abstand(z.0, [25., 13.]) < 10.).unwrap();
    let ziel = [z.0[0], z.0[1] - 0.55];
    for von in [[ziel[0] - 3., ziel[1] - 1.], [ziel[0] + 0.3, ziel[1] + 0.2]] {
        let m = &mut w.leute[0];
        m.rolle = regeln::leute::Rolle::Raeuber(1);
        m.ort = von;
        m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 20., Wirkung::Nichts)].into());
        m.pfad_nehmen(vec![ziel]);
        for _ in 0..80 {
            let alt = w.leute[0].ort;
            w.schritt();
            assert!(abstand(alt, w.leute[0].ort) < 0.3, "{alt:?} {:?}", w.leute[0].ort);
        }
        assert!(abstand(w.leute[0].ort, ziel) < 0.1, "{:?} {ziel:?}", w.leute[0].ort);
    }
}

#[test]
fn wer_vor_der_buehne_vorbeilaeuft_meidet_die_arme() {
    let (mut w, _) = wiese(2);
    let z = [25., 13.];
    let m = &mut w.leute[0];
    m.ort = [24., 13.47];
    m.blick = std::f32::consts::FRAC_PI_2;
    let ziel = [26., 13.47];
    m.neuer_plan([Tun::Renn(ziel), Tun::Tu(Haltung::Stehen, 6., Wirkung::Nichts)].into());
    m.pfad_nehmen(vec![ziel]);
    let m = &mut w.leute[1];
    m.ort = z;
    m.haltung = Haltung::Jubeln;
    m.neuer_plan([Tun::Tu(Haltung::Jubeln, 6., Wirkung::Nichts)].into());
    for _ in 0..50 {
        w.schritt();
        let d = abstand(w.leute[0].ort, w.leute[1].ort);
        assert!(d >= 1.05, "{d:.3}");
        if w.leute[0].ort[0] > 25.8 {
            return;
        }
    }
    panic!("Nicht vorbeigekommen");
}

#[test]
fn zum_jubeln_nicht_auf_den_nachbarn_zulaufen() {
    let (mut w, _) = wiese(2);
    let z = [25., 13.];
    let m = &mut w.leute[0];
    m.ort = [25., 11.6];
    m.blick = 0.;
    let ziel = [25., 12.8];
    m.neuer_plan([Tun::Geh(ziel), Tun::Schau([25., 16.]), Tun::Tu(Haltung::Jubeln, 6., Wirkung::Nichts)].into());
    m.pfad_nehmen(vec![ziel]);
    let m = &mut w.leute[1];
    m.ort = z;
    m.neuer_plan([Tun::Tu(Haltung::Stehen, 20., Wirkung::Nichts)].into());
    for _ in 0..50 {
        w.schritt();
        let d = abstand(w.leute[0].ort, w.leute[1].ort);
        assert!(d >= 1.05, "{d:.3}");
        if w.leute[0].haltung == Haltung::Jubeln {
            return;
        }
    }
    panic!("Er jubelt nicht");
}

#[test]
fn das_paar_tanzt_bis_zum_blick_zum_feuer() {
    let (mut w, _) = wiese(5);
    let musik = w.spielleute();
    w.leute.sort_by_key(|m| musik.contains(&Some(m.id)));
    w.feste(fest::Anlass::Wein);
    let f = w.feier.as_mut().unwrap();
    f.laeuft = true;
    f.bis = w.zeit + 200.;
    f.ort = [25., 13.];
    let id = f.id;
    f.dinge = vec![fest::Aufbau { was: fest::Festding::Grossfeuer, ort: [25., 19.], dreh: 0., da: true, geholt: 10, stand: 1., leiter: None, reigen: 0. }];
    for (i, m) in w.leute.iter_mut().take(2).enumerate() {
        m.ort = [25. + (i as f32 - 0.5) * 0.85, 13.];
        m.haltung = Haltung::Tanzen;
        m.neuer_plan([Tun::Tu(Haltung::Tanzen, 14., Wirkung::Nichts)].into());
    }
    let m = &mut w.leute[2];
    m.ort = [25., 15.5];
    m.haltung = Haltung::Zeigen;
    m.neuer_plan([Tun::Tu(Haltung::Zeigen, 0.1, Wirkung::Zuenden(id))].into());
    w.schritt();

    assert!(w.feier.as_ref().unwrap().feuer.is_some());
    w.schritt();
    for m in &w.leute[..2] {
        assert_eq!(m.haltung, Haltung::Tanzen, "{:?}", m.plan());
    }
    for _ in 0..34 {
        w.schritt();
    }
    assert!(w.leute[..2].iter().all(|m| m.haltung == Haltung::Staunen));
}

#[test]
fn ein_paar_beendet_den_letzten_takt_gemeinsam() {
    let (mut w, _) = wiese(2);
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.ort = [25. + (i as f32 - 0.5) * 0.85, 13.];
        m.haltung = Haltung::Tanzen;
        m.seit = 12. + i as f32;
        m.neuer_plan([Tun::Tu(Haltung::Tanzen, 14., Wirkung::Nichts)].into());
    }
    for _ in 0..70 {
        w.schritt();
        assert!(w.leute.iter().all(|m| m.haltung == Haltung::Tanzen && matches!(m.plan().front(), Some(Tun::Tu(Haltung::Tanzen, _, _)))));
    }
    for _ in 0..8 {
        w.schritt();
    }
    assert!(w.leute.iter().all(|m| m.haltung != Haltung::Tanzen));
}

#[test]
fn am_rand_des_tanzes_ist_auch_platz_zum_trinken() {
    let (mut w, _) = wiese(3);
    for (i, m) in w.leute.iter_mut().take(2).enumerate() {
        m.ort = [25. + (i as f32 - 0.5) * 0.85, 13.];
        m.haltung = Haltung::Tanzen;
        m.neuer_plan([Tun::Tu(Haltung::Tanzen, 20., Wirkung::Nichts)].into());
    }
    let m = &mut w.leute[2];
    let ziel = [25., 13.3];
    m.ort = [25., 11.6];
    m.blick = 0.;
    m.neuer_plan([Tun::Geh(ziel), Tun::Schau([25., 15.]), Tun::Tu(Haltung::Trinken, 7., Wirkung::Nichts)].into());
    m.pfad_nehmen(vec![ziel]);
    for _ in 0..40 {
        w.schritt();
        let m = &w.leute[2];
        assert!(w.leute[..2].iter().all(|n| abstand(n.ort, m.ort) > 0.8));
        if m.haltung == Haltung::Trinken {
            return;
        }
    }
    panic!("Immer noch auf Platzsuche");
}

#[test]
fn beim_anmarsch_hat_die_fackel_vor_der_brust_platz() {
    let (mut w, _) = wiese(2);
    for (i, m) in w.leute.iter_mut().enumerate() {
        m.rolle = regeln::leute::Rolle::Raeuber(1 + i as u32);
        m.ort = [25. + i as f32 * 0.18, 12.65 - i as f32 * 0.65];
        m.blick = 0.;
        m.tempo = 1.34;
        m.haltung = Haltung::Gehen;
        let ziel = [m.ort[0], 17.];
        m.neuer_plan([Tun::Geh(ziel)].into());
        m.pfad_nehmen(vec![ziel]);
    }
    for i in 0..20 {
        w.schritt();
        if i >= 8 {
            let d = abstand(w.leute[0].ort, w.leute[1].ort);
            assert!(d > 0.84, "{d:.3}");
        }
    }
    assert!(w.leute.iter().all(|m| m.ort[1] > 13.8));
}

#[test]
fn anstossen_reisst_niemanden_aus_dem_tanz() {
    let (mut w, ids) = wiese(3);
    for (i, m) in w.leute.iter_mut().take(2).enumerate() {
        m.ort = [25. + i as f32 * 0.85, 13.];
        m.haltung = Haltung::Tanzen;
        m.blick = std::f32::consts::FRAC_PI_2;
        m.neuer_plan([Tun::Tu(Haltung::Tanzen, 14., Wirkung::Nichts)].into());
    }
    let m = &mut w.leute[2];
    m.ort = [23.9, 13.];
    m.blick = std::f32::consts::FRAC_PI_2;
    m.haltung = Haltung::Stehen;
    m.neuer_plan([Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Prost(ids[0]))].into());
    for _ in 0..15 {
        w.schritt();
        assert!(w.leute[..2].iter().all(|m| matches!(m.plan().front(), Some(Tun::Tu(Haltung::Tanzen, _, _)))));
    }
}

#[test]
fn wer_eine_umarmung_erwartet_weicht_nicht_beim_winken_zurueck() {
    let (mut w, ids) = wiese(2);
    let z = [25., 13.];
    let m = &mut w.leute[0];
    m.ort = z;
    m.haltung = Haltung::Winken;
    m.neuer_plan([Tun::Tu(Haltung::Winken, 5., Wirkung::Nichts)].into());
    let m = &mut w.leute[1];
    let ziel = [25., 13.53];
    m.ort = [25., 14.15];
    m.blick = std::f32::consts::PI;
    m.neuer_plan([Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(ids[0]))].into());
    m.pfad_nehmen(vec![ziel]);
    for _ in 0..30 {
        w.schritt();
        assert!(abstand(w.leute[0].ort, z) < 0.01);
        if w.leute.iter().all(|m| m.haltung == Haltung::Umarmen) {
            return;
        }
    }
    panic!("Beide verpassen die Umarmung");
}
