//! Wendelin's expression follows the occasion, even when today's wording is different.
use crate::rat::Rat;
use crate::tafel::Wunsch;
use regeln::{Art, Befehl};

pub const MIENEN: [&str; 10] = ["vogt", "schelmisch", "froh", "besorgt", "erschrocken", "ernst", "beleidigt", "nacht", "winter", "still"];

pub fn bildname(miene: &str) -> String {
    if miene == "vogt" { "vogt".into() } else { format!("vogt_{miene}") }
}

/// Advice follows the village. A remark about one particular event keeps its words.
pub enum Spruch {
    Rat,
    Fels,
    Neu(Art),
    Baustelle(Art, String),
    Abriss(String),
    Freude(&'static str),
}

pub fn miene(spruch: Option<&Spruch>, r: &Rat, nacht: bool, winter: bool) -> &'static str {
    let Some(spruch) = spruch else { return "vogt" };
    let grund = r.warum.1.as_str();
    let ziel = r.was.1.as_str();
    let alltag = if nacht {
        "nacht"
    } else if winter {
        "winter"
    } else {
        "schelmisch"
    };
    match spruch {
        _ if grund == "trauer" => "still",
        // The wall and a burning house share the same sign. Only the fire sends him running.
        _ if grund == "raeuber" || grund == "angst" && matches!(r.tu, Wunsch::Hin(_)) => "erschrocken",
        _ if r.eilt => "besorgt",
        Spruch::Freude(_) => "froh",
        Spruch::Fels | Spruch::Abriss(_) => "ernst",
        Spruch::Baustelle(..) => alltag,
        Spruch::Rat | Spruch::Neu(_) => match &r.tu {
            Wunsch::Luecke => "beleidigt",
            Wunsch::Tu(Befehl::Fehde(_)) => "ernst",
            _ if matches!(grund, "hunger" | "kalt" | "eiszapfen" | "krank" | "keinsold" | "groll" | "brennholz" | "angst" | "unbewacht")
                || matches!(ziel, "hunger" | "brennholz" | "groll") =>
            {
                "besorgt"
            }
            _ if ziel == "fest" || r.warum.0 == "rang" && ziel == "genug" => "froh",
            _ if grund == "winter" => {
                if winter {
                    "winter"
                } else {
                    "besorgt"
                }
            }
            _ => alltag,
        },
    }
}

#[test]
fn wendelins_mienen() {
    use crate::rat::neubau;
    let bilder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../godot/bilder");
    for name in MIENEN {
        let datei = bilder.join(format!("{}.webp", bildname(name)));
        assert!(datei.is_file() && datei.with_extension("webp.import").is_file(), "{name}");
    }
    let gruss: serde_json::Value = serde_json::from_str(include_str!("../../godot/klang/vogt.json")).unwrap();
    for z in gruss.as_object().unwrap().values() {
        for teil in z["teile"].as_array().unwrap() {
            assert!(MIENEN.contains(&teil[1].as_str().unwrap()));
        }
    }
    let mut r = neubau(Art::Saege, false);
    let sagt = Some(&Spruch::Rat);
    for (s, name) in [
        (None, "vogt"),
        (sagt, "schelmisch"),
        (Some(&Spruch::Neu(Art::Saege)), "schelmisch"),
        (Some(&Spruch::Baustelle(Art::Saege, String::new())), "schelmisch"),
        (Some(&Spruch::Abriss(String::new())), "ernst"),
        (Some(&Spruch::Freude("")), "froh"),
    ] {
        assert_eq!(miene(s, &r, false, false), name);
        assert!(MIENEN.contains(&name));
    }
    assert_eq!(miene(sagt, &r, false, true), "winter");
    assert_eq!(miene(sagt, &r, true, false), "nacht");
    r.tu = Wunsch::Luecke;
    assert_eq!(miene(sagt, &r, false, false), "beleidigt");
    r.tu = Wunsch::Hin([0.; 2]);
    for (grund, eilt, name) in [
        ("raeuber", true, "erschrocken"),
        ("angst", true, "erschrocken"),
        ("trauer", true, "still"),
        ("wort", true, "besorgt"),
        ("hunger", false, "besorgt"),
        ("hunger", true, "besorgt"),
        ("kalt", true, "besorgt"),
    ] {
        r.warum.1 = grund.into();
        r.eilt = eilt;
        for nacht in [false, true] {
            for winter in [false, true] {
                assert_eq!(miene(sagt, &r, nacht, winter), name, "{grund}");
                assert_eq!(miene(None, &r, nacht, winter), "vogt");
            }
        }
        assert!(MIENEN.contains(&name));
    }
}
