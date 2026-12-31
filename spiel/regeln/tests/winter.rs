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
    while w.tag() < kalender::JAHR {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
            // Who listens also answers when the wood runs low in the middle of the winter.
            if folgt {
                spieler::winter::wirtschafte(&mut w, spieler::winter::Wirt::Umsichtig);
            }
            // One comes with the forester's hut by itself: who wants to be cold has to send it away.
            for b in w.bauten.iter().filter(|b| hacker == 0 && b.art == Art::Holzfaeller && !b.abriss()).map(|b| b.id).collect::<Vec<_>>() {
                w.befehl(Befehl::Abriss(b)).unwrap();
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        fort += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Tot(_, Tod::Kaelte) | Was::Wegzug(_))).count();
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            stunden += w.haushalte.iter().filter(|h| h.kalt() >= 1.).count();
            warnung = warnung.or_else(|| w.vorsorge().map(|_| w.tag()));
        }
    }
    (warnung, stunden, fort)
}
#[test]
fn wer_auf_die_warnung_hoert_friert_nicht() {
    let laeufe: Vec<_> = std::thread::scope(|s| {
        (0..4)
            .map(|k| [(0, false), (1, true)].map(|(n, folgt)| s.spawn(move || winter(k, n, folgt))))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.map(|x| x.join().unwrap()))
            .collect()
    });
    println!("{laeufe:?}");
    for (saat, [taub, hoert]) in laeufe.iter().enumerate() {
        // Before the first snow, with days left to split wood.
        assert!(taub.0.is_some_and(|t| t < kalender::im_jahre(0, kalender::WINTER)), "Saat {saat}: keine Warnung vor dem Winter, {taub:?}");
        // One hearth that goes out for a night because the log is still on its way is no want.
        assert!(hoert.1 <= 8 && hoert.2 == 0, "Saat {saat}: trotz Vorsorge {hoert:?}");
    }
    assert!(laeufe.iter().filter(|l| l[0].1 > 24).count() == 4, "Ohne Vorsorge tut es nicht weh: {laeufe:?}");
}
/// All trunks and billets away but these.
fn holz(w: &mut Welt, staemme: u16) {
    for x in [Ware::Stamm, Ware::Brennholz] {
        for b in &mut w.bauten {
            w.buch.rein[x as usize] -= b.lager()[x] as i64;
            b.stelle_lager(x, 0);
        }
    }
    w.bauten[0].stelle_lager(Ware::Stamm, staemme);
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
    let bis = |w: &mut Welt, h: f32| {
        while w.stunde() < h {
            w.schritt()
        }
    };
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
    while w.tag() < 1 {
        w.schritt()
    }
    bis(&mut w, 12.);
    assert!(fertig(&w) > vorher + 3, "mit vollem Lager wächst sie nicht");
    w.bilanz().unwrap();
}
/// The trunks kept back from the wall are there to be split. The woodcutters went for more instead, because a ring wants so many.
#[test]
fn bei_leerem_holzstapel_wird_erst_gehackt() {
    let mut w = Welt::neu(2);
    (w.ohne_vorfaelle, w.wehr_frei) = (true, true);
    w.zeit += kalender::im_jahre(0, kalender::am(9, 8)) as f64 * TAG as f64;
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
    // One trunk more or less is four billets, so many valleys count together. Over 240 they split 23 a day.
    const TAELER: u64 = 48;
    let gehackt: Vec<i64> = std::thread::scope(|s| {
        let faeden: Vec<_> = (0..4).map(|f| s.spawn(move || (1..=TAELER).filter(|n| n % 4 == f).map(hacktag).collect::<Vec<_>>())).collect();
        faeden.into_iter().flat_map(|f| f.join().unwrap()).collect()
    });
    let schnitt = gehackt.iter().sum::<i64>() as f32 / TAELER as f32;
    assert!(schnitt >= 20., "nur {schnitt} Bund am Tag gehackt: {gehackt:?}");
}
fn hacktag(saat: u64) -> i64 {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.zeit += kalender::im_jahre(0, kalender::am(12, 24)) as f64 * TAG as f64;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    w.stelle_hin(Art::Holzfaeller, platz, 0.);
    holz(&mut w, 12);
    let (vorher, start) = (w.buch.rein[Ware::Brennholz as usize], w.zeit);
    while w.zeit < start + TAG as f64 {
        w.schritt();
    }
    w.buch.rein[Ware::Brennholz as usize] - vorher
}
/// Six huts stood in a felled wood all summer, and Wendelin counted their axes as if every one had a tree.
#[test]
fn ohne_baum_zaehlt_keine_axt() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    w.zeit += kalender::im_jahre(0, kalender::am(7, 25)) as f64 * TAG as f64;
    holz(&mut w, 0);
    // Some of the winter's need is stacked already, the axes make the rest.
    w.bauten[0].einlagern(Ware::Brennholz, 160);
    w.buch.rein[Ware::Brennholz as usize] += 160;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    let huetten = [0., 6.].map(|x| w.stelle_hin(Art::Holzfaeller, [platz[0] + x, platz[1]], 0.));
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(4).collect();
    for (k, m) in w.leute.iter_mut().filter(|m| ids.contains(&m.id)).enumerate() {
        (m.arbeit, m.fest) = (Some(huetten[k / 2]), true);
    }
    assert!(w.vorsorge().is_none(), "{:?}: vier Äxte und ein Wald reichen, es fehlen {}", w.vorsorge(), w.holz_fehlt());
    let reviere = huetten.map(|h| w.bau(h).unwrap().revier);
    w.land.baeume.retain(|b| reviere.iter().all(|r| abstand(b.ort, *r) > 45.));
    assert!(
        w.vorsorge() == Some(not::Vorsorge::Wald(huetten[0])),
        "{:?}, es fehlen {}, Lage {:?}, Wald {:?}",
        w.vorsorge(),
        w.holz_fehlt(),
        w.lage(huetten[0]),
        w.anderer_wald(huetten[0])
    );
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
    w.bauten[0].stelle_lager(Ware::Brennholz, 90);
    w.buch.rein[Ware::Brennholz as usize] += 90;
    let platz = (0..4000).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| w.pruefe(Art::Forsthuette, o, 0.).is_ok()).unwrap();
    let id = w.stelle_hin(Art::Holzfaeller, platz, 0.);
    let wald = |o: Ort| w.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 9.).count();
    let fern = w
        .land
        .baeume
        .iter()
        .map(|b| b.ort)
        .filter(|&o| (52. ..64.).contains(&w.bauten.iter().map(|b| abstand(o, b.ort)).fold(f32::MAX, f32::min)))
        .max_by_key(|&o| wald(o))
        .unwrap();
    w.bau_mut(id).unwrap().revier = fern;
    while w.tag() < 2 {
        w.schritt();
    }
    let gefaellt = w.land.baeume.iter().filter(|b| b.gefaellt.is_some() && abstand(b.ort, fern) < 25.).count();
    assert!(gefaellt >= 6, "in zwei Tagen nur {gefaellt} Bäume");
    w.bilanz().unwrap();
}
#[test]
fn etwa_jeder_dritte_ist_streng_und_nie_der_erste() {
    for saat in 0..40 {
        let v: Vec<bool> = (0..31).map(|j| regeln::winter::faellig(saat, j)).collect();
        assert!(!v[0] && v.iter().filter(|x| **x).count() == 10, "Saat {saat}: {v:?}");
        assert!(v.windows(2).all(|x| !(x[0] && x[1])), "Saat {saat}: zwei hintereinander");
    }
}
/// A market town on the last day before autumn, in a year that will end hard.
fn vor_dem_herbst(rang: wunsch::Rang) -> Welt {
    let mut w = Welt::neu(7);
    w.ohne_vorfaelle = true;
    let jahr = (1..4).find(|&j| regeln::winter::faellig(w.saat, j)).unwrap();
    w.rang = rang;
    w.zeit = kalender::im_jahre(jahr, 0) as f64 * TAG as f64 + 9. * 45.;
    let voll = |w: &mut Welt| {
        for (x, n) in [(Ware::Brot, 60), (Ware::Fisch, 40), (Ware::Kohl, 40), (Ware::Brennholz, 80)] {
            w.bauten[0].einlagern(x, n);
            w.buch.rein[x as usize] += n as i64;
        }
    };
    voll(&mut w);
    let ende = kalender::naechster(w.tag(), kalender::HERBST) - 1;
    while w.tag() < ende {
        w.schritt();
    }
    voll(&mut w);
    w
}
#[test]
fn der_herbst_sagt_den_strengen_winter_an() {
    let mut w = vor_dem_herbst(wunsch::Rang::Marktflecken);
    let herbst = kalender::im_jahre(w.jahr(), kalender::HERBST);
    assert!(!w.strenger_winter() && w.gaensezug().next().is_none());
    let (mut ziehen, mut gesagt, mut holz, mut spur, mut eis) = (0, None, [0f32; 2], 0, 0f32);
    let mut mild = 0f32;
    while w.tag() < herbst + 2 * JAHRESZEIT {
        w.schritt();
        if w.zeit as u64 % 45 != 0 {
            continue;
        }
        ziehen += (w.tag() == herbst) as usize * w.gaensezug().count();
        if w.meldungen.iter().any(|m| m.was == Was::Gaense) {
            gesagt = gesagt.or(Some(w.tag()));
        }
        if w.tag() == herbst + JAHRESZEIT + JAHRESZEIT / 2 {
            (holz[0], eis) = (holz[0].max(w.heizbedarf()), eis.max(w.eis.dick));
            mild = mild.max(w.himmel().eis(w.zeit, 1.).dick);
        }
        spur = spur.max(w.winter.faehrte.len());
        assert!(w.winter.faehrte.iter().all(|p| w.land.y(*p) > 0.), "Pfoten im See");
    }
    holz[1] = 2.;
    assert!(ziehen > 0 && gesagt == Some(herbst), "Gänse {ziehen}, gesagt {gesagt:?}");
    assert!(holz[0] > 1.3 * holz[1], "mehr Holz: {holz:?}");
    assert!(eis > mild + 5., "dickeres Eis: {eis} gegen {mild}");
    assert!(spur >= 20, "keine Fährte");
    // Spring comes all the same.
    let mai = w.tag() + JAHRESZEIT;
    while w.tag() < mai {
        w.schritt();
    }
    assert!(!w.strenger_winter() && w.eis.dick == 0. && w.winter.faehrte.is_empty());
}
#[test]
fn ein_dorf_bleibt_verschont() {
    let mut w = vor_dem_herbst(wunsch::Rang::Dorf);
    while w.im_jahr() < kalender::WINTER + 1 {
        w.schritt();
        assert!(!w.strenger_winter() && w.gaensezug().next().is_none());
    }
}
/// Nineteen families froze beside a hundred and thirty trunks, because splitting was the woodcutter's business.
#[test]
fn neben_vollen_stapeln_friert_keine_familie_lange() {
    let tag = |saat: u64, staemme: u16| {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        w.zeit += kalender::im_jahre(0, kalender::am(12, 24)) as f64 * TAG as f64;
        holz(&mut w, staemme);
        let (vorher, start) = (w.buch.rein[Ware::Brennholz as usize], w.zeit);
        while w.zeit < start + 1.5 * TAG as f64 {
            w.schritt();
        }
        w.bilanz().unwrap();
        assert!(w.bauten.iter().all(|b| b.art != Art::Holzfaeller));
        let kalt = w.haushalte.iter().map(|h| h.kalt()).sum::<f32>() / w.haushalte.len() as f32;
        (w.buch.rein[Ware::Brennholz as usize] - vorher, kalt)
    };
    let (mut mit, mut ohne) = (0., 0.);
    for saat in 1..=8 {
        let ((bund, kalt), (nichts, frost)) = (tag(saat, 40), tag(saat, 0));
        println!("Tal {saat}: {bund} Bund, Kälte {kalt:.2} statt {frost:.2}");
        assert!(bund >= nichts + 12, "Tal {saat}: {bund} und {nichts} Bund am Hackklotz");
        (mit, ohne) = (mit + kalt / 8., ohne + frost / 8.);
    }
    assert!(mit < 0.6 * ohne, "Kälte {mit} gegen {ohne}");
}
