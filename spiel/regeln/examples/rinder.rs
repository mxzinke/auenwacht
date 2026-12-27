//! Puts the bull and three calves on the first pasture of a save, for pictures.
//! cargo run --release -p regeln --example rinder -- STAND.json OUT.json
use serde_json::{Value, json};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w: Value = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let b = w["bauten"].as_array().unwrap().iter().find(|b| b["art"] == "Weide").expect("no pasture").clone();
    let zahl = |v: &Value| v.as_f64().unwrap();
    let (x, z, (s, c)) = (zahl(&b["ort"][0]), zahl(&b["ort"][1]), zahl(&b["dreh"]).sin_cos());
    let gang = |p: f64, q: f64, blick: f64| json!({"ort": [x + p * c + q * s, z - p * s + q * c], "blick": blick, "tempo": 0., "weg": [], "noch": 30.});
    let tag = (zahl(&w["zeit"]) / regeln::TAG as f64) as u32;
    let kalb = |id: u32, g: Value| json!({"id": id, "gang": g, "tag": tag, "folgt": null});
    w["vieh"] = json!({
        "bulle": {"name": 4, "weide": b["id"], "gang": gang(-1.5, 0.2, 1.), "lage": "Weide", "unruhe": 0., "faenger": [], "halte": 0, "scheut": 0, "ausfluege": 0},
        "kaelber": [kalb(1, gang(0.2, 4.6, 2.)), kalb(2, gang(-4.2, 3.9, 0.5)), kalb(3, gang(2., 2.4, 4.))],
        "verdient": 0, "haendler": null, "naechste": 4, "traechtig": 0.
    });
    std::fs::write(&a[1], w.to_string()).unwrap();
    println!("pasture {} at {x:.1} {z:.1}", b["id"]);
}
