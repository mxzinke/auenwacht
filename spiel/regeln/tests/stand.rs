//! What a save may look like, and that nobody gets lost on the way.
#[path = "hilfe/altstadt.rs"]
mod altstadt;
use regeln::leute::Tun;
use regeln::*;
use serde_json::{Value, json};

fn stand() -> Value {
    serde_json::from_str(&Welt::neu(1).speichern()).unwrap()
}
fn grund(v: &Value) -> String {
    Welt::laden(&v.to_string()).err().unwrap_or_default()
}
#[test]
fn alter_garten_behaelt_das_baudatum() {
    let mut w = Welt::neu(1);
    let b = w.bauten.iter().find(|b| b.art == Art::Wohnhaus && b.fertig()).unwrap();
    let (id, tuer, seit) = (b.id, b.tuer(), w.zeit);
    w.melde(regeln::welt::Was::Fertig(Art::Wohnhaus), tuer);
    assert_eq!(w.bau(id).unwrap().fertig_seit, None);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(w.bau(id).unwrap().fertig_seit, Some(seit));
    w.meldungen.clear();
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    let bis = seit + TAG as f64;
    while w.zeit < bis {
        w.schritt();
        neu.schritt();
    }
    assert_eq!(neu.bau(id).unwrap().fertig_seit, Some(seit));
    assert!(w.speichern() == neu.speichern());
}

/// Sound JSON with nonsense in it is turned away with a reason, before anything is built from it.
#[test]
fn unsinn_im_stand_wird_abgewiesen() {
    let gut = stand();
    assert_eq!(grund(&gut), "");
    let mit = |was: &[(&str, Value)]| {
        let mut v = gut.clone();
        for (ort, x) in was {
            *v.pointer_mut(ort).unwrap_or_else(|| panic!("{ort} gibt es nicht")) = x.clone();
        }
        v
    };
    let mut schief = gut["land"]["belag"].clone();
    schief[31615] = json!(3);
    let unsinn = [
        ("Belag leer", mit(&[("/land/belag", json!([]))]), "Boden"),
        ("Belag unbekannt", mit(&[("/land/belag", schief)]), "Boden"),
        ("Höhe fehlt", mit(&[("/land/hoehe", json!([0.5]))]), "Boden"),
        ("Gebüsch", mit(&[("/land/zertreten", json!([999999, 0])), ("/gelaende_neu", json!(false))]), "Gebüsch"),
        ("Gebüsch zuletzt", mit(&[("/land/zertreten", json!([0, 999999]))]), "Gebüsch"),
        ("ohne Haus", mit(&[("/haushalte/0/haus", json!(999999)), ("/haushalte/0/glut", json!(0.)), ("/zeit", json!(359.95))]), "Haus"),
        ("ohne Bauten", mit(&[("/bauten", json!([]))]), "Bauten"),
        ("ohne Burg", mit(&[("/bauten/0/art", json!("Lager"))]), "Burg"),
        ("zweimal dasselbe Haus", mit(&[("/bauten/1/id", gut["bauten"][0]["id"].clone())]), "Bauten"),
        ("zweimal derselbe Mensch", mit(&[("/leute/1/id", gut["leute"][0]["id"].clone())]), "Leute"),
        ("Dach ohne Wege", mit(&[("/bauten/2/dach", json!({"fuss": [0., 0.], "blick": [0., 1.], "hoch": 4., "wege": [], "von": 0.7, "bis": 0.9}))]), "Dach"),
        ("im Nirgendwo", mit(&[("/leute/0/ort", json!([1e30, 0.]))]), "Leute"),
        ("ohne Land", mit(&[("/land/gebiete", json!([]))]), "Land"),
        ("Gewerk", mit(&[("/offen", json!(999))]), "Gewerk"),
        ("vor aller Zeit", mit(&[("/zeit", json!(-5.))]), "Zeit"),
        ("Nummern", mit(&[("/naechste", json!(0))]), "Nummer"),
    ];
    for (was, v, wort) in unsinn {
        let g = grund(&v);
        assert!(g.contains(wort), "{was}: „{g}“");
    }
    assert!(!Welt::laden("{\"zeit\": 3").err().unwrap().is_empty());
}
/// A save from a game newer than this one says so and is left alone, even if there is something in it nobody here knows.
#[test]
fn neuere_staende_werden_abgelehnt() {
    let mut v = stand();
    v["fassung"] = json!(200);
    v["neues_feld"] = json!(true);
    assert!(grund(&v).contains("neuer"), "{}", grund(&v));
    v["rang"] = json!("Kaiserpfalz");
    assert!(grund(&v).contains("neuer"), "{}", grund(&v));
}
/// The way round ends where one stands already: he waits, and he is still there afterwards.
#[test]
fn wer_umkehrt_wo_er_steht_geht_nicht_verloren() {
    let mut w = Welt::neu(1);
    (0..10).for_each(|_| w.schritt());
    let id = w.leute[0].id;
    let m = &mut w.leute[0];
    (m.drin, m.ort) = (None, [-1.5, -7.5]);
    m.stelle_stau(3, -1.);
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Geh([-1.5, -6.5])].into());
    w.schritt();
    assert_eq!(w.leute[0].id, id);
    (0..600).for_each(|_| w.schritt());
    assert!(w.wer(id).is_some());
}
/// Saves of the first two builds may hold an empty place where somebody was lost. The village goes on without it.
#[test]
fn ein_leerer_platz_im_stand_faellt_weg() {
    let mut v = stand();
    let mut leer = v["leute"][0].clone();
    let n = v["leute"].as_array().unwrap().len();
    leer["id"] = json!(0);
    v["leute"].as_array_mut().unwrap().push(leer);
    let mut w = Welt::laden(&v.to_string()).unwrap();
    assert!(w.leute.len() == n && w.leute.iter().all(|m| m.id > 0));
    (0..50).for_each(|_| w.schritt());
}

