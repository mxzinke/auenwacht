//! What the hunt with thrown orders has found (tests/hilfe/jagd.rs), each fault as small as it gets.
use regeln::{abbruch::BEDENKZEIT, leute::Tun, welt::Stelle, *};

fn lauf(w: &mut Welt, sekunden: f64) {
    let bis = w.zeit + sekunden;
    while w.zeit < bis {
        w.schritt();
    }
}
/// A free place for this near the square.
fn platz(w: &Welt, art: Art) -> Ort {
    let o = (0..900).map(|i| (14. + (i as f32).sqrt() * 1.5, i as f32 * 2.399)).map(|(r, a)| [r * a.sin(), r * a.cos()]);
    o.into_iter().find(|&o| w.pruefe(art, o, 0.).is_ok()).unwrap()
}
fn nennt(m: &Mensch, id: u32) -> bool {
    use leute::Wirkung::*;
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Abtragen(b) | Bauen(b) | Rein(b) | Gib(Stelle::Bau(b), ..) | Nimm(Stelle::Bau(b), ..)) if *b == id))
}

#[test]
fn ein_haus_das_weg_ist_nennt_niemand_mehr() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    w.zeit = 9. * 45.;
    let haus = w.stelle_hin(Art::Wohnhaus, platz(&w, Art::Wohnhaus), 0.);
    w.befehl(Befehl::Zuerst(haus)).unwrap();
    w.befehl(Befehl::Abriss(haus)).unwrap();
    let mut half = 0;
    while w.bau(haus).is_some() {
        half = half.max(w.leute.iter().filter(|m| nennt(m, haus)).count());
        assert!(w.zeit < 3. * TAG as f64, "it never comes down");
        w.schritt();
    }
    assert!(half > 1, "only {half} ever at work there");
    assert!(!w.leute.iter().any(|m| nennt(m, haus)));
    assert_eq!(w.zuerst, None);
    w.bilanz().unwrap();
}

#[test]
fn ein_anbau_bleibt_nicht_ohne_sein_haus() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    let hof = w.stelle_hin(Art::Bauernhof, platz(&w, Art::Bauernhof), 0.);
    let (ort, dreh) = w.anbauplaetze(Art::Acker)[0];
    let feld = w.stelle_hin(Art::Acker, ort, dreh);
    assert_eq!(w.bau(feld).unwrap().an, Some(hof));
    w.befehl(Befehl::Abriss(hof)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    assert!(w.bau(feld).unwrap().abriss);
    // Nothing new leans on what goes, and the field alone cannot be kept.
    assert!(!w.anbauplaetze(Art::Acker).iter().any(|p| w.pruefe(Art::Acker, p.0, p.1) == Ok(Some(hof))));
    assert!(w.pruefe(Art::Weide, ort, dreh) != Ok(Some(hof)));
    w.befehl(Befehl::Abriss(feld)).unwrap();
    assert!(!w.bau(feld).unwrap().abriss && !w.bau(hof).unwrap().abriss, "house and field stay together");
}

#[test]
fn nie_mehr_haende_als_plaetze() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    let turm = w.stelle_hin(Art::Wachturm, [21., 21.], 0.);
    let voll = Art::Wachturm.plan().haende as usize;
    let leute: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect();
    let setze = |w: &mut Welt, m: u32| w.befehl(Befehl::Umsetzen { mensch: m, bau: Some(turm) });
    assert!(leute.len() > voll);
    for &m in &leute[..voll] {
        setze(&mut w, m).unwrap();
    }
    w.befehl(Befehl::Abriss(turm)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    for &m in &leute[voll..] {
        setze(&mut w, m).unwrap_err();
    }
    w.befehl(Befehl::Abriss(turm)).unwrap();
    assert_eq!(w.haende(turm), voll);
}

