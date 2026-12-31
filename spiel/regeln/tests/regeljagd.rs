//! What the hunt with thrown orders has found (tests/hilfe/jagd.rs), each fault as small as it gets.
use regeln::{
    abbruch::BEDENKZEIT,
    leute::{self, Haltung, Rolle, Tun},
    welt::Stelle,
    *,
};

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
    m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Abtragen(b) | Bauen(b) | Rein(b) | Gib(Stelle::Bau(b), ..) | Nimm(Stelle::Bau(b), ..)) if *b == id))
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
    assert!(w.bau(feld).unwrap().abriss());
    // Nothing new leans on what goes, and the field alone cannot be kept.
    assert!(!w.anbauplaetze(Art::Acker).iter().any(|p| w.pruefe(Art::Acker, p.0, p.1) == Ok(Some(hof))));
    assert!(w.pruefe(Art::Weide, ort, dreh) != Ok(Some(hof)));
    w.befehl(Befehl::Abriss(feld)).unwrap();
    assert!(!w.bau(feld).unwrap().abriss() && !w.bau(hof).unwrap().abriss(), "house and field stay together");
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
        w.leute[i].pfad_verwerfen();
        w.leute[i].neuer_plan([Tun::Geh(ziel), Tun::Renn(hier), Tun::Tu(Haltung::Spielen, 2., leute::Wirkung::Nichts)].into());
        let mut nah = f32::MAX;
        for _ in 0..3000 {
            w.schritt();
            let m = &w.leute[i];
            nah = nah.min(abstand(m.ort, ziel));
            assert!(!w.bau(haus).unwrap().drin(m.ort, -0.6), "through the house at {:?}", m.ort);
            // A field at the bank may have a wet edge.
            assert!(w.land.y(m.ort) > -0.15, "in the lake at {:?}", m.ort);
            if !matches!(m.plan().front(), Some(Tun::Geh(_))) {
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
        for m in w.leute.iter().filter(|m| matches!(m.plan().front(), Some(Tun::Tu(_, _, leute::Wirkung::Bauen(b))) if *b == steg)) {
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
    w.leute[i].pfad_verwerfen();
    w.leute[i].neuer_plan([Tun::Geh(b), Tun::Tu(Haltung::Stehen, 2., leute::Wirkung::Nichts)].into());
    lauf(&mut w, 1.);
    assert!(!w.leute[i].pfad().is_empty());
    let wand = w.stelle_hin(Art::Mauer, m, 0.);
    for _ in 0..600 {
        w.schritt();
        let p = w.leute[i].ort;
        assert!(!w.bau(wand).unwrap().drin(p, -0.1), "through the wall at {p:?}");
        if !matches!(w.leute[i].plan().front(), Some(Tun::Geh(_))) {
            break;
        }
    }
    assert!(abstand(w.leute[i].ort, b) < 1.5, "never arrived");
}

#[test]
fn auf_geebnetem_grund_geht_es_nach_dem_laden_gleich_weiter() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    w.zeit = 9. * 45.;
    lauf(&mut w, 1.);
    // The steepest ground a square may stand on.
    let steil = |w: &Welt, o: Ort| {
        let y = [[-9., -9.], [9., -9.], [-9., 9.], [9., 9.]].map(|d: Ort| w.land.y([o[0] + d[0], o[1] + d[1]]));
        y.iter().fold(f32::MIN, |a, &b| a.max(b)) - y.iter().fold(f32::MAX, |a, &b| a.min(b))
    };
    let ort = (0..2000)
        .map(|i| (14. + (i as f32).sqrt() * 1.5, i as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), r * a.cos()])
        .filter(|&o| w.bauten.iter().all(|b| abstand(b.ort, o) > 32.) && steil(&w, o) < 5.)
        .filter(|&o| (-6..=6).all(|i| (-6..=6).all(|k| w.karte_frei([o[0] + 2. * i as f32, o[1] + 2. * k as f32]))))
        .max_by(|a, b| steil(&w, *a).total_cmp(&steil(&w, *b)))
        .unwrap();
    w.stelle_hin(Art::Marktplatz, ort, 0.);
    // Everybody crosses it.
    for i in 0..w.leute.len() {
        let v = i as f32;
        w.leute[i].drin = None;
        w.leute[i].pfad_verwerfen();
        w.leute[i].ort = [ort[0] - 8. + v, ort[1] - 10.];
        w.leute[i].neuer_plan([Tun::Geh([ort[0] - 8. + v, ort[1] - 9.]), Tun::Geh([ort[0] - 8. + v, ort[1] + 9.])].into());
    }
    lauf(&mut w, 1.);
    let mut v = Welt::laden(&w.speichern()).unwrap();
    for _ in 0..900 {
        w.schritt();
        v.schritt();
        for (a, b) in w.leute.iter().zip(&v.leute) {
            assert_eq!((a.ort, a.haltung), (b.ort, b.haltung), "{}", a.name);
        }
    }
}

