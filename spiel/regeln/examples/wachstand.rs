//! cargo run --profile schnell -p regeln --example wachstand -- IN.json OUT.json
//! IN: a village with a watchtower, `hand`. One guard of every kind, man and woman, spear and bow, in mail and without, trained and not,
//! and two whose rack is still empty. Prints who is what, for `tu NUMMER …` on the meadow.
use regeln::{Wer::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    let turm = w.bauten.iter().find(|b| b.art == Art::Wachturm).expect("ein Dorf mit Wachturm").clone();
    // The rack at the second one has never seen a spear.
    let ort = (0..900)
        .map(|k| (9. + (k as f32).sqrt(), k as f32 * 2.399))
        .map(|(r, a)| [turm.ort[0] + r * a.sin(), turm.ort[1] + r * a.cos()])
        .find(|&o| w.pruefe(Art::Wachturm, o, 0.).is_ok())
        .expect("Platz für den zweiten Turm");
    let leer = w.stelle_hin(Art::Wachturm, ort, 0.);
    w.leute.iter_mut().filter(|m| m.arbeit == Some(turm.id)).for_each(|m| m.arbeit = None);
    let mut ab = 0;
    // Every second one by number carries a bow, the first four get the mail.
    let reihe = [Mann, Mann, Frau, Frau, Mann, Mann, Frau, Frau, Mann, Frau];
    let mut wer = vec![];
    for (k, was) in reihe.into_iter().enumerate() {
        let id = w.dorf().filter(|m| m.tauglich() && m.wer == was && m.id > ab && m.id != 0).map(|m| m.id).min().expect("genug Leute");
        ab = id;
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        (m.arbeit, m.fest) = (Some(if k < 8 { turm.id } else { leer }), true);
        (m.geuebt, m.uebung, m.siege) = if k % 4 > 1 { (truppe::GEUEBT, 0, 1) } else { (0, 0, 0) };
        wer.push(id);
    }
    w.bau_mut(turm.id).unwrap().lager[Ware::Waffen] = 12;
    w.bau_mut(turm.id).unwrap().waffen = true;
    for id in wer {
        let m = w.wer(id).unwrap();
        let was = if w.schuetze(m) { "Bogen" } else { "Spieß" };
        println!(
            "{id} {:?} {was}{}{}{}",
            m.wer,
            if w.geruestet(m) { ", gerüstet" } else { "" },
            if m.geuebt > 0 { ", geübt" } else { "" },
            if w.bewaffnet(m) { "" } else { ", ohne Waffe" }
        );
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
