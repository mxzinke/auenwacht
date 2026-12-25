//! Pay day: said days before, counted out at a table, and what happens when the purse is empty.
use regeln::kasse::{Posten, SOLD};
use regeln::welt::Was;
use regeln::wunsch::Rang;
use regeln::*;

/// A town with stores and one manned tower.
fn stadt(rang: Rang, taler: i32) -> Welt {
    let mut w = Welt::neu(7);
    w.ohne_vorfaelle = true;
    let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for (x, n) in [(Ware::Bretter, 30), (Ware::Brot, 60), (Ware::Fisch, 40), (Ware::Brennholz, 60), (Ware::Waffen, 4)] {
        w.bau_mut(lager).unwrap().lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
    w.stelle_hin(Art::Wachturm, [-22., 26.], 0.);
    (w.rang, w.taler) = (rang, taler);
    w.zeit = 8. * TAG as f64 + 8. * 45.;
    w
}
/// Runs until that day and hour and gives back what was said.
fn bis(w: &mut Welt, tag: u32, stunde: f32) -> Vec<Was> {
    let (mut v, mut gelesen) = (vec![], w.gemeldet);
    while w.tag() < tag || w.stunde() < stunde {
        w.schritt();
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        v.extend(w.meldungen.iter().rev().take(neu).map(|m| m.was.clone()).collect::<Vec<_>>().into_iter().rev());
        gelesen = w.gemeldet;
    }
    v
}
fn wachen(w: &Welt) -> i32 {
    let turm = w.bauten.iter().find(|b| b.art == Art::Wachturm).unwrap().id;
    w.leute.iter().filter(|m| m.arbeit == Some(turm) && m.tot.is_none() && !m.fort).count() as i32
}
#[test]
fn vor_dem_marktrecht_kostet_keiner_etwas() {
    let mut w = stadt(Rang::Dorf, 100);
    bis(&mut w, 17, 20.);
    assert!(!w.zahlt_sold() && !w.kasse.tisch);
    assert_eq!((w.woche()[Posten::Sold as usize], w.woche()[Posten::Burg as usize]), (0, 0));
}
#[test]
fn erst_gesagt_dann_am_tisch_gezahlt() {
    let mut w = stadt(Rang::Marktflecken, 400);
    let v = bis(&mut w, 8, 12.);
    assert!(v.iter().any(|x| matches!(x, Was::Soldbeginn(SOLD))), "{v:?}");
    assert!(w.zahltag_in() >= 4, "Zeit zum Verkaufen");
    let (erster, mut truhe, mut am_tisch) = (w.tag() + w.zahltag_in(), false, 0);
    bis(&mut w, erster, 10.);
    assert!(w.kasse.tisch, "der Tisch steht vorher");
    let n = wachen(&w);
    assert!(n > 0);
    assert_eq!(w.woche()[Posten::Sold as usize], 0);
    let vorher = w.taler - w.woche().iter().sum::<i32>();
    let (ort, _) = w.zahltisch();
    while w.stunde() < 20. {
        w.schritt();
        truhe |= w.kasse.truhe;
        am_tisch = am_tisch.max(w.leute.iter().filter(|m| m.sold == erster + 1 && abstand(m.ort, ort) < 5.).count());
    }
    assert!(truhe && am_tisch > 0, "Truhe {truhe}, am Tisch {am_tisch}");
    assert_eq!(w.woche()[Posten::Sold as usize], -SOLD * n);
    assert!(w.woche()[Posten::Burg as usize] < 0);
    assert_eq!(w.taler, vorher + w.woche().iter().sum::<i32>(), "alles steht im Buch");
    bis(&mut w, erster, 21.8);
    assert!(!w.kasse.truhe, "die Truhe steht nachts nicht draußen");
    assert!(w.leute.iter().all(|m| m.offen == 0));
    w.bilanz().unwrap();
}
#[test]
fn ohne_sold_murrt_die_wache_und_einer_geht_erst_nach_ansage() {
    let mut w = stadt(Rang::Marktflecken, 0);
    bis(&mut w, 8, 12.);
    let erster = w.tag() + w.zahltag_in();
    let n = {
        bis(&mut w, erster, 9.);
        w.taler = 0;
        wachen(&w)
    };
    let v = bis(&mut w, erster + 3, 23.);
    assert!(v.iter().any(|x| matches!(x, Was::Soldlos(_, 1))) && v.iter().any(|x| matches!(x, Was::Broeckelt(1))), "{v:?}");
    assert!(!v.iter().any(|x| matches!(x, Was::Abgedankt(_))));
    assert_eq!(wachen(&w), n, "beim ersten Mal bleibt jeder");
    assert!(w.kasse.bruechig == 1 && w.leute.iter().any(|m| m.offen == 1));
    w.taler = 0;
    let v = bis(&mut w, erster + 4, 20.);
    assert!(v.iter().any(|x| matches!(x, Was::Soldlos(_, 2))), "{v:?}");
    assert_eq!(wachen(&w), n, "gesagt, noch nicht getan");
    w.taler = 0;
    let v = bis(&mut w, erster + 5, 20.);
    assert_eq!(v.iter().filter(|x| matches!(x, Was::Abgedankt(_))).count(), 1, "{v:?}");
    assert_eq!(wachen(&w), n - 1, "einer, nicht alle, und keiner rückt nach");
    // Paid at last: everybody gets what is still owed, and the castle is whole again.
    w.taler = 900;
    bis(&mut w, erster + 8, 20.);
    assert!(w.leute.iter().all(|m| m.offen == 0) && w.kasse.bruechig == 0);
    bis(&mut w, erster + 15, 12.);
    assert_eq!(wachen(&w), n, "wer pünktlich zahlt, findet wieder jemanden");
    w.bilanz().unwrap();
}
#[test]
fn wer_noch_zahlt_ehe_er_geht_behaelt_ihn() {
    let mut w = stadt(Rang::Marktflecken, 0);
    bis(&mut w, 8, 12.);
    let erster = w.tag() + w.zahltag_in();
    for t in [erster, erster + 4] {
        bis(&mut w, t, 9.);
        w.taler = 0;
    }
    bis(&mut w, erster + 4, 20.);
    assert!(w.kasse.geht.is_some());
    let n = wachen(&w);
    w.taler = 500;
    let v = bis(&mut w, erster + 5, 20.);
    assert!(!v.iter().any(|x| matches!(x, Was::Abgedankt(_))) && w.kasse.geht.is_none());
    assert_eq!(wachen(&w), n);
}
