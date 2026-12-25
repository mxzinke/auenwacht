//! What a careful player does besides: good neighbours, the whole valley, an end to the robbers' camp.
use regeln::{herren::Ziel, vorfall::Sache, *};

/// `rest`: thalers that stay in the purse for something else than land.
pub fn naechster(w: &Welt, rest: i32) -> Option<Befehl> {
    let wein = w.bestand(Ware::Wein) > 0;
    // A lord on a visit expects a feast.
    if let Some(a) = &w.herren.auftrag {
        if a.ziel == Ziel::Fest && a.gast.is_none() && w.fest <= 0. && (9. ..18.).contains(&w.stunde()) {
            if wein {
                return Some(Befehl::Fest);
            }
            let h = w.haendler.iter().find(|h| h.da && h.wagen[Ware::Wein] > 0 && w.taler >= w.kaufpreis(h, Ware::Wein));
            if let Some(h) = h {
                return Some(Befehl::Kaufe { haendler: h.id, ware: Ware::Wein, menge: 1 });
            }
        }
    }
    // Spears for the guards before land for the plough.
    let wachen = w.dorf().filter(|m| w.ist_wache(m)).count() as u32;
    let fehlt = wachen.saturating_sub(w.bestand(Ware::Waffen)) as u16;
    let bestellt = w.bestellt[Ware::Waffen as usize];
    if fehlt > bestellt && w.bringt_wann(Ware::Waffen).is_some() {
        return Some(Befehl::Bestelle(Ware::Waffen, fehlt));
    }
    if bestellt > 0 && w.taler < 60 {
        return lager(w);
    }
    // Land that is for sale, as soon as the purse allows it.
    let g = w.land.gebiete.iter().position(|g| !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0 && g.preis + 5 + rest <= w.taler);
    if let Some(g) = g {
        return Some(Befehl::Gebiet(g));
    }
    lager(w)
}
/// Rested guards with spears against the camp, by daylight. Whoever is hurt goes home.
fn lager(w: &Welt) -> Option<Befehl> {
    let wachen: Vec<_> = w.dorf().filter(|m| w.ist_wache(m)).collect();
    let alle = || wachen.iter().map(|m| m.id).collect::<Vec<_>>();
    let unterwegs = wachen.iter().any(|m| m.posten.is_some());
    let ort = w.land.gebiete.iter().find_map(|g| g.lager);
    let hell = (6. ..13.).contains(&w.stunde());
    let Some(ort) = ort else { return unterwegs.then(|| Befehl::Wache(alle(), None)) };
    if unterwegs {
        let schwach = wachen.iter().map(|m| m.leben).sum::<f32>() < 0.4 * wachen.len() as f32;
        return (schwach || w.stunde() > 18.).then(|| Befehl::Wache(alle(), None));
    }
    let bereit = wachen.len() >= 7 && wachen.iter().all(|m| m.leben > 0.95) && w.bestand(Ware::Waffen) as usize >= wachen.len();
    (hell && bereit).then(|| Befehl::Wache(alle(), Some(ort)))
}
/// Lords get a yes; everything else is a matter of mood.
pub fn herold(w: &Welt) -> bool {
    w.vorfall_offen().is_some_and(|v| v.was == Sache::Herold)
}
