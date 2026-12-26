//! What a careful player does besides: good neighbours, the whole valley, an end to the robbers' camp.
use regeln::{herren::Ziel, vorfall::Sache, *};

/// `rest`: thalers that stay in the purse for something else than land.
pub fn naechster(w: &Welt, rest: i32) -> Option<Befehl> {
    let rest = rest + ruecklage(w);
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
    // The next rank asks for one of the big things, and the coat of arms says so. Who lives by trade orders less for once.
    // Pay day comes first, but one of them is enough: Wendelin says no different.
    if w.vorhaben_fertig() == 0
        && let Some(b) = vorhaben(w, ruecklage(w) * 4 / 5)
    {
        return Some(b);
    }
    // The first stone of the church before more land: everybody saves for the next part from then on, and so does he.
    let offen = w.kirchenangebot().iter().map(|a| a.1).min();
    if w.rang >= wunsch::Rang::Stadt && (w.kirche().is_none() || offen.is_some())
        && let Some(b) = vorhaben(w, rest).filter(|b| matches!(b, Befehl::Kirche(_) | Befehl::Abriss(_) | Befehl::Bau { art: Art::Stadtkirche, .. }))
    {
        return Some(b);
    }
    let rest = rest + offen.unwrap_or(0);
    // Land that is for sale, as soon as the purse allows it.
    let g = w.land.gebiete.iter().position(|g| !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0 && g.preis + 5 + rest <= w.taler);
    if let Some(g) = g {
        return Some(Befehl::Gebiet(g));
    }
    // A master for the big site, if his wages are there for three days.
    if w.meister_angebot().is_some() && w.taler >= rest + meister::HANDGELD + 3 * meister::TAGELOHN {
        return Some(Befehl::Baumeister);
    }
    vorhaben(w, 30 + rest).or_else(|| lager(w))
}
/// What the next pay day takes, and a little for the one after it.
pub fn ruecklage(w: &Welt) -> i32 {
    if w.zahlt_sold() { (w.sold_gesamt() + w.unterhalt()) * 5 / 4 } else { 0 }
}
/// Then for what makes a village more than a heap of houses. What nobody here makes for it is ordered.
fn vorhaben(w: &Welt, rest: i32) -> Option<Befehl> {
    use vorhaben::Vorhaben as V;
    for b in w.bauten.iter().filter(|b| b.art.vorhaben() && !b.fertig()) {
        for x in [Ware::Eisen, Ware::Tuch] {
            let n = b.fehlt(x).saturating_sub(w.bestand(x) as u16);
            if n > w.bestellt[x as usize] && w.bringt_wann(x).is_some() {
                return Some(Befehl::Bestelle(x, n));
            }
        }
    }
    // Our quarries are slow, and the salt carter has room for stones.
    if let Some(b) = w.kirche().filter(|b| b.kirche_baut()) {
        let n = b.fehlt(Ware::Stein).min(20);
        if n > 4 && w.taler > 250 + rest && w.bestellt[Ware::Stein as usize] == 0 && w.bringt_wann(Ware::Stein).is_some() {
            return Some(Befehl::Bestelle(Ware::Stein, n));
        }
    }
    // The master of the church: the best answer the purse allows, else the cheap one.
    if let Some(&(wahl, _)) = w.kirchenangebot().iter().filter(|a| a.1 + rest <= w.taler).max_by_key(|a| a.1) {
        return Some(Befehl::Kirche(wahl));
    }
    let baut = w.bauten.iter().any(|b| b.art.vorhaben() && !b.fertig() && b.kirche.is_none());
    w.vorhaben().into_iter().filter(|v| w.vorhaben_preis(*v) + rest <= w.taler).find_map(|v| match v {
        // Looking through the whole valley takes long: once in the morning. If it is full, a field makes room.
        V::Bau(Art::Stadtkirche) if !(8. ..9.).contains(&w.stunde()) => None,
        V::Bau(Art::Stadtkirche) => match w.kirchenplaetze().first() {
            Some(&(ort, dreh)) => Some(Befehl::Bau { art: Art::Stadtkirche, ort, dreh }),
            None => w.kirche_im_weg()?.0.into_iter().find(|&i| !w.wird_abgerissen(i) && w.bau(i).is_some_and(|b| !b.abriss)).map(Befehl::Abriss),
        },
        V::Bau(art) if !baut => w.vorhabenplaetze(art).first().map(|&(ort, dreh)| Befehl::Bau { art, ort, dreh }),
        V::Bau(_) => None,
        V::Zuchtbulle => (w.taler >= bulle::PREIS + rest + 60).then_some(Befehl::Zuchtbulle),
        // Dancing comes after building.
        V::Kirchweih => (w.taler >= w.vorhaben_preis(v) + rest + 60).then_some(Befehl::Kirchweih),
    })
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
