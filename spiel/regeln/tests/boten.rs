//! Messengers walk, somebody answers them, and what was agreed holds until somebody breaks it.
use regeln::herrschaft::boten::Botenstand;
use regeln::herrschaft::gedaechtnis::Tat;
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::vertrag::{Angebot, Vertragsart};
use regeln::herrschaft::wesen::{Kriegsart, Trachten};
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

fn land(saat: u64) -> Welt {
    let mut w = Welt::probeland(saat, None);
    w.taler = 80;
    let burg = w.bauten[0].id;
    (0..5).for_each(|_| w.familie_hin(3, burg));
    w.herrschaften_gruenden(&[Platz { ort: [104., -100.], dreh: -0.8, ..Default::default() }], true);
    w.herrschaften.liste[0].naechster_bote = 99;
    while w.stunde() < 8. {
        w.schritt();
    }
    w
}
fn bis(w: &mut Welt, sekunden: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    (0..(sekunden / SCHRITT) as usize).any(|_| {
        w.schritt();
        fertig(w)
    })
}
fn kunde(w: &Welt, k: impl Fn(&Kunde) -> bool) -> bool {
    w.meldungen.iter().any(|m| matches!(&m.was, Was::Herrschaft(_, _, x) if k(x)))
}
const WIR: Seite = Seite::Wir;
const SIE: Seite = Seite::Herr(0);

#[test]
fn unser_bote_geht_hin_und_bringt_die_antwort() {
    let mut w = land(1);
    let taler = w.taler;
    let gunst = w.gunst_von(0, WIR);
    w.befehl(Befehl::Bote(0, Angebot::Geschenk(20))).unwrap();
    let wer = w.herrschaften.boten[0].mensch.unwrap();
    assert!(w.befehl(Befehl::Bote(0, Angebot::Geschenk(5))).is_err(), "einer nach dem andern");
    assert_eq!(w.taler, taler, "das Geld liegt noch in seiner Tasche");
    // It survives a night in the drawer.
    w = Welt::laden(&w.speichern()).unwrap();
    // Somebody at home may have earned a thaler meanwhile.
    let mut taler = taler;
    let da = bis(&mut w, 400., |w| {
        let da = w.herrschaften.boten[0].stand == Botenstand::Zurueck;
        taler = if da { taler } else { w.taler };
        da
    });
    assert!(da, "er kommt nicht an");
    let (m, dort) = (w.wer(wer).unwrap(), w.herrschaften.liste[0].platz.mitte());
    let (weit, neu) = (abstand(m.ort, dort), w.gunst_von(0, WIR));
    assert!(weit < 12. && neu > gunst && w.taler <= taler - 20, "{weit} m, {gunst} -> {neu}, {taler} -> {} Taler", w.taler);
    assert!(!kunde(&w, |k| matches!(k, Kunde::Antwort(..))), "zu Hause weiß es noch niemand");
    assert!(bis(&mut w, 400., |w| w.herrschaften.boten.is_empty()), "er kommt nicht heim");
    assert!(kunde(&w, |k| *k == Kunde::Antwort(Angebot::Geschenk(20), true)) && w.wer(wer).unwrap().bote.is_none());
    w.bilanz().unwrap();
}
#[test]
fn ihr_haendler_wartet_auf_antwort() {
    for ja in [true, false] {
        let mut w = land(2);
        let h = &mut w.herrschaften.liste[0];
        (h.naechster_bote, h.wesen.ziel, h.buch.waren) = (0, Trachten::Land, 12.);
        let ware = h.wesen.ueberfluss;
        assert!(bis(&mut w, 2600., |w| w.herrschaften.boten.iter().any(|b| b.stand == Botenstand::Wartet)), "keiner kommt");
        let b = w.herrschaften.boten[0].clone();
        let Angebot::Handel(was, n, preis) = b.was else { panic!("{:?}", b.was) };
        assert!(was == ware && kunde(&w, |k| *k == Kunde::Bote(b.was)));
        let (taler, vorher) = (w.taler, w.bestand(ware));
        w.befehl(Befehl::Antwort(b.id, ja)).unwrap();
        assert!(w.befehl(Befehl::Antwort(b.id, ja)).is_err());
        assert_eq!(w.taler, taler - if ja { preis } else { 0 });
        assert!(bis(&mut w, 600., |w| w.herrschaften.boten.is_empty()), "{:?}", w.herrschaften.boten);
        if ja {
            assert!(w.bestand(ware) + 2 >= vorher + n as u32, "{vorher} und {n} sind {}", w.bestand(ware));
            assert!(w.gunst_von(0, WIR) > 0.);
        }
        w.bilanz().unwrap();
    }
}
#[test]
fn ein_wort_haelt_bis_man_es_bricht() {
    let mut w = land(3);
    let h = &mut w.herrschaften.liste[0];
    (h.wesen.ziel, h.wesen.wort, h.wesen.kriegsart, h.buch.waffen) = (Trachten::Ruhe, 1., Kriegsart::Belagerer, 4);
    let vorher = w.erwaegt(0).unwrap().wert;
    assert!(w.botenrat(0, Angebot::Frieden(20)).unwrap() > 0. && w.botenrat(0, Angebot::Bund).unwrap() < 0., "Freunde wird man nicht für nichts");
    w.befehl(Befehl::Bote(0, Angebot::Frieden(20))).unwrap();
    assert!(bis(&mut w, 900., |w| w.herrschaften.boten.is_empty()));
    assert!(w.herrschaften.vertraege.iter().any(|v| v.was == Vertragsart::Frieden) && w.herrschaften.bindung(WIR, SIE) == 1.);
    assert!(w.erwaegt(0).unwrap().wert < vorher - 40.);
    // It runs out by itself.
    let bis_tag = w.herrschaften.vertraege[0].bis;
    let mut spaeter = w.clone();
    spaeter.zeit = ((bis_tag + 1) as f64 + 0.15) * TAG as f64;
    assert!(bis(&mut spaeter, 200., |w| w.herrschaften.vertraege.is_empty()));
    // Or somebody marches in, and that is remembered.
    w.wort_probe(WIR, SIE);
    assert!(w.herrschaften.vertraege.is_empty() && w.herrschaften.liste[0].gedaechtnis.0.iter().any(|e| e.was == Tat::Wortbruch));
}

