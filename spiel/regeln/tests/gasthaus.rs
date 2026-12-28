//! The guest house: up the stair, a bed, the bill in the morning, and a second day at the market.
use regeln::gasthaus::*;
use regeln::leute::Rolle;
use regeln::vorhaben::Vorhaben;
use regeln::wunsch::Rang;
use regeln::*;

fn flecken(haus: bool) -> Welt {
    let mut w = Welt::neu(7);
    (w.taler, w.rang) = (300, Rang::Marktflecken);
    w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
    if haus {
        for a in [Art::Brunnenhaus, Art::Glockenturm, Art::Gaestehaus] {
            let (ort, dreh) = w.vorhabenplaetze(a)[0];
            w.stelle_hin(a, ort, dreh);
        }
    }
    w
}
fn auf(w: &mut Welt, tag: u32, stunde: f64) {
    w.zeit = (tag as f64 + stunde / 24.) * TAG as f64;
}
fn bis(w: &mut Welt, stunden: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    for _ in 0..(stunden / 24. * TAG * 10.) as usize {
        w.schritt();
        if fertig(w) {
            return true;
        }
    }
    false
}
/// The rules know the house from the carpenters: whoever walks up there must not walk through the air.
#[test]
fn die_treppe_steht_wo_die_regeln_sie_kennen() {
    use zimmerei::gasthof as z;
    assert_eq!((KAMMERN, HOCH, MITTE, TREPPE, WAND), (z::KAMMERN, z::HOCH, z::MITTE, z::TREPPE, z::WAND));
    assert_eq!(Art::Gaestehaus.plan().mass, z::MASS);
}
#[test]
fn erst_im_marktflecken_und_nach_der_glocke() {
    let mut w = flecken(false);
    let will = |w: &Welt| w.vorhaben().contains(&Vorhaben::Bau(Art::Gaestehaus));
    assert!(!will(&w), "eins nach dem andern");
    for a in [Art::Brunnenhaus, Art::Glockenturm] {
        let (ort, dreh) = w.vorhabenplaetze(a)[0];
        w.stelle_hin(a, ort, dreh);
    }
    assert!(will(&w));
    w.rang = Rang::Dorf;
    assert!(!will(&w), "im Dorf kommt noch keiner vorbei");
}
/// Where the town has filled up to the wall, the plan must not hold up the market cross behind it.
#[test]
fn wo_kein_platz_ist_kommt_das_marktkreuz_dran() {
    let mut w = flecken(false);
    for a in [Art::Brunnenhaus, Art::Glockenturm] {
        let (ort, dreh) = w.vorhabenplaetze(a)[0];
        w.stelle_hin(a, ort, dreh);
    }
    let bau = |w: &Welt| w.vorhaben().into_iter().find_map(|v| if let Vorhaben::Bau(a) = v { Some(a) } else { None });
    assert_eq!(bau(&w), Some(Art::Gaestehaus));
    w.plaene.eng = true;
    assert_eq!(bau(&w), Some(Art::Marktkreuz));
    // The next morning somebody looks again.
    assert!(bis(&mut w, 25., |w| !w.plaene.eng), "einmal eng, immer eng");
    assert_eq!(bau(&w), Some(Art::Gaestehaus));
}
/// Somebody comes up the road with a pack, climbs the stair, sleeps behind a door and pays for it.
#[test]
fn ein_reisender_schlaeft_oben_und_zahlt() {
    let mut w = flecken(true);
    let id = w.gasthaus().unwrap().id;
    w.bauten.iter_mut().find(|b| b.id == id).unwrap().lager[Ware::Brot] += 4;
    w.buch.rein[Ware::Brot as usize] += 4;
    auf(&mut w, 1, 14.);
    let mut gast = None;
    for k in 0..8 {
        auf(&mut w, 1 + k, 14.);
        if bis(&mut w, 3.5, |w| {
            gast = w.leute.iter().find(|m| m.rolle == Rolle::Fremder && w.zimmer(m.id).is_some()).map(|m| m.id);
            gast.is_some()
        }) {
            break;
        }
    }
    let gast = gast.expect("in acht Tagen kommt keiner vorbei");
    let grund = |w: &Welt, m: &Mensch| w.gang_y(m.ort) - w.land.y(m.ort);
    let mut stufen = vec![];
    assert!(
        bis(&mut w, 10., |w| {
            let m = w.wer(gast).unwrap();
            if m.hoch >= 1. && m.drin.is_none() {
                stufen.push(grund(w, m));
            }
            m.drin == Some(id) && m.haltung == Haltung::Liegen
        }),
        "liegt nachts nicht im Bett: {:?}",
        w.wer(gast).map(|m| (m.haltung, m.ort, m.hoch))
    );
    assert!(stufen.iter().any(|y| *y < 1.) && stufen.iter().any(|y| *y > 2.), "ging nicht über die Treppe");
    assert!(stufen.windows(2).all(|p| (p[1] - p[0]).abs() < 0.2 || p[0] > 2.), "springt auf der Treppe");
    assert!(w.in_kammer(w.zimmer(gast).unwrap().kammer));
    assert!(w.zimmer(gast).unwrap().satt, "ohne Abendbrot ins Bett");
    let (vorher, zeche) = (w.taler, w.zeche(w.wer(gast).unwrap()));
    // Another guest may get up before him, so only what comes in with his own leaving counts.
    let mut bisher = 0;
    let zahlt = |w: &Welt| {
        let weg = w.zimmer(gast).is_none();
        bisher = if weg { bisher } else { w.herberge.verdient };
        weg
    };
    assert!(bis(&mut w, 12., zahlt), "geht nicht aus dem Zimmer");
    assert_eq!(w.herberge.verdient - bisher, zeche, "geht, ohne zu zahlen");
    // Somebody else may have paid for something in the same night.
    assert!(w.taler >= vorher + zeche);
    let m = w.wer(gast).unwrap();
    assert!(m.hoch == 0. && m.drin.is_none() && m.buendel, "{:?} {}", m.drin, m.hoch);
    assert!(bis(&mut w, 8., |w| w.wer(gast).is_none()), "geht nicht weiter");
    w.bilanz().unwrap();
}
/// With a bed in the guest house a dealer stays until the evening of the second day, and has room on the wagon again.
#[test]
fn wer_gut_schlaeft_handelt_laenger() {
    let bleibt = |haus: bool| {
        let mut w = flecken(haus);
        auf(&mut w, 3, 4.);
        assert!(bis(&mut w, 8., |w| w.haendler.iter().any(|h| h.da)));
        w.haendler[0].gehandelt = [6; WAREN];
        let id = w.haendler[0].id;
        auf(&mut w, 3, 16.9);
        bis(&mut w, 24., |w| w.tag() == 4 && w.stunde() > 14.);
        let h = w.haendler.iter().find(|h| h.id == id);
        (h.is_some_and(|h| h.da), h.map_or(0, |h| h.gehandelt[0]), w.herberge.verdient)
    };
    assert!(!bleibt(false).0);
    let (da, gehandelt, taler) = bleibt(true);
    assert!(da, "am zweiten Tag um zwei steht kein Stand mehr");
    assert_eq!(gehandelt, 3);
    assert!(taler > 0);
}
/// Nobody is left standing in the air when the house goes.
#[test]
fn beim_abriss_stehen_alle_auf_der_strasse() {
    let mut w = flecken(true);
    let id = w.gasthaus().unwrap().id;
    auf(&mut w, 3, 4.);
    assert!(bis(&mut w, 8., |w| w.haendler.iter().any(|h| h.da)));
    auf(&mut w, 3, 17.);
    assert!(bis(&mut w, 8., |w| w.leute.iter().any(|m| m.drin == Some(id) && m.hoch > 0.)));
    w.befehl(Befehl::Abriss(id)).unwrap();
    assert!(bis(&mut w, 12., |w| w.gasthaus().is_none()));
    assert!(w.leute.iter().all(|m| m.drin != Some(id) && m.hoch == 0.));
    assert!(w.herberge.zimmer.is_empty());
}
