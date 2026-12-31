use regeln::{
    erlass::Erlass::{self, *},
    welt::Grund,
    *,
};
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;

fn ruf(w: &mut Welt, e: Erlass) {
    w.befehl(Befehl::Erlass(e)).unwrap();
}
fn bis(w: &mut Welt, h: f32) {
    let tag = w.tag();
    while w.tag() == tag && w.stunde() < h {
        w.schritt();
    }
}
fn grund(w: &Welt, g: Grund) -> f32 {
    w.haushalte.iter().flat_map(|h| h.gruende().iter()).filter(|(x, _)| *x == g).map(|p| p.1).sum()
}

#[test]
fn burg_plaetze_wechsel_und_alte_staende() {
    let mut w = Welt::neu(3);
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    alt.as_object_mut().unwrap().remove("erlasse");
    let alt = Welt::laden(&alt.to_string()).unwrap();
    assert_eq!((alt.strenge(), alt.erlasse.anzahl()), (0., 0));
    assert_eq!(w.erlassplaetze(), 2);
    ruf(&mut w, Sperrstunde);
    ruf(&mut w, OffenesTor);
    assert!(w.befehl(Befehl::Erlass(Waffenuebung)).is_err());
    ruf(&mut w, Sperrstunde);
    ruf(&mut w, Sperrstunde);
    assert!(w.wankelmuetig() && w.wartezeit(Sperrstunde) > w.wartezeit(OffenesTor));
    w.praegt(1.);
    assert_eq!(w.fuehrung(), 0.);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert!(w.erlasse.an(Sperrstunde) && w.wankelmuetig() && w.strenge() > 0.);
    for (i, e) in [KleineRationen, Freibier, Waffenuebung, Steuerfrei].into_iter().enumerate() {
        w.bauten[0].stufe = i as u8 + 1;
        ruf(&mut w, e);
        assert_eq!(w.erlasse.anzahl(), i + 3);
    }
    w.zeit += TAG as f64;
    assert!(!w.wankelmuetig());
}
#[test]
fn sperrstunde_schuetzt_und_aergert() {
    let mut w = Welt::neu(3);
    ruf(&mut w, Sperrstunde);
    bis(&mut w, 19.1);
    assert!(w.sperrstunde() && w.diebesgefahr() < 0.6);
    bis(&mut w, 23.1);
    assert!(grund(&w, Grund::Erlass) < 0.);
}
#[test]
fn kleine_rationen_erst_nach_stunden_und_mit_hunger() {
    let mut w = Welt::neu(3);
    ruf(&mut w, KleineRationen);
    w.zeit += 120.;
    assert!(!w.erlass_gilt(KleineRationen));
    let mut normal = w.clone();
    ruf(&mut normal, KleineRationen);
    normal.zeit += TAG as f64 / 3.;
    let mut knapp = w.clone();
    knapp.zeit = normal.zeit;
    assert!(normal.winteraussicht().essen < knapp.winteraussicht().essen);
    let gesund = w.gesundheit();
    bis(&mut w, 23.1);
    assert!(w.haushalte.iter().any(|h| h.gespart() > 0.));
    assert!(w.gesundheit() < gesund && grund(&w, Grund::Hunger) < 0.);
    ruf(&mut w, KleineRationen);
    assert!(w.gesundheit() < gesund);
}
#[test]
fn tor_fuer_kraemer_familien_und_diebe() {
    let mut w = Welt::neu(3);
    let vorher: usize = (1..20).map(|t| w.gaeste(t).len()).sum();
    ruf(&mut w, OffenesTor);
    w.zeit += 60.;
    assert_eq!(w.zuzug_extra(), 1);
    assert!((1..20).map(|t| w.gaeste(t).len()).sum::<usize>() > vorher);
    assert!(w.diebesgefahr() > 1.);
}
#[test]
fn uebung_kostet_arbeit_und_gibt_mut() {
    let mut w = Welt::neu(3);
    ruf(&mut w, Waffenuebung);
    assert_eq!(w.truppenmut(0.), 0.);
    bis(&mut w, 10.01);
    let zeit: f32 = w
        .dorf()
        .flat_map(|m| m.plan().iter())
        .filter_map(|t| match t {
            leute::Tun::Tu(leute::Haltung::Schlag | leute::Haltung::Abwehr, d, _) => Some(*d),
            _ => None,
        })
        .sum();
    assert_eq!(w.truppenmut(0.), 0.);
    bis(&mut w, 13.);
    assert!(zeit > 120. && w.truppenmut(0.) > 0., "{zeit}");
    ruf(&mut w, Waffenuebung);
    w.zeit += 7. * TAG as f64;
    assert_eq!(w.truppenmut(0.), 0.);
}
#[test]
fn freibier_kostet_einmal_und_der_kater_bleibt() {
    let mut w = Welt::neu(3);
    w.bauten[0].stelle_lager(Ware::Bier, 5);
    w.buch.rein[Ware::Bier as usize] += 5;
    ruf(&mut w, Freibier);
    ruf(&mut w, Freibier);
    assert_eq!(w.alles()[Ware::Bier as usize], 5);
    ruf(&mut w, Freibier);
    w.zeit += TAG as f64;
    w.feste(fest::Anlass::Spielmann);
    let mut am_fass = false;
    while w.stunde() < 20. {
        w.schritt();
        am_fass |= w.dorf().filter(|m| m.haltung == leute::Haltung::Trinken).count() >= 3;
    }
    assert!(am_fass);
    assert_eq!(w.alles()[Ware::Bier as usize], 3);
    ruf(&mut w, Freibier);
    bis(&mut w, 23.1);
    assert!(grund(&w, Grund::Erlass) > 0.);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.zeit = (w.tag() + 1) as f64 * TAG as f64 + 360.;
    assert!(w.arbeitserlass() < 0.9);
    assert!(w.bilanz().is_ok());
}
#[test]
fn steuerfreiheit_nur_beim_ersten_zuzug() {
    let mut w = Welt::neu(3);
    ruf(&mut w, Steuerfrei);
    w.zeit += 60.;
    assert_eq!(w.zuzug_extra(), 1);
    w.familie_kommt(4);
    let h = w.haushalte.last().unwrap().clone();
    assert!(w.erlasse.steuerfrei(&h, w.tag()));
    assert!(!w.erlasse.steuerfrei(&w.haushalte[0], w.tag()));
    let mut gleichnamig = h.clone();
    gleichnamig.name = w.haushalte[0].name.clone();
    assert!(w.erlasse.steuerfrei(&gleichnamig, w.tag()));
    bis(&mut w, 23.1);
    assert!(grund(&w, Grund::Erlass) < 0.);
    assert_eq!(w.haushalt(h.id).unwrap().verdient(), 0);
    ruf(&mut w, Steuerfrei);
    assert!(w.erlasse.steuerfrei(&h, w.tag()));
    assert!(!w.erlasse.steuerfrei(&h, w.tag() + 4));
    w.geldbilanz().unwrap();
}