/// A crowd in the narrow place beside a wall: everybody gets past, nobody through it.
#[test]
fn im_gedraenge_geht_niemand_durch_die_wand() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    lauf(&mut w, 1.);
    let m = (0..4000)
        .map(|i| (18. + (i as f32).sqrt(), i as f32 * 2.399))
        .map(|(r, v)| [r * v.sin(), r * v.cos()])
        .find(|&[x, y]| (-14..=14).all(|k| (-14..=14).all(|q| w.karte_frei([x + q as f32 * 0.5, y + k as f32 * 0.5]))))
        .unwrap();
    let mauern: Vec<u32> = [-5., 0., 5.].map(|x| w.stelle_hin(Art::Mauer, [m[0] + x, m[1]], 0.)).to_vec();
    w.nach_dem_laden();
    let ids: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0 && w.leute[i].wer != Wer::Kind).take(16).collect();
    // Half of them this way, half that way, all round the same end of the wall.
    for (k, &i) in ids.iter().enumerate() {
        let s = if k % 2 == 0 { 1. } else { -1. };
        let x = |k: usize| m[0] + 2. + (k / 2 % 4) as f32;
        let y = |s: f32| m[1] + s * (1.6 + (k / 8) as f32);
        let p = &mut w.leute[i];
        (p.drin, p.ort) = (None, [x(k), y(s)]);
        p.pfad_verwerfen();
        p.neuer_plan([Tun::Geh([x(k + 2), y(-s)]), Tun::Geh([x(k), y(s)]), Tun::Geh([x(k + 4), y(-s)]), Tun::Tu(Haltung::Stehen, 500., leute::Wirkung::Nichts)].into());
    }
    for _ in 0..1500 {
        w.schritt();
        for &i in &ids {
            let p = &w.leute[i];
            assert!(p.drin.is_some() || !mauern.iter().any(|&b| w.bau(b).unwrap().drin(p.ort, -0.25)), "{} through the wall at {:?}", p.name, p.ort);
        }
    }
    let da = ids.iter().filter(|&&i| w.leute[i].plan().len() == 1).count();
    assert!(da > ids.len() / 2, "only {da} of {} got past", ids.len());
}

/// The crowd has squeezed one over the corner of a house: along the wall one gets out again, not through the parlour.
/// How long that takes hangs on who gives way first, so it is counted over many valleys, sides and depths: 18 steps on the average, 40 without the pull into the open.
#[test]
fn wer_an_die_hauswand_gedrueckt_wird_kommt_wieder_heraus() {
    let faelle: Vec<(u64, usize, f32)> = (1..=6).flat_map(|s| (0..8).flat_map(move |d| [0.7, 1.1, 1.5].map(|t| (s, d, t)))).collect();
    let mut tief: Vec<(u32, (u64, usize, f32))> = faelle.iter().map(|&f| (im_haus(f), f)).collect();
    tief.sort_by_key(|t| std::cmp::Reverse(t.0));
    let mittel = tief.iter().map(|t| t.0).sum::<u32>() as f32 / tief.len() as f32;
    assert!(mittel < 26., "{mittel:.1} of 80 steps inside the house, the worst: {:?}", &tief[..6]);
}
fn im_haus((saat, seite, hinein): (u64, usize, f32)) -> u32 {
    let mut w = Welt::neu(saat);
    (w.ohne_vorfaelle, w.offen) = (true, 10);
    let o = platz(&w, Art::Wohnhaus);
    let haus = w.stelle_hin(Art::Wohnhaus, o, seite as f32 * 0.785);
    lauf(&mut w, 1.);
    let b = w.bau(haus).unwrap().clone();
    // Along the side of the house, one of them a good step inside, the others beside and before him.
    let x = b.mass()[0] / 2.;
    let ids: Vec<u32> = w.dorf().filter(|m| m.wer != leute::Wer::Kind).map(|m| m.id).take(4).collect();
    let ziel = b.welt([x + 1.6, 9.]);
    for (k, &id) in ids.iter().enumerate() {
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        (m.drin, m.hoch) = (None, 0.);
        m.hergeben();
        m.ort = b.welt([[x - hinein, -3.], [x - 0.3, -3.2], [x - 0.3, -2.2], [x - 0.3, -1.2]][k]);
        m.neuer_plan([Tun::Geh(ziel)].into());
        m.pfad_nehmen(vec![ziel]);
        m.stelle_stau(m.stau(), 20.);
    }
    (0..80)
        .filter(|_| {
            w.schritt();
            w.bau(haus).unwrap().drin(w.wer(ids[0]).unwrap().ort, -0.15)
        })
        .count() as u32
}

