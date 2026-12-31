//! Villages saved a few seconds before a thief or a band does something, for pictures. One night, every sight of it one save:
//! cargo run --example raubstand -- dieb|bande|lager STAND.json PREFIX [BEFORE] [SEEDS] writes PREFIX-schleicht.json and so on.
use regeln::leute::{Haltung as H, Rolle, Tun, Wirkung};
use regeln::*;
use std::collections::VecDeque;

/// What to look for: his name for the file, and when it is there.
type Blick = (&'static str, fn(&Welt, &Mensch) -> bool);
fn laeuft(m: &Mensch) -> bool {
    matches!(m.haltung, H::Gehen | H::Rennen) && m.tempo > 0.
}
fn vor_haus(w: &Welt, m: &Mensch, weit: f32) -> bool {
    w.bauten.iter().any(|b| !b.art.reihe() && b.fertig() && abstand(b.ort, m.ort) < weit)
}
/// No tree between these places and the camera.
fn freie_sicht(mut w: Welt, orte: &[Ort], weit: f32) -> Welt {
    w.land.baeume.retain(|t| orte.iter().all(|&o| abstand(t.ort, o) > weit));
    Welt::laden(&w.speichern()).unwrap()
}
const DIEB: [Blick; 12] = [
    ("schleicht", |w, m| laeuft(m) && m.haltung == H::Gehen && m.traegt().is_none() && vor_haus(w, m, 12.)),
    ("duckt", |_, m| m.haltung == H::Jaeten),
    ("horcht", |_, m| m.haltung == H::Stehen && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(..))))),
    ("greift", |_, m| m.haltung == H::Heben),
    ("last", |_, m| laeuft(m) && m.traegt().is_some()),
    ("rennt-last", |_, m| m.haltung == H::Rennen && m.traegt().is_some()),
    ("rennt", |_, m| m.haltung == H::Rennen && m.traegt().is_none()),
    ("erwischt", |_, m| m.haltung == H::Erwischt && m.traegt().is_none()),
    ("erwischt-last", |_, m| m.haltung == H::Erwischt && m.traegt().is_some()),
    ("faellt", |_, m| m.haltung == H::Hinfallen),
    ("fegt", |_, m| m.haltung == H::Fegen),
    ("verbeugt", |_, m| m.haltung == H::Verbeugen),
];
const BANDE: [Blick; 9] = [
    ("sucht", |_, m| m.haltung == H::Suchen),
    ("greift", |_, m| m.haltung == H::Heben && !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Schultern)))),
    ("last", |_, m| laeuft(m) && m.traegt().is_some()),
    ("legt", |_, m| m.haltung == H::Ablegen),
    ("sitzt", |_, m| m.haltung == H::Sitzen),
    ("schlaeft", |_, m| m.haltung == H::Liegen),
    ("schultert", |_, m| m.haltung == H::Heben && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Schultern)))),
    ("zieht", |w, m| laeuft(m) && m.traegt().is_some() && w.banden.iter().any(|b| b.rast && b.gemeldet)),
    ("umkehr", |w, m| matches!(m.haltung, H::Erwischt | H::Zeigen) && w.banden.iter().any(|b| b.abgezogen)),
];
const LAGER: [Blick; 5] = [
    ("schlaeft", |_, m| m.haltung == H::Liegen),
    ("steht-auf", |_, m| matches!(m.plan().front(), Some(Tun::Tu(H::Liegen, t, _)) if t - m.seit < 1.)),
    ("ruehrt", |_, m| m.haltung == H::Kneten),
    ("wacht", |w, m| m.haltung == H::Stehen && w.banden.iter().any(|b| b.lager.is_some() && abstand(b.start, m.ort) > 6. && abstand(b.start, m.ort) < 8.)),
    ("sitzt", |_, m| m.haltung == H::Sitzen),
];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let zahl = |k: usize, v: f32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(v);
    let (allein, daheim, vor) = (a[0] == "dieb", a[0] == "lager", (zahl(3, 3.) * 2.) as usize);
    let mut offen: Vec<Blick> = match a[0].as_str() {
        "dieb" => DIEB.to_vec(),
        "lager" => LAGER.to_vec(),
        _ => BANDE.to_vec(),
    };
    let text = std::fs::read_to_string(&a[1]).unwrap();
    for saat in 0..zahl(4, 12.) as u64 {
        let mut w = Welt::laden(&text).unwrap();
        w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
        w.ohne_vorfaelle = true;
        let lager: Vec<Ort> = w.banden.iter().filter(|b| b.lager.is_some()).map(|b| b.start).collect();
        if daheim {
            w = freie_sicht(w, &lager, 24.);
        }
        // The ground of a camp is trodden down at midnight.
        let tag = w.tag();
        while if daheim { w.tag() == tag } else { !(22.5..22.9).contains(&w.stunde()) } {
            w.schritt();
        }
        let start = w.versteck();
        if !allein && !daheim {
            w = freie_sicht(w, &[start], 14.);
        }
        w.geschichte.ueberfaelle = 3;
        if allein {
            w.vorhaben = Some(nacht::Vorhaben { start, koepfe: 0, frueh: false });
        } else if !daheim {
            w.vorhaben = None;
            w.ueberfall(start, 6);
        }
        let mut frueher: VecDeque<String> = VecDeque::new();
        let (ab, lang) = (w.zeit, if allein { 400. } else { 1100. });
        while w.zeit < ab + lang && !offen.is_empty() {
            for _ in 0..5 {
                w.schritt();
            }
            let sie = |w: &Welt, m: &Mensch| {
                matches!(m.rolle, Rolle::Raeuber(b) if w.banden.iter().any(|x| x.id == b && x.lager.is_some() == daheim && x.dieb == allein)) && m.tot().is_none()
            };
            if !w.leute.iter().any(|m| sie(&w, m)) && w.zeit > ab + 60. {
                break;
            }
            // Saved a moment before, so that one sees how it begins.
            offen.retain(|(name, da)| {
                let Some(m) = w.leute.iter().find(|m| sie(&w, m) && da(&w, m)) else { return true };
                let t = frueher.front().cloned().unwrap_or_else(|| w.speichern());
                std::fs::write(format!("{}-{name}.json", a[2]), t).unwrap();
                println!("{name}: Mensch {}, Saat {saat}, {:.1} Uhr, sicht {:.1} {:.1}, {:?}", m.id, w.stunde(), m.ort[0], m.ort[1], m.traegt());
                false
            });
            frueher.push_back(w.speichern());
            if frueher.len() > vor {
                frueher.pop_front();
            }
        }
    }
    println!("nie: {:?}", offen.iter().map(|x| x.0).collect::<Vec<_>>());
}