#[test]
fn spielende_bleiben_vor_dem_haus_und_am_ufer() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    lauf(&mut w, 1.);
    let ufer = (0..4000).map(|i| ((i as f32).sqrt() * 1.6, i as f32 * 2.399)).map(|(r, a)| [r * a.sin(), r * a.cos()]);
    let see = ufer.into_iter().find(|&o| w.land.nass(o) && (0..12).any(|k| w.karte_frei([o[0] + 5. * (k as f32 * 0.52).sin(), o[1] + 5. * (k as f32 * 0.52).cos()]))).unwrap();
    for ziel in [w.bau(haus).unwrap().ort, see] {
        let i = w.leute.iter().position(|m| m.id != 0 && m.tauglich()).unwrap();
        let hier = w.leute[i].ort;
        w.leute[i].drin = None;
        w.leute[i].pfad.clear();
        w.leute[i].plan = [Tun::Geh(ziel), Tun::Renn(hier), Tun::Tu(Haltung::Spielen, 2., leute::Wirkung::Nichts)].into();
        let mut nah = f32::MAX;
        for _ in 0..3000 {
            w.schritt();
            let m = &w.leute[i];
            nah = nah.min(abstand(m.ort, ziel));
            assert!(!w.bau(haus).unwrap().drin(m.ort, -0.6), "through the house at {:?}", m.ort);
            // A field at the bank may have a wet edge.
            assert!(w.land.y(m.ort) > -0.15, "in the lake at {:?}", m.ort);
            if !matches!(m.plan.front(), Some(Tun::Geh(_))) {
                break;
            }
        }
        assert!(nah < 9., "never got near, {nah} m");
    }
}

#[test]
fn ein_steg_wird_vom_ufer_aus_gebaut() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    w.zeit = 6. * 45.;
    let (ort, dreh) = (0..4000)
        .map(|i| ((i as f32).sqrt() * 1.2, i as f32 * 2.399))
        .find_map(|(r, a)| {
            let o = [r * a.sin(), r * a.cos()];
            w.pruefe(Art::Uferhaus, o, 0.).is_ok().then_some((o, 0.))
        })
        .unwrap();
    w.stelle_hin(Art::Uferhaus, ort, dreh);
    let (ort, dreh) = w.anbauplaetze(Art::Fischer)[0];
    w.befehl(Befehl::Bau { art: Art::Fischer, ort, dreh }).unwrap();
    let steg = w.bauten.last().unwrap().id;
    let mut da = 0;
    while !w.bau(steg).unwrap().fertig() {
        assert!(w.zeit < 3. * TAG as f64, "never finished");
        w.schritt();
        for m in w.leute.iter().filter(|m| matches!(m.plan.front(), Some(Tun::Tu(_, _, leute::Wirkung::Bauen(b))) if *b == steg)) {
            da += 1;
            assert!(!w.land.nass(m.ort), "hammers in the lake at {:?}", m.ort);
        }
    }
    assert!(da > 0);
}

#[test]
fn niemand_geht_durch_die_neue_mauer() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    lauf(&mut w, 1.);
    // Twelve metres of free ground, a way across, and a piece of wall in the middle of it.
    let (a, b, m) = (0..4000)
        .map(|i| (18. + (i as f32).sqrt(), i as f32 * 2.399))
        .map(|(r, v)| [r * v.sin(), r * v.cos()])
        .map(|[x, y]| ([x, y - 6.], [x, y + 6.], [x, y]))
        .find(|&(a, _, _)| (0..=24).all(|k| (-8..=8).all(|q| w.karte_frei([a[0] + q as f32 * 0.5, a[1] + k as f32 * 0.5]))))
        .unwrap();
    let i = w.leute.iter().position(|m| m.id != 0 && m.tauglich()).unwrap();
    (w.leute[i].drin, w.leute[i].ort) = (None, a);
    w.leute[i].pfad.clear();
    w.leute[i].plan = [Tun::Geh(b), Tun::Tu(Haltung::Stehen, 2., leute::Wirkung::Nichts)].into();
    lauf(&mut w, 1.);
    assert!(!w.leute[i].pfad.is_empty());
    let wand = w.stelle_hin(Art::Mauer, m, 0.);
    for _ in 0..600 {
        w.schritt();
        let p = w.leute[i].ort;
        assert!(!w.bau(wand).unwrap().drin(p, -0.1), "through the wall at {p:?}");
        if !matches!(w.leute[i].plan.front(), Some(Tun::Geh(_))) {
            break;
        }
    }
    assert!(abstand(w.leute[i].ort, b) < 1.5, "never arrived");
}
