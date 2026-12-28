//! The other lordships, and what a Rotte does when one clicks somewhere.
use regeln::herrschaft::platz::{Landstrich, Platz};
use regeln::herrschaft::rotte::{Auftrag, Klick, Macht, Rottenbefehl, Stand, Truppenart, aussicht};
use regeln::herrschaft::ziele::Grossziel;
use regeln::herrschaft::{Herrschaften, Seite};
use regeln::leute::Rolle;
use regeln::*;

fn plaetze() -> Vec<Platz> {
    vec![
        Platz { ort: [-66., -62.], dreh: 0.8, strich: Landstrich::Flussaue, gebiete: vec![2], dorf: None },
        Platz { ort: [68., -58.], dreh: -0.8, strich: Landstrich::Karst, gebiete: vec![3], dorf: None },
    ]
}
fn land(saat: u64, huegel: Option<Ort>) -> Welt {
    let mut w = Welt::probeland(saat, huegel);
    w.herrschaften_gruenden(&plaetze(), false);
    w
}
fn waffen(w: &mut Welt, n: u16) {
    let burg = w.bauten[0].id;
    w.bau_mut(burg).unwrap().lager[Ware::Waffen] += n;
    w.buch.rein[Ware::Waffen as usize] += n as i64;
}
/// More grown people than the village has at the start.
fn volk(w: &mut Welt, familien: usize) {
    let haus = w.bauten[0].id;
    (0..familien).for_each(|_| w.familie_hin(3, haus));
}
fn bis(w: &mut Welt, sekunden: f32, mut fertig: impl FnMut(&Welt) -> bool) -> bool {
    for _ in 0..(sekunden / SCHRITT) as usize {
        w.schritt();
        if fertig(w) {
            return true;
        }
    }
    false
}
fn stunde(w: &mut Welt, h: f32) {
    while !(h..h + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
}
fn stelle_auf(w: &mut Welt, art: Truppenart, zahl: u8) -> u32 {
    w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl, zwang: u8::MAX })).unwrap();
    let id = w.unsere_rotten().last().unwrap().id;
    assert!(bis(w, 300., |w| w.rotte(id).unwrap().stand == Stand::Bereit), "{art:?} steht nicht: {:?}", w.rotte(id).unwrap().stand);
    id
}
fn ziel(w: &mut Welt, r: u32, k: Klick) {
    w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(r, k))).unwrap();
}

