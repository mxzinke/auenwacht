//! The first winter hurts whoever does not listen, and spares whoever does.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::{Tod, Was};
use regeln::*;

/// Day of the first warning, hours of frost of all households together, dead of cold and those who left.
fn winter(saat: u64, hacker: usize, folgt: bool) -> (Option<u32>, usize, usize) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.hacker = Some((hacker, folgt));
    let (mut warnung, mut stunden, mut fort, mut h, mut gelesen) = (None, 0, 0, 99, 0);
    while w.tag() < 16 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        fort += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Tot(_, Tod::Kaelte) | Was::Wegzug(_))).count();
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            stunden += w.haushalte.iter().filter(|h| h.kalt >= 1.).count();
            warnung = warnung.or_else(|| w.vorsorge().map(|_| w.tag()));
        }
    }
    (warnung, stunden, fort)
}
#[test]
fn wer_auf_die_warnung_hoert_friert_nicht() {
    let laeufe: Vec<_> = std::thread::scope(|s| (0..3).map(|k| [(0, false), (1, true)].map(|(n, folgt)| s.spawn(move || winter(k, n, folgt)))).collect::<Vec<_>>().into_iter().map(|h| h.map(|x| x.join().unwrap())).collect());
    println!("{laeufe:?}");
    for (saat, [taub, hoert]) in laeufe.iter().enumerate() {
        // Before the first snow, with days left to split wood.
        assert!(taub.0.is_some_and(|t| t < 3 * JAHRESZEIT), "Saat {saat}: keine Warnung vor dem Winter, {taub:?}");
        assert!(hoert.1 == 0 && hoert.2 == 0, "Saat {saat}: trotz Vorsorge {hoert:?}");
    }
    assert!(laeufe.iter().filter(|l| l[0].1 > 24).count() == 3, "Ohne Vorsorge tut es nicht weh: {laeufe:?}");
}
/// All trunks and billets away but these.
fn holz(w: &mut Welt, staemme: u16) {
    for x in [Ware::Stamm, Ware::Brennholz] {
        for b in &mut w.bauten {
            w.buch.rein[x as usize] -= b.lager[x] as i64;
            b.lager[x] = 0;
        }
    }
    w.bauten[0].lager[Ware::Stamm] = staemme;
    w.buch.rein[Ware::Stamm as usize] += staemme as i64;
}
/// Ninety pieces of palisade once took every trunk of two summers, and in winter the ovens were cold.
#[test]
fn der_ofen_kommt_vor_der_mauer() {
    let mut w = Welt::neu(2);
    (w.ohne_vorfaelle, w.wehr_frei) = (true, true);
    holz(&mut w, 2);
    let p = w.ring_vorschlag().unwrap();
    w.befehl(Befehl::Zug { punkte: p, zu: true }).unwrap();
    let bis = |w: &mut Welt, h: f32| while w.stunde() < h { w.schritt() };
    let start = w.stunde();
    bis(&mut w, start + 4.);
    assert_eq!(w.bestand(Ware::Stamm), 2, "die letzten Stämme stecken in der Palisade");
    // Whoever wants this very piece now gets it.
    let id = w.bauten.iter().find(|b| b.art == Art::Mauer && w.land.baeume.iter().all(|x| abstand(x.ort, b.ort) > 5.)).unwrap().id;
    w.befehl(Befehl::Zuerst(id)).unwrap();
    bis(&mut w, start + 8.);
    assert!(w.bau(id).unwrap().fertig(), "zuerst heißt zuerst");
    // And with plenty in store the wall grows without being asked.
    holz(&mut w, 40);
    let fertig = |w: &Welt| w.bauten.iter().filter(|b| b.art == Art::Mauer && b.fertig()).count();
    let vorher = fertig(&w);
    while w.tag() < 1 { w.schritt() }
    bis(&mut w, 12.);
    assert!(fertig(&w) > vorher + 3, "mit vollem Lager wächst sie nicht");
    w.bilanz().unwrap();
}
/// The trunks kept back from the wall are there to be split. The woodcutters went for more instead, because a ring wants so many.
#[test]
fn bei_leerem_holzstapel_wird_erst_gehackt() {
    let mut w = Welt::neu(2);
    (w.ohne_vorfaelle, w.wehr_frei) = (true, true);
    w.zeit += 9. * TAG as f64;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.stelle_hin(Art::Holzfaeller, platz, 0.);
    let p = w.ring_vorschlag().unwrap();
    w.befehl(Befehl::Zug { punkte: p, zu: true }).unwrap();
    holz(&mut w, 3);
    let (vorher, start) = (w.buch.rein[Ware::Brennholz as usize], w.stunde());
    while w.stunde() < start + 6. {
        w.schritt();
    }
    let gehackt = w.buch.rein[Ware::Brennholz as usize] - vorher;
    assert!(gehackt >= 8, "nur {gehackt} Bund gehackt, Stämme im Lager {}", w.bestand(Ware::Stamm));
}
/// In the coldest week thirty trunks lay in the store and not a billet, and every other woodcutter went to fell the next tree.
#[test]
fn bei_leerem_holzstapel_hacken_beide() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.zeit += 13. * TAG as f64;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.stelle_hin(Art::Holzfaeller, platz, 0.);
    holz(&mut w, 12);
    let vorher = w.buch.rein[Ware::Brennholz as usize];
    let start = w.zeit;
    let mut gefaellt = 0;
    while w.zeit < start + TAG as f64 {
        w.schritt();
        gefaellt = gefaellt.max(w.land.baeume.iter().filter(|b| b.gefaellt.is_some_and(|t| t < 60.)).count());
    }
    let gehackt = w.buch.rein[Ware::Brennholz as usize] - vorher;
    assert!(gehackt >= 24, "nur {gehackt} Bund gehackt, {gefaellt} Bäume gefällt, Stämme im Lager {}", w.bestand(Ware::Stamm));
}
/// Six huts stood in a felled wood all summer, and Wendelin counted their axes as if every one had a tree.
#[test]
fn ohne_baum_zaehlt_keine_axt() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    w.zeit += 7. * TAG as f64;
    holz(&mut w, 0);
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    let huetten = [0., 6.].map(|x| w.stelle_hin(Art::Holzfaeller, [platz[0] + x, platz[1]], 0.));
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(4).collect();
    for (k, m) in w.leute.iter_mut().filter(|m| ids.contains(&m.id)).enumerate() {
        (m.arbeit, m.fest) = (Some(huetten[k / 2]), true);
    }
    assert!(w.vorsorge().is_none(), "{:?}: vier Äxte und ein Wald reichen, es fehlen {}", w.vorsorge(), w.holz_fehlt());
    let reviere = huetten.map(|h| w.bau(h).unwrap().revier);
    w.land.baeume.retain(|b| reviere.iter().all(|r| abstand(b.ort, *r) > 45.));
    assert!(w.vorsorge() == Some(not::Vorsorge::Wald(huetten[0])), "{:?}, es fehlen {}, Lage {:?}, Wald {:?}", w.vorsorge(), w.holz_fehlt(), w.lage(huetten[0]), w.anderer_wald(huetten[0]));
    let hin = w.anderer_wald(huetten[0]).unwrap();
    w.befehl(Befehl::Revier(huetten[0], hin)).unwrap();
    assert!(w.land.baeume.iter().any(|b| b.reif() && abstand(b.ort, hin) < bauen::REVIER));
    assert_eq!(w.anderer_wald(huetten[0]), None);
}
/// The woodcutters fell, the others carry: sixty metres with one trunk on the shoulder took them three quarters of the day.
#[test]
fn aus_dem_fernen_wald_tragen_die_anderen() {
    let mut w = Welt::neu(2);
    (w.ohne_vorfaelle, w.offen) = (true, 3);
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    holz(&mut w, 0);
    // The ovens are full, both axes are free.
    w.bauten[0].lager[Ware::Brennholz] = 90;
    w.buch.rein[Ware::Brennholz as usize] += 90;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    let id = w.stelle_hin(Art::Holzfaeller, platz, 0.);
    let wald = |o: Ort| w.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 9.).count();
    let fern = w.land.baeume.iter().map(|b| b.ort).filter(|&o| (52. ..64.).contains(&w.bauten.iter().map(|b| abstand(o, b.ort)).fold(f32::MAX, f32::min))).max_by_key(|&o| wald(o)).unwrap();
    w.bau_mut(id).unwrap().revier = fern;
    while w.tag() < 2 {
        w.schritt();
    }
    let gefaellt = w.land.baeume.iter().filter(|b| b.gefaellt.is_some() && abstand(b.ort, fern) < 25.).count();
    assert!(gefaellt >= 6, "in zwei Tagen nur {gefaellt} Bäume");
    w.bilanz().unwrap();
}
