//! cargo run --profile proben --example abdruck -- [DAYS] [STAND.json …] > before.txt
//! The fingerprint of whole villages, one line a day. Whoever only moves code runs it before and after: every line has to be the same.
//! Half of the saves lose their wood, so that people fall ill and die there; the valleys without a save are raided twice.
//! At the end stands what happened, to see that the changed part was in it at all.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::Was;
use regeln::*;
use std::collections::BTreeMap;

const TAELER: usize = 6;
fn abdruck(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}
fn wachen(w: &mut Welt) {
    let Some(t) = (0..900)
        .map(|k| (6. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [r * a.sin(), -14. + r * a.cos()])
        .find(|&o| w.land.y(o) > 0.5 && !w.bauten.iter().any(|b| b.drin(o, 4.)))
    else {
        return;
    };
    let id = w.stelle_hin(Art::Wachturm, t, 0.);
    w.bau_mut(id).unwrap().stelle_lager(Ware::Waffen, 3);
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(3).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(id), true));
}
fn lauf(nr: usize, stand: Option<&String>, tage: u32) -> Vec<String> {
    let (name, mut w) = match stand {
        Some(p) => (p.rsplit('/').next().unwrap().to_string(), Welt::laden(&std::fs::read_to_string(p).unwrap()).unwrap()),
        None => (format!("Tal {nr}"), Welt::neu(nr as u64)),
    };
    if stand.is_none() {
        w.wehr_frei = true;
    } else if nr.is_multiple_of(2) {
        for id in w.bauten.iter().filter(|b| b.art == Art::Holzfaeller).map(|b| b.id).collect::<Vec<_>>() {
            let _ = w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Steht));
        }
        w.bauten.iter_mut().for_each(|b| [Ware::Stamm, Ware::Brennholz].into_iter().for_each(|x| b.stelle_lager(x, 0)));
        w.dinge.retain(|d| !matches!(d.ware, Ware::Stamm | Ware::Brennholz));
    }
    let mut s = spieler::Suche::default();
    let (mut aus, mut was, mut gelesen, anfang, mut tag) = (vec![], BTreeMap::<String, u32>::new(), w.gemeldet, w.tag(), w.tag());
    while w.tag() < anfang + tage {
        let h = w.stunde();
        w.schritt();
        if w.takt.is_multiple_of(100) {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            let wort = match &m.was {
                Was::Tot(_, woran) => format!("Tot {woran:?}"),
                x => format!("{x:?}").chars().take_while(|c| c.is_alphabetic()).collect(),
            };
            *was.entry(wort).or_default() += 1;
        }
        // Blows and the fallen robbers nobody reports.
        for (wort, n) in
            [("im Kampf", w.leute.iter().filter(|m| m.gegner.is_some()).count()), ("verletzt", w.leute.iter().filter(|m| m.tot().is_none() && m.leben() < 0.9).count())]
        {
            *was.entry(wort.into()).or_default() += n as u32;
        }
        if w.tag() != tag {
            tag = w.tag();
            aus.push(format!("{name} Tag {tag}: {:016x}", abdruck(&w.speichern())));
        }
        // In broad daylight, when the watch stands on its tower.
        let mittags = h < 11. && w.stunde() >= 11.;
        if stand.is_none() && mittags && (w.tag() - anfang) % 2 == 1 {
            (w.vorhaben, w.geschichte.ueberfaelle) = (None, 3);
            wachen(&mut w);
            w.ueberfall([24., 20.], 4);
        }
    }
    aus.push(format!("{name}: {was:?}"));
    aus
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let tage = a.first().and_then(|t| t.parse().ok()).unwrap_or(6);
    let staende = a.get(1..).unwrap_or(&[]);
    let alle: Vec<(usize, Option<&String>)> = staende.iter().map(Some).enumerate().chain((0..TAELER).map(|k| (k, None))).collect();
    std::thread::scope(|s| {
        let faeden: Vec<_> = alle.iter().map(|&(nr, stand)| s.spawn(move || lauf(nr, stand, if stand.is_some() { tage } else { 2 * tage }))).collect();
        faeden.into_iter().for_each(|f| f.join().unwrap().iter().for_each(|z| println!("{z}")));
    });
}