#[test]
fn was_an_einem_verschwundenen_haus_lehnt_laesst_sich_nicht_behalten() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    let hof = w.stelle_hin(Art::Bauernhof, platz(&w, Art::Bauernhof), 0.);
    let (ort, dreh) = w.anbauplaetze(Art::Acker)[0];
    let feld = w.stelle_hin(Art::Acker, ort, dreh);
    w.befehl(Befehl::Abriss(hof)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    // The house is down first, on the field there is still something to clear.
    let b = w.bau_mut(hof).unwrap();
    b.stelle_bau(0., Some(Vorrat::default()));
    lauf(&mut w, 2.);
    assert!(w.bau(hof).is_none());
    w.befehl(Befehl::Abriss(feld)).unwrap_err();
    assert!(w.bau(feld).unwrap().abriss());
}

/// Close to walls the way is short and full of corners: whoever sets out there arrives.
#[test]
fn am_brunnen_kommt_jeder_an() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    lauf(&mut w, 1.);
    let i = haende(&w);
    // Nobody else at the well to take the place.
    for (k, m) in w.leute.iter_mut().enumerate().filter(|(k, m)| *k != i && m.id != 0) {
        (m.drin, m.ort) = (None, [30. + k as f32, 30.]);
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Tu(Haltung::Stehen, 5000., leute::Wirkung::Nichts)].into());
    }
    let um = |r: f32, k: usize| [hof::PLATZ[0] + r * (k as f32 * 0.785).sin(), hof::PLATZ[1] + r * (k as f32 * 0.785).cos()];
    for k in 0..8 {
        for n in 0..8 {
            let m = &mut w.leute[i];
            (m.drin, m.ort, m.blick) = (None, um(2.5 + 0.1 * n as f32, n), n as f32);
            m.hergeben();
            m.pfad_verwerfen();
            m.neuer_plan([Tun::Geh(um(1.53, k)), Tun::Tu(Haltung::Schoepfen, 500., leute::Wirkung::Nichts)].into());
            let da = (0..120).any(|_| {
                w.schritt();
                abstand(w.leute[i].ort, um(1.53, k)) < 0.05
            });
            assert!(da, "from {n} to {k} stands at {:?}", w.leute[i].ort);
        }
    }
}

/// A robber falls beside a wall, his purse behind it: by day somebody still picks it up.
#[test]
fn kein_beutel_bleibt_unter_der_mauer() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 7. * 45.;
    lauf(&mut w, 1.);
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    let b = w.bau(haus).unwrap();
    let ort = b.welt([0., b.mass()[1] / 2. - 0.6]);
    w.beutel.push(truppe::Beutel { id: 1_000_000, ort, taler: 4 });
    let vorher = w.taler;
    lauf(&mut w, 0.4 * TAG as f64);
    assert!(w.beutel.is_empty());
    assert!(w.taler >= vorher + 4);
}

/// Somebody wanted to go where a wall is, stood on the nearest free spot already and marked time there for ever.
#[test]
fn wer_schon_da_ist_tritt_nicht_auf_der_stelle() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 9. * 45.;
    lauf(&mut w, 1.);
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    let ziel = w.bau(haus).unwrap().welt([0., 1.]);
    let i = w.leute.iter().position(|m| m.id != 0 && m.tauglich()).unwrap();
    let geht = |w: &mut Welt| {
        let m = &mut w.leute[i];
        m.drin = None;
        m.hergeben();
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(ziel)].into());
    };
    w.leute[i].ort = w.bau(haus).unwrap().welt([0., 9.]);
    geht(&mut w);
    lauf(&mut w, 0.2);
    while matches!(w.leute[i].plan().front(), Some(Tun::Geh(z)) if *z == ziel) {
        w.schritt();
    }
    geht(&mut w);
    w.schritt();
    assert_eq!(w.leute[i].haltung, Haltung::Stehen);
    assert!(!w.leute[i].plan().is_empty());
}

