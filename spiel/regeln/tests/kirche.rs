//! The church: a year or two of work, paid in parts, lifted by the crane, and of use before it is done.
use regeln::fest::Anlass;
use regeln::kirche::{Abschnitt as A, BAUMEISTER, TEILE, Wahl};
use regeln::leute::{Rolle, Tun, Wer, Wirkung};
use regeln::vorhaben::Vorhaben;
use regeln::welt::Was;
use regeln::wunsch::Rang;
use regeln::*;

/// A town with full stores and many hands, and the first stone paid for.
fn stadt(taler: i32) -> (Welt, u32) {
    let mut w = Welt::neu(7);
    (w.taler, w.rang) = (taler, Rang::Stadt);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    let (ort, dreh) = *w.kirchenplaetze().first().expect("ein Platz für die Kirche");
    w.befehl(Befehl::Bau { art: Art::Stadtkirche, ort, dreh }).unwrap();
    let id = w.kirche().unwrap().id;
    (w, id)
}
fn vorrat(w: &mut Welt, was: &[(Ware, u16)]) {
    for &(x, n) in was {
        w.bauten[0].lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
}
fn tage(w: &mut Welt, n: f32) {
    for _ in 0..(n * TAG * 10.) as usize {
        w.schritt();
    }
}
/// Everything this part wants lies at the site, and nobody has touched it yet.
fn liefere(w: &mut Welt, id: u32) {
    let posten = w.bau(id).unwrap().posten().to_vec();
    for (x, n) in posten {
        w.bau_mut(id).unwrap().lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
}
/// Puts the part in hand together without anybody's work, as the last stroke would.
fn setze_auf(w: &mut Welt, id: u32, stufe: u8) {
    let b = w.bau_mut(id).unwrap();
    b.stufe = stufe;
    b.stelle_bau(if stufe >= TEILE { 1. } else { 0. }, None);
    let k = b.kirche.as_mut().unwrap();
    k.bezahlt = stufe;
}
/// The rules know how high the masons stand and where, the carpenters build it: both must mean the same church.
#[test]
fn regeln_und_modell_meinen_dieselbe_kirche() {
    let (mut w, id) = stadt(200);
    for (krumm, hoch) in [(false, false), (true, false), (false, true)] {
        for stufe in 0..TEILE {
            setze_auf(&mut w, id, stufe);
            let b = w.bau_mut(id).unwrap();
            let k = b.kirche.as_mut().unwrap();
            (k.krumm, k.hoch) = (krumm, hoch);
            let m = zimmerei::Kirche { stufe, krumm, hoch, gesicht: 0 };
            let a = b.abschnitt().unwrap();
            assert_eq!(format!("{a:?}"), format!("{:?}", m.jetzt().unwrap()));
            for f in [0.1, 0.3, 0.6, 1.] {
                let (r, z) = (b.kirche.as_ref().unwrap().krone(a, f), m.krone(f));
                assert!((r - z).abs() < 0.15, "{a:?} bei {f}: Regeln {r}, Modell {z}");
            }
        }
    }
    assert_eq!(Art::Stadtkirche.plan().mass, zimmerei::KIRCHENMASS);
}
/// A valley full of fields still gets its church: the rules name what is in the way, and without it there is room.
#[test]
fn im_vollen_tal_weiss_man_was_weg_muss() {
    let mut w = Welt::neu(7);
    (w.taler, w.rang) = (500, Rang::Stadt);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    // A field on every spot that would do.
    while let Some(&(ort, dreh)) = w.kirchenplaetze().first() {
        assert!(w.bauten.len() < 300);
        w.stelle_hin(Art::Acker, ort, dreh);
    }
    let (ids, (ort, dreh)) = w.kirche_im_weg().expect("nichts hilft");
    assert!((1..=4).contains(&ids.len()), "{} Äcker für eine Kirche", ids.len());
    w.bauten.retain(|b| !ids.contains(&b.id));
    w.befehl(Befehl::Bau { art: Art::Stadtkirche, ort, dreh }).unwrap();
}
/// Who is content puts something aside, and the next part is cheaper by just that much.
#[test]
fn zufriedene_sammeln_fuer_den_naechsten_teil() {
    let (mut w, id) = stadt(100);
    setze_auf(&mut w, id, 1);
    let teuer = w.kirchenangebot()[1].1;
    for h in &mut w.haushalte {
        h.stelle_stimmung(1., h.dank(), h.verdrossen());
    }
    tage(&mut w, 1.);
    let kasten = w.bau(id).unwrap().kirche.as_ref().unwrap().kasten;
    assert!(kasten > 0, "niemand gibt etwas");
    let (wahl, preis) = w.kirchenangebot()[1];
    assert_eq!(preis, teuer - kasten);
    w.taler = preis;
    w.befehl(Befehl::Kirche(wahl)).unwrap();
    let k = w.bau(id).unwrap().kirche.clone().unwrap();
    assert_eq!((w.taler, k.kasten, k.gekostet), (0, 0, 100 + teuer));
}
/// Under every mason there is a board, and it is there before he is.
#[test]
fn unter_jedem_maurer_liegt_ein_brett() {
    let (mut w, id) = stadt(200);
    let mut fehlt = vec![];
    for hoch in [false, true] {
        for stufe in 1..TEILE - 1 {
            setze_auf(&mut w, id, stufe);
            let b = w.bau_mut(id).unwrap();
            let k = b.kirche.as_mut().unwrap();
            (k.hoch, k.bezahlt) = (hoch, stufe + 1);
            let a = b.abschnitt().unwrap();
            let haus = zimmerei::kirche(zimmerei::Kirche { stufe, krumm: false, hoch, gesicht: 0 });
            for f in (0..20).map(|i| i as f32 / 20.) {
                let Some(y) = b.kirche.as_ref().unwrap().boden(a, f) else { continue };
                for (_, p, _) in regeln::kirche::leitern(a) {
                    // A top side under one of his feet, seen from above: between two boards there is a gap.
                    let brett = [-0.15, 0., 0.15].into_iter().flat_map(|x| [-0.15, 0., 0.15].map(|z| [p[0] + x, p[1] + z])).any(|p| {
                        haus.nah.iter().flat_map(|n| n.index.chunks(3).map(move |d| (n, d))).any(|(n, d)| {
                            let [a, b, c] = [0, 1, 2].map(|i| n.ort[d[i] as usize]);
                            let q = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0]);
                            let (u, v, w) = (q(a, b), q(b, c), q(c, a));
                            let drin = u >= 0. && v >= 0. && w >= 0. || u <= 0. && v <= 0. && w <= 0.;
                            drin && [a, b, c].iter().all(|e| (e[1] - y).abs() < 0.1) && n.folge[d[0] as usize] <= f + 0.05
                        })
                    });
                    if !brett {
                        fehlt.push((a, hoch, f, p, y));
                    }
                }
            }
        }
    }
    assert!(fehlt.is_empty(), "kein Brett: {fehlt:.2?}");
}
#[test]
fn erst_als_stadt_und_nur_eine() {
    let mut w = Welt::neu(7);
    w.taler = 3000;
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    w.rang = Rang::Marktflecken;
    assert!(!w.vorhaben().contains(&Vorhaben::Bau(Art::Stadtkirche)));
    w.rang = Rang::Stadt;
    // Two on offer, three with a full chest, and the church is among them either way.
    for (taler, platz) in [(vorhaben::VOLLE_TRUHE - 1, 2), (3000, 3)] {
        w.taler = taler;
        assert!(w.vorhaben().contains(&Vorhaben::Bau(Art::Stadtkirche)) && w.vorhaben().len() <= platz, "{taler}: {:?}", w.vorhaben());
    }
    let (w, _) = stadt(3000);
    assert!(!w.erlaubt(Art::Stadtkirche), "eine reicht");
    assert_eq!(w.taler, 3000 - Art::Stadtkirche.taler());
}
/// The first stone is all he asks for in the beginning. He used to come when four times as much lay in the chest: with guards to pay, never.
#[test]
fn der_baumeister_kommt_fuer_den_grundstein() {
    let mut w = Welt::neu(7);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    (w.rang, w.zeit, w.taler) = (Rang::Stadt, 4.4 * TAG as f64, Art::Stadtkirche.taler() + 5);
    tage(&mut w, 0.1);
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Vorhaben(Art::Stadtkirche) | Was::Bezahlbar(Art::Stadtkirche))), "niemand redet von der Kirche");
}
/// The money comes back as long as no spade was in the ground; a church that has begun is not torn down any more.
#[test]
fn zurueck_geht_es_nur_vor_dem_ersten_stein() {
    let (mut w, id) = stadt(500);
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert_eq!(w.taler, 500);
    let (mut w, id) = stadt(500);
    setze_auf(&mut w, id, 1);
    assert!(w.befehl(Befehl::Abriss(id)).is_err());
}
/// Before the first part is done the lord may still change his mind. Neither the masons nor the others felt called: the half wall stood there for ever.
#[test]
fn eine_angefangene_kirche_wird_auch_abgetragen() {
    let (mut w, id) = stadt(500);
    w.ohne_vorfaelle = true;
    vorrat(&mut w, &[(Ware::Brot, 60), (Ware::Kohl, 60), (Ware::Brennholz, 60)]);
    liefere(&mut w, id);
    while w.bau(id).unwrap().fortschritt() < 0.2 {
        w.schritt();
        assert!(w.zeit < 4. * TAG as f64, "niemand baut: {}", w.bau(id).unwrap().fortschritt());
    }
    w.befehl(Befehl::Abriss(id)).unwrap();
    let ab = w.zeit;
    while w.bau(id).is_some() && w.zeit < ab + 3. * TAG as f64 {
        w.schritt();
    }
    assert!(w.bau(id).is_none(), "sie steht noch zu {:.2}", w.bau(id).unwrap().fortschritt());
    tage(&mut w, 1.);
    assert!(!w.leute.iter().any(|m| m.name == BAUMEISTER && m.tot().is_none()), "der Baumeister wartet noch");
    w.bilanz().unwrap();
}
/// First stone and choir with real people: goods are carried, the crane lifts them, nobody builds higher than what lies up there.
#[test]
fn der_chor_waechst_nicht_schneller_als_der_kran_hebt() {
    let (mut w, id) = stadt(5000);
    vorrat(&mut w, &[(Ware::Stein, 60), (Ware::Stamm, 30), (Ware::Bretter, 30), (Ware::Eisen, 6), (Ware::Glas, 8), (Ware::Brot, 60), (Ware::Kohl, 60), (Ware::Brennholz, 60)]);
    let mut wartet = false;
    let (mut hub, mut trat, mut oben_da) = (0f32, false, false);
    for _ in 0..(9. * TAG * 10.) as usize {
        w.schritt();
        if w.bau(id).unwrap().stufe == 1 && !w.bau(id).unwrap().kirche_baut() {
            wartet = true;

            assert_eq!(w.kirchenangebot().len(), 2);
            w.befehl(Befehl::Kirche(Wahl::GuterStein)).unwrap();
        }
        let b = w.bau(id).unwrap();
        let k = b.kirche.as_ref().unwrap();
        if b.stufe == 1 {
            assert!(b.fortschritt() <= k.oben + 1e-3, "gebaut {} aber oben liegen erst {}", b.fortschritt(), k.oben);
            assert!(k.oben <= b.deckel() + 0.06, "der Kran hebt, was nicht da ist");
            hub = hub.max(k.hub);
            trat |= w.leute.iter().any(|m| matches!(m.plan().front(), Some(Tun::Tu(leute::Haltung::Gehen, _, Wirkung::Treten(_)))));
            oben_da |= w.leute.iter().any(|m| m.haltung == leute::Haltung::Decken);
        }
        if b.stufe == 2 {
            break;
        }
    }
    let b = w.bau(id).unwrap();
    assert!(wartet && b.stufe == 2, "nach neun Tagen: Abschnitt {}, {:.2}, {:?}", b.stufe, b.fortschritt(), w.lage(id));
    assert!(hub > 0.95 && trat && oben_da, "Haken {hub}, im Rad {trat}, oben {oben_da}");
    assert!(b.kirche.as_ref().unwrap().geruest > 0.9, "das Gerüst fällt nicht mit dem letzten Stein");
    assert!(w.meldungen.iter().any(|m| m.was == Was::Kirche(A::Chor)));
    w.bilanz().unwrap();
}
#[test]
fn ohne_taler_ruht_die_huette_und_der_meister_wartet() {
    let (mut w, id) = stadt(100);
    setze_auf(&mut w, id, 1);
    w.zeit = 4.4 * TAG as f64;
    tage(&mut w, 0.2);
    assert_eq!(w.haende(id), 0);
    assert!(matches!(w.lage(id), bauen::Lage::Ruht));
    assert!(matches!(w.befehl(Befehl::Kirche(Wahl::KrummerStein)), Err(bauen::Nein::Taler)));
    let meister = w.leute.iter().find(|m| m.name == BAUMEISTER).expect("er wartet auf Antwort");
    assert!(abstand(meister.ort, w.bauten[0].ort) < 60. || !meister.plan().is_empty());
    w.taler = 400;
    w.befehl(Befehl::Kirche(Wahl::KrummerStein)).unwrap();
    assert_eq!(w.taler, 0);
    assert!(w.bau(id).unwrap().kirche_baut() && w.bau(id).unwrap().kirche.as_ref().unwrap().krumm);
    assert!(w.bestellt[Ware::Glas as usize] >= 8, "Glas macht hier niemand, er bestellt es");
    // He does not ask twice.
    assert!(w.befehl(Befehl::Kirche(Wahl::GuterStein)).is_err());
}
/// Every answer changes something for good: the stone, the face, the order of tower and roof.
#[test]
fn jede_antwort_sieht_man() {
    let (mut w, id) = stadt(9000);
    setze_auf(&mut w, id, 2);
    let vorher = w.bau(id).unwrap().posten().len();
    assert_eq!(vorher, 0, "unbezahlt will er nichts");
    w.befehl(Befehl::Kirche(Wahl::MeinGesicht)).unwrap();
    assert_eq!(w.bau(id).unwrap().kirche.as_ref().unwrap().gesicht, 1);
    setze_auf(&mut w, id, 3);
    assert_eq!(w.kirchenangebot().iter().map(|a| a.0).collect::<Vec<_>>(), [Wahl::HoherTurm, Wahl::ErstDach]);
    let mut hoch = w.clone();
    hoch.befehl(Befehl::Kirche(Wahl::HoherTurm)).unwrap();
    assert_eq!(hoch.bau(id).unwrap().abschnitt(), Some(A::Turm));
    w.befehl(Befehl::Kirche(Wahl::ErstDach)).unwrap();
    assert_eq!(w.bau(id).unwrap().abschnitt(), Some(A::Dach));
    let stein = |w: &Welt| w.bau(id).unwrap().posten().iter().find(|p| p.0 == Ware::Stein).unwrap().1;
    assert!(stein(&hoch) > 60);
}
/// The last bell: a feast, the lords, the bells, and from then on the town is a different one.
#[test]
fn die_letzte_glocke_macht_die_reichsstadt() {
    let (mut w, id) = stadt(9000);
    setze_auf(&mut w, id, 5);
    w.befehl(Befehl::Kirche(Wahl::Weiter)).unwrap();
    liefere(&mut w, id);
    let ansehen = w.ansehen();
    let b = w.bau_mut(id).unwrap();
    b.stelle_bau(0.985, None);
    b.kirche.as_mut().unwrap().oben = 1.;
    let preis = b.preis();
    b.stelle_bau(b.fortschritt(), Some(preis));
    b.lager = Vorrat::default();
    for x in Ware::ALLE {
        w.buch.raus[x as usize] += preis[x] as i64;
    }
    w.zeit = (w.zeit / TAG as f64).floor() * TAG as f64 + 7. * 45.;
    tage(&mut w, 0.7);
    let b = w.bau(id).unwrap();
    assert!(b.fertig(), "{:.3} {:?}", b.fortschritt(), w.lage(id));
    assert!(w.ansehen() > ansehen);
    assert!(w.feier.as_ref().is_some_and(|f| f.anlass == Anlass::Kirchweihe) || w.geschichte.feste > 0);
    w.zeit = (w.tag() + 1) as f64 * TAG as f64 + 12.2 * 45.;
    assert!(w.laeutet());
    w.zeit += 2. * 45.;
    assert!(!w.laeutet());
    // Free first, then the next one.
    assert_eq!(w.naechster_rang(), Some(Rang::Reichsstadt));
    assert!(w.bedingungen().len() == 5);
    w.geschichte.frei = 1;
    assert!(w.bedingungen().iter().any(|b| b.was == "kirche" && b.ist >= b.soll));
    w.rang = Rang::Reichsstadt;
    let tag = (0..kalender::JAHR).find(|t| {
        w.zeit = (*t as f64 + 0.5) * TAG as f64;
        w.reichstag()
    });
    assert_eq!(tag.map(kalender::im_jahr), Some(kirche::REICHSTAG));
    assert!(w.bedingungen().is_empty() && w.naechster_rang().is_none());
}
#[test]
fn pilger_kommen_staunen_und_geben() {
    let (mut w, id) = stadt(100);
    setze_auf(&mut w, id, 4);
    w.zeit = 5. * TAG as f64;
    tage(&mut w, 3.);
    let k = w.bau(id).unwrap().kirche.clone().unwrap();
    assert!(k.kamen >= 2 && k.opfer >= 6, "{k:?}");
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Pilger(_))));
    // They go home again.
    w.bau_mut(id).unwrap().stufe = 0;
    tage(&mut w, 1.);
    assert!(!w.leute.iter().any(|m| m.name.starts_with("Pilger") && m.rolle == Rolle::Fremder), "sie bleiben hier hängen");
}
/// When robbers come the little ones run to the church, not home, as long as it is not much further.
#[test]
fn die_kinder_laufen_in_die_kirche() {
    let (mut w, id) = stadt(100);
    setze_auf(&mut w, id, 3);
    tage(&mut w, 0.01);
    let tuer = w.bau(id).unwrap().tuer();
    let i = w.leute.iter().position(|m| m.wer == Wer::Kind && m.rolle == Rolle::Dorf).expect("ein Kind");
    let b = w.bau(id).unwrap();
    let (hier, feind) = (b.welt([0., 24.]), b.welt([4., 36.]));
    let kind = w.leute[i].id;
    (w.leute[i].ort, w.leute[i].drin) = (hier, None);
    w.leute[i].plan_abbrechen();
    w.leute[i].pfad_verwerfen();
    w.ueberfall(feind, 3);
    let ins = |w: &Welt| w.leute.iter().find(|m| m.id == kind).unwrap().plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(x)) if *x == id));
    let mut lief = false;
    for _ in 0..80 {
        w.schritt();
        lief |= ins(&w);
    }
    assert!(lief, "Tür {tuer:?}, Plan {:?}", w.leute.iter().find(|m| m.id == kind).unwrap().plan());
}
/// Saves from before the church know nineteen goods and no church: they load, and the new good is nothing.
#[test]
fn alte_staende_laden() {
    let mut w = Welt::neu(3);
    w.taler = 77;
    let mut v: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    fn kuerze(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Array(a) => {
                if a.len() == WAREN && a.iter().all(|x| !x.is_object() && !x.is_array()) {
                    a.pop();
                }
                a.iter_mut().for_each(kuerze);
            }
            serde_json::Value::Object(o) => {
                o.remove("kirche");
                o.values_mut().for_each(kuerze);
            }
            _ => {}
        }
    }
    kuerze(&mut v);
    let mut alt = Welt::laden(&v.to_string()).unwrap();
    assert_eq!(alt.taler, 77);
    assert_eq!(alt.bestand(Ware::Glas), 0);
    alt.bilanz().unwrap();
    tage(&mut alt, 0.1);
    alt.bilanz().unwrap();
}
