//! What a save may look like, and that nobody gets lost on the way.
use regeln::leute::Tun;
use regeln::*;
use serde_json::{Value, json};

fn stand() -> Value {
    serde_json::from_str(&Welt::neu(1).speichern()).unwrap()
}
fn grund(v: &Value) -> String {
    Welt::laden(&v.to_string()).err().unwrap_or_default()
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
    (m.drin, m.ort, m.rest, m.stau) = (None, [-1.5, -7.5], -1., 3);
    m.pfad.clear();
    m.plan = [Tun::Geh([-1.5, -6.5])].into();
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