/// A maypole went up behind the counter: the seller could no longer get to the stall, never packed it up and did nothing else.
#[test]
fn ein_zugestellter_stand_wird_trotzdem_abgebaut() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.zeit = 16.6 * 45.;
    lauf(&mut w, 1.);
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    let b = w.bau(haus).unwrap();
    let (platz, blick) = (b.welt([0., b.mass()[1] / 2. - 0.9]), b.welt([0., 9.]));
    let i = w.leute.iter().position(|m| m.id != 0 && m.tauglich()).unwrap();
    w.staende.push(markt::Stand { ware: Ware::Brot, platz, blick, wer: Some(w.leute[i].id), da: true, ab: 0. });
    lauf(&mut w, 3. * 45.);
    assert!(!w.staende.iter().any(|s| s.da), "{:?} {:?}", w.leute[i].ort, w.leute[i].plan());
}

fn haende(w: &Welt) -> usize {
    w.leute.iter().position(|m| m.id != 0 && m.tauglich()).unwrap()
}
fn morgens(stunde: f64) -> Welt {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = 10;
    w.zeit = stunde * 45.;
    lauf(&mut w, 1.);
    w
}
fn liegt(w: &mut Welt, ort: Ort, ware: Ware, menge: u16) -> u32 {
    let id = 2_000_000 + w.dinge.len() as u32;
    w.buch.rein[ware as usize] += menge as i64;
    w.dinge.push(Ding { hoch: 0., holz: 0, id, ort, dreh: 0., ware, menge, seit: w.zeit, verplant: 0 });
    id
}

#[test]
fn wessen_baum_weg_ist_der_geht_nicht_mehr_hin() {
    let mut w = morgens(9.);
    let ort = platz(&w, Art::Wohnhaus);
    w.stelle_hin(Art::Wohnhaus, ort, 0.);
    let mut baum = w.land.baeume[0].clone();
    baum.ort = ort;
    w.land.baeume.push(baum);
    let i = haende(&w);
    w.leute[i].neuer_plan([Tun::Geh(ort), Tun::Tu(Haltung::Faellen, 9., leute::Wirkung::Baum(w.land.baeume.len() as u32 - 1))].into());
    let w = Welt::laden(&w.speichern()).unwrap();
    assert!(!w.leute[i].plan().iter().any(|t| matches!(t, Tun::Tu(_, _, leute::Wirkung::Baum(k)) if *k as usize >= w.land.baeume.len())), "{:?}", w.leute[i].plan());
}

/// Saved between the order and the next step: loaded, everybody goes round the new house just the same.
#[test]
fn gespeichert_vor_dem_naechsten_schritt_geht_es_genauso_weiter() {
    let mut w = morgens(9.);
    let ort = platz(&w, Art::Wohnhaus);
    let i = haende(&w);
    (w.leute[i].drin, w.leute[i].ort) = (None, [ort[0] - 9., ort[1]]);
    w.leute[i].pfad_verwerfen();
    w.leute[i].neuer_plan([Tun::Geh([ort[0] + 9., ort[1]])].into());
    lauf(&mut w, 0.5);
    w.stelle_hin(Art::Wohnhaus, ort, 0.);
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    w.schritt();
    neu.schritt();
    assert_eq!(w.leute[i].pfad(), neu.leute[i].pfad());
}

/// Two logs at the rim of the valley, and all day long something lies nearer: after some days somebody goes for them all the same.
#[test]
fn was_lange_liegt_wird_auch_von_weit_her_geholt() {
    let mut w = morgens(8. * 24. + 7.);
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().ort;
    let frei = |w: &Welt, r: f32, k: usize| {
        let v = k as f32 * 2.399;
        let o = [lager[0] + r * v.sin(), lager[1] + r * v.cos()];
        w.karte_frei(o).then_some(o)
    };
    for k in 0..150 {
        if let Some(o) = frei(&w, 8. + (k % 40) as f32 * 0.4, k) {
            liegt(&mut w, o, Ware::Stein, 1);
        }
    }
    let fern = (0..60).find_map(|k| frei(&w, 75., k)).unwrap();
    let id = liegt(&mut w, fern, Ware::Brennholz, 2);
    w.dinge.last_mut().unwrap().seit -= 7. * TAG as f64;
    while w.dinge.iter().any(|d| d.id == id) && w.stunde() < 19. {
        w.schritt();
    }
    assert!(w.dinge.iter().filter(|d| d.ware == Ware::Stein).count() > 5, "the near ones are all gone, that proves nothing");
    assert!(!w.dinge.iter().any(|d| d.id == id), "nobody goes that far");
    w.bilanz().unwrap();
}

