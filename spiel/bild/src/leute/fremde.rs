//! Who is not from here: what they wear and which portrait they have. A new kind of stranger is one line.
use regeln::leute::Mensch;
use std::ops::RangeInclusive;

/// A dress from bewegung/tracht.py and a portrait from godot/tafel/gesicht, both empty for the own look of a village face.
pub(crate) struct Fremd {
    pub(crate) kleid: &'static str,
    pub(crate) bild: &'static str,
}
const fn f(kleid: &'static str, bild: &'static str) -> Fremd {
    Fremd { kleid, bild }
}
/// Known by name, or by how it begins. Asked before the face.
const NAMEN: [(&str, Fremd); 8] = [
    ("Fuhrmann", f("fuhrmann", "")),
    ("Graf Kuno", f("korn", "mann7")),
    ("Frau Walburga", f("tuch", "frau2")),
    ("Abt Ambros", f("pilger", "mann5_1")),
    ("Bruder Ingbert", f("ruestung", "mann5")),
    ("Hauptfrau", f("ruestung", "frau4")),
    ("Hauptmann Zwickel", f("ruestung", "fremd_soldat")),
    ("Leute von", f("wache", "fremd_soldat")),
];
/// The face the rules gave.
const GESICHTER: [(RangeInclusive<u8>, Fremd); 10] = [
    (40..=46, f("spielmann", "fremd_spielmann")),
    (47..=53, f("bader", "fremd_bader")),
    (54..=60, f("soldat", "fremd_soldat")),
    (61..=67, f("pilger", "fremd_pilger")),
    (68..=74, f("gauner", "fremd_gauner")),
    // An aunt looks like everybody's aunt.
    (regeln::beistand::MUHME..=regeln::beistand::MUHME, f("", "frau3_2")),
    (200..=209, f("bote", "fremd_bote")),
    (210..=210, f("kraemer", "haendler_kraemer")),
    (regeln::kirche::MEISTERKOPF..=regeln::kirche::MEISTERKOPF, f("zimmermann", "mann3")),
    (regeln::bulle::KOPF..=regeln::bulle::KOPF, f("fuhrmann", "")),
];
pub(crate) fn fremd(m: &Mensch) -> &'static Fremd {
    const MEISTER: Fremd = f("zimmermann", "");
    const PILGERIN: Fremd = f("pilger", "");
    const NIEMAND: Fremd = f("", "");
    if let Some((_, f)) = NAMEN.iter().find(|n| m.name.starts_with(n.0)) {
        return f;
    }
    if regeln::meister::kopf(m.gesicht).is_some() {
        return &MEISTER;
    }
    match GESICHTER.iter().find(|g| g.0.contains(&m.gesicht)) {
        // The painted pilgrim has a beard.
        Some((_, f)) if f.kleid == "pilger" && m.wer == regeln::Wer::Frau => &PILGERIN,
        Some((_, f)) => f,
        None => &NIEMAND,
    }
}

#[cfg(test)]
mod tests {
    use super::fremd;
    use regeln::Wer;
    use regeln::leute::Mensch;
    #[test]
    fn jeder_fremde_traegt_was_er_ist() {
        let kleid = |name: &str, wer, gesicht| {
            let f = fremd(&Mensch::default().anders(|x| (x.name, x.wer, x.gesicht) = (name.into(), wer, gesicht)));
            (f.kleid, f.bild)
        };
        assert_eq!(kleid("Bote von nebenan", Wer::Mann, 200), ("bote", "fremd_bote"));
        assert_eq!(kleid("Krämer Knut", Wer::Mann, 210), ("kraemer", "haendler_kraemer"));
        assert_eq!(kleid("Fuhrmann", Wer::Mann, 200), ("fuhrmann", ""));
        assert_eq!(kleid("Muhme Lene", Wer::Frau, regeln::beistand::MUHME), ("", "frau3_2"));
        assert_eq!(kleid("Pilger", Wer::Mann, 61), ("pilger", "fremd_pilger"));
        assert_eq!(kleid("Frau Siebenkoffer", Wer::Frau, 65), ("pilger", ""));
        assert_eq!(kleid("Meister", Wer::Mann, 212).0, "zimmermann");
        assert_eq!(kleid("Wanderer", Wer::Mann, 5), ("", ""));
    }
}
