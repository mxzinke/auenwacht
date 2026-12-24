use regeln::{
    leute::{Tun, Wirkung},
    *,
};

#[test]
fn drei_betriebe_und_dann_nur_ducken() {
    for saat in 0..24 {
        let mut w = Welt::neu(saat);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(7);
        let z = [19., 18.];
        for i in 0..7 {
            let id = w.stelle_hin(Art::Backstube, [24. + i as f32 * 8., 36.], 0.);
            let m = &mut w.leute[i];
            m.arbeit = Some(id);
            m.fest = true;
            m.ort = [z[0] + i as f32 - 3., z[1] + 1.];
            m.plan = [Tun::Tu(Haltung::Kneten, 120., Wirkung::Rezept(id))].into();
            m.seit = 18.;
            m.haltung = Haltung::Kneten;
        }
        w.ueberfall(z, 1);
        w.leute[7].ort = z;
        w.leute[7].plan.push_back(Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts));
        for _ in 0..10 {
            w.schritt();
        }
        assert_eq!(w.banden[0].gestoert.len(), 3);
        assert!(w.leute[3..7].iter().all(|m| matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))))));
        w = Welt::laden(&w.speichern()).unwrap();
        w.leute[7].ort = [z[0], z[1] + 6.];
        w.schritt();
        for m in &w.leute[3..7] {
            assert_eq!(m.haltung, Haltung::Kneten);
            assert!(m.seit > 18.);
        }
        w.leute[7].fort = true;
        for _ in 0..1100 {
            w.schritt();
        }
        assert!(w.banden.is_empty());
        assert!(w.leute.iter().all(|m| m.haltung != Haltung::Rennen && !matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))))));
        w.bilanz().unwrap();
    }
}

#[test]
fn drei_tuerme_zwoelf_wachen() {
    let mut w = Welt::neu(1);
    let mut leute = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect::<Vec<_>>().into_iter();
    for x in [-25., 0., 25.] {
        let id = w.stelle_hin(Art::Wachturm, [x, 25.], 0.);
        for _ in 0..4 {
            w.befehl(Befehl::Umsetzen { mensch: leute.next().unwrap(), bau: Some(id) }).unwrap();
        }
    }
    assert_eq!(w.dorf().filter(|m| w.ist_wache(m)).count(), 12);
    assert_eq!(w.dorf().filter(|m| w.schuetze(m)).count(), 6);
}

#[test]
fn wechselschlag_im_richtigen_bild() {
    use regeln::kampf::{TREFFER, schlagzeit};
    let mut treffer = 0;
    for saat in 1..=12 {
        let mut w = Welt::neu(saat);
        let id = w.stelle_hin(Art::Wachturm, [25., 12.], 0.);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(1);
        w.leute[0].arbeit = Some(id);
        w.leute[0].ort = [22., 18.];
        w.leute[0].plan.push_back(Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts));
        w.ueberfall([22., 18.5], 1);
        w.leute[1].plan.push_back(Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts));
        let mut leben = [1.; 2];
        for _ in 0..800 {
            w.schritt();
            let (a, b) = (&w.leute[0], &w.leute[1]);
            if a.tot.is_some() || b.tot.is_some() {
                w.schritt();
                assert!(w.leute[..2].iter().all(|m| m.gegner.is_none()));
                break;
            }
            if let Some(i) = w.leute[..2].iter().position(|m| m.haltung == Haltung::Schlag) {
                let (x, y) = (&w.leute[i], &w.leute[1 - i]);
                assert!(matches!(y.haltung, Haltung::Getroffen | Haltung::Abwehr));
                assert_eq!(x.stich, y.stich);
                assert_eq!(x.stich, i == 0 || x.id % 3 == 2);
                assert_eq!(x.seit, y.seit);
                assert!((abstand(x.ort, y.ort) - 1.35).abs() < 0.011);
                if y.leben < leben[1 - i] {
                    treffer += 1;
                    assert_eq!(x.seit, TREFFER);
                    for tempo in [1., 1.5, 2.] {
                        let dt = tempo / 60.;
                        assert!(schlagzeit(TREFFER - SCHRITT, 1. - dt / SCHRITT, 0.55) < 0.55);
                        assert_eq!(schlagzeit(TREFFER, 0., 0.55), 0.55);
                    }
                }
            }
            leben = [a.leben, b.leben];
        }
        w.bilanz().unwrap();
    }
    assert!(treffer >= 20);
}

#[test]
fn pfeil_und_schaden_im_selben_schritt() {
    use regeln::kampf::LOSLASSEN;
    let mut treffer = 0;
    for saat in 1..=12 {
        let mut w = Welt::neu(saat);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(1);
        w.ueberfall([23., 20.], 1);
        let ziel = w.leute[1].id;
        w.leute[1].ort = [23., 20.];
        w.leute[1].plan = [Tun::Tu(Haltung::Stehen, 100., Wirkung::Nichts)].into();
        w.leute[0].ort = [16., 20.];
        w.leute[0].arbeit = Some(w.stelle_hin(Art::Wachturm, [25., 12.], 0.));
        w.leute[0].plan = [Tun::Tu(Haltung::Schuss, LOSLASSEN, Wirkung::Pfeil(ziel)), Tun::Tu(Haltung::Schuss, 0.85, Wirkung::Nichts)].into();
        for _ in 0..22 {
            w.schritt();
            let Some(p) = w.pfeile.first() else { continue };
            if p.seit < p.flug {
                assert_eq!(w.leute[1].leben, 1.);
            } else if p.sitzt {
                assert_eq!(p.seit, p.flug);
                assert!(w.leute[1].leben < 1.);
                assert_eq!(w.leute[1].haltung, Haltung::Getroffen);
                assert!((w.leute[1].blick + std::f32::consts::FRAC_PI_2).abs() < 0.01);
                treffer += 1;
                break;
            }
        }
        w.bilanz().unwrap();
    }
    assert!(treffer > 0);
}