/// The stack beside the woodcutter is full and a trunk lies before it: nobody can put it anywhere, and for that everything else lay about for days.
#[test]
fn ein_stamm_ohne_platz_haelt_nichts_anderes_auf() {
    let mut w = morgens(8. * 24. + 7.);
    w.ohne_vorfaelle = true;
    let i = haende(&w);
    let hier = w.leute[i].ort;
    let frei = |w: &Welt, r: f32| (0..40).map(|k| k as f32 * 2.399).map(|v| [hier[0] + r * v.sin(), hier[1] + r * v.cos()]).find(|&o| w.karte_frei(o)).unwrap();
    // No store takes as many as lie there, and every one of them is near.
    for b in w.bauten.iter_mut().filter(|b| b.fertig() && b.art == Art::Holzfaeller) {
        let n = b.frei();
        b.einlagern(Ware::Stamm, n);
        w.buch.rein[Ware::Stamm as usize] += n as i64;
    }
    for k in 0..8 {
        let o = frei(&w, 3. + k as f32);
        liegt(&mut w, o, Ware::Stamm, 1);
    }
    let o = frei(&w, 20.);
    let id = liegt(&mut w, o, Ware::Kohl, 2);
    while w.dinge.iter().any(|d| d.id == id) && w.stunde() < 19. {
        w.schritt();
    }
    assert!(!w.dinge.iter().any(|d| d.id == id), "keiner holt den Kohl");
    w.bilanz().unwrap();
}
#[test]
fn was_unter_einem_neuen_haus_liegt_wird_vom_rand_geholt() {
    let mut w = morgens(7.);
    let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.3);
    let ort = w.bau(haus).unwrap().welt([0.5, 1.]);
    let id = liegt(&mut w, ort, Ware::Kohl, 4);
    let mut drin = 0;
    while w.dinge.iter().any(|d| d.id == id) && w.stunde() < 20. {
        w.schritt();
        drin += w.leute.iter().filter(|m| m.drin.is_none() && m.hoch <= 0. && w.bau(haus).unwrap().drin(m.ort, -1.)).count();
    }
    assert!(!w.dinge.iter().any(|d| d.id == id), "nobody fetches it");
    assert_eq!(drin, 0);
}

#[test]
fn niemand_legt_etwas_ins_wasser() {
    let mut w = morgens(9.);
    let i = haende(&w);
    let nass = (0..9000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, r)| [r * a.sin(), r * a.cos()]).find(|&o| w.land.nass(o)).unwrap();
    w.buch.rein[Ware::Fisch as usize] += 2;
    let m = &mut w.leute[i];
    (m.drin, m.ort) = (None, nass);
    m.aufnehmen(Ware::Fisch, 2);
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Tu(Haltung::Ablegen, 0.1, leute::Wirkung::Gib(Stelle::Ding(0), Ware::Fisch, 2))].into());
    lauf(&mut w, 1.);
    let d = w.dinge.iter().find(|d| d.ware == Ware::Fisch).unwrap();
    assert!(!w.land.nass(d.ort) && abstand(d.ort, nass) < 20.);
}

/// The goods on a stage do not hang over the lake once it is torn down.
#[test]
fn vom_abgerissenen_steg_liegt_nichts_im_wasser() {
    let mut w = morgens(9.);
    w.stelle_hin(Art::Uferhaus, platz(&w, Art::Uferhaus), 0.);
    let (ort, dreh) = w.anbauplaetze(Art::Fischer)[0];
    let steg = w.stelle_hin(Art::Fischer, ort, dreh);
    lauf(&mut w, 1.);
    let o = (0..40).map(|k| w.bau(steg).unwrap().welt([0., 3. - k as f32 * 0.15])).find(|&o| w.land.nass(o)).unwrap();
    let id = liegt(&mut w, o, Ware::Fisch, 1);
    w.dinge.last_mut().unwrap().verplant = 1;
    w.befehl(Befehl::Abriss(steg)).unwrap();
    lauf(&mut w, BEDENKZEIT + 1.);
    let b = w.bau_mut(steg).unwrap();
    b.stelle_bau(0., Some(Vorrat::default()));
    lauf(&mut w, 2.);
    assert!(w.bau(steg).is_none());
    let d = w.dinge.iter().find(|d| d.id == id).unwrap();
    assert!(!w.land.nass(d.ort), "{:?}", d.ort);
}

