//! What somebody says who sees something worth doing right now, and what Wendelin says to the same.
use super::*;
use regeln::handgriff::{Griff, Handgriff, Weil};

/// The one it is about asks for it. Then the word on the button.
pub fn handgriff(welt: &Welt, h: &Handgriff) -> (String, &'static str) {
    let art = |id: u32| welt.bau(id).map_or(Art::Wohnhaus, |b| b.art);
    let tag = welt.tag() as u64 + h.wer as u64;
    let sagt = |worte: &[&str]| fassung(tag, worte).to_string();
    match h.griff {
        Griff::Zuerst(b) => {
            let t = match h.weil {
                Weil::Dach => sagt(&[
                    "Könnten wir nicht erst {den} fertig bauen? Ich würd so gern mal wieder unter einem richtigen Dach schlafen.",
                    "Darf {der} zuerst fertig werden? Bei uns im Zelt pfeift nachts der Wind durch.",
                ]),
                Weil::Hunger => sagt(&[
                    "Sollen wir nicht erst {den} fertig bauen? Viel zu essen haben wir nicht mehr.",
                    "Lasst uns doch erst {den} fertig machen, damit bald wieder mehr auf den Tisch kommt.",
                ]),
                Weil::Kalt => sagt(&[
                    "Sollen wir nicht erst {den} fertig bauen? Unser Brennholz reicht nicht mehr lange.",
                    "Lasst uns doch erst {den} fertig machen, sonst sitzen wir bald im Kalten.",
                ]),
                Weil::Baustoff(w) => sagt(&[
                    "Wollen wir nicht erst {den} fertig bauen? Dann müssen wir überall sonst nicht mehr so lang auf „{w}“ warten.",
                    "Ohne „{w}“ kommen wir auf keiner Baustelle weiter. Darf {der} zuerst fertig werden?",
                ])
                .replace("{w}", w.name()),
                _ => sagt(&[
                    "Hier fehlt nur noch ganz wenig, dann steht {der}. Sollen wir das schnell noch fertig machen?",
                    "Dürfen wir erst {den} fertig bauen? Wir haben’s hier doch fast geschafft.",
                ]),
            };
            (haus(&t, art(b)), "Das zuerst")
        }
        Griff::Hilf(_) if h.weil == Weil::Kalt => (
            sagt(&[
                "Bei uns ist das Brennholz alle. Könnt Ihr jemanden mit ein paar Scheiten vorbeischicken?",
                "Uns ist daheim so kalt. Kann uns jemand ein bisschen Holz bringen?",
            ]),
            "Holz bringen",
        ),
        Griff::Hilf(_) => (
            sagt(&["Bei uns ist der Topf leer. Könnt Ihr jemanden mit etwas Essen vorbeischicken?", "Wir haben heute nichts mehr zu essen daheim. Kann uns jemand etwas bringen?"]),
            "Essen bringen",
        ),
        Griff::Umsetzen(_, b) => {
            let t = match h.weil {
                Weil::Hunger => sagt(&[
                    "Das Essen wird knapp und {bei} fehlt noch jemand. Soll ich dort mit anpacken?",
                    "Darf ich {bei} mithelfen? Dann kommt vielleicht bald wieder mehr auf den Tisch.",
                ]),
                Weil::Kalt => sagt(&["Das Brennholz geht zur Neige. Soll ich {bei} mithelfen?", "Darf ich {bei} mit anpacken, bevor uns daheim das Holz ausgeht?"]),
                _ => sagt(&[
                    "Ich hab grad gar nichts zu tun. Darf ich {bei} anfangen? Da fehlt doch noch jemand.",
                    "Könnt Ihr mich {bei} brauchen? Vom Herumstehen tun mir schon die Füße weh.",
                ]),
            };
            (haus(&t, art(b)), "Fang dort an")
        }
    }
}
/// The steward about the same, one short sentence.
pub fn handgriff_rat(welt: &Welt, h: &Handgriff) -> String {
    let art = |id: u32| welt.bau(id).map_or(Art::Wohnhaus, |b| b.art);
    let name = welt.wer(h.wer).map_or("", |m| m.name.as_str());
    match h.griff {
        Griff::Zuerst(b) => {
            let t = match h.weil {
                Weil::Dach => "Lasst die Leute {den} zuerst bauen, dann muss keiner mehr im Zelt schlafen.",
                Weil::Hunger => "Lasst die Leute {den} zuerst fertig bauen, das Essen wird knapp.",
                Weil::Kalt => "Lasst die Leute {den} zuerst fertig bauen, uns geht das Brennholz aus.",
                Weil::Baustoff(w) => return haus(&"Lasst die Leute {den} zuerst bauen, überall fehlt „{w}“.".replace("{w}", w.name()), art(b)),
                _ => "{Der} ist fast fertig. Sollen die Leute das zuerst zu Ende bringen?",
            };
            haus(t, art(b))
        }
        Griff::Hilf(f) => {
            let was = if h.weil == Weil::Kalt { "Holz" } else { "etwas zu essen" };
            format!("Familie {} braucht {was}. Sollen wir jemanden hinschicken?", welt.haushalt(f).map_or("", |h| h.name.as_str()))
        }
        Griff::Umsetzen(_, b) => haus("{Bei} fehlt jemand, und {wer} hat gerade nichts zu tun. Soll {wer} dort anfangen?", art(b)).replace("{wer}", name),
    }
}

/// Every sentence finds its house, its goods and its people, whatever stands in the brackets.
#[test]
fn jeder_handgriff_hat_seine_worte() {
    let mut w = Welt::neu(1);
    let wer = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    let arten = [Art::Wohnhaus, Art::Fischer, Art::Acker, Art::Muehle, Art::Saege];
    for (k, &a) in arten.iter().enumerate() {
        w.stelle_hin(a, [-60. + 15. * k as f32, -70.], 0.);
    }
    let bauten: Vec<u32> = w.bauten.iter().rev().take(arten.len()).map(|b| b.id).collect();
    for tag in 0..2 {
        w.zeit += tag as f64 * regeln::TAG as f64;
        for weil in [Weil::Fast, Weil::Muessig, Weil::Baustoff(Ware::Bretter), Weil::Dach, Weil::Kalt, Weil::Hunger] {
            let griffe = bauten.iter().flat_map(|&b| [Griff::Zuerst(b), Griff::Umsetzen(wer.id, b)]).chain([Griff::Hilf(wer.haushalt)]);
            for griff in griffe {
                let h = Handgriff { griff, weil, wer: wer.id };
                for t in [handgriff(&w, &h).0, handgriff_rat(&w, &h)] {
                    assert!(!t.contains(['{', '}']) && t.chars().next().is_some_and(char::is_uppercase) && t.ends_with(['.', '?', '!']), "{t}");
                    assert!(t.chars().count() < 130, "zu lang: {t}");
                }
            }
        }
    }
}