#[test]
fn nach_der_niederlage_keine_vertraege_mit_der_eigenen_vogtei() {
    use regeln::herrschaft::eroberung::Siegwahl;
    let mut w = land(3);
    w.befehl(Befehl::Bote(0, Angebot::Frieden(20))).unwrap();
    w.herrschaften.liste[0].besiegt = true;
    w.befehl(Befehl::Siegwort(0, Siegwahl::Einnehmen)).unwrap();
    let taler = w.taler;
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert!(bis(&mut w, 900., |w| w.herrschaften.boten.is_empty()));
    assert_eq!(w.herrschaften.bindung(WIR, SIE), 0.);
    assert_eq!(w.taler, taler);
    assert!(w.botenrat(0, Angebot::Geschenk(20)).is_err());
    w.bilanz().unwrap();
}

#[test]
fn friedensschluss_beendet_die_feindschaft() {
    let mut w = land(3);
    let h = &mut w.herrschaften.liste[0];
    (h.wesen.ziel, h.wesen.wort, h.wesen.kriegsart, h.buch.waffen) = (Trachten::Ruhe, 1., Kriegsart::Belagerer, 4);
    h.offen_bis = w.zeit + 900.;
    w.befehl(Befehl::Bote(0, Angebot::Frieden(20))).unwrap();
    assert!(bis(&mut w, 900., |w| w.herrschaften.bindung(WIR, SIE) == 1.));
    assert!(!w.feindlich(0));
}

#[test]
fn ein_fass_wein_freut_sie_mehr_als_zehn_taler() {
    let mut w = land(1);
    assert!(w.botenrat(0, Angebot::Weingabe).is_err());
    let mut taler = w.clone();
    w.bauten[0].einlagern(Ware::Wein, 1);
    w.buch.rein[Ware::Wein as usize] += 1;
    for (welt, gabe) in [(&mut taler, Angebot::Geschenk(10)), (&mut w, Angebot::Weingabe)] {
        welt.befehl(Befehl::Bote(0, gabe)).unwrap();
        *welt = Welt::laden(&welt.speichern()).unwrap();
        assert!(bis(welt, 900., |w| w.herrschaften.boten.is_empty()));
        assert!(kunde(welt, |k| *k == Kunde::Antwort(gabe, true)));
        welt.bilanz().unwrap();
    }
    assert!(w.gunst_von(0, WIR) > taler.gunst_von(0, WIR));
    assert_eq!(w.bestand(Ware::Wein), 0);
}
