//! Unterschied zweier Spielstände. Ein Zehntel einer Sekunde ändert wenige
//! Zahlen, der ganze Stand hat Zehntausende Zeichen.
//!
//! Eine Liste mit einem Eintrag ersetzt den Wert: `[neu]`. Ein Objekt
//! beschreibt Änderungen im Innern: `k` je Schlüssel oder Stelle, `x`
//! entfallene Schlüssel, `n` die neue Länge einer Liste.
//! `src/patch.ts` ist das Gegenstück.

use serde_json::{Map, Value, json};

/// `None`, wenn beide Werte gleich sind.
pub fn delta(old: &Value, new: &Value) -> Option<Value> {
    if old == new {
        return None;
    }
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            let mut changed = Map::new();
            for (key, value) in new {
                match old.get(key) {
                    Some(before) => {
                        if let Some(inner) = delta(before, value) {
                            changed.insert(key.clone(), inner);
                        }
                    }
                    None => {
                        changed.insert(key.clone(), json!([value]));
                    }
                }
            }
            let gone: Vec<&String> = old.keys().filter(|key| !new.contains_key(*key)).collect();
            let mut patch = Map::from_iter([("k".to_owned(), Value::Object(changed))]);
            if !gone.is_empty() {
                patch.insert("x".into(), json!(gone));
            }
            Some(shorter(patch, new))
        }
        (Value::Array(old), Value::Array(new)) => {
            let mut changed = Map::new();
            for (i, value) in new.iter().enumerate() {
                let inner = match old.get(i) {
                    Some(before) => delta(before, value),
                    None => Some(json!([value])),
                };
                if let Some(inner) = inner {
                    changed.insert(i.to_string(), inner);
                }
            }
            let mut patch = Map::from_iter([("k".to_owned(), Value::Object(changed))]);
            if old.len() != new.len() {
                patch.insert("n".into(), json!(new.len()));
            }
            Some(shorter(patch, new))
        }
        _ => Some(json!([new])),
    }
}

/// Kurze Listen und Punkte sind ganz kleiner als ihre Beschreibung.
fn shorter<T: serde::Serialize>(patch: Map<String, Value>, whole: &T) -> Value {
    let patch = Value::Object(patch);
    let whole = json!([whole]);
    if whole.to_string().len() <= patch.to_string().len() {
        whole
    } else {
        patch
    }
}

#[cfg(test)]
pub fn apply(old: &Value, patch: &Value) -> Value {
    if let Value::Array(whole) = patch {
        return whole[0].clone();
    }
    let changed = patch["k"].as_object().unwrap();
    match old {
        Value::Object(old) => {
            let mut new = old.clone();
            for key in patch["x"].as_array().into_iter().flatten() {
                new.remove(key.as_str().unwrap());
            }
            for (key, inner) in changed {
                let before = old.get(key).unwrap_or(&Value::Null);
                new.insert(key.clone(), apply(before, inner));
            }
            Value::Object(new)
        }
        Value::Array(old) => {
            let mut new = old.clone();
            if let Some(n) = patch["n"].as_u64() {
                new.resize(n as usize, Value::Null);
            }
            for (key, inner) in changed {
                let i: usize = key.parse().unwrap();
                new[i] = apply(old.get(i).unwrap_or(&Value::Null), inner);
            }
            Value::Array(new)
        }
        _ => panic!("Ein einzelner Wert hat kein Inneres"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_change_can_be_applied() {
        let states = [
            json!({"tick": 1, "units": [{"id": 1, "at": [1.5, 2.0]}, {"id": 2, "at": [3, 4]}], "winner": null}),
            json!({"tick": 2, "units": [{"id": 1, "at": [1.6, 2.0]}, {"id": 2, "at": [3, 4]}], "winner": null}),
            json!({"tick": 3, "units": [{"id": 2, "at": [3, 4]}], "winner": 0}),
            json!({"tick": 3, "units": [], "ending": {"why": "gate"}}),
            json!({"tick": 3, "units": {"other": true}, "ending": null}),
            json!([1, 2, 3]),
        ];
        for a in &states {
            for b in &states {
                match delta(a, b) {
                    None => assert_eq!(a, b),
                    Some(patch) => assert_eq!(&apply(a, &patch), b),
                }
            }
        }
    }

    #[test]
    fn a_running_duel_needs_few_bytes() {
        let mut game =
            auenwacht_engine::Game::duel_with(auenwacht_engine::Landscape::Forst, 0, true);
        let read =
            |g: &auenwacht_engine::Game| -> Value { serde_json::from_str(&g.snapshot()).unwrap() };
        let mut old = read(&game);
        let (mut whole, mut sent) = (0, 0);
        for _ in 0..600 {
            game.step(1);
            let new = read(&game);
            if let Some(patch) = delta(&old, &new) {
                assert_eq!(apply(&old, &patch), new);
                sent += patch.to_string().len();
            }
            whole += new.to_string().len();
            old = new;
        }
        println!(
            "ganz {} Byte, Unterschied {} Byte je Tick",
            whole / 600,
            sent / 600
        );
        assert!(sent * 5 < whole);
    }
}
