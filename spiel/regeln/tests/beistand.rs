//! Allies: theirs come when somebody comes for us, and ours fight for them when we have sent them there.
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::rotte::{Klick, Rottenbefehl, Stand, Truppenart};
use regeln::herrschaft::sinn::Erwaegung;
use regeln::herrschaft::vertrag::{Vertrag, Vertragsart};
use regeln::herrschaft::wesen::Kriegsart;
use regeln::herrschaft::zug::*;
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

/// The first one means harm, the second one has given us his word.
fn land(saat: u64) -> Welt {
    let mut w = Welt::probeland(saat, None);
    let burg = w.bauten[0].id;
    (0..8).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, 12);
    w.buch.rein[Ware::Waffen as usize] += 12;
    let platz = |ort| Platz { ort, dreh: -0.8, ..Default::default() };
    w.herrschaften_gruenden(&[platz([104., -100.]), platz([-104., -100.])], false);
    for h in &mut w.herrschaften.liste {
        (h.naechster_bote, h.naechste_tat, h.wesen.wort, h.buch.einwohner) = (999, 999, 0.9, 60.);
        h.buch.waffen = 6;
    }
    w.herrschaften.liste[0].wesen.kriegsart = Kriegsart::Belagerer;
    w.herrschaften.vertraege.push(Vertrag { a: Seite::Wir, b: Seite::Herr(1), was: Vertragsart::Bund, bis: 99 });
    while w.stunde() < 7. {
        w.schritt();
    }
    w
}
fn bis(w: &mut Welt, tage: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(tage * TAG / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
fn kunde(w: &Welt, k: impl Fn(&Kunde) -> bool) -> bool {
    w.meldungen.iter().any(|m| matches!(&m.was, Was::Herrschaft(_, _, x) if k(x)))
}
fn plan(gegen: Seite) -> Erwaegung {
    Erwaegung { gegen, koepfe: 4, tageszeit: Tageszeit::Mittag, wunsch: Beutewunsch::Alles, aussicht: 0.6, wert: 9. }
}
#[test]
fn helfer_kommen_vor_dem_feind() {
    let mut w = land(1);
    w.ruesten_probe(0, plan(Seite::Wir));
    let hilfe = |w: &Welt| w.herrschaften.zuege.iter().find(|z| z.art == Zugart::Hilfe).map(|z| z.stand);
    assert_eq!(hilfe(&w), Some(Zugstand::Ruestet));
    assert!(bis(&mut w, 2.5, |w| kunde(w, |k| matches!(k, Kunde::Helfer(_)))), "niemand hilft: {:?}", hilfe(&w));
    assert!(!kunde(&w, |k| matches!(k, Kunde::Angriff(_))), "die Feinde waren schneller");
    let n = w.leute.iter().filter(|m| m.hilft.is_some()).count();
    assert!(n >= 2 && w.leute.iter().filter(|m| m.hilft.is_some()).all(|m| w.ist_freund(m)));
    w = Welt::laden(&w.speichern()).unwrap();
    assert!(bis(&mut w, 1., |w| kunde(w, |k| matches!(k, Kunde::Angriff(_)))));
    assert_eq!(hilfe(&w), Some(Zugstand::Lagert), "die Helfer ziehen vor dem Angriff wieder ab");
    assert_eq!(w.leute.iter().filter(|m| m.hilft.is_some() && !m.fort).count(), n);
    assert!(bis(&mut w, 1.5, |w| w.herrschaften.liste[1].buch.fort == 0), "sie gehen nicht heim: {:?}", hilfe(&w));
    assert!(!w.leute.iter().any(|m| m.hilft.is_some() && m.tot().is_none()));
    w.bilanz().unwrap();
}
#[test]
fn wir_stehen_ihnen_bei() {
    let mut w = land(2);
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl: 8, zwang: u8::MAX })).unwrap();
    let r = w.unsere_rotten().last().unwrap().id;
    assert!(bis(&mut w, 0.6, |w| w.rotte(r).unwrap().stand == Stand::Bereit));
    let dort = w.herrschaften.liste[1].platz.mitte();
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Boden([dort[0] + 6., dort[1] + 24.])))).unwrap();
    w.ruesten_probe(0, plan(Seite::Herr(1)));
    assert!(kunde(&w, |k| *k == Kunde::Hilferuf));
    let vorher = w.gunst_von(1, Seite::Wir);
    let mut gesehen = false;
    let mut hieb = false;
    assert!(
        bis(&mut w, 2.5, |w| {
            gesehen |= w.leute.iter().any(|m| m.rolle == leute::Rolle::Nachbar(0) && m.waffe && abstand(m.ort, dort) < 70.);
            hieb |= w.leute.iter().any(|m| m.rolle == leute::Rolle::Nachbar(0) && m.gegner.is_some());
            w.meldungen.iter().any(|m| matches!(m.was, Was::Herrenkrieg(..)))
        }),
        "{:?}",
        w.herrschaften.zuege
    );
    assert!(gesehen && hieb, "gesehen {gesehen}, gekämpft {hieb}");
    assert!(w.gunst_von(1, Seite::Wir) > vorher + 1.);
    assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Herrenkrieg(_, _, false))), "acht Spieße gegen vier");
    assert!(bis(&mut w, 1., |w| w.herrschaften.liste[0].buch.fort == 0));
    assert!(!w.feindlich(0));
    w.bilanz().unwrap();
}
/// A free hamlet is robbed when nobody comes, and joins us once we have been there twice.
#[test]
fn ein_weiler_schliesst_sich_an() {
    for da in [false, true] {
        let mut w = land(4);
        w.herrschaften.liste[0].buch.waffen = 3;
        let platz = [-40., -64.];
        let g = w.land.gebiet(platz);
        w.land.gebiete[g].eigen = false;
        let hof = orte::Bauplatz { ort: platz, dreh: 0., weit: 9. };
        w.land.orte.weiler.push(orte::Weiler { name: "Dreihöfe".into(), gebiet: g, platz: hof, hoefe: vec![] });
        let mut raub = 0;
        if da {
            w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl: 10, zwang: u8::MAX })).unwrap();
            let r = w.unsere_rotten().last().unwrap().id;
            assert!(bis(&mut w, 0.6, |w| w.rotte(r).unwrap().stand == Stand::Bereit));
            w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Boden([platz[0] + 5., platz[1] + 8.])))).unwrap();
        }
        for _ in 0..if da { 2 } else { 1 } {
            w.herrschaften.weiler.iter_mut().for_each(|s| s.ruhe_bis = 0);
            w.herrschaften.liste[0].buch.waffen = 3;
            assert!(w.weiler_probe(0), "es lohnt sich nicht");
            let vorher = w.gemeldet;
            assert!(bis(&mut w, 3., |w| w.herrschaften.zuege.iter().all(|z| !z.im_gang() || z.weiler.is_none())), "{:?}", w.herrschaften.zuege);
            let neu = (w.gemeldet - vorher) as usize;
            raub += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Weilerraub(..))).count();
        }
        assert_eq!((raub, w.land.gebiete[g].eigen), (!da as usize, da));
        assert_eq!(w.herrschaften.liste[0].buch.fort, 0);
        w.bilanz().unwrap();
    }
}