/// The two towns that come with the game were saved when a year had sixteen days. They wake up in the calendar.
#[test]
fn alte_staedte_wachen_in_derselben_jahreszeit_auf() {
    let alt = altstadt::geschrieben();
    let zeit = alt["zeit"].as_f64().unwrap() / TAG as f64;
    let mut w = Welt::laden(&alt.to_string()).unwrap();
    assert_eq!((w.jahr(), w.jahreszeit()), (zeit as u32 / 16, zeit as u32 / 4 % 4), "{}", w.datum());
    assert!((w.stunde() as f64 - zeit.fract() * 24.).abs() < 0.01, "{} Uhr", w.stunde());
    assert_eq!(w.leute.len(), alt["leute"].as_array().unwrap().len());
    // Whoever moved in so many years ago did so as many years ago.
    for (h, v) in w.haushalte.iter().zip(alt["haushalte"].as_array().unwrap()) {
        let (neu, frueher) = ((w.tag() - h.seit.min(w.tag())) as f64 / kalender::JAHR as f64, (zeit.floor() - v["seit"].as_f64().unwrap_or(0.)) / 16.);
        assert!((neu - frueher).abs() < 0.13, "{}: {neu:.2} statt {frueher:.2} Jahre", h.name);
    }
    // Once is enough: what is written now is read as it stands, and life goes on.
    let noch = Welt::laden(&w.speichern()).unwrap();
    assert_eq!((noch.zeit, noch.speichern()), (w.zeit, w.speichern()));
    let morgen = w.tag() + 1;
    while w.tag() < morgen {
        w.schritt();
    }
    assert_eq!(Welt::laden(&w.speichern()).err(), None);
}

