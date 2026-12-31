//! Everybody who comes from outside in one row on the meadow, for pictures: what they wear, front and back.
//! cargo run --profile schnell -p regeln --example fremde -- STAND.json OUT.json [X Z]
//! A market day, lived through since the night: fremde STAND.json OUT.json markt DAY(1-16: 4, 8, 12, 16) HOUR. The neighbours' wagon comes on it too.
use regeln::Wer::{self, *};
use regeln::leute::Rolle;
use regeln::*;
use serde_json::{Value, json};

/// Name, who, face as the rules give it.
const ALLE: [(&str, Wer, u8); 19] = [
    ("Krämer Pfiffig", Mann, 200),
    ("Salzfuhrmann Gröbel", Mann, 201),
    ("Tuchhändlerin Seidel", Frau, 202),
    ("Kornhändler Jammer", Mann, 203),
    ("Fiedel-Frieder", Mann, 40),
    ("Bader Beiß", Mann, 47),
    ("Hauptmann a. D. Humpel", Mann, 54),
    ("Bruder Blasius", Mann, 61),
    ("Pilgerin Dauerlauf", Frau, 66),
    ("Hans. Einfach Hans", Mann, 68),
    ("Muhme", Frau, regeln::beistand::MUHME),
    ("Bote von nebenan", Mann, 200),
    ("Eilbote Schleich", Mann, 203),
    ("Fuhrmann", Mann, 200),
    ("Frau Siebenkoffer", Frau, 65),
    ("Baumeister", Mann, regeln::kirche::MEISTERKOPF),
    ("Meister Schnörkel", Mann, 212),
    ("Meisterin Herzele", Frau, 213),
    ("Viehhändler", Mann, regeln::bulle::KOPF),
];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.get(2).is_some_and(|x| x == "markt") {
        return markt(&a);
    }
    let mut w: Value = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let z = |i: usize, sonst: f32| a.get(i).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (x, z) = (z(2, -70.), z(3, -4.));
    let leer = serde_json::to_value({
        let mut m = regeln::leute::Mensch::default();
        m.stelle_leben(1.);
        m
    })
    .unwrap();
    let ab = w["naechste"].as_u64().unwrap() as u32 + 1;
    for (i, (name, wer, gesicht)) in ALLE.into_iter().enumerate() {
        let id = ab + i as u32;
        let rolle = if i < 4 { Rolle::Haendler(id) } else { Rolle::Fremder };
        let mut m = leer.clone();
        for (k, v) in [
            ("id", json!(id)),
            ("name", json!(name)),
            ("wer", json!(wer)),
            ("rolle", json!(rolle)),
            ("gesicht", json!(gesicht)),
            ("ort", json!([x + 1.15 * (i as f32 - 9.), z])),
            ("plan", json!([regeln::leute::Tun::Tu(regeln::leute::Haltung::Stehen, 1e6, regeln::leute::Wirkung::Nichts)])),
        ] {
            m[k] = v;
        }
        w["leute"].as_array_mut().unwrap().push(m);
        println!("{id} {name}");
    }
    w["naechste"] = json!(ab + ALLE.len() as u32);
    w["ohne_vorfaelle"] = json!(true);
    std::fs::write(&a[1], w.to_string()).unwrap();
}
fn markt(a: &[String]) {
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let (tag, stunde): (u32, f32) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    w.ohne_vorfaelle = true;
    w.haendler.clear();
    w.leute.retain(|m| !matches!(m.rolle, Rolle::Haendler(_)));
    let heute = w.tag();
    let hin = kalender::naechster(heute, (tag + kalender::JAHR - 1) % kalender::JAHR);
    w.zeit = (hin as f64 + 2.5 / 24.) * TAG as f64;
    w.taler += 900;
    println!("{:?}", w.befehl(regeln::befehl::Befehl::Fuhre(Ware::Stein)));
    if let Some(b) = &mut w.nachbarfuhre.da {
        b.kommt = hin;
    }
    while w.tag() == hin && w.stunde() < stunde {
        w.schritt();
    }
    for m in w.leute.iter().filter(|m| m.rolle != Rolle::Dorf && !matches!(m.rolle, Rolle::Raeuber(_))) {
        println!("{} {} {:.1?} {:?} {:?}", m.id, m.name, m.ort, m.haltung, m.plan().front());
    }
    println!("Tag {} {:.1} Uhr", w.im_jahr() + 1, w.stunde());
    std::fs::write(&a[1], w.speichern()).unwrap();
}