/// A land without lordships is the land it was, and an old save knows nothing of them.
#[test]
fn alte_staende_haben_keine_gegner() {
    let w = Welt::neu(3);
    assert!(w.herrschaften.liste.is_empty() && w.herrschaften.rotten.is_empty());
    let mut v: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    v.as_object_mut().unwrap().remove("herrschaften");
    let mut alt = Welt::laden(&v.to_string()).unwrap();
    (0..600).for_each(|_| alt.schritt());
    assert!(alt.herrschaften.liste.is_empty());
    assert_eq!(serde_json::to_string(&Herrschaften::default()).unwrap(), serde_json::to_string(&alt.herrschaften).unwrap());
}
/// Every one of them is somebody, has a village on dry land, and none of its houses stands in another.
#[test]
fn jede_herrschaft_ist_jemand() {
    for saat in 0..6 {
        let mut w = Welt::neu(saat);
        w.herrschaften_gruenden(&plaetze(), false);
        let [a, b] = &w.herrschaften.liste[..] else { panic!() };
        assert!(a.name != b.name && a.wappen.figur != b.wappen.figur && a.wappen.tuch[0] != b.wappen.tuch[0] && a.wesen.ziel != b.wesen.ziel);
        for h in &w.herrschaften.liste {
            assert!(!h.haus.herr.name.is_empty() && h.haus.kinder.len() <= 3 && h.haus.herr.alter >= 30);
            assert!(h.buch.heer() >= 2 && h.buch.heer() <= 6, "{} Leute, {} im Heer", h.buch.einwohner, h.buch.heer());
            let art = |a: Art| h.dorf.bauten.iter().filter(|b| b.art == a).count();
            assert_eq!(art(Art::Burg), 1);
            assert!(art(Art::Wohnhaus) >= 2, "Saat {saat}, {}: nur {} Häuser", h.name, art(Art::Wohnhaus));
            for x in &h.dorf.bauten {
                assert!(w.fremder_bau(x.id).is_some_and(|f| f.0 == h.nr) && w.bau(x.id).is_none());
                assert!(!w.land.nass(x.ort));
                assert!(!w.fremde_bauten().any(|y| y.id != x.id && y.drin(x.ort, 0.)), "{:?} steht in einem anderen Haus", x.art);
            }
        }
    }
}
/// Far away they are a page in a book. Whoever comes near meets people, by day and by night, and they are gone again afterwards.
#[test]
fn leute_gibt_es_nur_in_der_naehe() {
    // Farther off than our own people ever walk.
    let mut w = Welt::probeland(4, None);
    let [a, b] = plaetze().try_into().ok().unwrap();
    w.herrschaften_gruenden(&[Platz { ort: [-104., -100.], ..a }, Platz { ort: [104., -100.], ..b }], false);
    let nachbarn = |w: &Welt, h: u8| w.leute.iter().filter(|m| m.rolle == Rolle::Nachbar(h)).count();
    let vorher = w.speichern().len();
    w.herrschaften.schaut = Some([80., -70.]);
    assert!(bis(&mut w, 3., |w| w.herrschaften.liste[1].dorf.da));
    let da = nachbarn(&w, 1);
    assert!(da >= 12 && nachbarn(&w, 0) == 0, "{da}");
    stunde(&mut w, 10.);
    let draussen = w.leute.iter().filter(|m| m.rolle == Rolle::Nachbar(1) && m.drin.is_none()).count();
    assert!(draussen * 2 > da, "am Vormittag nur {draussen} von {da} draußen");
    stunde(&mut w, 1.);
    let draussen = w.leute.iter().filter(|m| m.rolle == Rolle::Nachbar(1) && m.drin.is_none()).count();
    assert!((1..=5).contains(&draussen), "nachts {draussen} draußen");
    w.bilanz().unwrap();
    w.herrschaften.schaut = None;
    assert!(bis(&mut w, 3., |w| !w.herrschaften.liste[1].dorf.da));
    assert_eq!(nachbarn(&w, 1), 0);
    assert!(w.speichern().len() < vorher * 2);
}
/// Calling people up costs weapons and hands. Nothing is conjured on the way there or back.
#[test]
fn aufstellen_und_aufloesen() {
    let mut w = land(4, None);
    volk(&mut w, 4);
    stunde(&mut w, 8.);
    let auf = |art, zahl| Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl, zwang: u8::MAX });
    assert_eq!(w.befehl(auf(Truppenart::Spiess, 5)), Err(bauen::Nein::Waffen));
    assert_eq!(w.befehl(auf(Truppenart::Spiess, 3)), Err(bauen::Nein::Gesperrt));
    waffen(&mut w, 5);
    let r = stelle_auf(&mut w, Truppenart::Spiess, 5);
    assert_eq!(w.freie_waffen(), 0);
    assert_eq!(w.dorf().filter(|m| m.waffe).count(), 5);
    assert!(w.leute.iter().filter(|m| m.rotte == Some(r)).all(|m| m.arbeit.is_none() && w.bewaffnet(m)));
    w.bilanz().unwrap();
    // Forks need nothing.
    let g = stelle_auf(&mut w, Truppenart::Landsturm, 4);
    let text = w.speichern();
    let mut w = Welt::laden(&text).unwrap();
    assert_eq!(w.unsere_rotten().count(), 2);
    for r in [r, g] {
        w.befehl(Befehl::Rotte(Rottenbefehl::Aufloesen(r))).unwrap();
    }
    assert_eq!(w.unsere_rotten().count(), 0);
    w.bilanz().unwrap();
    assert!(bis(&mut w, 200., |w| w.freie_waffen() == 5), "{} Waffen im Lager", w.freie_waffen());
    assert!(w.dorf().all(|m| !m.waffe && m.rotte.is_none()));
    w.bilanz().unwrap();
}
/// The guards of the towers are a Rotte without anybody's doing.
#[test]
fn wachen_sind_eine_rotte() {
    let mut w = land(4, None);
    let t = w.stelle_hin(Art::Wachturm, [22., 22.], 0.);
    w.bau_mut(t).unwrap().lager[Ware::Waffen] += 2;
    w.buch.rein[Ware::Waffen as usize] += 2;
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).take(2).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(t), true));
    stunde(&mut w, 12.);
    let r = w.unsere_rotten().next().unwrap();
    assert_eq!((r.art, r.im_dienst()), (Truppenart::Wache, false));
    assert!(ids.iter().all(|i| r.leute.contains(i)), "{ids:?} fehlen in {:?}", r.leute);
    let id = r.id;
    ziel(&mut w, id, Klick::Boden([30., 50.]));
    assert!(bis(&mut w, 120., |w| w.rotte(id).unwrap().stand == Stand::Haelt), "{:?}", w.rotte(id).unwrap().stand);
    bis(&mut w, 15., |_| false);
    assert!(ids.iter().all(|&i| abstand(w.wer(i).unwrap().ort, [30., 50.]) < 6.));
    w.befehl(Befehl::Rotte(Rottenbefehl::Zurueck(id))).unwrap();
    assert!(bis(&mut w, 120., |w| !w.rotte(id).unwrap().im_dienst()));
}
/// What is clicked decides what they do.
#[test]
fn das_ziel_bestimmt_den_befehl() {
    let mut w = land(4, None);
    volk(&mut w, 3);
    stunde(&mut w, 9.);
    let r = stelle_auf(&mut w, Truppenart::Landsturm, 5);
    w.herrschaften.schaut = Some([60., -50.]);
    bis(&mut w, 2., |_| false);
    let h = &w.herrschaften.liste[1];
    let haus = |a: Art| h.dorf.bauten.iter().find(|b| b.art == a).unwrap().id;
    let mann = w.leute.iter().find(|m| m.rolle == Rolle::Nachbar(1) && m.waffe).unwrap().id;
    assert_eq!(w.rottenziel(r, Klick::Mensch(mann)), Ok(Auftrag::Angreifen(mann)));
    assert_eq!(w.rottenziel(r, Klick::Bau(haus(Art::Burg))), Ok(Auftrag::Belagern(haus(Art::Burg))));
    assert_eq!(w.rottenziel(r, Klick::Bau(haus(Art::Bauernhof))), Ok(Auftrag::Pluendern(haus(Art::Bauernhof))));
    assert!(matches!(w.rottenziel(r, Klick::Boden([10., 40.])), Ok(Auftrag::Halten(_))));
    let eigen = w.dorf().find(|m| m.id != 0).unwrap().id;
    assert!(w.rottenziel(r, Klick::Mensch(eigen)).is_err());
    assert!(w.rottenziel(9999, Klick::Boden([10., 40.])).is_err());
}
/// Told to hold a hill, they stand on top of it.
#[test]
fn ein_huegel_wird_oben_gehalten() {
    let mut w = land(4, Some([4., 66.]));
    volk(&mut w, 3);
    stunde(&mut w, 9.);
    let r = stelle_auf(&mut w, Truppenart::Landsturm, 6);
    ziel(&mut w, r, Klick::Boden([4., 61.]));
    assert!(bis(&mut w, 160., |w| w.rotte(r).unwrap().stand == Stand::Haelt));
    // The last ones are still on their way up. Once all of them are there nobody comes down again.
    let hoch = |w: &Welt| w.rottenleute(w.rotte(r).unwrap()).map(|m| w.land.y(m.ort)).fold(f32::MAX, f32::min);
    let wo = |w: &Welt| w.rottenleute(w.rotte(r).unwrap()).map(|m| (m.id, m.ort, w.land.y(m.ort), m.haltung)).collect::<Vec<_>>();
    let ab = w.zeit;
    assert!(bis(&mut w, 60., |w| hoch(w) > 4.8), "nicht alle kommen hinauf: Platz {:?}, {:?}", w.rotte(r).unwrap().platz, wo(&w));
    println!("alle oben nach {:.0} s", w.zeit - ab);
    let mut tief = f32::MAX;
    bis(&mut w, 60., |w| {
        tief = tief.min(hoch(w));
        false
    });
    assert!(tief > 4.8, "einer geht wieder auf {tief} m hinunter: {:?}", wo(&w));
}
/// Eight with spears against a village of three or four soldiers: they walk there and drive them into their castle or fall trying.
/// Somebody has won in the end, and not everybody is dead.
#[test]
fn ein_angriff_hat_ein_ende() {
    let (mut siege, mut tote) = (0, 0);
    for saat in 0..4 {
        let mut w = land(saat, None);
        volk(&mut w, 5);
        waffen(&mut w, 12);
        stunde(&mut w, 7.);
        let s = stelle_auf(&mut w, Truppenart::Spiess, 8);
        let b = stelle_auf(&mut w, Truppenart::Bogen, 4);
        let burg = w.herrschaften.liste[0].dorf.bauten.iter().find(|b| b.art == Art::Lager).unwrap().id;
        ziel(&mut w, s, Klick::Bau(burg));
        ziel(&mut w, b, Klick::Bau(burg));
        let vorher = w.herrschaften.liste[0].buch.einwohner;
        let ende = bis(&mut w, 700., |w| {
            let da: Vec<_> = [s, b].iter().filter_map(|&r| w.rotte(r)).collect();
            da.iter().all(|r| r.stand == Stand::Fertig || !r.im_dienst())
        });
        let stand: Vec<_> = [s, b].iter().filter_map(|&r| w.rotte(r)).map(|r| (r.stand, r.auftrag, r.leute.len(), r.herz)).collect();
        assert!(ende, "Saat {saat}: {stand:?}");
        let gefallen = vorher - w.herrschaften.liste[0].buch.einwohner;
        siege += w.rotte(s).is_some_and(|r| r.stand == Stand::Fertig) as u32;
        tote += gefallen as u32;
        assert!(gefallen < 0.4 * vorher, "Saat {saat}: {gefallen} von {vorher} drüben sind tot");
        assert!(w.gunst_von(0, Seite::Wir) < -0.5);
        w.bilanz().unwrap();
        Welt::laden(&w.speichern()).unwrap();
    }
    assert!(siege >= 3 && tote > 0, "{siege} von 4 gewonnen, {tote} Tote drüben");
}
/// Robbers are dealt with as ever, only that one can also point a Rotte at them.
#[test]
fn eine_rotte_geht_auf_raeuber() {
    let mut w = land(4, None);
    volk(&mut w, 4);
    waffen(&mut w, 6);
    stunde(&mut w, 18.);
    let r = stelle_auf(&mut w, Truppenart::Spiess, 6);
    w.geschichte.ueberfaelle = 3;
    stunde(&mut w, 22.);
    w.ueberfall([20., 40.], 4);
    let raeuber = |w: &Welt| w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot.is_none()).map(|m| m.id).collect::<Vec<_>>();
    let erster = raeuber(&w)[0];
    ziel(&mut w, r, Klick::Mensch(erster));
    assert!(bis(&mut w, 300., |w| raeuber(w).is_empty() || w.banden.iter().all(|b| b.flieht)), "die Räuber sind noch da");
    w.bilanz().unwrap();
}
/// The books: nobody starves in peace, they grow slowly, and never have more soldiers than weapons or a sixth of the grown-ups.
#[test]
fn das_kontobuch_geht_auf() {
    use regeln::herrschaft::buch::*;
    for strich in Landstrich::ALLE {
        let mut w = land(7, None);
        w.herrschaften_gruenden(&[Platz { strich, ..plaetze()[0].clone() }], true);
        let h = &mut w.herrschaften.liste[0];
        let beginn = h.buch.einwohner;
        for tag in 0..6 * 4 * JAHRESZEIT {
            h.buch.ein_tag(&h.wesen, Tag { jahreszeit: (tag / JAHRESZEIT % 4) as usize, strich, sorge: 0. });
            let b = &h.buch;
            assert!(b.heer() <= b.waffen && b.heer() as f32 <= b.erwachsene() * HEER + 0.5);
            assert!(b.hunger < 4, "{strich:?}, Tag {tag}: {b:?}");
        }
        assert!(h.buch.einwohner > beginn * 1.1 && h.buch.einwohner < 140., "{strich:?}: {beginn} -> {}", h.buch.einwohner);
    }
}
#[test]
fn doppelt_so_viele_gewinnen_fast_immer() {
    let m = |koepfe, lage| Macht { koepfe, kraft: 1., lage };
    assert_eq!(aussicht(m(5., 1.), m(5., 1.)), 0.5);
    assert!(aussicht(m(8., 1.), m(4., 1.)) > 0.95);
    assert!((0.6..0.9).contains(&aussicht(m(6., 1.), m(5., 1.))) && aussicht(m(5., 1.), m(5., 2.)) < 0.2);
}
/// The great aims can be looked up from the first day on.
#[test]
fn grosse_ziele_sind_bedingungen() {
    let mut w = land(4, None);
    for z in Grossziel::ALLE {
        let b = w.grossziel(z);
        assert!(!b.is_empty() && b.iter().any(|b| b.ist < b.soll), "{z:?}");
    }
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    assert!(w.grossziel(Grossziel::Landesherr).iter().all(|b| b.ist >= b.soll));
    stunde(&mut w, 5.);
    assert_eq!(w.herrschaften.erreicht, [Grossziel::Landesherr]);
}
/// Whoever is far away costs nothing worth mentioning.
#[test]
fn ferne_doerfer_kosten_fast_nichts() {
    let mut w = land(4, None);
    let mut ohne = Welt::probeland(4, None);
    for x in [&mut w, &mut ohne] {
        (0..200).for_each(|_| x.schritt());
    }
    let zeit = |w: &mut Welt| {
        let t = std::time::Instant::now();
        (0..3000).for_each(|_| w.schritt());
        t.elapsed().as_secs_f64() / 3000. * 1000.
    };
    let mehr = (0..3).map(|_| zeit(&mut w) - zeit(&mut ohne)).fold(f64::MAX, f64::min);
    assert!(mehr < 0.3, "{mehr} ms je Schritt");
}
/// The lords of a wide land sit where the land has their seats, and own what it says is theirs.
#[test]
fn im_grossen_land_sitzen_herren() {
    let mut w = Welt::gross_gegruendet(5003, &regeln::gruendung::Aufbruch::vorschlag(5003));
    w.sitze_beziehen(false);
    let liste = &w.herrschaften.liste;
    assert!(liste.len() >= 2, "nur {} Herren", liste.len());
    for h in liste {
        let s = &w.land.orte.sitze[h.nr as usize + 1];
        let haeuser = h.dorf.bauten.iter().filter(|b| b.wehr.is_none()).count();
        println!("{} auf {:?}: {} Gebiete, {haeuser} Häuser, {} Bauten", h.name, s.boden, h.gebiete.len(), h.dorf.bauten.len());
        assert_eq!((&h.name, h.wesen.mangel), (&s.name, s.mangel));
        assert!(!h.gebiete.is_empty() && h.gebiete.iter().all(|&g| w.land.besitzer(g) == s.besitzer));
        assert!(haeuser >= 4, "{} hat nur {haeuser} Häuser", h.name);
    }
}
/// They come with something to decide, never two at once, and what we answer stands in their book.
#[test]
fn nachbarn_fragen_und_merken_sich_die_antwort() {
    use regeln::gelegenheit::Fall;
    let mut w = Welt::neu(5);
    w.herrschaften_gruenden(&plaetze(), true);
    w.taler = 30;
    let (mut gefragt, mut gemerkt) = (vec![], 0);
    while w.tag() < 9 {
        w.schritt();
        let Some(g) = w.gelegenheiten().iter().find(|g| matches!(g.was, Fall::Herrschaft(_))).cloned() else { continue };
        let name = g.namen.split('|').nth(1).unwrap().to_string();
        let nr = w.herrschaften.liste.iter().position(|h| h.name == name).expect("niemand heißt so");
        let vorher = w.gunst_von(nr as u8, Seite::Wir);
        assert!(!gefragt.contains(&g.was), "{:?} kam zweimal", g.was);
        gefragt.push(g.was);
        // The first way always is one they remember, if the stores allow it; else the one that costs nothing.
        let k = (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(&g, k)).unwrap();
        w.befehl(Befehl::Urteil { frage: g.id, weg: k }).unwrap();
        gemerkt += (w.gunst_von(nr as u8, Seite::Wir) != vorher) as usize;
        w.bilanz().unwrap();
    }
    println!("{gefragt:?}, gemerkt {gemerkt}");
    assert!(gefragt.len() >= 2 && gemerkt >= 1, "{gefragt:?}, gemerkt {gemerkt}");
}
