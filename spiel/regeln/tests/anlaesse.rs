//! What the market gives the player to decide: every way out does what it says, and whoever says nothing loses nothing.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use anlass::*;
use dank::Zug;
use kasse::Posten;
use regeln::{gelegenheit::Fall, handelsfrage, herren::Herr, *};

fn bis(w: &mut Welt, tage: f32, mut f: impl FnMut(&Welt) -> bool) -> bool {
    for _ in 0..(tage * TAG / SCHRITT) as u32 {
        w.schritt();
        if f(w) {
            return true;
        }
    }
    false
}
/// A village of so many days, ruled by the plain player.
fn dorf(saat: u64, tag: u32) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.tag() < tag {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w
}
fn suche(w: &mut Welt, tage: f32, was: impl Fn(&Geschaeft) -> bool) -> Anlass {
    let mut a = None;
    bis(w, tage, |w| {
        a = w.anlaesse().into_iter().find(|a| was(&a.was));
        a.is_some()
    });
    a.expect("es kommt keiner")
}
fn stimmt(w: &Welt) {
    w.bilanz().unwrap();
    w.geldbilanz().unwrap();
}
/// A dealer wants to be rid of a whole lot: the chest takes it, the families do, or he takes it home again.
#[test]
fn ein_ganzer_posten() {
    let mut w = dorf(1, 9);
    let a = suche(&mut w, 12., |g| matches!(g, Geschaeft::Posten { .. }));
    let Geschaeft::Posten { ware, menge, preis, .. } = a.was else { unreachable!() };
    assert!(preis < menge as i32 * ware.wert(), "das ist kein gutes Angebot");
    assert!(a.draengt(a.bis - 1.) > a.draengt(a.seit) + 0.5, "es drängt nicht mehr, je weniger Zeit bleibt");
    w.taler = preis + 40;
    w.steuer.kasten = preis * 200;
    w.geld_zaehlen();
    let liegt = |w: &Welt| w.bestand(ware) + w.dinge.iter().filter(|d| d.ware == ware).map(|d| d.menge as u32).sum::<u32>();
    let nach = |k: u8| {
        let mut w = w.clone();
        let (taler, da) = (w.taler, liegt(&w));
        assert!(w.anlass_wege(&a)[k as usize].geht);
        w.befehl(Befehl::Anlass(a.id, k)).unwrap();
        stimmt(&w);
        assert!(w.befehl(Befehl::Anlass(a.id, k)).is_err() && w.anlaesse().iter().all(|x| x.id != a.id), "zweimal dasselbe");
        (w.taler - taler, liegt(&w) - da)
    };
    assert_eq!(nach(0), (-preis, menge as u32));
    assert_eq!((nach(1), nach(2)), ((0, menge as u32), (0, 0)));
    // Nobody can pay: then it is no question.
    let mut arm = w.clone();
    (arm.taler, arm.steuer.kasten) = (0, 0);
    arm.haushalte.iter_mut().for_each(|h| h.beutel_leeren());
    assert!(arm.anlaesse().iter().all(|x| x.id != a.id), "eine Frage mit nur einer Antwort");
    // Too dear for us: the way is barred. And nobody waits for ever.
    w.taler = 0;
    w.geld_zaehlen();
    assert!(w.befehl(Befehl::Anlass(a.id, 0)).is_err());
    assert!(bis(&mut w, 0.5, |w| w.anlaesse().iter().all(|x| x.id != a.id)));
    stimmt(&w);
}
/// Two neighbours are at war: one pays more for something, and both remember how we stood to it.
#[test]
fn der_nachbar_hat_krieg() {
    let mut w = dorf(2, 9);
    for x in [Ware::Bretter, Ware::Korn, Ware::Fisch, Ware::Bier] {
        w.bauten[0].einlagern(x, 40);
        w.buch.rein[x as usize] += 40;
    }
    let a = suche(&mut w, 40., |g| matches!(g, Geschaeft::Nachfrage { .. }));
    let Geschaeft::Nachfrage { partner, feind, ware, mehr } = a.was else { unreachable!() };
    assert!(partner != feind && mehr > 0);
    let gunst = |w: &Welt, id: u32| w.herren.gunst[w.partner(id).unwrap().herr.unwrap() as usize];
    let nach = |k: u8| {
        let mut w = w.clone();
        let vorher = [gunst(&w, partner), gunst(&w, feind)];
        w.befehl(Befehl::Anlass(a.id, k)).unwrap();
        w.haushalten();
        ([gunst(&w, partner) - vorher[0], gunst(&w, feind) - vorher[1]], w.kerben[ware as usize], w)
    };
    let (alles, wie_immer, nichts) = (nach(0), nach(1), nach(2));
    assert!(alles.0[0] >= 0 && alles.0[1] <= 0 && wie_immer.0 == [0, 0] && nichts.0[1] >= 0, "{:?} {:?} {:?}", alles.0, wie_immer.0, nichts.0);
    assert!(alles.1.unwrap() < wie_immer.1.unwrap() && nichts.1.is_none(), "{:?} {:?} {:?}", alles.1, wie_immer.1, nichts.1);
    // It passes.
    let mut w = wie_immer.2;
    let teuer = w.marktpreis(ware);
    let t = w.handel.teuerung.clone().unwrap();
    assert!(bis(&mut w, 9., |w| w.handel.teuerung.is_none()) && w.tag() == t.bis);
    assert!(teuer >= mehr, "{teuer} Taler, davon {mehr} wegen des Krieges");
}
/// The same as data for whoever asks: a family that cannot pay is one of them, and the answer needs no story.
#[test]
fn wer_nicht_zahlt_ist_auch_ein_anlass() {
    let mut w = dorf(1, 6);
    let h = w.haushalte[2].id;
    let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
    x.stelle_beutel(300, x.verdient(), 500, x.besteuert());
    (w.steuer.fall, w.steuer.fall_seit) = (Some(h), w.zeit);
    w.geld_zaehlen();
    let a = w.anlaesse().into_iter().find(|a| a.id == SCHULD).unwrap();
    assert_eq!(a.was, Geschaeft::Schuld { haushalt: h, taler: 5 });
    let wege = w.anlass_wege(&a);
    assert!(wege.len() == 3 && wege[2].preis == [Zug::Taler(3)]);
    let nach = |k: u8| {
        let mut w = w.clone();
        w.befehl(Befehl::Anlass(SCHULD, k)).unwrap();
        stimmt(&w);
        let x = w.haushalt(h).unwrap();
        assert!(w.steuer.fall.is_none() && w.anlaesse().iter().all(|a| a.id != SCHULD));
        (x.schuldet(), x.beutel(), x.gestundet() > 0)
    };
    assert_eq!([nach(0), nach(1), nach(2)], [(0, 300, false), (500, 300, true), (0, 0, false)]);
}
/// All of it comes as a question of the director, from somebody who is there, once, and one answer is enough whichever way it is given.
#[test]
fn alles_kommt_als_frage() {
    let mut w = dorf(1, 9);
    let gezeigt = |w: &Welt, was: Fall| w.gelegenheiten().iter().find(|g| g.was == was).cloned();
    // The lot of a dealer: he asks himself, and the clock runs.
    let mut g = None;
    assert!(
        bis(&mut w, 12., |w| {
            g = gezeigt(w, handelsfrage::POSTEN);
            g.is_some()
        }),
        "der Händler fragt nicht"
    );
    let g = g.unwrap();
    let a = w.anlaesse().into_iter().find(|a| Some(a.id) == g.quelle).unwrap();
    let Geschaeft::Posten { haendler, ware, menge, preis } = a.was else { unreachable!() };
    assert!(w.wer(g.mensch).unwrap().rolle == leute::Rolle::Haendler(haendler) && g.rest().is_some() && g.wege.len() == 3);
    w.taler = preis + 40;
    w.geld_zaehlen();
    assert!(w.weg_moeglich(&g, 0) && g.wege[0].zuege() == [Zug::Taler(-preis), Zug::Ware(ware, menge as i32)]);
    for befehl in [Befehl::Urteil { frage: g.id, weg: 0 }, Befehl::Anlass(a.id, 0)] {
        let mut w = w.clone();
        w.befehl(befehl).unwrap();
        stimmt(&w);
        assert_eq!((w.taler, w.urteil(g.was).unwrap().weg), (40, Some(0)), "doppelt gebucht oder nicht vermerkt");
        assert!(w.gelegenheit(g.id).is_none() && w.befehl(Befehl::Urteil { frage: g.id, weg: 0 }).is_err() && w.befehl(Befehl::Anlass(a.id, 0)).is_err());
        assert!(!bis(&mut w, 0.05, |w| w.gelegenheiten().iter().any(|x| x.quelle == Some(a.id))), "noch einmal dasselbe");
    }
    // Nobody answers: he takes it home, and that is the end of it.
    let mut stumm = w.clone();
    assert!(bis(&mut stumm, 0.5, |w| w.gelegenheit(g.id).is_none()));
    assert!(stumm.taler >= preis + 40 - 1 && stumm.urteil(g.was).unwrap().weg.is_none() && stumm.anlaesse().iter().all(|x| x.id != a.id));
    stimmt(&stumm);
    // A family that cannot pay stands before the castle, and silence costs them half of it.
    let mut w = dorf(1, 6);
    while !(9. ..10.).contains(&w.stunde()) {
        w.schritt();
    }
    let h = w.haushalte[2].id;
    let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
    x.stelle_beutel(0, x.verdient(), 500, x.besteuert());
    (w.steuer.fall, w.steuer.fall_seit) = (Some(h), w.zeit);
    w.geld_zaehlen();
    assert!(bis(&mut w, 1., |w| gezeigt(w, handelsfrage::SCHULD).is_some()), "niemand kommt");
    let g = gezeigt(&w, handelsfrage::SCHULD).unwrap();
    assert!(w.wer(g.mensch).unwrap().haushalt == h && w.weg_moeglich(&g, 0) && !w.weg_moeglich(&g, 2), "aus einem leeren Beutel ist nichts zu holen");
    let ruf = w.leumund();
    let mut mild = w.clone();
    mild.befehl(Befehl::Urteil { frage: g.id, weg: 0 }).unwrap();
    assert!(mild.haushalt(h).unwrap().schuldet() == 0 && mild.leumund() != ruf);
    assert!(bis(&mut w, 1., |w| w.gelegenheit(g.id).is_none()));
    assert_eq!((w.haushalt(h).unwrap().schuldet(), w.steuer.fall), (250, None));
}
/// More than the three old neighbours fit into the list, and what somebody owes us every day comes along with the next wagon.
#[test]
fn abgaben_kommen_mit_dem_naechsten_wagen() {
    let mut w = dorf(1, 6);
    assert_eq!(w.handel.partner.iter().filter_map(|p| p.herr).collect::<Vec<Herr>>(), Herr::ALLE);
    w.handel.partner.push(Partner { id: 40, name: "Hinterbach".into(), herr: None, gunst: 0, braucht: vec![Ware::Korn], abgabe: 250, offen: 0 });
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert!(bis(&mut w, 6., |w| w.woche()[Posten::Abgaben as usize] > 0), "niemand bringt etwas");
    assert_eq!(w.partner(40).unwrap().offen, 0);
    stimmt(&w);
}
/// A save from before there was any of this.
#[test]
fn ein_alter_stand_kennt_die_drei_nachbarn() {
    let mut v: serde_json::Value = serde_json::from_str(&dorf(1, 3).speichern()).unwrap();
    assert!(v.as_object_mut().unwrap().remove("handel").is_some());
    let w = Welt::laden(&v.to_string()).unwrap();
    assert!(w.handel.partner.len() == 3 && w.handel.teuerung.is_none() && w.anlaesse().is_empty());
}