/// A long walk across the valley is fine. For three minutes on the same spot
/// with the same destination it is not, see the watcher in hilfe/waechter.rs.
fn zwei_tage(text: &str, name: &str) {
    let mut w = Welt::laden(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let bis = w.zeit + 2. * TAG as f64;
    let mut wege = std::collections::HashMap::new();
    w.bilanz().unwrap();
    while w.zeit < bis {
        w.schritt();
        if w.takt % 10 != 0 {
            continue;
        }
        w.bilanz().unwrap_or_else(|e| panic!("{name}: {e}"));
        for m in &w.leute {
            let ziel = match m.plan().front() {
                Some(Tun::Geh(z) | Tun::Renn(z)) if m.tot().is_none() && m.drin.is_none() && m.gegner.is_none() && !Welt::oben(m) => *z,
                _ => {
                    wege.remove(&m.id);
                    continue;
                }
            };
            let (von, nach, seit) = wege.entry(m.id).or_insert((m.ort, ziel, w.takt));
            if abstand(*von, m.ort) > 4. || abstand(*nach, ziel) > 0.01 {
                (*von, *nach, *seit) = (m.ort, ziel, w.takt);
            }
            assert!(w.takt - *seit < 1800, "{name}: {} steckt bei {:?} auf dem Weg nach {ziel:?} fest", m.id, m.ort);
        }
    }
    w.bilanz().unwrap();
    // A stall that went up in this very step is on the map from the next one on.
    let gleich = (0..3).any(|_| {
        let stand = w.speichern();
        let neu = Welt::laden(&stand).unwrap();
        neu.bilanz().unwrap();
        w.schritt();
        stand == neu.speichern()
    });
    assert!(gleich, "{name}: Speichern und Laden ändert das Dorf");
}

#[test]
fn alte_spielstaende_nach_zwei_tagen() {
    zwei_tage(&altstadt::geschrieben().to_string(), "Dorf");
    for (name, daten) in [
        ("Fassung 0", include_bytes!("alt/vor-kalender.json.zlib").as_slice()),
        ("Fassung 2", include_bytes!("alt/vorrat-2.json.zlib").as_slice()),
        ("Build 9", include_bytes!("alt/lager-9.json.zlib").as_slice()),
    ] {
        let json = miniz_oxide::inflate::decompress_to_vec_zlib(daten).unwrap();
        zwei_tage(std::str::from_utf8(&json).unwrap(), name);
    }
}

/// Only the ledger of pre-calendar villages needs its opening balance corrected.
/// Leave the actual goods and all current ledgers alone.
#[test]
fn altes_warenbuch_uebernimmt_den_vorrat() {
    let mut w = Welt::neu(1);
    w.bauten[0].einlagern(Ware::Waffen, 5);
    w.buch.rein[Ware::Stamm as usize] += 7;
    let da = w.alles();
    let heute = w.speichern();
    assert!(Welt::laden(&heute).unwrap().bilanz().is_err());
    let mut alt: Value = serde_json::from_str(&heute).unwrap();
    alt["fassung"] = json!(2);
    let neu = Welt::laden(&alt.to_string()).unwrap();
    assert_eq!(da, neu.alles());
    neu.bilanz().unwrap();
    assert_eq!(neu.buch.rein[Ware::Waffen as usize], w.buch.rein[Ware::Waffen as usize] + 5);
    assert_eq!(neu.buch.raus[Ware::Stamm as usize], w.buch.raus[Ware::Stamm as usize] + 7);
}

#[test]
fn speichern_gleich_nach_dem_bauauftrag() {
    let mut w = Welt::neu(1);
    let ort = (0..1000).map(|k| [k as f32 % 40. - 20., (k / 40) as f32 + 15.]).find(|&o| w.pruefe(Art::Wohnhaus, o, 0.).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh: 0. }).unwrap();
    let jetzt = w.speichern();
    let neu = Welt::laden(&jetzt).unwrap();
    assert!(jetzt == neu.speichern());
    assert_eq!(w.bauten.len(), neu.bauten.len());
}

/// Even a band that never rested has a place reserved for its fire.
#[test]
fn nach_dem_abzug_ist_der_weg_auch_vor_dem_laden_frei() {
    let mut w = Welt::neu(1);
    let ort = w.versteck();
    assert!(w.karte_frei(ort) && w.rastbar(ort));
    w.ueberfall(ort, 1);
    w.nach_dem_laden();
    assert!(!w.karte_frei(ort));
    let id = w.banden.last().unwrap().id;
    w.leute.retain(|m| m.rolle != leute::Rolle::Raeuber(id));
    for _ in 0..10 {
        w.schritt();
    }
    assert!(w.karte_frei(ort));
    let stand = w.speichern();
    assert!(Welt::laden(&stand).unwrap().speichern() == stand);
}
