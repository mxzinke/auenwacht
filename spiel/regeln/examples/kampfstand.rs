//! Villages saved a few seconds before something is to be seen in a raid, for pictures.
//! cargo run --example kampfstand -- offen|jung|STAND.json WHAT OUT.json [BEFORE] [SEEDS]
//! WHAT: paare:3 | zug | ramme | stellt | leiter | pfeile:2 | flucht:3 | tote:3, and the morning after: bahre | umbetten | grab | trauert | wrack | flickt;
//! by day and without a raid, for somebody old: graebt | zuschuettet | grabgang
use regeln::leute::{Rolle, Tun, Wirkung};
use regeln::trage::{Stufe, Wohin};
use regeln::*;
use std::collections::VecDeque;

fn turm(w: &mut Welt, n: usize) {
    let t = (0..900)
        .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
        .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)) && (w.drinnen(o) || !w.ring.zu))
        .unwrap();
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, n as u16);
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(n).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
}
fn da(w: &Welt, was: &str) -> bool {
    let sie = || w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none());
    match was.split_once(':').unwrap_or((was, "1")) {
        // Near each other, else it is no picture.
        ("paare", n) => {
            let n: usize = n.parse().unwrap();
            sie().filter(|m| m.gegner.is_some()).any(|m| sie().filter(|x| x.gegner.is_some() && abstand(x.ort, m.ort) < 12.).count() >= n)
        }
        ("zug", _) => w.banden.iter().any(|b| b.rammhub >= 1. && !b.rammweg.is_empty()),
        ("ramme", _) => w.ramme().is_some() && sie().any(|m| m.haltung == Haltung::Ramme),
        ("stellt", _) => sie().any(|m| m.haltung == Haltung::Heben && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Leiter(_))))),
        ("leiter", n) => sie().filter(|m| m.hoch > 0.3).count() >= n.parse().unwrap(),
        ("pfeile", n) => w.pfeile.iter().filter(|p| p.seit < p.flug).count() >= n.parse().unwrap(),
        // Several at once, and somebody they run from.
        ("flucht", n) => {
            let n: usize = n.parse().unwrap();
            let rennt = |m: &&Mensch| m.haltung == Haltung::Rennen;
            let wache = |o: Ort| w.dorf().any(|m| w.ist_wache(m) && m.drin.is_none() && abstand(m.ort, o) < 14.);
            w.banden.iter().any(|b| b.flieht && !b.dieb) && sie().filter(rennt).any(|m| wache(m.ort) && sie().filter(rennt).filter(|x| abstand(x.ort, m.ort) < 14.).count() >= n)
        }
        ("tote", n) => w.leute.iter().filter(|m| m.tot().is_some_and(|t| t > 3.) && !m.fort).count() >= n.parse().unwrap(),
        ("bahre", _) => w.tragen.iter().any(|t| t.auf && matches!(t.stufe, Stufe::Tragen(_))),
        ("umbetten", _) => w.tragen.iter().any(|t| t.stufe == Stufe::Umbetten(Wohin::Toter)),
        ("grab", _) => w.tragen.iter().any(|t| t.stufe == Stufe::Senken(Wohin::Grab)),
        ("trauert", _) => w.tragen.iter().any(|t| t.stufe == Stufe::Trauern),
        ("graebt", _) => w.graeber.iter().any(|g| g.offen && g.tiefe > 0.02),
        ("grabgang", _) => w.tragen.iter().any(|t| t.stufe == Stufe::Tragen(Wohin::Grab)),
        ("zuschuettet", _) => w.graeber.iter().any(|g| g.offen && g.zu > 0.),
        ("wrack", _) => !w.wracks.is_empty() && !w.alarm(),
        ("flickt", _) => w.leute.iter().any(|m| matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Flicken(_))))),
        _ => panic!("was?"),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let zahl = |k: usize, v: f32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(v);
    let vor = (zahl(3, 3.) * 2.) as usize;
    for saat in 0..zahl(4, 24.) as u64 {
        let mut w = if a[0].ends_with(".json") { Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap() } else { Welt::neu(saat) };
        w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
        w.ohne_vorfaelle = true;
        if !a[0].ends_with(".json") {
            w.wehr_frei = true;
            if a[0] == "jung" {
                let p = w.ring_vorschlag().unwrap();
                w.zug_hin(&p, true, (saat % 2) as u8);
                w.schritt();
            }
            turm(&mut w, 5);
        }
        let still = matches!(a[1].as_str(), "graebt" | "zuschuettet" | "grabgang");
        if still {
            while !(8. ..9.).contains(&w.stunde()) {
                w.schritt();
            }
            w.vorhaben = None;
            let alt = w.dorf().filter(|m| m.tauglich()).nth(saat as usize).unwrap().id;
            w.sterben(alt, welt::Tod::Alter);
        } else if !w.banden.iter().any(|b| b.stuermt()) {
            while !(21.6..22.1).contains(&w.stunde()) {
                w.schritt();
            }
            w.vorhaben = None;
            w.geschichte.ueberfaelle = 3;
            let start = if a[0] == "jung" { w.eingang() } else { w.versteck() };
            w.ueberfall(start, 8);
        }
        let mut frueher: VecDeque<String> = VecDeque::new();
        let ab = w.zeit;
        let danach = still || matches!(a[1].as_str(), "bahre" | "umbetten" | "grab" | "trauert" | "wrack" | "flickt");
        while w.zeit < ab + if danach { 1500. } else { 400. } {
            for _ in 0..5 {
                w.schritt();
            }
            if da(&w, &a[1]) {
                let text = frueher.front().cloned().unwrap_or_else(|| w.speichern());
                std::fs::write(&a[2], text).unwrap();
                let o = w.graeber.iter().rfind(|g| g.offen && still).map(|g| (0, g.ort)).or_else(|| {
                    w.leute
                        .iter()
                        .find(|m| matches!(m.rolle, Rolle::Raeuber(_)) && (m.gegner.is_some() || matches!(m.haltung, Haltung::Ramme | Haltung::Heben) || m.hoch > 0.3))
                        .map(|m| (m.id, m.ort))
                });
                println!("{}: Saat {saat}, nach {:.0} s, {:.1} Uhr, um {o:?}", a[1], w.zeit - ab, w.stunde());
                return;
            }
            frueher.push_back(w.speichern());
            if frueher.len() > vor {
                frueher.pop_front();
            }
        }
    }
    println!("{}: nie", a[1]);
}