#[test]
fn ein_jahr_streng_und_guetig() {
    for art in [Art::Pranger, Art::Garten] {
        let mut w = Welt::neu(3);
        let mut s = spieler::Suche::default();
        s.tuechtig = true;
        w.stelle_hin(art, [26., 20.], 0.);
        while w.tag() < kalender::JAHR {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        println!(
            "{art:?} Tag {}: {} Menschen, Strenge {:.2}, Arbeit {:.3}, Beliebtheit {:.1}, Mut {:.3}",
            w.tag(),
            w.einwohner(),
            w.strenge(),
            w.arbeitserlass(),
            w.beliebtheit(),
            w.truppenmut(0.)
        );
        assert!(w.einwohner() > 0);
        if art == Art::Pranger {
            assert!(w.strenge() > 0.8 && w.arbeitserlass() > 1.04 && w.diebesgefahr() < 0.85 && grund(&w, Grund::Fuehrung) < 0.);
        } else {
            assert!(w.strenge() < -0.8 && w.arbeitserlass() < 0.96 && w.truppenmut(0.) > 0.04 && grund(&w, Grund::Fuehrung) > 0.);
        }
        w.bilanz().unwrap();
        w.geldbilanz().unwrap();
    }
}

#[test]
fn dorfleben() {
    use leute::Haltung::*;
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    for (a, o) in [(Art::Pranger, [-8., 1.]), (Art::Garten, [-2., 1.]), (Art::Festplatz, [5.8, 1.])] {
        w.stelle_hin(a, o, 0.);
    }
    assert!(w.prangerplatz().is_some());
    let (mut rief, mut uebten, mut sassen, mut tanzten) = (false, false, false, false);
    ruf(&mut w, Waffenuebung);
    ruf(&mut w, Sperrstunde);
    while w.tag() == 0 && w.stunde() < 21.3 {
        w.schritt();
        if w.takt % 5 != 0 {
            continue;
        }
        rief |= w.ausrufer().is_some_and(|m| m.haltung == Laeuten);
        let draussen = || w.dorf().filter(|m| m.drin.is_none());
        uebten |= draussen().filter(|m| matches!(m.haltung, Schlag | Abwehr)).count() >= 4;
        sassen |= draussen().filter(|m| m.haltung == Sitzen && abstand(m.ort, [-2., 1.]) < 3.).count() == 2;
        tanzten |= draussen().filter(|m| m.haltung == Tanzen && abstand(m.ort, [5.8, 1.]) < 3.).count() == 2;
    }
    assert!(rief && uebten && sassen && tanzten);
    let draussen: Vec<_> = w.dorf().filter(|m| m.drin.is_none()).map(|m| (&m.name, m.haltung, m.ort, m.plan())).collect();
    assert!(draussen.is_empty(), "{:.1} Uhr: {draussen:?}", w.stunde());
}

#[test]
fn mehr_pranger_helfen_nicht_mehr() {
    let mut w = Welt::neu(3);
    w.stelle_hin(Art::Pranger, [21., 18.], 0.);
    let mut zwei = w.clone();
    zwei.stelle_hin(Art::Pranger, [26., 18.], 0.);
    for dorf in [&mut w, &mut zwei] {
        dorf.zeit = TAG as f64 * 1.24999;
        dorf.schritt();
    }
    assert!(w.strenge() > 0.);
    assert_eq!(w.strenge(), zwei.strenge());
}

#[test]
fn ohne_bier_kein_bonus_und_kein_kater() {
    let mut w = Welt::neu(3);
    ruf(&mut w, Freibier);
    w.feste(fest::Anlass::Spielmann);
    bis(&mut w, 23.1);
    assert_eq!(grund(&w, Grund::Erlass), 0.);
    w.zeit = TAG as f64 + 360.;
    assert_eq!(w.arbeitserlass(), 1.);
}

#[test]
fn sperrstunde_schmaelert_den_umsatz_auch_beim_widerruf() {
    let mut w = Welt::neu(3);
    w.stelle_hin(Art::Taverne, [23., 18.], 0.);
    let mut offen = w.clone();
    ruf(&mut w, Sperrstunde);
    for welt in [&mut w, &mut offen] {
        welt.zeit = TAG as f64 * 0.74999;
        welt.schritt();
    }
    assert!(w.steuerbasis().1 < offen.steuerbasis().1);
    ruf(&mut w, Sperrstunde);
    bis(&mut w, 23.1);
    assert!(grund(&w, Grund::Erlass) < 0.);
    w.geldbilanz().unwrap();
}
