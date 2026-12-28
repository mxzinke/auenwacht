//! cargo run --release --example werkstaetten -- IN.json OUT.json [KIND …]
//! Every workplace once, wide apart and with free sight on its front, with hands, goods and full shelves behind it.
//! With KIND, as in `Holzfaeller Foerster`, only those. `Glockenturm` comes only when it is named.
//! For pictures of the work: `live 'stand OUT; werkstatt ID 19 1.6 9 .4 blatt 20'`. Prints what stands where.
use regeln::{Art::*, Ware::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let alle = [
        Berghuette,
        Backstube,
        Schmiede,
        Braukeller,
        Muehle,
        Salzerei,
        Taverne,
        Handwerkerhaus,
        Steinbruch,
        Stollen,
        Weide,
        Ochsenstall,
        Karrenschuppen,
        Saege,
        Holzfaeller,
        Foerster,
        Brunnenhaus,
        Gaestehaus,
        Gaestekammer,
        Glockenturm,
    ];
    let alle = if a.contains(&format!("{Glockenturm:?}")) { &alle[..] } else { &alle[..alle.len() - 1] };
    let mut neu: Vec<(Art, u32)> = vec![];
    w.bauten.retain(|b| !alle.contains(&b.art));
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    // The flattest free spots, the nearest first.
    let mut orte: Vec<(f32, Ort)> = vec![];
    for i in -28..29 {
        for k in -28..29 {
            let o = [i as f32 * 4., k as f32 * 4.];
            let hoehen = (0..25).map(|n| w.land.y([o[0] + (n % 5) as f32 * 3.5 - 7., o[1] + (n / 5) as f32 * 3.5 - 5.]));
            let (tief, hoch) = hoehen.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
            let nah = w.bauten.iter().map(|b| abstand(b.ort, o) - b.art.plan().mass[1] / 2.).fold(f32::MAX, f32::min);
            if tief > 0.4 && nah > 13. {
                orte.push(((hoch - tief) * 30. + abstand(o, [0., 0.]) * 0.3, o));
            }
        }
    }
    orte.sort_by(|x, y| x.0.total_cmp(&y.0));
    let dreh = 0.35;
    // Only the kinds named, those get the best places.
    for art in alle.iter().copied().filter(|k| a.len() < 3 || a[2..].contains(&format!("{k:?}"))) {
        let gross = art.plan().mass[1];
        let ort = orte.iter().map(|x| x.1).find(|&o| {
            neu.iter().all(|&(_, id)| {
                let b = w.bau(id).unwrap();
                // Free on the side one looks from.
                abstand(b.ort, o) > 17. + gross / 2.
            }) && w.land.bachspiegel(o).is_none()
                && !matches!(w.pruefe(art, o, dreh), Err(bauen::Nein::Wasser | bauen::Nein::Hang | bauen::Nein::Belegt | bauen::Nein::KeinWeg))
        });
        let Some(ort) = ort else {
            println!("kein Platz für {art:?}");
            continue;
        };
        w.land.baeume.retain(|b| abstand(b.ort, ort) > 13. + gross / 2.);
        let id = w.stelle_hin(art, ort, dreh);
        let b = w.bau_mut(id).unwrap();
        (b.betrieb, b.schatz) = (bauen::Betrieb::Immer, (art == Stollen).then_some(Eisen));
        if art == Weide {
            (b.wuchs, b.reif) = (1., 6);
        }
        if art == Stollen {
            // Without a vein below nobody digs.
            w.adern.push(gebiet::Ader { ort, was: Eisen, menge: 200, wissen: gebiet::Wissen::Sicher, auftrag: false, wahr: None });
        }
        let b = w.bau_mut(id).unwrap();
        let ein: Vec<(Ware, u16)> = b.rezept().map_or(vec![], |r| r.1.iter().map(|&(x, n)| (x, if art == Salzerei { 1 } else { 3 } * n)).collect());
        for (x, n) in ein.into_iter().chain((art == Holzfaeller).then_some((Stamm, 3))).chain(matches!(art, Taverne | Gaestehaus).then_some((Bier, 6))) {
            w.bau_mut(id).unwrap().lager[x] += n;
            w.buch.rein[x as usize] += n as i64;
        }
        neu.push((art, id));
    }
    // Whoever has no work left gets one of these.
    let mut frei: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none_or(|a| w.bau(a).is_none())).map(|m| m.id).collect();
    for &(art, id) in &neu {
        for _ in 0..art.plan().haende {
            let Some(m) = frei.pop() else { break };
            let ziel = w.bau(id).unwrap().tuer();
            let m = w.leute.iter_mut().find(|x| x.id == m).unwrap();
            (m.arbeit, m.fest, m.ort, m.drin, m.traegt) = (Some(id), true, ziel, None, None);
            m.plan.clear();
            m.pfad.clear();
        }
    }
    // A summer morning without a market.
    let jahr = TAG as f64 * JAHRESZEIT as f64 * 4.;
    w.zeit = (w.zeit / jahr).ceil() * jahr + TAG as f64 * (JAHRESZEIT as f64 + 1. + 7.2 / 24.);
    while w.haendlertag(w.tag()) {
        w.zeit += TAG as f64;
    }
    w.leute.iter_mut().for_each(|m| {
        m.plan.clear();
        // Up at last: the old state may be from the middle of the night.
        (m.drin, m.haltung) = (None, leute::Haltung::Stehen);
    });
    w.schritt();
    std::fs::write(&a[1], w.speichern()).unwrap();
    let mut tun: Vec<Vec<String>> = vec![vec![]; neu.len()];
    for _ in 0..2500 {
        w.schritt();
        for (k, (_, id)) in neu.iter().enumerate() {
            for m in w.leute.iter().filter(|m| m.arbeit == Some(*id)) {
                let h = format!("{:?}{}", m.haltung, if m.drin.is_some() { " drin" } else { "" });
                if !tun[k].contains(&h) {
                    tun[k].push(h);
                }
            }
        }
    }
    for (k, (art, id)) in neu.iter().enumerate() {
        println!("{id} {art:?} {:.0?}: {}", w.bau(*id).unwrap().ort, tun[k].join(", "));
    }
}
