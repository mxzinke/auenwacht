//! A player who does nothing but what Wendelin points at: shows where his advice leads into a dead end.
use crate::rat::{self, Rat};
use crate::tafel::{Blatt, Modus, Wahl, Wunsch};
use crate::platzsuche::{self, Frage};
use crate::setze_hin;
use regeln::{Art, Befehl, Ort, SCHRITT, TAG, Ware, Welt, abstand};

/// Where a player would put it: on one of the lit places, else the first that fits around the castle.
/// The stubborn one takes the first spot he sees, whatever is lit.
fn platz(welt: &Welt, a: Art, stur: bool) -> Option<(Ort, f32)> {
    if stur && !a.anbau() {
        return irgendwo(welt, a);
    }
    let erste = |f: Frage| platzsuche::orte(welt, f).and_then(|l| l.first().copied());
    if a.anbau() && a != Art::Acker {
        return erste(Frage::An(a));
    }
    erste(Frage::Gut(a)).or_else(|| irgendwo(welt, a))
}
fn irgendwo(welt: &Welt, a: Art) -> Option<(Ort, f32)> {
    let burg = welt.bauten[0].tuer();
    let wald = |o: Ort| welt.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 14.).count();
    let orte = (0..3000).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4)).map(|(w, l)| [burg[0] + l * w.sin(), burg[1] + l * w.cos()]);
    orte.filter(|&o| a != Art::Forsthuette || wald(o) > 8).map(|o| setze_hin(welt, a, o)).find(|h| h.2).map(|h| (h.0, h.1)).or_else(|| platzsuche::orte(welt, Frage::Haus(a)).and_then(|l| l.first().copied()))
}
/// Does what the button would do, and says what came of it. Nothing where there was nothing to press.
pub(crate) fn gehorche(welt: &mut Welt, r: &Rat, stur: bool) -> Option<Result<String, String>> {
    let tat = |was: String, e: Result<(), regeln::bauen::Nein>| Some(e.map(|_| was.clone()).map_err(|n| format!("{was}: {n:?}")));
    match &r.tu {
        Wunsch::Modus(Modus::Bau(a)) => match platz(welt, *a, stur) {
            Some((ort, dreh)) => tat(format!("baut {}", a.name()), welt.befehl(Befehl::Bau { art: *a, ort, dreh })),
            None => Some(Err(format!("kein Platz für {}", a.name()))),
        },
        Wunsch::Modus(Modus::Reihe(a)) => {
            let p = welt.bauten.iter().rev().find(|b| b.fertig()).map_or([0.; 2], |b| b.tuer());
            let q = welt.bauten[0].tuer();
            tat(format!("zieht {}", a.name()), welt.befehl(Befehl::Reihe { art: *a, punkte: vec![p, q] }))
        }
        Wunsch::Hauptstrasse => {
            let (zuege, decke) = (welt.hauptstrasse().to_vec(), welt.beste_decke());
            tat(format!("Hauptstraße {decke:?}"), welt.befehl(Befehl::Strasse { zuege, decke }))
        }
        Wunsch::Modus(Modus::Zug) if welt.ring_fehlt() => {
            let punkte = welt.ring_vorschlag()?;
            tat("zieht den Ring".into(), welt.befehl(Befehl::Zug { punkte, zu: true }))
        }
        Wunsch::Tu(b) => tat(format!("{b:?}"), welt.befehl(b.clone())),
        Wunsch::Blatt(Some(Blatt::Karte)) if r.was.1 == "karte" => {
            let g = (0..welt.land.gebiete.len()).filter(|&g| !welt.land.gebiete[g].eigen && welt.land.gebiete[g].lager.is_none()).min_by_key(|&g| welt.land.gebiete[g].preis)?;
            tat(format!("kauft {}", welt.land.gebiete[g].name), welt.befehl(Befehl::Gebiet(g)))
        }
        Wunsch::Wahl(Wahl::Ader(i)) => {
            let ader = welt.adern[*i].ort;
            let art = if rat::huette_bei(welt, ader) { Art::Stollen } else { Art::Berghuette };
            if welt.bauten.iter().any(|b| b.art == art && !b.fertig()) {
                return None;
            }
            let (ort, dreh, _) = (0..900).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 0.9)).map(|(w, l)| setze_hin(welt, art, [ader[0] + l * w.sin(), ader[1] + l * w.cos()])).find(|h| h.2)?;
            tat(format!("neue Ader, baut {}", art.name()), welt.befehl(Befehl::Bau { art, ort, dreh }))
        }
        Wunsch::Wahl(Wahl::Bau(id)) if r.was.1 == "keinehand" => {
            let m = welt.dorf().find(|m| m.arbeit.is_none() && m.tauglich()).map(|m| m.id)?;
            tat("stellt ein".into(), welt.befehl(Befehl::Umsetzen { mensch: m, bau: Some(*id) }))
        }
        _ => None,
    }
}
/// Plays until that day, one look at the advice every 45 seconds. Gives the longest time a good
/// was missing on a site while nobody brought any, in days, with its name.
pub fn folge(welt: &mut Welt, bis: u32, stur: bool, sag: &mut dyn FnMut(String)) -> (f64, String) {
    platzsuche::sofort(true);
    let e = tage(welt, bis, stur, sag);
    platzsuche::sofort(false);
    e
}
fn tage(welt: &mut Welt, bis: u32, stur: bool, sag: &mut dyn FnMut(String)) -> (f64, String) {
    let (mut zuletzt, mut rang) = (String::new(), welt.rang);
    let (mut seit, mut schlimm) = ([None::<f64>; regeln::WAREN], (0., String::new()));
    while welt.tag() < bis {
        let r = rat::rat(welt);
        let tag = welt.zeit / TAG as f64;
        let tat = gehorche(welt, &r, stur).map_or(String::new(), |t| t.unwrap_or_else(|e| format!("GEHT NICHT: {e}")));
        if r.text != zuletzt || !tat.is_empty() {
            sag(format!("{tag:.2} {} > {} | {tat} | {}", r.warum.1, r.was.1, r.text.chars().take(90).collect::<String>()));
            zuletzt = r.text;
        }
        for w in Ware::ALLE {
            let fehlt = welt.bestand(w) == 0 && welt.am_bau_fehlt(w) > 0;
            let ab = seit[w as usize].take().unwrap_or(tag);
            if fehlt {
                seit[w as usize] = Some(ab);
                if tag - ab > schlimm.0 {
                    schlimm = (tag - ab, format!("{} ab Tag {ab:.1}", w.name()));
                }
            }
        }
        for _ in 0..(45. / SCHRITT) as usize {
            welt.schritt();
        }
        if welt.rang != rang {
            rang = welt.rang;
            sag(format!("===== {}", rang.name()));
        }
    }
    let wachen = welt.dorf().filter(|m| welt.ist_wache(m)).count();
    sag(format!("Ende: {} Leute, {} Taler, {wachen} Wachen, {} Stein, am längsten fehlte {} ({:.1} Tage)", welt.einwohner(), welt.taler, welt.bestand(Ware::Stein), schlimm.1, schlimm.0));
    schlimm
}
#[cfg(test)]
mod probe {
    use super::*;
    /// VON, TAGE and LAUT for a closer look, STAND to go on from a saved village.
    #[test]
    fn wer_auf_den_vogt_hoert_sitzt_nicht_fest() {
        let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (von, tage) = (zahl("VON", 0), zahl("TAGE", 30) as u32);
        let laut = std::env::var_os("LAUT").is_some();
        let faeden: Vec<_> = (von..von + 6)
            .map(|saat| {
                std::thread::spawn(move || {
                    let mut buch = vec![];
                    let mut w = std::env::var("STAND").map_or_else(|_| Welt::neu(saat), |p| Welt::laden(&std::fs::read_to_string(p).unwrap()).unwrap());
                    let (bis, stur) = (w.tag() + tage, saat % 2 == 1);
                    let s = folge(&mut w, bis, stur, &mut |z| buch.push(z));
                    (saat, buch, s, w.einwohner())
                })
            })
            .collect();
        for f in faeden {
            let (saat, buch, (dauer, was), leute) = f.join().unwrap();
            let ende = buch.len() - 1;
            buch.iter().enumerate().filter(|(i, z)| laut || *i == ende || z.contains("GEHT NICHT")).for_each(|(_, z)| println!("{saat}: {z}"));
            assert!(dauer < 5. && leute > 20, "Saat {saat}: {was}, {dauer:.1} Tage, {leute} Leute");
        }
    }
}
