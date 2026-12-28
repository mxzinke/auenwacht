//! The page of the year counts what was, and is read once.
use regeln::jahr::LIEST;
use regeln::welt::Was;
use regeln::wunsch::Rang;
use regeln::*;

/// The last day of the second autumn, and the third spring.
const JAHRMARKT: u32 = kalender::im_jahre(1, kalender::JAHRMARKT);
const NEUJAHR: u32 = kalender::im_jahre(2, 0);

fn dorf(rang: Rang) -> Welt {
    let mut w = Welt::neu(7);
    w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    w.rang = rang;
    w.zeit = JAHRMARKT as f64 * TAG as f64 + 8. * 45.;
    w
}
fn bis(w: &mut Welt, tag: u32, h: f32) -> usize {
    let (mut n, mut gelesen) = (0, w.gemeldet);
    while w.tag() < tag || w.stunde() < h {
        w.schritt();
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        n += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Jahr(_))).count();
        gelesen = w.gemeldet;
    }
    n
}
#[test]
fn das_blatt_zaehlt_was_war_und_kommt_einmal() {
    for (rang, soll) in [(Rang::Dorf, 0), (Rang::Marktflecken, 1)] {
        let mut w = dorf(rang);
        bis(&mut w, JAHRMARKT, 9.);
        assert_eq!((w.jahrbuch.seite.jahr, w.jahrbuch.seite.seit), (2, JAHRMARKT));
        // From here on it is a full page, as if it had begun with the spring.
        w.jahrbuch.seite.seit = kalender::im_jahre(1, 0);
        let ort = w.bauten[0].ort;
        w.melde(Was::Geboren("Trudel".into(), "Kohl".into()), ort);
        w.melde(Was::Tot("Opa Heinz".into(), welt::Tod::Alter), ort);
        w.melde(Was::Ausgang(vorfall::Sache::Schlafwandler, "Gisela".into(), 0), ort);
        w.melde(Was::Ausgang(vorfall::Sache::Nachtwache, "Gisela".into(), 1), ort);
        let (taler, seite) = (w.taler, w.jahrbuch.seite.clone());
        assert_eq!(bis(&mut w, NEUJAHR, LIEST as f32 + 0.5), soll, "{rang:?}");
        let j = w.jahrbuch.gelesen.clone().unwrap();
        assert!(j.jahr == 2 && j.geboren.contains(&"Trudel".to_string()) && j.gestorben.contains(&"Opa Heinz".to_string()), "{j:?}");
        assert!(matches!(j.komisch.as_ref().unwrap().was, Was::Ausgang(vorfall::Sache::Schlafwandler, ..)), "{:?}", j.komisch);
        assert_eq!((j.ein - j.aus) - (seite.ein - seite.aus), w.taler - taler - (w.jahrbuch.seite.ein - w.jahrbuch.seite.aus));
        assert_eq!((w.jahrbuch.seite.jahr, w.jahrbuch.reihe.len()), (3, 1));
        // And an old saved game has none, and gets one.
        assert_eq!(bis(&mut w, NEUJAHR + 1, 12.), 0);
        let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
        alt.as_object_mut().unwrap().remove("jahrbuch");
        let mut w = Welt::laden(&alt.to_string()).unwrap();
        bis(&mut w, NEUJAHR + 1, 14.);
        assert_eq!(w.jahrbuch.seite.seit, NEUJAHR + 1);
    }
}
