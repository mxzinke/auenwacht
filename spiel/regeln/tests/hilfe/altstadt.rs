//! A town of the fifth year as it was written down with sixteen days to the year. Its valley was left out, any will do.
use regeln::Welt;

pub fn geschrieben() -> serde_json::Value {
    let mut alt: serde_json::Value = serde_json::from_str(include_str!("../alt/dorf.json")).unwrap();
    let tal: serde_json::Value = serde_json::from_str(&Welt::neu(1).speichern()).unwrap();
    alt["karte"] = tal["karte"].clone();
    for (was, v) in tal["land"].as_object().unwrap() {
        alt["land"].as_object_mut().unwrap().entry(was).or_insert(v.clone());
    }
    alt
}