/// A sapling in the robbers' camp went when the save was loaded, and stood when it was not.
#[test]
fn was_nicht_stehen_darf_spriesst_nicht() {
    let mut w = morgens(23.8);
    let lager = w.land.gebiete.iter().find_map(|g| g.lager).unwrap();
    let mut baum = w.land.baeume[0].clone();
    (baum.ort, baum.gefaellt) = ([lager[0] + 1., lager[1]], Some(6. * TAG));
    w.land.baeume.push(baum);
    lauf(&mut w, 0.4 * 45.);
    assert!(w.tag() == 1);
    assert_eq!(w.land.baeume.len(), Welt::laden(&w.speichern()).unwrap().land.baeume.len());
}

/// Planning the main street takes many times longer than a step may: the order only starts it, a branch comes with every step.
#[test]
fn ein_strassenbefehl_plant_nicht_alles_auf_einmal() {
    let mut w = morgens(9.);
    w.offen = wunsch::REIHE.len() - 1;
    let alt = w.hauptstrasse().to_vec();
    w.stelle_hin(Art::Marktplatz, platz(&w, Art::Marktplatz), 0.);
    w.befehl(Befehl::Strasse { zuege: alt[..1].to_vec(), decke: Decke::Kies }).unwrap();
    assert_eq!(w.hauptstrasse(), &alt[..]);
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    (0..5).for_each(|_| (w.schritt(), neu.schritt()).0);
    assert_ne!(w.hauptstrasse(), &alt[..]);
    assert_eq!(w.hauptstrasse(), neu.hauptstrasse());
}

/// At the evening bell half the village planned in one and the same step, and that one took ten times as long as the others.
#[test]
fn nicht_alle_ueberlegen_im_selben_schritt() {
    let mut w = morgens(10.);
    let ids: Vec<u32> = w.leute.iter().filter(|m| m.id != 0 && m.rolle == leute::Rolle::Dorf && m.hand.is_none()).map(|m| m.id).collect();
    assert!(ids.len() > 20);
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| {
        m.plan_abbrechen();
    });
    let plant = |w: &Welt| w.leute.iter().filter(|m| ids.contains(&m.id) && !m.plan().is_empty()).count();
    w.schritt();
    assert!((1..=12).contains(&plant(&w)), "{} at once", plant(&w));
    lauf(&mut w, 1.);
    assert!(plant(&w) + 2 > ids.len(), "only {} of {}", plant(&w), ids.len());
}

/// A wall goes up where somebody is having a rest: they step aside and do not stand in it.
#[test]
fn niemand_bleibt_in_der_neuen_mauer_stehen() {
    let mut w = morgens(9.);
    let ort = platz(&w, Art::Wohnhaus);
    let i = haende(&w);
    let m = &mut w.leute[i];
    (m.drin, m.ort) = (None, [ort[0] + 1., ort[1]]);
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Tu(Haltung::Stehen, 60., leute::Wirkung::Nichts)].into());
    let haus = w.stelle_hin(Art::Wohnhaus, ort, 0.);
    lauf(&mut w, 8.);
    assert!(!w.bau(haus).unwrap().drin(w.leute[i].ort, -0.3), "{:?}", w.leute[i].ort);
}