#[test]
fn gefallene_auswaertige_zaehlen_nur_einmal() {
    let mut w = land(2);
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl: 8, zwang: u8::MAX })).unwrap();
    let r = w.unsere_rotten().last().unwrap().id;
    let dort = w.herrschaften.liste[1].platz.mitte();
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, Klick::Boden([dort[0] + 6., dort[1] + 24.])))).unwrap();
    w.ruesten_probe(0, plan(Seite::Herr(1)));
    assert!(bis(&mut w, 2.5, |w| w.herrschaften.zuege[0].stand == Zugstand::Kampf));
    let ids: Vec<_> = w.leute.iter().filter(|m| m.rolle == leute::Rolle::Nachbar(0) && m.auswaerts && m.waffe).map(|m| m.id).collect();
    assert_eq!(ids.len(), 4);
    let vorher = w.herrschaften.liste[0].buch.clone();
    for &id in &ids {
        w.sterben(id, welt::Tod::Kampf);
    }
    w = Welt::laden(&w.speichern()).unwrap();
    assert!(bis(&mut w, 0.1, |w| w.herrschaften.liste[0].buch.fort == 0));
    let danach = &w.herrschaften.liste[0].buch;
    assert_eq!(vorher.einwohner - danach.einwohner, ids.len() as f32);
    assert_eq!(vorher.waffen - danach.waffen, ids.len() as u16);
    w.bilanz().unwrap();
}
