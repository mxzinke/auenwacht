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