/// Behind this piece of wall everything is built up: its stones are laid down on the other side, not through it.
#[test]
fn eine_mauer_wird_von_der_seite_versorgt_die_man_erreicht() {
    let mut w = Welt::neu(1);
    (w.ohne_vorfaelle, w.offen) = (true, 10);
    w.zeit = 8. * 45.;
    let m = (0..6000)
        .map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399))
        .map(|(r, v)| [r * v.sin(), r * v.cos()])
        .find(|&[x, y]| (-12..=12).all(|k| (-12..=12).all(|q| w.karte_frei([x + q as f32, y + k as f32]))))
        .unwrap();
    let id = w.stelle_hin(Art::Mauer, m, 0.);
    let b = w.bau(id).unwrap().clone();
    let innen = b.tuer();
    // A house right behind it takes all the room.
    let hin = [innen[0] - m[0], innen[1] - m[1]];
    w.stelle_hin(Art::Lager, [m[0] + hin[0] * 3.6, m[1] + hin[1] * 3.6], 0.);
    w.nach_dem_laden();
    assert!(!w.karte_frei(innen));
    let d = w.dorf().find(|m| m.wer == leute::Wer::Mann).unwrap().id;
    let b = w.bau_mut(id).unwrap();
    b.stelle_bau(0., None);
    b.stufe = 1;
    b.wehr.as_mut().unwrap().steht = Some(0);
    let p = w.leute.iter_mut().find(|m| m.id == d).unwrap();
    (p.drin, p.ort, p.arbeit) = (None, [m[0] - hin[0] * 4., m[1] - hin[1] * 4.], None);
    let lager = w.bauten.iter_mut().find(|b| b.art == Art::Lager).unwrap();
    lager.einlagern(Ware::Stein, 8);
    w.buch.rein[Ware::Stein as usize] += 8;
    let mut trug = 0;
    for _ in 0..(1. * TAG / SCHRITT) as usize {
        w.schritt();
        for p in w.dorf().filter(|p| p.drin.is_none() && p.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, leute::Wirkung::Gib(Stelle::Bau(b), ..)) if *b == id))) {
            trug += 1;
            let da = (p.ort[0] - m[0]) * hin[0] + (p.ort[1] - m[1]) * hin[1];
            assert!(da < 0.2 || abstand(p.ort, m) > 2.4, "{} steps through the wall at {:?}", p.name, p.ort);
        }
    }
    assert!(trug > 0, "nobody ever brought a stone");
}

/// A road is given up while somebody carries stones for it: he turns back at once, not only when the save is loaded.
#[test]
fn fuer_eine_aufgegebene_strasse_traegt_keiner_mehr() {
    let mut w = morgens(8.);
    w.offen = wunsch::REIHE.len() - 1;
    w.bauten[0].einlagern(Ware::Stein, 60);
    w.buch.rein[Ware::Stein as usize] += 60;
    w.schritt();
    let tor = w.bauten[0].tuer();
    let ziele = (0..40).map(|k| (k as f32 * 2.399).sin_cos()).map(|(s, c)| [tor[0] + 26. * s, tor[1] + 26. * c]);
    let zug = ziele.filter(|z| w.strasse_frei(*z).is_ok()).find_map(|z| w.trasse(tor, &[z]).filter(|t| t.iter().skip(4).all(|p| w.strasse_frei(*p).is_ok()))).unwrap();
    w.befehl(Befehl::Strasse { zuege: vec![zug], decke: Decke::Kies }).unwrap();
    let strasse: Vec<u32> = w.bauten.iter().filter(|b| b.art == Art::Weg).map(|b| b.id).collect();
    let dabei = |w: &Welt| w.leute.iter().filter(|m| strasse.iter().any(|&b| nennt(m, b))).count();
    while dabei(&w) == 0 {
        assert!(w.zeit < TAG as f64, "nobody ever works on it");
        w.schritt();
    }
    w.befehl(Befehl::Abriss(strasse[0])).unwrap();
    assert_eq!(dabei(&w), 0);
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    w.schritt();
    neu.schritt();
    assert!(w.speichern() == neu.speichern(), "the loaded one goes another way");
}

/// A robber sent to the bakery held its only place, and the oven stayed cold.
#[test]
fn nur_wer_hier_wohnt_bekommt_arbeit() {
    let mut w = morgens(8.);
    let haus = w.stelle_hin(Art::Backstube, [21., 21.], 0.);
    let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
    m.rolle = Rolle::Raeuber(999);
    let wer = m.id;
    assert!(w.befehl(Befehl::Umsetzen { mensch: wer, bau: Some(haus) }).is_err());
    assert_eq!(w.haende(haus), 0);
}

