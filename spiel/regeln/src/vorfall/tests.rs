use super::*;

#[test]
fn regisseur_laesst_den_besucher_bei_feuer_und_im_kampf_warten() {
    let mut w = Welt::neu(1);
    w.zeit = 9.5 * TAG as f64;
    assert!(w.beginne(Sache::Nachbar));
    let v = w.vorfall.as_ref().unwrap();
    let (id, ziel) = (v.mensch, v.ort);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().ort = ziel;
    let b = &mut w.bauten[0];
    b.stelle_brand(1., b.schaden());
    w.vorfall_sekunde();
    assert!(w.vorfall_fragt().is_none());
    let b = &mut w.bauten[0];
    b.stelle_brand(0., b.schaden());
    let dorf = w.leute.iter().position(|m| m.rolle == crate::leute::Rolle::Dorf).unwrap();
    w.leute[dorf].gegner = Some(id);
    w.vorfall_sekunde();
    assert!(w.vorfall_fragt().is_none());
    w.leute[dorf].gegner = None;
    w.vorfall_sekunde();
    assert_eq!(w.vorfall_fragt().unwrap().mensch, id);
}

#[test]
fn nichts_kommt_zweimal_in_kurzer_zeit() {
    let mut w = Welt::neu(1);
    w.zeit = 2. * TAG as f64 + 14. * TAG as f64 / 24.;
    // Something has just happened; only a village that waits too long gets more.
    w.letzter_anlass = w.spaeter(-45.);
    let gast = Sache::Fremder(Fremd::Spielmann);
    assert!(w.geschichten(false).contains(&gast));
    w.vorfaelle.push((gast.nummer(), 2));
    assert!(!w.geschichten(false).iter().any(|a| matches!(a, Sache::Fremder(_))));
    assert_eq!(w.vorfall_sperre(), None);
    // What happened by night does not count by day.
    w.vorfaelle.push((Sache::Nachtsuche.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), None);
    // Three in a day while the village is young, later only one.
    w.vorfaelle.push((Sache::Fund.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), None);
    w.vorfaelle.push((Sache::Wette.nummer(), 2));
    assert_eq!(w.vorfall_sperre(), Some("Tagesgrenze"));
    w.letzter_anlass = w.spaeter(-100.);
    assert_eq!(w.vorfall_sperre(), None);
    // However quiet it is: the same guest not before the fourth day, and never in the same words within a year.
    w.zeit += 3. * TAG as f64;
    assert!(!w.geschichten(false).contains(&gast));
    w.zeit += TAG as f64;
    assert!(w.geschichten(false).contains(&gast));
    for fassung in 0..gast.fassungen() {
        w.chronik.push(crate::schritte::Akte { nr: gast.nummer(), fassung, wahl: 1, tag: 6, mensch: 0, zweiter: None, mal: 0 });
    }
    assert!(!w.geschichten(false).contains(&gast));
    // The cock is in the soup; he does not crow again in any year.
    assert_eq!(w.fassungen(Sache::Hahn).len(), 1);
    w.chronik.push(crate::schritte::Akte { nr: crate::klein::HAHN, fassung: 0, wahl: 0, tag: 6, mensch: 1, zweiter: Some(2), mal: 0 });
    w.zeit += 40. * TAG as f64;
    assert!(w.fassungen(Sache::Hahn).is_empty() && !w.fassungen(gast).is_empty());
    w.vorfaelle.push((gast.nummer(), w.tag()));
    w.letzter_anlass = w.spaeter(-RUHE - 1.);
    assert_eq!(w.vorfall_sperre(), Some("Tagesgrenze"));
}
/// Across a narrow lane stands the neighbour's back wall. Whoever came to sing at the door stood in his parlour.
#[test]
fn vor_der_tuer_steht_man_nicht_im_nachbarhaus() {
    let mut w = Welt::neu(1);
    let h = w.haushalte.iter().find(|h| h.haus.is_some_and(|b| w.bau(b).is_some_and(|b| b.art == crate::Art::Wohnhaus))).unwrap().id;
    let b = w.bau(w.heim(h)).unwrap().clone();
    let t = b.tuer();
    assert!(abstand(w.vor_der_tuer(h), t) > 1.3);
    let l = abstand(t, b.ort);
    w.stelle_hin(crate::Art::Wohnhaus, [0, 1].map(|k| t[k] + (t[k] - b.ort[k]) / l * 5.4), b.dreh);
    w.nach_dem_laden();
    let p = w.vor_der_tuer(h);
    assert!(w.karte.frei(p) && w.bauten.iter().all(|b| !b.drin(p, 0.)), "{p:?}");
}
/// A child waits right at the wall of the store. Whoever comes to take its hand stands before the wall, not in it.
#[test]
fn an_der_wand_steht_man_davor_und_nicht_darin() {
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(crate::Art::Lager, [21., 21.], 0.4);
    w.nach_dem_laden();
    let b = w.bau(id).unwrap().clone();
    let [breit, tief] = b.mass();
    let mut n = 0;
    for k in 0..40 {
        let q = k as f32 / 40. - 0.5;
        for (p, von) in [([breit / 2. + 0.45, q * tief], [-breit, 0.]), ([-breit / 2. - 0.45, q * tief], [breit, 0.]), ([q * breit, -tief / 2. - 0.45], [0., tief])] {
            let (kind, von) = (b.welt(p), b.welt(von));
            let hier = w.gegenueber(kind, von);
            n += w.karte.frei(hier) as u32;
            assert!(!b.drin(hier, 0.1), "{p:?}: {hier:?}");
        }
    }
    assert!(n > 100, "{n}");
}
#[test]
fn auch_spaeter_vergeht_kein_halber_tag_ohne_frage() {
    let mut w = Welt::neu(1);
    w.zeit = 10. * TAG as f64 + 13. * TAG as f64 / 24.;
    let still = |w: &mut Welt, s: f64| {
        w.letzter_anlass = w.spaeter(-s);
        w.vorfall_sperre()
    };
    w.vorfaelle.push((Sache::Fund.nummer(), 10));
    assert_eq!((still(&mut w, 110.), still(&mut w, 150.)), (Some("Ruhezeit"), None));
    w.vorfaelle.extend([(Sache::Wette.nummer(), 10), (Sache::Nickerchen.nummer(), 10)]);
    assert_eq!(still(&mut w, 600.), Some("Tagesgrenze"), "drei am Tag sind genug");
    // Before anybody has a second story to tell, somebody comes to the gate with what he would ask in the evening.
    let bitten = |w: &mut Welt, s: f64| {
        still(w, s);
        w.anliegen_bei_tag();
        w.bitten.len()
    };
    let h = &mut w.haushalte[0];
    h.stelle_not(1., h.kalt());
    assert_eq!((bitten(&mut w, 110.), bitten(&mut w, 150.)), (0, 1));
}
