use regeln::{Art, Art::*, Befehl, Ort, Welt, bauen::anbauten::daneben, wunsch};

fn anfang(haus: Art) -> (Welt, Ort, f32) {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = wunsch::REIHE.len() - 1;
    let (o, d) = (0..6000)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4))
        .map(|(a, r)| ([r * a.sin(), r * a.cos() - 10.], 0.))
        .find(|&(o, d)| w.pruefe(haus, o, d).is_ok() && w.traegt_alle(haus, o, d, &daneben(haus)[..if haus == Berghuette { 1 } else { 2 }]))
        .unwrap();
    (w, o, d)
}

#[test]
fn umriss_begleitet_alle_fuenf_haeuser() {
    for haus in [Forsthuette, Uferhaus, Bauernhof, Berghuette, Handwerkerhaus] {
        let (mut w, ort, dreh) = anfang(haus);
        let vorher = w.speichern();
        let hand = w.abstecken(Some((haus, ort, dreh)));
        assert_eq!(vorher, w.speichern());
        assert!((1..=2).contains(&hand.len()), "{haus:?}");
        assert_eq!(hand[0].art, daneben(haus)[0]);
        w.befehl(Befehl::Bau { art: haus, ort, dreh }).unwrap();
        let id = w.bauten.last().unwrap().id;
        let da = w.abstecken(None);
        assert_eq!(da.iter().map(|p| p.art).collect::<Vec<_>>(), hand.iter().map(|p| p.art).collect::<Vec<_>>(), "{haus:?}");
        w.bau_mut(id).unwrap().stelle_bau(1., None);
        for p in da {
            assert_eq!(p.haus, id);
            assert!(p.trifft(p.ort) && !p.trifft(ort));
            assert_eq!(w.pruefe(p.art, p.ort, p.dreh), Ok(Some(id)));
            assert!(w.anbau_klick(p, false));
            assert!(!w.anbau_klick(p, false));
            let x = w.bauten.last().unwrap();
            assert_eq!((x.art, x.ort, x.dreh, x.an), (p.art, p.ort, p.dreh, Some(id)));
            assert!(w.abstecken(None).iter().all(|q| q.art != p.art));
        }
    }
}

#[test]
fn wegklicken_und_vormerken_ueberstehen_laden() {
    let (mut w, ort, dreh) = anfang(Bauernhof);
    w.befehl(Befehl::Bau { art: Bauernhof, ort, dreh }).unwrap();
    let alt = w.speichern();
    assert!(!alt.contains("ausgeblendet") && !alt.contains("vorgemerkt"));
    let mut w = Welt::laden(&alt).unwrap();
    let [acker, weide] = w.abstecken(None)[..] else { panic!("zwei Plätze am Hof") };
    assert!(w.anbau_klick(weide, true));
    assert!(!w.anbau_klick(weide, false));
    assert!(w.anbau_klick(acker, false));
    assert!(!w.hat_daneben(acker.haus, Acker));
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(w.abstecken(None), vec![acker]);
    w.bau_mut(acker.haus).unwrap().stelle_bau(1., None);
    for _ in 0..15 {
        w.schritt();
    }
    assert!(w.bauten.iter().any(|b| b.art == Acker && b.ort == acker.ort && b.an == Some(acker.haus)));
    assert!(w.abstecken(None).is_empty());
}

#[test]
fn ausgeblendete_saege_kommt_trotzdem_am_gezeigten_platz() {
    let (mut w, o, d) = anfang(Forsthuette);
    w.stelle_hin(Forsthuette, o, d);
    let [axt, saege] = w.abstecken(None)[..] else { panic!("Axt und Säge") };
    assert!(w.anbau_klick(saege, true));
    assert_eq!(w.abstecken(None), vec![axt]);
    for _ in 0..60 {
        w.schritt();
    }
    for p in [axt, saege] {
        assert!(w.bauten.iter().any(|x| x.selbst && x.art == p.art && x.ort == p.ort && x.dreh == p.dreh), "{p:?}");
    }
}

#[test]
fn belegter_platz_und_gefecht_fangen_keinen_klick() {
    let (mut w, ort, dreh) = anfang(Bauernhof);
    w.stelle_hin(Bauernhof, ort, dreh);
    let p = w.abstecken(None)[0];
    let mut kampf = w.clone();
    kampf.ueberfall([24., 20.], 1);
    assert!(kampf.gefecht());
    assert!(kampf.abstecken(None).is_empty());
    assert!(!kampf.anbau_klick(p, false));
    assert!(!kampf.anbau_klick(p, true));
    w.stelle_hin(Wohnhaus, p.ort, p.dreh);
    assert!(!w.anbau_klick(p, false));
    assert!(!w.hat_daneben(p.haus, p.art));
}

#[test]
fn ein_klick_auf_den_zweiten_hof_gilt_nur_dort() {
    let (mut w, ort, dreh) = anfang(Bauernhof);
    let eins = w.stelle_hin(Bauernhof, ort, dreh);
    let o = (0..4000)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.5))
        .map(|(a, r)| [r * a.sin(), r * a.cos() - 10.])
        .find(|&o| regeln::abstand(o, ort) > 30. && w.pruefe(Bauernhof, o, 0.).is_ok() && w.traegt_alle(Bauernhof, o, 0., &[Acker]))
        .unwrap();
    let zwei = w.stelle_hin(Bauernhof, o, 0.);
    let p = w.abstecken(None).into_iter().find(|p| p.haus == zwei && p.art == Acker).unwrap();
    assert!(w.anbau_klick(p, true));
    let da = w.abstecken(None);
    assert!(da.iter().any(|p| p.haus == eins && p.art == Acker));
    assert!(!da.iter().any(|p| p.haus == zwei && p.art == Acker));
}