/// Seventeen people with a trunk each before one store: with a house right opposite only the door was left, and they shut each other out all night long.
#[test]
fn vor_dem_lager_warten_nicht_alle_aufeinander() {
    let mut w = morgens(8.);
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap();
    let (haus, tuer, vorn) = (lager.id, lager.tuer(), lager.dreh);
    let alle: Vec<u32> = w.dorf().filter(|m| m.id != 0 && m.tauglich()).map(|m| m.id).collect();
    let gegenueber = lager.welt([0., 11.1]);
    let gasse: Vec<Ort> = (0..40).map(|k| lager.welt([if k % 2 == 0 { 1. } else { -1. } * (0.6 + 0.45 * k as f32), 5.8])).collect();
    w.stelle_hin(Art::Wohnhaus, gegenueber, vorn);
    w.schritt();
    for (k, id) in alle.iter().enumerate() {
        let m = w.leute.iter_mut().find(|m| m.id == *id).unwrap();
        (m.ort, m.drin) = (gasse[k], None);
        m.aufnehmen(Ware::Stamm, 1);
        m.pfad_verwerfen();
        m.neuer_plan([Tun::Geh(tuer), Tun::Tu(Haltung::Ablegen, 1.8, leute::Wirkung::Gib(Stelle::Bau(haus), Ware::Stamm, 1))].into());
        w.buch.rein[Ware::Stamm as usize] += 1;
    }
    // One after the other through one door, seventeen times: the last is still on his way after six minutes.
    lauf(&mut w, 420.);
    let steht: Vec<_> = alle.iter().filter_map(|&id| w.wer(id)).filter(|m| m.traegt() == Some((Ware::Stamm, 1)) && abstand(m.ort, tuer) < 9.).map(|m| (&m.name, m.ort)).collect();
    assert!(steht.is_empty(), "{steht:?}");
}

/// After fifty pieces the smith's own tools counted as blunt. He fetched new ones all day, others carried them back, and nothing was forged any more.
#[test]
fn der_schmied_schmiedet_auch_nach_jahren() {
    let mut w = morgens(7.);
    let haus = w.stelle_hin(Art::Schmiede, [21., 21.], 0.);
    w.bauten.iter_mut().find(|b| b.id == haus).unwrap().stelle_geschirr(0.);
    for (ware, n) in [(Ware::Eisen, 4), (Ware::Brennholz, 4)] {
        w.bauten.iter_mut().find(|b| b.id == haus).unwrap().einlagern(ware, n);
        w.buch.rein[ware as usize] += n as i64;
    }
    w.bauten.iter_mut().find(|b| b.art == Art::Lager).unwrap().einlagern(Ware::Werkzeug, 6);
    w.buch.rein[Ware::Werkzeug as usize] += 6;
    let wer = w.dorf().find(|m| m.id != 0 && m.tauglich()).unwrap().id;
    w.befehl(Befehl::Umsetzen { mensch: wer, bau: Some(haus) }).unwrap();
    w.befehl(Befehl::Betrieb(haus, bauen::Betrieb::Immer)).unwrap();
    let vorher = w.buch.rein[Ware::Werkzeug as usize];
    lauf(&mut w, 0.5 * TAG as f64);
    assert!(w.buch.rein[Ware::Werkzeug as usize] > vorher, "{:?}", w.wer(wer).unwrap().plan());
}

/// The stores are full and stones lie where a house was pulled down: nobody could clear them away, and so nobody built anything else either.
#[test]
fn ein_abriss_ohne_platz_haelt_keine_baustelle_auf() {
    let mut w = morgens(8.);
    w.ohne_vorfaelle = true;
    let alt = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.);
    let ort = platz(&w, Art::Wohnhaus);
    w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. }).unwrap();
    let neu = w.bauten.last().unwrap().id;
    let posten: Vec<_> = w.bau(neu).unwrap().posten().to_vec();
    for b in w.bauten.iter_mut() {
        if b.id == alt {
            b.abriss_beginnen();
            b.stelle_bau(0., None);
            b.hof_steht = 0;
            b.einlagern(Ware::Stein, 60);
            w.buch.rein[Ware::Stein as usize] += 60;
        } else if b.id == neu {
            for &(g, n) in &posten {
                w.buch.rein[g as usize] += n as i64 - b.lager()[g] as i64;
                b.stelle_lager(g, n);
            }
        } else if b.art.lager() {
            let n = b.frei();
            b.einlagern(Ware::Korn, n);
            w.buch.rein[Ware::Korn as usize] += n as i64;
        }
    }
    lauf(&mut w, 100.);
    assert!(w.bau(neu).unwrap().fortschritt() > 0.05, "{}", w.bau(neu).unwrap().fortschritt());
}

/// The first look at the village: one of the family stood in the wall beside the door.
#[test]
fn am_ersten_morgen_steht_niemand_in_der_hauswand() {
    for saat in 0..40 {
        let w = Welt::neu(saat);
        for m in w.dorf().filter(|m| m.drin.is_none()) {
            let haus = w.bauten.iter().find(|b| !b.art.offen() && b.drin(m.ort, 0.));
            assert!(haus.is_none(), "Saat {saat}: {} in {:?}", m.name, haus.map(|b| b.art));
        }
    }
}
